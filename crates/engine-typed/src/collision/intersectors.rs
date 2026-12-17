//! `NiBoxCapsuleIntersector`, `NiBoxSphereIntersector`, `NiCapsuleCapsuleIntersector`,
//! `NiCapsuleSphereIntersector`, and `NiCapsuleTriIntersector` (`Pseudodistance` and
//! `ComputeContactInformation`, 10 functions).

use super::box_bv;
use super::bv_common::{
    copy_words, dbl, load_r, motion_r, move_point_r, spill_r, store_r, use_x87, DEFAULT_AXIS_Z,
    HALF_DOUBLE, NI_SEGMENT_GET_POINT, NI_TRIGON_GET_NORMAL, ONE_DOUBLE,
};
use super::distance;
use super::FAMILY;
use crate::native::{Main24, Real};
use crate::{cell_refs, dispatch};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// Point-box (`00eb42e0`) and segment-box (`00eb50f0`) squared distance (converted in batch 020).
const SQR_DISTANCE_POINT_BOX: u32 = 0x00eb_42e0;
const SQR_DISTANCE_SEGMENT_BOX: u32 = 0x00eb_50f0;

/// Speed-difference thresholds `-1e-5` (`010d5368`) and `1e-5` (`010718c0`) in `NiBoxSphereIntersector`.
const SPEED_LOW_THRESHOLD: u32 = 0x010d_5368;
const SPEED_HIGH_THRESHOLD: u32 = 0x0107_18c0;

/// `velocity * time` in the `v.x * t`, `v.y * t`, `v.z * t` operand order used for the first
/// moved volume of `Pseudodistance`.
fn motion_first_r<R: Real>(e: &Engine, velocity: u32, time: R) -> [u32; 3] {
    [
        (load_r::<R>(e, velocity) * time).store(),
        (load_r::<R>(e, velocity.wrapping_add(4)) * time).store(),
        (load_r::<R>(e, velocity.wrapping_add(8)) * time).store(),
    ]
}

/// Final `squared * inv_radius_sqr - 1.0`, stored and reloaded.
fn finish_pseudodistance<R: Real>(e: &Engine, squared: f64, inv_radius_sqr_at: u32) -> f64 {
    let scaled = R::narrow(squared) * load_r::<R>(e, inv_radius_sqr_at);
    let one = dbl::<R>(e, ONE_DOUBLE);
    spill_r(scaled - one).wide()
}

/// Side flag of one box parameter: -1 on negative face, +1 on positive face, 0 otherwise.
fn box_side_flag<R: Real>(e: &Engine, parameter: u32, extent: u32) -> i32 {
    let value = load_r::<R>(e, parameter);
    if -load_r::<R>(e, extent) == value {
        -1
    } else if load_r::<R>(e, extent) == value {
        1
    } else {
        0
    }
}

/// Adds `parameter` times `axis` to `point` in `R`.
fn add_along_axis<R: Real>(e: &mut Engine, point: u32, axis: u32, parameter: u32, swap_z: bool) {
    let p = load_r::<R>(e, parameter);
    let offset = [
        (load_r::<R>(e, axis) * p).store(),
        (load_r::<R>(e, axis + 4) * p).store(),
        (p * load_r::<R>(e, axis + 8)).store(),
    ];
    for (component, word) in (0u32..).zip(offset.iter()) {
        let slot = point + 4 * component;
        let sum = if swap_z && component == 2 {
            R::load(*word) + load_r::<R>(e, slot)
        } else {
            load_r::<R>(e, slot) + R::load(*word)
        };
        store_r(e, slot, sum);
    }
}

fn squared_speed_r<R: Real>(e: &Engine, v: u32) -> R {
    let x = load_r::<R>(e, v);
    let y = load_r::<R>(e, v.wrapping_add(4));
    let z = load_r::<R>(e, v.wrapping_add(8));
    let plane = x * x + y * y;
    z * z + plane
}

