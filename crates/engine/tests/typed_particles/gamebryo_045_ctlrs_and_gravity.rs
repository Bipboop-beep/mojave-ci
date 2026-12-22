//! Differential tests for `gamebryo-045` float controllers (35), `NiPSysFieldModifier` (6),
//! `NiPSysGrowFadeModifier` (7), `NiPSysGravityFieldModifier` (11), and
//! `NiPSysGravityModifier` (9) = 68 functions.

use super::cp9_support::*;
use super::*;
use crate::configure::Configure;
use engine_typed::particles::{
    field_and_rot_ctlrs, field_modifier, gravity_field, gravity_modifier, grow_fade,
};

const FOUR: u32 = 0x4080_0000;

fn build_rtti_target(e: &mut Engine, mode: u32, expected_rtti: u32) -> (u32, u32) {
    let ctlr = e.mem.alloc(0x40);
    let name_str = e.mem.alloc(8);
    e.mem.set_u32(ctlr + 0x38, name_str);
    let (target, tvt) = make_vtable_object(e, 0x110, 0);
    let target_rtti = e.mem.alloc(8);
    e.mem
        .set_u32(target_rtti + 4, if mode == 0 { 0 } else { 0x0120_24e0 });
    set_slot_answer(e, tvt, 8, target_rtti);
    if mode >= 2 {
        let (modifier, mvt) = make_vtable_object(e, 0x48, 0);
        e.mem.set_u32(modifier + 8, name_str);
        let mod_rtti = e.mem.alloc(8);
        e.mem
            .set_u32(mod_rtti + 4, if mode == 3 { expected_rtti } else { 0 });
        set_slot_answer(e, mvt, 8, mod_rtti);
        let node = e.mem.alloc(0x10);
        e.mem.set_u32(node + 8, modifier);
        e.mem.set_u32(target + 0xc8, node);
    }
    (ctlr, target)
}

fn build_gravity_scene(e: &mut Engine, size: u32, with_object: bool, active: u16) -> (u32, u32) {
    let modifier = e.mem.alloc(size);
    let system = e.mem.alloc(0x110);
    let id_rot = [
        1.0f32.to_bits(),
        0,
        0,
        0,
        1.0f32.to_bits(),
        0,
        0,
        0,
        1.0f32.to_bits(),
    ];
    words(e, system + 0x68, &id_rot);
    words(
        e,
        system + 0x8c,
        &[0.125f32.to_bits(), (-0.25f32).to_bits(), 0.5f32.to_bits()],
    );
    e.mem.set_u32(system + 0x98, 1.0f32.to_bits());
    e.mem.set_u32(modifier + 0x10, system);
    if with_object {
        let obj = e.mem.alloc(0x100);
        words(e, obj + 0x34, &id_rot);
        words(e, obj + 0x68, &id_rot);
        words(
            e,
            obj + 0x8c,
            &[0.375f32.to_bits(), (-0.75f32).to_bits(), 1.125f32.to_bits()],
        );
        e.mem.set_u32(obj + 0x98, 1.0f32.to_bits());
        e.mem.set_u32(modifier + 0x18, obj);
    }
    let data = e.mem.alloc(0x80);
    e.mem.set_u16(data + 0x50, active);
    let count = u32::from(active.max(1));
    let verts = e.mem.alloc(count * 12);
    let infos = e.mem.alloc(count * 0x1c);
    let pos = [
        [1.1f32, -2.3, 3.7],
        [4.2, 5.1, -6.9],
        [-0.333_333_34, 7.777_777_7, 1.0 / 3.0],
    ];
    let vel = [[0.5f32, -0.25, 1.25], [0.0, 0.0, 0.0], [-1.5, 2.5, -3.5]];
    let times = [1.25f32, 2.5, 0.7];
    for i in 0..u32::from(active) {
        let idx = (i as usize) % 3;
        for c in 0..3u32 {
            e.mem
                .set_u32(verts + i * 12 + c * 4, pos[idx][c as usize].to_bits());
            e.mem
                .set_u32(infos + i * 0x1c + c * 4, vel[idx][c as usize].to_bits());
        }
        e.mem.set_u32(infos + i * 0x1c + 0x14, times[idx].to_bits());
    }
    e.mem.set_u32(data + 0x20, verts);
    e.mem.set_u32(data + 0x70, infos);
    (modifier, data)
}

