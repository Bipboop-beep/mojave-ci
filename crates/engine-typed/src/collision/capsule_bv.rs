//! `NiCapsuleBV` (17 functions): construction, copying, cloning, streaming,
//! world-data update, viewer strings, and capsule-sphere, capsule-capsule, and capsule-triangle
//! intersection tests and contact finders.

use super::bounding_volume;
use super::bv_common::{
    append_formatted_viewer_string, copy_point, copy_words, dbl, intersector_find_volume, is_still,
    load_r, negated_bits, point_diff_store, spill_r, store_r, use_x87, NiCapsuleBV,
    BINARY_STREAM_READ, BINARY_STREAM_WRITE, DEFAULT_AXIS_X, DERIVATIVE_TIME_STEP,
    INTERSECTOR_CONTACT_NORMAL, INTERSECTOR_CONTACT_POINT, INTERSECTOR_CONTACT_TIME,
    INTERSECTOR_DESTRUCTOR, INTERSECTOR_FIND, INTERSECTOR_TYPE, LOAD_THREE_FLOATS, MEMORY_ALLOCATE,
    MEMORY_MANAGER, NI_TRIGON_GET_NORMAL, PSEUDODISTANCE_THRESHOLD, SAVE_THREE_FLOATS,
    STREAM_INPUT, STREAM_OUTPUT, TWO_DOUBLE, ZERO_POINT,
};
use super::distance;
use super::FAMILY;
use crate::native::{Main24, Real};
use crate::{dispatch, pathing, scene};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const NI_CAPSULE_BV_VTABLE: u32 = 0x010f_17d0;
const CAPSULE_BV_FORMAT: u32 = 0x010f_1800;

/// Moving-segment squared distances (converted in batch 020).
const SQR_DISTANCE_SEGMENT_MOVING_SEGMENT: u32 = 0x00ea_ff20;
const SQR_DISTANCE_TRIANGLE_MOVING_SEGMENT: u32 = 0x00eb_3230;

/// Intersector constructors (converted in batch 020).
const CAPSULE_SPHERE_INTERSECTOR_CTOR: u32 = 0x00ea_e9e0;
const CAPSULE_CAPSULE_INTERSECTOR_CTOR: u32 = 0x00ea_edc0;
const CAPSULE_TRI_INTERSECTOR_CONSTRUCTOR: u32 = 0x00eb_3750;

/// Static float/double constants used by `NiCapsuleBV`.
const APPROACH_THRESHOLD: u32 = 0x0101_1d78;
const PLANE_MARGIN: u32 = 0x0101_6978;
const MINIMUM_MOTION: u32 = 0x0101_dae8;

fn reach_bits<R: Real>(e: &Engine, capsule: u32) -> u32 {
    let extent = load_r::<R>(e, capsule.wrapping_add(0x1c));
    let radius = load_r::<R>(e, capsule.wrapping_add(0x38));
    let source = if radius < extent { 0x1c } else { 0x38 };
    x87_quiet_bits(e.mem.u32(capsule.wrapping_add(source)))
}

// Typed from 00e9f170
/// `NiCapsuleBV::operator==` (Xbox PDB).
pub fn equal(e: &mut Engine, this: Ptr<NiCapsuleBV>, other: Ptr<NiCapsuleBV>) -> bool {
    if e.vcall(other.addr(), 0xc, &args![]).u32() != 2 {
        return false;
    }
    typed_call!(
        FAMILY,
        0x00ea_e690,
        bounding_volume::capsule_equal(
            e,
            Ptr::new(other.addr().wrapping_add(0x20)),
            Ptr::new(this.addr().wrapping_add(0x20))
        )
    )
}

fn rebuild_capsule_in<R: Real>(e: &mut Engine, this: Ptr<NiCapsuleBV>) {
    let base = this.addr();
    let h = spill_r(load_r::<R>(e, base + 0x1c) - load_r::<R>(e, base + 0x38));
    let along = [
        (load_r::<R>(e, base + 0x10) * h).store(),
        (load_r::<R>(e, base + 0x14) * h).store(),
        (h * load_r::<R>(e, base + 0x18)).store(),
    ];
    let origin = [
        (load_r::<R>(e, base + 4) - R::load(along[0])).store(),
        (load_r::<R>(e, base + 8) - R::load(along[1])).store(),
        (load_r::<R>(e, base + 0xc) - R::load(along[2])).store(),
    ];
    e.set(this, NiCapsuleBV::m_kCapsule_origin_x, origin[0]);
    e.set(this, NiCapsuleBV::m_kCapsule_origin_y, origin[1]);
    e.set(this, NiCapsuleBV::m_kCapsule_origin_z, origin[2]);
    let along = [
        (load_r::<R>(e, base + 0x10) * h).store(),
        (load_r::<R>(e, base + 0x14) * h).store(),
        (h * load_r::<R>(e, base + 0x18)).store(),
    ];
    let two = dbl::<R>(e, TWO_DOUBLE);
    e.set(
        this,
        NiCapsuleBV::m_kCapsule_direction_x,
        (R::load(along[0]) * two).store(),
    );
    e.set(
        this,
        NiCapsuleBV::m_kCapsule_direction_y,
        (R::load(along[1]) * two).store(),
    );
    e.set(
        this,
        NiCapsuleBV::m_kCapsule_direction_z,
        (two * R::load(along[2])).store(),
    );
}

