//! `NiScreenElementsData`: constructors, polygon insertion, rectangle/UV setters, bound update,
//! equality, binary I/O and viewer strings (`00a87900`..`00a886f0`, 12 functions).

use super::helpers::{
    append_slot_viewer_text, guarded_alloc_size, low_u16, ni_alloc, ni_free, ni_new,
    ni_sized_delete, same_bytes, stream_io_one, viewer_class_name, viewer_ptr, viewer_u16,
};
use super::tri_shape_data;
use engine_core::ptr::Ptr;
use engine_core::x87::{
    fistp_chop, x87_add, x87_div, x87_load32, x87_m32, x87_quiet_bits, x87_store32,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const SCREEN_ELEMENTS_DATA_RTTI: u32 = 0x011f_5b50;
const SCREEN_ELEMENTS_DATA_VTABLE: u32 = 0x0109_ea94;
const SCREEN_ELEMENTS_DATA_SIZE: u32 = 0x70;

const FIELD_VERTICES: u32 = 0x08;
const FIELD_DATA_FLAGS: u32 = 0x0c;
const FIELD_BOUND: u32 = 0x10;
const FIELD_VERTEX_PTR: u32 = 0x20;
const FIELD_NORMAL_PTR: u32 = 0x24;
const FIELD_COLOR_PTR: u32 = 0x28;
const FIELD_TEXTURE_PTR: u32 = 0x2c;
const FIELD_TRIANGLES: u32 = 0x40;
const FIELD_TRI_LIST_LENGTH: u32 = 0x44;
const FIELD_TRI_LIST: u32 = 0x48;
const FIELD_POLYGONS: u32 = 0x58;
const FIELD_INDEXER: u32 = 0x5c;
const FIELD_MAX_POLYGONS: u32 = 0x60;
const FIELD_POLYGON_GROW: u32 = 0x62;
const FIELD_POLYGON_COUNT: u32 = 0x64;
const FIELD_MAX_VERTICES: u32 = 0x66;
const FIELD_VERTEX_GROW: u32 = 0x68;
const FIELD_MAX_INDICES: u32 = 0x6a;
const FIELD_INDEX_GROW: u32 = 0x6c;
const FIELD_BOUND_NEEDS_UPDATE: u32 = 0x6e;

const POLYGON_STRIDE: u32 = 8;
const VERTEX_STRIDE: u32 = 0x0c;
const COLOR_STRIDE: u32 = 0x10;
const UV_STRIDE: u32 = 8;
const INDEX_STRIDE: u32 = 2;
const TRIANGLE_BYTES: u32 = 6;
const FREE_INDEXER_SENTINEL: u16 = 0xffff;

const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_FREE: u32 = 0x00aa_4060;
const NORMAL_DEFAULT: u32 = 0x011a_9484;
const HALF_DOUBLE: u32 = 0x0101_1588;

const NAME_POLYGONS: u32 = 0x0109_ebc8;
const NAME_INDEXER: u32 = 0x0109_ebb8;
const NAMES_COUNTS: [u32; 7] = [
    0x0109_eba4,
    0x0109_eb98,
    0x0109_eb88,
    0x0109_eb74,
    0x0109_eb68,
    0x0109_eb54,
    0x0109_eb48,
];

fn memory_allocate(e: &mut Engine, size: u32) -> u32 {
    e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32()
}

fn memory_free(e: &mut Engine, block: u32) {
    e.call(MEMORY_FREE, &args![MEMORY_MANAGER, block]);
}

fn copy_bytes(e: &mut Engine, dst: u32, src: u32, bytes: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(e, dst, src, bytes)
    );
}

fn grown_capacity(e: &Engine, excess: i32, grow_by: u16, maximum: u16) -> u16 {
    let quotient = x87_store32(x87_div(f64::from(excess), f64::from(grow_by)));
    let half = f64::from_bits(e.mem.u64(HALF_DOUBLE));
    let blocks = low_u16(u32::from_ne_bytes(
        fistp_chop(x87_add(x87_load32(quotient), half)).to_ne_bytes(),
    ));
    blocks
        .wrapping_add(1)
        .wrapping_mul(grow_by)
        .wrapping_add(maximum)
}

