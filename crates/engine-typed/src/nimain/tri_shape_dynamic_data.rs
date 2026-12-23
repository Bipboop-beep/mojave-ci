//! `NiTriShapeDynamicData`: constructor, active-count accessors, strip data, equality,
//! deleting destructor, binary streaming and viewer strings.

use super::helpers::{
    append_slot_viewer_text, low_u16, ni_sized_delete, stream_io_stack, viewer_class_name,
    viewer_u16,
};
use super::tri_shape_data;
use engine_core::ptr::Ptr;
use engine_core::{entry, typed_call, AbiFn, Engine};

/// `NiTriShapeDynamicData` vtable, RTTI record and size.
const TRI_SHAPE_DYNAMIC_DATA_VTABLE: u32 = 0x0109_e32c;
const TRI_SHAPE_DYNAMIC_DATA_RTTI: u32 = 0x011f_5af4;
const TRI_SHAPE_DYNAMIC_DATA_SIZE: u32 = 0x5c;

/// `NiTriShapeDynamicData` field offsets.
const VERTICES_OFFSET: u32 = 0x08;
const TRIANGLES_OFFSET: u32 = 0x40;
const TRI_LIST_LENGTH_OFFSET: u32 = 0x44;
const TRI_LIST_OFFSET: u32 = 0x48;
const ACTIVE_VERTICES_OFFSET: u32 = 0x58;
const ACTIVE_TRIANGLES_OFFSET: u32 = 0x5a;

/// Viewer-string labels shared with `NiTriStripsDynamicData`.
pub(super) const TEXT_ACTIVE_VERTICES: u32 = 0x0109_e3f4;
pub(super) const TEXT_ACTIVE_TRIANGLES: u32 = 0x0109_e3e0;

// Typed from 00a816a0
#[allow(clippy::too_many_arguments)]
pub fn construct(
    e: &mut Engine,
    this: Ptr,
    vertices: u32,
    vertex: u32,
    normal: u32,
    color: u32,
    texture: u32,
    texture_sets: u32,
    method: u32,
    triangles: u32,
    tri_list: u32,
    active_vertices: u32,
    active_triangles: u32,
) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00a7_b630,
        tri_shape_data::construct_with_arrays(
            e,
            this,
            active_vertices,
            vertex,
            normal,
            color,
            texture,
            texture_sets,
            method,
            active_triangles,
            tri_list
        )
    );
    let base = this.addr();
    let triangles_u16 = low_u16(triangles);
    e.mem.set_u16(base + TRIANGLES_OFFSET, triangles_u16);
    e.mem
        .set_u16(base + ACTIVE_TRIANGLES_OFFSET, low_u16(active_triangles));
    e.mem
        .set_u16(base + ACTIVE_VERTICES_OFFSET, low_u16(active_vertices));
    e.mem.set_u32(base, TRI_SHAPE_DYNAMIC_DATA_VTABLE);
    e.mem.set_u16(base + VERTICES_OFFSET, low_u16(vertices));
    e.mem
        .set_u32(base + TRI_LIST_LENGTH_OFFSET, u32::from(triangles_u16) * 3);
    this
}

// Typed from 00a81710
pub fn get_active_vertex_count(e: &mut Engine, this: Ptr) -> u16 {
    e.mem.u16(this.addr() + ACTIVE_VERTICES_OFFSET)
}

// Typed from 00a81720
pub fn get_active_triangle_count(e: &mut Engine, this: Ptr) -> u16 {
    e.mem.u16(this.addr() + ACTIVE_TRIANGLES_OFFSET)
}

// Typed from 00a81730
pub fn get_strip_data(
    e: &mut Engine,
    this: Ptr,
    strips: u32,
    strip_lengths: u32,
    tri_list: u32,
    tri_list_length: u32,
) {
    let base = this.addr();
    let active = e.mem.u16(base + ACTIVE_TRIANGLES_OFFSET);
    e.mem.set_u16(strips, active);
    e.mem.set_u32(strip_lengths, 0);
    let list = e.mem.u32(base + TRI_LIST_OFFSET);
    e.mem.set_u32(tri_list, list);
    let active = u32::from(e.mem.u16(base + ACTIVE_TRIANGLES_OFFSET));
    e.mem.set_u32(tri_list_length, active * 3);
}

// Typed from 00a817c0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let base_equal = typed_call!(
        super::FAMILY,
        0x00a7_b7e0,
        tri_shape_data::is_equal(e, this, other)
    );
    if !base_equal {
        return false;
    }
    let (mine, theirs) = (this.addr(), other.addr());
    e.mem.u16(mine + ACTIVE_VERTICES_OFFSET) == e.mem.u16(theirs + ACTIVE_VERTICES_OFFSET)
        && e.mem.u16(mine + ACTIVE_TRIANGLES_OFFSET) == e.mem.u16(theirs + ACTIVE_TRIANGLES_OFFSET)
}

// Typed from 00a81800
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(TRI_SHAPE_DYNAMIC_DATA_RTTI)
}

// Typed from 00a81810
pub fn set_active_vertex_count(e: &mut Engine, this: Ptr, count: u32) {
    e.mem
        .set_u16(this.addr() + ACTIVE_VERTICES_OFFSET, low_u16(count));
}

// Typed from 00a81820
pub fn set_active_triangle_count(e: &mut Engine, this: Ptr, count: u32) {
    e.mem
        .set_u16(this.addr() + ACTIVE_TRIANGLES_OFFSET, low_u16(count));
}

// Typed from 00a81830
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00a7_b8c0,
        tri_shape_data::destruct(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), TRI_SHAPE_DYNAMIC_DATA_SIZE);
    }
    this
}

// Typed from 00a81850
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b940,
        tri_shape_data::load_binary(e, this, stream)
    );
    for field in [ACTIVE_VERTICES_OFFSET, ACTIVE_TRIANGLES_OFFSET] {
        stream_io_stack(e, stream, false, this.addr() + field, 2);
    }
}

// Typed from 00a818b0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_bbe0,
        tri_shape_data::save_binary(e, this, stream)
    );
    for field in [ACTIVE_VERTICES_OFFSET, ACTIVE_TRIANGLES_OFFSET] {
        stream_io_stack(e, stream, true, this.addr() + field, 2);
    }
}

// Typed from 00a81910
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_bd60,
        tri_shape_data::get_viewer_strings(e, this, strings)
    );
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.global::<u32>(TRI_SHAPE_DYNAMIC_DATA_RTTI);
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
        entry!(
            0x00a8_16a0,
            construct(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> Ptr
        ),
        entry!(0x00a8_1710, get_active_vertex_count(Ptr) -> u16),
        entry!(0x00a8_1720, get_active_triangle_count(Ptr) -> u16),
        entry!(0x00a8_1730, get_strip_data(Ptr, u32, u32, u32, u32)),
        entry!(0x00a8_17c0, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a8_1800, get_rtti() -> Ptr),
        entry!(0x00a8_1810, set_active_vertex_count(Ptr, u32)),
        entry!(0x00a8_1820, set_active_triangle_count(Ptr, u32)),
        entry!(0x00a8_1830, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a8_1850, load_binary(Ptr, Ptr)),
        entry!(0x00a8_18b0, save_binary(Ptr, Ptr)),
        entry!(0x00a8_1910, get_viewer_strings(Ptr, Ptr)),
    ]
}
