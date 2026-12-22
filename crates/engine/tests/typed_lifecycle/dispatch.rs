use super::*;
use engine_typed::dispatch::{lifecycle, DISPATCH};

#[test]
fn construction_from_00802860() {
    Diff::new(entry!(0x0080_2860, lifecycle::construct(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Object(0x44)], &[], &[], false)
        .goes_by_address(&[0x00a7_1cc0])
        .run()
        .assert_same();
    Diff::new(entry!(0x0080_2b20, lifecycle::construct_2(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Object(4), Word], &[], &[0x0080_2b80], false)
        .goes_by_address(&[0x00a7_1cc0])
        .run()
        .assert_same();
    Diff::new(entry!(0x0081_5300, lifecycle::construct_3(Ptr) -> Ptr))
        .with_method(&[Object(0xc)], &[], &[0x0045_34f0], false)
        .goes_by_address(&[0x00a7_1cc0])
        .run()
        .assert_same();
    Diff::new(entry!(0x0083_da50, lifecycle::menu_topic_construct(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_method(
            &[Object(0x2c)],
            &[],
            &[0x0040_37b0, 0x0096_a2d0, 0x0040_37f0],
            false,
        )
        .goes_by_address(&[0x00a7_1cc0])
        .run()
        .assert_same();
    Diff::new(entry!(0x0084_fda0, lifecycle::bs_string_t_construct(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Object(0x34)], &[], &[0x0040_37b0], false)
        .goes_by_address(&[0x00a7_1cc0])
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_ce90, lifecycle::combat_action_activate_combat_item_construct(Ptr, u32) -> Ptr)).with_method(&[Object(4), Word], &[], &[0x0097_9bd0, 0x0098_4390, 0x0097_adc0], false).goes_by_address(&[0x00a7_1cc0]).run().assert_same();
    Diff::new(entry!(0x009f_cfc0, lifecycle::construct_5(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Object(4), Word], &[], &[0x00fd_f0cc], false)
        .goes_by_address(&[0x00a7_1cc0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a5_7640, lifecycle::ni_float_interp_controller_construct(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Object(4)], &[], &[0x00a3_8e00], false)
        .goes_by_address(&[0x00a7_1cc0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a5_7790, lifecycle::ni_bool_interp_controller_construct(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Object(4)], &[], &[0x00a3_8e00], false)
        .goes_by_address(&[0x00a7_1cc0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a8_4c90, lifecycle::ni_skin_data_bone_data_bone_data(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Object(0x4c)], &[], &[], false)
        .goes_by_address(&[0x00a7_1cc0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a8_f440, lifecycle::ni_shader_construct(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Object(0x14)], &[0x0109_b220], &[0x00fd_f1c0], false)
        .goes_by_address(&[0x00a7_1cc0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a9_be80, lifecycle::ni_shader_constant_map_construct(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Object(0xc), Word], &[], &[0x00fd_f1c0], false)
        .goes_by_address(&[0x00a7_1cc0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_1d10, lifecycle::ni_mem_stream_construct(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Object(0x10)], &[], &[], false)
        .goes_by_address(&[0x00a7_1cc0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_e9f0, lifecycle::construct_8(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Object(4), Word], &[], &[0x006b_3eb0], false)
        .goes_by_address(&[0x00a7_1cc0])
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00b0_2e20, lifecycle::s_textures_initialize_m_ui_leaf_texture_count(Ptr) -> Ptr),
    )
    .family(&DISPATCH)
    .with_method(&[Object(0x1c)], &[], &[], false)
    .goes_by_address(&[0x00a7_1cc0])
    .run()
    .assert_same();
    Diff::new(entry!(0x00ba_8630, lifecycle::ni_rtti_construct(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Object(0x5c)], &[], &[0x00b6_6f50], false)
        .goes_by_address(&[0x00a7_1cc0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00be_08f0, lifecycle::ni_d3_d_pixel_shader_construct(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Object(0x30), Word], &[], &[0x00e8_97d0], false)
        .goes_by_address(&[0x00a7_1cc0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c0_4d20, lifecycle::effect_cinematic_construct(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Object(0x68)], &[], &[0x00ba_4080], false)
        .goes_by_address(&[0x00a7_1cc0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c0_5420, lifecycle::effect_refraction_construct(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_method(
            &[Object(0x60)],
            &[],
            &[0x00ba_4080, 0x00ec_782f, 0x00a9_0180],
            false,
        )
        .goes_by_address(&[0x00a7_1cc0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c1_a480, lifecycle::ni_tri_strips_ov2(Ptr, Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Object(4), Word], &[], &[0x00a7_1cc0], false)
        .goes_by_address(&[0x00a7_1cc0])
        .run()
        .assert_same();
}

#[test]
fn construction_from_00c1a660() {
    Diff::new(entry!(0x00c1_a660, lifecycle::tall_grass_tri_shape_construct(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Object(4), Word], &[], &[0x00a7_4480], false)
        .goes_by_address(&[0x00a7_4480])
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_c7e0, lifecycle::hkp_action_construct(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Object(0x18), Word], &[], &[0x00cb_0a70], false)
        .goes_by_address(&[0x00a7_4480])
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_7910, lifecycle::hk_semaphore_clear(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Object(4)], &[], &[], false)
        .goes_by_address(&[0x00a7_4480])
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00e6_87a0, lifecycle::ni_dx9_source_texture_data_construct(Ptr, Ptr, Ptr) -> Ptr),
    )
    .family(&DISPATCH)
    .with_method(&[Object(0x84), Word, Word], &[], &[0x00e8_a260], false)
    .goes_by_address(&[0x00a7_4480, 0x00e8_a260])
    .run()
    .assert_same();
    Diff::new(entry!(0x00ec_3093, lifecycle::out_of_range_ctor(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Object(4), Word], &[], &[0x0044_a310], false)
        .goes_by_address(&[0x00a7_4480])
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_3246, lifecycle::mutex_ctor(Ptr) -> Ptr))
        .with_method(&[Object(4)], &[], &[0x0040_1000, 0x00ec_3acf], false)
        .goes_by_address(&[0x00a7_4480])
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_35ff, lifecycle::locimp_ctor(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Object(0x1c), Word], &[], &[0x0044_a4c0], false)
        .goes_by_address(&[0x00a7_4480])
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_3a4f, lifecycle::construct_9(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Object(4), Word], &[], &[0x00ad_0630, 0x00ac_fc10], false)
        .goes_by_address(&[0x00a7_4480])
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_78e0, lifecycle::construct_10(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Object(0xc)], &[], &[], false)
        .goes_by_address(&[0x00a7_4480])
        .run()
        .assert_same();
}

#[test]
fn fields_from_00802a00() {
    Diff::new(entry!(0x0080_2a00, lifecycle::object_get(Ptr, u32, u32) -> u32))
        .family(&DISPATCH)
        .with_method(&[Word, Word, Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0081_26e0, lifecycle::set_field_140(Ptr, u32)))
        .family(&DISPATCH)
        .with_method(&[Object(0x144), Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_4060, lifecycle::get_field_11(Ptr) -> u8))
        .family(&DISPATCH)
        .with_method(&[Object(0x15)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0084_fc50,
        lifecycle::initialize_field_2c(Ptr, Ptr)
    ))
    .family(&DISPATCH)
    .with_method(&[Object(0x34), Object(8)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0088_b0a0, lifecycle::set_value_offset(Ptr, u32)))
        .family(&DISPATCH)
        .with_method(&[Object(0x524), Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008a_8150, lifecycle::set_field_1c(Ptr, u8)))
        .family(&DISPATCH)
        .with_method(&[Object(0x20), Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_9f00, lifecycle::get_field_144(Ptr) -> u32))
        .family(&DISPATCH)
        .with_method(&[Object(0x148)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_9f40, lifecycle::c_async_reader_get_e_notimpl(u32, u32) -> u32))
        .family(&DISPATCH)
        .with_method(&[Word, Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_a4d0, lifecycle::clear_field_24(Ptr) -> u32))
        .family(&DISPATCH)
        .with_method(&[Object(0x28)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_aba0, lifecycle::e_notimpl_get_e_notimpl(u32, u32, u32) -> u32))
        .family(&DISPATCH)
        .with_method(&[Word, Word, Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_35d0, lifecycle::object_get_2(Ptr, u32, u32) -> u32))
        .family(&DISPATCH)
        .with_method(&[Word, Word, Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_3a30, lifecycle::get_word_1b08(Ptr) -> u32))
        .family(&DISPATCH)
        .with_method(&[Object(0x1b0c)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_5d70, lifecycle::object_get_3(u32) -> u32))
        .family(&DISPATCH)
        .with_method(&[Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_5d80, lifecycle::object_get_4(u32) -> bool))
        .family(&DISPATCH)
        .with_method(&[Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_5da0, lifecycle::object_get_5(u32) -> bool))
        .family(&DISPATCH)
        .with_method(&[Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_6010, lifecycle::object_get_7(u32) -> bool))
        .family(&DISPATCH)
        .with_method(&[Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a3_1240, lifecycle::load_binary_get_field_4(u32) -> u32))
        .family(&DISPATCH)
        .with_method(&[Object(0x11)], &[0x0109_6968], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a8_4c60, lifecycle::construct_7(u32) -> u32))
        .family(&DISPATCH)
        .with_method(&[Object(2)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a9_50e0, lifecycle::ni_specular_property_get_u32(u32) -> u32))
        .family(&DISPATCH)
        .with_method(&[Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_1d30, lifecycle::ni_mem_stream_destruct(Ptr)))
        .family(&DISPATCH)
        .with_method(&[Object(4)], &[], &[], false)
        .run()
        .assert_same();
}

#[test]
fn fields_from_00aaa650() {
    Diff::new(
        entry!(0x00aa_a650, lifecycle::bs_save_data_system_utility_get(Ptr, u32, u32, u32) -> u32),
    )
    .family(&DISPATCH)
    .with_method(&[Word, Word, Word, Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00aa_a6d0, lifecycle::object_get_8(u32) -> u32))
        .family(&DISPATCH)
        .with_method(&[Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_1340, lifecycle::bs_file_cache_get(u32, u32, u32) -> u32))
        .family(&DISPATCH)
        .with_method(&[Word, Word, Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_1350, lifecycle::bs_file_cache_get_2(u32, u32) -> bool))
        .family(&DISPATCH)
        .with_method(&[Word, Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_5bd0, lifecycle::install_table(u32)))
        .family(&DISPATCH)
        .with_method(&[Object(0x54)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b7_9db0,
        lifecycle::bs_shader_initialize_field_60(Ptr, u32, u8)
    ))
    .family(&DISPATCH)
    .with_method(&[Object(0x68), Word, Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c0_4d50,
        lifecycle::initialize_field_58(Ptr, u32)
    ))
    .family(&DISPATCH)
    .with_method(&[Object(0x60), Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00c1_a640, lifecycle::set_field_c4(Ptr, u16)))
        .family(&DISPATCH)
        .with_method(&[Object(0xc8), Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_4c30, lifecycle::object_get_9(Ptr, u32) -> bool))
        .family(&DISPATCH)
        .with_method(&[Word, Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_4fc0, lifecycle::object_get_10(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Word, Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_57e0, lifecycle::get_u32(Ptr) -> u32))
        .family(&DISPATCH)
        .with_method(&[Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c9_0350, lifecycle::object_get_11(Ptr) -> u32))
        .family(&DISPATCH)
        .with_method(&[Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c9_d8b0, lifecycle::get_u32_2(Ptr, u32) -> u32))
        .family(&DISPATCH)
        .with_method(&[Word, Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ca_9600, lifecycle::get_field_10(Ptr) -> u32))
        .family(&DISPATCH)
        .with_method(&[Object(0x14)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ca_c900, lifecycle::get_field_74(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Object(0x78)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e6_87e0,
        lifecycle::ni_dx9_source_texture_data_set_field_64(Ptr, u32)
    ))
    .family(&DISPATCH)
    .with_method(&[Object(0x68), Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e6_8820, lifecycle::ni_dx9_source_texture_data_get_field_74(Ptr) -> u32))
        .family(&DISPATCH)
        .with_method(&[Object(0x78)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e8_0610,
        lifecycle::initialize_global_object(u32)
    ))
    .family(&DISPATCH)
    .with_method(&[Object(0x3c)], &[0x0126_f74c], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00ec_7af9, lifecycle::set_pointer(u32)))
        .family(&DISPATCH)
        .with_method(&[Word], &[0x0126_fd9c], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_a520, lifecycle::ni_material_resource_get_field_18(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Object(0x1c)], &[], &[], false)
        .run()
        .assert_same();
}

#[test]
fn fields_from_00eea530() {
    Diff::new(entry!(0x00ee_a530, lifecycle::get_field_28(Ptr) -> u32))
        .family(&DISPATCH)
        .with_method(&[Object(0x2c)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00ee_a550,
        lifecycle::ni_material_resource_set_field_20(Ptr, u32)
    ))
    .family(&DISPATCH)
    .with_method(&[Object(0x24), Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ee_a560,
        lifecycle::ni_material_resource_set_field_24(Ptr, u32)
    ))
    .family(&DISPATCH)
    .with_method(&[Object(0x28), Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ee_a570,
        lifecycle::ni_material_resource_set_field_28(Ptr, u32)
    ))
    .family(&DISPATCH)
    .with_method(&[Object(0x2c), Word], &[], &[], false)
    .run()
    .assert_same();
}

#[test]
fn callbacks_from_0083b770() {
    Diff::new(entry!(0x0083_b770, lifecycle::query_member_construct(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Object(0x10)], &[], &[0x0041_a250], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0083_b7d0, lifecycle::invoke_member_destruct(Ptr)))
        .with_method(&[Object(0x10)], &[], &[0x0048_3710], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0084_4840, lifecycle::destruct(Ptr)))
        .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0084_4940, lifecycle::destruct_2(Ptr)))
        .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0084_4a40, lifecycle::destruct_3(Ptr)))
        .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0084_4e80, lifecycle::destruct_4(Ptr)))
        .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0084_4fa0,
        lifecycle::bs_simple_array_destruct(Ptr)
    ))
    .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0084_b720, lifecycle::destruct_5(Ptr)))
        .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0084_fe50, lifecycle::bs_string_t_destruct(Ptr)))
        .family(&DISPATCH)
        .with_method(
            &[Object(0x34)],
            &[],
            &[0x0085_1540, 0x0040_1030, 0x0040_37d0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0084_ff30, lifecycle::invoke_base_path(Ptr, u32)))
        .family(&DISPATCH)
        .with_method(
            &[Word, Word],
            &[],
            &[
                0x004d_c110,
                0x0040_6d30,
                0x0040_3df0,
                0x0046_4f30,
                0x0040_6d50,
                0x00fd_f0b8,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_4100, lifecycle::destruct_6(Ptr)))
        .with_method(&[Object(8)], &[], &[0x004e_de70], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_d480, lifecycle::destruct_7(Ptr)))
        .family(&DISPATCH)
        .with_method(&[Object(4)], &[], &[0x006c_6200], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_7250, lifecycle::construct_4(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Word], &[], &[0x0086_c6a0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_ce60, lifecycle::interlocked_increment_construct(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Word, Word], &[], &[0x00fd_f1c0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_62d0, lifecycle::construct_6(u32, u32) -> u32))
        .family(&DISPATCH)
        .with_method(&[Object(0x3c), Word], &[], &[0x00fd_f060], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00a2_9640,
        lifecycle::ni_color_a_invoke_load_base(Ptr, Ptr)
    ))
    .with_method(&[Object(8), Word], &[], &[0x00a3_da20, 0x00a6_9800], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00a2_9660, lifecycle::ni_color_a_query_save_base(Ptr, Ptr) -> u32))
        .family(&DISPATCH)
        .family(&engine_typed::anim_keys::ANIM_KEYS)
        .family(&engine_typed::nimain::NIMAIN)
        .inputs(&[Input::Of(VALUES)])
        .setup(|e, case| {
            let stream = e.mem.alloc(0x254);
            let output = e.mem.alloc(0x10);
            e.mem.set_u32(stream + 0x250, output);
            e.mem.set_u32(output + 0xc, 0x0341_0000);
            e.register_double(0x0341_0000, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });
            vec![stream, argument(e, Object(20), case.word(0), 0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a3_1680, lifecycle::id_tag_construct(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_method(&[Word], &[], &[0x00a3_12d0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00a9_9c40,
        lifecycle::ni_extra_data_update_extra_data_copy_members(Ptr, Ptr, Ptr)
    ))
    .family(&DISPATCH)
    .with_method(
        &[Object(0x10), Object(0x10), Word],
        &[],
        &[0x00a7_b330],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00ad_7000, lifecycle::bs_audio_destruct(Ptr)))
        .family(&DISPATCH)
        .with_method(&[Object(0x18)], &[], &[0x00ae_a0d0], false)
        .run()
        .assert_same();
}

#[test]
fn callbacks_from_00aff090() {
    Diff::new(entry!(0x00af_f090, lifecycle::close_handle_query_close_handle(Ptr) -> u32))
        .family(&DISPATCH)
        .with_method(&[Object(0x14)], &[], &[0x00fd_f07c], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_2e80, lifecycle::s_textures_release(Ptr)))
        .family(&DISPATCH)
        .with_method(&[Object(0x1c)], &[], &[0x00aa_4060], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b4_f540,
        lifecycle::invoke_render_step(u32, u32, u32, u32)
    ))
    .family(&DISPATCH)
    .with_method(
        &[Word, Word, Word, Word],
        &[],
        &[0x00b9_7d20, 0x00b9_84f0],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00b7_1410, lifecycle::destruct_8(Ptr)))
        .family(&DISPATCH)
        .with_method(&[Object(0x64)], &[], &[0x00b7_1300, 0x00ba_a0e0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_8670, lifecycle::is_equal_test_base_slot_5_c(Ptr, u32) -> bool))
        .family(&DISPATCH)
        .with_method(&[Word, Word], &[], &[0x00b6_65c0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_3750, lifecycle::volumetric_fog_shader_property_query_shader_property_load(Ptr, u32) -> u32)).family(&DISPATCH).with_method(&[Object(0x64), Word], &[], &[0x00ba_92c0, 0x00a6_9800], false).run().assert_same();
    Diff::new(entry!(0x00bc_3780, lifecycle::volumetric_fog_shader_property_query_shader_property_save(Ptr, u32) -> u32)).family(&DISPATCH).with_method(&[Object(0x64), Word], &[], &[0x00ba_9380, 0x00a6_98a0], false).run().assert_same();
    Diff::new(entry!(0x00be_08e0, lifecycle::test_pass_step(Ptr) -> bool))
        .family(&DISPATCH)
        .with_method(&[Object(0x60)], &[], &[0x00e8_04d0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c1_a680, lifecycle::tall_grass_tri_shape_query_bound_update(Ptr) -> u32))
        .family(&DISPATCH)
        .with_method(&[Object(0xcc)], &[], &[0x00a7_fdd0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_5680, lifecycle::attach_point_array_dtor(Ptr)))
        .with_method(&[Object(8)], &[], &[0x00aa_10f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ca_95e0, lifecycle::hk_base_object_destruct(Ptr)))
        .family(&DISPATCH)
        .with_method(&[Object(0x10)], &[], &[0x00c9_05b0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d5_4e60,
        lifecycle::bhk_height_field_shape_dtor(Ptr)
    ))
    .family(&DISPATCH)
    .with_method(
        &[Object(4)],
        &[0x0126_8f8c],
        &[0x00c8_76a0, 0x00c8_4c50],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ec_1a00,
        lifecycle::interlocked_increment_release(Ptr)
    ))
    .family(&DISPATCH)
    .with_method(&[Object(0x40)], &[], &[0x00fd_f1b4, 0x00fd_f1c0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00ec_3260, lifecycle::destruct_9(Ptr)))
        .with_method(&[Object(4)], &[], &[0x00ec_3adf, 0x0040_1030], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_3277, lifecycle::query_mutex_lock(Ptr) -> u32))
        .with_method(&[Object(4)], &[], &[0x00ec_3aef], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_3280, lifecycle::query_mutex_unlock(Ptr) -> u32))
        .with_method(&[Object(4)], &[], &[0x00ec_3aff], false)
        .run()
        .assert_same();
}

