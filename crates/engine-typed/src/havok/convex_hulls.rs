//! Plane queries, support points and construction of convex hulls.

// NaN-aware as the exe: a negated comparison takes its branch when the operands are unordered too.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use super::bv_tree_agent3::zip_with;
use super::contacts::shufps;
use super::ragdoll::{copy_vec, inverse_length};
use super::sdk::{
    load4 as load_vec, max_lane as maxps, min_lane as minps, monitor_record as profile_record,
    store4 as store_vec, Lanes as Vec4, PROFILE_END,
};
use crate::native::to_float;
use engine_core::estimate::rcp as rcp_estimate;
use engine_core::prelude::*;
use engine_core::x87::x87_step;
layout! {



    pub struct HkgpConvexHull: 0x14 {


        0x04 memory_size: u16,
        0x06 reference_count: u16,

        0x08 implementation: Ptr<HkgpConvexHullImpl>,

        0x0c extra_word: u32,

        0x10 owned_object: Ptr,
    }



    pub struct HkgpConvexHullImpl: 0x1c0 {

        0x04 index_argument: f32,


        0x24 vertex_list: Ptr,
        0x28 vertex_count: i32,

        0x54 planes: Ptr,
        0x58 plane_count: i32,

        0x1a8 dimensions: i32,

        0x1b0 report_value: u32,

        0x1b4 mass_properties_valid: bool,
        0x1b5 indices_valid: bool,
    }
}
pub(in crate::havok) struct GridLimits {
    pub(in crate::havok) top_double: f64,
    pub(in crate::havok) top_float: f32,
    pub(in crate::havok) bottom_double: f64,
    pub(in crate::havok) bottom_float: f32,
    pub(in crate::havok) round_down: f32,
}
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| e.mem.u32(addr + 4 * crate::crt::small(lane)))
}
use crate::havok::maths::sum3;
fn unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}
const ABS_MASK: u32 = 0x0101_7d10;
const BEST_VOLUME_START: u32 = 0x0101_2054;
const BUILD_CONFIG_DEFAULT_FLOAT: u32 = 0x0106_ea1c;
const CONTAINMENT_DISTANCE_LIMIT: u32 = 0x0103_2980;
const CONTAINMENT_MATRIX: u32 = 0x0126_a3e0;
const CONTAINMENT_OFFSET_LIMIT: u32 = 0x0101_dae8;
const DEFAULT_EXTENTS: u32 = 0x0126_7e30;
const DEFAULT_TRANSFORM: u32 = 0x0126_8370;
const DEGENERATE_ROTATION: u32 = 0x0126_83b0;
const DOMAIN_MINIMUM_WIDTH: u32 = 0x0101_dae8;
const FACES_STATIC_CORNER: u32 = 0x0126_9154;
const FACES_STATIC_GUARD: u32 = 0x0126_9158;
const FACES_STATIC_TRIANGLE: u32 = 0x0126_9150;
const FLOAT_MAX_DOUBLE: u32 = 0x0104_e138;
const GRID_MAX_DOUBLE: u32 = 0x010d_3698;
const GRID_MAX_FLOAT: u32 = 0x010d_3690;
const GRID_MIN_DOUBLE: u32 = 0x010d_3688;
const GRID_MIN_FLOAT: u32 = 0x010d_3694;
const GRID_ROUND_DOWN: u32 = 0x0102_295c;
const HALF_DOUBLE: u32 = 0x0101_1588;
const HALF_FLOAT: u32 = 0x0101_6248;
const MATRIX3_GET_DETERMINANT: u32 = 0x00cd_51c0;
const MESSAGE_DIAGONALIZE: u32 = 0x010d_36a0;
const MESSAGE_DOMAIN_OUT_OF_RANGE: u32 = 0x010d_3718;
const MESSAGE_INTERNAL_ERROR: u32 = 0x010d_36ec;
const MESSAGE_INVALID_DIMENSION: u32 = 0x010d_35ac;
const MESSAGE_INVALID_DIMENSIONS: u32 = 0x010d_3748;
const MESSAGE_NO_INDEX: u32 = 0x010d_3574;
const MESSAGE_NO_MASS_PROPERTIES: u32 = 0x010d_358c;
const MESSAGE_OPERATION_NOT_IMPLEMENTED: u32 = 0x010d_37a8;
const MESSAGE_REQUIRED: u32 = 0x010d_35d4;
const MESSAGE_SAMPLES_FAILED: u32 = 0x010d_36fc;
const MESSAGE_SPLIT_UNSUPPORTED: u32 = 0x010d_3770;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const MOMENT_TEN: u32 = 0x0102_0758;
const MOMENT_TWENTY: u32 = 0x0102_fc70;
const MOMENT_TWO: u32 = 0x0101_1590;
const NEGATIVE_FLOAT_MAX: u32 = 0x0104_e148;
const NEGATIVE_FLOAT_MAX_DOUBLE: u32 = 0x0104_e140;
const NEGATIVE_ZERO: u32 = 0x010c_4990;
const NORMAL_LENGTH_LIMIT: u32 = 0x0103_2980;
const ONES_VECTOR: u32 = 0x010c_7170;
const ONE_FLOAT: u32 = 0x0101_2068;
const PLANE_EPSILON: u32 = 0x0104_da4c;
const PROFILE_VERTEX_ENUMERATION: u32 = 0x010d_3734;
const REBUILD_INDEX_FLOAT: u32 = 0x0106_ea1c;
const REFERENCE_SCALE_DOUBLE: u32 = 0x0101_db80;
const REPORT_BUILDER_SIGNED_NUMBER: u32 = 0x00cc_0280;
const REPORT_CLOSE: u32 = 0x0103_d078;
const REPORT_FILE: u32 = 0x010d_3540;
const REPORT_SINK: u32 = 0x0126_8360;
const RESET_LARGEST: u32 = 0x0104_da48;
const RESET_MATRIX: u32 = 0x0126_8370;
const RESET_MATRIX_ROW_ONE: u32 = 0x0126_8380;
const RESET_MATRIX_ROW_THREE: u32 = 0x0126_83a0;
const RESET_MATRIX_ROW_TWO: u32 = 0x0126_8390;
const SEARCH_START_NEAREST: u32 = 0x0104_da48;
const SEGMENT_ONES: u32 = 0x010e_c7f0;
const SIGN_MASK: u32 = 0x010c_44d0;
const SPLIT_TOLERANCE: u32 = 0x0106_c288;
const THIRD_DOUBLE: u32 = 0x0109_9ee0;
const TOLERANCE_FLOAT: u32 = 0x0101_41cc;
const VOLUME_DIVISOR: u32 = 0x0103_4208;
const WIDTH_MARGIN_DOUBLE: u32 = 0x010d_37d8;
const WIDTH_MINIMUM_FLOAT: u32 = 0x010d_1018;
const ZERO_F32: u32 = 0x0101_1d78;
const ZERO_VECTOR: u32 = 0x010c_7160;
const ZERO_VECTOR_GLOBAL: u32 = 0x0126_7e30;

fn add(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}

fn add_length(total: f32, length: f32) -> f32 {
    x87_quiet(to_float(fld(length) + fld(total)))
}

fn append_vertex_positions(e: &mut Engine, implementation: u32, array: u32) {
    let count = e.mem.i32(implementation + 0x28);
    let old_size = array_append(e, array, count, 0x10);
    let mut destination = (old_size as u32)
        .wrapping_shl(4)
        .wrapping_add(e.mem.u32(array));
    let mut vertex = e.mem.u32(implementation + 0x24);
    while vertex != 0 {
        copy_vec(e, vertex + 0x10, destination);
        destination = destination.wrapping_add(0x10);
        vertex = e.mem.u32(vertex);
    }
}

fn array_append(e: &mut Engine, array: u32, count: i32, element_size: u32) -> i32 {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let size = e.mem.i32(array + 4);
    let needed = count.wrapping_add(size);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < needed {
        let doubled = capacity.wrapping_add(capacity);
        let target = if needed >= doubled { needed } else { doubled };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(target),
                crate::word_as(element_size)
            )
        );
    }
    let size_now = e.mem.i32(array + 4);
    e.mem.set_i32(array + 4, size_now.wrapping_add(count));
    size
}

fn array_prepare_word(e: &mut Engine, array: u32) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(4u32)
            )
        );
    }
}

fn array_push_vector(e: &mut Engine, array: u32, vector: Vec4, allocator_offset: u32) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    let size = e.mem.u32(array + 4);
    if size == capacity {
        let allocator = e.mem.u32(router + allocator_offset);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(0x10u32)
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    store_vec(e, size.wrapping_shl(4).wrapping_add(data), vector);
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

pub(in crate::havok) fn array_push_word(e: &mut Engine, array: u32, value: u32) {
    array_prepare_word(e, array);
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

fn array_reserve_for(e: &mut Engine, array: u32, count: i32, element_size: u32) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < count {
        let doubled = capacity.wrapping_add(capacity);
        let target = if count >= doubled { count } else { doubled };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(target),
                crate::word_as(element_size)
            )
        );
    }
}

fn array_reserve_with(
    e: &mut Engine,
    array: u32,
    count: i32,
    element_size: u32,
    allocator_offset: u32,
) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + allocator_offset);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < count {
        let doubled = capacity.wrapping_add(capacity);
        let target = if count >= doubled { count } else { doubled };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(target),
                crate::word_as(element_size)
            )
        );
    }
}

fn array_take_slot(e: &mut Engine, array: u32, element_size: u32, allocator_offset: u32) -> u32 {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    let size = e.mem.u32(array + 4);
    if size == capacity {
        let allocator = e.mem.u32(router + allocator_offset);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(element_size)
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let slot = size
        .wrapping_mul(element_size)
        .wrapping_add(e.mem.u32(array));
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    slot
}

pub(in crate::havok) fn assert_indices(
    e: &mut Engine,
    implementation: Ptr<HkgpConvexHullImpl>,
    break_address: u32,
) {
    if !e.get(implementation, HkgpConvexHullImpl::indices_valid) {
        report_with_number(
            e,
            MESSAGE_NO_INDEX,
            implementation.addr() + 0x1b0,
            0x79f9_d886,
            0x148,
            break_address,
        );
    }
}

fn build_domain_grid(e: &mut Engine, implementation: u32, points: u32, count: i32) {
    let mut low = load_vec(e, points);
    let mut high = low;
    for index in 1..count {
        let point = load_vec(e, points.wrapping_add((index as u32) << 4));
        low = zip_with(low, point, minps);
        high = zip_with(high, point, maxps);
    }
    let minimum_width: f64 = e.global(DOMAIN_MINIMUM_WIDTH);
    let half: f64 = e.global(HALF_DOUBLE);
    let flt_max: f64 = e.global(FLOAT_MAX_DOUBLE);
    let negative_flt_max: f64 = e.global(NEGATIVE_FLOAT_MAX_DOUBLE);
    for lane in 0..3 {
        if fld(low[lane]) < negative_flt_max || fld(high[lane]) > flt_max {
            report_text(
                e,
                MESSAGE_DOMAIN_OUT_OF_RANGE,
                3,
                0x405a_2174,
                REPORT_FILE,
                0x228,
                Some(0x00d8_17a8),
            );
        }
        if (x87_step(fld(high[lane])) - fld(low[lane])).value() < minimum_width {
            let middle = ((x87_step(fld(high[lane])) + fld(low[lane])) * half).single();
            let lowest = x87_quiet(low[lane]);
            let below = (x87_step(fld(middle)) - minimum_width).single();
            let new_low = if fld(below) > fld(lowest) {
                lowest
            } else {
                below
            };
            low[lane] = x87_quiet(new_low);
            let highest = x87_quiet(high[lane]);
            let above = (x87_step(fld(middle)) + minimum_width).single();
            let new_high = if fld(above) < fld(highest) {
                highest
            } else {
                above
            };
            high[lane] = x87_quiet(new_high);
        }
    }
    let half_extent = mul(splat(e.mem.f32(HALF_FLOAT)), sub(high, low));
    store_vec(e, implementation + 0xf0, add(half_extent, low));
    let cell = refined_reciprocals(with_one(e, half_extent));
    store_vec(e, implementation + 0x100, cell);
    e.mem.set_u32(implementation + 0xfc, 0);
    e.mem.set_u32(implementation + 0x10c, 0);
    let cell = mul(
        splat(e.mem.f32(GRID_MAX_FLOAT)),
        load_vec(e, implementation + 0x100),
    );
    store_vec(e, implementation + 0x100, cell);
    let scale = refined_reciprocals(with_one(e, load_vec(e, implementation + 0x100)));
    store_vec(e, implementation + 0x110, scale);
}

fn build_find_normal(e: &mut Engine, implementation: u32, points: u32, count: i32) {
    let threshold: f64 = e.global(NORMAL_LENGTH_LIMIT);
    let point = |e: &Engine, index: i32| load_vec(e, points.wrapping_add((index as u32) << 4));
    'search: for i in 0..count {
        let origin = point(e, i);
        for j in (i + 1)..count {
            let a = sub(point(e, j), origin);
            for k in (j + 1)..count {
                let b = sub(point(e, k), origin);
                let normal = cross_yzx(a, b);
                let length_squared = sum3(mul(normal, normal));
                let current = load_vec(e, implementation + 0xe0);
                let current_squared = sum3(mul(current, current));
                if fld(current_squared) < fld(length_squared) {
                    store_vec(e, implementation + 0xe0, normal);
                    if fld(length_squared) > threshold {
                        break 'search;
                    }
                }
            }
        }
    }
    let found = load_vec(e, implementation + 0xe0);
    let length_squared = sum3(mul(found, found));
    if length_squared != 0.0 {
        let normal = normalise_with_root(e, found, length_squared);
        store_vec(e, implementation + 0xe0, normal);
    } else {
        let zero = e.mem.f32(ZERO_F32);
        store_vec(
            e,
            implementation + 0xe0,
            [e.mem.f32(ONE_FLOAT), zero, zero, zero],
        );
    }
    let normal = load_vec(e, implementation + 0xe0);
    let offset = x87_quiet(e.mem.f32(ZERO_VECTOR) - sum3(mul(point(e, 0), normal)));
    e.mem.set_f32(implementation + 0xec, offset);
}

fn build_from_array(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    array: u32,
    source: u32,
    config: u32,
) -> i32 {
    let data = e.mem.u32(array);
    let count = e.mem.u32(array + 4);
    e.mem.set_u32(source, data);
    e.mem.set_u32(source + 4, count);
    e.mem.set_u32(source + 8, 0x10);
    typed_call!(crate::havok::FAMILY, 0x00d7_7200, crate::havok::convex_hulls::build_from_strided_points(e, this, Ptr::new(source), Ptr::new(config)); inline)
}

fn build_planar_hull(e: &mut Engine, implementation: u32, count: i32) -> bool {
    let normal = load_vec(e, implementation + 0xe0);
    let axis = dominant_axis(e, normal);
    let item_count = e.mem.i32(implementation + 0x4c);
    swap_item_coordinates(e, implementation, axis, item_count);
    let item_count = e.mem.i32(implementation + 0x4c);
    if item_count > 1 {
        let data = e.mem.u32(implementation + 0x48);
        {
            let parameters = args![data, 0, item_count - 1, 0];
            e.inline_helper().call(0x00d7_af90, &parameters);
        };
    }
    e.with_stack(0x10, |e, hull| {
        let hull = hull.addr();
        e.mem.set_u32(hull, 0);
        e.mem.set_u32(hull + 4, 0);
        e.mem.set_u32(hull + 8, 0x8000_0000);
        array_reserve_for(e, hull, count.wrapping_mul(2), 0x40);
        let old_size = e.mem.i32(hull + 4);
        initialise_new_items(e, hull, old_size, count.wrapping_mul(2));
        e.mem.set_i32(hull + 4, count.wrapping_mul(2));
        let turn = |e: &Engine, size: i32, point: u32| -> i32 {
            let top = e.mem.u32(hull).wrapping_add((size as u32) << 6);
            let a = top.wrapping_sub(0x80);
            let b = top.wrapping_sub(0x40);
            let (ax, ay) = (e.mem.i32(a + 0x20), e.mem.i32(a + 0x24));
            let (bx, by) = (e.mem.i32(b + 0x20), e.mem.i32(b + 0x24));
            let (px, py) = (e.mem.i32(point + 0x20), e.mem.i32(point + 0x24));
            bx.wrapping_sub(ax)
                .wrapping_mul(py.wrapping_sub(ay))
                .wrapping_sub(by.wrapping_sub(ay).wrapping_mul(px.wrapping_sub(ax)))
        };
        let mut size = 0i32;
        for index in 0..count {
            let point = e
                .mem
                .u32(implementation + 0x48)
                .wrapping_add((index as u32) << 6);
            while size >= 2 {
                if turn(e, size, point) > 0 {
                    break;
                }
                size -= 1;
            }
            let slot = e.mem.u32(hull).wrapping_add((size as u32) << 6);
            copy_item(e, point, slot);
            size += 1;
        }
        let lower = size + 1;
        let mut index = count.wrapping_sub(2);
        while index >= 0 {
            let point = e
                .mem
                .u32(implementation + 0x48)
                .wrapping_add((index as u32) << 6);
            while size >= lower {
                if turn(e, size, point) > 0 {
                    break;
                }
                size -= 1;
            }
            let slot = e.mem.u32(hull).wrapping_add((size as u32) << 6);
            copy_item(e, point, slot);
            size += 1;
            index -= 1;
        }
        let again = if size <= 3 {
            let normal = load_vec(e, implementation + 0xe0);
            let axis = dominant_axis(e, normal);
            let item_count = e.mem.i32(implementation + 0x4c);
            swap_item_coordinates(e, implementation, axis, item_count);
            e.mem.set_u32(implementation + 0x1a8, 1);
            true
        } else {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d9_ec10,
                crate::havok::data_containers::initialize_offset(
                    e,
                    crate::word_as(implementation + 0x48),
                    crate::word_as(hull)
                )
            );
            let kept = size - 1;
            array_reserve_for(e, implementation + 0x48, kept, 0x40);
            let old_size = e.mem.i32(implementation + 0x4c);
            initialise_new_items(e, implementation + 0x48, old_size, kept);
            e.mem.set_i32(implementation + 0x4c, kept);
            let normal = load_vec(e, implementation + 0xe0);
            let axis = dominant_axis(e, normal);
            swap_item_coordinates(e, implementation, axis, kept);
            let template = e.mem.alloc(0x40);
            let vertex_count = e.mem.i32(implementation + 0x4c);
            for index in 0..vertex_count {
                let item = e
                    .mem
                    .u32(implementation + 0x48)
                    .wrapping_add((index as u32) << 6);
                new_vertex_from_item(e, implementation, template, item);
            }
            e.mem.free(template);
            e.mem.set_u32(implementation + 0x4c, 0);
            false
        };
        release_array(e, hull, 0x40, 0x10);
        again
    })
}

fn build_split_hull(
    e: &mut Engine,
    implementation: u32,
    out: u32,
    array: u32,
    keep_normal: u32,
) -> bool {
    let hull = Ptr::<HkgpConvexHull>::new(e.mem.u32(out));
    let target = e.get(hull, HkgpConvexHull::implementation);
    let data = e.mem.u32(array);
    let size = e.mem.i32(array + 4);
    let dimensions = typed_call!(crate::havok::FAMILY, 0x00d8_1510, crate::havok::convex_hulls::impl_build(e, target, Ptr::new(data), size, keep_normal, implementation); inline);
    dimensions == e.mem.i32(implementation + 0x1a8)
}

fn build_store_items(e: &mut Engine, implementation: u32, points: u32, count: i32) {
    let limits = grid_limits(e);
    for index in 0..count {
        let at = points.wrapping_add((index as u32) << 4);
        let words = load_bits(e, at);
        let point: Vec4 = words.map(f32::from_bits);
        let offset = load_vec(e, implementation + 0xf0);
        let cell = load_vec(e, implementation + 0x100);
        let quantised = mul(sub(point, offset), cell);
        let integers = [0usize, 1, 2].map(|lane| grid_coordinate(e, &limits, quantised[lane]));
        let item = e
            .mem
            .u32(implementation + 0x48)
            .wrapping_add((index as u32) << 6);
        store_bits_at(e, item + 0x10, words);
        for (lane, value) in integers.into_iter().enumerate() {
            e.mem
                .set_i32(item + 0x20 + 4 * crate::crt::small(lane), value);
        }
        e.mem.set_u32(item + 0x2c, 0);
        e.mem.set_u32(item + 0x30, 0);
        e.mem.set_u32(item + 0x34, 0xffff_ffff);
        if e.mem.u8(implementation + 8) != 0 {
            e.mem.set_u32(item + 0x1c, (index as u32) | 0x3f00_0000);
        }
    }
}

fn build_support_if_missing(e: &mut Engine, implementation: u32) {
    if e.mem.u32(implementation + 0x64) != 0 {
        return;
    }
    let count = e.mem.i32(implementation + 0x28);
    e.with_stack(0x10, |e, array| {
        let array = array.addr();
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        let old_size = array_append(e, array, count, 0x10);
        let data = e.mem.u32(array);
        let mut destination = (old_size as u32).wrapping_shl(4).wrapping_add(data);
        let mut node = e.mem.u32(implementation + 0x24);
        while node != 0 {
            copy_vec(e, node + 0x10, destination);
            destination = destination.wrapping_add(0x10);
            node = e.mem.u32(node);
        }
        engine_core::typed_call!(crate::havok::FAMILY, 0x00de_dcf0, crate::havok::geometry_and_allocators::hkgeometryprocessing_link::vectors_are_transposed_four_to_a_block(e,crate::word_as(array),crate::word_as(implementation + 0x60)));
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array);
            e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) << 4]);
        }
    });
}

fn compare_corners(e: &Engine, triangle: u32, index: u32) -> std::cmp::Ordering {
    let this_corner = vertex_key(e, triangle_vertex(e, triangle, index));
    let next = vertex_key(e, triangle_vertex(e, triangle, next_corner(index)));
    this_corner.cmp(&next)
}

fn copy_item(e: &mut Engine, from: u32, to: u32) {
    copy_vec(e, from + 0x10, to + 0x10);
    for offset in [0x20u32, 0x24, 0x28] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
    copy_through_x87(e, to + 0x2c, from + 0x2c);
    for offset in [0x30u32, 0x34] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
}

fn copy_through_x87(e: &mut Engine, to: u32, from: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}

fn cross_yzx(a: Vec4, b: Vec4) -> Vec4 {
    sub(
        mul(shufps(a, a, 0xc9), shufps(b, b, 0xd2)),
        mul(shufps(a, a, 0xd2), shufps(b, b, 0xc9)),
    )
}

fn delete_object(e: &mut Engine, object: u32) {
    if object != 0 {
        e.vcall(object, 0, &args![1u32]);
    }
}

fn dominant_axis(e: &Engine, normal: Vec4) -> u32 {
    let mask = load_bits(e, ABS_MASK);
    let absolute: Vec4 =
        std::array::from_fn(|lane| f32::from_bits(normal[lane].to_bits() & mask[lane]));
    let (x, y, z) = (fld(absolute[0]), fld(absolute[1]), fld(absolute[2]));
    if y > x {
        if z > y {
            2
        } else {
            1
        }
    } else if z > x {
        2
    } else {
        0
    }
}

fn drop_split_hull(e: &mut Engine, out: u32) {
    let hull = e.mem.u32(out);
    delete_object(e, hull);
    e.mem.set_u32(out, 0);
}

fn edge_length(e: &Engine, to: u32, from: u32) -> f32 {
    let difference = sub(load_vec(e, to), load_vec(e, from));
    sum3(mul(difference, difference)).sqrt()
}

fn fan_determinant_sum(
    e: &mut Engine,
    implementation: u32,
    scratch: u32,
    start: u32,
    start_corner: u32,
) -> f32 {
    let mut sum = 0.0f32;
    let rows = scratch;
    let out = scratch + 0x40;
    let determinant = |e: &mut Engine, tri: u32, corner: u32, sum: f32| -> f32 {
        let vertex_at = |e: &Engine, index: u32| e.mem.u32(tri + 8 + 4 * index);
        let next = (9u32 >> ((corner * 2) & 0x1f)) & 3;
        let after = (0x12u32 >> ((corner * 2) & 0x1f)) & 3;
        let reference = grid_position(e, implementation, vertex_at(e, next));
        let a = sub(
            grid_position(e, implementation, vertex_at(e, corner)),
            reference,
        );
        let b = sub(
            grid_position(e, implementation, vertex_at(e, after)),
            reference,
        );
        let link = e.mem.u32(tri + 0x14 + 4 * corner);
        let neighbour = link & 0xffff_fffc;
        let neighbour_index = (0x12u32 >> (((link & 3) * 2) & 0x1f)) & 3;
        let far = e.mem.u32(neighbour + 8 + 4 * neighbour_index);
        let c = sub(grid_position(e, implementation, far), reference);
        store_vec(e, rows, a);
        store_vec(e, rows + 0x10, b);
        store_vec(e, rows + 0x20, c);
        let result = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cd_51c0,
            crate::havok::vector_geometry::matrix3_get_determinant(
                e,
                crate::word_as(rows),
                crate::word_as(out)
            )
        ))
        .u32();
        let value = e.mem.f32(result);
        to_float(fld(value) + fld(sum))
    };
    let (mut tri, mut corner) = (start, start_corner);
    loop {
        sum = determinant(e, tri, corner, sum);
        let after = (0x12u32 >> ((corner * 2) & 0x1f)) & 3;
        let link = e.mem.u32(tri + 0x14 + 4 * after);
        let tag = link & 3;
        let next_triangle = link & 0xffff_fffc;
        if next_triangle == 0 {
            let first = e.mem.u32(start + 0x14 + 4 * start_corner);
            let mut tri = first & 0xffff_fffc;
            let mut corner = (9u32 >> (((first & 3) * 2) & 0x1f)) & 3;
            while tri != 0 {
                sum = determinant(e, tri, corner, sum);
                let link = e.mem.u32(tri + 0x14 + 4 * corner);
                tri = link & 0xffff_fffc;
                corner = (9u32 >> (((link & 3) * 2) & 0x1f)) & 3;
            }
            return sum;
        }
        tri = next_triangle;
        corner = tag;
        if next_triangle.wrapping_add(tag) == start.wrapping_add(start_corner) {
            return sum;
        }
    }
}

fn fld(value: f32) -> f64 {
    f64::from(x87_quiet(value))
}

fn grid_coordinate(e: &mut Engine, limits: &GridLimits, value: f32) -> i32 {
    let quiet = x87_quiet(value);
    let m = if fld(quiet) > limits.top_double {
        x87_quiet(limits.top_float)
    } else {
        quiet
    };
    let (rounding, base) = if fld(m) < limits.bottom_double {
        (x87_quiet(limits.round_down), x87_quiet(limits.bottom_float))
    } else if fld(m) < 0.0 {
        (x87_quiet(limits.round_down), m)
    } else {
        (x87_quiet(e.mem.f32(HALF_FLOAT)), m)
    };
    let sum = (x87_step(fld(rounding)) + fld(base)).value();
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, sum)
    ))
    .i32()
}

fn grid_coordinates(e: &Engine, item: u32) -> [i32; 3] {
    [
        e.mem.i32(item + 0x20),
        e.mem.i32(item + 0x24),
        e.mem.i32(item + 0x28),
    ]
}

fn grid_from_integers(e: &Engine, implementation: u32, p: [i32; 3]) -> Vec4 {
    let coordinates = [p[0] as f32, p[1] as f32, p[2] as f32, e.mem.f32(ZERO_F32)];
    let scale = load_vec(e, implementation + 0x110);
    let offset = load_vec(e, implementation + 0xf0);
    add(mul(coordinates, scale), offset)
}

pub(in crate::havok) fn grid_limits(e: &Engine) -> GridLimits {
    GridLimits {
        top_double: e.global(GRID_MAX_DOUBLE),
        top_float: e.global(GRID_MAX_FLOAT),
        bottom_double: e.global(GRID_MIN_DOUBLE),
        bottom_float: e.global(GRID_MIN_FLOAT),
        round_down: e.global(GRID_ROUND_DOWN),
    }
}

fn grid_position(e: &Engine, implementation: u32, vertex: u32) -> Vec4 {
    let coordinates = [
        e.mem.i32(vertex + 0x20) as f32,
        e.mem.i32(vertex + 0x24) as f32,
        e.mem.i32(vertex + 0x28) as f32,
        e.mem.f32(ZERO_F32),
    ];
    let scale = load_vec(e, implementation + 0x110);
    let offset = load_vec(e, implementation + 0xf0);
    add(mul(coordinates, scale), offset)
}

fn guard_indices(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    break_address: u32,
) -> Ptr<HkgpConvexHullImpl> {
    let implementation = e.get(this, HkgpConvexHull::implementation);
    assert_indices(e, implementation, break_address);
    e.get(this, HkgpConvexHull::implementation)
}

pub(in crate::havok) fn guard_mass_properties(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    break_address: u32,
) -> Ptr<HkgpConvexHullImpl> {
    let implementation = e.get(this, HkgpConvexHull::implementation);
    if !e.get(implementation, HkgpConvexHullImpl::mass_properties_valid) {
        report_with_number(
            e,
            MESSAGE_NO_MASS_PROPERTIES,
            implementation.addr() + 0x1b0,
            0x79f9_d887,
            0x14e,
            break_address,
        );
    }
    e.get(this, HkgpConvexHull::implementation)
}

fn has_neighbour(e: &Engine, triangle: u32, index: u32) -> bool {
    e.mem.u32(triangle + 0x14 + 4 * index) & 0xffff_fffc != 0
}

fn init_triangle(e: &mut Engine, triangle: u32, vertices: [u32; 3]) {
    e.mem.set_u32(triangle + 8, vertices[0]);
    e.mem.set_u32(triangle + 0xc, vertices[1]);
    e.mem.set_u32(triangle + 0x10, vertices[2]);
    e.mem.set_u32(triangle + 0x40, 0);
    e.mem.set_u32(triangle + 0x44, 0xffff_ffff);
    for vertex in vertices {
        let uses = e.mem.u32(vertex + 0x30);
        e.mem.set_u32(vertex + 0x30, uses.wrapping_add(1));
    }
    let points = vertices.map(|vertex| grid_coordinates(e, vertex));
    let normal = integer_normal(points[0], points[1], points[2]);
    for (index, value) in normal.into_iter().enumerate() {
        e.mem
            .set_i32(triangle + 0x20 + 4 * crate::crt::small(index), value);
    }
    e.mem.set_u32(triangle + 0x30, 0);
    e.mem.set_u32(triangle + 0x34, 0);
    if normal != [0, 0, 0] {
        let constant = plane_constant(points[0], normal);
        let (low, high) = crate::crt::words(constant as u64);
        e.mem.set_u32(triangle + 0x30, low);
        e.mem.set_u32(triangle + 0x34, high);
    }
}

fn initialise_new_items(e: &mut Engine, array: u32, old_size: i32, new_size: i32) {
    let mut item = (old_size as u32)
        .wrapping_shl(6)
        .wrapping_add(e.mem.u32(array));
    for _ in 0..new_size.wrapping_sub(old_size).max(0) {
        if item != 0 {
            e.mem.set_u32(item + 0x2c, 0);
            e.mem.set_u32(item + 0x34, 0xffff_ffff);
        }
        item = item.wrapping_add(0x40);
    }
}

fn integer_normal(p: [i32; 3], q: [i32; 3], r: [i32; 3]) -> [i32; 3] {
    let a = [
        q[0].wrapping_sub(p[0]),
        q[1].wrapping_sub(p[1]),
        q[2].wrapping_sub(p[2]),
    ];
    let b = [
        r[0].wrapping_sub(p[0]),
        r[1].wrapping_sub(p[1]),
        r[2].wrapping_sub(p[2]),
    ];
    [
        b[2].wrapping_mul(a[1])
            .wrapping_sub(b[1].wrapping_mul(a[2])),
        b[0].wrapping_mul(a[2])
            .wrapping_sub(b[2].wrapping_mul(a[0])),
        b[1].wrapping_mul(a[0])
            .wrapping_sub(b[0].wrapping_mul(a[1])),
    ]
}

fn list_last(e: &Engine, first: u32) -> u32 {
    let mut node = first;
    if node == 0 {
        return 0;
    }
    loop {
        let next = e.mem.u32(node);
        if next == 0 {
            return node;
        }
        node = next;
    }
}

fn list_link_front(e: &mut Engine, list: u32, item: u32) {
    e.mem.set_u32(item + 4, 0);
    let head = e.mem.u32(list + 0xc);
    e.mem.set_u32(item, head);
    let head = e.mem.u32(list + 0xc);
    if head != 0 {
        e.mem.set_u32(head + 4, item);
    }
    let count = e.mem.u32(list + 0x10);
    e.mem.set_u32(list + 0x10, count.wrapping_add(1));
    e.mem.set_u32(list + 0xc, item);
}

fn list_take_item(
    e: &mut Engine,
    list: u32,
    head_offset: u32,
    count_offset: u32,
    allocate_new: fn(&mut Engine, u32) -> u32,
) -> u32 {
    let mut block;
    if e.mem.u32(list + 4) == 0 {
        block = allocate_new(e, list);
    } else {
        let blocks = e.mem.u32(list);
        block = e.mem.u32(blocks);
        if e.mem.u32(block + head_offset) == 0 {
            block = allocate_new(e, list);
        }
    }
    let item = e.mem.u32(block + head_offset);
    let next = e.mem.u32(item);
    e.mem.set_u32(block + head_offset, next);
    let used = e.mem.u32(block + count_offset);
    e.mem.set_u32(block + count_offset, used.wrapping_add(1));
    item
}

fn map_finish(e: &mut Engine, map: u32) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1a90,
        crate::havok::operations::hk_map_base_u32_clear_and_deallocate(
            e,
            crate::word_as(map),
            crate::word_as(allocator)
        )
    );
    engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words map);
}

fn map_reserve(e: &mut Engine, map: u32, count: u32) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1fe0,
        crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_reserve(
            e,
            crate::word_as(map),
            crate::word_as(allocator),
            crate::word_as(count)
        )
    );
}

fn map_start(e: &mut Engine, map: u32) {
    e.mem.set_u32(map, 0);
    e.mem.set_u32(map + 4, 0);
    e.mem.set_u32(map + 8, 0xffff_ffff);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1fe0,
        crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_reserve(
            e,
            crate::word_as(map),
            crate::word_as(allocator),
            crate::word_as(0u32)
        )
    );
}

