//! Differential tests for `NiPSysColorModifier`, `NiPSysCylinderEmitter`, `NiPSysData`,
//! `NiPSysEmitter` and `NiPSysEmitterCtlrData` (`gamebryo-044`: 49 functions).

use super::cp9_support::*;
use super::*;
use crate::configure::Configure;
use engine_typed::particles::{
    color_modifier, cylinder_emitter, emitter_base, emitter_ctlr_data, psys_data,
};

fn make_color_data(e: &mut Engine, count: u32, key_size: u8, default_ans: u32) -> u32 {
    let (cd, _) = make_vtable_object(e, 0x20, default_ans);
    e.mem.set_u32(cd + 4, 1);
    e.mem.set_u32(cd + 8, count);
    let keys = e.mem.alloc((count.max(1)) * u32::from(key_size) + 4);
    for i in 0..count {
        e.mem.set_u32(
            keys + i * u32::from(key_size),
            (0.25 + 0.5 * i as f32).to_bits(),
        );
    }
    e.mem.set_u32(cd + 0x0c, keys);
    e.mem.set_u32(cd + 0x10, 2);
    e.mem.set_u8(cd + 0x14, key_size);
    cd
}

fn make_full_psys_data(e: &mut Engine, cap: u16, active: u16, with_optionals: bool) -> u32 {
    let d = e.mem.alloc(0x7c);
    let n = u32::from(cap).max(1);
    e.mem.set_u16(d + 8, cap);
    e.mem.set_u16(d + 0x50, active);
    e.mem.set_u32(d + 0x10, 1.0f32.to_bits());
    e.mem.set_u32(d + 0x14, 2.0f32.to_bits());
    e.mem.set_u32(d + 0x18, 3.0f32.to_bits());
    e.mem.set_u32(d + 0x1c, 0x7f80_0002); // sNaN bound radius
    let block = e.mem.alloc(0x0c * n);
    e.mem.set_u32(d + 0x20, block);
    let block = e.mem.alloc(4 * n);
    e.mem.set_u32(d + 0x4c, block);
    let block = e.mem.alloc(4 * n);
    e.mem.set_u32(d + 0x54, block);
    let infos = e.mem.alloc(0x1c * n);
    for i in 0..n {
        e.mem
            .set_u32(infos + 0x1c * i + 0x0c, (0.5 + 0.25 * i as f32).to_bits());
        e.mem.set_u32(infos + 0x1c * i + 0x10, 2.0f32.to_bits());
    }
    e.mem.set_u32(d + 0x70, infos);
    if with_optionals {
        let block = e.mem.alloc(0x0c * n);
        e.mem.set_u32(d + 0x24, block);
        let block = e.mem.alloc(0x10 * n);
        e.mem.set_u32(d + 0x28, block);
        let block = e.mem.alloc(0x10 * n);
        e.mem.set_u32(d + 0x58, block);
        let block = e.mem.alloc(4 * n);
        e.mem.set_u32(d + 0x5c, block);
        let block = e.mem.alloc(0x0c * n);
        e.mem.set_u32(d + 0x60, block);
        let block = e.mem.alloc(n);
        e.mem.set_u32(d + 0x64, block);
        let block = e.mem.alloc(0x20);
        e.mem.set_u32(d + 0x68, block);
        e.mem.set_u8(d + 0x6c, 2);
        let speeds = e.mem.alloc(4 * n);
        for i in 0..n {
            e.mem
                .set_u32(speeds + 4 * i, (1.0 + 0.5 * i as f32).to_bits());
        }
        e.mem.set_u32(d + 0x74, speeds);
    }
    e.mem.set_u16(d + 0x78, 1);
    e.mem.set_u16(d + 0x7a, active);
    d
}

