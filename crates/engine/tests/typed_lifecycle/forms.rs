use super::*;
use engine_typed::forms::{lifecycle, FORMS};

#[test]
fn fields_from_00401680() {
    Diff::new(entry!(0x0040_1680, lifecycle::tes_file_get_b_must_endian_convert(Ptr) -> u8))
        .family(&FORMS)
        .with_method(&[Object(0x29d)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_dfc0, lifecycle::tesdatahandler_address_of_list_files(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0x214)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0046_0090, lifecycle::tesdatahandler_address_of_list_music_types(Ptr) -> Ptr),
    )
    .family(&FORMS)
    .with_method(&[Object(0x1bc)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0046_00b0, lifecycle::tesdatahandler_address_of_list_media_sets(Ptr) -> Ptr),
    )
    .family(&FORMS)
    .with_method(&[Object(0x1cc)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0046_00d0, lifecycle::tesdatahandler_address_of_list_media_location_controllers(Ptr) -> Ptr)).family(&FORMS).with_method(&[Object(0x1d4)], &[], &[], false).run().assert_same();
    Diff::new(entry!(0x0046_00f0, lifecycle::tesdatahandler_get_b_master_save(Ptr) -> u8))
        .family(&FORMS)
        .with_method(&[Object(0x61c)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_0fd0, lifecycle::tesdatahandler_address_of_list_debris(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0x174)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0046_1010, lifecycle::tesdatahandler_address_of_list_projectiles(Ptr) -> Ptr),
    )
    .family(&FORMS)
    .with_method(&[Object(0x144)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0046_1030, lifecycle::tesdatahandler_address_of_list_radiation(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0x154)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_1050, lifecycle::tesdatahandler_address_of_list_sleep_deprevation(Ptr) -> Ptr)).family(&FORMS).with_method(&[Object(0x16c)], &[], &[], false).run().assert_same();
    Diff::new(entry!(0x0046_1090, lifecycle::tesdatahandler_address_of_anim_objects(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0x1a4)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0046_10b0, lifecycle::tesdatahandler_address_of_list_combat_styles(Ptr) -> Ptr),
    )
    .family(&FORMS)
    .with_method(&[Object(0x124)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0046_1170, lifecycle::tesdatahandler_address_of_list_acoustic_spaces(Ptr) -> Ptr),
    )
    .family(&FORMS)
    .with_method(&[Object(0xdc)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0046_11b0, lifecycle::tesdatahandler_address_of_list_voice_types(Ptr) -> Ptr),
    )
    .family(&FORMS)
    .with_method(&[Object(0xf4)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0046_11d0, lifecycle::tesdatahandler_address_of_list_impact_data(Ptr) -> Ptr),
    )
    .family(&FORMS)
    .with_method(&[Object(0xfc)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0046_11f0, lifecycle::tesdatahandler_address_of_list_notes(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0x18c)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0046_1210, lifecycle::tesdatahandler_address_of_list_menu_icons(Ptr) -> Ptr),
    )
    .family(&FORMS)
    .with_method(&[Object(0x19c)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0046_1230, lifecycle::tesdatahandler_address_of_list_list_forms(Ptr) -> Ptr),
    )
    .family(&FORMS)
    .with_method(&[Object(0x194)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0046_1250, lifecycle::tesdatahandler_address_of_list_messages(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0x1ac)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_1270, lifecycle::tesdatahandler_address_of_list_lighting_templates(Ptr) -> Ptr)).family(&FORMS).with_method(&[Object(0x1b4)], &[], &[], false).run().assert_same();
}

#[test]
fn fields_from_00461290() {
    Diff::new(entry!(0x0046_1290, lifecycle::tesdatahandler_address_of_list_load_screen_types(Ptr) -> Ptr)).family(&FORMS).with_method(&[Object(0x1c4)], &[], &[], false).run().assert_same();
    Diff::new(entry!(
        0x0046_e880,
        lifecycle::tesdatahandler_set_b_checking_models(Ptr, u8)
    ))
    .family(&FORMS)
    .with_method(&[Object(0x623), Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_0b90, lifecycle::tesfile_address_of_list_masters_data(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0x3f8)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0047_1820,
        lifecycle::tes_file_set_b_has_groups(Ptr, u8)
    ))
    .family(&FORMS)
    .with_method(&[Object(0x29c), Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_20d0,
        lifecycle::tesfile_clear_m_currentchunk_id(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0x260)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_32f0, lifecycle::tesfile_address_of_m_grouplist(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0x294)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_3640, lifecycle::tesfile_get_b_has_groups(Ptr) -> u8))
        .family(&FORMS)
        .with_method(&[Object(0x29c)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0047_b540,
        lifecycle::bgs_pickup_putdown_sounds_initialize_data_component(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0xc)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_bd40,
        lifecycle::bgs_touch_spell_form_initialize_field_4(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0xc)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0048_30d0,
        lifecycle::tes_enchantable_form_initialize_data_component(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0x10)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004b_9ca0,
        lifecycle::ni_t_map_base_vertex_dist_set_value(Ptr, Ptr, u32, u32, u32, u32)
    ))
    .family(&FORMS)
    .with_method(
        &[Word, Object(0x14), Word, Word, Word, Word],
        &[],
        &[],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004b_c480, lifecycle::set_counter(Ptr, u32)))
        .family(&FORMS)
        .with_method(&[Object(0x48), Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_c4a0, lifecycle::set_flag(Ptr, u32)))
        .family(&FORMS)
        .with_method(&[Object(0x88), Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x004f_9220, lifecycle::bgs_addon_node_sound_handle_extra_get_rtti(Ptr) -> Ptr),
    )
    .family(&FORMS)
    .with_method(&[Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004f_9570,
        lifecycle::bgs_constructible_object_initialize_data(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0xb4)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004f_c060,
        lifecycle::movable_static_data_set(Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(1), Object(1)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0050_7590,
        lifecycle::teseffectshader_initialize_field_90(Ptr, u32, u32, u32)
    ))
    .family(&FORMS)
    .with_method(&[Object(0x9c), Word, Word, Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0050_75c0,
        lifecycle::teseffectshader_initialize_field_9c(Ptr, u32, u32, u32)
    ))
    .family(&FORMS)
    .with_method(&[Object(0xa8), Word, Word, Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0050_98c0,
        lifecycle::tesfurniture_set_field_6e4(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0x6e8)], &[], &[], true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0051_6330,
        lifecycle::tesobjectcont_initialize_field_98(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0x9c)], &[], &[], false)
    .run()
    .assert_same();
}

#[test]
fn fields_from_005175d0() {
    Diff::new(entry!(0x0051_75d0, lifecycle::initialize_field_78(Ptr)))
        .family(&FORMS)
        .with_method(&[Object(0x88)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0054_0d80,
        lifecycle::teslandtexture_construct(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0x23)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0058_a200, lifecycle::get_b_is_interior(Ptr) -> u8))
        .family(&FORMS)
        .with_method(&[Object(0x34)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0059_06a0,
        lifecycle::bgs_message_initialize_field_2c(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0x40)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005e_2ef0,
        lifecycle::tessound_initialize_field_48(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0x68)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005e_95b0,
        lifecycle::bgs_perk_entry_copy(Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(9), Object(9)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005e_96b0,
        lifecycle::bgsperk_initialize_field_1(Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(9), Object(6)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005e_ac70,
        lifecycle::bgsperk_initialize_field_38(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0x40)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005f_e3b0, lifecycle::initialize_field_38(Ptr)))
        .family(&FORMS)
        .with_method(&[Object(0x4c)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0067_f3c0,
        lifecycle::package_location_set_loc_reference(Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0xc), Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0067_f410,
        lifecycle::package_location_set_loc_cell(Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0xc), Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0067_f460,
        lifecycle::packagelocation_initialize_loc_type_object(Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0xc), Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0067_f4b0,
        lifecycle::packagelocation_initialize_loc_type_object_type(Ptr, u32)
    ))
    .family(&FORMS)
    .with_method(&[Object(0xc), Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0085_6850, lifecycle::set_m_c_minor_version(Ptr)))
        .family(&FORMS)
        .with_method(&[Object(0x84)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0085_feb0, lifecycle::tessaveloadgame_get_b_has_file_time(Ptr) -> u8))
        .family(&FORMS)
        .with_method(&[Object(0x15c)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0086_20f0,
        lifecycle::tessaveloadgame_initialize_m_c_major_version(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0x79)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0086_3cb0,
        lifecycle::ni_t_map_base_unsigned_char_bs_simple_list_load_form_header_p_set_value(
            Ptr, Ptr, u8, u32
        )
    ))
    .family(&FORMS)
    .with_method(&[Word, Object(0xc), Word, Word], &[], &[], false)
    .run()
    .assert_same();
}

#[test]
fn construction_from_0040ec00() {
    Diff::new(entry!(0x0040_ec00, lifecycle::extra_cell3_d_construct(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(
            &[Object(0x10)],
            &[],
            &[0x0040_ec80, 0x0063_3c90, 0x0066_b0d0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_00a0, lifecycle::initialize(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(4)], &[], &[], true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_8bb0, lifecycle::construct(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0x14)], &[], &[0x0040_2d00], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_48f0, lifecycle::bgs_ammo_form_construct(Ptr) -> Ptr))
        .with_method(&[Object(4)], &[], &[0x0040_2d30, 0x008c_6060], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_4d10, lifecycle::base_form_component_construct(Ptr) -> Ptr))
        .with_method(&[Object(4)], &[], &[0x0040_2d30, 0x008c_6060], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_50b0, lifecycle::bgs_clip_rounds_form_construct(Ptr) -> Ptr))
        .with_method(&[Object(4)], &[], &[0x0040_2d30, 0x0047_5100], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_51d0, lifecycle::bgsdestructibleobjectform_construct(Ptr) -> Ptr))
        .with_method(&[Object(0x14)], &[], &[0x0052_8cb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_5350, lifecycle::bgs_destructible_object_form_construct(Ptr) -> Ptr))
        .with_method(&[Object(4)], &[], &[0x0040_2d30, 0x008c_6060], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0047_81b0, lifecycle::bgsdestructibleobjectform_initialize_field_4(Ptr) -> Ptr),
    )
    .family(&FORMS)
    .with_method(&[Object(9)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_8f70, lifecycle::bgsdestructibleobjectform_construct_2(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0x18)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_9110, lifecycle::bgsdestructibleobjectform_construct_3(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(4)], &[], &[0x006b_3eb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_9320, lifecycle::bgs_equip_type_construct(Ptr) -> Ptr))
        .with_method(&[Object(4)], &[], &[0x0040_2d30, 0x008c_6060], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_9790, lifecycle::bgs_idle_collection_construct(Ptr) -> Ptr))
        .with_method(&[Object(4)], &[], &[0x0040_2d30, 0x0047_97e0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_a130, lifecycle::bgs_message_icon_construct(Ptr) -> Ptr))
        .with_method(
            &[Object(8)],
            &[],
            &[0x0040_2d30, 0x0040_2c20, 0x0047_a200],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_b4f0, lifecycle::bgs_pickup_putdown_sounds_construct(Ptr) -> Ptr))
        .with_method(&[Object(4)], &[], &[0x0040_2d30, 0x0047_b540], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_b850, lifecycle::bgs_repair_item_list_construct(Ptr) -> Ptr))
        .with_method(&[Object(4)], &[], &[0x0040_2d30, 0x008c_6060], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0048_1610, lifecycle::tes_container_tes_container(Ptr) -> Ptr))
        .with_method(
            &[Object(8)],
            &[],
            &[0x0040_2d30, 0x0096_a2d0, 0x0048_3710],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0048_18b0, lifecycle::tescontainer_construct(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0xc)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0048_9860, lifecycle::tesmodel_construct(Ptr, u8, u8, u8, u8, u32) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(8), Word, Word, Word, Word, Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0048_af10, lifecycle::tesmodeltextureswap_initialize_field_4(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0xc)], &[], &[], false)
        .run()
        .assert_same();
}

