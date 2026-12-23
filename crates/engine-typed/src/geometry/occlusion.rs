//! Occlusion planes: cached corners, frustum clipping and debug geometry.
use super::FAMILY;
use crate::culling::layout::NiFrustumPlanes;
use engine_core::prelude::*;
use engine_core::x87::x87_step;

use std::cmp::Ordering;

const BS_OCCLUSION_PLANE_VTABLE: u32 = 0x0101_e794;
const BS_OCCLUSION_PLANE_SIZE: u32 = 0xfc;
const OCCLUSION_PLANE_RTTI: u32 = 0x0120_30b0;
const SLOT_GET_RTTI: u32 = 0x08;
const ROTATION: u32 = 0x1c;
const CACHED_VERTICES: u32 = 0xa8;
const CACHED_PLANES: u32 = 0x44;
const FRUSTUM_PLANES_DWORDS: u32 = 0x19;
const ACTIVE_PLANES: u32 = 0x60;
const PLANE_SIZE: u32 = 0x10;
const SIDE_BEHIND: i32 = 2;
const DEFAULT_CENTER: u32 = 0x011f_426c;
const DEFAULT_HALF_EXTENT: u32 = 0x0101_b268;
const DEFAULT_ROTATION: u32 = 0x011a_9448;
const PLANE_TOLERANCE: u32 = 0x010c_0f58;
const ZERO: u32 = 0x0101_2060;
const ONE: u32 = 0x0101_2070;
const DISTANCE_LOWER_LIMIT: u32 = 0x0107_2f80;
const DISTANCE_UPPER_LIMIT: u32 = 0x0102_0998;
const DEBUG_FAR_DISTANCE: u32 = 0x0105_00cc;
const DEBUG_MARKER_LENGTH: u32 = 0x0101_8f5c;
const DEBUG_VALUE_LOW: u32 = 0x0101_e2bc;
const DEBUG_VALUE_HIGH: u32 = 0x0101_8238;
const DEBUG_VALUE_DIM: u32 = 0x0103_0ff4;
const DEBUG_MARKER_COLOR: u32 = 0x011a_9be0;
const DEBUG_TRIANGLE_ALPHA_SET: u32 = 0x0101_df44;
const DEBUG_LINE_CORNERS: [u16; 16] = [0, 1, 3, 2, 0, 3, 2, 1, 0, 4, 1, 5, 2, 6, 3, 7];
const DEBUG_TRIANGLE_CORNERS: [u16; 30] = [
    0, 1, 2, 2, 3, 0, 5, 0, 4, 5, 1, 0, 5, 2, 1, 6, 2, 5, 6, 7, 2, 7, 3, 2, 0, 3, 7, 7, 4, 0,
];

const DEBUG_LINE_COUNT: u32 = 4;
const DEBUG_TRIANGLE_COUNT: u32 = 2;
const DEBUG_TRIANGLE_SLOTS: u32 = 10;
const DEBUG_LINE_SLOTS: u32 = 8;

crate::image! {
    /// `BSOcclusionPlane` (Xbox PDB), with both cached arrays at their PC offsets.
    pub struct BSOcclusionPlane / OcclusionPlaneImage: 0xfc {
        0x00 object: [u32; 2],
        0x08 kCenter: Inline<crate::culling::layout::NiPoint3> = crate::culling::layout::NiPoint3Image,
        0x14 kHalfExtentX: f32,
        0x18 kHalfExtentY: f32,
        0x1c rotation: [f32; 9],
        0x40 kCullResult: i32,
        0x44 planes: Inline<NiFrustumPlanes> = crate::culling::layout::NiFrustumPlanesImage,
        0xa8 corners: [f32; 12],
        0xd8 cached_view: [u32; 3],
        0xE4 bDirtyVertices: bool,
        0xE5 bDirtyPlanes: bool,
        0xE6 bDisabledPlanes0: u8,
        0xE7 bDisabledPlanes1: u8,
        0xE8 bDisabledPlanes2: u8,
        0xE9 bDisabledPlanes3: u8,
        0xEA bTwoSided: bool,
        0xEC pLinkedPlane0: Ptr,
        0xF0 pLinkedPlane1: Ptr,
        0xF4 pLinkedPlane2: Ptr,
        0xF8 pLinkedPlane3: Ptr,
    }
}

pub type Plane = Ptr<BSOcclusionPlane>;

fn store(value: f64) -> f32 {
    f32::from_bits(x87_store32(value))
}
fn float_at(e: &Engine, address: u32) -> f32 {
    e.mem.f32(address)
}

