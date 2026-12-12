use super::{check_global, check_object, check_values};
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::ai::{fields, AI};

#[test]
fn values_from_00401290() {
    check_values(
        Diff::new(entry!(0x0040_1290, fields::constant_00401290(u32, u32) -> bool)).family(&AI),
        2,
        false,
    );
    check_values(
        Diff::new(entry!(0x0040_2b00, fields::constant_00402b00(Ptr) -> u32)).family(&AI),
        1,
        false,
    );
    check_values(
        Diff::new(
            entry!(0x0046_0ff0, fields::middle_high_process_get_furniture_marker(Ptr) -> u32),
        )
        .family(&AI),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0047_1840, fields::constant_00471840(Ptr) -> u32)).family(&AI),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0081_b6c0, fields::constant_0081b6c0(Ptr) -> u32)).family(&AI),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0087_d690, fields::constant_0087d690(Ptr) -> u32)).family(&AI),
        1,
        false,
    );
    check_values(
        Diff::new(
            entry!(0x008d_1610, fields::bs_player_distance_check_controller_get_rtti(Ptr) -> u32),
        )
        .family(&AI),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x008d_8d60, fields::high_process_get_weapon_last_pos(Ptr) -> Ptr))
            .family(&AI),
        1,
        false,
    );
    check_values(
        Diff::new(
            entry!(0x008d_93b0, fields::high_process_get_aggro_radius_actor_list(Ptr) -> Ptr),
        )
        .family(&AI),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x008d_93d0, fields::high_process_get_avoid_actor_list(Ptr) -> Ptr))
            .family(&AI),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x008e_3e90, fields::constant_008e3e90() -> bool)).family(&AI),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x0090_0000, fields::constant_00900000(Ptr, u32, u32, u32) -> bool))
            .family(&AI),
        4,
        false,
    );
    check_values(Diff::new(entry!(0x0093_96c0, fields::constant_009396c0(Ptr, u32, u32, u32, u32, u32, u32, u32) -> bool)).family(&AI), 8, false);
    check_values(
        Diff::new(entry!(0x0096_04f0, fields::member_address_009604f0(Ptr) -> Ptr)).family(&AI),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0097_8f30, fields::constant_00978f30(Ptr) -> u32)).family(&AI),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0098_4230, fields::member_address_00984230(Ptr) -> Ptr)).family(&AI),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0098_4250, fields::member_address_00984250(Ptr) -> Ptr)).family(&AI),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0099_5db0, fields::member_address_00995db0(Ptr) -> u32)).family(&AI),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x009b_a4d0, fields::constant_009ba4d0(Ptr) -> u32)).family(&AI),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x009b_a510, fields::constant_009ba510(Ptr) -> u32)).family(&AI),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x009d_2510, fields::constant_009d2510(Ptr) -> u32)).family(&AI),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x009d_60e0, fields::get_type(Ptr) -> u32)).family(&AI),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x009d_6b60, fields::get_type_009d6b60(Ptr) -> u32)).family(&AI),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x009d_8c00, fields::constant_009d8c00(Ptr) -> u32)).family(&AI),
        1,
        false,
    );
}

#[test]
fn values_from_009da760() {
    check_values(
        Diff::new(entry!(0x009d_a760, fields::constant_009da760(Ptr) -> u32)).family(&AI),
        1,
        false,
    );
    check_values(
        Diff::new(
            entry!(0x009d_aa50, fields::combat_procedure_use_combat_item_get_type(Ptr) -> u32),
        )
        .family(&AI),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x009d_fdf0, fields::actor_path_handler_no_path_update(Ptr, u32) -> u32))
            .family(&AI),
        2,
        false,
    );
    check_values(
        Diff::new(
            entry!(0x009f_27f0, fields::guard_actor_package_data_get_package_type(Ptr) -> u32),
        )
        .family(&AI),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x009f_2a30, fields::constant_009f2a30(Ptr) -> u32)).family(&AI),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x009f_3a30, fields::constant_009f3a30(Ptr) -> u32)).family(&AI),
        1,
        false,
    );
}

#[test]
fn object_from_00407800() {
    check_object(
        Diff::new(entry!(
            0x0040_7800,
            fields::middle_high_process_set_saved_acquire_object(Ptr, Ptr)
        ))
        .family(&AI),
        2,
        0,
        0x68,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0050_5e50,
            fields::middle_high_process_set_last_idle_played(Ptr, Ptr)
        ))
        .family(&AI),
        2,
        0,
        0x10c,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0050_75f0,
            fields::low_process_set_death_time(Ptr, f32)
        ))
        .family(&AI),
        2,
        0,
        0xa8,
        true,
    );
    check_object(
        Diff::new(entry!(0x0051_f510, fields::high_process_get_dialog_target(Ptr) -> Ptr))
            .family(&AI),
        1,
        0,
        0x370,
        false,
    );
    check_object(
        Diff::new(entry!(0x0051_f530, fields::write_u32_0051f530(Ptr, Ptr))).family(&AI),
        2,
        0,
        0x370,
        false,
    );
    check_object(
        Diff::new(entry!(0x0051_f550, fields::middle_high_process_get_head_node(Ptr) -> Ptr))
            .family(&AI),
        1,
        0,
        0x218,
        false,
    );
    check_object(
        Diff::new(entry!(0x0052_1630, fields::middle_high_process_get_last_hit_data(Ptr) -> Ptr))
            .family(&AI),
        1,
        0,
        0x240,
        false,
    );
    check_object(
        Diff::new(entry!(0x0052_1650, fields::write_u32_00521650(Ptr, u32))).family(&AI),
        2,
        0,
        0x228,
        false,
    );
    check_object(
        Diff::new(entry!(0x0052_1670, fields::write_u32_00521670(Ptr, u32))).family(&AI),
        2,
        0,
        0x22c,
        false,
    );
    check_object(
        Diff::new(entry!(0x0052_1690, fields::write_u32_00521690(Ptr, Ptr))).family(&AI),
        2,
        0,
        0x230,
        false,
    );
    check_object(
        Diff::new(entry!(0x0052_16b0, fields::write_u32_005216b0(Ptr, u32))).family(&AI),
        2,
        0,
        0x234,
        false,
    );
    check_object(
        Diff::new(entry!(0x0052_16d0, fields::write_u32_005216d0(Ptr, u32))).family(&AI),
        2,
        0,
        0x238,
        false,
    );
    check_object(
        Diff::new(entry!(0x0052_16f0, fields::write_u32_005216f0(Ptr, u32))).family(&AI),
        2,
        0,
        0x23c,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0052_1710,
            fields::middle_high_process_set_head_anims(Ptr, Ptr)
        ))
        .family(&AI),
        2,
        0,
        0x250,
        false,
    );
    check_object(
        Diff::new(entry!(0x0052_24a0, fields::middle_high_process_get_face_node(Ptr) -> Ptr))
            .family(&AI),
        1,
        0,
        0x248,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x005a_29b0, fields::middle_high_process_get_last_idle_played(Ptr) -> Ptr),
        )
        .family(&AI),
        1,
        0,
        0x10c,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x005c_8a30,
            fields::middle_high_process_set_bs_bound(Ptr, Ptr)
        ))
        .family(&AI),
        2,
        0,
        0x224,
        false,
    );
    check_object(
        Diff::new(entry!(0x005f_7590, fields::middle_high_process_get_current_ammo(Ptr) -> Ptr))
            .family(&AI),
        1,
        0,
        0x118,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x005f_8bd0,
            fields::middle_high_process_set_commanding_actor(Ptr, Ptr)
        ))
        .family(&AI),
        2,
        0,
        0x158,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x005f_9b50, fields::middle_high_process_get_commanding_actor(Ptr) -> Ptr),
        )
        .family(&AI),
        1,
        0,
        0x158,
        false,
    );
    check_object(
        Diff::new(entry!(0x0062_14b0, fields::high_process_get_current_process_idle(Ptr) -> Ptr))
            .family(&AI),
        1,
        0,
        0x350,
        false,
    );
    check_object(Diff::new(entry!(0x0064_5c40, fields::middle_high_process_get_script_refraction_power(Ptr) -> f32)).family(&AI), 1, 0,0x174, true);
    check_object(
        Diff::new(
            entry!(0x0064_9b80, fields::middle_high_process_get_is_summoned_creature(Ptr) -> u8),
        )
        .family(&AI),
        1,
        0,
        0x18b,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0065_46c0,
            fields::middle_high_process_set_idle_done_once(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0xe0,
        false,
    );
}