#[test]
fn construction_from_0048af40() {
    Diff::new(entry!(0x0048_af40, lifecycle::tesmodeltextureswap_initialize(Ptr, Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(4), Object(4)], &[], &[0x0043_ba60], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_7c40, lifecycle::bgs_scene_info_construct(Ptr) -> Ptr))
        .with_method(&[Object(0x48)], &[], &[0x004a_7c80, 0x0040_3d30], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_9d80, lifecycle::bgssceneinfo_construct(Ptr) -> Ptr))
        .with_method(&[Object(4)], &[], &[0x004a_9e00], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_ff00, lifecycle::construct_2(Ptr, u32, u32) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(4), Word, Word], &[], &[0x004b_0260], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_0fa0, lifecycle::construct_4(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(6)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_1000, lifecycle::initialize_field_2(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(6), Object(6)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_5120, lifecycle::globalfunc_destruct(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0x10)], &[], &[0x00c8_7c30], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_e530, lifecycle::ini_pref_setting_collection_construct(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(4)], &[], &[0x0044_f600], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x004f_91b0, lifecycle::bgs_addon_node_sound_handle_extra_construct(Ptr) -> Ptr),
    )
    .with_method(
        &[Object(0x10)],
        &[],
        &[0x004f_9230, 0x00a7_b440, 0x0041_a250],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004f_9cd0, lifecycle::create_form_of_type_construct(Ptr) -> Ptr))
        .with_method(
            &[Object(0x20)],
            &[],
            &[
                0x0048_3370,
                0x004f_9d90,
                0x0096_a2d0,
                0x004f_15a0,
                0x0048_3710,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_9d90, lifecycle::bgs_preloadable_construct(Ptr) -> Ptr))
        .with_method(&[Object(4)], &[], &[0x0040_2d30], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_a5e0, lifecycle::construct_5(Ptr) -> Ptr))
        .with_method(&[Object(0xc)], &[], &[0x0048_8fd0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_ba00, lifecycle::create_form_of_type_construct_2(Ptr) -> Ptr))
        .with_method(
            &[Object(0x74)],
            &[],
            &[
                0x0040_2d00,
                0x0047_5350,
                0x0051_b140,
                0x0086_4490,
                0x004f_15a0,
                0x004f_bb50,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_c1b0, lifecycle::bgsplaceablewater_bgsplaceablewater(Ptr) -> Ptr))
        .with_method(
            &[Object(0x4c)],
            &[],
            &[
                0x0050_e820,
                0x0048_8f50,
                0x0040_19f0,
                0x004f_15a0,
                0x004f_c2e0,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_c790, lifecycle::bgsplaceablewater_clear_field_4(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(8)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_e260, lifecycle::create_form_of_type_construct_3(Ptr) -> Ptr))
        .with_method(
            &[Object(0x34)],
            &[],
            &[0x0050_e820, 0x0048_a3d0, 0x004f_15a0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_e640, lifecycle::create_form_of_type_construct_4(Ptr) -> Ptr))
        .with_method(
            &[Object(0x74)],
            &[],
            &[0x0051_04f0, 0x004f_15a0, 0x004f_e7a0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_faa0, lifecycle::create_form_of_type_construct_5(Ptr) -> Ptr))
        .with_method(
            &[Object(0x9c)],
            &[],
            &[
                0x0051_04f0,
                0x0048_2c50,
                0x0096_a2d0,
                0x004f_15a0,
                0x004f_fc50,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_0910, lifecycle::script_referenced_object_initialize(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0x10)], &[], &[0x0040_37b0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_1cd0, lifecycle::construct_8(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0x18)], &[], &[], false)
        .run()
        .assert_same();
}

