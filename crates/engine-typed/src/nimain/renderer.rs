//! `NiRenderer`: RTTI, destructor, deleting destructor, billboard frame builder and viewer strings
//! (`00a62b50`, `00a62b60`, `00a62be0`, `00a63230`, `00a63260`).

use super::helpers::{
    append_viewer_class_name, copy_words, ni_sized_delete, release_ref, DELETE_CRITICAL_SECTION,
};
use super::object;
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const RENDERER_RTTI: u32 = 0x011f_4758;
const RENDERER_VTABLE: u32 = 0x0109_bb94;
const RENDERER_GLOBAL: u32 = 0x011f_4748;
const RENDERER_SIZE: u32 = 0x280;

const LOCK_OFFSETS: [u32; 3] = [0x180, 0x100, 0x80];
const REF_OFFSETS: [u32; 2] = [0x14, 0x08];

const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
const HALF_DOUBLE: u32 = 0x0101_1588;
const PI_FLOAT: u32 = 0x0109_bb88;
const TENTH_FLOAT: u32 = 0x0101_e2bc;

const FRAME_STACK_SIZE: u32 = 0x54;

fn load32(e: &Engine, addr: u32) -> f64 {
    x87_load32(e.mem.u32(addr))
}

fn op32(e: &Engine, addr: u32) -> f64 {
    x87_m32(e.mem.u32(addr))
}

fn store32(e: &mut Engine, addr: u32, value: f64) {
    e.mem.set_u32(addr, x87_store32(value));
}

fn quiet32(e: &Engine, addr: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(addr))
}

fn unitize_point(e: &mut Engine, point: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_0c10,
        crate::dispatch::math::normalize(e, Ptr::new(point))
    );
}

// Typed from 00a62b50
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(RENDERER_RTTI)
}

// Typed from 00a62b60
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, RENDERER_VTABLE);
    e.mem.set_u32(RENDERER_GLOBAL, 0);
    for offset in LOCK_OFFSETS {
        e.call(DELETE_CRITICAL_SECTION, &args![base + offset]);
    }
    for offset in REF_OFFSETS {
        let object_ptr = e.mem.u32(base + offset);
        if object_ptr != 0 {
            release_ref(e, object_ptr);
        }
    }
    typed_call!(super::FAMILY, 0x00a5_d3d0, object::destruct(e, this.cast()));
}