fn rectangle_polygon(e: &Engine, this: Ptr, handle: i32) -> Option<u32> {
    let at = this.addr();
    if handle < 0 || handle >= i32::from(e.mem.u16(at + FIELD_MAX_POLYGONS)) {
        return None;
    }
    let idx = u32::from_ne_bytes(handle.to_ne_bytes());
    let indexer = e.mem.u32(at + FIELD_INDEXER);
    let polygon = e.mem.u16(indexer.wrapping_add(idx * INDEX_STRIDE));
    if polygon == FREE_INDEXER_SENTINEL {
        return None;
    }
    let record = e
        .mem
        .u32(at + FIELD_POLYGONS)
        .wrapping_add(u32::from(polygon) * POLYGON_STRIDE);
    (e.mem.u16(record) == 4).then_some(record)
}

// Typed from 00a87900
pub fn update_bound(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    let count = e.mem.u16(at + FIELD_VERTICES);
    e.mem.set_u8(at + FIELD_BOUND_NEEDS_UPDATE, 0);
    if count > 0 {
        let vertices = e.mem.u32(at + FIELD_VERTEX_PTR);
        typed_call!(
            crate::geometry::FAMILY,
            0x00a7_ee30,
            crate::geometry::bound::compute_from_data(
                e,
                Ptr::new(at + FIELD_BOUND),
                i32::from(count),
                Ptr::new(vertices)
            )
        );
    }
}

// Typed from 00a87920
pub fn create_object(e: &mut Engine) -> Ptr {
    let block = ni_new(e, SCREEN_ELEMENTS_DATA_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    let this = Ptr::new(block);
    typed_call!(
        super::FAMILY,
        0x00a7_b690,
        tri_shape_data::construct_default(e, this)
    );
    e.mem.set_u16(block + FIELD_MAX_POLYGONS, 0);
    e.mem.set_u16(block + FIELD_MAX_VERTICES, 0);
    e.mem.set_u16(block + FIELD_INDEX_GROW, 0);
    e.mem.set_u8(block + FIELD_BOUND_NEEDS_UPDATE, 0);
    e.mem.set_u32(block, SCREEN_ELEMENTS_DATA_VTABLE);
    e.mem.set_u32(block + FIELD_POLYGONS, 0);
    e.mem.set_u32(block + FIELD_INDEXER, 0);
    e.mem.set_u16(block + FIELD_POLYGON_GROW, 0);
    e.mem.set_u16(block + FIELD_POLYGON_COUNT, 0);
    e.mem.set_u16(block + FIELD_VERTEX_GROW, 0);
    e.mem.set_u16(block + FIELD_MAX_INDICES, 0);
    this
}

// Typed from 00a87980
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a7_b7e0,
        tri_shape_data::is_equal(e, this, other)
    ) {
        return false;
    }
    let me = this.addr();
    let them = other.addr();
    for offset in (FIELD_MAX_POLYGONS..=FIELD_INDEX_GROW).step_by(2) {
        if e.mem.u16(me + offset) != e.mem.u16(them + offset) {
            return false;
        }
    }
    let maximum = u32::from(e.mem.u16(me + FIELD_MAX_POLYGONS));
    if !same_bytes(
        e,
        e.mem.u32(me + FIELD_POLYGONS),
        e.mem.u32(them + FIELD_POLYGONS),
        maximum * POLYGON_STRIDE,
    ) {
        return false;
    }
    same_bytes(
        e,
        e.mem.u32(me + FIELD_INDEXER),
        e.mem.u32(them + FIELD_INDEXER),
        maximum * INDEX_STRIDE,
    )
}

// Typed from 00a87a90
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(SCREEN_ELEMENTS_DATA_RTTI)
}

// Typed from 00a87aa0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let at = this.addr();
    let polygons = e.mem.u32(at + FIELD_POLYGONS);
    e.mem.set_u32(at, SCREEN_ELEMENTS_DATA_VTABLE);
    ni_free(e, polygons);
    let indexer = e.mem.u32(at + FIELD_INDEXER);
    ni_free(e, indexer);
    typed_call!(
        super::FAMILY,
        0x00a7_b8c0,
        tri_shape_data::destruct(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, at, SCREEN_ELEMENTS_DATA_SIZE);
    }
    this
}

