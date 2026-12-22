//! Creature record decoding and version-dependent actor data.
use super::caravan_load::component as component_address;
use super::record_loaders::{
    convert_endian as swaps, read_sized as read_data, size_of_chunk as chunk_size,
};
use super::{
    actor_base_data, ai_form, components, fields, lifecycle, methods, operations, tesform, FAMILY,
};
use crate::crt::low_byte;
use crate::{ai, crt, magic};
use engine_core::prelude::*;
use engine_core::typed::leaf;

const PENDING_ENTRY: u32 = 0x011c_b5f8;

fn chunk_tag(e: &mut Engine, file: Ptr) -> u32 {
    typed_call!(
        FAMILY,
        0x0047_26b0,
        operations::tes_file_get_tes_chunk(e, file)
    )
}
pub(super) fn version(e: &mut Engine, file: Ptr) -> u16 {
    typed_call!(
        magic::FAMILY,
        0x0040_3570,
        magic::alchemy_item::form_version(e, Ptr::new(file.addr()))
    )
}
fn read_into(e: &mut Engine, file: Ptr, out: Ptr) {
    typed_call!(
        FAMILY,
        0x0047_27f0,
        operations::tes_file_get_chunk_data(e, file, out)
    );
}
fn word(e: &mut Engine, file: Ptr) -> u32 {
    e.with_stack(4, |e, slot| {
        read_into(e, file, slot);
        e.mem.u32(slot.addr())
    })
}
fn read_block<R>(
    e: &mut Engine,
    file: Ptr,
    size: u32,
    use_block: impl FnOnce(&mut Engine, Ptr, bool) -> R,
) -> R {
    e.with_stack(size, |e, slot| {
        typed_call!(
            crt::FAMILY,
            0x0040_3d30,
            crt::mem::memset_wrapper(e, slot, 0i32, size)
        );
        read_data(e, file, slot, size);
        let convert = swaps(e, file);
        use_block(e, slot, convert)
    })
}

pub(super) fn load_pending_extra(e: &mut Engine, file: Ptr, pending: u32) {
    if e.global::<u32>(pending) == 0 {
        return;
    }
    let block = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 12u32));
    let extra = if block.is_null() {
        0
    } else {
        typed_call!(
            FAMILY,
            0x0040_e690,
            super::container_item_extra::construct(e, block.addr())
        )
    };
    let entry = e.global::<u32>(pending);
    e.mem.set_u32(entry + 8, extra);
    let entry = e.global::<u32>(pending);
    let extra = e.mem.u32(entry + 8);
    typed_call!(
        FAMILY,
        0x0040_e780,
        super::container_item_extra::load(e, extra, file.addr())
    );
    e.set_global::<u32>(pending, 0);
}
fn load_container(e: &mut Engine, form: Ptr, file: Ptr) {
    match chunk_tag(e, file).to_le_bytes() {
        [b'C', b'O', b'E', b'D'] => {
            load_pending_extra(e, file, PENDING_ENTRY);
        }
        [b'C', b'N', b'T', b'O'] => {
            let entry = read_block(e, file, 8, |e, slot, convert| {
                if convert {
                    typed_call!(
                        FAMILY,
                        0x0046_2230,
                        lifecycle::tesdatahandler_invoke_swap_word(e, slot)
                    );
                }
                typed_call!(
                    FAMILY,
                    0x0048_17f0,
                    super::actor_inventory::add_record_item(e, Ptr::new(form.addr() + 0x64), slot)
                )
            });
            e.set_global::<u32>(PENDING_ENTRY, entry.addr());
        }
        _ => {}
    }
}

fn load_ai(e: &mut Engine, form: Ptr, file: Ptr) {
    read_block(e, file, 0x14, |e, slot, convert| {
        if convert {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0050_3240,
                crate::forms::unplaced_a_004::ammo_swap_dat2(e, crate::word_as(slot))
            );
        }
        let block = slot.addr();
        if version(e, file) < 4 && e.mem.u8(block) > 1 {
            let aggression = e.mem.u8(block).wrapping_add(1);
            e.mem.set_u8(block, aggression);
        }
        if version(e, file) < 6 {
            const LEGACY: [(u8, u8); 6] = [(0, 0), (0, 1), (1, 1), (1, 2), (2, 2), (3, 0)];
            let old = e.mem.u8(block);
            if let Some(&(aggression, assistance)) = LEGACY.get(usize::from(old)) {
                if old != 0 {
                    e.mem.set_u8(block, aggression);
                }
                e.mem.set_u8(block + 0xe, assistance);
            }
        }
        if version(e, file) < 7 {
            let confidence = 4u8.wrapping_sub(e.mem.u8(block + 1));
            e.mem.set_u8(block + 1, confidence);
        }
        typed_call!(
            FAMILY,
            0x0047_f0b0,
            ai_form::load_data(e, form.addr() + 0x90, block)
        );
    });
}