fn copy_words(e: &mut Engine, to: u32, from: u32, words: u32) {
    for i in 0..words {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

fn dot(e: &mut Engine, normal: u32, other: u32) -> f64 {
    typed_call!(
        leaf::FAMILY,
        0x004b_6190,
        leaf::point3_dot(e, normal, other)
    )
    .into_ret()
    .f64()
}

fn side_of_point(e: &mut Engine, plane: u32, point: u32) -> i32 {
    typed_call!(leaf::FAMILY, 0x0049_da80, leaf::plane_side(e, plane, point))
        .into_ret()
        .i32()
}

fn absolute(e: &mut Engine, value: f64) -> f32 {
    store(typed_call!(
        crate::crt::FAMILY,
        0x00ec_6cde,
        crate::crt::math::fabs(e, value)
    ))
}

fn less_or_unordered(a: f64, b: f64) -> bool {
    !matches!(a.partial_cmp(&b), Some(Ordering::Greater | Ordering::Equal))
}

fn outside_unit_range(t: f64, zero: f64, one: f64) -> bool {
    less_or_unordered(t, zero)
        || !matches!(t.partial_cmp(&one), Some(Ordering::Less | Ordering::Equal))
}

fn plane_at(planes: Ptr, index: u32) -> u32 {
    planes.addr() + index * PLANE_SIZE
}

fn is_exact_occlusion_plane(e: &mut Engine, this: Plane) -> bool {
    if this.is_null() {
        return false;
    }
    e.vcall(this.addr(), SLOT_GET_RTTI, &args![]).u32() == OCCLUSION_PLANE_RTTI
}

// Typed from 00c335d0
pub fn construct(e: &mut Engine, this: Plane) -> Plane {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d3a0,
        crate::nimain::object::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), BS_OCCLUSION_PLANE_VTABLE);
    let planes = this.addr() + CACHED_PLANES;
    for index in 0..6 {
        typed_call!(
            crate::culling::FAMILY,
            0x00a6_9940,
            crate::culling::camera::plane_new(e, crate::word_as(planes + index * PLANE_SIZE))
        );
    }
    e.mem.set_u32(planes + ACTIVE_PLANES, 0x3f);
    copy_words(e, this.addr() + 0x08, DEFAULT_CENTER, 3);
    let half_extent = float_at(e, DEFAULT_HALF_EXTENT);
    e.set(this, BSOcclusionPlane::kHalfExtentX, half_extent);
    e.set(this, BSOcclusionPlane::kHalfExtentY, half_extent);
    copy_words(e, this.addr() + ROTATION, DEFAULT_ROTATION, 9);
    e.set(this, BSOcclusionPlane::kCullResult, 0);
    e.set(this, BSOcclusionPlane::bTwoSided, true);
    for slot in 0..4 {
        e.mem.set_u32(this.addr() + 0xec + 4 * slot, 0);
    }
    this
}

// Typed from 00c33730
pub fn clone_plane(e: &mut Engine, this: Plane, clone_process: u32) -> Plane {
    let block = Ptr::<BSOcclusionPlane>::new(typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(BS_OCCLUSION_PLANE_SIZE))
    ));
    let clone = if block.is_null() {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x00c3_35d0, construct(e, block))
    };
    typed_call!(
        FAMILY,
        0x00c3_37c0,
        copy_members(e, this, clone, clone_process)
    );
    clone
}

// Typed from 00c337c0
pub fn copy_members(e: &mut Engine, this: Plane, target: Plane, _unused_2: u32) {
    copy_words(e, target.addr() + 0x08, this.addr() + 0x08, 3);
    e.set(target, BSOcclusionPlane::bDirtyVertices, true);
    e.set(target, BSOcclusionPlane::bDirtyPlanes, true);
    copy_words(e, target.addr() + 0x14, this.addr() + 0x14, 2);
    e.set(target, BSOcclusionPlane::bDirtyVertices, true);
    e.set(target, BSOcclusionPlane::bDirtyPlanes, true);
    copy_words(e, target.addr() + ROTATION, this.addr() + ROTATION, 9);
    e.set(target, BSOcclusionPlane::bDirtyVertices, true);
    e.set(target, BSOcclusionPlane::bDirtyPlanes, true);
    let cull_result = e.get(this, BSOcclusionPlane::kCullResult);
    e.set(target, BSOcclusionPlane::kCullResult, cull_result);
}