// Typed from 00a87ae0
pub fn insert(
    e: &mut Engine,
    this: Ptr,
    vertex_count: u32,
    triangle_count: u32,
    indices: u32,
) -> u32 {
    let at = this.addr();
    let vertex_count = low_u16(vertex_count);
    if vertex_count < 3 {
        return u32::MAX;
    }
    let mut triangles = triangle_count;
    if low_u16(triangles) != 0 && indices == 0 {
        return u32::MAX;
    }
    if low_u16(triangles) == 0 {
        triangles = u32::from(vertex_count.wrapping_sub(2));
    }

    let polygon = e.mem.u16(at + FIELD_POLYGON_COUNT);
    let mut handle = u32::from(polygon);
    let maximum = e.mem.u16(at + FIELD_MAX_POLYGONS);
    e.mem
        .set_u16(at + FIELD_POLYGON_COUNT, polygon.wrapping_add(1));
    if polygon.wrapping_add(1) > maximum {
        let grown = e.mem.u16(at + FIELD_POLYGON_GROW).wrapping_add(maximum);
        let capacity = u32::from(grown);
        let array = ni_alloc(e, capacity * POLYGON_STRIDE);
        let old_bytes = u32::from(e.mem.u16(at + FIELD_MAX_POLYGONS)) * POLYGON_STRIDE;
        let old = e.mem.u32(at + FIELD_POLYGONS);
        copy_bytes(e, array, old, old_bytes);
        let old = e.mem.u32(at + FIELD_POLYGONS);
        ni_free(e, old);
        e.mem.set_u32(at + FIELD_POLYGONS, array);
        let indexer = ni_alloc(e, capacity * INDEX_STRIDE);
        let old_count = u32::from(e.mem.u16(at + FIELD_MAX_POLYGONS));
        let old = e.mem.u32(at + FIELD_INDEXER);
        copy_bytes(e, indexer, old, old_count * INDEX_STRIDE);
        let old_count = u32::from(e.mem.u16(at + FIELD_MAX_POLYGONS));
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(
                e,
                indexer.wrapping_add(old_count * INDEX_STRIDE),
                0xff,
                capacity.wrapping_sub(old_count).wrapping_mul(INDEX_STRIDE)
            )
        );
        let old = e.mem.u32(at + FIELD_INDEXER);
        ni_free(e, old);
        e.mem.set_u32(at + FIELD_INDEXER, indexer);
        e.mem.set_u16(at + FIELD_MAX_POLYGONS, grown);
    }

    let record = e
        .mem
        .u32(at + FIELD_POLYGONS)
        .wrapping_add(u32::from(low_u16(handle)) * POLYGON_STRIDE);
    e.mem.set_u16(record, vertex_count);
    let first_vertex = e.mem.u16(at + FIELD_VERTICES);
    e.mem.set_u16(record + 2, first_vertex);
    let tri_u16 = low_u16(triangles);
    e.mem.set_u16(record + 4, tri_u16);
    let first_index = e.mem.u16(at + FIELD_TRIANGLES).wrapping_mul(3);
    e.mem.set_u16(record + 6, first_index);

    let mut slot = 0u16;
    while slot < e.mem.u16(at + FIELD_POLYGON_COUNT) {
        let indexer = e.mem.u32(at + FIELD_INDEXER);
        let slot_addr = indexer.wrapping_add(u32::from(slot) * INDEX_STRIDE);
        if e.mem.u16(slot_addr) == FREE_INDEXER_SENTINEL {
            e.mem.set_u16(slot_addr, low_u16(handle));
            handle = u32::from(slot);
            break;
        }
        slot = slot.wrapping_add(1);
    }

    let added = e.mem.u16(record);
    let vertices = e.mem.u16(at + FIELD_VERTICES).wrapping_add(added);
    e.mem.set_u16(at + FIELD_VERTICES, vertices);
    let maximum = e.mem.u16(at + FIELD_MAX_VERTICES);
    let excess = i32::from(vertices) - i32::from(maximum);
    if excess > 0 {
        let grow_by = e.mem.u16(at + FIELD_VERTEX_GROW);
        let capacity = grown_capacity(e, excess, grow_by, maximum);
        let count = u32::from(capacity);
        let block = memory_allocate(e, guarded_alloc_size(count, VERTEX_STRIDE));
        let old_bytes = u32::from(e.mem.u16(at + FIELD_MAX_VERTICES)) * VERTEX_STRIDE;
        let old = e.mem.u32(at + FIELD_VERTEX_PTR);
        copy_bytes(e, block, old, old_bytes);
        let old = e.mem.u32(at + FIELD_VERTEX_PTR);
        memory_free(e, old);
        e.mem.set_u32(at + FIELD_VERTEX_PTR, block);
        if e.mem.u32(at + FIELD_NORMAL_PTR) != 0 {
            let block = memory_allocate(e, guarded_alloc_size(count, VERTEX_STRIDE));
            let old = e.mem.u32(at + FIELD_NORMAL_PTR);
            copy_bytes(e, block, old, old_bytes);
            let old = e.mem.u32(at + FIELD_NORMAL_PTR);
            memory_free(e, old);
            e.mem.set_u32(at + FIELD_NORMAL_PTR, block);
            let first = e.mem.u16(at + FIELD_MAX_VERTICES);
            if first < capacity {
                let normals = e.mem.u32(at + FIELD_NORMAL_PTR);
                let mut cur = normals.wrapping_add(u32::from(first) * VERTEX_STRIDE);
                let mut left = capacity.wrapping_sub(first);
                loop {
                    for offset in [0u32, 4, 8] {
                        let bits = e.mem.u32(NORMAL_DEFAULT + offset);
                        e.mem.set_u32(cur + offset, x87_store32(-x87_load32(bits)));
                    }
                    cur = cur.wrapping_add(VERTEX_STRIDE);
                    left = left.wrapping_sub(1);
                    if left == 0 {
                        break;
                    }
                }
            }
        }
        if e.mem.u32(at + FIELD_COLOR_PTR) != 0 {
            let block = memory_allocate(e, guarded_alloc_size(count, COLOR_STRIDE));
            if block != 0 {
                let zero = 0.0f32.to_bits();
                for index in 0..count {
                    for offset in [0u32, 4, 8, 0x0c] {
                        e.mem.set_u32(block + index * COLOR_STRIDE + offset, zero);
                    }
                }
            }
            let old_bytes = u32::from(e.mem.u16(at + FIELD_MAX_VERTICES)) << 4;
            let old = e.mem.u32(at + FIELD_COLOR_PTR);
            copy_bytes(e, block, old, old_bytes);
            let old = e.mem.u32(at + FIELD_COLOR_PTR);
            memory_free(e, old);
            e.mem.set_u32(at + FIELD_COLOR_PTR, block);
        }
        let sets = u32::from(e.mem.u16(at + FIELD_DATA_FLAGS) & 1);
        if sets != 0 {
            let block = memory_allocate(e, guarded_alloc_size(sets.wrapping_mul(count), UV_STRIDE));
            let set_bytes = u32::from(e.mem.u16(at + FIELD_MAX_VERTICES)) * UV_STRIDE;
            for set in 0..sets {
                let offset = u32::from(e.mem.u16(at + FIELD_VERTICES))
                    .wrapping_mul(set)
                    .wrapping_mul(UV_STRIDE);
                let textures = e.mem.u32(at + FIELD_TEXTURE_PTR);
                copy_bytes(
                    e,
                    offset.wrapping_add(block),
                    textures.wrapping_add(offset),
                    set_bytes,
                );
            }
            let old = e.mem.u32(at + FIELD_TEXTURE_PTR);
            memory_free(e, old);
            e.mem.set_u32(at + FIELD_TEXTURE_PTR, block);
        }
        e.mem.set_u16(at + FIELD_MAX_VERTICES, capacity);
    }

    let total = e.mem.u16(at + FIELD_TRIANGLES).wrapping_add(tri_u16);
    e.mem.set_u16(at + FIELD_TRIANGLES, total);
    let index_count = u32::from(tri_u16) * 3;
    let length = e
        .mem
        .u32(at + FIELD_TRI_LIST_LENGTH)
        .wrapping_add(index_count);
    e.mem.set_u32(at + FIELD_TRI_LIST_LENGTH, length);
    let maximum = e.mem.u16(at + FIELD_MAX_INDICES);
    let excess = i32::from(total) * 3 - i32::from(maximum);
    if excess > 0 {
        let grow_by = e.mem.u16(at + FIELD_INDEX_GROW);
        let capacity = grown_capacity(e, excess, grow_by, maximum);
        let list = ni_alloc(e, u32::from(capacity) * INDEX_STRIDE);
        let old_bytes = u32::from(e.mem.u16(at + FIELD_MAX_INDICES)) * INDEX_STRIDE;
        let old = e.mem.u32(at + FIELD_TRI_LIST);
        copy_bytes(e, list, old, old_bytes);
        let old = e.mem.u32(at + FIELD_TRI_LIST);
        ni_free(e, old);
        e.mem.set_u32(at + FIELD_TRI_LIST, list);
        e.mem.set_u16(at + FIELD_MAX_INDICES, capacity);
    }

    let first_index = u32::from(e.mem.u16(record + 6));
    let mut destination = e
        .mem
        .u32(at + FIELD_TRI_LIST)
        .wrapping_add(first_index * INDEX_STRIDE);
    if indices != 0 {
        copy_bytes(e, destination, indices, u32::from(tri_u16) * TRIANGLE_BYTES);
        let distance = indices.wrapping_sub(destination);
        let mut left = index_count;
        while left != 0 {
            let value = e
                .mem
                .u16(distance.wrapping_add(destination))
                .wrapping_add(e.mem.u16(record + 2));
            destination = destination.wrapping_add(INDEX_STRIDE);
            left -= 1;
            e.mem.set_u16(destination.wrapping_sub(INDEX_STRIDE), value);
        }
    } else {
        let mut index = 0u16;
        while index < tri_u16 {
            let first = e.mem.u16(record + 2);
            e.mem.set_u16(destination, first);
            let second = e.mem.u16(record + 2).wrapping_add(index).wrapping_add(1);
            e.mem.set_u16(destination + 2, second);
            let third = e.mem.u16(record + 2).wrapping_add(index).wrapping_add(2);
            e.mem.set_u16(destination + 4, third);
            index = index.wrapping_add(1);
            destination = destination.wrapping_add(TRIANGLE_BYTES);
        }
    }
    typed_call!(
        crate::particles::FAMILY,
        0x00a6_7090,
        crate::particles::data::mark_as_changed(e, this, 1)
    );
    u32::from(low_u16(handle))
}