// Typed from 00e9f1b0
/// Rebuilds `m_kCapsule` segment from `m_kCenter`, `m_kAxis`, `m_fExtent`, and radius.
pub fn rebuild_capsule(e: &mut Engine, this: Ptr<NiCapsuleBV>) {
    if use_x87() {
        rebuild_capsule_in::<Main24>(e, this);
    } else {
        rebuild_capsule_in::<f64>(e, this);
    }
}

/// Copies center, axis, extent and radius (quieted) from `other` into `this`, then rebuilds capsule.
fn copy_fields_and_rebuild(e: &mut Engine, this: Ptr<NiCapsuleBV>, other: Ptr<NiCapsuleBV>) {
    copy_words(
        e,
        this.addr().wrapping_add(4),
        other.addr().wrapping_add(4),
        6,
    );
    let extent = x87_quiet_bits(e.get(other, NiCapsuleBV::m_fExtent));
    e.set(this, NiCapsuleBV::m_fExtent, extent);
    let radius = x87_quiet_bits(e.get(other, NiCapsuleBV::m_kCapsule_radius));
    e.set(this, NiCapsuleBV::m_kCapsule_radius, radius);
    typed_call!(FAMILY, 0x00e9_f1b0, rebuild_capsule(e, this));
}

// Typed from 00e9f280
/// `NiCapsuleBV::Copy` (Xbox PDB).
pub fn copy(e: &mut Engine, this: Ptr<NiCapsuleBV>, other: Ptr<NiCapsuleBV>) {
    copy_fields_and_rebuild(e, this, other);
}

fn update_world_data_in<R: Real>(
    e: &mut Engine,
    this: Ptr<NiCapsuleBV>,
    model: Ptr<NiCapsuleBV>,
    transform: Ptr,
) {
    let (m, t) = (model.addr(), transform.addr());
    let rotated = [
        ((load_r::<R>(e, m + 8) * load_r::<R>(e, t + 4)
            + load_r::<R>(e, t) * load_r::<R>(e, m + 4))
            + load_r::<R>(e, m + 0xc) * load_r::<R>(e, t + 8))
        .store(),
        ((load_r::<R>(e, m + 8) * load_r::<R>(e, t + 0x10)
            + load_r::<R>(e, t + 0xc) * load_r::<R>(e, m + 4))
            + load_r::<R>(e, m + 0xc) * load_r::<R>(e, t + 0x14))
        .store(),
        ((load_r::<R>(e, t + 0x1c) * load_r::<R>(e, m + 8)
            + load_r::<R>(e, m + 4) * load_r::<R>(e, t + 0x18))
            + load_r::<R>(e, m + 0xc) * load_r::<R>(e, t + 0x20))
        .store(),
    ];
    let scale = spill_r(load_r::<R>(e, t + 0x30));
    let scaled = [
        (R::load(rotated[0]) * scale).store(),
        (R::load(rotated[1]) * scale).store(),
        (scale * R::load(rotated[2])).store(),
    ];
    e.set(
        this,
        NiCapsuleBV::m_kCenter_x,
        (load_r::<R>(e, t + 0x24) + R::load(scaled[0])).store(),
    );
    e.set(
        this,
        NiCapsuleBV::m_kCenter_y,
        (load_r::<R>(e, t + 0x28) + R::load(scaled[1])).store(),
    );
    e.set(
        this,
        NiCapsuleBV::m_kCenter_z,
        (load_r::<R>(e, t + 0x2c) + R::load(scaled[2])).store(),
    );
    let axis = [
        ((load_r::<R>(e, m + 0x10) * load_r::<R>(e, t)
            + load_r::<R>(e, m + 0x14) * load_r::<R>(e, t + 4))
            + load_r::<R>(e, t + 8) * load_r::<R>(e, m + 0x18))
        .store(),
        ((load_r::<R>(e, m + 0x14) * load_r::<R>(e, t + 0x10)
            + load_r::<R>(e, t + 0xc) * load_r::<R>(e, m + 0x10))
            + load_r::<R>(e, m + 0x18) * load_r::<R>(e, t + 0x14))
        .store(),
        ((load_r::<R>(e, m + 0x10) * load_r::<R>(e, t + 0x18)
            + load_r::<R>(e, m + 0x14) * load_r::<R>(e, t + 0x1c))
            + load_r::<R>(e, t + 0x20) * load_r::<R>(e, m + 0x18))
        .store(),
    ];
    e.set(this, NiCapsuleBV::m_kAxis_x, axis[0]);
    e.set(this, NiCapsuleBV::m_kAxis_y, axis[1]);
    e.set(this, NiCapsuleBV::m_kAxis_z, axis[2]);
    let extent = (load_r::<R>(e, m + 0x1c) * load_r::<R>(e, t + 0x30)).store();
    e.set(this, NiCapsuleBV::m_fExtent, extent);
    let radius = (load_r::<R>(e, m + 0x38) * load_r::<R>(e, t + 0x30)).store();
    e.set(this, NiCapsuleBV::m_kCapsule_radius, radius);
    typed_call!(FAMILY, 0x00e9_f1b0, rebuild_capsule(e, this));
}

