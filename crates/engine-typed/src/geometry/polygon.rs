//! Polygon outlines, ear clipping, triangle meshes and their extra data.
use super::FAMILY;
use super::{low_half, word_of};
use crate::pathing::layout::SimpleArray;
use crate::shader::layout::NiTArray;
use engine_core::prelude::*;

const POINTS: u32 = 0x00;
const OUTLINE: u32 = 0x04;
const TRIANGLES: u32 = 0x08;
const VERTICES: u32 = 0x0c;
const INDICES: u32 = 0x10;
const NORMALS: u32 = 0x14;
const TEXTURE_COORDINATES: u32 = 0x18;
const COLORS: u32 = 0x1c;
const POINT_COUNT: u32 = 0x24;
const TRIANGLE_COUNT: u32 = 0x28;
const NODE: u32 = 0x2c;
const SHAPE: u32 = 0x30;
const CENTER: u32 = 0x34;
const ZERO_POINT: u32 = 0x011f_426c;
const HALF: u32 = 0x0101_1588;
const TWO: u32 = 0x0101_1590;
const ZERO: u32 = 0x0101_2060;
const TEXTURE_SCALE: u32 = 0x0101_6410;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const POINT_EQUALS: u32 = 0x0043_90c0;
const INDEX_ARRAY_VTABLE: u32 = 0x0106_abe4;
const ORDER_ARRAY_VTABLE: u32 = 0x0101_6024;
const SLOT_ATTACH: u32 = 0xdc;
const SCISSOR_TRI_SHAPE_VTABLE: u32 = 0x010c_2e7c;
const BASE_VTABLE: u32 = 0x010a_0d24;
const DECAL_PLACEMENT_VECTOR_VTABLE: u32 = 0x010c_38ac;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
const DEFAULT_POINT: u32 = 0x011f_426c;

fn point_at(e: &Engine, this: u32, index: u32) -> u32 {
    let points = e.mem.u32(this.wrapping_add(POINTS));
    let buffer = e.get(Ptr::<SimpleArray>::new(points), SimpleArray::data);
    buffer.wrapping_add(index.wrapping_mul(0xc))
}

fn point_words(e: &Engine, address: u32) -> [u32; 3] {
    [
        e.mem.u32(address),
        e.mem.u32(address.wrapping_add(4)),
        e.mem.u32(address.wrapping_add(8)),
    ]
}

fn construct_null_pointer(e: &mut Engine, slot: u32) {
    e.mem.set_u32(slot, 0);
    let object = e.mem.u32(slot);
    if object != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
    }
}

fn release_pointer(e: &mut Engine, slot: u32) {
    let object = e.mem.u32(slot);
    if object != 0
        && e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
            .u32()
            == 0
    {
        e.vcall(object, 4, &args![]);
    }
}

fn add_index(e: &mut Engine, array: u32, index: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u16(slot.addr(), low_half(index));
        typed_call!(
            crate::pathing::FAMILY,
            0x0069_1820,
            crate::pathing::search::push_index(e, crate::word_as(array), crate::word_as(slot))
        );
    });
}

fn row_dot(e: &Engine, transform: u32, row: u32, point: u32) -> f64 {
    let element = |column: u32| x87_quiet_bits(e.mem.u32(transform + row * 0xc + column * 4));
    let (a, b, c) = (element(0), element(1), element(2));
    let first = x87_mul(x87_load32(a), x87_m32(e.mem.u32(point)));
    let second = x87_mul(x87_load32(b), x87_m32(e.mem.u32(point.wrapping_add(4))));
    let sum = x87_add(first, second);
    let third = x87_mul(x87_load32(c), x87_m32(e.mem.u32(point.wrapping_add(8))));
    x87_add(sum, third)
}

fn finish_construction(e: &mut Engine, this: u32) {
    e.mem.set_u32(this + 0x8, 0);
    e.mem.set_u32(this + OUTLINE, 0);
    e.mem.set_u32(this + TRIANGLE_COUNT, 0);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(this + SHAPE), Ptr::new(0))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(this + NODE), Ptr::new(0))
    );
    for k in 0..3u32 {
        let word = e.mem.u32(ZERO_POINT + 4 * k);
        e.mem.set_u32(this + CENTER + 4 * k, word);
    }
}

fn wrap_index(v: i32, size: u32) -> i32 {
    let size = size as i32;
    if size < 0 {
        return v;
    }
    if v < 0 {
        v.wrapping_rem(size).wrapping_add(size)
    } else {
        v.wrapping_rem(size)
    }
}

fn outline_position(e: &Engine, outline: u32, value: u32) -> u32 {
    let mut position = 0u32;
    while position < e.mem.u32(outline + 8) {
        let buffer = e.mem.u32(outline + 4);
        if buffer != 0 && u32::from(e.mem.u16(buffer.wrapping_add(position * 2))) == value {
            return position;
        }
        position = position.wrapping_add(1);
    }
    0xffff_ffff
}

fn orientation_of(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32) -> i32 {
    let [a0, a1, a2] = point_words(e, point_at(e, this.addr(), first));
    let [b0, b1, b2] = point_words(e, point_at(e, this.addr(), second));
    let [c0, c1, c2] = point_words(e, point_at(e, this.addr(), third));
    typed_call!(
        FAMILY,
        0x00c4_dcf0,
        orientation(
            e,
            this,
            f32::from_bits(a0),
            f32::from_bits(a1),
            f32::from_bits(a2),
            f32::from_bits(b0),
            f32::from_bits(b1),
            f32::from_bits(b2),
            f32::from_bits(c0),
            f32::from_bits(c1),
            f32::from_bits(c2)
        )
    )
}