// Typed from 00a88020
pub fn set_rectangle(
    e: &mut Engine,
    this: Ptr,
    handle: i32,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
) -> bool {
    let Some(record) = rectangle_polygon(e, this, handle) else {
        return false;
    };
    let at = this.addr();
    let first = u32::from(e.mem.u16(record + 2));
    let x0 = x87_load32(x.to_bits());
    let right = x87_store32(x87_add(x0, x87_m32(width.to_bits())));
    let y0 = x87_load32(y.to_bits());
    let bottom = x87_store32(x87_add(y0, x87_m32(height.to_bits())));
    let x_bits = x87_store32(x0);
    let y_bits = x87_store32(y0);
    let zero = 0.0f32.to_bits();
    let corners = [
        [x_bits, y_bits, zero],
        [x_bits, x87_store32(x87_load32(bottom)), zero],
        [
            x87_store32(x87_load32(right)),
            x87_store32(x87_load32(bottom)),
            zero,
        ],
        [x87_store32(x87_load32(right)), y_bits, zero],
    ];
    for (corner, values) in corners.iter().enumerate() {
        let corner_off = (first + u32::try_from(corner).unwrap_or(0)) * VERTEX_STRIDE;
        for (component, value) in values.iter().enumerate() {
            let vertices = e.mem.u32(at + FIELD_VERTEX_PTR);
            e.mem.set_u32(
                vertices.wrapping_add(corner_off + 4 * u32::try_from(component).unwrap_or(0)),
                *value,
            );
        }
    }
    typed_call!(
        crate::particles::FAMILY,
        0x00a6_7090,
        crate::particles::data::mark_as_changed(e, this, 1)
    );
    e.mem.set_u8(at + FIELD_BOUND_NEEDS_UPDATE, 1);
    true
}

