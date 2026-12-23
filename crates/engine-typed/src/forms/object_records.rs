//! Activator and equipment record components.
use super::{
    caravan_load::component,
    components, fields, form_components, impact_records, inventory_updates, models, operations,
    record_loaders::{read_sized, set_id, size_of_chunk},
    tesform, texture_swaps, FAMILY,
};
use crate::{ai, cell_refs, magic};
use engine_core::prelude::*;
use engine_core::typed::leaf;
fn start(e: &mut Engine, form: Ptr, file: Ptr) {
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
}
pub(super) fn chunks(e: &mut Engine, file: Ptr, mut handle: impl FnMut(&mut Engine, &[u8; 4])) {
    loop {
        let tag = typed_call!(
            FAMILY,
            0x0047_26b0,
            operations::tes_file_get_tes_chunk(e, file)
        );
        if tag == 0 {
            break;
        }
        handle(e, &tag.to_le_bytes());
        if !typed_call!(
            FAMILY,
            0x0047_26f0,
            components::tes_file_next_chunk(e, file)
        ) {
            break;
        }
    }
}
pub(super) fn local_id(e: &mut Engine, file: Ptr) -> u32 {
    let at = e.mem.alloc(4);
    typed_call!(
        FAMILY,
        0x0047_27f0,
        operations::tes_file_get_chunk_data(e, file, Ptr::new(at))
    );
    let id = e.mem.u32(at);
    e.mem.free(at);
    id
}
fn destructible(e: &mut Engine, form: Ptr, file: Ptr, offset: u32) {
    let part = Ptr::new(component(form, offset));
    typed_call!(
        FAMILY,
        0x0047_81e0,
        impact_records::bgs_destructible_object_form_load_chunk(e, part, file)
    );
}
fn full_name(e: &mut Engine, form: Ptr, file: Ptr) {
    typed_call!(
        FAMILY,
        0x0048_7050,
        form_components::load_full_name(e, component(form, 0x30), file.addr())
    );
}
fn script_id(e: &mut Engine, form: Ptr, script: Ptr, id: u32) {
    set_id(e, script, id);
    typed_call!(
        FAMILY,
        0x0048_cd90,
        inventory_updates::tes_scriptable_form_init_item(e, script, form)
    );
}
fn prompt(e: &mut Engine, form: Ptr, file: Ptr) {
    let size = size_of_chunk(e, file);
    if i32::from_le_bytes(size.to_le_bytes()) <= 1 {
        return;
    }
    let buffer = models::allocate(e, size);
    read_sized(e, file, Ptr::new(buffer), size);
    let text = e.mem.alloc(8);
    typed_call!(
        magic::FAMILY,
        0x0040_c0e0,
        magic::lifecycle::construct(e, Ptr::new(text), buffer)
    );
    let first = e.mem.u32(text);
    let second = e.mem.u32(text + 4);
    e.mem.free(text);
    typed_call!(
        FAMILY,
        0x0051_0ea0,
        super::file_records::xato_update_frame_bytes(e, form, first, second)
    );
    models::free(e, buffer);
}

#[derive(Clone, Copy)]
pub(super) struct ObjectLayout {
    pub name: u32,
    pub model: u32,
    pub script: u32,
    pub destructible: u32,
    pub inventory: Option<u32>,
    pub aligned: bool,
}
pub(super) const STANDARD: ObjectLayout = ObjectLayout {
    name: 0x30,
    model: 0x3c,
    script: 0x5c,
    destructible: 0x68,
    inventory: None,
    aligned: false,
};