fn array_bytes(count: u32, size: u32) -> u32 {
    u32::try_from(u64::from(count) * u64::from(size)).unwrap_or(u32::MAX)
}

fn remove_at(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    index: u32,
    shrink: u8,
    element: u32,
    mover: fn(&mut Engine, Ptr<SimpleArray>, u32, u32, u32),
) {
    let mut shrunk = false;
    if shrink != 0 {
        let capacity = e.get(this, SimpleArray::capacity);
        let size = e.get(this, SimpleArray::size);
        let fits = if capacity > 0x400 {
            size <= capacity.wrapping_sub(0x800)
        } else {
            size <= capacity >> 2
        };
        if fits {
            let capacity = e.get(this, SimpleArray::capacity);
            let new_capacity = if capacity > 0x800 {
                capacity.wrapping_sub(0x400)
            } else {
                capacity >> 1
            };
            let buffer = e.vcall(this.addr(), 4, &args![new_capacity]).u32();
            let old = e.get(this, SimpleArray::data);
            mover(e, this, buffer, old, index);
            let old = e.get(this, SimpleArray::data);
            let size = e.get(this, SimpleArray::size);
            let offset = index.wrapping_mul(element);
            mover(
                e,
                this,
                buffer.wrapping_add(offset),
                old.wrapping_add(offset).wrapping_add(element),
                size.wrapping_sub(1),
            );
            let old = e.get(this, SimpleArray::data);
            e.vcall(this.addr(), 8, &args![old]);
            e.set(this, SimpleArray::data, 0);
            e.set(this, SimpleArray::data, buffer);
            e.set(this, SimpleArray::capacity, new_capacity);
            shrunk = true;
        }
    }
    if !shrunk {
        let buffer = e.get(this, SimpleArray::data);
        let size = e.get(this, SimpleArray::size);
        let offset = index.wrapping_mul(element);
        mover(
            e,
            this,
            buffer.wrapping_add(offset),
            buffer.wrapping_add(offset).wrapping_add(element),
            size.wrapping_sub(index).wrapping_sub(1),
        );
    }
    let size = e.get(this, SimpleArray::size).wrapping_sub(1);
    e.set(this, SimpleArray::size, size);
}

// Typed from 00c4c530
pub fn transform_points(
    e: &mut Engine,
    transform: Ptr,
    count: u32,
    points: Ptr,
    transformed_points: Ptr,
    normals: Ptr,
    transformed_normals: Ptr,
) {
    let transform = transform.addr();
    let mut index = 0u32;
    while index < count {
        if !transformed_points.is_null() {
            for row in 0..3u32 {
                let point = points.addr().wrapping_add(index.wrapping_mul(0xc));
                let dot = row_dot(e, transform, row, point);
                let scaled = x87_mul(dot, x87_m32(e.mem.u32(transform + 0x30)));
                let moved = x87_add(scaled, x87_m32(e.mem.u32(transform + 0x24 + row * 4)));
                let value = x87_quiet_bits(x87_store32(moved));
                let out = transformed_points
                    .addr()
                    .wrapping_add(index.wrapping_mul(0xc) + row * 4);
                e.mem.set_u32(out, value);
            }
        }
        if !transformed_normals.is_null() {
            for row in 0..3u32 {
                let normal = normals.addr().wrapping_add(index.wrapping_mul(0xc));
                let value = x87_store32(row_dot(e, transform, row, normal));
                let out = transformed_normals
                    .addr()
                    .wrapping_add(index.wrapping_mul(0xc) + row * 4);
                e.mem.set_u32(out, value);
            }
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 00c4c8d0
pub fn append(e: &mut Engine, this: Ptr<NiTArray>, element: u32) -> u32 {
    let index = u32::from(e.get(this, NiTArray::m_usSize));
    if index >= u32::from(e.get(this, NiTArray::m_usMaxSize)) {
        let size = u32::from(e.get(this, NiTArray::m_usGrowBy)).wrapping_add(index);
        typed_call!(FAMILY, 0x00c4_c920, resize(e, this, size));
    }
    typed_call!(
        crate::process::FAMILY,
        0x0096_ae90,
        crate::process::array::set_element(
            e,
            crate::word_as(this),
            crate::word_as(index),
            crate::word_as(element)
        )
    );
    index
}

// Typed from 00c4c920
pub fn resize(e: &mut Engine, this: Ptr<NiTArray>, size: u32) {
    let capacity = u32::from(e.get(this, NiTArray::m_usMaxSize));
    if size == capacity {
        return;
    }
    if size < u32::from(e.get(this, NiTArray::m_usSize)) {
        let mut i = low_half(size);
        while i < e.get(this, NiTArray::m_usSize) {
            let base = e.get(this, NiTArray::m_pBase);
            let slot = base.wrapping_add(u32::from(i) * 4);
            if e.mem.u32(slot) != 0 {
                e.mem.set_u32(slot, 0);
                let count = e.get(this, NiTArray::m_usESize).wrapping_sub(1);
                e.set(this, NiTArray::m_usESize, count);
            }
            i = i.wrapping_add(1);
        }
        e.set(this, NiTArray::m_usSize, low_half(size));
    }
    let old = e.get(this, NiTArray::m_pBase);
    e.set(this, NiTArray::m_usMaxSize, low_half(size));
    if size == 0 {
        e.set(this, NiTArray::m_pBase, 0);
    } else {
        let capacity = u32::from(e.get(this, NiTArray::m_usMaxSize));
        let block = typed_call!(
            crate::dispatch::FAMILY,
            0x00aa_1070,
            crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(capacity << 2))
        )
        .addr();
        e.set(this, NiTArray::m_pBase, block);
        let mut i = 0u16;
        while i < e.get(this, NiTArray::m_usSize) {
            let word = e.mem.u32(old.wrapping_add(u32::from(i) * 4));
            let base = e.get(this, NiTArray::m_pBase);
            e.mem.set_u32(base.wrapping_add(u32::from(i) * 4), word);
            i = i.wrapping_add(1);
        }
        let mut i = e.get(this, NiTArray::m_usSize);
        while i < e.get(this, NiTArray::m_usMaxSize) {
            let base = e.get(this, NiTArray::m_pBase);
            e.mem.set_u32(base.wrapping_add(u32::from(i) * 4), 0);
            i = i.wrapping_add(1);
        }
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(old))
    );
}

// Typed from 00c4ca80
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let address = this.addr();
    construct_null_pointer(e, address + NODE);
    construct_null_pointer(e, address + SHAPE);
    e.mem.set_u32(address + POINT_COUNT, 0);
    e.mem.set_u32(address + POINTS, 0);
    finish_construction(e, address);
    this
}