fn mark_fan(e: &mut Engine, start: u32, start_corner: u32) -> bool {
    let bump = |e: &mut Engine, vertex: u32| -> f32 {
        let mark = to_float(fld(e.mem.f32(vertex + 0x2c)) + 1.0);
        e.mem.set_f32(vertex + 0x2c, mark);
        mark
    };
    let first = e.mem.u32(start + 8 + 4 * start_corner);
    bump(e, first);
    let mut conflict = false;
    let (mut tri, mut corner) = (start, start_corner);
    loop {
        let next = (9u32 >> ((corner * 2) & 0x1f)) & 3;
        let vertex = e.mem.u32(tri + 8 + 4 * next);
        if bump(e, vertex) > 1.0 {
            conflict = true;
        }
        let after = (0x12u32 >> ((corner * 2) & 0x1f)) & 3;
        let link = e.mem.u32(tri + 0x14 + 4 * after);
        let next_triangle = link & 0xffff_fffc;
        if next_triangle == 0 {
            let first = e.mem.u32(start + 0x14 + 4 * start_corner);
            let mut tri = first & 0xffff_fffc;
            let mut corner = (9u32 >> (((first & 3) * 2) & 0x1f)) & 3;
            while tri != 0 {
                let next = (9u32 >> ((corner * 2) & 0x1f)) & 3;
                let vertex = e.mem.u32(tri + 8 + 4 * next);
                if bump(e, vertex) > 1.0 {
                    conflict = true;
                }
                let link = e.mem.u32(tri + 0x14 + 4 * corner);
                tri = link & 0xffff_fffc;
                corner = (9u32 >> (((link & 3) * 2) & 0x1f)) & 3;
            }
            return conflict;
        }
        tri = next_triangle;
        corner = link & 3;
        if next_triangle.wrapping_add(corner) == start.wrapping_add(start_corner) {
            return conflict;
        }
    }
}

fn mass_properties_point(e: &mut Engine, implementation: u32) {
    e.mem.set_f32(implementation + 0x1a4, 0.0);
    e.mem.set_u8(implementation + 0x1b4, 1);
    e.mem.set_f32(implementation + 0x1a0, 0.0);
    let identity = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_4b50,
        crate::havok::callbacks::hk_matrix3_get_identity(e)
    );
    copy_vec(e, identity, implementation + 0x170);
    copy_vec(e, identity + 0x10, implementation + 0x180);
    copy_vec(e, identity + 0x20, implementation + 0x190);
    copy_vec(e, ZERO_VECTOR_GLOBAL, implementation + 0x160);
    copy_vec(e, RESET_MATRIX, implementation + 0x120);
    copy_vec(e, RESET_MATRIX_ROW_ONE, implementation + 0x130);
    copy_vec(e, RESET_MATRIX_ROW_TWO, implementation + 0x140);
    copy_vec(e, RESET_MATRIX_ROW_THREE, implementation + 0x150);
}

fn mass_properties_polygon(e: &mut Engine, implementation: u32) {
    let count = e.mem.i32(implementation + 0x28);
    let seed = load_vec(e, ZERO_VECTOR_GLOBAL);
    e.with_stack(0x10, |e, array| {
        let array = array.addr();
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        let old_size = array_append(e, array, count, 0x10);
        let data = e.mem.u32(array);
        let mut destination = (old_size as u32).wrapping_shl(4).wrapping_add(data);
        let mut node = e.mem.u32(implementation + 0x24);
        while node != 0 {
            let position = grid_position(e, implementation, node);
            store_vec(e, destination, position);
            destination = destination.wrapping_add(0x10);
            node = e.mem.u32(node);
        }
        let zero = e.mem.f32(ZERO_F32);
        let size = e.mem.i32(array + 4);
        let mut total = 0.0f32;
        let mut sum = seed;
        if size.wrapping_sub(1) > 1 {
            let origin = load_vec(e, data);
            let normal = load_vec(e, implementation + 0xe0);
            let third = e.global::<f64>(THIRD_DOUBLE);
            for index in 1..size.wrapping_sub(1) {
                let at = data.wrapping_add((index as u32).wrapping_shl(4));
                let first = sub(load_vec(e, at), origin);
                let second = sub(load_vec(e, at.wrapping_add(0x10)), origin);
                let cross = sub(
                    mul(shufps(second, second, 0xd2), shufps(first, first, 0xc9)),
                    mul(shufps(second, second, 0xc9), shufps(first, first, 0xd2)),
                );
                let area = to_float(fld(sum3(mul(cross, normal))).abs());
                let both = add(second, first);
                total = x87_quiet(to_float(fld(area) + fld(total)));
                let weight = (x87_step(fld(area)) * third).single();
                sum = add(mul(splat(weight), both), sum);
            }
        }
        e.mem.set_u8(implementation + 0x1b4, 1);
        let half = (x87_step(fld(total)) * e.global::<f64>(HALF_DOUBLE)).value();
        e.mem.set_f32(implementation + 0x1a4, to_float(half));
        e.mem.set_u32(implementation + 0x170, 0x3f80_0000);
        let reciprocal = to_float(1.0 / fld(total));
        let one = e.mem.f32(ONE_FLOAT);
        store_vec(e, implementation + 0x160, [one, zero, zero, zero]);
        let origin = load_vec(e, data);
        store_vec(
            e,
            implementation + 0x150,
            add(mul(splat(reciprocal), sum), origin),
        );
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array);
            e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) << 4]);
        }
    });
}

fn mass_properties_solid(e: &mut Engine, implementation: u32, frame: u32) {
    let zero = e.mem.f32(ZERO_F32);
    let centroid_pointer = typed_call!(crate::havok::FAMILY, 0x00d7_aa30, crate::havok::convex_hulls::impl_get_centroid(e, Ptr::new(implementation)); inline).addr();
    let centroid = load_vec(e, centroid_pointer);
    let mut total_area = 0.0f32;
    let mut total_volume = 0.0f32;
    let seed = load_vec(e, ZERO_VECTOR_GLOBAL);
    let mut centre_sum = seed;
    let mut first_moments = seed;
    let mut second_moments = seed;
    let two = e.global::<f64>(MOMENT_TWO);
    let mut triangle = e.mem.u32(implementation + 0x3c);
    while triangle != 0 {
        let vertices = [
            e.mem.u32(triangle + 8),
            e.mem.u32(triangle + 0xc),
            e.mem.u32(triangle + 0x10),
        ];
        let rows = vertices.map(|vertex| sub(grid_position(e, implementation, vertex), centroid));
        for (index, row) in rows.iter().enumerate() {
            store_vec(e, frame + 0x40 + 0x10 * crate::crt::small(index), *row);
        }
        let determinant_at = e
            .call(MATRIX3_GET_DETERMINANT, &args![frame + 0x40, frame + 0x1e0])
            .u32();
        let determinant = x87_quiet(e.mem.f32(determinant_at));
        let a = load_vec(e, frame + 0x40);
        let b = load_vec(e, frame + 0x50);
        let c = load_vec(e, frame + 0x60);

        let (edge_b, edge_c) = (sub(b, rows[0]), sub(c, rows[0]));
        let cross = sub(
            mul(shufps(edge_c, edge_c, 0xd2), shufps(edge_b, edge_b, 0xc9)),
            mul(shufps(edge_c, edge_c, 0xc9), shufps(edge_b, edge_b, 0xd2)),
        );
        let length = sum3(mul(cross, cross)).sqrt();
        total_area = add_length(total_area, length);
        let weighted = mul(add(add(rows[0], b), c), splat(determinant));
        centre_sum = add(weighted, centre_sum);
        total_volume = x87_quiet(to_float(fld(determinant) + fld(total_volume)));

        let (ax, ay, az) = (fld(a[0]), fld(a[1]), fld(a[2]));
        let (bx, by, bz) = (fld(b[0]), fld(b[1]), fld(b[2]));
        let (cx, cy, cz) = (fld(c[0]), fld(c[1]), fld(c[2]));
        let d = fld(determinant);
        let twice = |value: f64| (x87_step(value) + value).value();

        let t = cx * bx + bx * ax;
        let t = (x87_step(t) + x87_step(cx) * ax).value();
        let t = (x87_step(ax) * ax + t).value();
        let t = (x87_step(t) + x87_step(bx) * bx).value();
        let t = (x87_step(t) + x87_step(cx) * cx).value();
        first_moments[0] = (x87_step(d) * t + fld(first_moments[0])).single();

        let t = cz * by + bz * ay;
        let t = (x87_step(t) + x87_step(az) * cy).value();
        let t = (x87_step(t) + x87_step(cz) * ay).value();
        let t = (x87_step(t) + x87_step(az) * by).value();
        let t = (x87_step(t) + x87_step(cy) * bz).value();
        let t = (x87_step(t) + twice(az * ay)).value();
        let t = (x87_step(t) + twice(by * bz)).value();
        let t = (x87_step(t) + twice(cy * cz)).value();
        second_moments[0] = (x87_step(t) * d + fld(second_moments[0])).single();

        let t = ay * by + cy * by;
        let t = (x87_step(t) + x87_step(cy) * ay).value();
        let t = (x87_step(t) + x87_step(ay) * ay).value();
        let t = (x87_step(t) + x87_step(by) * by).value();
        let t = (x87_step(t) + x87_step(cy) * cy).value();
        first_moments[1] = (x87_step(t) * d + fld(first_moments[1])).single();

        let t = az * bx + bz * cx;
        let t = (x87_step(t) + x87_step(cz) * ax).value();
        let t = (x87_step(t) + x87_step(az) * cx).value();
        let t = (x87_step(t) + x87_step(bz) * ax).value();
        let t = (x87_step(t) + x87_step(cz) * bx).value();
        let t = (x87_step(t) + twice(az * ax)).value();
        let t = (x87_step(t) + twice(bz * bx)).value();
        let t = (x87_step(t) + twice(cz * cx)).value();
        second_moments[1] = (x87_step(t) * d + fld(second_moments[1])).single();

        let t = bz * cz + az * bz;
        let t = (x87_step(t) + x87_step(cz) * az).value();
        let t = (x87_step(t) + x87_step(az) * az).value();
        let t = (x87_step(t) + x87_step(bz) * bz).value();
        let t = (x87_step(t) + x87_step(cz) * cz).value();
        first_moments[2] = (x87_step(t) * d + fld(first_moments[2])).single();

        let t = cy * bx + by * ax;
        let t = (x87_step(t) + x87_step(ay) * cx).value();
        let t = (x87_step(t) + x87_step(cy) * ax).value();
        let t = (x87_step(t) + x87_step(ay) * bx).value();
        let t = (x87_step(t) + x87_step(by) * cx).value();
        let t = (x87_step(two) * (x87_step(ax) * ay) + t).value();
        let t = (x87_step(two) * (x87_step(bx) * by) + t).value();
        let t = (x87_step(t) + x87_step(two) * (x87_step(cx) * cy)).value();
        second_moments[2] = (x87_step(t) * d + fld(second_moments[2])).single();
        triangle = e.mem.u32(triangle);
    }
    let volume_sum = fld(total_volume);
    let reciprocal =
        (x87_step(1.0) / (x87_step(e.global::<f64>(REFERENCE_SCALE_DOUBLE)) * volume_sum)).single();
    let half_area = (x87_step(fld(total_area)) * e.global::<f64>(HALF_DOUBLE)).value();
    let new_centre = add(mul(splat(reciprocal), centre_sum), centroid);
    e.mem.set_f32(implementation + 0x1a4, to_float(half_area));
    store_vec(e, implementation + 0x150, new_centre);
    let volume = (x87_step(volume_sum) / e.global::<f64>(VOLUME_DIVISOR)).single();
    e.mem.set_f32(implementation + 0x1a0, volume);
    if !(fld(volume) > f64::from(e.mem.f32(PLANE_EPSILON))) {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(
                e,
                crate::word_as(implementation + 0x120),
                crate::word_as(DEGENERATE_ROTATION)
            )
        );
        e.mem.set_f32(implementation + 0x1a0, 0.0);
        copy_vec(e, ZERO_VECTOR_GLOBAL, implementation + 0x170);
        copy_vec(e, ZERO_VECTOR_GLOBAL, implementation + 0x180);
        copy_vec(e, ZERO_VECTOR_GLOBAL, implementation + 0x190);
        e.mem.set_u8(implementation + 0x1b4, 1);
        copy_vec(e, ZERO_VECTOR_GLOBAL, implementation + 0x160);
        return;
    }
    let delta = sub(new_centre, centroid);
    let tenth = (x87_step(1.0) / (x87_step(volume_sum) * e.global::<f64>(MOMENT_TEN))).single();
    let twentieth =
        (x87_step(1.0) / (x87_step(volume_sum) * e.global::<f64>(MOMENT_TWENTY))).single();
    let first = mul(splat(tenth), first_moments);
    let (m88, m84, m80) = (fld(first[2]), fld(first[1]), fld(first[0]));
    let second = mul(splat(twentieth), second_moments);
    let negative_zero = e.mem.f32(NEGATIVE_ZERO);
    let product_xy = negative_zero - second[2];
    let sum_one = to_float(m88 + m84);
    let product_xz = negative_zero - second[1];
    let sum_two = to_float(m88 + m80);
    let sum_three = to_float(m80 + m84);
    let product_yz = negative_zero - second[0];

    store_vec(e, frame + 0x40, [sum_one, product_xy, product_xz, zero]);
    store_vec(e, frame + 0x50, [product_xy, sum_two, product_yz, zero]);
    store_vec(e, frame + 0x60, [product_xz, product_yz, sum_three, zero]);
    store_vec(e, frame + 0xc0, delta);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_4cc0,
        crate::havok::inertia_vectors::hk_matrix3_set_cross_skew_symmetric(
            e,
            crate::word_as(frame + 0x180),
            crate::word_as(frame + 0xc0)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_4cc0,
        crate::havok::inertia_vectors::hk_matrix3_set_cross_skew_symmetric(
            e,
            crate::word_as(frame + 0x120),
            crate::word_as(ZERO_VECTOR_GLOBAL)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_55b0,
        crate::havok::matrix_and_memory_ops::hkmatrix3_dispatch::hk_matrix3_set_mul_ov2(
            e,
            crate::word_as(frame + 0x1b0),
            crate::word_as(frame + 0x180),
            crate::word_as(frame + 0x180)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_55b0,
        crate::havok::matrix_and_memory_ops::hkmatrix3_dispatch::hk_matrix3_set_mul_ov2(
            e,
            crate::word_as(frame + 0x150),
            crate::word_as(frame + 0x120),
            crate::word_as(frame + 0x120)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_4b60,
        crate::havok::constraint_context::hk_matrix3_transpose(e, crate::word_as(frame + 0x150))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_5180,
        crate::havok::matrix_and_memory_ops::hkmatrix3_state::hk_matrix3_sub(
            e,
            crate::word_as(frame + 0x1b0),
            crate::word_as(frame + 0x150)
        )
    );
    let one = e.mem.f32(ONE_FLOAT);
    store_vec(e, frame + 0xa0, [one, 0.0, 0.0, 0.0]);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_4d90,
        crate::havok::matrix_and_memory_ops::hkmatrix3_sdk::add_mul_adds_the_scaled_columns(
            e,
            crate::word_as(frame + 0x40),
            crate::word_as(frame + 0xa0),
            crate::word_as(frame + 0x1b0)
        )
    );
    let epsilon = x87_quiet_bits(e.mem.u32(TOLERANCE_FLOAT));
    let status = engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_56c0, crate::havok::matrix_and_memory_ops::hkmatrix3_link::diagonalising_a_symmetric_matrix(e,crate::word_as(frame + 0x40),crate::word_as(frame + 0xf0),crate::word_as(frame + 0xd0),crate::word_as(0x80u32),crate::word_as(epsilon)); registers frame + 0x40, frame + 0xf0, frame + 0xd0, 0x80u32, epsilon)
        .u32();
    if status == 1 {
        report_with_number(
            e,
            MESSAGE_DIAGONALIZE,
            implementation + 0x1b0,
            0x45465,
            0x6d9,
            0x00d7_bdc7,
        );
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_4b60,
        crate::havok::constraint_context::hk_matrix3_transpose(e, crate::word_as(frame + 0xf0))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_2fc0,
        crate::havok::entity_simulation::hk_rotation_renormalize(e, crate::word_as(frame + 0xf0))
    );
    copy_vec(e, frame + 0x40, implementation + 0x170);
    copy_vec(e, frame + 0x50, implementation + 0x180);
    copy_vec(e, frame + 0x60, implementation + 0x190);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_5880,
        crate::havok::entity_simulation::hk_matrix3_change_basis(
            e,
            crate::word_as(frame + 0x40),
            crate::word_as(frame + 0xf0)
        )
    );
    let diagonal = [
        e.mem.f32(frame + 0x40),
        e.mem.f32(frame + 0x54),
        e.mem.f32(frame + 0x68),
        zero,
    ];
    store_vec(e, implementation + 0x160, diagonal);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_4b60,
        crate::havok::constraint_context::hk_matrix3_transpose(e, crate::word_as(frame + 0xf0))
    );
    copy_vec(e, frame + 0xf0, implementation + 0x120);
    copy_vec(e, frame + 0x100, implementation + 0x130);
    copy_vec(e, frame + 0x110, implementation + 0x140);
    e.mem.set_u8(implementation + 0x1b4, 1);
}

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}

fn negated_offset(e: &mut Engine, plane: u32) -> f32 {
    x87_quiet(e.mem.f32(ZERO_VECTOR) - e.mem.f32(plane + 0xc))
}

fn new_hull(e: &mut Engine) -> Ptr<HkgpConvexHull> {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x14u32]).u32();
    e.mem.set_u16(block + 4, 0x14);
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d7_6ca0,
        crate::havok::operations::hkgp_convex_hull_construct(
            e,
            crate::word_as(Ptr::<()>::new(block))
        )
    ))
    .ptr()
}

fn new_split_hull(
    e: &mut Engine,
    implementation: u32,
    out: u32,
    copy_normal: bool,
) -> Ptr<HkgpConvexHull> {
    let hull = new_hull(e);
    e.mem.set_u32(out, hull.addr());
    let target = e.get(hull, HkgpConvexHull::implementation).addr();
    for word in 0..4u32 {
        let value = e.mem.u32(implementation + 4 * word);
        e.mem.set_u32(target + 4 * word, value);
    }
    if copy_normal {
        let target = e
            .get(
                Ptr::<HkgpConvexHull>::new(e.mem.u32(out)),
                HkgpConvexHull::implementation,
            )
            .addr();
        copy_vec(e, implementation + 0xe0, target + 0xe0);
    }
    hull
}

fn new_triangle(e: &mut Engine, implementation: u32, template: u32) -> u32 {
    e.mem.set_u32(template + 0x38, 0xffff_ffff);
    e.mem.set_u32(template + 0x44, 0xffff_ffff);
    typed_call!(crate::havok::FAMILY, 0x00d7_efc0, crate::havok::convex_hulls::allocate_triangle_copy(e, Ptr::new(implementation + 0x30), Ptr::new(template)); inline)
}

fn new_vertex_from_item(e: &mut Engine, implementation: u32, template: u32, item: u32) -> u32 {
    e.mem.set_u32(template + 0x2c, 0);
    e.mem.set_u32(template + 0x34, 0xffff_ffff);
    let vertex = typed_call!(crate::havok::FAMILY, 0x00d7_ef20, crate::havok::convex_hulls::allocate_vertex_copy(e, Ptr::new(implementation + 0x18), Ptr::new(template)); inline);
    copy_vec(e, item + 0x10, vertex + 0x10);
    for offset in [0x20u32, 0x24, 0x28] {
        let word = e.mem.u32(item + offset);
        e.mem.set_u32(vertex + offset, word);
    }
    copy_through_x87(e, vertex + 0x2c, item + 0x2c);
    e.mem.set_u32(vertex + 0x30, 0);
    let word = e.mem.u32(item + 0x34);
    e.mem.set_u32(vertex + 0x34, word);
    vertex
}

fn next_corner(index: u32) -> u32 {
    (9u32 >> ((2 * index) & 0x1f)) & 3
}

fn normalise_with_root(e: &mut Engine, vector: Vec4, length_squared: f32) -> Vec4 {
    let length = to_float(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_6040,
        crate::crt::math::ci_sqrt(e, fld(length_squared))
    ));
    let inverse = to_float(1.0 / fld(length));
    mul(splat(inverse), vector)
}

fn plane_constant(p: [i32; 3], n: [i32; 3]) -> i64 {
    let sum = i64::from(n[1])
        .wrapping_mul(i64::from(p[1]))
        .wrapping_add(i64::from(n[2]).wrapping_mul(i64::from(p[2])))
        .wrapping_add(i64::from(n[0]).wrapping_mul(i64::from(p[0])));
    sum.wrapping_neg()
}

fn product_64(e: &mut Engine, first: i32, second: i32) -> i64 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_c300,
        crate::crt::math::allmul(e, i64::from(first) as u64, i64::from(second) as u64)
    ) as i64
}

fn push_pair(e: &mut Engine, array: u32, pointer: u32, tag: u32) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0xc);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(8u32)
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(8));
    if slot != 0 {
        e.mem.set_u32(slot, pointer);
        e.mem.set_u32(slot + 4, tag);
    }
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

fn refined_reciprocals(x: Vec4) -> Vec4 {
    let estimate: Vec4 = std::array::from_fn(|lane| rcp_estimate(x[lane]));
    sub(add(estimate, estimate), mul(mul(estimate, x), estimate))
}

fn release_array(e: &mut Engine, array: u32, element_size: u32, allocator_offset: u32) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + allocator_offset);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(element_size);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}

fn release_array_shifted(e: &mut Engine, array: u32, element_shift: u32, allocator_offset: u32) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + allocator_offset);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_shl(element_shift)],
        );
    }
}

fn remove_pending_item(e: &mut Engine, implementation: u32, index: i32) {
    let count = e.mem.i32(implementation + 0x4c).wrapping_sub(1);
    e.mem.set_i32(implementation + 0x4c, count);
    if count != index {
        let data = e.mem.u32(implementation + 0x48);
        let source = data.wrapping_add((count as u32) << 6);
        let destination = data.wrapping_add((index as u32) << 6);
        for word in 0..16u32 {
            let value = e.mem.u32(source + 4 * word);
            e.mem.set_u32(destination + 4 * word, value);
        }
    }
}

fn report_samples_failed(e: &mut Engine) {
    e.with_stack(0x20, |e, builder| {
        e.with_stack(0x200, |e, buffer| {
            let (builder, buffer) = (builder.addr(), buffer.addr());
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_1600,
                crate::havok::methods::hk_err_stream_construct(
                    e,
                    crate::word_as(builder),
                    crate::word_as(buffer),
                    0x200u32
                )
            );
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_01c0,
                crate::havok::operations::hkostream_query_offset(
                    e,
                    crate::word_as(builder),
                    crate::word_as(MESSAGE_SAMPLES_FAILED)
                )
            );
            let sink = e.global::<u32>(REPORT_SINK);
            e.vcall(
                sink,
                0xc,
                &args![1u32, 0x1559eu32, buffer, REPORT_FILE, 0xe22u32],
            );
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_00e0,
                crate::havok::methods::hk_ostream_destruct(e, crate::word_as(builder))
            );
        });
    });
}

fn report_text(
    e: &mut Engine,
    message: u32,
    severity: u32,
    id: u32,
    file: u32,
    line: u32,
    break_address: Option<u32>,
) {
    e.with_stack(0x20, |e, builder| {
        e.with_stack(0x200, |e, buffer| {
            let (builder, buffer) = (builder.addr(), buffer.addr());
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_1600,
                crate::havok::methods::hk_err_stream_construct(
                    e,
                    crate::word_as(builder),
                    crate::word_as(buffer),
                    0x200u32
                )
            );
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_01c0,
                crate::havok::operations::hkostream_query_offset(
                    e,
                    crate::word_as(builder),
                    crate::word_as(message)
                )
            );
            let sink = e.global::<u32>(REPORT_SINK);
            let answer = e
                .vcall(sink, 0xc, &args![severity, id, buffer, file, line])
                .u32();
            if let Some(address) = break_address {
                if answer != 0 {
                    panic!("INT3 at {address:08x} (assertion break)");
                }
            }
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_00e0,
                crate::havok::methods::hk_ostream_destruct(e, crate::word_as(builder))
            );
        });
    });
}

fn report_with_number(
    e: &mut Engine,
    message: u32,
    number_address: u32,
    id: u32,
    line: u32,
    break_address: u32,
) {
    e.with_stack(0x20, |e, builder| {
        e.with_stack(0x200, |e, buffer| {
            let (builder, buffer) = (builder.addr(), buffer.addr());
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_1600,
                crate::havok::methods::hk_err_stream_construct(
                    e,
                    crate::word_as(builder),
                    crate::word_as(buffer),
                    0x200u32
                )
            );
            let number = e.mem.u32(number_address);
            let text = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_01c0,
                crate::havok::operations::hkostream_query_offset(
                    e,
                    crate::word_as(builder),
                    crate::word_as(message)
                )
            )
            .addr();
            let text = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_02d0,
                crate::havok::display_streams::insert_unsigned_word(
                    e,
                    crate::word_as(text),
                    crate::word_as(number)
                )
            ))
            .u32();
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_01c0,
                crate::havok::operations::hkostream_query_offset(
                    e,
                    crate::word_as(text),
                    crate::word_as(REPORT_CLOSE)
                )
            );
            let sink = e.global::<u32>(REPORT_SINK);
            let answer = e
                .vcall(sink, 0xc, &args![3u32, id, buffer, REPORT_FILE, line])
                .u32();
            if answer != 0 {
                panic!("INT3 at {break_address:08x} (assertion break)");
            }
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_00e0,
                crate::havok::methods::hk_ostream_destruct(e, crate::word_as(builder))
            );
        });
    });
}

pub(in crate::havok) fn reset_array_header(e: &mut Engine, array: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}

fn splat(value: f32) -> Vec4 {
    [value; 4]
}

#[allow(clippy::too_many_arguments)]
fn split_counts(
    e: &mut Engine,
    hull: Ptr<HkgpConvexHull>,
    check: Ptr,
    out_merged: Ptr,
    out_part: Ptr,
    first: u32,
    second: u32,
    best: &mut f32,
) -> bool {
    if second == 0 {
        return false;
    }
    if engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d7_4e10,
        crate::havok::methods::hkgp_convex_hull_get_dimensions(
            e,
            crate::word_as(Ptr::<()>::new(first))
        )
    ) != 3
    {
        return false;
    }
    if engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d7_4e10,
        crate::havok::methods::hkgp_convex_hull_get_dimensions(
            e,
            crate::word_as(Ptr::<()>::new(second))
        )
    ) != 3
    {
        return false;
    }
    if engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d7_62f0,
        crate::havok::operations::hkgp_convex_hull_build_mass_properties(
            e,
            crate::word_as(Ptr::<()>::new(second))
        )
    ) {
        return false;
    }
    let volume = typed_call!(crate::havok::FAMILY, 0x00d7_52e0, crate::havok::convex_hulls::get_volume(e, Ptr::new(second)); inline);
    if !(fld(*best) < fld(volume)) {
        return false;
    }
    if engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d7_62f0,
        crate::havok::operations::hkgp_convex_hull_build_mass_properties(
            e,
            crate::word_as(Ptr::<()>::new(first))
        )
    ) {
        return false;
    }
    let merged = {
        let parameters = args![0, hull.cast::<()>(), Ptr::<()>::new(second)];
        e.inline_helper()
            .call(0x00d7_9060, &parameters)
            .ptr::<HkgpConvexHull>()
    };
    if merged.is_null() {
        return false;
    }
    if engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d7_4e10,
        crate::havok::methods::hkgp_convex_hull_get_dimensions(e, crate::word_as(merged))
    ) != 3
        || engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_62f0,
            crate::havok::operations::hkgp_convex_hull_build_mass_properties(
                e,
                crate::word_as(merged)
            )
        )
    {
        delete_object(e, merged.addr());
        return false;
    }
    let verdict = e.with_stack(0x10, |e, flag| {
        e.with_stack(0x8, |e, pair| {
            e.mem.set_u32(pair.addr(), merged.addr());
            e.mem.set_u32(pair.addr() + 4, first);
            let answer = e.vcall(check.addr(), 4, &args![flag, pair, 2u32]).u32();
            e.mem.u8(answer) != 0
        })
    });
    if !verdict {
        delete_object(e, merged.addr());
        return false;
    }
    let previous = e.mem.u32(out_merged.addr());
    delete_object(e, previous);
    let previous = e.mem.u32(out_part.addr());
    delete_object(e, previous);
    *best = typed_call!(crate::havok::FAMILY, 0x00d7_52e0, crate::havok::convex_hulls::get_volume(e, Ptr::new(second)); inline);
    e.mem.set_u32(out_merged.addr(), merged.addr());
    e.mem.set_u32(out_part.addr(), first);
    true
}

fn split_polygon(
    e: &mut Engine,
    implementation: u32,
    plane: u32,
    first_out: u32,
    second_out: u32,
    tolerance: f32,
) -> u32 {
    let plane_vector = load_vec(e, plane);
    let (mut negative, mut positive) = (0i32, 0i32);
    let head = e.mem.u32(implementation + 0x24);
    if head == 0 {
        return 0;
    }
    let mut vertex = head;
    while vertex != 0 {
        let product = mul(load_vec(e, vertex + 0x10), plane_vector);
        let distance = (product[2] + plane_vector[3]) + (product[1] + product[0]);
        e.mem.set_f32(vertex + 0x2c, x87_quiet(distance));
        let magnitude = to_float(fld(distance).abs());
        if fld(magnitude) <= fld(tolerance) {
            e.mem.set_u32(vertex + 0x2c, 0);
        } else if fld(distance) < 0.0 {
            negative += 1;
        } else {
            positive += 1;
        }
        vertex = e.mem.u32(vertex);
    }
    if negative == 0 {
        return u32::from(positive != 0);
    }
    if positive == 0 {
        return 2;
    }
    e.with_stack(0x10, |e, first| {
        e.with_stack(0x10, |e, second| {
            let (first, second) = (first.addr(), second.addr());
            for array in [first, second] {
                e.mem.set_u32(array, 0);
                e.mem.set_u32(array + 4, 0);
                e.mem.set_u32(array + 8, 0x8000_0000);
            }
            let ones = load_vec(e, SEGMENT_ONES);
            let last = list_last(e, head);
            let mut previous = last;
            let mut vertex = head;
            while vertex != 0 {
                let current = load_vec(e, vertex + 0x10);
                let current_distance = e.mem.f32(vertex + 0x2c);
                let previous_distance = e.mem.f32(previous + 0x2c);
                if (x87_step(fld(current_distance)) * fld(previous_distance)).value() < 0.0 {
                    let t = (x87_step(fld(previous_distance))
                        / (x87_step(fld(previous_distance)) - fld(current_distance)))
                    .single();
                    let before = load_vec(e, previous + 0x10);
                    let point = add(mul(sub(ones, splat(t)), before), mul(current, splat(t)));
                    array_push_vector(e, first, point, 0x10);
                    array_push_vector(e, second, point, 0x10);
                }
                if fld(current_distance) <= 0.0 {
                    array_push_vector(e, first, current, 0x10);
                }
                if fld(current_distance) >= 0.0 {
                    array_push_vector(e, second, current, 0x10);
                }
                previous = vertex;
                vertex = e.mem.u32(vertex);
            }
            if second_out != 0 {
                new_split_hull(e, implementation, second_out, true);
                if !build_split_hull(e, implementation, second_out, first, 1) {
                    drop_split_hull(e, second_out);
                }
            }
            if first_out != 0 {
                new_split_hull(e, implementation, first_out, true);
                if !build_split_hull(e, implementation, first_out, second, 1) {
                    drop_split_hull(e, first_out);
                }
            }
            release_array(e, second, 0x10, 0x10);
            e.mem.set_u32(second, 0);
            e.mem.set_u32(second + 8, 0x8000_0000);
            release_array(e, first, 0x10, 0x10);
            e.mem.set_u32(first, 0);
            e.mem.set_u32(first + 8, 0x8000_0000);
        })
    });
    3
}

fn split_solid(
    e: &mut Engine,
    this: Ptr<HkgpConvexHullImpl>,
    plane: u32,
    first_out: u32,
    second_out: u32,
    tolerance: f32,
) -> u32 {
    let implementation = this.addr();
    e.with_stack(0x20, |e, scratch| {
        let scratch = scratch.addr();
        let (counts, range) = (scratch, scratch + 8);
        e.mem.set_u32(counts, 0);
        e.mem.set_u32(counts + 4, 0);
        let status = typed_call!(crate::havok::FAMILY, 0x00d7_a200, crate::havok::convex_hulls::classify_plane(e,
            this,
            Ptr::new(plane),
            tolerance,
            Ptr::new(counts),
            Ptr::new(range)); inline);
        let (positive, non_positive) = (e.mem.i32(counts), e.mem.i32(counts + 4));
        if status != 3 {
            if non_positive > positive {
                return 2;
            }
            return u32::from(positive != 0);
        }
        let (low, high) = (e.mem.f32(range), e.mem.f32(range + 4));
        let width = to_float(fld(high) - fld(low));
        let (magnitude_high, magnitude_low) = (to_float(fld(high).abs()), to_float(fld(low).abs()));
        let smallest = if fld(magnitude_high) > fld(magnitude_low) {
            magnitude_low
        } else {
            magnitude_high
        };

        let split = !(fld(tolerance) >= fld(width)) && !(fld(smallest) <= fld(tolerance));
        e.with_stack(0x10, |e, positive_side| {
            e.with_stack(0x10, |e, negative_side| {
                let (positive_side, negative_side) = (positive_side.addr(), negative_side.addr());
                for array in [positive_side, negative_side] {
                    e.mem.set_u32(array, 0);
                    e.mem.set_u32(array + 4, 0);
                    e.mem.set_u32(array + 8, 0x8000_0000);
                }
                let release_both = |e: &mut Engine| {
                    release_array(e, negative_side, 0x10, 0x10);
                    e.mem.set_u32(negative_side, 0);
                    e.mem.set_u32(negative_side + 8, 0x8000_0000);
                    release_array(e, positive_side, 0x10, 0x10);
                    e.mem.set_u32(positive_side, 0);
                    e.mem.set_u32(positive_side + 8, 0x8000_0000);
                };
                if !split {
                    let middle = ((x87_step(fld(low)) + fld(high)) * e.global::<f64>(HALF_DOUBLE)).value();
                    release_both(e);
                    return if middle >= 0.0 { 1 } else { 2 };
                }
                let count = e.mem.i32(implementation + 0x28);
                let quarter = count.wrapping_add((count >> 31) & 3) >> 2;
                array_reserve_for(e, positive_side, quarter.wrapping_add(positive), 0x10);
                array_reserve_for(e, negative_side, quarter.wrapping_add(non_positive), 0x10);
                let ones = load_vec(e, SEGMENT_ONES);
                let mut vertex = e.mem.u32(implementation + 0x24);
                while vertex != 0 {
                    let distance = e.mem.f32(vertex + 0x2c);
                    let position = load_vec(e, vertex + 0x10);
                    if fld(distance) == 0.0 {
                        array_push_vector(e, positive_side, position, 0x10);
                        array_push_vector(e, negative_side, position, 0x10);
                    } else if fld(distance) > 0.0 {
                        array_push_vector(e, positive_side, position, 0x10);
                    } else {
                        array_push_vector(e, negative_side, position, 0x10);
                    }
                    vertex = e.mem.u32(vertex);
                }
                let mut triangle = e.mem.u32(implementation + 0x3c);
                while triangle != 0 {
                    for corner in 0..3u32 {
                        let start = e.mem.u32(triangle + 8 + 4 * corner);
                        let start_distance = e.mem.f32(start + 0x2c);
                        if !(fld(start_distance) > 0.0) {
                            continue;
                        }
                        let next = (9u32 >> ((corner * 2) & 0x1f)) & 3;
                        let end = e.mem.u32(triangle + 8 + 4 * next);
                        let end_distance = e.mem.f32(end + 0x2c);
                        if (x87_step(fld(end_distance)) * fld(start_distance)).value() < 0.0 {
                            let t = (x87_step(fld(start_distance)) / (x87_step(fld(start_distance)) - fld(end_distance))).single();
                            let from = load_vec(e, start + 0x10);
                            let to = load_vec(e, end + 0x10);
                            let point = add(mul(sub(ones, splat(t)), from), mul(to, splat(t)));
                            array_push_vector(e, positive_side, point, 0x10);
                            array_push_vector(e, negative_side, point, 0x10);
                        }
                    }
                    triangle = e.mem.u32(triangle);
                }
                if first_out != 0 {
                    new_split_hull(e, implementation, first_out, false);
                }
                if second_out != 0 {
                    new_split_hull(e, implementation, second_out, false);
                }
                let first_kept = first_out != 0
                    && build_split_hull(e, implementation, first_out, positive_side, 0);
                let second_kept = second_out != 0
                    && build_split_hull(e, implementation, second_out, negative_side, 0);
                if !first_kept && first_out != 0 {
                    drop_split_hull(e, first_out);
                }
                if !second_kept && second_out != 0 {
                    drop_split_hull(e, second_out);
                }
                release_both(e);
                3
            })
        })
    })
}

