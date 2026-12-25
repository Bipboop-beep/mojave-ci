//! `BGSEncounterZone` save/load/revert (`00526410`..`00526570`) and `BGSLightingTemplate`
//! lifecycle, chunk I/O, byte swap, copy, and compare (`005265c0`..`00526a50`).
//!
//! **Floats.** `lighting_data_init` stores exact constants `0.0` and `1.0` via `FLDZ`/`FLD1` +
//! `FSTP dword`; no float arithmetic is performed.

use super::super::{
    components, fields, lifecycle, operations, plugin_loading, records, tesform, FAMILY,
};
use crate::{crt, dispatch, draw_f, extra_data, save};
use engine_core::x87::x87_store32;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `BGSLightingTemplate` vtable address.
const VTABLE_LIGHTING_TEMPLATE: u32 = 0x0102_cd94;
/// RTTI type descriptors for `TESForm` and `BGSLightingTemplate`.
const RTTI_TES_FORM: u32 = 0x0118_3028;
const RTTI_LIGHTING_TEMPLATE: u32 = 0x0118_a8d0;
/// The wrapped family's form-type setter (`004f15a0`), called by address.
const FORM_SET_TYPE: u32 = 0x004f_15a0;

/// Record tags handled by `BGSLightingTemplate::Load`.
const TAG_DATA: u32 = 0x4154_4144;
const TAG_EDID: u32 = 0x4449_4445;
const TAG_OBND: u32 = 0x444e_424f;
const LIGHTING_TEMPLATE_TYPE: u32 = 0x65;
const EDID_LIMIT: u32 = 0x200;

/// Tests change-flag bits on a save buffer via `00428110` + `004280f0`.
fn save_buffer_has_flags(e: &mut Engine, buffer: Ptr, mask: u32) -> bool {
    e.with_stack(8, |e, slot| {
        let flags = typed_call!(
            extra_data::FAMILY,
            0x0042_8110,
            extra_data::classes::save_kind_to(e, buffer.addr(), slot.addr())
        );
        typed_call!(
            extra_data::FAMILY,
            0x0042_80f0,
            extra_data::classes::has_any(e, flags, mask)
        )
    })
}

/// Tests change-flag bits on a load/revert buffer via `0042ce30` + `004280f0`.
fn load_buffer_has_flags(e: &mut Engine, buffer: Ptr, mask: u32) -> bool {
    e.with_stack(8, |e, slot| {
        let flags = typed_call!(
            extra_data::FAMILY,
            0x0042_ce30,
            extra_data::classes::buffer_flags_to(e, buffer.addr(), slot.addr())
        );
        typed_call!(
            extra_data::FAMILY,
            0x0042_80f0,
            extra_data::classes::has_any(e, flags, mask)
        )
    })
}

// Typed from 00526410
/// `BGSEncounterZone::SaveGame` (vtable `+0x54`): writes base form flags, then the low bit of
/// `+0x1e` if change flag `0x2` is set and the 16-byte block at `+0x20` if `0x80000000` is set.
pub fn encounter_zone_save_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    typed_call!(
        FAMILY,
        0x0048_4d60,
        tesform::write_flags(e, this.addr(), buffer.addr())
    );
    if save_buffer_has_flags(e, buffer, 2) {
        e.with_stack(4, |e, byte_slot| {
            let low_bit = e.mem.u8(this.addr().wrapping_add(0x1e)) & 1;
            e.mem.set_u8(byte_slot.addr(), low_bit);
            typed_call!(
                save::FAMILY,
                0x0086_5e50,
                save::savegame_buffer::save_bytes(e, buffer, byte_slot, 1, 0)
            );
        });
    }
    if save_buffer_has_flags(e, buffer, 0x8000_0000) {
        typed_call!(
            save::FAMILY,
            0x0086_5e50,
            save::savegame_buffer::save_bytes(
                e,
                buffer,
                Ptr::new(this.addr().wrapping_add(0x20)),
                0x10,
                0
            )
        );
    }
}

