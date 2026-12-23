//! NiBSBoneLODController stores a set of node links per level. Unlike NiBoneLODController,
//! it keeps null links for bones missing from the clone map and has no skin arrays.
use super::{
    bone_lod::{
        array_item, flag_bones, free_bones, link_bones, new_set, set_item, ARRAY_SIZE, BONE_ARRAY,
        BONE_ARRAY_VTABLE, LOD, NUM_LODS, SET_USED, SMALL_ALLOCATE, SMALL_ALLOCATOR, SMALL_FREE,
        STREAM_SAVE_LINK_SLOT, TARGET,
    },
    frustum_fov::is_kind_of,
    sequence_map, FAMILY,
};
use crate::{
    anim_keys, cell_refs, crt, dispatch, misc_arrays,
    nimain::{
        self,
        helpers::{ni_alloc, ni_free, ni_new, viewer_class_name, viewer_i32_word, viewer_u32},
        time_controller,
    },
    save, scene,
};
use engine_core::prelude::*;

const VTABLE: u32 = 0x010c_29cc;
const ARRAY_BASE_VTABLE: u32 = 0x0109_a2a4;
const NODE_MAP: u32 = 0x0109_a284;
const LOD_MAP: u32 = 0x0103_0f8c;

// Typed from 00a54060
pub fn construct_map(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    let map = this.addr();
    e.mem.set_u32(map + 4, buckets);
    e.mem.set_u32(map, 0x0109_a264);
    e.mem.set_u32(map + 12, 0);
    let data = ni_alloc(e, buckets.wrapping_mul(4));
    let bytes = e.mem.u32(map + 4).wrapping_mul(4);
    e.mem.set_u32(map + 8, data);
    typed_call!(
        crt::FAMILY,
        0x00ec_61c0,
        crt::mem::memset(e, data, 0, bytes)
    );
    this
}

// Typed from 00a54110
pub fn construct_set(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    let block = if count == 0 {
        0
    } else {
        ni_alloc(e, count.wrapping_mul(4))
    };
    e.mem.set_u32(this.addr() + 4, count);
    e.mem.set_u32(this.addr(), block);
    e.mem.set_u32(this.addr() + SET_USED, 0);
    this
}

// Typed from 00a54160
pub fn delete_array(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let buffer = e.mem.u32(this.addr() + 4);
    e.mem.set_u32(this.addr(), ARRAY_BASE_VTABLE);
    ni_free(e, buffer);
    crate::shader::program_factory::free_mm_if_deleting(e, this, flags)
}

// Typed from 00a54190
pub fn construct_array(e: &mut Engine, this: Ptr, capacity: u16, grow: u16) -> Ptr {
    let array = this.addr();
    e.mem.set_u16(array + 14, grow);
    e.mem.set_u32(array, ARRAY_BASE_VTABLE);
    e.mem.set_u16(array + 8, capacity);
    e.mem.set_u16(array + ARRAY_SIZE, 0);
    e.mem.set_u16(array + 12, 0);
    let block = if capacity == 0 {
        0
    } else {
        ni_alloc(e, u32::from(capacity) * 4)
    };
    e.mem.set_u32(array + 4, block);
    this
}

// Typed from 00a543b0
pub fn append_node(e: &mut Engine, this: Ptr, element: Ptr) {
    let set = this.addr();
    let capacity = e.mem.u32(set + 4);
    if e.mem.u32(set + SET_USED) == capacity {
        let size = if capacity == 0 {
            1
        } else {
            capacity.wrapping_mul(2)
        };
        typed_call!(
            misc_arrays::FAMILY,
            0x00a3_11e0,
            misc_arrays::arrays::resize_word_set(e, set, size)
        );
    }
    let count = e.mem.u32(set + SET_USED);
    let base = e.mem.u32(set);
    let node = e.mem.u32(element.addr());
    e.mem
        .set_u32(base.wrapping_add(count.wrapping_mul(4)), node);
    e.mem.set_u32(set + SET_USED, count.wrapping_add(1));
}

fn push_node(e: &mut Engine, set: u32, value: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        typed_call!(FAMILY, 0x00a5_43b0, append_node(e, Ptr::new(set), slot));
    });
}

// Typed from 00c52880
pub fn clear(e: &mut Engine, this: Ptr) {
    free_bones(e, this.addr());
}

