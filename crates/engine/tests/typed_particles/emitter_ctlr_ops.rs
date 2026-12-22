//! Differential tests for `NiPSysEmitterCtlr` lifecycle, interpolator management, streaming,
//! cloning and viewer strings, plus `NiBoolInterpolator::ReplaceKeys` and
//! `NiTPrimitiveSet<float>::Add` (`gamebryo-043`: 29 functions).

use super::cp9_support::*;
use super::*;
use crate::configure::Configure;
use engine_typed::particles::emitter_ctlr_ops;

fn make_emitter_system(e: &mut Engine, mod_name: u32, is_emitter: bool) -> u32 {
    let (sys, sys_vt) = make_vtable_object(e, 0x110, 0);
    let sys_rtti = e.mem.alloc(8);
    e.mem.set_u32(sys_rtti + 4, 0x0120_24e0);
    set_slot_answer(e, sys_vt, 8, sys_rtti);
    let (modifier, mod_vt) = make_vtable_object(e, 0x20, 0);
    if is_emitter {
        let mod_rtti = e.mem.alloc(8);
        e.mem.set_u32(mod_rtti + 4, 0x0120_2540);
        set_slot_answer(e, mod_vt, 8, mod_rtti);
    }
    e.mem.set_u32(modifier + 8, mod_name);
    let node = e.mem.alloc(0x0c);
    e.mem.set_u32(node + 8, modifier);
    e.mem.set_u32(sys + 0xc8, node);
    e.mem.set_u32(sys + 0xcc, node);
    e.mem.set_u32(sys + 0xd0, 1);
    sys
}

