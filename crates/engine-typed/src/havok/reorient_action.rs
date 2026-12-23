//! The Havok actions and modifiers: `hkpReorientAction` (the axis of the entity's body space and
//! the axis it should turn towards, with a strength and a damping) and the MOPP modifier's
//! deleting destructor.
//!
//! `hkpReorientAction` (Xbox PDB; vtable `010e6834`, 0x50 bytes, derived from `hkpUnaryAction`,
//! whose entity pointer is at `+0x18`) keeps the axis in the entity's body space at `+0x20`, the
//! axis it should turn towards at `+0x30`, the strength at `+0x40` and the damping at `+0x44`.
//! The entity's rotation quaternion is at `+0x160`, its angular velocity at `+0x1C0` and its
//! motion (an object with a vtable) at `+0xE0`.
//!
//! Floats: the vector maths is SSE (`f32` lane by lane in the exe's operand order); the x87
//! steps of the turn run at the running thread's precision (`at_precision!`); the x87 copies
//! are moves that only quiet a signalling NaN (`x87_quiet`).

use super::bounds::load;
use super::bounds::store;
use super::bv_tree_agent3::zip_with as zip;
use super::contacts::shufps;
use super::ragdoll::copy_vec;
use super::ragdoll::inverse_length;
use super::{agents, bodies, FAMILY};
use crate::native::Real;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet;
use engine_core::{args, typed_call, Engine};

type Vec4 = [f32; 4];

/// `z + (y + x)`: the `SHUFPS`/`ADDSS` sum of the first three lanes.
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

/// The vtable of the action.
const VTABLE: u32 = 0x010e_6834;
/// Four `-0.5` (the `(w * w - 0.5)` term), four `0x7fffffff` (the absolute-value mask), the
/// float `1.0` the dot product is compared with and the float pi.
const MINUS_HALF_VECTOR: u32 = 0x010c_71e0;
const ABS_MASK: u32 = 0x0101_7d10;
const ONE_F32: u32 = 0x0101_2068;
const PI_F32: u32 = 0x0102_b3c8;
/// Which of the three lanes is the largest, the way the x87 compares pick it: lane 1 beats lane
/// 0 only when strictly greater (a NaN never wins), and lane 2 beats the leader only when
/// strictly greater.
fn largest_lane(v: Vec4) -> usize {
    if v[1] > v[0] {
        if v[2] > v[1] {
            2
        } else {
            1
        }
    } else if v[2] > v[0] {
        2
    } else {
        0
    }
}

/// The quaternion rotation the code computes for `v`: with `c = v x q` (lane 3 is
/// `v3 * q3 - v3 * q3`), `2 * (c * w + ((w * w + k) * v + (v . q) * q))` per lane, `k` being the
/// four floats at `010c71e0` (-0.5) and `v . q` the sum of the first three products, added
/// `z + (y + x)`.
fn rotate_by_quaternion(e: &Engine, q: Vec4, v: Vec4) -> Vec4 {
    let k = load(e, MINUS_HALF_VECTOR);
    let dot = sum3(zip(v, q, |a, b| a * b));
    let w = q[3];
    let cross = zip(
        zip(shufps(v, v, 0xd2), shufps(q, q, 0xc9), |a, b| a * b),
        zip(shufps(v, v, 0xc9), shufps(q, q, 0xd2), |a, b| a * b),
        |a, b| a - b,
    );
    std::array::from_fn(|lane| {
        let sum = cross[lane] * w + ((w * w + k[lane]) * v[lane] + dot * q[lane]);
        sum + sum
    })
}

// Typed from 00e444f0
pub fn reorient_action_construct(
    e: &mut Engine,
    this: Ptr,
    entity: u32,
    axis_a: Ptr,
    axis_b: Ptr,
    strength: f32,
    damping: f32,
) -> Ptr {
    let me = this.addr();
    typed_call!(
        crate::havok::FAMILY,
        0x00d2_b260,
        crate::havok::methods::hkp_unary_action_hkp_unary_action(
            e,
            crate::word_as(this),
            crate::word_as(entity),
            0u32
        )
    );
    e.mem.set_u32(me, VTABLE);
    copy_vec(e, axis_a.addr(), me.wrapping_add(0x20));
    e.mem.set_f32(me.wrapping_add(0x40), x87_quiet(strength));
    copy_vec(e, axis_b.addr(), me.wrapping_add(0x30));
    e.mem.set_f32(me.wrapping_add(0x44), x87_quiet(damping));
    this
}

