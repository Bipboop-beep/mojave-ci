//! `NiNode`: the remaining streaming, cloning, equality, viewer strings, child insertion,
//! renderer purge and `ApplyTransform` functions.

use super::helpers::{
    add_ref, ni_new, release_ref, viewer_bool, viewer_class_name, write_u32_stream,
};
use super::particles_data::append_viewer_string;
use super::quaternion::{fst, ld, spill};
use super::{av_object, geometry, matrix3};
use crate::geometry::low_byte;
use crate::native::{float_precision, Main24, Real};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiNode` size, vtables and RTTI.
const NI_NODE_SIZE: u32 = 0xac;
const NI_NODE_VTABLE: u32 = 0x0109_b5ac;
const CHILD_ARRAY_BASE_VTABLE: u32 = 0x0101_fbd4;
const NI_NODE_RTTI: u32 = 0x011f_4428;

/// `NiAVObject` / `NiNode` field offsets.
const AV_WORLD_BOUND: u32 = 0x20;
const AV_FLAGS: u32 = 0x30;
const AV_LOCAL_ROTATE: u32 = 0x34;
const AV_LOCAL_TRANSLATE: u32 = 0x58;
const AV_LOCAL_SCALE: u32 = 0x64;
const CHILDREN: u32 = 0x9c;
const CHILDREN_BASE: u32 = 0xa0;
const CHILDREN_CAPACITY: u32 = 0xa4;
const CHILDREN_SIZE: u32 = 0xa6;
const CHILDREN_ESIZE: u32 = 0xa8;
const CHILDREN_GROW_BY: u32 = 0xaa;
/// Mask clearing bit 21 of `NiAVObject::m_uFlags` on `NiNode::LoadBinary`.
const CLEAR_BIT_21_MASK: u32 = 0xffdf_ffff;

/// `NiStream` offsets and version threshold.
const STREAM_FILE_VERSION: u32 = 0xd8;
const LEGACY_EFFECTS_VERSION: u32 = 0x0401_0008;

/// Vtable slots.
const SLOT_CREATE_CLONE: u32 = 0x48;
const SLOT_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_IS_EQUAL: u32 = 0x5c;
const SLOT_PROCESS_CLONE: u32 = 0x68;
const SLOT_APPLY_TRANSFORM: u32 = 0x90;
const SLOT_PURGE_RENDERER_DATA: u32 = 0xd8;
const SLOT_SET_AT: u32 = 0xf8;
const SLOT_SAVE_LINK_ID: u32 = 0x30;

const TEXT_VISUAL: u32 = 0x0109_b6ac;

fn child_count(e: &Engine, node: u32) -> u32 {
    u32::from(e.mem.u16(node + CHILDREN_SIZE))
}

fn child_at(e: &Engine, node: u32, index: u32) -> u32 {
    let base = e.mem.u32(node + CHILDREN_BASE);
    e.mem.u32(base.wrapping_add(index.wrapping_mul(4)))
}

fn for_each_child(e: &mut Engine, node: u32, call: &mut dyn FnMut(&mut Engine, u32)) {
    let mut index = 0;
    while index < child_count(e, node) {
        let child = child_at(e, node, index);
        if child != 0 {
            call(e, child);
        }
        index += 1;
    }
}

fn apply_transform_in<R: Real>(e: &mut Engine, node: u32, matrix: u32, translation: u32) {
    e.with_stack(0x6c, |e, frame| {
        let moved_translation = frame.addr() + 0x18;
        let moved_matrix = frame.addr() + 0x24;
        let product = frame.addr() + 0x48;
        let rotate = node + AV_LOCAL_ROTATE;
        let first = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_f8d0,
            crate::dispatch::math::multiply(
                e,
                Ptr::new(matrix),
                Ptr::new(product),
                Ptr::new(rotate)
            )
        );
        typed_call!(
            super::FAMILY,
            0x00a5_88a0,
            matrix3::transpose_times(e, Ptr::new(rotate), Ptr::new(moved_matrix), first.cast())
        );
        let (m, t) = (matrix, node + AV_LOCAL_TRANSLATE);
        let mut rotated = [0u32; 3];
        let products: [[(u32, u32); 3]; 3] = [
            [(m + 4, t + 4), (t, m), (m + 8, t + 8)],
            [(m + 0xc, t), (m + 0x10, t + 4), (m + 0x14, t + 8)],
            [(m + 0x18, t), (m + 0x1c, t + 4), (m + 0x20, t + 8)],
        ];
        for (row, terms) in products.iter().enumerate() {
            let term = |(a, b): (u32, u32)| ld::<R>(e, a) * ld::<R>(e, b);
            rotated[row] = ((term(terms[0]) + term(terms[1])) + term(terms[2])).store();
        }
        let mut offset = [R::ZERO; 3];
        for axis in 0..3u32 {
            let shifted =
                (ld::<R>(e, translation + 4 * axis) + R::load(rotated[axis as usize])).store();
            offset[axis as usize] = spill(R::load(shifted) - ld::<R>(e, t + 4 * axis));
        }
        let [c0, c1, c2] = offset;
        let r = rotate;
        let d0 = spill(ld::<R>(e, r + 0x18) * c2 + (ld::<R>(e, r + 0xc) * c1 + c0 * ld::<R>(e, r)));
        let d1 =
            spill((ld::<R>(e, r + 0x10) * c1 + ld::<R>(e, r + 4) * c0) + ld::<R>(e, r + 0x1c) * c2);
        let d2 =
            spill(c2 * ld::<R>(e, r + 0x20) + (c1 * ld::<R>(e, r + 0x14) + c0 * ld::<R>(e, r + 8)));
        let inverse = spill(R::ONE / ld::<R>(e, node + AV_LOCAL_SCALE));
        let out = moved_translation;
        fst(e, out, inverse * d0);
        fst(e, out + 4, d1 * inverse);
        fst(e, out + 8, inverse * d2);
        for_each_child(e, node, &mut |e, child| {
            e.vcall(
                child,
                SLOT_APPLY_TRANSFORM,
                &args![moved_matrix, moved_translation, 1u32],
            );
        });
    });
}

// Typed from 00a5d940
pub fn apply_transform(e: &mut Engine, this: Ptr, matrix: Ptr, translation: Ptr, flag: u32) {
    let node = this.addr();
    if low_byte(flag) == 0 {
        for_each_child(e, node, &mut |e, child| {
            e.vcall(
                child,
                SLOT_APPLY_TRANSFORM,
                &args![matrix, translation, 1u32],
            );
        });
        return;
    }
    if float_precision() {
        apply_transform_in::<Main24>(e, node, matrix.addr(), translation.addr());
    } else {
        apply_transform_in::<f64>(e, node, matrix.addr(), translation.addr());
    }
}

// Typed from 00a5dc30
pub fn purge_renderer_data(e: &mut Engine, this: Ptr, renderer: u32) {
    typed_call!(
        super::FAMILY,
        0x00a5_9e50,
        av_object::purge_renderer_data(e, this.cast(), Ptr::new(renderer))
    );
    for_each_child(e, this.addr(), &mut |e, child| {
        e.vcall(child, SLOT_PURGE_RENDERER_DATA, &args![renderer]);
    });
}

// Typed from 00a5dc80
pub fn copy_members(e: &mut Engine, this: Ptr, clone: u32, cloning: u32) {
    let t = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_ac90,
        geometry::av_object_copy_members(e, this, Ptr::new(clone), Ptr::new(cloning))
    );
    let mut index = 0;
    while index < child_count(e, t) {
        let child = child_at(e, t, index);
        if child != 0 {
            let copy = e.vcall(child, SLOT_CREATE_CLONE, &args![cloning]).u32();
            e.vcall(clone, SLOT_SET_AT, &args![index, copy]);
        }
        index += 1;
    }
}

// Typed from 00a5dce0
pub fn process_clone(e: &mut Engine, this: Ptr, cloning: u32) {
    let t = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_9ec0,
        av_object::process_clone(e, this.cast(), Ptr::new(cloning))
    );
    let map = e.mem.u32(cloning);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), cloning);
        typed_call!(
            crate::animation::FAMILY,
            0x00a5_3c30,
            crate::animation::sequence_map::pointer_map_get_at(e, Ptr::new(map), t, slot)
        );
    });
    let mut index = 0;
    while index < child_count(e, t) {
        let child = child_at(e, t, index);
        if child != 0 {
            e.vcall(child, SLOT_PROCESS_CLONE, &args![cloning]);
        }
        index += 1;
    }
}

// Typed from 00a5dd40
pub fn load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    typed_call!(
        super::FAMILY,
        0x00a5_a510,
        av_object::load_binary(e, this.cast(), Ptr::new(stream))
    );
    typed_call!(
        super::FAMILY,
        0x00a6_4670,
        super::stream::read_multiple_link_ids(e, Ptr::new(stream))
    );
    typed_call!(
        super::FAMILY,
        0x00a6_4670,
        super::stream::read_multiple_link_ids(e, Ptr::new(stream))
    );
    let flags = e.mem.u32(this.addr() + AV_FLAGS) & CLEAR_BIT_21_MASK;
    e.mem.set_u32(this.addr() + AV_FLAGS, flags);
}

// Typed from 00a5e5b0
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: u32) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a5_9f00,
        av_object::register_streamables(e, this.cast(), Ptr::new(stream))
    ) {
        return false;
    }
    for_each_child(e, this.addr(), &mut |e, child| {
        e.vcall(child, SLOT_REGISTER_STREAMABLES, &args![stream]);
    });
    true
}

// Typed from 00a5e600
pub fn is_equal(e: &mut Engine, this: Ptr, other: u32) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a5_a260,
        av_object::is_equal(e, this.cast(), Ptr::new(other))
    ) {
        return false;
    }
    let node = this.addr();
    let count = child_count(e, node);
    if count != child_count(e, other) {
        return false;
    }
    for index in 0..count {
        let mine = child_at(e, node, index);
        let theirs = child_at(e, other, index);
        if mine == 0 {
            if theirs != 0 {
                return false;
            }
        } else if theirs == 0 || !e.vcall(mine, SLOT_IS_EQUAL, &args![theirs]).bool() {
            return false;
        }
    }
    true
}

// Typed from 00a5e880
pub fn save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let node = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_a900,
        av_object::save_binary(e, this.cast(), Ptr::new(stream))
    );
    e.with_stack(0xc, |e, frame| {
        let (count, zero, size) = (frame.addr(), frame.addr() + 4, frame.addr() + 8);
        let children = child_count(e, node);
        e.mem.set_u32(size, children);
        write_u32_stream(e, Ptr::new(stream), size, count);
        for index in 0..children {
            let child = child_at(e, node, index);
            e.vcall(stream, SLOT_SAVE_LINK_ID, &args![child]);
        }
        e.mem.set_u32(zero, 0);
        write_u32_stream(e, Ptr::new(stream), zero, count);
    });
}

// Typed from 00a5e9d0
#[allow(clippy::if_same_then_else)] // the exe branches on stream version before identical loops
pub fn link_object(e: &mut Engine, this: Ptr, stream: u32) {
    let t = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_a7f0,
        av_object::link_object(e, this.cast(), Ptr::new(stream))
    );
    let count = typed_call!(
        super::FAMILY,
        0x00a6_3460,
        super::stream::get_number_of_link_ids(e, Ptr::new(stream))
    );
    if count != 0 {
        typed_call!(
            crate::scripts::FAMILY,
            0x0060_bef0,
            crate::scripts::quest::fn_0060bef0(e, Ptr::new(t + CHILDREN), count)
        );
        for index in 0..count {
            let object = typed_call!(
                super::FAMILY,
                0x00a6_3430,
                super::stream::get_object_from_link_id(e, Ptr::new(stream))
            );
            e.vcall(t, SLOT_SET_AT, &args![index, object]);
        }
    }
    let mut remaining = typed_call!(
        super::FAMILY,
        0x00a6_3460,
        super::stream::get_number_of_link_ids(e, Ptr::new(stream))
    );
    if e.mem.u32(stream + STREAM_FILE_VERSION) < LEGACY_EFFECTS_VERSION {
        while remaining != 0 {
            remaining -= 1;
            typed_call!(
                super::FAMILY,
                0x00a6_3430,
                super::stream::get_object_from_link_id(e, Ptr::new(stream))
            );
        }
    } else {
        while remaining != 0 {
            remaining -= 1;
            typed_call!(
                super::FAMILY,
                0x00a6_3430,
                super::stream::get_object_from_link_id(e, Ptr::new(stream))
            );
        }
    }
}

// Typed from 00a5ea70
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let node = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_ad00,
        av_object::get_viewer_strings(e, this.cast(), Ptr::new(strings))
    );
    e.with_stack(4, |e, slot| {
        let name = e.mem.u32(NI_NODE_RTTI);
        let text = viewer_class_name(e, Ptr::new(name));
        e.mem.set_u32(slot.addr(), text);
        append_viewer_string(e, Ptr::new(strings), slot.addr());
        let bound = e.mem.u32(node + AV_WORLD_BOUND);
        let visual = bound != 0 && f32::from_bits(e.mem.u32(bound + 0xc)) != 0.0;
        let text = viewer_bool(e, TEXT_VISUAL, visual);
        e.mem.set_u32(slot.addr(), text);
        append_viewer_string(e, Ptr::new(strings), slot.addr());
    });
}

// Typed from 00a5ebe0
pub fn child_array_insert_at(e: &mut Engine, this: Ptr, index: u32, element: Ptr) -> u32 {
    let array = this.addr();
    if e.mem.u32(element.addr()) == 0 {
        return 0xffff_ffff;
    }
    let size = u32::from(e.mem.u16(array + 0xa));
    let mut position = size;
    if position > index {
        e.with_stack(4, |e, temp| loop {
            let base = e.mem.u32(array + 4);
            let moved = e
                .mem
                .u32(base.wrapping_add(position.wrapping_mul(4)).wrapping_sub(4));
            e.mem.set_u32(temp.addr(), moved);
            if moved != 0 {
                add_ref(e, moved);
            }
            if position == size && position >= u32::from(e.mem.u16(array + 8)) {
                let grow = u32::from(e.mem.u16(array + 0xe));
                typed_call!(
                    crate::scripts::FAMILY,
                    0x0060_bef0,
                    crate::scripts::quest::fn_0060bef0(e, this.cast(), grow + position)
                );
            }
            typed_call!(
                crate::scene::FAMILY,
                0x004b_0310,
                crate::scene::containers::object_array_set_at(e, this, position, temp)
            );
            release_ref(e, moved);
            position -= 1;
            if position <= index {
                break;
            }
        });
    }
    if index >= u32::from(e.mem.u16(array + 8)) {
        let grow = u32::from(e.mem.u16(array + 0xe));
        typed_call!(
            crate::scripts::FAMILY,
            0x0060_bef0,
            crate::scripts::quest::fn_0060bef0(e, this.cast(), grow.wrapping_add(index))
        );
    }
    typed_call!(
        crate::scene::FAMILY,
        0x004b_0310,
        crate::scene::containers::object_array_set_at(e, this, index, element)
    );
    index
}

// Typed from 00a5edc0
pub fn insert_child_at(e: &mut Engine, this: Ptr, index: u32, child: u32) {
    if child == 0 {
        return;
    }
    add_ref(e, child);
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_9d00,
        crate::scene::passes::attach_parent(e, Ptr::new(child), this)
    );
    e.with_stack(4, |e, temp| {
        e.mem.set_u32(temp.addr(), child);
        add_ref(e, child);
        let children = Ptr::new(this.addr() + CHILDREN);
        typed_call!(
            super::FAMILY,
            0x00a5_ebe0,
            child_array_insert_at(e, children, index, temp)
        );
    });
    release_ref(e, child);
    release_ref(e, child);
}

// Typed from 00a5efa0
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> u32 {
    let clone = ni_new(e, NI_NODE_SIZE);
    if clone == 0 {
        typed_call!(
            super::FAMILY,
            0x00a5_dc80,
            copy_members(e, this, 0, cloning)
        );
        return 0;
    }
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_aa20,
        crate::scene::node::object_new(e, Ptr::new(clone))
    );
    e.mem.set_u32(clone, NI_NODE_VTABLE);
    e.mem.set_u16(clone + CHILDREN_GROW_BY, 1);
    e.mem.set_u16(clone + CHILDREN_CAPACITY, 0);
    e.mem.set_u16(clone + CHILDREN_SIZE, 0);
    e.mem.set_u16(clone + CHILDREN_ESIZE, 0);
    e.mem.set_u32(clone + CHILDREN_BASE, 0);
    e.mem.set_u32(clone + CHILDREN, CHILD_ARRAY_BASE_VTABLE);
    typed_call!(
        super::FAMILY,
        0x00a5_dc80,
        copy_members(e, this, clone, cloning)
    );
    clone
}

// Typed from 00a5f030
pub fn create_object(e: &mut Engine) -> u32 {
    let block = ni_new(e, NI_NODE_SIZE);
    if block == 0 {
        return 0;
    }
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_aa20,
        crate::scene::node::object_new(e, Ptr::new(block))
    );
    e.mem.set_u32(block, NI_NODE_VTABLE);
    e.mem.set_u16(block + CHILDREN_CAPACITY, 0);
    e.mem.set_u16(block + CHILDREN_ESIZE, 0);
    e.mem.set_u32(block + CHILDREN_BASE, 0);
    e.mem.set_u16(block + CHILDREN_GROW_BY, 1);
    e.mem.set_u16(block + CHILDREN_SIZE, 0);
    e.mem.set_u32(block + CHILDREN, CHILD_ARRAY_BASE_VTABLE);
    block
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a5_d940, apply_transform(Ptr, Ptr, Ptr, u32)),
        entry!(0x00a5_dc30, purge_renderer_data(Ptr, u32)),
        entry!(0x00a5_dc80, copy_members(Ptr, u32, u32)),
        entry!(0x00a5_dce0, process_clone(Ptr, u32)),
        entry!(0x00a5_dd40, load_binary(Ptr, u32)),
        entry!(0x00a5_e5b0, register_streamables(Ptr, u32) -> bool),
        entry!(0x00a5_e600, is_equal(Ptr, u32) -> bool),
        entry!(0x00a5_e880, save_binary(Ptr, u32)),
        entry!(0x00a5_e9d0, link_object(Ptr, u32)),
        entry!(0x00a5_ea70, get_viewer_strings(Ptr, u32)),
        entry!(0x00a5_ebe0, child_array_insert_at(Ptr, u32, Ptr) -> u32),
        entry!(0x00a5_edc0, insert_child_at(Ptr, u32, u32)),
        entry!(0x00a5_efa0, create_clone(Ptr, u32) -> u32),
        entry!(0x00a5_f030, create_object() -> u32),
    ]
}