// Typed from 00c52960
pub fn set_bone_lod(e: &mut Engine, this: Ptr, lod: i32) -> bool {
    let object = this.addr();
    if e.mem.u32(object + NUM_LODS) == 0 || e.mem.u32(object + LOD) == lod as u32 {
        return false;
    }
    if lod != -1 && (lod < 0 || lod as u32 >= e.mem.u32(object + NUM_LODS)) {
        return false;
    }
    flag_bones(e, object, lod, true);
    e.mem.set_u32(object + LOD, lod as u32);
    true
}

// Typed from 00c53d70
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        nimain::FAMILY,
        0x00a6_d220,
        time_controller::construct(e, this.cast())
    );
    e.mem.set_u32(this.addr(), VTABLE);
    e.mem.set_u32(this.addr() + LOD, u32::MAX);
    e.mem.set_u32(this.addr() + NUM_LODS, 0);
    let array = this.addr() + BONE_ARRAY;
    typed_call!(
        FAMILY,
        0x00a5_4190,
        construct_array(e, Ptr::new(array), 0, 1)
    );
    e.mem.set_u32(array, BONE_ARRAY_VTABLE);
    this
}

// Typed from 00c53e40
pub fn destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    typed_call!(FAMILY, 0x00c5_2880, clear(e, this));
    e.mem.set_u32(this.addr() + BONE_ARRAY, ARRAY_BASE_VTABLE);
    let storage = e.mem.u32(this.addr() + BONE_ARRAY + 4);
    ni_free(e, storage);
    typed_call!(
        nimain::FAMILY,
        0x00a6_d290,
        time_controller::destruct(e, this.cast())
    );
}

fn allocate_controller(e: &mut Engine) -> Ptr {
    let block = ni_new(e, 0x4c);
    if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x00c5_3d70, construct(e, Ptr::new(block)))
    }
}

// Typed from 00c537f0
pub fn create(e: &mut Engine) -> Ptr {
    allocate_controller(e)
}

// Typed from 00c53360
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let target = allocate_controller(e);
    typed_call!(FAMILY, 0x00c5_33f0, copy_members(e, this, target, cloning));
    target
}

// Typed from 00c533f0
pub fn copy_members(e: &mut Engine, this: Ptr, target: Ptr, cloning: Ptr) {
    typed_call!(
        nimain::FAMILY,
        0x00a6_cfe0,
        time_controller::copy_members(e, this.cast(), target.cast(), cloning)
    );
    for offset in [LOD, NUM_LODS] {
        e.mem
            .set_u32(target.addr() + offset, e.mem.u32(this.addr() + offset));
    }
}

// Typed from 00c53ed0
pub fn accepts_target(e: &mut Engine, this: Ptr) -> bool {
    let target = e.mem.u32(this.addr() + TARGET);
    target != 0 && e.vcall(target, 0xc, &args![]).u32() != 0
}

fn assign_set(e: &mut Engine, array: Ptr, index: u32, set: u32) {
    if index >= u32::from(e.mem.u16(array.addr() + 8)) {
        let grow = u32::from(e.mem.u16(array.addr() + 14));
        typed_call!(
            nimain::FAMILY,
            0x00a9_0180,
            nimain::old_screen_space::element_array_set_size(e, array, grow.wrapping_add(index))
        );
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), set);
        typed_call!(
            scene::FAMILY,
            0x00ba_3aa0,
            scene::frame::texture_array_set_at(e, array, index, slot)
        );
    });
}

fn reapply_level(e: &mut Engine, this: Ptr) {
    let lod = e.mem.i32(this.addr() + LOD);
    e.mem.set_u32(this.addr() + LOD, u32::MAX);
    typed_call!(FAMILY, 0x00c5_2960, set_bone_lod(e, this, lod));
}