#[test]
fn gamebryo_045_float_controllers_match_translation() {
    let configure = |diff: Diff| cp9_diff(diff).inputs(&[]);
    Diff::new(entry!(0x00c2_b360, field_and_rot_ctlrs::emitter_speed_get_rtti() -> u32))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_b230, field_and_rot_ctlrs::field_attenuation_get_rtti() -> u32))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_b140, field_and_rot_ctlrs::field_magnitude_get_rtti() -> u32))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_b040, field_and_rot_ctlrs::field_max_distance_get_rtti() -> u32))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_a8a0, field_and_rot_ctlrs::gravity_strength_get_rtti() -> u32))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_a1a0, field_and_rot_ctlrs::initial_rot_angle_get_rtti() -> u32))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_a080, field_and_rot_ctlrs::initial_rot_angle_var_get_rtti() -> u32))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_9f90, field_and_rot_ctlrs::initial_rot_speed_get_rtti() -> u32))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_9e90, field_and_rot_ctlrs::initial_rot_speed_var_get_rtti() -> u32))
        .with(configure)
        .run()
        .assert_same();

    let configure = |diff: Diff| {
        cp9_diff(diff).inputs(&[Input::Flag]).setup(|e, c| {
            setup_cp9_world(e);
            e.mem.set_u32(CP9_SCRATCH, c.word(0));
            vec![e.mem.alloc(0x40), e.mem.alloc(0x20)]
        })
    };
    Diff::new(
        entry!(0x00c2_b380, field_and_rot_ctlrs::emitter_speed_create_clone(Ptr, Ptr) -> Ptr),
    )
    .with(configure)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00c2_b240, field_and_rot_ctlrs::field_attenuation_create_clone(Ptr, Ptr) -> Ptr),
    )
    .with(configure)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00c2_b160, field_and_rot_ctlrs::field_magnitude_create_clone(Ptr, Ptr) -> Ptr),
    )
    .with(configure)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00c2_b070, field_and_rot_ctlrs::field_max_distance_create_clone(Ptr, Ptr) -> Ptr),
    )
    .with(configure)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00c2_a8c0, field_and_rot_ctlrs::gravity_strength_create_clone(Ptr, Ptr) -> Ptr),
    )
    .with(configure)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00c2_a1c0, field_and_rot_ctlrs::initial_rot_angle_create_clone(Ptr, Ptr) -> Ptr),
    )
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(0x00c2_a0c0, field_and_rot_ctlrs::initial_rot_angle_var_create_clone(Ptr, Ptr) -> Ptr)).with(configure).run().assert_same();
    Diff::new(
        entry!(0x00c2_9fb0, field_and_rot_ctlrs::initial_rot_speed_create_clone(Ptr, Ptr) -> Ptr),
    )
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(0x00c2_9eb0, field_and_rot_ctlrs::initial_rot_speed_var_create_clone(Ptr, Ptr) -> Ptr)).with(configure).run().assert_same();

    let configure = |diff: Diff| {
        cp9_diff(diff).inputs(&[Input::Flag]).setup(|e, c| {
            setup_cp9_world(e);
            let strings = if c.word(0) == 0 {
                make_viewer_strings(e, 4, 1, 2)
            } else {
                make_viewer_strings(e, 1, 1, 3)
            };
            vec![e.mem.alloc(0x40), strings]
        })
    };
    Diff::new(entry!(
        0x00c2_b3d0,
        field_and_rot_ctlrs::emitter_speed_get_viewer_strings(Ptr, Ptr)
    ))
    .with(configure)
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_b2e0,
        field_and_rot_ctlrs::field_attenuation_get_viewer_strings(Ptr, Ptr)
    ))
    .with(configure)
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_b1b0,
        field_and_rot_ctlrs::field_magnitude_get_viewer_strings(Ptr, Ptr)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_b0c0,
        field_and_rot_ctlrs::field_max_distance_get_viewer_strings(Ptr, Ptr)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_a960,
        field_and_rot_ctlrs::gravity_strength_get_viewer_strings(Ptr, Ptr)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_a260,
        field_and_rot_ctlrs::initial_rot_angle_get_viewer_strings(Ptr, Ptr)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_a110,
        field_and_rot_ctlrs::initial_rot_angle_var_get_viewer_strings(Ptr, Ptr)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_a000,
        field_and_rot_ctlrs::initial_rot_speed_get_viewer_strings(Ptr, Ptr)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_9f00,
        field_and_rot_ctlrs::initial_rot_speed_var_get_viewer_strings(Ptr, Ptr)
    ))
    .with(configure)
    .run()
    .assert_same();

    let configure = |diff: Diff, off: u32| {
        cp9_diff(diff)
            .inputs(&[Input::Of(&[ONE, 0x7f80_0001, 0])])
            .setup(move |e, c| {
                let ctlr = e.mem.alloc(0x40);
                let modifier = e.mem.alloc(0x40);
                e.mem.set_u32(modifier + off, c.word(0));
                e.mem.set_u32(ctlr + 0x3c, modifier);
                vec![ctlr, e.mem.alloc(4)]
            })
    };
    Diff::new(entry!(
        0x00c2_b370,
        field_and_rot_ctlrs::emitter_speed_get_target_float(Ptr, Ptr)
    ))
    .with(|d| configure(d, 0x18u32))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_9ea0,
        field_and_rot_ctlrs::field_magnitude_get_target_float(Ptr, Ptr)
    ))
    .with(|d| configure(d, 0x1c))
    .run()
    .assert_same();

    let configure = |diff: Diff| {
        cp9_float_diff(diff)
            .inputs(&[Input::Of(
                const {
                    &[
                        0.0f32.to_bits(),
                        2.333_333_3f32.to_bits(),
                        (-1.5f32).to_bits(),
                        0x7f80_0001,
                    ]
                },
            )])
            .setup(|e, c| {
                let ctlr = e.mem.alloc(0x40);
                let modifier = e.mem.alloc(0x40);
                e.mem.set_u32(ctlr + 0x3c, modifier);
                vec![ctlr, c.word(0)]
            })
    };
    Diff::new(entry!(
        0x00c2_9fa0,
        field_and_rot_ctlrs::emitter_speed_set_target_float(Ptr, f32)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_b150,
        field_and_rot_ctlrs::field_magnitude_set_target_float(Ptr, f32)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_b050,
        field_and_rot_ctlrs::field_max_distance_set_target_float(Ptr, f32)
    ))
    .with(configure)
    .run()
    .assert_same();

    let configure = |diff: Diff, rtti: u32| {
        cp9_diff(diff)
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(move |e, c| {
                setup_cp9_world(e);
                let (ctlr, target) = build_rtti_target(e, c.word(0), rtti);
                vec![ctlr, target]
            })
    };
    Diff::new(entry!(0x00c2_b290, field_and_rot_ctlrs::field_attenuation_interp_target_is_correct_type(Ptr, Ptr) -> bool)).with(|d| configure(d, 0x0120_27e0u32)).run().assert_same();
    Diff::new(entry!(0x00c2_a910, field_and_rot_ctlrs::gravity_strength_interp_target_is_correct_type(Ptr, Ptr) -> bool)).with(|d| configure(d, 0x0120_2548)).run().assert_same();
    Diff::new(entry!(0x00c2_a210, field_and_rot_ctlrs::initial_rot_angle_interp_target_is_correct_type(Ptr, Ptr) -> bool)).with(|d| configure(d, 0x0120_2528)).run().assert_same();
}

