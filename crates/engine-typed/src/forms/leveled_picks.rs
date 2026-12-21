use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The `LEVELED_OBJECT` the last `LVLO` chunk added, which a following `COED`
/// chunk gives its extra (one per class: `TESLevCreature`, `TESLevItem`).
const LAST_LEV_CREATURE_OBJECT: u32 = 0x011c_8eec;
const LAST_LEV_ITEM_OBJECT: u32 = 0x011c_8f1c;
/// `TESModel::LoadModelChunk` (`004892d0`, `cdecl`: the model, the file).
const LOAD_MODEL_CHUNK: u32 = 0x0048_92d0;
/// `TESModelTextureSwap::UnpackTextureSwapChunkData` (`0048a7b0`, `RET 0xc`).
const UNPACK_TEXTURE_SWAP: u32 = 0x0048_a7b0;
/// The form vtable slots (byte offsets) the loads call: `0x134` with the
/// editor id read, `0xe0` with the file for `OBND`.
const SET_EDITOR_ID_SLOT: u32 = 0x134;
const LOAD_BOUNDS_SLOT: u32 = 0xe0;
/// Chunk tags.
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_LVLD: u32 = 0x444c_564c;
const CHUNK_LVLF: u32 = 0x464c_564c;
const CHUNK_LVLG: u32 = 0x474c_564c;
const CHUNK_LVLO: u32 = 0x4f4c_564c;
const CHUNK_COED: u32 = 0x4445_4f43;
const CHUNK_MODL: u32 = 0x4c44_4f4d;
const CHUNK_MODT: u32 = 0x5444_4f4d;
const CHUNK_MODD: u32 = 0x4444_4f4d;
const CHUNK_MOSD: u32 = 0x4453_4f4d;
const CHUNK_MODS: u32 = 0x5344_4f4d;

/// `__alloca_probe_16` (`00ec5ec0`) of the chunk's size: the stack block,
/// rounded up to 16 bytes as the probe does, for the duration of `body`.
fn with_chunk_stack<R>(e: &mut Engine, size: u32, body: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(size.wrapping_add(15) & !15, |e, block| {
        body(e, block.addr())
    })
}

/// The `EDID` case of both loads: the chunk (at most 0x200 bytes) read into
/// a stack block of the chunk's size, handed to vtable `+0x134`.
fn load_editor_id(e: &mut Engine, this: Ptr, file: Ptr) {
    let size = typed_call!(
        crate::forms::FAMILY,
        0x0040_1660,
        crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
    )
    .into_ret()
    .u32();
    with_chunk_stack(e, size, |e, block| {
        typed_call!(
            crate::forms::FAMILY,
            0x0047_2890,
            crate::forms::plugin_loading::read_sized_chunk(
                e,
                crate::word_as(file),
                crate::word_as(block),
                crate::word_as(0x200u32)
            )
        );
        e.vcall(this.addr(), SET_EDITOR_ID_SLOT, &args![block]);
    });
}