fn store_bits_at(e: &mut Engine, at: u32, words: [u32; 4]) {
    for (lane, word) in words.into_iter().enumerate() {
        e.mem.set_u32(at + 4 * crate::crt::small(lane), word);
    }
}

fn strided_vector(e: &Engine, array: u32, index: i32) -> Vec4 {
    let stride = e.mem.i32(array + 8);
    let element = (stride.wrapping_mul(index) as u32).wrapping_add(e.mem.u32(array));
    let fourth = if stride >= 0x10 {
        x87_quiet(e.mem.f32(element + 0xc))
    } else {
        0.0
    };
    [
        e.mem.f32(element),
        e.mem.f32(element + 4),
        e.mem.f32(element + 8),
        fourth,
    ]
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}

fn swap_item_coordinates(e: &mut Engine, implementation: u32, axis: u32, count: i32) {
    let (first, second) = match axis {
        0 => (0x20u32, 0x28u32),
        1 => (0x24, 0x28),
        _ => return,
    };
    for index in 0..count.max(0) as u32 {
        let item = e.mem.u32(implementation + 0x48).wrapping_add(index << 6);
        let a = e.mem.u32(item + first);
        let b = e.mem.u32(item + second);
        e.mem.set_u32(item + first, b);
        e.mem.set_u32(item + second, a);
    }
}

fn three_plane_vertex(e: &mut Engine, planes: [u32; 3], offsets: [f32; 3]) -> Option<Vec4> {
    let zero = e.mem.f32(ZERO_F32);
    let column = |e: &Engine, lane: u32| -> Vec4 {
        [
            e.mem.f32(planes[0] + 4 * lane),
            e.mem.f32(planes[1] + 4 * lane),
            e.mem.f32(planes[2] + 4 * lane),
            zero,
        ]
    };
    let columns = [column(e, 0), column(e, 1), column(e, 2)];
    let epsilon = x87_quiet_bits(e.mem.u32(PLANE_EPSILON));
    e.with_stack(0x30, |e, matrix| {
        for (index, vector) in columns.iter().enumerate() {
            store_vec(e, matrix.addr() + 0x10 * crate::crt::small(index), *vector);
        }
        if engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_4f10, crate::havok::matrix_and_memory_ops::hkmatrix3_service::hk_matrix3_invert(e,crate::word_as(matrix),crate::word_as(epsilon)); registers matrix, epsilon).u32() != 0 {
            return None;
        }
        let first = load_vec(e, matrix.addr());
        let second = load_vec(e, matrix.addr() + 0x10);
        let third = load_vec(e, matrix.addr() + 0x20);
        let sum = add(
            mul(splat(offsets[1]), second),
            mul(splat(offsets[0]), first),
        );
        Some(add(sum, mul(splat(offsets[2]), third)))
    })
}

fn triangle_plane_normalised(e: &mut Engine, p0: Vec4, p1: Vec4, p2: Vec4) -> Vec4 {
    let (edge_one, edge_two) = (sub(p1, p0), sub(p2, p0));
    let normal = cross_yzx(edge_one, edge_two);
    let length_squared = sum3(mul(normal, normal));
    let normal = if length_squared != 0.0 {
        normalise_with_root(e, normal, length_squared)
    } else {
        normal
    };
    let offset = x87_quiet(e.mem.f32(ZERO_VECTOR) - sum3(mul(normal, p0)));
    [normal[0], normal[1], normal[2], offset]
}

fn triangle_vertex(e: &Engine, triangle: u32, index: u32) -> u32 {
    e.mem.u32(triangle + 8 + 4 * index)
}

fn vertex_distance_squared(e: &Engine, a: u32, b: u32) -> f32 {
    let difference = sub(load_vec(e, a + 0x10), load_vec(e, b + 0x10));
    sum3(mul(difference, difference))
}

fn vertex_inside_planes(
    e: &mut Engine,
    vertex: Vec4,
    planes: u32,
    count: i32,
    skipped: &[i32],
) -> bool {
    let epsilon = fld(e.mem.f32(PLANE_EPSILON));
    let mut plane = planes;
    let mut index = 0;
    while index < count {
        if !skipped.contains(&index) {
            let products = mul(vertex, load_vec(e, plane));
            let distance = (products[2] + e.mem.f32(plane + 0xc)) + (products[1] + products[0]);
            if epsilon < fld(distance) {
                return false;
            }
        }
        index += 1;
        plane = plane.wrapping_add(0x10);
    }
    true
}

fn vertex_key(e: &Engine, vertex: u32) -> [i32; 3] {
    [
        e.mem.i32(vertex + 0x20),
        e.mem.i32(vertex + 0x24),
        e.mem.i32(vertex + 0x28),
    ]
}

fn vertex_search(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    mode: u32,
    query: Ptr,
    out: Ptr,
    start: f32,
    better: fn(f64, f64) -> bool,
) {
    let mut best = start;
    let implementation = e.get(this, HkgpConvexHull::implementation).addr();
    copy_vec(e, query.addr(), out.addr());
    let mut node = e.mem.u32(implementation + 0x24);
    while node != 0 {
        let position = if mode == 0 {
            load_vec(e, node + 0x10)
        } else {
            grid_position(e, implementation, node)
        };
        let difference = sub(load_vec(e, query.addr()), position);
        let distance = sum3(mul(difference, difference));
        if better(fld(best), fld(distance)) {
            best = distance;
            store_vec(e, out.addr(), position);
        }
        node = e.mem.u32(node);
    }
}

fn with_one(e: &Engine, v: Vec4) -> Vec4 {
    shufps(v, unpckhps(v, load_vec(e, ONES_VECTOR)), 0xc4)
}

fn with_padded_points(
    e: &mut Engine,
    source: u32,
    body: impl FnOnce(&mut Engine, u32, i32) -> i32,
) -> i32 {
    let data = e.mem.u32(source);
    let count = e.mem.i32(source + 4);
    e.with_stack(0x10, |e, list| {
        let list = list.addr();
        e.mem.set_u32(list, 0);
        e.mem.set_u32(list + 4, 0);
        e.mem.set_u32(list + 8, 0x8000_0000);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + 0x10);
        let capacity = (e.mem.u32(list + 8) & 0x3fff_ffff) as i32;
        if capacity < count {
            let doubled = capacity.wrapping_add(capacity);
            let target = if count < doubled { doubled } else { count };
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    crate::word_as(allocator),
                    crate::word_as(list),
                    crate::word_as(target),
                    crate::word_as(0x10u32)
                )
            );
        }
        e.mem.set_i32(list + 4, count);
        let mut cursor = data;
        let mut index = 0;
        while index < e.mem.i32(source + 4) {
            let x = e.mem.f32(cursor);
            let y = e.mem.f32(cursor + 4);
            let z = e.mem.f32(cursor + 8);
            let vector = [x, y, z, e.mem.f32(ZERO_F32)];
            let destination = e.mem.u32(list).wrapping_add(0x10 * index as u32);
            store_vec(e, destination, vector);
            cursor = cursor.wrapping_add(e.mem.u32(source + 8));
            index += 1;
        }
        let size = e.mem.i32(list + 4);
        let points = if size != 0 { e.mem.u32(list) } else { 0 };
        let result = body(e, points, size);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(list + 8);
        e.mem.set_u32(list + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(list);
            e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) << 4]);
        }
        result
    })
}

// Typed from 00d74c70
pub fn direction_scale_matrix(e: &mut Engine, vector: Ptr, scale: f32, out: Ptr) {
    let source = vector.addr();
    let o = out.addr();
    let v = load_vec(e, source);

    let t = f32::from_bits(x87_store32(x87_sub(fld(scale), 1.0)));
    let tv = engine_core::sse::mulps(splat(t), v);
    let tvv = engine_core::sse::mulps(splat(t), engine_core::sse::mulps(v, v));
    let lane = |e: &Engine, index: u32| fld(e.mem.f32(source + 4 * index));
    let memory_lane = |e: &Engine, index: u32| x87_m32(e.mem.u32(source + 4 * index));
    let store = |e: &mut Engine, at: u32, value: f64| e.mem.set_u32(at, x87_store32(value));
    store(e, o, x87_add(fld(tvv[0]), 1.0));
    let product = x87_mul(lane(e, 0), fld(tv[1]));
    store(e, o + 0x10, product);
    let product = x87_mul(lane(e, 0), fld(tv[2]));
    store(e, o + 0x20, product);
    let product = x87_mul(fld(tv[0]), memory_lane(e, 3));
    store(e, o + 0x30, product);
    copy_through_x87(e, o + 4, o + 0x10);
    store(e, o + 0x14, x87_add(fld(tvv[1]), 1.0));
    let product = x87_mul(lane(e, 1), fld(tv[2]));
    store(e, o + 0x24, product);
    let product = x87_mul(fld(tv[1]), lane(e, 3));
    store(e, o + 0x34, product);
    copy_through_x87(e, o + 8, o + 0x20);
    copy_through_x87(e, o + 0x18, o + 0x24);
    store(e, o + 0x28, x87_add(1.0, fld(tvv[2])));
    let product = x87_mul(fld(tv[2]), memory_lane(e, 3));
    store(e, o + 0x38, product);
    e.mem.set_u32(o + 0xc, 0);
    e.mem.set_u32(o + 0x1c, 0);
    e.mem.set_u32(o + 0x2c, 0);
    e.mem.set_f32(o + 0x3c, 1.0);
}

// Typed from 00d74e80
pub fn position_from_grid_cell(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    out: Ptr,
    vertex: Ptr,
) -> Ptr {
    let implementation = e.get(this, HkgpConvexHull::implementation).addr();
    let position = grid_position(e, implementation, vertex.addr());
    store_vec(e, out.addr(), position);
    out
}

// Typed from 00d74f10
pub fn plane_count(e: &mut Engine, this: Ptr<HkgpConvexHull>) -> i32 {
    let implementation = guard_indices(e, this, 0x00d7_4f88);
    e.get(implementation, HkgpConvexHullImpl::plane_count)
}

// Typed from 00d74fb0
pub fn plane_at_index(e: &mut Engine, this: Ptr<HkgpConvexHull>, index: i32) -> u32 {
    let implementation = guard_indices(e, this, 0x00d7_5028);
    let planes = e.get(implementation, HkgpConvexHullImpl::planes).addr();
    (index as u32).wrapping_mul(0x10).wrapping_add(planes)
}

// Typed from 00d752e0
pub fn get_volume(e: &mut Engine, this: Ptr<HkgpConvexHull>) -> f32 {
    let implementation = guard_mass_properties(e, this, 0x00d7_5358);
    x87_quiet(e.mem.f32(implementation.addr() + 0x1a0))
}

// Typed from 00d75390
pub fn get_surface_area(e: &mut Engine, this: Ptr<HkgpConvexHull>) -> f32 {
    let implementation = guard_mass_properties(e, this, 0x00d7_5408);
    x87_quiet(e.mem.f32(implementation.addr() + 0x1a4))
}

// Typed from 00d75490
pub fn copy_mass_properties(e: &mut Engine, this: Ptr<HkgpConvexHull>, matrix: Ptr, vector: Ptr) {
    guard_mass_properties(e, this, 0x00d7_550e);
    let implementation = e.get(this, HkgpConvexHull::implementation).addr();
    for row in 0..4 {
        copy_vec(
            e,
            implementation + 0x120 + 0x10 * row,
            matrix.addr() + 0x10 * row,
        );
    }
    let implementation = e.get(this, HkgpConvexHull::implementation).addr();
    copy_vec(e, implementation + 0x160, vector.addr());
}

// Typed from 00d75560
pub fn mass_block_at_170(e: &mut Engine, this: Ptr<HkgpConvexHull>) -> u32 {
    guard_mass_properties(e, this, 0x00d7_55d8);
    let implementation = e.get(this, HkgpConvexHull::implementation).addr();
    implementation.wrapping_add(0x170)
}

// Typed from 00d75600
pub fn mass_block_at_150(e: &mut Engine, this: Ptr<HkgpConvexHull>) -> u32 {
    guard_mass_properties(e, this, 0x00d7_5678);
    let implementation = e.get(this, HkgpConvexHull::implementation).addr();
    implementation.wrapping_add(0x150)
}

// Typed from 00d75880
pub fn largest_plane_distance(e: &mut Engine, this: Ptr<HkgpConvexHull>, point: Ptr) -> f32 {
    let mut best = x87_quiet(e.global::<f32>(NEGATIVE_FLOAT_MAX));
    let mut index = 0;
    if typed_call!(crate::havok::FAMILY, 0x00d7_4f10, crate::havok::convex_hulls::plane_count(e, this); inline)
        > 0
    {
        loop {
            let plane = typed_call!(crate::havok::FAMILY, 0x00d7_4fb0, crate::havok::convex_hulls::plane_at_index(e, this, index); inline);
            let products = mul(load_vec(e, point.addr()), load_vec(e, plane));
            let distance = x87_quiet(sum3(products) + e.mem.f32(plane + 0xc));
            if !(fld(distance) < fld(best)) {
                best = distance;
            }
            index += 1;
            if index
                >= typed_call!(crate::havok::FAMILY, 0x00d7_4f10, crate::havok::convex_hulls::plane_count(e, this); inline)
            {
                break;
            }
        }
    }
    x87_quiet(best)
}

// Typed from 00d75920
pub fn cached_bounding_box(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    out: Ptr,
    index: u32,
    scale: f32,
    margin: f32,
) {
    let implementation = e.get(this, HkgpConvexHull::implementation).addr();
    let cached = implementation + 0x90 + (index << 5);
    let low = load_vec(e, cached);
    let high = load_vec(e, cached + 0x10);
    let empty = (0..3).any(|lane| high[lane] <= low[lane]);
    if empty
        && engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_5050,
            crate::havok::methods::hkgpconvexhull_address_of_implementation(
                e,
                crate::word_as(this)
            )
        ) > 0
    {
        let head = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_5060,
            crate::havok::methods::hkgpconvexhull_address_of_implementation_2(
                e,
                crate::word_as(this)
            )
        )
        .addr();
        if index == 0 {
            let position = e
                .call(0x00d7_4ed0, &engine_core::args![Ptr::<()>::new(head)])
                .u32();
            copy_vec(e, position, cached);
            copy_vec(e, position, cached + 0x10);
            let mut node = e
                .call(0x00d7_5120, &engine_core::args![Ptr::<()>::new(head)])
                .u32();
            while node != 0 {
                let position = e
                    .call(0x00d7_4ed0, &engine_core::args![Ptr::<()>::new(node)])
                    .u32();
                let point = load_vec(e, position);
                let lower = zip_with(load_vec(e, cached), point, minps);
                store_vec(e, cached, lower);
                let point = load_vec(e, position);
                let upper = zip_with(load_vec(e, cached + 0x10), point, maxps);
                store_vec(e, cached + 0x10, upper);
                node = e
                    .call(0x00d7_5120, &engine_core::args![Ptr::<()>::new(node)])
                    .u32();
            }
        } else {
            e.with_stack(0x10, |e, scratch| {
                let first = typed_call!(crate::havok::FAMILY, 0x00d7_4e80, crate::havok::convex_hulls::position_from_grid_cell(e, this, scratch, Ptr::new(head)); inline).addr();
                copy_vec(e, first, cached);
                let second = typed_call!(crate::havok::FAMILY, 0x00d7_4e80, crate::havok::convex_hulls::position_from_grid_cell(e, this, scratch, Ptr::new(head)); inline).addr();
                copy_vec(e, second, cached + 0x10);
                let mut node = e
                    .call(0x00d7_5120, &engine_core::args![Ptr::<()>::new(head)])
                    .u32();
                while node != 0 {
                    let position = typed_call!(crate::havok::FAMILY, 0x00d7_4e80, crate::havok::convex_hulls::position_from_grid_cell(e, this, scratch, Ptr::new(node)); inline).addr();
                    let point = load_vec(e, position);
                    let lower = zip_with(load_vec(e, cached), point, minps);
                    store_vec(e, cached, lower);
                    let point = load_vec(e, position);
                    let upper = zip_with(load_vec(e, cached + 0x10), point, maxps);
                    store_vec(e, cached + 0x10, upper);
                    node = e
                        .call(0x00d7_5120, &engine_core::args![Ptr::<()>::new(node)])
                        .u32();
                }
            });
        }
    }
    if scale == 1.0 && !(0.0 < margin) {
        for word in 0..8 {
            let value = e.mem.u32(cached + 4 * word);
            e.mem.set_u32(out.addr() + 4 * word, value);
        }
        return;
    }
    let mut low = load_vec(e, cached);
    let mut high = load_vec(e, cached + 0x10);
    let half_double: f64 = e.global(HALF_DOUBLE);
    if 0.0 < margin {
        let extent = sub(high, low);
        let squares = mul(extent, extent);
        let length = sum3(squares).sqrt();
        let step = ((x87_step(fld(margin)) * half_double) * fld(length)).single();
        let spread = [step, step, step, e.mem.f32(ZERO_F32)];
        low = sub(low, spread);
        high = add(spread, high);
    }
    if scale != 1.0 {
        let half_scale = (x87_step(half_double) * fld(scale)).single();
        let extent = sub(high, low);
        let reach = mul(splat(half_scale), extent);
        let centre = mul(splat(e.mem.f32(HALF_FLOAT)), add(high, low));
        low = sub(centre, reach);
        high = add(centre, reach);
    }
    store_vec(e, out.addr(), low);
    store_vec(e, out.addr() + 0x10, high);
}

// Typed from 00d75b80
pub fn triangle_plane(e: &mut Engine, _this: Ptr<HkgpConvexHull>, out: Ptr, triangle: Ptr) -> Ptr {
    let vertex_position = |e: &mut Engine, index: u32| -> Vec4 {
        let vertex = e
            .call(0x00d7_52c0, &engine_core::args![triangle, index])
            .u32();
        let position: Ptr = e
            .call(0x00d7_4ed0, &engine_core::args![Ptr::<()>::new(vertex)])
            .ptr();
        load_vec(e, position.addr())
    };
    let origin = vertex_position(e, 0);
    let first = vertex_position(e, 1);
    let a = sub(first, origin);
    let second = vertex_position(e, 2);
    let b = sub(second, origin);
    let a_zxy = shufps(a, a, 0xd2);
    let a_yzx = shufps(a, a, 0xc9);
    let b_yzx = shufps(b, b, 0xc9);
    let b_zxy = shufps(b, b, 0xd2);
    let normal = sub(mul(b_zxy, a_yzx), mul(b_yzx, a_zxy));
    let length_squared = sum3(mul(normal, normal));
    let scale = inverse_length(e, length_squared);
    let unit = mul(splat(scale), normal);
    store_vec(e, out.addr(), normal);
    store_vec(e, out.addr(), unit);
    let offset = e.mem.f32(ZERO_VECTOR) - sum3(mul(unit, origin));
    e.mem
        .set_u32(out.addr() + 0xc, x87_quiet_bits(offset.to_bits()));
    out
}

// Typed from 00d75cb0
pub fn nearest_vertex(e: &mut Engine, this: Ptr<HkgpConvexHull>, mode: u32, query: Ptr, out: Ptr) {
    let start = e.mem.f32(SEARCH_START_NEAREST);
    vertex_search(e, this, mode, query, out, start, |best, distance| {
        best > distance
    });
}

// Typed from 00d75e30
pub fn farthest_vertex(e: &mut Engine, this: Ptr<HkgpConvexHull>, mode: u32, query: Ptr, out: Ptr) {
    let start = e.mem.f32(ZERO_F32);
    vertex_search(e, this, mode, query, out, start, |best, distance| {
        best < distance
    });
}

// Typed from 00d75fc0
pub fn vertex_in_cell(e: &mut Engine, this: Ptr<HkgpConvexHull>, point: Ptr) -> bool {
    let limits = grid_limits(e);
    let implementation = e.get(this, HkgpConvexHull::implementation).addr();
    let cell: Vec4 = std::array::from_fn(|lane| {
        f32::from_bits(e.mem.u32(point.addr() + 4 * crate::crt::small(lane)))
    });
    let offset = load_vec(e, implementation + 0xf0);
    let scale = load_vec(e, implementation + 0x100);
    let q = mul(sub(cell, offset), scale);
    let mut integers = [0i32; 3];
    for (lane, integer) in integers.iter_mut().enumerate() {
        *integer = grid_coordinate(e, &limits, q[lane]);
    }
    let mut node = e.mem.u32(implementation + 0x24);
    while node != 0 {
        if integers[0] == e.mem.i32(node + 0x20) && integers[1] == e.mem.i32(node + 0x24) {
            return true;
        }
        node = e.mem.u32(node);
    }
    false
}

// Typed from 00d76120
pub fn fetch_positions(e: &mut Engine, this: Ptr<HkgpConvexHull>, mode: u32, array: Ptr) {
    let implementation = e.get(this, HkgpConvexHull::implementation).addr();
    let count = e.mem.i32(implementation + 0x28);
    let old_size = array_append(e, array.addr(), count, 0x10);
    let data = e.mem.u32(array.addr());
    let mut destination = (old_size as u32).wrapping_shl(4).wrapping_add(data);
    let mut node = e.mem.u32(implementation + 0x24);
    while node != 0 {
        if mode == 0 {
            copy_vec(e, node + 0x10, destination);
        } else {
            let position = grid_position(e, implementation, node);
            store_vec(e, destination, position);
        }
        destination = destination.wrapping_add(0x10);
        node = e.mem.u32(node);
    }
}

// Typed from 00d76250
pub fn fetch_planes(e: &mut Engine, this: Ptr<HkgpConvexHull>, array: Ptr) {
    let count = typed_call!(crate::havok::FAMILY, 0x00d7_4f10, crate::havok::convex_hulls::plane_count(e, this); inline);
    let old_size = array_append(e, array.addr(), count, 0x10);
    let data = e.mem.u32(array.addr());
    let mut destination = (old_size as u32).wrapping_shl(4).wrapping_add(data);
    let total = typed_call!(crate::havok::FAMILY, 0x00d7_4f10, crate::havok::convex_hulls::plane_count(e, this); inline);
    if total > 0 {
        let mut index = 0;
        loop {
            let plane = typed_call!(crate::havok::FAMILY, 0x00d7_4fb0, crate::havok::convex_hulls::plane_at_index(e, this, index); inline);
            copy_vec(e, plane, destination);
            destination = destination.wrapping_add(0x10);
            index += 1;
            if index >= total {
                break;
            }
        }
    }
}

// Typed from 00d76320
pub fn support_point(e: &mut Engine, this: Ptr<HkgpConvexHull>, input: Ptr, out: Ptr) {
    let implementation = e.get(this, HkgpConvexHull::implementation).addr();
    build_support_if_missing(e, implementation);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00de_a810, crate::havok::geometry_and_allocators::hkgeometryprocessing_link::the_support_search_finds_the_vertex_with_the_largest_dot_product(e,crate::word_as(implementation + 0x60),crate::word_as(input),crate::word_as(out)));
}

// Typed from 00d76410
pub fn generate_geometry(e: &mut Engine, this: Ptr<HkgpConvexHull>, mode: u32, geometry: Ptr) {
    let plain = mode == 0;
    let implementation = e.get(this, HkgpConvexHull::implementation).addr();
    let dimensions = e.mem.i32(implementation + 0x1a8);
    let geometry = geometry.addr();
    let write_position = |e: &mut Engine, node: u32, at: u32| {
        if plain {
            copy_vec(e, node + 0x10, at);
        } else {
            let implementation = e.get(this, HkgpConvexHull::implementation).addr();
            let position = grid_position(e, implementation, node);
            store_vec(e, at, position);
        }
    };
    if dimensions == 2 {
        let base = e.mem.u32(geometry + 4);
        e.with_stack(0x10, |e, list| {
            let list = list.addr();
            e.mem.set_u32(list, 0);
            e.mem.set_u32(list + 4, 0);
            e.mem.set_u32(list + 8, 0x8000_0000);
            let count = e.mem.i32(implementation + 0x28);
            let old_vertices = array_append(e, geometry, count, 0x10);
            let mut vertex_out = (old_vertices as u32)
                .wrapping_shl(4)
                .wrapping_add(e.mem.u32(geometry));
            let count = e.mem.i32(implementation + 0x28);
            let fan = count.wrapping_add(count).wrapping_sub(4);
            let old_triangles = array_append(e, geometry + 0xc, fan, 0x10);
            let mut triangle_out = (old_triangles as u32)
                .wrapping_shl(4)
                .wrapping_add(e.mem.u32(geometry + 0xc));
            let count = e.mem.i32(implementation + 0x28);
            let router = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_5750,
                crate::havok::agents::memory_router(e)
            );
            let allocator = e.mem.u32(router + 0x10);
            let capacity = (e.mem.u32(list + 8) & 0x3fff_ffff) as i32;
            if capacity < count {
                let doubled = capacity.wrapping_add(capacity);
                let target = if count < doubled { doubled } else { count };
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c9_08c0,
                    crate::havok::world::reserve(
                        e,
                        crate::word_as(allocator),
                        crate::word_as(list),
                        crate::word_as(target),
                        crate::word_as(4u32)
                    )
                );
            }
            let mut node = e.mem.u32(implementation + 0x24);
            while node != 0 {
                let size = e.mem.u32(list + 4);
                let indices = e.mem.u32(list);
                e.mem.set_u32(indices + 4 * size, base.wrapping_add(size));
                e.mem.set_u32(list + 4, size.wrapping_add(1));
                write_position(e, node, vertex_out);
                vertex_out = vertex_out.wrapping_add(0x10);
                node = e.mem.u32(node);
            }
            let last = e.mem.i32(list + 4).wrapping_sub(1);
            let mut index = 1;
            while index < last {
                let indices = e.mem.u32(list);
                let first = e.mem.u32(indices);
                let second = e.mem.u32(indices + 4 * index as u32);
                let third = e.mem.u32(indices + 4 * index as u32 + 4);
                e.mem.set_u32(triangle_out, first);
                e.mem.set_u32(triangle_out + 4, second);
                e.mem.set_u32(triangle_out + 8, third);
                triangle_out = triangle_out.wrapping_add(0x10);
                let indices = e.mem.u32(list);
                let first = e.mem.u32(indices);
                let second = e.mem.u32(indices + 4 * index as u32 + 4);
                let third = e.mem.u32(indices + 4 * index as u32);
                e.mem.set_u32(triangle_out, first);
                e.mem.set_u32(triangle_out + 4, second);
                e.mem.set_u32(triangle_out + 8, third);
                triangle_out = triangle_out.wrapping_add(0x10);
                index += 1;
            }
            let router = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_5750,
                crate::havok::agents::memory_router(e)
            );
            let allocator = e.mem.u32(router + 0x10);
            let capacity = e.mem.u32(list + 8);
            e.mem.set_u32(list + 4, 0);
            if (capacity as i32) >= 0 {
                let data = e.mem.u32(list);
                let bytes = (capacity & 0x3fff_ffff).wrapping_add(capacity & 0x3fff_ffff);
                e.vcall(allocator, 0x10, &args![data, bytes.wrapping_add(bytes)]);
            }
        });
    } else if dimensions == 3 {
        let base = e.mem.u32(geometry + 4);
        e.with_stack(0x10, |e, map| {
            let map = map.addr();
            e.mem.set_u32(map, 0);
            e.mem.set_u32(map + 4, 0);
            e.mem.set_u32(map + 8, 0xffff_ffff);
            let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1fe0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_reserve(e,crate::word_as(map),crate::word_as(allocator),crate::word_as(0u32)));
            let count = e.mem.i32(implementation + 0x28);
            let old_vertices = array_append(e, geometry, count, 0x10);
            let mut vertex_out = (old_vertices as u32)
                .wrapping_shl(4)
                .wrapping_add(e.mem.u32(geometry));
            let triangle_count = e.mem.i32(implementation + 0x40);
            let old_triangles = array_append(e, geometry + 0xc, triangle_count, 0x10);
            let mut triangle_out = (old_triangles as u32)
                .wrapping_shl(4)
                .wrapping_add(e.mem.u32(geometry + 0xc));
            let count = e.mem.u32(implementation + 0x28);
            let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1fe0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_reserve(e,crate::word_as(map),crate::word_as(allocator),crate::word_as(count)));
            let mut node = e.mem.u32(implementation + 0x24);
            while node != 0 {
                let value = (e.mem.u32(map + 4) & 0x7fff_ffff).wrapping_add(base);
                let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
                let allocator = e.mem.u32(router + 0x10);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1870, crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(e,crate::word_as(map),crate::word_as(allocator),crate::word_as(node),crate::word_as(value)));
                write_position(e, node, vertex_out);
                vertex_out = vertex_out.wrapping_add(0x10);
                node = e.mem.u32(node);
            }
            let mut triangle = e.mem.u32(implementation + 0x3c);
            while triangle != 0 {
                for corner in 0..3u32 {
                    let vertex = e.mem.u32(triangle + 8 + 4 * corner);
                    let mapped = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(map),crate::word_as(vertex),crate::word_as(0xffff_ffffu32)); registers map, vertex, 0xffff_ffffu32)
                        .u32();
                    e.mem.set_u32(triangle_out + 4 * corner, mapped);
                }
                e.mem.set_u32(triangle_out + 0xc, 0xffff_ffff);
                triangle = e.mem.u32(triangle);
                triangle_out = triangle_out.wrapping_add(0x10);
            }
            let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1a90, crate::havok::operations::hk_map_base_u32_clear_and_deallocate(e, crate::word_as(map), crate::word_as(allocator)));
            engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words map);
        });
    }
}

// Typed from 00d76840
pub fn lower_support_distance(e: &mut Engine, this: Ptr<HkgpConvexHull>, plane: Ptr) -> f32 {
    let original = load_vec(e, plane.addr());
    let mask = load_bits(e, SIGN_MASK);
    let negated: Vec4 =
        std::array::from_fn(|lane| f32::from_bits(original[lane].to_bits() ^ mask[lane]));
    e.with_stack(0x10, |e, input| {
        e.with_stack(0x10, |e, point| {
            store_vec(e, input.addr(), negated);
            typed_call!(crate::havok::FAMILY, 0x00d7_6320, crate::havok::convex_hulls::support_point(e, this, input, point); inline);
            let plane_now = load_vec(e, plane.addr());
            let products = mul(plane_now, load_vec(e, point.addr()));
            x87_quiet(sum3(products) + plane_now[3])
        })
    })
}

// Typed from 00d768b0
pub fn upper_support_distance(e: &mut Engine, this: Ptr<HkgpConvexHull>, plane: Ptr) -> f32 {
    e.with_stack(0x10, |e, point| {
        typed_call!(crate::havok::FAMILY, 0x00d7_6320, crate::havok::convex_hulls::support_point(e, this, plane, point); inline);
        let plane_now = load_vec(e, plane.addr());
        let products = mul(plane_now, load_vec(e, point.addr()));
        x87_quiet(sum3(products) + plane_now[3])
    })
}

// Typed from 00d76a20
pub fn sort_extent_axes(e: &mut Engine, this: Ptr<HkgpConvexHull>, out: Ptr) {
    guard_mass_properties(e, this, 0x00d7_6aa4);
    e.with_stack(0x40, |e, matrix| {
        e.with_stack(0x10, |e, vector| {
            typed_call!(crate::havok::FAMILY, 0x00d7_5490, crate::havok::convex_hulls::copy_mass_properties(e, this, matrix, vector); inline);
            let mut order = [0usize, 1, 2];
            let mut extents = [0f32; 3];
            for (row, extent) in extents.iter_mut().enumerate() {
                let direction = Ptr::<()>::new(matrix.addr() + 0x10 * crate::crt::small(row));
                *extent = {let parameters=args![this, direction]; e.inline_helper().call(0x00d7_69c0,&parameters).f32()};
            }
            let mut index = 0;
            while index < 2 {
                if fld(extents[index + 1]) > fld(extents[index]) {
                    extents.swap(index, index + 1);
                    order.swap(index, index + 1);
                    index = 0;
                } else {
                    index += 1;
                }
            }
            let row3 = load_vec(e, matrix.addr() + 0x30);
            for (plane, source) in order.iter().enumerate() {
                let at = out.addr() + 0x10 * crate::crt::small(plane);
                copy_vec(e, matrix.addr() + 0x10 * crate::crt::small(*source), at);
                let saved = load_vec(e, at);
                let length_squared = sum3(mul(saved, saved));
                if length_squared != 0.0 {
                    let length = to_float(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6040, crate::crt::math::ci_sqrt(e, fld(length_squared))));
                    let inverse = to_float(1.0 / fld(length));
                    store_vec(e, at, mul(splat(inverse), saved));
                }
                let products = mul(load_vec(e, at), row3);
                let offset = e.mem.f32(ZERO_VECTOR) - sum3(products);
                e.mem.set_u32(at + 0xc, x87_quiet_bits(offset.to_bits()));
            }
        });
    });
}

