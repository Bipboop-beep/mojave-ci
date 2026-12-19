//! The ragdoll constraint data (`hkpRagdollConstraintData`, 0x140 bytes) and the ragdoll limits
//! data (`hkpRagdollLimitsData`): their motors and pivots, the in-body-space and world-space
//! set-ups, the validity checks, the constructors and the destructor.
//!
//! The constraint data holds its atoms from `+0x10` (0x130 bytes), the rotation matrices at
//! `+0x20` and `+0x60` (with the copy at `+0xb0`), the pivots at `+0x50` and `+0x90`, the three
//! motors from `+0xe0` (twist, plane, cone) and the limit floats from `+0xf8`. The limits data
//! keeps its atoms from `+0x10` (0xAC bytes), two rotations at `+0x20` and `+0x50`, the
//! cone-limit byte at `+0x9A`, the angular limit floats from `+0x88` and the motor floats at
//! `+0xB0`, `+0xB4` and `+0xB8`.
//!
//! Floats: the vector maths is SSE (`f32` lane by lane in the exe's operand order); the x87
//! copies are single moves (`x87_quiet_bits`), which only quiet a signalling NaN; the few x87
//! arithmetic steps run at the running thread's precision (`at_precision!`).

use super::agents::copy_float as copy_quiet;
use super::bounds::load;
use super::bounds::store;
use super::bv_tree_agent3::zip_with as zip;
use super::contacts::shufps;
use super::{agents, world, FAMILY};
use crate::native::Real;
use engine_core::ptr::Ptr;
use engine_core::x87::{rsqrt_estimate, x87_quiet, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

type Vec4 = [f32; 4];

/// A 16-byte copy (`MOVAPS` load and store), bit for bit.
pub(in crate::havok) fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from.wrapping_add(4 * lane));
        e.mem.set_u32(to.wrapping_add(4 * lane), word);
    }
}

/// `z + (y + x)`: the `SHUFPS`/`ADDSS` sum of the first three lanes.
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

/// `UNPCKLPS a, b`.
fn unpcklps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0], b[0], a[1], b[1]]
}

/// `UNPCKHPS a, b`.
fn unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}

/// `MOVLHPS a, b`: the low half of `b` becomes the high half of `a`.
fn movlhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0], a[1], b[0], b[1]]
}

/// `MOVHLPS a, b`: the high half of `b` becomes the low half of `a`.
fn movhlps(a: Vec4, b: Vec4) -> Vec4 {
    [b[2], b[3], a[2], a[3]]
}

/// The `RSQRTSS` estimate refined once, with the zero guard: `(0.5 r) (3 - (s r) r)`, 0 when
/// `s == 0`.
pub(in crate::havok) fn inverse_length(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(ZERO_F32);
    let three: f32 = e.global(THREE_F32);
    let half: f32 = e.global(HALF_F32);
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}

/// `v` normalised: the inverse length times each lane.
fn normalised(e: &Engine, v: Vec4) -> Vec4 {
    let factor = inverse_length(e, sum3(zip(v, v, |a, b| a * b)));
    v.map(|lane| factor * lane)
}

/// `a.yzx * b.zxy - a.zxy * b.yzx`.
fn cross_yzx(a: Vec4, b: Vec4) -> Vec4 {
    let plus = zip(shufps(a, a, 0xc9), shufps(b, b, 0xd2), |x, y| x * y);
    let minus = zip(shufps(a, a, 0xd2), shufps(b, b, 0xc9), |x, y| x * y);
    zip(plus, minus, |x, y| x - y)
}

/// The columns of the three rows (`UNPCKLPS`, `UNPCKHPS`, `MOVLHPS`, `MOVHLPS`, `SHUFPS`): the
/// fourth lane of each column is whatever the shuffles leave there.
fn columns(rows: [Vec4; 3]) -> [Vec4; 3] {
    let low = unpcklps(rows[0], rows[1]);
    let high = unpckhps(rows[0], rows[1]);
    let first = movlhps(low, rows[2]);
    let second = shufps(movhlps(first, low), rows[2], 0xd4);
    let third = shufps(high, rows[2], 0xe4);
    [first, second, third]
}

/// `x * columns[0] + y * columns[1] + z * columns[2]` in the order `(y + x) + z`.
pub(in crate::havok) fn combine_columns(columns: &[Vec4; 3], v: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        (v[1] * columns[1][lane] + v[0] * columns[0][lane]) + v[2] * columns[2][lane]
    })
}