/// The `LVLO`/`COED` case of both loads (the tag is read again): an `LVLO`
/// (12 bytes, cleared first, fixed up when `00401680` says so) adds an object
/// to the leveled list at +0x30 with its level (+0), count (+8) and form
/// (+4) and remembers it in `last_object`; a `COED` gives the remembered
/// object a new `ContainerItemExtra` (allocation failure leaves null) loaded
/// from the file, and forgets it.
fn load_leveled_object(e: &mut Engine, this: Ptr, file: Ptr, last_object: u32) {
    let tag = typed_call!(
        crate::forms::FAMILY,
        0x0047_26b0,
        crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
    )
    .into_ret()
    .u32();
    if tag == CHUNK_COED {
        if e.global::<u32>(last_object) != 0 {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(0xcu32))
            )
            .into_ret()
            .u32();
            let extra = if block != 0 {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0040_e690,
                    crate::forms::container_item_extra::construct(e, crate::word_as(block))
                )
                .into_ret()
                .u32()
            } else {
                0
            };
            typed_call!(
                crate::forms::FAMILY,
                0x0040_e780,
                crate::forms::container_item_extra::load(
                    e,
                    crate::word_as(extra),
                    crate::word_as(file)
                )
            );
            let object = e.global::<u32>(last_object);
            e.mem.set_u32(object.wrapping_add(8), extra);
            e.set_global::<u32>(last_object, 0);
        }
    } else if tag == CHUNK_LVLO {
        e.with_stack(0xc, |e, data| {
            let data = data.addr();
            typed_call!(
                crate::crt::FAMILY,
                0x0040_3d30,
                crate::crt::mem::memset_wrapper(
                    e,
                    crate::word_as(data),
                    crate::word_as(0u32),
                    crate::word_as(0xcu32)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0047_2890,
                crate::forms::plugin_loading::read_sized_chunk(
                    e,
                    crate::word_as(file),
                    crate::word_as(data),
                    crate::word_as(0xcu32)
                )
            );
            if typed_call!(
                crate::forms::FAMILY,
                0x0040_1680,
                crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                    e,
                    crate::word_as(file)
                )
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_8510,
                    crate::forms::leveled_list::swap_record(e, crate::word_as(data))
                );
            }
            let form = e.mem.u32(data + 4);
            let count = u32::from(e.mem.u16(data + 8));
            let level = u32::from(e.mem.u16(data));
            let object = typed_call!(
                crate::forms::FAMILY,
                0x0048_7a60,
                crate::forms::leveled_list::add_object(
                    e,
                    crate::word_as(this.addr().wrapping_add(0x30)),
                    crate::word_as(level),
                    crate::word_as(count),
                    crate::word_as(form),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            e.set_global::<u32>(last_object, object);
        });
    }
}

/// The `LVLD` case: one byte read (cleared first) as the chance of none.
fn load_chance_none(e: &mut Engine, this: Ptr, file: Ptr) {
    e.with_stack(4, |e, byte| {
        e.mem.set_u8(byte.addr(), 0);
        typed_call!(
            crate::forms::FAMILY,
            0x0047_2890,
            crate::forms::plugin_loading::read_sized_chunk(
                e,
                crate::word_as(file),
                crate::word_as(byte),
                crate::word_as(0u32)
            )
        );
        let chance = u32::from(e.mem.u8(byte.addr()));
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_e680,
            crate::extra_data::more_setters::set_byte_c(
                e,
                crate::word_as(this.addr().wrapping_add(0x30)),
                crate::word_as(chance)
            )
        );
    });
}

/// The `LVLG` case: the global's form id (cleared first) into the leveled
/// list's `pChanceGlobal` (+0x40).
fn load_chance_global(e: &mut Engine, this: Ptr, file: Ptr) {
    e.with_stack(4, |e, word| {
        e.mem.set_u32(word.addr(), 0);
        typed_call!(
            crate::forms::FAMILY,
            0x0047_27f0,
            crate::forms::operations::tes_file_get_chunk_data(
                e,
                crate::word_as(file),
                crate::word_as(word)
            )
        );
        let value = e.mem.u32(word.addr());
        e.mem.set_u32(this.addr().wrapping_add(0x40), value);
    });
}

