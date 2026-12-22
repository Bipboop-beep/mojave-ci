//! Differential tests for `gamebryo-042` part 1 (46 functions): air-field float controllers (21),
//! `NiPSysAirFieldModifier` (16), and `NiPSysBombModifier` (9).

use super::cp9_support::*;
use super::*;
use crate::configure::Configure;
use engine_typed::particles::{air_field, air_field_ctlrs, bomb_modifier, NiPSysBombModifier};

fn f(v: f32) -> u32 {
    v.to_bits()
}

fn make_air_field_world(e: &mut Engine, active: u16, limited: bool, spread: bool) -> (u32, u32) {
    let this = e.mem.alloc(0x68);
    let system = e.mem.alloc(0x100);
    let field_obj = e.mem.alloc(0x100);
    // Non-trivial world transforms.
    words(
        e,
        system + 0x68,
        &[
            f(1.0),
            f(0.0),
            f(0.0),
            f(0.0),
            f(1.0),
            f(0.0),
            f(0.0),
            f(0.0),
            f(1.0),
            f(1.0),
            f(0.5),
            f(-0.25),
            f(1.0),
        ],
    );
    words(
        e,
        field_obj + 0x68,
        &[
            f(1.0),
            f(0.0),
            f(0.0),
            f(0.0),
            f(1.0),
            f(0.0),
            f(0.0),
            f(0.0),
            f(1.0),
            f(2.5),
            f(-1.25),
            f(0.75),
            f(1.0),
        ],
    );
    e.mem.set_u32(this + 0x10, system);
    e.mem.set_u32(this + 0x18, field_obj);
    e.mem.set_u32(this + 0x1c, f(3.7)); // magnitude
    e.mem.set_u32(this + 0x20, f(0.0)); // attenuation
    e.mem.set_u8(this + 0x24, u8::from(limited));
    e.mem.set_u32(this + 0x28, f(10.0)); // max_distance
    e.mem.set_u32(this + 0x2c, f(100.0)); // max_distance_sqr
    words(e, this + 0x30, &[f(0.3), f(0.7), f(-0.9)]); // last_field_position
    e.mem.set_u32(this + 0x3c, f(1.25)); // last_update_time
    words(e, this + 0x40, &[f(1.0), f(2.0), f(-0.5)]); // direction
    words(
        e,
        this + 0x4c,
        &[f(0.436_435_8), f(0.872_871_6), f(-0.218_217_9)],
    ); // unit_direction
    e.mem.set_u32(this + 0x58, f(0.65)); // air_friction
    e.mem.set_u32(this + 0x5c, f(0.0)); // inherit_velocity
    e.mem.set_u8(this + 0x60, 0); // inherit_rotation
    e.mem.set_u8(this + 0x61, 0);
    e.mem.set_u8(this + 0x62, u8::from(spread));
    e.mem.set_u32(this + 0x64, f(0.5)); // spread

    let data = e.mem.alloc(0x80);
    let n = u32::from(active).max(1);
    let vertices = e.mem.alloc(12 * n);
    let infos = e.mem.alloc(0x1c * n);
    for i in 0..u32::from(active) {
        let px = if i == 1 { 50.0 } else { 3.1 + i as f32 * 0.3 };
        words(e, vertices + 12 * i, &[f(px), f(-0.2), f(0.4)]);
        let info = infos + 0x1c * i;
        let vx = if i == 2 { 20.0 } else { -0.7 + i as f32 * 0.13 };
        words(e, info, &[f(vx), f(-1.1), f(0.3)]);
        let last_upd = if i == 3 { 2.5 } else { 1.1 + i as f32 * 0.17 };
        e.mem.set_u32(info + 0x14, f(last_upd));
    }
    e.mem.set_u32(data + 0x20, vertices);
    e.mem.set_u16(data + 0x50, active);
    e.mem.set_u32(data + 0x70, infos);
    (this, data)
}