fn setup_ctlr_key_tables(e: &mut Engine) {
    const KEY_EQ: u32 = 0x00ff_7b00;
    const KEY_DEL_B: u32 = 0x00ff_7b04;
    const KEY_DEL_A: u32 = 0x00ff_7b08;
    const KEY_LOAD_B: u32 = 0x00ff_7b0c;
    const KEY_LOAD_A: u32 = 0x00ff_7b10;
    const KEY_FILL_B: u32 = 0x00ff_7b14;
    const KEY_FILL_A: u32 = 0x00ff_7b18;
    const KEY_SAVE_B: u32 = 0x00ff_7b1c;
    const KEY_SAVE_A: u32 = 0x00ff_7b20;
    for t in 0..8u32 {
        e.mem.set_u8(0x011f_3758 + t, 8);
        e.mem.set_u8(0x011f_3776 + t, 8);
        e.mem.set_u32(0x011f_3ae0 + 4 * t, KEY_EQ);
        e.mem.set_u32(0x011f_38a0 + 4 * t, KEY_DEL_B);
        e.mem.set_u32(0x011f_3918 + 4 * t, KEY_DEL_A);
        e.mem.set_u32(0x011f_3db0 + 4 * t, KEY_LOAD_B);
        e.mem.set_u32(0x011f_3e28 + 4 * t, KEY_LOAD_A);
        e.mem.set_u32(0x011f_3780 + 4 * t, KEY_FILL_B);
        e.mem.set_u32(0x011f_37f8 + 4 * t, KEY_FILL_A);
        e.mem.set_u32(0x011f_3a50 + 4 * t, KEY_SAVE_B);
        e.mem.set_u32(0x011f_3ac8 + 4 * t, KEY_SAVE_A);
    }
    e.register(KEY_EQ, |e, a| {
        ret_u32(u32::from(e.mem.u32(a[0]) == e.mem.u32(a[1])))
    });
    for f in [
        KEY_DEL_B, KEY_DEL_A, KEY_FILL_B, KEY_FILL_A, KEY_SAVE_B, KEY_SAVE_A,
    ] {
        e.register(f, |_, _| Ret::default());
    }
    e.register(KEY_LOAD_B, |e, a| ret_u32(e.mem.alloc((a[1] * 8).max(8))));
    e.register(KEY_LOAD_A, |e, a| ret_u32(e.mem.alloc((a[1] * 8).max(8))));
}

// ---- color_modifier (9 functions) ----