// Typed from 0050af60
/// `TESLevCreature`'s load (unnamed in the engine map; the class by the
/// form type 0x2c and the vtables its constructor sets), `thiscall`,
/// `RET 4`: the file. Answers false for another record type. Otherwise
/// `TESForm::LoadForm`, then each chunk: `EDID` (vtable `+0x134`), `OBND`
/// (vtable `+0xe0`), `LVLD` (chance of none), `LVLF` (the flags byte at
/// +0x3d, size 0), `LVLG` (the chance global), `LVLO`/`COED` (objects and
/// their extras), `MODL`/`MODT`/`MODD`/`MOSD` (`TESModel::LoadModelChunk` on
/// the model at +0x4c) and `MODS` (texture swaps: the chunk into a stack
/// block of its size, unpacked with `00403570`'s word). At the end
/// `00484ab0` with 0; answers true.
pub fn fn_0050af60(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_2660,
        crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
    )
    .into_ret()
    .u8()
        != 0x2c
    {
        return false;
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5110,
        crate::forms::tesform::load_form(e, crate::word_as(this), crate::word_as(file))
    );
    loop {
        let tag = typed_call!(
            crate::forms::FAMILY,
            0x0047_26b0,
            crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
        )
        .into_ret()
        .u32();
        match tag {
            CHUNK_EDID => load_editor_id(e, this, file),
            CHUNK_OBND => {
                e.vcall(this.addr(), LOAD_BOUNDS_SLOT, &args![file]);
            }
            CHUNK_COED | CHUNK_LVLO => load_leveled_object(e, this, file, LAST_LEV_CREATURE_OBJECT),
            CHUNK_LVLD => load_chance_none(e, this, file),
            CHUNK_LVLF => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2890,
                    crate::forms::plugin_loading::read_sized_chunk(
                        e,
                        crate::word_as(file),
                        crate::word_as(this.addr().wrapping_add(0x3d)),
                        crate::word_as(0u32)
                    )
                );
            }
            CHUNK_LVLG => load_chance_global(e, this, file),
            CHUNK_MODL | CHUNK_MODT | CHUNK_MODD | CHUNK_MOSD => {
                let model = if this.is_null() {
                    0
                } else {
                    this.addr().wrapping_add(0x4c)
                };
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_92d0,
                    crate::forms::models::load_model(
                        e,
                        crate::word_as(model),
                        crate::word_as(file)
                    )
                );
            }
            CHUNK_MODS => {
                let size = typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
                )
                .into_ret()
                .u32();
                with_chunk_stack(e, size, |e, block| {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2890,
                        crate::forms::plugin_loading::read_sized_chunk(
                            e,
                            crate::word_as(file),
                            crate::word_as(block),
                            crate::word_as(size)
                        )
                    );
                    let word = u32::from(
                        typed_call!(
                            crate::magic::FAMILY,
                            0x0040_3570,
                            crate::magic::alchemy_item::form_version(e, crate::word_as(file))
                        )
                        .into_ret()
                        .u16(),
                    );
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_a7b0,
                        crate::forms::texture_swaps::unpack(
                            e,
                            crate::word_as(this.addr().wrapping_add(0x4c)),
                            crate::word_as(block),
                            crate::word_as(size),
                            crate::word_as(word)
                        )
                    );
                });
            }
            _ => {}
        }
        if !typed_call!(
            crate::forms::FAMILY,
            0x0047_26f0,
            crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
        )
        .into_ret()
        .bool()
        {
            break;
        }
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), crate::word_as(0u32))
    );
    true
}

// Typed from 0050b560
/// `TESLevItem`'s load (unnamed in the engine map; the class by the form
/// type 0x34 and the vtables its constructor sets), `thiscall`, `RET 4`: the
/// file. As `0050af60` without the model chunks: answers false for another
/// record type; otherwise `TESForm::LoadForm`, then `EDID`, `OBND`, `LVLD`,
/// `LVLF`, `LVLG` and `LVLO`/`COED` (remembering the last object in its own
/// static), `00484ab0` with 0 at the end; answers true.
pub fn fn_0050b560(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_2660,
        crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
    )
    .into_ret()
    .u8()
        != 0x34
    {
        return false;
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5110,
        crate::forms::tesform::load_form(e, crate::word_as(this), crate::word_as(file))
    );
    loop {
        let tag = typed_call!(
            crate::forms::FAMILY,
            0x0047_26b0,
            crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
        )
        .into_ret()
        .u32();
        match tag {
            CHUNK_EDID => load_editor_id(e, this, file),
            CHUNK_OBND => {
                e.vcall(this.addr(), LOAD_BOUNDS_SLOT, &args![file]);
            }
            CHUNK_COED | CHUNK_LVLO => load_leveled_object(e, this, file, LAST_LEV_ITEM_OBJECT),
            CHUNK_LVLD => load_chance_none(e, this, file),
            CHUNK_LVLF => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2890,
                    crate::forms::plugin_loading::read_sized_chunk(
                        e,
                        crate::word_as(file),
                        crate::word_as(this.addr().wrapping_add(0x3d)),
                        crate::word_as(0u32)
                    )
                );
            }
            CHUNK_LVLG => load_chance_global(e, this, file),
            _ => {}
        }
        if !typed_call!(
            crate::forms::FAMILY,
            0x0047_26f0,
            crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
        )
        .into_ret()
        .bool()
        {
            break;
        }
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), crate::word_as(0u32))
    );
    true
}

