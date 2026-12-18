use super::query_support::{
    alloc_floats, alloc_stream, map_collision_globals, register_unitize_stubs, ROUNDING_BY_THREAD,
    UNITIZE,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::collision::{primitives, COLLISION};
use engine_typed::nimain::NIMAIN;

#[test]
fn segment_get_point_and_equals() {
    Diff::new(entry!(
        0x00eb_6090,
        primitives::segment_get_point(Ptr, Ptr, f32) -> Ptr
    ))
    .family(&COLLISION)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let (seg, t) = match c.word(0) {
            0 => (
                alloc_floats(e, &[1.25, -2.5, 3.75, 0.3, -4.1, 0.7]),
                0.333_333_34f32,
            ),
            1 => (alloc_floats(e, &[0.0, 0.0, 0.0, 1.0, 2.0, 3.0]), -0.0),
            2 => (alloc_floats(e, &[1e-5, 2.0, -3.0, 1e5, 0.1, -0.7]), 1.7),
            _ => (alloc_floats(e, &[f32::NAN, 1.0, 2.0, 3.0, 4.0, 5.0]), 0.5),
        };
        let out = e.mem.alloc(12);
        vec![seg, out, t.to_bits()]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00eb_60e0,
        primitives::segment_equals(Ptr, Ptr) -> bool
    ))
    .family(&COLLISION)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let a = alloc_floats(e, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        let b = alloc_floats(e, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        match c.word(0) {
            0 => {}
            1 => e.mem.set_f32(b + 0x14, 6.5),
            2 => e.mem.set_f32(b, -1.0),
            3 => {
                e.mem.set_f32(a + 8, f32::NAN);
                e.mem.set_f32(b + 8, f32::NAN);
            }
            _ => {
                e.mem.set_f32(a, -0.0);
                e.mem.set_f32(b, 0.0);
            }
        }
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn sphere_load_and_save_binary() {
    Diff::new(entry!(
        0x00a6_9ac0,
        primitives::sphere_load_binary(Ptr, Ptr)
    ))
    .family(&COLLISION)
    .family(&NIMAIN)
    .setup(|e, _| {
        let sphere = alloc_floats(e, &[0.0, 0.0, 0.0, 0.0]);
        let stream = alloc_stream(e);
        vec![sphere, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00eb_5410,
        primitives::sphere_save_binary(Ptr, Ptr)
    ))
    .family(&COLLISION)
    .family(&NIMAIN)
    .setup(|e, _| {
        let sphere = alloc_floats(e, &[1.0, -2.5, 3.25, 4.5]);
        let stream = alloc_stream(e);
        vec![sphere, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn trigon_get_normal_and_sphere_tri_pseudodistance() {
    Diff::new(entry!(
        0x00eb_3830,
        primitives::trigon_get_normal(Ptr, Ptr) -> Ptr
    ))
    .family(&COLLISION)
    .goes_by_address(&[UNITIZE])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        register_unitize_stubs(e);
        let trigon = match c.word(0) {
            0 => alloc_floats(e, &[0.0, 0.0, 0.0, 2.3, -1.7, 0.9, -0.4, 3.1, 1.3]),
            1 => alloc_floats(e, &[1.0, 2.0, 3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            _ => alloc_floats(
                e,
                &[
                    0.0,
                    0.0,
                    0.0,
                    f32::from_bits(0x7f80_0001),
                    1.0,
                    2.0,
                    3.0,
                    4.0,
                    5.0,
                ],
            ),
        };
        let out = e.mem.alloc(12);
        vec![trigon, out]
    })
    .run()
    .assert_same();

    const SQR_DIST: u32 = 0x00eb_5450;
    Diff::new(entry!(
        0x00eb_5bf0,
        primitives::sphere_tri_pseudodistance(Ptr, Ptr, Ptr, f32) -> f64
    ))
    .family(&COLLISION)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        map_collision_globals(e);
        let sphere = alloc_floats(e, &[0.0, 1.3, -2.7, 4.1, 1.5]);
        let this = e.mem.alloc(0x6c);
        e.mem.set_u32(this + 0x38, sphere);
        for (i, v) in [0.2f32, -0.3, 0.5, 1.7, 0.4, -0.9, -0.6, 2.1, 0.8]
            .iter()
            .enumerate()
        {
            e.mem.set_f32(this + 0x3c + 4 * i as u32, *v);
        }
        e.mem
            .set_f32(this + 0x60, if c.word(0) == 1 { 0.333_333_34 } else { 0.5 });
        let v0 = alloc_floats(e, &[0.7, -1.1, 0.3]);
        let v1 = alloc_floats(e, &[-0.5, 0.9, 1.2]);
        let dist = match c.word(0) {
            0 => 4.25f64,
            1 => 0.123_456_789f64,
            _ => 0.0f64,
        };
        e.register_double(SQR_DIST, move |e, a| {
            e.mem.set_f32(a[2], 0.25);
            e.mem.set_f32(a[3], 0.5);
            Ret {
                st0: dist,
                ..Ret::default()
            }
        });
        let t = if c.word(0) == 2 { 0.0f32 } else { 0.75f32 };
        vec![this, v0, v1, t.to_bits()]
    })
    .run()
    .assert_same();
}
