//! Differential tests for `gamebryo-048` (40 functions): base constructors, `CopyMembers` thunks,
//! `NiPSysModifier::SetSystemPointer`, `NiPSysModifierFloatCtlr` scalar deleting destructor and
//! all 29 `CreateObject` stream factories.

use super::cp9_support::*;
use super::*;
use crate::configure::Configure;
use engine_typed::particles::{
    factories, field_modifier, modifier_base, modifier_bool_ctlr, modifier_ctlr,
    modifier_float_ctlr, particle_info, volume_emitter, NiPSysAgeDeathModifier, NiPSysBombModifier,
    NiPSysBoundUpdateModifier, NiPSysGrowFadeModifier, NiPSysModifier,
};

#[test]
fn gamebryo_048_base_constructors_and_helpers_match_translation() {
    // 00c31640 NiPSysModifier::SetSystemPointer
    Diff::new(entry!(
        0x00c3_1640,
        modifier_base::set_system_pointer(Ptr<NiPSysModifier>, u32)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 0x1234_5678, 0xabcd_ef01])])
    .setup(|e, c| {
        setup_cp9_world(e);
        let this = e.mem.alloc(0x18);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    // 00c31260 NiPSysModifierCtlr::NiPSysModifierCtlr
    Diff::new(entry!(
        0x00c3_1260,
        modifier_ctlr::construct(Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 0x0109_b224])])
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(0x0109_b220, c.word(0));
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x38, 0xdead_beef);
        e.mem.set_u32(this + 0x3c, 0xcafe_babe);
        vec![this]
    })
    .run()
    .assert_same();

    // 00c32b60 NiPSysModifierBoolCtlr::NiPSysModifierBoolCtlr
    Diff::new(entry!(
        0x00c3_2b60,
        modifier_bool_ctlr::construct(Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 0x1111_2222])])
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(0x0109_b220, c.word(0));
        vec![e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();

    // 00c32d80 NiPSysModifierFloatCtlr::NiPSysModifierFloatCtlr
    Diff::new(entry!(
        0x00c3_2d80,
        modifier_float_ctlr::construct(Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 0x3333_4444])])
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(0x0109_b220, c.word(0));
        vec![e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();

    // 00c32de0 NiPSysModifierFloatCtlr::CopyMembers thunk
    Diff::new(entry!(
        0x00c3_2de0,
        modifier_float_ctlr::copy_members(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0x5000, 0x6000])])
    .setup(|e, c| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x40), e.mem.alloc(0x40), c.word(0)]
    })
    .run()
    .assert_same();

    // 00c2a090 NiPSysModifierFloatCtlr scalar deleting destructor
    Diff::new(entry!(
        0x00c2_a090,
        modifier_float_ctlr::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        setup_cp9_world(e);
        vec![e.mem.alloc(0x40), c.word(0)]
    })
    .run()
    .assert_same();

    // 00c31af0 NiPSysVolumeEmitter::NiPSysVolumeEmitter
    Diff::new(entry!(
        0x00c3_1af0,
        volume_emitter::construct(Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 0x5555_6666])])
    .setup(|e, c| {
        setup_cp9_world(e);
        words(
            e,
            0x011a_9be0,
            &[
                1.0f32.to_bits(),
                0.5f32.to_bits(),
                0.25f32.to_bits(),
                1.0f32.to_bits(),
            ],
        );
        let this = e.mem.alloc(0x58);
        e.mem.set_u32(this + 0x54, c.word(0));
        vec![this]
    })
    .run()
    .assert_same();

    // 00c31b10 NiPSysVolumeEmitter::CopyMembers thunk
    Diff::new(entry!(
        0x00c3_1b10,
        volume_emitter::copy_members(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0x3f80_0000, 0x7f80_0001])])
    .setup(|e, c| {
        setup_cp9_world(e);
        let src = e.mem.alloc(0x58);
        let dst = e.mem.alloc(0x58);
        let process = e.mem.alloc(0x10);
        e.mem.set_u32(src + 0x18, c.word(0));
        e.mem.set_u32(src + 0x40, 0x4040_0000);
        vec![src, dst, process]
    })
    .run()
    .assert_same();

    // 00c31e50 NiParticleInfo::NiParticleInfo
    Diff::new(entry!(
        0x00c3_1e50,
        particle_info::construct(Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 0x3f80_0000])])
    .setup(|e, c| {
        setup_cp9_world(e);
        words(e, 0x011f_426c, &[c.word(0), 0x4000_0000, 0xbf80_0000]);
        let this = e.mem.alloc(0x1c);
        for off in (0..0x1c).step_by(4) {
            e.mem.set_u32(this + off, 0xdead_beef);
        }
        vec![this]
    })
    .run()
    .assert_same();

    // 00c31ff0 NiPSysFieldModifier::NiPSysFieldModifier
    Diff::new(entry!(
        0x00c3_1ff0,
        field_modifier::construct(Ptr<_>) -> Ptr<_>
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0, 0x0109_b228])])
    .setup(|e, c| {
        setup_cp9_world(e);
        e.mem.set_u32(0x0109_b220, c.word(0));
        let this = e.mem.alloc(0x30);
        for off in (0..0x30).step_by(4) {
            e.mem.set_u32(this + off, 0xcccc_cccc);
        }
        vec![this]
    })
    .run()
    .assert_same();

    // 00c32020 NiPSysFieldModifier::CopyMembers
    Diff::new(entry!(
        0x00c3_2020,
        field_modifier::copy_members(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .with(cp9_diff)
    .inputs(&[Input::Of(&[0x3f80_0000, 0x7f80_0003]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_cp9_world(e);
        let src = e.mem.alloc(0x30);
        let dst = e.mem.alloc(0x30);
        let process = e.mem.alloc(0x10);
        e.mem.set_u32(src + 0x18, 0x00aa_bbcc);
        e.mem.set_u32(src + 0x1c, c.word(0));
        e.mem.set_u32(src + 0x20, 0x4040_0000);
        e.mem.set_u8(src + 0x24, c.word(1) as u8);
        e.mem.set_u32(src + 0x28, 0x4120_0000);
        e.mem.set_u32(src + 0x2c, c.word(0));
        vec![src, dst, process]
    })
    .run()
    .assert_same();
}

#[test]
fn gamebryo_048_all_29_factories_match_translation() {
    let configure = |diff: Diff| {
        cp9_diff(diff)
            .inputs(&[Input::Flag, Input::Of(&[0xff7f_ffff, 0x7f80_0001])])
            .setup(|e, c| {
                setup_cp9_world(e);
                e.mem.set_u32(CP9_SCRATCH, c.word(0));
                e.mem.set_u32(0x0101_5f5c, c.word(1));
                e.mem.set_u32(0x0102_2958, 10000.0f32.to_bits());
                words(e, 0x011f_426c, &[0x3f80_0000, 0x4000_0000, 0x4040_0000]);
                words(e, 0x011a_946c, &[0x3f80_0000, 0, 0xbf80_0000]);
                vec![]
            })
    };
    Diff::new(entry!(0x00c2_7350, factories::create_turbulence_field() -> Ptr<_>))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_83b0, factories::create_reset_on_loop_ctlr() -> Ptr<_>))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_8570, factories::create_radial_field() -> Ptr<_>))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_8b20, factories::create_position_modifier() -> Ptr<_>))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_9d00, factories::create_modifier_active_ctlr() -> Ptr<_>))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_9e50, factories::create_initial_rot_speed_var_ctlr() -> Ptr<_>))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_9f50, factories::create_initial_rot_speed_ctlr() -> Ptr<_>))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_a050, factories::create_initial_rot_angle_var_ctlr() -> Ptr<_>))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_a160, factories::create_initial_rot_angle_ctlr() -> Ptr<_>))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_a870, factories::create_gravity_strength_ctlr() -> Ptr<_>))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_b010, factories::create_field_max_distance_ctlr() -> Ptr<_>))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_b110, factories::create_field_magnitude_ctlr() -> Ptr<_>))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_b200, factories::create_field_attenuation_ctlr() -> Ptr<_>))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_b330, factories::create_emitter_speed_ctlr() -> Ptr<_>))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_b420, factories::create_emitter_planar_angle_var_ctlr() -> Ptr<_>))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_b520, factories::create_emitter_planar_angle_ctlr() -> Ptr<_>))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_b620, factories::create_emitter_life_span_ctlr() -> Ptr<_>))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_b720, factories::create_emitter_initial_radius_ctlr() -> Ptr<_>))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_b870, factories::create_emitter_declination_var_ctlr() -> Ptr<_>))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_b970, factories::create_emitter_declination_ctlr() -> Ptr<_>))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_ba60, factories::create_emitter_ctlr_data() -> Ptr<_>))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_c7b0, factories::create_drag_field() -> Ptr<_>))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c2_f3a0, factories::create_air_field_spread_ctlr() -> Ptr<_>))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_0600, factories::create_air_field_inherit_velocity_ctlr() -> Ptr<_>))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_0790, factories::create_air_field_air_friction_ctlr() -> Ptr<_>))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00c2_a2b0, factories::create_grow_fade_modifier() -> Ptr<NiPSysGrowFadeModifier>),
    )
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(0x00c2_d690, factories::create_bound_update_modifier() -> Ptr<NiPSysBoundUpdateModifier>)).with(configure).run().assert_same();
    Diff::new(entry!(0x00c2_e4c0, factories::create_bomb_modifier() -> Ptr<NiPSysBombModifier>))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00c2_ef20, factories::create_age_death_modifier() -> Ptr<NiPSysAgeDeathModifier>),
    )
    .with(configure)
    .run()
    .assert_same();
}
