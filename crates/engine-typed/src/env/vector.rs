//! Four-lane collision vectors with three spatial components.
use crate::crt::low_word;
use crate::{cell_refs, dispatch};
use engine_core::{prelude::*, sse, typed::leaf, x87::rsqrt_estimate};

fn lanes(e: &Engine, vector: Ptr) -> [f32; 4] {
    [0, 4, 8, 12].map(|offset| e.mem.f32(vector.addr().wrapping_add(offset)))
}

fn copy_result(e: &mut Engine, out: Ptr, temp: Ptr, values: [f32; 4]) {
    for (offset, value) in [0, 4, 8, 12].into_iter().zip(values) {
        e.mem.set_f32(temp.addr() + offset, value);
    }
    typed_call!(
        dispatch::FAMILY,
        0x004a_3c90,
        dispatch::math::copy_16(e, out, temp)
    );
}

// Typed from 0062b0a0
pub fn dot(e: &mut Engine, left: Ptr, out: Ptr, right: Ptr) -> Ptr {
    let a = lanes(e, left);
    let b = lanes(e, right);
    let z = sse::mul(a[2], b[2]);
    // The scalar adds leave the other three lanes holding the shuffled Z product.
    let sum = sse::add(z, sse::add(sse::mul(a[1], b[1]), sse::mul(a[0], b[0])));
    e.with_stack(16, |e, temp| copy_result(e, out, temp, [sum, z, z, z]));
    out
}

// Typed from 0062af00
pub fn inverse_length(e: &mut Engine, vector: Ptr, out: Ptr) -> Ptr {
    let half: f32 = e.global(0x0101_6248);
    let three: f32 = e.global(0x0101_7718);
    let zero: f32 = e.global(0x0101_1d78);
    e.with_stack(32, |e, temp| {
        let product = typed_call!(super::FAMILY,0x0062_b0a0,dot(e,vector,temp,vector);inline);
        let address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, product));
        let square = e.mem.f32(address);
        let estimate = rsqrt_estimate(square);
        let refined = (half * estimate) * (three - (square * estimate) * estimate);
        let value = if square == zero { 0.0 } else { refined };
        copy_result(e, out, temp.byte_add(16), [value, 0.0, 0.0, 0.0]);
    });
    out
}

// Typed from 0062aea0
pub fn normalize(e: &mut Engine, vector: Ptr) {
    e.with_stack(32, |e, temp| {
        let scalar = typed_call!(super::FAMILY,0x0062_af00,inverse_length(e,vector,temp);inline);
        let expanded = temp.byte_add(16);
        typed_call!(
            cell_refs::FAMILY,
            0x0056_1240,
            cell_refs::reference_lifecycle::splat_first_lane(e, scalar, expanded)
        );
        let factors = lanes(e, expanded);
        let values = lanes(e, vector);
        for (i, (factor, value)) in factors.into_iter().zip(values).enumerate() {
            e.mem.set_f32(
                vector.addr().wrapping_add(low_word(i as u64) * 4),
                sse::mul(factor, value),
            );
        }
    });
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0062_aea0, normalize(Ptr)),
        entry!(0x0062_af00,inverse_length(Ptr,Ptr)->Ptr),
        entry!(0x0062_b0a0,dot(Ptr,Ptr,Ptr)->Ptr),
    ]
}
