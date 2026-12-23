//! Gradient noise, registry lifetime and texture lookup.
use super::FAMILY;
use crate::native::to_float;
use engine_core::prelude::*;
use engine_core::x87::x87_quiet as quiet;

const SIX: u32 = 0x0103_4208;
const FIFTEEN: u32 = 0x0101_5a38;
const TEN: u32 = 0x0102_0758;
const ZERO: u32 = 0x0101_2060;
const TWO_HUNDRED_FIFTY_SIX: u32 = 0x0102_31d8;
const OFFSET: u32 = 0x0101_7a10;
const ONE: u32 = 0x0101_2070;
const PERMUTATION: u32 = 0x0120_3b58;
const PERMUTATION_COPY: u32 = 0x0120_3f58;
const GRADIENTS: u32 = 0x0120_3350;
const GRADIENTS_COPY: u32 = 0x0120_3750;
const TABLES_BUILT: u32 = 0x0120_4360;
const REGISTRIES_STARTED: u32 = 0x0120_4364;

// Typed from 00c5d2b0
pub fn fade(e: &mut Engine, t: f32) -> f32 {
    let t = f64::from(t);
    let six: f64 = e.global(SIX);
    let fifteen: f64 = e.global(FIFTEEN);
    let ten: f64 = e.global(TEN);
    let cube = x87_mul(x87_mul(t, t), t);
    let quartic = x87_mul(cube, t);
    let fifth = x87_mul(x87_mul(quartic, t), six);
    let fourth = x87_mul(quartic, fifteen);
    let third = x87_mul(cube, ten);
    to_float(x87_add(x87_sub(fifth, fourth), third))
}

// Typed from 00c5d300
pub fn interpolate(_e: &mut Engine, t: f32, a: f32, b: f32) -> f32 {
    to_float(x87_add(
        x87_mul(x87_sub(f64::from(b), f64::from(a)), f64::from(t)),
        f64::from(a),
    ))
}

fn entry_address(table: u32, index: u32) -> u32 {
    table.wrapping_add(index.wrapping_mul(4))
}

fn signed_remainder(value: u32, mask: u32) -> u32 {
    let masked = value & (0x8000_0000 | mask);
    if masked & 0x8000_0000 != 0 {
        (masked.wrapping_sub(1) | !mask).wrapping_add(1)
    } else {
        masked
    }
}

// Typed from 00c5d320
pub fn sample(e: &mut Engine, x: f32) -> f32 {
    let built: f32 = e.global(TABLES_BUILT);
    let zero: f64 = e.global(ZERO);

    if f64::from(built) == zero {
        let scale: f64 = e.global(TWO_HUNDRED_FIFTY_SIX);
        let mut i = 0u32;
        while i < 0x100 {
            e.mem.set_u32(entry_address(PERMUTATION, i), i);
            let random = u32::from_ne_bytes(
                typed_call!(crate::crt::FAMILY, 0x00ec_adb8, crate::crt::math::rand(e))
                    .to_ne_bytes(),
            );
            let value = signed_remainder(random, 0x1ff).wrapping_sub(0x100);
            let gradient = to_float(x87_div(
                f64::from(i32::from_ne_bytes(value.to_ne_bytes())),
                scale,
            ));
            e.mem.set_f32(entry_address(GRADIENTS, i), gradient);
            i = i.wrapping_add(1);
        }
        loop {
            i = i.wrapping_sub(1);
            if i == 0 {
                break;
            }
            let held = e.mem.u32(entry_address(PERMUTATION, i));
            let random = u32::from_ne_bytes(
                typed_call!(crate::crt::FAMILY, 0x00ec_adb8, crate::crt::math::rand(e))
                    .to_ne_bytes(),
            );
            let other = signed_remainder(random, 0xff);
            let moved = e.mem.u32(entry_address(PERMUTATION, other));
            e.mem.set_u32(entry_address(PERMUTATION, i), moved);
            e.mem.set_u32(entry_address(PERMUTATION, other), held);
        }
        i = 0;
        while i < 0x102 {
            let value = e.mem.u32(entry_address(PERMUTATION, i));
            e.mem.set_u32(entry_address(PERMUTATION_COPY, i), value);
            let gradient = quiet(e.mem.f32(entry_address(GRADIENTS, i)));
            e.mem.set_f32(entry_address(GRADIENTS_COPY, i), gradient);
            i = i.wrapping_add(1);
        }
        e.set_global(TABLES_BUILT, 1.0f32);
    }
    let offset: f64 = e.global(OFFSET);
    let shifted = to_float(x87_add(f64::from(x), offset));
    let cell = typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, f64::from(quiet(shifted))); registers f64::from(quiet(shifted))).u32() & 0xff;
    let next = cell.wrapping_add(1) & 0xff;
    let whole = typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, f64::from(quiet(shifted))); registers f64::from(quiet(shifted))).i32();
    let fraction = to_float(x87_sub(f64::from(shifted), f64::from(whole)));
    let one: f64 = e.global(ONE);
    let fraction_less_one = to_float(x87_sub(f64::from(fraction), one));
    let fade = typed_call!(FAMILY, 0x00c5_d2b0, fade(e, quiet(fraction)));
    let index = e.mem.u32(entry_address(PERMUTATION, cell));
    let gradient = e.mem.f32(entry_address(GRADIENTS, index));
    let first = to_float(x87_mul(f64::from(fraction), f64::from(gradient)));
    let index = e.mem.u32(entry_address(PERMUTATION, next));
    let gradient = e.mem.f32(entry_address(GRADIENTS, index));
    let second = to_float(x87_mul(f64::from(fraction_less_one), f64::from(gradient)));
    typed_call!(
        FAMILY,
        0x00c5_d300,
        interpolate(e, quiet(fade), quiet(first), quiet(second))
    )
}