#[test]
fn color_modifier_all_functions_match_translation() {
    Diff::new(entry!(0x00c2_d170, color_modifier::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c2_d180, color_modifier::factory() -> Ptr<_>))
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
        0x00c2_d100,
        color_modifier::set_color_data(Ptr<_>, u32)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let m = e.mem.alloc(0x24);
        let old = make_color_data(e, 2, 0x14, 0);
        e.mem.set_u32(m + 0x18, old);
        let new = match case.word(0) {
            0 => 0,
            1 => old,
            2 => make_color_data(e, 0, 0x14, 0),
            _ => make_color_data(e, 3, 0x14, 0),
        };
        vec![m, new]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_cfb0,
        color_modifier::update(Ptr<_>, f32, Ptr<_>)
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 3])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let m = e.mem.alloc(0x24);
        let cd = make_color_data(e, 3, 0x14, 0);
        e.mem.set_u32(m + 0x18, cd);
        e.mem.set_u32(m + 0x1c, 0.25f32.to_bits());
        e.mem.set_u32(m + 0x20, 0.75f32.to_bits());
        let d = make_full_psys_data(e, 3, case.word(1) as u16, case.word(0) != 0);
        let infos = e.mem.u32(d + 0x70);
        // Particle 0 below low, particle 1 inside (age 1/3 / 0.7), particle 2 NaN -> clamped.
        e.mem.set_u32(infos + 0x0c, 0.1f32.to_bits());
        e.mem.set_u32(infos + 0x10, 2.0f32.to_bits());
        e.mem.set_u32(infos + 0x1c + 0x0c, 1.0f32.to_bits());
        e.mem.set_u32(infos + 0x1c + 0x10, 3.0f32.to_bits());
        e.mem.set_u32(infos + 0x38 + 0x0c, f32::NAN.to_bits());
        e.mem.set_u32(infos + 0x38 + 0x10, 1.0f32.to_bits());
        vec![m, 1.0f32.to_bits(), d]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_d0d0,
        color_modifier::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        let a = e.mem.alloc(0x24);
        let b = e.mem.alloc(0x24);
        let value = make_color_data(e, 1, 0x14, case.word(1));
        e.mem.set_u32(a + 0x18, value);
        let value = make_color_data(e, 1, 0x14, 1);
        e.mem.set_u32(b + 0x18, value);
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_d1c0,
        color_modifier::link_object(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        let cd = if case.word(0) != 0 {
            make_color_data(e, 2, 0x14, 0)
        } else {
            0
        };
        e.mem.set_u32(CP9_SCRATCH + 0x20, cd);
        vec![e.mem.alloc(0x24), make_stream(e, 0x1401_0001, &[])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_d1f0,
        color_modifier::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let m = e.mem.alloc(0x24);
        if case.word(0) != 0 {
            let value = make_color_data(e, 1, 0x14, 0);
            e.mem.set_u32(m + 0x18, value);
        }
        vec![m, case.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_d240,
        color_modifier::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        let m = e.mem.alloc(0x24);
        if case.word(0) != 0 {
            let value = make_color_data(e, 2, 0x14, 0);
            e.mem.set_u32(m + 0x18, value);
        }
        vec![m, e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_d2a0,
        color_modifier::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 12])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let m = e.mem.alloc(0x24);
        let value = make_color_data(e, 1, 0x14, 0);
        e.mem.set_u32(m + 0x18, value);
        let strings = make_viewer_strings(e, case.word(0) as u16, 0, 4);
        vec![m, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

// ---- cylinder_emitter (9 functions) ----

#[test]
fn cylinder_emitter_all_functions_match_translation() {
    Diff::new(entry!(0x00c1_fa40, cylinder_emitter::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c1_fa30,
        cylinder_emitter::set_emitter_obj(Ptr<_>, u32)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 0x6600])])
    .setup(|e, case| vec![e.mem.alloc(0x60), case.word(0)])
    .run()
    .assert_same();

    Diff::new(entry!(0x00c1_fbf0, cylinder_emitter::factory() -> Ptr<_>))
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
        0x00c1_fc20,
        cylinder_emitter::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x60), case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_fba0,
        cylinder_emitter::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let src = e.mem.alloc(0x60);
        e.mem.set_u32(src + 0x58, 0x7f80_0001); // sNaN quieted
        e.mem.set_u32(src + 0x5c, 4.5f32.to_bits());
        vec![src, e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_f9e0,
        cylinder_emitter::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        let a = e.mem.alloc(0x60);
        let b = e.mem.alloc(0x60);
        e.mem.set_u32(a + 0x58, 2.0f32.to_bits());
        e.mem.set_u32(a + 0x5c, 3.0f32.to_bits());
        e.mem.set_u32(b + 0x58, 2.0f32.to_bits());
        e.mem.set_u32(b + 0x5c, 3.0f32.to_bits());
        match case.word(1) {
            1 => e.mem.set_u32(b + 0x58, 9.0f32.to_bits()),
            2 => e.mem.set_u32(b + 0x5c, 9.0f32.to_bits()),
            3 => {
                e.mem.set_u32(a + 0x58, f32::NAN.to_bits());
                e.mem.set_u32(b + 0x58, f32::NAN.to_bits());
            }
            _ => {}
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_fc40,
        cylinder_emitter::load_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0x0a03_0001, 0x0a03_0002])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let stream = make_stream(
            e,
            case.word(0),
            &[1.0f32.to_bits(), 2.0f32.to_bits(), 3.0f32.to_bits()],
        );
        vec![e.mem.alloc(0x60), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_fca0,
        cylinder_emitter::save_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let em = e.mem.alloc(0x60);
        e.mem.set_u32(em + 0x58, 1.25f32.to_bits());
        e.mem.set_u32(em + 0x5c, 2.5f32.to_bits());
        vec![em, make_stream(e, 0x1401_0001, &[])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c1_fd00,
        cylinder_emitter::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 32])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let em = e.mem.alloc(0x60);
        e.mem.set_u32(em + 0x58, 1.5f32.to_bits());
        e.mem.set_u32(em + 0x5c, 3.5f32.to_bits());
        let strings = make_viewer_strings(e, case.word(0) as u16, 0, 8);
        vec![em, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

// ---- psys_data (15 functions) ----

#[test]
fn psys_data_all_functions_match_translation() {
    Diff::new(entry!(
        0x00a7_5f00,
        psys_data::register_streamables(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        vec![e.mem.alloc(0x7c), e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a7_b7d0, psys_data::link_object(Ptr<_>, Ptr<_>)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_cp9_world(e);
            vec![e.mem.alloc(0x7c), e.mem.alloc(0x40)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_67e0,
        psys_data::set_active_vertex_count(Ptr<_>, u16)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 3, 5, 10])])
    .setup(|e, case| {
        let d = e.mem.alloc(0x7c);
        e.mem.set_u16(d + 8, 5);
        vec![d, case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_68a0, psys_data::set_rotations(Ptr<_>, u32)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[0, 0x5000])])
        .setup(|e, case| {
            setup_cp9_world(e);
            let d = e.mem.alloc(0x7c);
            e.mem.set_u32(d + 0x58, 0x4000);
            vec![d, case.word(0)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_68c0,
        psys_data::set_rotation_axes(Ptr<_>, u32)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 0x6000])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let d = e.mem.alloc(0x7c);
        e.mem.set_u32(d + 0x60, 0x4400);
        vec![d, case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_68e0,
        psys_data::set_sub_texture_offsets(Ptr<_>, u32, u8)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 4, 16, 25])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let d = e.mem.alloc(0x7c);
        e.mem.set_u32(d + 0x68, 0x4800);
        vec![d, 0x7000, case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c2_4da0, psys_data::factory() -> Ptr<_>))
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
        0x00c2_4de0,
        psys_data::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        let a = make_full_psys_data(e, 3, 2, true);
        let b = make_full_psys_data(e, 3, 2, true);
        match case.word(1) {
            1 => e.mem.set_u32(b + 0x74, 0), // speeds mismatch
            2 => {
                let info_b = e.mem.u32(b + 0x70);
                e.mem.set_u32(info_b + 0x0c, 9.0f32.to_bits()); // info differs
            }
            3 => {
                let spd_b = e.mem.u32(b + 0x74);
                e.mem.set_u32(spd_b + 4, 9.0f32.to_bits()); // speed differs
            }
            4 => {
                let spd_a = e.mem.u32(a + 0x74);
                let spd_b = e.mem.u32(b + 0x74);
                e.mem.set_u32(spd_a, f32::NAN.to_bits());
                e.mem.set_u32(spd_b, f32::NAN.to_bits());
            }
            5 => e.mem.set_u16(b + 0x78, 9), // added differs
            6 => {
                e.mem.set_u32(a + 0x74, 0);
                e.mem.set_u32(b + 0x74, 0);
                e.mem.set_u16(b + 0x7a, 9); // base differs
            }
            _ => {}
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c2_4ef0, psys_data::destruct(Ptr<_>)))
        .with(cp9_diff)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            setup_cp9_world(e);
            vec![make_full_psys_data(e, 2, 1, case.word(0) != 0)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_5280,
        psys_data::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        vec![make_full_psys_data(e, 2, 1, true), case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_4f20,
        psys_data::copy_members(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_cp9_world(e);
        let src = make_full_psys_data(e, 2, 1, case.word(0) != 0);
        let dst = e.mem.alloc(0x7c);
        vec![src, dst, e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_52d0,
        psys_data::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let src = make_full_psys_data(e, 2, 1, true);
        vec![src, e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c2_5340, psys_data::load_binary(Ptr<_>, Ptr<_>)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            setup_cp9_world(e);
            let d = e.mem.alloc(0x7c);
            e.mem.set_u16(d + 8, 2);
            let (ver, bs_ver, read_words): (u32, u32, &[u32]) = match case.word(0) {
                0 => {
                    // Old file with rotations -> quaternion to angle/axis + zeroed speeds
                    let block = e.mem.alloc(0x20);
                    e.mem.set_u32(d + 0x58, block);
                    (0x0a03_0004, 10, &[1, 2, 3, 4])
                }
                1 => {
                    // Version >= 20.0.0.2, has speeds byte = 1, bs_version < 19
                    (
                        0x1400_0002,
                        10,
                        &[1, 1.0f32.to_bits(), 2.0f32.to_bits(), 1, 2],
                    )
                }
                2 => {
                    // Version >= 20.0.0.2, has speeds byte = 1, bs_version >= 19 -> early return
                    (0x1400_0002, 19, &[1])
                }
                3 => {
                    // Version >= 20.0.0.2, has speeds byte = 0, bs_version < 19
                    (0x1400_0002, 10, &[0, 1, 2])
                }
                _ => {
                    // Allocation of particle info fails
                    e.mem.set_u32(CP9_SCRATCH + 4, 1);
                    (0x1400_0001, 19, &[])
                }
            };
            let stream = make_stream(e, ver, read_words);
            e.mem.set_u32(stream + 4, bs_ver);
            vec![d, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c2_5560, psys_data::save_binary(Ptr<_>, Ptr<_>)))
        .with(cp9_diff)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            setup_cp9_world(e);
            let d = make_full_psys_data(e, 2, 1, case.word(0) != 0);
            vec![d, make_stream(e, 0x1400_0002, &[])]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_55b0,
        psys_data::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 16])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let d = make_full_psys_data(e, 2, 1, true);
        let strings = make_viewer_strings(e, case.word(0) as u16, 0, 4);
        vec![d, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

// ---- emitter_base (7 functions) ----

#[test]
fn emitter_base_all_functions_match_translation() {
    Diff::new(entry!(0x00c2_1fd0, emitter_base::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_1fe0,
        emitter_base::construct_with_settings(
            Ptr<_>,
            u32,
            u32,
            f32,
            f32,
            f32,
            f32,
            f32,
            f32,
            u32,
            u32,
            u32,
            u32,
            f32,
            f32,
            f32,
            f32,
        ) -> Ptr<_>
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[0, 0x010b_d550])])
    .setup(|e, case| {
        setup_cp9_world(e);
        vec![
            e.mem.alloc(0x54),
            case.word(0),
            1000,
            0x7f80_0001, // sNaN speed
            0.5f32.to_bits(),
            1.0f32.to_bits(),
            0.25f32.to_bits(),
            1.5f32.to_bits(),
            0.125f32.to_bits(),
            1.0f32.to_bits(),
            0.5f32.to_bits(),
            0.25f32.to_bits(),
            1.0f32.to_bits(),
            2.0f32.to_bits(),
            3.0f32.to_bits(),
            0.75f32.to_bits(),
            0.5f32.to_bits(),
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_20a0,
        emitter_base::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x54), case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_23b0,
        emitter_base::load_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0x0a03_0001, 0x0a03_0002])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let stream = make_stream(
            e,
            case.word(0),
            &[
                1.0f32.to_bits(),
                2.0f32.to_bits(),
                3.0f32.to_bits(),
                4.0f32.to_bits(),
            ],
        );
        vec![e.mem.alloc(0x54), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_2530,
        emitter_base::save_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x54), make_stream(e, 0x1401_0001, &[])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_26a0,
        emitter_base::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        let a = e.mem.alloc(0x54);
        let b = e.mem.alloc(0x54);
        match case.word(1) {
            1 => e.mem.set_u32(b + 0x18, 5.0f32.to_bits()),
            2 => e.mem.set_u32(CP9_SCRATCH + 0x58, 1), // color unequal
            3 => e.mem.set_u32(b + 0x48, 5.0f32.to_bits()),
            4 => {
                e.mem.set_u32(a + 0x20, f32::NAN.to_bits());
                e.mem.set_u32(b + 0x20, f32::NAN.to_bits());
            }
            _ => {}
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_2780,
        emitter_base::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 32])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let em = e.mem.alloc(0x54);
        let strings = make_viewer_strings(e, case.word(0) as u16, 0, 8);
        vec![em, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

// ---- emitter_ctlr_data (9 functions) ----

#[test]
fn emitter_ctlr_data_all_functions_match_translation() {
    Diff::new(entry!(0x00c2_baa0, emitter_ctlr_data::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a7_24d0,
        emitter_ctlr_data::link_object(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x28), e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_bb70,
        emitter_ctlr_data::replace_birth_rate_keys(Ptr<_>, u32, u32, u32)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_cp9_world(e);
        setup_ctlr_key_tables(e);
        let d = e.mem.alloc(0x28);
        if case.word(0) != 0 {
            e.mem.set_u32(d + 0x0c, 0x5000);
            e.mem.set_u32(d + 0x10, 1);
        }
        if case.word(1) != 0 {
            vec![d, 0x6000, 3, 2]
        } else {
            vec![d, 0, 0, 2]
        }
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_bbd0,
        emitter_ctlr_data::replace_emitter_active_keys(Ptr<_>, u32, u32, u32)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_cp9_world(e);
        setup_ctlr_key_tables(e);
        let d = e.mem.alloc(0x28);
        if case.word(0) != 0 {
            e.mem.set_u32(d + 0x1c, 0x5200);
            e.mem.set_u32(d + 0x20, 5);
        }
        if case.word(1) != 0 {
            vec![d, 0x6200, 2, 5]
        } else {
            vec![d, 0, 0, 5]
        }
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_bab0,
        emitter_ctlr_data::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_cp9_world(e);
        setup_ctlr_key_tables(e);
        e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
        let a = e.mem.alloc(0x28);
        let b = e.mem.alloc(0x28);
        let bk_a = e.mem.alloc(0x10);
        let bk_b = e.mem.alloc(0x10);
        let ak_a = e.mem.alloc(0x10);
        let ak_b = e.mem.alloc(0x10);
        for d in [a, b] {
            e.mem.set_u32(d + 0x08, 2);
            e.mem.set_u32(d + 0x10, 1);
            e.mem.set_u8(d + 0x14, 8);
            e.mem.set_u32(d + 0x18, 2);
            e.mem.set_u32(d + 0x20, 5);
            e.mem.set_u8(d + 0x24, 8);
        }
        e.mem.set_u32(a + 0x0c, bk_a);
        e.mem.set_u32(b + 0x0c, bk_b);
        e.mem.set_u32(a + 0x1c, ak_a);
        e.mem.set_u32(b + 0x1c, ak_b);
        match case.word(1) {
            1 => e.mem.set_u32(b + 0x08, 3),
            2 => e.mem.set_u32(bk_b + 8, 99),
            3 => e.mem.set_u32(ak_b + 8, 77),
            _ => {}
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_bc30,
        emitter_ctlr_data::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_cp9_world(e);
        setup_ctlr_key_tables(e);
        let d = e.mem.alloc(0x28);
        if case.word(0) != 0 {
            e.mem.set_u32(d + 0x0c, 0x5000);
            e.mem.set_u32(d + 0x10, 1);
            e.mem.set_u32(d + 0x1c, 0x5200);
            e.mem.set_u32(d + 0x20, 5);
        }
        vec![d, case.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_bc90,
        emitter_ctlr_data::load_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        setup_ctlr_key_tables(e);
        let (ver, words): (u32, &[u32]) = match case.word(0) {
            0 => (0x0a01_0068, &[0, 0]),
            1 => (0x0a01_0067, &[2, 1, 2]),
            _ => (0x0a01_0068, &[2, 1, 2, 5]),
        };
        vec![e.mem.alloc(0x28), make_stream(e, ver, words)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_bdf0,
        emitter_ctlr_data::save_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        setup_cp9_world(e);
        setup_ctlr_key_tables(e);
        let d = e.mem.alloc(0x28);
        e.mem.set_u32(d + 0x08, case.word(0));
        e.mem.set_u32(d + 0x0c, 0x5000);
        e.mem.set_u32(d + 0x10, 1);
        e.mem.set_u32(d + 0x18, case.word(0));
        e.mem.set_u32(d + 0x1c, 0x5200);
        e.mem.set_u32(d + 0x20, 5);
        vec![d, make_stream(e, 0x0a01_0068, &[])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_bf00,
        emitter_ctlr_data::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 16])])
    .setup(|e, case| {
        setup_cp9_world(e);
        let d = e.mem.alloc(0x28);
        e.mem.set_u32(d + 0x08, 2);
        e.mem.set_u32(d + 0x10, case.word(0));
        e.mem.set_u32(d + 0x18, 1);
        let strings = make_viewer_strings(e, case.word(1) as u16, 0, 4);
        vec![d, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