fn load_actor_data(e: &mut Engine, form: Ptr, file: Ptr) {
    let data = form.byte_add(0x34);
    read_data(e, file, data, 0x18);
    if swaps(e, file) {
        typed_call!(
            FAMILY,
            0x0047_cb90,
            actor_base_data::swap_data(e, data.addr())
        );
    }
    if version(e, file) < 8 {
        e.mem.set_u16(form.addr() + 0x4a, 0);
    }
    e.mem.set_u16(form.addr() + 0x3a, 0);
}

fn load_faction(e: &mut Engine, form: Ptr, file: Ptr) {
    read_block(e, file, 8, |e, slot, convert| {
        if convert {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0050_3210,
                crate::forms::unplaced_a_004::ammo_swap_data(e, crate::word_as(slot))
            );
        }
        let faction = e.mem.u32(slot.addr());
        let rank = u32::from(e.mem.u8(slot.addr() + 4));
        typed_call!(FAMILY,0x0047_d800,actor_base_data::set_faction_rank(e,form.addr()+0x30,faction,crate::word_as(rank)); words form.addr()+0x30,faction,rank);
    });
}

fn read_text(e: &mut Engine, file: Ptr, editor: Option<Ptr>) {
    if editor.is_none() && chunk_size(e, file) == 0 {
        return;
    }
    let size = chunk_size(e, file);
    let buffer = e.mem.alloc(size.max(1));
    read_data(
        e,
        file,
        Ptr::new(buffer),
        if editor.is_some() { 0x200 } else { 0 },
    );
    if let Some(form) = editor {
        e.vcall(form.addr(), 0x134, &args![buffer]);
    }
    e.mem.free(buffer);
}

fn load_component(e: &mut Engine, form: Ptr, file: Ptr, tag: &[u8; 4]) {
    let base = form.addr();
    match tag {
        b"EDID" => read_text(e, file, Some(form)),
        b"NAM0" | b"NAM1" => read_text(e, file, None),
        b"OBND" => {
            e.vcall(base, 0xe0, &args![file]);
        }
        b"COED" | b"CNTO" => load_container(e, form, file),
        b"PKID" => {
            let package = word(e, file);
            typed_call!(
                FAMILY,
                0x0047_f500,
                ai_form::add_package(e, base + 0x90, package)
            );
        }
        b"SCRI" | b"EITM" => {
            let id = word(e, file);
            let field = form.byte_add(if tag == b"SCRI" { 0xf4 } else { 0x70 });
            typed_call!(
                ai::FAMILY,
                0x006e_cd40,
                ai::fields::combatprocedureattackmelee_write_u32_at_4(e, field, id)
            );
            if tag == b"SCRI" {
                typed_call!(
                    FAMILY,
                    0x0048_cd90,
                    super::inventory_updates::tes_scriptable_form_init_item(e, field, form)
                );
            }
        }
        b"DSTD" | b"DEST" => {
            let part = Ptr::new(component_address(form, 0x104));
            typed_call!(
                FAMILY,
                0x0047_81e0,
                super::impact_records::bgs_destructible_object_form_load_chunk(e, part, file)
            );
        }
        b"MODL" | b"MODT" => {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_92d0,
                crate::forms::models::load_model(
                    e,
                    crate::word_as(component_address(form, 0xdc)),
                    crate::word_as(file)
                )
            );
        }
        b"FULL" => {
            typed_call!(
                FAMILY,
                0x0048_7050,
                super::form_components::load_full_name(
                    e,
                    component_address(form, 0xd0),
                    file.addr()
                )
            );
        }
        b"SNAM" => load_faction(e, form, file),
        b"SPLO" => {
            let spell = word(e, file);
            typed_call!(
                FAMILY,
                0x0048_d290,
                super::file_records::tes_spell_list_add_spell_ov3(e, form.byte_add(0x7c), spell)
            );
        }
        b"NIFT" | b"NIFZ" => {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_9ce0,
                crate::forms::models::load_models(
                    e,
                    Ptr::new(base + 0x114),
                    component_address(form, 0x114),
                    file
                )
            );
        }
        b"AIDT" => load_ai(e, form, file),
        b"ACBS" => load_actor_data(e, form, file),
        b"EAMT" => {
            let amount = e.with_stack(4, |e, slot| {
                typed_call!(
                    FAMILY,
                    0x0047_2840,
                    operations::tes_file_get_chunk_data_ov2(e, file, slot)
                );
                e.mem.u16(slot.addr())
            });
            typed_call!(
                FAMILY,
                0x0048_3170,
                fields::tesenchantableform_write_u16_at_8(e, form.byte_add(0x70), amount)
            );
        }
        b"KFFZ" => {
            typed_call!(
                FAMILY,
                0x0047_faa0,
                super::animation::load_names(
                    e,
                    base + 0xc4,
                    component_address(form, 0xc4),
                    file.addr()
                )
            );
        }
        _ => {}
    }
}