pub(super) fn load_object_parts(
    e: &mut Engine,
    form: Ptr,
    file: Ptr,
    layout: ObjectLayout,
    mut handle_chunk: impl FnMut(&mut Engine, &[u8; 4]),
) {
    start(e, form, file);
    chunks(e, file, |e, tag| match tag {
        b"EDID" | b"MODS" => {
            let size = size_of_chunk(e, file);
            let read_buffer = |e: &mut Engine, bytes: u32| {
                if tag == b"EDID" {
                    read_sized(e, file, Ptr::new(bytes), 0x200);
                    e.vcall(form.addr(), 0x134, &args![bytes]);
                } else {
                    read_sized(e, file, Ptr::new(bytes), size);
                    let version = typed_call!(
                        magic::FAMILY,
                        0x0040_3570,
                        magic::alchemy_item::form_version(e, Ptr::new(file.addr()))
                    );
                    typed_call!(
                        FAMILY,
                        0x0048_a7b0,
                        texture_swaps::unpack(
                            e,
                            form.byte_add(layout.model),
                            bytes,
                            size,
                            u32::from(version)
                        )
                    );
                }
            };
            if layout.aligned {
                e.with_stack((size.wrapping_add(15) & !15).max(16), |e, buffer| {
                    read_buffer(e, buffer.addr())
                });
            } else {
                let bytes = e.mem.alloc(size);
                read_buffer(e, bytes);
                e.mem.free(bytes);
            }
        }
        b"FULL" => {
            typed_call!(
                FAMILY,
                0x0048_7050,
                form_components::load_full_name(e, component(form, layout.name), file.addr())
            );
        }
        b"OBND" => {
            e.vcall(form.addr(), 0xe0, &args![file]);
        }
        b"DEST" | b"DSTD" => destructible(e, form, file, layout.destructible),
        b"MODL" | b"MODD" | b"MOSD" | b"MODT" => {
            let model = Ptr::new(component(form, layout.model));
            typed_call!(FAMILY, 0x0048_92d0, models::load_model(e, model, file));
        }
        b"SCRI" => {
            let id = item_id(e, file, layout.aligned);
            script_id(e, form, form.byte_add(layout.script), id);
        }
        _ => handle_chunk(e, tag),
    });
}
// Typed from 00510a90
pub fn load_activator(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    load_object_parts(e, form, file, STANDARD, |e, tag| match tag {
        b"INAM" => {
            let id = local_id(e, file);
            typed_call!(
                FAMILY,
                0x004f_ebd0,
                fields::bgstalkingactivator_write_u32_at_7c(e, form, id)
            );
        }
        b"SNAM" => {
            let id = local_id(e, file);
            typed_call!(
                FAMILY,
                0x004f_ebb0,
                fields::bgstalkingactivator_write_u32_at_74(e, form, id)
            );
        }
        b"RNAM" => {
            let id = local_id(e, file);
            typed_call!(
                FAMILY,
                0x004f_b090,
                super::bgs_explosion::set_word_84(e, form, id)
            );
        }
        b"VNAM" => {
            let id = local_id(e, file);
            typed_call!(
                cell_refs::FAMILY,
                0x0044_2a80,
                cell_refs::fields::modelloader_write_u32_at_78(e, form, id)
            );
        }
        b"WNAM" => {
            let id = local_id(e, file);
            typed_call!(
                ai::FAMILY,
                0x008a_c890,
                ai::actor_life_state::set_word_80(e, form, id)
            );
        }
        b"XATO" => prompt(e, form, file),
        _ => {}
    });
    true
}
fn prompt_length(e: &mut Engine, text: Ptr) -> u32 {
    typed_call!(
        magic::FAMILY,
        0x0040_48e0,
        magic::methods::effectitem_query_offset(e, text)
    )
}
fn copy_prompt(e: &mut Engine, form: Ptr, slot: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x0051_10e0,
        super::lifecycle::query_string_copy(e, form, slot)
    )
}
pub(super) fn save_reference(e: &mut Engine, form: Ptr, offset: u32, tag: &[u8; 4]) {
    let target = e.mem.u32(form.addr() + offset);
    if target != 0 {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, target));
        typed_call!(
            FAMILY,
            0x0048_5910,
            tesform::add_chunk_word(e, u32::from_le_bytes(*tag), id)
        );
    }
}
fn save_model_parts(e: &mut Engine, form: Ptr, layout: ObjectLayout) {
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, form.addr()));
    typed_call!(
        FAMILY,
        0x0048_7010,
        super::methods::tes_full_name_save(e, form.byte_add(layout.name))
    );
    typed_call!(
        FAMILY,
        0x0048_a520,
        super::file_records::tes_model_texture_swap_save(
            e,
            form.byte_add(layout.model),
            u32::from_le_bytes(*b"MODL"),
            u32::from_le_bytes(*b"MODT"),
            u32::from_le_bytes(*b"MODS")
        )
    );
}
pub(super) fn save_object_parts(e: &mut Engine, form: Ptr, layout: ObjectLayout) {
    save_model_parts(e, form, layout);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cca0,
        crate::forms::record_loaders::save_script(e, crate::word_as(form.byte_add(layout.script)))
    );
    if let Some(offset) = layout.inventory {
        typed_call!(
            FAMILY,
            0x0048_1b40,
            super::record_values::tes_container_save(e, form.byte_add(offset))
        );
    }
    typed_call!(
        FAMILY,
        0x0047_7f20,
        impact_records::bgs_destructible_object_form_save(
            e,
            Ptr::new(form.addr() + layout.destructible)
        )
    );
}
// Typed from 00510f00
pub fn save_activator(e: &mut Engine, form: Ptr) {
    save_object_parts(e, form, STANDARD);
    for (offset, tag) in [
        (0x74, b"SNAM"),
        (0x78, b"VNAM"),
        (0x7c, b"INAM"),
        (0x80, b"WNAM"),
        (0x84, b"RNAM"),
    ] {
        save_reference(e, form, offset, tag);
    }
    if prompt_length(e, form.byte_add(0x88)) != 0 {
        e.with_stack(16, |e, first| {
            let second = first.byte_add(8);
            let copy = copy_prompt(e, form, first);
            let bytes = prompt_length(e, copy).wrapping_add(1);
            let copy = copy_prompt(e, form, second);
            let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, copy));
            typed_call!(
                FAMILY,
                0x0048_56f0,
                tesform::add_chunk_array(e, u32::from_le_bytes(*b"XATO"), text, bytes)
            );
            for slot in [second, first] {
                typed_call!(
                    magic::FAMILY,
                    0x0040_37d0,
                    magic::lifecycle::destruct(e, slot)
                );
            }
        });
    }
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, form.addr()));
}
fn text(
    e: &mut Engine,
    file: Ptr,
    aligned: bool,
    limit: u32,
    use_text: impl FnOnce(&mut Engine, Ptr),
) {
    let bytes = size_of_chunk(e, file);
    let reserved = if aligned {
        (bytes.wrapping_add(15) & !15).max(16)
    } else {
        bytes
    };
    e.with_stack(reserved, |e, buffer| {
        read_sized(e, file, buffer, limit);
        use_text(e, buffer);
    });
}
use super::creature_load::version;
fn swapped(e: &mut Engine, file: Ptr) -> bool {
    super::record_loaders::convert_endian(e, file)
}
fn biped_data(e: &mut Engine, file: Ptr, data: Ptr, scratch: Option<Ptr>) {
    if version(e, file) < 11 {
        let read = |e: &mut Engine, word: Ptr| {
            read_sized(e, file, word, 4);
            if swapped(e, file) {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0051_2810,
                    crate::dispatch::forward::tesobjectarma_forward_swap_word16(e, word)
                );
            }
            e.mem.u32(word.addr())
        };
        let bits = if let Some(word) = scratch {
            read(e, word)
        } else {
            e.with_stack(4, read)
        };
        e.mem.set_u8(data.addr() + 4, bits.to_le_bytes()[2]);
        e.mem.set_u32(data.addr(), bits & 0xffff);
    } else {
        read_sized(e, file, data, 8);
        if swapped(e, file) {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0050_3210,
                crate::forms::unplaced_a_004::ammo_swap_data(e, crate::word_as(data))
            );
        }
    }
    e.mem
        .set_u8(data.addr() + 4, e.mem.u8(data.addr() + 4) & 0xef);
}
use crate::{crt, dispatch};
pub(super) fn record_kind(e: &mut Engine, file: Ptr) -> u8 {
    typed_call!(
        FAMILY,
        0x0047_2660,
        operations::tes_file_get_tes_form(e, file)
    )
    .to_le_bytes()[0]
}
fn equipment_chunk(
    e: &mut Engine,
    form: Ptr,
    file: Ptr,
    tag: &[u8; 4],
    scratch: Option<Ptr>,
    clothing: bool,
) {
    let aligned = scratch.is_none();
    let shift = if clothing { 8 } else { 0 };
    let base = form.addr();
    let model = match tag {
        b"MOD2" | b"MO2T" | b"MO2S" => 0xbc,
        b"MOD3" | b"MO3T" | b"MO3S" | b"MOSD" => 0x9c,
        b"MOD4" | b"MO4T" | b"MO4S" => 0xdc,
        b"BMCT" => 0x134,
        _ => 0x7c,
    } - shift;
    match tag {
        b"EDID" => text(e, file, aligned, 0x200, |e, name| {
            e.vcall(base, 0x134, &args![name]);
        }),
        b"OBND" => {
            e.vcall(base, 0xe0, &args![file]);
        }
        b"FULL" => full_name(e, form, file),
        b"DEST" | b"DSTD" => destructible(e, form, file, 0x14c - shift),
        b"BMDT" => biped_data(e, file, form.byte_add(0x74 - shift), scratch),
        b"MODL" | b"MOD2" | b"MOD3" | b"MOD4" | b"BMCT" => text(e, file, aligned, 0, |e, name| {
            e.vcall(base + model, 0x18, &args![name]);
        }),
        b"MODT" | b"MO2T" | b"MO3T" | b"MO4T" => {
            typed_call!(
                FAMILY,
                0x0048_93e0,
                components::tes_model_load_model_texture_chunk(e, base + model, file.addr())
            );
        }
        b"MODS" | b"MO2S" | b"MO3S" | b"MO4S" => {
            typed_call!(
                FAMILY,
                0x0048_a990,
                texture_swaps::load(e, form.byte_add(model), file)
            );
        }
        b"MODD" | b"MOSD" => {
            typed_call!(
                FAMILY,
                0x0048_92d0,
                models::load_model(e, form.byte_add(model), file)
            );
        }
        b"ICON" | b"ICO2" => text(e, file, aligned, 0, |e, path| {
            let icon = form.byte_add((if tag == b"ICON" { 0xfc } else { 0x108 }) - shift);
            typed_call!(
                FAMILY,
                0x0048_9100,
                super::lifecycle::tessoundfile_set_sound_file(e, icon, path)
            );
        }),
        b"MICO" | b"MIC2" => text(e, file, aligned, 0, |e, path| {
            let icon = form.byte_add((if tag == b"MICO" { 0x114 } else { 0x124 }) - shift);
            typed_call!(
                dispatch::FAMILY,
                0x0047_a380,
                dispatch::forward::forward_to_member_4(e, icon, path.addr())
            );
        }),
        b"DNAM" => {
            let data = form.byte_add(0x178);
            typed_call!(
                crt::FAMILY,
                0x0040_3d30,
                crt::mem::memset_wrapper(e, data, 0i32, 12u32)
            );
            read_sized(e, file, data, 12);
        }
        _ => {}
    }
    if matches!(tag, b"DATA" | b"DNAM") && swapped(e, file) {
        typed_call!(
            cell_refs::FAMILY,
            0x0053_5aa0,
            cell_refs::tesland::fn_00535aa0(e, base + 0x178)
        );
    }
}
// Typed from 005120a0
pub fn load_addon(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    if record_kind(e, file) != 0x60 {
        return false;
    }
    start(e, form, file);
    chunks(e, file, |e, tag| {
        if tag == b"ETYP" {
            let id = e.with_stack(4, |e, slot| {
                typed_call!(
                    FAMILY,
                    0x0047_27f0,
                    operations::tes_file_get_chunk_data(e, file, slot)
                );
                e.mem.u32(slot.addr())
            });
            set_id(e, form.byte_add(0x154), id);
        } else {
            equipment_chunk(e, form, file, tag, None, false);
        }
    });
    e.call(0x004f_15a0, &args![form, 0x18u32]);
    true
}
fn sound_form(e: &mut Engine, site: u32, id: u32, owner: u32) -> u32 {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        if let Some(replacement) = e.site(site, &[id, owner]) {
            return replacement;
        }
    }
    typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id))
}
// Typed from 00512e60
pub fn init_armor(e: &mut Engine, form: Ptr) {
    let base = form.addr();
    if typed_call!(
        dispatch::FAMILY,
        0x0040_13e0,
        dispatch::form_words::flag_8(e, form)
    ) {
        return;
    }
    if e.mem.u32(base + 0x74) == 0 {
        let name = e.vcall(base, 0x130, &[]).u32();
        e.call(0x005b_5e40, &args![0x0102_a4a0u32, name]);
    }
    typed_call!(
        FAMILY,
        0x0048_cd90,
        inventory_updates::tes_scriptable_form_init_item(e, form.byte_add(0x3c), form)
    );
    typed_call!(
        FAMILY,
        0x0048_3210,
        super::record_streams::tesenchantableform_init_item(e, form.byte_add(0x48), form)
    );
    typed_call!(
        FAMILY,
        0x0047_8be0,
        impact_records::bgs_destructible_object_form_init_item(e, Ptr::new(base + 0x14c), form)
    );
    typed_call!(
        FAMILY,
        0x0048_0750,
        super::file_records::tes_biped_model_form_init_item(e, form.byte_add(0x70), base)
    );
    typed_call!(
        FAMILY,
        0x0047_b8e0,
        super::file_records::bgs_repair_item_list_init_item(e, form.byte_add(0x15c), form)
    );
    typed_call!(
        FAMILY,
        0x0047_4da0,
        super::bgsbipedmodellist::bgs_biped_model_list_init_item(e, form.byte_add(0x164), form)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_b6a0,
        crate::forms::bgspickupputdownsounds::bgs_pickup_putdown_sounds_init_item(
            e,
            crate::word_as(base + 0x16c),
            crate::word_as(form)
        )
    );
    let list = e.mem.u8(base + 0x18c) != 0;
    let sound = e.mem.u32(base + 0x188);
    if list {
        let mut node = sound;
        while node != 0 && super::unplaced_members::item(e, node) != 0 {
            let entry = super::unplaced_members::item(e, node);
            node = super::actor_base_data::node_next(e, node);
            let id = e.mem.u32(entry);
            if id != 0 {
                let resolved = sound_form(e, 0x0051_2faf, id, base);
                e.mem.set_u32(entry, resolved);
            }
        }
    } else if sound != 0 {
        let resolved = sound_form(e, 0x0051_2f3d, sound, base);
        e.mem.set_u32(base + 0x188, resolved);
    }
    typed_call!(FAMILY, 0x0048_4ab0, tesform::set_flag_8(e, base, true));
}
use super::record_loaders::read_id_into;
fn sound_entry(e: &mut Engine, form: Ptr, file: Ptr, slot: Ptr) {
    let at = form.addr() + 0x188;
    if e.mem.u32(at) == 0 {
        let block = models::allocate(e, 8);
        let list = if block == 0 {
            0
        } else {
            typed_call!(
                ai::FAMILY,
                0x0096_a2d0,
                ai::playercharacter_p4::fn_0096a2d0(e, Ptr::new(block))
            )
            .addr()
        };
        e.mem.set_u32(at, list);
    }
    let block = models::allocate(e, 12);
    let entry = if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x0051_3d60,
            super::lifecycle::tesobjectarmo_clear_field_4(e, Ptr::new(block))
        )
        .addr()
    };
    e.mem.set_u32(slot.addr(), entry);
    typed_call!(
        FAMILY,
        0x0048_61f0,
        tesform::load_data(e, form.addr(), file.addr(), entry, 12u16)
    );
    if swapped(e, file) {
        let current = e.mem.u32(slot.addr());
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, current)
        );
    }
    let list = e.mem.u32(at);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005a_e3d0,
        crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
            e,
            crate::word_as(list),
            crate::word_as(slot)
        )
    );
}
fn armor_data(e: &mut Engine, form: Ptr, file: Ptr, small: Ptr) {
    let expected = typed_call!(
        FAMILY,
        0x0048_6620,
        tesform::components_data_size(e, form.addr())
    );
    if size_of_chunk(e, file).wrapping_sub(expected) == 2 {
        typed_call!(
            crt::FAMILY,
            0x0040_3d30,
            crt::mem::memset_wrapper(e, small, 0i32, 2u32)
        );
        typed_call!(
            FAMILY,
            0x0048_61f0,
            tesform::load_data(e, form.addr(), file.addr(), small.addr(), 2u16)
        );
        if swapped(e, file) {
            typed_call!(
                dispatch::FAMILY,
                0x0051_2810,
                dispatch::forward::tesobjectarma_forward_swap_word16(e, small)
            );
        }
        typed_call!(
            crt::FAMILY,
            0x0040_1460,
            crt::mem::memcpy_wrapper(e, form.byte_add(0x178), small, 2u32)
        );
        e.mem.set_u8(form.addr() + 0x180, 0);
    } else {
        typed_call!(
            FAMILY,
            0x0048_61f0,
            tesform::load_data(e, form.addr(), file.addr(), 0u32, 0u16)
        );
    }
    if swapped(e, file) {
        typed_call!(
            cell_refs::FAMILY,
            0x0053_5aa0,
            cell_refs::tesland::fn_00535aa0(e, form.addr() + 0x178)
        );
    }
}
fn enchantment(e: &mut Engine, file: Ptr, word: Ptr, target: Ptr) {
    e.mem.set_u16(word.addr(), 0);
    typed_call!(
        FAMILY,
        0x0047_2840,
        operations::tes_file_get_chunk_data_ov2(e, file, word)
    );
    let amount = e.mem.u16(word.addr());
    typed_call!(
        FAMILY,
        0x0048_3170,
        fields::tesenchantableform_write_u16_at_8(e, target, amount)
    );
}
// Typed from 00512fd0
pub fn load_armor(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    if record_kind(e, file) != 0x18 {
        return false;
    }
    start(e, form, file);
    let base = form.addr();
    e.with_stack(8, |e, word| {
        let small = word.byte_add(4);
        chunks(e, file, |e, tag| match tag {
            b"DATA" => armor_data(e, form, file, small),
            b"SCRI" => {
                let id = read_id_into(e, file, word);
                script_id(e, form, form.byte_add(0x3c), id);
            }
            b"EITM" | b"ENAM" | b"REPL" | b"BIPL" | b"ETYP" | b"YNAM" => {
                let offset = match tag {
                    b"EITM" | b"ENAM" => 0x48,
                    b"REPL" => 0x15c,
                    b"BIPL" => 0x164,
                    b"ETYP" => 0x154,
                    _ => 0x16c,
                };
                let id = read_id_into(e, file, word);
                set_id(e, form.byte_add(offset), id);
            }
            b"ZNAM" => {
                let id = read_id_into(e, file, word);
                typed_call!(
                    cell_refs::FAMILY,
                    0x0040_3550,
                    cell_refs::extra_list::set_next(e, base + 0x16c, id)
                );
            }
            b"ANAM" | b"EAMT" => enchantment(e, file, word, form.byte_add(0x48)),
            b"BNAM" => {
                let list = read_id_into(e, file, word) != 0;
                e.mem.set_u8(base + 0x18c, u8::from(list));
            }
            b"TNAM" if e.mem.u8(base + 0x18c) == 0 => {
                let id = read_id_into(e, file, word);
                e.mem.set_u32(base + 0x188, id);
            }
            b"SNAM" if e.mem.u8(base + 0x18c) != 0 => sound_entry(e, form, file, small),
            _ => equipment_chunk(e, form, file, tag, Some(small), false),
        });
    });
    true
}
fn write_record(e: &mut Engine, record: Ptr, sound: bool) {
    let tag = if sound { b"SNAM" } else { b"DNAM" };
    for before in [true, false] {
        if typed_call!(FAMILY, 0x0040_1500, fields::read_byte_order_flag(e)) != 0 {
            if sound {
                typed_call!(
                    dispatch::FAMILY,
                    0x0048_3710,
                    dispatch::refs::nothing_1(e, record.addr())
                );
            } else {
                typed_call!(
                    cell_refs::FAMILY,
                    0x0053_5aa0,
                    cell_refs::tesland::fn_00535aa0(e, record.addr())
                );
            }
        }
        if before {
            typed_call!(
                FAMILY,
                0x0048_5990,
                tesform::add_chunk_data(e, u32::from_le_bytes(*tag), record.addr(), 12u32)
            );
        }
    }
}
// Typed from 00513d90
pub fn save_armor(e: &mut Engine, form: Ptr) {
    let base = form.addr();
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, base));
    typed_call!(
        FAMILY,
        0x0048_7010,
        super::methods::tes_full_name_save(e, form.byte_add(0x30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cca0,
        crate::forms::record_loaders::save_script(e, crate::word_as(base + 0x3c))
    );
    typed_call!(
        FAMILY,
        0x0047_bd70,
        super::methods::tes_enchantable_form_save(e, form.byte_add(0x48))
    );
    typed_call!(
        FAMILY,
        0x0048_0610,
        super::biped::save_biped(e, form.byte_add(0x70))
    );
    typed_call!(
        FAMILY,
        0x0047_7f20,
        impact_records::bgs_destructible_object_form_save(e, Ptr::new(base + 0x14c))
    );
    typed_call!(
        FAMILY,
        0x0047_b8a0,
        super::methods::bgs_repair_item_list_save(e, form.byte_add(0x15c))
    );
    typed_call!(
        FAMILY,
        0x0047_4d60,
        super::bgsbipedmodellist::bgs_biped_model_list_save(e, form.byte_add(0x164))
    );
    typed_call!(
        FAMILY,
        0x0047_9350,
        super::bgs_equip_type::save(e, base + 0x154)
    );
    typed_call!(
        FAMILY,
        0x0047_b560,
        super::methods::bgs_pickup_putdown_sounds_save(e, form.byte_add(0x16c))
    );
    typed_call!(FAMILY, 0x0048_5e00, tesform::save_data(e, base));
    write_record(e, form.byte_add(0x178), false);
    let list = u32::from(e.mem.u8(base + 0x18c) != 0);
    typed_call!(
        FAMILY,
        0x0048_5910,
        tesform::add_chunk_word(e, u32::from_le_bytes(*b"BNAM"), list)
    );
    if e.mem.u8(base + 0x18c) == 0 {
        save_reference(e, form, 0x188, b"TNAM");
    } else if e.mem.u32(base + 0x188) != 0 {
        let mut node = e.mem.u32(base + 0x188);
        e.with_stack(12, |e, record| {
            while node != 0 && super::unplaced_members::item(e, node) != 0 {
                let entry = super::unplaced_members::item(e, node);
                node = super::actor_base_data::node_next(e, node);
                if entry == 0 || e.mem.u32(entry) == 0 {
                    continue;
                }
                typed_call!(
                    FAMILY,
                    0x0051_3d60,
                    super::lifecycle::tesobjectarmo_clear_field_4(e, record)
                );
                let sound = e.mem.u32(entry);
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
                e.mem.set_u32(record.addr(), id);
                e.mem.set_u8(record.addr() + 4, e.mem.u8(entry + 4));
                e.mem.set_u32(record.addr() + 8, e.mem.u32(entry + 8));
                write_record(e, record, true);
            }
        });
    }
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, base));
}
// Typed from 00515760
pub fn load_clothing(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    if record_kind(e, file) != 0x1a {
        return false;
    }
    start(e, form, file);
    e.with_stack(8, |e, word| {
        chunks(e, file, |e, tag| match tag {
            b"DATA" => {
                typed_call!(
                    FAMILY,
                    0x0048_61f0,
                    tesform::load_data(e, form.addr(), file.addr(), 0u32, 0u16)
                );
            }
            b"DNAM" => {}
            b"SCRI" => {
                let id = read_id_into(e, file, word);
                script_id(e, form, form.byte_add(0x3c), id);
            }
            b"EITM" | b"ENAM" | b"ETYP" => {
                let offset = if tag == b"ETYP" { 0x14c } else { 0x48 };
                let id = read_id_into(e, file, word);
                set_id(e, form.byte_add(offset), id);
            }
            b"ANAM" | b"EAMT" => enchantment(e, file, word, form.byte_add(0x48)),
            _ => equipment_chunk(e, form, file, tag, Some(word.byte_add(4)), true),
        });
    });
    true
}
// Typed from 00514930
pub fn load_book(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    if record_kind(e, file) != 0x19 {
        return false;
    }
    start(e, form, file);
    e.with_stack(4, |e, word| {
        chunks(e, file, |e, tag| match tag {
            b"EDID" => text(e, file, false, 0x200, |e, name| {
                e.vcall(form.addr(), 0x134, &args![name]);
            }),
            b"OBND" => {
                e.vcall(form.addr(), 0xe0, &args![file]);
            }
            b"FULL" => full_name(e, form, file),
            b"MODL" | b"MODD" | b"MOSD" | b"MODT" => {
                let model = Ptr::new(component(form, 0x3c));
                typed_call!(FAMILY, 0x0048_92d0, models::load_model(e, model, file));
            }
            b"MODS" => {
                let size = size_of_chunk(e, file);
                e.with_stack(size, |e, buffer| {
                    read_sized(e, file, buffer, size);
                    let version = u32::from(version(e, file));
                    typed_call!(
                        FAMILY,
                        0x0048_a7b0,
                        texture_swaps::unpack(e, form.byte_add(0x3c), buffer.addr(), size, version)
                    );
                });
            }
            b"ICON" => {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_e3d0,
                    crate::forms::record_loaders::load_texture(
                        e,
                        crate::word_as(component(form, 0x5c)),
                        crate::word_as(file)
                    )
                );
            }
            b"MICO" => {
                typed_call!(
                    FAMILY,
                    0x0047_a290,
                    super::lifecycle::bgsmessageicon_load_texture_chunk(
                        e,
                        Ptr::new(component(form, 0xa4)),
                        file
                    )
                );
            }
            b"SCRI" => {
                let id = read_id_into(e, file, word);
                script_id(e, form, form.byte_add(0x68), id);
            }
            b"ENAM" | b"EITM" | b"YNAM" => {
                let id = read_id_into(e, file, word);
                set_id(
                    e,
                    form.byte_add(if tag == b"YNAM" { 0xb4 } else { 0x74 }),
                    id,
                );
            }
            b"ZNAM" => {
                let id = read_id_into(e, file, word);
                typed_call!(
                    cell_refs::FAMILY,
                    0x0040_3550,
                    cell_refs::extra_list::set_next(e, form.addr() + 0xb4, id)
                );
            }
            b"ANAM" | b"EAMT" => enchantment(e, file, word, form.byte_add(0x74)),
            b"DESC" => {
                typed_call!(
                    FAMILY,
                    0x0048_2d50,
                    super::methods::tes_description_load_description_data(
                        e,
                        Ptr::new(component(form, 0x94)),
                        file
                    )
                );
            }
            b"DEST" | b"DSTD" => destructible(e, form, file, 0x9c),
            b"DATA" => {
                typed_call!(
                    FAMILY,
                    0x0048_61f0,
                    tesform::load_data(e, form.addr(), file.addr(), form.addr() + 0xc0, 2u16)
                );
            }
            _ => {}
        })
    });
    true
}
fn item_id(e: &mut Engine, file: Ptr, aligned: bool) -> u32 {
    if aligned {
        e.with_stack(4, |e, slot| read_id_into(e, file, slot))
    } else {
        local_id(e, file)
    }
}
fn item_parts(e: &mut Engine, form: Ptr, file: Ptr, modification: bool) -> bool {
    let (destructible, icon, sounds) = if modification {
        (0x8c, 0x94, 0xa4)
    } else {
        (0x84, 0x8c, 0x9c)
    };
    let layout = ObjectLayout {
        script: 0x68,
        destructible,
        aligned: modification,
        ..STANDARD
    };
    load_object_parts(e, form, file, layout, |e, tag| match tag {
        b"ICON" => {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_e3d0,
                crate::forms::record_loaders::load_texture(
                    e,
                    crate::word_as(component(form, 0x5c)),
                    crate::word_as(file)
                )
            );
        }
        b"MICO" => {
            typed_call!(
                FAMILY,
                0x0047_a290,
                super::lifecycle::bgsmessageicon_load_texture_chunk(
                    e,
                    Ptr::new(component(form, icon)),
                    file
                )
            );
        }
        b"DATA" => {
            typed_call!(
                FAMILY,
                0x0048_61f0,
                tesform::load_data(e, form.addr(), file.addr(), 0u32, 0u16)
            );
        }
        b"DESC" if modification => {
            typed_call!(
                FAMILY,
                0x0048_2d50,
                super::methods::tes_description_load_description_data(
                    e,
                    Ptr::new(component(form, 0x74)),
                    file
                )
            );
        }
        b"YNAM" => {
            let id = item_id(e, file, modification);
            set_id(e, form.byte_add(sounds), id);
        }
        b"ZNAM" => {
            let id = item_id(e, file, modification);
            typed_call!(
                cell_refs::FAMILY,
                0x0040_3550,
                cell_refs::extra_list::set_next(e, form.addr() + sounds, id)
            );
        }
        b"RNAM" if !modification => {
            let id = local_id(e, file);
            typed_call!(
                ai::FAMILY,
                0x009d_b930,
                ai::actor_mover::set_retry_count(e, form.addr(), id)
            );
        }
        _ => {}
    });
    true
}
// Typed from 0051a030
pub fn load_item_mod(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    item_parts(e, form, file, true)
}
// Typed from 0051aaa0
pub fn load_misc_item(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    item_parts(e, form, file, false)
}
// Typed from 0051ae80
pub fn save_misc_item(e: &mut Engine, form: Ptr) {
    save_model_parts(e, form, STANDARD);
    typed_call!(
        FAMILY,
        0x0048_e370,
        super::methods::tes_texture_save(e, form.byte_add(0x5c), u32::from_le_bytes(*b"ICON"))
    );
    typed_call!(
        FAMILY,
        0x0047_a240,
        super::methods::bgs_message_icon_save(e, form.byte_add(0x8c), u32::from_le_bytes(*b"MICO"))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cca0,
        crate::forms::record_loaders::save_script(e, crate::word_as(form.byte_add(0x68)))
    );
    typed_call!(
        FAMILY,
        0x0047_7f20,
        impact_records::bgs_destructible_object_form_save(e, Ptr::new(form.addr() + 0x84))
    );
    typed_call!(
        FAMILY,
        0x0047_b560,
        super::methods::bgs_pickup_putdown_sounds_save(e, form.byte_add(0x9c))
    );
    typed_call!(FAMILY, 0x0048_5e00, tesform::save_data(e, form.addr()));
    save_reference(e, form, 0xa8, b"RNAM");
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, form.addr()));
}
// Typed from 0048b5c0
pub fn save_produce(e: &mut Engine, produce: Ptr) {
    save_reference(e, produce, 4, b"PFIG");
    typed_call!(
        FAMILY,
        0x0048_56f0,
        tesform::add_chunk_array(e, u32::from_le_bytes(*b"PFPC"), produce.addr() + 8, 4u32)
    );
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0051_a030,load_item_mod(Ptr,Ptr)->bool),
        entry!(0x0051_aaa0,load_misc_item(Ptr,Ptr)->bool),
        entry!(0x0051_ae80, save_misc_item(Ptr)),
        entry!(0x0048_b5c0, save_produce(Ptr)),
        entry!(0x0051_0a90,load_activator(Ptr,Ptr)->bool),
        entry!(0x0051_0f00, save_activator(Ptr)),
        entry!(0x0051_20a0,load_addon(Ptr,Ptr)->bool),
        entry!(0x0051_2e60, init_armor(Ptr)),
        entry!(0x0051_2fd0,load_armor(Ptr,Ptr)->bool),
        entry!(0x0051_3d90, save_armor(Ptr)),
        entry!(0x0051_4930,load_book(Ptr,Ptr)->bool),
        entry!(0x0051_5760,load_clothing(Ptr,Ptr)->bool),
    ]
}
