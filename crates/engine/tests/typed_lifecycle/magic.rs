use super::*;
use engine_typed::magic::{lifecycle, MAGIC};

#[test]
fn callbacks_from_00402bc0() {
    Diff::new(entry!(
        0x0040_2bc0,
        lifecycle::tes_bound_object_destruct(Ptr)
    ))
    .with_method(&[Object(0x34)], &[], &[0x0040_a140, 0x0050_e9f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0040_2ea0, lifecycle::update(Ptr)))
        .family(&MAGIC)
        .with_method(&[Object(0xcc)], &[], &[0x0048_3710], true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_2ef0, lifecycle::invoke_field_3c(Ptr)))
        .with_method(&[Object(0x40)], &[], &[0x0040_6340, 0x0048_3710], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0040_3720,
        lifecycle::alchemy_item_data_invoke_swap_word_endian(Ptr)
    ))
    .family(&MAGIC)
    .with_method(&[Object(0x14)], &[], &[0x0040_1080], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0040_37b0, lifecycle::calendar_get_date_string(Ptr) -> Ptr))
        .with_method(&[Word], &[], &[0x0040_3970], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_37d0, lifecycle::destruct(Ptr)))
        .with_method(&[Word], &[], &[0x0040_37f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_3d50, lifecycle::effect_item_destruct(Ptr)))
        .with_method(
            &[Object(0x20)],
            &[],
            &[0x0040_9140, 0x0068_0fe0, 0x0068_08b0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_3ee0, lifecycle::effectitem_test_p_effect_setting(Ptr) -> bool))
        .with_method(&[Object(0x18)], &[], &[0x0040_3c60], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_4650, lifecycle::effect_item_get_associated_skill(Ptr) -> u32))
        .family(&MAGIC)
        .with_method(&[Object(0x18)], &[], &[0x0070_ec90], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_4c80, lifecycle::effectitem_destruct(Ptr)))
        .family(&MAGIC)
        .with_method(&[Object(4)], &[], &[0x008d_0360], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_4d80, lifecycle::effectitem_query(Ptr, u32, Ptr) -> Ptr))
        .family(&MAGIC)
        .with_method(&[Word, Word, Word], &[], &[0x00ec_65a6], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_5370, lifecycle::effectitem_destruct_2(Ptr)))
        .family(&MAGIC)
        .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_9b40, lifecycle::destruct_2(Ptr)))
        .with_method(
            &[Object(0x98)],
            &[],
            &[
                0x0040_2ef0,
                0x0047_5380,
                0x0048_eaf0,
                0x0040_2c40,
                0x0048_a490,
                0x0040_2bc0,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_9c40, lifecycle::update_2(Ptr)))
        .family(&MAGIC)
        .with_method(&[Object(0xa4)], &[], &[0x0048_3710], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_c0e0, lifecycle::construct(Ptr, u32) -> Ptr))
        .with_method(&[Word, Word], &[], &[0x0040_3970, 0x0040_37f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0040_c130,
        lifecycle::wait_for_single_object_ex_invoke_wait(Ptr)
    ))
    .family(&MAGIC)
    .with_method(&[Object(8)], &[], &[0x0040_19a0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0040_e2c0, lifecycle::spell_item_destruct(Ptr)))
        .with_method(&[Object(0x28)], &[], &[0x0040_9340, 0x0040_9210], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_24c0, lifecycle::bstecreatetask_destruct(Ptr)))
        .family(&MAGIC)
        .with_method(&[Object(4)], &[], &[0x00a5_d3d0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_2510, lifecycle::query_constructor_body(Ptr, u32) -> Ptr))
        .with_method(&[Word, Word], &[], &[0x0068_2530], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_26d0, lifecycle::invoke(Ptr)))
        .family(&MAGIC)
        .with_method(&[Object(4)], &[], &[0x004e_de70], false)
        .run()
        .assert_same();
}