#[test]
fn globals_from_0086d580() {
    Diff::new(entry!(0x0086_d580, lifecycle::get_object() -> u32))
        .family(&DISPATCH)
        .with_method(&[], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_ea24, lifecycle::read_global_library_first_cell() -> u32))
        .family(&DISPATCH)
        .with_method(&[], &[0x011a_6224], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_5870, lifecycle::read_global_flag() -> u8))
        .family(&DISPATCH)
        .with_method(&[], &[0x011f_3630], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_5fc0, lifecycle::object_get_6() -> bool))
        .family(&DISPATCH)
        .with_method(&[], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_1d40, lifecycle::read_global_endian_flag() -> u8))
        .family(&DISPATCH)
        .with_method(&[], &[0x011f_607c], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_8ee0, lifecycle::get_vtable() -> u32))
        .family(&DISPATCH)
        .with_method(&[], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_a060, lifecycle::get_crc_table() -> u32))
        .family(&DISPATCH)
        .with_method(&[], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b7_1440, lifecycle::ni_rtti_get_lighting_property_rtti() -> u32))
        .family(&DISPATCH)
        .with_method(&[], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b7_9dd0, lifecycle::get_rtti_get_record() -> Ptr))
        .family(&DISPATCH)
        .with_method(&[], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_8680, lifecycle::ni_rtti_get_speedtree_billboard_rtti() -> u32))
        .family(&DISPATCH)
        .with_method(&[], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00bc_3100, lifecycle::bs_material_emittance_mult_controller_get_rtti() -> u32),
    )
    .family(&DISPATCH)
    .with_method(&[], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00bc_3340, lifecycle::bs_refraction_fire_period_controller_get_rtti() -> u32),
    )
    .family(&DISPATCH)
    .with_method(&[], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00bc_3610, lifecycle::bs_refraction_strength_controller_get_rtti() -> u32))
        .family(&DISPATCH)
        .with_method(&[], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_37a0, lifecycle::volumetric_fog_shader_property_get_fog_rtti() -> u32))
        .family(&DISPATCH)
        .with_method(&[], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_3ba0, lifecycle::hair_shader_property_get_hair_rtti() -> u32))
        .family(&DISPATCH)
        .with_method(&[], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c1_a3a0, lifecycle::get_rtti_get_ptr() -> Ptr))
        .family(&DISPATCH)
        .with_method(&[], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c1_a650, lifecycle::tall_grass_tri_shape_get_grass_shape_rtti() -> u32))
        .family(&DISPATCH)
        .with_method(&[], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_1280, lifecycle::get_static_object_address() -> u32))
        .family(&DISPATCH)
        .with_method(&[], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e8_0630, lifecycle::invoke_release_first()))
        .with_method(&[], &[], &[0x00e8_03f0, 0x00e7_ed80], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_34d4, lifecycle::read_global_global_locale() -> u32))
        .family(&DISPATCH)
        .with_method(&[], &[0x0126_fb98], &[], false)
        .run()
        .assert_same();
}