fn box_capsule_pseudodistance_in<R: Real>(
    e: &mut Engine,
    base: u32,
    box_vel: u32,
    cap_vel: u32,
    time: f32,
) -> f64 {
    let t = R::load(time.to_bits());
    e.with_stack(0x58, |e, locals| {
        let segment = locals.addr();
        let box_copy = segment + 0x18;
        let segment_parameter = box_copy + 0x3c;
        let box_volume = e.mem.u32(base + 0x38).wrapping_add(4);
        copy_words(e, box_copy, box_volume, 15);
        let shift = motion_first_r::<R>(e, box_vel, t);
        move_point_r::<R>(e, box_copy, shift);
        let capsule_segment = e.mem.u32(base + 0x3c).wrapping_add(0x20);
        copy_words(e, segment, capsule_segment, 6);
        let shift = motion_r::<R>(e, cap_vel, t);
        move_point_r::<R>(e, segment, shift);
        let squared = e
            .call(
                SQR_DISTANCE_SEGMENT_BOX,
                &args![
                    segment,
                    box_copy,
                    segment_parameter,
                    base + 0x44,
                    base + 0x48,
                    base + 0x4c
                ],
            )
            .f64();
        finish_pseudodistance::<R>(e, squared, base + 0x40)
    })
}

// Typed from 00eb38f0
/// `NiBoxCapsuleIntersector::Pseudodistance` (Xbox PDB).
pub fn box_capsule_pseudodistance(
    e: &mut Engine,
    this: Ptr,
    box_velocity: Ptr,
    capsule_velocity: Ptr,
    time: f32,
) -> f64 {
    if use_x87() {
        box_capsule_pseudodistance_in::<Main24>(
            e,
            this.addr(),
            box_velocity.addr(),
            capsule_velocity.addr(),
            time,
        )
    } else {
        box_capsule_pseudodistance_in::<f64>(
            e,
            this.addr(),
            box_velocity.addr(),
            capsule_velocity.addr(),
            time,
        )
    }
}

fn box_capsule_contact_in<R: Real>(e: &mut Engine, base: u32, box_vel: u32, cap_vel: u32) {
    let point = base + 0x20;
    let contact = load_r::<R>(e, base + 0x1c);
    let shift = motion_r::<R>(e, box_vel, contact);
    let center = e.mem.u32(base + 0x38).wrapping_add(4);
    for (axis, word) in (0u32..).zip(shift.iter()) {
        let offset = 4 * axis;
        store_r(
            e,
            point + offset,
            load_r::<R>(e, center.wrapping_add(offset)) + R::load(*word),
        );
    }
    let mut flags = [0i32; 3];
    for (axis, flag) in (0u32..).zip(flags.iter_mut()) {
        let box_volume = e.mem.u32(base + 0x38);
        add_along_axis::<R>(
            e,
            point,
            box_volume.wrapping_add(0x10 + 12 * axis),
            base + 0x44 + 4 * axis,
            false,
        );
        let box_volume = e.mem.u32(base + 0x38);
        *flag = box_side_flag::<R>(
            e,
            base + 0x44 + 4 * axis,
            box_volume.wrapping_add(0x34 + 4 * axis),
        );
    }
    let relative = [0u32, 4, 8].map(|offset| {
        (load_r::<R>(e, cap_vel.wrapping_add(offset))
            - load_r::<R>(e, box_vel.wrapping_add(offset)))
        .store()
    });
    e.with_stack(12, |e, out| {
        let box_volume = e.mem.u32(base + 0x38);
        let normal = typed_call!(
            FAMILY,
            0x00ea_3a60,
            box_bv::get_normal(
                e,
                Ptr::new(box_volume),
                out,
                flags[0],
                flags[1],
                flags[2],
                f32::from_bits(relative[0]),
                f32::from_bits(relative[1]),
                f32::from_bits(relative[2])
            )
        )
        .addr();
        copy_words(e, base + 0x2c, normal, 3);
    });
}

// Typed from 00eb3a00
/// `NiBoxCapsuleIntersector::ComputeContactInformation` (Xbox PDB).
pub fn box_capsule_compute_contact(
    e: &mut Engine,
    this: Ptr,
    box_velocity: Ptr,
    capsule_velocity: Ptr,
) {
    if use_x87() {
        box_capsule_contact_in::<Main24>(
            e,
            this.addr(),
            box_velocity.addr(),
            capsule_velocity.addr(),
        );
    } else {
        box_capsule_contact_in::<f64>(e, this.addr(), box_velocity.addr(), capsule_velocity.addr());
    }
}