/// Rotates `v` by the quaternion `q`: `2 * (w * (q' x v) + (w * w - 0.5) * v + (q . v) * q)`,
/// where `q'` is the quaternion's vector part, all four lanes.
fn rotate_by_quaternion(e: &Engine, q: Vec4, v: Vec4) -> Vec4 {
    let bias = load(e, MINUS_HALF_VECTOR);
    let dot = sum3(zip(q, v, |a, b| a * b));
    let forward = zip(shufps(q, q, 0xc9), shufps(v, v, 0xd2), |a, b| a * b);
    let backward = zip(shufps(q, q, 0xd2), shufps(v, v, 0xc9), |a, b| a * b);
    let w = q[3];
    let cross = zip(forward, backward, |a, b| a - b).map(|lane| lane * w);
    let ww = w * w;
    let rest: Vec4 = std::array::from_fn(|lane| (ww + bias[lane]) * v[lane] + dot * q[lane]);
    let sum = zip(cross, rest, |a, b| a + b);
    sum.map(|lane| lane + lane)
}

/// The shared zero, 3.0 and 0.5 floats, and the four -0.5 of the rotation bias.
const ZERO_F32: u32 = 0x0101_1d78;
const THREE_F32: u32 = 0x0101_7718;
const HALF_F32: u32 = 0x0101_6248;
const MINUS_HALF_VECTOR: u32 = 0x010c_71e0;

/// `hkReferencedObject::addReference` and `removeReference` (`00c90510`, `00c905b0`, `this`).
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
/// `hkpConstraintData::getConstraintInfoUtil` (`00d21a60`, cdecl `(atoms, size, info)`).
/// `hkRotation::isOrthonormal` (`00cb2e70`, `this` = the rotation, `(result byte, epsilon)`,
/// `RET 8`).
/// `hkMatrix3::setMul` (`00cd55b0`, `this` = the result, `(first, second)`, `RET 8`).
/// `hkUFloat8::operator=` (`00ca9360`, `this` = the value, a pointer to the float, `RET 4`).

/// The `float` tolerance `isValid` passes to `isOrthonormal` (`01017d00`).
const ORTHONORMAL_EPSILON: u32 = 0x0101_7d00;
/// The `double` the float at `+0x118` must equal for `isValid` (`01024108`, `-100.0`).
const EXPECTED_AT_118: u32 = 0x0102_4108;
/// The `double` the float at `+0x11c` must stay below for `isValid` (`0101ff40`, pi).
const LIMIT_AT_11C: u32 = 0x0101_ff40;
/// The floats the constructor copies into `+0x104`, `+0x108`, `+0x10c` (and `+0x120`, `+0x134`),
/// `+0x118`, `+0x12c` and `+0x130`.
const CONSTRUCTOR_FLOAT_104: u32 = 0x010c_b764;
const CONSTRUCTOR_FLOAT_108: u32 = 0x010c_b760;
const CONSTRUCTOR_FLOAT_10C: u32 = 0x0103_0ff0;
const CONSTRUCTOR_FLOAT_118: u32 = 0x0102_4100;
const CONSTRUCTOR_FLOAT_12C: u32 = 0x010c_b75c;
const CONSTRUCTOR_FLOAT_130: u32 = 0x0103_13d4;
/// The float the atoms' constructor copies into `+0x12c` (`0104da48`).
const ATOMS_FLOAT_12C: u32 = 0x0104_da48;
/// The class's vtable.
const RAGDOLL_VTABLE: u32 = 0x010c_b71c;
/// The base object's vtable.
const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;

/// The motors: the three words from `+0xe0` (twist, plane, cone).
const MOTORS: u32 = 0xe0;

// Typed from 00cde960
pub fn ragdoll_set_max_linear_impulse(e: &mut Engine, this: Ptr, value: f32) {
    e.mem
        .set_f32(this.addr().wrapping_add(0x13c), x87_quiet(value));
}

// Typed from 00cde970
pub fn ragdoll_get_max_linear_impulse(e: &mut Engine, this: Ptr) -> f32 {
    x87_quiet(e.mem.f32(this.addr().wrapping_add(0x13c)))
}

// Typed from 00cde980
pub fn ragdoll_set_body_to_notify(e: &mut Engine, this: Ptr, index: u32) {
    let count = (index & 0xff) & 0x1f;
    let bit = (1u32 << count).to_le_bytes()[0];
    e.mem.set_u8(this.addr().wrapping_add(0x13a), bit);
}

// Typed from 00cde9a0
pub fn ragdoll_get_notified_body_index(e: &mut Engine, this: Ptr) -> u32 {
    u32::from(e.mem.u8(this.addr().wrapping_add(0x13a))) >> 1
}