#[test]
fn emitter_ctlr_interpolator_api_matches_translation() {
    Diff::new(entry!(0x00c1_ba30, emitter_ctlr_ops::stop(Ptr<_>)))
        .with(cp9_float_diff)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_cp9_world(e);
            vec![e.mem.alloc(0x5c)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c1_ba40,
        emitter_ctlr_ops::get_interpolator_count(Ptr<_>) -> u32
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| vec![e.mem.alloc(0x5c)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_ba50,
        emitter_ctlr_ops::get_interpolator_id(Ptr<_>, u16) -> u32
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x5c), case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_ba80,
        emitter_ctlr_ops::get_interpolator_index(Ptr<_>, Ptr<_>) -> u16
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let mode = case.word(0);
        e.register_double(0x00aa_1360, move |_, a| {
            let hit = (mode == 0 && a[1] == 0x010b_d550) || (mode == 1 && a[1] == 0x010b_d560);
            ret_u32(u32::from(!hit))
        });
        vec![e.mem.alloc(0x5c), 0x1000]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_bad0,
        emitter_ctlr_ops::create_pose_interpolator(Ptr<_>, u16) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH, case.word(1));
        vec![e.mem.alloc(0x5c), case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_bb20,
        emitter_ctlr_ops::create_blend_interpolator(Ptr<_>, u16, u32, u32, f32, u32) -> Ptr<_>
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH, case.word(1));
        vec![e.mem.alloc(0x5c), case.word(0), 1, 0, 0.25f32.to_bits(), 4]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_bbc0,
        emitter_ctlr_ops::guarantee_time_range(Ptr<_>, f32, f32)
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        let ctlr = e.mem.alloc(0x5c);
        if case.word(0) != 0 {
            let (active, _) = make_vtable_object(e, 0x20, 0);
            e.mem.set_u32(ctlr + 0x40, active);
        }
        vec![ctlr, 0.5f32.to_bits(), 3.25f32.to_bits()]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_bc10,
        emitter_ctlr_ops::reset_time_extrema(Ptr<_>)
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let ctlr = e.mem.alloc(0x5c);
        let (birth, _) = make_vtable_object(e, 0x20, 0);
        let (active, _) = make_vtable_object(e, 0x20, 0);
        e.mem.set_u32(ctlr + 0x34, birth);
        e.mem.set_u32(ctlr + 0x40, active);
        if case.word(0) == 0 {
            e.mem.set_u8(ctlr + 8, 0x20);
        } else {
            let mode = case.word(0);
            e.register_double(CP9_VT_FN + 0xc0, move |e, a| {
                let (lo, hi) = if a[0] == birth {
                    (2.0f32.to_bits(), 5.0f32.to_bits())
                } else {
                    match mode {
                        1 => (1.0f32.to_bits(), 7.0f32.to_bits()),
                        2 => (3.0f32.to_bits(), 4.0f32.to_bits()),
                        _ => (f32::NAN.to_bits(), f32::NAN.to_bits()),
                    }
                };
                e.mem.set_u32(a[1], lo);
                e.mem.set_u32(a[2], hi);
                Ret::default()
            });
        }
        vec![ctlr]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_bc90,
        emitter_ctlr_ops::get_interpolator(Ptr<_>, u16) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let ctlr = e.mem.alloc(0x5c);
        e.mem.set_u32(ctlr + 0x34, 0x1111);
        e.mem.set_u32(ctlr + 0x40, 0x2222);
        vec![ctlr, case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_bcc0,
        emitter_ctlr_ops::set_interpolator(Ptr<_>, Ptr<_>, u16)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        let ctlr = e.mem.alloc(0x5c);
        let (old_i, _) = make_vtable_object(e, 0x20, 0);
        let (new_i, _) = make_vtable_object(e, 0x20, 0);
        e.mem.set_u32(old_i + 4, 1);
        e.mem.set_u32(new_i + 4, 2);
        e.mem.set_u32(ctlr + 0x34, old_i);
        vec![
            ctlr,
            if case.word(1) != 0 { new_i } else { 0 },
            case.word(0),
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_bff0,
        emitter_ctlr_ops::target_is_required_type(Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, u32::from(case.word(0) != 0));
        let ctlr = e.mem.alloc(0x5c);
        let sys = make_emitter_system(e, 0x100, case.word(0) == 3);
        e.mem.set_u32(ctlr + 0x2c, sys);
        e.mem
            .set_u32(ctlr + 0x38, if case.word(0) == 1 { 0x999 } else { 0x100 });
        vec![ctlr]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_c040,
        emitter_ctlr_ops::interpolator_is_correct_type(Ptr<_>, Ptr<_>, u16) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let (interp, vt) = make_vtable_object(e, 0x20, 0);
        let target_rtti = match (case.word(0), case.word(1)) {
            (0, 1) => 0x011f_3738,
            (0, 2) => 0x011f_3e58,
            (1, 1) => 0x011f_404c,
            _ => 0,
        };
        if target_rtti != 0 {
            let rtti = e.mem.alloc(8);
            e.mem.set_u32(rtti + 4, target_rtti);
            set_slot_answer(e, vt, 8, rtti);
        }
        e.mem.set_u32(CP9_SCRATCH + 8, u32::from(case.word(1) == 2));
        let ptr = if case.word(1) == 0 { 0 } else { interp };
        vec![e.mem.alloc(0x5c), ptr, case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_b7d0,
        emitter_ctlr_ops::interp_target_is_correct_type(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let ctlr = e.mem.alloc(0x5c);
        let sys = make_emitter_system(e, 0x100, case.word(0) == 2);
        e.mem.set_u32(ctlr + 0x2c, sys);
        e.mem
            .set_u32(ctlr + 0x38, if case.word(0) == 0 { 0x999 } else { 0x100 });
        vec![ctlr, sys]
    })
    .run()
    .assert_same();
}

#[test]
fn emitter_ctlr_lifecycle_streaming_and_helpers_match_translation() {
    Diff::new(entry!(
        0x00c1_bd30,
        emitter_ctlr_ops::copy_members(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        // `r = 21`: `(21 / 32767.0) * 100.0` parts between 24-bit (0x3d834106) and 53-bit (0x3d834107).
        e.mem.set_u32(CP9_SCRATCH + 0x54, 21);
        let src = e.mem.alloc(0x5c);
        let dst = e.mem.alloc(0x5c);
        if case.word(0) != 0 {
            let (active, vt) = make_vtable_object(e, 0x20, 0);
            let (cloned, _) = make_vtable_object(e, 0x20, 0);
            e.mem.set_u32(cloned + 4, 2);
            set_slot_answer(e, vt, 0x48, cloned);
            e.mem.set_u32(src + 0x40, active);
        }
        match case.word(1) {
            1 => e.mem.set_u8(dst + 8, 2), // cycle bit set -> skip randomize
            2 => e.mem.set_u32(dst + 0x14, 1.5f32.to_bits()), // nonzero phase -> skip randomize
            _ => {}
        }
        vec![src, dst, e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_bdc0,
        emitter_ctlr_ops::process_clone(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        let ctlr = e.mem.alloc(0x5c);
        let clone = e.mem.alloc(0x5c);
        if case.word(0) != 0 {
            let (active, _) = make_vtable_object(e, 0x20, 0);
            e.mem.set_u32(ctlr + 0x40, active);
        }
        let proc_obj = e.mem.alloc(0x10);
        e.mem.set_u32(proc_obj, 0x3333);
        e.mem.set_u32(CP9_SCRATCH + 0x10, 1);
        e.mem.set_u32(CP9_SCRATCH + 0x14, clone);
        vec![ctlr, proc_obj]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_bdf0,
        emitter_ctlr_ops::load_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0x1401_0000, 0x1401_0001])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let stream = make_stream(e, case.word(0), &[]);
        vec![e.mem.alloc(0x5c), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_be10,
        emitter_ctlr_ops::register_streamables(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        let ctlr = e.mem.alloc(0x5c);
        if case.word(1) != 0 {
            let (active, _) = make_vtable_object(e, 0x20, 0);
            e.mem.set_u32(ctlr + 0x40, active);
        }
        vec![ctlr, e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_be40,
        emitter_ctlr_ops::save_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let ctlr = e.mem.alloc(0x5c);
        e.mem.set_u32(ctlr + 0x40, 0x5555);
        let (stream, _) = make_vtable_object(e, 0x40, 0);
        vec![ctlr, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_be60,
        emitter_ctlr_ops::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        let a = e.mem.alloc(0x5c);
        let b = e.mem.alloc(0x5c);
        let (i1, _) = make_vtable_object(e, 0x20, 1);
        let (i2, i2_vt) = make_vtable_object(e, 0x20, 1);
        match case.word(1) {
            1 => e.mem.set_u32(a + 0x40, i1),
            2 => e.mem.set_u32(b + 0x40, i2),
            3 => {
                e.mem.set_u32(a + 0x40, i1);
                e.mem.set_u32(b + 0x40, i2);
            }
            4 => {
                set_slot_answer(e, i2_vt, 0x5c, 0);
                e.mem.set_u32(a + 0x40, i1);
                e.mem.set_u32(b + 0x40, i2);
            }
            _ => {}
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_bf10,
        emitter_ctlr_ops::bool_interpolator_replace_keys(Ptr<_>, u32, u32, u32)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let interp = e.mem.alloc(0x20);
        let existing_data = e.mem.alloc(0x18);
        match case.word(0) {
            0 => vec![interp, 0x7000, 5, 0], // count == 0, no data
            1 => {
                e.mem.set_u32(interp + 0x10, existing_data);
                vec![interp, 0x7000, 5, 0] // count == 0, existing data
            }
            2 => {
                e.mem.set_u32(interp + 0x10, existing_data);
                vec![interp, 0x7000, 5, 3] // count != 0, existing data
            }
            3 => {
                e.mem.set_u32(CP9_SCRATCH, 1); // alloc fails
                vec![interp, 0x7000, 5, 3]
            }
            _ => vec![interp, 0x7000, 5, 3], // count != 0, allocates new NiBoolData
        }
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_c0e0,
        emitter_ctlr_ops::link_object(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .expect_stops(|case| case.word(0) == 2)
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 0x54, 21);
        let (ctlr, _) = make_vtable_object(e, 0x5c, 0);
        let (data, _) = make_vtable_object(e, 0x28, 0);
        e.mem.set_u32(data + 4, 1);
        e.mem.set_u32(data + 0x08, 2);
        e.mem.set_u32(data + 0x0c, 0x7000);
        e.mem.set_u32(data + 0x10, 1);
        e.mem.set_u32(data + 0x18, 2);
        e.mem.set_u32(data + 0x1c, 0x8000);
        e.mem.set_u32(data + 0x20, 5);
        let (linked, _) = make_vtable_object(e, 0x20, 0);
        e.mem.set_u32(linked + 4, 2);
        let version = match case.word(0) {
            0 => {
                e.mem.set_u32(CP9_SCRATCH + 0x20, 0); // old version, null data
                0x0a01_0067
            }
            1 => {
                e.mem.set_u32(CP9_SCRATCH + 0x20, data); // old version, valid data, alloc succeeds
                0x0a01_0067
            }
            2 => {
                e.mem.set_u32(CP9_SCRATCH, 1); // old version, alloc fails
                e.mem.set_u32(CP9_SCRATCH + 0x20, data);
                0x0a01_0067
            }
            _ => {
                e.mem.set_u32(CP9_SCRATCH + 0x20, linked); // new version, links active interp
                0x0a01_0068
            }
        };
        let stream = make_stream(e, version, &[]);
        vec![ctlr, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_c240,
        emitter_ctlr_ops::primitive_set_add(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let set = e.mem.alloc(0x0c);
        match case.word(0) {
            0 => {} // capacity == 0 -> grow to 1
            1 => {
                let buf = e.mem.alloc(8);
                e.mem.set_u32(buf, 1.0f32.to_bits());
                e.mem.set_u32(buf + 4, 2.0f32.to_bits());
                e.mem.set_u32(set, buf);
                e.mem.set_u32(set + 4, 2);
                e.mem.set_u32(set + 8, 2); // full -> double capacity
            }
            _ => {
                let buf = e.mem.alloc(16);
                e.mem.set_u32(set, buf);
                e.mem.set_u32(set + 4, 4);
                e.mem.set_u32(set + 8, 1); // has room
            }
        }
        let val = e.mem.alloc(4);
        e.mem.set_u32(val, 0x7f80_0001); // sNaN quieted
        vec![set, val]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_c280,
        emitter_ctlr_ops::construct_named(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 0x010b_d550])])
    .setup(|e, case| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x5c), case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c1_c300, emitter_ctlr_ops::destruct(Ptr<_>)))
        .with(cp9_diff)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            setup_cp9_world(e);
            let ctlr = e.mem.alloc(0x5c);
            e.mem.set_u32(ctlr + 0x50, 0x4444);
            if case.word(0) != 0 {
                let (active, _) = make_vtable_object(e, 0x20, 0);
                e.mem.set_u32(active + 4, 1);
                e.mem.set_u32(ctlr + 0x40, active);
            }
            vec![ctlr]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c1_c340,
        emitter_ctlr_ops::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let ctlr = e.mem.alloc(0x5c);
        if case.word(0) != 0 {
            let (active, _) = make_vtable_object(e, 0x20, 0);
            e.mem.set_u32(active + 4, 1);
            e.mem.set_u32(ctlr + 0x40, active);
        }
        vec![ctlr, case.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_c390,
        emitter_ctlr_ops::construct(Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x5c)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_c570,
        emitter_ctlr_ops::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 0x54, 21);
        let ctlr = e.mem.alloc(0x5c);
        vec![ctlr, e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c1_c5e0, emitter_ctlr_ops::factory() -> Ptr<_>))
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
        0x00c1_ce70,
        emitter_ctlr_ops::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 8])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let ctlr = e.mem.alloc(0x5c);
        if case.word(0) != 0 {
            let (active, _) = make_vtable_object(e, 0x20, 0);
            e.mem.set_u32(ctlr + 0x40, active);
        }
        let strings = make_viewer_strings(e, case.word(1) as u16, 0, 4);
        vec![ctlr, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