// Typed from 00d76d90
pub fn get_best_projection_plane(e: &mut Engine, this: Ptr<HkgpConvexHull>, out: Ptr) -> Ptr {
    let at = out.addr();
    store_vec(e, at, [0.0; 4]);
    let implementation = e.get(this, HkgpConvexHull::implementation).addr();
    let dimensions = e.mem.i32(implementation + 0x1a8);
    if dimensions == 1 {
        let component = |e: &Engine, index: u32| {
            to_float(fld(e.mem.f32(implementation + 0xd0 + 4 * index)).abs())
        };
        let a = [component(e, 0), component(e, 1), component(e, 2)];
        let (larger, smaller, minimum) = if fld(a[0]) > fld(a[1]) {
            (0u32, 1u32, a[1])
        } else {
            (1, 0, a[0])
        };
        let second = if fld(minimum) > fld(a[2]) { smaller } else { 2 };
        store_vec(e, at, [0.0; 4]);
        copy_through_x87(e, at + 4 * larger, implementation + 0xd0 + 4 * second);
        let negated = -fld(e.mem.f32(implementation + 0xd0 + 4 * larger));
        e.mem.set_f32(at + 4 * second, to_float(negated));
        let vector = load_vec(e, at);
        let length_squared = sum3(mul(vector, vector));
        if length_squared != 0.0 {
            let length = to_float(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_6040,
                crate::crt::math::ci_sqrt(e, fld(length_squared))
            ));
            let inverse = to_float(1.0 / fld(length));
            store_vec(e, at, mul(splat(inverse), vector));
        }
        e.mem.set_u32(at + 0xc, 0);
    } else if dimensions == 2 {
        copy_vec(e, implementation + 0xe0, at);
        e.mem.set_u32(at + 0xc, 0);
    } else if dimensions == 3 {
        e.with_stack(0x10, |e, extents| {
            e.with_stack(0x40, |e, transform| {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d7_6d80,
                    crate::havok::operations::hkgp_convex_hull_impl_get_oriented_bounding_box(
                        e,
                        crate::word_as(this),
                        crate::word_as(extents),
                        crate::word_as(transform)
                    )
                );
                let (a, b, c) = (
                    fld(e.mem.f32(extents.addr())),
                    fld(e.mem.f32(extents.addr() + 4)),
                    fld(e.mem.f32(extents.addr() + 8)),
                );
                let smallest = if b > a {
                    if c > a {
                        0
                    } else {
                        2
                    }
                } else if c > b {
                    1
                } else {
                    2
                };
                e.with_stack(0x10, |e, axis| {
                    store_vec(e, axis.addr(), [0.0; 4]);
                    e.mem.set_f32(axis.addr() + 4 * smallest, 1.0);
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00c7_f700,
                        crate::havok::maths::set_rotated_dir(
                            e,
                            crate::word_as(out),
                            crate::word_as(transform),
                            crate::word_as(axis)
                        )
                    );
                });
                e.mem.set_u32(at + 0xc, 0);
            });
        });
    } else {
        e.mem.set_u32(at + 0xc, 0);
    }
    out
}

// Typed from 00d76fa0
pub fn create_random_samples(
    e: &mut Engine,
    hull: Ptr<HkgpConvexHull>,
    generator: Ptr,
    count: i32,
    array: Ptr,
) {
    e.with_stack(0x10, |e, extents| {
        e.with_stack(0x40, |e, transform| {
            for word in 0..4 {
                let value = e.mem.u32(DEFAULT_EXTENTS + 4 * word);
                e.mem.set_u32(extents.addr() + 4 * word, value);
            }
            for word in 0..16 {
                let value = e.mem.u32(DEFAULT_TRANSFORM + 4 * word);
                e.mem.set_u32(transform.addr() + 4 * word, value);
            }
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d7_6d80,
                crate::havok::operations::hkgp_convex_hull_impl_get_oriented_bounding_box(
                    e,
                    crate::word_as(hull),
                    crate::word_as(extents),
                    crate::word_as(transform)
                )
            );
            if count <= 0 {
                return;
            }
            e.with_stack(0x10, |e, random| {
                e.with_stack(0x10, |e, sample| {
                    let array = array.addr();
                    let mut produced = 0;
                    loop {
                        let mut tries = 0;
                        loop {
                            {
                                let parameters = args![generator, random];
                                e.inline_helper().call(0x00d7_a4b0, &parameters);
                            };
                            let scaled =
                                mul(load_vec(e, extents.addr()), load_vec(e, random.addr()));
                            store_vec(e, sample.addr(), scaled);
                            engine_core::typed_call!(
                                crate::havok::FAMILY,
                                0x00c7_f640,
                                crate::havok::maths::set_transformed_pos(
                                    e,
                                    crate::word_as(sample),
                                    crate::word_as(transform),
                                    crate::word_as(sample)
                                )
                            );
                            let implementation = e.get(hull, HkgpConvexHull::implementation);
                            let indexed = u32::from(
                                e.mem
                                    .u8(implementation.addr()
                                        + HkgpConvexHullImpl::indices_valid.off),
                            );
                            let answer = e
                                .call(
                                    0x00d7_6100,
                                    &engine_core::args![hull, sample, indexed, 0.0f32],
                                )
                                .bool();
                            if answer {
                                break;
                            }
                            tries += 1;
                            if tries >= 0x400 {
                                report_samples_failed(e);
                                return;
                            }
                        }
                        let router = engine_core::typed_call!(
                            crate::havok::FAMILY,
                            0x00c8_5750,
                            crate::havok::agents::memory_router(e)
                        );
                        let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
                        if e.mem.u32(array + 4) == capacity {
                            let allocator = e.mem.u32(router + 0x10);
                            engine_core::typed_call!(
                                crate::havok::FAMILY,
                                0x00c9_0940,
                                crate::havok::world::reserve_more(
                                    e,
                                    crate::word_as(allocator),
                                    crate::word_as(array),
                                    crate::word_as(0x10u32)
                                )
                            );
                        }
                        let size = e.mem.u32(array + 4);
                        let data = e.mem.u32(array);
                        copy_vec(e, sample.addr(), size.wrapping_shl(4).wrapping_add(data));
                        produced += 1;
                        let size = e.mem.u32(array + 4);
                        e.mem.set_u32(array + 4, size.wrapping_add(1));
                        if produced >= count {
                            break;
                        }
                    }
                });
            });
        });
    });
}

// Typed from 00d77200
pub fn build_from_strided_points(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    source: Ptr,
    vector: Ptr,
) -> i32 {
    if e.mem.u32(source.addr() + 8) == 0x10 {
        let data = e.mem.u32(source.addr());
        let count = e.mem.i32(source.addr() + 4);
        return {
            let parameters = args![this, Ptr::<()>::new(data), count, vector];
            e.inline_helper().call(0x00d7_71c0, &parameters).i32()
        };
    }
    with_padded_points(e, source.addr(), |e, points, count| {
        let parameters = args![this, Ptr::<()>::new(points), count, vector];
        e.inline_helper().call(0x00d7_71c0, &parameters).i32()
    })
}

// Typed from 00d77380
pub fn strided_plane_points(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    source: Ptr,
    second: Ptr,
    first: Ptr,
) -> i32 {
    if e.mem.u32(source.addr() + 8) == 0x10 {
        let data = e.mem.u32(source.addr());
        let count = e.mem.i32(source.addr() + 4);
        return {
            let parameters = args![this, Ptr::<()>::new(data), count, second, first];
            e.inline_helper().call(0x00d7_7320, &parameters).i32()
        };
    }
    with_padded_points(e, source.addr(), |e, points, count| {
        let parameters = args![this, Ptr::<()>::new(points), count, second, first];
        e.inline_helper().call(0x00d7_7320, &parameters).i32()
    })
}

// Typed from 00d774a0
pub fn build_from_planes(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    planes: Ptr,
    count: i32,
    config: Ptr,
) -> i32 {
    e.with_stack(0x10, |e, list| {
        let list = list.addr();
        e.mem.set_u32(list, 0);
        e.mem.set_u32(list + 4, 0);
        e.mem.set_u32(list + 8, 0x8000_0000);
        profile_record(e, PROFILE_VERTEX_ENUMERATION);
        let wanted = count.wrapping_mul(3);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + 0x10);
        let capacity = (e.mem.u32(list + 8) & 0x3fff_ffff) as i32;
        if capacity < wanted {
            let doubled = capacity.wrapping_add(capacity);
            let target = if wanted < doubled { doubled } else { wanted };
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    crate::word_as(allocator),
                    crate::word_as(list),
                    crate::word_as(target),
                    crate::word_as(0x10u32)
                )
            );
        }
        let mut i = 0;
        while i < count {
            let plane_i = planes.addr().wrapping_add(0x10 * i as u32);
            let first = negated_offset(e, plane_i);
            let mut j = i + 1;
            while j < count {
                let plane_j = planes.addr().wrapping_add(0x10 * j as u32);
                let second = negated_offset(e, plane_j);
                let mut k = j + 1;
                while k < count {
                    let plane_k = planes.addr().wrapping_add(0x10 * k as u32);
                    let third = negated_offset(e, plane_k);
                    if let Some(vertex) =
                        three_plane_vertex(e, [plane_i, plane_j, plane_k], [first, second, third])
                    {
                        if vertex_inside_planes(e, vertex, planes.addr(), count, &[i, j, k]) {
                            array_push_vector(e, list, vertex, 0x10);
                        }
                    }
                    k += 1;
                }
                j += 1;
            }
            i += 1;
        }
        profile_record(e, PROFILE_END);
        let size = e.mem.i32(list + 4);
        if size > 3 {
            let data = e.mem.u32(list);
            let result = {
                let parameters = args![this, Ptr::<()>::new(data), size, config];
                e.inline_helper().call(0x00d7_71c0, &parameters).i32()
            };
            release_array(e, list, 0x10, 0x10);
            result
        } else {
            release_array(e, list, 0x10, 0x10);
            -1
        }
    })
}

// Typed from 00d77840
pub fn build_from_plane_slice(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    planes: Ptr,
    count: i32,
    third: Ptr,
    config: Ptr,
) -> i32 {
    e.with_stack(0x10, |e, list| {
        let list = list.addr();
        e.mem.set_u32(list, 0);
        e.mem.set_u32(list + 4, 0);
        e.mem.set_u32(list + 8, 0x8000_0000);
        profile_record(e, PROFILE_VERTEX_ENUMERATION);
        let wanted = count.wrapping_mul(3);
        let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = (e.mem.u32(list + 8) & 0x3fff_ffff) as i32;
        if capacity < wanted {
            let doubled = capacity.wrapping_add(capacity);
            let target = if wanted < doubled { doubled } else { wanted };
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_08c0, crate::havok::world::reserve(e, crate::word_as(allocator), crate::word_as(list), crate::word_as(target), crate::word_as(0x10u32)));
        }
        let mut i = 0;
        while i < count {
            let plane_i = planes.addr().wrapping_add(0x10 * i as u32);
            let first = negated_offset(e, plane_i);
            let mut j = i + 1;
            while j < count {
                let plane_j = planes.addr().wrapping_add(0x10 * j as u32);
                let second = negated_offset(e, plane_j);
                let last = negated_offset(e, third.addr());
                if let Some(vertex) =
                    three_plane_vertex(e, [plane_i, plane_j, third.addr()], [first, second, last])
                {
                    if vertex_inside_planes(e, vertex, planes.addr(), count, &[i, j]) {
                        array_push_vector(e, list, vertex, 0x10);
                    }
                }
                j += 1;
            }
            i += 1;
        }
        profile_record(e, PROFILE_END);
        let size = e.mem.i32(list + 4);
        if size >= 3 {
            let data = e.mem.u32(list);
            let result = e.with_stack(0x10, |e, source| {
                e.mem.set_u32(source.addr(), data);
                e.mem.set_i32(source.addr() + 4, size);
                e.mem.set_u32(source.addr() + 8, 0x10);
                typed_call!(crate::havok::FAMILY, 0x00d7_7380, crate::havok::convex_hulls::strided_plane_points(e, this, source, third, config); inline)
            });
            release_array(e, list, 0x10, 0x10);
            result
        } else {
            release_array(e, list, 0x10, 0x10);
            -1
        }
    })
}

// Typed from 00d77be0
pub fn expand_by_planar_margin(e: &mut Engine, this: Ptr<HkgpConvexHull>, margin: f32) -> bool {
    let implementation = e.get(this, HkgpConvexHull::implementation).addr();
    let half = (x87_step(fld(margin)) * e.global::<f64>(HALF_DOUBLE)).single();
    let mass_valid = e.mem.u8(implementation + 0x1b4);
    let indices_valid = e.mem.u8(implementation + 0x1b5);
    let dimensions = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d7_4e10,
        crate::havok::methods::hkgp_convex_hull_get_dimensions(e, crate::word_as(this))
    );

    let finished = e.with_stack(0x100, |e, frame| {
        let frame = frame.addr();
        let (array, source, config) = (frame + 0x18, frame + 0x30, frame + 0x90);
        for word in 0..4 {
            let value = e.mem.u32(implementation + 4 * word);
            e.mem.set_u32(config + 4 * word, value);
        }
        let fresh_array = |e: &mut Engine| {
            e.mem.set_u32(array, 0);
            e.mem.set_u32(array + 4, 0);
            e.mem.set_u32(array + 8, 0x8000_0000);
        };
        match dimensions as u32 {
            0 => {
                fresh_array(e);
                let node = e.mem.u32(implementation + 0x24);
                let point = load_vec(e, node + 0x10);
                array_reserve_for(e, array, 6, 0x10);
                let data = e.mem.u32(array);
                let size = e.mem.i32(array + 4);
                let mut at = (size as u32).wrapping_shl(4).wrapping_add(data);
                for _ in 0..(6i32.wrapping_sub(size)).max(0) {
                    store_vec(e, at, point);
                    at = at.wrapping_add(0x10);
                }
                e.mem.set_i32(array + 4, 6);
                let half = fld(half);
                let adjust = |e: &mut Engine, offset: u32, plus: bool| {
                    let at = e.mem.u32(array) + offset;
                    let value = fld(e.mem.f32(at));
                    let value = if plus { (x87_step(value) + half).value() } else { (x87_step(value) - half).value() };
                    e.mem.set_f32(at, to_float(value));
                };
                adjust(e, 0, true);
                adjust(e, 0x10, false);
                adjust(e, 0x24, true);
                adjust(e, 0x34, false);
                adjust(e, 0x48, true);
                adjust(e, 0x58, false);
                build_from_array(e, this, array, source, config);
                release_array(e, array, 0x10, 0x10);
                None
            }
            1 => {
                fresh_array(e);
                array_reserve_for(e, array, 10, 0x10);
                typed_call!(crate::havok::FAMILY, 0x00d7_6120, crate::havok::convex_hulls::fetch_positions(e, this, 0, Ptr::new(array)); inline);
                let data = e.mem.u32(array);
                let first = load_vec(e, data);
                let second = load_vec(e, data + 0x10);
                let direction = sub(second, first);
                let absolute = [0usize, 1, 2].map(|lane| to_float(fld(direction[lane]).abs()));
                let mut least = absolute[0];
                let (mut high_index, mut low_index, mut third_index) = (1usize, 0usize, 2usize);
                if fld(absolute[0]) > fld(absolute[1]) {
                    least = absolute[1];
                    high_index = 0;
                    low_index = third_index - 1;
                }
                if fld(absolute[2]) < fld(least) {
                    third_index = low_index;
                }
                let mut across = [0.0f32; 4];
                across[high_index] = x87_quiet(direction[third_index]);
                across[third_index] = -x87_quiet(direction[high_index]);
                let up = cross_yzx(direction, across);
                let across_length = sum3(mul(across, across));
                let inverse = inverse_length(e, across_length);
                let across = mul(mul(splat(inverse), across), splat(half));
                let up_length = sum3(mul(up, up));
                let inverse = inverse_length(e, up_length);
                let up = mul(mul(splat(inverse), up), splat(half));
                for point in [first, second] {
                    for vector in [across, up] {
                        array_push_vector(e, array, add(vector, point), 0x10);
                        array_push_vector(e, array, sub(point, vector), 0x10);
                    }
                }
                build_from_array(e, this, array, source, config);
                release_array(e, array, 0x10, 0x10);
                None
            }
            2 => {
                fresh_array(e);
                let centre = engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_52d0, crate::havok::operations::hkgpconvexhull_query_implementation(e, crate::word_as(this))).addr();
                let centre = load_vec(e, centre);
                let normal_at = frame + 0x60;
                {let parameters=args![this, Ptr::<()>::new(normal_at)]; e.inline_helper().call(0x00d7_4e50,&parameters).ptr::<()>()};
                let count = engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_5050, crate::havok::methods::hkgpconvexhull_address_of_implementation(e, crate::word_as(this)));
                array_reserve_for(e, array, count.wrapping_mul(3), 0x10);
                typed_call!(crate::havok::FAMILY, 0x00d7_6120, crate::havok::convex_hulls::fetch_positions(e, this, 0, Ptr::new(array)); inline);
                let normal = load_vec(e, normal_at);
                let mut vertex = engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_5060, crate::havok::methods::hkgpconvexhull_address_of_implementation_2(e, crate::word_as(this))).addr();
                let negative = -x87_quiet(margin);
                while vertex != 0 {
                    let position = e
                        .call(0x00d7_4ed0, &engine_core::args![Ptr::<()>::new(vertex)])
                        .u32();
                    let at = load_vec(e, position);
                    array_push_vector(e, array, add(mul(splat(margin), normal), at), 0x10);
                    let at = load_vec(e, position);
                    array_push_vector(e, array, add(mul(splat(negative), normal), at), 0x10);
                    vertex = e
                        .call(0x00d7_5120, &engine_core::args![Ptr::<()>::new(vertex)])
                        .u32();
                }
                let status = build_from_array(e, this, array, source, config);
                if status != 3 {
                    e.mem.set_u32(array + 4, 0);
                    array_push_vector(e, array, centre, 0x10);
                    build_from_array(e, this, array, source, config);
                    let result = typed_call!(crate::havok::FAMILY, 0x00d7_7be0, crate::havok::convex_hulls::expand_by_planar_margin(e, this, margin); inline);
                    release_array(e, array, 0x10, 0x10);
                    return Some(result);
                }
                release_array(e, array, 0x10, 0x10);
                None
            }
            3 => {
                fresh_array(e);
                let triangles = engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_5130, crate::havok::methods::hkgpconvexhull_get_implementation(e, crate::word_as(this))) as i32;
                array_reserve_for(e, array, triangles.wrapping_mul(3).wrapping_mul(2), 0x10);
                typed_call!(crate::havok::FAMILY, 0x00d7_6120, crate::havok::convex_hulls::fetch_positions(e, this, 0, Ptr::new(array)); inline);
                let mut triangle = engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_5140, crate::havok::methods::hkgpconvexhull_get_implementation_2(e, crate::word_as(this)));
                while triangle != 0 {
                    let plane_at = frame + 0x40;
                    typed_call!(crate::havok::FAMILY, 0x00d7_5b80, crate::havok::convex_hulls::triangle_plane(e, this, Ptr::new(plane_at), Ptr::new(triangle)); inline);
                    let tolerance = x87_quiet_bits(e.mem.u32(TOLERANCE_FLOAT));
                    let flag_at = frame + 0x27;
                    let answer = engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_f520, crate::havok::strings_and_transforms::hkvector4_map_storage::hk_vector4_is_normalized3(e,crate::word_as(plane_at),crate::word_as(flag_at),crate::word_as(tolerance)); registers plane_at, flag_at, tolerance)
                        .u32();
                    if e.mem.u8(answer) != 0 {
                        for corner in 0..3u32 {
                            let vertex = e
                                .call(
                                    0x00d7_52c0,
                                    &engine_core::args![Ptr::<()>::new(triangle), corner],
                                )
                                .u32();
                            let position = e
                                .call(0x00d7_4ed0, &engine_core::args![Ptr::<()>::new(vertex)])
                                .u32();
                            let plane = load_vec(e, plane_at);
                            let at = load_vec(e, position);
                            array_push_vector(e, array, add(mul(splat(margin), plane), at), 0x10);
                        }
                    }
                    triangle = e
                        .call(0x00d7_5200, &engine_core::args![Ptr::<()>::new(triangle)])
                        .u32();
                }
                build_from_array(e, this, array, source, config);
                release_array(e, array, 0x10, 0x10);
                None
            }
            _ => {
                report_text(
                    e,
                    MESSAGE_INVALID_DIMENSIONS,
                    3,
                    0x172c_df48,
                    REPORT_FILE,
                    0xa77,
                    Some(0x00d7_86b5),
                );
                None
            }
        }
    });
    if let Some(result) = finished {
        return result;
    }
    if engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d7_4e10,
        crate::havok::methods::hkgp_convex_hull_get_dimensions(e, crate::word_as(this))
    ) == 3
    {
        if indices_valid != 0 {
            let tolerance = x87_quiet(e.mem.f32(BUILD_CONFIG_DEFAULT_FLOAT));
            {
                let parameters = args![this, tolerance, 0];
                e.inline_helper().call(0x00d7_6990, &parameters);
            };
        }
        if mass_valid != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d7_62f0,
                crate::havok::operations::hkgp_convex_hull_build_mass_properties(
                    e,
                    crate::word_as(this)
                )
            );
        }
        return true;
    }
    false
}

// Typed from 00d78720
pub fn inset_planes(e: &mut Engine, this: Ptr<HkgpConvexHull>, margin: f32, params: Ptr) {
    guard_indices(e, this, 0x00d7_879f);
    let implementation = e.get(this, HkgpConvexHull::implementation);
    let source = if e.get(implementation, HkgpConvexHullImpl::mass_properties_valid) {
        typed_call!(crate::havok::FAMILY, 0x00d7_5600, crate::havok::convex_hulls::mass_block_at_150(e, this); inline)
    } else {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_52d0,
            crate::havok::operations::hkgpconvexhull_query_implementation(e, crate::word_as(this))
        )
        .addr()
    };
    let centre: Vec4 =
        std::array::from_fn(|lane| f32::from_bits(e.mem.u32(source + 4 * crate::crt::small(lane))));
    let mode = e.mem.i32(params.addr());
    if mode == 0 {
        e.with_stack(0x10, |e, list| {
            let list = list.addr();
            e.mem.set_u32(list, 0);
            e.mem.set_u32(list + 4, 0);
            e.mem.set_u32(list + 8, 0x8000_0000);
            let count = engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_5050, crate::havok::methods::hkgpconvexhull_address_of_implementation(e, crate::word_as(this)));
            let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            if ((e.mem.u32(list + 8) & 0x3fff_ffff) as i32) < count {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_08c0, crate::havok::world::reserve(e, crate::word_as(allocator), crate::word_as(list), crate::word_as(count), crate::word_as(0x10u32)));
            }
            let mut vertex = engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_5060, crate::havok::methods::hkgpconvexhull_address_of_implementation_2(e, crate::word_as(this))).addr();
            while vertex != 0 {
                let position = e
                    .call(0x00d7_4ed0, &engine_core::args![Ptr::<()>::new(vertex)])
                    .u32();
                let point = load_vec(e, position);
                let difference = sub(point, centre);
                let squares = mul(difference, difference);
                let length = sum3(squares).sqrt();
                let limit = e.mem.f32(params.addr() + 4);
                if fld(limit) < fld(length) {
                    let mut target = to_float(fld(length) + fld(margin));
                    let limit = e.mem.f32(params.addr() + 4);
                    if fld(limit) > fld(target) {
                        target = x87_quiet(limit);
                    }
                    let scale = to_float(fld(target) / fld(length));
                    let moved = add(mul(splat(scale), difference), centre);
                    array_push_vector(e, list, moved, 0x10);
                } else {
                    array_push_vector(e, list, point, 0x10);
                }
                vertex = e
                    .call(0x00d7_5120, &engine_core::args![Ptr::<()>::new(vertex)])
                    .u32();
            }
            let dimensions = engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_4e10, crate::havok::methods::hkgp_convex_hull_get_dimensions(e, crate::word_as(this)));
            e.with_stack(0x10, |e, array| {
                let array = array.addr();
                e.mem.set_u32(array, e.mem.u32(list));
                e.mem.set_u32(array + 4, e.mem.u32(list + 4));
                e.mem.set_u32(array + 8, 0x10);
                let configuration: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_4e00, crate::havok::records::get_hkgp_convex_hull_implementation(e, crate::word_as(this)))).ptr();
                if dimensions == 2 {
                    e.with_stack(0x10, |e, third| {
                        let third = {let parameters=args![this, third]; e.inline_helper().call(0x00d7_4e50,&parameters).ptr::<()>()};
                        typed_call!(crate::havok::FAMILY, 0x00d7_7380, crate::havok::convex_hulls::strided_plane_points(e, this, Ptr::new(array), third, configuration.cast()); inline);
                    });
                } else {
                    typed_call!(crate::havok::FAMILY, 0x00d7_7200, crate::havok::convex_hulls::build_from_strided_points(e, this, Ptr::new(array), configuration.cast()); inline);
                }
            });
            release_array(e, list, 0x10, 0x10);
        });
    } else if mode == 1 {
        e.with_stack(0x10, |e, list| {
            let list = list.addr();
            e.mem.set_u32(list, 0);
            e.mem.set_u32(list + 4, 0);
            e.mem.set_u32(list + 8, 0x8000_0000);
            let count = typed_call!(crate::havok::FAMILY, 0x00d7_4f10, crate::havok::convex_hulls::plane_count(e, this); inline);
            let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            if ((e.mem.u32(list + 8) & 0x3fff_ffff) as i32) < count {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_08c0, crate::havok::world::reserve(e, crate::word_as(allocator), crate::word_as(list), crate::word_as(count), crate::word_as(0x10u32)));
            }
            let mut index = 0;
            if typed_call!(crate::havok::FAMILY, 0x00d7_4f10, crate::havok::convex_hulls::plane_count(e, this); inline) > 0 {
                loop {
                    let plane = typed_call!(crate::havok::FAMILY, 0x00d7_4fb0, crate::havok::convex_hulls::plane_at_index(e, this, index); inline);
                    let limit = e.mem.f32(params.addr() + 4);
                    let mut moved: Vec4 = std::array::from_fn(|lane| {
                        f32::from_bits(e.mem.u32(plane + 4 * crate::crt::small(lane)))
                    });
                    let products = mul(moved, centre);
                    let distance = (products[2] + moved[3]) + (products[1] + products[0]);
                    let bound = to_float(fld(limit) + fld(distance));
                    let chosen = if fld(margin) < fld(bound) {
                        bound
                    } else {
                        margin
                    };
                    moved[3] = to_float(fld(moved[3]) - fld(x87_quiet(chosen)));
                    array_push_vector(e, list, moved, 0x10);
                    index += 1;
                    if index >= typed_call!(crate::havok::FAMILY, 0x00d7_4f10, crate::havok::convex_hulls::plane_count(e, this); inline) {
                        break;
                    }
                }
            }
            let dimensions = engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_4e10, crate::havok::methods::hkgp_convex_hull_get_dimensions(e, crate::word_as(this)));
            let data = e.mem.u32(list);
            let size = e.mem.i32(list + 4);
            let configuration: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_4e00, crate::havok::records::get_hkgp_convex_hull_implementation(e, crate::word_as(this)))).ptr();
            if dimensions == 2 {
                e.with_stack(0x10, |e, third| {
                    let third = {let parameters=args![this, third]; e.inline_helper().call(0x00d7_4e50,&parameters).ptr::<()>()};
                    typed_call!(crate::havok::FAMILY, 0x00d7_7840, crate::havok::convex_hulls::build_from_plane_slice(e,
                        this,
                        Ptr::new(data),
                        size,
                        third,
                        configuration.cast()); inline);
                });
            } else {
                typed_call!(crate::havok::FAMILY, 0x00d7_74a0, crate::havok::convex_hulls::build_from_planes(e,
                    this,
                    Ptr::new(data),
                    size,
                    configuration.cast()); inline);
            }
            release_array(e, list, 0x10, 0x10);
        });
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d7_62f0,
        crate::havok::operations::hkgp_convex_hull_build_mass_properties(e, crate::word_as(this))
    );
    let tolerance = x87_quiet(e.mem.f32(REBUILD_INDEX_FLOAT));
    {
        let parameters = args![this, tolerance, 0];
        e.inline_helper().call(0x00d7_6990, &parameters);
    };
}

// Typed from 00d78b90
pub fn simplified_hull(
    e: &mut Engine,
    hull: Ptr<HkgpConvexHull>,
    tolerance: f32,
    options: u32,
) -> Ptr<HkgpConvexHull> {
    if engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d7_4e10,
        crate::havok::methods::hkgp_convex_hull_get_dimensions(e, crate::word_as(hull))
    ) != 3
    {
        return Ptr::NULL;
    }
    let mut best = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d7_6cf0,
        crate::havok::operations::hkgp_convex_hull_clone(e, crate::word_as(hull))
    ))
    .ptr();
    let reference = typed_call!(crate::havok::FAMILY, 0x00d7_52e0, crate::havok::convex_hulls::get_volume(e, best); inline);
    let mut low = 4i32;
    let mut high = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d7_5050,
        crate::havok::methods::hkgpconvexhull_address_of_implementation(e, crate::word_as(hull))
    );
    if (high.wrapping_sub(4) as u32) & 0xffff_fffe == 0 {
        return best;
    }
    loop {
        let middle = high.wrapping_add(low) >> 1;
        let candidate = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_6cf0,
            crate::havok::operations::hkgp_convex_hull_clone(e, crate::word_as(hull))
        ))
        .ptr();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_62f0,
            crate::havok::operations::hkgp_convex_hull_build_mass_properties(
                e,
                crate::word_as(candidate)
            )
        );
        if !e
            .call(0x00d7_7bd0, &engine_core::args![candidate, middle, options])
            .bool()
        {
            delete_object(e, candidate.addr());
            return best;
        }
        let volume = typed_call!(crate::havok::FAMILY, 0x00d7_52e0, crate::havok::convex_hulls::get_volume(e, candidate); inline);
        let change = ((x87_step(fld(volume)) - fld(reference)) / fld(reference)).single();
        let magnitude = f32::from_bits(change.to_bits() & 0x7fff_ffff);
        let discarded;
        if fld(tolerance) > fld(magnitude) {
            discarded = best;
            best = candidate;
            high = middle;
        } else {
            discarded = candidate;
            low = middle;
        }
        delete_object(e, discarded.addr());
        if (high.wrapping_sub(low) as u32) & 0xffff_fffe == 0 {
            return best;
        }
    }
}

// Typed from 00d78ca0
pub fn minkowski_sum(e: &mut Engine, first: Ptr, second: Ptr, scale: Ptr) -> Ptr<HkgpConvexHull> {
    e.with_stack(0x10, |e, list| {
        let list = list.addr();
        e.mem.set_u32(list, 0);
        e.mem.set_u32(list + 4, 0);
        e.mem.set_u32(list + 8, 0x8000_0000);
        let wanted = e
            .mem
            .i32(second.addr() + 4)
            .wrapping_mul(e.mem.i32(first.addr() + 4));
        let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0xc);
        if ((e.mem.u32(list + 8) & 0x3fff_ffff) as i32) < wanted {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_08c0, crate::havok::world::reserve(e, crate::word_as(allocator), crate::word_as(list), crate::word_as(wanted), crate::word_as(0x10u32)));
        }
        let mut a_index = 0;
        while a_index < e.mem.i32(first.addr() + 4) {
            let a = strided_vector(e, first.addr(), a_index);
            let mut b_index = 0;
            while b_index < e.mem.i32(second.addr() + 4) {
                let b = strided_vector(e, second.addr(), b_index);
                let factor = e.mem.f32(scale.addr());
                array_push_vector(e, list, add(mul(splat(factor), b), a), 0xc);
                b_index += 1;
            }
            a_index += 1;
        }
        e.with_stack(0x10, |e, config| {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_4d40, crate::havok::components::hkgp_convex_hull_build_config_build_config(e, crate::word_as(config)));
            e.mem.set_u8(config.addr(), 1);
            let hull = new_hull(e);
            let result = e.with_stack(0x10, |e, source| {
                e.mem.set_u32(source.addr(), e.mem.u32(list));
                e.mem.set_u32(source.addr() + 4, e.mem.u32(list + 4));
                e.mem.set_u32(source.addr() + 8, 0x10);
                typed_call!(crate::havok::FAMILY, 0x00d7_7200, crate::havok::convex_hulls::build_from_strided_points(e, hull, source, config); inline)
            });
            let hull = if result == -1 {
                delete_object(e, hull.addr());
                Ptr::NULL
            } else {
                hull
            };
            release_array(e, list, 0x10, 0xc);
            hull
        })
    })
}