#[test]
fn construction_from_005026b0() {
    Diff::new(entry!(0x0050_26b0, lifecycle::tesammo_tesammo(Ptr) -> Ptr))
        .with_method(
            &[Object(0xd8)],
            &[],
            &[
                0x0050_e820,
                0x0040_2d00,
                0x0048_a3d0,
                0x0040_2c20,
                0x0047_a130,
                0x0048_e7a0,
                0x0047_50b0,
                0x0047_5350,
                0x0047_b4f0,
                0x0048_cc50,
                0x0040_37b0,
                0x0096_a2d0,
                0x004f_15a0,
                0x0050_29f0,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_3bd0, lifecycle::create_form_of_type_construct_6(Ptr) -> Ptr))
        .with_method(
            &[Object(0x98)],
            &[],
            &[
                0x0050_e820,
                0x0040_2d00,
                0x0048_a3d0,
                0x0040_2c20,
                0x0047_a130,
                0x0048_e7a0,
                0x0047_5350,
                0x0047_b4f0,
                0x0040_37b0,
                0x004f_15a0,
                0x0050_3e70,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_4480, lifecycle::tescasinochips_construct(Ptr) -> Ptr))
        .with_method(
            &[Object(0x168)],
            &[],
            &[0x0048_3370, 0x0040_2d00, 0x00ec_782f, 0x004f_15a0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_5010, lifecycle::create_form_of_type_construct_7(Ptr) -> Ptr))
        .with_method(
            &[Object(4)],
            &[],
            &[0x0048_3370, 0x004f_15a0, 0x0050_50d0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_5c40, lifecycle::teseffectshader_construct(Ptr) -> Ptr))
        .with_method(
            &[Object(0x168)],
            &[],
            &[
                0x0048_3370,
                0x0050_64d0,
                0x0048_e270,
                0x004f_15a0,
                0x0050_5db0,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_8450, lifecycle::create_form_of_type_construct_8(Ptr) -> Ptr))
        .with_method(
            &[Object(0x80)],
            &[],
            &[0x0048_b560, 0x0051_04f0, 0x004f_15a0, 0x0048_4ab0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_8e00, lifecycle::create_form_of_type_construct_9(Ptr) -> Ptr))
        .with_method(
            &[Object(0x74)],
            &[],
            &[0x0051_04f0, 0x004f_15a0, 0x0050_8f70, 0x0048_4ab0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_9a10, lifecycle::create_form_of_type_construct_10(Ptr) -> Ptr))
        .with_method(
            &[Object(0x34)],
            &[],
            &[0x0050_e820, 0x0048_8f50, 0x004f_15a0, 0x0050_9ee0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_a5a0, lifecycle::create_form_of_type_construct_11(Ptr) -> Ptr))
        .with_method(
            &[Object(0xa0)],
            &[],
            &[0x0051_a6a0, 0x004f_15a0, 0x0048_4ab0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_a770, lifecycle::create_form_of_type_construct_12(Ptr) -> Ptr))
        .with_method(
            &[Object(0x50)],
            &[],
            &[
                0x0050_f6f0,
                0x0048_7650,
                0x0048_a3d0,
                0x004f_15a0,
                0x0048_3710,
                0x0048_4ab0,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_adf0, lifecycle::create_form_of_type_construct_13(Ptr) -> Ptr))
        .with_method(
            &[Object(0x50)],
            &[],
            &[
                0x0050_e820,
                0x0048_7650,
                0x0048_a3d0,
                0x004f_15a0,
                0x0048_3710,
                0x0048_4ab0,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_b400, lifecycle::create_form_of_type_construct_14(Ptr) -> Ptr))
        .with_method(
            &[Object(0x34)],
            &[],
            &[0x0050_e820, 0x0048_7650, 0x004f_15a0, 0x0048_3710],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_b8f0, lifecycle::create_form_of_type_construct_15(Ptr) -> Ptr))
        .with_method(
            &[Object(0x34)],
            &[],
            &[0x0050_e820, 0x0048_7650, 0x004f_15a0, 0x0048_4ab0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_04f0, lifecycle::create_form_of_type_construct_16(Ptr) -> Ptr))
        .with_method(
            &[Object(0x8c)],
            &[],
            &[
                0x0050_f6f0,
                0x0040_2d00,
                0x0048_a3d0,
                0x0048_cc50,
                0x0047_5350,
                0x0051_0620,
                0x0040_37b0,
                0x004f_15a0,
                0x0051_0710,
                0x0048_4ab0,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_1950, lifecycle::create_form_of_type_construct_17(Ptr) -> Ptr))
        .with_method(
            &[Object(0x3c)],
            &[],
            &[0x0048_3370, 0x0048_a3d0, 0x004f_15a0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_3d60, lifecycle::tesobjectarmo_clear_field_4(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0xc)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_4500, lifecycle::create_form_of_type_construct_18(Ptr) -> Ptr))
        .with_method(
            &[Object(0xb8)],
            &[],
            &[
                0x0050_e820,
                0x0040_2d00,
                0x0048_a3d0,
                0x0040_2c20,
                0x0048_cc50,
                0x0048_30a0,
                0x0048_e7a0,
                0x0048_eac0,
                0x0048_2c50,
                0x0047_5350,
                0x0047_a130,
                0x0047_b4f0,
                0x004f_15a0,
                0x0051_4830,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_5440, lifecycle::create_form_of_type_construct_19(Ptr) -> Ptr))
        .with_method(
            &[Object(0x150)],
            &[],
            &[
                0x0050_e820,
                0x0040_2d00,
                0x0048_cc50,
                0x0048_30a0,
                0x0048_e7a0,
                0x0048_eac0,
                0x0048_02f0,
                0x0047_5350,
                0x0047_9320,
                0x004f_15a0,
                0x0051_56b0,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_60f0, lifecycle::tesobjectcont_tesobjectcont(Ptr) -> Ptr))
        .with_method(
            &[Object(0x88)],
            &[],
            &[
                0x0050_f6f0,
                0x0048_1610,
                0x0040_2d00,
                0x0048_a3d0,
                0x0048_cc50,
                0x0048_eac0,
                0x0047_5350,
                0x0051_0620,
                0x004f_15a0,
                0x0051_6330,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_73e0, lifecycle::create_form_of_type_construct_20(Ptr) -> Ptr))
        .with_method(
            &[Object(0x8c)],
            &[],
            &[
                0x0050_f6f0,
                0x0040_2d00,
                0x0048_a3d0,
                0x0048_cc50,
                0x0047_5350,
                0x0051_0620,
                0x0096_a2d0,
                0x004f_15a0,
                0x0051_75d0,
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construction_from_00519b20() {
    Diff::new(entry!(0x0051_9b20, lifecycle::construct_10(Ptr, u32) -> Ptr))
        .with_method(&[Object(4), Word], &[], &[0x0051_9b80], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_9cc0, lifecycle::create_form_of_type_construct_21(Ptr) -> Ptr))
        .with_method(
            &[Object(0xa8)],
            &[],
            &[
                0x0050_e820,
                0x0040_2d00,
                0x0048_a3d0,
                0x0040_2c20,
                0x0048_cc50,
                0x0048_2c50,
                0x0048_e7a0,
                0x0048_eac0,
                0x0047_5350,
                0x0047_a130,
                0x0047_b4f0,
                0x004f_15a0,
                0x0048_4ab0,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_a6a0, lifecycle::create_form_of_type_construct_22(Ptr) -> Ptr))
        .with_method(
            &[Object(0xa0)],
            &[],
            &[
                0x0050_e820,
                0x0040_2d00,
                0x0048_a3d0,
                0x0040_2c20,
                0x0048_cc50,
                0x0048_e7a0,
                0x0048_eac0,
                0x0047_5350,
                0x0047_a130,
                0x0047_b4f0,
                0x004f_15a0,
                0x0051_a980,
                0x0048_4ab0,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_b140, lifecycle::create_form_of_type_construct_23(Ptr) -> Ptr))
        .with_method(
            &[Object(0x58)],
            &[],
            &[0x0050_e820, 0x0048_a3d0, 0x004f_15a0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_d190, lifecycle::tesobjecttree_construct(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(4)], &[], &[0x00a5_d3a0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_b310, lifecycle::tesimagespace_construct(Ptr) -> Ptr))
        .with_method(
            &[Object(4)],
            &[],
            &[0x0048_3370, 0x004f_15a0, 0x0052_b410],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_cf30, lifecycle::tesimagespacemodifier_construct(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0x18)], &[], &[0x00a5_d3a0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_d0e0, lifecycle::tesimagespacemodifier_construct_2(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0x14)], &[], &[0x00a5_d3a0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_0c50, lifecycle::teslandtexture_teslandtexture(Ptr) -> Ptr))
        .with_method(
            &[Object(0x24)],
            &[],
            &[
                0x0048_3370,
                0x0096_a2d0,
                0x004f_15a0,
                0x0048_4ab0,
                0x0054_0d80,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_eba0, lifecycle::teswaterform_construct_2(Ptr) -> Ptr))
        .with_method(
            &[Object(0x194)],
            &[0x0101_6248, 0x0101_62c0],
            &[
                0x0048_3370,
                0x0040_2d00,
                0x0047_fdc0,
                0x0063_3c90,
                0x0041_4430,
                0x0048_e270,
                0x0040_37b0,
                0x0057_e9a0,
                0x004f_15a0,
                0x0057_ef10,
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_07f0, lifecycle::create_form_of_type_construct_24(Ptr) -> Ptr))
        .with_method(
            &[Object(0x1fc)],
            &[],
            &[
                0x0048_3370,
                0x0058_1fd0,
                0x00ec_782f,
                0x0048_8f50,
                0x0068_0890,
                0x004f_15a0,
                0x0058_1b40,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_2570, lifecycle::tesweatherlist_initialize_field_8(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0xc)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_98c0, lifecycle::create_form_of_type_construct_25(Ptr) -> Ptr))
        .with_method(
            &[Object(4)],
            &[],
            &[0x0050_e820, 0x004f_15a0, 0x0058_9980],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_b3f0, lifecycle::ni_form_array_construct(Ptr) -> Ptr))
        .with_method(&[Object(4)], &[], &[0x0047_01d0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_bd30, lifecycle::create_form_of_type_construct_26(Ptr) -> Ptr))
        .with_method(
            &[Object(0x7a)],
            &[],
            &[
                0x0048_3370,
                0x0048_8f50,
                0x0048_7420,
                0x0063_3c90,
                0x004f_15a0,
                0x0058_bf50,
                0x0066_b0d0,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_db40, lifecycle::create_form_of_type_construct_27(Ptr) -> Ptr))
        .with_method(
            &[Object(0x58)],
            &[],
            &[
                0x0048_3370,
                0x0048_8f50,
                0x0059_3240,
                0x004f_15a0,
                0x0058_dc90,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_e810, lifecycle::bgsimpactdataset_construct(Ptr) -> Ptr))
        .with_method(
            &[Object(0x1c)],
            &[],
            &[0x0048_3370, 0x004f_9d90, 0x004f_15a0, 0x0058_eb10],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_f9d0, lifecycle::bgslistform_construct(Ptr) -> Ptr))
        .with_method(
            &[Object(0x24)],
            &[],
            &[0x0048_3370, 0x0096_a2d0, 0x0048_3710, 0x004f_15a0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0059_0210, lifecycle::bgsmenuicon_bgsmenuicon(Ptr) -> Ptr))
        .with_method(
            &[Object(0x1c)],
            &[],
            &[0x0048_3370, 0x0040_2c20, 0x0048_3710, 0x004f_15a0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0059_0530, lifecycle::create_form_of_type_construct_28(Ptr) -> Ptr))
        .with_method(
            &[Object(0x34)],
            &[],
            &[
                0x0048_3370,
                0x0040_2d00,
                0x0048_2c50,
                0x0096_a2d0,
                0x004f_15a0,
                0x0059_06a0,
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construction_from_005922e0() {
    Diff::new(entry!(0x0059_22e0, lifecycle::bgstextureset_bgstextureset(Ptr) -> Ptr))
        .with_method(
            &[Object(0x3c)],
            &[],
            &[
                0x0050_e820,
                0x0051_d190,
                0x00ec_782f,
                0x0059_2450,
                0x004f_15a0,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0059_ae60, lifecycle::tescaravan_construct(Ptr) -> Ptr))
        .with_method(
            &[Object(0x90)],
            &[],
            &[
                0x0050_e820,
                0x0040_2d00,
                0x0048_a3d0,
                0x0040_2c20,
                0x0047_a130,
                0x0048_e7a0,
                0x0047_b4f0,
                0x00ec_782f,
                0x004f_15a0,
                0x0059_b120,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0059_b880, lifecycle::create_form_of_type_construct_29(Ptr) -> Ptr))
        .with_method(
            &[Object(0x1c)],
            &[],
            &[0x0048_3370, 0x0040_2d00, 0x004f_15a0, 0x0059_b9f0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005a_66e0, lifecycle::tesloadscreen_tesloadscreen(Ptr) -> Ptr))
        .with_method(
            &[Object(0x3c)],
            &[],
            &[
                0x0048_3370,
                0x0048_e270,
                0x0048_2c50,
                0x0096_a2d0,
                0x0040_37b0,
                0x004f_15a0,
                0x0048_4ab0,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_2b70, lifecycle::tessound_tessound(Ptr) -> Ptr))
        .with_method(
            &[Object(0x6c)],
            &[],
            &[
                0x0050_f6f0,
                0x0059_12d0,
                0x0040_37b0,
                0x004f_15a0,
                0x005e_2ef0,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_63f0, lifecycle::bgsentrypointfunction_construct(Ptr) -> Ptr))
        .with_method(&[Object(8)], &[], &[0x005e_6420], true)
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_64b0, lifecycle::bgsentrypointfunction_construct_2(Ptr) -> Ptr))
        .with_method(&[Object(0xc)], &[], &[0x005e_6420], true)
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_6510, lifecycle::bgsentrypointfunction_construct_3(Ptr) -> Ptr))
        .with_method(&[Object(8)], &[], &[0x005e_6420], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_9530, lifecycle::bgsperk_construct(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(9)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_aab0, lifecycle::bgsperk_construct_2(Ptr) -> Ptr))
        .with_method(
            &[Object(0x4c)],
            &[],
            &[
                0x0048_3370,
                0x0040_2d00,
                0x0048_2c50,
                0x0040_2c20,
                0x0068_0890,
                0x0096_a2d0,
                0x004f_15a0,
                0x005e_ac70,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_d680, lifecycle::create_form_of_type_construct_30(Ptr) -> Ptr))
        .with_method(
            &[Object(0x11c)],
            &[],
            &[
                0x0048_3370,
                0x0048_8f50,
                0x005e_d760,
                0x005e_d850,
                0x005e_d910,
                0x005e_d980,
                0x005e_d9f0,
                0x004f_15a0,
                0x005e_dd00,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_d910, lifecycle::construct_13(Ptr) -> Ptr))
        .with_method(&[Object(0x18)], &[], &[0x005e_ede0, 0x005e_f1a0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_d980, lifecycle::construct_14(Ptr) -> Ptr))
        .with_method(&[Object(0x18)], &[], &[0x005e_ede0, 0x005e_f380], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_ffc0, lifecycle::bgsvoicetype_construct(Ptr) -> Ptr))
        .with_method(
            &[Object(0x20)],
            &[],
            &[0x0048_3370, 0x0040_37b0, 0x004f_15a0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_6610, lifecycle::create_form_of_type_construct_31(Ptr) -> Ptr))
        .with_method(
            &[Object(0x3c)],
            &[],
            &[
                0x0048_3370,
                0x0040_2d00,
                0x0048_2c50,
                0x0048_e270,
                0x0047_ff70,
                0x004f_15a0,
                0x005f_67c0,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_c050, lifecycle::teseyes_teseyes(Ptr) -> Ptr))
        .with_method(
            &[Object(0x28)],
            &[],
            &[
                0x0048_3370,
                0x0040_2d00,
                0x0048_e270,
                0x004f_15a0,
                0x005f_c1b0,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_c680, lifecycle::create_form_of_type_construct_32(Ptr) -> Ptr))
        .with_method(
            &[Object(0x40)],
            &[],
            &[
                0x0048_3370,
                0x0040_2d00,
                0x0048_ba00,
                0x0096_a2d0,
                0x005f_c800,
                0x004f_15a0,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_daa0, lifecycle::create_form_of_type_construct_33(Ptr) -> Ptr))
        .with_method(
            &[Object(0x40)],
            &[],
            &[
                0x0048_3370,
                0x0040_2d00,
                0x0048_8f50,
                0x0048_e270,
                0x004f_15a0,
                0x005f_dc30,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_e040, lifecycle::create_form_of_type_construct_34(Ptr) -> Ptr))
        .with_method(
            &[Object(0x50)],
            &[],
            &[
                0x0048_3370,
                0x005f_e160,
                0x0068_0890,
                0x0040_37b0,
                0x004f_15a0,
                0x005f_e3b0,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_e160, lifecycle::tes_model_anim_construct(Ptr) -> Ptr))
        .with_method(&[Object(4)], &[], &[0x0048_8f50], false)
        .run()
        .assert_same();
}