#[test]
fn callbacks_from_00682860() {
    Diff::new(entry!(
        0x0068_2860,
        lifecycle::bs_temp_effect_destructor(Ptr)
    ))
    .family(&MAGIC)
    .with_method(&[Object(0x18)], &[], &[0x00a5_d3d0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0068_2a30,
        lifecycle::bs_temp_effect_save_game_ov2(Ptr, u32)
    ))
    .family(&MAGIC)
    .with_method(&[Object(0x18), Word], &[], &[0x0086_5e50], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0068_2a80,
        lifecycle::bs_temp_effect_load_game_ov2(Ptr, u32)
    ))
    .family(&MAGIC)
    .with_method(&[Object(0x18), Word], &[], &[0x0086_4980], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0068_37f0,
        lifecycle::bstempeffectdebris_destruct(Ptr)
    ))
    .with_method(&[Object(4)], &[], &[0x0062_e290, 0x0068_3850], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0068_a8d0,
        lifecycle::update_restart_impact_sounds(Ptr, u32)
    ))
    .with_method(&[Object(0x5c), Word], &[], &[0x0068_a600], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0068_ab80, lifecycle::destruct_3(Ptr)))
        .family(&MAGIC)
        .with_method(&[Object(8)], &[], &[0x004e_de70], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0068_c9f0,
        lifecycle::bstempeffectsimpledecal_update_mark_changed(Ptr, f32)
    ))
    .family(&MAGIC)
    .with_method(&[Object(0x40), Float], &[], &[0x004b_c480], true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0068_eb30,
        lifecycle::bstempeffectsimpledecal_destruct(Ptr)
    ))
    .family(&MAGIC)
    .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0080_f2f0,
        lifecycle::value_and_conditions_effect_load_game(Ptr, u32)
    ))
    .with_method(
        &[Object(0x50), Word],
        &[0x011d_e45c],
        &[0x0080_2dd0, 0x0085_79e0],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0080_f320,
        lifecycle::value_and_conditions_effect_save_game(Ptr, u32)
    ))
    .with_method(
        &[Object(0x50), Word],
        &[],
        &[0x0080_6230, 0x0086_5e50],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0081_be80,
        lifecycle::magic_hit_effect_save_game_ov2(Ptr, u32)
    ))
    .with_method(
        &[Object(0x28), Word],
        &[],
        &[0x0068_2a30, 0x0086_5e50, 0x0086_5df0],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0081_bed0,
        lifecycle::magic_hit_effect_load_game_ov2(Ptr, u32)
    ))
    .with_method(
        &[Object(0x28), Word],
        &[],
        &[0x0068_2a80, 0x0086_4980, 0x0086_48e0],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0082_2630,
        lifecycle::magicshaderhiteffect_destruct(Ptr)
    ))
    .family(&MAGIC)
    .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0082_ba30,
        lifecycle::value_and_conditions_effect_save_game_ov2(Ptr, u32)
    ))
    .with_method(
        &[Object(0x50), Word],
        &[0x011d_e45c],
        &[0x0080_2db0, 0x0085_79b0],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0082_d110,
        lifecycle::vampirism_effect_init_load_game(Ptr, u32)
    ))
    .with_method(&[Word, Word], &[], &[0x0080_5670, 0x00ec_43fb], false)
    .run()
    .assert_same();
}