#[test]
fn gamebryo_045_field_modifier_and_grow_fade_match_translation() {
    Diff::new(entry!(0x00c3_20f0, field_modifier::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c3_2100,
        field_modifier::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x30), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c3_2060, field_modifier::is_equal(Ptr, Ptr) -> bool))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| {
            setup_cp9_world(e);
            let mode = c.word(0);
            e.mem.set_u32(CP9_SCRATCH + 8, u32::from(mode != 0));
            let a = e.mem.alloc(0x30);
            let b = e.mem.alloc(0x30);
            for m in [a, b] {
                e.mem.set_u32(m + 0x1c, ONE);
                e.mem.set_u32(m + 0x20, HALF);
                e.mem.set_u8(m + 0x24, 1);
                e.mem.set_u32(m + 0x28, TWO);
            }
            match mode {
                2 => {
                    let (obj, _) = make_vtable_object(e, 0x20, 1);
                    e.mem.set_u32(a + 0x18, obj);
                }
                3 | 4 => {
                    let (obj_a, vt_a) = make_vtable_object(e, 0x20, u32::from(mode == 4));
                    let (obj_b, _) = make_vtable_object(e, 0x20, 1);
                    set_slot_answer(e, vt_a, 0x5c, u32::from(mode == 4));
                    e.mem.set_u32(a + 0x18, obj_a);
                    e.mem.set_u32(b + 0x18, obj_b);
                }
                5 => e.mem.set_u32(b + 0x1c, 0x7fc0_0000),
                6 => e.mem.set_u8(b + 0x24, 0),
                7 => e.mem.set_u32(b + 0x28, FOUR),
                _ => {}
            }
            vec![a, b]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c3_2120, field_modifier::load_binary(Ptr, Ptr)))
        .with(cp9_float_diff)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            setup_cp9_world(e);
            let flag = match c.word(0) {
                0 => 0u32,
                1 => 1,
                _ => 0x55,
            };
            let stream = make_stream(
                e,
                0x1401_0001,
                &[
                    3,
                    1,
                    2.5f32.to_bits(),
                    0.75f32.to_bits(),
                    flag,
                    3.333_333_3f32.to_bits(),
                ],
            );
            vec![e.mem.alloc(0x30), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c3_21f0, field_modifier::save_binary(Ptr, Ptr)))
        .with(cp9_diff)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_cp9_world(e);
            let m = e.mem.alloc(0x30);
            e.mem
                .set_u32(m + 0x18, if c.word(0) == 0 { 0 } else { 0x1234 });
            e.mem.set_u32(m + 0x1c, ONE);
            e.mem.set_u32(m + 0x20, HALF);
            e.mem.set_u8(m + 0x24, c.word(0) as u8);
            e.mem.set_u32(m + 0x28, TWO);
            vec![m, make_stream(e, 0x1401_0001, &[])]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c3_22b0,
        field_modifier::get_viewer_strings(Ptr, Ptr)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_cp9_world(e);
        let m = e.mem.alloc(0x30);
        if c.word(0) != 0 {
            let obj = e.mem.alloc(0x20);
            e.mem.set_u32(obj + 8, 0x0abc_1111);
            e.mem.set_u32(m + 0x18, obj);
        }
        e.mem.set_u32(m + 0x1c, 0x7f80_0001);
        e.mem.set_u8(m + 0x24, 2);
        vec![m, make_viewer_strings(e, 2, 0, 4)]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();

    Diff::new(entry!(0x00c2_a360, grow_fade::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_a370,
        grow_fade::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x2c), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_a2f0,
        grow_fade::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        setup_cp9_world(e);
        let mode = c.word(0);
        e.mem.set_u32(CP9_SCRATCH + 8, u32::from(mode != 0));
        let a = e.mem.alloc(0x2c);
        let b = e.mem.alloc(0x2c);
        for m in [a, b] {
            e.mem.set_u32(m + 0x18, ONE);
            e.mem.set_u16(m + 0x1c, 1);
            e.mem.set_u32(m + 0x20, HALF);
            e.mem.set_u16(m + 0x24, 2);
            e.mem.set_u32(m + 0x28, TWO);
        }
        match mode {
            2 => e.mem.set_u32(b + 0x18, 0x7fc0_0000),
            3 => e.mem.set_u16(b + 0x1c, 9),
            4 => e.mem.set_u32(b + 0x20, FOUR),
            5 => e.mem.set_u32(b + 0x28, 0),
            6 => e.mem.set_u16(b + 0x24, 7),
            _ => {}
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_a4b0,
        grow_fade::create_clone(Ptr<_>, Ptr) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .expect_stops(|c| c.word(0) != 0)
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH, c.word(0));

        let m = e.mem.alloc(0x2c);
        e.mem.set_u32(m + 0x18, 0x7f80_0001);
        e.mem.set_u16(m + 0x1c, 3);
        e.mem.set_u32(m + 0x20, HALF);
        e.mem.set_u16(m + 0x24, 4);
        e.mem.set_u32(m + 0x28, TWO);
        vec![m, e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c2_a530, grow_fade::load_binary(Ptr<_>, Ptr)))
        .with(cp9_diff)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_cp9_world(e);
            let stream = make_stream(e, 0x1401_0001, &[1, 0, ONE, 2, HALF, 3, TWO]);
            e.mem
                .set_u32(stream + 4, if c.word(0) == 0 { 0x10 } else { 0x11 });
            vec![e.mem.alloc(0x2c), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c2_a610, grow_fade::save_binary(Ptr<_>, Ptr)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_cp9_world(e);
            let m = e.mem.alloc(0x2c);
            e.mem.set_u32(m + 0x18, ONE);
            e.mem.set_u16(m + 0x1c, 2);
            e.mem.set_u32(m + 0x20, HALF);
            e.mem.set_u16(m + 0x24, 3);
            e.mem.set_u32(m + 0x28, TWO);
            vec![m, make_stream(e, 0x1401_0001, &[])]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_a6e0,
        grow_fade::get_viewer_strings(Ptr<_>, Ptr)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        let m = e.mem.alloc(0x2c);
        e.mem.set_u32(m + 0x18, 0x7f80_0001);
        e.mem.set_u16(m + 0x1c, 2);
        e.mem.set_u32(m + 0x20, HALF);
        e.mem.set_u16(m + 0x24, 3);
        e.mem.set_u32(m + 0x28, TWO);
        vec![m, make_viewer_strings(e, 2, 0, 4)]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

#[test]
fn gamebryo_045_gravity_field_and_modifier_match_translation() {
    Diff::new(entry!(0x00c2_a9b0, gravity_field::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_a9c0,
        gravity_field::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x48), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c2_a9e0, gravity_field::construct(Ptr) -> Ptr))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_cp9_world(e);
            vec![e.mem.alloc(0x48)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c2_aa50, gravity_field::factory() -> u32))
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
        0x00c2_ac50,
        gravity_field::create_clone(Ptr, Ptr) -> Ptr
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .expect_stops(|c| c.word(0) != 0)
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH, c.word(0));

        let m = e.mem.alloc(0x48);
        words(e, m + 0x30, &[ONE, HALF, MINUS_ONE]);
        vec![m, e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c2_aa70, gravity_field::load_binary(Ptr, Ptr)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_cp9_world(e);
            let m = e.mem.alloc(0x48);
            words(e, m + 0x30, &[ONE, TWO, HALF]);
            vec![m, make_stream(e, 0x1401_0001, &[1, 1, ONE, HALF, 1, TWO])]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c2_67f0, gravity_field::save_binary(Ptr, Ptr)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_cp9_world(e);
            let m = e.mem.alloc(0x48);
            vec![m, make_stream(e, 0x1401_0001, &[])]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c2_6db0, gravity_field::is_equal(Ptr, Ptr) -> bool))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            setup_cp9_world(e);
            e.mem.set_u32(CP9_SCRATCH + 8, u32::from(c.word(0) != 0));
            e.mem.set_u32(CP9_SCRATCH + 0x34, u32::from(c.word(0) == 2));
            vec![e.mem.alloc(0x48), e.mem.alloc(0x48)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_af80,
        gravity_field::get_viewer_strings(Ptr, Ptr)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x48), make_viewer_strings(e, 2, 0, 4)]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c2_aac0,
        gravity_field::update_no_attenuation_no_dist(Ptr, f32, Ptr<_>)
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[0, 3])])
    .setup(|e, c| {
        setup_cp9_world(e);
        let (m, data) = build_gravity_scene(e, 0x48, true, c.word(0) as u16);
        e.mem.set_u32(m + 0x1c, 2.333_333_3f32.to_bits());
        words(
            e,
            m + 0x30,
            &[0.3f32.to_bits(), (-0.7f32).to_bits(), 0.5f32.to_bits()],
        );
        vec![m, 2.5f32.to_bits(), data]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c2_acb0, gravity_field::update(Ptr, f32, Ptr<_>)))
        .with(cp9_float_diff)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| {
            setup_cp9_world(e);
            let mode = c.word(0);
            let (m, data) = build_gravity_scene(e, 0x48, mode != 2, if mode == 1 { 0 } else { 3 });
            e.mem.set_u32(
                m + 0x1c,
                if mode == 0 {
                    0
                } else {
                    2.333_333_3f32.to_bits()
                },
            );
            e.mem
                .set_u32(m + 0x20, if mode >= 5 { 1.5f32.to_bits() } else { 0 });
            e.mem.set_u8(m + 0x24, u8::from(mode == 4 || mode == 6));
            e.mem.set_u32(
                m + 0x2c,
                if mode == 6 {
                    5.0f32.to_bits()
                } else {
                    200.0f32.to_bits()
                },
            );
            words(e, m + 0x30, &[0, (-1.0f32).to_bits(), 0.25f32.to_bits()]);
            words(e, m + 0x3c, &[0, (-1.0f32).to_bits(), 0.25f32.to_bits()]);
            vec![m, 2.5f32.to_bits(), data]
        })
        .run()
        .assert_same();

    // ---- NiPSysGravityModifier (9 functions) ----

    Diff::new(entry!(0x00c2_2af0, gravity_modifier::get_rtti() -> u32))
        .with(cp9_diff)
        .inputs(&[])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c2_2a80, gravity_modifier::construct(Ptr) -> Ptr))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_cp9_world(e);
            vec![e.mem.alloc(0x40)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c2_2ad0, gravity_modifier::factory() -> Ptr))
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
        0x00c2_2b00,
        gravity_modifier::create_clone(Ptr, Ptr) -> Ptr
    ))
    .with(cp9_diff)
    .inputs(&[Input::Flag])
    .expect_stops(|c| c.word(0) != 0)
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(CP9_SCRATCH, c.word(0));

        let m = e.mem.alloc(0x40);
        words(e, m + 0x1c, &[ONE, HALF, MINUS_ONE]);
        e.mem.set_u32(m + 0x28, 0x7f80_0001);
        e.mem.set_u32(m + 0x2c, TWO);
        e.mem.set_u32(m + 0x30, 1);
        e.mem.set_u32(m + 0x34, HALF);
        e.mem.set_u32(m + 0x38, FOUR);
        e.mem.set_u8(m + 0x3c, 1);
        vec![m, e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c2_35f0, gravity_modifier::is_equal(Ptr, Ptr) -> bool))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
        .setup(|e, c| {
            setup_cp9_world(e);
            let mode = c.word(0);
            e.mem.set_u32(CP9_SCRATCH + 8, u32::from(mode != 0));
            e.mem.set_u32(CP9_SCRATCH + 0x34, u32::from(mode == 4));
            let a = e.mem.alloc(0x40);
            let b = e.mem.alloc(0x40);
            for m in [a, b] {
                e.mem.set_u32(m + 0x28, HALF);
                e.mem.set_u32(m + 0x2c, ONE);
                e.mem.set_u32(m + 0x30, 1);
                e.mem.set_u32(m + 0x34, TWO);
                e.mem.set_u32(m + 0x38, FOUR);
                e.mem.set_u8(m + 0x3c, 1);
            }
            match mode {
                2 => {
                    let (obj, _) = make_vtable_object(e, 0x20, 1);
                    e.mem.set_u32(a + 0x18, obj);
                }
                3 => {
                    let (obj_a, vt_a) = make_vtable_object(e, 0x20, 0);
                    let (obj_b, _) = make_vtable_object(e, 0x20, 1);
                    set_slot_answer(e, vt_a, 0x5c, 0);
                    e.mem.set_u32(a + 0x18, obj_a);
                    e.mem.set_u32(b + 0x18, obj_b);
                }
                5 => e.mem.set_u32(b + 0x28, 0x7fc0_0000),
                6 => e.mem.set_u32(b + 0x2c, TWO),
                7 => e.mem.set_u32(b + 0x30, 0),
                8 => e.mem.set_u32(b + 0x34, 0),
                9 => e.mem.set_u8(b + 0x3c, 0),
                _ => {}
            }
            vec![a, b]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c2_36b0, gravity_modifier::load_binary(Ptr, Ptr)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            setup_cp9_world(e);
            let mode = c.word(0);
            let ver = if mode == 0 { 0x0a00_010d } else { 0x0a00_010e };
            let stream = make_stream(e, ver, &[1, 1, HALF, ONE, 1, TWO, FOUR, 1]);
            e.mem
                .set_u32(stream + 4, if mode == 2 { 0x15 } else { 0x14 });
            vec![e.mem.alloc(0x40), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c2_37c0, gravity_modifier::save_binary(Ptr, Ptr)))
        .with(cp9_diff)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_cp9_world(e);
            let m = e.mem.alloc(0x40);
            e.mem.set_u32(m + 0x18, 0x2222);
            vec![m, make_stream(e, 0x1401_0001, &[])]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c2_38c0,
        gravity_modifier::get_viewer_strings(Ptr, Ptr)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_cp9_world(e);
        let m = e.mem.alloc(0x40);
        if c.word(0) != 0 {
            let obj = e.mem.alloc(0x20);
            e.mem.set_u32(obj + 8, 0x0abc_2222);
            e.mem.set_u32(m + 0x18, obj);
        }
        e.mem.set_u32(m + 0x28, 0x7f80_0001);
        e.mem.set_u32(m + 0x30, c.word(0));
        e.mem.set_u8(m + 0x3c, 2);
        vec![m, make_viewer_strings(e, 2, 0, 4)]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();

    // All planar (0) & spherical (1) x 4 decay/turbulence combos + early exits + world_aligned.
    Diff::new(entry!(
        0x00c2_2b70,
        gravity_modifier::update(Ptr, f32, Ptr<_>)
    ))
    .with(cp9_float_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])])
    .setup(|e, c| {
        setup_cp9_world(e);
        let mode = c.word(0);
        let active = if mode == 0 { 0 } else { 3 };
        let (m, data) = build_gravity_scene(e, 0x40, mode != 1, active);
        words(
            e,
            m + 0x1c,
            &[0.3f32.to_bits(), (-0.7f32).to_bits(), 0.5f32.to_bits()],
        );
        e.mem.set_u32(m + 0x2c, 2.333_333_3f32.to_bits());
        e.mem.set_u32(m + 0x38, 1.25f32.to_bits());
        e.mem.set_u8(m + 0x3c, u8::from(mode == 10));
        let (kind, decay, turb) = match mode {
            2 => (0, 0, 0),
            3 => (0, 0, 0.5f32.to_bits()),
            4 => (0, 0.25f32.to_bits(), 0),
            5 => (0, 0.25f32.to_bits(), 0.5f32.to_bits()),
            6 => (1, 0, 0),
            7 => (1, 0, 0.5f32.to_bits()),
            8 => (1, 0.25f32.to_bits(), 0),
            9 | 10 => (1, 0.25f32.to_bits(), 0.5f32.to_bits()),
            _ => (2, 0, 0),
        };
        e.mem.set_u32(m + 0x28, decay);
        e.mem.set_u32(m + 0x30, kind);
        e.mem.set_u32(m + 0x34, turb);
        vec![m, 2.5f32.to_bits(), data]
    })
    .run()
    .assert_same();
}