#[test]
fn construction_from_00600ad0() {
    Diff::new(entry!(0x0060_0ad0, lifecycle::ni_t_string_map_copy_construct(Ptr, u32, u8) -> Ptr))
        .with_method(&[Object(4), Word, Word], &[], &[0x0060_0fd0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_0d10, lifecycle::ni_t_array_construct(Ptr, u32, u32) -> Ptr))
        .with_method(&[Object(4), Word, Word], &[], &[0x0060_1000], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_bdd0, lifecycle::tesnpc_construct(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(4)], &[], &[0x006b_3eb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_53c0, lifecycle::create_form_of_type_construct_35(Ptr) -> Ptr))
        .with_method(
            &[Object(0x34)],
            &[],
            &[
                0x0048_3370,
                0x0040_2d00,
                0x0040_2c20,
                0x0047_a130,
                0x0061_5560,
                0x004f_15a0,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_6d70, lifecycle::response_data_construct(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0x18)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_7da0, lifecycle::create_form_of_type_construct_36(Ptr) -> Ptr))
        .with_method(
            &[Object(0x44)],
            &[],
            &[
                0x0048_3370,
                0x0048_2c50,
                0x0048_e270,
                0x0040_1050,
                0x004f_15a0,
                0x0061_7e80,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_8580, lifecycle::tes_form_construct(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(0x44), Word],
            &[0x0101_b268],
            &[
                0x0048_3370,
                0x0040_2d00,
                0x0096_a2d0,
                0x0040_37b0,
                0x0040_3d30,
                0x004f_15a0,
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_bef0, lifecycle::testopic_construct(Ptr, u32, u32) -> Ptr))
        .with_method(&[Object(4), Word, Word], &[], &[0x0061_c120], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_bf20, lifecycle::testopic_construct_2(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(4)], &[], &[0x006b_3f40], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_44e0, lifecycle::construct_16(Ptr, u32, u32, u32, u32) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0x10), Word, Word, Word, Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0067_bc60, lifecycle::tes_package_data_construct(Ptr, Ptr) -> Ptr))
        .with_method(&[Object(0xc), Object(4)], &[], &[0x0067_ad20], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0067_c650, lifecycle::packagedatapatrol_construct(Ptr) -> Ptr))
        .with_method(&[Object(8)], &[], &[0x0067_da40], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0067_f030, lifecycle::package_location_package_location(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0xc)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0076_b630, lifecycle::item_change_item_change_ov3(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0xc)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_4340, lifecycle::weather_entry_construct(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0xc)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0085_4ea0, lifecycle::changes_map_construct(Ptr) -> Ptr))
        .with_method(&[Object(4)], &[], &[0x0086_3360], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0085_52b0, lifecycle::tessaveloadgame_construct(Ptr) -> Ptr))
        .with_method(&[Object(4)], &[], &[0x0086_3390], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0085_53e0, lifecycle::tessaveloadgame_construct_2(Ptr) -> Ptr))
        .with_method(&[Object(4)], &[], &[0x0086_33c0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0085_5550, lifecycle::tessaveloadgame_construct_3(Ptr) -> Ptr))
        .with_method(&[Object(4)], &[], &[0x0086_33f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0085_62c0, lifecycle::tessaveloadgame_initialize_i_max_size(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0xe)], &[], &[], false)
        .run()
        .assert_same();
}

#[test]
fn construction_from_00857280() {
    Diff::new(entry!(0x0085_7280, lifecycle::tessaveloadgame_initialize_i_flags(Ptr, Ptr, u32, u32, u8) -> Ptr)).family(&FORMS).with_method(&[Object(0x10), Word, Word, Word, Word], &[], &[], false).run().assert_same();
    Diff::new(entry!(0x0085_72c0, lifecycle::reference_data_construct(Ptr) -> Ptr))
        .with_method(&[Object(0xc)], &[], &[0x0085_72f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0085_8aa0, lifecycle::tessaveloadgame_initialize_i_flags_2(Ptr, Ptr, u32, u32) -> Ptr)).family(&FORMS).with_method(&[Object(0xe), Object(7), Word, Word], &[], &[], false).run().assert_same();
    Diff::new(
        entry!(0x0085_fe50, lifecycle::tessaveloadgame_initialize_file_time_low(Ptr, Ptr) -> Ptr),
    )
    .family(&FORMS)
    .with_method(&[Object(0x164), Object(8)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0086_3450, lifecycle::tessaveloadgame_construct_4(Ptr, u32) -> Ptr))
        .with_method(&[Object(4), Word], &[], &[0x0086_3e30], false)
        .run()
        .assert_same();
}