// Typed from 00d78ea0
pub fn combine_hulls(e: &mut Engine, mode: u32, hulls: Ptr, count: i32) -> Ptr<HkgpConvexHull> {
    if count <= 0 {
        return Ptr::NULL;
    }
    let hull_at = |e: &Engine, index: i32| -> Ptr<HkgpConvexHull> {
        Ptr::new(e.mem.u32(hulls.addr().wrapping_add(4 * index as u32)))
    };
    e.with_stack(0x10, |e, list| {
        let list = list.addr();
        e.mem.set_u32(list, 0);
        e.mem.set_u32(list + 4, 0);
        e.mem.set_u32(list + 8, 0x8000_0000);
        let first = hull_at(e, 0);
        let implementation = engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_4e00, crate::havok::records::get_hkgp_convex_hull_implementation(e, crate::word_as(first))).addr();
        e.with_stack(0x10, |e, config| {
            let config = config.addr();
            for word in 0..4 {
                let value = e.mem.u32(implementation + 4 * word);
                e.mem.set_u32(config + 4 * word, value);
            }
            e.mem.set_u8(config, 1);
            let mut total = 0i32;
            let mut shared = 0u32;
            let mut index = 0;
            while index < count {
                let hull = hull_at(e, index);
                total = total.wrapping_add(engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_5050, crate::havok::methods::hkgpconvexhull_address_of_implementation(e, crate::word_as(hull))));
                if shared == 0 {
                    let owned = e.get(hull, HkgpConvexHull::owned_object).addr();
                    if owned != 0 {
                        shared = owned;
                    }
                }
                index += 1;
            }
            let mut clone = 0;
            if shared != 0 {
                clone = e.vcall(shared, 4, &args![]).u32();
            }
            let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            let capacity = (e.mem.u32(list + 8) & 0x3fff_ffff) as i32;
            if capacity < total {
                let doubled = capacity.wrapping_add(capacity);
                let target = if total < doubled { doubled } else { total };
                engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_08c0, crate::havok::world::reserve(e, crate::word_as(allocator), crate::word_as(list), crate::word_as(target), crate::word_as(0x10u32)));
            }
            let mut index = 0;
            while index < count {
                let hull = hull_at(e, index);
                if clone != 0 {
                    let owned = e.get(hull, HkgpConvexHull::owned_object).addr();
                    if owned != 0 && owned != shared {
                        e.vcall(clone, 8, &args![owned]);
                    }
                }
                typed_call!(crate::havok::FAMILY, 0x00d7_6120, crate::havok::convex_hulls::fetch_positions(e, hull, mode, Ptr::new(list)); inline);
                index += 1;
            }
            let hull = new_hull(e);
            e.set(hull, HkgpConvexHull::owned_object, Ptr::new(clone));
            let data = e.mem.u32(list);
            let size = e.mem.i32(list + 4);
            {let parameters=args![hull, Ptr::<()>::new(data), size, Ptr::<()>::new(config)]; e.inline_helper().call(0x00d7_71c0,&parameters).i32()};
            let dimensions = engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_4e10, crate::havok::methods::hkgp_convex_hull_get_dimensions(e, crate::word_as(hull)));
            if dimensions != -1 {
                release_array(e, list, 0x10, 0x10);
                hull
            } else {
                delete_object(e, hull.addr());
                release_array(e, list, 0x10, 0x10);
                Ptr::NULL
            }
        })
    })
}

// Typed from 00d790d0
pub fn split_into_pieces(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    rounds: i32,
    array: Ptr,
    threshold: f32,
) {
    let array = array.addr();
    e.mem.set_u32(array + 4, 0);
    let clone: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d7_6cf0,
        crate::havok::operations::hkgp_convex_hull_clone(e, crate::word_as(this))
    ))
    .ptr();
    array_push_word(e, array, clone.addr());
    if rounds <= 0 {
        return;
    }
    let mut remaining = rounds;
    loop {
        let size_at_start = e.mem.i32(array + 4);
        let mut index = 0;
        while index < size_at_start {
            let data = e.mem.u32(array);
            let piece = e.mem.u32(data.wrapping_add(4 * index as u32));
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d7_62f0,
                crate::havok::operations::hkgp_convex_hull_build_mass_properties(
                    e,
                    crate::word_as(Ptr::<()>::new(piece))
                )
            );
            let (answer, first, second) = e.with_stack(0x10, |e, plane| {
                e.with_stack(0x8, |e, halves| {
                    {
                        let parameters = args![Ptr::<()>::new(piece), plane];
                        e.inline_helper().call(0x00d7_56a0, &parameters);
                    };
                    let answer = e
                        .call(
                            0x00d7_90a0,
                            &engine_core::args![
                                Ptr::<()>::new(piece),
                                plane.addr(),
                                halves.addr(),
                                halves.addr() + 4,
                                threshold
                            ],
                        )
                        .u32();
                    (
                        answer,
                        e.mem.u32(halves.addr()),
                        e.mem.u32(halves.addr() + 4),
                    )
                })
            });
            if answer == 3 {
                if first == 0 {
                    delete_object(e, second);
                } else if second == 0 {
                    delete_object(e, first);
                } else {
                    array_push_word(e, array, first);
                    array_prepare_word(e, array);
                    let size = e.mem.i32(array + 4);
                    let data = e.mem.u32(array);
                    e.mem.set_u32(data.wrapping_add(4 * size as u32), second);
                    if size != index {
                        let moved = e.mem.u32(data.wrapping_add(4 * size as u32));
                        e.mem.set_u32(data.wrapping_add(4 * index as u32), moved);
                    }
                    delete_object(e, piece);
                }
            }
            index += 1;
        }
        remaining -= 1;
        if remaining == 0 {
            break;
        }
    }
}

// Typed from 00d79250
pub fn clip_by_hull(
    e: &mut Engine,
    hull: Ptr<HkgpConvexHull>,
    cutter: Ptr<HkgpConvexHull>,
    out_slot: Ptr,
    out_array: Ptr,
    threshold: f32,
) {
    let mut current = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d7_6cf0,
        crate::havok::operations::hkgp_convex_hull_clone(e, crate::word_as(hull))
    )
    .addr();
    let cutter_impl = e.get(cutter, HkgpConvexHull::implementation).addr();
    e.with_stack(0x10, |e, list| {
        let list = list.addr();
        e.mem.set_u32(list, 0);
        e.mem.set_u32(list + 4, 0);
        e.mem.set_u32(list + 8, 0x8000_0000);
        if !out_slot.is_null() {
            e.mem.set_u32(out_slot.addr(), 0);
        }
        if !out_array.is_null() {
            e.mem.set_u32(out_array.addr() + 4, 0);
        }
        let count = typed_call!(crate::havok::FAMILY, 0x00d7_4f10, crate::havok::convex_hulls::plane_count(e, cutter); inline);
        let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = (e.mem.u32(list + 8) & 0x3fff_ffff) as i32;
        if capacity < count {
            let doubled = capacity.wrapping_add(capacity);
            let target = if count < doubled { doubled } else { count };
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_08c0, crate::havok::world::reserve(e, crate::word_as(allocator), crate::word_as(list), crate::word_as(target), crate::word_as(4u32)));
        }
        e.mem.set_i32(list + 4, count);
        let total = typed_call!(crate::havok::FAMILY, 0x00d7_4f10, crate::havok::convex_hulls::plane_count(e, cutter); inline);
        let mut index = 0;
        while index < total {
            let data = e.mem.u32(list);
            e.mem
                .set_u32(data.wrapping_add(4 * index as u32), index as u32);
            index += 1;
        }
        let plane_at = |e: &Engine, entry: i32| {
            let data = e.mem.u32(list);
            let planes = e.mem.u32(cutter_impl + 0x54);
            e.mem
                .u32(data.wrapping_add(4 * entry as u32))
                .wrapping_shl(4)
                .wrapping_add(planes)
        };
        while current != 0 && e.mem.i32(list + 4) > 0 {
            let first_plane = plane_at(e, 0);
            let mut best = typed_call!(crate::havok::FAMILY, 0x00d7_6840, crate::havok::convex_hulls::lower_support_distance(e, cutter, Ptr::new(first_plane)); inline);
            let mut best_index = 0;
            let mut probe = 1;
            while probe < e.mem.i32(list + 4) {
                let probe_plane = plane_at(e, probe);
                let value = typed_call!(crate::havok::FAMILY, 0x00d7_6840, crate::havok::convex_hulls::lower_support_distance(e, cutter, Ptr::new(probe_plane)); inline);
                if fld(best) < fld(value) {
                    best = value;
                    best_index = probe;
                }
                probe += 1;
            }
            let plane = plane_at(e, best_index);
            let remaining = e.mem.i32(list + 4).wrapping_sub(1);
            e.mem.set_i32(list + 4, remaining);
            if remaining != best_index {
                let data = e.mem.u32(list);
                let last = e.mem.u32(data.wrapping_add(4 * remaining as u32));
                e.mem
                    .set_u32(data.wrapping_add(4 * best_index as u32), last);
            }
            let piece = current;
            let (answer, first, second) = e.with_stack(0x8, |e, halves| {
                let answer = e
                    .call(
                        0x00d7_90a0,
                        &engine_core::args![
                            Ptr::<()>::new(piece),
                            plane,
                            halves.addr(),
                            halves.addr() + 4,
                            threshold
                        ],
                    )
                    .u32();
                (
                    answer,
                    e.mem.u32(halves.addr()),
                    e.mem.u32(halves.addr() + 4),
                )
            });
            if answer == 1 {
                if out_array.is_null() {
                    delete_object(e, piece);
                } else {
                    array_push_word(e, out_array.addr(), piece);
                }
                current = 0;
            } else if answer == 3 {
                delete_object(e, piece);
                current = second;
                if out_array.is_null() {
                    delete_object(e, first);
                } else if first != 0 {
                    array_push_word(e, out_array.addr(), first);
                }
            }
        }
        if out_slot.is_null() {
            delete_object(e, current);
        } else {
            e.mem.set_u32(out_slot.addr(), current);
        }
        release_array(e, list, 4, 0x10);
    });
}

// Typed from 00d79510
pub fn intersects_cutter(
    e: &mut Engine,
    hull: Ptr<HkgpConvexHull>,
    cutter: Ptr<HkgpConvexHull>,
    array: Ptr,
    threshold: f32,
) -> bool {
    let initial_size = e.mem.i32(array.addr() + 4);
    e.with_stack(8, |e, kept| {
        typed_call!(crate::havok::FAMILY, 0x00d7_9250, crate::havok::convex_hulls::clip_by_hull(e, hull, cutter, kept, array, x87_quiet(threshold)); inline);
        let piece = e.mem.u32(kept.addr());
        if piece != 0 {
            delete_object(e, piece);
            return true;
        }
        let mut index = initial_size;
        while index < e.mem.i32(array.addr() + 4) {
            let data = e.mem.u32(array.addr());
            let appended = e.mem.u32(data.wrapping_add(4 * index as u32));
            delete_object(e, appended);
            index += 1;
        }
        e.mem.set_u32(array.addr() + 4, 0);
        false
    })
}

// Typed from 00d79580
pub fn cut_away_hulls(
    e: &mut Engine,
    hull: Ptr<HkgpConvexHull>,
    cutters: Ptr,
    out: Ptr,
    threshold: f32,
) -> bool {
    e.with_stack(0x30, |e, block| {
        let pieces = block.addr();
        let next = block.addr() + 0x10;
        let halves = block.addr() + 0x20;
        for array in [pieces, next, halves] {
            e.mem.set_u32(array, 0);
            e.mem.set_u32(array + 4, 0);
            e.mem.set_u32(array + 8, 0x8000_0000);
        }
        let clone: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_6cf0, crate::havok::operations::hkgp_convex_hull_clone(e, crate::word_as(hull)))).ptr();
        array_push_word(e, pieces, clone.addr());
        let mut cutter_index = 0;
        if e.mem.i32(cutters.addr() + 4) > 0 {
            loop {
                let size_at_start = e.mem.i32(pieces + 4);
                let mut piece_index = 0;
                while piece_index < size_at_start {
                    let cutter_data = e.mem.u32(cutters.addr());
                    let cutter = e.mem.u32(cutter_data.wrapping_add(4 * cutter_index as u32));
                    e.mem.set_u32(halves + 4, 0);
                    let piece_data = e.mem.u32(pieces);
                    let piece = e.mem.u32(piece_data.wrapping_add(4 * piece_index as u32));
                    let cut = typed_call!(crate::havok::FAMILY, 0x00d7_9510, crate::havok::convex_hulls::intersects_cutter(e,
                        Ptr::new(piece),
                        Ptr::new(cutter),
                        Ptr::new(halves),
                        threshold); inline);
                    let piece_data = e.mem.u32(pieces);
                    let piece_slot = piece_data.wrapping_add(4 * piece_index as u32);
                    if !cut {
                        let piece = e.mem.u32(piece_slot);
                        array_push_word(e, next, piece);
                    } else {
                        let piece = e.mem.u32(piece_slot);
                        delete_object(e, piece);
                        let mut half_index = 0;
                        while half_index < e.mem.i32(halves + 4) {
                            let data = e.mem.u32(halves);
                            let half = e.mem.u32(data.wrapping_add(4 * half_index as u32));
                            array_push_word(e, next, half);
                            let tolerance = x87_quiet(e.mem.f32(REBUILD_INDEX_FLOAT));
                            let data = e.mem.u32(halves);
                            let half = e.mem.u32(data.wrapping_add(4 * half_index as u32));
                            {let parameters=args![Ptr::<()>::new(half), tolerance, 0]; e.inline_helper().call(0x00d7_6990,&parameters);};
                            half_index += 1;
                        }
                    }
                    piece_index += 1;
                }
                engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_ec10, crate::havok::data_containers::initialize_offset(e, crate::word_as(pieces), crate::word_as(next)));
                e.mem.set_u32(next + 4, 0);
                cutter_index += 1;
                if cutter_index >= e.mem.i32(cutters.addr() + 4) {
                    break;
                }
            }
        }
        let mut index = 0;
        while index < e.mem.i32(pieces + 4) {
            let data = e.mem.u32(pieces);
            let piece = e.mem.u32(data.wrapping_add(4 * index as u32));
            array_push_word(e, out.addr(), piece);
            index += 1;
        }
        let any = e.mem.i32(pieces + 4) > 0;
        release_array(e, halves, 4, 0x10);
        release_array(e, next, 4, 0x10);
        release_array(e, pieces, 4, 0x10);
        any
    })
}

// Typed from 00d79850
pub fn largest_inner_split(
    e: &mut Engine,
    hull: Ptr<HkgpConvexHull>,
    other: Ptr<HkgpConvexHull>,
    check: Ptr,
    out_merged: Ptr,
    out_part: Ptr,
) -> f32 {
    let mut best = x87_quiet(e.mem.f32(BEST_VOLUME_START));
    e.mem.set_u32(out_merged.addr(), 0);
    e.mem.set_u32(out_part.addr(), 0);
    guard_indices(e, hull, 0x00d7_98ec);
    let mut index = 0;
    if typed_call!(crate::havok::FAMILY, 0x00d7_4f10, crate::havok::convex_hulls::plane_count(e, hull); inline)
        > 0
    {
        loop {
            let plane = typed_call!(crate::havok::FAMILY, 0x00d7_4fb0, crate::havok::convex_hulls::plane_at_index(e, hull, index); inline);
            let (answer, first, second) = e.with_stack(0x10, |e, copy| {
                e.with_stack(0x8, |e, halves| {
                    copy_vec(e, plane, copy.addr());
                    let tolerance = x87_quiet(e.mem.f32(SPLIT_TOLERANCE));
                    let answer = e
                        .call(
                            0x00d7_90a0,
                            &engine_core::args![
                                other,
                                copy.addr(),
                                halves.addr(),
                                halves.addr() + 4,
                                tolerance
                            ],
                        )
                        .u32();
                    (
                        answer,
                        e.mem.u32(halves.addr()),
                        e.mem.u32(halves.addr() + 4),
                    )
                })
            });
            if answer == 3 && first == 0 {
            } else if answer != 3
                || !split_counts(
                    e, hull, check, out_merged, out_part, first, second, &mut best,
                )
            {
                delete_object(e, first);
            }
            delete_object(e, second);
            index += 1;
            if index
                >= typed_call!(crate::havok::FAMILY, 0x00d7_4f10, crate::havok::convex_hulls::plane_count(e, hull); inline)
            {
                break;
            }
        }
    }
    x87_quiet(best)
}

// Typed from 00d79ab0
pub fn cluster_cells(
    e: &mut Engine,
    hull: Ptr<HkgpConvexHull>,
    points: Ptr,
    out: Ptr,
    radius: f32,
) {
    let margin: f64 = e.global(WIDTH_MARGIN_DOUBLE);
    let sum = (x87_step(fld(radius)) + fld(radius) + margin).single();
    let width = if fld(sum) < margin {
        x87_quiet(e.global::<f32>(WIDTH_MINIMUM_FLOAT))
    } else {
        x87_quiet(sum)
    };
    let squared = to_float(fld(width) * fld(width));
    let half_double: f64 = e.global(HALF_DOUBLE);
    let extent = ((-x87_step(fld(width))) * half_double).single();
    let half_float = e.mem.f32(HALF_FLOAT);
    e.with_stack(0x20, |e, block| {
        let centres = block.addr();
        let candidates = block.addr() + 0x10;
        for array in [centres, candidates] {
            e.mem.set_u32(array, 0);
            e.mem.set_u32(array + 4, 0);
            e.mem.set_u32(array + 8, 0x8000_0000);
        }
        for array in [centres, candidates] {
            let count = e.mem.i32(points.addr() + 4);
            let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            if ((e.mem.u32(array + 8) & 0x3fff_ffff) as i32) < count {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_08c0, crate::havok::world::reserve(e, crate::word_as(allocator), crate::word_as(array), crate::word_as(count), crate::word_as(0x10u32)));
            }
        }
        let mut index = 0;
        while index < e.mem.i32(points.addr() + 4) {
            let point_at = e.mem.u32(points.addr()).wrapping_add(0x10 * index as u32);
            let point = load_vec(e, point_at);
            let size = e.mem.i32(centres + 4);
            let mut near = false;
            let mut scan = 0;
            while scan < size {
                let centre = load_vec(e, e.mem.u32(centres).wrapping_add(0x10 * scan as u32));
                let difference = sub(centre, point);
                let distance = sum3(mul(difference, difference));
                if fld(distance) <= fld(squared) {
                    near = true;
                    break;
                }
                scan += 1;
            }
            if !near {
                for array in [centres, candidates] {
                    let size = e.mem.u32(array + 4);
                    let destination = e.mem.u32(array).wrapping_add(size.wrapping_shl(4));
                    copy_vec(e, point_at, destination);
                    e.mem.set_u32(array + 4, size.wrapping_add(1));
                }
            }
            index += 1;
        }
        let mut reference = x87_quiet(e.global::<f32>(BEST_VOLUME_START));
        let mut cluster = 0;
        if e.mem.i32(centres + 4) > 0 {
            loop {
                let mut piece = engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_6cf0, crate::havok::operations::hkgp_convex_hull_clone(e, crate::word_as(hull))).addr();
                let completed = e.with_stack(0x10, |e, centre_block| {
                    e.with_stack(0x10, |e, plane| {
                        e.with_stack(0x10, |e, scratch| {
                            e.with_stack(0x8, |e, slots| {
                                let centre_at = centre_block.addr();
                                copy_vec(
                                    e,
                                    e.mem.u32(centres).wrapping_add(0x10 * cluster as u32),
                                    centre_at,
                                );
                                let centre = load_vec(e, centre_at);
                                let count = e.mem.i32(candidates + 4);
                                if count > 1 {
                                    let data = e.mem.u32(candidates);
                                    {let parameters=args![data, 0, count - 1, centre_block]; e.inline_helper().call(0x00d7_aaf0,&parameters);};
                                }
                                let implementation = e.mem.u32(piece + 8);
                                e.mem.set_u8(implementation + 9, 0);
                                let implementation = e.mem.u32(piece + 8);
                                e.mem.set_u8(implementation + 0xa, 0);
                                let mut walk = 0;
                                while walk < e.mem.i32(candidates + 4) {
                                    let candidate = load_vec(
                                        e,
                                        e.mem.u32(candidates).wrapping_add(0x10 * walk as u32),
                                    );
                                    let difference = sub(candidate, centre);
                                    let distance = sum3(mul(difference, difference));
                                    if fld(squared) < fld(distance) {
                                        let scale = inverse_length(e, distance);
                                        let direction = mul(splat(scale), difference);
                                        let along_candidate = sum3(mul(candidate, direction));
                                        let along_centre = sum3(mul(direction, centre));
                                        let total = (along_candidate + along_centre) + extent;
                                        let offset = (e.mem.f32(ZERO_VECTOR) - half_float) * total;
                                        store_vec(e, plane.addr(), direction);
                                        e.mem.set_u32(
                                            plane.addr() + 0xc,
                                            x87_quiet_bits(offset.to_bits()),
                                        );
                                        e.mem.set_u32(slots.addr(), 0);
                                        e.mem.set_u32(slots.addr() + 4, 0);
                                        let tolerance =
                                            x87_quiet(e.global::<f32>(WIDTH_MINIMUM_FLOAT));
                                        let answer = e
                                            .call(
                                                0x00d7_90a0,
                                                &engine_core::args![
                                                    Ptr::<()>::new(piece),
                                                    plane.addr(),
                                                    0u32,
                                                    slots.addr() + 4,
                                                    tolerance
                                                ],
                                            )
                                            .u32();
                                        if answer == 1 {
                                            delete_object(e, piece);
                                            piece = 0;
                                        } else if answer == 3 {
                                            delete_object(e, piece);
                                            reference =
                                                x87_quiet(e.global::<f32>(BEST_VOLUME_START));
                                            piece = e.mem.u32(slots.addr() + 4);
                                        } else if answer == 2 {
                                            if reference < 0.0 {
                                                let implementation = e.mem.u32(piece + 8);
                                                let found = typed_call!(crate::havok::FAMILY, 0x00d7_a350, crate::havok::convex_hulls::most_distant_vertex(e,
                                                    Ptr::new(implementation),
                                                    scratch,
                                                    centre_block); inline);
                                                reference = x87_quiet(e.mem.f32(found.addr()));
                                            }
                                            let scaled = (x87_step(fld(reference)) * e.global::<f64>(REFERENCE_SCALE_DOUBLE)).value();
                                            if scaled < fld(distance) {
                                                walk = e.mem.i32(candidates + 4);
                                            }
                                        }
                                    }
                                    walk += 1;
                                    if piece == 0 {
                                        return false;
                                    }
                                }
                                true
                            })
                        })
                    })
                });
                if completed && piece != 0 {
                    let hull_impl = e.get(hull, HkgpConvexHull::implementation);
                    if e.get(hull_impl, HkgpConvexHullImpl::indices_valid) {
                        let tolerance = x87_quiet(e.mem.f32(REBUILD_INDEX_FLOAT));
                        {let parameters=args![Ptr::<()>::new(piece), tolerance, 0]; e.inline_helper().call(0x00d7_6990,&parameters);};
                    }
                    let hull_impl = e.get(hull, HkgpConvexHull::implementation);
                    if e.get(hull_impl, HkgpConvexHullImpl::mass_properties_valid) {
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_62f0, crate::havok::operations::hkgp_convex_hull_build_mass_properties(e, crate::word_as(Ptr::<()>::new(piece))));
                    }
                    array_push_word(e, out.addr(), piece);
                }
                cluster += 1;
                if cluster >= e.mem.i32(centres + 4) {
                    break;
                }
            }
        }
        release_array(e, candidates, 0x10, 0x10);
        release_array(e, centres, 0x10, 0x10);
    });
}

// Typed from 00d7a010
pub fn release_clusters(
    e: &mut Engine,
    hull: Ptr<HkgpConvexHull>,
    points: Ptr,
    out: Ptr,
    radius: f32,
) {
    e.with_stack(0x10, |e, list| {
        let list = list.addr();
        e.mem.set_u32(list, 0);
        e.mem.set_u32(list + 4, 0);
        e.mem.set_u32(list + 8, 0x8000_0000);
        {
            let parameters = args![hull, points, Ptr::<()>::new(list), out, x87_quiet(radius)];
            e.inline_helper().call(0x00d7_9f90, &parameters);
        };
        let mut index = 0;
        while index < e.mem.i32(list + 4) {
            let data = e.mem.u32(list);
            let cluster = e.mem.u32(data.wrapping_add(4 * index as u32));
            delete_object(e, cluster);
            index += 1;
        }
        release_array(e, list, 4, 0x10);
    });
}

// Typed from 00d7a0b0
pub fn extreme_transformed_vertex(
    e: &mut Engine,
    this: Ptr<HkgpConvexHullImpl>,
    transform: Ptr,
    direction: Ptr,
    out: Ptr,
) {
    let mut node = e.mem.u32(this.addr() + 0x24);
    let mut best = 0.0f32;
    let mut found = false;
    while node != 0 {
        let position = load_vec(e, node + 0x10);
        let m0 = load_vec(e, transform.addr());
        let m1 = load_vec(e, transform.addr() + 0x10);
        let m2 = load_vec(e, transform.addr() + 0x20);
        let m3 = load_vec(e, transform.addr() + 0x30);
        let first = mul(splat(position[1]), m1);
        let second = mul(splat(position[0]), m0);
        let third = mul(splat(position[2]), m2);
        let transformed = add(add(add(first, second), third), m3);
        let distance = sum3(mul(load_vec(e, direction.addr()), transformed));
        if !found || fld(best) < fld(distance) {
            best = x87_quiet(distance);
            store_vec(e, out.addr(), transformed);
            found = true;
        }
        node = e.mem.u32(node);
    }
}

// Typed from 00d7a180
pub fn vertex_average(e: &mut Engine, this: Ptr<HkgpConvexHullImpl>) -> Ptr {
    let at = this.addr();
    let centre = at + 0x70;
    let marker: f64 = e.global(FLOAT_MAX_DOUBLE);
    if fld(e.mem.f32(at + 0x7c)) == marker {
        copy_vec(e, ZERO_VECTOR_GLOBAL, centre);
        let mut node = e.mem.u32(at + 0x24);
        while node != 0 {
            let sum = add(load_vec(e, node + 0x10), load_vec(e, centre));
            store_vec(e, centre, sum);
            node = e.mem.u32(node);
        }
        let count = e.mem.i32(at + 0x28);
        if count != 0 {
            let inverse = to_float(1.0 / f64::from(count));
            let scaled = mul(splat(inverse), load_vec(e, centre));
            store_vec(e, centre, scaled);
        }
        e.mem.set_u32(centre + 0xc, 0);
    }
    Ptr::new(centre)
}

// Typed from 00d7a200
pub fn classify_plane(
    e: &mut Engine,
    this: Ptr<HkgpConvexHullImpl>,
    plane: Ptr,
    epsilon: f32,
    counts: Ptr,
    range: Ptr,
) -> u32 {
    e.with_stack(0x8, |e, scratch| {
        let range = if range.is_null() { scratch } else { range };
        let counts = counts.addr();
        let range = range.addr();
        e.mem.set_u32(counts + 4, 0);
        e.mem.set_u32(counts, 0);
        e.mem.set_u32(range + 4, 0);
        e.mem.set_u32(range, 0);
        let mut node = e.mem.u32(this.addr() + 0x24);
        while node != 0 {
            let first = e.mem.u32(node + 4) == 0;
            let plane_vector = load_vec(e, plane.addr());
            let products = mul(load_vec(e, node + 0x10), plane_vector);
            let distance = (products[2] + plane_vector[3]) + (products[1] + products[0]);
            if first {
                let bits = x87_quiet_bits(distance.to_bits());
                e.mem.set_u32(range + 4, bits);
                e.mem.set_u32(range, bits);
            } else {
                let mut lowest = x87_quiet(e.mem.f32(range));
                if fld(lowest) > fld(distance) {
                    lowest = x87_quiet(distance);
                }
                e.mem.set_f32(range, lowest);
                let mut highest = x87_quiet(e.mem.f32(range + 4));
                if fld(highest) < fld(distance) {
                    highest = x87_quiet(distance);
                }
                e.mem.set_f32(range + 4, highest);
            }
            let magnitude = f32::from_bits(distance.to_bits() & 0x7fff_ffff);
            if fld(magnitude) < fld(epsilon) {
                e.mem.set_u32(node + 0x2c, 0);
            } else {
                e.mem
                    .set_u32(node + 0x2c, x87_quiet_bits(distance.to_bits()));
                if fld(distance) > 0.0 {
                    let positive = e.mem.u32(counts);
                    e.mem.set_u32(counts, positive.wrapping_add(1));
                } else {
                    let negative = e.mem.u32(counts + 4);
                    e.mem.set_u32(counts + 4, negative.wrapping_add(1));
                }
            }
            node = e.mem.u32(node);
        }
        let positive = e.mem.i32(counts);
        let negative = e.mem.i32(counts + 4);
        if positive != 0 && negative != 0 {
            3
        } else if negative > positive {
            2
        } else {
            u32::from(positive != 0)
        }
    })
}

// Typed from 00d7a350
pub fn most_distant_vertex(
    e: &mut Engine,
    this: Ptr<HkgpConvexHullImpl>,
    out: Ptr,
    point: Ptr,
) -> Ptr {
    let origin = load_vec(e, point.addr());
    let mut best_distance = e.mem.f32(ZERO_F32);
    let mut best_position = origin;
    let mut node = e.mem.u32(this.addr() + 0x24);
    while node != 0 {
        let position = load_vec(e, node + 0x10);
        let difference = sub(origin, position);
        let squares = mul(difference, difference);
        let distance = sum3(squares);
        if fld(best_distance) < fld(distance) {
            best_distance = distance;
            best_position = position;
        }
        node = e.mem.u32(node);
    }
    let difference = sub(origin, best_position);
    let squares = mul(difference, difference);
    let mut result = [squares[2]; 4];
    result[0] = sum3(squares);
    store_vec(e, out.addr(), result);
    out
}

// Typed from 00d7a5a0
pub fn clip_segment(
    e: &mut Engine,
    this: Ptr<HkgpConvexHullImpl>,
    start: Ptr,
    end: Ptr,
    t_in: Ptr,
    t_out: Ptr,
    limit: f32,
) -> bool {
    assert_indices(e, this, 0x00d7_a61c);
    let load_words = |e: &Engine, at: u32| -> Vec4 {
        std::array::from_fn(|lane| f32::from_bits(e.mem.u32(at + 4 * crate::crt::small(lane))))
    };
    let mut first = load_words(e, start.addr());
    let mut second = load_words(e, end.addr());
    e.mem.set_u32(t_in.addr(), 0);
    e.mem.set_f32(t_out.addr(), 1.0);
    if e.mem.i32(this.addr() + 0x58) <= 0 {
        return true;
    }
    let limit_value = fld(limit);
    let epsilon = fld(e.mem.f32(PLANE_EPSILON));
    let mut index = 0;
    let mut offset = 0u32;
    loop {
        let plane_at = e.mem.u32(this.addr() + 0x54).wrapping_add(offset);
        let plane = load_vec(e, plane_at);
        let at_first = mul(plane, first);
        let at_second = mul(plane, second);
        let mut distances = [
            x87_quiet((at_first[2] + plane[3]) + (at_first[1] + at_first[0])),
            x87_quiet((at_second[2] + plane[3]) + (at_second[1] + at_second[0])),
        ];
        let mut mask = 0;
        for (side, distance) in distances.iter_mut().enumerate() {
            if fld(*distance) > limit_value {
                mask += 1 << side;
            }
            let magnitude = f32::from_bits(distance.to_bits() & 0x7fff_ffff);
            if fld(magnitude) < epsilon {
                *distance = 0.0;
            }
        }
        if mask == 3 {
            return false;
        }
        if (x87_step(fld(distances[1])) * fld(distances[0])).value() < 0.0 {
            let parameter = (x87_step(fld(distances[0]))
                / (x87_step(fld(distances[0])) - fld(distances[1])))
            .single();
            if fld(distances[0]) < 0.0 {
                e.mem.set_f32(t_in.addr(), parameter);
            } else {
                e.mem.set_f32(t_out.addr(), parameter);
            }
            let enter = splat(e.mem.f32(t_in.addr()));
            let ones = load_vec(e, SEGMENT_ONES);
            let leave = splat(e.mem.f32(t_out.addr()));
            let original_start = load_vec(e, start.addr());
            let original_end = load_vec(e, end.addr());
            first = add(
                mul(sub(ones, enter), original_start),
                mul(original_end, enter),
            );
            second = add(
                mul(sub(ones, leave), original_start),
                mul(original_end, leave),
            );
        }
        offset = offset.wrapping_add(0x10);
        index += 1;
        if index >= e.mem.i32(this.addr() + 0x58) {
            break;
        }
    }
    true
}

// Typed from 00d7a810
pub fn furthest_triangle_plane(
    e: &mut Engine,
    this: Ptr<HkgpConvexHullImpl>,
    points: Ptr,
    matrix: Ptr,
    out: Ptr,
) -> f32 {
    let mut best = x87_quiet(e.mem.f32(PLANE_EPSILON));
    let mut index = 0;
    if e.mem.i32(points.addr() + 4) > 0 {
        loop {
            let point_at = e.mem.u32(points.addr()).wrapping_add(0x10 * index as u32);
            let mut triangle = e.mem.u32(this.addr() + 0x3c);
            while triangle != 0 {
                let m0 = load_vec(e, matrix.addr());
                let m1 = load_vec(e, matrix.addr() + 0x10);
                let m2 = load_vec(e, matrix.addr() + 0x20);
                let m3 = load_vec(e, matrix.addr() + 0x30);
                let corners: [Vec4; 3] = std::array::from_fn(|corner| {
                    let vertex = e.mem.u32(triangle + 8 + 4 * crate::crt::small(corner));
                    let position = load_vec(e, vertex + 0x10);
                    let sum = add(mul(splat(position[0]), m0), mul(splat(position[1]), m1));
                    add(add(sum, mul(splat(position[2]), m2)), m3)
                });
                let a = sub(corners[1], corners[0]);
                let b = sub(corners[2], corners[0]);
                let normal = sub(
                    mul(shufps(b, b, 0xd2), shufps(a, a, 0xc9)),
                    mul(shufps(b, b, 0xc9), shufps(a, a, 0xd2)),
                );
                let scale = inverse_length(e, sum3(mul(normal, normal)));
                let unit = mul(splat(scale), normal);
                let offset = x87_quiet(e.mem.f32(ZERO_VECTOR) - sum3(mul(unit, corners[0])));
                let plane = [unit[0], unit[1], unit[2], offset];
                let at_point = mul(load_vec(e, point_at), plane);
                let distance = x87_quiet(sum3(at_point) + plane[3]);
                if fld(best) < fld(distance) {
                    best = distance;
                    store_vec(e, out.addr(), plane);
                }
                triangle = e.mem.u32(triangle);
            }
            index += 1;
            if index >= e.mem.i32(points.addr() + 4) {
                break;
            }
        }
    }
    best
}

// Typed from 00d7aa30
pub fn impl_get_centroid(e: &mut Engine, this: Ptr<HkgpConvexHullImpl>) -> Ptr {
    let at = this.addr();
    let centre = at + 0x80;
    let marker: f64 = e.global(FLOAT_MAX_DOUBLE);
    if fld(e.mem.f32(at + 0x8c)) == marker {
        copy_vec(e, ZERO_VECTOR_GLOBAL, centre);
        let mut node = e.mem.u32(at + 0x24);
        while node != 0 {
            let position = grid_position(e, at, node);
            let sum = add(position, load_vec(e, centre));
            store_vec(e, centre, sum);
            node = e.mem.u32(node);
        }
        let count = e.mem.i32(at + 0x28);
        if count != 0 {
            let inverse = to_float(1.0 / f64::from(count));
            let scaled = mul(splat(inverse), load_vec(e, centre));
            store_vec(e, centre, scaled);
        }
        e.mem.set_u32(centre + 0xc, 0);
    }
    Ptr::new(centre)
}