fn box_sphere_pseudodistance_in<R: Real>(
    e: &mut Engine,
    base: u32,
    box_vel: u32,
    sphere_vel: u32,
    time: f32,
) -> f64 {
    let t = R::load(time.to_bits());
    e.with_stack(0x48, |e, locals| {
        let point = locals.addr();
        let box_copy = point + 0xc;
        let box_volume = e.mem.u32(base + 0x38).wrapping_add(4);
        copy_words(e, box_copy, box_volume, 15);
        let shift = motion_first_r::<R>(e, box_vel, t);
        move_point_r::<R>(e, box_copy, shift);
        let shift = motion_r::<R>(e, sphere_vel, t);
        let sphere_center = e.mem.u32(base + 0x3c).wrapping_add(4);
        let y = (load_r::<R>(e, sphere_center.wrapping_add(4)) + R::load(shift[1])).store();
        let z = (load_r::<R>(e, sphere_center.wrapping_add(8)) + R::load(shift[2])).store();
        let x = (load_r::<R>(e, sphere_center) + R::load(shift[0])).store();
        e.mem.set_u32(point, x);
        e.mem.set_u32(point + 4, x87_quiet_bits(y));
        e.mem.set_u32(point + 8, x87_quiet_bits(z));
        let squared = e
            .call(
                SQR_DISTANCE_POINT_BOX,
                &args![point, box_copy, base + 0x44, base + 0x48, base + 0x4c],
            )
            .f64();
        finish_pseudodistance::<R>(e, squared, base + 0x40)
    })
}

// Typed from 00eb3ca0
/// `NiBoxSphereIntersector::Pseudodistance` (Xbox PDB).
pub fn box_sphere_pseudodistance(
    e: &mut Engine,
    this: Ptr,
    box_velocity: Ptr,
    sphere_velocity: Ptr,
    time: f32,
) -> f64 {
    if use_x87() {
        box_sphere_pseudodistance_in::<Main24>(
            e,
            this.addr(),
            box_velocity.addr(),
            sphere_velocity.addr(),
            time,
        )
    } else {
        box_sphere_pseudodistance_in::<f64>(
            e,
            this.addr(),
            box_velocity.addr(),
            sphere_velocity.addr(),
            time,
        )
    }
}

fn add_box_parameters<R: Real>(e: &mut Engine, base: u32, point: u32) {
    for axis in 0..3u32 {
        let box_volume = e.mem.u32(base + 0x38);
        add_along_axis::<R>(
            e,
            point,
            box_volume.wrapping_add(0x10 + 12 * axis),
            base + 0x44 + 4 * axis,
            true,
        );
    }
}

