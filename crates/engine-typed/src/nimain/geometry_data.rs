//! `NiGeometryData`: the 29 `gamebryo-027` functions (constructors, deleting destructor,
//! RTTI, group/consistency accessors, vertex locking/streams, equality, vertex sort,
//! streaming helpers and viewer strings).

use super::additional_geometry_data;
use super::helpers::{
    append_viewer_class_name, append_viewer_text, assign_ref_counted, ni_alloc, ni_sized_delete,
    stream_io_one, VIEWER_STRING_INT, VIEWER_STRING_POINTER, VIEWER_STRING_SHORT,
    VIEWER_STRING_UCHAR,
};
use super::object;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_quiet_bits};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiGeometryData` RTTI, vtable, size and statics.
const GEOMETRY_DATA_RTTI: u32 = 0x011f_4884;
const GEOMETRY_DATA_VTABLE: u32 = 0x0109_bf9c;
const GEOMETRY_DATA_SIZE: u32 = 0x40;
const GEOMETRY_GROUP: u32 = 0x011f_4880;
const NEXT_ID: u32 = 0x011a_9b14;

/// `NiGeometryData` field offsets and flag masks.
const FIELD_VERTEX_COUNT: u32 = 0x08;
const FIELD_ID: u32 = 0x0a;
const FIELD_DATA_FLAGS: u32 = 0x0c;
const FIELD_DIRTY_FLAGS: u32 = 0x0e;
const FIELD_BOUND: u32 = 0x10;
const FIELD_BOUND_RADIUS: u32 = 0x1c;
const FIELD_VERTICES: u32 = 0x20;
const FIELD_NORMALS: u32 = 0x24;
const FIELD_COLORS: u32 = 0x28;
const FIELD_TEXTURES: u32 = 0x2c;
const FIELD_ADDITIONAL_DATA: u32 = 0x30;
const FIELD_BUFFER_DATA: u32 = 0x34;
const FIELD_KEEP_FLAGS: u32 = 0x38;
const FIELD_COMPRESS_FLAGS: u32 = 0x39;
const FIELD_VB_LOCKED: u32 = 0x3a;
const FIELD_VB_LOCK_WRITE: u32 = 0x3b;
const FIELD_SAVE_VERTEX_DATA: u32 = 0x3c;
const ADDITIONAL_FLAGS_OFFSET: u32 = 0x2c;
const STREAM_FILE_VERSION: u32 = 0xd8;
const ADDITIONAL_LINK_VERSION: u32 = 0x0a03_0007;
const DIRTY_CONSISTENCY_KEEP_MASK: u16 = 0x8fff;
const DATA_FLAGS_PRESERVE_MASK: u16 = 0x0ffe;
const NBT_METHOD_MASK: u32 = 0xf000;

/// Virtual slots on `NiAdditionalGeometryData` / buffer data.
const SLOT_BUFFER_CONTAINS: u32 = 0x04;
const SLOT_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_IS_EQUAL: u32 = 0x5c;
const SLOT_GET_VIEWER_STRINGS: u32 = 0x60;
const SLOT_GET_VB_READY: u32 = 0x8c;

/// Callees not yet native.
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const BOUND_GET_VIEWER_STRING: u32 = 0x00a7_fb20;

/// Viewer-string field labels.
const LABEL_VERTICES: u32 = 0x0109_c14c;
const LABEL_VERTEX_PTR: u32 = 0x0109_c140;
const LABEL_NORMAL_PTR: u32 = 0x0109_c134;
const LABEL_NBT: u32 = 0x0109_c11c;
const LABEL_BOUND: u32 = 0x0109_c110;
const LABEL_COLOR_PTR: u32 = 0x0109_c104;
const LABEL_NUM_TEXTURE_SETS: u32 = 0x0109_c0f0;
const LABEL_TEXTURE_PTR: u32 = 0x0109_c0e4;
const LABEL_DIRTY_FLAGS: u32 = 0x0109_c0d4;
const LABEL_KEEP_FLAGS: u32 = 0x0109_c0c4;
const LABEL_COMPRESS_FLAGS: u32 = 0x0109_c0b0;
const LABEL_ADDITIONAL_DATA: u32 = 0x0109_c098;

fn low_u8(v: u32) -> u8 {
    v.to_le_bytes()[0]
}

fn low_u16(v: u32) -> u16 {
    let b = v.to_le_bytes();
    u16::from_le_bytes([b[0], b[1]])
}

fn additional_data_ready(e: &mut Engine, base: u32) -> bool {
    let additional = e.mem.u32(base + FIELD_ADDITIONAL_DATA);
    additional != 0 && e.vcall(additional, SLOT_GET_VB_READY, &args![]).bool()
}

fn both_or_neither(mine: u32, theirs: u32) -> bool {
    (mine == 0) == (theirs == 0)
}

/// Lexicographical x87 `FCOMPP` ordering on `count` floats (-1 if b > a, 1 if b < a; NaN skips).
fn float_order(e: &Engine, first: u32, second: u32, count: u32) -> i32 {
    for index in 0..count {
        let a = x87_load32(e.mem.u32(first.wrapping_add(4 * index)));
        let b = x87_load32(e.mem.u32(second.wrapping_add(4 * index)));
        if b > a {
            return -1;
        }
        if b < a {
            return 1;
        }
    }
    0
}

fn write_stream_answer(e: &mut Engine, out: u32, pointer: u32, stride: u32, flag: u8) {
    e.mem.set_u32(out, pointer);
    e.mem.set_u32(out + 4, stride);
    e.mem.set_u8(out + 8, flag);
}

fn query_additional_data(e: &mut Engine, additional: u32, kind: u32, locals: u32) {
    e.mem.set_u32(locals + 8, 0);
    typed_call!(
        super::FAMILY,
        0x00a7_2720,
        additional_geometry_data::get_data_stream(
            e,
            Ptr::new(additional),
            kind,
            Ptr::new(locals),
            Ptr::new(locals + 0x14),
            Ptr::new(locals + 0x0c),
            Ptr::new(locals + 0x10),
            Ptr::new(locals + 8),
            Ptr::new(locals + 4)
        )
    );
}

fn locked_array(
    e: &mut Engine,
    base: u32,
    out: u32,
    stream: impl FnOnce(&Engine, u32) -> u32,
    fallback_offset: u32,
    fallback_stride: u32,
) {
    if e.mem.u8(base + FIELD_VB_LOCKED) == 0 {
        return;
    }
    let additional = e.mem.u32(base + FIELD_ADDITIONAL_DATA);
    let (array, stride) = e.with_stack(0x18, |e, locals| {
        let l = locals.addr();
        if additional != 0 && e.vcall(additional, SLOT_GET_VB_READY, &args![]).bool() {
            let index = stream(e, additional);
            typed_call!(
                super::FAMILY,
                0x00a7_2720,
                additional_geometry_data::get_data_stream(
                    e,
                    Ptr::new(additional),
                    index,
                    Ptr::new(l),
                    Ptr::new(l + 0x14),
                    Ptr::new(l + 0x0c),
                    Ptr::new(l + 0x10),
                    Ptr::new(l + 8),
                    Ptr::new(l + 4)
                )
            );
        }
        (e.mem.u32(l), e.mem.u32(l + 4))
    });
    let (array, stride) = if array != 0 {
        (array, stride)
    } else {
        (e.mem.u32(base + fallback_offset), fallback_stride)
    };
    write_stream_answer(e, out, array, stride, 0);
}

fn additional_stream(e: &mut Engine, this: Ptr, out: Ptr, kind: u32) {
    let base = this.addr();
    if e.mem.u8(base + FIELD_VB_LOCKED) == 0 {
        return;
    }
    let additional = e.mem.u32(base + FIELD_ADDITIONAL_DATA);
    let (pointer, stride) = e.with_stack(0x18, |e, locals| {
        let l = locals.addr();
        e.mem.set_u32(l + 4, 0);
        e.mem.set_u32(l + 0x0c, 0);
        e.mem.set_u32(l, 0);
        if additional != 0
            && e.vcall(additional, SLOT_GET_VB_READY, &args![]).bool()
            && e.mem.u8(additional + ADDITIONAL_FLAGS_OFFSET) & 1 != 0
        {
            query_additional_data(e, additional, kind, l);
        }
        (e.mem.u32(l), e.mem.u32(l + 4))
    });
    write_stream_answer(e, out.addr(), pointer, stride, 0);
}

// Typed from 00a66970
pub fn float_order_arrays(e: &mut Engine, first: Ptr, second: Ptr, count: u32) -> i32 {
    float_order(e, first.addr(), second.addr(), count)
}

// Typed from 00a669c0
pub fn get_group(e: &mut Engine, _this: Ptr) -> u32 {
    e.mem.u32(GEOMETRY_GROUP)
}

// Typed from 00a669d0
pub fn set_group(e: &mut Engine, _this: Ptr, group: Ptr) {
    e.mem.set_u32(GEOMETRY_GROUP, group.addr());
}

// Typed from 00a66c00
pub fn contains_vertex_data(e: &mut Engine, this: Ptr, parameter: u32) -> bool {
    let base = this.addr();
    let other = e.mem.u32(base + FIELD_BUFFER_DATA);
    if other != 0
        && e.vcall(other, SLOT_BUFFER_CONTAINS, &args![parameter])
            .bool()
    {
        return true;
    }
    let sets = e.mem.u8(base + FIELD_DATA_FLAGS) & 1;
    match parameter {
        0 => e.mem.u32(base + FIELD_VERTICES) != 0,
        3 => e.mem.u32(base + FIELD_NORMALS) != 0,
        4 => e.mem.u32(base + FIELD_COLORS) != 0,
        5..=12 => e.mem.u32(base + FIELD_TEXTURES) != 0 && sets >= low_u8(parameter - 4),
        13 | 14 => {
            e.mem.u32(base + FIELD_NORMALS) != 0
                && u32::from(e.mem.u16(base + FIELD_DATA_FLAGS)) & NBT_METHOD_MASK != 0
        }
        _ => false,
    }
}

// Typed from 00a66db0
pub fn compare_vertices(e: &mut Engine, this: Ptr, first: u32, second: u32, mask: u32) -> i32 {
    let base = this.addr();
    let first = first & 0xffff;
    let second = second & 0xffff;
    if mask & 1 != 0 {
        let vertices = e.mem.u32(base + FIELD_VERTICES);
        let order = float_order(
            e,
            vertices.wrapping_add(12 * first),
            vertices.wrapping_add(12 * second),
            3,
        );
        if order != 0 {
            return order;
        }
    }
    let normals = e.mem.u32(base + FIELD_NORMALS);
    if normals != 0 && mask & 2 != 0 {
        let order = float_order(
            e,
            normals.wrapping_add(12 * first),
            normals.wrapping_add(12 * second),
            3,
        );
        if order != 0 {
            return order;
        }
    }
    let colors = e.mem.u32(base + FIELD_COLORS);
    if colors != 0 && mask & 4 != 0 {
        let order = float_order(
            e,
            colors.wrapping_add(16 * first),
            colors.wrapping_add(16 * second),
            4,
        );
        if order != 0 {
            return order;
        }
    }
    let textures = e.mem.u32(base + FIELD_TEXTURES);
    if textures != 0 && mask & 8 != 0 {
        let count = u32::from(e.mem.u16(base + FIELD_VERTEX_COUNT));
        let sets = e.mem.u16(base + FIELD_DATA_FLAGS) & 1;
        let mut offset = 0u32;
        let mut set = 0u16;
        while set < sets {
            let start = offset & 0xffff;
            let order = float_order(
                e,
                textures.wrapping_add(8 * (start + first)),
                textures.wrapping_add(8 * (start + second)),
                2,
            );
            if order != 0 {
                return order;
            }
            set += 1;
            offset = offset.wrapping_add(count);
        }
    }
    0
}

// Typed from 00a66f50
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a5_d2f0,
        object::register_streamables(e, this, stream)
    ) {
        return false;
    }
    let additional = e.mem.u32(this.addr() + FIELD_ADDITIONAL_DATA);
    if additional != 0
        && !e
            .vcall(additional, SLOT_REGISTER_STREAMABLES, &args![stream])
            .bool()
    {
        return false;
    }
    true
}

// Typed from 00a66f90
pub fn get_block_allocation_size(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let count = u32::from(e.mem.u16(base + FIELD_VERTEX_COUNT));
    let flags = u32::from(e.mem.u16(base + FIELD_DATA_FLAGS));
    let mut size = if e.mem.u32(base + FIELD_VERTICES) != 0 {
        count * 12
    } else {
        0
    };
    if e.mem.u32(base + FIELD_NORMALS) != 0 {
        let per_vertex = if flags & NBT_METHOD_MASK != 0 { 3 } else { 1 };
        size = size.wrapping_add(per_vertex * count * 12);
    }
    if e.mem.u32(base + FIELD_COLORS) != 0 {
        size = size.wrapping_add(count << 4);
    }
    if e.mem.u32(base + FIELD_TEXTURES) != 0 {
        size = size.wrapping_add((flags & 1) * count * 8);
    }
    let rest = typed_call!(leaf::FAMILY, 0x00e7_cd40, leaf::zero(e, this));
    rest.wrapping_add(size)
}

// Typed from 00a67020
pub fn copy_bound(e: &mut Engine, this: Ptr, bound: Ptr) {
    let out = bound.addr();
    if out == 0 {
        return;
    }
    let base = this.addr();
    let radius = x87_quiet_bits(e.mem.u32(base + FIELD_BOUND_RADIUS));
    for offset in [0u32, 4, 8] {
        let word = e.mem.u32(base + FIELD_BOUND + offset);
        e.mem.set_u32(out + offset, word);
    }
    e.mem.set_u32(out + 0x0c, radius);
}

// Typed from 00a67050
pub fn set_consistency(e: &mut Engine, this: Ptr, consistency: u32) {
    let base = this.addr();
    if !additional_data_ready(e, base) {
        let dirty = e.mem.u16(base + FIELD_DIRTY_FLAGS);
        e.mem.set_u16(
            base + FIELD_DIRTY_FLAGS,
            (dirty & DIRTY_CONSISTENCY_KEEP_MASK) | low_u16(consistency),
        );
    }
}

// Typed from 00a67260
pub fn set_additional_data(e: &mut Engine, this: Ptr, object: Ptr) {
    assign_ref_counted(e, this.addr() + FIELD_ADDITIONAL_DATA, object.addr());
}

// Typed from 00a672b0
pub fn median_of_three(
    e: &mut Engine,
    this: Ptr,
    indices: Ptr,
    mask: u32,
    low: i32,
    high: i32,
) -> u32 {
    let at = |e: &Engine, position: i32| {
        u32::from(
            e.mem.u16(
                indices
                    .addr()
                    .wrapping_add((position as u32).wrapping_mul(2)),
            ),
        )
    };
    let middle = at(e, low.wrapping_add(high) >> 1);
    let first = at(e, low);
    if typed_call!(
        super::FAMILY,
        0x00a6_6db0,
        compare_vertices(e, this, first, middle, mask)
    ) < 0
    {
        let last = at(e, high);
        if typed_call!(
            super::FAMILY,
            0x00a6_6db0,
            compare_vertices(e, this, middle, last, mask)
        ) < 0
        {
            return middle;
        }
        if typed_call!(
            super::FAMILY,
            0x00a6_6db0,
            compare_vertices(e, this, first, last, mask)
        ) < 0
        {
            return last;
        }
        return first;
    }
    let last = at(e, high);
    if typed_call!(
        super::FAMILY,
        0x00a6_6db0,
        compare_vertices(e, this, first, last, mask)
    ) < 0
    {
        return first;
    }
    if typed_call!(
        super::FAMILY,
        0x00a6_6db0,
        compare_vertices(e, this, middle, last, mask)
    ) < 0
    {
        last
    } else {
        middle
    }
}

// Typed from 00a67360
pub fn lock_vertex_buffers(e: &mut Engine, this: Ptr, write: u32) -> bool {
    let base = this.addr();
    if e.mem.u8(base + FIELD_VB_LOCKED) != 0 {
        return false;
    }
    let write_flag = low_u8(write);
    let additional = e.mem.u32(base + FIELD_ADDITIONAL_DATA);
    if additional != 0 && e.vcall(additional, SLOT_GET_VB_READY, &args![]).bool() {
        if write_flag != 0 {
            typed_call!(
                super::FAMILY,
                0x00a7_25d0,
                additional_geometry_data::end_data_block_change(e, Ptr::new(additional), 0)
            );
        } else {
            e.with_stack(4, |e, local| {
                typed_call!(
                    super::FAMILY,
                    0x00a7_2590,
                    additional_geometry_data::get_data_block_writable(
                        e,
                        Ptr::new(additional),
                        0,
                        local
                    )
                );
            });
        }
    }
    e.mem.set_u8(base + FIELD_VB_LOCK_WRITE, write_flag);
    e.mem.set_u8(base + FIELD_VB_LOCKED, 1);
    true
}

// Typed from 00a673d0
pub fn unlock_vertex_buffers(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u8(base + FIELD_VB_LOCKED) == 0 {
        return;
    }
    let additional = e.mem.u32(base + FIELD_ADDITIONAL_DATA);
    if additional != 0
        && e.vcall(additional, SLOT_GET_VB_READY, &args![]).bool()
        && e.mem.u8(base + FIELD_VB_LOCK_WRITE) == 0
    {
        typed_call!(
            super::FAMILY,
            0x00a7_25d0,
            additional_geometry_data::end_data_block_change(e, Ptr::new(additional), 0)
        );
    }
    e.mem.set_u8(base + FIELD_VB_LOCKED, 0);
}

// Typed from 00a67410
pub fn get_locked_vertices(e: &mut Engine, this: Ptr, out: Ptr) {
    locked_array(e, this.addr(), out.addr(), |_, _| 0, FIELD_VERTICES, 0x0c);
}

// Typed from 00a674b0
pub fn get_additional_stream_1(e: &mut Engine, this: Ptr, out: Ptr) {
    additional_stream(e, this, out, 1);
}

// Typed from 00a67530
pub fn get_additional_stream_2(e: &mut Engine, this: Ptr, out: Ptr) {
    additional_stream(e, this, out, 2);
}

// Typed from 00a675b0
pub fn get_locked_normals(e: &mut Engine, this: Ptr, out: Ptr) {
    let base = this.addr();
    if e.mem.u8(base + FIELD_VB_LOCKED) == 0 {
        return;
    }
    let additional = e.mem.u32(base + FIELD_ADDITIONAL_DATA);
    let found = e.with_stack(0x18, |e, locals| {
        let l = locals.addr();
        e.mem.set_u32(l + 4, 0);
        e.mem.set_u32(l + 0x0c, 0);
        e.mem.set_u32(l, 0);
        if additional == 0 {
            return None;
        }
        if e.vcall(additional, SLOT_GET_VB_READY, &args![]).bool() {
            let kind = ((e.mem.u32(additional + ADDITIONAL_FLAGS_OFFSET) & 1) * 2) | 1;
            query_additional_data(e, additional, kind, l);
        }
        let pointer = e.mem.u32(l);
        (pointer != 0).then(|| (pointer, e.mem.u32(l + 4)))
    });
    let (pointer, stride) = found.unwrap_or_else(|| (e.mem.u32(base + FIELD_NORMALS), 0x0c));
    write_stream_answer(e, out.addr(), pointer, stride, 0);
}

// Typed from 00a67660
pub fn get_locked_colors(e: &mut Engine, this: Ptr, out: Ptr) {
    let base = this.addr();
    if e.mem.u8(base + FIELD_VB_LOCKED) == 0 {
        return;
    }
    let additional = e.mem.u32(base + FIELD_ADDITIONAL_DATA);
    let mut flag = 0u8;
    let found = e.with_stack(0x18, |e, locals| {
        let l = locals.addr();
        e.mem.set_u32(l + 4, 0);
        e.mem.set_u32(l + 0x0c, 0);
        e.mem.set_u32(l, 0);
        if additional == 0 {
            return Some(None);
        }
        if e.vcall(additional, SLOT_GET_VB_READY, &args![]).bool() {
            let flags = e.mem.u32(additional + ADDITIONAL_FLAGS_OFFSET);
            if flags & 2 == 0 {
                return None;
            }
            let kind = u32::from(flags & 1 != 0) * 2 + 2;
            query_additional_data(e, additional, kind, l);
            if flags & 0x20 != 0 {
                flag = 1;
            }
        }
        let pointer = e.mem.u32(l);
        Some((pointer != 0).then(|| (pointer, e.mem.u32(l + 4))))
    });
    let Some(found) = found else {
        return;
    };
    let (pointer, stride) = found.unwrap_or_else(|| (e.mem.u32(base + FIELD_COLORS), 0x10));
    write_stream_answer(e, out.addr(), pointer, stride, flag);
}

// Typed from 00a67720
pub fn get_locked_textures(e: &mut Engine, this: Ptr, _set: u32, out: Ptr) {
    locked_array(
        e,
        this.addr(),
        out.addr(),
        |e, additional| {
            let mode = e.mem.u32(additional + ADDITIONAL_FLAGS_OFFSET);
            u32::from(mode & 1 != 0) * 2 + 2 + ((mode >> 1) & 1)
        },
        FIELD_TEXTURES,
        8,
    );
}

// Typed from 00a677e0
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, this, stream.addr())
    );
    if e.mem.u32(stream.addr() + STREAM_FILE_VERSION) >= ADDITIONAL_LINK_VERSION {
        let obj = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
        assign_ref_counted(e, this.addr() + FIELD_ADDITIONAL_DATA, obj);
    }
}

// Typed from 00a67840
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(super::FAMILY, 0x00a5_d470, object::is_equal(e, this, other)) {
        return false;
    }
    let t = this.addr();
    let o = other.addr();
    let count = e.mem.u16(t + FIELD_VERTEX_COUNT);
    if count != e.mem.u16(o.wrapping_add(FIELD_VERTEX_COUNT)) {
        return false;
    }
    let count = u32::from(count);
    let vertices = e.mem.u32(t + FIELD_VERTICES);
    if !both_or_neither(vertices, e.mem.u32(o.wrapping_add(FIELD_VERTICES)))
        || e.mem.u8(t + FIELD_KEEP_FLAGS) != e.mem.u8(o.wrapping_add(FIELD_KEEP_FLAGS))
        || e.mem.u8(t + FIELD_COMPRESS_FLAGS) != e.mem.u8(o.wrapping_add(FIELD_COMPRESS_FLAGS))
    {
        return false;
    }
    if vertices != 0 {
        let theirs = e.mem.u32(o.wrapping_add(FIELD_VERTICES));
        for index in 0..count {
            let off = index.wrapping_mul(12);
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_9090,
                crate::cell_refs::operations::multi_bound_marker_data_differs(
                    e,
                    Ptr::new(vertices.wrapping_add(off)),
                    Ptr::new(theirs.wrapping_add(off))
                )
            ) {
                return false;
            }
        }
    }
    let normals = e.mem.u32(t + FIELD_NORMALS);
    if !both_or_neither(normals, e.mem.u32(o.wrapping_add(FIELD_NORMALS))) {
        return false;
    }
    if normals != 0 {
        let method = e.mem.u16(t + FIELD_DATA_FLAGS) & 0xf000;
        if method != e.mem.u16(o.wrapping_add(FIELD_DATA_FLAGS)) & 0xf000 {
            return false;
        }
        let count = u32::from(e.mem.u16(t + FIELD_VERTEX_COUNT));
        let total = if method != 0 { count * 3 } else { count };
        let theirs = e.mem.u32(o.wrapping_add(FIELD_NORMALS));
        for index in 0..total {
            let off = index.wrapping_mul(12);
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_9090,
                crate::cell_refs::operations::multi_bound_marker_data_differs(
                    e,
                    Ptr::new(normals.wrapping_add(off)),
                    Ptr::new(theirs.wrapping_add(off))
                )
            ) {
                return false;
            }
        }
    }
    if typed_call!(
        crate::geometry::FAMILY,
        0x00a9_26b0,
        crate::geometry::vectors::unequal(
            e,
            Ptr::new(t + FIELD_BOUND),
            Ptr::new(o.wrapping_add(FIELD_BOUND))
        )
    ) & 0xff
        != 0
    {
        return false;
    }
    let colors = e.mem.u32(t + FIELD_COLORS);
    if colors != 0 && e.mem.u32(o.wrapping_add(FIELD_COLORS)) == 0 {
        return false;
    }
    if e.mem.u32(t + FIELD_TEXTURES) == 0 && e.mem.u32(o.wrapping_add(FIELD_TEXTURES)) != 0 {
        return false;
    }
    if colors != 0 {
        let count = u32::from(e.mem.u16(t + FIELD_VERTEX_COUNT));
        let theirs = e.mem.u32(o.wrapping_add(FIELD_COLORS));
        for index in 0..count {
            let off = index.wrapping_mul(16);
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_4c90,
                crate::cell_refs::operations::bgsprimitive_query(
                    e,
                    Ptr::new(colors.wrapping_add(off)),
                    Ptr::new(theirs.wrapping_add(off))
                )
            ) & 0xff
                != 0
            {
                return false;
            }
        }
    }
    let textures = e.mem.u32(t + FIELD_TEXTURES);
    if !both_or_neither(textures, e.mem.u32(o.wrapping_add(FIELD_TEXTURES))) {
        return false;
    }
    if textures != 0 {
        let flags = u32::from(e.mem.u16(t + FIELD_DATA_FLAGS));
        if (e.mem.u8(o.wrapping_add(FIELD_DATA_FLAGS)) ^ low_u8(flags)) & 1 != 0 {
            return false;
        }
        let total = (flags & 1) * u32::from(e.mem.u16(t + FIELD_VERTEX_COUNT));
        let theirs = e.mem.u32(o.wrapping_add(FIELD_TEXTURES));
        for index in 0..total {
            let off = index.wrapping_mul(8);
            if typed_call!(
                crate::forms::FAMILY,
                0x0051_c330,
                crate::forms::methods::tesobjecttree_test_pair_equals(
                    e,
                    Ptr::new(textures.wrapping_add(off)),
                    theirs.wrapping_add(off)
                )
            ) {
                return false;
            }
        }
    }
    let additional = e.mem.u32(t + FIELD_ADDITIONAL_DATA);
    let theirs = e.mem.u32(o.wrapping_add(FIELD_ADDITIONAL_DATA));
    if !both_or_neither(additional, theirs) {
        return false;
    }
    if additional != 0 && theirs != 0 && !e.vcall(additional, SLOT_IS_EQUAL, &args![theirs]).bool()
    {
        return false;
    }
    true
}

// Typed from 00a67aa0
pub fn read_texture_coords(e: &mut Engine, stream: Ptr, buffer: Ptr, count: u32) {
    e.with_stack(4, |e, slot| {
        stream_io_one(
            e,
            stream,
            false,
            buffer.addr(),
            count.wrapping_mul(8),
            slot.addr(),
            4,
        );
    });
}

// Typed from 00a67b20
#[allow(clippy::too_many_arguments)]
pub fn construct_with_data(
    e: &mut Engine,
    this: Ptr,
    vertex_count: u32,
    vertices: u32,
    normals: u32,
    colors: u32,
    textures: u32,
    texture_sets: u32,
    flags: u32,
) -> Ptr {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_d3a0,
        object::construct(e, this.cast())
    );
    e.mem
        .set_u16(base + FIELD_VERTEX_COUNT, low_u16(vertex_count));
    e.mem.set_u16(base + FIELD_DATA_FLAGS, 0);
    e.mem.set_u32(base + FIELD_VERTICES, vertices);
    e.mem.set_u16(base + FIELD_DIRTY_FLAGS, 0);
    e.mem.set_u32(base + FIELD_NORMALS, normals);
    e.mem.set_u32(base + FIELD_TEXTURES, textures);
    e.mem.set_u32(base + FIELD_COLORS, colors);
    e.mem.set_u32(base, GEOMETRY_DATA_VTABLE);
    e.mem.set_u32(base + FIELD_ADDITIONAL_DATA, 0);
    let data_flags = (e.mem.u16(base + FIELD_DATA_FLAGS) & DATA_FLAGS_PRESERVE_MASK)
        | low_u16(texture_sets & 1)
        | low_u16(flags);
    e.mem.set_u32(base + FIELD_BUFFER_DATA, 0);
    for offset in FIELD_KEEP_FLAGS..=FIELD_VB_LOCK_WRITE {
        e.mem.set_u8(base + offset, 0);
    }
    e.mem.set_u8(base + FIELD_SAVE_VERTEX_DATA, 1);
    e.mem.set_u16(base + FIELD_DATA_FLAGS, data_flags);
    let count = e.mem.u16(base + FIELD_VERTEX_COUNT);
    if count > 0 {
        let verts = e.mem.u32(base + FIELD_VERTICES);
        if verts != 0 {
            typed_call!(
                crate::geometry::FAMILY,
                0x00a7_ee30,
                crate::geometry::bound::compute_from_data(
                    e,
                    Ptr::new(base + FIELD_BOUND),
                    i32::from(count),
                    Ptr::new(verts)
                )
            );
        }
    }
    let id = e.mem.u16(NEXT_ID);
    e.mem.set_u16(base + FIELD_ID, id);
    let next = e.mem.u16(NEXT_ID).wrapping_add(1);
    e.mem.set_u16(NEXT_ID, next);
    if !additional_data_ready(e, base) {
        let dirty = e.mem.u16(base + FIELD_DIRTY_FLAGS);
        e.mem.set_u16(
            base + FIELD_DIRTY_FLAGS,
            dirty & DIRTY_CONSISTENCY_KEEP_MASK,
        );
    }
    this
}

// Typed from 00a67bf0
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(GEOMETRY_DATA_RTTI)
}

// Typed from 00a67c00
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_d3a0,
        object::construct(e, this.cast())
    );
    e.mem.set_u16(base + FIELD_DATA_FLAGS, 0);
    e.mem.set_u32(base, GEOMETRY_DATA_VTABLE);
    e.mem.set_u16(base + FIELD_VERTEX_COUNT, 0);
    e.mem.set_u16(base + FIELD_DIRTY_FLAGS, 0);
    for offset in (FIELD_VERTICES..=FIELD_BUFFER_DATA).step_by(4) {
        e.mem.set_u32(base + offset, 0);
    }
    for offset in FIELD_KEEP_FLAGS..=FIELD_VB_LOCK_WRITE {
        e.mem.set_u8(base + offset, 0);
    }
    e.mem.set_u8(base + FIELD_SAVE_VERTEX_DATA, 1);
    if !additional_data_ready(e, base) {
        let flags = e.mem.u16(base + FIELD_DIRTY_FLAGS);
        e.mem.set_u16(
            base + FIELD_DIRTY_FLAGS,
            flags & DIRTY_CONSISTENCY_KEEP_MASK,
        );
    }
    this
}

// Typed from 00a67dd0
pub fn quicksort_indices(e: &mut Engine, this: Ptr, indices: Ptr, mask: u32, low: i32, high: i32) {
    let a = indices.addr();
    let at = |e: &Engine, position: i32| {
        u32::from(e.mem.u16(a.wrapping_add((position as u32).wrapping_mul(2))))
    };
    let (mut low, mut high) = (low, high);
    while high > low {
        let pivot = typed_call!(
            super::FAMILY,
            0x00a6_72b0,
            median_of_three(e, this, indices, mask, low, high)
        );
        let mut i = low.wrapping_sub(1);
        let mut j = high.wrapping_add(1);
        loop {
            loop {
                j = j.wrapping_sub(1);
                let item = at(e, j);
                if typed_call!(
                    super::FAMILY,
                    0x00a6_6db0,
                    compare_vertices(e, this, pivot, item, mask)
                ) >= 0
                {
                    break;
                }
            }
            loop {
                i = i.wrapping_add(1);
                let item = at(e, i);
                if typed_call!(
                    super::FAMILY,
                    0x00a6_6db0,
                    compare_vertices(e, this, item, pivot, mask)
                ) >= 0
                {
                    break;
                }
            }
            if i >= j {
                break;
            }
            let (from, to) = (at(e, i), at(e, j));
            e.mem
                .set_u16(a.wrapping_add((i as u32).wrapping_mul(2)), low_u16(to));
            e.mem
                .set_u16(a.wrapping_add((j as u32).wrapping_mul(2)), low_u16(from));
        }
        if j == high {
            high = j.wrapping_sub(1);
        } else {
            typed_call!(
                super::FAMILY,
                0x00a6_7dd0,
                quicksort_indices(e, this, indices, mask, low, j)
            );
            low = j.wrapping_add(1);
        }
    }
}

// Typed from 00a68800
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::geometry::FAMILY,
        0x00a6_7c70,
        crate::geometry::lifecycle::destruct(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), GEOMETRY_DATA_SIZE);
    }
    this
}

// Typed from 00a68820
pub fn sort_vertices(e: &mut Engine, this: Ptr, order: Ptr, inverse: Ptr, mask: u32) {
    let base = this.addr();
    let count = e.mem.u16(base + FIELD_VERTEX_COUNT);
    let bytes = u32::from(count) * 2;
    let block = ni_alloc(e, bytes);
    e.mem.set_u32(order.addr(), block);
    let block = ni_alloc(e, bytes);
    e.mem.set_u32(inverse.addr(), block);
    let mut index = 0u16;
    while index < count {
        let array = e.mem.u32(order.addr());
        e.mem
            .set_u16(array.wrapping_add(2 * u32::from(index)), index);
        index += 1;
    }
    let array = e.mem.u32(order.addr());
    let high = u32::from(count).wrapping_sub(1) as i32;
    typed_call!(
        super::FAMILY,
        0x00a6_7dd0,
        quicksort_indices(e, this, Ptr::new(array), mask, 0, high)
    );
    let mut index = 0u16;
    while index < count {
        let array = e.mem.u32(order.addr());
        let at = e.mem.u16(array.wrapping_add(2 * u32::from(index)));
        let back = e.mem.u32(inverse.addr());
        e.mem.set_u16(back.wrapping_add(2 * u32::from(at)), index);
        index += 1;
    }
}

// Typed from 00a688b0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_d6e0,
        object::get_viewer_strings(e, this, strings.cast())
    );
    append_viewer_class_name(e, GEOMETRY_DATA_RTTI, strings);
    let count = u32::from(e.mem.u16(base + FIELD_VERTEX_COUNT));
    let text = e
        .call(VIEWER_STRING_SHORT, &args![LABEL_VERTICES, count])
        .u32();
    append_viewer_text(e, strings, text);
    for (label, offset) in [
        (LABEL_VERTEX_PTR, FIELD_VERTICES),
        (LABEL_NORMAL_PTR, FIELD_NORMALS),
    ] {
        let pointer = e.mem.u32(base + offset);
        let text = e.call(VIEWER_STRING_POINTER, &args![label, pointer]).u32();
        append_viewer_text(e, strings, text);
    }
    let method = u32::from(e.mem.u16(base + FIELD_DATA_FLAGS)) & NBT_METHOD_MASK;
    let text = e.call(VIEWER_STRING_INT, &args![LABEL_NBT, method]).u32();
    append_viewer_text(e, strings, text);
    let text = e
        .call(
            BOUND_GET_VIEWER_STRING,
            &args![base + FIELD_BOUND, LABEL_BOUND],
        )
        .u32();
    append_viewer_text(e, strings, text);
    let colors = e.mem.u32(base + FIELD_COLORS);
    let text = e
        .call(VIEWER_STRING_POINTER, &args![LABEL_COLOR_PTR, colors])
        .u32();
    append_viewer_text(e, strings, text);
    let sets = u32::from(e.mem.u16(base + FIELD_DATA_FLAGS) & 1);
    let text = e
        .call(VIEWER_STRING_SHORT, &args![LABEL_NUM_TEXTURE_SETS, sets])
        .u32();
    append_viewer_text(e, strings, text);
    let textures = e.mem.u32(base + FIELD_TEXTURES);
    let text = e
        .call(VIEWER_STRING_POINTER, &args![LABEL_TEXTURE_PTR, textures])
        .u32();
    append_viewer_text(e, strings, text);
    let dirty = u32::from(e.mem.u16(base + FIELD_DIRTY_FLAGS));
    let text = e
        .call(VIEWER_STRING_SHORT, &args![LABEL_DIRTY_FLAGS, dirty])
        .u32();
    append_viewer_text(e, strings, text);
    for (label, offset) in [
        (LABEL_KEEP_FLAGS, FIELD_KEEP_FLAGS),
        (LABEL_COMPRESS_FLAGS, FIELD_COMPRESS_FLAGS),
    ] {
        let byte = u32::from(e.mem.u8(base + offset));
        let text = e.call(VIEWER_STRING_UCHAR, &args![label, byte]).u32();
        append_viewer_text(e, strings, text);
    }
    let additional = e.mem.u32(base + FIELD_ADDITIONAL_DATA);
    if additional != 0 {
        e.vcall(additional, SLOT_GET_VIEWER_STRINGS, &args![strings]);
        return;
    }
    let text = e
        .call(VIEWER_STRING_INT, &args![LABEL_ADDITIONAL_DATA, 0u32])
        .u32();
    append_viewer_text(e, strings, text);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a6_6970, float_order_arrays(Ptr, Ptr, u32) -> i32),
        entry!(0x00a6_69c0, get_group(Ptr) -> u32),
        entry!(0x00a6_69d0, set_group(Ptr, Ptr)),
        entry!(0x00a6_6c00, contains_vertex_data(Ptr, u32) -> bool),
        entry!(0x00a6_6db0, compare_vertices(Ptr, u32, u32, u32) -> i32),
        entry!(0x00a6_6f50, register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a6_6f90, get_block_allocation_size(Ptr) -> u32),
        entry!(0x00a6_7020, copy_bound(Ptr, Ptr)),
        entry!(0x00a6_7050, set_consistency(Ptr, u32)),
        entry!(0x00a6_7260, set_additional_data(Ptr, Ptr)),
        entry!(0x00a6_72b0, median_of_three(Ptr, Ptr, u32, i32, i32) -> u32),
        entry!(0x00a6_7360, lock_vertex_buffers(Ptr, u32) -> bool),
        entry!(0x00a6_73d0, unlock_vertex_buffers(Ptr)),
        entry!(0x00a6_7410, get_locked_vertices(Ptr, Ptr)),
        entry!(0x00a6_74b0, get_additional_stream_1(Ptr, Ptr)),
        entry!(0x00a6_7530, get_additional_stream_2(Ptr, Ptr)),
        entry!(0x00a6_75b0, get_locked_normals(Ptr, Ptr)),
        entry!(0x00a6_7660, get_locked_colors(Ptr, Ptr)),
        entry!(0x00a6_7720, get_locked_textures(Ptr, u32, Ptr)),
        entry!(0x00a6_77e0, link_object(Ptr, Ptr)),
        entry!(0x00a6_7840, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a6_7aa0, read_texture_coords(Ptr, Ptr, u32)),
        entry!(
            0x00a6_7b20,
            construct_with_data(Ptr, u32, u32, u32, u32, u32, u32, u32) -> Ptr
        ),
        entry!(0x00a6_7bf0, get_rtti() -> Ptr),
        entry!(0x00a6_7c00, construct(Ptr) -> Ptr),
        entry!(0x00a6_7dd0, quicksort_indices(Ptr, Ptr, u32, i32, i32)),
        entry!(0x00a6_8800, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a6_8820, sort_vertices(Ptr, Ptr, Ptr, u32)),
        entry!(0x00a6_88b0, get_viewer_strings(Ptr, Ptr)),
    ]
}
