//! Differential tests for `NiRenderer` (`gamebryo-031`, 5 functions).

use super::math_world::{
    all_viewer_doubles, make_viewer_strings, object_world, ROUNDING_BY_THREAD,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{renderer, NIMAIN};

const RENDERER_RTTI: u32 = 0x011f_4758;
const RENDERER_GLOBAL: u32 = 0x011f_4748;
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
const HALF_DOUBLE: u32 = 0x0101_1588;
const PI_FLOAT: u32 = 0x0109_bb88;
const TENTH_FLOAT: u32 = 0x0101_e2bc;

const ROTATION_MATRIX: u32 = 0x0041_68a0;
const POINT_UNITIZE: u32 = 0x004a_0c10;
const MATRIX_TIMES_POINT: u32 = 0x004b_4500;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const CLAMPED_ACOS: u32 = 0x00a5_8510;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const CRT_ACOS: u32 = 0x00ec_a1d0;
const REF_DELETE_THIS: u32 = 0x0350_1000;

fn setup_renderer_world(e: &mut Engine) {
    object_world(e);
    all_viewer_doubles(e);
    e.mem.set_cstr(0x5151_0310, b"NiRenderer");
    e.mem.set_u32(RENDERER_RTTI, 0x5151_0310);
    e.mem.set_u32(RENDERER_GLOBAL, 0x7777_0000);
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register(REF_DELETE_THIS, |_, _| Ret::default());
}

fn setup_frame_world(e: &mut Engine) {
    for page in [0x0101_1000, 0x0101_a000, 0x0101_e000, 0x0109_b000] {
        e.map(page, 0x1000);
    }
    e.mem.set_f64(MINUS_ONE_DOUBLE, -1.0);
    e.mem.set_f64(HALF_DOUBLE, 0.5);
    e.mem.set_u32(PI_FLOAT, 0x4049_0fdb);
    e.mem.set_f32(TENTH_FLOAT, 0.1);
    e.register(POINT_UNITIZE, |_, _| Ret::default());
    e.register(ROTATION_MATRIX, |e, a| {
        let m = a[0];
        let vals = [0.8f32, -0.6, 0.1, 0.6, 0.8, -0.2, -0.1, 0.2, 0.95];
        for (i, v) in vals.iter().enumerate() {
            e.mem.set_f32(m + 4 * u32::try_from(i).unwrap_or(0), *v);
        }
        Ret::default()
    });
    e.register(MATRIX_TIMES_POINT, |e, a| {
        for i in 0..3 {
            let v = e.mem.f32(a[2] + 4 * i) + 3.25;
            e.mem.set_f32(a[1] + 4 * i, v);
        }
        a[1].into_ret()
    });
    e.register(CRT_ACOS, |_, _| 0.5123456789f64.into_ret());
    e.register(CLAMPED_ACOS, |_, _| 0.7345678912f64.into_ret());
}

#[test]
fn renderer_rtti_destruct_and_viewer_strings() {
    Diff::new(entry!(0x00a6_2b50, renderer::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();

    Diff::new(entry!(0x00a6_2b60, renderer::destruct(Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            setup_renderer_world(e);
            let this = e.mem.alloc(0x280);
            let vt = e.mem.alloc(0x10);
            e.mem.set_u32(vt + 4, REF_DELETE_THIS);
            for (slot, mode) in [(0x14u32, c.word(0)), (8, c.word(1))] {
                if mode != 0 {
                    let obj = e.mem.alloc(8);
                    e.mem.set_u32(obj, vt);
                    e.mem.set_u32(obj + 4, mode);
                    e.mem.set_u32(this + slot, obj);
                }
            }
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a6_3230,
        renderer::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_renderer_world(e);
        let this = e.mem.alloc(0x280);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a6_3260, renderer::get_viewer_strings(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NI_ALLOC, ARRAY_SET_AT])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_renderer_world(e);
            let this = e.mem.alloc(0x280);
            let strings = make_viewer_strings(e, if c.word(0) != 0 { 0 } else { 4 }, 4);
            vec![this, strings]
        })
        .goes_by_address(&[0x0096_ad30])
        .run()
        .assert_same();
}

#[test]
fn renderer_build_frame_corners() {
    Diff::new(entry!(
        0x00a6_2be0,
        renderer::build_frame_corners(Ptr, Ptr, Ptr, f32, Ptr, Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        ROTATION_MATRIX,
        POINT_UNITIZE,
        MATRIX_TIMES_POINT,
        CLAMPED_ACOS,
        CRT_ACOS,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_frame_world(e);
        let frame = e.mem.alloc(12);
        let u = e.mem.alloc(12);
        let w = e.mem.alloc(12);
        for (p, vals) in [(u, [1.3f32, -2.7, 3.1]), (w, [-4.2f32, 5.1, -6.7])] {
            for (i, v) in vals.iter().enumerate() {
                e.mem.set_f32(p + 4 * u32::try_from(i).unwrap_or(0), *v);
            }
        }
        e.mem.set_u32(frame + 4, u);
        e.mem.set_u32(frame + 8, w);
        let origin = e.mem.alloc(12);
        for (i, v) in [10.125f32, -20.375, 30.625].iter().enumerate() {
            e.mem
                .set_f32(origin + 4 * u32::try_from(i).unwrap_or(0), *v);
        }
        let target = match c.word(0) {
            0..=3 => 0,
            _ => {
                let t = e.mem.alloc(12);
                for (i, v) in [13.75f32, -18.25, 35.125].iter().enumerate() {
                    e.mem.set_f32(t + 4 * u32::try_from(i).unwrap_or(0), *v);
                }
                t
            }
        };
        let p_vals = match c.word(0) {
            0 | 4 => None,
            1 => Some([2.1f32, 0.3, -0.2]),
            2 => Some([0.43f32, -0.37, 0.29]),
            3 => Some([f32::from_bits(0x7f80_0001), 0.1, 0.2]),
            _ => Some([0.33f32, 0.77, -0.55]),
        };
        if let Some(vals) = p_vals {
            let p = e.mem.alloc(12);
            for (i, v) in vals.iter().enumerate() {
                e.mem
                    .set_u32(p + 4 * u32::try_from(i).unwrap_or(0), v.to_bits());
            }
            e.mem.set_u32(frame, p);
        }
        let size = if c.word(1) != 0 {
            3.3333333f32
        } else {
            7.125f32
        };
        let corners = e.mem.alloc(48);
        let axes = e.mem.alloc(24);
        let direction = e.mem.alloc(12);
        vec![
            frame,
            origin,
            target,
            size.to_bits(),
            corners,
            axes,
            direction,
        ]
    })
    .run()
    .assert_same();
}