// Typed from 00c35c10
pub fn get_vertices(e: &mut Engine, this: Plane, out: Ptr) {
    if !e.get(this, BSOcclusionPlane::bDirtyVertices) {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(out),
                crate::word_as(this.addr() + CACHED_VERTICES),
                0x30
            )
        );
        return;
    }
    e.with_stack(0xb0, |e, stack| {
        let s = stack.addr();

        let (axis_a, axis_b) = (s, s + 0x0c);
        let rotated_a = s + 0x18;
        let rotated_b = s + 0x24;
        let temp = |n: u32| s + 0x30 + 0x0c * n;
        let half_x = e.mem.u32(this.addr() + 0x14);
        let half_y = e.mem.u32(this.addr() + 0x18);
        e.mem.set_u32(axis_a, half_x);
        e.mem.set_u32(axis_a + 4, 0);
        e.mem.set_u32(axis_a + 8, 0);
        e.mem.set_u32(axis_b, 0);
        e.mem.set_u32(axis_b + 4, 0);
        e.mem.set_u32(axis_b + 8, half_y);
        let rotation = this.addr() + ROTATION;
        let product = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(
                e,
                crate::word_as(rotation),
                crate::word_as(rotated_a),
                crate::word_as(axis_a)
            )
        )
        .addr();
        copy_words(e, axis_a, product, 3);
        let product = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(
                e,
                crate::word_as(rotation),
                crate::word_as(rotated_b),
                crate::word_as(axis_b)
            )
        )
        .addr();
        copy_words(e, axis_b, product, 3);

        let center = this.addr() + 0x08;

        let first = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(center),
                crate::word_as(temp(0)),
                crate::word_as(axis_a)
            )
        )
        .addr();
        let sum = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(first),
                crate::word_as(temp(1)),
                crate::word_as(axis_b)
            )
        )
        .addr();
        copy_words(e, out.addr() + 0x24, sum, 3);

        let first = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(center),
                crate::word_as(temp(2)),
                crate::word_as(axis_a)
            )
        )
        .addr();
        let sum = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(first),
                crate::word_as(temp(3)),
                crate::word_as(axis_b)
            )
        )
        .addr();
        copy_words(e, out.addr() + 0x18, sum, 3);

        let first = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(center),
                crate::word_as(temp(4)),
                crate::word_as(axis_a)
            )
        )
        .addr();
        let sum = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(first),
                crate::word_as(temp(5)),
                crate::word_as(axis_b)
            )
        )
        .addr();
        copy_words(e, out.addr() + 0x0c, sum, 3);

        let first = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(center),
                crate::word_as(temp(6)),
                crate::word_as(axis_a)
            )
        )
        .addr();
        let sum = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(first),
                crate::word_as(temp(7)),
                crate::word_as(axis_b)
            )
        )
        .addr();
        copy_words(e, out.addr(), sum, 3);

        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(this.addr() + CACHED_VERTICES),
                crate::word_as(out),
                0x30
            )
        );
        e.set(this, BSOcclusionPlane::bDirtyVertices, false);
    });
}

// Typed from 00c33870
pub fn frustum_planes(e: &mut Engine, this: Plane, x: f32, y: f32, z: f32, out: Ptr) {
    let cached_view = this.addr() + 0xd8;
    if !e.get(this, BSOcclusionPlane::bDirtyPlanes)
        && float_at(e, cached_view) == x
        && float_at(e, cached_view + 4) == y
        && float_at(e, cached_view + 8) == z
    {
        copy_words(
            e,
            out.addr(),
            this.addr() + CACHED_PLANES,
            FRUSTUM_PLANES_DWORDS,
        );
        return;
    }
    e.with_stack(0x30 + 0x0c + 0x10 + 0x10, |e, stack| {
        let vertices = stack.addr();
        let vertex = |n: u32| vertices + 0x0c * n;
        let view = stack.addr() + 0x30;
        let side_plane = stack.addr() + 0x3c;
        let temp = stack.addr() + 0x4c;
        e.mem.set_f32(view, x);
        e.mem.set_f32(view + 4, y);
        e.mem.set_f32(view + 8, z);
        typed_call!(
            FAMILY,
            0x00c3_5c10,
            get_vertices(e, this, Ptr::new(vertices))
        );
        e.mem.set_u32(out.addr() + ACTIVE_PLANES, 0x3f);
        typed_call!(
            crate::culling::FAMILY,
            0x00a6_99d0,
            crate::culling::camera::plane_through_points(
                e,
                crate::word_as(side_plane),
                crate::word_as(vertex(0)),
                crate::word_as(vertex(1)),
                crate::word_as(vertex(2))
            )
        );
        let side = side_of_point(e, side_plane, view);

        let store = |e: &mut Engine, index: u32, p0: u32, p1: u32, p2: u32| {
            let built = typed_call!(
                crate::culling::FAMILY,
                0x00a6_99d0,
                crate::culling::camera::plane_through_points(
                    e,
                    crate::word_as(temp),
                    crate::word_as(p0),
                    crate::word_as(p1),
                    crate::word_as(p2)
                )
            )
            .addr();
            copy_words(e, plane_at(out, index), built, 4);
        };
        if side != 1 {
            store(e, 0, vertex(0), vertex(1), vertex(2));
            let mask = e.mem.u32(out.addr() + ACTIVE_PLANES);
            e.mem.set_u32(out.addr() + ACTIVE_PLANES, mask & !2);
            store(e, 2, vertex(0), vertex(1), view);
            store(e, 3, vertex(2), vertex(3), view);
            store(e, 4, vertex(3), vertex(0), view);
            store(e, 5, vertex(1), vertex(2), view);
        } else {
            store(e, 0, vertex(1), vertex(0), vertex(2));
            let mask = e.mem.u32(out.addr() + ACTIVE_PLANES);
            e.mem.set_u32(out.addr() + ACTIVE_PLANES, mask & !2);
            store(e, 2, vertex(1), vertex(0), view);
            store(e, 3, vertex(3), vertex(2), view);
            store(e, 4, vertex(0), vertex(3), view);
            store(e, 5, vertex(2), vertex(1), view);
        }
        for flag in 0..4u32 {
            if e.mem.u8(this.addr() + 0xe6 + flag) == 1 {
                let mask = e.mem.u32(out.addr() + ACTIVE_PLANES);
                e.mem
                    .set_u32(out.addr() + ACTIVE_PLANES, mask & !(1 << (flag + 2)));
            }
        }
        e.mem.set_f32(cached_view, x);
        e.mem.set_f32(cached_view + 4, y);
        e.mem.set_f32(cached_view + 8, z);
        copy_words(
            e,
            this.addr() + CACHED_PLANES,
            out.addr(),
            FRUSTUM_PLANES_DWORDS,
        );
        e.set(this, BSOcclusionPlane::bDirtyPlanes, false);
    });
}

