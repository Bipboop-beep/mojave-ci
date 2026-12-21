//! `NiIntersector` base class: constructor, deleting destructor, getters, `Test`, and `Find`.

use super::query_helpers::{load_f32, mm_free, op_f32};
use engine_core::prelude::*;

const NI_INTERSECTOR_VTABLE: u32 = 0x010f_1a84;
const NO_CONTACT_FLOAT: u32 = 0x010f_1a7c;
const TOUCHING_THRESHOLD: u32 = 0x0104_da4c;
const ZERO_FLOAT: u32 = 0x0101_1d78;
const POINTS_EQUAL: u32 = 0x0043_90c0;

const FIELD_MAX_TIME: u32 = 0x04;
const FIELD_TIME_STEP: u32 = 0x08;
const FIELD_INV_TIME_STEP: u32 = 0x0c;
const FIELD_THRESHOLD: u32 = 0x10;
const FIELD_MAX_ITERATIONS: u32 = 0x14;
const FIELD_INTERSECTION_TYPE: u32 = 0x18;
const FIELD_CONTACT_TIME: u32 = 0x1c;
const FIELD_CONTACT_POINT: u32 = 0x20;
const FIELD_CONTACT_NORMAL: u32 = 0x2c;
const INTERSECTOR_END: u32 = 0x38;

const SLOT_FIND: u32 = 0x08;
const SLOT_PSEUDODISTANCE: u32 = 0x0c;
const SLOT_CONTACT_INFO: u32 = 0x10;

const INTERSECTION_NONE: u32 = 1;
const INTERSECTION_TOUCH: u32 = 2;
const INTERSECTION_OVERLAP: u32 = 3;

fn eval_pseudodistance(
    e: &mut Engine,
    this: u32,
    velocity0: Ptr,
    velocity1: Ptr,
    time_bits: u32,
) -> u32 {
    x87_store32(
        e.vcall(
            this,
            SLOT_PSEUDODISTANCE,
            &args![velocity0, velocity1, time_bits],
        )
        .f64(),
    )
}

fn finish(e: &mut Engine, base: u32, kind: u32, time_bits: u32, velocity0: Ptr, velocity1: Ptr) {
    e.mem.set_u32(base + FIELD_CONTACT_TIME, time_bits);
    e.mem.set_u32(base + FIELD_INTERSECTION_TYPE, kind);
    if kind != INTERSECTION_NONE {
        e.vcall(base, SLOT_CONTACT_INFO, &args![velocity0, velocity1]);
    }
}

/// Tail-jumps to virtual `Find` (slot +8), preserving full `Ret` (eax + st0).
pub fn test(e: &mut Engine, this: Ptr, velocity0: Ptr, velocity1: Ptr) -> Ret {
    e.vcall(this.addr(), SLOT_FIND, &args![velocity0, velocity1])
}

// Typed from 00eae6e0
pub fn test_entry(e: &mut Engine, words: &[u32]) -> Ret {
    test(
        e,
        Ptr::new(words[0]),
        Ptr::new(words[1]),
        Ptr::new(words[2]),
    )
}

// Typed from 00eae6f0
pub fn contact_time(e: &mut Engine, this: Ptr) -> f64 {
    load_f32(e, this.addr() + FIELD_CONTACT_TIME)
}

// Typed from 00eae700
pub fn contact_point(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_add(FIELD_CONTACT_POINT))
}

// Typed from 00eae710
pub fn contact_normal(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_add(FIELD_CONTACT_NORMAL))
}

// Typed from 00eae720
pub fn construct(
    e: &mut Engine,
    this: Ptr,
    max_time: f32,
    derivative_time_step: f32,
    pseudodistance_threshold: f32,
    max_iterations: i32,
) -> Ptr {
    let base = this.addr();
    let no_contact = x87_quiet_bits(e.mem.u32(NO_CONTACT_FLOAT));
    e.mem.set_u32(base, NI_INTERSECTOR_VTABLE);
    for offset in (FIELD_CONTACT_POINT..INTERSECTOR_END).step_by(4) {
        e.mem.set_u32(base + offset, no_contact);
    }
    e.mem.set_i32(base + FIELD_MAX_ITERATIONS, max_iterations);
    e.mem.set_u32(base + FIELD_INTERSECTION_TYPE, 0);
    e.mem
        .set_u32(base + FIELD_MAX_TIME, x87_quiet_bits(max_time.to_bits()));
    let step = x87_load32(derivative_time_step.to_bits());
    e.mem.set_u32(base + FIELD_TIME_STEP, x87_store32(step));
    e.mem
        .set_u32(base + FIELD_INV_TIME_STEP, x87_store32(x87_div(1.0, step)));
    e.mem.set_u32(
        base + FIELD_THRESHOLD,
        x87_quiet_bits(pseudodistance_threshold.to_bits()),
    );
    e.mem.set_u32(base + FIELD_CONTACT_TIME, no_contact);
    this
}