// Typed from 00c53430
pub fn process_clone(e: &mut Engine, this: Ptr, cloning: Ptr) {
    typed_call!(
        nimain::FAMILY,
        0x00a6_d0c0,
        time_controller::process_clone(e, this.cast(), cloning)
    );
    let clone = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        let map = e.mem.u32(cloning.addr());
        typed_call!(
            FAMILY,
            0x00a5_3c30,
            sequence_map::pointer_map_get_at(e, Ptr::new(map), this.addr(), slot)
        );
        e.mem.u32(slot.addr())
    });
    let mut index = 0;
    while index < u32::from(e.mem.u16(this.addr() + BONE_ARRAY + ARRAY_SIZE)) {
        let set = array_item(e, this.addr() + BONE_ARRAY, index);
        let copy = if set == 0 { 0 } else { new_set(e) };
        assign_set(e, Ptr::new(clone.wrapping_add(BONE_ARRAY)), index, copy);
        if set != 0 {
            let mut i = 0;
            while i < e.mem.u32(set + SET_USED) {
                let node = set_item(e, set, i);
                let mapped = if node == 0 {
                    0
                } else {
                    e.with_stack(4, |e, slot| {
                        e.mem.set_u32(slot.addr(), 0);
                        let map = e.mem.u32(cloning.addr());
                        if typed_call!(
                            FAMILY,
                            0x00a5_3c30,
                            sequence_map::pointer_map_get_at(e, Ptr::new(map), node, slot)
                        ) {
                            e.mem.u32(slot.addr())
                        } else {
                            0
                        }
                    })
                };
                push_node(e, copy, mapped);
                i += 1;
            }
        }
        index += 1;
    }
    reapply_level(e, Ptr::new(clone));
}

// Typed from 00c536a0
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        nimain::FAMILY,
        0x00a6_d0f0,
        time_controller::register_streamables(e, this.cast(), stream)
    )
}

fn save_count(e: &mut Engine, stream: Ptr, address: u32) {
    typed_call!(
        cell_refs::FAMILY,
        0x0044_adf0,
        cell_refs::lifecycle::ni_stream_save_binary_u32(e, stream, Ptr::new(address))
    );
}

// Typed from 00c536d0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        nimain::FAMILY,
        0x00a6_d730,
        time_controller::save_binary(e, this.cast(), stream)
    );
    typed_call!(
        anim_keys::FAMILY,
        0x00a3_da50,
        anim_keys::key_ops::stream_write_u32(e, stream, Ptr::new(this.addr() + LOD))
    );
    save_count(e, stream, this.addr() + NUM_LODS);
    let bones = this.addr() + BONE_ARRAY;
    e.with_stack(12, |e, frame| {
        let size = frame.addr();
        e.mem
            .set_u32(size, u32::from(e.mem.u16(bones + ARRAY_SIZE)));
        save_count(e, stream, size);
        let mut index = 0;
        while index < u32::from(e.mem.u16(bones + ARRAY_SIZE)) {
            let set = array_item(e, bones, index);
            if set == 0 {
                e.mem.set_u32(size + 8, 0);
                typed_call!(
                    anim_keys::FAMILY,
                    0x00a3_da50,
                    anim_keys::key_ops::stream_write_u32(e, stream, Ptr::new(size + 8))
                );
            } else {
                e.mem.set_u32(size + 4, e.mem.u32(set + SET_USED));
                save_count(e, stream, size + 4);
                let mut i = 0;
                while i < e.mem.u32(set + SET_USED) {
                    let node = set_item(e, set, i);
                    e.vcall(stream.addr(), STREAM_SAVE_LINK_SLOT, &args![node]);
                    i += 1;
                }
            }
            index += 1;
        }
    });
}

fn read_count(e: &mut Engine, stream: Ptr, address: u32) {
    typed_call!(
        anim_keys::FAMILY,
        0x00a2_6df0,
        anim_keys::key_ops::stream_read_u32(e, stream, Ptr::new(address))
    );
}

// Typed from 00c53870
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        nimain::FAMILY,
        0x00a6_d5e0,
        time_controller::load_binary(e, this.cast(), stream)
    );
    read_count(e, stream, this.addr() + LOD);
    read_count(e, stream, this.addr() + NUM_LODS);
    e.with_stack(8, |e, counts| {
        let sets = counts.addr();
        let nodes = sets + 4;
        e.mem.set_u32(sets, 0);
        read_count(e, stream, sets);
        let mut index = 0;
        while index < e.mem.u32(sets) {
            let set = new_set(e);
            assign_set(e, Ptr::new(this.addr() + BONE_ARRAY), index, set);
            e.mem.set_u32(nodes, 0);
            read_count(e, stream, nodes);
            let mut item = 0;
            while item < e.mem.u32(nodes) {
                push_node(e, set, this.addr());
                engine_core::typed_call!(
                    crate::nimain::FAMILY,
                    0x00a6_45b0,
                    crate::nimain::stream::read_link_id(e, stream.cast())
                );
                item += 1;
            }
            index += 1;
        }
    });
}

// Typed from 00c53a10
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        nimain::FAMILY,
        0x00a6_d500,
        time_controller::link_object(e, this.cast(), stream)
    );
    link_bones(e, this.addr(), stream);
}