// Typed from 00d7ac40
pub fn impl_reset(e: &mut Engine, this: Ptr<HkgpConvexHullImpl>, keep_normal: u8) {
    let at = this.addr();
    e.vcall(at + 0x10, 0xc, &args![]);
    let zero = e.mem.u32(ZERO_F32);
    let largest = e.mem.u32(RESET_LARGEST);
    e.mem.set_u32(at + 0x58, 0);
    e.mem.set_u32(at + 0x4c, 0);
    e.mem.set_u32(at + 0x64, 0);
    e.mem.set_u8(at + 0x1b4, 0);
    e.mem.set_u8(at + 0x1b5, 0);
    e.mem.set_u32(at + 0x1ac, 0);
    store_bits_at(e, at + 0x70, [zero, zero, zero, largest]);
    store_bits_at(e, at + 0x80, [zero, zero, zero, largest]);
    let most_negative = e.mem.u32(NEGATIVE_FLOAT_MAX);
    store_bits_at(e, at + 0x90, [largest; 4]);
    store_bits_at(e, at + 0xa0, [most_negative; 4]);
    store_bits_at(e, at + 0xb0, [largest; 4]);
    store_bits_at(e, at + 0xc0, [most_negative; 4]);
    for row in 0..4u32 {
        copy_vec(e, RESET_MATRIX + 0x10 * row, at + 0x120 + 0x10 * row);
    }
    copy_vec(e, ZERO_VECTOR_GLOBAL, at + 0x160);
    let identity = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_4b50,
        crate::havok::callbacks::hk_matrix3_get_identity(e)
    );
    for column in 0..3u32 {
        copy_vec(e, identity + 0x10 * column, at + 0x170 + 0x10 * column);
    }
    e.mem.set_u32(at + 0x1a0, 0);
    e.mem.set_u32(at + 0x1a4, 0);
    copy_vec(e, ZERO_VECTOR_GLOBAL, at + 0xd0);
    e.mem.set_u32(at + 0x1a8, 0xffff_ffff);
    copy_vec(e, ZERO_VECTOR_GLOBAL, at + 0x100);
    copy_vec(e, ZERO_VECTOR_GLOBAL, at + 0x110);
    copy_vec(e, ZERO_VECTOR_GLOBAL, at + 0xf0);
    if keep_normal == 0 {
        copy_vec(e, ZERO_VECTOR_GLOBAL, at + 0xe0);
    }
}

// Typed from 00d7b600
pub fn impl_build_mass_properties(e: &mut Engine, this: Ptr<HkgpConvexHullImpl>) -> bool {
    let implementation = this.addr();
    if e.mem.u8(implementation + 0x1b4) == 0 {
        match e.mem.i32(implementation + 0x1a8) {
            3 => e.with_stack(0x400, |e, frame| {
                mass_properties_solid(e, implementation, frame.addr())
            }),
            2 => mass_properties_polygon(e, implementation),
            _ => mass_properties_point(e, implementation),
        }
    }
    e.mem.u8(implementation + 0x1b4) == 0
}

// Typed from 00d7c3e0
pub fn impl_clear_horizon(
    e: &mut Engine,
    this: Ptr<HkgpConvexHullImpl>,
    point: Ptr,
    edge: Ptr,
    out: Ptr,
) {
    let implementation = this.addr();
    let triangle = e.mem.u32(edge.addr());
    if triangle == 0 {
        return;
    }
    let stamp = e.mem.u32(implementation + 0x1ac);
    if e.mem.u32(triangle + 0x40) == stamp {
        return;
    }
    e.mem.set_u32(triangle + 0x40, stamp);
    let triangle = e.mem.u32(edge.addr());
    let p = point.addr();
    let mut total = i64::from(e.mem.i32(triangle + 0x28)) * i64::from(e.mem.i32(p + 0x28));
    total =
        total.wrapping_add(i64::from(e.mem.i32(triangle + 0x24)) * i64::from(e.mem.i32(p + 0x24)));
    total =
        total.wrapping_add(i64::from(e.mem.i32(p + 0x20)) * i64::from(e.mem.i32(triangle + 0x20)));
    let constant =
        i64::from(e.mem.u32(triangle + 0x30)) | i64::from(e.mem.i32(triangle + 0x34)) << 32;
    total = total.wrapping_add(constant);
    if total < 0 {
        e.mem.set_u32(out.addr(), triangle);
        let corner = e.mem.u32(edge.addr() + 4);
        e.mem.set_u32(out.addr() + 4, corner);
        return;
    }

    let link_at = |e: &Engine, table: Option<u32>| -> u32 {
        let triangle = e.mem.u32(edge.addr());
        let corner = e.mem.u32(edge.addr() + 4);
        let index = match table {
            None => corner,
            Some(table) => (table >> ((2 * corner) & 0x1f)) & 3,
        };
        e.mem.u32(triangle + 0x14 + 4 * index)
    };
    e.with_stack(0x8, |e, pair| {
        for table in [None, Some(9u32), Some(0x12)] {
            let link = link_at(e, table);
            e.mem.set_u32(pair.addr() + 4, link & 3);
            e.mem.set_u32(pair.addr(), link & 0xffff_fffc);
            typed_call!(crate::havok::FAMILY, 0x00d7_c3e0, crate::havok::convex_hulls::impl_clear_horizon(e, this, point, pair, out); inline);
        }
    });

    let triangle_now = e.mem.u32(edge.addr());
    let corner = e.mem.u32(edge.addr() + 4);
    for table in [None, Some(9u32), Some(0x12)] {
        let index = match table {
            None => corner,
            Some(table) => (table >> ((2 * corner) & 0x1f)) & 3,
        };
        let link = e.mem.u32(triangle_now + 0x14 + 4 * index);
        if link & 0xffff_fffc != 0 {
            let other = link & 0xffff_fffc;
            e.mem.set_u32(other + 0x14 + 4 * (link & 3), 0);
        }
        e.mem.set_u32(triangle_now + 0x14 + 4 * index, 0);
    }
    let triangle = e.mem.u32(edge.addr());
    let mut at = triangle + 8;
    for _ in 0..3 {
        let vertex = e.mem.u32(at);
        let uses = e.mem.u32(vertex + 0x30).wrapping_sub(1);
        e.mem.set_u32(vertex + 0x30, uses);
        if uses == 0 {
            let vertex = e.mem.u32(at);
            let next = e.mem.u32(vertex);
            let previous = e.mem.u32(vertex + 4);
            let list = implementation + 0x18;
            if next != 0 {
                e.mem.set_u32(next + 4, previous);
            }
            if previous != 0 {
                e.mem.set_u32(previous, next);
            } else {
                e.mem.set_u32(list + 0xc, next);
            }
            let count = e.mem.u32(list + 0x10);
            e.mem.set_u32(list + 0x10, count.wrapping_sub(1));
            {
                let parameters = args![Ptr::<()>::new(list), vertex];
                e.inline_helper().call(0x00d7_adb0, &parameters);
            };
        }
        at += 4;
    }
    let next = e.mem.u32(triangle);
    let previous = e.mem.u32(triangle + 4);
    let list = implementation + 0x30;
    if next != 0 {
        e.mem.set_u32(next + 4, previous);
    }
    if previous != 0 {
        e.mem.set_u32(previous, next);
        let count = e.mem.u32(list + 0x10);
        e.mem.set_u32(list + 0x10, count.wrapping_sub(1));
    } else {
        let count = e.mem.u32(list + 0x10);
        e.mem.set_u32(list + 0x10, count.wrapping_sub(1));
        e.mem.set_u32(list + 0xc, next);
    }
    {
        let parameters = args![Ptr::<()>::new(list), triangle];
        e.inline_helper().call(0x00d7_aea0, &parameters);
    };
}

// Typed from 00d7c610
pub fn directional_width(
    e: &mut Engine,
    this: Ptr<HkgpConvexHullImpl>,
    direction: Ptr,
    min_out: Ptr,
    max_out: Ptr,
) -> f32 {
    let implementation = this.addr();
    let original = load_vec(e, direction.addr());
    let mask = load_bits(e, SIGN_MASK);
    let negated: Vec4 =
        std::array::from_fn(|lane| f32::from_bits(original[lane].to_bits() ^ mask[lane]));
    e.with_stack(0x10, |e, opposite| {
        e.with_stack(0x10, |e, first| {
            e.with_stack(0x10, |e, second| {
                store_vec(e, opposite.addr(), negated);
                build_support_if_missing(e, implementation);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00de_a810, crate::havok::geometry_and_allocators::hkgeometryprocessing_link::the_support_search_finds_the_vertex_with_the_largest_dot_product(e,crate::word_as(implementation + 0x60),crate::word_as(direction),crate::word_as(first)));
                build_support_if_missing(e, implementation);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00de_a810, crate::havok::geometry_and_allocators::hkgeometryprocessing_link::the_support_search_finds_the_vertex_with_the_largest_dot_product(e,crate::word_as(implementation + 0x60),crate::word_as(opposite),crate::word_as(second)));
                let high = sum3(mul(
                    load_vec(e, direction.addr()),
                    load_vec(e, first.addr()),
                ));
                e.mem
                    .set_u32(max_out.addr(), x87_quiet_bits(high.to_bits()));
                let low = sum3(mul(
                    load_vec(e, direction.addr()),
                    load_vec(e, second.addr()),
                ));
                e.mem.set_u32(min_out.addr(), x87_quiet_bits(low.to_bits()));
                let high = e.mem.f32(max_out.addr());
                x87_quiet(to_float(fld(high) - fld(x87_quiet(low))))
            })
        })
    })
}

// Typed from 00d7c970
pub fn next_canonical_edge(e: &mut Engine, this: Ptr) {
    let cursor = this.addr();
    let mut triangle = e.mem.u32(cursor);
    if triangle == 0 {
        return;
    }
    'restart: loop {
        let mut corner = e.mem.u32(cursor + 4);
        let advanced = loop {
            e.mem.set_u32(cursor, triangle);
            let candidate = next_corner(corner);
            e.mem.set_u32(cursor + 4, candidate);
            if candidate == 0 {
                break 0;
            }
            if compare_corners(e, triangle, candidate) == std::cmp::Ordering::Greater
                && has_neighbour(e, triangle, candidate)
            {
                corner = candidate;
                continue;
            }
            break candidate;
        };
        if advanced != 0 {
            let current = e.mem.u32(cursor);
            match compare_corners(e, current, advanced) {
                std::cmp::Ordering::Less | std::cmp::Ordering::Equal => return,
                std::cmp::Ordering::Greater => {
                    let stored = e.mem.u32(cursor + 4);
                    if !has_neighbour(e, current, stored) {
                        return;
                    }
                }
            }
        }
        let current = e.mem.u32(cursor);
        triangle = e.mem.u32(current);
        e.mem.set_u32(cursor, triangle);
        e.mem.set_u32(cursor + 4, 0);
        if triangle == 0 {
            return;
        }
        match compare_corners(e, triangle, 0) {
            std::cmp::Ordering::Less | std::cmp::Ordering::Equal => return,
            std::cmp::Ordering::Greater => {
                if !has_neighbour(e, triangle, 0) {
                    return;
                }
                continue 'restart;
            }
        }
    }
}

// Typed from 00d7caa0
pub fn merge_planes(e: &mut Engine, this: Ptr<HkgpConvexHullImpl>, threshold: f32, out: Ptr) {
    let implementation = this.addr();
    assert_indices(e, this, 0x00d7_cb26);
    if e.mem.i32(implementation + 0x1a8) != 3 {
        return;
    }
    let mut triangle = e.mem.u32(implementation + 0x3c);
    while triangle != 0 {
        for corner in 0..3u32 {
            let link = e.mem.u32(triangle + 0x14 + 4 * corner);
            let neighbour = link & 0xffff_fffc;
            let vertex = e.mem.u32(triangle + 8 + 4 * corner);
            let next_corner = (9u32 >> (2 * corner)) & 3;
            let next_vertex = e.mem.u32(triangle + 8 + 4 * next_corner);
            let mut skip = false;
            for axis in 0..3u32 {
                let own = e.mem.i32(vertex + 0x20 + 4 * axis);
                let other = e.mem.i32(next_vertex + 0x20 + 4 * axis);
                if own < other {
                    break;
                }
                if own > other {
                    skip = neighbour != 0;
                    break;
                }
            }
            if skip {
                continue;
            }
            let plane_index = e.mem.u32(triangle + 0x38);
            let neighbour_index = e.mem.u32(neighbour + 0x38);
            if plane_index == neighbour_index {
                continue;
            }
            let planes = e.mem.u32(implementation + 0x54);
            let first_plane = load_vec(e, planes.wrapping_add(plane_index.wrapping_shl(4)));
            let second_plane = load_vec(e, planes.wrapping_add(neighbour_index.wrapping_shl(4)));
            let dot = sum3(mul(first_plane, second_plane));
            if !(fld(dot) < fld(threshold)) {
                continue;
            }
            let sum = add(first_plane, second_plane);
            let length_squared = sum3(mul(sum, sum));
            if length_squared == 0.0 {
                continue;
            }
            let length = to_float(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_6040,
                crate::crt::math::ci_sqrt(e, fld(length_squared))
            ));
            let inverse = to_float(1.0 / fld(length));
            let first = e.mem.u32(implementation + 0x24);
            let unit = mul(splat(inverse), sum);
            let position = grid_position(e, implementation, first);
            let mut extent = x87_quiet(sum3(mul(position, unit)));
            if e.mem.u8(implementation + 0xd) != 0 {
                let mut node = e.mem.u32(first);
                while node != 0 {
                    let position = grid_position(e, implementation, node);
                    let distance = sum3(mul(position, [unit[0], unit[1], unit[2], extent]));
                    if !(fld(distance) < fld(extent)) {
                        extent = x87_quiet(distance);
                    }
                    node = e.mem.u32(node);
                }
            }
            let plane = [unit[0], unit[1], unit[2], -x87_quiet(extent)];
            array_push_vector(e, out.addr(), plane, 0x10);
        }
        triangle = e.mem.u32(triangle);
    }
}

// Typed from 00d7cf00
pub fn total_edge_length(e: &mut Engine, this: Ptr<HkgpConvexHullImpl>) -> f32 {
    let implementation = this.addr();
    let mut total = 0.0f32;
    match e.mem.u32(implementation + 0x1a8) {
        1 => {
            let node = e.mem.u32(implementation + 0x24);
            let next = e.mem.u32(node);
            x87_quiet(edge_length(e, node + 0x10, next + 0x10))
        }
        2 => {
            let count = e.mem.i32(implementation + 0x28);
            e.with_stack(0x10, |e, array| {
                let array = array.addr();
                e.mem.set_u32(array, 0);
                e.mem.set_u32(array + 4, 0);
                e.mem.set_u32(array + 8, 0x8000_0000);
                let old_size = array_append(e, array, count, 0x10);
                let data = e.mem.u32(array);
                let mut destination = (old_size as u32).wrapping_shl(4).wrapping_add(data);
                let mut node = e.mem.u32(implementation + 0x24);
                while node != 0 {
                    copy_vec(e, node + 0x10, destination);
                    destination = destination.wrapping_add(0x10);
                    node = e.mem.u32(node);
                }
                let size = e.mem.i32(array + 4);
                if size > 0 {
                    let mut current = 0u32;
                    let mut previous = (size as u32).wrapping_sub(1).wrapping_shl(4);
                    for _ in 0..size {
                        let length =
                            edge_length(e, data.wrapping_add(previous), data.wrapping_add(current));
                        total = add_length(total, length);
                        previous = current;
                        current = current.wrapping_add(0x10);
                    }
                }
                let router = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c8_5750,
                    crate::havok::agents::memory_router(e)
                );
                let allocator = e.mem.u32(router + 0x10);
                let capacity = e.mem.u32(array + 8);
                e.mem.set_u32(array + 4, 0);
                if (capacity as i32) >= 0 {
                    let data = e.mem.u32(array);
                    e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) << 4]);
                }
            });
            x87_quiet(total)
        }
        3 => {
            let mut triangle = e.mem.u32(implementation + 0x3c);
            while triangle != 0 {
                for corner in 0..3u32 {
                    let slot = triangle + 8 + 4 * corner;
                    let next_corner = (9u32 >> (2 * corner)) & 3;
                    let next_slot = triangle + 8 + 4 * next_corner;
                    let vertex = e.mem.u32(slot);
                    let next_vertex = e.mem.u32(next_slot);
                    let link = e.mem.u32(slot + 0xc);

                    let mut skip = false;
                    for axis in 0..3u32 {
                        let own = e.mem.i32(vertex + 0x20 + 4 * axis);
                        let other = e.mem.i32(next_vertex + 0x20 + 4 * axis);
                        if own < other {
                            break;
                        }
                        if own > other {
                            skip = link & 0xffff_fffc != 0;
                            break;
                        }
                    }
                    if skip {
                        continue;
                    }
                    let tag = e.mem.u32(triangle + 0x38);
                    if tag != u32::MAX {
                        let neighbour = e.mem.u32(slot + 0xc) & 0xffff_fffc;
                        if tag == e.mem.u32(neighbour + 0x38) {
                            continue;
                        }
                    }
                    let vertex = e.mem.u32(slot);
                    let next_vertex = e.mem.u32(next_slot);
                    let length = edge_length(e, vertex + 0x10, next_vertex + 0x10);
                    total = add_length(total, length);
                }
                triangle = e.mem.u32(triangle);
            }
            x87_quiet(total)
        }
        _ => x87_quiet(total),
    }
}

// Typed from 00d7d220
pub fn start_edge_cursor(e: &mut Engine, this: Ptr, triangle: u32, corner: u32) -> Ptr {
    e.mem.set_u32(this.addr(), triangle);
    e.mem.set_u32(this.addr() + 4, corner);
    if triangle != 0
        && compare_corners(e, triangle, corner) == std::cmp::Ordering::Greater
        && has_neighbour(e, triangle, corner)
    {
        typed_call!(crate::havok::FAMILY, 0x00d7_c970, crate::havok::convex_hulls::next_canonical_edge(e, this); inline);
    }
    this
}

// Typed from 00d7d2a0
pub fn impl_build_indices(e: &mut Engine, this: Ptr<HkgpConvexHullImpl>) {
    let implementation = this.addr();
    if e.mem.u8(implementation + 0x1b5) != 0 {
        return;
    }

    e.with_stack(0x40, |e, frame| {
        let frame = frame.addr();
        let (triangles, planes, map, stack, flag) =
            (frame, frame + 0xc, frame + 0x18, frame + 0x24, frame + 0x30);
        for array in [triangles, stack] {
            e.mem.set_u32(array, 0);
            e.mem.set_u32(array + 4, 0);
            e.mem.set_u32(array + 8, 0x8000_0000);
        }
        e.mem.set_u32(map, 0);
        e.mem.set_u32(map + 4, 0);
        e.mem.set_u32(map + 8, 0xffff_ffff);
        let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1fe0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_reserve(e,crate::word_as(map),crate::word_as(allocator),crate::word_as(0u32)));
        let triangle_count = e.mem.i32(implementation + 0x40);
        e.mem.set_u32(planes, 0);
        e.mem.set_u32(planes + 4, 0);
        e.mem.set_u32(planes + 8, 0x8000_0000);
        let mut last_bits = 0u32;
        if triangle_count != 0 {
            let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let capacity = (e.mem.u32(triangles + 8) & 0x3fff_ffff) as i32;
            if capacity < triangle_count {
                let allocator = e.mem.u32(router + 0xc);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_08c0, crate::havok::world::reserve(e, crate::word_as(allocator), crate::word_as(triangles), crate::word_as(triangle_count), crate::word_as(8u32)));
            }
            let mut triangle = e.mem.u32(implementation + 0x3c);
            while triangle != 0 {
                let index = e.mem.u32(triangles + 4);
                e.mem.set_u32(triangles + 4, index.wrapping_add(1));
                let at = e.mem.u32(triangles).wrapping_add(index.wrapping_mul(8));
                e.mem.set_u32(at, triangle);
                let vertices = [
                    e.mem.u32(triangle + 8),
                    e.mem.u32(triangle + 0xc),
                    e.mem.u32(triangle + 0x10),
                ];
                let [p0, p1, p2] = vertices.map(|vertex| grid_position(e, implementation, vertex));
                let cross = cross_yzx(sub(p1, p0), sub(p2, p0));
                let length = sum3(mul(cross, cross)).sqrt();
                last_bits = length.to_bits();
                e.mem.set_u32(at + 4, x87_quiet_bits(length.to_bits()));
                triangle = e.mem.u32(triangle);
            }
            let size = e.mem.i32(triangles + 4);
            if size > 1 {
                let data = e.mem.u32(triangles);
                {let parameters=args![data, 0, size - 1, last_bits & 0xffff_ff00]; e.inline_helper().call(0x00d7_b270,&parameters);};
            }
            let count = e.mem.i32(implementation + 0x40);
            let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1fe0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_reserve(e,crate::word_as(map),crate::word_as(allocator),crate::word_as(count)));
            let count = e.mem.i32(implementation + 0x40);
            array_reserve_with(e, planes, count, 0x10, 0xc);
            e.mem.set_i32(planes + 4, count);
            let mut triangle = e.mem.u32(implementation + 0x3c);
            let mut index = 0u32;
            let mut offset = 0u32;
            while triangle != 0 {
                let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
                let allocator = e.mem.u32(router + 0x10);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1870, crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(e,crate::word_as(map),crate::word_as(allocator),crate::word_as(triangle),crate::word_as(index)));
                let vertices = [
                    e.mem.u32(triangle + 8),
                    e.mem.u32(triangle + 0xc),
                    e.mem.u32(triangle + 0x10),
                ];
                let [p0, p1, p2] = vertices.map(|vertex| grid_position(e, implementation, vertex));
                let plane = triangle_plane_normalised(e, p0, p1, p2);
                let at = e.mem.u32(planes).wrapping_add(offset);
                store_vec(e, at, plane);
                e.mem.set_u32(triangle + 0x44, index);
                e.mem.set_u32(triangle + 0x38, 0xffff_ffff);
                triangle = e.mem.u32(triangle);
                offset = offset.wrapping_add(0x10);
                index = index.wrapping_add(1);
            }
        }
        let mut vertex = e.mem.u32(implementation + 0x24);
        let mut number = 0u32;
        while vertex != 0 {
            e.mem.set_u32(vertex + 0x34, number);
            vertex = e.mem.u32(vertex);
            number += 1;
        }
        let dimensions = e.mem.i32(implementation + 0x1a8);
        e.mem.set_u32(implementation + 0x58, 0);
        let hull_planes = implementation + 0x54;
        match dimensions {
            3 => {
                let count = e.mem.i32(triangles + 4);
                let mut index = 0;
                while index < count {
                    let seed = e
                        .mem
                        .u32(e.mem.u32(triangles).wrapping_add(8 * index as u32));
                    if e.mem.u32(seed + 0x38) == 0xffff_ffff {
                        let found = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(map),crate::word_as(seed),crate::word_as(0xffff_ffffu32)); registers map, seed, 0xffff_ffffu32)
                            .u32();
                        let seed_plane = found.wrapping_shl(4).wrapping_add(e.mem.u32(planes));
                        let plane_number = e.mem.u32(implementation + 0x58);
                        e.mem.set_u32(seed + 0x38, plane_number);
                        let slot = array_take_slot(e, hull_planes, 0x10, 0x10);
                        copy_vec(e, seed_plane, slot);
                        e.mem.set_u32(stack + 4, 0);
                        for link_offset in [0x14u32, 0x18, 0x1c] {
                            let link = e.mem.u32(seed + link_offset);
                            push_pair(e, stack, link & 0xffff_fffc, link & 3);
                        }
                        while e.mem.u32(stack + 4) != 0 {
                            let size = e.mem.u32(stack + 4);
                            let entry = e.mem.u32(stack).wrapping_add(size.wrapping_mul(8));
                            let triangle = e.mem.u32(entry.wrapping_sub(8));
                            let tag = e.mem.u32(entry.wrapping_sub(4));
                            e.mem.set_u32(stack + 4, size.wrapping_sub(1));
                            if e.mem.u32(triangle + 0x38) != 0xffff_ffff {
                                continue;
                            }
                            let found = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(map),crate::word_as(triangle),crate::word_as(0xffff_ffffu32)); registers map, triangle, 0xffff_ffffu32)
                                .u32();
                            let plane = found.wrapping_shl(4).wrapping_add(e.mem.u32(planes));
                            let tolerance = x87_quiet_bits(e.mem.u32(TOLERANCE_FLOAT));
                            let answer = engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_f520, crate::havok::strings_and_transforms::hkvector4_map_storage::hk_vector4_is_normalized3(e,crate::word_as(plane),crate::word_as(flag),crate::word_as(tolerance)); registers plane, flag, tolerance)
                                .u32();
                            let merge = if e.mem.u8(answer) == 0 {
                                true
                            } else {
                                let first = load_vec(e, seed_plane);
                                let second = load_vec(e, plane);
                                let dot = sum3(mul(second, first));
                                let threshold = e.mem.f32(implementation + 4);
                                fld(threshold) <= fld(dot)
                            };
                            if !merge {
                                continue;
                            }
                            let plane_id = e.mem.u32(seed + 0x38);
                            e.mem.set_u32(triangle + 0x38, plane_id);
                            let shift = tag.wrapping_mul(2);
                            let corner = (9u32 >> (shift & 0x1f)) & 3;
                            let link = e.mem.u32(triangle + 0x14 + corner * 4);
                            push_pair(e, stack, link & 0xffff_fffc, link & 3);
                            let corner = (0x12u32 >> (shift & 0x1f)) & 3;
                            let link = e.mem.u32(triangle + 0x14 + corner * 4);
                            push_pair(e, stack, link & 0xffff_fffc, link & 3);
                        }
                    }
                    index += 1;
                }
                release_array_shifted(e, stack, 3, 0xc);
            }
            2 => {
                let centroid_at = typed_call!(crate::havok::FAMILY, 0x00d7_aa30, crate::havok::convex_hulls::impl_get_centroid(e, this); inline).addr();
                let centroid = load_vec(e, centroid_at);
                let first = e.mem.u32(implementation + 0x24);
                let mut previous = list_last(e, first);
                let mut vertex = first;
                while vertex != 0 {
                    let previous_position = grid_position(e, implementation, previous);
                    let direction =
                        sub(grid_position(e, implementation, vertex), previous_position);
                    let slot = array_take_slot(e, hull_planes, 0x10, 0x10);
                    let normal = load_vec(e, implementation + 0xe0);
                    let side = cross_yzx(normal, direction);
                    store_vec(e, slot, side);
                    let length_squared = sum3(mul(side, side));
                    let plane = if length_squared != 0.0 {
                        normalise_with_root(e, side, length_squared)
                    } else {
                        side
                    };
                    store_vec(e, slot, plane);
                    let offset =
                        x87_quiet(e.mem.f32(ZERO_VECTOR) - sum3(mul(previous_position, plane)));
                    e.mem.set_f32(slot + 0xc, offset);
                    let plane = load_vec(e, slot);
                    let at_centroid = sum3(mul(plane, centroid)) + plane[3];
                    if 0.0 < at_centroid {
                        let mask = load_bits(e, SIGN_MASK);
                        let bits = load_bits(e, slot);
                        store_bits_at(e, slot, std::array::from_fn(|lane| bits[lane] ^ mask[lane]));
                    }
                    previous = vertex;
                    vertex = e.mem.u32(vertex);
                }
            }
            1 => {
                let first = e.mem.u32(implementation + 0x24);
                let start = grid_position(e, implementation, first);
                let last = list_last(e, first);
                let end = grid_position(e, implementation, last);
                let direction = sub(end, start);
                let length_squared = sum3(mul(direction, direction));
                let inverse = inverse_length(e, length_squared);
                let unit = mul(splat(inverse), direction);
                let offset = x87_quiet(e.mem.f32(ZERO_VECTOR) - sum3(mul(end, unit)));
                let slot = array_take_slot(e, hull_planes, 0x10, 0x10);
                store_vec(e, slot, [unit[0], unit[1], unit[2], offset]);
                let flipped = mul(
                    splat(e.mem.f32(MINUS_ONE_FLOAT)),
                    [unit[0], unit[1], unit[2], offset],
                );
                let offset = x87_quiet(e.mem.f32(ZERO_VECTOR) - sum3(mul(start, flipped)));
                let slot = array_take_slot(e, hull_planes, 0x10, 0x10);
                store_vec(e, slot, [flipped[0], flipped[1], flipped[2], offset]);
            }
            _ => {}
        }
        if e.mem.u8(implementation + 0xd) != 0 {
            let mut vertex = e.mem.u32(implementation + 0x24);
            while vertex != 0 {
                let mut index = 0u32;
                while (index as i32) < e.mem.i32(implementation + 0x58) {
                    let plane_at = e.mem.u32(hull_planes).wrapping_add(index << 4);
                    let plane = load_vec(e, plane_at);
                    let position = load_vec(e, vertex + 0x10);
                    let distance = sum3(mul(plane, position)) + plane[3];
                    if fld(distance) > 0.0 {
                        let offset = to_float(fld(e.mem.f32(plane_at + 0xc)) - fld(distance));
                        e.mem.set_f32(plane_at + 0xc, offset);
                    }
                    index += 1;
                }
                vertex = e.mem.u32(vertex);
            }
        }
        if e.mem.u32(implementation + 0x58) != 0 {
            let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let capacity = (e.mem.u32(hull_planes + 8) & 0x3fff_ffff) as i32;
            let size = e.mem.i32(hull_planes + 4);
            if size < capacity {
                let allocator = e.mem.u32(router + 0x10);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_09d0, crate::havok::animation_and_ragdoll::hkarrayutil_group::hk_array_util_reduce(e,crate::word_as(allocator),crate::word_as(hull_planes),crate::word_as(0x10u32),crate::word_as(0u32),crate::word_as(size)));
            }
        }
        e.mem.set_u8(implementation + 0x1b5, 1);
        release_array_shifted(e, planes, 4, 0xc);
        e.mem.set_u32(planes, 0);
        e.mem.set_u32(planes + 8, 0x8000_0000);
        let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1a90, crate::havok::operations::hk_map_base_u32_clear_and_deallocate(e, crate::word_as(map), crate::word_as(allocator)));
        engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words map);
        release_array_shifted(e, triangles, 3, 0xc);
    });
}