#[test]
fn callbacks_from_00449c50() {
    Diff::new(entry!(
        0x0044_9c50,
        lifecycle::clear_string_on_destruction(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(4)], &[], &[0x0044_c480, 0x0044_c1e0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_9d60, lifecycle::destruct_2(Ptr)))
        .family(&FORMS)
        .with_method(&[Object(4)], &[], &[0x0044_c480, 0x0044_c3f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_9ec0, lifecycle::destruct_3(Ptr)))
        .family(&FORMS)
        .with_method(&[Object(4)], &[], &[0x0044_c480, 0x0044_cae0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_fae0, lifecycle::initialize_critical_section_construct(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Word], &[], &[0x00fd_f054], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0046_1780, lifecycle::tesdatahandler_query_topic_list_function(Ptr, u32) -> u32),
    )
    .with_method(&[Object(0x10c), Word], &[], &[0x0061_a380], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0046_17b0, lifecycle::tesdatahandler_query_topic_info_list_function(Ptr, u32) -> u32)).family(&FORMS).with_method(&[Object(0x114), Word], &[], &[0x0061_f360], false).run().assert_same();
    Diff::new(entry!(0x0046_1960, lifecycle::tesdatahandler_query_cell_array_count(Ptr) -> u32))
        .family(&FORMS)
        .with_method(&[Object(0x1e0)], &[], &[0x0099_38b0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0046_2230,
        lifecycle::tesdatahandler_invoke_swap_word(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(8)], &[], &[0x0040_1080], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0046_4f40,
        lifecycle::tesdatahandler_invoke_step_470110(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Word], &[], &[0x0047_0110], false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0046_4ff0, lifecycle::tesdatahandler_query_smart_pointer_set(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_method(&[Word, Word], &[], &[0x0042_fd70], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0046_94e0, lifecycle::tesdatahandler_construct(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Word], &[], &[0x0042_f800], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0047_4460, lifecycle::tesfile_query_memory_manager_get(u32, u32, u32) -> u32),
    )
    .family(&FORMS)
    .with_method(&[Word, Word, Word], &[], &[0x0040_1020, 0x00aa_3e40], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_4480,
        lifecycle::tesfile_invoke_memory_manager_get(u32, u32)
    ))
    .family(&FORMS)
    .with_method(&[Word, Word], &[], &[0x0040_1020, 0x00aa_4060], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_4630, lifecycle::tesfile_destruct(Ptr)))
        .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_4730, lifecycle::tesfile_destruct_2(Ptr)))
        .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_4760, lifecycle::tesfile_destruct_3(Ptr)))
        .family(&FORMS)
        .with_method(&[Object(8)], &[], &[0x004e_de70], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0047_4d40,
        lifecycle::base_form_component_destruct(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(4)], &[], &[0x0048_3710], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_50e0,
        lifecycle::bgs_clip_rounds_form_destruct(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(4)], &[], &[0x0048_3710], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_5380,
        lifecycle::bgs_destructible_object_form_destruct(Ptr)
    ))
    .with_method(&[Object(4)], &[], &[0x0047_8690], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_9140,
        lifecycle::bgsdestructibleobjectform_destruct(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
    .run()
    .assert_same();
}

#[test]
fn callbacks_from_004792c0() {
    Diff::new(entry!(
        0x0047_92c0,
        lifecycle::bgsdestructibleobjectform_destruct_2(Ptr)
    ))
    .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_97c0,
        lifecycle::bgs_idle_collection_destruct(Ptr)
    ))
    .with_method(&[Object(4)], &[], &[0x0047_9810], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_a1a0,
        lifecycle::bgs_message_icon_destruct(Ptr)
    ))
    .with_method(&[Object(8)], &[], &[0x0047_a220, 0x0040_2c40], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_a290,
        lifecycle::bgsmessageicon_load_texture_chunk(Ptr, Ptr)
    ))
    .with_method(&[Word, Word], &[], &[0x0071_7e50, 0x0048_e3d0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_b520,
        lifecycle::bgs_pickup_putdown_sounds_destruct(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(4)], &[], &[0x0048_3710], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_b880,
        lifecycle::bgs_repair_item_list_destruct(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(4)], &[], &[0x0048_3710], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0048_2c80,
        lifecycle::tes_description_initialize_data_component(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(8)], &[0x011c_5490], &[0x0040_37f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0048_9100,
        lifecycle::tessoundfile_set_sound_file(Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(8), Word], &[], &[0x0040_37f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0048_b500,
        lifecycle::tesmodeltextureswap_clear(Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Word, Object(0xc)], &[], &[0x0040_1030], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0048_b590,
        lifecycle::tes_produce_form_initialize_data_component(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0xc)], &[], &[0x0040_3d30], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_46d0, lifecycle::destruct_6(Ptr)))
        .with_method(&[Word], &[], &[0x004a_4810, 0x0048_3710], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_4840, lifecycle::query_thread_memory_router(Ptr, u32) -> u32))
        .family(&FORMS)
        .with_method(&[Word, Word], &[], &[0x00c8_5750, 0x0044_edb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004a_4930,
        lifecycle::ni_pointer_invoke_ni_pointer_assign(Ptr, u32)
    ))
    .family(&FORMS)
    .with_method(
        &[Object(0xc), Object(0xc)],
        &[],
        &[0x0066_b0d0, 0x0045_cee0],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_7c80, lifecycle::scene_info_data_struct_query_memset(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Word], &[], &[0x0040_3d30], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_8f50, lifecycle::ni_t_map_construct(Ptr) -> Ptr))
        .with_method(&[Object(8)], &[], &[0x004a_95d0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_9970, lifecycle::bgssceneinfo_destruct(Ptr)))
        .with_method(&[Object(4)], &[], &[0x0043_8af0, 0x004a_99d0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_9d20, lifecycle::bgssceneinfo_destruct_2(Ptr)))
        .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_9de0, lifecycle::bgssceneinfo_destruct_3(Ptr)))
        .family(&FORMS)
        .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_a680, lifecycle::tex_user_data_destruct(Ptr)))
        .family(&FORMS)
        .with_method(
            &[Object(0xc)],
            &[],
            &[0x0047_0470, 0x0046_ffb0, 0x0045_cec0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_a830, lifecycle::tex_user_data_construct(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0xc)], &[], &[0x0063_3c90, 0x0096_a2d0], false)
        .run()
        .assert_same();
}

#[test]
fn callbacks_from_004b0000() {
    Diff::new(entry!(0x004b_0000, lifecycle::ni_t_map_base_destruct(Ptr) -> u32))
        .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_0100, lifecycle::ni_t_map_base_destruct_2(Ptr) -> u32))
        .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_07b0, lifecycle::destruct_7(Ptr)))
        .family(&FORMS)
        .with_method(&[Object(8)], &[], &[0x004e_de70], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_0880, lifecycle::construct_3(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Word], &[], &[0x0096_a2d0, 0x0047_0470], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_9d30, lifecycle::globalfunc_destruct_2(Ptr)))
        .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004b_9d80,
        lifecycle::globalfunc_invoke_allocator_empty_constructor(Ptr, u32)
    ))
    .family(&FORMS)
    .with_method(
        &[Object(0x10), Object(0xc)],
        &[],
        &[0x0065_de30, 0x006b_8310],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004d_4f10,
        lifecycle::inventorychanges_destruct(Ptr)
    ))
    .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004d_6490,
        lifecycle::image_list_load_image_a_update_image_list_load_image_a(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0x18)], &[], &[0x00fd_f020], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004d_7440,
        lifecycle::destroy_window_invoke_destroy_window(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0x10)], &[], &[0x00fd_f290], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004d_7470,
        lifecycle::image_list_destroy_invoke_image_list_destroy(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0x18)], &[], &[0x00fd_f01c], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x004d_90d0, lifecycle::destruct_8(Ptr)))
        .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_91b0, lifecycle::destruct_9(Ptr)))
        .family(&FORMS)
        .with_method(&[Object(8)], &[], &[0x004e_de70], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004f_9270,
        lifecycle::bgs_addon_node_sound_handle_extra_destruct(Ptr)
    ))
    .family(&FORMS)
    .with_method(
        &[Object(0x10)],
        &[],
        &[0x00ad_88f0, 0x0048_3710, 0x00a7_b300],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004f_bac0,
        lifecycle::bgs_movable_static_destruct(Ptr)
    ))
    .with_method(
        &[Object(0x48)],
        &[],
        &[0x0051_b200, 0x0047_5380, 0x0059_1300],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004f_c270,
        lifecycle::bgsplaceablewater_destruct(Ptr)
    ))
    .with_method(&[Object(0x34)], &[], &[0x0048_9070, 0x0050_e9f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x004f_cc00, lifecycle::bgs_projectile_data_query_data_defaults(Ptr) -> Ptr))
        .with_method(&[Word], &[], &[0x004f_cc20], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_e520, lifecycle::tes_form_start_form(Ptr)))
        .with_method(
            &[Object(0x34)],
            &[],
            &[0x0048_55a0, 0x0048_a520, 0x0048_5680],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_e710, lifecycle::destruct_10(Ptr)))
        .with_method(&[Object(0x74)], &[], &[0x0048_3710, 0x0051_0640], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_e7a0, lifecycle::construct_6(Ptr)))
        .with_method(&[Object(0x98)], &[], &[0x0051_0710], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x004f_edc0, lifecycle::bgstalkingactivator_query_form_call_4011_d0(Ptr) -> u32),
    )
    .family(&FORMS)
    .with_method(&[Word], &[], &[0x0040_11d0], false)
    .run()
    .assert_same();
}