// Typed from 00c4cba0
pub fn with_points(e: &mut Engine, this: Ptr, points: Ptr) -> Ptr {
    let address = this.addr();
    construct_null_pointer(e, address + NODE);
    construct_null_pointer(e, address + SHAPE);
    let count = e.get(points.cast::<SimpleArray>(), SimpleArray::size);
    e.mem.set_u32(address + POINT_COUNT, count);
    e.mem.set_u32(address + POINTS, points.addr());
    finish_construction(e, address);
    typed_call!(FAMILY, 0x00c4_cdc0, prepare(e, this));
    this
}

// Typed from 00c4ccd0
pub fn destroy(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    if e.mem.u32(this + TRIANGLE_COUNT) == 0 {
        let points = e.mem.u32(this + POINTS);
        if points != 0 {
            e.vcall(points, 0, &args![1u32]);
        }
    }
    release_pointer(e, this + SHAPE);
    release_pointer(e, this + NODE);
}

// Typed from 00c4cdc0
pub fn prepare(e: &mut Engine, this: Ptr) {
    let area = f64::from(typed_call!(FAMILY, 0x00c4_d9d0, signed_area(e, this)));
    let zero = f64::from_bits(e.mem.u64(ZERO));
    if area >= zero {
        let points = e.mem.u32(this.addr() + POINTS);
        typed_call!(FAMILY, 0x00c4_e900, reverse(e, Ptr::new(points)));
    }
    typed_call!(FAMILY, 0x00c4_db20, build_outline(e, this));
}

// Typed from 00c4ce00
pub fn center(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    e.with_stack(0x24, |e, locals| {
        let sum = locals.addr();
        let average = sum + 0xc;
        let difference = sum + 0x18;
        for k in 0..3u32 {
            let word = e.mem.u32(ZERO_POINT + 4 * k);
            e.mem.set_u32(sum + 4 * k, word);
        }
        let mut index = 0i32;
        while index < e.mem.i32(this + POINT_COUNT) {
            let point = point_at(e, this, word_of(index));
            typed_call!(
                crate::pathing::FAMILY,
                0x0063_c8a0,
                crate::pathing::point::add_to(e, crate::word_as(sum), crate::word_as(point))
            );
            index = index.wrapping_add(1);
        }
        let divisor = x87_store32(f64::from(e.mem.i32(this + POINT_COUNT)));
        typed_call!(
            crate::dispatch::FAMILY,
            0x0053_d280,
            crate::dispatch::math::divided(
                e,
                crate::word_as(sum),
                crate::word_as(average),
                crate::word_as(divisor)
            )
        );
        let mut index = 0i32;
        while index < e.mem.i32(this + POINT_COUNT) {
            let point = point_at(e, this, word_of(index));
            let result = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(point),
                    crate::word_as(difference),
                    crate::word_as(average)
                )
            )
            .addr();
            let words = point_words(e, result);
            let point = point_at(e, this, word_of(index));
            for (k, word) in (0..).zip(&words) {
                e.mem.set_u32(point + 4 * k, *word);
            }
            index = index.wrapping_add(1);
        }
        let words = point_words(e, average);
        for (k, word) in (0..).zip(&words) {
            e.mem.set_u32(this + CENTER + 4 * k, *word);
        }
    });
}

// Typed from 00c4cf00
pub fn flatten(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let mut index = 0i32;
    while index < e.mem.i32(this + POINT_COUNT) {
        let point = point_at(e, this, word_of(index));
        let [x, y, _] = point_words(e, point);
        let point = point_at(e, this, word_of(index));
        e.mem.set_u32(point, x);
        e.mem.set_u32(point + 4, y);
        e.mem.set_f32(point + 8, 0.0);
        index = index.wrapping_add(1);
    }
}