// Typed from 00d7df60
pub fn impl_generate_indexed_faces(
    e: &mut Engine,
    this: Ptr<HkgpConvexHullImpl>,
    faces: Ptr,
    indices: Ptr,
    vertex_ids: u8,
    reorder: u8,
) -> i32 {
    let implementation = this.addr();
    let (faces, indices) = (faces.addr(), indices.addr());
    let mut face_count = 0i32;
    assert_indices(e, this, 0x00d7_dfe7);
    e.mem.set_u32(faces + 4, 0);
    let plane_count = e.mem.i32(implementation + 0x58);
    array_reserve_for(e, faces, plane_count, 4);
    e.mem.set_u32(indices + 4, 0);
    let vertex_count = e.mem.i32(implementation + 0x28);
    array_reserve_for(e, indices, vertex_count.wrapping_mul(3), 4);
    let push_word = |e: &mut Engine, array: u32, value: u32| {
        let slot = array_take_slot(e, array, 4, 0x10);
        e.mem.set_u32(slot, value);
    };
    let dimensions = e.mem.i32(implementation + 0x1a8);
    if dimensions == 3 {
        let triangle_count = e.mem.i32(implementation + 0x40);
        e.with_stack(0x10, |e, list| {
            let list = list.addr();
            e.mem.set_u32(list, 0);
            e.mem.set_u32(list + 4, 0);
            e.mem.set_u32(list + 8, 0x8000_0000);
            array_reserve_for(e, list, triangle_count, 4);
            let mut node = e.mem.u32(implementation + 0x3c);
            while node != 0 {
                let size = e.mem.u32(list + 4);
                let data = e.mem.u32(list);
                e.mem.set_u32(data.wrapping_add(size.wrapping_mul(4)), node);
                e.mem.set_u32(list + 4, size.wrapping_add(1));
                node = e.mem.u32(node);
            }
            let size = e.mem.i32(list + 4);
            if size > 1 {
                let data = e.mem.u32(list);
                {
                    let parameters = args![data, 0, size - 1, Ptr::<()>::new(0)];
                    e.inline_helper().call(0x00d7_a420, &parameters);
                };
            }
            let mut index = 0i32;
            while index < size {
                let triangle = e.mem.u32(e.mem.u32(list).wrapping_add(4 * index as u32));
                if e.mem.u32(triangle + 0x38) == face_count as u32 {
                    if e.mem.u8(FACES_STATIC_GUARD) & 1 == 0 {
                        let guard = e.mem.u32(FACES_STATIC_GUARD);
                        e.mem.set_u32(FACES_STATIC_GUARD, guard | 1);
                        e.mem.set_u32(FACES_STATIC_TRIANGLE, 0);
                        e.mem.set_u32(FACES_STATIC_CORNER, 0);
                    }
                    let mut start_triangle = e.mem.u32(FACES_STATIC_TRIANGLE);
                    let mut start_corner = e.mem.u32(FACES_STATIC_CORNER);
                    for corner in 0..3u32 {
                        let neighbour = e.mem.u32(triangle + 0x14 + 4 * corner) & 0xffff_fffc;
                        if e.mem.u32(neighbour + 0x38) != face_count as u32 {
                            start_triangle = triangle;
                            start_corner = corner;
                            break;
                        }
                    }
                    if start_triangle != 0 {
                        let mut current = start_triangle;
                        let mut corner = start_corner;
                        let start_vertex = e.mem.u32(current + 8 + corner * 4);
                        let mut count = 0u32;
                        loop {
                            count += 1;
                            let vertex = e.mem.u32(current + 8 + corner * 4);
                            let value = if vertex_ids == 0 {
                                e.mem.u32(vertex + 0x34)
                            } else {
                                e.mem.u32(vertex + 0x1c) & 0xc0ff_ffff
                            };
                            push_word(e, indices, value);
                            corner = (9u32 >> ((corner * 2) & 0x1f)) & 3;
                            loop {
                                let across = e.mem.u32(current + 0x14 + corner * 4) & 0xffff_fffc;
                                if e.mem.u32(across + 0x38) != face_count as u32 {
                                    break;
                                }
                                let link = e.mem.u32(current + 0x14 + corner * 4);
                                current = link & 0xffff_fffc;
                                corner = (9u32 >> (((link & 3) * 2) & 0x1f)) & 3;
                            }
                            if e.mem.u32(current + 8 + corner * 4) == start_vertex {
                                break;
                            }
                        }
                        push_word(e, faces, count);
                        face_count += 1;
                    }
                }
                index += 1;
            }
            release_array(e, list, 4, 0x10);
        });
    } else if dimensions == 2 {
        let count = e.mem.u32(implementation + 0x28);
        face_count = 1;
        push_word(e, faces, count);
        if vertex_ids == 0 {
            let mut index = 0u32;
            while (index as i32) < e.mem.i32(implementation + 0x28) {
                push_word(e, indices, index);
                index += 1;
            }
        } else {
            let mut vertex = e.mem.u32(implementation + 0x24);
            while vertex != 0 {
                let value = e.mem.u32(vertex + 0x1c) & 0xc0ff_ffff;
                push_word(e, indices, value);
                vertex = e.mem.u32(vertex);
            }
        }
    }
    if reorder != 0 && face_count != 0 {
        let mut polygon = e.mem.u32(indices);
        e.with_stack(0x10, |e, vertices| {
            let vertices = vertices.addr();
            e.mem.set_u32(vertices, 0);
            e.mem.set_u32(vertices + 4, 0);
            e.mem.set_u32(vertices + 8, 0x8000_0000);
            let count = e.mem.i32(implementation + 0x28);
            array_reserve_for(e, vertices, count, 4);
            let mut vertex = e.mem.u32(implementation + 0x24);
            while vertex != 0 {
                push_word(e, vertices, vertex);
                vertex = e.mem.u32(vertex);
            }
            let vertex_at = |e: &Engine, id: u32| -> u32 {
                e.mem
                    .u32(e.mem.u32(vertices).wrapping_add(id.wrapping_mul(4)))
            };
            let mut face = 0i32;
            while face < e.mem.i32(faces + 4) {
                let size = e.mem.i32(e.mem.u32(faces).wrapping_add(4 * face as u32));
                if size >= 3 {
                    let mut best = -1i64;
                    let mut best_corner = -1i32;
                    let mut corner = 0i32;
                    while corner < size {
                        let id = |e: &Engine, offset: i32| -> u32 {
                            let at = polygon.wrapping_add(4 * ((corner + offset) % size) as u32);
                            e.mem.u32(at)
                        };
                        let third = vertex_at(e, id(e, 2));
                        let second = vertex_at(e, id(e, 1));
                        let first = vertex_at(e, id(e, 0));
                        let coordinate =
                            |e: &Engine, vertex: u32, offset: u32| e.mem.i32(vertex + offset);
                        let dy1 =
                            coordinate(e, second, 0x24).wrapping_sub(coordinate(e, first, 0x24));
                        let dy2 =
                            coordinate(e, third, 0x24).wrapping_sub(coordinate(e, first, 0x24));
                        let dz1 =
                            coordinate(e, second, 0x28).wrapping_sub(coordinate(e, first, 0x28));
                        let dx1 =
                            coordinate(e, second, 0x20).wrapping_sub(coordinate(e, first, 0x20));
                        let dx2 =
                            coordinate(e, third, 0x20).wrapping_sub(coordinate(e, first, 0x20));
                        let dz2 =
                            coordinate(e, third, 0x28).wrapping_sub(coordinate(e, first, 0x28));
                        let x = dz2.wrapping_mul(dy1).wrapping_sub(dy2.wrapping_mul(dz1));
                        let z = dy2.wrapping_mul(dx1).wrapping_sub(dx2.wrapping_mul(dy1));
                        let y = dx2.wrapping_mul(dz1).wrapping_sub(dz2.wrapping_mul(dx1));
                        let mut sum = product_64(e, x, x);
                        sum = sum.wrapping_add(product_64(e, y, y));
                        sum = sum.wrapping_add(product_64(e, z, z));
                        if sum > best {
                            best = sum;
                            best_corner = corner;
                        }
                        corner += 1;
                    }
                    if best_corner > 0 {
                        e.with_stack(0x90, |e, buffer| {
                            let temporary = buffer.addr();
                            let inline = temporary + 0xc;
                            e.mem.set_u32(temporary, inline);
                            e.mem.set_u32(temporary + 4, 0);
                            e.mem.set_u32(temporary + 8, 0x8000_0020);
                            array_reserve_for(e, temporary, best_corner, 4);
                            e.mem.set_i32(temporary + 4, best_corner);
                            for k in 0..best_corner as u32 {
                                let value = e.mem.u32(polygon + 4 * k);
                                let at = e.mem.u32(temporary) + 4 * k;
                                e.mem.set_u32(at, value);
                            }
                            let mut destination = polygon;
                            for k in best_corner..size {
                                let value = e.mem.u32(polygon + 4 * k as u32);
                                e.mem.set_u32(destination, value);
                                destination += 4;
                            }
                            for k in 0..best_corner as u32 {
                                let value = e.mem.u32(e.mem.u32(temporary) + 4 * k);
                                e.mem.set_u32(destination, value);
                                destination += 4;
                            }
                            release_array(e, temporary, 4, 0x10);
                        });
                    }
                }
                polygon = polygon.wrapping_add(4 * size as u32);
                face += 1;
            }
            release_array(e, vertices, 4, 0x10);
        });
    }
    face_count
}

// Typed from 00d7ef20
pub fn allocate_vertex_copy(e: &mut Engine, this: Ptr, vertex: Ptr) -> u32 {
    let list = this.addr();
    let item = list_take_item(e, list, 0x800, 0x804, |e, pool| {
        let parameters = args![Ptr::<()>::new(pool)];
        e.inline_helper().call(0x00d7_c2a0, &parameters).u32()
    });
    let source = vertex.addr();
    for word in 0..10u32 {
        let value = e.mem.u32(source + 0x10 + 4 * word);
        let value = if word == 7 {
            x87_quiet_bits(value)
        } else {
            value
        };
        e.mem.set_u32(item + 0x10 + 4 * word, value);
    }
    list_link_front(e, list, item);
    item
}

// Typed from 00d7efc0
pub fn allocate_triangle_copy(e: &mut Engine, this: Ptr, triangle: Ptr) -> u32 {
    let list = this.addr();
    let item = list_take_item(e, list, 0x900, 0x904, |e, pool| {
        let parameters = args![Ptr::<()>::new(pool)];
        e.inline_helper().call(0x00d7_c340, &parameters).u32()
    });
    let source = triangle.addr();
    for word in 0..16u32 {
        let value = e.mem.u32(source + 8 + 4 * word);
        e.mem.set_u32(item + 8 + 4 * word, value);
    }
    list_link_front(e, list, item);
    item
}

// Typed from 00d7f090
pub fn smallest_rectangle(
    e: &mut Engine,
    this: Ptr<HkgpConvexHullImpl>,
    direction: Ptr,
    size_out: Ptr,
    frame_out: Ptr,
) -> f32 {
    let implementation = this.addr();
    assert_indices(e, this, 0x00d7_f112);
    let start = x87_quiet(e.mem.f32(SEARCH_START_NEAREST));
    let seed = load_vec(e, ZERO_VECTOR_GLOBAL);
    let mut best = start;
    let mut extent_one = start;
    let mut extent_two = start;
    let mut centre_one = start;
    let mut centre_two = start;
    let mut axis_one = seed;
    let mut axis_two = seed;
    let dimensions = e.mem.i32(implementation + 0x1a8);

    e.with_stack(0x100, |e, frame| {
        let frame = frame.addr();
        let (low_two, high_two) = (frame + 0x1c, frame + 0x20);
        let (low_one, high_one) = (frame + 0x38, frame + 0x3c);
        let cursor = frame + 0x40;
        let first_axis = frame + 0x50;
        let second_axis = frame + 0x90;
        let half: f64 = e.global(HALF_DOUBLE);
        if dimensions == 3 {
            let first_triangle = e.mem.u32(implementation + 0x3c);
            typed_call!(crate::havok::FAMILY, 0x00d7_d220, crate::havok::convex_hulls::start_edge_cursor(e, Ptr::new(cursor), first_triangle, 0); inline);
            while e.mem.u32(cursor) != 0 {
                let triangle = e.mem.u32(cursor);
                let corner = e.mem.u32(cursor + 4);
                let link = e
                    .mem
                    .u32(triangle + corner.wrapping_mul(4).wrapping_add(0x14));
                let plane_index = e.mem.u32(triangle + 0x38);
                let neighbour_index = e.mem.u32((link & 0xffff_fffc).wrapping_add(0x38));
                if plane_index != neighbour_index {
                    let planes = e.mem.u32(implementation + 0x54);
                    let plane_n = load_vec(e, planes.wrapping_add(neighbour_index.wrapping_shl(4)));
                    let direction_vector = load_vec(e, direction.addr());
                    let plane_t = load_vec(e, planes.wrapping_add(plane_index.wrapping_shl(4)));
                    let dot_n = sum3(mul(direction_vector, plane_n));
                    let dot_t = sum3(mul(plane_t, direction_vector));
                    let product = dot_t * dot_n;
                    if product <= 0.0 {
                        let across = cross_yzx(plane_t, plane_n);
                        let first = cross_yzx(direction_vector, across);
                        let length_squared = sum3(mul(first, first));
                        if length_squared != 0.0 {
                            let first = normalise_with_root(e, first, length_squared);
                            let second = cross_yzx(first, direction_vector);
                            store_vec(e, first_axis, first);
                            let length_squared = sum3(mul(second, second));
                            if length_squared != 0.0 {
                                let second = normalise_with_root(e, second, length_squared);
                                store_vec(e, second_axis, second);
                                let width_one = typed_call!(crate::havok::FAMILY, 0x00d7_c610, crate::havok::convex_hulls::directional_width(e,
                                    this,
                                    Ptr::new(first_axis),
                                    Ptr::new(low_one),
                                    Ptr::new(high_one)); inline);
                                let width_two = typed_call!(crate::havok::FAMILY, 0x00d7_c610, crate::havok::convex_hulls::directional_width(e,
                                    this,
                                    Ptr::new(second_axis),
                                    Ptr::new(low_two),
                                    Ptr::new(high_two)); inline);
                                let area = to_float(fld(width_two) * fld(width_one));
                                if fld(area) < fld(best) {
                                    best = area;
                                    axis_one = load_vec(e, first_axis);
                                    extent_one = width_one;
                                    axis_two = load_vec(e, second_axis);
                                    extent_two = width_two;
                                    let sum = (x87_step(fld(e.mem.f32(high_one))) + fld(e.mem.f32(low_one))).value();
                                    centre_one = (x87_step(half) * sum).single();
                                    let sum = (x87_step(fld(e.mem.f32(high_two))) + fld(e.mem.f32(low_two))).value();
                                    centre_two = (x87_step(half) * sum).single();
                                }
                            }
                        }
                    }
                }
                typed_call!(crate::havok::FAMILY, 0x00d7_c970, crate::havok::convex_hulls::next_canonical_edge(e, Ptr::new(cursor)); inline);
            }
        } else if dimensions == 2 && e.mem.i32(implementation + 0x58) > 0 {
            let mut index = 0;
            while index < e.mem.i32(implementation + 0x58) {
                let plane_at = e
                    .mem
                    .u32(implementation + 0x54)
                    .wrapping_add((index as u32) << 4);
                copy_vec(e, plane_at, cursor);
                let direction_vector = load_vec(e, direction.addr());
                let plane = load_vec(e, cursor);
                let across = cross_yzx(direction_vector, plane);
                let length_squared = sum3(mul(across, across));
                if length_squared != 0.0 {
                    let across = normalise_with_root(e, across, length_squared);
                    store_vec(e, first_axis, across);
                    let width_plane = typed_call!(crate::havok::FAMILY, 0x00d7_c610, crate::havok::convex_hulls::directional_width(e,
                        this,
                        Ptr::new(cursor),
                        Ptr::new(low_two),
                        Ptr::new(high_two)); inline);
                    let width_across = typed_call!(crate::havok::FAMILY, 0x00d7_c610, crate::havok::convex_hulls::directional_width(e,
                        this,
                        Ptr::new(first_axis),
                        Ptr::new(low_one),
                        Ptr::new(high_one)); inline);
                    let area = to_float(fld(width_across) * fld(width_plane));
                    if fld(area) < fld(best) {
                        best = area;
                        axis_one = load_vec(e, cursor);
                        extent_one = width_plane;
                        axis_two = load_vec(e, first_axis);
                        extent_two = width_across;
                        let sum = (x87_step(fld(e.mem.f32(high_two))) + fld(e.mem.f32(low_two))).value();
                        centre_one = (x87_step(half) * sum).single();
                        let sum = (x87_step(fld(e.mem.f32(high_one))) + fld(e.mem.f32(low_one))).value();
                        centre_two = (x87_step(half) * sum).single();
                    }
                }
                index += 1;
            }
        }
    });
    let half: f64 = e.global(HALF_DOUBLE);
    let half_one = (x87_step(half) * fld(extent_one)).single();
    let half_two = (x87_step(half) * fld(extent_two)).single();
    let direction_vector = load_vec(e, direction.addr());
    let frame = frame_out.addr();
    let offset = add(
        mul(splat(centre_two), axis_two),
        mul(splat(centre_one), axis_one),
    );
    let offset = sub(offset, mul(splat(direction_vector[3]), direction_vector));
    store_vec(e, frame + 0x30, offset);
    store_vec(e, frame + 0x10, axis_two);
    store_vec(e, frame, axis_one);
    store_vec(e, frame + 0x20, direction_vector);
    let zero = e.mem.f32(ZERO_F32);
    store_vec(e, size_out.addr(), [half_one, half_two, zero, zero]);
    x87_quiet(best)
}

// Typed from 00d7f720
pub fn impl_clone(e: &mut Engine, this: Ptr<HkgpConvexHullImpl>) -> Ptr<HkgpConvexHullImpl> {
    let source = this.addr();
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x1c0u32]).u32();
    let copy = if block == 0 {
        0
    } else {
        {
            let parameters = args![Ptr::<()>::new(block)];
            e.inline_helper()
                .call(0x00d7_f6a0, &parameters)
                .ptr::<HkgpConvexHullImpl>()
        }
        .addr()
    };
    for offset in [0, 4, 8, 0xc] {
        let word = e.mem.u32(source + offset);
        e.mem.set_u32(copy + offset, word);
    }
    for offset in (0xd0..=0x160).step_by(0x10) {
        copy_vec(e, source + offset, copy + offset);
    }
    copy_through_x87(e, copy + 0x1a0, source + 0x1a0);
    copy_through_x87(e, copy + 0x1a4, source + 0x1a4);
    let dimensions = e.mem.u32(source + 0x1a8);
    e.mem.set_u32(copy + 0x1a8, dimensions);
    let stamp = e.mem.u32(source + 0x1ac);
    e.mem.set_u32(copy + 0x1ac, stamp);
    let valid = e.mem.u8(source + 0x1b4);
    e.mem.set_u8(copy + 0x1b4, valid);
    let valid = e.mem.u8(source + 0x1b5);
    e.mem.set_u8(copy + 0x1b5, valid);

    let count = e.mem.i32(source + 0x4c);
    array_reserve_for(e, copy + 0x48, count, 0x40);
    let size = e.mem.i32(copy + 0x4c);
    let mut item = (size as u32)
        .wrapping_shl(6)
        .wrapping_add(e.mem.u32(copy + 0x48));
    for _ in 0..count.wrapping_sub(size).max(0) {
        if item != 0 {
            e.mem.set_u32(item + 0x2c, 0);
            e.mem.set_u32(item + 0x34, 0xffff_ffff);
        }
        item = item.wrapping_add(0x40);
    }
    e.mem.set_i32(copy + 0x4c, count);
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(source + 0x4c) {
        let from = e.mem.u32(source + 0x48).wrapping_add(index << 6);
        let to = e.mem.u32(copy + 0x48).wrapping_add(index << 6);
        copy_vec(e, from + 0x10, to + 0x10);
        for offset in [0x20, 0x24, 0x28] {
            let word = e.mem.u32(from + offset);
            e.mem.set_u32(to + offset, word);
        }
        copy_through_x87(e, to + 0x2c, from + 0x2c);
        for offset in [0x30, 0x34] {
            let word = e.mem.u32(from + offset);
            e.mem.set_u32(to + offset, word);
        }
        index += 1;
    }

    let count = e.mem.i32(source + 0x58);
    array_reserve_for(e, copy + 0x54, count, 0x10);
    e.mem.set_i32(copy + 0x58, count);
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(source + 0x58) {
        let from = e.mem.u32(source + 0x54).wrapping_add(index << 4);
        let to = e.mem.u32(copy + 0x54).wrapping_add(index << 4);
        copy_vec(e, from, to);
        index += 1;
    }
    e.with_stack(0x10, |e, vertex_map| {
        let vertex_map = vertex_map.addr();
        map_start(e, vertex_map);
        let vertex_count = e.mem.u32(source + 0x28);
        if vertex_count != 0 {
            map_reserve(e, vertex_map, vertex_count);
            let mut vertex = list_last(e, e.mem.u32(source + 0x24));
            while vertex != 0 {
                let new_vertex = typed_call!(crate::havok::FAMILY, 0x00d7_ef20, crate::havok::convex_hulls::allocate_vertex_copy(e, Ptr::new(copy + 0x18), Ptr::new(vertex)); inline);
                let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
                let allocator = e.mem.u32(router + 0x10);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1870, crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(e,crate::word_as(vertex_map),crate::word_as(allocator),crate::word_as(vertex),crate::word_as(new_vertex)));
                vertex = e.mem.u32(vertex + 4);
            }
        }
        if e.mem.u32(source + 0x40) != 0 {
            e.with_stack(0x10, |e, edge_map| {
                let edge_map = edge_map.addr();
                map_start(e, edge_map);
                let triangle_count = e.mem.u32(source + 0x40);
                map_reserve(e, edge_map, triangle_count);
                let mut triangle = list_last(e, e.mem.u32(source + 0x3c));
                while triangle != 0 {
                    let new_triangle = typed_call!(crate::havok::FAMILY, 0x00d7_efc0, crate::havok::convex_hulls::allocate_triangle_copy(e, Ptr::new(copy + 0x30), Ptr::new(triangle)); inline);
                    for corner in 0..3u32 {
                        let old_vertex = e.mem.u32(new_triangle + 8 + 4 * corner);
                        let mapped = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(vertex_map),crate::word_as(old_vertex),crate::word_as(0u32)); registers vertex_map, old_vertex, 0u32)
                            .u32();
                        e.mem.set_u32(new_triangle + 8 + 4 * corner, mapped);
                    }
                    let source_offset = triangle.wrapping_sub(new_triangle);
                    for corner in 0..3u32 {
                        let link_at = new_triangle + 0x14 + 4 * corner;
                        let link = e.mem.u32(link_at);
                        let key = (link & 3).wrapping_add(link & 0xffff_fffc);
                        let found = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(edge_map),crate::word_as(key),crate::word_as(0u32)); registers edge_map, key, 0u32)
                            .u32();
                        let tag = found & 3;
                        let neighbour = found & 0xffff_fffc;
                        let new_edge = new_triangle.wrapping_add(corner);
                        if neighbour != 0 {
                            let key = (e.mem.u32(link_at) & 3)
                                .wrapping_add(e.mem.u32(link_at) & 0xffff_fffc);
                            engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1fb0, crate::havok::operations::hkmap_query_m_hash_mod(e, crate::word_as(edge_map), crate::word_as(key)));
                            e.mem.set_u32(link_at, tag.wrapping_add(neighbour));
                            e.mem.set_u32(neighbour + 0x14 + 4 * tag, new_edge);
                        } else {
                            let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
                            let allocator = e.mem.u32(router + 0x10);
                            let key = source_offset.wrapping_add(new_edge);
                            engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1870, crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(e,crate::word_as(edge_map),crate::word_as(allocator),crate::word_as(key),crate::word_as(new_edge)));
                        }
                    }
                    triangle = e.mem.u32(triangle + 4);
                }
                map_finish(e, edge_map);
            });
        }
        map_finish(e, vertex_map);
    });
    Ptr::new(copy)
}

// Typed from 00d7fb80
pub fn impl_flush_pending(e: &mut Engine, this: Ptr<HkgpConvexHullImpl>) -> bool {
    let implementation = this.addr();
    let count = e.mem.i32(implementation + 0x4c);
    if count < 4 {
        report_text(
            e,
            MESSAGE_INTERNAL_ERROR,
            3,
            0x642c_f968,
            REPORT_FILE,
            0x2f4,
            Some(0x00d7_fbfb),
        );
    }
    copy_vec(e, ZERO_VECTOR_GLOBAL, implementation + 0xe0);

    e.with_stack(0x80, |e, scratch| {
        let scratch = scratch.addr();
        let (template, edge, horizon) = (scratch, scratch + 0x50, scratch + 0x58);
        let item = |e: &Engine, index: i32| -> u32 {
            e.mem
                .u32(implementation + 0x48)
                .wrapping_add((index as u32) << 6)
        };
        let mut found = false;
        'search: for i in 0..count {
            let point_i = grid_coordinates(e, item(e, i));
            for j in (i + 1)..count {
                let point_j = grid_coordinates(e, item(e, j));
                for k in (j + 1)..count {
                    let point_k = grid_coordinates(e, item(e, k));
                    let normal = integer_normal(point_i, point_j, point_k);
                    if normal == [0, 0, 0] {
                        continue;
                    }
                    let mut constant = 0i64;
                    for axis in 0..3 {
                        constant =
                            constant.wrapping_add(product_64(e, point_i[axis], normal[axis]));
                    }
                    constant = constant.wrapping_neg();
                    if e.mem.u8(implementation) != 0 {
                        let zero = e.mem.f32(ZERO_VECTOR);
                        let p_i = grid_from_integers(e, implementation, point_i);
                        let p_j = grid_from_integers(e, implementation, point_j);
                        let p_k = grid_from_integers(e, implementation, point_k);
                        let across = cross_yzx(sub(p_j, p_i), sub(p_k, p_i));
                        let length_squared = sum3(mul(across, across));
                        let inverse = inverse_length(e, length_squared);
                        let unit = mul(splat(inverse), across);
                        let offset = x87_quiet(zero - sum3(mul(unit, p_i)));
                        let plane = [unit[0], unit[1], unit[2], offset];
                        let new_length = sum3(mul(plane, plane));
                        let current = load_vec(e, implementation + 0xe0);
                        let current_length = sum3(mul(current, current));
                        if fld(current_length) < fld(new_length) {
                            store_vec(e, implementation + 0xe0, plane);
                        }
                    }
                    for l in (k + 1)..count {
                        let point_l = grid_coordinates(e, item(e, l));
                        let mut sum = 0i64;
                        for axis in 0..3 {
                            sum = sum.wrapping_add(product_64(e, point_l[axis], normal[axis]));
                        }
                        sum = sum.wrapping_add(constant);
                        if sum == 0 {
                            continue;
                        }
                        let vertex_i =
                            new_vertex_from_item(e, implementation, template, item(e, i));
                        let vertex_j =
                            new_vertex_from_item(e, implementation, template, item(e, j));
                        let vertex_k =
                            new_vertex_from_item(e, implementation, template, item(e, k));
                        let vertex_l =
                            new_vertex_from_item(e, implementation, template, item(e, l));
                        let (a, b) = if sum > 0 {
                            (vertex_j, vertex_i)
                        } else {
                            (vertex_i, vertex_j)
                        };
                        let first = new_triangle(e, implementation, template);
                        let second = new_triangle(e, implementation, template);
                        let third = new_triangle(e, implementation, template);
                        let fourth = new_triangle(e, implementation, template);
                        init_triangle(e, first, [a, b, vertex_k]);
                        init_triangle(e, second, [a, vertex_l, b]);
                        init_triangle(e, third, [a, vertex_k, vertex_l]);
                        init_triangle(e, fourth, [b, vertex_l, vertex_k]);
                        e.mem.set_u32(first + 0x14, second + 2);
                        e.mem.set_u32(second + 0x1c, first);
                        e.mem.set_u32(first + 0x18, fourth + 2);
                        e.mem.set_u32(fourth + 0x1c, first + 1);
                        e.mem.set_u32(first + 0x1c, third);
                        e.mem.set_u32(third + 0x14, first + 2);
                        e.mem.set_u32(second + 0x14, third + 2);
                        e.mem.set_u32(third + 0x1c, second);
                        e.mem.set_u32(third + 0x18, fourth + 1);
                        e.mem.set_u32(fourth + 0x18, third + 1);
                        e.mem.set_u32(fourth + 0x14, second + 1);
                        e.mem.set_u32(second + 0x18, fourth);
                        remove_pending_item(e, implementation, l);
                        remove_pending_item(e, implementation, k);
                        remove_pending_item(e, implementation, j);
                        remove_pending_item(e, implementation, i);
                        found = true;
                        break 'search;
                    }
                }
            }
        }
        if !found {
            return false;
        }
        while e.mem.i32(implementation + 0x4c) > 0 {
            let remaining = e.mem.i32(implementation + 0x4c);
            let last = e
                .mem
                .u32(implementation + 0x48)
                .wrapping_add(((remaining - 1) as u32) << 6);
            let mut triangle = e.mem.u32(implementation + 0x3c);
            let point = grid_coordinates(e, last);
            while triangle != 0 {
                let mut sum = 0i64;
                for axis in [1usize, 2, 0] {
                    let normal = e.mem.i32(triangle + 0x20 + 4 * crate::crt::small(axis));
                    sum = sum.wrapping_add(product_64(e, normal, point[axis]));
                }
                let constant = i64::from(e.mem.u32(triangle + 0x30))
                    | (i64::from(e.mem.i32(triangle + 0x34)) << 32);
                sum = sum.wrapping_add(constant);
                if sum > 0 {
                    let vertex = new_vertex_from_item(e, implementation, template, last);
                    e.mem.set_u32(edge, triangle);
                    e.mem.set_u32(edge + 4, 0);
                    e.mem.set_u32(horizon, 0);
                    e.mem.set_u32(horizon + 4, 0);
                    let stamp = e.mem.u32(implementation + 0x1ac);
                    e.mem.set_u32(implementation + 0x1ac, stamp.wrapping_add(1));
                    typed_call!(crate::havok::FAMILY, 0x00d7_c3e0, crate::havok::convex_hulls::impl_clear_horizon(e,
                        this,
                        Ptr::new(vertex),
                        Ptr::new(edge),
                        Ptr::new(horizon)); inline);
                    let mut around = e.mem.u32(horizon);
                    let mut corner = e.mem.u32(horizon + 4);
                    while e.mem.u32(around + 0x14 + 4 * corner) & 0xffff_fffc != 0 {
                        corner = (9u32 >> ((corner * 2) & 0x1f)) & 3;
                        e.mem.set_u32(horizon + 4, corner);
                    }
                    let start = around.wrapping_add(corner);
                    let mut previous = 0u32;
                    let mut first_new = 0u32;
                    loop {
                        corner = (9u32 >> ((corner * 2) & 0x1f)) & 3;
                        while e.mem.u32(around + 0x14 + 4 * corner) & 0xffff_fffc != 0 {
                            let link = e.mem.u32(around + 0x14 + 4 * corner);
                            around = link & 0xffff_fffc;
                            corner = (9u32 >> (((link & 3) * 2) & 0x1f)) & 3;
                        }
                        e.mem.set_u32(horizon, around);
                        e.mem.set_u32(horizon + 4, corner);
                        let closing = around.wrapping_add(corner) == start;
                        let created = new_triangle(e, implementation, template);
                        let near = e.mem.u32(around + 8 + 4 * corner);
                        let next = (9u32 >> ((corner * 2) & 0x1f)) & 3;
                        let far = e.mem.u32(around + 8 + 4 * next);
                        init_triangle(e, created, [vertex, far, near]);
                        e.mem.set_u32(around + 0x14 + 4 * corner, created + 1);
                        e.mem.set_u32(created + 0x18, around.wrapping_add(corner));
                        if closing {
                            e.mem.set_u32(previous + 0x14, created + 2);
                            e.mem.set_u32(created + 0x1c, previous);
                            e.mem.set_u32(created + 0x14, first_new.wrapping_add(2));
                            if first_new != 0 {
                                e.mem.set_u32(first_new + 0x1c, created);
                            }
                            break;
                        }
                        if previous != 0 {
                            e.mem.set_u32(previous + 0x14, created + 2);
                            e.mem.set_u32(created + 0x1c, previous);
                        } else {
                            first_new = created;
                        }
                        previous = created;
                    }
                    break;
                }
                triangle = e.mem.u32(triangle);
            }
            let remaining = e.mem.i32(implementation + 0x4c).wrapping_sub(1);
            e.mem.set_i32(implementation + 0x4c, remaining);
        }
        let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(implementation + 0x50);
        e.mem.set_u32(implementation + 0x4c, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(implementation + 0x48);
            e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) << 6]);
        }
        e.mem.set_u32(implementation + 0x48, 0);
        e.mem.set_u32(implementation + 0x50, 0x8000_0000);
        true
    })
}

// Typed from 00d81340
pub fn impl_get_oriented_rectangle(
    e: &mut Engine,
    this: Ptr<HkgpConvexHullImpl>,
    size_out: Ptr,
    frame_out: Ptr,
) {
    let implementation = this.addr();
    if e.mem.i32(implementation + 0x1a8) < 3 {
        typed_call!(crate::havok::FAMILY, 0x00d7_f090, crate::havok::convex_hulls::smallest_rectangle(e,
            this,
            Ptr::new(implementation + 0xe0),
            size_out,
            frame_out); inline);
        return;
    }
    assert_indices(e, this, 0x00d8_13ec);
    let start = x87_quiet(e.mem.f32(SEARCH_START_NEAREST));
    let mut best_width = start;
    let mut best_volume = start;

    e.with_stack(0x100, |e, scratch| {
        let scratch = scratch.addr();
        let (low, high) = (scratch + 0x18, scratch + 0x1c);
        let (sizes, frame) = (scratch + 0x30, scratch + 0x40);
        let mut index = 0u32;
        while (index as i32) < e.mem.i32(implementation + 0x58) {
            let plane = e.mem.u32(implementation + 0x54).wrapping_add(index << 4);
            let width = typed_call!(crate::havok::FAMILY, 0x00d7_c610, crate::havok::convex_hulls::directional_width(e, this, Ptr::new(plane), Ptr::new(low), Ptr::new(high)); inline);
            if fld(width) < fld(best_width) {
                let plane = e.mem.u32(implementation + 0x54).wrapping_add(index << 4);
                let product =
                    typed_call!(crate::havok::FAMILY, 0x00d7_f090, crate::havok::convex_hulls::smallest_rectangle(e, this, Ptr::new(plane), Ptr::new(sizes), Ptr::new(frame)); inline);
                let volume = ((x87_step(fld(e.mem.f32(high))) - fld(e.mem.f32(low))) * fld(product)).single();
                if fld(volume) < fld(best_volume) {
                    best_width = width;
                    copy_vec(e, sizes, size_out.addr());
                    best_volume = volume;
                    e.mem.set_f32(size_out.addr() + 8, width);
                    for offset in [0u32, 0x10, 0x20, 0x30] {
                        copy_vec(e, frame + offset, frame_out.addr() + offset);
                    }
                }
            }
            index += 1;
        }
    });
    let half: f64 = e.global(HALF_DOUBLE);
    let third = (x87_step(fld(e.mem.f32(size_out.addr() + 8))) * half).single();
    e.mem.set_f32(size_out.addr() + 8, third);
    let negated = -x87_quiet(e.mem.f32(size_out.addr() + 8));
    let axis = load_vec(e, frame_out.addr() + 0x20);
    let origin = load_vec(e, frame_out.addr() + 0x30);
    store_vec(
        e,
        frame_out.addr() + 0x30,
        add(mul(splat(negated), axis), origin),
    );
}

// Typed from 00d81510
pub fn impl_build(
    e: &mut Engine,
    this: Ptr<HkgpConvexHullImpl>,
    points: Ptr,
    count: i32,
    keep_normal: u32,
    grid_source: u32,
) -> i32 {
    let implementation = this.addr();
    let points = points.addr();
    if count != 0 && points & 0xf != 0 {
        return e.with_stack(0x10, |e, array| {
            let array = array.addr();
            e.mem.set_u32(array, 0);
            e.mem.set_u32(array + 4, 0);
            e.mem.set_u32(array + 8, 0x8000_0000);
            array_reserve_for(e, array, count, 0x10);
            e.mem.set_i32(array + 4, count);
            for index in 0..count.max(0) as u32 {
                let words = load_bits(e, points + (index << 4));
                let at = e.mem.u32(array).wrapping_add(index << 4);
                store_bits_at(e, at, words);
            }
            let data = e.mem.u32(array);
            let result = typed_call!(crate::havok::FAMILY, 0x00d8_1510, crate::havok::convex_hulls::impl_build(e,
                this,
                Ptr::new(data),
                count,
                keep_normal,
                grid_source); inline);
            release_array(e, array, 0x10, 0x10);
            result
        });
    }
    typed_call!(crate::havok::FAMILY, 0x00d7_ac40, crate::havok::convex_hulls::impl_reset(e, this, crate::word_as::<u8>(keep_normal)); inline);
    if count > 0 {
        let zero = e.mem.f32(ZERO_F32);
        let one = e.mem.f32(ONE_FLOAT);
        if grid_source != 0 {
            for offset in [0xf0u32, 0x100, 0x110] {
                copy_vec(e, grid_source + offset, implementation + offset);
            }
        } else if e.mem.u8(implementation + 0xc) != 0 {
            store_vec(e, implementation + 0xf0, [zero; 4]);
            store_vec(e, implementation + 0x100, [one, one, one, zero]);
            store_vec(e, implementation + 0x110, [one, one, one, zero]);
        } else {
            build_domain_grid(e, implementation, points, count);
        }
        let dimensions = if count - 1 < 3 { count - 1 } else { 3 };
        e.mem.set_i32(implementation + 0x1a8, dimensions);
        copy_vec(e, ZERO_VECTOR_GLOBAL, implementation + 0xd0);
        if crate::word_as::<u8>(keep_normal) != 0 {
            e.mem.set_u32(implementation + 0x1a8, 2);
        } else {
            copy_vec(e, ZERO_VECTOR_GLOBAL, implementation + 0xe0);
            if count > 1 {
                let edge = sub(load_vec(e, points + 0x10), load_vec(e, points));
                store_vec(e, implementation + 0xd0, edge);
            }
            if count > 2 {
                build_find_normal(e, implementation, points, count);
            }
        }
        e.mem.set_u32(implementation + 0x4c, 0);
        array_reserve_for(e, implementation + 0x48, count, 0x40);
        let old_size = e.mem.i32(implementation + 0x4c);
        initialise_new_items(e, implementation + 0x48, old_size, count);
        e.mem.set_i32(implementation + 0x4c, count);
        build_store_items(e, implementation, points, count);
        if crate::word_as::<u8>(keep_normal) == 0 && e.mem.u8(implementation + 0xb) != 0 {
            let item_count = e.mem.i32(implementation + 0x4c);
            if item_count > 1 {
                let data = e.mem.u32(implementation + 0x48);
                let extra = ((count as u32) << 6) & 0xffff_ff00;
                {
                    let parameters = args![data, 0, item_count - 1, extra];
                    e.inline_helper().call(0x00d7_af90, &parameters);
                };
            }
        }
        let template = e.mem.alloc(0x40);
        loop {
            let dimensions = e.mem.u32(implementation + 0x1a8);
            match dimensions {
                0 => {
                    let item = e.mem.u32(implementation + 0x48);
                    new_vertex_from_item(e, implementation, template, item);
                    break;
                }
                1 => {
                    let direction = load_vec(e, implementation + 0xd0);
                    let item_at = |e: &Engine, index: i32| {
                        e.mem
                            .u32(implementation + 0x48)
                            .wrapping_add((index as u32) << 6)
                    };
                    let projection =
                        |e: &Engine, item: u32| sum3(mul(load_vec(e, item + 0x10), direction));
                    let (mut least, mut greatest) = (0i32, 0i32);
                    for index in 1..count {
                        let current = projection(e, item_at(e, index));
                        if fld(projection(e, item_at(e, least))) > fld(current) {
                            least = index;
                        }
                        if fld(projection(e, item_at(e, greatest))) < fld(current) {
                            greatest = index;
                        }
                    }
                    let (first, second) = (item_at(e, least), item_at(e, greatest));
                    let same = e.mem.i32(first + 0x20) == e.mem.i32(second + 0x20)
                        && e.mem.i32(first + 0x24) == e.mem.i32(second + 0x24);
                    if same {
                        e.mem.set_u32(implementation + 0x1a8, 0);
                        continue;
                    }
                    new_vertex_from_item(e, implementation, template, first);
                    new_vertex_from_item(e, implementation, template, second);
                    break;
                }
                2 => {
                    if build_planar_hull(e, implementation, count) {
                        continue;
                    }
                    break;
                }
                3 => {
                    if typed_call!(crate::havok::FAMILY, 0x00d7_fb80, crate::havok::convex_hulls::impl_flush_pending(e, this); inline)
                    {
                        break;
                    }
                    if e.mem.u8(implementation) != 0 {
                        e.mem.set_u32(implementation + 0x1a8, 2);
                        continue;
                    }
                    e.mem.set_u32(implementation + 0x1a8, 0xffff_ffff);
                    break;
                }
                _ => break,
            }
        }
        e.mem.free(template);
    }
    if e.mem.u32(implementation + 0x1a8) != 0xffff_ffff {
        if e.mem.u8(implementation + 9) != 0 {
            typed_call!(crate::havok::FAMILY, 0x00d7_d2a0, crate::havok::convex_hulls::impl_build_indices(e, this); inline);
        }
        if e.mem.u8(implementation + 0xa) != 0 {
            typed_call!(crate::havok::FAMILY, 0x00d7_b600, crate::havok::convex_hulls::impl_build_mass_properties(e, this); inline);
        }
    }
    e.mem.i32(implementation + 0x1a8)
}