// Typed from 00a62be0
#[allow(clippy::too_many_arguments)]
pub fn build_frame_corners(
    e: &mut Engine,
    frame: Ptr,
    origin: Ptr,
    target: Ptr,
    size: f32,
    corners: Ptr,
    axes: Ptr,
    direction: Ptr,
) -> bool {
    let first = e.mem.u32(frame.addr());
    let target = target.addr();
    if first == 0 && target == 0 {
        return false;
    }
    let frame = frame.addr();
    let o = origin.addr();
    let d = direction.addr();
    e.with_stack(FRAME_STACK_SIZE, |e, block| {
        let k = |offset: u32| block.addr() + offset - 0x10;
        let m = k(0x40);
        if target == 0 {
            copy_words(e, d, first, 3);
            let p = e.mem.u32(frame);
            let c0 = x87_sub(
                x87_mul(load32(e, p + 8), op32(e, d + 4)),
                x87_mul(load32(e, p + 4), op32(e, d + 8)),
            );
            store32(e, k(0x1c), c0);
            let c1 = x87_sub(
                x87_mul(load32(e, d + 8), op32(e, p)),
                x87_mul(load32(e, p + 8), op32(e, d)),
            );
            store32(e, k(0x20), c1);
            let c2 = x87_sub(
                x87_mul(load32(e, p + 4), op32(e, d)),
                x87_mul(load32(e, d + 4), op32(e, p)),
            );
            store32(e, k(0x24), c2);
            unitize_point(e, k(0x1c));
            let dot = x87_add(
                x87_add(
                    x87_mul(load32(e, p + 4), op32(e, d + 4)),
                    x87_mul(load32(e, p), op32(e, d)),
                ),
                x87_mul(load32(e, p + 8), op32(e, d + 8)),
            );
            let cosine = x87_load32(x87_store32(dot));
            // FCOM -1.0 takes pi on below/equal/unordered; FLD1; FCOMP takes 0 on >= 1/unordered.
            let angle = if !PartialOrd::gt(&cosine, &e.mem.f64(MINUS_ONE_DOUBLE)) {
                load32(e, PI_FLOAT)
            } else if !PartialOrd::gt(&1.0, &cosine) {
                0.0
            } else {
                let raw = typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_a1d0,
                    crate::crt::math_a::ci_acos(e, cosine)
                );
                x87_load32(x87_store32(raw))
            };
            let angle = x87_quiet_bits(x87_store32(angle));
            let axis = [
                quiet32(e, k(0x1c)),
                quiet32(e, k(0x20)),
                quiet32(e, k(0x24)),
            ];
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_68a0,
                crate::extra_data::records::rotation_matrix(
                    e,
                    m,
                    f32::from_bits(angle),
                    f32::from_bits(axis[0]),
                    f32::from_bits(axis[1]),
                    f32::from_bits(axis[2]),
                )
            );
            let mm = |e: &Engine, i: u32| load32(e, m + 4 * i);
            let mo = |e: &Engine, i: u32| op32(e, m + 4 * i);
            let u = e.mem.u32(frame + 4);
            let r0 = x87_add(
                x87_mul(load32(e, u + 8), mm(e, 2)),
                x87_add(
                    x87_mul(load32(e, u + 4), mm(e, 1)),
                    x87_mul(load32(e, u), mm(e, 0)),
                ),
            );
            store32(e, k(0x1c), r0);
            let r1 = x87_add(
                x87_add(
                    x87_mul(load32(e, u), mm(e, 3)),
                    x87_mul(load32(e, u + 4), mm(e, 4)),
                ),
                x87_mul(load32(e, u + 8), mo(e, 5)),
            );
            store32(e, k(0x20), r1);
            let r1_bits = e.mem.u32(k(0x20));
            e.mem.set_u32(k(0x14), r1_bits);
            let r2 = x87_add(
                x87_add(
                    x87_mul(load32(e, u + 4), mo(e, 7)),
                    x87_mul(load32(e, u), mo(e, 6)),
                ),
                x87_mul(load32(e, u + 8), mo(e, 8)),
            );
            let r0_bits = e.mem.u32(k(0x1c));
            e.mem.set_u32(k(0x10), r0_bits);
            store32(e, k(0x24), r2);
            let r2_bits = e.mem.u32(k(0x24));
            e.mem.set_u32(k(0x18), r2_bits);
            let w = e.mem.u32(frame + 8);
            let q0 = x87_add(
                x87_mul(mm(e, 2), load32(e, w + 8)),
                x87_add(
                    x87_mul(mm(e, 1), load32(e, w + 4)),
                    x87_mul(mm(e, 0), load32(e, w)),
                ),
            );
            store32(e, k(0x28), q0);
            let q1 = x87_add(
                x87_add(
                    x87_mul(mm(e, 3), load32(e, w)),
                    x87_mul(mm(e, 4), op32(e, w + 4)),
                ),
                x87_mul(load32(e, w + 8), mo(e, 5)),
            );
            store32(e, k(0x2c), q1);
            let q2 = x87_add(
                x87_add(
                    x87_mul(mm(e, 6), op32(e, w)),
                    x87_mul(mm(e, 7), op32(e, w + 4)),
                ),
                x87_mul(load32(e, w + 8), mo(e, 8)),
            );
            let q0_bits = e.mem.u32(k(0x28));
            e.mem.set_u32(k(0x1c), q0_bits);
            store32(e, k(0x30), q2);
            let q1_bits = e.mem.u32(k(0x2c));
            let q2_bits = e.mem.u32(k(0x30));
            e.mem.set_u32(k(0x24), q2_bits);
            e.mem.set_u32(k(0x20), q1_bits);
        } else if first == 0 {
            let t0 = x87_store32(x87_sub(load32(e, target), op32(e, o)));
            let t1 = x87_store32(x87_sub(load32(e, target + 4), op32(e, o + 4)));
            let t2 = x87_store32(x87_sub(load32(e, target + 8), op32(e, o + 8)));
            e.mem.set_u32(d, t0);
            e.mem.set_u32(d + 4, t1);
            e.mem.set_u32(d + 8, t2);
            e.mem.set_u32(k(0x10), x87_store32(0.0));
            let tenth = quiet32(e, TENTH_FLOAT);
            e.mem.set_u32(k(0x14), tenth);
            e.mem.set_u32(k(0x18), x87_store32(1.0));
            unitize_point(e, k(0x10));
            let x = x87_sub(
                x87_mul(load32(e, d + 8), load32(e, k(0x14))),
                x87_mul(load32(e, d + 4), load32(e, k(0x18))),
            );
            store32(e, k(0x1c), x);
            let y = x87_sub(
                x87_mul(load32(e, k(0x18)), load32(e, d)),
                x87_mul(load32(e, d + 8), load32(e, k(0x10))),
            );
            store32(e, k(0x20), y);
            let z = x87_sub(
                x87_mul(load32(e, k(0x10)), load32(e, d + 4)),
                x87_mul(load32(e, k(0x14)), op32(e, d)),
            );
            store32(e, k(0x24), z);
            unitize_point(e, k(0x1c));
            let x = x87_sub(
                x87_mul(load32(e, d + 8), load32(e, k(0x20))),
                x87_mul(load32(e, d + 4), load32(e, k(0x24))),
            );
            let y = x87_sub(
                x87_mul(load32(e, k(0x24)), load32(e, d)),
                x87_mul(load32(e, d + 8), load32(e, k(0x1c))),
            );
            let z = x87_sub(
                x87_mul(load32(e, k(0x1c)), load32(e, d + 4)),
                x87_mul(load32(e, k(0x20)), op32(e, d)),
            );
            store32(e, k(0x14), y);
            store32(e, k(0x10), x);
            store32(e, k(0x18), z);
            unitize_point(e, k(0x10));
        } else {
            store32(e, k(0x1c), x87_sub(load32(e, target), op32(e, o)));
            store32(e, k(0x20), x87_sub(load32(e, target + 4), op32(e, o + 4)));
            store32(e, k(0x24), x87_sub(load32(e, target + 8), op32(e, o + 8)));
            unitize_point(e, k(0x1c));
            let s0 = x87_store32(x87_add(load32(e, first), op32(e, k(0x1c))));
            let s1 = x87_store32(x87_add(load32(e, first + 4), op32(e, k(0x20))));
            let s2 = x87_store32(x87_add(load32(e, first + 8), op32(e, k(0x24))));
            e.mem.set_u32(d, s0);
            e.mem.set_u32(d + 4, s1);
            e.mem.set_u32(d + 8, s2);
            unitize_point(e, d);
            let p = e.mem.u32(frame);
            let c0 = x87_sub(
                x87_mul(load32(e, p + 8), op32(e, d + 4)),
                x87_mul(load32(e, d + 8), op32(e, p + 4)),
            );
            store32(e, k(0x1c), c0);
            let c1 = x87_sub(
                x87_mul(load32(e, d + 8), op32(e, p)),
                x87_mul(load32(e, p + 8), op32(e, d)),
            );
            store32(e, k(0x20), c1);
            let c2 = x87_sub(
                x87_mul(load32(e, d), op32(e, p + 4)),
                x87_mul(load32(e, p), op32(e, d + 4)),
            );
            store32(e, k(0x24), c2);
            unitize_point(e, k(0x1c));
            let axis = [
                quiet32(e, k(0x1c)),
                quiet32(e, k(0x20)),
                quiet32(e, k(0x24)),
            ];
            let dot = x87_add(
                x87_add(
                    x87_mul(load32(e, p + 4), op32(e, d + 4)),
                    x87_mul(load32(e, p), op32(e, d)),
                ),
                x87_mul(load32(e, p + 8), op32(e, d + 8)),
            );
            let cosine = x87_quiet_bits(x87_store32(dot));
            let angle = typed_call!(
                crate::dispatch::FAMILY,
                0x00a5_8510,
                crate::dispatch::math::clamped_acos(e, f32::from_bits(cosine))
            );
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_68a0,
                crate::extra_data::records::rotation_matrix(
                    e,
                    m,
                    angle,
                    f32::from_bits(axis[0]),
                    f32::from_bits(axis[1]),
                    f32::from_bits(axis[2]),
                )
            );
            let u = e.mem.u32(frame + 4);
            let result = typed_call!(
                crate::dispatch::FAMILY,
                0x004b_4500,
                crate::dispatch::math::rotate(e, Ptr::new(m), Ptr::new(k(0x34)), Ptr::new(u))
            )
            .addr();
            copy_words(e, k(0x10), result, 3);
            let w = e.mem.u32(frame + 8);
            let result = typed_call!(
                crate::dispatch::FAMILY,
                0x004b_4500,
                crate::dispatch::math::rotate(e, Ptr::new(m), Ptr::new(k(0x34)), Ptr::new(w))
            )
            .addr();
            copy_words(e, k(0x1c), result, 3);
        }
        unitize_point(e, d);

        let half = x87_mul(x87_load32(size.to_bits()), e.mem.f64(HALF_DOUBLE));
        let h = x87_load32(x87_store32(half));
        let c = corners.addr();
        let q = [load32(e, k(0x1c)), load32(e, k(0x20)), load32(e, k(0x24))];
        let a0 = x87_store32(x87_mul(h, q[0]));
        let a1 = x87_store32(x87_mul(q[1], h));
        let a2 = x87_store32(x87_mul(h, q[2]));
        e.mem
            .set_u32(c, x87_store32(x87_add(load32(e, o), x87_m32(a0))));
        e.mem
            .set_u32(c + 4, x87_store32(x87_add(x87_load32(a1), op32(e, o + 4))));
        e.mem
            .set_u32(c + 8, x87_store32(x87_add(load32(e, o + 8), x87_m32(a2))));
        let b0 = x87_store32(x87_mul(q[0], h));
        let b1 = x87_store32(x87_mul(q[1], h));
        let b2 = x87_store32(x87_mul(q[2], h));
        for (i, b) in [b0, b1, b2].into_iter().enumerate() {
            let i = u32::try_from(i).unwrap_or(0);
            let v = x87_store32(x87_sub(load32(e, o + 4 * i), x87_m32(b)));
            e.mem.set_u32(c + 0x0c + 4 * i, v);
        }
        let r = [load32(e, k(0x10)), load32(e, k(0x14)), load32(e, k(0x18))];
        let c0 = x87_store32(x87_mul(h, r[0]));
        let c1 = x87_store32(x87_mul(r[1], h));
        let c2 = x87_store32(x87_mul(h, r[2]));
        e.mem
            .set_u32(c + 0x18, x87_store32(x87_add(load32(e, o), x87_m32(c0))));
        e.mem.set_u32(
            c + 0x1c,
            x87_store32(x87_add(x87_load32(c1), op32(e, o + 4))),
        );
        e.mem.set_u32(
            c + 0x20,
            x87_store32(x87_add(load32(e, o + 8), x87_m32(c2))),
        );
        let d0 = x87_store32(x87_mul(r[0], h));
        let d1 = x87_store32(x87_mul(r[1], h));
        let d2 = x87_store32(x87_mul(h, r[2]));
        for (i, b) in [d0, d1, d2].into_iter().enumerate() {
            let i = u32::try_from(i).unwrap_or(0);
            let v = x87_store32(x87_sub(load32(e, o + 4 * i), x87_m32(b)));
            e.mem.set_u32(c + 0x24 + 4 * i, v);
        }
        copy_words(e, axes.addr(), k(0x10), 6);
    });
    true
}

// Typed from 00a63230
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00a6_2b60, destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), RENDERER_SIZE);
    }
    this
}

// Typed from 00a63260
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d6e0,
        object::get_viewer_strings(e, this, strings.cast())
    );
    append_viewer_class_name(e, RENDERER_RTTI, strings);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a6_2b50, get_rtti() -> Ptr),
        entry!(0x00a6_2b60, destruct(Ptr)),
        entry!(
            0x00a6_2be0,
            build_frame_corners(Ptr, Ptr, Ptr, f32, Ptr, Ptr, Ptr) -> bool
        ),
        entry!(0x00a6_3230, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a6_3260, get_viewer_strings(Ptr, Ptr)),
    ]
}