// Typed from 00c4cf80
pub fn triangulate(e: &mut Engine, this: Ptr) {
    let address = this.addr();
    e.with_stack(0x40, |e, locals| {
        let order = locals.addr();
        let counter = order + 0x10;
        let current = order + 0x18;
        let first = order + 0x24;
        e.mem.set_u32(order, ORDER_ARRAY_VTABLE);
        typed_call!(
            crate::pathing::FAMILY,
            0x006b_3eb0,
            crate::pathing::search::init_vertices(e, crate::word_as(order), 0, 0)
        );
        e.mem.set_u32(counter, 0);
        loop {
            let points = e.mem.u32(address + POINTS);
            if e.mem.u32(counter) >= e.mem.u32(points + 8) {
                break;
            }
            typed_call!(
                crate::ai::FAMILY,
                0x007c_b2e0,
                crate::ai::components::hitdata_update_array_reserve_slot(
                    e,
                    crate::word_as(order),
                    crate::word_as(counter)
                )
            );
            let next = e.mem.u32(counter).wrapping_add(1);
            e.mem.set_u32(counter, next);
        }
        let order_ptr = Ptr::<SimpleArray>::new(order);
        let number = |e: &Engine, position: u32| {
            let buffer = e.get(order_ptr, SimpleArray::data);
            e.mem.u32(buffer.wrapping_add(position.wrapping_mul(4)))
        };
        let copy_point = |e: &mut Engine, to: u32, point_number: u32| {
            let words = point_words(e, point_at(e, address, point_number));
            for (k, word) in (0..).zip(&words) {
                e.mem.set_u32(to + 4 * k, *word);
            }
        };
        let mut current_position: u32 = 2;
        copy_point(e, current, 2);
        // 00c4d029: the first point is copied once, before the loop (whose head is 00c4d04c).
        copy_point(e, first, 0);
        loop {
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_90c0,
                crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(
                    e,
                    crate::word_as(current),
                    crate::word_as(first)
                )
            ))
            .u8()
                != 0
            {
                break;
            }
            if e.get(order_ptr, SimpleArray::size) <= 3 {
                break;
            }
            let size = e.get(order_ptr, SimpleArray::size);
            let before_previous =
                word_of(wrap_index((current_position as i32).wrapping_sub(2), size));
            let previous = word_of(wrap_index((current_position as i32).wrapping_sub(1), size));
            let (corner, before, current_number) = (
                number(e, previous),
                number(e, before_previous),
                number(e, current_position),
            );
            let ear = typed_call!(
                FAMILY,
                0x00c4_dd60,
                is_ear(e, this, corner, before, current_number)
            );
            if !ear {
                current_position = current_position.wrapping_add(1);
                let size = e.get(order_ptr, SimpleArray::size);
                let point = number(e, current_position % size);
                copy_point(e, current, point);
                continue;
            }
            if e.mem.u32(address + TRIANGLES) == 0 {
                let block = e
                    .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, 0x10u32])
                    .u32();
                if block != 0 {
                    e.mem.set_u32(block, INDEX_ARRAY_VTABLE);
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x0069_2290,
                        crate::pathing::search::init_indices(e, crate::word_as(block), 0, 0)
                    );
                }
                e.mem.set_u32(address + TRIANGLES, block);
            }
            for position in [current_position, previous, before_previous] {
                let value = number(e, position);
                let triangles = e.mem.u32(address + TRIANGLES);
                add_index(e, triangles, value);
            }
            let triangles = e.mem.u32(address + TRIANGLE_COUNT).wrapping_add(1);
            e.mem.set_u32(address + TRIANGLE_COUNT, triangles);
            current_position = current_position.wrapping_sub(1);
            typed_call!(
                FAMILY,
                0x00c4_e9b0,
                remove_order(e, order_ptr, current_position, 1)
            );
            let outline = e.mem.u32(address + OUTLINE);
            if outline != 0 {
                let k = current_position as i32;
                let size = e.get(order_ptr, SimpleArray::size);
                let before = word_of(wrap_index(k.wrapping_sub(1), size));
                let after = word_of(wrap_index(k.wrapping_add(1), size));
                let found = outline_position(e, outline, number(e, current_position));
                if found != 0xffff_ffff {
                    let (a, b, c) = (
                        number(e, current_position),
                        number(e, before),
                        number(e, after),
                    );
                    if orientation_of(e, this, a, b, c) == 1 {
                        let outline = e.mem.u32(address + OUTLINE);
                        typed_call!(
                            FAMILY,
                            0x00c4_eb50,
                            remove_index(e, Ptr::new(outline), found, 1)
                        );
                    }
                }
                let size = e.get(order_ptr, SimpleArray::size);
                let before = word_of(wrap_index(k.wrapping_sub(1), size));
                let before_that = word_of(wrap_index(k.wrapping_sub(2), size));
                let outline = e.mem.u32(address + OUTLINE);
                let found = outline_position(e, outline, number(e, before));
                if found != 0xffff_ffff {
                    let (a, b, c) = (
                        number(e, before),
                        number(e, before_that),
                        number(e, current_position),
                    );
                    if orientation_of(e, this, a, b, c) == 1 {
                        let outline = e.mem.u32(address + OUTLINE);
                        typed_call!(
                            FAMILY,
                            0x00c4_eb50,
                            remove_index(e, Ptr::new(outline), found, 1)
                        );
                    }
                }
            }
            let size = e.get(order_ptr, SimpleArray::size);
            let previous = word_of(wrap_index((current_position as i32).wrapping_sub(1), size));
            if number(e, previous) == 0 {
                current_position = current_position.wrapping_add(1);
                let size = e.get(order_ptr, SimpleArray::size);
                let point = number(e, current_position % size);
                copy_point(e, current, point);
            }
        }
        if e.mem.u32(address + TRIANGLES) != 0 && e.get(order_ptr, SimpleArray::size) == 3 {
            for position in [2u32, 1, 0] {
                let value = number(e, position);
                let triangles = e.mem.u32(address + TRIANGLES);
                add_index(e, triangles, value);
            }
            let triangles = e.mem.u32(address + TRIANGLE_COUNT).wrapping_add(1);
            e.mem.set_u32(address + TRIANGLE_COUNT, triangles);
        }
        if e.mem.i32(address + TRIANGLE_COUNT) > 0 {
            let data = typed_call!(FAMILY, 0x00c4_e1e0, make_data(e, this));
            let shape = typed_call!(FAMILY, 0x00c4_e160, make_shape(e, this, data));
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(address + SHAPE),
                    crate::word_as(shape)
                )
            );
            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0xac)
            );
            let node = if block == 0 {
                0
            } else {
                typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_ecb0,
                    crate::scene::node::node_new(e, crate::word_as(block), 0)
                )
                .addr()
            };
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(address + NODE),
                    crate::word_as(node)
                )
            );
            let node = e.mem.u32(address + NODE);
            let shape = e.mem.u32(address + SHAPE);
            e.vcall(node, SLOT_ATTACH, &args![shape, 1u32]);
            if e.mem.u32(address + SHAPE) != 0 {
                for field in [VERTICES, NORMALS, TEXTURE_COORDINATES, COLORS, INDICES] {
                    e.mem.set_u32(address + field, 0);
                }
            }
        }
        typed_call!(
            crate::extra_data::FAMILY,
            0x0043_8690,
            crate::extra_data::object_templates::fn_00438690(e, crate::word_as(order))
        );
    });
}