// Typed from 005264a0
/// `BGSEncounterZone::LoadGame` (vtable `+0x5c`): loads base form flags, reads 1 byte on change
/// flag `0x2` (preserving the exe's self-OR rewrite of `+0x1e`), and on `0x80000000` loads either
/// 8 bytes into a discarded local (buffer version < 8) or 16 bytes into `+0x20`.
pub fn encounter_zone_load_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    typed_call!(
        FAMILY,
        0x0048_4da0,
        tesform::read_flags(e, this.addr(), buffer.addr())
    );
    let base = this.addr();
    e.with_stack(0xc, |e, frame| {
        let byte_slot = frame;
        let legacy_slot = Ptr::new(frame.addr().wrapping_add(4));
        if save_buffer_has_flags(e, buffer, 2) {
            e.mem.set_u8(byte_slot.addr(), 0);
            typed_call!(
                save::FAMILY,
                0x0086_4980,
                save::load_game_buffer::load_raw(e, buffer, byte_slot, 1)
            );
            // Match the executable's read-modify-write of `[this + 0x1e]`.
            let high = e.mem.u8(base.wrapping_add(0x1e)) & !1;
            let low = e.mem.u8(base.wrapping_add(0x1e)) & 1;
            e.mem.set_u8(base.wrapping_add(0x1e), high | low);
        }
        if save_buffer_has_flags(e, buffer, 0x8000_0000) {
            let version = e.vcall(buffer.addr(), 0, &args![]).u8();
            if version < 8 {
                typed_call!(
                    save::FAMILY,
                    0x0086_4980,
                    save::load_game_buffer::load_raw(e, buffer, legacy_slot, 8)
                );
            } else {
                typed_call!(
                    save::FAMILY,
                    0x0086_4980,
                    save::load_game_buffer::load_raw(
                        e,
                        buffer,
                        Ptr::new(base.wrapping_add(0x20)),
                        0x10
                    )
                );
            }
        }
    });
}

// Typed from 00526570
/// `BGSEncounterZone::Revert` (vtable `+0x70`): runs base revert and zeroes `+0x20..+0x30` when
/// change flag `0x80000000` is set.
pub fn encounter_zone_revert(e: &mut Engine, this: Ptr, buffer: Ptr) {
    typed_call!(
        dispatch::FAMILY,
        0x0045_34f0,
        dispatch::refs::nothing_2(e, this.addr(), buffer.addr())
    );
    if load_buffer_has_flags(e, buffer, 0x8000_0000) {
        typed_call!(
            crt::FAMILY,
            0x0040_3d30,
            crt::mem::memset_wrapper(e, Ptr::new(this.addr().wrapping_add(0x20)), 0, 0x10)
        );
    }
}

// Typed from 005265c0
/// `BGSLightingTemplate` constructor: constructs `TESForm`, sets vtable `0102cd94`, initializes
/// embedded data at `+0x18`, assigns form type `0x65`, and zeroes the data block.
pub fn lighting_template_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(FAMILY, 0x0048_3370, tesform::construct(e, base));
    e.mem.set_u32(base, VTABLE_LIGHTING_TEMPLATE);
    typed_call!(
        FAMILY,
        0x0052_6640,
        lighting_data_init(e, Ptr::new(base.wrapping_add(0x18)))
    );
    e.call(FORM_SET_TYPE, &args![this, LIGHTING_TEMPLATE_TYPE]);
    typed_call!(FAMILY, 0x0052_6710, lighting_template_clear_data(e, this));
    this
}

// Typed from 00526640
/// Initializes the `0x2c`-byte lighting template data block at `this` to default field values.
pub fn lighting_data_init(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base.wrapping_add(0x4), 0);
    e.mem.set_u32(base.wrapping_add(0x8), 0);
    e.mem.set_u32(base.wrapping_add(0xc), x87_store32(0.0));
    e.mem.set_u32(base.wrapping_add(0x10), x87_store32(0.0));
    e.mem.set_u32(base.wrapping_add(0x14), 0);
    e.mem.set_u32(base.wrapping_add(0x18), 0);
    e.mem.set_u32(base.wrapping_add(0x1c), x87_store32(1.0));
    e.mem.set_u32(base.wrapping_add(0x20), x87_store32(0.0));
    e.mem.set_u32(base.wrapping_add(0x24), x87_store32(1.0));
    e.mem.set_u32(base.wrapping_add(0x28), 0);
    this
}

