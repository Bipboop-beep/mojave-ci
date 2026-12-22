//! Differential tests for `NiPSysDragFieldModifier`, `NiPSysDragModifier` and the six
//! `NiPSysEmitter*Ctlr` float controllers (`gamebryo-044`: 50 functions).

use super::cp9_support::*;
use super::*;
use crate::configure::Configure;
use engine_typed::particles::{drag_field, drag_modifier, emitter_float_ctlrs};

fn make_drag_world(e: &mut Engine, active: u16) -> (u32, u32, u32) {
    let sys = e.mem.alloc(0x110);
    let obj = e.mem.alloc(0xa0);
    e.mem.set_u32(obj + 8, 0x010b_d550);
    // Identity world transforms with non-zero translation on obj.
    for base in [sys + 0x68, obj + 0x68] {
        e.mem.set_u32(base, 1.0f32.to_bits());
        e.mem.set_u32(base + 0x10, 1.0f32.to_bits());
        e.mem.set_u32(base + 0x20, 1.0f32.to_bits());
        e.mem.set_u32(base + 0x30, 1.0f32.to_bits());
    }
    e.mem.set_u32(obj + 0x68 + 0x24, 0.25f32.to_bits());
    e.mem.set_u32(obj + 0x68 + 0x28, 0.5f32.to_bits());
    e.mem.set_u32(obj + 0x68 + 0x2c, 0.75f32.to_bits());

    let data = e.mem.alloc(0x7c);
    let n = u32::from(active).max(1);
    let verts = e.mem.alloc(12 * n);
    let infos = e.mem.alloc(0x1c * n);
    for i in 0..n {
        let v = verts + 12 * i;
        e.mem.set_u32(v, (1.0 + 2.0 * i as f32).to_bits());
        e.mem.set_u32(v + 4, (0.5 + 1.5 * i as f32).to_bits());
        e.mem.set_u32(v + 8, (0.25 + i as f32).to_bits());
        let info = infos + 0x1c * i;
        e.mem.set_u32(info, 2.0f32.to_bits());
        e.mem.set_u32(info + 4, (-1.5f32).to_bits());
        e.mem.set_u32(info + 8, 0.75f32.to_bits());
        e.mem.set_u32(info + 0x14, (0.25 * i as f32).to_bits());
    }
    e.mem.set_u16(data + 0x50, active);
    e.mem.set_u32(data + 0x20, verts);
    e.mem.set_u32(data + 0x70, infos);
    (sys, obj, data)
}

// ---- drag_field (10 functions) ----

