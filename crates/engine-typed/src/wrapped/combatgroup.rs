use engine_core::prelude::*;
use engine_core::x87::x87_step;

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `CombatGroup` (Xbox PDB), 0x15c bytes, every scalar field the
    /// constructor sets. Embedded `CombatTimer`s, `BGSWorldLocation`s and
    /// `BSSimpleArray`s are addressed with the offset constants of
    /// `impl CombatGroup`.
    pub struct CombatGroup: 0x15c {
        /// `iGroupNum` (Xbox PDB).
        0x00 iGroupNum: u32,
        /// `iGroupID` (Xbox PDB).
        0x04 iGroupID: u32,
        /// `pGroupStrategy` (Xbox PDB): `CombatGroupStrategy*`.
        0x28 pGroupStrategy: Ptr,
        /// `bStrategyForced` (Xbox PDB).
        0x2c bStrategyForced: bool,
        /// `iLastGroupStrategyChosenIndex` (Xbox PDB).
        0x40 iLastGroupStrategyChosenIndex: u32,
        /// `fLastGroupStrategyChosenTimeStamp` (Xbox PDB).
        0x44 fLastGroupStrategyChosenTimeStamp: f32,
        /// `fMemberCombatStrength` (Xbox PDB).
        0xc0 fMemberCombatStrength: f32,
        /// `fAverageMemberDamagePerSecond` (Xbox PDB).
        0xc4 fAverageMemberDamagePerSecond: f32,
        /// `fTargetCombatStrength` (Xbox PDB).
        0xc8 fTargetCombatStrength: f32,
        /// `fAverageTargetCombatStrength` (Xbox PDB).
        0xcc fAverageTargetCombatStrength: f32,
        /// `iSearchCount` (Xbox PDB).
        0xd0 iSearchCount: u32,
        /// `spPathingLOSGridMap` (Xbox PDB): an `NiPointer`.
        0xd4 spPathingLOSGridMap: Ptr,
        /// `fSearchStartedTimeStamp` (Xbox PDB).
        0xe8 fSearchStartedTimeStamp: f32,
        /// `pSearchingMember` (Xbox PDB): `Actor*`.
        0xec pSearchingMember: Ptr,
        /// `fSearchRadius` (Xbox PDB).
        0x10c fSearchRadius: f32,
        /// `spSearchDebugGeometry` (Xbox PDB): `NiPointer<NiNode>`.
        0x130 spSearchDebugGeometry: Ptr,
        /// `bUpdateSearchDebugGeometry` (Xbox PDB).
        0x134 bUpdateSearchDebugGeometry: bool,
        /// `iInitializedMemberCount` (Xbox PDB).
        0x148 iInitializedMemberCount: u32,
        /// `iFleeingMemberCount` (Xbox PDB).
        0x14c iFleeingMemberCount: u32,
        /// `iNonFleeingMemberCount` (Xbox PDB).
        0x150 iNonFleeingMemberCount: u32,
        /// `cCombatMusicState` (Xbox PDB); -1 until the music timer decides.
        0x154 cCombatMusicState: i8,
        /// `spDebugGeometry` (Xbox PDB): `NiPointer<NiNode>`.
        0x158 spDebugGeometry: Ptr,
    }
}