#[test]
fn callbacks_from_004ffc50() {
    Diff::new(entry!(0x004f_fc50, lifecycle::construct_7(Ptr)))
        .with_method(&[Object(0xa8)], &[], &[0x0051_0710, 0x0040_3d30], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004f_fc90,
        lifecycle::pre_subclass_window_destruct(Ptr)
    ))
    .with_method(&[Word], &[], &[0x0048_3710, 0x0050_1050], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0050_10f0,
        lifecycle::terminal_menu_item_destruct(Ptr)
    ))
    .with_method(
        &[Object(0x68)],
        &[],
        &[0x0068_08b0, 0x005a_a1a0, 0x0040_37d0],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0050_1c10, lifecycle::query(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_method(&[Word, Word], &[], &[0x0043_8470], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_29f0, lifecycle::tesammo_construct(Ptr)))
        .family(&FORMS)
        .with_method(&[Object(0xd0)], &[], &[0x0040_3d30, 0x0040_37f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0050_3a40,
        lifecycle::tesammo_invoke_field_78(Ptr, u32)
    ))
    .with_method(
        &[Object(0x7c), Word],
        &[],
        &[0x0048_4da0, 0x0048_ea80],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0050_4420,
        lifecycle::tescasinochips_load_game(Ptr, u32, u32)
    ))
    .with_method(
        &[Object(0x7c), Word, Word],
        &[],
        &[0x0048_4c50, 0x0048_ea10],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0050_4450,
        lifecycle::tescasinochips_invoke_form(Ptr, u32)
    ))
    .with_method(
        &[Object(0x7c), Word],
        &[],
        &[0x0048_4d60, 0x0048_ea40],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0050_46e0,
        lifecycle::tescasinochips_add_compile_index(Ptr)
    ))
    .with_method(&[Object(0x218)], &[], &[0x0048_4e60, 0x0048_5d50], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0050_4e40, lifecycle::query_lookup_form(Ptr) -> u32))
        .with_method(&[Object(0x21c)], &[], &[0x0048_39c0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0050_50b0,
        lifecycle::tes_combat_style_destruct(Ptr)
    ))
    .with_method(&[Object(4)], &[], &[0x0048_3630], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0050_8510, lifecycle::destruct_11(Ptr)))
        .with_method(&[Object(0x80)], &[], &[0x0048_3710, 0x0051_0640], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0050_8920,
        lifecycle::tesflora_invoke_form_start(Ptr)
    ))
    .with_method(
        &[Object(0x6c)],
        &[],
        &[
            0x0048_55a0,
            0x0048_7010,
            0x0048_a520,
            0x0048_cca0,
            0x0047_7f20,
            0x0048_b5c0,
            0x0048_5680,
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0050_8ee0, lifecycle::destruct_12(Ptr)))
        .with_method(&[Object(0x74)], &[], &[0x0048_3710, 0x0051_0640], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_8f70, lifecycle::construct_9(Ptr)))
        .with_method(&[Object(0x94)], &[], &[0x0051_0710], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0050_9280,
        lifecycle::tesfurniture_invoke_start_form(Ptr)
    ))
    .with_method(
        &[Object(0x94)],
        &[],
        &[
            0x0048_55a0,
            0x0048_7010,
            0x0048_a520,
            0x0048_cca0,
            0x0047_7f20,
            0x0048_5910,
            0x0048_5680,
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0050_9490, lifecycle::tesfurniture_query_forward(Ptr) -> u16))
        .family(&FORMS)
        .with_method(&[Object(0x10)], &[], &[0x0099_38b0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_9cc0, lifecycle::destruct_13(Ptr)))
        .with_method(&[Object(0x34)], &[], &[0x0048_9070, 0x0050_e9f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_a6a0, lifecycle::destruct_14(Ptr)))
        .with_method(&[Object(0xa0)], &[], &[0x0048_3710, 0x0051_a840], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_a850, lifecycle::destruct_15(Ptr)))
        .with_method(
            &[Object(0x50)],
            &[],
            &[0x0048_a490, 0x0048_76d0, 0x0050_f740],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn callbacks_from_0050a8e0() {
    Diff::new(entry!(0x0050_a8e0, lifecycle::tes_form_start_form_2(Ptr)))
        .with_method(
            &[Object(0x50)],
            &[],
            &[
                0x0048_55a0,
                0x0048_3710,
                0x0048_8400,
                0x0048_a520,
                0x0048_5680,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_adb0, lifecycle::invoke_form_copy(Ptr, u32)))
        .with_method(
            &[Object(0x34), Word],
            &[],
            &[0x0048_4d60, 0x0048_8c50],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0050_aed0,
        lifecycle::tes_lev_creature_destruct(Ptr)
    ))
    .with_method(
        &[Object(0x50)],
        &[],
        &[0x0048_a490, 0x0048_76d0, 0x0050_e9f0],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0050_b390,
        lifecycle::tes_leveled_list_load_game(Ptr, u32)
    ))
    .with_method(
        &[Object(0x34), Word],
        &[],
        &[0x0048_4da0, 0x0048_8d70],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0050_b3c0, lifecycle::invoke_field_30(Ptr, u32)))
        .with_method(
            &[Object(0x34), Word],
            &[],
            &[0x0045_34f0, 0x0048_8f10],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_b4c0, lifecycle::tes_lev_item_destruct(Ptr)))
        .with_method(&[Object(0x34)], &[], &[0x0048_76d0, 0x0050_e9f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_b530, lifecycle::tes_form_start_form_3(Ptr)))
        .with_method(
            &[Object(0x34)],
            &[],
            &[0x0048_55a0, 0x0048_3710, 0x0048_8400, 0x0048_5680],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_b9b0, lifecycle::destruct_16(Ptr)))
        .with_method(
            &[Object(0x34)],
            &[],
            &[0x0048_3710, 0x0048_76d0, 0x0050_e9f0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_e550, lifecycle::invoke_field_8c(Ptr, u32)))
        .with_method(
            &[Object(0x90), Word],
            &[],
            &[0x0048_4c20, 0x0048_e9e0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0050_e580,
        lifecycle::invoke_field_8c_2(Ptr, u32, u32)
    ))
    .with_method(
        &[Object(0x90), Word, Word],
        &[],
        &[0x0048_4c50, 0x0048_ea10],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0050_e5c0, lifecycle::invoke_field_8c_3(Ptr, u32)))
        .with_method(
            &[Object(0x90), Word],
            &[],
            &[0x0048_4d60, 0x0048_ea40],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_e5f0, lifecycle::invoke_field_8c_4(Ptr, u32)))
        .with_method(
            &[Object(0x90), Word],
            &[],
            &[0x0048_4da0, 0x0048_ea80],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0051_0640,
        lifecycle::tes_object_acti_destruct(Ptr)
    ))
    .with_method(
        &[Object(0x8c)],
        &[],
        &[
            0x0040_37d0,
            0x0047_5380,
            0x0048_a490,
            0x0059_1300,
            0x0050_f740,
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0051_0710, lifecycle::update_field_74(Ptr)))
        .family(&FORMS)
        .with_method(&[Object(0x8c)], &[], &[0x0043_8390], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_10e0, lifecycle::query_string_copy(Ptr, Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0x8c), Word], &[], &[0x0040_47f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_1a10, lifecycle::destruct_17(Ptr)))
        .with_method(
            &[Object(0x1c)],
            &[],
            &[0x0048_3710, 0x0048_a490, 0x0048_3630],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0051_2e10,
        lifecycle::non_actor_magic_caster_construct(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0x190)], &[], &[0x0040_3d30, 0x0041_fd00], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0051_44c0, lifecycle::invoke_field_58(Ptr, u32)))
        .with_method(
            &[Object(0x5c), Word],
            &[],
            &[0x0048_4d60, 0x0048_ea40],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0051_4830,
        lifecycle::non_actor_magic_caster_construct_2(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0xc5)], &[], &[0x0040_3d30, 0x0041_fd00], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0051_6040, lifecycle::invoke_field_58_2(Ptr, u32)))
        .with_method(
            &[Object(0x5c), Word],
            &[],
            &[0x0048_4c20, 0x0048_e9e0],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn callbacks_from_00516070() {
    Diff::new(entry!(
        0x0051_6070,
        lifecycle::invoke_field_58_3(Ptr, u32, u32)
    ))
    .with_method(
        &[Object(0x5c), Word, Word],
        &[],
        &[0x0048_4c50, 0x0048_ea10],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0051_60a0, lifecycle::invoke_field_58_4(Ptr, u32)))
        .with_method(
            &[Object(0x5c), Word],
            &[],
            &[0x0048_4da0, 0x0048_ea80],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_7360, lifecycle::tesobjectcont_query_field_c(Ptr) -> u32))
        .family(&FORMS)
        .with_method(&[Object(0x10)], &[], &[0x0043_0a90], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_9550, lifecycle::call_member_callee(Ptr)))
        .family(&FORMS)
        .with_method(&[Object(0x8c)], &[], &[0x0047_0470], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_9c50, lifecycle::tesobjectdoor_destruct(Ptr)))
        .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_a420, lifecycle::tes_object_imod_save(Ptr)))
        .with_method(
            &[Object(0xa8)],
            &[],
            &[
                0x0048_55a0,
                0x0048_7010,
                0x0048_a520,
                0x0048_e370,
                0x0047_a240,
                0x0048_cca0,
                0x0048_2cb0,
                0x0047_7f20,
                0x0047_b560,
                0x0048_5e00,
                0x0048_5680,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_a5a0, lifecycle::invoke_field_7c(Ptr, u32)))
        .with_method(
            &[Object(0x80), Word],
            &[],
            &[0x0048_4c20, 0x0048_e9e0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0051_a5d0,
        lifecycle::invoke_field_7c_2(Ptr, u32, u32)
    ))
    .with_method(
        &[Object(0x80), Word, Word],
        &[],
        &[0x0048_4c50, 0x0048_ea10],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0051_a600, lifecycle::invoke_field_7c_3(Ptr, u32)))
        .with_method(
            &[Object(0x80), Word],
            &[],
            &[0x0048_4d60, 0x0048_ea40],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_a630, lifecycle::invoke_field_7c_4(Ptr, u32)))
        .with_method(
            &[Object(0x80), Word],
            &[],
            &[0x0048_4da0, 0x0048_ea80],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_b070, lifecycle::invoke_field_74(Ptr, u32)))
        .with_method(
            &[Object(0x78), Word],
            &[],
            &[0x0048_4c20, 0x0048_e9e0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0051_b0a0,
        lifecycle::invoke_field_74_2(Ptr, u32, u32)
    ))
    .with_method(
        &[Object(0x78), Word, Word],
        &[],
        &[0x0048_4c50, 0x0048_ea10],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0051_b0d0, lifecycle::invoke_field_74_3(Ptr, u32)))
        .with_method(
            &[Object(0x78), Word],
            &[],
            &[0x0048_4d60, 0x0048_ea40],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_b100, lifecycle::invoke_field_74_4(Ptr, u32)))
        .with_method(
            &[Object(0x78), Word],
            &[],
            &[0x0048_4da0, 0x0048_ea80],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_d400, lifecycle::tesobjecttree_destruct(Ptr)))
        .family(&FORMS)
        .with_method(&[Object(0x1c)], &[], &[0x0040_1030], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0052_3080,
        lifecycle::tes_form_invoke_form_save_game(Ptr, u32)
    ))
    .with_method(
        &[Object(0x88), Word],
        &[],
        &[0x0048_4c20, 0x0048_e9e0],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0052_30b0,
        lifecycle::tes_form_invoke_form_load_game(Ptr, u32, u32)
    ))
    .with_method(
        &[Object(0x88), Word, Word],
        &[],
        &[0x0048_4c50, 0x0048_ea10],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0052_30f0,
        lifecycle::tes_form_invoke_form_vtable_entry_570(Ptr, u32)
    ))
    .with_method(
        &[Object(0x88), Word],
        &[],
        &[0x0048_4d60, 0x0048_ea40],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0052_3120,
        lifecycle::tes_form_invoke_form_vtable_entry_578(Ptr, u32)
    ))
    .with_method(
        &[Object(0x88), Word],
        &[],
        &[0x0048_4da0, 0x0048_ea80],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0052_5750, lifecycle::tesobjectweap_query_rt_cast(Ptr, u32, u32, u8, u32, u32) -> u32)).with_method(&[Word, Word, Word, Word, Word, Word], &[], &[0x00ec_43fb, 0x0050_f670], false).run().assert_same();
}