/// The `LEVELED_OBJECT` the last `LVLO` chunk of a type-0x4C record added (`011c8f98`), which
/// a following `COED` chunk gives its extra.
const LAST_TYPE_4C_OBJECT: u32 = 0x011c_8f98;
/// The list walk: `00717e50` (the leveled list's first node), `006815c0` (the node, whose
/// word +0 is its entry) and `00726070` (the next node).
const LIST_HEAD: u32 = 0x0071_7e50;

/// A new form list (`operator new(8)`, `0096a2d0`), or null when the allocation fails.
fn new_form_list(e: &mut Engine) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(8u32))
    )
    .into_ret()
    .u32();
    if block == 0 {
        0
    } else {
        typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(block))
        )
        .addr()
    }
}

// Typed from 0050ba30
/// The type-0x4C leveled form's load (`thiscall`, `RET 4`: the file): false for another
/// record type; otherwise `TESForm::LoadForm`, then each chunk: `EDID` (vtable +0x134),
/// `OBND` (vtable +0xE0), `LVLD` (chance of none), `LVLF` (the flags byte at +0x3D, size 0),
/// `LVLG` (the chance global), `LVLO`/`COED` (objects and their extras, the last object
/// kept in `011c8f98`); at the end `00484ab0` with 0; true.
pub fn fn_0050ba30(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_2660,
        crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
    )
    .into_ret()
    .u8()
        != 0x4c
    {
        return false;
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5110,
        crate::forms::tesform::load_form(e, crate::word_as(this), crate::word_as(file))
    );
    loop {
        let tag = typed_call!(
            crate::forms::FAMILY,
            0x0047_26b0,
            crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
        )
        .into_ret()
        .u32();
        match tag {
            CHUNK_EDID => load_editor_id(e, this, file),
            CHUNK_OBND => {
                e.vcall(this.addr(), LOAD_BOUNDS_SLOT, &args![file]);
            }
            CHUNK_COED | CHUNK_LVLO => load_leveled_object(e, this, file, LAST_TYPE_4C_OBJECT),
            CHUNK_LVLD => load_chance_none(e, this, file),
            CHUNK_LVLF => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2890,
                    crate::forms::plugin_loading::read_sized_chunk(
                        e,
                        crate::word_as(file),
                        crate::word_as(this.addr().wrapping_add(0x3d)),
                        crate::word_as(0u32)
                    )
                );
            }
            CHUNK_LVLG => load_chance_global(e, this, file),
            _ => {}
        }
        if !typed_call!(
            crate::forms::FAMILY,
            0x0047_26f0,
            crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
        )
        .into_ret()
        .bool()
        {
            break;
        }
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), crate::word_as(0u32))
    );
    true
}