// Typed from 00c4d9d0
pub fn signed_area(e: &mut Engine, this: Ptr) -> f32 {
    let this = this.addr();
    let mut sum = 0.0f32.to_bits();
    let mut index = 0i32;
    while index < e.mem.i32(this + POINT_COUNT) {
        let next = index
            .wrapping_add(1)
            .wrapping_rem(e.mem.i32(this + POINT_COUNT));
        let point = point_at(e, this, word_of(index));
        let other = point_at(e, this, word_of(next));
        let product = x87_mul(x87_load32(e.mem.u32(point)), x87_m32(e.mem.u32(other + 4)));
        sum = x87_store32(x87_add(product, x87_m32(sum)));
        let point = point_at(e, this, word_of(index));
        let other = point_at(e, this, word_of(next));
        let product = x87_mul(x87_load32(e.mem.u32(point + 4)), x87_m32(e.mem.u32(other)));
        sum = x87_store32(x87_sub(x87_m32(sum), product));
        index = index.wrapping_add(1);
    }
    let half = f64::from_bits(e.mem.u64(HALF));
    let area = x87_store32(x87_mul(x87_load32(sum), half));
    x87_quiet(f32::from_bits(area))
}

// Typed from 00c4da80
pub fn triangle_area(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32) -> f32 {
    let this = this.addr();
    e.with_stack(0x18, |e, locals| {
        let one = locals.addr();
        let two = one + 0xc;
        let origin = point_at(e, this, first);
        let end = point_at(e, this, second);
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(end),
                crate::word_as(one),
                crate::word_as(origin)
            )
        );
        let origin = point_at(e, this, first);
        let end = point_at(e, this, third);
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(end),
                crate::word_as(two),
                crate::word_as(origin)
            )
        );
        let left = x87_mul(x87_load32(e.mem.u32(two)), x87_m32(e.mem.u32(one + 4)));
        let right = x87_mul(x87_load32(e.mem.u32(two + 4)), x87_m32(e.mem.u32(one)));
        let cross = x87_sub(right, left);
        let two_value = f64::from_bits(e.mem.u64(TWO));
        let half = x87_store32(x87_div(cross, two_value));
        let pushed = x87_load32(x87_quiet_bits(half));
        let absolute = typed_call!(
            crate::crt::FAMILY,
            0x00ec_6cde,
            crate::crt::math::fabs(e, pushed)
        );
        x87_quiet(f32::from_bits(x87_store32(absolute)))
    })
}

// Typed from 00c4db20
pub fn build_outline(e: &mut Engine, this: Ptr) {
    let address = this.addr();
    if e.mem.u32(address + OUTLINE) != 0 {
        return;
    }
    let block = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, 0x10u32])
        .u32();
    let outline = if block == 0 {
        0
    } else {
        typed_call!(
            crate::pathing::FAMILY,
            0x0069_17d0,
            crate::pathing::search::index_array_new(e, crate::word_as(block))
        )
        .addr()
    };
    e.mem.set_u32(address + OUTLINE, outline);
    let mut removed = false;
    let mut index = 0i32;
    while index < e.mem.i32(address + POINT_COUNT) {
        if removed {
            index = index.wrapping_sub(1);
        }
        let count = e.mem.i32(address + POINT_COUNT);
        let previous = if index == 0 {
            count.wrapping_sub(1)
        } else {
            index.wrapping_sub(1)
        };
        let next = index
            .wrapping_add(1)
            .wrapping_rem(e.mem.i32(address + POINT_COUNT));
        let class = orientation_of(e, this, word_of(index), word_of(previous), word_of(next));
        removed = false;
        if class == -1 {
            let outline = e.mem.u32(address + OUTLINE);
            add_index(e, outline, word_of(index));
        } else if class == 0 {
            let points = e.mem.u32(address + POINTS);
            typed_call!(
                FAMILY,
                0x00c4_e760,
                remove_point(e, Ptr::new(points), word_of(index), 1)
            );
            let count = e.mem.i32(address + POINT_COUNT).wrapping_sub(1);
            e.mem.set_i32(address + POINT_COUNT, count);
            removed = true;
        }
        index = index.wrapping_add(1);
    }
}

