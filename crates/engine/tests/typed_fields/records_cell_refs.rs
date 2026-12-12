use super::check_object;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::cell_refs::{records, CELL_REFS};

#[test]
fn object_from_00437730() {
    check_object(
        Diff::new(entry!(
            0x0043_7730,
            records::set_extra_say_to_topic_info_p_topic(Ptr, u32)
        ))
        .family(&CELL_REFS),
        2,
        0,
        0x10,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0044_2630,
            records::set_background_clone_thread_b_exit(Ptr)
        ))
        .family(&CELL_REFS),
        1,
        0,
        0x30,
        false,
    );
    check_object(
        Diff::new(entry!(0x004e_3cc0, records::get_tes_water_form_f_fresnel_amount(Ptr) -> f32))
            .family(&CELL_REFS),
        1,
        0,
        0x9c,
        true,
    );
    check_object(
        Diff::new(entry!(0x004e_3ce0, records::get_tes_water_form_f_fog_amount(Ptr) -> f32))
            .family(&CELL_REFS),
        1,
        0,
        0x108,
        true,
    );
    check_object(
        Diff::new(
            entry!(0x004e_3d00, records::get_tes_water_form_f_underwater_fog_dist_near(Ptr) -> f32),
        )
        .family(&CELL_REFS),
        1,
        0,
        0x114,
        true,
    );
    check_object(
        Diff::new(entry!(0x004e_3d20, records::get_tes_water_form_f_light_radius(Ptr) -> f32))
            .family(&CELL_REFS),
        1,
        0,
        0x128,
        true,
    );
    check_object(
        Diff::new(entry!(0x004e_3d40, records::get_tes_water_form_f_light_brightness(Ptr) -> f32))
            .family(&CELL_REFS),
        1,
        0,
        0x12c,
        true,
    );
    check_object(
        Diff::new(entry!(0x004e_45c0, records::get_tes_water_form_f_height_uv_scale0(Ptr) -> f32))
            .family(&CELL_REFS),
        1,
        0,
        0x130,
        true,
    );
    check_object(
        Diff::new(
            entry!(0x004e_45e0, records::get_tes_water_form_f_noise_wind_direction0(Ptr) -> f32),
        )
        .family(&CELL_REFS),
        1,
        0,
        0xe8,
        true,
    );
    check_object(
        Diff::new(
            entry!(0x004e_4600, records::get_tes_water_form_f_noise_wind_direction2(Ptr) -> f32),
        )
        .family(&CELL_REFS),
        1,
        0,
        0xf0,
        true,
    );
    check_object(
        Diff::new(entry!(0x004e_4620, records::get_tes_water_form_f_noise_wind_speed1(Ptr) -> f32))
            .family(&CELL_REFS),
        1,
        0,
        0xf8,
        true,
    );
    check_object(
        Diff::new(
            entry!(0x004e_4640, records::get_tes_water_form_b_reset_noise_texture(Ptr) -> u8),
        )
        .family(&CELL_REFS),
        1,
        0,
        0x190,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x004e_4660,
            records::set_tes_water_form_b_reset_noise_texture(Ptr, u8)
        ))
        .family(&CELL_REFS),
        2,
        0,
        0x190,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x004f_d380, records::tes_world_space_get_parent_world_simple(Ptr) -> Ptr),
        )
        .family(&CELL_REFS),
        1,
        0,
        0x70,
        false,
    );
    check_object(
        Diff::new(entry!(0x0054_3c30, records::get_tes_object_cell_c_cell_flags(Ptr) -> u8))
            .family(&CELL_REFS),
        1,
        0,
        0x24,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x0054_4420, records::tes_object_cell_c_cell_flags_bit_6_set(Ptr) -> bool),
        )
        .family(&CELL_REFS),
        1,
        0,
        0x24,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0054_6a00,
            records::set_tes_object_cell_i_queued_ref_count(Ptr)
        ))
        .family(&CELL_REFS),
        1,
        0,
        0xa4,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0054_6a20,
            records::set_tes_object_cell_i_critical_queued_ref_count(Ptr)
        ))
        .family(&CELL_REFS),
        1,
        0,
        0xa0,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x0054_8700, records::tes_object_cell_i_form_flags_bit_28_set(Ptr) -> bool),
        )
        .family(&CELL_REFS),
        1,
        0,
        8,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x0055_8b40, records::get_tes_object_cell_p_lighting_template(Ptr) -> u32),
        )
        .family(&CELL_REFS),
        1,
        0,
        0xd8,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0055_8b60,
            records::set_tes_object_cell_p_lighting_template(Ptr, Ptr)
        ))
        .family(&CELL_REFS),
        2,
        0,
        0xd8,
        false,
    );
    check_object(Diff::new(entry!(0x0055_8b80, records::get_tes_object_cell_i_lighting_template_inheritance_flags(Ptr, u32) -> bool)).family(&CELL_REFS), 2, 0, 0xdc, false);
    check_object(
        Diff::new(entry!(
            0x0058_4150,
            records::set_tes_world_space_f_lod_water_height(Ptr, f32)
        ))
        .family(&CELL_REFS),
        2,
        0,
        0x7c,
        true,
    );
    check_object(
        Diff::new(entry!(
            0x0058_4bc0,
            records::set_tes_world_space_p_encounter_zone(Ptr, Ptr)
        ))
        .family(&CELL_REFS),
        2,
        0,
        0xd0,
        false,
    );
}