// Typed from 00a88130
#[allow(clippy::too_many_arguments)]
pub fn set_textures(
    e: &mut Engine,
    this: Ptr,
    handle: i32,
    set: u32,
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
) -> bool {
    let at = this.addr();
    if e.mem.u32(at + FIELD_TEXTURE_PTR) == 0 {
        return false;
    }
    let Some(record) = rectangle_polygon(e, this, handle) else {
        return false;
    };
    if low_u16(set) >= e.mem.u16(at + FIELD_DATA_FLAGS) & 1 {
        return false;
    }
    let textures = typed_call!(
        crate::geometry::FAMILY,
        0x00a6_6960,
        crate::geometry::pack::texture_set(e, this, set)
    );
    let first = u32::from(e.mem.u16(record + 2));
    let dst = textures.wrapping_add(first * UV_STRIDE);
    let (left, top, right, bottom) = (
        x87_quiet_bits(left.to_bits()),
        x87_quiet_bits(top.to_bits()),
        x87_quiet_bits(right.to_bits()),
        x87_quiet_bits(bottom.to_bits()),
    );
    for (offset, value) in [
        (0u32, left),
        (4, top),
        (8, left),
        (0x0c, bottom),
        (0x10, right),
        (0x18, right),
        (0x14, bottom),
        (0x1c, top),
    ] {
        e.mem.set_u32(dst + offset, value);
    }
    typed_call!(
        crate::particles::FAMILY,
        0x00a6_7090,
        crate::particles::data::mark_as_changed(e, this, 8)
    );
    true
}

