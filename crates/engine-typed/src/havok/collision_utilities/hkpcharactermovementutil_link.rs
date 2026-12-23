use crate::havok::character_controller::inverse_length;
use crate::havok::character_listener::length_squared as sum_of_squares;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::{x87_div, x87_load32, x87_mul, x87_mul_store32, x87_store32};
const EPSILON: u32 = 0x0104_da4c;

const HALF: u32 = 0x0101_6248;

const THREE: u32 = 0x0101_7718;

const ZERO: u32 = 0x0101_1d78;

fn cross(p: [f32; 4], q: [f32; 4]) -> [f32; 4] {
    let a = shufps(p, p, 0xc9);
    let b = shufps(q, q, 0xd2);
    let c = shufps(p, p, 0xd2);
    let d = shufps(q, q, 0xc9);
    [0, 1, 2, 3].map(|i| a[i] * b[i] - c[i] * d[i])
}

fn lanes(e: &Engine, at: u32) -> [f32; 4] {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}

pub(in crate::havok) fn set_lanes(e: &mut Engine, at: u32, value: [f32; 4]) {
    for (i, lane) in value.into_iter().enumerate() {
        e.mem.set_f32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            lane,
        );
    }
}

fn shufps(dst: [f32; 4], src: [f32; 4], imm: u32) -> [f32; 4] {
    [
        dst[(imm & 3) as usize],
        dst[((imm >> 2) & 3) as usize],
        src[((imm >> 4) & 3) as usize],
        src[((imm >> 6) & 3) as usize],
    ]
}

// Typed from 00d6aef0
pub fn hkp_character_movement_util_calculate_movement(e: &mut Engine, input: Ptr, output: Ptr) {
    let s = input.addr();
    let epsilon = e.mem.f32(EPSILON);
    let (zero, three, half) = (e.mem.f32(ZERO), e.mem.f32(THREE), e.mem.f32(HALF));
    let first = lanes(e, s + 0x10);
    let second = lanes(e, s + 0x20);
    let cross_a = cross(first, second);
    let length_a = sum_of_squares(cross_a);
    if x87_load32(epsilon.to_bits()) > x87_load32(length_a.to_bits()) {
        return;
    }
    let third = lanes(e, s + 0x30);
    let scale_a = inverse_length(length_a, zero, half, three);
    let unit_a = cross_a.map(|lane| scale_a * lane);
    let cross_b = cross(unit_a, third);
    let scale_b = inverse_length(sum_of_squares(cross_b), zero, half, three);
    let unit_b = cross_b.map(|lane| scale_b * lane);
    let cross_c = cross(unit_b, third);
    let scale_c = inverse_length(sum_of_squares(cross_c), zero, half, three);
    let unit_c = cross_c.map(|lane| scale_c * lane);
    let target = lanes(e, s + 0x40);
    let origin = lanes(e, s + 0x70);
    e.with_stack(0x60, |e, local| {
        let b = local.addr();
        set_lanes(e, b + 0x30, unit_b);
        set_lanes(e, b + 0x40, unit_c);
        set_lanes(e, b + 0x50, third);
        let relative = [0, 1, 2, 3].map(|i| target[i] - origin[i]);
        set_lanes(e, b + 0x10, relative);
        typed_call!(
            FAMILY,
            0x004b_4ab0,
            crate::havok::maths::rows_times_vector(
                e,
                Ptr::new(b + 0x10),
                Ptr::new(b + 0x30),
                Ptr::new(b + 0x10)
            )
        );
        let turned = lanes(e, b + 0x10);
        let desired = lanes(e, s + 0x50);
        let difference = [0, 1, 2, 3].map(|i| desired[i] - turned[i]);
        let length = sum_of_squares(difference);
        set_lanes(e, b + 0x20, difference);
        let speed = e.mem.f32(s);
        let limit = e.mem.f32(s + 0x60);
        let speed_w = x87_load32(speed.to_bits());
        let limit_w = x87_load32(limit.to_bits());
        let over = x87_mul(x87_mul(x87_load32(length.to_bits()), speed_w), speed_w);
        let allowed = x87_mul(limit_w, limit_w);
        let step = if over > allowed {
            let root_ret = engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6040, crate::crt::math::ci_sqrt(e,f64::from(length)); registers f64::from(length));
            let root_bits = x87_store32(root_ret.st0);
            let inverse_bits = x87_store32(x87_div(1.0, x87_load32(root_bits)));
            let factor = f32::from_bits(x87_mul_store32(inverse_bits, limit.to_bits()));
            difference.map(|lane| factor * lane)
        } else {
            difference.map(|lane| speed * lane)
        };
        let moved = [0, 1, 2, 3].map(|i| step[i] + turned[i]);
        set_lanes(e, b + 0x10, moved);
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(e, output, Ptr::new(b + 0x30), Ptr::new(b + 0x10))
        );
    });
    let current = lanes(e, output.addr());
    set_lanes(
        e,
        output.addr(),
        [0, 1, 2, 3].map(|i| origin[i] + current[i]),
    );
}