#[test]
fn construction_from_00402c20() {
    Diff::new(entry!(0x0040_2c20, lifecycle::tes_icon_construct(Ptr) -> Ptr))
        .family(&MAGIC)
        .with_method(&[Object(4)], &[], &[0x0048_e270], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_2d00, lifecycle::tes_full_name_construct(Ptr) -> Ptr))
        .with_method(&[Object(8)], &[], &[0x0040_2d30, 0x0040_37b0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_3ba0, lifecycle::effect_item_data_initialize_i_area(Ptr) -> Ptr))
        .family(&MAGIC)
        .with_method(&[Object(0x14)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_4920, lifecycle::effectitem_construct(Ptr, Ptr, u32) -> Ptr))
        .family(&MAGIC)
        .with_method(&[Object(0xc), Word, Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_4d00, lifecycle::effectitem_construct_2(Ptr) -> Ptr))
        .family(&MAGIC)
        .with_method(&[Object(0x10c)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_4d50, lifecycle::effectitem_construct_3(Ptr, u32, u8) -> Ptr))
        .family(&MAGIC)
        .with_method(&[Object(4), Word, Word], &[], &[0x0040_5570], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_98f0, lifecycle::create_form_of_type_construct(Ptr) -> Ptr))
        .with_method(
            &[Object(0x98)],
            &[],
            &[
                0x0040_2b40,
                0x0048_a3d0,
                0x0040_2c20,
                0x0048_cc50,
                0x0048_eac0,
                0x0047_9320,
                0x0047_5350,
                0x004f_15a0,
                0x0040_9c40,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_e160, lifecycle::spellitem_spellitem(Ptr) -> Ptr))
        .with_method(
            &[Object(0x28)],
            &[],
            &[0x0040_9190, 0x004f_15a0, 0x0040_e330],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_36f0, lifecycle::bstempeffectdebris_construct(Ptr) -> Ptr))
        .with_method(&[Object(4)], &[], &[0x0068_3760], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_37b0, lifecycle::bstempeffectdebris_construct_2(Ptr) -> Ptr))
        .family(&MAGIC)
        .with_method(&[Object(0x10)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_eb00, lifecycle::bstempeffectsimpledecal_construct(Ptr) -> Ptr))
        .family(&MAGIC)
        .with_method(&[Object(4)], &[], &[0x006b_3eb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_2530, lifecycle::magicshaderhiteffect_construct(Ptr) -> Ptr))
        .with_method(&[Object(4)], &[], &[0x0082_2860], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_2580, lifecycle::magicshaderhiteffect_construct_2(Ptr) -> Ptr))
        .with_method(&[Object(4)], &[], &[0x0082_2860], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0082_5710, lifecycle::value_modifier_effect_construct(Ptr, u32, u32, u32) -> Ptr),
    )
    .with_method(&[Object(4), Word, Word, Word], &[], &[0x0082_ba60], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0082_62e0, lifecycle::value_modifier_effect_construct_2(Ptr, u32, u32, u32) -> Ptr)).with_method(&[Object(4), Word, Word, Word], &[], &[0x0082_ba60], false).run().assert_same();
    Diff::new(entry!(0x0082_b7b0, lifecycle::value_and_conditions_effect_construct(Ptr, u32, u32, u32) -> Ptr)).with_method(&[Object(0x50), Word, Word, Word], &[], &[0x0082_ba60], false).run().assert_same();
    Diff::new(
        entry!(0x0082_cf80, lifecycle::vampirism_effect_construct(Ptr, u32, u32, u32) -> Ptr),
    )
    .with_method(&[Object(4), Word, Word, Word], &[], &[0x0080_3d30], false)
    .run()
    .assert_same();
}

#[test]
fn globals_from_0040ab50() {
    Diff::new(entry!(
        0x0040_ab50,
        lifecycle::magicitem_initialize_globals_preloaded_count()
    ))
    .family(&MAGIC)
    .with_method(&[], &[0x011c_3438], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0040_bed0,
        lifecycle::magicitem_initialize_globals_preloaded_count_2()
    ))
    .family(&MAGIC)
    .with_method(&[], &[0x011c_3438], &[], false)
    .run()
    .assert_same();
}

#[test]
fn fields_from_0040e330() {
    Diff::new(entry!(
        0x0040_e330,
        lifecycle::spell_item_data_initialize_field_34(Ptr)
    ))
    .family(&MAGIC)
    .with_method(&[Object(0x44)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0068_3460,
        lifecycle::bstempeffectdebris_set_field_21(Ptr, u32)
    ))
    .family(&MAGIC)
    .with_method(&[Object(0x25), Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0068_5e60,
        lifecycle::bstempeffectgeometrydecal_initialize_field_c(Ptr, u32, u32)
    ))
    .family(&MAGIC)
    .with_method(&[Object(0x10), Word, Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0068_acb0, lifecycle::bstempeffectsimpledecal_get_rtti(Ptr) -> Ptr))
        .family(&MAGIC)
        .with_method(&[Word], &[], &[], false)
        .run()
        .assert_same();
}