// Typed from 00a881e0
#[allow(clippy::too_many_arguments)]
pub fn construct(
    e: &mut Engine,
    this: Ptr,
    with_normals: u8,
    with_colors: u8,
    texture_sets: u16,
    max_polygons: i32,
    polygon_grow_by: i32,
    max_vertices: i32,
    vertex_grow_by: i32,
    max_triangles: i32,
    triangle_grow_by: i32,
) -> Ptr {
    let at = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a7_b690,
        tri_shape_data::construct_default(e, this)
    );
    e.mem.set_u32(at, SCREEN_ELEMENTS_DATA_VTABLE);

    let max_p = low_u16(u32::from_ne_bytes(max_polygons.max(1).to_ne_bytes()));
    e.mem.set_u16(at + FIELD_MAX_POLYGONS, max_p);
    let grow_p = low_u16(u32::from_ne_bytes(polygon_grow_by.max(1).to_ne_bytes()));
    e.mem.set_u16(at + FIELD_POLYGON_GROW, grow_p);
    e.mem.set_u16(at + FIELD_POLYGON_COUNT, 0);

    let polygons = ni_alloc(e, u32::from(max_p) * POLYGON_STRIDE);
    e.mem.set_u32(at + FIELD_POLYGONS, polygons);
    let indexer_bytes = u32::from(e.mem.u16(at + FIELD_MAX_POLYGONS)) * INDEX_STRIDE;
    let indexer = ni_alloc(e, indexer_bytes);
    let indexer_bytes = u32::from(e.mem.u16(at + FIELD_MAX_POLYGONS)) * INDEX_STRIDE;
    e.mem.set_u32(at + FIELD_INDEXER, indexer);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, indexer, 0xff, indexer_bytes)
    );

    let max_v = low_u16(u32::from_ne_bytes(max_vertices.max(1).to_ne_bytes()));
    e.mem.set_u16(at + FIELD_MAX_VERTICES, max_v);
    let grow_v = low_u16(u32::from_ne_bytes(vertex_grow_by.max(1).to_ne_bytes()));
    e.mem.set_u16(at + FIELD_VERTEX_GROW, grow_v);
    e.mem.set_u16(at + FIELD_VERTICES, 0);
    let vertices = memory_allocate(e, guarded_alloc_size(u32::from(max_v), VERTEX_STRIDE));
    e.mem.set_u32(at + FIELD_VERTEX_PTR, vertices);

    if with_normals != 0 {
        let count = e.mem.u16(at + FIELD_MAX_VERTICES);
        let normals = memory_allocate(e, guarded_alloc_size(u32::from(count), VERTEX_STRIDE));
        e.mem.set_u32(at + FIELD_NORMAL_PTR, normals);
        let mut index = 0u16;
        while index < e.mem.u16(at + FIELD_MAX_VERTICES) {
            let normal = e
                .mem
                .u32(at + FIELD_NORMAL_PTR)
                .wrapping_add(u32::from(index) * VERTEX_STRIDE);
            for component in 0..3 {
                let value = x87_quiet_bits(e.global::<u32>(NORMAL_DEFAULT + 4 * component));
                e.mem
                    .set_u32(normal.wrapping_add(4 * component), value ^ 0x8000_0000);
            }
            index = index.wrapping_add(1);
        }
    } else {
        e.mem.set_u32(at + FIELD_NORMAL_PTR, 0);
    }

    let mut colors = 0;
    if with_colors != 0 {
        let count = u32::from(e.mem.u16(at + FIELD_MAX_VERTICES));
        let block = memory_allocate(e, guarded_alloc_size(count, COLOR_STRIDE));
        if block != 0 {
            let mut left = i32::from_ne_bytes(count.to_ne_bytes()) - 1;
            let mut colour = block;
            while left >= 0 {
                for component in 0..4 {
                    e.mem.set_u32(colour + 4 * component, 0);
                }
                colour = colour.wrapping_add(COLOR_STRIDE);
                left -= 1;
            }
            colors = block;
        }
    }
    e.mem.set_u32(at + FIELD_COLOR_PTR, colors);

    if texture_sets != 0 {
        let count = u32::from(e.mem.u16(at + FIELD_MAX_VERTICES));
        let per_set = count.wrapping_mul(u32::from(texture_sets));
        let texture = memory_allocate(e, guarded_alloc_size(per_set, UV_STRIDE));
        e.mem.set_u32(at + FIELD_TEXTURE_PTR, texture);
        let flags = e.mem.u16(at + FIELD_DATA_FLAGS);
        e.mem
            .set_u16(at + FIELD_DATA_FLAGS, flags ^ ((flags ^ texture_sets) & 1));
    } else {
        e.mem.set_u32(at + FIELD_TEXTURE_PTR, 0);
    }

    let max_i = low_u16(u32::from_ne_bytes(
        if max_triangles > 0 {
            max_triangles.wrapping_mul(3)
        } else {
            3
        }
        .to_ne_bytes(),
    ));
    e.mem.set_u16(at + FIELD_MAX_INDICES, max_i);
    let grow_i = low_u16(u32::from_ne_bytes(
        if triangle_grow_by > 0 {
            triangle_grow_by.wrapping_mul(3)
        } else {
            3
        }
        .to_ne_bytes(),
    ));
    e.mem.set_u16(at + FIELD_INDEX_GROW, grow_i);
    e.mem.set_u16(at + FIELD_TRIANGLES, 0);
    e.mem.set_u32(at + FIELD_TRI_LIST_LENGTH, 0);
    let list = ni_alloc(e, u32::from(max_i) * INDEX_STRIDE);
    e.mem.set_u32(at + FIELD_TRI_LIST, list);
    e.mem.set_u8(at + FIELD_BOUND_NEEDS_UPDATE, 0);
    this
}

