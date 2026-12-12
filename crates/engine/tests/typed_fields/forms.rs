use super::{check_global, check_object, check_values};
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::forms::{fields, FORMS};

#[test]
fn global_from_00401500() {
    check_global(
        Diff::new(entry!(0x0040_1500, fields::read_u8_00401500() -> u8)).family(&FORMS),
        0,
        0x011c_54ba,
        false,
    );
    check_global(
        Diff::new(entry!(0x0047_1f70, fields::read_u32_00471f70() -> u32)).family(&FORMS),
        0,
        0x011f_6078,
        false,
    );
    check_global(
        Diff::new(entry!(0x0047_3070, fields::read_u32_00473070(Ptr) -> u32)).family(&FORMS),
        1,
        0x011c_54cc,
        false,
    );
    check_global(
        Diff::new(entry!(0x0047_3080, fields::read_u32_00473080(Ptr) -> u32)).family(&FORMS),
        1,
        0x011c_54d0,
        false,
    );
    check_global(
        Diff::new(entry!(0x0047_72e0, fields::read_u32_004772e0() -> u32)).family(&FORMS),
        0,
        0x011c_61d8,
        false,
    );
    check_global(
        Diff::new(entry!(0x0047_a500, fields::read_u32_0047a500() -> u32)).family(&FORMS),
        0,
        0x011c_61dc,
        false,
    );
    check_global(
        Diff::new(entry!(0x0047_a510, fields::read_u32_0047a510() -> u32)).family(&FORMS),
        0,
        0x011c_61e0,
        false,
    );
    check_global(
        Diff::new(entry!(0x0048_98e0, fields::read_u8_004898e0() -> u8)).family(&FORMS),
        0,
        0x011a_cdf8,
        false,
    );
    check_global(
        Diff::new(entry!(0x004a_82c0, fields::read_u8_004a82c0() -> bool)).family(&FORMS),
        0,
        0x0118_868c,
        false,
    );
    check_global(
        Diff::new(entry!(0x004b_5f60, fields::read_u32_004b5f60() -> u32)).family(&FORMS),
        0,
        0x011c_61f0,
        false,
    );
    check_global(
        Diff::new(entry!(0x004b_5f70, fields::read_u32_004b5f70() -> u32)).family(&FORMS),
        0,
        0x011c_61f4,
        false,
    );
    check_global(
        Diff::new(entry!(0x004b_5f80, fields::read_u32_004b5f80() -> u32)).family(&FORMS),
        0,
        0x011c_61f8,
        false,
    );
    check_global(
        Diff::new(entry!(0x004b_5f90, fields::read_u32_004b5f90() -> u32)).family(&FORMS),
        0,
        0x011c_61fc,
        false,
    );
    check_global(
        Diff::new(entry!(0x004b_c3d0, fields::write_u32_004bc3d0(u32))).family(&FORMS),
        1,
        0x011f_91d8,
        false,
    );
    check_global(
        Diff::new(entry!(0x004b_c3e0, fields::read_u32_004bc3e0() -> u32)).family(&FORMS),
        0,
        0x011f_91d8,
        false,
    );
    check_global(
        Diff::new(entry!(0x004b_c440, fields::write_f32_004bc440(f32))).family(&FORMS),
        1,
        0x011f_d880,
        true,
    );
    check_global(
        Diff::new(entry!(0x004d_e890, fields::read_u32_004de890() -> Ptr)).family(&FORMS),
        0,
        0x011c_77e4,
        false,
    );
    check_global(
        Diff::new(entry!(0x004d_e8a0, fields::write_f32_004de8a0(f32))).family(&FORMS),
        1,
        0x011f_eda4,
        true,
    );
    check_global(
        Diff::new(entry!(0x004d_e8b0, fields::write_f32_004de8b0(f32))).family(&FORMS),
        1,
        0x011a_d874,
        true,
    );
    check_global(
        Diff::new(entry!(0x004d_e8c0, fields::write_f32_004de8c0(f32))).family(&FORMS),
        1,
        0x011a_d878,
        true,
    );
    check_global(
        Diff::new(entry!(0x004d_e8d0, fields::read_f32_004de8d0() -> f32)).family(&FORMS),
        0,
        0x011a_d878,
        true,
    );
    check_global(
        Diff::new(entry!(0x004e_20b0, fields::write_u8_004e20b0(u8))).family(&FORMS),
        1,
        0x011a_d7b4,
        false,
    );
    check_global(
        Diff::new(entry!(0x004e_20f0, fields::write_u8_004e20f0(u8))).family(&FORMS),
        1,
        0x011f_91c4,
        false,
    );
    check_global(
        Diff::new(entry!(0x004e_2180, fields::read_u8_004e2180() -> u8)).family(&FORMS),
        0,
        0x011c_7a59,
        false,
    );
}