fn box_sphere_contact_in<R: Real>(e: &mut Engine, base: u32, box_vel: u32, sphere_vel: u32) {
    let point = base + 0x20;
    let normal = base + 0x2c;
    if e.mem.u32(base + 0x18) == 2 {
        let contact = load_r::<R>(e, base + 0x1c);
        let shift = motion_r::<R>(e, box_vel, contact);
        let center = e.mem.u32(base + 0x38).wrapping_add(4);
        let moved = [
            (R::load(shift[0]) + load_r::<R>(e, center)).store(),
            (load_r::<R>(e, center.wrapping_add(4)) + R::load(shift[1])).store(),
            (load_r::<R>(e, center.wrapping_add(8)) + R::load(shift[2])).store(),
        ];
        for (axis, word) in (0u32..).zip(moved.iter()) {
            e.mem.set_u32(point + 4 * axis, *word);
        }
        add_box_parameters::<R>(e, base, point);
        let contact = load_r::<R>(e, base + 0x1c);
        let shift = motion_r::<R>(e, sphere_vel, contact);
        let sphere_center = e.mem.u32(base + 0x3c).wrapping_add(4);
        let target = [0u32, 1, 2].map(|axis| {
            (load_r::<R>(e, sphere_center.wrapping_add(4 * axis)) + R::load(shift[axis as usize]))
                .store()
        });
        for (axis, word) in (0u32..).zip(target.iter()) {
            let offset = 4 * axis;
            store_r(
                e,
                normal + offset,
                R::load(*word) - load_r::<R>(e, point + offset),
            );
        }
        typed_call!(
            dispatch::FAMILY,
            0x004a_0c10,
            dispatch::math::normalize(e, Ptr::new(normal))
        );
        return;
    }
    let box_speed = squared_speed_r::<R>(e, box_vel);
    let sphere_speed = spill_r(squared_speed_r::<R>(e, sphere_vel));
    let box_speed = spill_r(box_speed);
    let difference = spill_r(sphere_speed - box_speed);
    if difference < load_r::<R>(e, SPEED_LOW_THRESHOLD) {
        e.with_stack(0x24, |e, locals| {
            let direction = locals.addr();
            let away = direction + 0xc;
            let reach = direction + 0x18;
            copy_words(e, direction, box_vel, 3);
            typed_call!(
                dispatch::FAMILY,
                0x004a_0c10,
                dispatch::math::normalize(e, Ptr::new(direction))
            );
            let sphere = e.mem.u32(base + 0x3c);
            let radius = load_r::<R>(e, sphere.wrapping_add(0x10));
            let twice = spill_r(radius + radius);
            let scaled = [
                (load_r::<R>(e, direction) * twice).store(),
                (load_r::<R>(e, direction + 4) * twice).store(),
                (twice * load_r::<R>(e, direction + 8)).store(),
            ];
            let center = e.mem.u32(base + 0x38).wrapping_add(4);
            let behind = [0u32, 1, 2].map(|axis| {
                (load_r::<R>(e, center.wrapping_add(4 * axis)) - R::load(scaled[axis as usize]))
                    .store()
            });
            for (axis, word) in (0u32..).zip(behind.iter()) {
                let offset = 4 * axis;
                store_r(
                    e,
                    away + offset,
                    R::load(*word) - load_r::<R>(e, sphere.wrapping_add(4 + offset)),
                );
            }
            typed_call!(
                dispatch::FAMILY,
                0x004a_0c10,
                dispatch::math::normalize(e, Ptr::new(away))
            );
            let radius = load_r::<R>(e, sphere.wrapping_add(0x10));
            let unit = [
                load_r::<R>(e, away),
                load_r::<R>(e, away + 4),
                load_r::<R>(e, away + 8),
            ];
            let step = [
                (unit[0] * radius).store(),
                (unit[1] * radius).store(),
                (radius * unit[2]).store(),
            ];
            for (axis, word) in (0u32..).zip(step.iter()) {
                e.mem.set_u32(reach + 4 * axis, *word);
            }
            for axis in 0..3u32 {
                store_r(
                    e,
                    point + 4 * axis,
                    load_r::<R>(e, sphere.wrapping_add(4 + 4 * axis))
                        + load_r::<R>(e, reach + 4 * axis),
                );
            }
            for (axis, value) in (0u32..).zip(unit.iter()) {
                store_r(e, normal + 4 * axis, -*value);
            }
        });
        return;
    }
    if difference > load_r::<R>(e, SPEED_HIGH_THRESHOLD) {
        let center = e.mem.u32(base + 0x38).wrapping_add(4);
        copy_words(e, point, center, 3);
        add_box_parameters::<R>(e, base, point);
    } else {
        let sphere_center = e.mem.u32(base + 0x3c).wrapping_add(4);
        let center = e.mem.u32(base + 0x38).wrapping_add(4);
        let sum = [0u32, 4, 8].map(|offset| {
            (load_r::<R>(e, sphere_center.wrapping_add(offset))
                + load_r::<R>(e, center.wrapping_add(offset)))
            .store()
        });
        let half = dbl::<R>(e, HALF_DOUBLE);
        store_r(e, point, R::load(sum[0]) * half);
        store_r(e, point + 4, R::load(sum[1]) * half);
        store_r(e, point + 8, half * R::load(sum[2]));
    }
    let sphere_center = e.mem.u32(base + 0x3c).wrapping_add(4);
    for offset in [0u32, 4, 8] {
        store_r(
            e,
            normal + offset,
            load_r::<R>(e, sphere_center.wrapping_add(offset)) - load_r::<R>(e, point + offset),
        );
    }
    typed_call!(
        dispatch::FAMILY,
        0x004a_0c10,
        dispatch::math::normalize(e, Ptr::new(normal))
    );
}