fn load_value(e: &mut Engine, form: Ptr, file: Ptr, tag: &[u8; 4]) {
    let base = form.addr();
    match tag {
        b"BNAM" => read_into(e, file, form.byte_add(0x13c)),
        b"TNAM" => read_into(e, file, form.byte_add(0x134)),
        b"WNAM" => read_into(e, file, form.byte_add(0x138)),
        b"DATA" => {
            typed_call!(
                FAMILY,
                0x0048_61f0,
                tesform::load_data(e, base, file.addr(), base + 0x12c, 4u16)
            );
        }
        b"NAM4" | b"VTCK" | b"PNAM" | b"INAM" | b"TPLT" => {
            let offset = match tag {
                b"NAM4" => 0x148,
                b"VTCK" => 0x50,
                b"PNAM" => 0x144,
                b"INAM" => 0x4c,
                _ => 0x54,
            };
            let value = word(e, file);
            e.mem.set_u32(base + offset, value);
        }
        b"NAM5" => {
            let value = word(e, file);
            e.mem
                .set_u32(base + 0x154, if value > 3 { 1 } else { value });
        }
        b"CNAM" => {
            let value = word(e, file);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_8bb0,
                crate::forms::unplaced_a_005::creature_notes_misc::set_word_14c(
                    e,
                    crate::word_as(form),
                    crate::word_as(value)
                )
            );
        }
        b"LNAM" => {
            let value = word(e, file);
            typed_call!(
                ai::FAMILY,
                0x005f_8bd0,
                ai::fields::middle_high_process_set_commanding_actor(e, form, Ptr::new(value))
            );
        }
        b"RNAM" => {
            if chunk_size(e, file) == 4 {
                let reach = word(e, file);
                e.mem.set_u8(base + 0x130, low_byte(reach));
            } else {
                read_data(e, file, form.byte_add(0x130), 1);
            }
        }
        b"ZNAM" => {
            let value = word(e, file);
            e.vcall(base, 0x18c, &args![value]);
        }
        b"CSCR" => {
            let value = word(e, file);
            typed_call!(
                FAMILY,
                0x005f_9140,
                operations::tescreature_update_form_flags_test(e, form, value)
            );
        }
        _ => load_component(e, form, file, tag),
    }
}

// Typed from 005f7ec0
pub fn load(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    if low_byte(typed_call!(
        FAMILY,
        0x0047_2660,
        operations::tes_file_get_tes_form(e, file)
    )) != 0x2b
    {
        return false;
    }
    typed_call!(
        FAMILY,
        0x0048_5110,
        tesform::load_form(e, form.addr(), file.addr())
    );
    typed_call!(
        FAMILY,
        0x0048_4ab0,
        tesform::set_flag_8(e, form.addr(), false)
    );
    let mut sound_type = u32::MAX;
    loop {
        let tag = chunk_tag(e, file);
        if tag == 0 {
            break;
        }
        match &tag.to_le_bytes() {
            b"CSDT" => sound_type = word(e, file),
            b"CSDF" | b"CSDI" => {
                let sounds = typed_call!(
                    FAMILY,
                    0x005f_9210,
                    methods::tescreature_update_form_flags_test(e, form)
                );
                if !typed_call!(
                    FAMILY,
                    0x005f_0480,
                    crate::forms::forms_016::creature_sounds_load_creature_sound(
                        e,
                        crate::word_as(sounds),
                        crate::word_as(file),
                        crate::word_as(sound_type),
                        crate::word_as(form)
                    )
                ) {
                    continue;
                }
            }
            tag => load_value(e, form, file, tag),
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
        ai::FAMILY,
        0x008f_21d0,
        ai::fields::highprocess_read_u16_at_12(e, form.byte_add(0x30))
    ) == 0
    {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
        let name = e.vcall(form.addr(), 0x130, &[]);
        e.call(0x005b_5e40, &args![0x0104_947cu32, name.u32(), id]);
    }
    true
}