#[test]
fn global_from_004f9230() {
    check_global(
        Diff::new(entry!(0x004f_9230, fields::read_u32_004f9230() -> Ptr)).family(&FORMS),
        0,
        0x011c_8058,
        false,
    );
    check_global(
        Diff::new(entry!(0x0050_39e0, fields::read_u32_005039e0() -> u32)).family(&FORMS),
        0,
        0x011c_6200,
        false,
    );
    check_global(
        Diff::new(entry!(0x0050_de10, fields::read_u32_0050de10() -> u32)).family(&FORMS),
        0,
        0x011c_620c,
        false,
    );
    check_global(
        Diff::new(entry!(0x0052_4cb0, fields::read_u32_00524cb0() -> u32)).family(&FORMS),
        0,
        0x011c_621c,
        false,
    );
    check_global(
        Diff::new(entry!(0x0052_4cc0, fields::read_u32_00524cc0() -> u32)).family(&FORMS),
        0,
        0x011c_6220,
        false,
    );
    check_global(
        Diff::new(entry!(0x0052_5420, fields::read_u8_00525420() -> u8)).family(&FORMS),
        0,
        0x011d_ea2a,
        false,
    );
    check_global(
        Diff::new(entry!(0x0059_3220, fields::read_u32_00593220() -> u32)).family(&FORMS),
        0,
        0x011c_a898,
        false,
    );
    check_global(
        Diff::new(entry!(0x0060_08f0, fields::tes_idle_manager_get_used_item() -> u32))
            .family(&FORMS),
        0,
        0x011c_b6a4,
        false,
    );
    check_global(
        Diff::new(entry!(
            0x0060_0900,
            fields::tes_idle_manager_set_used_item(u32)
        ))
        .family(&FORMS),
        1,
        0x011c_b6a4,
        false,
    );
    check_global(
        Diff::new(entry!(0x0060_0910, fields::read_u32_00600910() -> u32)).family(&FORMS),
        0,
        0x0119_9c8c,
        false,
    );
    check_global(
        Diff::new(entry!(
            0x0060_0920,
            fields::tes_idle_manager_set_used_item_level(u32)
        ))
        .family(&FORMS),
        1,
        0x0119_9c8c,
        false,
    );
    check_global(
        Diff::new(entry!(0x0060_0930, fields::read_u8_00600930() -> u8)).family(&FORMS),
        0,
        0x011c_b6a8,
        false,
    );
    check_global(
        Diff::new(entry!(
            0x0060_0940,
            fields::tes_idle_manager_set_used_item_activate(u8)
        ))
        .family(&FORMS),
        1,
        0x011c_b6a8,
        false,
    );
    check_global(
        Diff::new(entry!(0x0060_41c0, fields::read_u32_006041c0() -> u32)).family(&FORMS),
        0,
        0x011c_6210,
        false,
    );
    check_global(
        Diff::new(entry!(0x0060_7340, fields::read_u32_00607340() -> u32)).family(&FORMS),
        0,
        0x011d_5b50,
        false,
    );
    check_global(
        Diff::new(entry!(0x0061_4630, fields::read_u32_00614630() -> u32)).family(&FORMS),
        0,
        0x0119_b4e4,
        false,
    );
}