#[test]
fn object_from_00673400() {
    check_object(
        Diff::new(entry!(
            0x0067_3400,
            fields::low_process_set_second_generic_location(Ptr, Ptr)
        ))
        .family(&AI),
        2,
        0,
        0x48,
        false,
    );
    check_object(
        Diff::new(entry!(0x006e_cd40, fields::write_u32_006ecd40(Ptr, u32))).family(&AI),
        2,
        0,
        4,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x007a_c9d0,
            fields::middle_high_process_set_weapon_enchantment_visuals(Ptr, Ptr)
        ))
        .family(&AI),
        2,
        0,
        0x16c,
        false,
    );
    check_object(
        Diff::new(entry!(0x0081_2870, fields::low_process_get_essential_down_timer(Ptr) -> f32))
            .family(&AI),
        1,
        0,
        0xa4,
        true,
    );
    check_object(
        Diff::new(entry!(0x0087_d630, fields::write_u8_0087d630(Ptr, u8))).family(&AI),
        2,
        0,
        0x144,
        false,
    );
    check_object(
        Diff::new(entry!(0x0087_d650, fields::read_u8_0087d650(Ptr) -> u8)).family(&AI),
        1,
        0,
        0x144,
        false,
    );
    check_object(
        Diff::new(entry!(0x0087_d7f0, fields::read_u32_0087d7f0(Ptr) -> u32)).family(&AI),
        1,
        0,
        0x1a8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0087_d810, fields::write_u32_0087d810(Ptr, u32))).family(&AI),
        2,
        0,
        0x1a8,
        false,
    );
    check_object(
        Diff::new(entry!(0x008c_8bb0, fields::write_u8_008c8bb0(Ptr, u8))).family(&AI),
        2,
        0,
        0x5f8,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008c_a3c0,
            fields::ai_task_message_pool_base_destructor(Ptr)
        ))
        .family(&AI),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008c_a520,
            fields::message_queue_base_destructor(Ptr)
        ))
        .family(&AI),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x008c_a7a0, fields::message_queue_base_constructor(Ptr) -> Ptr))
            .family(&AI),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_4490, fields::write_u8_008d4490(Ptr, u8))).family(&AI),
        2,
        0,
        0x1b4,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_44b0, fields::read_u8_008d44b0(Ptr) -> u8)).family(&AI),
        1,
        0,
        0x1b4,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_81c0,
            fields::middle_high_process_set_should_check_magic_node(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0x168,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x008d_8200, fields::middle_high_process_is_current_weapon_thrown(Ptr) -> u8),
        )
        .family(&AI),
        1,
        0,
        0x126,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x008d_8220, fields::middle_high_process_is_current_weapon_grenade(Ptr) -> u8),
        )
        .family(&AI),
        1,
        0,
        0x124,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x008d_8270, fields::middle_high_process_is_heavy_body_armor_worn(Ptr) -> u8),
        )
        .family(&AI),
        1,
        0,
        0x127,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x008d_82b0, fields::middle_high_process_is_power_armor_helmet_worn(Ptr) -> u8),
        )
        .family(&AI),
        1,
        0,
        0x129,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_8330, fields::middle_high_process_get_aim_looking(Ptr) -> f32))
            .family(&AI),
        1,
        0,
        0x1d0,
        true,
    );
    check_object(
        Diff::new(entry!(
            0x008d_8380,
            fields::middle_high_process_set_shots_to_fire(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0x1d8,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_83a0, fields::middle_high_process_get_shots_to_fire(Ptr) -> u8))
            .family(&AI),
        1,
        0,
        0x1d8,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_8500,
            fields::middle_high_process_set_acquire_object(Ptr, Ptr)
        ))
        .family(&AI),
        2,
        0,
        0x64,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_8560,
            fields::middle_high_process_set_knock_state(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0x13c,
        false,
    );
}