// Typed from 00e9f2c0
/// `NiCapsuleBV::UpdateWorldData` (Xbox PDB).
pub fn update_world_data(
    e: &mut Engine,
    this: Ptr<NiCapsuleBV>,
    model: Ptr<NiCapsuleBV>,
    transform: Ptr,
) {
    if use_x87() {
        update_world_data_in::<Main24>(e, this, model, transform);
    } else {
        update_world_data_in::<f64>(e, this, model, transform);
    }
}

// Typed from 00e9f400
/// Capsule-sphere `Find` test via `NiCapsuleSphereIntersector` (`00eae9e0`).
#[allow(clippy::too_many_arguments)]
pub fn capsule_sphere_find_intersect(
    e: &mut Engine,
    time: f32,
    first: Ptr,
    first_velocity: Ptr,
    second: Ptr,
    second_velocity: Ptr,
    out_time: Ptr,
    out_point: Ptr,
    want_normals: bool,
    out_normal: Ptr,
    out_normal_negated: Ptr,
) -> bool {
    intersector_find_volume(
        e,
        CAPSULE_SPHERE_INTERSECTOR_CTOR,
        0x48,
        time,
        first,
        first_velocity,
        second,
        second_velocity,
        out_time,
        out_point,
        want_normals,
        out_normal,
        out_normal_negated,
    )
}

// Typed from 00e9f510
/// Capsule-capsule `Find` test via `NiCapsuleCapsuleIntersector` (`00eaedc0`).
#[allow(clippy::too_many_arguments)]
pub fn capsule_capsule_find_intersect(
    e: &mut Engine,
    time: f32,
    first: Ptr,
    first_velocity: Ptr,
    second: Ptr,
    second_velocity: Ptr,
    out_time: Ptr,
    out_point: Ptr,
    want_normals: bool,
    out_normal: Ptr,
    out_normal_negated: Ptr,
) -> bool {
    intersector_find_volume(
        e,
        CAPSULE_CAPSULE_INTERSECTOR_CTOR,
        0x4c,
        time,
        first,
        first_velocity,
        second,
        second_velocity,
        out_time,
        out_point,
        want_normals,
        out_normal,
        out_normal_negated,
    )
}

fn capsule_sphere_test_in<R: Real>(
    e: &mut Engine,
    time: f32,
    capsule: Ptr<NiCapsuleBV>,
    capsule_velocity: Ptr,
    sphere: Ptr,
    sphere_velocity: Ptr,
) -> bool {
    e.with_stack(0x24, |e, frame| {
        let relative_at = frame.addr();
        let relative = point_diff_store::<R>(
            e,
            relative_at,
            sphere_velocity.addr(),
            capsule_velocity.addr(),
        );
        let outs = relative_at + 0xc;
        let segment_capsule = capsule.addr().wrapping_add(0x20);
        let dist = if is_still(e, relative) {
            typed_call!(
                FAMILY,
                0x00ea_f1f0,
                distance::point_segment(
                    e,
                    Ptr::new(sphere.addr().wrapping_add(4)),
                    Ptr::new(segment_capsule),
                    Ptr::new(outs)
                )
            )
        } else {
            e.with_stack(0x18, |e, segment| {
                let scale = R::load(time.to_bits());
                copy_point(e, segment.addr(), sphere.addr().wrapping_add(4));
                store_r(e, segment.addr() + 0xc, R::load(relative[0]) * scale);
                store_r(e, segment.addr() + 0x10, R::load(relative[1]) * scale);
                store_r(e, segment.addr() + 0x14, scale * R::load(relative[2]));
                typed_call!(
                    FAMILY,
                    0x00ea_f310,
                    distance::segment_segment(
                        e,
                        segment,
                        Ptr::new(segment_capsule),
                        Ptr::new(outs),
                        Ptr::new(outs + 4)
                    )
                )
            })
        };
        let dist = spill_r(R::narrow(dist));
        let reach = spill_r(
            load_r::<R>(e, capsule.addr().wrapping_add(0x38))
                + load_r::<R>(e, sphere.addr().wrapping_add(0x10)),
        );
        let reach_squared = spill_r(reach * reach);
        dist <= reach_squared
    })
}

// Typed from 00e9f620
/// `NiCapsuleBV::CapsuleSphereTestIntersect` (Xbox PDB).
pub fn capsule_sphere_test_intersect(
    e: &mut Engine,
    time: f32,
    capsule: Ptr<NiCapsuleBV>,
    capsule_velocity: Ptr,
    sphere: Ptr,
    sphere_velocity: Ptr,
) -> bool {
    if use_x87() {
        capsule_sphere_test_in::<Main24>(
            e,
            time,
            capsule,
            capsule_velocity,
            sphere,
            sphere_velocity,
        )
    } else {
        capsule_sphere_test_in::<f64>(e, time, capsule, capsule_velocity, sphere, sphere_velocity)
    }
}