// Typed from 00a88410
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b940,
        tri_shape_data::load_binary(e, this, stream)
    );
    let base = this.addr();
    e.with_stack(4, |e, count| {
        let count = count.addr();
        stream_io_one(e, stream, false, base + FIELD_MAX_POLYGONS, 2, count, 2);
        let size = u32::from(e.mem.u16(base + FIELD_MAX_POLYGONS)) * POLYGON_STRIDE;
        let polygons = ni_alloc(e, size);
        e.mem.set_u32(base + FIELD_POLYGONS, polygons);
        let size = u32::from(e.mem.u16(base + FIELD_MAX_POLYGONS)) * INDEX_STRIDE;
        let indexer = ni_alloc(e, size);
        e.mem.set_u32(base + FIELD_INDEXER, indexer);
        let polygons = e.mem.u32(base + FIELD_POLYGONS);
        let maximum = u32::from(e.mem.u16(base + FIELD_MAX_POLYGONS));
        stream_io_one(
            e,
            stream,
            false,
            polygons,
            maximum * POLYGON_STRIDE,
            count,
            POLYGON_STRIDE,
        );
        let indexer = e.mem.u32(base + FIELD_INDEXER);
        stream_io_one(
            e,
            stream,
            false,
            indexer,
            maximum * INDEX_STRIDE,
            count,
            INDEX_STRIDE,
        );
        for offset in (FIELD_POLYGON_GROW..=FIELD_INDEX_GROW).step_by(2) {
            stream_io_one(e, stream, false, base + offset, 2, count, 2);
        }
    });
}