fn menu_map(global: u32) -> impl Fn(&mut Engine, &engine_core::typed::diff::Case) -> Vec<u32> {
    move |e, _| {
        e.map(global, 20);
        allocator::install(e, |e, a| {
            let size = allocator::size(e, a);
            let block = e.mem.alloc(size);
            e.mem.write(block, &vec![0x6b; size as usize]);
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        e.register(0x00ec_61c0, |e, a| {
            e.mem.write(a[0], &vec![0; a[2] as usize]);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        observe(e, &[0x00ec_658f], &[(global, 20)], 0, 0);
        vec![]
    }
}

#[test]
fn globals_from_00edd4e7() {
    Diff::new(entry!(0x00ed_d4e7, lifecycle::initialize() -> u32))
        .family(&DISPATCH)
        .with_method(&[], &[], &[0x00fd_f180], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_8900, lifecycle::initialize_globals()))
        .family(&DISPATCH)
        // The callee answers a bool.
        .with_values(&[], &[0x011c_8fa1], &[0x0050_e6c0], false, &[0, 1])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00f9_e0e0,
        lifecycle::create_event_a_initialize_globals()
    ))
    .family(&DISPATCH)
    .with_method(&[], &[0x011d_d3b0], &[0x00fd_f0cc], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00fa_4860, lifecycle::construct_11()))
        .with_method(&[], &[], &[0x0040_1050], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_3250, lifecycle::initialize_globals_2()))
        .family(&DISPATCH)
        .goes_by_address(&[0x00ec_658f, 0x00ec_61c0])
        .setup(menu_map(0x011f_32f4))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_32e0, lifecycle::initialize_globals_3()))
        .family(&DISPATCH)
        .with_method(
            &[],
            &[0x011f_3318, 0x011f_331c, 0x011f_3320],
            &[0x00ec_658f],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_3310, lifecycle::initialize_globals_4()))
        .family(&DISPATCH)
        .with_method(
            &[],
            &[0x011f_3324, 0x011f_3328, 0x011f_332c],
            &[0x00ec_658f],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_3360, lifecycle::initialize_globals_5()))
        .family(&DISPATCH)
        .with_method(&[], &[0x011f_3348, 0x011f_334c], &[0x00ec_658f], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_3390, lifecycle::initialize_globals_6()))
        .family(&DISPATCH)
        .with_method(&[], &[0x011f_3350, 0x011f_3354], &[0x00ec_658f], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_3dc0, lifecycle::initialize_globals_7()))
        .family(&DISPATCH)
        .goes_by_address(&[0x00ec_658f, 0x00ec_61c0])
        .setup(menu_map(0x011f_34e0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_3e10, lifecycle::initialize_globals_8()))
        .family(&DISPATCH)
        .goes_by_address(&[0x00ec_658f, 0x00ec_61c0])
        .setup(menu_map(0x011f_34f4))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_3e60, lifecycle::initialize_globals_9()))
        .family(&DISPATCH)
        .with_method(&[], &[0x011f_3508], &[0x00ec_658f], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_41d0, lifecycle::get_tick_count_initialize()))
        .family(&DISPATCH)
        .with_method(&[], &[], &[0x00fd_f060, 0x00aa_50f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_49f0, lifecycle::initialize_globals_10()))
        .family(&DISPATCH)
        .with_method(
            &[],
            &[
                0x011f_365c,
                0x011f_3660,
                0x011f_3664,
                0x011f_426c,
                0x011f_4270,
                0x011f_4274,
            ],
            &[],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_58b0, lifecycle::initialize_globals_11()))
        .family(&DISPATCH)
        .with_method(
            &[],
            &[0x011f_4790, 0x011f_4794, 0x011f_4798],
            &[0x00fd_f0b4, 0x00ec_658f],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00fb_66d0,
        lifecycle::get_tick_count_initialize_2()
    ))
    .family(&DISPATCH)
    .with_method(&[], &[], &[0x00fd_f060, 0x00aa_50f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00fb_7080, lifecycle::initialize_globals_12()))
        .family(&DISPATCH)
        .with_method(
            &[],
            &[0x011f_6df0, 0x011f_6df4, 0x011f_6df8],
            &[0x00ec_658f],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_8740, lifecycle::initialize_2()))
        .family(&DISPATCH)
        .with_method(&[], &[], &[0x00b0_dce0, 0x00ec_658f], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_88c0, lifecycle::initialize_3()))
        .family(&DISPATCH)
        .with_method(&[], &[], &[0x00b1_7db0, 0x00ec_658f], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_88f0, lifecycle::initialize_4()))
        .family(&DISPATCH)
        .with_method(&[], &[], &[0x00b1_7db0, 0x00ec_658f], false)
        .run()
        .assert_same();
}