#[test]
fn object_from_008d8580() {
    check_object(
        Diff::new(
            entry!(0x008d_8580, fields::middle_high_process_get_current_package_spell(Ptr) -> Ptr),
        )
        .family(&AI),
        1,
        0,
        0x164,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_85a0,
            fields::middle_high_process_set_current_package_spell(Ptr, Ptr)
        ))
        .family(&AI),
        2,
        0,
        0x164,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_85c0,
            fields::middle_high_process_set_last_bound_weapon(Ptr, Ptr)
        ))
        .family(&AI),
        2,
        0,
        0x15c,
        false,
    );
    check_object(Diff::new(entry!(0x008d_8600, fields::middle_high_process_get_should_refresh_magic_shaders_effects(Ptr) -> u8)).family(&AI), 1, 0,0x17c, false);
    check_object(
        Diff::new(entry!(
            0x008d_8620,
            fields::middle_high_process_set_alpha_mult(Ptr, f32)
        ))
        .family(&AI),
        2,
        0,
        0x170,
        true,
    );
    check_object(
        Diff::new(entry!(
            0x008d_8640,
            fields::middle_high_process_set_script_refraction_power(Ptr, f32)
        ))
        .family(&AI),
        2,
        0,
        0x174,
        true,
    );
    check_object(
        Diff::new(entry!(0x008d_8660, fields::middle_high_process_get_idle_done_once(Ptr) -> u8))
            .family(&AI),
        1,
        0,
        0xe0,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_8680,
            fields::middle_high_process_clear_face_animation_data(Ptr)
        ))
        .family(&AI),
        1,
        0,
        0x178,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_86a0,
            fields::middle_high_process_set_refresh_flare_flags(Ptr)
        ))
        .family(&AI),
        1,
        0,
        0x180,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_86c0, fields::middle_high_process_get_pickpocketed(Ptr) -> u8))
            .family(&AI),
        1,
        0,
        0x188,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_86e0,
            fields::middle_high_process_set_pickpocketed(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0x188,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_8700,
            fields::middle_high_process_set_force_next_update(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0x18d,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_8720,
            fields::middle_high_process_set_is_summoned_creature(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0x18b,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_8820,
            fields::middle_high_process_set_iron_sights(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0x228,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_8840, fields::middle_high_process_get_iron_sights(Ptr) -> u8))
            .family(&AI),
        1,
        0,
        0x228,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_8860, fields::middle_high_process_is_sustained_fire(Ptr) -> u8))
            .family(&AI),
        1,
        0,
        0x1d9,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_8880,
            fields::middle_high_process_set_sustained_fire(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0x1d9,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_88a0,
            fields::middle_high_process_set_begin_idles_played(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0x19c,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x008d_88c0, fields::middle_high_process_get_begin_idles_played(Ptr) -> u8),
        )
        .family(&AI),
        1,
        0,
        0x19c,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_88e0,
            fields::middle_high_process_set_end_idles_played(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0x19d,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_8900, fields::middle_high_process_get_end_idles_played(Ptr) -> u8))
            .family(&AI),
        1,
        0,
        0x19d,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x008d_89c0, fields::middle_high_process_get_radiation_magic_delta(Ptr) -> f32),
        )
        .family(&AI),
        1,
        0,
        0x238,
        true,
    );
    check_object(
        Diff::new(entry!(
            0x008d_89e0,
            fields::middle_high_process_set_radiation_water_delta(Ptr, f32)
        ))
        .family(&AI),
        2,
        0,
        0x23c,
        true,
    );
    check_object(
        Diff::new(
            entry!(0x008d_8a00, fields::middle_high_process_get_radiation_water_delta(Ptr) -> f32),
        )
        .family(&AI),
        1,
        0,
        0x23c,
        true,
    );
}

#[test]
fn object_from_008d8a20() {
    check_object(
        Diff::new(entry!(
            0x008d_8a20,
            fields::middle_high_process_set_radiation_delta(Ptr, f32)
        ))
        .family(&AI),
        2,
        0,
        0x234,
        true,
    );
    check_object(
        Diff::new(
            entry!(0x008d_8a40, fields::middle_high_process_get_last_attack_hit_data(Ptr) -> Ptr),
        )
        .family(&AI),
        1,
        0,
        0x254,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_8aa0,
            fields::middle_high_process_set_face_node(Ptr, Ptr)
        ))
        .family(&AI),
        2,
        0,
        0x248,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x008d_8ac0, fields::middle_high_process_get_face_skinned_node(Ptr) -> Ptr),
        )
        .family(&AI),
        1,
        0,
        0x24c,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_8ae0,
            fields::middle_high_process_set_face_skinned_node(Ptr, Ptr)
        ))
        .family(&AI),
        2,
        0,
        0x24c,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_8b00, fields::middle_high_process_get_head_anims(Ptr) -> Ptr))
            .family(&AI),
        1,
        0,
        0x250,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x008d_8b80, fields::middle_high_process_get_current_furniture(Ptr) -> Ptr),
        )
        .family(&AI),
        1,
        0,
        0x140,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x008d_8be0, fields::middle_high_process_get_current_furniture_index(Ptr) -> u8),
        )
        .family(&AI),
        1,
        0,
        0x144,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_8c20, fields::middle_high_process_get_torso_node(Ptr) -> Ptr))
            .family(&AI),
        1,
        0,
        0x21c,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_8da0, fields::high_process_is_doing_say_to(Ptr) -> u8)).family(&AI),
        1,
        0,
        0x459,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_8dc0,
            fields::high_process_set_doing_say_to(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0x459,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_8de0, fields::high_process_get_last_speaking_emotion(Ptr) -> u32))
            .family(&AI),
        1,
        0,
        0x36c,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_8e00,
            fields::high_process_set_last_speaking_emotion(Ptr, u32)
        ))
        .family(&AI),
        2,
        0,
        0x36c,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_8e20, fields::high_process_get_last_greeted(Ptr) -> Ptr))
            .family(&AI),
        1,
        0,
        0x30c,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_8e40,
            fields::high_process_set_last_greeted(Ptr, Ptr)
        ))
        .family(&AI),
        2,
        0,
        0x30c,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_8f10, fields::high_process_get_greeting_flag(Ptr) -> u8))
            .family(&AI),
        1,
        0,
        0x32c,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_8f30,
            fields::high_process_set_greeting_flag(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0x32c,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_8f50, fields::high_process_get_sound_delay(Ptr) -> f32))
            .family(&AI),
        1,
        0,
        0x310,
        true,
    );
    check_object(
        Diff::new(entry!(
            0x008d_8f70,
            fields::high_process_set_sound_delay(Ptr, f32)
        ))
        .family(&AI),
        2,
        0,
        0x310,
        true,
    );
    check_object(
        Diff::new(entry!(0x008d_8f90, fields::high_process_get_greeting_timer(Ptr) -> f32))
            .family(&AI),
        1,
        0,
        0x330,
        true,
    );
    check_object(
        Diff::new(entry!(
            0x008d_8fb0,
            fields::high_process_set_greeting_timer(Ptr, f32)
        ))
        .family(&AI),
        2,
        0,
        0x330,
        true,
    );
    check_object(
        Diff::new(entry!(0x008d_8fd0, fields::high_process_get_detect_alert(Ptr) -> u8))
            .family(&AI),
        1,
        0,
        0x349,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_8ff0,
            fields::high_process_set_detect_alert(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0x349,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_9010, fields::high_process_get_idle_timer(Ptr) -> f32)).family(&AI),
        1,
        0,
        0x334,
        true,
    );
}