#[test]
fn object_from_00586110() {
    check_object(
        Diff::new(entry!(
            0x0058_6110,
            records::set_tes_world_space_f_default_land_height(Ptr, f32)
        ))
        .family(&CELL_REFS),
        2,
        0,
        0xc8,
        true,
    );
    check_object(
        Diff::new(entry!(
            0x0058_6130,
            records::set_tes_world_space_f_default_water_height(Ptr, f32)
        ))
        .family(&CELL_REFS),
        2,
        0,
        0xcc,
        true,
    );
    check_object(
        Diff::new(entry!(0x0058_6150, records::get_tes_world_space_p_music_type(Ptr) -> Ptr))
            .family(&CELL_REFS),
        1,
        0,
        0x9c,
        false,
    );
    check_object(
        Diff::new(entry!(0x0058_61b0, records::tes_world_space_c_flags_bit_0_set(Ptr) -> bool))
            .family(&CELL_REFS),
        1,
        0,
        0x4c,
        false,
    );
    check_object(
        Diff::new(entry!(0x0058_6210, records::tes_world_space_c_flags_bit_1_set(Ptr) -> bool))
            .family(&CELL_REFS),
        1,
        0,
        0x4c,
        false,
    );
    check_object(
        Diff::new(entry!(0x0058_6260, records::tes_world_space_get_has_border_region(Ptr) -> bool))
            .family(&CELL_REFS),
        1,
        0,
        0x4c,
        false,
    );
    check_object(
        Diff::new(entry!(0x0058_62c0, records::tes_world_space_c_flags_bit_4_set(Ptr) -> bool))
            .family(&CELL_REFS),
        1,
        0,
        0x4c,
        false,
    );
    check_object(
        Diff::new(entry!(0x0058_62e0, records::tes_world_space_c_flags_bit_5_set(Ptr) -> bool))
            .family(&CELL_REFS),
        1,
        0,
        0x4c,
        false,
    );
    check_object(
        Diff::new(entry!(0x0058_6300, records::tes_world_space_c_flags_bit_7_set(Ptr) -> bool))
            .family(&CELL_REFS),
        1,
        0,
        0x4c,
        false,
    );
    check_object(
        Diff::new(entry!(0x0058_6320, records::tes_world_space_c_flags_bit_6_clear(Ptr) -> bool))
            .family(&CELL_REFS),
        1,
        0,
        0x4c,
        false,
    );
}