fn capsule_capsule_test_in<R: Real>(
    e: &mut Engine,
    time: f32,
    first: Ptr<NiCapsuleBV>,
    first_velocity: Ptr,
    second: Ptr<NiCapsuleBV>,
    second_velocity: Ptr,
) -> bool {
    e.with_stack(0x30, |e, frame| {
        let relative_at = frame.addr();
        let relative = point_diff_store::<R>(
            e,
            relative_at,
            second_velocity.addr(),
            first_velocity.addr(),
        );
        let outs = relative_at + 0xc;
        let first_segment = first.addr().wrapping_add(0x20);
        let second_segment = second.addr().wrapping_add(0x20);
        let dist = if is_still(e, relative) {
            typed_call!(
                FAMILY,
                0x00ea_f310,
                distance::segment_segment(
                    e,
                    Ptr::new(first_segment),
                    Ptr::new(second_segment),
                    Ptr::new(outs),
                    Ptr::new(outs + 4)
                )
            )
        } else {
            e.with_stack(0x24, |e, block| {
                let scale = R::load(time.to_bits());
                copy_words(e, block.addr(), second_segment, 6);
                store_r(e, block.addr() + 0x18, R::load(relative[0]) * scale);
                store_r(e, block.addr() + 0x1c, R::load(relative[1]) * scale);
                store_r(e, block.addr() + 0x20, scale * R::load(relative[2]));
                e.call(
                    SQR_DISTANCE_SEGMENT_MOVING_SEGMENT,
                    &args![first_segment, block, outs, outs + 4, outs + 8],
                )
                .f64()
            })
        };
        let dist = spill_r(R::narrow(dist));
        let reach = spill_r(
            load_r::<R>(e, first.addr().wrapping_add(0x38))
                + load_r::<R>(e, second.addr().wrapping_add(0x38)),
        );
        let reach_squared = spill_r(reach * reach);
        dist <= reach_squared
    })
}

// Typed from 00e9f760
/// Capsule-capsule intersection test.
pub fn capsule_capsule_test_intersect(
    e: &mut Engine,
    time: f32,
    first: Ptr<NiCapsuleBV>,
    first_velocity: Ptr,
    second: Ptr<NiCapsuleBV>,
    second_velocity: Ptr,
) -> bool {
    if use_x87() {
        capsule_capsule_test_in::<Main24>(e, time, first, first_velocity, second, second_velocity)
    } else {
        capsule_capsule_test_in::<f64>(e, time, first, first_velocity, second, second_velocity)
    }
}

#[allow(clippy::too_many_arguments)]
fn capsule_tri_test_in<R: Real>(
    e: &mut Engine,
    time: f32,
    capsule: Ptr<NiCapsuleBV>,
    capsule_velocity: Ptr,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    triangle_velocity: Ptr,
) -> bool {
    e.with_stack(0x88, |e, frame| {
        let sp = |offset: u32| frame.addr() + 0x88 - offset;
        let cap = capsule.addr();
        let vertex = first.addr();
        let triangle = sp(0x48);
        copy_point(e, triangle, vertex);
        let edge0 = point_diff_store::<R>(e, sp(0x3c), second.addr(), vertex);
        let edge1 = point_diff_store::<R>(e, sp(0x30), third.addr(), vertex);
        let relative = point_diff_store::<R>(
            e,
            sp(0x54),
            capsule_velocity.addr(),
            triangle_velocity.addr(),
        );
        let a = edge0.map(R::load);
        let b = edge1.map(R::load);
        let normal = [
            (b[2] * a[1] - b[1] * a[2]).store(),
            (a[2] * b[0] - b[2] * a[0]).store(),
            (a[0] * b[1] - b[0] * a[1]).store(),
        ];
        let unit = sp(0x84);
        for (axis, word) in (0u32..).zip(normal.iter()) {
            e.mem.set_u32(unit + 4 * axis, negated_bits(*word));
        }
        let u = [
            load_r::<R>(e, unit),
            load_r::<R>(e, unit + 4),
            load_r::<R>(e, unit + 8),
        ];
        let center_distance = spill_r(
            load_r::<R>(e, cap + 0xc) * u[2]
                + (load_r::<R>(e, cap + 4) * u[0] + load_r::<R>(e, cap + 8) * u[1]),
        );
        let reach = R::load(reach_bits::<R>(e, cap));
        let vertex_distance = spill_r(
            (load_r::<R>(e, vertex) * u[0] + u[1] * load_r::<R>(e, vertex + 4))
                + load_r::<R>(e, vertex + 8) * u[2],
        );
        let plane_distance = spill_r(center_distance - vertex_distance);
        let distance_squared = plane_distance * plane_distance;
        let normal_squared = spill_r((u[1] * u[1] + u[0] * u[0]) + u[2] * u[2]);
        let spread = spill_r((normal_squared * reach) * reach);
        if spread < distance_squared {
            typed_call!(
                dispatch::FAMILY,
                0x004a_0c10,
                dispatch::math::normalize(e, Ptr::new(unit))
            );
            let u = [
                load_r::<R>(e, unit),
                load_r::<R>(e, unit + 4),
                load_r::<R>(e, unit + 8),
            ];
            let against = vertex_distance < center_distance;
            let speed = spill_r(
                (u[1] * R::load(relative[1]) + u[0] * R::load(relative[0]))
                    + u[2] * R::load(relative[2]),
            );
            let threshold = load_r::<R>(e, APPROACH_THRESHOLD);
            if against {
                if speed >= threshold {
                    return false;
                }
            } else if speed <= threshold {
                return false;
            }
            let along = [
                (u[0] * reach).store(),
                (u[1] * reach).store(),
                (reach * u[2]).store(),
            ];
            let mut near = [0u32; 3];
            for (axis, (slot, step_word)) in (0u32..).zip(near.iter_mut().zip(along)) {
                let center = load_r::<R>(e, cap + 4 + 4 * axis);
                let step = R::load(step_word);
                *slot = if against {
                    center - step
                } else {
                    center + step
                }
                .store();
                e.mem.set_u32(sp(0x6c) + 4 * axis, *slot);
            }
            for (axis, word) in (0u32..).zip(near.iter()) {
                e.mem.set_u32(unit + 4 * axis, *word);
            }
            let plane_constant = spill_r(
                (load_r::<R>(e, vertex) * u[0] + u[1] * load_r::<R>(e, vertex + 4))
                    + load_r::<R>(e, vertex + 8) * u[2],
            );
            let plane = plane_constant + dbl::<R>(e, PLANE_MARGIN);
            let height = spill_r(
                (R::load(near[1]) * u[1] + R::load(near[0]) * u[0]) + R::load(near[2]) * u[2],
            );
            if height > plane {
                let t = R::load(time.to_bits());
                let moved = [
                    (R::load(relative[0]) * t).store(),
                    (R::load(relative[1]) * t).store(),
                    (R::load(relative[2]) * t).store(),
                ];
                let later = [0u32, 1, 2].map(|axis| {
                    (R::load(moved[axis as usize]) + load_r::<R>(e, unit + 4 * axis)).store()
                });
                let later_height = spill_r(
                    u[2] * R::load(later[2])
                        + (u[0] * R::load(later[0]) + u[1] * R::load(later[1])),
                );
                if later_height > plane {
                    return false;
                }
            }
        }
        let segment = cap + 0x20;
        let dist = if is_still(e, relative) {
            typed_call!(
                FAMILY,
                0x00eb_1d20,
                distance::segment_triangle(
                    e,
                    Ptr::new(segment),
                    Ptr::new(triangle),
                    Ptr::new(sp(0x5c)),
                    Ptr::new(sp(0x60)),
                    Ptr::new(sp(0x88))
                )
            )
        } else {
            let t = R::load(time.to_bits());
            let block = sp(0x24);
            copy_words(e, block, segment, 6);
            store_r(e, block + 0x18, R::load(relative[0]) * t);
            store_r(e, block + 0x1c, R::load(relative[1]) * t);
            store_r(e, block + 0x20, t * R::load(relative[2]));
            e.call(
                SQR_DISTANCE_TRIANGLE_MOVING_SEGMENT,
                &args![triangle, block, sp(0x60), sp(0x88), sp(0x58), sp(0x5c)],
            )
            .f64()
        };
        let dist = spill_r(R::narrow(dist));
        let radius = load_r::<R>(e, cap + 0x38);
        dist <= radius * radius
    })
}

