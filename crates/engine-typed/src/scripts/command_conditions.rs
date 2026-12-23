//! Script commands paired with condition functions. A command may use the
//! player's reference, the calling object or a parsed argument as the subject.
use super::{commands, script_args::ScriptArgs};
use engine_core::{entry, typed_call, AbiFn, Engine, Ptr};

// Typed from 005b4b20
pub fn command_get_distance(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_bfa0,
        super::conditions::script_get_distance_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005b4b80
pub fn command_get_in_zone(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_c010,
        super::conditions::script_get_in_zone_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005bd880
pub fn command_has_loaded3_d(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_c4c0,
        super::conditions::fn_0059c4c0(e, a.this_obj, 0u32, 0u32, a.result)
    )
}

// Typed from 005bd8a0
pub fn command_get_actor_value(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_c4f0,
        super::conditions::fn_0059c4f0(e, a.this_obj, argument, 0u32, a.result)
    )
}

// Typed from 005bd900
pub fn command_get_permanent_actor_value(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_c680,
        super::conditions::fn_0059c680(e, a.this_obj, argument, 0u32, a.result)
    )
}

// Typed from 005be6a0
pub fn command_get_fatigue_percentage(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_c760,
        super::conditions::script_get_fatigue_percentage_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005be6c0
pub fn command_get_health_percentage(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_c7e0,
        super::conditions::script_get_health_percentage_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005be6e0
pub fn command_get_base_actor_value(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_c5d0,
        super::conditions::script_get_base_actor_value_condition_function(
            e, a.this_obj, argument, 0u32, a.result
        )
    )
}

// Typed from 005be740
pub fn command_get_causeof_death(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_3d30,
        super::conditions_p2::script_get_causeof_death_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005be830
pub fn command_get_killing_blow_limb(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_3e10,
        super::conditions_p2::script_get_killing_blow_limb_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005be850
pub fn command_has_friend_disposition(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_3e90,
        super::conditions_p2::fn_005a3e90(e, a.this_obj, 0u32, 0u32, a.result)
    )
}

// Typed from 005c1b60
pub fn command_get_scale(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_c930,
        super::conditions::script_get_scale_condition_function(e, a.this_obj, 0u32, 0u32, a.result)
    )
}

// Typed from 005c1ce0
pub fn command_get_line_of_sight(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_c990,
        super::conditions::script_get_los_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005c48c0
pub fn command_get_disabled(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_cf50,
        super::conditions::script_get_disabled_condition_function(
            e,
            a.this_obj,
            Ptr::new(a.event_list),
            0u32,
            a.result
        )
    )
}

// Typed from 005c48e0
pub fn command_get_locked(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_d010,
        super::conditions::script_get_locked_condition_function(
            e,
            a.this_obj,
            a.event_list,
            0u32,
            a.result
        )
    )
}

// Typed from 005c4900
pub fn command_get_lock_level(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_d100,
        super::conditions::script_get_lock_level_condition_function(
            e,
            a.this_obj,
            a.event_list,
            0u32,
            a.result
        )
    )
}

// Typed from 005c4920
pub fn command_get_is_lock_broken(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_d1d0,
        super::conditions::script_get_is_lock_broken_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005c4a10
pub fn command_get_is_voice_type(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_f450,
        super::conditions::script_get_is_voice_type_condition_function(
            e, a.this_obj, argument, 0u32, a.result
        )
    )
}

