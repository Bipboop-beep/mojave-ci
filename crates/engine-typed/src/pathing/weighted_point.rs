//! The nearest point of a set, weighted by distance (`006dc9f0`).

use engine_core::prelude::*;
use engine_core::{entry, typed_call, AbiFn};

/// `0.0` (`double`).
const ZERO: u32 = 0x0101_2060;
/// The zero point (`011f426c`, three words).
const POINT_011F426C: u32 = 0x011f_426c;

// Typed from 006dc9f0
/// The weighted mean of the elements' points nearest to `point` into `out` (an element is a point
/// or a segment); answers the sum of their floats at `+0x18`.
pub fn fn_006dc9f0(e: &mut Engine, this: Ptr, point: Ptr, out: Ptr) -> f32 {
    let (point, out) = (point.addr(), out.addr());
    e.with_stack(0x78, |e, frame| {
        let l = |x: u32| frame.addr() + 0x78 - x;
        let ld = |e: &Engine, address: u32| x87_load32(e.mem.u32(address));
        let m32 = |e: &Engine, address: u32| x87_m32(e.mem.u32(address));
        let pushed = |e: &Engine, address: u32| x87_quiet_bits(e.mem.u32(address));
        let (total, weights) = (l(0x4), l(0x8));
        e.mem.set_u32(total, x87_store32(0.0));
        for offset in [0, 4, 8] {
            let word = e.global::<u32>(POINT_011F426C + offset);
            e.mem.set_u32(out + offset, word);
        }
        e.mem.set_u32(weights, x87_store32(0.0));
        let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
        if count > 0 {
            let chosen = l(0x1c);
            let weight = l(0x24);
            let mut index = 0u32;
            while index < count {
                let element = typed_call!(
                    crate::pathing::FAMILY,
                    0x006a_1400,
                    crate::pathing::pov_search::element_24_forward(
                        e,
                        crate::word_as(this),
                        crate::word_as(index)
                    )
                )
                .into_ret()
                .u32();
                let value = pushed(e, element + 0x1c);
                e.mem.set_u32(weight, value);
                for offset in [0, 4, 8] {
                    let word = e.mem.u32(element + offset);
                    e.mem.set_u32(chosen + offset, word);
                }
                if e.mem.u32(element + 0x20) == 1 {
                    let (direction, to_point) = (l(0x40), l(0x34));
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x0043_9ef0,
                        crate::pathing::point::subtract(
                            e,
                            crate::word_as(element + 0xc),
                            crate::word_as(direction),
                            crate::word_as(element)
                        )
                    );
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x0043_9ef0,
                        crate::pathing::point::subtract(
                            e,
                            crate::word_as(point),
                            crate::word_as(to_point),
                            crate::word_as(element)
                        )
                    );
                    let dot = typed_call!(
                        leaf::FAMILY,
                        0x004b_6190,
                        leaf::point3_dot(e, to_point, direction)
                    )
                    .into_ret()
                    .f64();
                    e.mem.set_u32(l(0x28), x87_store32(dot));
                    let zero: f64 = e.global(ZERO);
                    // `TEST AH,0x5; JP`: on when not below 0 (NaN included).
                    if ld(e, l(0x28)) < zero {
                        for offset in [0, 4, 8] {
                            let word = e.mem.u32(element + offset);
                            e.mem.set_u32(chosen + offset, word);
                        }
                    } else {
                        let squared = typed_call!(
                            crate::pathing::FAMILY,
                            0x004a_7290,
                            crate::pathing::point::length_squared(e, crate::word_as(direction))
                        )
                        .into_ret()
                        .f64();
                        // `TEST AH,0x41; JNZ`: on when not above (NaN
                        // included).
                        if ld(e, l(0x28)) > squared {
                            for offset in [0, 4, 8] {
                                let word = e.mem.u32(element + 0xc + offset);
                                e.mem.set_u32(chosen + offset, word);
                            }
                        } else {
                            let length = typed_call!(
                                crate::cell_refs::FAMILY,
                                0x0045_7910,
                                crate::cell_refs::tes::ni_point3_unitize_get_length(
                                    e,
                                    crate::word_as(direction)
                                )
                            )
                            .into_ret()
                            .f64();
                            e.mem.set_u32(l(0x44), x87_store32(length));
                            let length = pushed(e, l(0x44));
                            let scale = pushed(e, l(0x28));
                            let scaled = typed_call!(
                                crate::dispatch::FAMILY,
                                0x0045_bb20,
                                crate::dispatch::math::times(
                                    e,
                                    crate::word_as(direction),
                                    crate::word_as(l(0x50)),
                                    crate::word_as(scale)
                                )
                            )
                            .addr();
                            let divided = typed_call!(
                                crate::dispatch::FAMILY,
                                0x0053_d280,
                                crate::dispatch::math::divided(
                                    e,
                                    crate::word_as(scaled),
                                    crate::word_as(l(0x5c)),
                                    crate::word_as(length)
                                )
                            )
                            .addr();
                            let sum = typed_call!(
                                crate::pathing::FAMILY,
                                0x0043_9e90,
                                crate::pathing::point::add(
                                    e,
                                    crate::word_as(element),
                                    crate::word_as(l(0x68)),
                                    crate::word_as(divided)
                                )
                            )
                            .addr();
                            for offset in [0, 4, 8] {
                                let word = e.mem.u32(sum + offset);
                                e.mem.set_u32(chosen + offset, word);
                            }
                        }
                    }
                }
                let scale = pushed(e, weight);
                let weighted = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_bb20,
                    crate::dispatch::math::times(
                        e,
                        crate::word_as(chosen),
                        crate::word_as(l(0x74)),
                        crate::word_as(scale)
                    )
                )
                .addr();
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0063_c8a0,
                    crate::pathing::point::add_to(e, crate::word_as(out), crate::word_as(weighted))
                );
                let value = x87_store32(x87_add(ld(e, total), m32(e, element + 0x18)));
                e.mem.set_u32(total, value);
                let value = x87_store32(x87_add(ld(e, weights), m32(e, weight)));
                e.mem.set_u32(weights, value);
                index += 1;
            }
            let divisor = pushed(e, weights);
            typed_call!(
                crate::animation::FAMILY,
                0x0049_41c0,
                crate::animation::anim_object::vector_scale_inverse(
                    e,
                    crate::word_as(out),
                    crate::word_as(divisor)
                )
            );
        }
        f32::from_bits(x87_quiet_bits(e.mem.u32(total)))
    })
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x006d_c9f0, fn_006dc9f0(Ptr, Ptr, Ptr) -> f32)]
}
