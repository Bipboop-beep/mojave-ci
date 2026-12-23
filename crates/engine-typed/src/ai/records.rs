//! Access to named record fields.

use engine_core::{entry, AbiFn, Engine, Ptr};

engine_core::layout! {
    struct CombatGroup: 0x15c {
        0x154 cCombatMusicState: i8,
    }
    struct CombatMovementRestrictions: 0x24 {
        0x0 bReset: bool,
        0x8 sRestrictedMoves: u16,
    }
    struct HighProcess: 0x46c {
        0x2b4 fPackageEvalTimer: f32,
        0x2c7 bSkippedUpdate: u8,
        0x2f0 pAnimSeq: Ptr,
        0x370 pDialogTarget: Ptr,
        0x39c iNumberGuardsPersuing: u32,
        0x41c pLastTarget: Ptr,
        0x420 bForceRotate: u8,
        0x440 fHighestRadiation: f32,
        0x450 fAvoidWaitTimer: f32,
    }
    struct LowProcess: 0xb4 {
        0x30 m_uFlags: u8,
        0x34 pItemBeingUsed: Ptr,
        0x44 pGenericLocation: Ptr,
        0xa4 fEssentialDownTimer: f32,
    }
    struct MagicCasterBase: 0x194 {
        0x18c pCurrentSpell: u32,
        0x190 pDesiredTarget: u32,
    }
    struct MagicTargetBase: 0x180 {
        0x17c pActiveEffectList: Ptr,
    }
    struct MiddleHighProcess: 0x25c {
        0x160 pCurrentSpell: Ptr,
        0x1b8 pActiveEffectList: Ptr,
        0x1bc pDesiredTarget: Ptr,
        0x234 fRadiationDelta: f32,
    }
    struct ModifierList: 0x10 {
        0x8 bZeroValuesAllowed: u8,
    }
    struct PlayerCharacter: 0xe50 {
        0x1f4 fTimeSinceLastAmmoRegenTick: f32,
        0x6ec pSelectedSpell: Ptr,
        0x734 iNumAdvance: u32,
        0x738 eskilladvance: u32,
        0x75c bChargen: u8,
        0x760 pOccupiedRegion: Ptr,
        0xd44 pPlayersTargetActor: Ptr,
        0xd64 pCombatGroup: Ptr,
        0xe28 fCounterAttackTimer: f32,
    }
    struct VirtualActorPathHandler: 0x20 {
        0x18 fDistanceTraveled: f32,
    }
}

// Typed from 004a7bd0
pub fn virtual_actor_path_handler_get_distance_traveled(e: &mut Engine, this: Ptr) -> f32 {
    engine_core::x87::x87_quiet(e.get(this.cast(), VirtualActorPathHandler::fDistanceTraveled))
}

// Typed from 008d7dc0
pub fn low_process_set_item_being_used(e: &mut Engine, this: Ptr, item: Ptr) {
    e.set(this.cast(), LowProcess::pItemBeingUsed, item);
}

// Typed from 008d7e60
pub fn get_low_process_m_u_flags(e: &mut Engine, this: Ptr, mask: u8) -> bool {
    e.get(this.cast(), LowProcess::m_uFlags) & mask != 0
}