// Typed from 00c53ab0
pub fn post_link(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        scene::FAMILY,
        0x00a8_9af0,
        scene::helpers::nothing(e, this, stream.addr())
    );
    reapply_level(e, this);
}

// Typed from 00c53af0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        nimain::FAMILY,
        0x00a6_cc80,
        time_controller::is_equal(e, this.cast(), other.cast())
    ) {
        return false;
    }
    let a = this.addr();
    let b = other.addr();
    if e.mem.u32(a + LOD) != e.mem.u32(b + LOD)
        || e.mem.u32(a + NUM_LODS) != e.mem.u32(b + NUM_LODS)
        || e.mem.u16(a + BONE_ARRAY + ARRAY_SIZE) != e.mem.u16(b + BONE_ARRAY + ARRAY_SIZE)
    {
        return false;
    }
    let mut index = 0;
    while index < u32::from(e.mem.u16(a + BONE_ARRAY + ARRAY_SIZE)) {
        let left = array_item(e, a + BONE_ARRAY, index);
        let right = array_item(e, b + BONE_ARRAY, index);
        if (left == 0) != (right == 0) {
            return false;
        }
        if left != 0 {
            if e.mem.u32(left + SET_USED) != e.mem.u32(right + SET_USED) {
                return false;
            }
            let mut i = 0;
            while i < e.mem.u32(left + SET_USED) {
                let node = set_item(e, left, i);
                let other_node = set_item(e, right, i);
                if !e.vcall(node, 0x5c, &args![other_node]).bool() {
                    return false;
                }
                i += 1;
            }
        }
        index += 1;
    }
    true
}

// Typed from 00c53cf0
pub fn has_bone(e: &mut Engine, this: Ptr) -> bool {
    let bones = this.addr() + BONE_ARRAY;
    let mut index = 0;
    while index < u32::from(e.mem.u16(bones + ARRAY_SIZE)) {
        let set = array_item(e, bones, index);
        if set != 0 {
            let mut i = 0;
            while i < e.mem.u32(set + SET_USED) {
                if set_item(e, set, i) != 0 {
                    return true;
                }
                i += 1;
            }
        }
        index += 1;
    }
    false
}

// Typed from 00c53c50
pub fn viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let append = |e: &mut Engine, text: u32| {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), text);
            typed_call!(
                crate::ai::FAMILY,
                0x0096_a610,
                crate::ai::playercharacter_p4::fn_0096a610(e, strings, slot.addr())
            );
        })
    };
    let name = e.mem.u32(0x0120_31b8);
    let text = viewer_class_name(e, Ptr::new(name));
    append(e, text);
    let lod = e.mem.u32(this.addr() + LOD);
    let text = viewer_i32_word(e, 0x0109_a394, lod);
    append(e, text);
    let count = e.mem.u32(this.addr() + NUM_LODS);
    let text = viewer_u32(e, 0x0109_a388, count);
    append(e, text);
}

fn first_entry(e: &Engine, map: Ptr) -> u32 {
    let mut bucket = 0;
    while bucket < e.mem.u32(map.addr() + 4) {
        let table = e.mem.u32(map.addr() + 8);
        let item = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
        if item != 0 {
            return item;
        }
        bucket += 1;
    }
    0
}

fn tagged_text(e: &mut Engine, node: u32, tag: u32) -> Option<u32> {
    let mut index = 0;
    while index < u32::from(e.mem.u16(node + 0x14)) {
        let extras = e.mem.u32(node + 0x10);
        let extra = e.mem.u32(extras.wrapping_add((index & 0xffff) * 4));
        if is_kind_of(e, extra, 0x011f_4a38) {
            let text = e.mem.u32(extra.wrapping_add(12));
            if text != 0
                && (engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_7750,
                    crate::crt::unplaced_b_g5::strstr(e, crate::word_as(text), crate::word_as(tag))
                ))
                .addr()
                    != 0
            {
                return Some(text);
            }
        }
        index += 1;
    }
    None
}

fn visit_children(e: &mut Engine, node: u32, visit: impl Fn(&mut Engine, Ptr)) {
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(node + 0xa6)) {
        let base = e.mem.u32(node + 0xa0);
        let child = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
        if child != 0 && e.vcall(child, 0xc, &args![]).u32() != 0 {
            visit(e, Ptr::new(child));
        }
        index += 1;
    }
}

