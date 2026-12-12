use super::check_object;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::forms::{records, FORMS};

#[test]
fn object_from_00401660() {
    check_object(
        Diff::new(entry!(0x0040_1660, records::get_tes_file_m_actual_chunk_size(Ptr) -> u32))
            .family(&FORMS),
        1,
        0,
        0x25c,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0046_4d50,
            records::set_tes_data_handler_p_spotter_shader(Ptr, Ptr)
        ))
        .family(&FORMS),
        2,
        0,
        0x630,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0046_4d70,
            records::set_tes_data_handler_p_item_detected_shader(Ptr, Ptr)
        ))
        .family(&FORMS),
        2,
        0,
        0x634,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0046_4d90,
            records::set_tes_data_handler_p_cateye_mobile_shader(Ptr, Ptr)
        ))
        .family(&FORMS),
        2,
        0,
        0x638,
        false,
    );
    check_object(
        Diff::new(entry!(0x0047_1850, records::get_tes_file_i_master_count(Ptr) -> u32))
            .family(&FORMS),
        1,
        0,
        0x3fc,
        false,
    );
    check_object(
        Diff::new(entry!(0x0047_3250, records::get_tes_file_c_compile_index(Ptr) -> u8))
            .family(&FORMS),
        1,
        0,
        0x40c,
        false,
    );
    check_object(
        Diff::new(entry!(0x0047_5a90, records::stage_disable_object_set(Ptr) -> bool))
            .family(&FORMS),
        1,
        0,
        2,
        false,
    );
    check_object(
        Diff::new(entry!(0x0047_6a00, records::stage_cap_damage_set(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        2,
        false,
    );
    check_object(
        Diff::new(entry!(0x0047_6a20, records::stage_destroy_object_set(Ptr) -> bool))
            .family(&FORMS),
        1,
        0,
        2,
        false,
    );
    check_object(
        Diff::new(entry!(0x0048_93c0, records::set_tes_model_c_flags(Ptr, u8))).family(&FORMS),
        2,
        0,
        0x14,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0050_0a20,
            records::set_bgs_terminal_p_password(Ptr, u32)
        ))
        .family(&FORMS),
        2,
        0,
        0xa0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0050_1250, records::bgs_terminal_c_flags_bit_0_set(Ptr) -> bool))
            .family(&FORMS),
        1,
        0,
        0xa5,
        false,
    );
    check_object(
        Diff::new(entry!(0x0050_15d0, records::bgs_terminal_c_flags_bit_1_set(Ptr) -> bool))
            .family(&FORMS),
        1,
        0,
        0xa5,
        false,
    );
    check_object(
        Diff::new(entry!(0x0050_93f0, records::tes_furniture_can_sit_on(Ptr) -> bool))
            .family(&FORMS),
        1,
        0,
        0x90,
        false,
    );
    check_object(
        Diff::new(entry!(0x0050_9420, records::tes_furniture_can_sleep_on(Ptr) -> bool))
            .family(&FORMS),
        1,
        0,
        0x90,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0057_f890,
            records::set_tes_water_form_p_spell_item(Ptr, u32)
        ))
        .family(&FORMS),
        2,
        0,
        0x178,
        false,
    );
    check_object(
        Diff::new(entry!(0x0057_fed0, records::get_tes_water_form_p_spell_item(Ptr) -> u32))
            .family(&FORMS),
        1,
        0,
        0x178,
        false,
    );
    check_object(
        Diff::new(entry!(0x0058_0060, records::teswaterform_get_dangerous(Ptr) -> bool))
            .family(&FORMS),
        1,
        0,
        0x71,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0058_9f50,
            records::set_bgs_acoustic_space_e_env_type(Ptr, u32)
        ))
        .family(&FORMS),
        2,
        0,
        0x4c,
        false,
    );
    check_object(
        Diff::new(entry!(0x005f_6e60, records::tes_class_is_guard(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        0x54,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x005f_a310,
            records::set_tes_creature_p_body_part_data(Ptr, u32)
        ))
        .family(&FORMS),
        2,
        0,
        0x144,
        false,
    );
    check_object(
        Diff::new(entry!(0x005f_f1d0, records::tes_idle_form_c_anim_data_bit_7_set(Ptr) -> bool))
            .family(&FORMS),
        1,
        0,
        0x38,
        false,
    );
    check_object(
        Diff::new(entry!(0x005f_f200, records::tes_idle_form_c_anim_data_bit_6_set(Ptr) -> bool))
            .family(&FORMS),
        1,
        0,
        0x38,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0060_1c10,
            records::set_tesnpc_f_hair_length(Ptr, f32)
        ))
        .family(&FORMS),
        2,
        0,
        0x1bc,
        true,
    );
}

#[test]
fn object_from_00602130() {
    check_object(
        Diff::new(entry!(0x0060_2130, records::get_tesnpc_f_hair_length(Ptr) -> f32))
            .family(&FORMS),
        1,
        0,
        0x1bc,
        true,
    );
    check_object(
        Diff::new(entry!(0x0060_31e0, records::set_tesnpc_p_hair(Ptr, Ptr))).family(&FORMS),
        2,
        0,
        0x1b8,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0060_3200,
            records::set_tesnpc_p_eye_color(Ptr, Ptr)
        ))
        .family(&FORMS),
        2,
        0,
        0x1c0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0060_53f0, records::set_tesnpc_f_weight(Ptr, f32))).family(&FORMS),
        2,
        0,
        0x1f8,
        true,
    );
    check_object(
        Diff::new(entry!(0x0060_7950, records::get_tesnpc_p_combat_style(Ptr) -> Ptr))
            .family(&FORMS),
        1,
        0,
        0x1d4,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0060_7970,
            records::set_tesnpc_p_combat_style(Ptr, Ptr)
        ))
        .family(&FORMS),
        2,
        0,
        0x1d4,
        false,
    );
    check_object(
        Diff::new(entry!(0x0061_74b0, records::get_tes_response_uc_response_id(Ptr) -> u8))
            .family(&FORMS),
        1,
        0,
        0xc,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0061_cc40,
            records::set_tes_response_p_next(Ptr, u32)
        ))
        .family(&FORMS),
        2,
        0,
        0x28,
        false,
    );
    check_object(
        Diff::new(entry!(0x0067_8ca0, records::package_location_get_loc_type(Ptr) -> i32))
            .family(&FORMS),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0085_7230,
            records::set_tes_save_load_game_m_p_currently_saving_form_header(Ptr, Ptr)
        ))
        .family(&FORMS),
        2,
        0,
        0x88,
        false,
    );
}