// Typed from 00cde9b0
pub fn ragdoll_get_constraint_info(e: &mut Engine, this: Ptr, info: u32) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_1a60, crate::havok::constraint_tools::hkpconstraintdata_scene::hkp_constraint_data_get_constraint_info_util(e,crate::word_as(this.addr().wrapping_add(0x10)),crate::word_as(0x130u32),crate::word_as(info)));
}

// Typed from 00cde9d0
pub fn ragdoll_get_runtime_info(e: &mut Engine, _this: Ptr, _unused_0: u32, info: Ptr) {
    e.mem.set_u32(info.addr().wrapping_add(4), 0xc);
    e.mem.set_u32(info.addr(), 0x80);
}

// Typed from 00cde9f0
pub fn ragdoll_set_max_friction_torque(e: &mut Engine, this: Ptr, value: f32) {
    e.mem
        .set_f32(this.addr().wrapping_add(0xf8), x87_quiet(value));
}

// Typed from 00cdea00
pub fn ragdoll_set_flag_byte(e: &mut Engine, this: Ptr, flag: u8) {
    let value = if flag != 0 { 0x38 } else { 0 };
    e.mem.set_u8(this.addr().wrapping_add(0x116), value);
}

// Typed from 00cdea20
/// `hkpRagdollConstraintData::getTwistMotor`: the word at `+0xe0`.
pub fn ragdoll_get_twist_motor(e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(e.mem.u32(this.addr().wrapping_add(MOTORS)))
}

/// Takes a reference on the new motor (when there is one), releases the old one in `slot`
/// (when there is one) and stores the new.
fn assign_motor(e: &mut Engine, this: Ptr, slot: u32, motor: Ptr) {
    let at = this
        .addr()
        .wrapping_add(slot.wrapping_mul(4))
        .wrapping_add(MOTORS);
    if motor.addr() != 0 {
        e.call(ADD_REFERENCE, &args![motor]);
    }
    let old = e.mem.u32(at);
    if old != 0 {
        e.call(REMOVE_REFERENCE, &args![old]);
    }
    e.mem.set_u32(at, motor.addr());
}

// Typed from 00cdea30
pub fn ragdoll_set_motor(e: &mut Engine, this: Ptr, index: u32, motor: Ptr) {
    assign_motor(e, this, index, motor);
}

// Typed from 00cdea70
pub fn ragdoll_set_twist_motor(e: &mut Engine, this: Ptr, motor: Ptr) {
    typed_call!(
        crate::havok::FAMILY,
        0x00cd_ea30,
        crate::havok::ragdoll::ragdoll_set_motor(
            e,
            crate::word_as(this),
            0u32,
            crate::word_as(motor)
        )
    );
}

// Typed from 00cdea80
/// `hkpRagdollConstraintData::getConeMotor`: the word at `+0xe8`.
pub fn ragdoll_get_cone_motor(e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(e.mem.u32(this.addr().wrapping_add(MOTORS + 8)))
}

// Typed from 00cdea90
pub fn ragdoll_set_cone_motor(e: &mut Engine, this: Ptr, motor: Ptr) {
    typed_call!(
        crate::havok::FAMILY,
        0x00cd_ea30,
        crate::havok::ragdoll::ragdoll_set_motor(
            e,
            crate::word_as(this),
            2u32,
            crate::word_as(motor)
        )
    );
}

// Typed from 00cdeaa0
/// `hkpRagdollConstraintData::getPlaneMotor`: the word at `+0xe4`.
pub fn ragdoll_get_plane_motor(e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(e.mem.u32(this.addr().wrapping_add(MOTORS + 4)))
}

// Typed from 00cdeab0
pub fn ragdoll_set_plane_motor(e: &mut Engine, this: Ptr, motor: Ptr) {
    typed_call!(
        crate::havok::FAMILY,
        0x00cd_ea30,
        crate::havok::ragdoll::ragdoll_set_motor(
            e,
            crate::word_as(this),
            1u32,
            crate::word_as(motor)
        )
    );
}

// Typed from 00cdead0
/// `hkpRagdollConstraintData::getType`: the constraint type, 7.
pub fn ragdoll_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    7
}