// Typed from 00c52c30
pub fn collect_roots(e: &mut Engine, node: Ptr, set: Ptr) {
    if tagged_text(e, node.addr(), 0x010c_2998).is_some() {
        push_node(e, set.addr(), node.addr());
        return;
    }
    visit_children(e, node.addr(), |e, child| {
        typed_call!(FAMILY, 0x00c5_2c30, collect_roots(e, child, set));
    });
}

// Typed from 00c52a80
pub fn attach(e: &mut Engine, root: Ptr) -> bool {
    e.with_stack(12, |e, roots| {
        for offset in [0, 4, SET_USED] {
            e.mem.set_u32(roots.addr() + offset, 0);
        }
        typed_call!(FAMILY, 0x00c5_2c30, collect_roots(e, root, roots));
        let mut success = e.mem.u32(roots.addr() + SET_USED) != 0;
        let mut index = 0;
        while success && index < e.mem.u32(roots.addr() + SET_USED) {
            let node = set_item(e, roots.addr(), index);
            let controller = allocate_controller(e);
            e.vcall(controller.addr(), 0x98, &args![node]);
            success = typed_call!(
                FAMILY,
                0x00c5_2d80,
                initialize(e, controller, Ptr::new(node))
            );
            if success {
                typed_call!(FAMILY, 0x00c5_2960, set_bone_lod(e, controller, 0));
            } else {
                typed_call!(
                    nimain::FAMILY,
                    0x00a5_c480,
                    nimain::object_net::remove_controller(e, Ptr::new(node), controller)
                );
            }
            index += 1;
        }
        let storage = e.mem.u32(roots.addr());
        ni_free(e, storage);
        success
    })
}

fn token(e: &mut Engine, text: Ptr, context: Ptr) -> Ptr {
    typed_call!(
        crt::FAMILY,
        0x00ec_c5f8,
        crt::stdio_b::strtok_s(e, text, Ptr::new(0x0109_a2b8), context)
    )
}

fn record_lod(e: &mut Engine, map: Ptr, node: u32, lod: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x00b5_7ea0,
        dispatch::object_callbacks::set_at_initialize_slot(e, map, node, lod)
    );
}

// Typed from 00c53030
pub fn map_bones(e: &mut Engine, this: Ptr, node: Ptr, nodes: Ptr, lods: Ptr) {
    if let Some(text) = tagged_text(e, node.addr(), 0x010c_29b8) {
        let size =
            typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, text)).wrapping_add(1);
        let copy = e.call(SMALL_ALLOCATE, &args![SMALL_ALLOCATOR, size]).u32();
        typed_call!(
            crt::FAMILY,
            0x00ec_65a6,
            crt::string_b::strcpy_s(e, Ptr::new(copy), size, Ptr::new(text))
        );
        e.with_stack(4, |e, context| {
            for (start, expected) in [(copy, 0x010c_29ac), (0, 0x0109_a2b0)] {
                let field = token(e, Ptr::new(start), context);
                if field.addr() == 0
                    || typed_call!(
                        crt::FAMILY,
                        0x00ec_6da0,
                        crt::string::strcmp(e, field.addr(), expected)
                    ) != 0
                {
                    return;
                }
            }
            let number = token(e, Ptr::NULL, context);
            if number.addr() != 0 {
                let lod = typed_call!(crt::FAMILY, 0x00ec_a6d3, crt::str2::atol(e, number)) as u32;
                record_lod(e, nodes, node.addr(), lod);
                typed_call!(
                    save::FAMILY,
                    0x0084_d310,
                    save::global_data::fn_0084d310(e, lods, lod, 1)
                );
            }
        });
        e.call(SMALL_FREE, &args![SMALL_ALLOCATOR, copy]);
    }
    visit_children(e, node.addr(), |e, child| {
        typed_call!(FAMILY, 0x00c5_3030, map_bones(e, this, child, nodes, lods));
    });
}

// Typed from 00c53280
pub fn propagate(e: &mut Engine, this: Ptr, node: Ptr, nodes: Ptr, lod: Ptr) {
    let inherited = e.mem.u32(lod.addr());
    visit_children(e, node.addr(), |e, child| {
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), inherited);
            typed_call!(FAMILY, 0x00c5_3280, propagate(e, this, child, nodes, local));
            let found = e.mem.u32(local.addr());
            if found > e.mem.u32(lod.addr()) {
                e.mem.set_u32(lod.addr(), found);
            }
        });
    });
    e.with_stack(4, |e, mapped| {
        if typed_call!(
            FAMILY,
            0x00a5_3c30,
            sequence_map::pointer_map_get_at(e, nodes.cast(), node.addr(), mapped)
        ) {
            let level = e.mem.u32(mapped.addr());
            if level > e.mem.u32(lod.addr()) {
                e.mem.set_u32(lod.addr(), level);
            }
        } else {
            let level = e.mem.u32(lod.addr());
            record_lod(e, nodes, node.addr(), level);
        }
    });
}