// Typed from 00c358a0
pub fn viewer_side(e: &mut Engine, this: Plane, x: f32, y: f32, z: f32) -> bool {
    if e.get(this, BSOcclusionPlane::bTwoSided) {
        return true;
    }
    e.with_stack(NiFrustumPlanes::SIZE + 0x30 + 0x10 + 0x0c, |e, stack| {
        let frustum = stack.addr();
        let vertices = frustum + NiFrustumPlanes::SIZE;
        let plane = vertices + 0x30;
        let view = plane + 0x10;
        e.mem.set_f32(view, x);
        e.mem.set_f32(view + 4, y);
        e.mem.set_f32(view + 8, z);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_c620,
            crate::cell_refs::tes_p2::ni_frustum_planes_ni_frustum_planes(
                e,
                crate::word_as(frustum)
            )
        );
        typed_call!(
            FAMILY,
            0x00c3_3870,
            frustum_planes(e, this, x, y, z, Ptr::new(frustum))
        );
        typed_call!(
            FAMILY,
            0x00c3_5c10,
            get_vertices(e, this, Ptr::new(vertices))
        );
        typed_call!(
            crate::culling::FAMILY,
            0x00a6_99d0,
            crate::culling::camera::plane_through_points(
                e,
                crate::word_as(plane),
                crate::word_as(vertices),
                crate::word_as(vertices + 0x0c),
                crate::word_as(vertices + 0x18)
            )
        );
        side_of_point(e, plane, view) == SIDE_BEHIND
    })
}

// Typed from 00c35980
pub fn joined_type(e: &mut Engine, this: Plane) -> i32 {
    let linked = |e: &Engine, slot: u32| e.mem.u32(this.addr() + 0xec + 4 * slot);
    if linked(e, 0) != 0 || linked(e, 2) != 0 {
        2
    } else if linked(e, 1) != 0 || linked(e, 3) != 0 {
        1
    } else {
        0
    }
}

fn store_pair_flags(e: &mut Engine, this: Plane, masks: &[u32; 4]) {
    let flag = |a: u32, b: u32| u8::from(a & b != 0);
    e.mem.set_u8(this.addr() + 0xe6, flag(masks[0], masks[1]));
    e.mem.set_u8(this.addr() + 0xe7, flag(masks[3], masks[2]));
    e.mem.set_u8(this.addr() + 0xe8, flag(masks[0], masks[3]));
    e.mem.set_u8(this.addr() + 0xe9, flag(masks[2], masks[1]));
}

// Typed from 00c35ae0
pub fn crosses_frustum(
    e: &mut Engine,
    _this: Plane,
    start: Ptr,
    end: Ptr,
    plane: Ptr,
    planes: Ptr,
) -> bool {
    e.with_stack(0x30, |e, stack| {
        let s = stack.addr();
        let (difference, normal, scaled, point) = (s, s + 0x0c, s + 0x18, s + 0x24);
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(end),
                crate::word_as(difference),
                crate::word_as(start)
            )
        );
        copy_words(e, normal, plane.addr(), 3);
        let denominator = store(dot(e, normal, difference));
        let (zero, one) = (e.global::<f64>(ZERO), e.global::<f64>(ONE));
        if denominator as f64 == zero {
            return false;
        }
        let constant = float_at(e, plane.addr() + 0x0c);
        let along = dot(e, normal, start.addr());
        let distance = x87_sub(x87_load32(constant.to_bits()), along);
        let t = store(x87_div(distance, x87_m32(denominator.to_bits())));
        if outside_unit_range(t as f64, zero, one) {
            return false;
        }
        let scaled_difference = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(difference),
                crate::word_as(scaled),
                crate::word_as(t)
            )
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(start),
                crate::word_as(point),
                crate::word_as(scaled_difference)
            )
        );
        let tolerance = e.global::<f64>(PLANE_TOLERANCE);
        let active = e.mem.u32(planes.addr() + ACTIVE_PLANES);
        for index in 0..6u32 {
            if (1 << index) & active != 0 {
                let candidate = plane_at(planes, index);
                let constant = float_at(e, candidate + 0x0c);
                let value = x87_sub(dot(e, candidate, point), x87_m32(constant.to_bits()));
                if value <= tolerance {
                    return false;
                }
            }
        }
        true
    })
}