// Typed from 00cdeae0
pub fn ragdoll_set_in_world_space(
    e: &mut Engine,
    this: Ptr,
    transform_a: u32,
    transform_b: u32,
    pivot: u32,
    axis_a: u32,
    axis_b: u32,
) {
    let data = this.addr();
    let first = normalised(e, load(e, axis_a));
    let second = normalised(e, load(e, axis_b));
    let basis = [first, second, cross_yzx(first, second)];
    for (matrix, target) in [(transform_a, 0x20), (transform_b, 0x60)] {
        let rows = [
            load(e, matrix),
            load(e, matrix.wrapping_add(0x10)),
            load(e, matrix.wrapping_add(0x20)),
        ];
        let table = columns(rows);
        for (index, vector) in (0u32..).zip(basis) {
            store(
                e,
                data.wrapping_add(target + 0x10 * index),
                combine_columns(&table, vector),
            );
        }
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00c7_f690,
        crate::havok::vector_geometry::set_transformed_inverse_pos(
            e,
            crate::word_as(data.wrapping_add(0x50)),
            crate::word_as(transform_a),
            crate::word_as(pivot)
        )
    );
    typed_call!(
        crate::havok::FAMILY,
        0x00c7_f690,
        crate::havok::vector_geometry::set_transformed_inverse_pos(
            e,
            crate::word_as(data.wrapping_add(0x90)),
            crate::word_as(transform_b),
            crate::word_as(pivot)
        )
    );
    for row in 0..3 {
        copy_vec(
            e,
            data.wrapping_add(0x60 + 0x10 * row),
            data.wrapping_add(0xb0 + 0x10 * row),
        );
    }
}

// Typed from 00cded30
#[allow(clippy::too_many_arguments)]
pub fn ragdoll_set_in_body_space(
    e: &mut Engine,
    this: Ptr,
    pivot_a: u32,
    pivot_b: u32,
    second_a: u32,
    second_b: u32,
    axis_a: u32,
    axis_b: u32,
) {
    let data = this.addr();
    // The vector maths is f32 lane by lane. The exe's two cross-product blocks differ only in
    // which operand each `MULPS` keeps as its destination (the NaN it keeps): that changes only
    // NaN payloads, which ADR-0014 leaves aside.
    for (rows, axis, second, pivot, pivot_target) in [
        (
            data.wrapping_add(0x20),
            axis_a,
            second_a,
            pivot_a,
            data.wrapping_add(0x50),
        ),
        (
            data.wrapping_add(0x60),
            axis_b,
            second_b,
            pivot_b,
            data.wrapping_add(0x90),
        ),
    ] {
        let vector = load(e, axis);
        let unit = normalised(e, vector);
        store(e, rows, unit);
        copy_vec(e, second, rows.wrapping_add(0x10));
        let vector = load(e, rows.wrapping_add(0x10));
        let unit = normalised(e, vector);
        store(e, rows.wrapping_add(0x10), unit);
        let first = load(e, rows);
        let second = load(e, rows.wrapping_add(0x10));
        // The exe's two cross-product blocks differ only in which operand each `MULPS` takes as
        // its destination (the NaN it keeps); the lanes are `a x b`.
        let cross = cross_yzx(first, second);
        store(e, rows.wrapping_add(0x20), cross);
        let pivot = load(e, pivot);
        store(e, pivot_target, pivot);
    }
    for row in 0..3 {
        copy_vec(
            e,
            data.wrapping_add(0x60 + 0x10 * row),
            data.wrapping_add(0xb0 + 0x10 * row),
        );
    }
}

// Typed from 00cdef90
pub fn ragdoll_twist_limit(e: &mut Engine, this: Ptr, first: f32, second: f32) {
    let data = this.addr();
    e.with_stack(0x18, |e, frame| {
        let quaternion = frame.addr().wrapping_add(8);
        let scratch = frame.addr().wrapping_add(4);
        let half = (0.5f32).to_bits();
        let first = x87_quiet(first).to_bits();
        let second = x87_quiet(second).to_bits();
        let sum = at_precision!(((R::load(first) + R::load(second)) * R::load(half)).store());
        e.mem.set_f32(scratch, f32::from_bits(sum));
        let angle = -x87_quiet(e.mem.f32(scratch));
        typed_call!(
            FAMILY,
            0x00cb_2450,
            world::set_axis_angle(
                e,
                Ptr::new(quaternion),
                Ptr::new(data.wrapping_add(0x70)),
                angle
            )
        );
        let difference =
            at_precision!(((R::load(second) - R::load(first)) * R::load(half)).store());
        let row = load(e, data.wrapping_add(0x60));
        let turn = load(e, quaternion);
        let turned = rotate_by_quaternion(e, turn, row);
        store(e, data.wrapping_add(0x60), turned);
        let turned = load(e, data.wrapping_add(0x60));
        let axis = load(e, data.wrapping_add(0x70));
        store(e, data.wrapping_add(0x80), cross_yzx(turned, axis));
        e.mem
            .set_f32(data.wrapping_add(0x11c), f32::from_bits(difference));
    });
}