#[allow(clippy::too_many_arguments)]
// Typed from 00c4dcf0
pub fn orientation(
    _e: &mut Engine,
    _this: Ptr,
    a_x: f32,
    a_y: f32,
    _unused_3: f32,
    b_x: f32,
    b_y: f32,
    _unused_6: f32,
    c_x: f32,
    c_y: f32,
    _unused_9: f32,
) -> i32 {
    let first = x87_sub(x87_load32(a_x.to_bits()), x87_m32(b_x.to_bits()));
    let second = x87_sub(x87_load32(c_y.to_bits()), x87_m32(a_y.to_bits()));
    let left = x87_mul(first, second);
    let third = x87_sub(x87_load32(a_y.to_bits()), x87_m32(b_y.to_bits()));
    let fourth = x87_sub(x87_load32(c_x.to_bits()), x87_m32(a_x.to_bits()));
    let right = x87_mul(third, fourth);
    let turn = x87_load32(x87_store32(x87_sub(left, right)));
    if turn < 0.0 {
        1
    } else if turn > 0.0 {
        -1
    } else {
        0
    }
}

// Typed from 00c4dd60
pub fn is_ear(e: &mut Engine, this: Ptr, index: u32, previous: u32, next: u32) -> bool {
    let address = this.addr();
    let outline = e.mem.u32(address + OUTLINE);
    if outline == 0 || e.mem.u32(outline + 8) == 0 {
        return true;
    }
    let listed = e.with_stack(4, |e, slot| {
        e.mem.set_u16(slot.addr(), low_half(index));
        let outline = e.mem.u32(address + OUTLINE);
        u8::from(typed_call!(
            crate::pathing::FAMILY,
            0x0069_dee0,
            crate::pathing::path_messages::has_triangle_key(
                e,
                crate::word_as(outline),
                crate::word_as(slot)
            )
        ))
    });
    if listed != 0 {
        return false;
    }
    let mut position = 0u32;
    while position < e.mem.u32(e.mem.u32(address + OUTLINE) + 8) {
        let buffer = e.mem.u32(e.mem.u32(address + OUTLINE) + 4);
        let point_number = u32::from(e.mem.u16(buffer.wrapping_add(position * 2)));
        if point_number != previous && point_number != next {
            let point = point_at(e, address, point_number);
            let x = x87_quiet_bits(e.mem.u32(point));
            let y = x87_quiet_bits(e.mem.u32(point + 4));
            if typed_call!(
                FAMILY,
                0x00c4_de80,
                contains_triangle(
                    e,
                    this,
                    f32::from_bits(x),
                    f32::from_bits(y),
                    previous,
                    index,
                    next
                )
            ) {
                return false;
            }
        }
        position = position.wrapping_add(1);
    }
    true
}

// Typed from 00c4de80
pub fn contains_triangle(
    e: &mut Engine,
    this: Ptr,
    x: f32,
    y: f32,
    first: u32,
    second: u32,
    third: u32,
) -> bool {
    let address = this.addr();
    let coordinate =
        |e: &Engine, number: u32, offset: u32| e.mem.u32(point_at(e, address, number) + offset);
    let difference = |a: u32, b: u32| x87_store32(x87_sub(x87_load32(a), x87_m32(b)));
    let edge_one_x = difference(coordinate(e, third, 0), coordinate(e, second, 0));
    let edge_one_y = difference(coordinate(e, third, 4), coordinate(e, second, 4));
    let edge_two_x = difference(coordinate(e, first, 0), coordinate(e, third, 0));
    let edge_two_y = difference(coordinate(e, first, 4), coordinate(e, third, 4));
    let edge_three_x = difference(coordinate(e, second, 0), coordinate(e, first, 0));
    let edge_three_y = difference(coordinate(e, second, 4), coordinate(e, first, 4));
    let to_first_x = difference(x.to_bits(), coordinate(e, first, 0));
    let to_first_y = difference(y.to_bits(), coordinate(e, first, 4));
    let to_second_x = difference(x.to_bits(), coordinate(e, second, 0));
    let to_second_y = difference(y.to_bits(), coordinate(e, second, 4));
    let to_third_x = difference(x.to_bits(), coordinate(e, third, 0));
    let to_third_y = difference(y.to_bits(), coordinate(e, third, 4));
    let cross = |ax: u32, by: u32, ay: u32, bx: u32| {
        let left = x87_mul(x87_load32(ax), x87_m32(by));
        let right = x87_mul(x87_load32(ay), x87_m32(bx));
        x87_load32(x87_store32(x87_sub(left, right)))
    };
    let one = cross(edge_one_x, to_second_y, edge_one_y, to_second_x);
    let two = cross(edge_three_x, to_first_y, edge_three_y, to_first_x);
    let three = cross(edge_two_x, to_third_y, edge_two_y, to_third_x);
    let zero = f64::from_bits(e.mem.u64(ZERO));
    one <= zero && three <= zero && two <= zero
}

// Typed from 00c4e0a0
pub fn contains(e: &mut Engine, this: Ptr, x: f32, y: f32) -> bool {
    let address = this.addr();
    let mut triangle = 0i32;
    while triangle < e.mem.i32(address + TRIANGLE_COUNT) {
        let base = (word_of(triangle)).wrapping_mul(3);
        let number = |e: &Engine, k: u32| {
            let buffer = e.mem.u32(e.mem.u32(address + TRIANGLES) + 4);
            u32::from(
                e.mem
                    .u16(buffer.wrapping_add(base.wrapping_add(k).wrapping_mul(2))),
            )
        };
        let (first, second, third) = (number(e, 0), number(e, 1), number(e, 2));
        if typed_call!(
            FAMILY,
            0x00c4_de80,
            contains_triangle(e, this, x, y, first, second, third)
        ) {
            return true;
        }
        triangle = triangle.wrapping_add(1);
    }
    false
}