// Typed from 0050bd60
/// Picks an entry of the leveled list at +0x30 (`RET 0x14`): clears `*form` and the 16-bit
/// `*count`; when the chance of none (vtable slot 0x10 of the list, a byte) is above a
/// random number modulo 100 (`00487f50`), nothing. Otherwise walks the entries
/// (`00717e50`, each entry's level the 16-bit word at +6) while their level is at most
/// `level` and, for entries whose form casts to `01183140`, the skill `0040ca30` gives for
/// `004065e0` of its +0xC part is `owner`; the highest level seen (a level above the best
/// one, kept unless `004877e0` says to use all) starts a new run, an equal or lower one
/// lengthens it. Among the run a random one (`00487f50` modulo its length) is taken: its
/// form (+0) and count (+4), and when the form casts to `01187818` and `recurse` is set,
/// the pick of that list instead (recursively, the count multiplied).
#[allow(clippy::too_many_arguments)]
pub fn fn_0050bd60(
    e: &mut Engine,
    this: Ptr,
    owner: u32,
    level: u16,
    form: u32,
    count: u32,
    recurse: u8,
) {
    let list = this.addr() + 0x30;
    e.mem.set_u32(form, 0);
    e.mem.set_u16(count, 0);
    let chance = e.vcall(list, 0x10, &args![]).u8();
    if i32::from(chance) > 0 {
        let roll = typed_call!(
            crate::forms::FAMILY,
            0x0048_7f50,
            crate::forms::leveled_list::random_number(e)
        )
        .into_ret()
        .u32()
            % 100;
        if (roll as i32) < i32::from(chance) {
            return;
        }
    }
    let mut run = 1u32;
    let mut best_level = 0i32;
    let mut best_node = 0u32;
    let mut node = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0071_7e50,
        crate::ai::baseprocess::fn_00717e50(e, crate::word_as(list))
    );
    while node != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(item) == 0 {
            break;
        }
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(item);
        let entry_form = e.mem.u32(entry);
        let cast = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(entry_form),
                crate::word_as(0u32),
                crate::word_as(0x0118_3028u32),
                crate::word_as(0x0118_3140u32),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        let entry_level = i32::from(e.mem.u16(entry + 6));
        if entry_level > i32::from(level) {
            break;
        }
        if cast != 0 {
            let skill = typed_call!(
                crate::magic::FAMILY,
                0x0040_65e0,
                crate::magic::effect_item_list::associated_skill(e, crate::word_as(cast + 0xc))
            )
            .into_ret()
            .u32();
            if typed_call!(
                crate::magic::FAMILY,
                0x0040_ca30,
                crate::magic::fields::return_constant_1(e, crate::word_as(skill))
            )
            .into_ret()
            .u32()
                != owner
            {
                break;
            }
        }
        if entry_level > best_level
            && (best_level == 0
                || !typed_call!(
                    crate::forms::FAMILY,
                    0x0048_77e0,
                    crate::forms::leveled_list::all_levels(e, crate::word_as(list))
                )
                .into_ret()
                .bool())
        {
            run = 1;
            best_node = node;
            best_level = entry_level;
        } else {
            run = run.wrapping_add(1);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    if best_node == 0 {
        return;
    }
    let mut steps = typed_call!(
        crate::forms::FAMILY,
        0x0048_7f50,
        crate::forms::leveled_list::random_number(e)
    )
    .into_ret()
    .u32()
        % run;
    let mut node = best_node;
    while steps != 0 {
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        steps -= 1;
        if node == 0 {
            return;
        }
    }
    let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    let entry = e.mem.u32(item);
    let mut picked = e.mem.u32(entry);
    let mut number = e.mem.u16(entry + 4);
    let entry_form = e.mem.u32(entry);
    let nested = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(entry_form),
            crate::word_as(0u32),
            crate::word_as(0x0118_3028u32),
            crate::word_as(0x0118_7818u32),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    if nested != 0 && recurse != 0 {
        e.with_stack(8, |e, locals| {
            let inner_form = locals.addr();
            let inner_count = inner_form + 4;
            e.mem.set_u32(inner_form, 0);
            e.mem.set_u16(inner_count, 0);
            typed_call!(
                crate::forms::FAMILY,
                0x0050_bd60,
                crate::forms::leveled_picks::fn_0050bd60(
                    e,
                    crate::word_as(Ptr::<()>::new(nested)),
                    crate::word_as(owner),
                    crate::word_as(level),
                    crate::word_as(inner_form),
                    crate::word_as(inner_count),
                    crate::word_as(recurse)
                )
            );
            picked = e.mem.u32(inner_form);
            number = (u32::from(number).wrapping_mul(u32::from(e.mem.u16(inner_count)))) as u16;
        });
    }
    e.mem.set_u32(form, picked);
    e.mem.set_u16(count, number);
}