#[test]
fn object_from_00402d30() {
    check_object(
        Diff::new(entry!(0x0040_2d30, fields::construct_base_component(Ptr) -> Ptr)).family(&FORMS),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0044_dee0, fields::construct_zero_word(Ptr) -> Ptr)).family(&FORMS),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0046_0170, fields::write_u32_00460170(Ptr))).family(&FORMS),
        1,
        0,
        0x88,
        false,
    );
    check_object(
        Diff::new(entry!(0x0046_0250, fields::read_u32_00460250(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0046_0340, fields::read_u32_00460340(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0046_2e60, fields::write_u8_00462e60(Ptr, u8))).family(&FORMS),
        2,
        0,
        0x428,
        false,
    );
    check_object(
        Diff::new(entry!(0x0046_4d30, fields::write_u8_00464d30(Ptr, u8))).family(&FORMS),
        2,
        0,
        0x620,
        false,
    );
    check_object(
        Diff::new(entry!(0x0046_4db0, fields::read_u8_00464db0(Ptr) -> u8)).family(&FORMS),
        1,
        0,
        0x428,
        false,
    );
    check_object(
        Diff::new(entry!(0x0046_4dd0, fields::read_u32_00464dd0(Ptr) -> u32)).family(&FORMS),
        1,
        0,
        0x3e0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0046_7bb0, fields::read_u32_00467bb0(Ptr) -> u32)).family(&FORMS),
        1,
        0,
        0x264,
        false,
    );
    check_object(
        Diff::new(entry!(0x0046_94c0, fields::read_f32_004694c0(Ptr) -> f32)).family(&FORMS),
        1,
        0,
        0x3dc,
        true,
    );
    check_object(
        Diff::new(entry!(0x0046_a060, fields::read_u32_0046a060(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        0xa8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0046_dcc0, fields::write_u8_0046dcc0(Ptr, u8))).family(&FORMS),
        2,
        0,
        0xf4,
        false,
    );
    check_object(
        Diff::new(entry!(0x0046_dce0, fields::write_f32_0046dce0(Ptr, f32))).family(&FORMS),
        2,
        0,
        0x24,
        true,
    );
    check_object(
        Diff::new(entry!(0x0046_e8c0, fields::read_u8_0046e8c0(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        0x100,
        false,
    );
    check_object(
        Diff::new(entry!(0x0046_f070, fields::read_u32_0046f070(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        0xa8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0047_2380, fields::read_u32_00472380(Ptr) -> u32)).family(&FORMS),
        1,
        0,
        0x150,
        false,
    );
    check_object(
        Diff::new(entry!(0x0047_6c70, fields::write_u32_00476c70(Ptr, u32))).family(&FORMS),
        2,
        0,
        0xe0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0047_7ba0, fields::read_u32_00477ba0(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0047_bcf0, fields::read_u8_0047bcf0(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        0x100,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0047_fe10,
            fields::tes_attack_damage_form_initialize_data_component(Ptr)
        ))
        .family(&FORMS),
        1,
        0,
        4,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x0047_ff30, fields::tes_attack_damage_form_get_attack_damage(Ptr) -> u16),
        )
        .family(&FORMS),
        1,
        0,
        4,
        false,
    );
    check_object(
        Diff::new(entry!(0x0048_0d10, fields::tes_biped_model_form_is_power_armor(Ptr) -> bool))
            .family(&FORMS),
        1,
        0,
        8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0048_0d30, fields::read_u8_00480d30(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        8,
        false,
    );
}

#[test]
fn object_from_00480d90() {
    check_object(
        Diff::new(entry!(0x0048_0d90, fields::tes_biped_model_form_get_playable(Ptr) -> bool))
            .family(&FORMS),
        1,
        0,
        8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0048_2f20, fields::read_u8_00482f20(Ptr) -> u8)).family(&FORMS),
        1,
        0,
        0x620,
        false,
    );
    check_object(
        Diff::new(entry!(0x0048_3170, fields::write_u16_00483170(Ptr, u16))).family(&FORMS),
        2,
        0,
        8,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0048_7220,
            fields::tes_health_form_initialize_data_component(Ptr)
        ))
        .family(&FORMS),
        1,
        0,
        4,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0048_bad0,
            fields::tes_reaction_form_initialize_data_component(Ptr)
        ))
        .family(&FORMS),
        1,
        0,
        0xc,
        false,
    );
    check_object(
        Diff::new(entry!(0x0049_38c0, fields::read_u8_004938c0(Ptr) -> u8)).family(&FORMS),
        1,
        0,
        0x384,
        false,
    );
    check_object(
        Diff::new(entry!(0x004a_7cd0, fields::write_u32_004a7cd0(Ptr))).family(&FORMS),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x004b_9e00, fields::grid_array_ctor(Ptr) -> Ptr)).family(&FORMS),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x004b_ca60, fields::read_u32_004bca60(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        4,
        false,
    );
    check_object(
        Diff::new(entry!(0x004b_e180, fields::read_f32_004be180(Ptr) -> f32)).family(&FORMS),
        1,
        0,
        0x17c,
        true,
    );
    check_object(
        Diff::new(entry!(0x004b_e580, fields::read_u8_004be580(Ptr) -> u8)).family(&FORMS),
        1,
        0,
        0x240,
        false,
    );
    check_object(
        Diff::new(entry!(0x004b_fd80, fields::read_u8_004bfd80(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        0x180,
        false,
    );
    check_object(
        Diff::new(entry!(0x004c_0bd0, fields::read_u8_004c0bd0(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        8,
        false,
    );
    check_object(
        Diff::new(entry!(0x004c_0cd0, fields::write_u32_004c0cd0(Ptr, u32))).family(&FORMS),
        2,
        0,
        0x1f0,
        false,
    );
    check_object(
        Diff::new(entry!(0x004c_94d0, fields::read_u8_004c94d0(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        0xac,
        false,
    );
    check_object(
        Diff::new(entry!(0x004d_8a00, fields::read_u16_004d8a00(Ptr) -> u16)).family(&FORMS),
        1,
        0,
        0x3c,
        false,
    );
    check_object(
        Diff::new(entry!(0x004e_2100, fields::write_u8_004e2100(Ptr, u8))).family(&FORMS),
        2,
        0,
        0x166,
        false,
    );
    check_object(
        Diff::new(entry!(0x004e_2120, fields::write_u8_004e2120(Ptr, u8))).family(&FORMS),
        2,
        0,
        0x167,
        false,
    );
    check_object(
        Diff::new(entry!(0x004e_2140, fields::write_u32_004e2140(Ptr, u32))).family(&FORMS),
        2,
        0,
        0x168,
        false,
    );
    check_object(
        Diff::new(entry!(0x004f_b970, fields::read_u8_004fb970(Ptr) -> u8)).family(&FORMS),
        1,
        0,
        0xd9,
        false,
    );
    check_object(
        Diff::new(entry!(0x004f_bb50, fields::write_u32_004fbb50(Ptr))).family(&FORMS),
        1,
        0,
        0x58,
        false,
    );
    check_object(
        Diff::new(entry!(0x004f_bf00, fields::write_u32_004fbf00(Ptr, u32))).family(&FORMS),
        2,
        0,
        0x6c,
        false,
    );
    check_object(
        Diff::new(entry!(0x004f_cbd0, fields::write_u8_004fcbd0(Ptr, u8))).family(&FORMS),
        2,
        0,
        0x79a,
        false,
    );
    check_object(
        Diff::new(entry!(0x004f_d3a0, fields::read_u32_004fd3a0(Ptr) -> u32)).family(&FORMS),
        1,
        0,
        0x74,
        false,
    );
}

#[test]
fn object_from_004fd3c0() {
    check_object(
        Diff::new(entry!(0x004f_d3c0, fields::read_u32_004fd3c0(Ptr) -> u32)).family(&FORMS),
        1,
        0,
        0x84,
        false,
    );
    check_object(
        Diff::new(entry!(0x004f_d400, fields::read_u32_004fd400(Ptr) -> u32)).family(&FORMS),
        1,
        0,
        0xa0,
        false,
    );
    check_object(
        Diff::new(entry!(0x004f_d4f0, fields::read_u32_004fd4f0(Ptr) -> u32)).family(&FORMS),
        1,
        0,
        0x60,
        false,
    );
    check_object(
        Diff::new(entry!(0x004f_ebb0, fields::write_u32_004febb0(Ptr, u32))).family(&FORMS),
        2,
        0,
        0x74,
        false,
    );
    check_object(
        Diff::new(entry!(0x004f_ebd0, fields::write_u32_004febd0(Ptr, u32))).family(&FORMS),
        2,
        0,
        0x7c,
        false,
    );
    check_object(
        Diff::new(entry!(0x004f_ebf0, fields::write_u32_004febf0(Ptr, u32))).family(&FORMS),
        2,
        0,
        0x94,
        false,
    );
    check_object(
        Diff::new(entry!(0x004f_f7e0, fields::write_u32_004ff7e0(Ptr) -> Ptr)).family(&FORMS),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0050_2cb0, fields::write_u32_00502cb0(Ptr, u32))).family(&FORMS),
        2,
        0,
        0xbc,
        false,
    );
    check_object(
        Diff::new(entry!(0x0050_5c00, fields::read_u8_00505c00(Ptr) -> u8)).family(&FORMS),
        1,
        0,
        0x99,
        false,
    );
    check_object(
        Diff::new(entry!(0x0050_5c20, fields::read_u8_00505c20(Ptr) -> u8)).family(&FORMS),
        1,
        0,
        0x9a,
        false,
    );
    check_object(
        Diff::new(entry!(0x0050_7740, fields::write_u32_00507740(Ptr, u32))).family(&FORMS),
        2,
        0,
        0x110,
        false,
    );
    check_object(
        Diff::new(entry!(0x0050_7760, fields::write_u32_00507760(Ptr, u32))).family(&FORMS),
        2,
        0,
        0x114,
        false,
    );
    check_object(
        Diff::new(entry!(0x0050_7b00, fields::read_f32_00507b00(Ptr) -> f32)).family(&FORMS),
        1,
        0,
        0x4c,
        true,
    );
    check_object(
        Diff::new(entry!(0x0050_7b20, fields::read_f32_00507b20(Ptr) -> f32)).family(&FORMS),
        1,
        0,
        0x118,
        true,
    );
    check_object(
        Diff::new(entry!(0x0050_7e10, fields::read_f32_00507e10(Ptr) -> f32)).family(&FORMS),
        1,
        0,
        0x8c,
        true,
    );
    check_object(
        Diff::new(entry!(0x0050_8050, fields::read_f32_00508050(Ptr) -> f32)).family(&FORMS),
        1,
        0,
        0x44,
        true,
    );
    check_object(
        Diff::new(entry!(0x0050_8070, fields::read_f32_00508070(Ptr) -> f32)).family(&FORMS),
        1,
        0,
        0x110,
        true,
    );
    check_object(
        Diff::new(entry!(0x0050_8100, fields::read_f32_00508100(Ptr) -> f32)).family(&FORMS),
        1,
        0,
        0x30,
        true,
    );
    check_object(
        Diff::new(entry!(0x0050_8120, fields::read_f32_00508120(Ptr) -> f32)).family(&FORMS),
        1,
        0,
        0x34,
        true,
    );
    check_object(
        Diff::new(entry!(0x0050_81b0, fields::read_f32_005081b0(Ptr) -> f32)).family(&FORMS),
        1,
        0,
        0x58,
        true,
    );
    check_object(
        Diff::new(entry!(0x0050_8d70, fields::read_u32_00508d70(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0050_94b0, fields::read_u8_005094b0(Ptr) -> u8)).family(&FORMS),
        1,
        0,
        0xe,
        false,
    );
    check_object(
        Diff::new(entry!(0x0050_9aa0, fields::read_u8_00509aa0(Ptr) -> u8)).family(&FORMS),
        1,
        0,
        0x4a,
        false,
    );
    check_object(
        Diff::new(entry!(0x0050_9b20, fields::write_u16_00509b20(Ptr, u16))).family(&FORMS),
        2,
        0,
        0x4c,
        false,
    );
}

#[test]
fn object_from_0050c9e0() {
    check_object(
        Diff::new(entry!(0x0050_c9e0, fields::write_u32_0050c9e0(Ptr, u32))).family(&FORMS),
        2,
        0,
        0xb8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0050_d1d0, fields::read_u32_0050d1d0(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        0xa8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0050_d1f0, fields::read_u32_0050d1f0(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        0xa8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0050_d210, fields::read_u32_0050d210(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        0xa8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0050_d230, fields::read_u32_0050d230(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        0xa8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0050_dd90, fields::read_u32_0050dd90(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        0xa8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0051_0620, fields::write_u32_00510620(Ptr) -> Ptr)).family(&FORMS),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0051_4450, fields::read_u8_00514450(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0051_6bf0, fields::read_u32_00516bf0(Ptr) -> u32)).family(&FORMS),
        1,
        0,
        0x90,
        false,
    );
    check_object(
        Diff::new(entry!(0x0051_9020, fields::write_u32_00519020(Ptr, u32))).family(&FORMS),
        2,
        0,
        0x688,
        false,
    );
    check_object(
        Diff::new(entry!(0x0051_a980, fields::write_u32_0051a980(Ptr))).family(&FORMS),
        1,
        0,
        0xa8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0052_4cd0, fields::read_u8_00524cd0(Ptr) -> u8)).family(&FORMS),
        1,
        0,
        0xd,
        false,
    );
    check_object(
        Diff::new(entry!(0x0052_4d10, fields::read_u8_00524d10(Ptr) -> u8)).family(&FORMS),
        1,
        0,
        0x64b,
        false,
    );
    check_object(
        Diff::new(entry!(0x0052_4d30, fields::write_u8_00524d30(Ptr, u8))).family(&FORMS),
        2,
        0,
        0x1f8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0052_4d50, fields::read_u8_00524d50(Ptr) -> u8)).family(&FORMS),
        1,
        0,
        0x1f8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0052_5be0, fields::read_u8_00525be0(Ptr) -> u8)).family(&FORMS),
        1,
        0,
        0xb0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0058_b470, fields::read_u8_0058b470(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        0x28,
        false,
    );
    check_object(
        Diff::new(entry!(0x0058_b4d0, fields::read_u8_0058b4d0(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        0x28,
        false,
    );
    check_object(
        Diff::new(entry!(0x0058_b4f0, fields::read_u8_0058b4f0(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        0x28,
        false,
    );
    check_object(
        Diff::new(entry!(0x0058_ccd0, fields::read_u32_0058ccd0(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        0x44,
        false,
    );
    check_object(
        Diff::new(entry!(0x0058_ce30, fields::read_u32_0058ce30(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        0x44,
        false,
    );
    check_object(
        Diff::new(entry!(0x0058_de80, fields::read_u8_0058de80(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        0x44,
        false,
    );
    check_object(
        Diff::new(entry!(0x0058_e430, fields::write_u32_0058e430(Ptr, u32))).family(&FORMS),
        2,
        0,
        0x50,
        false,
    );
    check_object(
        Diff::new(entry!(0x005e_6420, fields::write_u32_005e6420(Ptr) -> Ptr)).family(&FORMS),
        1,
        0,
        0,
        false,
    );
}

#[test]
fn object_from_005e6470() {
    check_object(
        Diff::new(entry!(0x005e_6470, fields::write_u32_005e6470(Ptr))).family(&FORMS),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x005e_9fb0, fields::bgs_entry_point_perk_entry_get_function(Ptr) -> u8))
            .family(&FORMS),
        1,
        0,
        9,
        false,
    );
    check_object(
        Diff::new(entry!(0x005f_5820, fields::write_u32_005f5820(Ptr))).family(&FORMS),
        1,
        0,
        0x6c,
        false,
    );
    check_object(
        Diff::new(entry!(0x005f_5f80, fields::read_u32_005f5f80(Ptr) -> u32)).family(&FORMS),
        1,
        0,
        0x60,
        false,
    );
    check_object(
        Diff::new(entry!(0x005f_5fa0, fields::read_u16_005f5fa0(Ptr) -> u16)).family(&FORMS),
        1,
        0,
        0x64,
        false,
    );
    check_object(
        Diff::new(entry!(0x005f_5fc0, fields::read_u16_005f5fc0(Ptr) -> u16)).family(&FORMS),
        1,
        0,
        0x66,
        false,
    );
    check_object(
        Diff::new(entry!(0x005f_5fe0, fields::read_u16_005f5fe0(Ptr) -> u16)).family(&FORMS),
        1,
        0,
        0x68,
        false,
    );
    check_object(
        Diff::new(entry!(0x005f_60c0, fields::read_u32_005f60c0(Ptr) -> u32)).family(&FORMS),
        1,
        0,
        0x70,
        false,
    );
    check_object(
        Diff::new(entry!(0x005f_78e0, fields::write_u32_005f78e0(Ptr) -> Ptr)).family(&FORMS),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x005f_a2c0, fields::write_u8_005fa2c0(Ptr, u8))).family(&FORMS),
        2,
        0,
        0x12d,
        false,
    );
    check_object(
        Diff::new(entry!(0x005f_bdb0, fields::write_u8_005fbdb0(Ptr, u8))).family(&FORMS),
        2,
        0,
        0x12c,
        false,
    );
    check_object(
        Diff::new(entry!(0x005f_c1b0, fields::write_u8_005fc1b0(Ptr))).family(&FORMS),
        1,
        0,
        0x30,
        false,
    );
    check_object(
        Diff::new(entry!(0x005f_dc30, fields::write_u8_005fdc30(Ptr))).family(&FORMS),
        1,
        0,
        0x48,
        false,
    );
    check_object(
        Diff::new(entry!(0x005f_df60, fields::read_u8_005fdf60(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        0x48,
        false,
    );
    check_object(
        Diff::new(entry!(0x005f_df80, fields::read_u8_005fdf80(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        0x48,
        false,
    );
    check_object(
        Diff::new(entry!(0x005f_f260, fields::read_u8_005ff260(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        0x3e,
        false,
    );
    check_object(
        Diff::new(entry!(0x0060_47a0, fields::read_u8_006047a0(Ptr) -> u8)).family(&FORMS),
        1,
        0,
        0x7c5,
        false,
    );
    check_object(
        Diff::new(entry!(0x0060_7350, fields::read_u16_00607350(Ptr) -> u16)).family(&FORMS),
        1,
        0,
        0x4f8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0060_7830, fields::write_f32_00607830(Ptr, f32))).family(&FORMS),
        2,
        0,
        0x1a8,
        true,
    );
    check_object(
        Diff::new(entry!(0x0061_3fb0, fields::write_u8_00613fb0(Ptr, u8))).family(&FORMS),
        2,
        0,
        0xe1,
        false,
    );
    check_object(
        Diff::new(entry!(0x0061_59e0, fields::write_u32_006159e0(Ptr, u32))).family(&FORMS),
        2,
        0,
        0xe0c,
        false,
    );
    check_object(
        Diff::new(entry!(0x0064_4640, fields::read_i8_00644640(Ptr) -> i8)).family(&FORMS),
        1,
        0,
        0x7c,
        false,
    );
    check_object(
        Diff::new(entry!(0x0064_4660, fields::read_f32_00644660(Ptr) -> f32)).family(&FORMS),
        1,
        0,
        0xe0,
        true,
    );
    check_object(
        Diff::new(entry!(0x0064_4790, fields::read_f32_00644790(Ptr) -> f32)).family(&FORMS),
        1,
        0,
        0x80,
        true,
    );
}

#[test]
fn object_from_006447b0() {
    check_object(
        Diff::new(entry!(0x0064_47b0, fields::read_f32_006447b0(Ptr) -> f32)).family(&FORMS),
        1,
        0,
        0x84,
        true,
    );
    check_object(
        Diff::new(entry!(0x0064_47d0, fields::read_f32_006447d0(Ptr) -> f32)).family(&FORMS),
        1,
        0,
        0xf4,
        true,
    );
    check_object(
        Diff::new(entry!(0x0064_47f0, fields::read_f32_006447f0(Ptr) -> f32)).family(&FORMS),
        1,
        0,
        0xfc,
        true,
    );
    check_object(
        Diff::new(entry!(0x0064_4930, fields::read_f32_00644930(Ptr) -> f32)).family(&FORMS),
        1,
        0,
        0x94,
        true,
    );
    check_object(
        Diff::new(entry!(0x0064_4950, fields::read_f32_00644950(Ptr) -> f32)).family(&FORMS),
        1,
        0,
        0x100,
        true,
    );
    check_object(
        Diff::new(entry!(0x0064_4970, fields::read_f32_00644970(Ptr) -> f32)).family(&FORMS),
        1,
        0,
        0x104,
        true,
    );
    check_object(
        Diff::new(entry!(0x0064_4a30, fields::read_i8_00644a30(Ptr) -> i8)).family(&FORMS),
        1,
        0,
        0x58,
        false,
    );
    check_object(
        Diff::new(entry!(0x0064_4a50, fields::read_f32_00644a50(Ptr) -> f32)).family(&FORMS),
        1,
        0,
        0xc4,
        true,
    );
    check_object(
        Diff::new(entry!(0x0064_4cc0, fields::read_i8_00644cc0(Ptr) -> i8)).family(&FORMS),
        1,
        0,
        0x59,
        false,
    );
    check_object(
        Diff::new(entry!(0x0064_6230, fields::read_u32_00646230(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        0x12c,
        false,
    );
    check_object(
        Diff::new(entry!(0x0064_6f50, fields::read_f32_00646f50(Ptr) -> f32)).family(&FORMS),
        1,
        0,
        0x124,
        true,
    );
    check_object(
        Diff::new(entry!(0x0064_7790, fields::read_u32_00647790(Ptr) -> bool)).family(&FORMS),
        1,
        0,
        0x12c,
        false,
    );
    check_object(
        Diff::new(entry!(0x0064_7ac0, fields::read_u8_00647ac0(Ptr) -> u8)).family(&FORMS),
        1,
        0,
        0x62,
        false,
    );
    check_object(
        Diff::new(entry!(0x0067_d920, fields::write_u32_0067d920(Ptr) -> Ptr)).family(&FORMS),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0067_d970, fields::write_u32_0067d970(Ptr))).family(&FORMS),
        1,
        0,
        0,
        false,
    );
}

#[test]
fn values_from_0044faa0() {
    check_values(
        Diff::new(entry!(0x0044_faa0, fields::member_address_0044faa0(Ptr) -> u32)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0046_2270, fields::member_address_00462270(Ptr) -> Ptr)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0046_2e80, fields::member_address_00462e80(Ptr) -> Ptr)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0046_2ea0, fields::member_address_00462ea0(Ptr) -> Ptr)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0046_4df0, fields::member_address_00464df0(Ptr) -> Ptr)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0046_4e10, fields::member_address_00464e10(Ptr) -> Ptr)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0046_4e30, fields::member_address_00464e30(Ptr) -> Ptr)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0046_4f30, fields::identity_00464f30(u32) -> u32)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0046_fdf0, fields::constant_0046fdf0(Ptr) -> u32)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0047_0bb0, fields::constant_00470bb0() -> u32)).family(&FORMS),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x0047_3880, fields::constant_00473880(Ptr) -> bool)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0047_3d00, fields::constant_00473d00(Ptr, u32, u32) -> bool))
            .family(&FORMS),
        3,
        false,
    );
    check_values(
        Diff::new(
            entry!(0x004a_60f0, fields::use_weapon_actor_package_data_get_package_type(Ptr) -> u32),
        )
        .family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x004b_5150, fields::bhk_serializable_get_rtti(Ptr) -> u32))
            .family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x004b_5190, fields::bhk_action_get_rtti(Ptr) -> u32)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x004b_51d0, fields::bhk_unary_action_get_rtti(Ptr) -> u32))
            .family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x004b_5210, fields::bhk_mouse_spring_action_get_rtti(Ptr) -> u32))
            .family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x004b_5220, fields::constant_004b5220(Ptr) -> u32)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x004d_5e00, fields::constant_004d5e00() -> u32)).family(&FORMS),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x0050_3650, fields::member_address_00503650(Ptr) -> Ptr)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0050_4e60, fields::member_address_00504e60(Ptr) -> u32)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0050_6370, fields::member_address_00506370(Ptr) -> u32)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0050_6390, fields::member_address_00506390(Ptr) -> u32)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0050_63b0, fields::member_address_005063b0(Ptr) -> u32)).family(&FORMS),
        1,
        false,
    );
}

