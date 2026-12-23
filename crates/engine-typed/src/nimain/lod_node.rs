//! `NiLODNode`: world update, visibility selection, child revision updates, streaming,
//! equality, cloning, destructors and viewer strings (`00a99110`..`00a99760`).

use super::billboard_node;
use super::color;
use super::helpers::{
    add_ref, append_slot_viewer_text, assign_ref_counted, ni_free, ni_new, ni_sized_delete,
    read_u32_stream, release_ref, viewer_class_name,
};
use super::range_lod_data;
use super::switch_node;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiLODNode` RTTI, vtables, sizes, globals and field offsets.
const LOD_NODE_RTTI: u32 = 0x011f_5f1c;
const LOD_NODE_VTABLE: u32 = 0x010a_0b64;
const REVISION_ARRAY_VTABLE: u32 = 0x0101_a3a4;
const LOD_NODE_SIZE: u32 = 0xd4;
const RANGE_LOD_DATA_SIZE: u32 = 0x28;
const FORCED_LOD_LEVEL: u32 = 0x011a_bdf4;
const TEXT_NULL_LOD_DATA: u32 = 0x010a_0c64;
const STREAM_FILE_VERSION: u32 = 0xd8;
const LOD_LINK_VERSION: u32 = 0x0a00_010c;

/// `NiNode` / `NiSwitchNode` / `NiLODNode` field offsets.
const FIELD_CHILDREN_BASE: u32 = 0xa0;
const FIELD_CHILDREN_SIZE: u32 = 0xa6;
const FIELD_SWITCH_FLAGS: u32 = 0xac;
const FIELD_SWITCH_INDEX: u32 = 0xb0;
const FIELD_UPDATE_TIME: u32 = 0xb4;
const FIELD_REVISION_ID: u32 = 0xb8;
const FIELD_REVISION_ARRAY: u32 = 0xbc;
const FIELD_REVISION_DATA: u32 = 0xc0;
const FIELD_LOD_DATA: u32 = 0xcc;
const FIELD_LOD_ACTIVE: u32 = 0xd0;
const CULLER_CAMERA_OFFSET: u32 = 0x0c;
const RANGE_CENTER_OFFSET: u32 = 0x08;
const RANGE_COUNT_OFFSET: u32 = 0x20;
const RANGE_LIST_OFFSET: u32 = 0x24;
const RANGE_STRIDE: u32 = 0x10;

/// Virtual slots on `NiStream`, `NiLODData` and child `NiAVObject`s.
const SLOT_STREAM_SAVE_LINK_ID: u32 = 0x30;
const SLOT_DATA_GET_RTTI: u32 = 0x08;
const SLOT_DATA_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_DATA_IS_EQUAL: u32 = 0x5c;
const SLOT_DATA_GET_VIEWER_STRINGS: u32 = 0x60;
const SLOT_DATA_CHILD_FOR_CAMERA: u32 = 0x8c;
const SLOT_DATA_UPDATE_WORLD_DATA: u32 = 0x90;
const SLOT_DATA_DUPLICATE: u32 = 0x94;
const SLOT_DATA_CHILD_FOR_LEVEL: u32 = 0x98;
const SLOT_CHILD_UPDATE: u32 = 0xa4;

/// Initializes a freshly allocated `NiLODNode` block.
fn initialize(e: &mut Engine, node: u32) {
    typed_call!(
        super::FAMILY,
        0x00a9_4360,
        switch_node::construct(e, Ptr::new(node))
    );
    e.mem.set_u32(node, LOD_NODE_VTABLE);
    e.mem.set_u32(node + FIELD_LOD_DATA, 0);
    e.mem.set_u32(node + FIELD_SWITCH_INDEX, 0);
    e.mem.set_u8(node + FIELD_LOD_ACTIVE, 1);
}

// Typed from 00a99110
pub fn update_world_data(e: &mut Engine, this: Ptr, data: Ptr) {
    typed_call!(
        crate::culling::FAMILY,
        0x00a6_8c60,
        crate::culling::update::update_world_data(e, this.cast(), data.addr())
    );
    let lod = e.mem.u32(this.addr() + FIELD_LOD_DATA);
    if lod != 0 {
        e.vcall(lod, SLOT_DATA_UPDATE_WORLD_DATA, &args![this]);
    }
}

// Typed from 00a99140
pub fn on_visible(e: &mut Engine, this: Ptr, culler: Ptr) {
    let node = this.addr();
    let lod = e.mem.u32(node + FIELD_LOD_DATA);
    if e.mem.u8(node + FIELD_LOD_ACTIVE) != 0 && lod != 0 {
        let camera = e.mem.u32(culler.addr() + CULLER_CAMERA_OFFSET);
        let index = e
            .vcall(lod, SLOT_DATA_CHILD_FOR_CAMERA, &args![camera, this])
            .u32();
        e.mem.set_u32(node + FIELD_SWITCH_INDEX, index);
        let forced = e.mem.u32(FORCED_LOD_LEVEL);
        if forced as i32 >= 0 {
            let lod = e.mem.u32(node + FIELD_LOD_DATA);
            let index = e
                .vcall(lod, SLOT_DATA_CHILD_FOR_LEVEL, &args![forced])
                .u32();
            e.mem.set_u32(node + FIELD_SWITCH_INDEX, index);
        }
        if e.mem.u32(node + FIELD_SWITCH_INDEX) as i32 >= 0 {
            loop {
                let index = e.mem.u32(node + FIELD_SWITCH_INDEX) as i32;
                let size = i32::from(e.mem.u16(node + FIELD_CHILDREN_SIZE));
                if index < size {
                    let base = e.mem.u32(node + FIELD_CHILDREN_BASE);
                    if e.mem.u32(base.wrapping_add((index as u32).wrapping_mul(4))) != 0 {
                        break;
                    }
                }
                let lower = index.wrapping_sub(1);
                e.mem.set_u32(node + FIELD_SWITCH_INDEX, lower as u32);
                if lower < 0 {
                    break;
                }
            }
        }
    }
    typed_call!(
        super::FAMILY,
        0x00a9_3ef0,
        switch_node::on_visible(e, this.cast(), culler.addr())
    );
}

// Typed from 00a991d0
pub fn update_all_children(e: &mut Engine, this: Ptr) {
    let node = this.addr();
    e.with_stack(0x0c, |e, update| {
        let flags = e.mem.u8(node + FIELD_SWITCH_FLAGS);
        let time = x87_quiet_bits(e.mem.u32(node + FIELD_UPDATE_TIME));
        e.mem.set_u32(update.addr(), time);
        e.mem.set_u8(update.addr() + 4, (flags >> 1) & 1);
        for flag in 5..9 {
            e.mem.set_u8(update.addr() + flag, 0);
        }
        let mut index = 0u32;
        while (index as i32) < i32::from(e.mem.u16(node + FIELD_CHILDREN_SIZE)) {
            let base = e.mem.u32(node + FIELD_CHILDREN_BASE);
            let child = e.mem.u32(base.wrapping_add(4 * index));
            if child != 0 {
                let revisions = e.mem.u32(node + FIELD_REVISION_DATA);
                let revision = e.mem.u32(revisions.wrapping_add(4 * index));
                if revision != e.mem.u32(node + FIELD_REVISION_ID) {
                    typed_call!(
                        crate::process::FAMILY,
                        0x0096_ae90,
                        crate::process::array::set_element(
                            e,
                            Ptr::new(node + FIELD_REVISION_ARRAY),
                            index,
                            Ptr::new(node + FIELD_REVISION_ID)
                        )
                    );
                    e.vcall(child, SLOT_CHILD_UPDATE, &args![update, 0u32]);
                }
            }
            index += 1;
        }
    });
}

// Typed from 00a99270
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a9_a730,
        billboard_node::link_object(e, this, stream)
    );
    if e.mem.u32(stream.addr() + STREAM_FILE_VERSION) < LOD_LINK_VERSION {
        return;
    }
    let data = typed_call!(
        super::FAMILY,
        0x00a6_3430,
        super::stream::get_object_from_link_id(e, stream.cast())
    );
    assign_ref_counted(e, this.addr() + FIELD_LOD_DATA, data);
}

// Typed from 00a992e0
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a9_3c40,
        billboard_node::register_streamables(e, this, stream)
    ) {
        return false;
    }
    let lod = e.mem.u32(this.addr() + FIELD_LOD_DATA);
    if lod != 0 {
        e.vcall(lod, SLOT_DATA_REGISTER_STREAMABLES, &args![stream]);
    }
    true
}

// Typed from 00a99310
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a9_4610,
        switch_node::save_binary(e, this.cast(), stream.addr())
    );
    let lod = e.mem.u32(this.addr() + FIELD_LOD_DATA);
    e.vcall(stream.addr(), SLOT_STREAM_SAVE_LINK_ID, &args![lod]);
}

// Typed from 00a99340
pub fn set_lod_data(e: &mut Engine, this: Ptr, data: Ptr) {
    assign_ref_counted(e, this.addr() + FIELD_LOD_DATA, data.addr());
}

// Typed from 00a99390
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning: Ptr) {
    typed_call!(
        crate::geometry::FAMILY,
        0x00a9_3c00,
        crate::geometry::nimain_lifecycle::copy_two_fields(e, this, clone, cloning)
    );
    let lod = e.mem.u32(this.addr() + FIELD_LOD_DATA);
    if lod != 0 {
        let copy = e.vcall(lod, SLOT_DATA_DUPLICATE, &args![]).u32();
        typed_call!(
            super::FAMILY,
            0x00a9_9340,
            set_lod_data(e, clone, Ptr::new(copy))
        );
        return;
    }
    let theirs = e.mem.u32(clone.addr() + FIELD_LOD_DATA);
    if theirs != 0 {
        release_ref(e, theirs);
        e.mem.set_u32(clone.addr() + FIELD_LOD_DATA, 0);
    }
}

// Typed from 00a99400
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a9_4000,
        switch_node::is_equal(e, this.cast(), other.cast())
    ) {
        return false;
    }
    let mine = e.mem.u32(this.addr() + FIELD_LOD_DATA);
    let theirs = e.mem.u32(other.addr() + FIELD_LOD_DATA);
    if (mine != 0) != (theirs != 0) {
        return false;
    }
    if mine == 0 {
        return true;
    }
    let my_class = e.vcall(mine, SLOT_DATA_GET_RTTI, &args![]).u32();
    let their_class = e.vcall(theirs, SLOT_DATA_GET_RTTI, &args![]).u32();
    if my_class == their_class {
        let mine = e.mem.u32(this.addr() + FIELD_LOD_DATA);
        if !e.vcall(mine, SLOT_DATA_IS_EQUAL, &args![theirs]).bool() {
            return false;
        }
    }
    true
}

// Typed from 00a99470
pub fn destruct(e: &mut Engine, this: Ptr) {
    let node = this.addr();
    e.mem.set_u32(node, LOD_NODE_VTABLE);
    let lod = e.mem.u32(node + FIELD_LOD_DATA);
    if lod != 0 {
        release_ref(e, lod);
    }
    let block = e.mem.u32(node + FIELD_REVISION_DATA);
    e.mem
        .set_u32(node + FIELD_REVISION_ARRAY, REVISION_ARRAY_VTABLE);
    ni_free(e, block);
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_e930,
        crate::scene::node::node_drop(e, this)
    );
}

// Typed from 00a994c0
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(LOD_NODE_RTTI)
}

// Typed from 00a994d0
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let node = this.addr();
    let s = stream.addr();
    typed_call!(
        super::FAMILY,
        0x00a9_4570,
        switch_node::load_binary(e, this.cast(), stream.addr())
    );
    if e.mem.u32(s + STREAM_FILE_VERSION) >= LOD_LINK_VERSION {
        typed_call!(
            super::FAMILY,
            0x00a6_45b0,
            super::stream::read_link_id(e, stream.cast())
        );
        return;
    }
    let block = ni_new(e, RANGE_LOD_DATA_SIZE);
    let data = if block != 0 {
        typed_call!(
            super::FAMILY,
            0x00a9_7700,
            range_lod_data::construct(e, Ptr::new(block))
        )
        .addr()
    } else {
        0
    };
    e.with_stack(0x20, |e, frame| {
        let f = frame.addr();
        let (component, count, near, far, center) = (f, f + 4, f + 8, f + 0x0c, f + 0x10);
        typed_call!(
            super::FAMILY,
            0x00a5_9be0,
            color::color_load_binary(e, Ptr::new(center), stream)
        );
        for word in 0..3 {
            let value = e.mem.u32(center + 4 * word);
            e.mem
                .set_u32(data.wrapping_add(RANGE_CENTER_OFFSET + 4 * word), value);
        }
        read_u32_stream(e, stream, count, component);
        let ranges = e.mem.u32(count);
        if ranges == 0 {
            return;
        }
        let ranges_i32 = i32::from_ne_bytes(ranges.to_ne_bytes());
        typed_call!(
            super::FAMILY,
            0x00a9_78a0,
            range_lod_data::set_num_ranges(e, Ptr::new(data), ranges_i32)
        );
        let mut offset = 0u32;
        let mut index = 0u32;
        while index < e.mem.u32(count) {
            read_u32_stream(e, stream, near, component);
            read_u32_stream(e, stream, far, component);
            let near_value = x87_quiet_bits(e.mem.u32(near));
            let far_value = x87_quiet_bits(e.mem.u32(far));
            if index >= e.mem.u32(data + RANGE_COUNT_OFFSET) {
                let next_count = i32::from_ne_bytes((index + 1).to_ne_bytes());
                typed_call!(
                    super::FAMILY,
                    0x00a9_78a0,
                    range_lod_data::set_num_ranges(e, Ptr::new(data), next_count)
                );
            }
            let list = e.mem.u32(data + RANGE_LIST_OFFSET);
            e.mem
                .set_u32(offset.wrapping_add(list), x87_quiet_bits(near_value));
            let list = e.mem.u32(data + RANGE_LIST_OFFSET);
            e.mem.set_u32(
                offset.wrapping_add(list).wrapping_add(4),
                x87_quiet_bits(far_value),
            );
            index += 1;
            offset = offset.wrapping_add(RANGE_STRIDE);
        }
    });
    let old = e.mem.u32(node + FIELD_LOD_DATA);
    if old == data {
        return;
    }
    if old != 0 {
        release_ref(e, old);
    }
    e.mem.set_u32(node + FIELD_LOD_DATA, data);
    // Exe increments without a null check on `data`.
    add_ref(e, data);
}

// Typed from 00a99670
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00a9_9470, destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), LOD_NODE_SIZE);
    }
    this
}

// Typed from 00a996a0
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let clone = ni_new(e, LOD_NODE_SIZE);
    if clone != 0 {
        initialize(e, clone);
    }
    typed_call!(
        super::FAMILY,
        0x00a9_9390,
        copy_members(e, this, Ptr::new(clone), cloning)
    );
    Ptr::new(clone)
}

// Typed from 00a99710
pub fn create_object(e: &mut Engine) -> Ptr {
    let node = ni_new(e, LOD_NODE_SIZE);
    if node == 0 {
        return Ptr::NULL;
    }
    initialize(e, node);
    Ptr::new(node)
}

// Typed from 00a99760
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a9_4680,
        switch_node::get_viewer_strings(e, this.cast(), strings.cast())
    );
    e.with_stack(4, |e, slot| {
        let s = slot.addr();
        let name = e.global::<u32>(LOD_NODE_RTTI);
        let text = viewer_class_name(e, Ptr::new(name));
        append_slot_viewer_text(e, strings, s, text);
        let lod = e.mem.u32(this.addr() + FIELD_LOD_DATA);
        if lod != 0 {
            e.vcall(lod, SLOT_DATA_GET_VIEWER_STRINGS, &args![strings]);
            return;
        }
        append_slot_viewer_text(e, strings, s, TEXT_NULL_LOD_DATA);
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_9110, update_world_data(Ptr, Ptr)),
        entry!(0x00a9_9140, on_visible(Ptr, Ptr)),
        entry!(0x00a9_91d0, update_all_children(Ptr)),
        entry!(0x00a9_9270, link_object(Ptr, Ptr)),
        entry!(0x00a9_92e0, register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a9_9310, save_binary(Ptr, Ptr)),
        entry!(0x00a9_9340, set_lod_data(Ptr, Ptr)),
        entry!(0x00a9_9390, copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00a9_9400, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a9_9470, destruct(Ptr)),
        entry!(0x00a9_94c0, get_rtti() -> Ptr),
        entry!(0x00a9_94d0, load_binary(Ptr, Ptr)),
        entry!(0x00a9_9670, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a9_96a0, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a9_9710, create_object() -> Ptr),
        entry!(0x00a9_9760, get_viewer_strings(Ptr, Ptr)),
    ]
}
