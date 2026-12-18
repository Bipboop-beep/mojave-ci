//! Differential tests for `NiTriShapeData::CalculateNormals` (`00a8ed40`) and
//! `NiTriStripsData::CalculateNormals` (`00a8ab40`), including `ROUNDING_BY_THREAD` and
//! 24-bit vs 53-bit precision distinction.

use super::math_world::{with_cw, ROUNDING_BY_THREAD, WORKER_THREAD};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{tri_normals, NIMAIN};

const CREATE_NORMALS: u32 = 0x00a6_69f0;
const MARK_AS_CHANGED: u32 = 0x00a6_7090;
const SCALE_TO_UNIT: u32 = 0x0052_5340;
const SQRT_TABLE_POINTER: u32 = 0x011f_4aa8;
const FAKE_ACTIVE_TRIANGLES: u32 = 0x00ff_33c0;
const FAKE_ACTIVE_VERTICES: u32 = 0x00ff_33c4;

fn set_f32s(e: &mut Engine, at: u32, values: &[f32]) {
    for (i, &v) in values.iter().enumerate() {
        e.mem.set_f32(at + 4 * i as u32, v);
    }
}

fn setup_sqrt_table(e: &mut Engine) {
    e.map(0x011f_4000, 0x1000);
    let table = e.mem.alloc(0x400);
    for i in 0..0x80u32 {
        let lo =
            (f64::from(f32::from_bits((i | 0x3f80) << 16)).sqrt() as f32).to_bits() & 0x007f_ffff;
        let hi =
            (f64::from(f32::from_bits((i | 0x4000) << 16)).sqrt() as f32).to_bits() & 0x007f_ffff;
        e.mem.set_u32(table + i * 4, lo);
        e.mem.set_u32(table + 0x200 + i * 4, hi);
    }
    e.mem.set_u32(SQRT_TABLE_POINTER, table);
}