// Typed from 00c359d0
pub fn crosses_pair(
    e: &mut Engine,
    _this: Plane,
    start: Ptr,
    end: Ptr,
    plane: Ptr,
    plane_a: Ptr,
    plane_b: Ptr,
) -> bool {
    e.with_stack(0x30, |e, stack| {
        let s = stack.addr();
        let (difference, normal, scaled, point) = (s, s + 0x0c, s + 0x18, s + 0x24);
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(end),
                crate::word_as(difference),
                crate::word_as(start)
            )
        );
        copy_words(e, normal, plane.addr(), 3);
        let denominator = store(dot(e, normal, difference));
        let (zero, one) = (e.global::<f64>(ZERO), e.global::<f64>(ONE));
        if denominator as f64 == zero {
            return false;
        }
        let constant = float_at(e, plane.addr() + 0x0c);
        let along = dot(e, normal, start.addr());
        let distance = x87_sub(x87_load32(constant.to_bits()), along);
        let t = store(x87_div(distance, x87_m32(denominator.to_bits())));
        if outside_unit_range(t as f64, zero, one) {
            return false;
        }
        let scaled_difference = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(difference),
                crate::word_as(scaled),
                crate::word_as(t)
            )
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(start),
                crate::word_as(point),
                crate::word_as(scaled_difference)
            )
        );
        let tolerance = e.global::<f64>(PLANE_TOLERANCE);
        for candidate in [plane_a, plane_b] {
            let constant = float_at(e, candidate.addr() + 0x0c);
            let value = x87_sub(dot(e, candidate.addr(), point), x87_m32(constant.to_bits()));
            if less_or_unordered(value, tolerance) {
                return false;
            }
        }
        true
    })
}

// Typed from 00c33cf0
pub fn within_frustum(
    e: &mut Engine,
    this: Plane,
    planes: Ptr,
    test_extents: u8,
    x: f32,
    y: f32,
    z: f32,
) -> bool {
    e.with_stack(0x30 + 0x0c + 0x0c, |e, stack| {
        let vertices = stack.addr();
        let vertex = |n: u32| Ptr::new(vertices + 0x0c * n);
        let view = vertices + 0x30;
        let difference = view + 0x0c;
        e.mem.set_f32(view, x);
        e.mem.set_f32(view + 4, y);
        e.mem.set_f32(view + 8, z);
        typed_call!(
            FAMILY,
            0x00c3_5c10,
            get_vertices(e, this, Ptr::new(vertices))
        );

        let active = e.mem.u32(planes.addr() + ACTIVE_PLANES);
        let mut masks = [0u32; 4];
        for index in 0..6u32 {
            if (1 << index) & active == 0 {
                continue;
            }
            let mut all_behind = true;
            for (corner, mask) in (0..).zip(&mut masks) {
                let side = side_of_point(e, plane_at(planes, index), vertex(corner).addr());
                if side == SIDE_BEHIND {
                    *mask |= 1 << index;
                } else {
                    all_behind = false;
                }
            }
            if all_behind {
                return false;
            }
        }
        store_pair_flags(e, this, &masks);

        let flag = |e: &Engine, n: u32| e.mem.u8(this.addr() + 0xe6 + n) != 0;
        let (f6, f7, f8, f9) = (flag(e, 0), flag(e, 1), flag(e, 2), flag(e, 3));

        let no_crossing = |e: &mut Engine, a: Ptr, b: Ptr| {
            for index in 2..6u32 {
                if typed_call!(
                    FAMILY,
                    0x00c3_5ae0,
                    crosses_frustum(e, this, a, b, Ptr::new(plane_at(planes, index)), planes)
                ) {
                    return false;
                }
            }
            true
        };
        let mut check_diagonals = false;
        if f6 && f7 && f8 && f9 {
            check_diagonals = true;
        } else if !f6 && f7 && f8 && f9 {
            check_diagonals = no_crossing(e, vertex(0), vertex(1));
        } else if f6 && !f7 && f8 && f9 {
            check_diagonals = no_crossing(e, vertex(3), vertex(2));
        } else if f6 && f7 && !f8 && f9 {
            check_diagonals = no_crossing(e, vertex(0), vertex(3));
        } else if f6 && f7 && f8 && !f9 {
            check_diagonals = no_crossing(e, vertex(2), vertex(1));
        }
        if !check_diagonals {
            return true;
        }
        for index in 2..6u32 {
            let candidate = Ptr::new(plane_at(planes, index));
            if typed_call!(
                FAMILY,
                0x00c3_5ae0,
                crosses_frustum(e, this, vertex(0), vertex(2), candidate, planes)
            ) || typed_call!(
                FAMILY,
                0x00c3_5ae0,
                crosses_frustum(e, this, vertex(1), vertex(3), candidate, planes)
            ) {
                return true;
            }
        }
        if test_extents == 0 {
            return false;
        }
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(view),
                crate::word_as(difference),
                crate::word_as(this.addr() + 0x08)
            )
        );
        let first = store(dot(e, difference, this.addr() + ROTATION));
        let first = absolute(e, first as f64);
        let second = store(dot(e, difference, this.addr() + ROTATION + 0x0c));
        let second = absolute(e, second as f64);
        let half_x = e.get(this, BSOcclusionPlane::kHalfExtentX);
        let half_y = e.get(this, BSOcclusionPlane::kHalfExtentY);
        half_x >= first && half_y >= second
    })
}