// Typed from 00e44540
pub fn reorient_action_clone(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) -> Ptr {
    if e.mem.u32(first.addr().wrapping_add(4)) != 1 || e.mem.u32(second.addr().wrapping_add(4)) != 0
    {
        return Ptr::new(0);
    }
    let me = this.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let block = e.vcall(allocator, 4, &args![0x50u32]).u32();
    e.mem.set_u16(block.wrapping_add(4), 0x50);
    let strength = x87_quiet(e.mem.f32(me.wrapping_add(0x40)));
    let damping = x87_quiet(e.mem.f32(me.wrapping_add(0x44)));
    let entity_list = e.mem.u32(first.addr());
    let entity = e.mem.u32(entity_list);
    let copy = typed_call!(
        FAMILY,
        0x00e4_44f0,
        reorient_action_construct(
            e,
            Ptr::new(block),
            entity,
            Ptr::new(me.wrapping_add(0x20)),
            Ptr::new(me.wrapping_add(0x30)),
            strength,
            damping
        )
    );
    let word = e.mem.u32(me.wrapping_add(0x10));
    e.mem.set_u32(copy.addr().wrapping_add(0x10), word);
    copy
}

// Typed from 00e445b0
pub fn reorient_action_apply_action(e: &mut Engine, this: Ptr, info: Ptr) {
    let me = this.addr();
    let entity = e.mem.u32(me.wrapping_add(0x18));
    let target = load(e, me.wrapping_add(0x30));
    let rotation = load(e, entity.wrapping_add(0x160));
    let rotated_target = rotate_by_quaternion(e, rotation, target);
    let axis = load(e, me.wrapping_add(0x20));
    let rotation = load(e, entity.wrapping_add(0x160));
    let rotated_axis = rotate_by_quaternion(e, rotation, axis);
    let target = load(e, me.wrapping_add(0x30));
    let along = sum3(zip(rotated_axis, target, |a, b| a * b));
    // `FLD; FCHS; FSTP`: the sign bit flips.
    let negative_along = -along;
    let perpendicular = zip(
        zip([negative_along; 4], rotated_axis, |a, b| a * b),
        target,
        |a, b| a + b,
    );
    let squared = zip(perpendicular, perpendicular, |a, b| a * b);
    let scale = inverse_length(e, sum3(squared));
    let direction = zip([scale; 4], perpendicular, |a, b| a * b);
    let dot = sum3(zip(direction, rotated_target, |a, b| a * b));
    // `FABS; FSTP; FLD; FCOMP`: below 1.0 or unordered goes to `acos`.
    let one = e.global::<f32>(ONE_F32);
    // `FCOMP` then `TEST AH,0x41`/`JP`: below 1.0 or unordered.
    let below = matches!(
        dot.abs().partial_cmp(&one),
        Some(std::cmp::Ordering::Less) | None
    );
    let mut angle = if below {
        engine_core::abi::RetVal::into_ret(typed_call!(
            crate::crt::FAMILY,
            0x00ec_a1d0,
            crate::crt::math_a::ci_acos(e, f64::from(dot))
        ))
        .f32()
    } else {
        // `FLDZ; FCOM; TEST AH,5; JP`: pi unless zero is below the dot product (a NaN has
        // already gone to `acos` above).
        let unordered = dot.is_nan();
        let zero_below = 0.0 < dot || unordered;
        if zero_below == unordered {
            x87_quiet(e.global::<f32>(PI_F32))
        } else {
            0.0
        }
    };
    let cross = zip(
        zip(
            shufps(direction, direction, 0xd2),
            shufps(rotated_target, rotated_target, 0xc9),
            |a, b| a * b,
        ),
        zip(
            shufps(direction, direction, 0xc9),
            shufps(rotated_target, rotated_target, 0xd2),
            |a, b| a * b,
        ),
        |a, b| a - b,
    );
    let mask = [0u32, 4, 8, 12].map(|lane| e.mem.u32(ABS_MASK.wrapping_add(lane)));
    let magnitude = |v: Vec4| -> Vec4 {
        std::array::from_fn(|lane| f32::from_bits(v[lane].to_bits() & mask[lane]))
    };
    let cross_lane = cross[largest_lane(magnitude(cross))];
    let axis_lane = rotated_axis[largest_lane(magnitude(rotated_axis))];
    if (cross_lane < 0.0) != (axis_lane < 0.0) {
        angle = -angle;
    }
    let time_step = e.mem.f32(info.addr().wrapping_add(0xc));
    let damping = x87_quiet(e.mem.f32(me.wrapping_add(0x44)));
    let damping_step = f32::from_bits(at_precision!((R::load(damping.to_bits())
        * R::load(time_step.to_bits()))
    .store()));
    let angular_velocity = load(e, entity.wrapping_add(0x1c0));
    let strength = x87_quiet(e.mem.f32(me.wrapping_add(0x40)));
    let turn = f32::from_bits(at_precision!(((R::load(strength.to_bits())
        * R::load(angle.to_bits()))
        * R::load(time_step.to_bits()))
    .store()));
    let turn_part = zip([turn; 4], rotated_axis, |a, b| a * b);
    let damping_part = zip([damping_step; 4], angular_velocity, |a, b| a * b);
    let applied = zip(turn_part, damping_part, |a, b| a - b);
    typed_call!(FAMILY, 0x00c9_c1d0, bodies::activate(e, Ptr::new(entity)));
    e.with_stack(0x10, |e, vector| {
        store(e, vector.addr(), applied);
        e.vcall(entity.wrapping_add(0xe0), 0x54, &args![vector]);
    });
}