#[test]
fn object_from_008d9030() {
    check_object(
        Diff::new(entry!(
            0x008d_9030,
            fields::high_process_set_idle_timer(Ptr, f32)
        ))
        .family(&AI),
        2,
        0,
        0x334,
        true,
    );
    check_object(
        Diff::new(entry!(0x008d_9050, fields::high_process_continuing_packagefor_pc(Ptr) -> u8))
            .family(&AI),
        1,
        0,
        0x374,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_9070,
            fields::high_process_set_continuing_package(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0x374,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_9090, fields::high_process_get_aware_player_timer(Ptr) -> f32))
            .family(&AI),
        1,
        0,
        0x34c,
        true,
    );
    check_object(
        Diff::new(entry!(
            0x008d_90e0,
            fields::high_process_set_breath_timer(Ptr, f32)
        ))
        .family(&AI),
        2,
        0,
        0x33c,
        true,
    );
    check_object(
        Diff::new(entry!(0x008d_9100, fields::high_process_get_breath_timer(Ptr) -> f32))
            .family(&AI),
        1,
        0,
        0x33c,
        true,
    );
    check_object(
        Diff::new(entry!(
            0x008d_9120,
            fields::high_process_set_package_end_timer_value(Ptr, f32)
        ))
        .family(&AI),
        2,
        0,
        0x378,
        true,
    );
    check_object(
        Diff::new(
            entry!(0x008d_9140, fields::high_process_get_package_end_timer_value(Ptr) -> f32),
        )
        .family(&AI),
        1,
        0,
        0x378,
        true,
    );
    check_object(
        Diff::new(entry!(
            0x008d_9160,
            fields::high_process_set_animation_active_flag(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0x375,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_9180, fields::high_process_get_movement_stoped(Ptr) -> u8))
            .family(&AI),
        1,
        0,
        0x3a0,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_91a0,
            fields::high_process_clear_movement_stoped(Ptr)
        ))
        .family(&AI),
        1,
        0,
        0x3a0,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_91c0,
            fields::high_process_set_currently_reanimating(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0x3b9,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_9200, fields::high_process_get_waitingfor_lip_file(Ptr) -> u8))
            .family(&AI),
        1,
        0,
        0x3d0,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_9220,
            fields::high_process_set_waitingfor_lip_file(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0x3d0,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_9240, fields::high_process_get_lip_anim(Ptr) -> Ptr)).family(&AI),
        1,
        0,
        0x3cc,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_9260,
            fields::high_process_set_lip_anim(Ptr, u32)
        ))
        .family(&AI),
        2,
        0,
        0x3cc,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_9280,
            fields::high_process_set_lip_file_failed(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0x3d1,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_92a0, fields::high_process_get_lip_file_failed(Ptr) -> u8))
            .family(&AI),
        1,
        0,
        0x3d1,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_92c0, fields::high_process_get_lip_quequed(Ptr) -> u8)).family(&AI),
        1,
        0,
        0x348,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_92e0,
            fields::high_process_set_lip_quequed(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0x348,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_9300, fields::high_process_get_current_muzzle_flash(Ptr) -> Ptr))
            .family(&AI),
        1,
        0,
        0x3d4,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_9320, fields::high_process_get_social_talk_timer(Ptr) -> f32))
            .family(&AI),
        1,
        0,
        0x2c8,
        true,
    );
    check_object(
        Diff::new(entry!(
            0x008d_9340,
            fields::high_process_set_social_talk_timer(Ptr, f32)
        ))
        .family(&AI),
        2,
        0,
        0x2c8,
        true,
    );
    check_object(
        Diff::new(
            entry!(0x008d_9390, fields::high_process_get_actors_detection_event(Ptr, u32) -> Ptr),
        )
        .family(&AI),
        2,
        0,
        0x3dc,
        false,
    );
}

#[test]
fn object_from_008d93f0() {
    check_object(
        Diff::new(entry!(0x008d_93f0, fields::high_process_get_detection_timer(Ptr) -> f32))
            .family(&AI),
        1,
        0,
        0x2f8,
        true,
    );
    check_object(
        Diff::new(entry!(
            0x008d_9410,
            fields::high_process_set_current_process_idle(Ptr, u32)
        ))
        .family(&AI),
        2,
        0,
        0x350,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x008d_9430, fields::high_process_get_finishing_combat_package(Ptr) -> u8),
        )
        .family(&AI),
        1,
        0,
        0x3e0,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_9450,
            fields::high_process_set_finishing_combat_package(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0x3e0,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_9490,
            fields::high_process_set_detection_timer(Ptr, f32)
        ))
        .family(&AI),
        2,
        0,
        0x2f8,
        true,
    );
    check_object(
        Diff::new(entry!(0x008d_94b0, fields::high_process_get_actor_light_level(Ptr) -> f32))
            .family(&AI),
        1,
        0,
        0x3c4,
        true,
    );
    check_object(
        Diff::new(entry!(0x008d_9530, fields::high_process_get_talkingto_pc(Ptr) -> u8))
            .family(&AI),
        1,
        0,
        0x364,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_9550,
            fields::high_process_set_talkingto_pc(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0x364,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_9590, fields::high_process_get_detection_modifier(Ptr) -> f32))
            .family(&AI),
        1,
        0,
        0x3bc,
        true,
    );
    check_object(
        Diff::new(
            entry!(0x008d_95b0, fields::high_process_get_detection_modifier_timer(Ptr) -> f32),
        )
        .family(&AI),
        1,
        0,
        0x3c0,
        true,
    );
    check_object(
        Diff::new(entry!(
            0x008d_9630,
            fields::high_process_set_need_talk_player(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0x445,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_9650, fields::high_process_get_need_talk_player(Ptr) -> u8))
            .family(&AI),
        1,
        0,
        0x445,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_9670, fields::high_process_get_subtitle_item(Ptr) -> Ptr))
            .family(&AI),
        1,
        0,
        0x454,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_9690,
            fields::high_process_set_subtitle_item(Ptr, u32)
        ))
        .family(&AI),
        2,
        0,
        0x454,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x008d_9700,
            fields::high_process_set_planted_explosive(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0x444,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_9720, fields::high_process_get_planted_explosive(Ptr) -> u8))
            .family(&AI),
        1,
        0,
        0x444,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x008d_9740, fields::high_process_get_head_track_change_timer(Ptr) -> f32),
        )
        .family(&AI),
        1,
        0,
        0x418,
        true,
    );
    check_object(
        Diff::new(entry!(
            0x008d_9760,
            fields::high_process_set_head_track_change_timer(Ptr, f32)
        ))
        .family(&AI),
        2,
        0,
        0x418,
        true,
    );
    check_object(
        Diff::new(entry!(0x008d_ade0, fields::read_u32_008dade0(Ptr) -> bool)).family(&AI),
        1,
        0,
        0x1c,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_bd80, fields::write_f32_008dbd80(Ptr, f32))).family(&AI),
        2,
        0,
        0xd8,
        true,
    );
    check_object(
        Diff::new(entry!(0x008d_d880, fields::write_u8_008dd880(Ptr))).family(&AI),
        1,
        0,
        0x6cc,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_efe0, fields::read_u8_008defe0(Ptr) -> u8)).family(&AI),
        1,
        0,
        0x6cc,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_f020, fields::read_u8_008df020(Ptr) -> u8)).family(&AI),
        1,
        0,
        0x94,
        false,
    );
    check_object(
        Diff::new(entry!(0x008d_f040, fields::read_u8_008df040(Ptr) -> u8)).family(&AI),
        1,
        0,
        0x80,
        false,
    );
}