// Typed from 00c4e160
pub fn make_shape(e: &mut Engine, _this: Ptr, data: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xc4)
    );
    if block == 0 {
        return 0;
    }
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_4480,
        crate::nimain::tri_shape::construct_with_data(
            e,
            crate::word_as(block),
            crate::word_as(data)
        )
    )
    .addr()
}

// Typed from 00c4e1e0
pub fn make_data(e: &mut Engine, this: Ptr) -> u32 {
    let address = this.addr();
    let allocate = |e: &mut Engine, size: u32| {
        e.call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
            .u32()
    };
    let count = e.mem.u32(address + POINT_COUNT);
    let vertices = allocate(e, array_bytes(count, 0xc));
    e.mem.set_u32(address + VERTICES, vertices);
    let count = e.mem.u32(address + POINT_COUNT);
    let normals = allocate(e, array_bytes(count, 0xc));
    e.mem.set_u32(address + NORMALS, normals);
    let count = e.mem.u32(address + POINT_COUNT);
    let coordinates = allocate(e, array_bytes(count, 8));
    e.mem.set_u32(address + TEXTURE_COORDINATES, coordinates);
    let count = e.mem.u32(address + POINT_COUNT);
    let colors = allocate(e, array_bytes(count, 0x10));
    if colors != 0 {
        let mut remaining = count as i32;
        let mut color = colors;
        loop {
            remaining = remaining.wrapping_sub(1);
            if remaining < 0 {
                break;
            }
            for k in 0..4u32 {
                e.mem.set_f32(color + 4 * k, 0.0);
            }
            color = color.wrapping_add(0x10);
        }
    }
    e.mem.set_u32(address + COLORS, colors);
    let triangles = e.mem.u32(address + TRIANGLE_COUNT);
    let indices = typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(
            e,
            crate::word_as(triangles.wrapping_mul(3).wrapping_mul(2))
        )
    )
    .addr();
    e.mem.set_u32(address + INDICES, indices);
    let bytes = e.mem.u32(address + POINT_COUNT).wrapping_mul(0xc);
    let source = point_at(e, address, 0);
    let destination = e.mem.u32(address + VERTICES);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(
            e,
            crate::word_as(destination),
            crate::word_as(source),
            crate::word_as(bytes)
        )
    );
    let bytes = e.mem.u32(address + TRIANGLE_COUNT).wrapping_mul(6);
    let source = e.mem.u32(e.mem.u32(address + TRIANGLES) + 4);
    let destination = e.mem.u32(address + INDICES);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(
            e,
            crate::word_as(destination),
            crate::word_as(source),
            crate::word_as(bytes)
        )
    );
    let mut index = 0i32;
    while index < e.mem.i32(address + POINT_COUNT) {
        let normal = e
            .mem
            .u32(address + NORMALS)
            .wrapping_add((word_of(index)).wrapping_mul(0xc));
        e.mem.set_f32(normal, 0.0);
        e.mem.set_f32(normal + 4, 0.0);
        e.mem.set_f32(normal + 8, 1.0);
        index = index.wrapping_add(1);
    }
    let scale = x87_quiet_bits(e.mem.u32(TEXTURE_SCALE));
    let mut index = 0i32;
    while index < e.mem.i32(address + POINT_COUNT) {
        let vertex = e
            .mem
            .u32(address + VERTICES)
            .wrapping_add((word_of(index)).wrapping_mul(0xc));
        let u = x87_store32(x87_div(x87_m32(e.mem.u32(vertex)), x87_load32(scale)));
        let vertex = e
            .mem
            .u32(address + VERTICES)
            .wrapping_add((word_of(index)).wrapping_mul(0xc));
        let v = x87_store32(x87_div(x87_m32(e.mem.u32(vertex + 4)), x87_load32(scale)));
        let coordinate = e
            .mem
            .u32(address + TEXTURE_COORDINATES)
            .wrapping_add((word_of(index)).wrapping_mul(8));
        e.mem.set_u32(coordinate, x87_quiet_bits(u));
        e.mem.set_u32(coordinate + 4, x87_quiet_bits(v));
        index = index.wrapping_add(1);
    }
    let mut index = 0i32;
    while index < e.mem.i32(address + POINT_COUNT) {
        let color = e
            .mem
            .u32(address + COLORS)
            .wrapping_add((word_of(index)).wrapping_mul(0x10));
        for k in 0..4u32 {
            e.mem.set_f32(color + 4 * k, 1.0);
        }
        index = index.wrapping_add(1);
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x58)
    );
    if block == 0 {
        return 0;
    }
    let points = u32::from(e.mem.u16(address + POINT_COUNT));
    let triangles = u32::from(e.mem.u16(address + TRIANGLE_COUNT));
    let words = [
        e.mem.u32(address + VERTICES),
        e.mem.u32(address + NORMALS),
        e.mem.u32(address + COLORS),
        e.mem.u32(address + TEXTURE_COORDINATES),
        e.mem.u32(address + INDICES),
    ];
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b630,
        crate::nimain::tri_shape_data::construct_with_arrays(
            e,
            crate::word_as(block),
            crate::word_as(points),
            words[0],
            words[1],
            words[2],
            words[3],
            1,
            0,
            crate::word_as(triangles),
            words[4]
        )
    )
    .addr()
}

// Typed from 00c4e760
pub fn remove_point(e: &mut Engine, this: Ptr<SimpleArray>, index: u32, shrink: u8) {
    remove_at(e, this, index, shrink, 0xc, |e, this, to, from, count| {
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_c6e0,
            crate::pathing::arrays::move_dc6e0(
                e,
                crate::word_as(this),
                crate::word_as(to),
                crate::word_as(from),
                crate::word_as(count)
            )
        );
    });
}