// Typed from 00e9f8c0
/// Capsule-triangle intersection test.
#[allow(clippy::too_many_arguments)]
pub fn capsule_tri_test_intersect(
    e: &mut Engine,
    time: f32,
    capsule: Ptr<NiCapsuleBV>,
    capsule_velocity: Ptr,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    triangle_velocity: Ptr,
) -> bool {
    if use_x87() {
        capsule_tri_test_in::<Main24>(
            e,
            time,
            capsule,
            capsule_velocity,
            first,
            second,
            third,
            triangle_velocity,
        )
    } else {
        capsule_tri_test_in::<f64>(
            e,
            time,
            capsule,
            capsule_velocity,
            first,
            second,
            third,
            triangle_velocity,
        )
    }
}

#[allow(clippy::too_many_arguments)]
fn capsule_tri_find_in<R: Real>(
    e: &mut Engine,
    time: f32,
    capsule: Ptr<NiCapsuleBV>,
    capsule_velocity: Ptr,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    triangle_velocity: Ptr,
    out_time: Ptr,
    out_point: Ptr,
    want_normals: bool,
    out_normal: Ptr,
    out_normal_negated: Ptr,
) -> bool {
    e.with_stack(0x10c, |e, frame| {
        let sp = |offset: u32| frame.addr() + 0x10c - offset;
        let cap = capsule.addr();
        let vertex = first.addr();
        let radius = load_r::<R>(e, cap + 0x38);
        let radius_squared = spill_r(radius * radius);
        let segment = sp(0xd0);
        copy_words(e, segment, cap + 0x20, 6);
        let triangle = sp(0xac);
        copy_point(e, triangle, vertex);
        let edge0 = point_diff_store::<R>(e, sp(0xa0), second.addr(), vertex);
        let edge1 = point_diff_store::<R>(e, sp(0x94), third.addr(), vertex);
        let dist = typed_call!(
            FAMILY,
            0x00eb_1d20,
            distance::segment_triangle(
                e,
                Ptr::new(segment),
                Ptr::new(triangle),
                Ptr::new(sp(0x84)),
                Ptr::new(sp(0x80)),
                Ptr::new(sp(0x7c))
            )
        );
        let difference = spill_r(R::narrow(dist) - radius_squared);
        if difference <= R::ZERO {
            e.mem.set_u32(out_time.addr(), 0);
            let t = load_r::<R>(e, sp(0x7c));
            let along1 = [
                (load_r::<R>(e, sp(0x94)) * t).store(),
                (load_r::<R>(e, sp(0x90)) * t).store(),
                (t * load_r::<R>(e, sp(0x8c))).store(),
            ];
            let s = load_r::<R>(e, sp(0x80));
            let along0 = [
                (load_r::<R>(e, sp(0xa0)) * s).store(),
                (load_r::<R>(e, sp(0x9c)) * s).store(),
                (s * load_r::<R>(e, sp(0x98))).store(),
            ];
            let on_edge0 = [0u32, 1, 2].map(|axis| {
                (load_r::<R>(e, triangle + 4 * axis) + R::load(along0[axis as usize])).store()
            });
            for axis in 0..3u32 {
                let idx = axis as usize;
                store_r(
                    e,
                    out_point.addr().wrapping_add(4 * axis),
                    R::load(on_edge0[idx]) + R::load(along1[idx]),
                );
            }
            if !want_normals {
                return true;
            }
            let normal = e
                .call(NI_TRIGON_GET_NORMAL, &args![triangle, sp(0xdc)])
                .u32();
            copy_point(e, out_normal_negated.addr(), normal);
            for axis in 0..3u32 {
                let word = e.mem.u32(out_normal_negated.addr().wrapping_add(4 * axis));
                e.mem
                    .set_u32(out_normal.addr().wrapping_add(4 * axis), negated_bits(word));
            }
            return true;
        }

        let relative = point_diff_store::<R>(
            e,
            sp(0x10c),
            capsule_velocity.addr(),
            triangle_velocity.addr(),
        );
        for (axis, word) in (0u32..).zip(relative.iter()) {
            e.mem.set_u32(sp(0xb8) + 4 * axis, *word);
        }
        let r = relative.map(R::load);
        let speed_squared = spill_r((r[0] * r[0] + r[1] * r[1]) + r[2] * r[2]);
        let motion = speed_squared * R::load(time.to_bits());
        if motion <= dbl::<R>(e, MINIMUM_MOTION) {
            return false;
        }
        let a = edge0.map(R::load);
        let b = edge1.map(R::load);
        let normal = [
            (a[1] * b[2] - a[2] * b[1]).store(),
            (a[2] * b[0] - b[2] * a[0]).store(),
            (b[1] * a[0] - a[1] * b[0]).store(),
        ];
        let unit = sp(0xfc);
        for (axis, word) in (0u32..).zip(normal.iter()) {
            e.mem.set_u32(unit + 4 * axis, negated_bits(*word));
        }
        let u = [
            load_r::<R>(e, unit),
            load_r::<R>(e, unit + 4),
            load_r::<R>(e, unit + 8),
        ];
        let center_distance = spill_r(
            load_r::<R>(e, cap + 0xc) * u[2]
                + (load_r::<R>(e, cap + 8) * u[1] + u[0] * load_r::<R>(e, cap + 4)),
        );
        let reach_word = reach_bits::<R>(e, cap);
        let reach = R::load(reach_word);
        let vertex_distance = spill_r(
            (u[0] * load_r::<R>(e, vertex) + load_r::<R>(e, vertex + 4) * u[1])
                + u[2] * load_r::<R>(e, vertex + 8),
        );
        let plane_distance = spill_r(center_distance - vertex_distance);
        let distance_squared = plane_distance * plane_distance;
        let normal_squared = spill_r(u[2] * u[2] + (u[1] * u[1] + u[0] * u[0]));
        let spread = spill_r((normal_squared * reach) * reach);
        if spread < distance_squared {
            typed_call!(
                dispatch::FAMILY,
                0x004a_0c10,
                dispatch::math::normalize(e, Ptr::new(unit))
            );
            let against = vertex_distance < center_distance;
            let speed = spill_r(
                (load_r::<R>(e, unit) * load_r::<R>(e, sp(0x10c))
                    + load_r::<R>(e, unit + 4) * load_r::<R>(e, sp(0x108)))
                    + load_r::<R>(e, unit + 8) * load_r::<R>(e, sp(0x104)),
            );
            let threshold = load_r::<R>(e, APPROACH_THRESHOLD);
            if against {
                if speed >= threshold {
                    return false;
                }
            } else if speed <= threshold {
                return false;
            }
            let scaled = typed_call!(
                pathing::FAMILY,
                0x004a_3760,
                pathing::point::scaled(
                    e,
                    Ptr::new(sp(0xdc)),
                    f32::from_bits(reach_word),
                    Ptr::new(unit)
                )
            )
            .addr();
            let near = if against {
                typed_call!(
                    pathing::FAMILY,
                    0x0043_9ef0,
                    pathing::point::subtract(
                        e,
                        Ptr::new(cap + 4),
                        Ptr::new(sp(0xf0)),
                        Ptr::new(scaled)
                    )
                )
                .addr()
            } else {
                typed_call!(
                    pathing::FAMILY,
                    0x0043_9e90,
                    pathing::point::add(e, Ptr::new(cap + 4), Ptr::new(sp(0xf0)), Ptr::new(scaled))
                )
                .addr()
            };
            let near_point = sp(0x10c);
            copy_point(e, near_point, near);
            let u = [
                load_r::<R>(e, unit),
                load_r::<R>(e, unit + 4),
                load_r::<R>(e, unit + 8),
            ];
            let plane_constant = spill_r(
                (u[0] * load_r::<R>(e, vertex) + load_r::<R>(e, vertex + 4) * u[1])
                    + u[2] * load_r::<R>(e, vertex + 8),
            );
            let plane = plane_constant + dbl::<R>(e, PLANE_MARGIN);
            let height = spill_r(
                (u[0] * load_r::<R>(e, near_point) + u[1] * load_r::<R>(e, near_point + 4))
                    + u[2] * load_r::<R>(e, near_point + 8),
            );
            if height > plane {
                let time_bits = x87_quiet_bits(time.to_bits());
                let travelled = typed_call!(
                    pathing::FAMILY,
                    0x004a_3760,
                    pathing::point::scaled(
                        e,
                        Ptr::new(sp(0x78)),
                        f32::from_bits(time_bits),
                        Ptr::new(sp(0xb8))
                    )
                )
                .addr();
                let later = sp(0xdc);
                store_r(
                    e,
                    later,
                    load_r::<R>(e, near_point) + load_r::<R>(e, travelled),
                );
                store_r(
                    e,
                    later + 4,
                    load_r::<R>(e, travelled + 4) + load_r::<R>(e, near_point + 4),
                );
                store_r(
                    e,
                    later + 8,
                    load_r::<R>(e, travelled + 8) + load_r::<R>(e, near_point + 8),
                );
                let later_height =
                    typed_call!(leaf::FAMILY, 0x004b_6190, leaf::point3_dot(e, unit, later));
                if R::narrow(f64::from(later_height)) > plane {
                    return false;
                }
            }
        }

        let intersector = sp(0x6c);
        let maximum_time = x87_quiet_bits(time.to_bits());
        let step = x87_quiet_bits(e.mem.u32(DERIVATIVE_TIME_STEP));
        let threshold = x87_quiet_bits(e.mem.u32(PSEUDODISTANCE_THRESHOLD));
        e.call(
            CAPSULE_TRI_INTERSECTOR_CONSTRUCTOR,
            &args![
                intersector,
                capsule,
                first,
                second,
                third,
                maximum_time,
                step,
                threshold,
                0x20u32
            ],
        );
        e.call(
            INTERSECTOR_FIND,
            &args![intersector, capsule_velocity, triangle_velocity],
        );
        let contact_time = e.call(INTERSECTOR_CONTACT_TIME, &args![intersector]).f64();
        e.mem.set_u32(out_time.addr(), x87_store32(contact_time));
        if e.call(INTERSECTOR_TYPE, &args![intersector]).u32() != 3
            && e.call(INTERSECTOR_TYPE, &args![intersector]).u32() != 2
        {
            e.call(INTERSECTOR_DESTRUCTOR, &args![intersector]);
            return false;
        }
        let point = e.call(INTERSECTOR_CONTACT_POINT, &args![intersector]).u32();
        copy_point(e, out_point.addr(), point);
        if want_normals {
            let normal = e
                .call(INTERSECTOR_CONTACT_NORMAL, &args![intersector])
                .u32();
            copy_point(e, out_normal.addr(), normal);
            for axis in 0..3u32 {
                let word = e.mem.u32(out_normal.addr().wrapping_add(4 * axis));
                e.mem.set_u32(
                    out_normal_negated.addr().wrapping_add(4 * axis),
                    negated_bits(word),
                );
            }
        }
        e.call(INTERSECTOR_DESTRUCTOR, &args![intersector]);
        true
    })
}