// Typed from 00c5d4e0
pub fn startup(e: &mut Engine) {
    if e.global::<u8>(REGISTRIES_STARTED) == 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00c6_5530,
            crate::dispatch::unplaced_b_g4_b::fn_00c65530(e)
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00c5_5200,
            crate::scene::bsbound::fn_00c55200(e)
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00c5_46c0,
            crate::scene::bsfurnituremarker::fn_00c546c0(e)
        );
        typed_call!(
            crate::particles::FAMILY,
            0x00c6_18f0,
            crate::particles::array_tags::init_points(e)
        );
        typed_call!(
            crate::nimain::FAMILY,
            0x00c5_f240,
            crate::nimain::texture_data::init_name(e)
        );
        typed_call!(
            crate::particles::FAMILY,
            0x00c6_16c0,
            crate::particles::array_tags::init_weights(e)
        );
        typed_call!(
            crate::nimain::FAMILY,
            0x00c4_3500,
            crate::nimain::flags::init_name(e)
        );
        e.set_global(REGISTRIES_STARTED, 1u8);
    }
}

// Typed from 00c5d520
pub fn shutdown(e: &mut Engine) {
    if e.global::<u8>(REGISTRIES_STARTED) != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00c6_55d0,
            crate::dispatch::unplaced_b_g4_b::fn_00c655d0(e)
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00c5_52a0,
            crate::scene::bsbound::fn_00c552a0(e)
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00c5_4760,
            crate::scene::bsfurnituremarker::fn_00c54760(e)
        );
        typed_call!(
            crate::particles::FAMILY,
            0x00c6_1990,
            crate::particles::array_tags::release_points(e)
        );
        typed_call!(
            crate::nimain::FAMILY,
            0x00c5_f2e0,
            crate::nimain::texture_data::release_name(e)
        );
        typed_call!(
            crate::particles::FAMILY,
            0x00c6_1760,
            crate::particles::array_tags::release_weights(e)
        );
        typed_call!(
            crate::nimain::FAMILY,
            0x00c4_35a0,
            crate::nimain::flags::release_name(e)
        );
        e.set_global(REGISTRIES_STARTED, 0u8);
    }
}

// Typed from 00c5d560
pub fn lookup(e: &mut Engine, object: Ptr) -> u32 {
    let holder = e.vcall(object.addr(), 0x9c, &[]).u32();
    let name = e.mem.u32(holder);
    e.with_stack(0x104, |e, buffer| {
        e.with_stack(0x10, |e, locals| {
            let first = locals.addr();
            let second = first + 8;
            typed_call!(crate::archives::FAMILY, 0x00af_4200, crate::archives::paths::data_relative_path(e, crate::word_as(name), crate::word_as(buffer), 0x104));
            typed_call!(crate::archives::FAMILY, 0x00af_d270, crate::archives::finder::hash_path(e, crate::word_as(buffer), crate::word_as(first), crate::word_as(second)));
            typed_call!(crate::archives::FAMILY, 0x00af_6540, crate::archives::find_file::entry_of_type(e, crate::word_as(1u32), crate::word_as(first), crate::word_as(second), crate::word_as(buffer)); words 1u32, first, second, buffer)
        })
    })
}