#[test]
fn globals_from_00fb8920() {
    Diff::new(entry!(0x00fb_8920, lifecycle::initialize_5()))
        .family(&DISPATCH)
        .with_method(&[], &[], &[0x00b1_7db0, 0x00ec_658f], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_8950, lifecycle::initialize_6()))
        .family(&DISPATCH)
        .with_method(&[], &[], &[0x00b1_7db0, 0x00ec_658f], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_8cc0, lifecycle::initialize_globals_13()))
        .family(&DISPATCH)
        .with_method(
            &[],
            &[0x011f_8d84, 0x011f_8d88],
            &[0x00b0_7f20, 0x00ec_658f],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_92a0, lifecycle::initialize_globals_14()))
        .family(&DISPATCH)
        .with_method(&[], &[0x011f_8ebc], &[0x00ec_658f], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_ab30, lifecycle::initialize_globals_15()))
        .family(&DISPATCH)
        .with_method(&[], &[0x011a_d80e, 0x0120_1fd4], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_bb00, lifecycle::initialize_globals_16()))
        .goes_by_address(&[0x00c4_6530])
        .family(&DISPATCH)
        .with_method(&[], &[0x0120_2e20], &[0x00c4_6530, 0x00ec_658f], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fc_1530, lifecycle::initialize_globals_17()))
        .family(&DISPATCH)
        .with_method(
            &[],
            &[
                0x011b_9e78,
                0x011b_9e7c,
                0x011b_9f78,
                0x011b_9f90,
                0x011b_9fa8,
                0x011b_9fc0,
            ],
            &[],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00fc_3b30, lifecycle::initialize_globals_18()))
        .family(&DISPATCH)
        .with_method(
            &[],
            &[
                0x011b_c1f8,
                0x011b_c1fc,
                0x011b_c270,
                0x011b_c288,
                0x011b_c2b8,
            ],
            &[],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00fc_7200, lifecycle::initialize_globals_19()))
        .family(&DISPATCH)
        .with_method(&[], &[0x011b_e5f0, 0x011b_e650, 0x011b_e668], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fc_7680, lifecycle::fld1_initialize()))
        .family(&DISPATCH)
        .with_method(&[], &[], &[0x00ea_b8a0, 0x00ec_658f], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fc_78de, lifecycle::initialize_7()))
        .with_method(&[], &[], &[0x00ec_df44, 0x00ec_3a4f, 0x00ec_658f], false)
        .run()
        .assert_same();
}