// Typed from 00c4e900
pub fn reverse(e: &mut Engine, this: Ptr<SimpleArray>) {
    let mut front = 0i32;
    let mut back = (e.get(this, SimpleArray::size) as i32).wrapping_sub(1);
    while front < back {
        let buffer = e.get(this, SimpleArray::data);
        let first = buffer.wrapping_add((word_of(front)).wrapping_mul(0xc));
        let last = buffer.wrapping_add(word_of(back).wrapping_mul(0xc));
        let saved = point_words(e, first);
        let moved = point_words(e, last);
        for (k, word) in (0..).zip(&moved) {
            e.mem.set_u32(first + 4 * k, *word);
        }
        let buffer = e.get(this, SimpleArray::data);
        let last = buffer.wrapping_add(word_of(back).wrapping_mul(0xc));
        for (k, word) in (0..).zip(&saved) {
            e.mem.set_u32(last + 4 * k, *word);
        }
        front = front.wrapping_add(1);
        back = back.wrapping_sub(1);
    }
}

// Typed from 00c4e9b0
pub fn remove_order(e: &mut Engine, this: Ptr<SimpleArray>, index: u32, shrink: u8) {
    remove_at(e, this, index, shrink, 4, |e, this, to, from, count| {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb60,
            crate::extra_data::arrays::move_words(
                e,
                crate::word_as(this),
                crate::word_as(to),
                crate::word_as(from),
                crate::word_as(count)
            )
        );
    });
}

// Typed from 00c4eb50
pub fn remove_index(e: &mut Engine, this: Ptr<SimpleArray>, index: u32, shrink: u8) {
    remove_at(e, this, index, shrink, 2, |e, this, to, from, count| {
        typed_call!(
            crate::forms::FAMILY,
            0x005e_fdd0,
            crate::forms::run_005e::move_short_elements(
                e,
                crate::word_as(this),
                crate::word_as(to),
                crate::word_as(from),
                crate::word_as(count)
            )
        );
    });
}

// Typed from 0049e3e0
pub fn delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00c4_ccd0, destroy(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00c54040
pub fn copy_marks(e: &mut Engine, this: Ptr, clone: Ptr, cloning: Ptr) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b330,
        crate::nimain::extra_data::copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(cloning)
        )
    );
    let count = u32::from(e.mem.u16(this.addr().wrapping_add(0x18)));
    let mut index = 0u32;
    while index < count {
        let marks = e.mem.u32(this.addr().wrapping_add(0x10));
        let mark = marks.wrapping_add(index.wrapping_mul(0x10));
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00c5_4b70,
            crate::scene::bsfurnituremarker::ni_t_array_furniture_mark_add(
                e,
                crate::word_as(clone.addr().wrapping_add(0xc)),
                crate::word_as(mark)
            )
        );
        index = index.wrapping_add(1);
    }
}

// Typed from 00c54dd0
pub fn copy_bounds(e: &mut Engine, this: Ptr, clone: Ptr, cloning: Ptr) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b330,
        crate::nimain::extra_data::copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(cloning)
        )
    );
    for offset in [0xcu32, 0x10, 0x14, 0x18, 0x1c, 0x20] {
        let word = e.mem.u32(this.addr().wrapping_add(offset));
        e.mem.set_u32(clone.addr().wrapping_add(offset), word);
    }
}

// Typed from 00c5ced0
pub fn scissor_shape(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) -> Ptr {
    typed_call!(
        crate::geometry::FAMILY,
        0x00a7_44a0,
        crate::geometry::nimain_objects::tri_shape_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), SCISSOR_TRI_SHAPE_VTABLE);
    for (k, word) in (0..).zip(&[first, second, third, fourth]) {
        e.mem.set_u32(this.addr() + 0xc4 + 4 * k, *word);
    }
    this
}

// Typed from 00c63ab0
pub fn decal_data(e: &mut Engine, this: Ptr, value: u32) -> Ptr {
    let object = this.addr();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b2e0,
        crate::nimain::extra_data::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(object, BASE_VTABLE);
    e.mem.set_u32(object + 0xc, value);
    e.mem.set_u32(object, DECAL_PLACEMENT_VECTOR_VTABLE);
    e.mem.set_u32(object + 0x34 + 8, 0);
    e.mem.set_u32(object + 0x34, 0);
    e.mem.set_u32(object + 0x34 + 4, 0);
    e.mem.set_u16(object + 0x10, 0);
    for index in 0..8 {
        e.mem.set_u32(object + 0x14 + 4 * index, 0);
    }
    this
}

// Typed from 00c64640
pub fn decal_group(e: &mut Engine, this: Ptr) -> Ptr {
    let object = this.addr();
    e.mem.set_u16(object, 0);
    for index in 0..8 {
        for (first, part) in [
            (0x4u32, 0u32),
            (0x4, 1),
            (0x4, 2),
            (0x64, 0),
            (0x64, 1),
            (0x64, 2),
        ] {
            let word = e.global::<u32>(DEFAULT_POINT + 4 * part);
            e.mem.set_u32(object + first + 12 * index + 4 * part, word);
        }
    }
    this
}

// Typed from 00c64710
pub fn clear_list(e: &mut Engine, this: Ptr) {
    let list = this.addr();
    let mut node = e.mem.u32(list);
    while node != 0 {
        let next = e.mem.u32(node);
        e.mem.set_u32(node + 8, 0);
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, node]);
        node = next;
    }
    e.mem.set_u32(list + 8, 0);
    e.mem.set_u32(list, 0);
    e.mem.set_u32(list + 4, 0);
}