// Typed from 00e9fdc0
/// Capsule-triangle contact finder.
#[allow(clippy::too_many_arguments)]
pub fn capsule_tri_find_intersect(
    e: &mut Engine,
    time: f32,
    capsule: Ptr<NiCapsuleBV>,
    capsule_velocity: Ptr,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    triangle_velocity: Ptr,
    out_time: Ptr,
    out_point: Ptr,
    want_normals: bool,
    out_normal: Ptr,
    out_normal_negated: Ptr,
) -> bool {
    if use_x87() {
        capsule_tri_find_in::<Main24>(
            e,
            time,
            capsule,
            capsule_velocity,
            first,
            second,
            third,
            triangle_velocity,
            out_time,
            out_point,
            want_normals,
            out_normal,
            out_normal_negated,
        )
    } else {
        capsule_tri_find_in::<f64>(
            e,
            time,
            capsule,
            capsule_velocity,
            first,
            second,
            third,
            triangle_velocity,
            out_time,
            out_point,
            want_normals,
            out_normal,
            out_normal_negated,
        )
    }
}

fn initialize_default(e: &mut Engine, block: u32) {
    let created: Ptr<NiCapsuleBV> = Ptr::new(block);
    e.set(created, NiCapsuleBV::m_fExtent, 1.0f32.to_bits());
    copy_point(e, block + 4, ZERO_POINT);
    e.set(created, NiCapsuleBV::m_kCapsule_radius, 1.0f32.to_bits());
    copy_point(e, block + 0x10, DEFAULT_AXIS_X);
    e.set(created, NiCapsuleBV::m_vtable, NI_CAPSULE_BV_VTABLE);
    typed_call!(FAMILY, 0x00e9_f1b0, rebuild_capsule(e, created));
}