#[test]
fn callbacks_from_00527b70() {
    Diff::new(entry!(
        0x0052_7b70,
        lifecycle::bgs_world_location_save_game(Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_method(
        &[Object(0x10), Word],
        &[],
        &[0x0086_5e50, 0x0086_5df0],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0052_b3b0,
        lifecycle::tes_image_space_destruct(Ptr)
    ))
    .with_method(&[Object(4)], &[], &[0x0048_3710, 0x0048_3630], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0052_bb10,
        lifecycle::tesimagespacemodifier_destruct(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0x14)], &[], &[0x0045_cec0, 0x00a3_ca30], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0052_bb70,
        lifecycle::tesimagespacemodifier_destruct_2(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0x20)], &[], &[0x0045_cec0, 0x00a3_ca30], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0052_d200, lifecycle::tesimagespacemodifier_construct_3(Ptr) -> Ptr))
        .goes_by_address(&[0x0062_40d0])
        .family(&FORMS)
        .with_method(&[Word], &[], &[0x0062_40d0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0052_d240,
        lifecycle::tesimagespacemodifier_invoke_tes_form_empty(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Word], &[], &[0x0048_3710], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0054_0dc0,
        lifecycle::teslandtexture_invoke_grass_list(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Word], &[], &[0x0089_1170, 0x0047_0470], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0057_e9a0, lifecycle::teswaterform_construct(Ptr) -> Ptr))
        .with_method(&[Word], &[], &[0x0057_e9c0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_ee10, lifecycle::teswaterform_destruct(Ptr)))
        .with_method(
            &[Object(0x180)],
            &[],
            &[
                0x0066_b0d0,
                0x0045_cec0,
                0x0040_37d0,
                0x0048_e2e0,
                0x0047_fdf0,
                0x0059_1300,
                0x0048_3630,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_08e0, lifecycle::tes_form_destruct(Ptr)))
        .with_method(
            &[Object(0x1fc)],
            &[],
            &[
                0x0058_1be0,
                0x007b_9000,
                0x0048_9070,
                0x00ec_5fce,
                0x0048_3630,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_13b0, lifecycle::tesweather_load(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Word], &[], &[0x0040_3d30], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_22c0, lifecycle::construct_11(Ptr) -> Ptr))
        .with_method(&[Word], &[], &[0x0096_a2d0, 0x0058_2780], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_2320, lifecycle::destruct_18(Ptr)))
        .with_method(&[Word], &[], &[0x0058_2780, 0x0046_ffb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_3330, lifecycle::test_string_set(Ptr, u32) -> bool))
        .family(&FORMS)
        .with_method(&[Object(0xc4), Word], &[], &[0x0040_37f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_9500, lifecycle::destruct_19(Ptr)))
        .with_method(&[Object(0x30)], &[], &[0x0046_ffb0, 0x0059_1300], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_9960, lifecycle::destruct_20(Ptr)))
        .with_method(&[Object(4)], &[], &[0x0050_e9f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_b770, lifecycle::construct_12(Ptr) -> Ptr))
        .with_method(&[Object(0x1c)], &[], &[0x0058_b3f0, 0x0058_bc30], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_bc00, lifecycle::destruct_21(Ptr)))
        .family(&FORMS)
        .with_method(&[Object(8)], &[], &[0x004e_de70], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_dc10, lifecycle::tes_form_destruct_2(Ptr)))
        .with_method(
            &[Object(0x58)],
            &[],
            &[0x0048_3710, 0x0048_9070, 0x0048_3630],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0058_e8c0,
        lifecycle::bgs_impact_data_set_destruct(Ptr)
    ))
    .with_method(&[Object(0x1c)], &[], &[0x0048_3630], false)
    .run()
    .assert_same();
}

#[test]
fn callbacks_from_0058efd0() {
    Diff::new(entry!(0x0058_efd0, lifecycle::impact_swap_construct(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0x34)], &[], &[0x0040_3d30], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0059_02d0, lifecycle::bgsmenuicon_destruct(Ptr)))
        .with_method(
            &[Object(0x1c)],
            &[],
            &[0x0048_3710, 0x0040_2c40, 0x0048_3630],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0059_0470, lifecycle::bgs_menu_icon_save(Ptr)))
        .with_method(
            &[Object(0x1c)],
            &[],
            &[0x0048_55a0, 0x0048_e370, 0x0048_5680],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0059_06d0,
        lifecycle::clear_data_invoke_in_order(Ptr)
    ))
    .with_method(&[Word], &[], &[0x0086_cf00, 0x0059_10d0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0059_0b60, lifecycle::bgsmessage_load(Ptr) -> Ptr))
        .with_method(&[Object(0xc)], &[], &[0x0040_37b0, 0x0068_0890], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0059_a720, lifecycle::tes_caravan_card_save(Ptr)))
        .with_method(
            &[Object(0xbc)],
            &[],
            &[
                0x0048_55a0,
                0x0048_7010,
                0x0048_a520,
                0x0048_e370,
                0x0047_a240,
                0x0048_cca0,
                0x0047_b560,
                0x0050_d100,
                0x0050_3650,
                0x0048_5910,
                0x0048_5e00,
                0x0048_5680,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0059_adb0,
        lifecycle::tescaravan_invoke_forward_target(Ptr, u32)
    ))
    .with_method(&[Word, Word], &[], &[0x0048_4c20], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0059_b850,
        lifecycle::save_game_invoke_field_78(Ptr, u32)
    ))
    .with_method(
        &[Object(0x7c), Word],
        &[],
        &[0x0048_4c20, 0x0048_e9e0],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0059_b9c0,
        lifecycle::tes_caravan_deck_destruct(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0x2c)], &[], &[0x0047_0470, 0x0040_3d30], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005a_68b0,
        lifecycle::tesloadscreen_invoke_start_form(Ptr)
    ))
    .with_method(&[Word], &[], &[0x0048_55a0, 0x0048_5680], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005e_2c10, lifecycle::tessound_test_string_set(Ptr, Ptr) -> bool))
        .family(&FORMS)
        .with_method(&[Object(0x40), Word], &[], &[0x0040_37f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_2ca0, lifecycle::tes_sound_destruct(Ptr)))
        .with_method(
            &[Object(0x40)],
            &[],
            &[0x0040_37d0, 0x0059_1300, 0x0050_f740],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005e_3510,
        lifecycle::tessound_invoke_swap_u32(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0xe)], &[], &[0x0040_1080, 0x0040_7a90], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005e_6c30,
        lifecycle::bgsentrypointfunction_clear(Ptr)
    ))
    .with_method(&[Object(0x60)], &[], &[0x0048_4ab0, 0x0048_4490], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005e_c140,
        lifecycle::bgsquestobjective_destruct(Ptr)
    ))
    .family(&FORMS)
    .with_method(
        &[Object(0x18)],
        &[],
        &[0x005e_c1f0, 0x0046_ffb0, 0x0040_37d0],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005e_c1b0,
        lifecycle::bgsquestobjective_construct(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0x24)], &[], &[0x0043_8390], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005e_c310, lifecycle::bgsquestobjective_query_string_length(Ptr) -> u32))
        .family(&FORMS)
        .with_method(&[Object(0xc)], &[], &[0x0040_48e0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005e_c440,
        lifecycle::bgsquestobjective_call_member_string_set(Ptr, u32)
    ))
    .family(&FORMS)
    .with_method(&[Object(0xc), Word], &[], &[0x0040_37f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005e_db10, lifecycle::destruct_22(Ptr)))
        .family(&FORMS)
        .with_method(&[Object(0x34)], &[], &[0x005e_eff0, 0x005e_ee10], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_db70, lifecycle::destruct_23(Ptr)))
        .with_method(&[Object(0x18)], &[], &[0x005e_f1d0, 0x005e_ee10], false)
        .run()
        .assert_same();
}