// Typed from 00eb3d90
/// `NiBoxSphereIntersector::ComputeContactInformation` (Xbox PDB).
pub fn box_sphere_compute_contact(
    e: &mut Engine,
    this: Ptr,
    box_velocity: Ptr,
    sphere_velocity: Ptr,
) {
    if use_x87() {
        box_sphere_contact_in::<Main24>(
            e,
            this.addr(),
            box_velocity.addr(),
            sphere_velocity.addr(),
        );
    } else {
        box_sphere_contact_in::<f64>(e, this.addr(), box_velocity.addr(), sphere_velocity.addr());
    }
}

/// Shared touching/overlapping contact finisher for capsule-capsule (`00eaef80`) and
/// capsule-sphere (`00eaeb50`): given `first` (`q0`) and `second` (`q1`/`center`).
#[allow(clippy::too_many_arguments)]
fn capsule_pair_contact_in<R: Real>(
    e: &mut Engine,
    base: u32,
    first: u32,
    second: u32,
    vel0: u32,
    vel1: u32,
    diff_first_then_second: bool,
) {
    let normal = base + 0x2c;
    if e.mem.u32(base + 0x18) == 2 {
        let contact = load_r::<R>(e, base + 0x1c);
        let shift = motion_r::<R>(e, vel0, contact);
        move_point_r::<R>(e, first, shift);
        let contact = load_r::<R>(e, base + 0x1c);
        let shift = motion_r::<R>(e, vel1, contact);
        move_point_r::<R>(e, second, shift);
        for offset in [0u32, 4, 8] {
            store_r(
                e,
                normal + offset,
                load_r::<R>(e, second + offset) - load_r::<R>(e, first + offset),
            );
        }
        typed_call!(
            dispatch::FAMILY,
            0x004a_0c10,
            dispatch::math::normalize(e, Ptr::new(normal))
        );
        let radius = load_r::<R>(e, e.mem.u32(base + 0x38).wrapping_add(0x38));
        let reach = [
            (load_r::<R>(e, normal) * radius).store(),
            (load_r::<R>(e, normal + 4) * radius).store(),
            (radius * load_r::<R>(e, normal + 8)).store(),
        ];
        for (axis, word) in (0u32..).zip(reach.iter()) {
            let offset = 4 * axis;
            store_r(
                e,
                base + 0x20 + offset,
                R::load(*word) + load_r::<R>(e, first + offset),
            );
        }
        return;
    }
    let sum = [0u32, 4, 8]
        .map(|offset| (load_r::<R>(e, second + offset) + load_r::<R>(e, first + offset)).store());
    let half = dbl::<R>(e, HALF_DOUBLE);
    store_r(e, base + 0x20, R::load(sum[0]) * half);
    store_r(e, base + 0x24, R::load(sum[1]) * half);
    store_r(e, base + 0x28, half * R::load(sum[2]));
    let (diff_a, diff_b) = if diff_first_then_second {
        (first, second)
    } else {
        (second, first)
    };
    let differs = typed_call!(
        cell_refs::FAMILY,
        0x0043_9090,
        cell_refs::operations::multi_bound_marker_data_differs(
            e,
            Ptr::new(diff_a),
            Ptr::new(diff_b)
        )
    );
    if differs {
        for offset in [0u32, 4, 8] {
            store_r(
                e,
                normal + offset,
                load_r::<R>(e, second + offset) - load_r::<R>(e, first + offset),
            );
        }
        typed_call!(
            dispatch::FAMILY,
            0x004a_0c10,
            dispatch::math::normalize(e, Ptr::new(normal))
        );
    } else {
        copy_words(e, normal, DEFAULT_AXIS_Z, 3);
    }
}