// Typed from 00c52d80
pub fn initialize(e: &mut Engine, this: Ptr, root: Ptr) -> bool {
    typed_call!(FAMILY, 0x00c5_2880, clear(e, this));
    e.with_stack(0x40, |e, nodes| {
        let base = nodes.addr();
        let lods = Ptr::new(base + 0x10);
        let position = base + 0x20;
        let key = base + 0x24;
        let value = base + 0x28;
        let node = base + 0x2c;
        let node_lod = base + 0x30;
        let slot = base + 0x34;
        let highest = base + 0x38;
        typed_call!(FAMILY, 0x00a5_4060, construct_map(e, nodes, 0x25));
        e.mem.set_u32(base, NODE_MAP);
        typed_call!(
            cell_refs::FAMILY,
            0x0057_c960,
            cell_refs::reference_streams::tesobjectrefr_construct_2(e, lods, 0x25)
        );
        e.mem.set_u32(lods.addr(), LOD_MAP);
        typed_call!(FAMILY, 0x00c5_3030, map_bones(e, this, root, nodes, lods));
        let mut max = 0u32;
        e.mem.set_u32(position, first_entry(e, lods));
        while e.mem.u32(position) != 0 {
            typed_call!(
                FAMILY,
                0x00a5_3c90,
                sequence_map::byte_map_get_next(
                    e,
                    lods.cast(),
                    Ptr::new(position),
                    Ptr::new(key),
                    Ptr::new(value)
                )
            );
            max = max.max(e.mem.u32(key));
        }
        e.mem.set_u32(this.addr() + NUM_LODS, max.wrapping_add(1));
        let count = e.mem.u32(this.addr() + NUM_LODS);
        let array = Ptr::new(this.addr() + BONE_ARRAY);
        typed_call!(
            nimain::FAMILY,
            0x00a9_0180,
            nimain::old_screen_space::element_array_set_size(e, array, count)
        );
        let mut index = 0;
        while index < e.mem.u32(this.addr() + NUM_LODS) {
            e.with_stack(4, |e, zero| {
                e.mem.set_u32(zero.addr(), 0);
                typed_call!(
                    scene::FAMILY,
                    0x00ba_3aa0,
                    scene::frame::texture_array_set_at(e, array, index, zero)
                );
            });
            index += 1;
        }
        e.mem.set_u32(position, first_entry(e, nodes));
        while e.mem.u32(position) != 0 {
            engine_core::typed_call!(
                crate::misc_arrays::FAMILY,
                0x00b5_7f20,
                crate::misc_arrays::arrays::next_word(e, nodes.addr(), position, node, node_lod)
            );
            let lod = e.mem.u32(node_lod);
            let mut set = array_item(e, array.addr(), lod);
            e.mem.set_u32(slot, set);
            if set == 0 {
                let block = e.call(SMALL_ALLOCATE, &args![SMALL_ALLOCATOR, 12u32]).u32();
                if block != 0 {
                    set = typed_call!(FAMILY, 0x00a5_4110, construct_set(e, Ptr::new(block), 0))
                        .addr();
                }
                e.mem.set_u32(slot, set);
                typed_call!(
                    scene::FAMILY,
                    0x00ba_3aa0,
                    scene::frame::texture_array_set_at(e, array, lod, Ptr::new(slot))
                );
            }
            typed_call!(
                FAMILY,
                0x00a5_43b0,
                append_node(e, Ptr::new(set), Ptr::new(node))
            );
        }
        e.mem.set_u32(highest, 0);
        typed_call!(
            FAMILY,
            0x00c5_3280,
            propagate(e, this, root, nodes, Ptr::new(highest))
        );
        typed_call!(FAMILY, 0x00c5_2960, set_bone_lod(e, this, -1));
        typed_call!(
            cell_refs::FAMILY,
            0x0057_c9d0,
            cell_refs::operations::tesobjectrefr_destruct_6(e, lods)
        );
        typed_call!(
            dispatch::FAMILY,
            0x00a5_40a0,
            dispatch::methods::destroy_node_map(e, base)
        );
    });
    true
}