// Typed from 005266c0
/// Scalar deleting destructor for `BGSLightingTemplate`: calls destructor body and frees when bit
/// 0 of `flags` is set.
pub fn lighting_template_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0052_66f0, lighting_template_destruct(e, this));
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 005266f0
/// `BGSLightingTemplate` destructor body: restores vtable `0102cd94` and runs `TESForm::~TESForm`.
pub fn lighting_template_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_LIGHTING_TEMPLATE);
    typed_call!(FAMILY, 0x0048_3630, tesform::destructor(e, this.addr()));
}

// Typed from 00526710
/// Zeroes the `0x2c`-byte lighting data block at `this + 0x18`.
pub fn lighting_template_clear_data(e: &mut Engine, this: Ptr) {
    typed_call!(
        crt::FAMILY,
        0x0040_3d30,
        crt::mem::memset_wrapper(e, Ptr::new(this.addr().wrapping_add(0x18)), 0, 0x2c)
    );
}

// Typed from 00526730
/// `BGSLightingTemplate::Save` (vtable `+0x2c`): writes form header, saves `+0x18..+0x44` with
/// temporary endian swap if required, and closes the form.
pub fn lighting_template_save(e: &mut Engine, this: Ptr) {
    let data = Ptr::new(this.addr().wrapping_add(0x18));
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, this.addr()));
    if typed_call!(FAMILY, 0x0040_1500, fields::read_byte_order_flag(e)) != 0 {
        typed_call!(FAMILY, 0x0052_6790, lighting_data_byte_swap(e, data));
    }
    typed_call!(
        FAMILY,
        0x0048_5e20,
        tesform::save_data_chunk(e, this.addr(), data.addr(), 0x2c)
    );
    if typed_call!(FAMILY, 0x0040_1500, fields::read_byte_order_flag(e)) != 0 {
        typed_call!(FAMILY, 0x0052_6790, lighting_data_byte_swap(e, data));
    }
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, this.addr()));
}

// Typed from 00526790
/// Byte-swaps the first ten 32-bit words (`+0x00`..=`+0x24`) of a lighting template data block.
pub fn lighting_data_byte_swap(e: &mut Engine, this: Ptr) {
    for word in 0..10u32 {
        typed_call!(
            crt::FAMILY,
            0x0040_1080,
            crt::game_wrappers::swap_word_in_place(
                e,
                Ptr::new(this.addr().wrapping_add(word * 4)),
                0
            )
        );
    }
}

// Typed from 005268a0
/// `BGSLightingTemplate::Load`: checks record type `0x65`, loads `TESForm` header and `DATA`,
/// `EDID`, and `OBND` chunks, and byte-swaps `+0x18` when the file requires endian conversion.
pub fn lighting_template_load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let object = this.addr();
    if typed_call!(
        FAMILY,
        0x0047_2660,
        operations::tes_file_get_tes_form(e, file)
    ) != LIGHTING_TEMPLATE_TYPE
    {
        return false;
    }
    typed_call!(
        FAMILY,
        0x0048_5110,
        tesform::load_form(e, object, file.addr())
    );
    loop {
        let chunk = typed_call!(
            FAMILY,
            0x0047_26b0,
            operations::tes_file_get_tes_chunk(e, file)
        );
        if chunk == 0 {
            break;
        }
        match chunk {
            TAG_DATA => {
                typed_call!(
                    FAMILY,
                    0x0048_61f0,
                    tesform::load_data(e, object, file.addr(), object.wrapping_add(0x18), 0x2c)
                );
            }
            TAG_EDID => {
                let size = typed_call!(
                    FAMILY,
                    0x0040_1660,
                    records::get_tes_file_m_actual_chunk_size(e, file)
                );
                let reserved = size.wrapping_add(15) & !15;
                e.with_stack(reserved, |e, buffer| {
                    typed_call!(
                        FAMILY,
                        0x0047_2890,
                        plugin_loading::read_sized_chunk(
                            e,
                            crate::word_as(file),
                            buffer,
                            EDID_LIMIT
                        )
                    );
                    e.vcall(object, 0x134, &args![buffer]);
                });
            }
            TAG_OBND => {
                e.vcall(object, 0xe0, &args![file]);
            }
            _ => {}
        }
        if !typed_call!(
            FAMILY,
            0x0047_26f0,
            components::tes_file_next_chunk(e, file)
        ) {
            break;
        }
    }
    if typed_call!(
        FAMILY,
        0x0040_1680,
        lifecycle::tes_file_get_b_must_endian_convert(e, file)
    ) != 0
    {
        typed_call!(
            FAMILY,
            0x0052_6790,
            lighting_data_byte_swap(e, Ptr::new(object.wrapping_add(0x18)))
        );
    }
    true
}