// Typed from 00ea04b0
/// `NiCapsuleBV` stream loader.
pub fn load_from_stream(e: &mut Engine, stream: Ptr) -> Ptr<NiCapsuleBV> {
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x3cu32])
        .u32();
    if block != 0 {
        initialize_default(e, block);
    }
    e.vcall(block, 0, &args![stream]);
    Ptr::new(block)
}

// Typed from 00ea0540
/// `NiCapsuleBV::LoadBinary` (Xbox PDB).
pub fn load_binary(e: &mut Engine, this: Ptr<NiCapsuleBV>, stream: Ptr) {
    typed_call!(
        scene::FAMILY,
        0x00a8_9af0,
        scene::helpers::nothing(e, Ptr::new(this.addr()), stream.addr())
    );
    e.call(LOAD_THREE_FLOATS, &args![this.addr() + 4, stream]);
    e.call(LOAD_THREE_FLOATS, &args![this.addr() + 0x10, stream]);
    for field in [0x1cu32, 0x38] {
        let reader = e.mem.u32(stream.addr().wrapping_add(STREAM_INPUT));
        super::bv_common::stream_transfer(e, reader, BINARY_STREAM_READ, this.addr() + field, 4);
    }
    typed_call!(FAMILY, 0x00e9_f1b0, rebuild_capsule(e, this));
}