// Typed from 00cdf090
pub fn ragdoll_is_valid(e: &mut Engine, this: Ptr, valid: u32) -> u32 {
    let data = this.addr();
    let ok = e.with_stack(4, |e, scratch| {
        e.mem.set_u8(valid, 1);
        for rotation in [data.wrapping_add(0x20), data.wrapping_add(0x60)] {
            let epsilon = x87_quiet(e.global::<f32>(ORTHONORMAL_EPSILON));
            let got = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_2e70, crate::havok::world_utilities::hkrotation_state::hk_rotation_is_orthonormal(e,crate::word_as(rotation),crate::word_as(scratch.addr()),crate::word_as(epsilon)); registers rotation, scratch.addr(), epsilon)
                .u32();
            if e.mem.u8(got) == 0 {
                return false;
            }
        }
        let float_at =
            |e: &Engine, offset: u32| f64::from(x87_quiet(e.mem.f32(data.wrapping_add(offset))));
        let expected: f64 = e.global(EXPECTED_AT_118);
        if float_at(e, 0x118) != expected {
            return false;
        }
        let angle = float_at(e, 0x11c);
        if !matches!(
            0.0f64.partial_cmp(&angle),
            Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
        ) {
            return false;
        }
        let limit: f64 = e.global(LIMIT_AT_11C);
        if angle.partial_cmp(&limit) != Some(std::cmp::Ordering::Less) {
            return false;
        }
        let not_below = |e: &Engine, high: u32, low: u32| {
            matches!(
                float_at(e, high).partial_cmp(&float_at(e, low)),
                Some(std::cmp::Ordering::Greater | std::cmp::Ordering::Equal)
            )
        };
        not_below(e, 0x130, 0x12c) && not_below(e, 0x108, 0x104)
    });
    e.mem.set_u8(valid, u8::from(ok));
    valid
}

// Typed from 00cdf190
pub fn ragdoll_rotation_a(e: &mut Engine, this: Ptr, out: u32) {
    for row in 0..3 {
        copy_vec(
            e,
            this.addr().wrapping_add(0x20 + 0x10 * row),
            out.wrapping_add(0x10 * row),
        );
    }
}

// Typed from 00cdf1c0
pub fn ragdoll_rotation_b(e: &mut Engine, this: Ptr, out: u32) {
    for row in 0..3 {
        copy_vec(
            e,
            this.addr().wrapping_add(0x60 + 0x10 * row),
            out.wrapping_add(0x10 * row),
        );
    }
}

// Typed from 00cdf1f0
pub fn ragdoll_destructor_body(e: &mut Engine, this: Ptr) {
    let data = this.addr();
    e.mem.set_u32(data, RAGDOLL_VTABLE);
    for slot in 0..3 {
        let motor = e.mem.u32(data.wrapping_add(MOTORS + 4 * slot));
        if motor != 0 {
            e.call(REMOVE_REFERENCE, &args![motor]);
        }
    }
    e.mem.set_u32(data, BASE_OBJECT_VTABLE);
}

// Typed from 00cdf230
pub fn ragdoll_set_target(e: &mut Engine, this: Ptr, matrix: u32) {
    let data = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_55b0,
        crate::havok::matrix_and_memory_ops::hkmatrix3_dispatch::hk_matrix3_set_mul_ov2(
            e,
            crate::word_as(data.wrapping_add(0xb0)),
            crate::word_as(data.wrapping_add(0x60)),
            crate::word_as(matrix)
        )
    );
}

// Typed from 00cdf290
pub fn ragdoll_set_motors_active(e: &mut Engine, this: Ptr, instance: u32, active: u8) {
    let data = this.addr();
    e.mem.set_u8(data.wrapping_add(0xa2), active);
    e.mem.set_u8(data.wrapping_add(0xf2), u8::from(active == 0));
    if instance == 0 {
        return;
    }
    let runtime = e.mem.u32(instance.wrapping_add(0x30));
    if runtime == 0 {
        return;
    }
    let block = e.mem.u32(runtime.wrapping_add(0x1c));
    if block == 0 {
        return;
    }
    for lane in 0..12 {
        e.mem.set_f32(block.wrapping_add(4 * lane), 0.0);
    }
}