// Typed from 005c6800
pub fn command_get_vampire(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_d2a0,
        super::conditions::script_get_vampire_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005c6820
pub fn command_get_clothing_value(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_d320,
        super::conditions::script_get_clothing_value_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005c6840
pub fn command_same_faction(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_d400,
        super::conditions::script_same_faction_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005c68a0
pub fn command_same_race(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_d540,
        super::conditions::script_same_race_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005c6900
pub fn command_same_sex(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_d610,
        super::conditions::script_same_sex_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005c6960
pub fn command_same_faction_as_pc(e: &mut Engine, a: ScriptArgs) -> bool {
    let player = commands::player(e);
    typed_call!(
        super::FAMILY,
        0x0059_d400,
        super::conditions::script_same_faction_condition_function(
            e, a.this_obj, player, 0u32, a.result
        )
    )
}

// Typed from 005c6990
pub fn command_same_race_as_pc(e: &mut Engine, a: ScriptArgs) -> bool {
    let player = commands::player(e);
    typed_call!(
        super::FAMILY,
        0x0059_d540,
        super::conditions::script_same_race_condition_function(
            e, a.this_obj, player, 0u32, a.result
        )
    )
}

// Typed from 005c69c0
pub fn command_same_sex_as_pc(e: &mut Engine, a: ScriptArgs) -> bool {
    let player = commands::player(e);
    typed_call!(
        super::FAMILY,
        0x0059_d610,
        super::conditions::script_same_sex_condition_function(
            e, a.this_obj, player, 0u32, a.result
        )
    )
}

// Typed from 005c69f0
pub fn command_get_detected(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_d6e0,
        super::conditions::script_get_detected_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005c6a50
pub fn command_get_dead(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_d840,
        super::conditions::script_get_dead_condition_function(e, a.this_obj, 0u32, 0u32, a.result)
    )
}

// Typed from 005c6a70
pub fn command_get_item_count(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_d8e0,
        super::conditions::script_get_item_count_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005c6d90
pub fn command_get_equipped(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_da90,
        super::conditions::script_get_equipped_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005c6df0
pub fn command_get_gold(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_dbe0,
        super::conditions::script_get_gold_condition_function(e, a.this_obj, 0u32, 0u32, a.result)
    )
}

// Typed from 005c6e10
pub fn command_get_sleeping(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_dc90,
        super::conditions::script_get_sleeping_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005c6e30
pub fn command_get_sitting(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_dd90,
        super::conditions::script_get_sitting_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005c6e50
pub fn command_get_furniture_marker_id(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_de90,
        super::conditions::script_get_furniture_marker_id_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005c6e70
pub fn command_is_current_furniture_ref(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_df40,
        super::conditions::script_is_current_furniture_ref_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005c6ed0
pub fn command_is_current_furniture_obj(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_dfe0,
        super::conditions::script_is_current_furniture_obj_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005c6f30
pub fn command_get_talked_to_pc(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_e0f0,
        super::conditions::script_get_talked_to_pc_condition_function(
            e,
            a.this_obj,
            Ptr::NULL,
            0u32,
            a.result
        )
    )
}

// Typed from 005c6fb0
pub fn command_get_quest_running(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_e320,
        super::conditions::script_get_quest_running_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005c7010
pub fn command_get_quest_completed(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_e390,
        super::conditions::script_get_quest_completed_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005c7070
pub fn command_get_stage(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_e420,
        super::conditions::script_get_stage_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005c7350
pub fn command_get_alarmed(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_e650,
        super::conditions::script_get_alarmed_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005c7370
pub fn command_is_pleasant(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_e700,
        super::conditions::script_get_is_pleasant_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005c7390
pub fn command_is_cloudy(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_e7f0,
        super::conditions::script_get_is_cloudy_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005c73b0
pub fn command_is_raining(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_e8e0,
        super::conditions::script_get_is_raining_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005c73d0
pub fn command_is_snowing(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_ea10,
        super::conditions::script_get_is_snowing_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005c73f0
pub fn command_get_wind_speed(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_1880,
        super::conditions::script_get_wind_speed_condition_function(
            e,
            a.this_obj.addr(),
            0u32,
            0u32,
            a.result
        )
    )
}

// Typed from 005c7410
pub fn command_get_current_weather_percent(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_eb60,
        super::conditions::script_get_weather_percent_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005c7430
pub fn command_get_is_current_weather(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_ebb0,
        super::conditions::script_get_is_current_weather_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005c7490
pub fn command_get_attacked(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_ec30,
        super::conditions::script_get_attacked_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005c74b0
pub fn command_get_is_creature(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_ecc0,
        super::conditions::script_get_is_creature_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005c74d0
pub fn command_get_should_attack(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_ed30,
        super::conditions::script_get_should_attack_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005c7530
pub fn command_get_in_cell(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_ef60,
        super::conditions::script_get_in_cell_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            Ptr::NULL,
            a.result
        )
    )
}

// Typed from 005c7590
pub fn command_get_in_cell_param(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument, second]) = commands::parse_into(e, a, [0, 0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_ef60,
        super::conditions::script_get_in_cell_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            Ptr::new(second),
            a.result
        )
    )
}

// Typed from 005c7600
pub fn command_get_in_worldspace(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_f0c0,
        super::conditions::script_get_in_worldspace_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            Ptr::NULL,
            a.result
        )
    )
}

// Typed from 005c76d0
pub fn command_get_in_same_cell(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_ee80,
        super::conditions::script_get_in_same_cell_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005c7730
pub fn command_get_is_class(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_f180,
        super::conditions::script_get_is_class_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005c7890
pub fn command_get_is_race(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_f240,
        super::conditions::script_get_is_race_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005c78f0
pub fn command_get_is_creature_type(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_f300,
        super::conditions::script_get_is_creature_type_condition_function(
            e, a.this_obj, argument, 0u32, a.result
        )
    )
}

// Typed from 005c7950
pub fn command_get_is_sex(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_f3c0,
        super::conditions::script_get_is_sex_condition_function(
            e, a.this_obj, argument, 0u32, a.result
        )
    )
}

// Typed from 005c79b0
pub fn command_get_is_playable_race(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_f540,
        super::conditions::script_get_is_playable_race_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005c79d0
pub fn command_get_in_faction(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_f630,
        super::conditions::script_get_in_faction_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005c7a30
pub fn command_get_pc_is_class(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    let player = commands::player(e);
    typed_call!(
        super::FAMILY,
        0x0059_f180,
        super::conditions::script_get_is_class_condition_function(
            e,
            player,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005c7a90
pub fn command_get_pc_is_race(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    let player = commands::player(e);
    typed_call!(
        super::FAMILY,
        0x0059_f240,
        super::conditions::script_get_is_race_condition_function(
            e,
            player,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005c7af0
pub fn command_get_pc_is_sex(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    let player = commands::player(e);
    typed_call!(
        super::FAMILY,
        0x0059_f3c0,
        super::conditions::script_get_is_sex_condition_function(
            e, player, argument, 0u32, a.result
        )
    )
}

// Typed from 005c7b50
pub fn command_get_pc_in_faction(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    let player = commands::player(e);
    typed_call!(
        super::FAMILY,
        0x0059_f630,
        super::conditions::script_get_in_faction_condition_function(
            e,
            player,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005c7bb0
pub fn command_get_is_id(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_f7b0,
        super::conditions::script_get_is_id_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005c7c10
pub fn command_is_in_list(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_f890,
        super::conditions::script_is_in_list_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005c7c70
pub fn command_is_child(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_f940,
        super::conditions::script_get_is_child_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005c7ca0
pub fn command_get_is_used_item(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_f9b0,
        super::conditions::script_get_is_used_item_condition_function(
            e,
            a.this_obj.addr(),
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005c7d60
pub fn command_get_used_item_level(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_fb00,
        super::conditions::script_get_used_item_level_condition_function(
            e,
            a.this_obj.addr(),
            0u32,
            0u32,
            a.result
        )
    )
}

// Typed from 005c7d80
pub fn command_get_used_item_activate(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_fb50,
        super::conditions::script_get_used_item_activate_condition_function(
            e,
            a.this_obj.addr(),
            0u32,
            0u32,
            a.result
        )
    )
}

// Typed from 005c7da0
pub fn command_get_is_reference(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_fbb0,
        super::conditions::script_get_is_ref_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005c7e00
pub fn command_get_faction_rank(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_fc50,
        super::conditions::script_get_faction_rank_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005c83d0
pub fn command_get_xp_for_next_level(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_58c0,
        super::conditions_p2b::script_get_xp_for_next_level_condition_function(
            e,
            a.this_obj.addr(),
            0u32,
            0u32,
            a.result
        )
    )
}

// Typed from 005c83f0
pub fn command_get_global_value(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x0059_fd30,
        super::conditions::script_get_global_value_condition_function(
            e,
            a.this_obj.addr(),
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005cd990
pub fn command_get_detection_level(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_1ee0,
        super::conditions::script_get_detection_level_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005cd9f0
pub fn command_is_swimming(e: &mut Engine, a: ScriptArgs) -> bool {
    if a.this_obj.is_null() {
        return false;
    }
    typed_call!(
        super::FAMILY,
        0x005a_1fa0,
        super::conditions::script_is_swimming_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005cdea0
pub fn command_get_amount_sold_stolen(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_2050,
        super::conditions::script_get_amount_stolen_sold_condition_function(
            e,
            a.this_obj.addr(),
            0u32,
            0u32,
            a.result
        )
    );
    true
}

// Typed from 005cdf50
pub fn command_get_pc_expelled(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_20d0,
        super::conditions::script_get_pc_expelled_condition_function(
            e,
            a.this_obj.addr(),
            Ptr::new(argument),
            0u32,
            a.result
        )
    );
    true
}

// Typed from 005ce060
pub fn command_get_pc_faction_murder(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_2150,
        super::conditions::script_get_pc_faction_murder_condition_function(
            e,
            a.this_obj.addr(),
            Ptr::new(argument),
            0u32,
            a.result
        )
    );
    true
}

// Typed from 005ce130
pub fn command_get_pc_enemyof_faction(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_21f0,
        super::conditions::script_get_player_enemyof_faction_condition_function(
            e,
            a.this_obj.addr(),
            Ptr::new(argument),
            0u32,
            a.result
        )
    );
    true
}

// Typed from 005ce200
pub fn command_get_pc_faction_attack(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_2290,
        super::conditions::script_get_pc_faction_attack_condition_function(
            e,
            a.this_obj.addr(),
            Ptr::new(argument),
            0u32,
            a.result
        )
    );
    true
}

// Typed from 005ce2d0
pub fn command_get_destroyed(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_2330,
        super::conditions::script_get_destroyed_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    );
    true
}

// Typed from 005cea30
pub fn command_has_magic_effect(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_2390,
        super::conditions::script_has_magic_effect_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005cea90
pub fn command_is_spell_target(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_2440,
        super::conditions::script_is_spell_target_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005ceaf0
pub fn command_get_spell_usage_num(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_24f0,
        super::conditions::script_get_spell_usage_number_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005ceb50
pub fn command_get_vats_mode(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_2590,
        super::conditions::script_get_vats_mode_condition_function(
            e,
            a.this_obj.addr(),
            0u32,
            0u32,
            a.result
        )
    )
}

// Typed from 005ceb70
pub fn command_get_vats_target_height(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_25f0,
        super::conditions::script_get_vats_target_height_condition_function(
            e,
            a.this_obj.addr(),
            0u32,
            0u32,
            a.result
        )
    )
}

// Typed from 005cfd70
pub fn command_get_total_persuasion_number(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_2a50,
        super::conditions_p2::fn_005a2a50(e, a.this_obj.addr(), 0u32, 0u32, a.result)
    )
}

// Typed from 005cfd90
pub fn command_get_sandman(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_2810,
        super::conditions::script_get_sandman_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005cfdb0
pub fn command_get_cannibal(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_2890,
        super::conditions::script_get_cannibal_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005cfdd0
pub fn command_has_been_eaten(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_29d0,
        super::conditions::script_has_been_eaten_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005cff90
pub fn command_get_is_ghost(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_2a60,
        super::conditions_p2::script_get_ghost_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005d0900
pub fn command_get_unconscious(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_fee0,
        super::conditions::script_get_unconscious_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005d09c0
pub fn command_get_restrained(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x0059_ff90,
        super::conditions::script_get_restrained_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005d0c70
pub fn command_get_offers_services_now(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_2af0,
        super::conditions_p2::script_get_offers_service_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005d0e10
pub fn command_get_barter_gold(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_2ba0,
        super::conditions_p2::script_get_barter_gold_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005d1110
pub fn command_is_x_box(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_37b0,
        super::conditions_p2::script_is_xbox_condition_function(
            e,
            a.this_obj.addr(),
            0u32,
            0u32,
            a.result
        )
    )
}

// Typed from 005d1130
pub fn command_is_ps3(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_3820,
        super::conditions_p2::script_is_ps3_condition_function(
            e,
            a.this_obj.addr(),
            0u32,
            0u32,
            a.result
        )
    )
}

// Typed from 005d1150
pub fn command_is_win32(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_3870,
        super::conditions_p2::script_is_pc_condition_function(
            e,
            a.this_obj.addr(),
            0u32,
            0u32,
            a.result
        )
    )
}

// Typed from 005d1170
pub fn command_is_actor_using_a_torch(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_2c30,
        super::conditions_p2::fn_005a2c30(e, a.this_obj, 0u32, 0u32, a.result)
    )
}

// Typed from 005d1190
pub fn command_is_time_passing(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_2c70,
        super::conditions_p2::script_is_time_passing_condition_function(
            e,
            a.this_obj.addr(),
            0u32,
            0u32,
            a.result
        )
    )
}

// Typed from 005d15b0
pub fn command_get_armor_rating_upper_body(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_2ce0,
        super::conditions_p2::script_get_armor_rating_upper_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005d1870
pub fn command_get_player_has_last_ridden_horse(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_2a50,
        super::conditions_p2::fn_005a2a50(e, a.this_obj.addr(), 0u32, 0u32, a.result)
    );
    true
}

// Typed from 005d1a30
pub fn command_is_sneaking(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_2f60,
        super::conditions_p2::fn_005a2f60(e, a.this_obj, 0u32, 0u32, a.result)
    );
    true
}

// Typed from 005d1a50
pub fn command_is_running(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_3010,
        super::conditions_p2::script_is_running_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    );
    true
}

// Typed from 005d1a70
pub fn command_get_friend_hit(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_30c0,
        super::conditions_p2::script_get_friend_hit_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    );
    true
}

// Typed from 005d1a90
pub fn command_is_in_combat(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_3180,
        super::conditions_p2::script_is_in_combat_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    );
    true
}

// Typed from 005d4b40
pub fn command_get_time_dead(e: &mut Engine, a: ScriptArgs) -> bool {
    const FORMAT: u32 = 0x0103_c590;
    typed_call!(
        super::FAMILY,
        0x005a_3a30,
        super::conditions_p2::fn_005a3a30(e, a.this_obj, 0u32, 0u32, a.result)
    );
    commands::echo_condition(e, a, FORMAT);
    true
}

// Typed from 005d4c40
pub fn command_get_last_player_action(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_3af0,
        super::conditions_p2::fn_005a3af0(e, a.this_obj.addr(), 0u32, 0u32, a.result)
    )
}

// Typed from 005d4c60
pub fn command_is_player_action_active(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_3b20,
        super::conditions_p2::script_is_player_action_active_condition_function(
            e,
            a.this_obj.addr(),
            argument,
            0u32,
            a.result
        )
    )
}

// Typed from 005d4d30
pub fn command_is_talking_activator_actor(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_3b90,
        super::conditions_p2::fn_005a3b90(e, a.this_obj, argument, 0u32, a.result)
    )
}

// Typed from 005d5330
pub fn command_get_has_note(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_3bf0,
        super::conditions_p2::fn_005a3bf0(e, a.this_obj.addr(), argument, 0u32, a.result)
    )
}

// Typed from 005d5630
pub fn command_get_hit_location(e: &mut Engine, a: ScriptArgs) -> bool {
    const FORMAT: u32 = 0x0103_c64c;
    typed_call!(
        super::FAMILY,
        0x005a_3c30,
        super::conditions_p2::fn_005a3c30(e, a.this_obj, 0u32, 0u32, a.result)
    );
    commands::echo_condition(e, a, FORMAT);
    true
}

// Typed from 005d5680
pub fn command_get_last_hit_critical(e: &mut Engine, a: ScriptArgs) -> bool {
    const FORMAT: u32 = 0x0103_c664;
    typed_call!(
        super::FAMILY,
        0x005a_3c90,
        super::conditions_p2::fn_005a3c90(e, a.this_obj, 0u32, 0u32, a.result)
    );
    commands::echo_condition(e, a, FORMAT);
    true
}

// Typed from 005d56d0
pub fn command_is_pc1st_person(e: &mut Engine, a: ScriptArgs) -> bool {
    const FORMAT: u32 = 0x0103_c680;
    typed_call!(
        super::FAMILY,
        0x005a_3d00,
        super::conditions_p2::fn_005a3d00(e, a.this_obj.addr(), 0u32, 0u32, a.result)
    );
    commands::echo_condition(e, a, FORMAT);
    true
}

// Typed from 005d74e0
pub fn command_is_killer(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_3f00,
        super::conditions_p2::script_get_killer_condition_function(
            e, a.this_obj, argument, 0u32, a.result
        )
    )
}

// Typed from 005d7540
pub fn command_is_killer_object(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_3fa0,
        super::conditions_p2::script_get_killer_object_condition_function(
            e, a.this_obj, argument, 0u32, a.result
        )
    )
}

// Typed from 005d7940
pub fn command_is_moving(e: &mut Engine, a: ScriptArgs) -> bool {
    const FORMAT: u32 = 0x0103_ce44;
    typed_call!(
        super::FAMILY,
        0x005a_40d0,
        super::conditions_p2::fn_005a40d0(e, a.this_obj, 0u32, 0u32, a.result)
    );
    commands::echo_condition(e, a, FORMAT);
    true
}

// Typed from 005d7990
pub fn command_is_turning(e: &mut Engine, a: ScriptArgs) -> bool {
    const FORMAT: u32 = 0x0103_ce58;
    typed_call!(
        super::FAMILY,
        0x005a_4160,
        super::conditions_p2::fn_005a4160(e, a.this_obj, 0u32, 0u32, a.result)
    );
    commands::echo_condition(e, a, FORMAT);
    true
}

// Typed from 005d79e0
pub fn command_get_anim_action(e: &mut Engine, a: ScriptArgs) -> bool {
    const FORMAT: u32 = 0x0103_ce6c;
    typed_call!(
        super::FAMILY,
        0x005a_41c0,
        super::conditions_p2::script_get_anim_action_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    );
    commands::echo_condition(e, a, FORMAT);
    true
}

// Typed from 005d7b80
pub fn command_exists(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_4210,
        super::conditions_p2::fn_005a4210(e, a.this_obj.addr(), argument, 0u32, a.result)
    )
}

// Typed from 005d7be0
pub fn command_get_group_member_count(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_4240,
        super::conditions_p2::fn_005a4240(e, a.this_obj, 0u32, 0u32, a.result)
    )
}

// Typed from 005d7c00
pub fn command_get_group_target_count(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_42b0,
        super::conditions_p2::fn_005a42b0(e, a.this_obj, 0u32, 0u32, a.result)
    )
}

// Typed from 005d8300
pub fn command_is_actor_talking_through_activator(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_43b0,
        super::conditions_p2::fn_005a43b0(e, a.this_obj, 0u32, 0u32, a.result)
    )
}

// Typed from 005d85a0
pub fn command_get_is_object_type(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    const BYTE_MASK: u32 = u8::MAX as u32;
    typed_call!(
        super::FAMILY,
        0x005a_4410,
        super::conditions_p2::script_get_is_object_type_condition_function(
            e,
            a.this_obj,
            argument & BYTE_MASK,
            0u32,
            a.result
        )
    )
}

// Typed from 005d8600
pub fn command_get_dialogue_emotion(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_4480,
        super::conditions_p2::script_get_dialogue_emotion_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005d8620
pub fn command_get_dialogue_emotion_value(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_4540,
        super::conditions_p2b::script_get_dialogue_emotion_value_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005d8640
pub fn command_is_water_object(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_45c0,
        super::conditions_p2b::script_is_water_object_condition_function(
            e,
            a.this_obj.addr(),
            0u32,
            0u32,
            a.result
        )
    )
}

// Typed from 005d9270
pub fn command_get_faction_relation(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    if a.this_obj.is_null() || argument == 0 {
        return true;
    }
    typed_call!(
        super::FAMILY,
        0x005a_46d0,
        super::conditions_p2b::script_get_faction_relation_condition_function(
            e, a.this_obj, argument, 0u32, a.result
        )
    )
}

// Typed from 005d92e0
pub fn command_is_last_idle_played(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    if a.this_obj.is_null() || argument == 0 {
        return true;
    }
    typed_call!(
        super::FAMILY,
        0x005a_4780,
        super::conditions_p2b::script_is_last_played_idle_condition_function(
            e, a.this_obj, argument, 0u32, a.result
        )
    )
}

// Typed from 005d93f0
pub fn command_get_player_teammate(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_4820,
        super::conditions_p2b::script_get_player_teammate_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005d9410
pub fn command_get_player_teammate_count(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_48a0,
        super::conditions_p2b::script_get_player_teammate_count_condition_function(
            e,
            a.this_obj.addr(),
            0u32,
            0u32,
            a.result
        )
    )
}

// Typed from 005d94c0
pub fn command_get_minor_crime_count(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_4aa0,
        super::conditions_p2b::script_get_minor_crime_count_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005d94e0
pub fn command_get_major_crime_count(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_4b60,
        super::conditions_p2b::script_get_major_crime_count_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005d9590
pub fn command_get_actor_crime_player_enemy(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_4930,
        super::conditions_p2b::script_get_actor_crime_player_enemy_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005d95b0
pub fn command_get_actor_faction_player_enemy(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_49f0,
        super::conditions_p2b::script_get_actor_faction_player_enemy_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005d97b0
pub fn command_is_player_grabbed_ref(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_4c20,
        super::conditions_p2b::fn_005a4c20(e, a.this_obj.addr(), argument, 0u32, a.result)
    )
}

// Typed from 005d9aa0
pub fn command_get_destruction_stage(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_4c60,
        super::conditions_p2b::script_get_destruction_stage_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005da060
pub fn command_get_is_used_item_equip_type(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [u32::MAX]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_4ea0,
        super::conditions_p2b::script_get_is_used_item_equip_type_condition_function(
            e,
            a.this_obj.addr(),
            argument,
            0u32,
            a.result
        )
    )
}

// Typed from 005da0c0
pub fn command_get_threat_ratio(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_4cd0,
        super::conditions_p2b::script_get_threat_ratio_condition_function(
            e,
            a.this_obj,
            Ptr::new(argument),
            0u32,
            a.result
        )
    )
}

// Typed from 005da120
pub fn command_get_is_alignment(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [1]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_4dd0,
        super::conditions_p2b::script_get_is_alignment_condition_function(
            e, a.this_obj, argument, 0u32, a.result
        )
    )
}

// Typed from 005da280
pub fn command_get_actor_aggro_radius_violated(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_4f30,
        super::conditions_p2b::script_get_aggro_radius_violated_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005daa40
pub fn command_get_concussed(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_5020,
        super::conditions_p2b::script_get_concussed_condition_function(
            e, a.this_obj, argument, 0u32, a.result
        )
    )
}

// Typed from 005daaa0
pub fn command_get_radiation_level(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_50f0,
        super::conditions_p2b::script_get_radiation_level_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005daac0
pub fn command_get_map_marker_visible(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_51e0,
        super::conditions_p2b::script_get_map_marker_visible_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005dadf0
pub fn command_get_weapon_health_perc(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_5270,
        super::conditions_p2b::script_get_weapon_health_perc_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005db3b0
pub fn command_is_greeting_player(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_5330,
        super::conditions_p2b::script_is_greeting_player_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005db3d0
pub fn command_get_ignore_crime(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_59a0,
        super::conditions_p2b::script_get_ignore_crime_condition_function(
            e, a.this_obj, 0u32, 0u32, a.result
        )
    )
}

// Typed from 005db4e0
pub fn command_is_combat_target(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_53e0,
        super::conditions_p2b::script_is_combat_target_condition_function(
            e, a.this_obj, argument, 0u32, a.result
        )
    )
}

// Typed from 005db540
pub fn command_get_vats_right_area_free(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_5460,
        super::conditions_p2b::script_get_vats_right_area_free_condition_function(
            e, a.this_obj, argument, 0u32, a.result
        )
    )
}

// Typed from 005db5a0
pub fn command_get_vats_left_area_free(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_54f0,
        super::conditions_p2b::script_get_vats_left_area_free_condition_function(
            e, a.this_obj, argument, 0u32, a.result
        )
    )
}

// Typed from 005db600
pub fn command_get_vats_back_area_free(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_5580,
        super::conditions_p2b::script_get_vats_back_area_free_condition_function(
            e, a.this_obj, argument, 0u32, a.result
        )
    )
}

// Typed from 005db660
pub fn command_get_vats_front_area_free(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_5610,
        super::conditions_p2b::script_get_vats_front_area_free_condition_function(
            e, a.this_obj, argument, 0u32, a.result
        )
    )
}

// Typed from 005db6f0
pub fn command_get_vats_right_target_visible(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_5690,
        super::conditions_p2b::script_get_vats_right_target_visible_condition_function(
            e, a.this_obj, argument, 0u32, a.result
        )
    )
}

// Typed from 005db750
pub fn command_get_vats_left_target_visible(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_5720,
        super::conditions_p2b::script_get_vats_left_target_visible_condition_function(
            e, a.this_obj, argument, 0u32, a.result
        )
    )
}

// Typed from 005db7b0
pub fn command_get_vats_back_target_visible(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_57b0,
        super::conditions_p2b::script_get_vats_back_target_visible_condition_function(
            e, a.this_obj, argument, 0u32, a.result
        )
    )
}

// Typed from 005db810
pub fn command_get_vats_front_target_visible(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_5840,
        super::conditions_p2b::script_get_vats_front_target_visible_condition_function(
            e, a.this_obj, argument, 0u32, a.result
        )
    )
}

// Typed from 005dc090
pub fn command_is_in_critical_stage(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_params(e, a, [0]) else {
        return false;
    };
    typed_call!(
        super::FAMILY,
        0x005a_2910,
        super::conditions::script_is_in_crit_stage_condition_function(
            e, a.this_obj, argument, 0u32, a.result
        )
    )
}

// Typed from 005dc5a0
pub fn command_is_gore_disabled(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_5a50,
        super::conditions_p2b::script_is_gore_disabled_condition_function(
            e,
            a.this_obj.addr(),
            0u32,
            0u32,
            a.result
        )
    )
}

// Typed from 005dc5c0
pub fn command_get_actors_in_high(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_5ab0,
        super::conditions_p2b::script_get_actors_in_high_condition_function(
            e,
            a.this_obj.addr(),
            0u32,
            0u32,
            a.result
        )
    )
}

// Typed from 005de900
pub fn command_is_hardcore(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_5f90,
        super::conditions_p2b::script_is_hardcore_conditional_function(
            e,
            a.this_obj.addr(),
            0u32,
            0u32,
            a.result
        )
    )
}

// Typed from 005dea80
pub fn command_is_always_hardcore(e: &mut Engine, a: ScriptArgs) -> bool {
    typed_call!(
        super::FAMILY,
        0x005a_5ff0,
        super::conditions_p2b::script_is_always_hardcore_conditional_function(
            e,
            a.this_obj.addr(),
            0u32,
            0u32,
            a.result
        )
    )
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005b_4b20, command_get_distance(ScriptArgs) -> bool),
        entry!(0x005b_4b80, command_get_in_zone(ScriptArgs) -> bool),
        entry!(0x005b_d880, command_has_loaded3_d(ScriptArgs) -> bool),
        entry!(0x005b_d8a0, command_get_actor_value(ScriptArgs) -> bool),
        entry!(0x005b_d900, command_get_permanent_actor_value(ScriptArgs) -> bool),
        entry!(0x005b_e6a0, command_get_fatigue_percentage(ScriptArgs) -> bool),
        entry!(0x005b_e6c0, command_get_health_percentage(ScriptArgs) -> bool),
        entry!(0x005b_e6e0, command_get_base_actor_value(ScriptArgs) -> bool),
        entry!(0x005b_e740, command_get_causeof_death(ScriptArgs) -> bool),
        entry!(0x005b_e830, command_get_killing_blow_limb(ScriptArgs) -> bool),
        entry!(0x005b_e850, command_has_friend_disposition(ScriptArgs) -> bool),
        entry!(0x005c_1b60, command_get_scale(ScriptArgs) -> bool),
        entry!(0x005c_1ce0, command_get_line_of_sight(ScriptArgs) -> bool),
        entry!(0x005c_48c0, command_get_disabled(ScriptArgs) -> bool),
        entry!(0x005c_48e0, command_get_locked(ScriptArgs) -> bool),
        entry!(0x005c_4900, command_get_lock_level(ScriptArgs) -> bool),
        entry!(0x005c_4920, command_get_is_lock_broken(ScriptArgs) -> bool),
        entry!(0x005c_4a10, command_get_is_voice_type(ScriptArgs) -> bool),
        entry!(0x005c_6800, command_get_vampire(ScriptArgs) -> bool),
        entry!(0x005c_6820, command_get_clothing_value(ScriptArgs) -> bool),
        entry!(0x005c_6840, command_same_faction(ScriptArgs) -> bool),
        entry!(0x005c_68a0, command_same_race(ScriptArgs) -> bool),
        entry!(0x005c_6900, command_same_sex(ScriptArgs) -> bool),
        entry!(0x005c_6960, command_same_faction_as_pc(ScriptArgs) -> bool),
        entry!(0x005c_6990, command_same_race_as_pc(ScriptArgs) -> bool),
        entry!(0x005c_69c0, command_same_sex_as_pc(ScriptArgs) -> bool),
        entry!(0x005c_69f0, command_get_detected(ScriptArgs) -> bool),
        entry!(0x005c_6a50, command_get_dead(ScriptArgs) -> bool),
        entry!(0x005c_6a70, command_get_item_count(ScriptArgs) -> bool),
        entry!(0x005c_6d90, command_get_equipped(ScriptArgs) -> bool),
        entry!(0x005c_6df0, command_get_gold(ScriptArgs) -> bool),
        entry!(0x005c_6e10, command_get_sleeping(ScriptArgs) -> bool),
        entry!(0x005c_6e30, command_get_sitting(ScriptArgs) -> bool),
        entry!(0x005c_6e50, command_get_furniture_marker_id(ScriptArgs) -> bool),
        entry!(0x005c_6e70, command_is_current_furniture_ref(ScriptArgs) -> bool),
        entry!(0x005c_6ed0, command_is_current_furniture_obj(ScriptArgs) -> bool),
        entry!(0x005c_6f30, command_get_talked_to_pc(ScriptArgs) -> bool),
        entry!(0x005c_6fb0, command_get_quest_running(ScriptArgs) -> bool),
        entry!(0x005c_7010, command_get_quest_completed(ScriptArgs) -> bool),
        entry!(0x005c_7070, command_get_stage(ScriptArgs) -> bool),
        entry!(0x005c_7350, command_get_alarmed(ScriptArgs) -> bool),
        entry!(0x005c_7370, command_is_pleasant(ScriptArgs) -> bool),
        entry!(0x005c_7390, command_is_cloudy(ScriptArgs) -> bool),
        entry!(0x005c_73b0, command_is_raining(ScriptArgs) -> bool),
        entry!(0x005c_73d0, command_is_snowing(ScriptArgs) -> bool),
        entry!(0x005c_73f0, command_get_wind_speed(ScriptArgs) -> bool),
        entry!(0x005c_7410, command_get_current_weather_percent(ScriptArgs) -> bool),
        entry!(0x005c_7430, command_get_is_current_weather(ScriptArgs) -> bool),
        entry!(0x005c_7490, command_get_attacked(ScriptArgs) -> bool),
        entry!(0x005c_74b0, command_get_is_creature(ScriptArgs) -> bool),
        entry!(0x005c_74d0, command_get_should_attack(ScriptArgs) -> bool),
        entry!(0x005c_7530, command_get_in_cell(ScriptArgs) -> bool),
        entry!(0x005c_7590, command_get_in_cell_param(ScriptArgs) -> bool),
        entry!(0x005c_7600, command_get_in_worldspace(ScriptArgs) -> bool),
        entry!(0x005c_76d0, command_get_in_same_cell(ScriptArgs) -> bool),
        entry!(0x005c_7730, command_get_is_class(ScriptArgs) -> bool),
        entry!(0x005c_7890, command_get_is_race(ScriptArgs) -> bool),
        entry!(0x005c_78f0, command_get_is_creature_type(ScriptArgs) -> bool),
        entry!(0x005c_7950, command_get_is_sex(ScriptArgs) -> bool),
        entry!(0x005c_79b0, command_get_is_playable_race(ScriptArgs) -> bool),
        entry!(0x005c_79d0, command_get_in_faction(ScriptArgs) -> bool),
        entry!(0x005c_7a30, command_get_pc_is_class(ScriptArgs) -> bool),
        entry!(0x005c_7a90, command_get_pc_is_race(ScriptArgs) -> bool),
        entry!(0x005c_7af0, command_get_pc_is_sex(ScriptArgs) -> bool),
        entry!(0x005c_7b50, command_get_pc_in_faction(ScriptArgs) -> bool),
        entry!(0x005c_7bb0, command_get_is_id(ScriptArgs) -> bool),
        entry!(0x005c_7c10, command_is_in_list(ScriptArgs) -> bool),
        entry!(0x005c_7c70, command_is_child(ScriptArgs) -> bool),
        entry!(0x005c_7ca0, command_get_is_used_item(ScriptArgs) -> bool),
        entry!(0x005c_7d60, command_get_used_item_level(ScriptArgs) -> bool),
        entry!(0x005c_7d80, command_get_used_item_activate(ScriptArgs) -> bool),
        entry!(0x005c_7da0, command_get_is_reference(ScriptArgs) -> bool),
        entry!(0x005c_7e00, command_get_faction_rank(ScriptArgs) -> bool),
        entry!(0x005c_83d0, command_get_xp_for_next_level(ScriptArgs) -> bool),
        entry!(0x005c_83f0, command_get_global_value(ScriptArgs) -> bool),
        entry!(0x005c_d990, command_get_detection_level(ScriptArgs) -> bool),
        entry!(0x005c_d9f0, command_is_swimming(ScriptArgs) -> bool),
        entry!(0x005c_dea0, command_get_amount_sold_stolen(ScriptArgs) -> bool),
        entry!(0x005c_df50, command_get_pc_expelled(ScriptArgs) -> bool),
        entry!(0x005c_e060, command_get_pc_faction_murder(ScriptArgs) -> bool),
        entry!(0x005c_e130, command_get_pc_enemyof_faction(ScriptArgs) -> bool),
        entry!(0x005c_e200, command_get_pc_faction_attack(ScriptArgs) -> bool),
        entry!(0x005c_e2d0, command_get_destroyed(ScriptArgs) -> bool),
        entry!(0x005c_ea30, command_has_magic_effect(ScriptArgs) -> bool),
        entry!(0x005c_ea90, command_is_spell_target(ScriptArgs) -> bool),
        entry!(0x005c_eaf0, command_get_spell_usage_num(ScriptArgs) -> bool),
        entry!(0x005c_eb50, command_get_vats_mode(ScriptArgs) -> bool),
        entry!(0x005c_eb70, command_get_vats_target_height(ScriptArgs) -> bool),
        entry!(0x005c_fd70, command_get_total_persuasion_number(ScriptArgs) -> bool),
        entry!(0x005c_fd90, command_get_sandman(ScriptArgs) -> bool),
        entry!(0x005c_fdb0, command_get_cannibal(ScriptArgs) -> bool),
        entry!(0x005c_fdd0, command_has_been_eaten(ScriptArgs) -> bool),
        entry!(0x005c_ff90, command_get_is_ghost(ScriptArgs) -> bool),
        entry!(0x005d_0900, command_get_unconscious(ScriptArgs) -> bool),
        entry!(0x005d_09c0, command_get_restrained(ScriptArgs) -> bool),
        entry!(0x005d_0c70, command_get_offers_services_now(ScriptArgs) -> bool),
        entry!(0x005d_0e10, command_get_barter_gold(ScriptArgs) -> bool),
        entry!(0x005d_1110, command_is_x_box(ScriptArgs) -> bool),
        entry!(0x005d_1130, command_is_ps3(ScriptArgs) -> bool),
        entry!(0x005d_1150, command_is_win32(ScriptArgs) -> bool),
        entry!(0x005d_1170, command_is_actor_using_a_torch(ScriptArgs) -> bool),
        entry!(0x005d_1190, command_is_time_passing(ScriptArgs) -> bool),
        entry!(0x005d_15b0, command_get_armor_rating_upper_body(ScriptArgs) -> bool),
        entry!(0x005d_1870, command_get_player_has_last_ridden_horse(ScriptArgs) -> bool),
        entry!(0x005d_1a30, command_is_sneaking(ScriptArgs) -> bool),
        entry!(0x005d_1a50, command_is_running(ScriptArgs) -> bool),
        entry!(0x005d_1a70, command_get_friend_hit(ScriptArgs) -> bool),
        entry!(0x005d_1a90, command_is_in_combat(ScriptArgs) -> bool),
        entry!(0x005d_4b40, command_get_time_dead(ScriptArgs) -> bool),
        entry!(0x005d_4c40, command_get_last_player_action(ScriptArgs) -> bool),
        entry!(0x005d_4c60, command_is_player_action_active(ScriptArgs) -> bool),
        entry!(0x005d_4d30, command_is_talking_activator_actor(ScriptArgs) -> bool),
        entry!(0x005d_5330, command_get_has_note(ScriptArgs) -> bool),
        entry!(0x005d_5630, command_get_hit_location(ScriptArgs) -> bool),
        entry!(0x005d_5680, command_get_last_hit_critical(ScriptArgs) -> bool),
        entry!(0x005d_56d0, command_is_pc1st_person(ScriptArgs) -> bool),
        entry!(0x005d_74e0, command_is_killer(ScriptArgs) -> bool),
        entry!(0x005d_7540, command_is_killer_object(ScriptArgs) -> bool),
        entry!(0x005d_7940, command_is_moving(ScriptArgs) -> bool),
        entry!(0x005d_7990, command_is_turning(ScriptArgs) -> bool),
        entry!(0x005d_79e0, command_get_anim_action(ScriptArgs) -> bool),
        entry!(0x005d_7b80, command_exists(ScriptArgs) -> bool),
        entry!(0x005d_7be0, command_get_group_member_count(ScriptArgs) -> bool),
        entry!(0x005d_7c00, command_get_group_target_count(ScriptArgs) -> bool),
        entry!(0x005d_8300, command_is_actor_talking_through_activator(ScriptArgs) -> bool),
        entry!(0x005d_85a0, command_get_is_object_type(ScriptArgs) -> bool),
        entry!(0x005d_8600, command_get_dialogue_emotion(ScriptArgs) -> bool),
        entry!(0x005d_8620, command_get_dialogue_emotion_value(ScriptArgs) -> bool),
        entry!(0x005d_8640, command_is_water_object(ScriptArgs) -> bool),
        entry!(0x005d_9270, command_get_faction_relation(ScriptArgs) -> bool),
        entry!(0x005d_92e0, command_is_last_idle_played(ScriptArgs) -> bool),
        entry!(0x005d_93f0, command_get_player_teammate(ScriptArgs) -> bool),
        entry!(0x005d_9410, command_get_player_teammate_count(ScriptArgs) -> bool),
        entry!(0x005d_94c0, command_get_minor_crime_count(ScriptArgs) -> bool),
        entry!(0x005d_94e0, command_get_major_crime_count(ScriptArgs) -> bool),
        entry!(0x005d_9590, command_get_actor_crime_player_enemy(ScriptArgs) -> bool),
        entry!(0x005d_95b0, command_get_actor_faction_player_enemy(ScriptArgs) -> bool),
        entry!(0x005d_97b0, command_is_player_grabbed_ref(ScriptArgs) -> bool),
        entry!(0x005d_9aa0, command_get_destruction_stage(ScriptArgs) -> bool),
        entry!(0x005d_a060, command_get_is_used_item_equip_type(ScriptArgs) -> bool),
        entry!(0x005d_a0c0, command_get_threat_ratio(ScriptArgs) -> bool),
        entry!(0x005d_a120, command_get_is_alignment(ScriptArgs) -> bool),
        entry!(0x005d_a280, command_get_actor_aggro_radius_violated(ScriptArgs) -> bool),
        entry!(0x005d_aa40, command_get_concussed(ScriptArgs) -> bool),
        entry!(0x005d_aaa0, command_get_radiation_level(ScriptArgs) -> bool),
        entry!(0x005d_aac0, command_get_map_marker_visible(ScriptArgs) -> bool),
        entry!(0x005d_adf0, command_get_weapon_health_perc(ScriptArgs) -> bool),
        entry!(0x005d_b3b0, command_is_greeting_player(ScriptArgs) -> bool),
        entry!(0x005d_b3d0, command_get_ignore_crime(ScriptArgs) -> bool),
        entry!(0x005d_b4e0, command_is_combat_target(ScriptArgs) -> bool),
        entry!(0x005d_b540, command_get_vats_right_area_free(ScriptArgs) -> bool),
        entry!(0x005d_b5a0, command_get_vats_left_area_free(ScriptArgs) -> bool),
        entry!(0x005d_b600, command_get_vats_back_area_free(ScriptArgs) -> bool),
        entry!(0x005d_b660, command_get_vats_front_area_free(ScriptArgs) -> bool),
        entry!(0x005d_b6f0, command_get_vats_right_target_visible(ScriptArgs) -> bool),
        entry!(0x005d_b750, command_get_vats_left_target_visible(ScriptArgs) -> bool),
        entry!(0x005d_b7b0, command_get_vats_back_target_visible(ScriptArgs) -> bool),
        entry!(0x005d_b810, command_get_vats_front_target_visible(ScriptArgs) -> bool),
        entry!(0x005d_c090, command_is_in_critical_stage(ScriptArgs) -> bool),
        entry!(0x005d_c5a0, command_is_gore_disabled(ScriptArgs) -> bool),
        entry!(0x005d_c5c0, command_get_actors_in_high(ScriptArgs) -> bool),
        entry!(0x005d_e900, command_is_hardcore(ScriptArgs) -> bool),
        entry!(0x005d_ea80, command_is_always_hardcore(ScriptArgs) -> bool),
    ]
}