#[test]
fn callbacks_from_005edbd0() {
    Diff::new(entry!(0x005e_dbd0, lifecycle::destruct_24(Ptr)))
        .with_method(&[Object(0x18)], &[], &[0x005e_f3b0, 0x005e_ee10], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_f1d0, lifecycle::bgsragdoll_destruct(Ptr)))
        .family(&FORMS)
        .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_f3b0, lifecycle::bgsragdoll_destruct_2(Ptr)))
        .family(&FORMS)
        .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_5780, lifecycle::invoke_field_6c(Ptr, Ptr)))
        .with_method(
            &[Object(0x74), Word],
            &[],
            &[0x0048_4d60, 0x0086_5e50],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_57c0, lifecycle::invoke_field_6c_2(Ptr, u32)))
        .with_method(
            &[Object(0x74), Word],
            &[],
            &[0x0048_4da0, 0x0086_4980],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_6710, lifecycle::tes_form_destruct_3(Ptr)))
        .with_method(
            &[Object(0x3c)],
            &[],
            &[0x0047_ffa0, 0x0048_e2e0, 0x0059_1300, 0x0048_3630],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_90c0, lifecycle::tescreature_test_form_flags_test(Ptr) -> bool))
        .with_method(&[Object(0x34)], &[], &[0x0046_1580], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_90e0, lifecycle::tescreature_test_form_flags_test_2(Ptr) -> bool))
        .with_method(&[Object(0x34)], &[], &[0x0046_1580], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_c120, lifecycle::tes_form_destruct_4(Ptr)))
        .with_method(
            &[Object(0x28)],
            &[],
            &[0x0048_e2e0, 0x0059_1300, 0x0048_3630],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_c760, lifecycle::tes_full_name_destruct(Ptr)))
        .with_method(
            &[Object(0x40)],
            &[],
            &[
                0x005f_c840,
                0x0046_ffb0,
                0x0048_ba70,
                0x0059_1300,
                0x0048_3630,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005f_c800,
        lifecycle::tes_faction_update_field_44(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0x4c)], &[], &[0x0040_3d30], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005f_c900, lifecycle::bs_string_t_destruct(Ptr)))
        .with_method(&[Object(0x14)], &[], &[0x0048_e2e0, 0x0040_37d0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_cf10, lifecycle::construct_15(Ptr) -> Ptr))
        .with_method(&[Object(0x14)], &[], &[0x0040_37b0, 0x0048_e270], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005f_d660,
        lifecycle::tesfaction_invoke_form(Ptr, u32, u32)
    ))
    .with_method(
        &[Object(0x28), Word, Word],
        &[],
        &[0x008d_0600, 0x0048_c930],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005f_d7d0,
        lifecycle::tesfaction_invoke_form_2(Ptr, u32)
    ))
    .with_method(
        &[Object(0x28), Word],
        &[],
        &[0x0045_34f0, 0x0048_cb40],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005f_db90, lifecycle::tes_hair_destruct(Ptr)))
        .with_method(
            &[Object(0x40)],
            &[],
            &[0x0048_e2e0, 0x0048_9070, 0x0059_1300, 0x0048_3630],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_f890, lifecycle::idle_anim_root_construct(Ptr, Ptr) -> Ptr))
        .with_method(
            &[Object(0x3c), Word],
            &[],
            &[
                0x0058_b3f0,
                0x0040_37b0,
                0x0040_37f0,
                0x0086_4280,
                0x0060_0ab0,
                0x0040_3d30,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_ffc0, lifecycle::idle_anim_root_destruct(Ptr)))
        .family(&FORMS)
        .with_method(&[Object(0x34)], &[], &[0x0040_37d0, 0x0058_b450], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_0eb0, lifecycle::tesidlemanager_destruct(Ptr)))
        .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_3bb0, lifecycle::tesnpc_invoke_field_1c4(Ptr)))
        .family(&FORMS)
        .with_method(&[Object(0x1cc)], &[], &[0x0066_b0d0], false)
        .run()
        .assert_same();
}

#[test]
fn callbacks_from_0060b9b0() {
    Diff::new(entry!(0x0060_b9b0, lifecycle::tesnpc_destruct(Ptr)))
        .family(&FORMS)
        .with_method(&[Object(8)], &[], &[0x004e_de70], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_bac0, lifecycle::tesnpc_destruct_2(Ptr)))
        .family(&FORMS)
        .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0061_3850,
        lifecycle::tesrace_invoke_hair_list(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Word], &[], &[0x0045_bb80, 0x0047_0470], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0061_3950, lifecycle::tesrace_invoke_eye_list(Ptr)))
        .with_method(&[Word], &[], &[0x0050_3650, 0x0047_0470], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_54b0, lifecycle::tes_reputation_destruct(Ptr)))
        .with_method(
            &[Object(0x34)],
            &[],
            &[
                0x0048_3710,
                0x0047_a1a0,
                0x0040_2c40,
                0x0059_1300,
                0x0048_3630,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_6640, lifecycle::tesreputation_load_game(Ptr, u32, u32) -> u32))
        .with_method(&[Word, Word, Word], &[], &[0x0048_4c50], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_7f40, lifecycle::tes_form_destruct_5(Ptr)))
        .with_method(&[Object(0x24)], &[], &[0x0048_e2e0, 0x0048_3630], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_8960, lifecycle::tes_form_start_form_4(Ptr)))
        .with_method(
            &[Object(0x40)],
            &[0x011c_beb0],
            &[0x0048_55a0, 0x0048_5910, 0x0048_5680],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_c190, lifecycle::testopicinfo_destruct(Ptr)))
        .with_method(&[Object(0x14)], &[], &[0x0061_c330, 0x0046_ffb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_c330, lifecycle::invoke_field_8(Ptr)))
        .family(&FORMS)
        .with_method(&[Object(0x14)], &[], &[0x0047_0470], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_ce40, lifecycle::testopicinfo_query_list_construct(Ptr) -> Ptr))
        .family(&FORMS)
        .with_method(&[Object(0x14)], &[], &[0x0096_a2d0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0061_f150,
        lifecycle::tes_topic_info_add_topic_list(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Word], &[0x011d_ea3c], &[0x0043_6aa0, 0x0095_27b0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0066_6050,
        lifecycle::ni_t_pointer_map_unsigned_int_change_data_p_delete_item(Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(0x10), Object(0xc)], &[], &[0x0045_cee0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0067_0760, lifecycle::invoke_field_6(Ptr)))
        .family(&FORMS)
        .with_method(&[Object(0xc)], &[], &[0x0040_1080, 0x0040_7a90], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0067_c5e0,
        lifecycle::tes_patrol_package_data_save_game(Ptr, u32)
    ))
    .family(&FORMS)
    .with_method(&[Object(9), Word], &[], &[0x0086_5e50], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0067_c620,
        lifecycle::tes_patrol_package_data_load_game(Ptr, u32)
    ))
    .family(&FORMS)
    .with_method(&[Object(9), Word], &[], &[0x0086_4980], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0067_c6c0,
        lifecycle::packagedatapatrol_init_item(Ptr, Ptr)
    ))
    .with_method(&[Object(8), Word], &[], &[0x0041_fd00, 0x0067_e190], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0067_d9c0,
        lifecycle::packagedatauseweapon_destruct(Ptr)
    ))
    .with_method(&[Object(4)], &[], &[0x0067_d970], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0086_3d60,
        lifecycle::tessaveloadgame_destruct(Ptr)
    ))
    .family(&FORMS)
    .with_method(&[Object(8)], &[], &[0x004e_de70], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0086_3d90, lifecycle::tessaveloadgame_query_array_add_at(Ptr, u32) -> u32))
        .family(&FORMS)
        .with_method(&[Object(0x10), Word], &[], &[0x0086_4240], false)
        .run()
        .assert_same();
}

#[test]
fn globals_from_00615720() {
    Diff::new(entry!(
        0x0061_5720,
        lifecycle::interface_initialize_globals()
    ))
    .family(&FORMS)
    .with_method(&[], &[0x0119_a0bc], &[0x0070_3fa0], false)
    .run()
    .assert_same();
}