#[test]
fn air_field_controllers_all_21_functions_match_translation() {
    let configure = |diff: Diff| {
        cp9_diff(diff).inputs(&[]).setup(|e, _| {
            setup_cp9_world(e);
            vec![]
        })
    };
    Diff::new(entry!(0x00c3_07c0, air_field_ctlrs::air_friction_get_rtti() -> u32))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_0630, air_field_ctlrs::inherit_velocity_get_rtti() -> u32))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_f3d0, air_field_ctlrs::spread_get_rtti() -> u32))
        .with(configure)
        .run()
        .assert_same();

    // AirFriction forwarding thunks (5 functions)
    Diff::new(entry!(
        0x00c2_9e80,
        air_field_ctlrs::air_friction_load_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0x0a01_0067, 0x0a01_0068])])
    .setup(|e, c| {
        setup_cp9_world(e);
        let stream = make_stream(e, c.word(0), &[]);
        vec![e.mem.alloc(0x40), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_9f80,
        air_field_ctlrs::air_friction_register_streamables(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, c.word(0));
        vec![e.mem.alloc(0x40), make_vtable_object(e, 0x20, 0).0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_a190,
        air_field_ctlrs::air_friction_is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, c.word(0));
        vec![e.mem.alloc(0x40), e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_b450,
        air_field_ctlrs::air_friction_link_object(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0x0a01_0067, 0x0a01_0068])])
    .setup(|e, c| {
        setup_cp9_world(e);
        let stream = make_stream(e, c.word(0), &[]);
        vec![e.mem.alloc(0x40), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_b8a0,
        air_field_ctlrs::air_friction_save_binary(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x40), make_stream(e, 0x1401_0001, &[])]
    })
    .run()
    .assert_same();

    // InterpTargetIsCorrectType (00c306f0)
    Diff::new(entry!(
        0x00c3_06f0,
        air_field_ctlrs::air_friction_interp_target_is_correct_type(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_cp9_world(e);
        let ctlr = e.mem.alloc(0x40);
        let target = make_vtable_object(e, 0x100, 0).0;
        let name = 0x010c_0500;
        e.mem.set_u32(ctlr + 0x38, name);
        let rtti_psys = 0x0120_24e0;
        set_slot_answer(
            e,
            e.mem.u32(target),
            8,
            if c.word(0) == 0 { 0 } else { rtti_psys },
        );
        if c.word(0) >= 2 {
            let modifier = make_vtable_object(e, 0x68, 0).0;
            e.mem.set_u32(modifier + 8, name);
            let child_rtti = e.mem.alloc(8);
            e.mem
                .set_u32(child_rtti + 4, if c.word(0) == 3 { 0x0120_27a8 } else { 0 });
            set_slot_answer(e, e.mem.u32(modifier), 8, child_rtti);
            let node = e.mem.alloc(0x0c);
            e.mem.set_u32(node + 8, modifier);
            e.mem.set_u32(target + 0xc8, node);
        }
        vec![ctlr, target]
    })
    .run()
    .assert_same();

    // GetTargetFloat / SetTargetFloat (clamped) / CreateClone / GetViewerStrings across all 3
    let configure_get = |diff: Diff, off: u32| {
        cp9_diff(diff)
            .inputs(&[Input::Of(&[0x3e80_0000, 0x7f80_0001])])
            .setup(move |e, c| {
                setup_cp9_world(e);
                let ctlr = e.mem.alloc(0x40);
                let modifier = e.mem.alloc(0x68);
                e.mem.set_u32(ctlr + 0x3c, modifier);
                e.mem.set_u32(modifier + off, c.word(0));
                vec![ctlr, e.mem.alloc(4)]
            })
    };
    Diff::new(entry!(
        0x00c3_07d0,
        air_field_ctlrs::air_friction_get_target_float(Ptr<_>, Ptr<_>)
    ))
    .with(|d| configure_get(d, 0x58))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c3_0640,
        air_field_ctlrs::inherit_velocity_get_target_float(Ptr<_>, Ptr<_>)
    ))
    .with(|d| configure_get(d, 0x5c))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_f3e0,
        air_field_ctlrs::spread_get_target_float(Ptr<_>, Ptr<_>)
    ))
    .with(|d| configure_get(d, 0x64))
    .run()
    .assert_same();
    let configure_set = |diff: Diff| {
        cp9_diff(diff)
            .inputs(&[Input::Of(&[
                0xbf00_0000,
                0x0000_0000,
                0x3f00_0000,
                0x3fc0_0000,
                0x7f80_0001,
            ])])
            .setup(move |e, c| {
                setup_cp9_world(e);
                let ctlr = e.mem.alloc(0x40);
                let modifier = e.mem.alloc(0x68);
                e.mem.set_u32(ctlr + 0x3c, modifier);
                vec![ctlr, c.word(0)]
            })
    };
    Diff::new(entry!(
        0x00c3_07e0,
        air_field_ctlrs::air_friction_set_target_float(Ptr<_>, f32)
    ))
    .with(configure_set)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c3_0650,
        air_field_ctlrs::inherit_velocity_set_target_float(Ptr<_>, f32)
    ))
    .with(configure_set)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_f3f0,
        air_field_ctlrs::spread_set_target_float(Ptr<_>, f32)
    ))
    .with(configure_set)
    .run()
    .assert_same();
    let configure_clone = |diff: Diff| {
        cp9_diff(diff).inputs(&[Input::Flag]).setup(move |e, c| {
            setup_cp9_world(e);
            e.mem.set_u32(CP9_SCRATCH, c.word(0));
            vec![e.mem.alloc(0x40), e.mem.alloc(0x10)]
        })
    };
    Diff::new(entry!(
        0x00c3_0830,
        air_field_ctlrs::air_friction_create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(configure_clone)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c3_06a0,
        air_field_ctlrs::inherit_velocity_create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(configure_clone)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_f440,
        air_field_ctlrs::spread_create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(configure_clone)
    .run()
    .assert_same();
    let configure_viewer = |diff: Diff| {
        cp9_diff(diff)
            .inputs(&[Input::Of(&[0, 8])])
            .setup(move |e, c| {
                setup_cp9_world(e);
                vec![
                    e.mem.alloc(0x40),
                    make_viewer_strings(e, c.word(0) as u16, 0, 1),
                ]
            })
    };
    Diff::new(entry!(
        0x00c3_0880,
        air_field_ctlrs::air_friction_get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(configure_viewer)
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c3_0740,
        air_field_ctlrs::inherit_velocity_get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(configure_viewer)
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_f490,
        air_field_ctlrs::spread_get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(configure_viewer)
    .run()
    .assert_same();
}

#[test]
fn air_field_modifier_all_16_functions_match_translation() {
    // 00c2f590 GetRTTI
    Diff::new(entry!(0x00c2_f590, air_field::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .setup(|e, _| {
            setup_cp9_world(e);
            vec![]
        })
        .run()
        .assert_same();

    // 00c2f4e0 LinkObject, 00c2f4f0 RegisterStreamables, 00c2f5a0 scalar_deleting_destructor
    Diff::new(entry!(0x00c2_f4e0, air_field::link_object(Ptr<_>, Ptr<_>)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[0, 0x3333])])
        .setup(|e, c| {
            setup_cp9_world(e);
            e.mem.set_u32(CP9_SCRATCH + 0x18, c.word(0));
            vec![e.mem.alloc(0x68), make_stream(e, 0x1401_0001, &[])]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_f4f0,
        air_field::register_streamables(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, c.word(0));
        vec![e.mem.alloc(0x68), make_vtable_object(e, 0x20, 0).0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_f5a0,
        air_field::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x68), c.word(0)]
    })
    .run()
    .assert_same();

    // 00c2c110 ProcessClone
    Diff::new(entry!(
        0x00c2_c110,
        air_field::process_clone(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_cp9_world(e);
        let this = e.mem.alloc(0x68);
        let clone = e.mem.alloc(0x68);
        let field = if c.word(0) != 0 { 0x4444 } else { 0 };
        e.mem.set_u32(this + 0x18, field);
        let process = e.mem.alloc(0x10);
        let map = e.mem.alloc(0x10);
        e.mem.set_u32(process, map);
        e.mem.set_u32(CP9_SCRATCH + 0x10, c.word(1));
        e.mem.set_u32(CP9_SCRATCH + 0x14, clone);
        vec![this, process]
    })
    .run()
    .assert_same();

    // 00c2f500 set_direction (zero -> default axis, non-zero -> normalized, NaN -> differs)
    Diff::new(entry!(0x00c2_f500, air_field::set_direction(Ptr<_>, u32)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            setup_cp9_world(e);
            let this = e.mem.alloc(0x68);
            let dir = e.mem.alloc(12);
            match c.word(0) {
                0 => words(e, dir, &[0, 0, 0]),
                1 => words(e, dir, &[f(3.0), f(4.0), f(0.0)]),
                _ => words(e, dir, &[0x7fc0_0000, 0, 0]),
            }
            vec![this, dir]
        })
        .run()
        .assert_same();

    // 00c2f5c0 construct, 00c2f630 factory, 00c2fad0 create_clone
    Diff::new(entry!(0x00c2_f5c0, air_field::construct(Ptr<_>) -> Ptr<_>))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_cp9_world(e);
            vec![e.mem.alloc(0x68)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c2_f630, air_field::factory() -> Ptr<_>))
        .with(cp9_diff)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_cp9_world(e);
            e.mem.set_u32(CP9_SCRATCH, c.word(0));
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_fad0,
        air_field::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .expect_stops(|c| c.word(0) != 0)
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH, c.word(0));

        let this = e.mem.alloc(0x68);
        words(e, this + 0x40, &[f(0.0), f(1.0), f(0.0)]);
        vec![this, e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();

    // 00c2fb10 IsEqual
    Diff::new(entry!(
        0x00c2_fb10,
        air_field::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, c.word(0));
        e.mem.set_u32(CP9_SCRATCH + 0x34, c.word(1));
        vec![e.mem.alloc(0x68), e.mem.alloc(0x68)]
    })
    .run()
    .assert_same();

    // 00c2f650 update_limited & 00c2f8d0 update_unbounded (ROUNDING_BY_THREAD)
    let configure = |diff: Diff| {
        cp9_float_diff(diff)
            .inputs(&[Input::Flag, Input::Flag])
            .setup(|e, c| {
                setup_cp9_world(e);
                let (this, data) = make_air_field_world(e, 4, true, false);
                if c.word(0) == 0 {
                    e.mem.set_u32(this + 0x1c, f(0.0));
                }
                e.mem.set_u8(this + 0x60, c.word(1) as u8);
                vec![this, f(2.5), data]
            })
    };
    Diff::new(entry!(
        0x00c2_f650,
        air_field::update_limited(Ptr<_>, f32, Ptr<_>)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_f8d0,
        air_field::update_unbounded(Ptr<_>, f32, Ptr<_>)
    ))
    .with(configure)
    .run()
    .assert_same();

    // 00c2fb40 update (fast paths + full path with inherit_velocity, spread, attenuation, ROUNDING_BY_THREAD)
    Diff::new(entry!(0x00c2_fb40, air_field::update(Ptr<_>, f32, Ptr<_>)))
        .with(cp9_float_diff)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, c| {
            setup_cp9_world(e);
            let active = if c.word(0) == 0 { 0 } else { 4 };
            let (this, data) = make_air_field_world(e, active, true, false);
            match c.word(0) {
                1 => e.mem.set_u32(this + 0x18, 0), // no field object
                2 => {
                    // fast path limited
                    e.mem.set_u8(this + 0x24, 1);
                }
                3 => {
                    // fast path unbounded
                    e.mem.set_u8(this + 0x24, 0);
                }
                4 => {
                    // full path: attenuation + max_distance + inherit_velocity
                    e.mem.set_u32(this + 0x20, f(1.3));
                    e.mem.set_u32(this + 0x5c, f(0.4));
                    e.mem.set_u32(CP9_SCRATCH + 0x34, 1);
                }
                5 => {
                    // full path: spread enabled + inherit_rotation
                    e.mem.set_u8(this + 0x60, 1);
                    e.mem.set_u8(this + 0x62, 1);
                    e.mem.set_u32(this + 0x20, f(0.7));
                }
                6 => {
                    // full path: wind squared == 0 early exit
                    e.mem.set_u32(this + 0x1c, f(0.0));
                    e.mem.set_u32(this + 0x20, f(1.0));
                    e.mem.set_u32(CP9_SCRATCH + 0x34, 0);
                }
                _ => {}
            }
            vec![this, f(2.5), data]
        })
        .run()
        .assert_same();

    // 00c30170 LoadBinary, 00c302a0 SaveBinary, 00c303c0 GetViewerStrings
    Diff::new(entry!(0x00c3_0170, air_field::load_binary(Ptr<_>, Ptr<_>)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_cp9_world(e);
            let stream = make_stream(e, 0x1401_0001, &[f(0.4), f(0.2), 0x0001_0002, f(0.75)]);
            vec![e.mem.alloc(0x68), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c3_02a0, air_field::save_binary(Ptr<_>, Ptr<_>)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_cp9_world(e);
            let (this, _) = make_air_field_world(e, 1, true, true);
            vec![this, make_stream(e, 0x1401_0001, &[])]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c3_03c0,
        air_field::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 16])])
    .setup(|e, c| {
        setup_cp9_world(e);
        let (this, _) = make_air_field_world(e, 1, true, true);
        vec![this, make_viewer_strings(e, c.word(0) as u16, 0, 1)]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

#[test]
fn bomb_modifier_all_9_functions_match_translation() {
    Diff::new(entry!(0x00c2_e540, bomb_modifier::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .setup(|e, _| {
            setup_cp9_world(e);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_e550,
        bomb_modifier::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x38), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_e520,
        bomb_modifier::link_object(Ptr<NiPSysBombModifier>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 0x7777])])
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 0x18, c.word(0));
        vec![e.mem.alloc(0x38), make_stream(e, 0x1401_0001, &[])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_e570,
        bomb_modifier::create_clone(Ptr<NiPSysBombModifier>, Ptr<_>) -> Ptr<NiPSysBombModifier>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .expect_stops(|c| c.word(0) != 0)
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH, c.word(0));

        let this = e.mem.alloc(0x38);
        words(e, this + 0x1c, &[f(0.0), f(1.0), f(0.0)]);
        e.mem.set_u32(this + 0x28, 0x7f80_0001);
        e.mem.set_u32(this + 0x2c, f(5.0));
        e.mem.set_u32(this + 0x30, 2);
        e.mem.set_u32(this + 0x34, 1);
        vec![this, e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_e610,
        bomb_modifier::process_clone(Ptr<NiPSysBombModifier>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_cp9_world(e);
        let this = e.mem.alloc(0x38);
        let clone = e.mem.alloc(0x38);
        e.mem.set_u32(this + 0x18, 0x4567);
        let process = e.mem.alloc(0x10);
        let block = e.mem.alloc(0x10);
        e.mem.set_u32(process, block);
        e.mem.set_u32(CP9_SCRATCH + 0x10, c.word(0));
        e.mem.set_u32(CP9_SCRATCH + 0x14, clone);
        vec![this, process]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_eaf0,
        bomb_modifier::is_equal(Ptr<NiPSysBombModifier>, Ptr<NiPSysBombModifier>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH + 8, u32::from(c.word(0) != 0));
        let a = e.mem.alloc(0x38);
        let b = e.mem.alloc(0x38);
        let obj = make_vtable_object(e, 0x10, 0).0;
        set_slot_answer(e, e.mem.u32(obj), 0x5c, u32::from(c.word(0) != 2));
        if c.word(0) >= 2 {
            e.mem.set_u32(a + 0x18, obj);
            if c.word(0) != 3 {
                e.mem.set_u32(b + 0x18, obj);
            }
        }
        e.mem.set_u32(CP9_SCRATCH + 0x34, u32::from(c.word(0) == 4));
        e.mem.set_u32(a + 0x28, f(2.0));
        e.mem
            .set_u32(b + 0x28, if c.word(0) == 5 { f(3.0) } else { f(2.0) });
        e.mem.set_u32(a + 0x2c, f(4.0));
        e.mem.set_u32(b + 0x2c, f(4.0));
        e.mem.set_u32(a + 0x30, 1);
        e.mem.set_u32(b + 0x30, if c.word(0) == 6 { 2 } else { 1 });
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_eb80,
        bomb_modifier::load_binary(Ptr<NiPSysBombModifier>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let stream = make_stream(e, 0x1401_0001, &[f(2.0), f(9.5), 1, 2]);
        vec![e.mem.alloc(0x38), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_ec40,
        bomb_modifier::save_binary(Ptr<NiPSysBombModifier>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let this = e.mem.alloc(0x38);
        e.mem.set_u32(this + 0x18, 0x5555);
        vec![this, make_stream(e, 0x1401_0001, &[])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_ed00,
        bomb_modifier::get_viewer_strings(Ptr<NiPSysBombModifier>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        setup_cp9_world(e);
        let this = e.mem.alloc(0x38);
        if c.word(1) != 0 {
            let obj = e.mem.alloc(0x10);
            e.mem.set_u32(obj + 8, 0x010c_02a0);
            e.mem.set_u32(this + 0x18, obj);
        }
        e.mem.set_u32(this + 0x30, c.word(0));
        e.mem.set_u32(this + 0x34, c.word(0));
        vec![this, make_viewer_strings(e, 16, 0, 1)]
    })
    .run()
    .assert_same();
}