// Typed from 00a88590
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_bbe0,
        tri_shape_data::save_binary(e, this, stream)
    );
    let base = this.addr();
    e.with_stack(4, |e, count| {
        let count = count.addr();
        stream_io_one(e, stream, true, base + FIELD_MAX_POLYGONS, 2, count, 2);
        let maximum = u32::from(e.mem.u16(base + FIELD_MAX_POLYGONS));
        let polygons = e.mem.u32(base + FIELD_POLYGONS);
        stream_io_one(
            e,
            stream,
            true,
            polygons,
            maximum * POLYGON_STRIDE,
            count,
            POLYGON_STRIDE,
        );
        let indexer = e.mem.u32(base + FIELD_INDEXER);
        stream_io_one(
            e,
            stream,
            true,
            indexer,
            maximum * INDEX_STRIDE,
            count,
            INDEX_STRIDE,
        );
        for offset in (FIELD_POLYGON_GROW..=FIELD_INDEX_GROW).step_by(2) {
            stream_io_one(e, stream, true, base + offset, 2, count, 2);
        }
    });
}

// Typed from 00a886f0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_bd60,
        tri_shape_data::get_viewer_strings(e, this, strings)
    );
    let base = this.addr();
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.global::<u32>(SCREEN_ELEMENTS_DATA_RTTI);
        let text = viewer_class_name(e, Ptr::new(class_name));
        append_slot_viewer_text(e, strings, slot, text);
        for (name, offset) in [
            (NAME_POLYGONS, FIELD_POLYGONS),
            (NAME_INDEXER, FIELD_INDEXER),
        ] {
            let text = viewer_ptr(e, name, e.mem.u32(base + offset));
            append_slot_viewer_text(e, strings, slot, text);
        }
        for (i, name) in NAMES_COUNTS.iter().enumerate() {
            let offset = FIELD_MAX_POLYGONS + 2 * u32::try_from(i).unwrap_or(0);
            let text = viewer_u16(e, *name, e.mem.u16(base + offset));
            append_slot_viewer_text(e, strings, slot, text);
        }
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a8_7900, update_bound(Ptr)),
        entry!(0x00a8_7920, create_object() -> Ptr),
        entry!(0x00a8_7980, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a8_7a90, get_rtti() -> Ptr),
        entry!(0x00a8_7aa0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a8_7ae0, insert(Ptr, u32, u32, u32) -> u32),
        entry!(0x00a8_8020, set_rectangle(Ptr, i32, f32, f32, f32, f32) -> bool),
        entry!(0x00a8_8130, set_textures(Ptr, i32, u32, f32, f32, f32, f32) -> bool),
        entry!(
            0x00a8_81e0,
            construct(Ptr, u8, u8, u16, i32, i32, i32, i32, i32, i32) -> Ptr
        ),
        entry!(0x00a8_8410, load_binary(Ptr, Ptr)),
        entry!(0x00a8_8590, save_binary(Ptr, Ptr)),
        entry!(0x00a8_86f0, get_viewer_strings(Ptr, Ptr)),
    ]
}