// Typed from 00c34350
pub fn full_test(e: &mut Engine, this: Plane, planes: Ptr) -> bool {
    e.with_stack(0x30, |e, stack| {
        let vertices = stack.addr();
        typed_call!(
            FAMILY,
            0x00c3_5c10,
            get_vertices(e, this, Ptr::new(vertices))
        );
        let active = e.mem.u32(planes.addr() + ACTIVE_PLANES);
        let mut masks = [0u32; 4];
        let mut inside = true;
        for index in 0..6u32 {
            if (1 << index) & active == 0 {
                continue;
            }
            let mut all_behind = true;
            for corner in 0..4u32 {
                let side = side_of_point(e, plane_at(planes, index), vertices + 0x0c * corner);
                if side == SIDE_BEHIND {
                    masks[corner as usize] |= 1 << index;
                } else {
                    all_behind = false;
                }
            }
            if all_behind {
                inside = false;
            }
        }
        store_pair_flags(e, this, &masks);
        inside
    })
}

// Typed from 00c344c0
pub fn covers_point(e: &mut Engine, this: Plane, planes: Ptr, point: Ptr) -> bool {
    e.with_stack(0x30 + 0x10 + 0x0c + 0x0c, |e, stack| {
        let vertices = stack.addr();
        let plane = vertices + 0x30;
        let scaled = plane + 0x10;
        let projected = scaled + 0x0c;
        typed_call!(
            FAMILY,
            0x00c3_5c10,
            get_vertices(e, this, Ptr::new(vertices))
        );
        typed_call!(
            crate::culling::FAMILY,
            0x00a6_99d0,
            crate::culling::camera::plane_through_points(
                e,
                crate::word_as(plane),
                crate::word_as(vertices),
                crate::word_as(vertices + 0x0c),
                crate::word_as(vertices + 0x18)
            )
        );
        let plane_constant = float_at(e, plane + 0x0c) as f64;
        let signed_distance =
            store((x87_step(dot(e, plane, point.addr())) - plane_constant).value());
        let moved = typed_call!(
            crate::pathing::FAMILY,
            0x004a_3760,
            crate::pathing::point::scaled(
                e,
                crate::word_as(scaled),
                crate::word_as(-signed_distance),
                crate::word_as(plane)
            )
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(point),
                crate::word_as(projected),
                crate::word_as(moved)
            )
        );
        let first_constant = float_at(e, planes.addr() + 0x0c) as f64;
        let first_dot = dot(e, planes.addr(), point.addr());
        let combined = f64::from(store((x87_step(first_dot) - first_constant).value()))
            + signed_distance as f64;
        let combined = store(combined);

        let lower = e.global::<f64>(DISTANCE_LOWER_LIMIT);
        let upper = e.global::<f64>(DISTANCE_UPPER_LIMIT);
        if combined as f64 >= lower && (combined as f64) < upper {
            let row_x = this.addr() + ROTATION;
            let row_y = this.addr() + ROTATION + 0x0c;
            let center_x = float_at(e, this.addr() + 0x08);
            let center_y = float_at(e, this.addr() + 0x0c);
            let offset_x = store((x87_step(dot(e, projected, row_x)) - center_x as f64).value());
            let offset_y = store((x87_step(dot(e, projected, row_y)) - center_y as f64).value());
            let magnitude_x = absolute(e, offset_x as f64);
            let half_x = e.get(this, BSOcclusionPlane::kHalfExtentX);
            if half_x >= magnitude_x {
                let magnitude_y = absolute(e, offset_y as f64);
                let half_y = e.get(this, BSOcclusionPlane::kHalfExtentY);
                if half_y >= magnitude_y {
                    return is_exact_occlusion_plane(e, this);
                }
            }
        }
        let x = float_at(e, projected);
        let y = float_at(e, projected + 4);
        let z = float_at(e, projected + 8);
        typed_call!(
            FAMILY,
            0x00c3_3cf0,
            within_frustum(e, this, planes, 1, x, y, z)
        )
    })
}

// Typed from 00c347d0
pub fn all_in_front(e: &mut Engine, this: Plane, planes: Ptr) -> bool {
    e.with_stack(0x30, |e, stack| {
        let vertices = stack.addr();
        typed_call!(
            FAMILY,
            0x00c3_5c10,
            get_vertices(e, this, Ptr::new(vertices))
        );
        let active = e.mem.u32(planes.addr() + ACTIVE_PLANES);
        for index in 0..6u32 {
            if (1 << index) & active == 0 {
                continue;
            }
            for corner in 0..4u32 {
                if side_of_point(e, plane_at(planes, index), vertices + 0x0c * corner)
                    == SIDE_BEHIND
                {
                    return false;
                }
            }
        }
        true
    })
}

