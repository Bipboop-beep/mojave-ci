//! Model texture overrides, serialization and application to shader properties.
use super::{
    actor_base_data::node_next,
    ammunition::cast_form,
    factions::occupied,
    fields,
    land_records::{compiled_form, remove_head},
    models::{allocate, free},
    record_loaders::{read_sized, size_of_chunk},
    tesform,
    unplaced_members::item,
    FAMILY,
};
use crate::{ai, crt, magic, scripts};
use engine_core::prelude::*;
use engine_core::typed::leaf;
fn first(e: &mut Engine, model: Ptr) -> u32 {
    typed_call!(
        scripts::FAMILY,
        0x0050_0940,
        scripts::run::plus_18(e, model)
    )
}
fn length(e: &mut Engine, entry: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x0044_a670,
        super::debug_string::text_length(e, entry + 8)
    )
}
fn copy(e: &mut Engine, destination: u32, source: u32, size: u32) {
    typed_call!(
        crt::FAMILY,
        0x0040_1460,
        crt::mem::memcpy_wrapper(e, Ptr::new(destination), Ptr::new(source), size)
    );
}
fn swap_count(e: &mut Engine, count: Ptr) {
    if typed_call!(FAMILY, 0x0040_1500, fields::read_byte_order_flag(e)) != 0 {
        typed_call!(
            crt::FAMILY,
            0x0040_1080,
            crt::game_wrappers::swap_word_in_place(e, count, 0u32)
        );
    }
}
fn append_word(e: &mut Engine, cursor: &mut u32, word: u32) {
    e.mem.set_u32(*cursor, word);
    *cursor = cursor.wrapping_add(4);
}
// Typed from 0048a590
pub fn pack(e: &mut Engine, model: Ptr, block: u32, size: u32) -> bool {
    e.mem.set_u32(block, 0);
    e.mem.set_u32(size, 0);
    let mut node = first(e, model);
    if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        return e.mem.u32(block) != 0;
    }
    let mut count = 0u32;
    e.mem.set_u32(size, 4);
    while occupied(e, node) {
        let entry = item(e, node);
        e.mem.set_u32(size, e.mem.u32(size).wrapping_add(4));
        let bytes = length(e, entry);
        e.mem
            .set_u32(size, e.mem.u32(size).wrapping_add(bytes).wrapping_add(8));
        count = count.wrapping_add(1);
        node = node_next(e, node);
    }
    let bytes = e.mem.u32(size);
    let buffer = allocate(e, bytes);
    e.mem.set_u32(block, buffer);
    let mut out = e.mem.u32(block);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), count);
        swap_count(e, slot);
        let value = e.mem.u32(slot.addr());
        append_word(e, &mut out, value);
        let mut node = first(e, model);
        while occupied(e, node) {
            let entry = item(e, node);
            let bytes = length(e, entry);
            // The original swaps the count scratch word again, leaving the name length unchanged.
            swap_count(e, slot);
            append_word(e, &mut out, bytes);
            copy(e, out, entry + 8, bytes);
            out = out.wrapping_add(bytes);
            let texture = e.mem.u32(entry);
            let id = if texture == 0 {
                0
            } else {
                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, texture))
            };
            append_word(e, &mut out, id);
            let index = e.mem.u32(entry + 4);
            append_word(e, &mut out, index);
            node = node_next(e, node);
        }
    });
    e.mem.u32(block) != 0
}
struct Chunk {
    at: u32,
    left: u32,
}
impl Chunk {
    fn take(&mut self, bytes: u32) -> Option<u32> {
        self.left = self.left.checked_sub(bytes)?;
        let start = self.at;
        self.at = self.at.wrapping_add(bytes);
        Some(start)
    }
    fn word(&mut self, e: &Engine) -> Option<u32> {
        Some(e.mem.u32(self.take(4)?))
    }
}
// Typed from 0048a7b0
pub fn unpack(e: &mut Engine, model: Ptr, data: u32, size: u32, version: u32) -> bool {
    if data == 0 || size <= 4 {
        return true;
    }
    let count = e.mem.u32(data);
    let mut input = Chunk {
        at: data + 4,
        left: size - 4,
    };
    e.with_stack(0x10c, |e, name| {
        for _ in 0..count {
            e.mem.set_u8(name.addr(), 0);
            let Some(bytes) = input.word(e).filter(|n| *n < 0x104) else {
                return false;
            };
            let Some(source) = input.take(bytes) else {
                return false;
            };
            copy(e, name.addr(), source, bytes);
            e.mem.set_u8(name.addr() + bytes, 0);
            let Some(texture) = input.word(e) else {
                return false;
            };
            let index = if version < 15 {
                -1
            } else {
                let Some(index) = input.word(e) else {
                    return false;
                };
                i32::from_le_bytes(index.to_le_bytes())
            };
            if e.mem.u8(name.addr()) != 0 && texture != 0 {
                typed_call!(
                    FAMILY,
                    0x0048_ae30,
                    add(e, model, name.addr(), index, texture)
                );
            }
        }
        true
    })
}
// Typed from 0048a990
pub fn load(e: &mut Engine, model: Ptr, file: Ptr) {
    if model.addr() == 0 || file.addr() == 0 {
        return;
    }
    let tag = typed_call!(
        FAMILY,
        0x0047_26b0,
        super::operations::tes_file_get_tes_chunk(e, file)
    );
    match &tag.to_le_bytes() {
        b"MODS" | b"MO2S" | b"MO3S" | b"MO4S" => {
            let size = size_of_chunk(e, file);
            e.with_stack(size.wrapping_add(15) & !15, |e, buf| {
                read_sized(e, file, buf, size);
                let version = typed_call!(
                    magic::FAMILY,
                    0x0040_3570,
                    magic::alchemy_item::form_version(e, Ptr::new(file.addr()))
                );
                typed_call!(
                    FAMILY,
                    0x0048_a7b0,
                    unpack(e, model, buf.addr(), size, u32::from(version))
                );
            });
        }
        _ => {
            if typed_call!(FAMILY, 0x0048_9280, super::models::is_model_chunk(e, tag)) {
                typed_call!(
                    FAMILY,
                    0x0048_92d0,
                    super::models::load_model(e, model, file)
                );
            }
        }
    }
}
// Typed from 0048aa80
pub fn resolve(e: &mut Engine, model: Ptr, owner: Ptr) {
    let mut node = first(e, model);
    let mut previous = 0;
    while occupied(e, node) {
        let entry = item(e, node);
        let slot = e.mem.alloc(4);
        e.mem.set_u32(slot, e.mem.u32(entry));
        let file = typed_call!(
            FAMILY,
            0x0048_4e60,
            tesform::get_file(e, owner.addr(), -1i32)
        );
        let (id, form) = compiled_form(e, Ptr::new(slot), file);
        let texture = cast_form(e, form, 0x0118_7788);
        e.mem.set_u32(entry, texture);
        if texture != 0 {
            previous = node;
            node = node_next(e, node);
        } else {
            let owner_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
            let label = e.vcall(owner.addr(), 0x130, &[]).u32();
            e.call(0x005b_5e40, &args![0x0101_d148u32, id, label, owner_id]);
            if previous == 0 {
                remove_head(e, node);
            } else {
                let key = e.mem.alloc(4);
                e.mem.set_u32(key, entry);
                typed_call!(
                    ai::FAMILY,
                    0x0090_5330,
                    ai::combat_behavior::remove_list_item_by_pointer(
                        e,
                        Ptr::new(previous),
                        Ptr::new(key)
                    )
                );
                e.mem.free(key);
                node = node_next(e, previous);
            }
            free(e, entry);
        }
        e.mem.free(slot);
    }
}
// Typed from 0048ade0
pub fn clear(e: &mut Engine, model: Ptr) {
    let list = model.addr() + 0x18;
    while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        let entry = item(e, list);
        remove_head(e, list);
        free(e, entry);
    }
}
// Typed from 0048ae30
pub fn add(e: &mut Engine, model: Ptr, name: u32, index: i32, texture: u32) {
    if name == 0 || texture == 0 {
        return;
    }
    let mut entry = typed_call!(FAMILY,0x0048_ad70,super::record_values::tes_model_texture_swap_get_tex_swap(e,model,index); inline);
    if entry == 0 {
        let block = allocate(e, 0x88);
        if block != 0 {
            entry = typed_call!(
                FAMILY,
                0x0048_af10,
                super::lifecycle::tesmodeltextureswap_initialize_field_4(e, Ptr::new(block))
            )
            .addr();
        }
        typed_call!(
            crt::FAMILY,
            0x0040_6d30,
            crt::game_wrappers::strcpy_s(
                e,
                Ptr::new(entry.wrapping_add(8)),
                0x80u32,
                Ptr::new(name)
            )
        );
        e.mem.set_i32(entry + 4, index);
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), entry);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005a_e3d0,
                crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                    e,
                    crate::word_as(model.addr() + 0x18),
                    crate::word_as(slot)
                )
            );
        });
    }
    e.mem.set_u32(entry, texture);
}
use crate::{cell_refs, dispatch, distant_terrain, pathing, scene};
fn warnings(e: &mut Engine) -> u32 {
    typed_call!(
        FAMILY,
        0x0046_e8a0,
        super::inventory_updates::tesdatahandler_get_offset(e)
    )
}
fn suppress(e: &mut Engine, state: u8) {
    typed_call!(
        cell_refs::FAMILY,
        0x0043_b2b0,
        cell_refs::methods::message_handler_inc_disable_warning_count(e, state)
    );
}
// Typed from 0048afe0
pub fn apply(e: &mut Engine, model: Ptr, node: u32) {
    if node == 0 {
        return;
    }
    let before = warnings(e);
    suppress(e, 1);
    e.with_stack(16, |e, map| {
        typed_call!(
            FAMILY,
            0x0048_b380,
            super::operations::tesmodeltextureswap_construct(e, map, 0x25u32)
        );
        let mut list = first(e, model);
        while occupied(e, list) {
            let entry = item(e, list);
            list = node_next(e, list);
            let index = e.mem.u32(entry + 4);
            if index == u32::MAX {
                e.call(0x005b_5e40, &args![0x0101_d234u32]);
            } else {
                typed_call!(
                    distant_terrain::FAMILY,
                    0x006f_9a80,
                    distant_terrain::tree_block::set_map_value(
                        e,
                        Ptr::new(map.addr()),
                        index,
                        entry
                    )
                );
            }
        }
        if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, map)) != 0 {
            e.with_stack(4, |e, index| {
                typed_call!(
                    FAMILY,
                    0x0048_b130,
                    visit_swap_node(e, node, map.addr(), index.addr())
                );
            });
            if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, map)) != 0 {
                e.call(0x005b_5e40, &args![0x0101_d20cu32]);
            }
        }
        suppress(e, 0);
        if warnings(e) != before {
            let path = e.vcall(model.addr(), 0x14, &[]).u32();
            e.call(0x005b_5e40, &args![0x0101_d1a8u32, path]);
        }
        typed_call!(
            FAMILY,
            0x0048_b460,
            super::operations::tesmodeltextureswap_destruct(e, map)
        );
    });
}
fn property_kind(e: &mut Engine, property: u32) -> i32 {
    let kind = typed_call!(
        pathing::FAMILY,
        0x0044_1110,
        pathing::location::world_space(e, Ptr::new(property))
    );
    i32::from_le_bytes(kind.to_le_bytes())
}
fn update_shape(e: &mut Engine, node: u32, entry: u32) {
    let texture = e.mem.u32(entry);
    if texture == typed_call!(FAMILY, 0x0059_3220, fields::run_read_global_u32(e)) {
        typed_call!(
            scene::FAMILY,
            0x0045_0f90,
            scene::trees::set_app_culled(e, Ptr::new(node), 1u8)
        );
        return;
    }
    let shader = typed_call!(
        cell_refs::FAMILY,
        0x00a5_9d30,
        cell_refs::scenegraph::get_property(e, node, 3i32)
    );
    if shader == 0 || property_kind(e, shader) < 8 || property_kind(e, shader) > 12 {
        return;
    }
    let texture = e.mem.u32(entry);
    let set = typed_call!(
        FAMILY,
        0x0059_2d20,
        super::component_queries::bgs_texture_set_create_shader_texture_set(e, Ptr::new(texture))
    );
    typed_call!(
        dispatch::FAMILY,
        0x0048_b2f0,
        dispatch::forward::tesmodeltextureswap_forward_to_member(e, Ptr::new(shader), set)
    );
    engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_6ad0, crate::shader::lighting_textures::load_texture_set(e, crate::word_as(shader), crate::word_as(0u32), crate::word_as(0u32)); words shader, 0u32, 0u32);
    e.vcall(shader, 0x108, &[]);
}
// Typed from 0048b130
pub fn visit_swap_node(e: &mut Engine, node: u32, swaps: u32, shape_index: u32) -> bool {
    if node == 0 || swaps == 0 {
        return false;
    }
    let children = e.vcall(node, 12, &[]).u32();
    if children != 0 {
        let count = super::lights::child_count(e, children);
        for index in 0..count {
            let child = super::lights::child_at(e, children, index).addr();
            if child != 0
                && typed_call!(
                    FAMILY,
                    0x0048_b130,
                    visit_swap_node(e, child, swaps, shape_index)
                )
            {
                return true;
            }
        }
        return false;
    }
    if e.vcall(node, 0x18, &[]).u32() == 0 {
        return false;
    }
    let (found, entry) = e.with_stack(4, |e, slot| {
        let index = e.mem.u32(shape_index);
        let ok = typed_call!(
            dispatch::FAMILY,
            0x0085_3130,
            dispatch::refs::map_lookup(e, Ptr::new(swaps), index, Ptr::new(slot.addr()))
        );
        (ok != 0, e.mem.u32(slot.addr()))
    });
    if found && entry != 0 {
        update_shape(e, node, entry);
        let index = e.mem.u32(shape_index);
        typed_call!(
            ai::FAMILY,
            0x0040_5430,
            ai::combat_threat_map::remove_at(e, Ptr::new(swaps), index)
        );
        if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, swaps)) == 0 {
            return true;
        }
    }
    e.mem
        .set_u32(shape_index, e.mem.u32(shape_index).wrapping_add(1));
    false
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0048_a590,pack(Ptr,u32,u32)->bool),
        entry!(0x0048_a7b0,unpack(Ptr,u32,u32,u32)->bool),
        entry!(0x0048_a990, load(Ptr, Ptr)),
        entry!(0x0048_aa80, resolve(Ptr, Ptr)),
        entry!(0x0048_ade0, clear(Ptr)),
        entry!(0x0048_ae30, add(Ptr, u32, i32, u32)),
        entry!(0x0048_afe0, apply(Ptr, u32)),
        entry!(0x0048_b130,visit_swap_node(u32,u32,u32)->bool),
    ]
}