#[test]
fn object_from_008df1c0() {
    check_object(
        Diff::new(entry!(0x008d_f1c0, fields::write_u8_008df1c0(Ptr, u8))).family(&AI),
        2,
        0,
        0xa1,
        false,
    );
    check_object(
        Diff::new(entry!(0x008e_0ab0, fields::write_u8_008e0ab0(Ptr, u8))).family(&AI),
        2,
        0,
        0x9f,
        false,
    );
    check_object(
        Diff::new(entry!(0x008e_30e0, fields::read_u16_008e30e0(Ptr) -> bool)).family(&AI),
        1,
        0,
        0x24,
        false,
    );
    check_object(
        Diff::new(entry!(0x008e_3100, fields::read_u16_008e3100(Ptr) -> bool)).family(&AI),
        1,
        0,
        0x24,
        false,
    );
    check_object(
        Diff::new(entry!(0x008e_3120, fields::read_u16_008e3120(Ptr) -> bool)).family(&AI),
        1,
        0,
        0x24,
        false,
    );
    check_object(
        Diff::new(entry!(0x008e_7c50, fields::write_u8_008e7c50(Ptr, u8))).family(&AI),
        2,
        0,
        0x9c,
        false,
    );
    check_object(
        Diff::new(entry!(0x008e_95a0, fields::read_u8_008e95a0(Ptr) -> u8)).family(&AI),
        1,
        0,
        0xbd,
        false,
    );
    check_object(
        Diff::new(entry!(0x008e_95c0, fields::read_u8_008e95c0(Ptr) -> u8)).family(&AI),
        1,
        0,
        0xbf,
        false,
    );
    check_object(
        Diff::new(entry!(0x008e_95e0, fields::read_u8_008e95e0(Ptr) -> u8)).family(&AI),
        1,
        0,
        0xc0,
        false,
    );
    check_object(
        Diff::new(entry!(0x008e_9600, fields::write_u8_008e9600(Ptr, u8))).family(&AI),
        2,
        0,
        0xc2,
        false,
    );
    check_object(
        Diff::new(entry!(0x008e_9620, fields::read_u8_008e9620(Ptr) -> u8)).family(&AI),
        1,
        0,
        0xc2,
        false,
    );
    check_object(
        Diff::new(entry!(0x008e_ea80, fields::read_u16_008eea80(Ptr) -> bool)).family(&AI),
        1,
        0,
        0x24,
        false,
    );
    check_object(
        Diff::new(entry!(0x008f_21d0, fields::read_u16_008f21d0(Ptr) -> u16)).family(&AI),
        1,
        0,
        0x12,
        false,
    );
    check_object(
        Diff::new(entry!(0x008f_6630, fields::write_u8_008f6630(Ptr, u8))).family(&AI),
        2,
        0,
        0xc5,
        false,
    );
    check_object(
        Diff::new(entry!(0x008f_7710, fields::middle_high_process_get_alpha_mult(Ptr) -> f32))
            .family(&AI),
        1,
        0,
        0x170,
        true,
    );
    check_object(
        Diff::new(entry!(0x008f_9100, fields::read_u8_008f9100(Ptr) -> u8)).family(&AI),
        1,
        0,
        0xe,
        false,
    );
    check_object(
        Diff::new(entry!(0x008f_9120, fields::read_u8_008f9120(Ptr) -> u8)).family(&AI),
        1,
        0,
        0xf,
        false,
    );
    check_object(
        Diff::new(entry!(0x008f_9140, fields::read_u16_008f9140(Ptr) -> u16)).family(&AI),
        1,
        0,
        0x14,
        false,
    );
    check_object(
        Diff::new(entry!(0x008f_9160, fields::read_u16_008f9160(Ptr) -> u16)).family(&AI),
        1,
        0,
        0x16,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0090_0e40,
            fields::high_process_set_has_healing_spells(Ptr, u32)
        ))
        .family(&AI),
        2,
        0,
        0x3ac,
        false,
    );
    check_object(
        Diff::new(entry!(0x0090_0e60, fields::high_process_get_has_healing_spells(Ptr) -> u32))
            .family(&AI),
        1,
        0,
        0x3ac,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0090_0e80,
            fields::high_process_set_has_healing_potions(Ptr, u32)
        ))
        .family(&AI),
        2,
        0,
        0x3b0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0090_0ea0, fields::high_process_get_has_healing_potions(Ptr) -> u32))
            .family(&AI),
        1,
        0,
        0x3b0,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x0090_14a0, fields::high_process_can_set_combat_head_track_target(Ptr) -> bool),
        )
        .family(&AI),
        1,
        0,
        0x414,
        false,
    );
}