fn capsule_capsule_pseudodistance_in<R: Real>(
    e: &mut Engine,
    base: u32,
    vel0: u32,
    vel1: u32,
    time: f32,
) -> f64 {
    let t = R::load(time.to_bits());
    e.with_stack(0x30, |e, locals| {
        let second = locals.addr();
        let first = second + 0x18;
        let first_segment = e.mem.u32(base + 0x38).wrapping_add(0x20);
        let second_segment = e.mem.u32(base + 0x3c).wrapping_add(0x20);
        for offset in (0..0x18u32).step_by(4) {
            let word = e.mem.u32(first_segment.wrapping_add(offset));
            e.mem.set_u32(first + offset, word);
            let word = e.mem.u32(second_segment.wrapping_add(offset));
            e.mem.set_u32(second + offset, word);
        }
        let shift = motion_first_r::<R>(e, vel0, t);
        move_point_r::<R>(e, first, shift);
        let shift = motion_r::<R>(e, vel1, t);
        move_point_r::<R>(e, second, shift);
        let squared = typed_call!(
            FAMILY,
            0x00ea_f310,
            distance::segment_segment(
                e,
                Ptr::new(first),
                Ptr::new(second),
                Ptr::new(base + 0x44),
                Ptr::new(base + 0x48)
            )
        );
        finish_pseudodistance::<R>(e, squared, base + 0x40)
    })
}

// Typed from 00eaee50
/// `NiCapsuleCapsuleIntersector::Pseudodistance` (Xbox PDB).
pub fn capsule_capsule_pseudodistance(
    e: &mut Engine,
    this: Ptr,
    velocity0: Ptr,
    velocity1: Ptr,
    time: f32,
) -> f64 {
    if use_x87() {
        capsule_capsule_pseudodistance_in::<Main24>(
            e,
            this.addr(),
            velocity0.addr(),
            velocity1.addr(),
            time,
        )
    } else {
        capsule_capsule_pseudodistance_in::<f64>(
            e,
            this.addr(),
            velocity0.addr(),
            velocity1.addr(),
            time,
        )
    }
}

fn capsule_capsule_contact_in<R: Real>(e: &mut Engine, base: u32, vel0: u32, vel1: u32) {
    e.with_stack(0x18, |e, locals| {
        let first = locals.addr();
        let second = first + 0xc;
        let parameter = x87_quiet_bits(e.mem.u32(base + 0x44));
        let segment = e.mem.u32(base + 0x38).wrapping_add(0x20);
        e.call(NI_SEGMENT_GET_POINT, &args![segment, first, parameter]);
        let parameter = x87_quiet_bits(e.mem.u32(base + 0x48));
        let segment = e.mem.u32(base + 0x3c).wrapping_add(0x20);
        e.call(NI_SEGMENT_GET_POINT, &args![segment, second, parameter]);
        capsule_pair_contact_in::<R>(e, base, first, second, vel0, vel1, false);
    });
}

// Typed from 00eaef80
/// `NiCapsuleCapsuleIntersector::ComputeContactInformation` (Xbox PDB).
pub fn capsule_capsule_compute_contact(e: &mut Engine, this: Ptr, velocity0: Ptr, velocity1: Ptr) {
    if use_x87() {
        capsule_capsule_contact_in::<Main24>(e, this.addr(), velocity0.addr(), velocity1.addr());
    } else {
        capsule_capsule_contact_in::<f64>(e, this.addr(), velocity0.addr(), velocity1.addr());
    }
}

fn capsule_sphere_pseudodistance_in<R: Real>(
    e: &mut Engine,
    base: u32,
    cap_vel: u32,
    sphere_vel: u32,
    time: f32,
) -> f64 {
    let segment = e.mem.u32(base + 0x38).wrapping_add(0x20);
    let t = R::load(time.to_bits());
    e.with_stack(0x24, |e, locals| {
        let point = locals.addr();
        let moved = point + 0xc;
        copy_words(e, moved, segment, 6);
        let shift = motion_first_r::<R>(e, cap_vel, t);
        move_point_r::<R>(e, moved, shift);
        let shift = motion_r::<R>(e, sphere_vel, t);
        let center = e.mem.u32(base + 0x3c).wrapping_add(4);
        let y = (load_r::<R>(e, center.wrapping_add(4)) + R::load(shift[1])).store();
        let z = (load_r::<R>(e, center.wrapping_add(8)) + R::load(shift[2])).store();
        let x = (load_r::<R>(e, center) + R::load(shift[0])).store();
        e.mem.set_u32(point, x);
        e.mem.set_u32(point + 4, x87_quiet_bits(y));
        e.mem.set_u32(point + 8, x87_quiet_bits(z));
        let squared = typed_call!(
            FAMILY,
            0x00ea_f1f0,
            distance::point_segment(e, Ptr::new(point), Ptr::new(moved), Ptr::new(base + 0x44))
        );
        finish_pseudodistance::<R>(e, squared, base + 0x40)
    })
}

