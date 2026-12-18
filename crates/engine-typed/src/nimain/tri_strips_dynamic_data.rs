//! `NiTriStripsDynamicData`: strip data, factory, equality, active-count setters, deleting
//! destructor, binary streaming and viewer strings.

use super::helpers::{
    append_slot_viewer_text, low_u16, ni_new, ni_sized_delete, stream_io_stack, viewer_class_name,
    viewer_u16,
};
use super::tri_shape_dynamic_data::{TEXT_ACTIVE_TRIANGLES, TEXT_ACTIVE_VERTICES};
use super::tri_strips_data;
use engine_core::ptr::Ptr;
use engine_core::{entry, typed_call, AbiFn, Engine};

/// `NiTriStripsDynamicData` vtable, RTTI record and size.
const TRI_STRIPS_DYNAMIC_DATA_VTABLE: u32 = 0x0109_fc54;
const TRI_STRIPS_DYNAMIC_DATA_RTTI: u32 = 0x011f_5e8c;
const TRI_STRIPS_DYNAMIC_DATA_SIZE: u32 = 0x54;

/// `NiTriStripsDynamicData` field offsets.
const STRIPS_OFFSET: u32 = 0x44;
const STRIP_LENGTHS_OFFSET: u32 = 0x48;
const STRIP_LISTS_OFFSET: u32 = 0x4c;
const ACTIVE_VERTICES_OFFSET: u32 = 0x50;
const ACTIVE_TRIANGLES_OFFSET: u32 = 0x52;

// Typed from 00a923c0
pub fn get_strip_data(
    e: &mut Engine,
    this: Ptr,
    strips: u32,
    strip_lengths: u32,
    strip_lists: u32,
    list_length: u32,
) {
    let base = this.addr();
    e.mem.set_u16(strips, 1);
    let lengths = e.mem.u32(base + STRIP_LENGTHS_OFFSET);
    e.mem.set_u32(strip_lengths, lengths);
    let lists = e.mem.u32(base + STRIP_LISTS_OFFSET);
    e.mem.set_u32(strip_lists, lists);
    let active = u32::from(e.mem.u16(base + ACTIVE_TRIANGLES_OFFSET));
    e.mem.set_u32(list_length, active + 2);
}

// Typed from 00a923f0
pub fn create_object(e: &mut Engine) -> Ptr {
    let object = ni_new(e, TRI_STRIPS_DYNAMIC_DATA_SIZE);
    if object == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        crate::geometry::FAMILY,
        0x00a7_5e20,
        crate::geometry::nimain_objects::tri_strips_data_default(e, Ptr::new(object))
    );
    e.mem.set_u16(object + ACTIVE_VERTICES_OFFSET, 0);
    e.mem.set_u32(object, TRI_STRIPS_DYNAMIC_DATA_VTABLE);
    e.mem.set_u16(object + ACTIVE_TRIANGLES_OFFSET, 0);
    Ptr::new(object)
}

// Typed from 00a92430
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let base_equal = typed_call!(
        super::FAMILY,
        0x00a7_5f80,
        tri_strips_data::is_equal(e, this, other)
    );
    if !base_equal {
        return false;
    }
    let (mine, theirs) = (this.addr(), other.addr());
    e.mem.u16(mine + ACTIVE_VERTICES_OFFSET) == e.mem.u16(theirs + ACTIVE_VERTICES_OFFSET)
        && e.mem.u16(mine + ACTIVE_TRIANGLES_OFFSET) == e.mem.u16(theirs + ACTIVE_TRIANGLES_OFFSET)
}

// Typed from 00a92480
pub fn set_active_vertex_count(e: &mut Engine, this: Ptr, count: u32) {
    e.mem
        .set_u16(this.addr() + ACTIVE_VERTICES_OFFSET, low_u16(count));
}

// Typed from 00a92490
pub fn set_active_triangle_count(e: &mut Engine, this: Ptr, count: u16) {
    let base = this.addr();
    let strips = e.mem.u16(base + STRIPS_OFFSET);
    e.mem.set_u16(base + ACTIVE_TRIANGLES_OFFSET, count);
    if strips != 0 {
        let lengths = e.mem.u32(base + STRIP_LENGTHS_OFFSET);
        e.mem.set_u16(lengths, count);
    }
}

// Typed from 00a924b0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00a7_6040,
        tri_strips_data::destruct(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), TRI_STRIPS_DYNAMIC_DATA_SIZE);
    }
    this
}

// Typed from 00a924d0
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_61c0,
        tri_strips_data::load_binary(e, this, stream)
    );
    for field in [ACTIVE_VERTICES_OFFSET, ACTIVE_TRIANGLES_OFFSET] {
        stream_io_stack(e, stream, false, this.addr() + field, 2);
    }
}

// Typed from 00a92530
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_6340,
        tri_strips_data::save_binary(e, this, stream)
    );
    for field in [ACTIVE_VERTICES_OFFSET, ACTIVE_TRIANGLES_OFFSET] {
        stream_io_stack(e, stream, true, this.addr() + field, 2);
    }
}

// Typed from 00a92590
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_6430,
        tri_strips_data::get_viewer_strings(e, this, strings)
    );
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.global::<u32>(TRI_STRIPS_DYNAMIC_DATA_RTTI);
        let text = viewer_class_name(e, Ptr::new(class_name));
        append_slot_viewer_text(e, strings, slot, text);
        for (label, field) in [
            (TEXT_ACTIVE_VERTICES, ACTIVE_VERTICES_OFFSET),
            (TEXT_ACTIVE_TRIANGLES, ACTIVE_TRIANGLES_OFFSET),
        ] {
            let count = e.mem.u16(this.addr() + field);
            let text = viewer_u16(e, label, count);
            append_slot_viewer_text(e, strings, slot, text);
        }
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_23c0, get_strip_data(Ptr, u32, u32, u32, u32)),
        entry!(0x00a9_23f0, create_object() -> Ptr),
        entry!(0x00a9_2430, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a9_2480, set_active_vertex_count(Ptr, u32)),
        entry!(0x00a9_2490, set_active_triangle_count(Ptr, u16)),
        entry!(0x00a9_24b0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a9_24d0, load_binary(Ptr, Ptr)),
        entry!(0x00a9_2530, save_binary(Ptr, Ptr)),
        entry!(0x00a9_2590, get_viewer_strings(Ptr, Ptr)),
    ]
}