#[test]
fn object_from_00901c50() {
    check_object(
        Diff::new(entry!(0x0090_1c50, fields::read_u16_00901c50(Ptr) -> bool)).family(&AI),
        1,
        0,
        0x24,
        false,
    );
    check_object(
        Diff::new(entry!(0x0090_26a0, fields::write_u32_009026a0(Ptr))).family(&AI),
        1,
        0,
        0xc,
        false,
    );
    check_object(
        Diff::new(entry!(0x0090_5230, fields::read_i32_00905230(Ptr) -> i32)).family(&AI),
        1,
        0,
        0x1fc,
        false,
    );
    check_object(
        Diff::new(entry!(0x0090_5670, fields::write_u32_00905670(Ptr) -> Ptr)).family(&AI),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0090_59f0, fields::write_u32_009059f0(Ptr) -> Ptr)).family(&AI),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0090_6110, fields::write_u32_00906110(Ptr))).family(&AI),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0091_5d20,
            fields::middle_high_process_set_want_weapon_drawn(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0x134,
        false,
    );
    check_object(
        Diff::new(entry!(0x0092_0fb0, fields::write_u32_00920fb0(u32, u32))).family(&AI),
        2,
        0,
        0x1ac,
        false,
    );
    check_object(
        Diff::new(entry!(0x0092_2b40, fields::middle_high_process_has_been_attacked(Ptr) -> u8))
            .family(&AI),
        1,
        0,
        0x1da,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0092_2b60,
            fields::middle_high_process_set_been_attacked(Ptr, u8)
        ))
        .family(&AI),
        2,
        0,
        0x1da,
        false,
    );
    check_object(
        Diff::new(entry!(0x0092_9220, fields::write_u32_00929220(u32, u32))).family(&AI),
        2,
        0,
        0x6a4,
        false,
    );
    check_object(
        Diff::new(entry!(0x0092_9240, fields::write_f32_00929240(u32, f32))).family(&AI),
        2,
        0,
        0x34,
        true,
    );
    check_object(
        Diff::new(entry!(0x0092_9d20, fields::read_u8_00929d20(u32) -> bool)).family(&AI),
        1,
        0,
        4,
        false,
    );
    check_object(
        Diff::new(entry!(0x0093_9860, fields::write_u32_00939860(Ptr, u32))).family(&AI),
        2,
        0,
        0x604,
        false,
    );
    check_object(
        Diff::new(entry!(0x0093_c1e0, fields::read_u8_0093c1e0(Ptr) -> bool)).family(&AI),
        1,
        0,
        0x66d,
        false,
    );
    check_object(
        Diff::new(entry!(0x0093_db40, fields::read_u8_0093db40(Ptr) -> bool)).family(&AI),
        1,
        0,
        0x66d,
        false,
    );
    check_object(
        Diff::new(entry!(0x0093_e4f0, fields::read_u32_0093e4f0(Ptr) -> u32)).family(&AI),
        1,
        0,
        0x634,
        false,
    );
    check_object(
        Diff::new(entry!(0x0094_42c0, fields::read_u32_009442c0(Ptr) -> bool)).family(&AI),
        1,
        0,
        0x12c,
        false,
    );
    check_object(
        Diff::new(entry!(0x0094_db80, fields::write_u8_0094db80(Ptr, u8))).family(&AI),
        2,
        0,
        0x1a,
        false,
    );
    check_object(
        Diff::new(entry!(0x0095_3f60, fields::read_u8_00953f60(Ptr) -> bool)).family(&AI),
        1,
        0,
        0x6d8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0095_3fb0, fields::read_u8_00953fb0(Ptr) -> u8)).family(&AI),
        1,
        0,
        0x6e8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0095_3fd0, fields::write_u8_00953fd0(Ptr, u8))).family(&AI),
        2,
        0,
        0x6e8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0095_90d0, fields::write_u8_009590d0(Ptr, u8))).family(&AI),
        2,
        0,
        0xe39,
        false,
    );
    check_object(
        Diff::new(entry!(0x0096_1260, fields::read_u32_00961260(Ptr) -> u32)).family(&AI),
        1,
        0,
        0x608,
        false,
    );
}

#[test]
fn object_from_00961f30() {
    check_object(
        Diff::new(entry!(0x0096_1f30, fields::write_u8_00961f30(Ptr, u8))).family(&AI),
        2,
        0,
        0x54,
        false,
    );
    check_object(
        Diff::new(entry!(0x0096_1f50, fields::write_u8_00961f50(Ptr, u8))).family(&AI),
        2,
        0,
        7,
        false,
    );
    check_object(
        Diff::new(entry!(0x0096_1f70, fields::write_u8_00961f70(Ptr, u8))).family(&AI),
        2,
        0,
        6,
        false,
    );
    check_object(
        Diff::new(entry!(0x0097_9260, fields::read_f32_00979260(Ptr) -> f32)).family(&AI),
        1,
        0,
        0xd4,
        true,
    );
    check_object(
        Diff::new(entry!(0x0097_ae90, fields::read_u32_0097ae90(Ptr) -> u32)).family(&AI),
        1,
        0,
        0xbc,
        false,
    );
    check_object(
        Diff::new(entry!(0x0097_b050, fields::read_u32_0097b050(Ptr) -> u32)).family(&AI),
        1,
        0,
        0xe4,
        false,
    );
    check_object(
        Diff::new(entry!(0x0097_b960, fields::read_u8_0097b960(Ptr) -> u8)).family(&AI),
        1,
        0,
        0x76,
        false,
    );
    check_object(
        Diff::new(entry!(0x0097_cd10, fields::write_u8_0097cd10(Ptr, u8))).family(&AI),
        2,
        0,
        0x72,
        false,
    );
    check_object(
        Diff::new(entry!(0x0097_f2f0, fields::read_u8_0097f2f0(Ptr) -> u8)).family(&AI),
        1,
        0,
        0x70,
        false,
    );
    check_object(
        Diff::new(entry!(0x0097_f450, fields::write_u8_0097f450(Ptr, u8))).family(&AI),
        2,
        0,
        0x77,
        false,
    );
    check_object(
        Diff::new(entry!(0x0097_fb20, fields::read_u8_0097fb20(Ptr) -> u8)).family(&AI),
        1,
        0,
        0x71,
        false,
    );
    check_object(
        Diff::new(entry!(0x0097_fb60, fields::read_u32_0097fb60(Ptr) -> u32)).family(&AI),
        1,
        0,
        0xe8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0098_0070, fields::read_u32_00980070(Ptr) -> u32)).family(&AI),
        1,
        0,
        0xf4,
        false,
    );
    check_object(
        Diff::new(entry!(0x0098_1300, fields::read_u32_00981300(Ptr) -> bool)).family(&AI),
        1,
        0,
        0x1c,
        false,
    );
    check_object(
        Diff::new(entry!(0x0098_1320, fields::read_u16_00981320(Ptr) -> bool)).family(&AI),
        1,
        0,
        0x24,
        false,
    );
    check_object(
        Diff::new(entry!(0x0098_2bc0, fields::read_u8_00982bc0(Ptr) -> u8)).family(&AI),
        1,
        0,
        0x15,
        false,
    );
    check_object(
        Diff::new(entry!(0x0098_3400, fields::write_u8_00983400(Ptr, u8))).family(&AI),
        2,
        0,
        0x16,
        false,
    );
    check_object(
        Diff::new(entry!(0x0098_4270, fields::read_u8_00984270(Ptr) -> u8)).family(&AI),
        1,
        0,
        0x608,
        false,
    );
    check_object(
        Diff::new(entry!(0x0098_4f60, fields::write_u32_00984f60(u32, u32))).family(&AI),
        2,
        0,
        0x18,
        false,
    );
    check_object(
        Diff::new(entry!(0x0098_adb0, fields::write_f32_0098adb0(Ptr, f32))).family(&AI),
        2,
        0,
        0x48,
        true,
    );
    check_object(
        Diff::new(entry!(0x0099_4ef0, fields::write_u32_00994ef0(Ptr, u32))).family(&AI),
        2,
        0,
        0xa4,
        false,
    );
    check_object(
        Diff::new(entry!(0x0099_5760, fields::write_u32_00995760(Ptr) -> Ptr)).family(&AI),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0099_62d0, fields::read_u32_009962d0(Ptr) -> u32)).family(&AI),
        1,
        0,
        0x2050,
        false,
    );
    check_object(
        Diff::new(entry!(0x0099_89f0, fields::read_u8_009989f0(u32) -> u8)).family(&AI),
        1,
        0,
        0xc7,
        false,
    );
}

