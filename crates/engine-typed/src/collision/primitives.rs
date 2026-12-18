//! `NiSegment`, `NiSphere`, `NiTrigon`, and `NiSphereTriIntersector::Pseudodistance`.

use super::query_helpers::{load_f32, op_f32, unitize_point};
use crate::nimain::helpers::stream_io_stack;
use engine_core::prelude::*;
use engine_core::typed_call;

const SEGMENT_DIRECTION: u32 = 0x0c;
const SPHERE_RADIUS: u32 = 0x0c;
const TRIGON_EDGE0: u32 = 0x0c;
const TRIGON_EDGE1: u32 = 0x18;

const INTERSECTOR_SPHERE: u32 = 0x38;
const INTERSECTOR_TRI: u32 = 0x3c;
const INTERSECTOR_INV_RADIUS_SQR: u32 = 0x60;
const INTERSECTOR_PARAM0: u32 = 0x64;
const INTERSECTOR_PARAM1: u32 = 0x68;
const INTERSECTOR_STACK_BYTES: u32 = 0x30;
const TRI_BYTES: u32 = 0x24;

const SQR_DISTANCE_POINT_TRIANGLE: u32 = 0x00eb_5450;
const ONE_DOUBLE: u32 = 0x0101_2070;

// Typed from 00eb6090
pub fn segment_get_point(e: &mut Engine, this: Ptr, out: Ptr, parameter: f32) -> Ptr {
    let s = this.addr();
    let t = x87_load32(parameter.to_bits());
    let along = [
        x87_store32(x87_mul(load_f32(e, s.wrapping_add(SEGMENT_DIRECTION)), t)),
        x87_store32(x87_mul(
            load_f32(e, s.wrapping_add(SEGMENT_DIRECTION + 4)),
            t,
        )),
        x87_store32(x87_mul(t, op_f32(e, s.wrapping_add(SEGMENT_DIRECTION + 8)))),
    ];
    for (axis, word) in along.iter().enumerate() {
        let offset = 4 * axis as u32;
        let sum = x87_store32(x87_add(load_f32(e, s.wrapping_add(offset)), x87_m32(*word)));
        e.mem.set_u32(out.addr().wrapping_add(offset), sum);
    }
    out
}

// Typed from 00eb60e0
pub fn segment_equals(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    (0..6u32).all(|index| {
        let offset = 4 * index;
        let mine = load_f32(e, this.addr().wrapping_add(offset));
        let theirs = load_f32(e, other.addr().wrapping_add(offset));
        theirs == mine
    })
}

// Typed from 00a69ac0
pub fn sphere_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9be0,
        crate::nimain::color::color_load_binary(e, this, stream)
    );
    stream_io_stack(e, stream, false, this.addr().wrapping_add(SPHERE_RADIUS), 4);
}

// Typed from 00eb5410
pub fn sphere_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_9780,
        crate::nimain::color::color_save_binary(e, this, stream)
    );
    stream_io_stack(e, stream, true, this.addr().wrapping_add(SPHERE_RADIUS), 4);
}

// Typed from 00eb3830
pub fn trigon_get_normal(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let t = this.addr();
    let product = |e: &Engine, a: u32, b: u32| {
        x87_mul(load_f32(e, t.wrapping_add(a)), op_f32(e, t.wrapping_add(b)))
    };
    let y = x87_store32(x87_sub(
        product(e, TRIGON_EDGE1, TRIGON_EDGE0 + 8),
        product(e, TRIGON_EDGE1 + 8, TRIGON_EDGE0),
    ));
    let z = x87_store32(x87_sub(
        product(e, TRIGON_EDGE0, TRIGON_EDGE1 + 4),
        product(e, TRIGON_EDGE1, TRIGON_EDGE0 + 4),
    ));
    let x = x87_store32(x87_sub(
        product(e, TRIGON_EDGE1 + 8, TRIGON_EDGE0 + 4),
        product(e, TRIGON_EDGE0 + 8, TRIGON_EDGE1 + 4),
    ));
    let o = out.addr();
    e.mem.set_u32(o, x);
    e.mem.set_u32(o.wrapping_add(4), x87_quiet_bits(y));
    e.mem.set_u32(o.wrapping_add(8), x87_quiet_bits(z));
    unitize_point(e, o);
    out
}