#[test]
fn drag_field_all_functions_match_translation() {
    Diff::new(entry!(0x00c2_c800, drag_field::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_c810,
        drag_field::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x40), case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_c830,
        drag_field::update_unbounded_no_dir(Ptr<_>, f32, Ptr<_>)
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[0, 3]), Input::Of(&[0x3e99_999a, 0x40a0_0000])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let (_, _, data) = make_drag_world(e, case.word(0) as u16);
        let m = e.mem.alloc(0x40);
        e.mem.set_u32(m + 0x1c, case.word(1));
        vec![m, 1.3f32.to_bits(), data]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_c8d0,
        drag_field::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let m = e.mem.alloc(0x40);
        e.mem.set_u8(m + 0x30, 1);
        e.mem.set_u32(m + 0x34, 1.0f32.to_bits());
        e.mem.set_u32(m + 0x38, 2.0f32.to_bits());
        e.mem.set_u32(m + 0x3c, 3.0f32.to_bits());
        vec![m, e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_c950,
        drag_field::update_no_attenuation_no_dir(Ptr<_>, f32, Ptr<_>)
    ))
    .with(cp9_float_diff)
    .inputs(&[
        Input::Of(&[0, 3]),
        Input::Of(&[0x0000_0000, 0x3eb3_3333, 0x40a0_0000]),
    ])
    .setup(|e, case| {
        setup_cp9_world(e);
        let (sys, obj, data) = make_drag_world(e, case.word(0) as u16);
        let m = e.mem.alloc(0x40);
        e.mem.set_u32(m + 0x10, sys);
        e.mem.set_u32(m + 0x18, obj);
        e.mem.set_u32(m + 0x1c, case.word(1));
        e.mem.set_u32(m + 0x2c, 6.0f32.to_bits());
        vec![m, 1.25f32.to_bits(), data]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_cae0,
        drag_field::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        e.mem.set_u32(CP9_SCRATCH + 0x34, case.word(2));
        let a = e.mem.alloc(0x40);
        let b = e.mem.alloc(0x40);
        e.mem.set_u8(a + 0x30, 1);
        e.mem.set_u8(b + 0x30, case.word(1) as u8);
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c2_cb20, drag_field::update(Ptr<_>, f32, Ptr<_>)))
        .with(cp9_float_diff)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, case| {
            setup_cp9_world(e);
            let (sys, obj, data) = make_drag_world(e, 3);
            let m = e.mem.alloc(0x40);
            e.mem.set_u32(m + 0x10, sys);
            e.mem.set_u32(m + 0x18, obj);
            e.mem.set_u32(m + 0x1c, 0.35f32.to_bits());
            e.mem.set_u32(m + 0x20, 0.25f32.to_bits());
            e.mem.set_u8(m + 0x24, 1);
            e.mem.set_u32(m + 0x28, 3.0f32.to_bits());
            e.mem.set_u32(m + 0x2c, 9.0f32.to_bits());
            e.mem.set_u8(m + 0x30, 1);
            e.mem.set_u32(m + 0x34, 1.0f32.to_bits());
            e.mem.set_u32(CP9_SCRATCH + 0x34, 1);
            match case.word(0) {
                0 => e.mem.set_u32(m + 0x1c, 0), // magnitude == 0
                1 => e.mem.set_u32(m + 0x18, 0), // null field_object
                2 => {
                    // fast path: no direction, no attenuation, unbounded
                    e.mem.set_u8(m + 0x30, 0);
                    e.mem.set_u32(m + 0x20, 0);
                    e.mem.set_u8(m + 0x24, 0);
                }
                3 => {
                    // fast path: no direction, no attenuation, bounded
                    e.mem.set_u8(m + 0x30, 0);
                    e.mem.set_u32(m + 0x20, 0);
                    e.mem.set_u8(m + 0x24, 1);
                }
                4 => {
                    // general path without direction, high drag -> zero_velocity
                    e.mem.set_u8(m + 0x30, 0);
                    e.mem.set_u32(m + 0x1c, 4.0f32.to_bits());
                }
                5 => {
                    // general path with direction == ZERO_POINT, elapsed == 0 on particle 0
                    e.mem.set_u32(CP9_SCRATCH + 0x34, 0);
                    let infos = e.mem.u32(data + 0x70);
                    e.mem.set_u32(infos + 0x14, 1.3f32.to_bits());
                }
                _ => {
                    // general path with direction != ZERO_POINT, drag < 1
                }
            }
            vec![m, 1.3f32.to_bits(), data]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c2_ce10, drag_field::load_binary(Ptr<_>, Ptr<_>)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[0, 1, 7])])
        .setup(|e, case| {
            setup_cp9_world(e);
            vec![
                e.mem.alloc(0x40),
                make_stream(e, 0x1401_0001, &[case.word(0)]),
            ]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c2_ce70, drag_field::save_binary(Ptr<_>, Ptr<_>)))
        .with(cp9_diff)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            setup_cp9_world(e);
            let m = e.mem.alloc(0x40);
            e.mem.set_u8(m + 0x30, case.word(0) as u8);
            vec![m, make_stream(e, 0x1401_0001, &[])]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_cec0,
        drag_field::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 12])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let m = e.mem.alloc(0x40);
        e.mem.set_u8(m + 0x30, case.word(0) as u8);
        let strings = make_viewer_strings(e, case.word(1) as u16, 0, 4);
        vec![m, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

// ---- drag_modifier (10 functions) ----

#[test]
fn drag_modifier_all_functions_match_translation() {
    Diff::new(entry!(0x00c2_c0a0, drag_modifier::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_3cf0,
        drag_modifier::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x34), case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_c030,
        drag_modifier::construct(Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x34)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c2_c080, drag_modifier::factory() -> Ptr<_>))
        .with(cp9_diff)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            setup_cp9_world(e);
            e.mem.set_u32(CP9_SCRATCH, case.word(0));
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_c0b0,
        drag_modifier::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let m = e.mem.alloc(0x34);
        e.mem.set_u32(m + 0x1c, 1.0f32.to_bits());
        e.mem.set_u32(m + 0x28, 0x7f80_0001); // sNaN quieted
        e.mem.set_u32(m + 0x2c, 2.0f32.to_bits());
        e.mem.set_u32(m + 0x30, 5.0f32.to_bits());
        vec![m, e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_c170,
        drag_modifier::update(Ptr<_>, f32, Ptr<_>)
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let (sys, obj, data) = make_drag_world(e, 3);
        let m = e.mem.alloc(0x34);
        e.mem.set_u32(m + 0x10, sys);
        e.mem.set_u32(m + 0x18, obj);
        e.mem.set_u32(m + 0x1c, 1.0f32.to_bits());
        e.mem.set_u32(m + 0x20, 0.5f32.to_bits());
        e.mem.set_u32(m + 0x24, 0.25f32.to_bits());
        e.mem.set_u32(m + 0x28, 0.05f32.to_bits());
        e.mem.set_u32(m + 0x2c, 1.5f32.to_bits());
        e.mem.set_u32(m + 0x30, 4.5f32.to_bits());
        match case.word(0) {
            0 => e.mem.set_u32(m + 0x28, 0),                // percentage == 0
            1 => e.mem.set_u16(data + 0x50, 0),             // active == 0
            2 => e.mem.set_u32(m + 0x18, 0),                // drag_obj == 0
            3 => e.mem.set_u32(m + 0x28, 0.5f32.to_bits()), // scaled > 1.0 branch
            _ => {} // scaled <= 1.0, range/falloff/skip all exercised across the 3 particles
        }
        vec![m, 1.1f32.to_bits(), data]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_c450,
        drag_modifier::load_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let stream = make_stream(
            e,
            0x1401_0001,
            &[0.1f32.to_bits(), 2.0f32.to_bits(), 5.0f32.to_bits()],
        );
        vec![e.mem.alloc(0x34), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_c4f0,
        drag_modifier::save_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let m = e.mem.alloc(0x34);
        e.mem.set_u32(m + 0x18, 0x4444);
        vec![m, make_stream(e, 0x1401_0001, &[])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_c590,
        drag_modifier::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        let a = e.mem.alloc(0x34);
        let b = e.mem.alloc(0x34);
        let (o1, o1_vt) = make_vtable_object(e, 0x20, 1);
        let (o2, _) = make_vtable_object(e, 0x20, 1);
        match case.word(1) {
            0 => {
                e.mem.set_u32(a + 0x18, o1);
                e.mem.set_u32(b + 0x18, o2);
            }
            1 => e.mem.set_u32(a + 0x18, o1), // theirs null
            2 => e.mem.set_u32(b + 0x18, o2), // ours null
            3 => {
                set_slot_answer(e, o1_vt, 0x5c, 0);
                e.mem.set_u32(a + 0x18, o1);
                e.mem.set_u32(b + 0x18, o2);
            }
            4 => e.mem.set_u32(CP9_SCRATCH + 0x34, 1), // axis differs
            5 => e.mem.set_u32(b + 0x2c, 9.0f32.to_bits()), // range differs
            _ => {
                e.mem.set_u32(a + 0x28, f32::NAN.to_bits());
                e.mem.set_u32(b + 0x28, f32::NAN.to_bits());
            }
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_c620,
        drag_modifier::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 16])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let m = e.mem.alloc(0x34);
        if case.word(0) != 0 {
            let obj = e.mem.alloc(0x20);
            e.mem.set_u32(obj + 8, 0x010b_d550);
            e.mem.set_u32(m + 0x18, obj);
        }
        let strings = make_viewer_strings(e, case.word(1) as u16, 0, 4);
        vec![m, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

// ---- emitter_float_ctlrs (30 functions across 6 controllers) ----

fn configure_rtti(rtti: Diff) -> Diff {
    cp9_diff(rtti).inputs(&[])
}

fn configure_get_val(get_val: Diff) -> Diff {
    cp9_float_diff(get_val)
        .inputs(&[Input::Of(&[0x3fa0_0000, 0x7f80_0001])])
        .setup(|e, case| {
            let ctlr = e.mem.alloc(0x40);
            let modifier = e.mem.alloc(0x54);
            for off in [0x20u32, 0x24, 0x28, 0x2c, 0x40, 0x48] {
                e.mem.set_u32(modifier + off, case.word(0));
            }
            e.mem.set_u32(ctlr + 0x3c, modifier);
            let out = e.mem.alloc(4);
            vec![ctlr, out]
        })
}

fn configure_set_val(set_val: Diff) -> Diff {
    cp9_float_diff(set_val)
        .inputs(&[Input::Of(&[0x4020_0000, 0x7f80_0002])])
        .setup(|e, case| {
            let ctlr = e.mem.alloc(0x40);
            let modifier = e.mem.alloc(0x54);
            e.mem.set_u32(ctlr + 0x3c, modifier);
            vec![ctlr, case.word(0)]
        })
}

fn configure_clone(clone: Diff) -> Diff {
    cp9_diff(clone).inputs(&[Input::Flag]).setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH, case.word(0));
        vec![e.mem.alloc(0x40), e.mem.alloc(0x20)]
    })
}

fn configure_viewer(viewer: Diff) -> Diff {
    cp9_diff(viewer)
        .inputs(&[Input::Of(&[0, 12])])
        .setup(|e, case| {
            setup_cp9_world(e);
            let strings = make_viewer_strings(e, case.word(0) as u16, 0, 4);
            vec![e.mem.alloc(0x40), strings]
        })
}

#[test]
fn emitter_float_ctlrs_all_30_functions_match_translation() {
    Diff::new(entry!(0x00c2_b9a0, emitter_float_ctlrs::declination_get_rtti() -> u32))
        .with(configure_rtti)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c2_a1b0,
        emitter_float_ctlrs::declination_get_target_float(Ptr<_>, Ptr<_>)
    ))
    .with(configure_get_val)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_b9b0,
        emitter_float_ctlrs::declination_set_target_float(Ptr<_>, f32)
    ))
    .with(configure_set_val)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_b9c0,
        emitter_float_ctlrs::declination_create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(configure_clone)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_ba10,
        emitter_float_ctlrs::declination_get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(configure_viewer)
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
    Diff::new(entry!(0x00c2_b8b0, emitter_float_ctlrs::declination_var_get_rtti() -> u32))
        .with(configure_rtti)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c2_b8c0,
        emitter_float_ctlrs::declination_var_get_target_float(Ptr<_>, Ptr<_>)
    ))
    .with(configure_get_val)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_a0b0,
        emitter_float_ctlrs::declination_var_set_target_float(Ptr<_>, f32)
    ))
    .with(configure_set_val)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_b8d0,
        emitter_float_ctlrs::declination_var_create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(configure_clone)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_b920,
        emitter_float_ctlrs::declination_var_get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(configure_viewer)
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
    Diff::new(entry!(0x00c2_b750, emitter_float_ctlrs::initial_radius_get_rtti() -> u32))
        .with(configure_rtti)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c2_b760,
        emitter_float_ctlrs::initial_radius_get_target_float(Ptr<_>, Ptr<_>)
    ))
    .with(configure_get_val)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_b770,
        emitter_float_ctlrs::initial_radius_set_target_float(Ptr<_>, f32)
    ))
    .with(configure_set_val)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_b780,
        emitter_float_ctlrs::initial_radius_create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(configure_clone)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_b820,
        emitter_float_ctlrs::initial_radius_get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(configure_viewer)
    .run()
    .assert_same();
    Diff::new(entry!(0x00c2_b650, emitter_float_ctlrs::life_span_get_rtti() -> u32))
        .with(configure_rtti)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c2_b660,
        emitter_float_ctlrs::life_span_get_target_float(Ptr<_>, Ptr<_>)
    ))
    .with(configure_get_val)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_b670,
        emitter_float_ctlrs::life_span_set_target_float(Ptr<_>, f32)
    ))
    .with(configure_set_val)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_b680,
        emitter_float_ctlrs::life_span_create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(configure_clone)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_b6d0,
        emitter_float_ctlrs::life_span_get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(configure_viewer)
    .run()
    .assert_same();
    Diff::new(entry!(0x00c2_b550, emitter_float_ctlrs::planar_angle_get_rtti() -> u32))
        .with(configure_rtti)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c2_b560,
        emitter_float_ctlrs::planar_angle_get_target_float(Ptr<_>, Ptr<_>)
    ))
    .with(configure_get_val)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_b570,
        emitter_float_ctlrs::planar_angle_set_target_float(Ptr<_>, f32)
    ))
    .with(configure_set_val)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_b580,
        emitter_float_ctlrs::planar_angle_create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(configure_clone)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_b5d0,
        emitter_float_ctlrs::planar_angle_get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(configure_viewer)
    .run()
    .assert_same();
    Diff::new(entry!(0x00c2_b460, emitter_float_ctlrs::planar_angle_var_get_rtti() -> u32))
        .with(configure_rtti)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c2_a8b0,
        emitter_float_ctlrs::planar_angle_var_get_target_float(Ptr<_>, Ptr<_>)
    ))
    .with(configure_get_val)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_b470,
        emitter_float_ctlrs::planar_angle_var_set_target_float(Ptr<_>, f32)
    ))
    .with(configure_set_val)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_b480,
        emitter_float_ctlrs::planar_angle_var_create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(configure_clone)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_b4d0,
        emitter_float_ctlrs::planar_angle_var_get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(configure_viewer)
    .run()
    .assert_same();
}