// Typed from 00c34890
pub fn intersects_bound(e: &mut Engine, this: Plane, bound: Ptr) -> bool {
    e.with_stack(0x24 + 0x24 + 0x0c + 0x0c, |e, stack| {
        let s = stack.addr();
        let (inverse, copy, difference, local) = (s, s + 0x24, s + 0x48, s + 0x54);
        let rotation = this.addr() + ROTATION;
        if !typed_call!(
            crate::scene::FAMILY,
            0x004b_46a0,
            crate::scene::maths::inverse_into(e, crate::word_as(rotation), crate::word_as(inverse))
        ) {
            typed_call!(
                crate::scene::FAMILY,
                0x004b_4600,
                crate::scene::maths::zero(e, crate::word_as(inverse))
            );
        }
        copy_words(e, copy, inverse, 9);
        let offset = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(bound),
                crate::word_as(difference),
                crate::word_as(this.addr() + 0x08)
            )
        )
        .addr();
        typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(
                e,
                crate::word_as(copy),
                crate::word_as(local),
                crate::word_as(offset)
            )
        );
        for axis in 0..3u32 {
            let value = float_at(e, local + 4 * axis);
            let magnitude = absolute(e, value as f64);
            e.mem.set_f32(local + 4 * axis, magnitude);
        }
        let radius = float_at(e, bound.addr() + 0x0c);
        let local_x = float_at(e, local);
        let local_y = float_at(e, local + 4);
        let local_z = float_at(e, local + 8);
        let past_x = store((x87_step(local_x as f64) - radius as f64).value());
        let past_y = store((x87_step(local_y as f64) - radius as f64).value());
        let past_z = store((x87_step(local_z as f64) - radius as f64).value());
        let half_x = e.get(this, BSOcclusionPlane::kHalfExtentX);
        let half_y = e.get(this, BSOcclusionPlane::kHalfExtentY);
        if less_or_unordered(half_x as f64, past_x as f64)
            || less_or_unordered(half_y as f64, past_z as f64)
        {
            return false;
        }
        if !matches!(
            (past_y as f64).partial_cmp(&e.global::<f64>(ZERO)),
            Some(Ordering::Less | Ordering::Equal)
        ) {
            return false;
        }
        let depth = absolute(e, past_y as f64);
        let ratio = store((x87_step(depth as f64) / radius as f64).value());
        let cosine = store(typed_call!(
            crate::crt::FAMILY,
            0x00ec_9f30,
            crate::crt::trig::cos(e, ratio as f64)
        ));
        let reach = store((x87_step(cosine as f64) * radius as f64).value());

        let reach = x87_m32(reach.to_bits());
        half_x as f64 >= x87_sub(x87_load32(local_x.to_bits()), reach)
            && half_y as f64 >= x87_sub(x87_load32(local_y.to_bits()), reach)
    })
}