// Typed from 00eb5bf0
pub fn sphere_tri_pseudodistance(
    e: &mut Engine,
    this: Ptr,
    sphere_velocity: Ptr,
    triangle_velocity: Ptr,
    time: f32,
) -> f64 {
    let base = this.addr();
    let t = x87_load32(time.to_bits());
    e.with_stack(INTERSECTOR_STACK_BYTES, |e, locals| {
        let point = locals.addr();
        let triangle = point + 0x0c;
        let v = sphere_velocity.addr();
        let shift = [
            x87_store32(x87_mul(load_f32(e, v), t)),
            x87_store32(x87_mul(load_f32(e, v.wrapping_add(4)), t)),
            x87_store32(x87_mul(load_f32(e, v.wrapping_add(8)), t)),
        ];
        let center = e.mem.u32(base + INTERSECTOR_SPHERE).wrapping_add(4);
        let y = x87_store32(x87_add(
            load_f32(e, center.wrapping_add(4)),
            x87_m32(shift[1]),
        ));
        let z = x87_store32(x87_add(
            load_f32(e, center.wrapping_add(8)),
            x87_m32(shift[2]),
        ));
        let x = x87_store32(x87_add(load_f32(e, center), x87_m32(shift[0])));
        for offset in (0..TRI_BYTES).step_by(4) {
            let word = e.mem.u32(base + INTERSECTOR_TRI + offset);
            e.mem.set_u32(triangle + offset, word);
        }
        e.mem.set_u32(point, x);
        e.mem.set_u32(point + 4, x87_quiet_bits(y));
        e.mem.set_u32(point + 8, x87_quiet_bits(z));
        let w = triangle_velocity.addr();
        let shift = [
            x87_store32(x87_mul(load_f32(e, w), t)),
            x87_store32(x87_mul(load_f32(e, w.wrapping_add(4)), t)),
            x87_store32(x87_mul(t, op_f32(e, w.wrapping_add(8)))),
        ];
        let corner = [
            x87_store32(x87_add(x87_load32(shift[0]), op_f32(e, triangle))),
            x87_store32(x87_add(load_f32(e, triangle + 4), x87_m32(shift[1]))),
            x87_store32(x87_add(load_f32(e, triangle + 8), x87_m32(shift[2]))),
        ];
        for (axis, word) in corner.iter().enumerate() {
            e.mem.set_u32(triangle + 4 * axis as u32, *word);
        }
        let squared = e
            .call(
                SQR_DISTANCE_POINT_TRIANGLE,
                &args![
                    point,
                    triangle,
                    base + INTERSECTOR_PARAM0,
                    base + INTERSECTOR_PARAM1
                ],
            )
            .f64();
        let scaled = x87_mul(squared, op_f32(e, base + INTERSECTOR_INV_RADIUS_SQR));
        let one = e.mem.f64(ONE_DOUBLE);
        x87_load32(x87_store32(x87_sub(scaled, one)))
    })
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00eb_6090, segment_get_point(Ptr, Ptr, f32) -> Ptr),
        entry!(0x00eb_60e0, segment_equals(Ptr, Ptr) -> bool),
        entry!(0x00a6_9ac0, sphere_load_binary(Ptr, Ptr)),
        entry!(0x00eb_5410, sphere_save_binary(Ptr, Ptr)),
        entry!(0x00eb_3830, trigon_get_normal(Ptr, Ptr) -> Ptr),
        entry!(
            0x00eb_5bf0,
            sphere_tri_pseudodistance(Ptr, Ptr, Ptr, f32) -> f64
        ),
    ]
}