layout! {
    /// `CombatTarget` (Xbox PDB), 0x68 bytes on both builds. The four
    /// `BGSWorldLocation`s (0x10 bytes each) are at +0x08, +0x18, +0x28 and
    /// +0x38; see the `*_LOCATION` constants.
    pub struct CombatTarget: 0x68 {
        /// `pActor` (Xbox PDB): `Actor*`.
        0x00 pActor: Ptr,
        /// `iDetectionLevel` (Xbox PDB).
        0x04 iDetectionLevel: i32,
        /// `sLastSearchNoticed` (Xbox PDB).
        0x48 sLastSearchNoticed: u16,
        /// `sAttackerCount` (Xbox PDB).
        0x4a sAttackerCount: u16,
        /// `fLastSeenTimeStamp` (Xbox PDB): a `CombatTimeStamp`.
        0x4c fLastSeenTimeStamp: f32,
        /// `fLastDetectedTimeStamp` (Xbox PDB).
        0x50 fLastDetectedTimeStamp: f32,
        /// `fDetectionLevelUpdateTimeStamp` (Xbox PDB).
        0x54 fDetectionLevelUpdateTimeStamp: f32,
        /// `fLastNoticedTimeStamp` (Xbox PDB).
        0x58 fLastNoticedTimeStamp: f32,
        /// `fDetectionEventTimeStamp` (Xbox PDB).
        0x5c fDetectionEventTimeStamp: f32,
        /// `fLastAttackedMemberTimeStamp` (Xbox PDB).
        0x60 fLastAttackedMemberTimeStamp: f32,
        /// `cMemberLOSCount` (Xbox PDB).
        0x64 cMemberLOSCount: u8,
        /// `cMember360LOSCount` (Xbox PDB).
        0x65 cMember360LOSCount: u8,
    }
}
/// Setting holding the "only targets in the actor's cell" flag (`bool`).
const SAME_CELL_SETTING: u32 = 0x011f_1840;
/// `FLT_MAX` (`-FLT_MAX` is its negation).
const MAX_FLOAT: u32 = 0x0108_d540;
/// `0.0` as a `double`.
const ZERO_DOUBLE: u32 = 0x0101_2060;

fn time_stamp(e: &mut Engine, stamp: Ptr) -> f32 {
    typed_call!(
        crate::pathing::FAMILY,
        0x006a_7f50,
        crate::pathing::search::first_float(e, crate::word_as(stamp))
    )
    .into_ret()
    .f32()
}

/// Reads the byte a `bool` setting accessor points at.
fn bool_setting(e: &mut Engine, setting: u32) -> bool {
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.u8(value) != 0
}

// Typed from 00986c60
/// The member of the target list this actor should fight, by score, or the one it noticed last when it detects none.
pub fn fn_00986c60(e: &mut Engine, this: Ptr<CombatGroup>, actor: Ptr) -> Ptr {
    if typed_call!(
        crate::scene::FAMILY,
        0x0076_b610,
        crate::scene::helpers::word_8_is_zero(
            e,
            crate::word_as(this.byte_add(CombatGroup::TARGET_ARRAY))
        )
    )
    .into_ret()
    .bool()
    {
        return Ptr::NULL;
    }
    // The seam after the empty test (`0x986C79`, ADR-0016): JIP LN NVSE's SetCombatTarget hook,
    // asked with the actor; an answer is the target returned (one a script forced the actor to
    // fight, while they are in combat). While the hook has no user: one load.
    if e.hook_users(engine_core::extend::Hook::SetCombatTarget) != 0 {
        if let Some(target) = e.site(0x0098_6c79, &[actor.addr()]) {
            return Ptr::new(target);
        }
    }
    // The game's locals, in one block: +0x00 the fallback time stamp,
    // +0x04 the stamp from the detection call, +0x08 its level, +0x0c / +0x0d
    // its two flags, +0x10 the actor's location, +0x20 the target's
    // location, +0x30 a stamp temporary, +0x34 the age buffer, +0x38 the
    // `008b06d0` output.
    e.with_stack(0x40, |e, frame| choose_target(e, this, actor, frame))
}