// Typed from 00ea05c0
/// `NiCapsuleBV::SaveBinary` (Xbox PDB).
pub fn save_binary(e: &mut Engine, this: Ptr<NiCapsuleBV>, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00e9_cb10,
        bounding_volume::save_binary(e, Ptr::new(this.addr()), stream)
    );
    e.call(SAVE_THREE_FLOATS, &args![this.addr() + 4, stream]);
    e.call(SAVE_THREE_FLOATS, &args![this.addr() + 0x10, stream]);
    for field in [0x1cu32, 0x38] {
        let writer = e.mem.u32(stream.addr().wrapping_add(STREAM_OUTPUT));
        super::bv_common::stream_transfer(e, writer, BINARY_STREAM_WRITE, this.addr() + field, 4);
    }
}

// Typed from 00ea0640
/// `NiCapsuleBV` copy constructor.
pub fn copy_construct(
    e: &mut Engine,
    this: Ptr<NiCapsuleBV>,
    other: Ptr<NiCapsuleBV>,
) -> Ptr<NiCapsuleBV> {
    e.set(this, NiCapsuleBV::m_vtable, NI_CAPSULE_BV_VTABLE);
    copy_fields_and_rebuild(e, this, other);
    this
}

// Typed from 00ea0690
/// `NiCapsuleBV::Create` (Xbox PDB).
pub fn create(e: &mut Engine) -> Ptr<NiCapsuleBV> {
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x3cu32])
        .u32();
    if block == 0 {
        return Ptr::NULL;
    }
    initialize_default(e, block);
    Ptr::new(block)
}

// Typed from 00ea0700
/// `NiCapsuleBV::Clone` (Xbox PDB).
pub fn clone(e: &mut Engine, this: Ptr<NiCapsuleBV>) -> Ptr<NiCapsuleBV> {
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x3cu32])
        .u32();
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        FAMILY,
        0x00ea_0640,
        copy_construct(e, Ptr::new(block), this)
    )
}

// Typed from 00ea0730
/// `NiCapsuleBV::AddViewerStrings` (Xbox PDB).
pub fn add_viewer_strings(e: &mut Engine, _this: Ptr<NiCapsuleBV>, name: Ptr, strings: Ptr) {
    append_formatted_viewer_string(e, name, 0xe, CAPSULE_BV_FORMAT, strings);
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e9_f170, equal(Ptr<NiCapsuleBV>, Ptr<NiCapsuleBV>) -> bool),
        entry!(0x00e9_f1b0, rebuild_capsule(Ptr<NiCapsuleBV>)),
        entry!(0x00e9_f280, copy(Ptr<NiCapsuleBV>, Ptr<NiCapsuleBV>)),
        entry!(0x00e9_f2c0, update_world_data(Ptr<NiCapsuleBV>, Ptr<NiCapsuleBV>, Ptr)),
        entry!(0x00e9_f400, capsule_sphere_find_intersect(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, bool, Ptr, Ptr) -> bool),
        entry!(0x00e9_f510, capsule_capsule_find_intersect(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, bool, Ptr, Ptr) -> bool),
        entry!(0x00e9_f620, capsule_sphere_test_intersect(f32, Ptr<NiCapsuleBV>, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00e9_f760, capsule_capsule_test_intersect(f32, Ptr<NiCapsuleBV>, Ptr, Ptr<NiCapsuleBV>, Ptr) -> bool),
        entry!(0x00e9_f8c0, capsule_tri_test_intersect(f32, Ptr<NiCapsuleBV>, Ptr, Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00e9_fdc0, capsule_tri_find_intersect(f32, Ptr<NiCapsuleBV>, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, bool, Ptr, Ptr) -> bool),
        entry!(0x00ea_04b0, load_from_stream(Ptr) -> Ptr<NiCapsuleBV>),
        entry!(0x00ea_0540, load_binary(Ptr<NiCapsuleBV>, Ptr)),
        entry!(0x00ea_05c0, save_binary(Ptr<NiCapsuleBV>, Ptr)),
        entry!(0x00ea_0640, copy_construct(Ptr<NiCapsuleBV>, Ptr<NiCapsuleBV>) -> Ptr<NiCapsuleBV>),
        entry!(0x00ea_0690, create() -> Ptr<NiCapsuleBV>),
        entry!(0x00ea_0700, clone(Ptr<NiCapsuleBV>) -> Ptr<NiCapsuleBV>),
        entry!(0x00ea_0730, add_viewer_strings(Ptr<NiCapsuleBV>, Ptr, Ptr)),
    ]
}