// Typed from 008d7f00
pub fn low_process_set_essential_down_timer(e: &mut Engine, this: Ptr, value: f32) {
    e.set(
        this.cast(),
        LowProcess::fEssentialDownTimer,
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 008d8040
pub fn low_process_set_generic_location(e: &mut Engine, this: Ptr, location: Ptr) {
    e.set(this.cast(), LowProcess::pGenericLocation, location);
}

// Typed from 008d8100
pub fn middle_high_process_get_active_effect_list(e: &mut Engine, this: Ptr) -> Ptr {
    e.get(this.cast(), MiddleHighProcess::pActiveEffectList)
}

// Typed from 008d8120
pub fn middle_high_process_get_current_spell(e: &mut Engine, this: Ptr) -> Ptr {
    e.get(this.cast(), MiddleHighProcess::pCurrentSpell)
}

// Typed from 008d8140
pub fn middle_high_process_set_current_spell(e: &mut Engine, this: Ptr, spell: Ptr) {
    e.set(this.cast(), MiddleHighProcess::pCurrentSpell, spell);
}

// Typed from 008d8160
pub fn middle_high_process_get_desired_target(e: &mut Engine, this: Ptr) -> Ptr {
    e.get(this.cast(), MiddleHighProcess::pDesiredTarget)
}

// Typed from 008d8180
pub fn middle_high_process_set_desired_target(e: &mut Engine, this: Ptr, target: Ptr) {
    e.set(this.cast(), MiddleHighProcess::pDesiredTarget, target);
}

// Typed from 008d8c80
pub fn high_process_get_number_guards_arresting(e: &mut Engine, this: Ptr) -> u32 {
    e.get(this.cast(), HighProcess::iNumberGuardsPersuing)
}

// Typed from 008d9780
pub fn high_process_set_avoid_wait_timer(e: &mut Engine, this: Ptr, value: f32) {
    e.set(
        this.cast(),
        HighProcess::fAvoidWaitTimer,
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 008d97f0
pub fn high_process_set_force_rotate(e: &mut Engine, this: Ptr, value: u8) {
    e.set(this.cast(), HighProcess::bForceRotate, value);
}

// Typed from 008d9810
pub fn high_process_get_force_rotate(e: &mut Engine, this: Ptr) -> u8 {
    e.get(this.cast(), HighProcess::bForceRotate)
}

// Typed from 008d9830
pub fn high_process_get_last_head_track_target(e: &mut Engine, this: Ptr) -> Ptr {
    e.get(this.cast(), HighProcess::pLastTarget)
}

// Typed from 008d9850
pub fn high_process_clear_last_head_track_target(e: &mut Engine, this: Ptr) {
    e.set(this.cast(), HighProcess::pLastTarget, Ptr::NULL);
}

// Typed from 008d9870
pub fn high_process_clear_dialog_target(e: &mut Engine, this: Ptr) {
    e.set(this.cast(), HighProcess::pDialogTarget, Ptr::NULL);
}

// Typed from 008da180
pub fn get_high_process_f_package_eval_timer(e: &mut Engine, this: Ptr) -> f32 {
    e.get(this.cast(), HighProcess::fPackageEvalTimer)
}

// Typed from 008da250
pub fn high_process_get_anim_action_anim_seq(e: &mut Engine, this: Ptr) -> Ptr {
    e.get(this.cast(), HighProcess::pAnimSeq)
}

// Typed from 008f21a0
pub fn get_high_process_b_skipped_update(e: &mut Engine, this: Ptr) -> u8 {
    e.get(this.cast(), HighProcess::bSkippedUpdate)
}

// Typed from 00904430
pub fn get_high_process_f_highest_radiation(e: &mut Engine, this: Ptr) -> f32 {
    e.get(this.cast(), HighProcess::fHighestRadiation)
}

// Typed from 009145c0
pub fn middle_high_process_get_radiation_delta(e: &mut Engine, this: Ptr) -> f32 {
    engine_core::x87::x87_quiet(e.get(this.cast(), MiddleHighProcess::fRadiationDelta))
}

// Typed from 00937090
pub fn set_modifier_list_b_zero_values_allowed(e: &mut Engine, this: Ptr, value: u8) {
    e.set(this.cast(), ModifierList::bZeroValuesAllowed, value);
}

// Typed from 009396a0
pub fn get_player_character_p_players_target_actor(e: &mut Engine, this: Ptr) -> Ptr {
    e.get(this.cast(), PlayerCharacter::pPlayersTargetActor)
}

// Typed from 009396d0
pub fn get_player_character_p_combat_group(e: &mut Engine, this: Ptr) -> Ptr {
    e.get(this.cast(), PlayerCharacter::pCombatGroup)
}

// Typed from 009396f0
pub fn set_player_character_p_combat_group(e: &mut Engine, this: Ptr, group: Ptr) {
    e.set(this.cast(), PlayerCharacter::pCombatGroup, group);
}

// Typed from 00939710
pub fn get_magic_target_base_p_active_effect_list(e: &mut Engine, this: Ptr) -> Ptr {
    e.get(this.cast(), MagicTargetBase::pActiveEffectList)
}

// Typed from 00939730
pub fn set_player_character_i_num_advance(e: &mut Engine, this: Ptr, value: u32) {
    e.set(this.cast(), PlayerCharacter::iNumAdvance, value);
}

// Typed from 00939750
pub fn get_player_character_i_num_advance(e: &mut Engine, this: Ptr) -> u32 {
    e.get(this.cast(), PlayerCharacter::iNumAdvance)
}

// Typed from 00939770
pub fn set_player_character_eskilladvance(e: &mut Engine, this: Ptr, value: u32) {
    e.set(this.cast(), PlayerCharacter::eskilladvance, value);
}

// Typed from 00939790
pub fn get_player_character_eskilladvance(e: &mut Engine, this: Ptr) -> u32 {
    e.get(this.cast(), PlayerCharacter::eskilladvance)
}

// Typed from 00939800
pub fn set_magic_caster_base_p_current_spell(e: &mut Engine, this: Ptr, spell: u32) {
    e.set(this.cast(), MagicCasterBase::pCurrentSpell, spell);
}

// Typed from 00939820
pub fn get_magic_caster_base_p_desired_target(e: &mut Engine, this: Ptr) -> u32 {
    e.get(this.cast(), MagicCasterBase::pDesiredTarget)
}

// Typed from 00939840
pub fn set_magic_caster_base_p_desired_target(e: &mut Engine, this: Ptr, target: u32) {
    e.set(this.cast(), MagicCasterBase::pDesiredTarget, target);
}

// Typed from 0093a7a0
pub fn set_player_character_p_occupied_region(e: &mut Engine, this: Ptr, region: Ptr) {
    e.set(this.cast(), PlayerCharacter::pOccupiedRegion, region);
}

// Typed from 00944300
pub fn get_player_character_f_time_since_last_ammo_regen_tick(e: &mut Engine, this: Ptr) -> f32 {
    e.get(this.cast(), PlayerCharacter::fTimeSinceLastAmmoRegenTick)
}

// Typed from 00944380
pub fn set_player_character_f_counter_attack_timer(e: &mut Engine, this: Ptr, value: f32) {
    e.set(
        this.cast(),
        PlayerCharacter::fCounterAttackTimer,
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 0094c8c0
pub fn get_player_character_p_selected_spell(e: &mut Engine, this: Ptr) -> u32 {
    e.get(this.cast(), PlayerCharacter::pSelectedSpell).addr()
}

// Typed from 00950010
pub fn set_player_character_b_chargen(e: &mut Engine, this: Ptr, value: u8) {
    e.set(this.cast(), PlayerCharacter::bChargen, value);
}

// Typed from 00987800
pub fn get_combat_group_c_combat_music_state(e: &mut Engine, this: Ptr) -> i8 {
    e.get(this.cast(), CombatGroup::cCombatMusicState)
}

// Typed from 009cdde0
pub fn get_combat_movement_restrictions_s_restricted_moves(
    e: &mut Engine,
    this: Ptr,
    moves: u16,
) -> bool {
    e.get(this.cast(), CombatMovementRestrictions::sRestrictedMoves) & moves == 0
}

// Typed from 009cfc40
pub fn set_combat_movement_restrictions_b_reset(e: &mut Engine, this: Ptr, _unused_1: u32) {
    e.set(this.cast(), CombatMovementRestrictions::bReset, true);
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004a_7bd0, virtual_actor_path_handler_get_distance_traveled(Ptr) -> f32),
        entry!(0x008d_7dc0, low_process_set_item_being_used(Ptr, Ptr)),
        entry!(0x008d_7e60, get_low_process_m_u_flags(Ptr, u8) -> bool),
        entry!(0x008d_7f00, low_process_set_essential_down_timer(Ptr, f32)),
        entry!(0x008d_8040, low_process_set_generic_location(Ptr, Ptr)),
        entry!(0x008d_8100, middle_high_process_get_active_effect_list(Ptr) -> Ptr),
        entry!(0x008d_8120, middle_high_process_get_current_spell(Ptr) -> Ptr),
        entry!(0x008d_8140, middle_high_process_set_current_spell(Ptr, Ptr)),
        entry!(0x008d_8160, middle_high_process_get_desired_target(Ptr) -> Ptr),
        entry!(
            0x008d_8180,
            middle_high_process_set_desired_target(Ptr, Ptr)
        ),
        entry!(0x008d_8c80, high_process_get_number_guards_arresting(Ptr) -> u32),
        entry!(0x008d_9780, high_process_set_avoid_wait_timer(Ptr, f32)),
        entry!(0x008d_97f0, high_process_set_force_rotate(Ptr, u8)),
        entry!(0x008d_9810, high_process_get_force_rotate(Ptr) -> u8),
        entry!(0x008d_9830, high_process_get_last_head_track_target(Ptr) -> Ptr),
        entry!(0x008d_9850, high_process_clear_last_head_track_target(Ptr)),
        entry!(0x008d_9870, high_process_clear_dialog_target(Ptr)),
        entry!(0x008d_a180, get_high_process_f_package_eval_timer(Ptr) -> f32),
        entry!(0x008d_a250, high_process_get_anim_action_anim_seq(Ptr) -> Ptr),
        entry!(0x008f_21a0, get_high_process_b_skipped_update(Ptr) -> u8),
        entry!(0x0090_4430, get_high_process_f_highest_radiation(Ptr) -> f32),
        entry!(0x0091_45c0, middle_high_process_get_radiation_delta(Ptr) -> f32),
        entry!(
            0x0093_7090,
            set_modifier_list_b_zero_values_allowed(Ptr, u8)
        ),
        entry!(0x0093_96a0, get_player_character_p_players_target_actor(Ptr) -> Ptr),
        entry!(0x0093_96d0, get_player_character_p_combat_group(Ptr) -> Ptr),
        entry!(0x0093_96f0, set_player_character_p_combat_group(Ptr, Ptr)),
        entry!(0x0093_9710, get_magic_target_base_p_active_effect_list(Ptr) -> Ptr),
        entry!(0x0093_9730, set_player_character_i_num_advance(Ptr, u32)),
        entry!(0x0093_9750, get_player_character_i_num_advance(Ptr) -> u32),
        entry!(0x0093_9770, set_player_character_eskilladvance(Ptr, u32)),
        entry!(0x0093_9790, get_player_character_eskilladvance(Ptr) -> u32),
        entry!(0x0093_9800, set_magic_caster_base_p_current_spell(Ptr, u32)),
        entry!(0x0093_9820, get_magic_caster_base_p_desired_target(Ptr) -> u32),
        entry!(
            0x0093_9840,
            set_magic_caster_base_p_desired_target(Ptr, u32)
        ),
        entry!(
            0x0093_a7a0,
            set_player_character_p_occupied_region(Ptr, Ptr)
        ),
        entry!(0x0094_4300, get_player_character_f_time_since_last_ammo_regen_tick(Ptr) -> f32),
        entry!(
            0x0094_4380,
            set_player_character_f_counter_attack_timer(Ptr, f32)
        ),
        entry!(0x0094_c8c0, get_player_character_p_selected_spell(Ptr) -> u32),
        entry!(0x0095_0010, set_player_character_b_chargen(Ptr, u8)),
        entry!(0x0098_7800, get_combat_group_c_combat_music_state(Ptr) -> i8),
        entry!(0x009c_dde0, get_combat_movement_restrictions_s_restricted_moves(Ptr, u16) -> bool),
        entry!(
            0x009c_fc40,
            set_combat_movement_restrictions_b_reset(Ptr, u32)
        ),
    ]
}