// Typed from 00eae770
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), NI_INTERSECTOR_VTABLE);
    if flags & 1 != 0 {
        mm_free(e, this.addr());
    }
    this
}

// Typed from 00eae7a0
pub fn find(e: &mut Engine, this: Ptr, velocity0: Ptr, velocity1: Ptr) {
    let base = this.addr();
    let no_contact = x87_quiet_bits(e.mem.u32(NO_CONTACT_FLOAT));
    let start = eval_pseudodistance(e, base, velocity0, velocity1, 0);
    let start_value = x87_load32(start);
    if -load_f32(e, base + FIELD_THRESHOLD) >= start_value {
        finish(e, base, INTERSECTION_OVERLAP, 0, velocity0, velocity1);
        return;
    }
    if start_value <= op_f32(e, TOUCHING_THRESHOLD) {
        finish(e, base, INTERSECTION_TOUCH, 0, velocity0, velocity1);
        return;
    }
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_90c0,
        crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(
            e,
            crate::word_as(velocity0),
            crate::word_as(velocity1)
        )
    ) {
        finish(e, base, INTERSECTION_NONE, no_contact, velocity0, velocity1);
        return;
    }
    let back = x87_store32(x87_sub(0.0, load_f32(e, base + FIELD_TIME_STEP)));
    let before = eval_pseudodistance(e, base, velocity0, velocity1, back);
    let slope = x87_store32(x87_mul(
        x87_sub(start_value, x87_m32(before)),
        op_f32(e, base + FIELD_INV_TIME_STEP),
    ));
    if x87_m32(slope) >= 0.0 {
        finish(e, base, INTERSECTION_NONE, no_contact, velocity0, velocity1);
        return;
    }
    let max_time = x87_quiet_bits(e.mem.u32(base + FIELD_MAX_TIME));
    let at_end = eval_pseudodistance(e, base, velocity0, velocity1, max_time);
    if 0.0 < x87_m32(at_end) {
        let near_end = x87_store32(x87_sub(
            load_f32(e, base + FIELD_MAX_TIME),
            op_f32(e, base + FIELD_TIME_STEP),
        ));
        let near_end = eval_pseudodistance(e, base, velocity0, velocity1, x87_quiet_bits(near_end));
        let end_slope = x87_store32(x87_mul(
            x87_sub(x87_load32(at_end), x87_m32(near_end)),
            op_f32(e, base + FIELD_INV_TIME_STEP),
        ));
        if x87_load32(end_slope) < op_f32(e, ZERO_FLOAT) {
            finish(e, base, INTERSECTION_NONE, no_contact, velocity0, velocity1);
            return;
        }
    }
    let mut time = 0u32;
    let mut value = x87_load32(start);
    let mut derivative = x87_load32(slope);
    let mut iteration = 1i32;
    while iteration <= e.mem.i32(base + FIELD_MAX_ITERATIONS) {
        time = x87_store32(x87_sub(x87_load32(time), x87_div(value, derivative)));
        let next = x87_load32(time);
        if load_f32(e, base + FIELD_MAX_TIME) < next {
            finish(e, base, INTERSECTION_NONE, no_contact, velocity0, velocity1);
            return;
        }
        let distance = eval_pseudodistance(e, base, velocity0, velocity1, x87_quiet_bits(time));
        if load_f32(e, base + FIELD_THRESHOLD) >= x87_load32(distance) {
            break;
        }
        let earlier = x87_store32(x87_sub(next, op_f32(e, base + FIELD_TIME_STEP)));
        let earlier = eval_pseudodistance(e, base, velocity0, velocity1, x87_quiet_bits(earlier));
        value = x87_load32(distance);
        let step_slope = x87_store32(x87_mul(
            x87_sub(value, x87_m32(earlier)),
            op_f32(e, base + FIELD_INV_TIME_STEP),
        ));
        derivative = x87_load32(step_slope);
        if derivative >= 0.0 {
            finish(e, base, INTERSECTION_NONE, no_contact, velocity0, velocity1);
            return;
        }
        iteration += 1;
    }
    finish(
        e,
        base,
        INTERSECTION_TOUCH,
        x87_quiet_bits(time),
        velocity0,
        velocity1,
    );
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        (0x00ea_e6e0, test_entry as AbiFn),
        entry!(0x00ea_e6f0, contact_time(Ptr) -> f64),
        entry!(0x00ea_e700, contact_point(Ptr) -> Ptr),
        entry!(0x00ea_e710, contact_normal(Ptr) -> Ptr),
        entry!(0x00ea_e720, construct(Ptr, f32, f32, f32, i32) -> Ptr),
        entry!(0x00ea_e770, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ea_e7a0, find(Ptr, Ptr, Ptr)),
    ]
}