fn choose_target(e: &mut Engine, this: Ptr<CombatGroup>, actor: Ptr, frame: Ptr) -> Ptr {
    let fallback_stamp = frame;
    let detected_stamp = frame.byte_add(0x04);
    let detected_level = frame.byte_add(0x08);
    let first_flag = frame.byte_add(0x0c);
    let second_flag = frame.byte_add(0x0d);
    let actor_location = frame.byte_add(0x10);
    let target_location = frame.byte_add(0x20);
    let stamp_temporary = frame.byte_add(0x30);
    let age_buffer = frame.byte_add(0x34);
    let attack_output = frame.byte_add(0x38);

    let mut best_score = -e.global::<f32>(MAX_FLOAT);
    let lowest = -e.global::<f32>(MAX_FLOAT);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5de0,
        crate::cell_refs::methods::extradataobjects_construct(
            e,
            crate::word_as(fallback_stamp),
            crate::word_as(lowest)
        )
    );
    let mut best_actor = Ptr::NULL;
    let mut best_by_stamp = Ptr::NULL;
    let mut last_examined = Ptr::NULL;
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5650,
        crate::cell_refs::operations::tes_object_refr_get_world_location(
            e,
            crate::word_as(actor),
            crate::word_as(actor_location)
        )
    );
    let process = e.vcall(actor.addr(), 0x428, &args![]).u32();
    if process == 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x0098_69a0,
            crate::ai::combat_roster::remove_member(e, crate::word_as(this), crate::word_as(actor))
        );
        return Ptr::NULL;
    }
    let current_target = typed_call!(
        crate::magic::FAMILY,
        0x0040_30b0,
        crate::magic::alchemy_item::addiction_item(e, crate::word_as(process))
    )
    .into_ret()
    .u32();
    let process_part = typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(process))
    )
    .addr();
    let view = typed_call!(
        crate::ai::FAMILY,
        0x0098_0070,
        crate::ai::fields::combatcontroller_read_u32_at_f4(e, crate::word_as(process))
    )
    .into_ret()
    .u32();
    let view_angle = typed_call!(
        crate::sky::FAMILY,
        0x0063_9aa0,
        crate::sky::precipitation::float_at_48(e, crate::word_as(view))
    )
    .into_ret()
    .f32();
    let cell = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7d90,
        crate::cell_refs::refr_ownership::cell_encounter_zone(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    let uses_melee = typed_call!(
        crate::ai::FAMILY,
        0x009a_9630,
        crate::ai::combat_utilities::sectors::combat_utilities_is_actor_using_melee(
            e,
            crate::word_as(actor)
        )
    )
    .into_ret()
    .u8();
    let count = typed_call!(
        crate::scripts::FAMILY,
        0x005a_4320,
        crate::scripts::conditions_p2::fn_005a4320(e, crate::word_as(this))
    )
    .into_ret()
    .u32();

    let mut index = 0;
    while index < count {
        let entry = typed_call!(
            crate::ai::FAMILY,
            0x0098_71c0,
            crate::ai::combat_roster::target_at(e, crate::word_as(this), crate::word_as(index))
        )
        .into_ret()
        .ptr::<CombatTarget>();
        index += 1;
        let target = e.get(entry, CombatTarget::pActor);

        if f64::from(view_angle) > e.global::<f64>(ZERO_DOUBLE) {
            let radians = (x87_step(f64::from(view_angle)) * e.global::<f64>(0x0102_3128)).single();
            let full_circle: f32 = e.global(0x0101_ff50);
            let position = e.vcall(target.addr(), 0x1f4, &args![]).u32();
            if !typed_call!(
                crate::ai::FAMILY,
                0x009a_6d70,
                crate::ai::combat_utilities::facing::is_target_within_firing_arc(
                    e,
                    crate::word_as(actor),
                    crate::word_as(position),
                    crate::word_as(radians),
                    crate::word_as(full_circle)
                )
            )
            .into_ret()
            .bool()
            {
                continue;
            }
        }
        if bool_setting(e, SAME_CELL_SETTING) {
            let target_cell = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_7d90,
                crate::cell_refs::refr_ownership::cell_encounter_zone(e, crate::word_as(target))
            )
            .into_ret()
            .u32();
            if cell != target_cell {
                continue;
            }
        }
        if typed_call!(
            crate::ai::FAMILY,
            0x0056_6950,
            crate::ai::movement::is_player_teammate(e, crate::word_as(actor))
        )
        .into_ret()
        .bool()
        {
            e.mem.set_u32(attack_output.addr(), 0);
            let wanted = typed_call!(
                crate::ai::FAMILY,
                0x008b_06d0,
                crate::ai::actor_reactions::should_attack_actor(
                    e,
                    crate::word_as(actor),
                    crate::word_as(target),
                    crate::word_as(0u32),
                    crate::word_as(attack_output),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .bool();
            if !wanted {
                continue;
            }
        }

        e.mem.set_u8(second_flag.addr(), 0);
        e.mem.set_i32(detected_level.addr(), 0);
        e.mem.set_u8(first_flag.addr(), 0);
        typed_call!(
            crate::forms::FAMILY,
            0x0043_00a0,
            crate::forms::lifecycle::initialize(e, crate::word_as(detected_stamp))
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0098_87b0,
            crate::ai::run_00988750::fn_009887b0(
                e,
                crate::word_as(this),
                crate::word_as(actor),
                crate::word_as(target),
                crate::word_as(detected_level),
                crate::word_as(detected_stamp),
                crate::word_as(first_flag),
                crate::word_as(second_flag)
            )
        );
        if e.mem.i32(detected_level.addr()) < 0
            && target.addr() == current_target
            && typed_call!(
                crate::ai::FAMILY,
                0x0097_ee90,
                crate::ai::run_0097ee60::fn_0097ee90(e, crate::word_as(process_part))
            )
            .into_ret()
            .bool()
        {
            e.mem.set_i32(detected_level.addr(), 1);
        }

        if e.mem.i32(detected_level.addr()) > 0 {
            let mut score = 0.0f32;
            if count > 1 {
                let is_current = target.addr() == current_target;
                if e.mem.u8(second_flag.addr()) != 0 {
                    score = (x87_step(f64::from(score)) + f64::from(e.global::<f32>(0x011a_4d78)))
                        .single();
                }
                if e.mem.u8(first_flag.addr()) != 0 {
                    score = (x87_step(f64::from(score)) + f64::from(e.global::<f32>(0x011a_4d74)))
                        .single();
                }
                if is_current {
                    score = (x87_step(f64::from(score)) + f64::from(e.global::<f32>(0x011a_4d70)))
                        .single();
                    if e.mem.u8(second_flag.addr()) == 0 {
                        let part = typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0058_6150,
                            crate::cell_refs::records::get_tes_world_space_p_music_type(
                                e,
                                crate::word_as(process)
                            )
                        )
                        .addr();
                        let stamp = typed_call!(
                            crate::ai::FAMILY,
                            0x0097_fb00,
                            crate::ai::lifecycle::combatcontroller_initialize_field_98(
                                e,
                                crate::word_as(part),
                                crate::word_as(age_buffer)
                            )
                        )
                        .addr();
                        let age = typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0043_5e00,
                            crate::cell_refs::reference_updates::extradataobjects_query(
                                e,
                                crate::word_as(stamp)
                            )
                        )
                        .into_ret()
                        .f32();
                        let window: f32 = e.global(0x011a_4d6c);
                        if age < window {
                            score = (x87_step(f64::from(score))
                                + f64::from(e.global::<f32>(0x011a_4d78)))
                            .single();
                        }
                    }
                }
                let target_uses_melee = typed_call!(
                    crate::ai::FAMILY,
                    0x009a_9630,
                    crate::ai::combat_utilities::sectors::combat_utilities_is_actor_using_melee(
                        e,
                        crate::word_as(target)
                    )
                )
                .into_ret()
                .u8();
                if uses_melee == target_uses_melee {
                    score = (x87_step(f64::from(score)) + f64::from(e.global::<f32>(0x011a_4d68)))
                        .single();
                }
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5650,
                    crate::cell_refs::operations::tes_object_refr_get_world_location(
                        e,
                        crate::word_as(target),
                        crate::word_as(target_location)
                    )
                );
                let target_space = typed_call!(
                    leaf::FAMILY,
                    0x0084_e3a0,
                    leaf::word_at_c(e, target_location)
                );
                let actor_space = typed_call!(
                    leaf::FAMILY,
                    0x0084_e3a0,
                    leaf::word_at_c(e, actor_location)
                );
                let other_space = target_space != actor_space;
                let distance = if other_space {
                    if is_current {
                        0.0
                    } else {
                        let far: f32 = e.global(0x011a_4d64);
                        (x87_step(f64::from(far)) * f64::from(far)).single()
                    }
                } else {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0052_7a40,
                        crate::forms::forms_016::bgs_world_location_get_distance_squared(
                            e,
                            crate::word_as(actor_location),
                            crate::word_as(target_location)
                        )
                    )
                    .into_ret()
                    .f32()
                };
                let cap: f32 = e.global(0x0108_d660);
                let distance = typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_ebd0,
                    crate::draw_f::helpers::float_min(
                        e,
                        crate::word_as(cap),
                        crate::word_as(distance)
                    )
                )
                .into_ret()
                .f32();
                let divisor: f64 = e.global(0x0108_d658);
                let weight: f32 = e.global(0x011a_4d60);
                score = ((x87_step(1.0) - x87_step(f64::from(distance)) / divisor)
                    * f64::from(weight)
                    + f64::from(score))
                .single();
                let current_attackers = is_current as u16;
                if e.get(entry, CombatTarget::sAttackerCount) > current_attackers {
                    score = (x87_step(f64::from(score)) + f64::from(e.global::<f32>(0x011f_18b0)))
                        .single();
                }
                if typed_call!(
                    crate::ai::FAMILY,
                    0x0098_71e0,
                    crate::ai::combat_procedures::combatgroup_get_f_detection_event_time_stamp(
                        e,
                        crate::word_as(process_part)
                    )
                )
                .into_ret()
                .bool()
                    || other_space
                {
                    let reach: f32 = e.global(0x0103_2adc);
                    if typed_call!(
                        crate::ai::FAMILY,
                        0x009a_0f40,
                        crate::ai::combat_behavior::combat_state_is_location_unreachable(
                            e,
                            crate::word_as(process_part),
                            crate::word_as(target_location),
                            crate::word_as(reach)
                        )
                    )
                    .into_ret()
                    .bool()
                    {
                        score = (x87_step(f64::from(score))
                            - f64::from(e.global::<f32>(0x011a_4d5c)))
                        .single();
                    }
                }
                if other_space && !typed_call!(crate::ai::FAMILY, 0x009a_96f0, crate::ai::combat_utilities::sectors::combat_utilities_can_actor_exist_in_space(e, crate::word_as(actor), crate::word_as(target_location))).into_ret().bool() {
                    score = (x87_step(f64::from(score)) - f64::from(e.global::<f32>(0x011a_4d58))).single();
                }
                if e.vcall(target.addr(), 0x22c, &args![0u32]).bool()
                    || e.vcall(target.addr(), 0x230, &args![]).bool()
                {
                    score = (x87_step(f64::from(score)) - f64::from(e.global::<f32>(0x011a_4d54)))
                        .single();
                }
                if typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008a_6650,
                    crate::ai_queries::queries::is_fleeing(
                        e,
                        crate::word_as(target),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .bool()
                {
                    score = (x87_step(f64::from(score)) - f64::from(e.global::<f32>(0x011a_4d50)))
                        .single();
                }
            }
            if best_score < score {
                best_score = score;
                best_actor = target;
            }
        } else {
            let noticed = time_stamp(e, entry.byte_add(CombatTarget::fLastNoticedTimeStamp.off));
            let past = (x87_step(f64::from(noticed)) - e.global::<f64>(0x0101_db88)).single();
            let current = time_stamp(e, detected_stamp);
            let newer = typed_call!(
                crate::draw_f::FAMILY,
                0x0040_4010,
                crate::draw_f::helpers::float_max(e, crate::word_as(past), crate::word_as(current))
            )
            .into_ret()
            .f32();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_5de0,
                crate::cell_refs::methods::extradataobjects_construct(
                    e,
                    crate::word_as(stamp_temporary),
                    crate::word_as(newer)
                )
            );
            let newer = e.mem.u32(stamp_temporary.addr());
            e.mem.set_u32(detected_stamp.addr(), newer);
            let candidate = time_stamp(e, detected_stamp);
            if time_stamp(e, fallback_stamp) < candidate {
                best_by_stamp = target;
                let value = e.mem.u32(detected_stamp.addr());
                e.mem.set_u32(fallback_stamp.addr(), value);
            }
        }
        last_examined = target;
    }
    if best_actor.is_null() {
        best_actor = best_by_stamp;
    }
    if best_actor.is_null() {
        best_actor = last_examined;
    }
    best_actor
}

impl CombatGroup {
    /// `TargetArray` (`BSSimpleArray<CombatTarget, 1024>`).
    pub const TARGET_ARRAY: u32 = 0x08;
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x0098_6c60,
        fn_00986c60(Ptr<CombatGroup>, Ptr) -> Ptr
    )]
}