#[allow(clippy::too_many_arguments)]
// Typed from 00c34ad0
pub fn debug_geometry(
    e: &mut Engine,
    this: Plane,
    view_x: f32,
    view_y: f32,
    view_z: f32,
    lines: Ptr,
    triangles: Ptr,
    red: f32,
    green: f32,
    blue: f32,
    alpha: f32,
    dim_triangles: u8,
) {
    e.with_stack(0x300, |e, stack| {
        let s = stack.addr();
        let vertices = s;
        let vertex = |n: u32| vertices + 0x0c * n;
        let view = s + 0x60;
        let direction = s + 0x6c;
        let up = s + 0x78;
        let scratch = |n: u32| s + 0x90 + 0x0c * n;
        e.mem.set_f32(view, view_x);
        e.mem.set_f32(view + 4, view_y);
        e.mem.set_f32(view + 8, view_z);

        typed_call!(
            FAMILY,
            0x00c3_5c10,
            get_vertices(e, this, Ptr::new(vertices))
        );

        let far_distance = float_at(e, DEBUG_FAR_DISTANCE);
        for corner in 0..4u32 {
            let offset = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(vertex(corner)),
                    crate::word_as(scratch(3 * corner)),
                    crate::word_as(view)
                )
            )
            .addr();
            copy_words(e, direction, offset, 3);
            typed_call!(
                crate::dispatch::FAMILY,
                0x004a_0c10,
                crate::dispatch::math::normalize(e, crate::word_as(direction))
            );
            let pushed = typed_call!(
                crate::dispatch::FAMILY,
                0x0045_bb20,
                crate::dispatch::math::times(
                    e,
                    crate::word_as(direction),
                    crate::word_as(scratch(3 * corner + 1)),
                    crate::word_as(far_distance)
                )
            )
            .addr();
            let far = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9e90,
                crate::pathing::point::add(
                    e,
                    crate::word_as(vertex(corner)),
                    crate::word_as(scratch(3 * corner + 2)),
                    crate::word_as(pushed)
                )
            )
            .addr();
            copy_words(e, vertex(4 + corner), far, 3);
        }

        let line_data = e.mem.u32(lines.addr() + 0xb8);
        let line_positions = e.mem.u32(line_data + 0x20);
        let line_colors = e.mem.u32(line_data + 0x28);
        let line_flags = e.mem.u32(line_data + 0x40);

        let marker_alpha = x87_quiet(alpha);
        let marker_color = [
            marker_alpha,
            marker_alpha,
            marker_alpha,
            float_at(e, DEBUG_MARKER_COLOR + 0x0c),
        ];
        let low = float_at(e, DEBUG_VALUE_LOW);
        let high = float_at(e, DEBUG_VALUE_HIGH);
        let dim = float_at(e, DEBUG_VALUE_DIM);
        let cull_result = e.get(this, BSOcclusionPlane::kCullResult);

        let write_color = |e: &mut Engine, address: u32, color: [f32; 4]| {
            for (n, component) in (0..).zip(&color) {
                e.mem.set_f32(address + 4 * n, *component);
            }
        };

        let mut line = 0u32;
        while line < DEBUG_LINE_COUNT {
            let color = if cull_result == 1 {
                if e.mem.u8(this.addr() + 0xe6 + line) != 0 {
                    [1.0, 1.0, low, alpha]
                } else {
                    [low, 1.0, low, alpha]
                }
            } else {
                [high, dim, dim, alpha]
            };
            for end in 0..2u32 {
                let slot = 2 * line + end;
                let corner = u32::from(DEBUG_LINE_CORNERS[slot as usize]);
                copy_words(e, line_positions + 0x0c * slot, vertex(corner), 3);
                write_color(e, line_colors + 0x10 * slot, color);
            }
            e.mem.set_u8(line_flags + 2 * line, 1);
            e.mem.set_u8(line_flags + 2 * line + 1, 0);
            line += 1;
        }

        if is_exact_occlusion_plane(e, this) {
            copy_words(e, up, this.addr() + ROTATION + 0x0c, 3);
            let marker_length = float_at(e, DEBUG_MARKER_LENGTH);
            for corner in [0u32, 3] {
                let scaled = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_bb20,
                    crate::dispatch::math::times(
                        e,
                        crate::word_as(up),
                        crate::word_as(scratch(0)),
                        crate::word_as(marker_length)
                    )
                )
                .addr();
                let end = typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9e90,
                    crate::pathing::point::add(
                        e,
                        crate::word_as(vertex(corner)),
                        crate::word_as(scratch(1)),
                        crate::word_as(scaled)
                    )
                )
                .addr();
                copy_words(e, line_positions + 0x0c * (2 * line), end, 3);
                write_color(e, line_colors + 0x10 * (2 * line), marker_color);
                let scaled = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_bb20,
                    crate::dispatch::math::times(
                        e,
                        crate::word_as(up),
                        crate::word_as(scratch(2)),
                        crate::word_as(marker_length)
                    )
                )
                .addr();
                let end = typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9ef0,
                    crate::pathing::point::subtract(
                        e,
                        crate::word_as(vertex(corner)),
                        crate::word_as(scratch(3)),
                        crate::word_as(scaled)
                    )
                )
                .addr();
                copy_words(e, line_positions + 0x0c * (2 * line + 1), end, 3);
                write_color(e, line_colors + 0x10 * (2 * line + 1), marker_color);
                e.mem.set_u8(line_flags + 2 * line, 1);
                e.mem.set_u8(line_flags + 2 * line + 1, 0);
                line += 1;
            }
        }
        while line < DEBUG_LINE_SLOTS {
            e.mem.set_u8(line_flags + 2 * line, 0);
            e.mem.set_u8(line_flags + 2 * line + 1, 0);
            line += 1;
        }

        let triangle_data = e.mem.u32(triangles.addr() + 0xb8);
        let triangle_positions = e.mem.u32(triangle_data + 0x20);
        let triangle_colors = e.mem.u32(triangle_data + 0x28);
        let triangle_alpha = if dim_triangles != 0 {
            float_at(e, DEBUG_TRIANGLE_ALPHA_SET)
        } else {
            low
        };
        let index_list = typed_call!(
            crate::scene::FAMILY,
            0x00a7_b850,
            crate::scene::helpers::tri_list(e, crate::word_as(triangle_data))
        );
        let color = [red, green, blue, triangle_alpha];
        let mut triangle = 0u32;
        while triangle < DEBUG_TRIANGLE_COUNT {
            for corner in 0..3u32 {
                let slot = 3 * triangle + corner;
                let source = u32::from(DEBUG_TRIANGLE_CORNERS[slot as usize]);
                copy_words(e, triangle_positions + 0x0c * slot, vertex(source), 3);
                write_color(e, triangle_colors + 0x10 * slot, color);
            }
            for corner in 0..3u32 {
                let slot = 3 * triangle + corner;
                e.mem.set_u16(index_list + 2 * slot, super::low_half(slot));
            }
            triangle += 1;
        }
        let last_index = super::low_half((triangle - 1) * 3 + 2);
        while triangle < DEBUG_TRIANGLE_SLOTS {
            for corner in 0..3u32 {
                e.mem
                    .set_u16(index_list + 2 * (3 * triangle + corner), last_index);
            }
            triangle += 1;
        }
    });
}