#[test]
fn tri_shape_calculate_normals_all_branches_and_rounding() {
    Diff::new(entry!(
        0x00a8_ed40,
        tri_normals::tri_shape_calculate_normals(Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[CREATE_NORMALS, SCALE_TO_UNIT, MARK_AS_CHANGED])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_sqrt_table(e);
        e.register(CREATE_NORMALS, |_, _| Ret::default());
        e.register(MARK_AS_CHANGED, |_, _| Ret::default());
        e.register(SCALE_TO_UNIT, |_, _| Ret::default());
        e.register(FAKE_ACTIVE_TRIANGLES, |_, _| 0xffff_0001u32.into_ret());
        e.register(FAKE_ACTIVE_VERTICES, |_, _| 0x0001_0004u32.into_ret());
        let vt = e.mem.alloc(0xb0);
        e.mem.set_u32(vt + 0xa8, FAKE_ACTIVE_TRIANGLES);
        e.mem.set_u32(vt + 0x90, FAKE_ACTIVE_VERTICES);
        let this = e.mem.alloc(0x58);
        e.mem.set_u32(this, vt);
        let vertices = e.mem.alloc(48);
        set_f32s(
            e,
            vertices,
            &[
                0.1, 0.2, 0.3, 1.3333334, -0.7, 0.9, -0.5, 2.7182817, 1.1, 0.0, 0.0, 0.0,
            ],
        );
        let normals = e.mem.alloc(48);
        let list = e.mem.alloc(6);
        for (i, v) in [0u16, 1, 2].into_iter().enumerate() {
            e.mem.set_u16(list + 2 * i as u32, v);
        }
        e.mem.set_u32(this + 0x20, vertices);
        e.mem.set_u32(this + 0x24, normals);
        e.mem.set_u32(this + 0x48, list);
        e.mem.set_u16(this + 0x08, 4);
        if c.word(0) >= 1 {
            let shared = e.mem.alloc(32);
            let zlist = e.mem.alloc(2);
            e.mem.set_u16(zlist, 3);
            let tlist = e.mem.alloc(4);
            e.mem.set_u16(tlist, 3);
            e.mem.set_u16(tlist + 2, 1);
            e.mem.set_u16(shared, 1);
            e.mem.set_u32(shared + 4, zlist);
            e.mem.set_u16(shared + 16, 2);
            e.mem.set_u32(shared + 20, tlist);
            e.mem.set_u32(this + 0x4c, shared);
            e.mem
                .set_u16(this + 0x50, if c.word(0) == 1 { 4 } else { 3 });
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn tri_strips_calculate_normals_all_branches_and_rounding() {
    Diff::new(entry!(
        0x00a8_ab40,
        tri_normals::tri_strips_calculate_normals(Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[CREATE_NORMALS, SCALE_TO_UNIT, MARK_AS_CHANGED])
    .control_words(ROUNDING_BY_THREAD)
    .setup(|e, _| {
        setup_sqrt_table(e);
        e.register(CREATE_NORMALS, |_, _| Ret::default());
        e.register(MARK_AS_CHANGED, |_, _| Ret::default());
        e.register(SCALE_TO_UNIT, |e, a| {
            for i in 0..3u32 {
                let v = e.mem.f32(a[0] + 4 * i);
                e.mem.set_f32(a[0] + 4 * i, v * 0.5);
            }
            Ret::default()
        });
        let this = e.mem.alloc(0x50);
        let vertices = e.mem.alloc(48);
        set_f32s(
            e,
            vertices,
            &[0.0, 0.0, 0.0, 1.3, 0.1, -0.2, -0.4, 1.7, 0.3, 1.1, 1.2, 0.5],
        );
        let normals = e.mem.alloc(48);
        let lengths = e.mem.alloc(4);
        e.mem.set_u16(lengths, 4);
        e.mem.set_u16(lengths + 2, 3);
        let lists = e.mem.alloc(14);
        for (i, v) in [0u16, 1, 2, 3, 1, 1, 2].into_iter().enumerate() {
            e.mem.set_u16(lists + 2 * i as u32, v);
        }
        e.mem.set_u32(this + 0x20, vertices);
        e.mem.set_u32(this + 0x24, normals);
        e.mem.set_u16(this + 0x44, 2);
        e.mem.set_u32(this + 0x48, lengths);
        e.mem.set_u32(this + 0x4c, lists);
        e.mem.set_u16(this + 0x08, 4);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn calculate_normals_distinguishes_main_24_bit_and_worker_53_bit_precision() {
    let run_shape = |cw: u16| -> [u32; 3] {
        with_cw(cw, || {
            let mut e = Engine::new();
            setup_sqrt_table(&mut e);
            e.register(CREATE_NORMALS, |_, _| Ret::default());
            e.register(MARK_AS_CHANGED, |_, _| Ret::default());
            e.register(SCALE_TO_UNIT, |_, _| Ret::default());
            e.register(FAKE_ACTIVE_TRIANGLES, |_, _| 1u32.into_ret());
            e.register(FAKE_ACTIVE_VERTICES, |_, _| 0u32.into_ret());
            let vt = e.mem.alloc(0xb0);
            e.mem.set_u32(vt + 0xa8, FAKE_ACTIVE_TRIANGLES);
            e.mem.set_u32(vt + 0x90, FAKE_ACTIVE_VERTICES);
            let this = e.mem.alloc(0x58);
            e.mem.set_u32(this, vt);
            let vertices = e.mem.alloc(36);
            // Near-cancelling edge cross-product: 24-bit and 53-bit differ in the low bits.
            let a = f32::from_bits(0x3f80_0001);
            let b = f32::from_bits(0x3f80_0003);
            set_f32s(
                &mut e,
                vertices,
                &[0.0, 0.0, 0.0, a, b, 0.0, a + b, b + a, 0.0],
            );
            let normals = e.mem.alloc(36);
            let list = e.mem.alloc(6);
            for (i, v) in [0u16, 1, 2].into_iter().enumerate() {
                e.mem.set_u16(list + 2 * i as u32, v);
            }
            e.mem.set_u32(this + 0x20, vertices);
            e.mem.set_u32(this + 0x24, normals);
            e.mem.set_u32(this + 0x48, list);
            e.mem.set_u16(this + 0x08, 3);
            tri_normals::tri_shape_calculate_normals(&mut e, Ptr::new(this));
            [
                e.mem.u32(normals),
                e.mem.u32(normals + 4),
                e.mem.u32(normals + 8),
            ]
        })
    };
    assert_ne!(run_shape(MAIN_THREAD), run_shape(WORKER_THREAD));
}
