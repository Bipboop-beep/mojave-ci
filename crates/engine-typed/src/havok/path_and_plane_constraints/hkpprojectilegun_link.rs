use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
use std::cmp::Ordering;
const FLY_AXIS: u32 = esp(0x10);

const FLY_PRODUCT: u32 = esp(0x60);

const FLY_ROTATION: u32 = esp(0x90);

const FLY_SCRATCH: u32 = esp(0xc);

const TURN_EPSILON: u32 = 0x0107_18c0;

const TURN_SCALE: u32 = 0x0107_2f80;

const FLY_TRANSFORM: u32 = esp(0x20);

const fn esp(offset: u32) -> u32 {
    offset - 4
}

fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}

fn inverse_length(e: &Engine, sum: f32) -> f32 {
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

const HALF_F32: u32 = 0x0101_6248;

const THREE_F32: u32 = 0x0101_7718;

const ZERO_F32: u32 = 0x0101_1d78;

const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

fn projectile_at(e: &Engine, gun: u32, index: u32) -> u32 {
    let array = e.mem.u32(gun + 0x2c);
    e.mem.u32(array + 4 * index)
}

// Typed from 00e44990
pub fn hkp_gun_projectile_fly_true(e: &mut Engine, body: Ptr, threshold: f32, turn_rate: f32) {
    let body = body.addr();
    e.with_stack(0xbc, |e, frame| {
        let f = frame.addr();
        let rows = [
            load_vec(e, body + 0x100),
            load_vec(e, body + 0x110),
            load_vec(e, body + 0x120),
        ];
        let velocity = load_vec(e, body + 0x1b0);
        let first_row = load_vec(e, body + 0xf0);
        for (index, row) in rows.into_iter().enumerate() {
            store_vec(
                e,
                f + FLY_TRANSFORM
                    + 0x10 * (u32::try_from(index).expect("index fits in a game word") + 1),
                row,
            );
        }
        let speed = sum3(zip_with(velocity, velocity, |a, b| a * b)).sqrt();
        e.mem.set_f32(f + FLY_SCRATCH, speed);
        store_vec(e, f + FLY_TRANSFORM, first_row);
        let faster = f64::from(x87_quiet(threshold)).partial_cmp(&f64::from(x87_quiet(speed)))
            == Some(Ordering::Less);
        if !faster {
            return;
        }
        let epsilon = x87_quiet(e.global::<f32>(TURN_EPSILON));
        let unit_factor = inverse_length(e, sum3(zip_with(velocity, velocity, |a, b| a * b)));
        let unit = velocity.map(|lane| unit_factor * lane);
        let plus = zip_with(
            shufps(first_row, first_row, 0xd2),
            shufps(unit, unit, 0xc9),
            |a, b| a * b,
        );
        let minus = zip_with(
            shufps(first_row, first_row, 0xc9),
            shufps(unit, unit, 0xd2),
            |a, b| a * b,
        );
        let cross = zip_with(plus, minus, |a, b| a - b);
        let squared = sum3(zip_with(cross, cross, |a, b| a * b));
        let length = squared.sqrt();
        e.mem.set_f32(f + FLY_SCRATCH, length);
        let length = x87_quiet(length);
        let longer = f64::from(length).partial_cmp(&f64::from(epsilon)) == Some(Ordering::Greater);
        if !longer {
            return;
        }
        let scale: f64 = e.global(TURN_SCALE);
        let angle =
            crate::native::to_float((f64::from(length) * f64::from(x87_quiet(turn_rate))) * scale);
        e.mem.set_f32(f + FLY_SCRATCH, angle);
        let angle = x87_quiet(e.mem.f32(f + FLY_SCRATCH));
        let axis_factor = inverse_length(e, squared);
        store_vec(e, f + FLY_AXIS, cross.map(|lane| axis_factor * lane));
        typed_call!(
            FAMILY,
            0x00cb_2e30,
            crate::havok::entity_simulation::hk_rotation_set_axis_angle(
                e,
                Ptr::new(f + FLY_ROTATION),
                f + FLY_AXIS,
                angle
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cd_55b0,
            crate::havok::matrix_and_memory_ops::hkmatrix3_dispatch::hk_matrix3_set_mul_ov2(
                e,
                crate::word_as(Ptr::<()>::new(f + FLY_PRODUCT)),
                crate::word_as(Ptr::<()>::new(f + FLY_ROTATION)),
                crate::word_as(Ptr::<()>::new(f + FLY_TRANSFORM))
            )
        );
        for row in 0..3 {
            copy_vec(
                e,
                f + FLY_PRODUCT + 0x10 * row,
                f + FLY_TRANSFORM + 0x10 * row,
            );
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ca_8890,
            crate::havok::rigid_body::rigid_body_set_transform(
                e,
                crate::word_as(body),
                crate::word_as(f + FLY_TRANSFORM)
            )
        );
    });
}

// Typed from 00e44ef0
pub fn finished_projectiles_are_released_by_moving_the_last_into_their_place(
    e: &mut Engine,
    this: Ptr,
) {
    let gun = this.addr();
    let mut count = e.mem.i32(gun + 0x30);
    let mut index: i32 = 0;
    while index < count {
        let projectile = projectile_at(e, gun, index as u32);
        if e.mem.u8(projectile + 0xc) & 1 != 0 {
            e.call(REMOVE_REFERENCE, &args![projectile]);
            let last = e.mem.i32(gun + 0x30).wrapping_sub(1);
            e.mem.set_i32(gun + 0x30, last);
            if last != index {
                let array = e.mem.u32(gun + 0x2c);
                let moved = e.mem.u32(array + 4 * last as u32);
                e.mem.set_u32(array + 4 * index as u32, moved);
            }
            count -= 1;
            index -= 1;
        }
        index += 1;
    }
}

type Vec4 = [f32; 4];

fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}

fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_f32(addr + 4 * u32::try_from(lane).expect("four lanes"), value);
    }
}

fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}

fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