// Typed from 005269c0
/// `BGSLightingTemplate::InitItem`: if not already initialized (`004013e0`), runs base init and
/// marks flag bit `0x8` (`00484ab0(this, true)`).
pub fn lighting_template_init_item(e: &mut Engine, this: Ptr) {
    if typed_call!(
        dispatch::FAMILY,
        0x0040_13e0,
        dispatch::form_words::flag_8(e, this)
    ) {
        return;
    }
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, this.addr())
    );
    typed_call!(
        FAMILY,
        0x0048_4ab0,
        tesform::set_flag_8(e, this.addr(), true)
    );
}

// Typed from 005269f0
/// `BGSLightingTemplate::Copy` (vtable `+0x108`): casts `source` to `BGSLightingTemplate`, copies
/// the `0x2c`-byte block at `+0x18`, and runs `TESForm::CopyAllComponents`.
pub fn lighting_template_copy(e: &mut Engine, this: Ptr, source: Ptr) {
    let template = typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(
            e,
            source.addr(),
            0,
            RTTI_TES_FORM,
            RTTI_LIGHTING_TEMPLATE,
            0
        )
    );
    if template == 0 {
        return;
    }
    typed_call!(
        crt::FAMILY,
        0x0040_1460,
        crt::mem::memcpy_wrapper(
            e,
            Ptr::new(this.addr().wrapping_add(0x18)),
            Ptr::new(template.wrapping_add(0x18)),
            0x2c
        )
    );
    typed_call!(
        FAMILY,
        0x0048_51b0,
        tesform::copy_all_components(e, this.addr(), source.addr())
    );
}

// Typed from 00526a50
/// `BGSLightingTemplate::Compare` (vtable `+0x10c`): returns `true` if `other` is not a
/// `BGSLightingTemplate`, if `+0x18..+0x44` differ, or if base components differ.
pub fn lighting_template_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let template = typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, other.addr(), 0, RTTI_TES_FORM, RTTI_LIGHTING_TEMPLATE, 0)
    );
    if template == 0 {
        return true;
    }
    if typed_call!(
        crt::FAMILY,
        0x00ec_4835,
        crt::mem::memcmp(
            e,
            this.addr().wrapping_add(0x18),
            template.wrapping_add(0x18),
            0x2c
        )
    ) != 0
    {
        return true;
    }
    typed_call!(
        FAMILY,
        0x0048_5270,
        tesform::compare_all_components(e, this.addr(), template)
    ) != 0
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0052_6410, encounter_zone_save_game(Ptr, Ptr)),
        entry!(0x0052_64a0, encounter_zone_load_game(Ptr, Ptr)),
        entry!(0x0052_6570, encounter_zone_revert(Ptr, Ptr)),
        entry!(0x0052_65c0, lighting_template_construct(Ptr) -> Ptr),
        entry!(0x0052_6640, lighting_data_init(Ptr) -> Ptr),
        entry!(0x0052_66c0, lighting_template_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0052_66f0, lighting_template_destruct(Ptr)),
        entry!(0x0052_6710, lighting_template_clear_data(Ptr)),
        entry!(0x0052_6730, lighting_template_save(Ptr)),
        entry!(0x0052_6790, lighting_data_byte_swap(Ptr)),
        entry!(0x0052_68a0, lighting_template_load(Ptr, Ptr) -> bool),
        entry!(0x0052_69c0, lighting_template_init_item(Ptr)),
        entry!(0x0052_69f0, lighting_template_copy(Ptr, Ptr)),
        entry!(0x0052_6a50, lighting_template_compare(Ptr, Ptr) -> bool),
    ]
}