// Typed from 00cdf2f0
pub fn ragdoll_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    let data = this.addr();
    e.mem.set_u16(data.wrapping_add(6), 1);
    e.mem.set_u32(data.wrapping_add(8), 0);
    e.mem.set_u32(data, RAGDOLL_VTABLE);
    typed_call!(
        FAMILY,
        0x00cd_f460,
        ragdoll_atoms_construct(e, Ptr::new(data.wrapping_add(0x10)))
    );
    for offset in [0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80, 0x90] {
        store(e, data.wrapping_add(offset), [0.0; 4]);
    }
    for offset in [0x20, 0x34, 0x48, 0x60, 0x74, 0x88] {
        e.mem.set_f32(data.wrapping_add(offset), 1.0);
    }
    e.mem.set_u8(data.wrapping_add(0xf3), 0);
    e.mem.set_f32(data.wrapping_add(0xf8), 0.0);
    e.mem.set_u8(data.wrapping_add(0xf4), 3);
    e.mem.set_u8(data.wrapping_add(0xa2), 0);
    e.mem.set_u16(data.wrapping_add(0xa4), 0x60);
    e.mem.set_u16(data.wrapping_add(0xa6), 0x64);
    for offset in [0xb0, 0xc0, 0xd0] {
        store(e, data.wrapping_add(offset), [0.0; 4]);
    }
    for offset in [0xb0, 0xc4, 0xd8] {
        e.mem.set_f32(data.wrapping_add(offset), 1.0);
    }
    e.mem.set_u32(data.wrapping_add(MOTORS), 0);
    copy_quiet(e, CONSTRUCTOR_FLOAT_104, data.wrapping_add(0x104));
    e.mem.set_u32(data.wrapping_add(MOTORS + 4), 0);
    copy_quiet(e, CONSTRUCTOR_FLOAT_108, data.wrapping_add(0x108));
    e.mem.set_u32(data.wrapping_add(MOTORS + 8), 0);
    e.mem.set_u8(data.wrapping_add(0xff), 0);
    e.mem.set_u8(data.wrapping_add(0x100), 1);
    copy_quiet(e, CONSTRUCTOR_FLOAT_10C, data.wrapping_add(0x10c));
    e.mem.set_u8(data.wrapping_add(0x113), 0);
    copy_quiet(e, CONSTRUCTOR_FLOAT_118, data.wrapping_add(0x118));
    e.mem.set_u8(data.wrapping_add(0x114), 0);
    e.mem.set_u8(data.wrapping_add(0x115), 0);
    e.mem.set_f32(data.wrapping_add(0x11c), 1.0);
    copy_quiet(e, CONSTRUCTOR_FLOAT_10C, data.wrapping_add(0x120));
    typed_call!(FAMILY, 0x00cd_ea00, ragdoll_set_flag_byte(e, this, 1));
    copy_quiet(e, CONSTRUCTOR_FLOAT_12C, data.wrapping_add(0x12c));
    e.mem.set_u8(data.wrapping_add(0x127), 0);
    e.mem.set_u8(data.wrapping_add(0x128), 1);
    copy_quiet(e, CONSTRUCTOR_FLOAT_130, data.wrapping_add(0x130));
    e.mem.set_u8(data.wrapping_add(0x129), 1);
    copy_quiet(e, CONSTRUCTOR_FLOAT_10C, data.wrapping_add(0x134));
    this
}

// Typed from 00cdf460
pub fn ragdoll_atoms_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let atoms = this.addr();
    e.with_stack(4, |e, one| {
        e.mem.set_f32(one.addr(), 1.0);
        e.mem.set_u16(atoms, 2);
        e.mem.set_u16(atoms.wrapping_add(0x90), 0x13);
        e.mem.set_u8(atoms.wrapping_add(0x92), 1);
        e.mem.set_u16(atoms.wrapping_add(0x96), 0);
        e.mem.set_u16(atoms.wrapping_add(0x94), 0);
        e.mem.set_u8(atoms.wrapping_add(0xe2), 1);
        e.mem.set_u8(atoms.wrapping_add(0xe4), 1);
        e.mem.set_u16(atoms.wrapping_add(0xe0), 0x11);
        e.mem.set_u8(atoms.wrapping_add(0xee), 1);
        e.mem.set_u16(atoms.wrapping_add(0xec), 0xf);
        e.mem.set_u8(atoms.wrapping_add(0x106), 0);
        e.mem.set_u8(atoms.wrapping_add(0x102), 1);
        e.mem.set_u16(atoms.wrapping_add(0x100), 0x10);
        e.mem.set_u8(atoms.wrapping_add(0x11a), 0);
        e.mem.set_u8(atoms.wrapping_add(0x116), 1);
        e.mem.set_u16(atoms.wrapping_add(0x114), 0x10);
        e.mem.set_u8(atoms.wrapping_add(0x12a), 0);
        e.mem.set_u16(atoms.wrapping_add(0x128), 5);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ca_9360,
            crate::havok::binary_serialization::hkbasetypes_geometry::hk_ufloat8_operator_assign(
                e,
                crate::word_as(atoms.wrapping_add(0x12b)),
                crate::word_as(one.addr())
            )
        );
    });
    copy_quiet(e, ATOMS_FLOAT_12C, atoms.wrapping_add(0x12c));
    this
}