#[test]
fn object_from_00998a10() {
    check_object(
        Diff::new(entry!(0x0099_8a10, fields::read_u8_00998a10(u32) -> u8)).family(&AI),
        1,
        0,
        0xc5,
        false,
    );
    check_object(
        Diff::new(entry!(0x0099_8a30, fields::read_u8_00998a30(u32) -> u8)).family(&AI),
        1,
        0,
        0xd4,
        false,
    );
    check_object(
        Diff::new(entry!(0x0099_c1f0, fields::read_u8_0099c1f0(u32) -> u8)).family(&AI),
        1,
        0,
        0x4c,
        false,
    );
    check_object(
        Diff::new(entry!(0x0099_e040, fields::read_f32_0099e040(Ptr) -> f32)).family(&AI),
        1,
        0,
        0xbc,
        true,
    );
    check_object(
        Diff::new(entry!(0x009a_1260, fields::read_f32_009a1260(Ptr) -> f32)).family(&AI),
        1,
        0,
        0xc8,
        true,
    );
    check_object(
        Diff::new(entry!(0x009a_ad40, fields::read_u8_009aad40(Ptr) -> bool)).family(&AI),
        1,
        0,
        0x73,
        false,
    );
    check_object(
        Diff::new(entry!(0x009a_cce0, fields::read_u32_009acce0(Ptr) -> Ptr)).family(&AI),
        1,
        0,
        0xc8,
        false,
    );
    check_object(
        Diff::new(entry!(0x009b_0900, fields::read_u32_009b0900(Ptr) -> Ptr)).family(&AI),
        1,
        0,
        0xe0,
        false,
    );
    check_object(
        Diff::new(entry!(0x009b_0bd0, fields::read_f32_009b0bd0(Ptr) -> f32)).family(&AI),
        1,
        0,
        0x74,
        true,
    );
    check_object(Diff::new(entry!(0x009b_6600, fields::middle_high_process_get_weapon_enchantment_visuals(Ptr) -> Ptr)).family(&AI), 1, 0,0x16c, false);
    check_object(
        Diff::new(entry!(0x009b_73b0, fields::read_u8_009b73b0(Ptr) -> u8)).family(&AI),
        1,
        0,
        0x1c8,
        false,
    );
    check_object(
        Diff::new(entry!(0x009b_88a0, fields::low_process_get_death_time(Ptr) -> f32)).family(&AI),
        1,
        0,
        0xa8,
        true,
    );
    check_object(
        Diff::new(entry!(0x009b_88c0, fields::low_process_get_tracked_damage(Ptr) -> f32))
            .family(&AI),
        1,
        0,
        0xac,
        true,
    );
    check_object(
        Diff::new(entry!(0x009c_8600, fields::read_u32_009c8600(Ptr) -> bool)).family(&AI),
        1,
        0,
        0x44,
        false,
    );
    check_object(
        Diff::new(entry!(0x009c_8620, fields::read_u32_009c8620(Ptr) -> bool)).family(&AI),
        1,
        0,
        0x44,
        false,
    );
    check_object(
        Diff::new(entry!(0x009c_9900, fields::write_u8_009c9900(Ptr, u8))).family(&AI),
        2,
        0,
        0x76,
        false,
    );
    check_object(
        Diff::new(entry!(0x009c_a6c0, fields::write_u32_009ca6c0(Ptr))).family(&AI),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x009c_aae0, fields::write_u32_009caae0(Ptr))).family(&AI),
        1,
        0,
        8,
        false,
    );
    check_object(
        Diff::new(entry!(0x009c_b440, fields::write_u8_009cb440(Ptr, u8))).family(&AI),
        2,
        0,
        0x73,
        false,
    );
    check_object(
        Diff::new(entry!(0x009c_dac0, fields::read_f32_009cdac0(Ptr) -> f32)).family(&AI),
        1,
        0,
        0x60,
        true,
    );
    check_object(
        Diff::new(entry!(0x009c_dae0, fields::read_f32_009cdae0(Ptr) -> f32)).family(&AI),
        1,
        0,
        0x64,
        true,
    );
    check_object(
        Diff::new(entry!(0x009c_efb0, fields::read_u8_009cefb0(u32) -> bool)).family(&AI),
        1,
        0,
        0xf9,
        false,
    );
    check_object(
        Diff::new(entry!(0x009d_09f0, fields::write_u8_009d09f0(u32, u8))).family(&AI),
        2,
        0,
        0xc6,
        false,
    );
    check_object(
        Diff::new(entry!(0x009d_0a10, fields::write_u8_009d0a10(u32, u8))).family(&AI),
        2,
        0,
        0x142,
        false,
    );
}