// Typed from 00d827b0
pub fn impl_ensure_containment(e: &mut Engine, this: Ptr<HkgpConvexHullImpl>, points: Ptr) {
    let implementation = this.addr();
    let indices_valid = e.mem.u8(implementation + 0x1b5);
    let mass_valid = e.mem.u8(implementation + 0x1b4);
    let limit = e.mem.i32(points.addr() + 4).wrapping_add(0x40);

    e.with_stack(0x100, |e, frame| {
        let frame = frame.addr();
        let (zero_vector, plane, matrix, saved, negated) = (
            frame + 0x10,
            frame + 0x30,
            frame + 0x50,
            frame + 0xa0,
            frame + 0x90,
        );
        for word in 0..16 {
            let value = e.mem.u32(CONTAINMENT_MATRIX + 4 * word);
            e.mem.set_u32(matrix + 4 * word, value);
        }
        let mut changed = false;
        let mut round = 0;
        while round < limit {
            let distance = typed_call!(crate::havok::FAMILY, 0x00d7_a810, crate::havok::convex_hulls::furthest_triangle_plane(e, this, points, Ptr::new(matrix), Ptr::new(plane)); inline);
            if !(fld(distance) > e.global::<f64>(CONTAINMENT_DISTANCE_LIMIT)) {
                break;
            }
            let mask = load_bits(e, SIGN_MASK);
            let plane_bits = load_bits(e, plane);
            let flipped: [u32; 4] = std::array::from_fn(|lane| mask[lane] ^ plane_bits[lane]);
            for word in 0..4 {
                let value = e.mem.u32(ZERO_VECTOR_GLOBAL + 4 * word);
                e.mem.set_u32(zero_vector + 4 * word, value);
            }
            store_bits_at(e, negated, flipped);
            typed_call!(crate::havok::FAMILY, 0x00d7_a0b0, crate::havok::convex_hulls::extreme_transformed_vertex(e,
                this,
                Ptr::new(matrix),
                Ptr::new(negated),
                Ptr::new(zero_vector)); inline);
            let plane_w = fld(e.mem.f32(plane + 0xc));
            let dot = sum3(mul(load_vec(e, zero_vector), load_vec(e, plane)));
            let offset = to_float(-(plane_w + fld(dot)));
            let squared = (x87_step(fld(offset)) * fld(offset)).value();
            if !(squared > e.global::<f64>(CONTAINMENT_OFFSET_LIMIT)) {
                break;
            }
            e.mem.set_f32(plane + 0xc, to_float(-fld(dot)));
            for word in 0..16 {
                let value = e.mem.u32(matrix + 4 * word);
                e.mem.set_u32(saved + 4 * word, value);
            }
            let scale = ((x87_step(fld(offset)) + fld(distance)) / fld(offset)).single();
            typed_call!(crate::havok::FAMILY, 0x00d7_4c70, crate::havok::convex_hulls::direction_scale_matrix(e, Ptr::new(plane), scale, Ptr::new(matrix)); inline);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00de_8e50, crate::havok::geometry_vectors::update(e, crate::word_as(matrix), crate::word_as(saved)));
            round += 1;
            changed = true;
        }
        if !changed {
            return;
        }
        e.with_stack(0x10, |e, array| {
            let array = array.addr();
            e.mem.set_u32(array, 0);
            e.mem.set_u32(array + 4, 0);
            e.mem.set_u32(array + 8, 0x8000_0000);
            let count = e.mem.i32(implementation + 0x28);
            let old_size = array_append(e, array, count, 0x10);
            let data = e.mem.u32(array);
            let mut destination = (old_size as u32).wrapping_shl(4).wrapping_add(data);
            let mut node = e.mem.u32(implementation + 0x24);
            while node != 0 {
                copy_vec(e, node + 0x10, destination);
                destination = destination.wrapping_add(0x10);
                node = e.mem.u32(node);
            }
            let size = e.mem.i32(array + 4);
            let (row0, row1) = (load_vec(e, matrix), load_vec(e, matrix + 0x10));
            let (row2, row3) = (load_vec(e, matrix + 0x20), load_vec(e, matrix + 0x30));
            let mut index = 0u32;
            while (index as i32) < size {
                let at = data.wrapping_add(index << 4);
                let vertex = load_vec(e, at);
                let sum = add(mul(splat(vertex[1]), row1), mul(splat(vertex[0]), row0));
                let sum = add(sum, mul(splat(vertex[2]), row2));
                store_vec(e, at, add(sum, row3));
                index += 1;
            }
            typed_call!(crate::havok::FAMILY, 0x00d8_1510, crate::havok::convex_hulls::impl_build(e, this, Ptr::new(data), size, 0, 0); inline);
            if indices_valid != 0 {
                typed_call!(crate::havok::FAMILY, 0x00d7_d2a0, crate::havok::convex_hulls::impl_build_indices(e, this); inline);
            }
            if mass_valid != 0 {
                typed_call!(crate::havok::FAMILY, 0x00d7_b600, crate::havok::convex_hulls::impl_build_mass_properties(e, this); inline);
            }
            release_array(e, array, 0x10, 0x10);
        });
    });
}

// Typed from 00d82ad0
pub fn impl_decimate_vertices(
    e: &mut Engine,
    this: Ptr<HkgpConvexHullImpl>,
    target: i32,
    contain: u32,
) -> bool {
    let implementation = this.addr();
    let target = target.max(4);
    if e.mem.i32(implementation + 0x28) <= target {
        return true;
    }
    let indices_valid = e.mem.u8(implementation + 0x1b5);
    let mass_valid = e.mem.u8(implementation + 0x1b4);
    e.with_stack(0x80, |e, frame| {
        let frame = frame.addr();


        let (saved, weights, scratch) = (frame, frame + 0x10, frame + 0x20);
        for array in [saved, weights] {
            e.mem.set_u32(array, 0);
            e.mem.set_u32(array + 4, 0);
            e.mem.set_u32(array + 8, 0x8000_0000);
        }
        if e.mem.i32(implementation + 0x1a8) != 3 {
            e.with_stack(0x20, |e, builder| {
                e.with_stack(0x200, |e, buffer| {
                    let (builder, buffer) = (builder.addr(), buffer.addr());
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1600, crate::havok::methods::hk_err_stream_construct(e, crate::word_as(builder), crate::word_as(buffer), 0x200u32));
                    let text = engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_01c0, crate::havok::operations::hkostream_query_offset(e, crate::word_as(builder), crate::word_as(MESSAGE_INVALID_DIMENSION))).addr();
                    let text = e
                        .call(REPORT_BUILDER_SIGNED_NUMBER, &args![text, 3u32])
                        .u32();
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_01c0, crate::havok::operations::hkostream_query_offset(e, crate::word_as(text), crate::word_as(MESSAGE_REQUIRED)));
                    let sink = e.global::<u32>(REPORT_SINK);
                    let answer = e
                        .vcall(
                            sink,
                            0xc,
                            &args![3u32, 0x79f9_d888u32, buffer, REPORT_FILE, 0x154u32],
                        )
                        .u32();
                    if answer != 0 {
                        panic!("INT3 at 00d82b9d (assertion break)");
                    }
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_00e0, crate::havok::methods::hk_ostream_destruct(e, crate::word_as(builder)));
                });
            });
        }
        if crate::word_as::<u8>(contain) != 0 {
            let count = e.mem.i32(implementation + 0x28);
            let old_size = array_append(e, saved, count, 0x10);
            let mut destination = (old_size as u32)
                .wrapping_shl(4)
                .wrapping_add(e.mem.u32(saved));
            let mut vertex = e.mem.u32(implementation + 0x24);
            while vertex != 0 {
                copy_vec(e, vertex + 0x10, destination);
                destination = destination.wrapping_add(0x10);
                vertex = e.mem.u32(vertex);
            }
        }

        let count = e.mem.i32(implementation + 0x28);
        let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let capacity = (e.mem.u32(weights + 8) & 0x3fff_ffff) as i32;
        if capacity < count {
            let allocator = e.mem.u32(router + 0x10);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_08c0, crate::havok::world::reserve(e, crate::word_as(allocator), crate::word_as(weights), crate::word_as(count), crate::word_as(0xcu32)));
        }
        let release_all = |e: &mut Engine| {
            release_array(e, weights, 0xc, 0x10);
            e.mem.set_u32(weights, 0);
            e.mem.set_u32(weights + 8, 0x8000_0000);
            release_array(e, saved, 0x10, 0x10);
        };
        while e.mem.i32(implementation + 0x28) > target {
            let mut vertex = e.mem.u32(implementation + 0x24);
            e.mem.set_u32(weights + 4, 0);
            while vertex != 0 {
                e.mem.set_u32(vertex + 0x2c, 0);
                vertex = e.mem.u32(vertex);
            }
            let mut triangle = e.mem.u32(implementation + 0x3c);
            while triangle != 0 {
                for corner in 0..3u32 {
                    let vertex = e.mem.u32(triangle + 8 + 4 * corner);
                    if e.mem.f32(vertex + 0x2c) == 0.0 {
                        let sum = fan_determinant_sum(e, implementation, scratch, triangle, corner);
                        let slot = array_take_slot(e, weights, 0xc, 0x10);
                        e.mem.set_f32(slot + 8, sum);
                        e.mem.set_u32(slot, triangle);
                        e.mem.set_u32(slot + 4, corner);
                        e.mem.set_u32(vertex + 0x2c, 0x3f80_0000);
                    }
                }
                triangle = e.mem.u32(triangle);
            }
            let mut vertex = e.mem.u32(implementation + 0x24);
            while vertex != 0 {
                e.mem.set_u32(vertex + 0x2c, 0);
                vertex = e.mem.u32(vertex);
            }
            let size = e.mem.i32(weights + 4);
            if size > 1 {
                let data = e.mem.u32(weights);
                {let parameters=args![data, 0, size - 1, 0]; e.inline_helper().call(0x00d7_b160,&parameters);};
            }
            let removals = e.mem.i32(implementation + 0x28).wrapping_sub(target);
            let mut taken = 0i32;
            while taken < removals {
                let record = e.mem.u32(weights).wrapping_add(12 * taken as u32);
                let triangle = e.mem.u32(record);
                let corner = e.mem.u32(record + 4);
                if mark_fan(e, triangle, corner) {
                    break;
                }
                taken += 1;
            }
            for index in 0..taken {
                let record = e.mem.u32(weights).wrapping_add(12 * index as u32);
                let triangle = e.mem.u32(record);
                let corner = e.mem.u32(record + 4);
                let vertex = e.mem.u32(triangle + 8 + 4 * corner);
                let next = e.mem.u32(vertex);
                let previous = e.mem.u32(vertex + 4);
                if next != 0 {
                    e.mem.set_u32(next + 4, previous);
                }
                if previous != 0 {
                    e.mem.set_u32(previous, next);
                } else {
                    e.mem.set_u32(implementation + 0x24, next);
                }
                let remaining = e.mem.u32(implementation + 0x28).wrapping_sub(1);
                e.mem.set_u32(implementation + 0x28, remaining);
                {let parameters=args![Ptr::<()>::new(implementation + 0x18),
                    vertex]; e.inline_helper().call(0x00d7_adb0,&parameters);};
            }
            let status = e.with_stack(0x10, |e, positions| {
                let positions = positions.addr();
                e.mem.set_u32(positions, 0);
                e.mem.set_u32(positions + 4, 0);
                e.mem.set_u32(positions + 8, 0x8000_0000);
                let count = e.mem.i32(implementation + 0x28);
                let old_size = array_append(e, positions, count, 0x10);
                let mut destination = (old_size as u32)
                    .wrapping_shl(4)
                    .wrapping_add(e.mem.u32(positions));
                let mut vertex = e.mem.u32(implementation + 0x24);
                while vertex != 0 {
                    copy_vec(e, vertex + 0x10, destination);
                    destination = destination.wrapping_add(0x10);
                    vertex = e.mem.u32(vertex);
                }
                let data = e.mem.u32(positions);
                let size = e.mem.i32(positions + 4);
                let result = typed_call!(crate::havok::FAMILY, 0x00d8_1510, crate::havok::convex_hulls::impl_build(e, this, Ptr::new(data), size, 0, 0); inline);
                if result != -1 {
                    e.mem.set_u32(positions + 4, 0);
                }
                release_array(e, positions, 0x10, 0x10);
                e.mem.set_u32(positions, 0);
                e.mem.set_u32(positions + 8, 0x8000_0000);
                result
            });
            if status == -1 {
                release_all(e);
                return false;
            }
        }
        if crate::word_as::<u8>(contain) != 0 {
            typed_call!(crate::havok::FAMILY, 0x00d8_27b0, crate::havok::convex_hulls::impl_ensure_containment(e, this, Ptr::new(saved)); inline);
        }
        if indices_valid != 0 {
            typed_call!(crate::havok::FAMILY, 0x00d7_d2a0, crate::havok::convex_hulls::impl_build_indices(e, this); inline);
        }
        if mass_valid != 0 {
            typed_call!(crate::havok::FAMILY, 0x00d7_b600, crate::havok::convex_hulls::impl_build_mass_properties(e, this); inline);
        }
        release_all(e);
        true
    })
}

// Typed from 00d83430
pub fn impl_split_by_plane(
    e: &mut Engine,
    this: Ptr<HkgpConvexHullImpl>,
    plane: u32,
    first_out: u32,
    second_out: u32,
    tolerance: f32,
) -> u32 {
    let implementation = this.addr();
    if first_out != 0 {
        e.mem.set_u32(first_out, 0);
    }
    if second_out != 0 {
        e.mem.set_u32(second_out, 0);
    }
    match e.mem.i32(implementation + 0x1a8) {
        2 => split_polygon(e, implementation, plane, first_out, second_out, tolerance),
        3 => split_solid(e, this, plane, first_out, second_out, tolerance),
        _ => {
            report_text(
                e,
                MESSAGE_SPLIT_UNSUPPORTED,
                3,
                0x3a86_e3ef,
                REPORT_FILE,
                0x854,
                Some(0x00d8_34b7),
            );
            4
        }
    }
}

// Typed from 00d83f30
pub fn impl_simplify(e: &mut Engine, this: Ptr<HkgpConvexHullImpl>, parameters: Ptr) {
    let implementation = this.addr();
    let parameters = parameters.addr();
    let mass_valid = e.mem.u8(implementation + 0x1b4);
    let indices_valid = e.mem.u8(implementation + 0x1b5);
    let mut changed = e.mem.u8(parameters + 0x11) != 0;
    let dimensions = e.mem.i32(implementation + 0x1a8);
    if dimensions >= 0 {
        if dimensions < 3 {
            return;
        }
        if dimensions == 3 {
            let target = e.mem.i32(parameters);
            if target >= 4 {
                let before = e.mem.u32(implementation + 0x28);
                let contain = u32::from(e.mem.u8(parameters + 4) != 0);
                typed_call!(crate::havok::FAMILY, 0x00d8_2ad0, crate::havok::convex_hulls::impl_decimate_vertices(e, this, target, contain); inline);
                changed = e.mem.u32(implementation + 0x28) != before;
            }
            let tolerance = e.mem.f32(parameters + 8);
            if 0.0 < fld(tolerance) {
                let limit = to_float(fld(tolerance) + fld(tolerance));
                loop {
                    let mut best_area = limit;
                    let mut best = 0u32;
                    let mut triangle = e.mem.u32(implementation + 0x3c);
                    while triangle != 0 {
                        let positions = [0u32, 1, 2].map(|corner| {
                            let vertex = e.mem.u32(triangle + 8 + 4 * corner);
                            load_vec(e, vertex + 0x10)
                        });
                        let across = cross_yzx(
                            sub(positions[1], positions[0]),
                            sub(positions[2], positions[0]),
                        );
                        let area = sum3(mul(across, across)).sqrt();
                        if fld(area) < fld(best_area) {
                            best_area = area;
                            best = triangle;
                        }
                        triangle = e.mem.u32(triangle);
                    }
                    if best == 0 {
                        break;
                    }
                    let vertices = [0u32, 1, 2].map(|corner| e.mem.u32(best + 8 + 4 * corner));
                    let mut longest = vertex_distance_squared(e, vertices[0], vertices[1]);
                    let mut longest_edge = 0usize;
                    for edge in 1..3usize {
                        let other = vertices[(edge + 1) % 3];
                        let length = vertex_distance_squared(e, vertices[edge], other);
                        if fld(longest) < fld(length) {
                            longest = length;
                            longest_edge = edge;
                        }
                    }
                    let opposite = match longest_edge {
                        0 => vertices[2],
                        1 => vertices[0],
                        _ => vertices[1],
                    };
                    e.mem.set_u32(opposite + 0x34, 0xffff_ffff);
                    e.with_stack(0x10, |e, positions| {
                        let positions = positions.addr();
                        reset_array_header(e, positions);
                        let count = e.mem.i32(implementation + 0x28);
                        array_reserve_for(e, positions, count, 0x10);
                        let mut vertex = e.mem.u32(implementation + 0x24);
                        while vertex != 0 {
                            if e.mem.u32(vertex + 0x34) != 0xffff_ffff {
                                let slot = array_take_slot(e, positions, 0x10, 0x10);
                                copy_vec(e, vertex + 0x10, slot);
                            }
                            vertex = e.mem.u32(vertex);
                        }
                        let data = e.mem.u32(positions);
                        let size = e.mem.i32(positions + 4);
                        let result =
                            typed_call!(crate::havok::FAMILY, 0x00d8_1510, crate::havok::convex_hulls::impl_build(e, this, Ptr::new(data), size, 0, 0); inline);
                        if result == 3 {
                            typed_call!(crate::havok::FAMILY, 0x00d7_d2a0, crate::havok::convex_hulls::impl_build_indices(e, this); inline);
                        }
                        changed = true;
                        release_array(e, positions, 0x10, 0x10);
                    });
                    if e.mem.i32(implementation + 0x1a8) != 3 {
                        break;
                    }
                }
            }
            if e.mem.u8(parameters + 0x10) != 0 && e.mem.i32(implementation + 0x1a8) == 3 {
                assert_indices(e, this, 0x00d8_4313);
                e.with_stack(0x30, |e, frame| {
                    let frame = frame.addr();
                    let (faces, indices, unique) = (frame, frame + 0x10, frame + 0x20);
                    for array in [faces, indices, unique] {
                        reset_array_header(e, array);
                    }
                    loop {
                        e.mem.set_u32(faces + 4, 0);
                        e.mem.set_u32(indices + 4, 0);
                        e.mem.set_u32(unique + 4, 0);
                        typed_call!(crate::havok::FAMILY, 0x00d7_df60, crate::havok::convex_hulls::impl_generate_indexed_faces(e,
                            this,
                            Ptr::new(faces),
                            Ptr::new(indices),
                            0,
                            0); inline);
                        let index_count = e.mem.i32(indices + 4);
                        for position in 0..index_count {
                            let value = e
                                .mem
                                .u32(e.mem.u32(indices).wrapping_add(4 * position as u32));
                            let known = (0..e.mem.i32(unique + 4)).any(|slot| {
                                e.mem.u32(e.mem.u32(unique).wrapping_add(4 * slot as u32)) == value
                            });
                            if !known {
                                let slot = array_take_slot(e, unique, 4, 0x10);
                                e.mem.set_u32(slot, value);
                            }
                        }
                        let unique_count = e.mem.i32(unique + 4);
                        if unique_count >= e.mem.i32(implementation + 0x28) {
                            break;
                        }
                        changed = true;
                        e.with_stack(0x20, |e, scratch| {
                            let (all, kept) = (scratch.addr(), scratch.addr() + 0x10);
                            reset_array_header(e, all);
                            reset_array_header(e, kept);
                            append_vertex_positions(e, implementation, all);
                            array_reserve_for(e, kept, unique_count, 0x10);
                            e.mem.set_i32(kept + 4, unique_count);
                            for slot in 0..unique_count {
                                let source =
                                    e.mem.u32(e.mem.u32(unique).wrapping_add(4 * slot as u32));
                                let from = e.mem.u32(all).wrapping_add(source.wrapping_shl(4));
                                let to = e.mem.u32(kept).wrapping_add((slot as u32) << 4);
                                copy_vec(e, from, to);
                            }
                            let data = e.mem.u32(kept);
                            let result = typed_call!(crate::havok::FAMILY, 0x00d8_1510, crate::havok::convex_hulls::impl_build(e,
                                this,
                                Ptr::new(data),
                                unique_count,
                                0,
                                0); inline);
                            if result == 3 {
                                typed_call!(crate::havok::FAMILY, 0x00d7_d2a0, crate::havok::convex_hulls::impl_build_indices(e, this); inline);
                            }
                            release_array(e, kept, 0x10, 0x10);
                            release_array(e, all, 0x10, 0x10);
                        });
                        if e.mem.i32(implementation + 0x1a8) != 3 {
                            break;
                        }
                    }
                    release_array(e, unique, 4, 0x10);
                    release_array(e, indices, 4, 0x10);
                    release_array(e, faces, 4, 0x10);
                });
            }
            if !changed || e.mem.i32(implementation + 0x1a8) != 3 {
                return;
            }
            e.with_stack(0x10, |e, positions| {
                let positions = positions.addr();
                reset_array_header(e, positions);
                append_vertex_positions(e, implementation, positions);
                let data = e.mem.u32(positions);
                let size = e.mem.i32(positions + 4);
                typed_call!(crate::havok::FAMILY, 0x00d8_1510, crate::havok::convex_hulls::impl_build(e, this, Ptr::new(data), size, 0, 0); inline);
                if indices_valid != 0 {
                    typed_call!(crate::havok::FAMILY, 0x00d7_d2a0, crate::havok::convex_hulls::impl_build_indices(e, this); inline);
                }
                if mass_valid != 0 {
                    typed_call!(crate::havok::FAMILY, 0x00d7_b600, crate::havok::convex_hulls::impl_build_mass_properties(e, this); inline);
                }
                release_array(e, positions, 0x10, 0x10);
            });
            return;
        }
    }
    report_text(
        e,
        MESSAGE_OPERATION_NOT_IMPLEMENTED,
        3,
        0x3e0a_bbab,
        REPORT_FILE,
        0x57b,
        Some(0x00d8_4745),
    );
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00d7_4c70, direction_scale_matrix(Ptr, f32, Ptr)),
        entry!(
            0x00d7_4e80,
            position_from_grid_cell(Ptr<HkgpConvexHull>, Ptr, Ptr) -> Ptr
        ),
        entry!(0x00d7_4f10, plane_count(Ptr<HkgpConvexHull>) -> i32),
        entry!(0x00d7_4fb0, plane_at_index(Ptr<HkgpConvexHull>, i32) -> u32),
        entry!(0x00d7_52e0, get_volume(Ptr<HkgpConvexHull>) -> f32),
        entry!(0x00d7_5390, get_surface_area(Ptr<HkgpConvexHull>) -> f32),
        entry!(
            0x00d7_5490,
            copy_mass_properties(Ptr<HkgpConvexHull>, Ptr, Ptr)
        ),
        entry!(0x00d7_5560, mass_block_at_170(Ptr<HkgpConvexHull>) -> u32),
        entry!(0x00d7_5600, mass_block_at_150(Ptr<HkgpConvexHull>) -> u32),
        entry!(
            0x00d7_5880,
            largest_plane_distance(Ptr<HkgpConvexHull>, Ptr) -> f32
        ),
        entry!(
            0x00d7_5920,
            cached_bounding_box(Ptr<HkgpConvexHull>, Ptr, u32, f32, f32)
        ),
        entry!(
            0x00d7_5b80,
            triangle_plane(Ptr<HkgpConvexHull>, Ptr, Ptr) -> Ptr
        ),
        entry!(
            0x00d7_5cb0,
            nearest_vertex(Ptr<HkgpConvexHull>, u32, Ptr, Ptr)
        ),
        entry!(
            0x00d7_5e30,
            farthest_vertex(Ptr<HkgpConvexHull>, u32, Ptr, Ptr)
        ),
        entry!(
            0x00d7_5fc0,
            vertex_in_cell(Ptr<HkgpConvexHull>, Ptr) -> bool
        ),
        entry!(0x00d7_6120, fetch_positions(Ptr<HkgpConvexHull>, u32, Ptr)),
        entry!(0x00d7_6250, fetch_planes(Ptr<HkgpConvexHull>, Ptr)),
        entry!(0x00d7_6320, support_point(Ptr<HkgpConvexHull>, Ptr, Ptr)),
        entry!(
            0x00d7_6410,
            generate_geometry(Ptr<HkgpConvexHull>, u32, Ptr)
        ),
        entry!(
            0x00d7_6840,
            lower_support_distance(Ptr<HkgpConvexHull>, Ptr) -> f32
        ),
        entry!(
            0x00d7_68b0,
            upper_support_distance(Ptr<HkgpConvexHull>, Ptr) -> f32
        ),
        entry!(0x00d7_6a20, sort_extent_axes(Ptr<HkgpConvexHull>, Ptr)),
        entry!(
            0x00d7_6d90,
            get_best_projection_plane(Ptr<HkgpConvexHull>, Ptr) -> Ptr
        ),
        entry!(
            0x00d7_6fa0,
            create_random_samples(Ptr<HkgpConvexHull>, Ptr, i32, Ptr)
        ),
        entry!(
            0x00d7_7200,
            build_from_strided_points(Ptr<HkgpConvexHull>, Ptr, Ptr) -> i32
        ),
        entry!(
            0x00d7_7380,
            strided_plane_points(Ptr<HkgpConvexHull>, Ptr, Ptr, Ptr) -> i32
        ),
        entry!(
            0x00d7_74a0,
            build_from_planes(Ptr<HkgpConvexHull>, Ptr, i32, Ptr) -> i32
        ),
        entry!(
            0x00d7_7840,
            build_from_plane_slice(Ptr<HkgpConvexHull>, Ptr, i32, Ptr, Ptr) -> i32
        ),
        entry!(
            0x00d7_7be0,
            expand_by_planar_margin(Ptr<HkgpConvexHull>, f32) -> bool
        ),
        entry!(0x00d7_8720, inset_planes(Ptr<HkgpConvexHull>, f32, Ptr)),
        entry!(
            0x00d7_8b90,
            simplified_hull(Ptr<HkgpConvexHull>, f32, u32) -> Ptr<HkgpConvexHull>
        ),
        entry!(0x00d7_8ca0, minkowski_sum(Ptr, Ptr, Ptr) -> Ptr<HkgpConvexHull>),
        entry!(0x00d7_8ea0, combine_hulls(u32, Ptr, i32) -> Ptr<HkgpConvexHull>),
        entry!(
            0x00d7_90d0,
            split_into_pieces(Ptr<HkgpConvexHull>, i32, Ptr, f32)
        ),
        entry!(
            0x00d7_9250,
            clip_by_hull(Ptr<HkgpConvexHull>, Ptr<HkgpConvexHull>, Ptr, Ptr, f32)
        ),
        entry!(
            0x00d7_9510,
            intersects_cutter(Ptr<HkgpConvexHull>, Ptr<HkgpConvexHull>, Ptr, f32) -> bool
        ),
        entry!(
            0x00d7_9580,
            cut_away_hulls(Ptr<HkgpConvexHull>, Ptr, Ptr, f32) -> bool
        ),
        entry!(
            0x00d7_9850,
            largest_inner_split(Ptr<HkgpConvexHull>, Ptr<HkgpConvexHull>, Ptr, Ptr, Ptr) -> f32
        ),
        entry!(
            0x00d7_9ab0,
            cluster_cells(Ptr<HkgpConvexHull>, Ptr, Ptr, f32)
        ),
        entry!(
            0x00d7_a010,
            release_clusters(Ptr<HkgpConvexHull>, Ptr, Ptr, f32)
        ),
        entry!(
            0x00d7_a0b0,
            extreme_transformed_vertex(Ptr<HkgpConvexHullImpl>, Ptr, Ptr, Ptr)
        ),
        entry!(0x00d7_a180, vertex_average(Ptr<HkgpConvexHullImpl>) -> Ptr),
        entry!(
            0x00d7_a200,
            classify_plane(Ptr<HkgpConvexHullImpl>, Ptr, f32, Ptr, Ptr) -> u32
        ),
        entry!(
            0x00d7_a350,
            most_distant_vertex(Ptr<HkgpConvexHullImpl>, Ptr, Ptr) -> Ptr
        ),
        entry!(
            0x00d7_a5a0,
            clip_segment(Ptr<HkgpConvexHullImpl>, Ptr, Ptr, Ptr, Ptr, f32) -> bool
        ),
        entry!(
            0x00d7_a810,
            furthest_triangle_plane(Ptr<HkgpConvexHullImpl>, Ptr, Ptr, Ptr) -> f32
        ),
        entry!(
            0x00d7_aa30,
            impl_get_centroid(Ptr<HkgpConvexHullImpl>) -> Ptr
        ),
        entry!(0x00d7_ac40, impl_reset(Ptr<HkgpConvexHullImpl>, u8)),
        entry!(
            0x00d7_b600,
            impl_build_mass_properties(Ptr<HkgpConvexHullImpl>) -> bool
        ),
        entry!(
            0x00d7_c3e0,
            impl_clear_horizon(Ptr<HkgpConvexHullImpl>, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00d7_c610,
            directional_width(Ptr<HkgpConvexHullImpl>, Ptr, Ptr, Ptr) -> f32
        ),
        entry!(0x00d7_c970, next_canonical_edge(Ptr)),
        entry!(0x00d7_caa0, merge_planes(Ptr<HkgpConvexHullImpl>, f32, Ptr)),
        entry!(
            0x00d7_cf00,
            total_edge_length(Ptr<HkgpConvexHullImpl>) -> f32
        ),
        entry!(0x00d7_d220, start_edge_cursor(Ptr, u32, u32) -> Ptr),
        entry!(0x00d7_d2a0, impl_build_indices(Ptr<HkgpConvexHullImpl>)),
        entry!(
            0x00d7_df60,
            impl_generate_indexed_faces(Ptr<HkgpConvexHullImpl>, Ptr, Ptr, u8, u8) -> i32
        ),
        entry!(0x00d7_ef20, allocate_vertex_copy(Ptr, Ptr) -> u32),
        entry!(0x00d7_efc0, allocate_triangle_copy(Ptr, Ptr) -> u32),
        entry!(
            0x00d7_f090,
            smallest_rectangle(Ptr<HkgpConvexHullImpl>, Ptr, Ptr, Ptr) -> f32
        ),
        entry!(
            0x00d7_f720,
            impl_clone(Ptr<HkgpConvexHullImpl>) -> Ptr<HkgpConvexHullImpl>
        ),
        entry!(
            0x00d7_fb80,
            impl_flush_pending(Ptr<HkgpConvexHullImpl>) -> bool
        ),
        entry!(
            0x00d8_1340,
            impl_get_oriented_rectangle(Ptr<HkgpConvexHullImpl>, Ptr, Ptr)
        ),
        entry!(
            0x00d8_1510,
            impl_build(Ptr<HkgpConvexHullImpl>, Ptr, i32, u32, u32) -> i32
        ),
        entry!(
            0x00d8_27b0,
            impl_ensure_containment(Ptr<HkgpConvexHullImpl>, Ptr)
        ),
        entry!(
            0x00d8_2ad0,
            impl_decimate_vertices(Ptr<HkgpConvexHullImpl>, i32, u32) -> bool
        ),
        entry!(
            0x00d8_3430,
            impl_split_by_plane(Ptr<HkgpConvexHullImpl>, u32, u32, u32, f32) -> u32
        ),
        entry!(0x00d8_3f30, impl_simplify(Ptr<HkgpConvexHullImpl>, Ptr)),
    ]
}