// Typed from 00cdf530
pub fn ragdoll_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(FAMILY, 0x00cd_f1f0, ragdoll_destructor_body(e, this));
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
        let allocator = e.mem.u32(router.wrapping_add(0x10));
        let size = u32::from(e.mem.u16(this.addr().wrapping_add(4)));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}

// ---- hkpRagdollLimitsData ----

/// The limits data's vtable, the `double` `-100.0`, pi as a widened float, and the floats its
/// constructor loads.
const LIMITS_VTABLE: u32 = 0x010d_0af4;
const LIMITS_MINUS_HUNDRED: u32 = 0x0102_4108;
const LIMITS_PI_AS_DOUBLE: u32 = 0x0101_ff40;
const LIMITS_LOW: u32 = 0x010c_b764;
const LIMITS_HIGH: u32 = 0x010c_b760;
const LIMITS_DAMPING: u32 = 0x0103_0ff0;
const LIMITS_MINUS_HUNDRED_FLOAT: u32 = 0x0102_4100;
const LIMITS_MOTOR_LOW: u32 = 0x010c_b75c;
const LIMITS_MOTOR_HIGH: u32 = 0x0103_13d4;

// Typed from 00d4f130
pub fn ragdoll_limits_get_constraint_info(e: &mut Engine, this: Ptr, info: Ptr) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_1a60, crate::havok::constraint_tools::hkpconstraintdata_scene::hkp_constraint_data_get_constraint_info_util(e,crate::word_as(this.addr().wrapping_add(0x10)),crate::word_as(0xacu32),crate::word_as(info)));
}

// Typed from 00d4f150
pub fn ragdoll_limits_get_runtime_info(e: &mut Engine, _this: Ptr, _unused_0: u32, info: Ptr) {
    e.mem.set_u32(info.addr().wrapping_add(4), 3);
    e.mem.set_u32(info.addr(), 0x1c);
}

// Typed from 00d4f170
pub fn ragdoll_limits_is_valid(e: &mut Engine, this: Ptr, result: Ptr) -> Ptr {
    let me = this.addr();
    let tolerance = x87_quiet_bits(e.global::<u32>(ORTHONORMAL_EPSILON));
    e.with_stack(4, |e, flag| {
        e.mem.set_u8(result.addr(), 1);
        let first = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_2e70, crate::havok::world_utilities::hkrotation_state::hk_rotation_is_orthonormal(e,crate::word_as(me.wrapping_add(0x20)),crate::word_as(flag),crate::word_as(tolerance)); registers me.wrapping_add(0x20), flag, tolerance)
            .u32();
        let mut valid = e.mem.u8(first) != 0;
        e.mem.set_u8(result.addr(), u8::from(valid));
        if valid {
            let second = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_2e70, crate::havok::world_utilities::hkrotation_state::hk_rotation_is_orthonormal(e,crate::word_as(me.wrapping_add(0x50)),crate::word_as(flag),crate::word_as(tolerance)); registers me.wrapping_add(0x50), flag, tolerance)
                .u32();
            valid = e.mem.u8(second) != 0;
        }
        e.mem.set_u8(result.addr(), u8::from(valid));
        // `FLD float; FCOMP double; TEST AH,0x44; JP`: true only when equal.
        if valid {
            let value = f64::from(e.mem.f32(me.wrapping_add(0x9c)));
            valid = value == e.global::<f64>(LIMITS_MINUS_HUNDRED);
        }
        e.mem.set_u8(result.addr(), u8::from(valid));
        // `FLDZ; FCOMP float; TEST AH,0x41; JP`: true when zero is not above the value.
        if valid {
            valid = 0.0 <= f64::from(e.mem.f32(me.wrapping_add(0xa0)));
        }
        e.mem.set_u8(result.addr(), u8::from(valid));
        // `FCOMP double; TEST AH,5; JP`: true when the value is below the constant.
        if valid {
            valid =
                f64::from(e.mem.f32(me.wrapping_add(0xa0))) < e.global::<f64>(LIMITS_PI_AS_DOUBLE);
        }
        e.mem.set_u8(result.addr(), u8::from(valid));
        // `FCOMPP; TEST AH,1; JNZ`: false when [+0xB4] is below [+0xB0] or unordered.
        if valid {
            valid = e.mem.f32(me.wrapping_add(0xb0)) <= e.mem.f32(me.wrapping_add(0xb4));
        }
        e.mem.set_u8(result.addr(), u8::from(valid));
        if valid {
            valid = e.mem.f32(me.wrapping_add(0x88)) <= e.mem.f32(me.wrapping_add(0x8c));
        }
        e.mem.set_u8(result.addr(), u8::from(valid));
        result
    })
}