// Typed from 00eaea50
/// `NiCapsuleSphereIntersector::Pseudodistance` (Xbox PDB).
pub fn capsule_sphere_pseudodistance(
    e: &mut Engine,
    this: Ptr,
    capsule_velocity: Ptr,
    sphere_velocity: Ptr,
    time: f32,
) -> f64 {
    if use_x87() {
        capsule_sphere_pseudodistance_in::<Main24>(
            e,
            this.addr(),
            capsule_velocity.addr(),
            sphere_velocity.addr(),
            time,
        )
    } else {
        capsule_sphere_pseudodistance_in::<f64>(
            e,
            this.addr(),
            capsule_velocity.addr(),
            sphere_velocity.addr(),
            time,
        )
    }
}

fn capsule_sphere_contact_in<R: Real>(e: &mut Engine, base: u32, cap_vel: u32, sphere_vel: u32) {
    let parameter = x87_quiet_bits(e.mem.u32(base + 0x44));
    e.with_stack(0x18, |e, locals| {
        let near = locals.addr();
        let center = near + 0xc;
        let segment = e.mem.u32(base + 0x38).wrapping_add(0x20);
        e.call(NI_SEGMENT_GET_POINT, &args![segment, near, parameter]);
        let sphere_center = e.mem.u32(base + 0x3c).wrapping_add(4);
        copy_words(e, center, sphere_center, 3);
        capsule_pair_contact_in::<R>(e, base, near, center, cap_vel, sphere_vel, true);
    });
}

// Typed from 00eaeb50
/// `NiCapsuleSphereIntersector::ComputeContactInformation` (Xbox PDB).
pub fn capsule_sphere_compute_contact(
    e: &mut Engine,
    this: Ptr,
    capsule_velocity: Ptr,
    sphere_velocity: Ptr,
) {
    if use_x87() {
        capsule_sphere_contact_in::<Main24>(
            e,
            this.addr(),
            capsule_velocity.addr(),
            sphere_velocity.addr(),
        );
    } else {
        capsule_sphere_contact_in::<f64>(
            e,
            this.addr(),
            capsule_velocity.addr(),
            sphere_velocity.addr(),
        );
    }
}

fn capsule_tri_pseudodistance_in<R: Real>(
    e: &mut Engine,
    base: u32,
    cap_vel: u32,
    tri_vel: u32,
    time: f32,
) -> f64 {
    let t = R::load(time.to_bits());
    e.with_stack(0x40, |e, locals| {
        let segment = locals.addr();
        let triangle = segment + 0x18;
        let segment_parameter = triangle + 0x24;
        let capsule_segment = e.mem.u32(base + 0x38).wrapping_add(0x20);
        copy_words(e, segment, capsule_segment, 6);
        copy_words(e, triangle, base + 0x3c, 9);
        let shift = motion_first_r::<R>(e, cap_vel, t);
        move_point_r::<R>(e, segment, shift);
        let shift = motion_r::<R>(e, tri_vel, t);
        move_point_r::<R>(e, triangle, shift);
        let squared = typed_call!(
            FAMILY,
            0x00eb_1d20,
            distance::segment_triangle(
                e,
                Ptr::new(segment),
                Ptr::new(triangle),
                Ptr::new(segment_parameter),
                Ptr::new(base + 0x64),
                Ptr::new(base + 0x68)
            )
        );
        finish_pseudodistance::<R>(e, squared, base + 0x60)
    })
}