#[test]
fn object_from_009d4f30() {
    check_object(
        Diff::new(entry!(0x009d_4f30, fields::write_u8_009d4f30(u32))).family(&AI),
        1,
        0,
        0x188,
        false,
    );
    check_object(
        Diff::new(entry!(0x009d_7c60, fields::read_u8_009d7c60(Ptr) -> u8)).family(&AI),
        1,
        0,
        0xe1,
        false,
    );
    check_object(
        Diff::new(entry!(0x009d_8d00, fields::write_u32_009d8d00(Ptr, u32))).family(&AI),
        2,
        0,
        0xec,
        false,
    );
    check_object(
        Diff::new(entry!(0x009d_8d20, fields::read_u32_009d8d20(Ptr) -> u32)).family(&AI),
        1,
        0,
        0xec,
        false,
    );
    check_object(
        Diff::new(entry!(0x009e_16c0, fields::write_u8_009e16c0(Ptr))).family(&AI),
        1,
        0,
        0xa0,
        false,
    );
    check_object(
        Diff::new(entry!(0x009e_20a0, fields::read_u8_009e20a0(Ptr) -> u8)).family(&AI),
        1,
        0,
        0x9f,
        false,
    );
    check_object(
        Diff::new(entry!(0x009e_32d0, fields::read_u32_009e32d0(Ptr) -> u32)).family(&AI),
        1,
        0,
        0x38,
        false,
    );
    check_object(
        Diff::new(entry!(0x009e_8670, fields::read_u8_009e8670(Ptr) -> u8)).family(&AI),
        1,
        0,
        0x9c,
        false,
    );
    check_object(
        Diff::new(entry!(0x009e_e020, fields::middle_high_process_get_bs_bound(Ptr) -> Ptr))
            .family(&AI),
        1,
        0,
        0x224,
        false,
    );
}

#[test]
fn global_from_008d4ca0() {
    check_global(
        Diff::new(entry!(0x008d_4ca0, fields::read_u32_008d4ca0() -> u32)).family(&AI),
        0,
        0x011c_6250,
        false,
    );
    check_global(
        Diff::new(entry!(0x008d_4cb0, fields::read_u32_008d4cb0() -> u32)).family(&AI),
        0,
        0x011c_6258,
        false,
    );
    check_global(
        Diff::new(entry!(0x008f_21c0, fields::read_u8_008f21c0() -> u8)).family(&AI),
        0,
        0x011d_c034,
        false,
    );
    check_global(
        Diff::new(entry!(0x0092_0b60, fields::read_u32_00920b60() -> u32)).family(&AI),
        0,
        0x011c_61b0,
        false,
    );
    check_global(
        Diff::new(entry!(0x0092_0b70, fields::read_u32_00920b70() -> u32)).family(&AI),
        0,
        0x011c_61b8,
        false,
    );
    check_global(
        Diff::new(entry!(0x0093_ccd0, fields::read_u32_0093ccd0() -> u32)).family(&AI),
        0,
        0x011c_358c,
        false,
    );
    check_global(
        Diff::new(entry!(0x0094_43f0, fields::read_f32_009443f0() -> f32)).family(&AI),
        0,
        0x011a_c3a4,
        true,
    );
    check_global(
        Diff::new(entry!(0x0094_dba0, fields::read_u8_0094dba0() -> u8)).family(&AI),
        0,
        0x011c_7a5a,
        false,
    );
    check_global(
        Diff::new(entry!(0x0094_eac0, fields::read_u32_0094eac0() -> u32)).family(&AI),
        0,
        0x011c_61a8,
        false,
    );
    check_global(
        Diff::new(entry!(0x0094_ead0, fields::read_u32_0094ead0() -> u32)).family(&AI),
        0,
        0x011c_6264,
        false,
    );
    check_global(
        Diff::new(entry!(0x0094_eae0, fields::read_u32_0094eae0() -> u32)).family(&AI),
        0,
        0x011c_626c,
        false,
    );
    check_global(
        Diff::new(entry!(0x0094_eb30, fields::read_u32_0094eb30() -> u32)).family(&AI),
        0,
        0x011c_6270,
        false,
    );
    check_global(
        Diff::new(entry!(0x0095_0090, fields::read_u8_00950090(Ptr) -> u8)).family(&AI),
        1,
        0x011e_07b8,
        false,
    );
    check_global(
        Diff::new(entry!(0x0095_1900, fields::read_u8_00951900() -> u8)).family(&AI),
        0,
        0x011f_a00c,
        false,
    );
    check_global(
        Diff::new(entry!(0x0095_1910, fields::write_u8_00951910(u8))).family(&AI),
        1,
        0x011f_a00c,
        false,
    );
    check_global(
        Diff::new(entry!(0x0095_1920, fields::read_u32_00951920() -> u32)).family(&AI),
        0,
        0x011c_623c,
        false,
    );
    check_global(
        Diff::new(entry!(0x0095_1930, fields::read_u32_00951930() -> u32)).family(&AI),
        0,
        0x011c_6274,
        false,
    );
    check_global(
        Diff::new(entry!(
            0x0095_26a0,
            fields::player_character_set_god_mode(u8)
        ))
        .family(&AI),
        1,
        0x011e_07ba,
        false,
    );
    check_global(
        Diff::new(entry!(
            0x0095_26e0,
            fields::player_character_set_demigod_mode(u8)
        ))
        .family(&AI),
        1,
        0x011e_07bb,
        false,
    );
    check_global(
        Diff::new(entry!(0x0096_0510, fields::read_u32_00960510() -> u32)).family(&AI),
        0,
        0x011c_c5ec,
        false,
    );
    check_global(
        Diff::new(entry!(0x009c_7190, fields::write_u8_009c7190(u8))).family(&AI),
        1,
        0x011f_9424,
        false,
    );
    check_global(
        Diff::new(entry!(0x009c_86a0, fields::write_u8_009c86a0(u8))).family(&AI),
        1,
        0x0126_77cc,
        false,
    );
}