#[test]
fn values_from_0050c820() {
    check_values(
        Diff::new(entry!(0x0050_c820, fields::member_address_0050c820(Ptr) -> u32)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0050_d100, fields::member_address_0050d100(Ptr) -> u32)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0051_4f30, fields::member_address_00514f30(Ptr) -> u32)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0051_cf90, fields::ni_billboard_node_get_rtti(Ptr) -> u32))
            .family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0051_d150, fields::constant_0051d150(Ptr) -> u32)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0051_d1b0, fields::constant_0051d1b0(Ptr) -> u32)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0052_cf80, fields::ni_float_data_get_rtti(Ptr) -> u32)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0052_d120, fields::ni_color_data_get_rtti(Ptr) -> u32)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0057_eef0, fields::member_address_0057eef0(Ptr) -> Ptr)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x005e_b7e0, fields::member_address_005eb7e0(Ptr) -> u32)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x005f_5760, fields::member_address_005f5760(Ptr) -> Ptr)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0060_6800, fields::member_address_00606800(Ptr) -> u32)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0060_da90, fields::member_address_0060da90(Ptr) -> Ptr)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0061_30e0, fields::member_address_006130e0(Ptr) -> Ptr)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0061_3790, fields::member_address_00613790(Ptr) -> Ptr)).family(&FORMS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0061_e5e0, fields::member_address_0061e5e0(Ptr) -> Ptr)).family(&FORMS),
        1,
        false,
    );
}