// Typed from 00eb3640
/// `NiCapsuleTriIntersector::Pseudodistance` (Xbox PDB).
pub fn capsule_tri_pseudodistance(
    e: &mut Engine,
    this: Ptr,
    capsule_velocity: Ptr,
    triangle_velocity: Ptr,
    time: f32,
) -> f64 {
    if use_x87() {
        capsule_tri_pseudodistance_in::<Main24>(
            e,
            this.addr(),
            capsule_velocity.addr(),
            triangle_velocity.addr(),
            time,
        )
    } else {
        capsule_tri_pseudodistance_in::<f64>(
            e,
            this.addr(),
            capsule_velocity.addr(),
            triangle_velocity.addr(),
            time,
        )
    }
}

fn capsule_tri_contact_in<R: Real>(e: &mut Engine, base: u32, tri_vel: u32) {
    let along = |edge: u32, parameter: u32| {
        let p = load_r::<R>(e, base + parameter);
        [
            (load_r::<R>(e, base + edge) * p).store(),
            (load_r::<R>(e, base + edge + 4) * p).store(),
            (p * load_r::<R>(e, base + edge + 8)).store(),
        ]
    };
    let second = along(0x54, 0x68);
    let first = along(0x48, 0x64);
    let corner = [0u32, 1, 2].map(|axis| {
        (load_r::<R>(e, base + 0x3c + 4 * axis) + R::load(first[axis as usize])).store()
    });
    for axis in 0..3u32 {
        let idx = axis as usize;
        store_r(
            e,
            base + 0x20 + 4 * axis,
            R::load(corner[idx]) + R::load(second[idx]),
        );
    }
    e.with_stack(12, |e, out| {
        let normal = e.call(NI_TRIGON_GET_NORMAL, &args![base + 0x3c, out]).u32();
        for offset in [0u32, 4, 8] {
            store_r(
                e,
                base + 0x2c + offset,
                -load_r::<R>(e, normal.wrapping_add(offset)),
            );
        }
    });
    if e.mem.u32(base + 0x18) != 2 {
        return;
    }
    let contact = load_r::<R>(e, base + 0x1c);
    let shift = motion_r::<R>(e, tri_vel, contact);
    for component in 0..2u32 {
        let slot = base + 0x20 + 4 * component;
        store_r(
            e,
            slot,
            load_r::<R>(e, slot) + R::load(shift[component as usize]),
        );
    }
    store_r(
        e,
        base + 0x28,
        R::load(shift[2]) + load_r::<R>(e, base + 0x28),
    );
}

// Typed from 00eb5ce0
/// `NiCapsuleTriIntersector::ComputeContactInformation` (Xbox PDB).
pub fn capsule_tri_compute_contact(
    e: &mut Engine,
    this: Ptr,
    _capsule_velocity: Ptr,
    triangle_velocity: Ptr,
) {
    if use_x87() {
        capsule_tri_contact_in::<Main24>(e, this.addr(), triangle_velocity.addr());
    } else {
        capsule_tri_contact_in::<f64>(e, this.addr(), triangle_velocity.addr());
    }
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00eb_38f0, box_capsule_pseudodistance(Ptr, Ptr, Ptr, f32) -> f64),
        entry!(0x00eb_3a00, box_capsule_compute_contact(Ptr, Ptr, Ptr)),
        entry!(0x00eb_3ca0, box_sphere_pseudodistance(Ptr, Ptr, Ptr, f32) -> f64),
        entry!(0x00eb_3d90, box_sphere_compute_contact(Ptr, Ptr, Ptr)),
        entry!(0x00ea_ee50, capsule_capsule_pseudodistance(Ptr, Ptr, Ptr, f32) -> f64),
        entry!(0x00ea_ef80, capsule_capsule_compute_contact(Ptr, Ptr, Ptr)),
        entry!(0x00ea_ea50, capsule_sphere_pseudodistance(Ptr, Ptr, Ptr, f32) -> f64),
        entry!(0x00ea_eb50, capsule_sphere_compute_contact(Ptr, Ptr, Ptr)),
        entry!(0x00eb_3640, capsule_tri_pseudodistance(Ptr, Ptr, Ptr, f32) -> f64),
        entry!(0x00eb_5ce0, capsule_tri_compute_contact(Ptr, Ptr, Ptr)),
    ]
}