// Typed from 00d4f270
pub fn ragdoll_limits_set_cone_flag(e: &mut Engine, this: Ptr, flag: u8) {
    e.mem
        .set_u8(this.addr().wrapping_add(0x9a), u8::from(flag != 0) << 4);
}

// Typed from 00d4f290
/// `hkpRagdollLimitsData::getType` (Xbox PDB): 0x13.
pub fn ragdoll_limits_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0x13
}

/// A float the constructor loads and stores through the x87 stack (a signalling NaN is
/// quieted).
fn load_float_bits(e: &Engine, address: u32) -> u32 {
    x87_quiet_bits(e.global::<u32>(address))
}

// Typed from 00d4f2a0
pub fn ragdoll_limits_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me, LIMITS_VTABLE);
    e.mem.set_u32(me.wrapping_add(8), 0);
    e.mem.set_u16(me.wrapping_add(6), 1);
    e.mem.set_u16(me.wrapping_add(0x10), 4);
    e.mem.set_u8(me.wrapping_add(0x82), 1);
    e.mem.set_u16(me.wrapping_add(0x80), 0xf);
    e.mem.set_u8(me.wrapping_add(0x96), 1);
    e.mem.set_u8(me.wrapping_add(0x9a), 0);
    e.mem.set_u16(me.wrapping_add(0x94), 0x10);
    e.mem.set_u16(me.wrapping_add(0xa8), 0x10);
    e.mem.set_u8(me.wrapping_add(0xaa), 1);
    e.mem.set_u8(me.wrapping_add(0xae), 0);
    for base in [0x20, 0x50] {
        for row in [0, 0x10, 0x20] {
            store(e, me.wrapping_add(base + row), [0.0; 4]);
        }
        for diagonal in [0, 0x14, 0x28] {
            e.mem.set_f32(me.wrapping_add(base + diagonal), 1.0);
        }
    }
    e.mem.set_u8(me.wrapping_add(0x83), 0);
    let low = load_float_bits(e, LIMITS_LOW);
    e.mem.set_u8(me.wrapping_add(0x84), 1);
    e.mem.set_u32(me.wrapping_add(0x88), low);
    e.mem.set_u8(me.wrapping_add(0x97), 0);
    let high = load_float_bits(e, LIMITS_HIGH);
    e.mem.set_u8(me.wrapping_add(0x98), 0);
    e.mem.set_u32(me.wrapping_add(0x8c), high);
    e.mem.set_u8(me.wrapping_add(0x99), 0);
    let damping = load_float_bits(e, LIMITS_DAMPING);
    e.mem.set_u32(me.wrapping_add(0x90), damping);
    let minus_hundred = load_float_bits(e, LIMITS_MINUS_HUNDRED_FLOAT);
    e.mem.set_u32(me.wrapping_add(0x9c), minus_hundred);
    e.mem.set_f32(me.wrapping_add(0xa0), 1.0);
    e.mem.set_u32(me.wrapping_add(0xa4), damping);
    typed_call!(
        FAMILY,
        0x00d4_f270,
        ragdoll_limits_set_cone_flag(e, this, 1)
    );
    let motor_low = load_float_bits(e, LIMITS_MOTOR_LOW);
    e.mem.set_u32(me.wrapping_add(0xb0), motor_low);
    e.mem.set_u8(me.wrapping_add(0xac), 1);
    let motor_high = load_float_bits(e, LIMITS_MOTOR_HIGH);
    e.mem.set_u8(me.wrapping_add(0xad), 1);
    e.mem.set_u32(me.wrapping_add(0xb4), motor_high);
    e.mem.set_u8(me.wrapping_add(0xab), 0);
    e.mem.set_u32(me.wrapping_add(0xb8), damping);
    this
}
