use super::check_object;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::ai::{records, AI};

#[test]
fn object_from_004a7bd0() {
    check_object(Diff::new(entry!(0x004a_7bd0, records::virtual_actor_path_handler_get_distance_traveled(Ptr) -> f32)).family(&AI), 1, 0, 0x18, true);
    check_object(
        Diff::new(entry!(
            0x008d_7dc0,
            records::low_process_set_item_being_used(Ptr, Ptr)
        ))
        .family(&AI),
        2,
        0,
        0x34,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_7e60, records::get_low_process_m_u_flags(Ptr, u8) -> bool))
            .family(&AI),
        2,
        0,
        0x30,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_7f00,
            records::low_process_set_essential_down_timer(Ptr, f32)
        ))
        .family(&AI),
        2,
        0,
        0xa4,
        true,
    );
    check_object(
        Diff::new(entry!(
            0x008d_8040,
            records::low_process_set_generic_location(Ptr, Ptr)
        ))
        .family(&AI),
        2,
        0,
        0x44,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x008d_8100, records::middle_high_process_get_active_effect_list(Ptr) -> Ptr),
        )
        .family(&AI),
        1,
        0,
        0x1b8,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_8120, records::middle_high_process_get_current_spell(Ptr) -> Ptr))
            .family(&AI),
        1,
        0,
        0x160,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_8140,
            records::middle_high_process_set_current_spell(Ptr, Ptr)
        ))
        .family(&AI),
        2,
        0,
        0x160,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_8160, records::middle_high_process_get_desired_target(Ptr) -> Ptr))
            .family(&AI),
        1,
        0,
        0x1bc,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_8180,
            records::middle_high_process_set_desired_target(Ptr, Ptr)
        ))
        .family(&AI),
        2,
        0,
        0x1bc,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x008d_8c80, records::high_process_get_number_guards_arresting(Ptr) -> u32),
        )
        .family(&AI),
        1,
        0,
        0x39c,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_9780,
            records::high_process_set_avoid_wait_timer(Ptr, f32)
        ))
        .family(&AI),
        2,
        0,
        0x450,
        true,
    );
    check_object(
        Diff::new(entry!(
            0x008d_97f0,
            records::high_process_set_force_rotate(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0x420,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_9810, records::high_process_get_force_rotate(Ptr) -> u8))
            .family(&AI),
        1,
        0,
        0x420,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x008d_9830, records::high_process_get_last_head_track_target(Ptr) -> Ptr),
        )
        .family(&AI),
        1,
        0,
        0x41c,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_9850,
            records::high_process_clear_last_head_track_target(Ptr)
        ))
        .family(&AI),
        1,
        0,
        0x41c,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_9870,
            records::high_process_clear_dialog_target(Ptr)
        ))
        .family(&AI),
        1,
        0,
        0x370,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_a180, records::get_high_process_f_package_eval_timer(Ptr) -> f32))
            .family(&AI),
        1,
        0,
        0x2b4,
        true,
    );
    check_object(
        Diff::new(entry!(0x008d_a250, records::high_process_get_anim_action_anim_seq(Ptr) -> Ptr))
            .family(&AI),
        1,
        0,
        0x2f0,
        false,
    );
    check_object(
        Diff::new(entry!(0x008f_21a0, records::get_high_process_b_skipped_update(Ptr) -> u8))
            .family(&AI),
        1,
        0,
        0x2c7,
        false,
    );
    check_object(
        Diff::new(entry!(0x0090_4430, records::get_high_process_f_highest_radiation(Ptr) -> f32))
            .family(&AI),
        1,
        0,
        0x440,
        true,
    );
    check_object(
        Diff::new(
            entry!(0x0091_45c0, records::middle_high_process_get_radiation_delta(Ptr) -> f32),
        )
        .family(&AI),
        1,
        0,
        0x234,
        true,
    );
    check_object(
        Diff::new(entry!(
            0x0093_7090,
            records::set_modifier_list_b_zero_values_allowed(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        8,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x0093_96a0, records::get_player_character_p_players_target_actor(Ptr) -> Ptr),
        )
        .family(&AI),
        1,
        0,
        0xd44,
        false,
    );
}

#[test]
fn object_from_009396d0() {
    check_object(
        Diff::new(entry!(0x0093_96d0, records::get_player_character_p_combat_group(Ptr) -> Ptr))
            .family(&AI),
        1,
        0,
        0xd64,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0093_96f0,
            records::set_player_character_p_combat_group(Ptr, Ptr)
        ))
        .family(&AI),
        2,
        0,
        0xd64,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x0093_9710, records::get_magic_target_base_p_active_effect_list(Ptr) -> Ptr),
        )
        .family(&AI),
        1,
        0,
        0x17c,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0093_9730,
            records::set_player_character_i_num_advance(Ptr, u32)
        ))
        .family(&AI),
        2,
        0,
        0x734,
        false,
    );
    check_object(
        Diff::new(entry!(0x0093_9750, records::get_player_character_i_num_advance(Ptr) -> u32))
            .family(&AI),
        1,
        0,
        0x734,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0093_9770,
            records::set_player_character_eskilladvance(Ptr, u32)
        ))
        .family(&AI),
        2,
        0,
        0x738,
        false,
    );
    check_object(
        Diff::new(entry!(0x0093_9790, records::get_player_character_eskilladvance(Ptr) -> u32))
            .family(&AI),
        1,
        0,
        0x738,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0093_9800,
            records::set_magic_caster_base_p_current_spell(Ptr, u32)
        ))
        .family(&AI),
        2,
        0,
        0x18c,
        false,
    );
    check_object(
        Diff::new(entry!(0x0093_9820, records::get_magic_caster_base_p_desired_target(Ptr) -> u32))
            .family(&AI),
        1,
        0,
        0x190,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0093_9840,
            records::set_magic_caster_base_p_desired_target(Ptr, u32)
        ))
        .family(&AI),
        2,
        0,
        0x190,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0093_a7a0,
            records::set_player_character_p_occupied_region(Ptr, Ptr)
        ))
        .family(&AI),
        2,
        0,
        0x760,
        false,
    );
    check_object(Diff::new(entry!(0x0094_4300, records::get_player_character_f_time_since_last_ammo_regen_tick(Ptr) -> f32)).family(&AI), 1, 0, 0x1f4, true);
    check_object(
        Diff::new(entry!(
            0x0094_4380,
            records::set_player_character_f_counter_attack_timer(Ptr, f32)
        ))
        .family(&AI),
        2,
        0,
        0xe28,
        true,
    );
    check_object(
        Diff::new(entry!(0x0094_c8c0, records::get_player_character_p_selected_spell(Ptr) -> u32))
            .family(&AI),
        1,
        0,
        0x6ec,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0095_0010,
            records::set_player_character_b_chargen(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0x75c,
        false,
    );
    check_object(
        Diff::new(entry!(0x0098_7800, records::get_combat_group_c_combat_music_state(Ptr) -> i8))
            .family(&AI),
        1,
        0,
        0x154,
        false,
    );
    check_object(Diff::new(entry!(0x009c_dde0, records::get_combat_movement_restrictions_s_restricted_moves(Ptr, u16) -> bool)).family(&AI), 2, 0, 8, false);
    check_object(
        Diff::new(entry!(
            0x009c_fc40,
            records::set_combat_movement_restrictions_b_reset(Ptr, u32)
        ))
        .family(&AI),
        2,
        0,
        0,
        false,
    );
}