// Typed from 0050bf90
/// The pick of `0050bd60` (`RET 8`, recursing) cast to `01183060`, or null.
pub fn fn_0050bf90(e: &mut Engine, this: Ptr, owner: u32, level: u16) -> u32 {
    e.with_stack(8, |e, locals| {
        let form = locals.addr();
        let count = form + 4;
        e.mem.set_u32(form, 0);
        e.mem.set_u16(count, 0);
        typed_call!(
            crate::forms::FAMILY,
            0x0050_bd60,
            crate::forms::leveled_picks::fn_0050bd60(
                e,
                crate::word_as(this),
                crate::word_as(owner),
                crate::word_as(level),
                crate::word_as(form),
                crate::word_as(count),
                crate::word_as(1)
            )
        );
        let picked = e.mem.u32(form);
        if picked == 0 {
            return 0;
        }
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(picked),
                crate::word_as(0u32),
                crate::word_as(0x0118_3028u32),
                crate::word_as(0x0118_3060u32),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32()
    })
}

// Typed from 0050c1d0
/// The forms of all six owners (`RET 4`): for each index 0..6, the owner `0040ca10` gives,
/// `actor`'s +0xA4 part's vtable slot 8 for it (the level), the forms `0050c000` gives,
/// each new one (`005f65d0` says whether it is in) added to one form list made on the first
/// (`operator new(8)`, `0096a2d0`); each per-index list is emptied (`00470470`) and deleted
/// (`004702f0` with 1). Answers the form list, or null.
pub fn fn_0050c1d0(e: &mut Engine, this: Ptr, actor: u32) -> u32 {
    let mut result = 0u32;
    e.with_stack(4, |e, local| {
        let entry_word = local.addr();
        let mut index = 0i32;
        while index < 6 {
            let owner = typed_call!(
                crate::magic::FAMILY,
                0x0040_ca10,
                crate::magic::methods::object_get_2(e, crate::word_as(index as u32))
            )
            .into_ret()
            .u32();
            let value = e.vcall(actor + 0xa4, 8, &args![owner]).u32();
            let forms = e
                .inline_helper()
                .call(0x0050_c000, &args![this, index as u32, value as u16])
                .u32();
            let mut node = forms;
            while node != 0 {
                let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let entry = e.mem.u32(item);
                e.mem.set_u32(entry_word, entry);
                if entry != 0 {
                    let mut add = true;
                    if result == 0 {
                        result = new_form_list(e);
                    } else {
                        add = !typed_call!(
                            crate::forms::FAMILY,
                            0x005f_65d0,
                            crate::forms::record_values::get_offset(
                                e,
                                crate::word_as(result),
                                crate::word_as(entry_word)
                            )
                        )
                        .into_ret()
                        .bool();
                    }
                    if add {
                        typed_call!(
                            crate::forms::FAMILY,
                            0x005a_e3d0,
                            crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                                e,
                                crate::word_as(result),
                                crate::word_as(entry_word)
                            )
                        );
                    }
                }
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
            if forms != 0 {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0047_0470,
                    crate::scene::containers::list_clear(e, crate::word_as(forms))
                );
            }
            if forms != 0 {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0047_02f0,
                    crate::scene::containers::list_delete(
                        e,
                        crate::word_as(forms),
                        crate::word_as(1u32)
                    )
                );
            }
            index += 1;
        }
    });
    result
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0050_af60, fn_0050af60(Ptr, Ptr) -> bool),
        entry!(0x0050_b560, fn_0050b560(Ptr, Ptr) -> bool),
        entry!(0x0050_ba30, fn_0050ba30(Ptr, Ptr) -> bool),
        entry!(0x0050_bd60, fn_0050bd60(Ptr, u32, u16, u32, u32, u8)),
        entry!(0x0050_bf90, fn_0050bf90(Ptr, u32, u16) -> u32),
        entry!(0x0050_c1d0, fn_0050c1d0(Ptr, u32) -> u32),
    ]
}
