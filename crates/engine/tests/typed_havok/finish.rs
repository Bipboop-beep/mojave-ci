//! Record allocation, vtable probes and the finish-loaded callbacks.
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::havok::{finish, HAVOK};

const TABLE: u32 = 0x01ab_2380;

fn write_table(e: &mut Engine, words: &[u32]) -> Ret {
    e.mem.set_u32(words[0], TABLE ^ words[1]);
    0x8300_0000u32.into_ret()
}

fn check_finish(diff: Diff, argc: usize, target: Option<u32>) {
    const OBJECT_SIZE: u32 = 0x350;
    diff.family(&HAVOK)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 0x5371_ce81])])
        .setup(move |e, c| {
            if let Some(address) = target {
                e.register(address, write_table);
            }
            let object = if c.word(0) == 0 {
                0
            } else {
                let object = e.mem.alloc(OBJECT_SIZE);
                for i in (0..OBJECT_SIZE).step_by(4) {
                    e.mem.set_u32(object + i, 0xa37e_00f0 ^ i);
                }
                object
            };
            let mut words = vec![object];
            if argc == 2 {
                words.push(c.word(1));
            }
            words
        })
        .run()
        .assert_same();
}

fn check_probe(diff: Diff, constructor: Option<u32>) {
    diff.family(&HAVOK)
        .inputs(&[Input::Of(&[TABLE, 0, 0x00ff_abcd])])
        .setup(move |e, c| {
            let value = c.word(0);
            if let Some(constructor) = constructor {
                e.register_double(constructor, move |e, words| {
                    e.mem.set_u32(words[0], value);
                    0xa2a0_1370u32.into_ret()
                });
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn finish_from_00cf69a0() {
    check_finish(
        Diff::new(entry!(0x00cf_69a0, finish::finish_00cf69a0(Ptr, u32) -> u32)),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00d1_f180, finish::finish_00d1f180(Ptr, u32))),
        2,
        Some(0x00c9_ce00),
    );
    check_finish(
        Diff::new(entry!(0x00d4_7f40, finish::finish_00d47f40(Ptr, u32))),
        2,
        Some(0x00d4_8300),
    );
    check_finish(
        Diff::new(entry!(0x00d4_7f70, finish::finish_00d47f70(Ptr, u32))),
        2,
        Some(0x00d4_8320),
    );
    check_finish(
        Diff::new(entry!(0x00d4_8350, finish::finish_00d48350(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00d4_9530, finish::finish_00d49530(u32, u32))),
        2,
        Some(0x00c9_ce00),
    );
    check_finish(
        Diff::new(entry!(0x00d4_b170, finish::finish_00d4b170(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00d4_b1d0, finish::finish_00d4b1d0(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00d4_b230, finish::finish_00d4b230(Ptr, u32))),
        2,
        Some(0x00d4_a180),
    );
    check_finish(
        Diff::new(entry!(0x00d4_b2d0, finish::finish_00d4b2d0(Ptr, u32))),
        2,
        Some(0x00d5_6470),
    );
    check_finish(
        Diff::new(entry!(0x00d4_b300, finish::finish_00d4b300(Ptr, u32))),
        2,
        Some(0x00d5_6f10),
    );
    check_finish(
        Diff::new(entry!(0x00d4_be30, finish::finish_00d4be30(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00d4_be90, finish::finish_00d4be90(Ptr, u32))),
        2,
        Some(0x00d4_ba30),
    );
    check_finish(
        Diff::new(entry!(0x00d4_bf10, finish::finish_00d4bf10(Ptr, u32))),
        2,
        Some(0x00dc_d380),
    );
    check_finish(
        Diff::new(entry!(0x00d6_ae90, finish::finish_00d6ae90(Ptr, u32))),
        2,
        Some(0x00c9_0e00),
    );
    check_finish(
        Diff::new(entry!(0x00d9_f6d0, finish::finish_00d9f6d0(u32, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00da_0760, finish::finish_00da0760(Ptr, u32))),
        2,
        Some(0x00cb_0a70),
    );
    check_finish(
        Diff::new(entry!(0x00da_07b0, finish::finish_00da07b0(Ptr, u32))),
        2,
        Some(0x00cb_0a70),
    );
    check_finish(
        Diff::new(entry!(
            0x00da_0b10,
            finish::hkp_single_shape_container_finish_loaded_object(Ptr, u32)
        )),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00db_7c20, finish::finish_00db7c20(Ptr, u32))),
        2,
        Some(0x00cb_0a70),
    );
    check_finish(
        Diff::new(entry!(0x00dc_cae0, finish::finish_00dccae0(Ptr, u32))),
        2,
        Some(0x00cb_0a70),
    );
    check_finish(
        Diff::new(entry!(0x00dc_ed50, finish::finish_00dced50(Ptr, u32))),
        2,
        Some(0x00d4_dfc0),
    );
    check_finish(
        Diff::new(entry!(0x00de_81a0, finish::finish_00de81a0(Ptr, u32))),
        2,
        Some(0x00d2_1de0),
    );
    check_finish(
        Diff::new(entry!(0x00df_6440, finish::finish_00df6440(Ptr, u32))),
        2,
        None,
    );
}

#[test]
fn finish_from_00dfb390() {
    check_finish(
        Diff::new(entry!(
            0x00df_b390,
            finish::hk_memory_resource_handle_external_link_finish_loaded_object(Ptr, u32)
        )),
        2,
        Some(0x00cb_0a70),
    );
    check_finish(
        Diff::new(entry!(
            0x00df_b3d0,
            finish::hk_memory_resource_handle_finish_loaded_object(Ptr, u32)
        )),
        2,
        Some(0x00e2_ea20),
    );
    check_finish(
        Diff::new(entry!(
            0x00df_b430,
            finish::hk_memory_resource_container_finish_loaded_object(Ptr, u32)
        )),
        2,
        Some(0x00e2_ebc0),
    );
    check_finish(
        Diff::new(entry!(0x00df_b950, finish::finish_00dfb950(Ptr, u32))),
        2,
        Some(0x00ce_5360),
    );
    check_finish(
        Diff::new(entry!(0x00df_b9f0, finish::finish_00dfb9f0(Ptr, u32))),
        2,
        Some(0x00cb_0a70),
    );
    check_finish(
        Diff::new(entry!(0x00df_ba50, finish::finish_00dfba50(Ptr, u32))),
        2,
        Some(0x00e3_4800),
    );
    check_finish(
        Diff::new(entry!(0x00df_bbf0, finish::finish_00dfbbf0(Ptr, u32))),
        2,
        Some(0x00cb_0a70),
    );
    check_finish(
        Diff::new(entry!(0x00df_bc30, finish::finish_00dfbc30(Ptr, u32))),
        2,
        Some(0x00cb_0a70),
    );
    check_finish(
        Diff::new(entry!(0x00df_bc80, finish::finish_00dfbc80(Ptr, u32))),
        2,
        Some(0x00cb_0a70),
    );
    check_finish(
        Diff::new(entry!(
            0x00df_bf50,
            finish::hkp_vehicle_default_suspension_finish_loaded_object(Ptr, u32)
        )),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_c060, finish::finish_00dfc060(Ptr, u32) -> u32)),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_c130, finish::finish_00dfc130(Ptr, u32) -> u32)),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_c280, finish::finish_00dfc280(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_c2a0, finish::finish_00dfc2a0(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_c3e0, finish::finish_00dfc3e0(Ptr, u32))),
        2,
        Some(0x00d2_1de0),
    );
    check_finish(
        Diff::new(entry!(0x00df_c470, finish::finish_00dfc470(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_c520, finish::finish_00dfc520(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_c620, finish::finish_00dfc620(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_c6c0, finish::finish_00dfc6c0(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_c730, finish::finish_00dfc730(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_c770, finish::finish_00dfc770(Ptr, u32))),
        2,
        Some(0x00e3_b060),
    );
    check_finish(
        Diff::new(entry!(0x00df_c900, finish::finish_00dfc900(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_ca90, finish::finish_00dfca90(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_cb00, finish::finish_00dfcb00(Ptr, u32))),
        2,
        None,
    );
}

#[test]
fn finish_from_00dfcb40() {
    check_finish(
        Diff::new(entry!(0x00df_cb40, finish::finish_00dfcb40(Ptr, u32))),
        2,
        Some(0x00e3_b960),
    );
    check_finish(
        Diff::new(entry!(0x00df_cbf0, finish::finish_00dfcbf0(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_cc60, finish::finish_00dfcc60(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_ccd0, finish::finish_00dfccd0(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_cd40, finish::finish_00dfcd40(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_cd80, finish::finish_00dfcd80(Ptr, u32))),
        2,
        Some(0x00dd_0420),
    );
    check_finish(
        Diff::new(entry!(0x00df_cde0, finish::finish_00dfcde0(Ptr, u32))),
        2,
        Some(0x00d5_3df0),
    );
    check_finish(
        Diff::new(entry!(0x00df_ce90, finish::finish_00dfce90(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_d1e0, finish::finish_00dfd1e0(Ptr, u32))),
        2,
        Some(0x00cf_56f0),
    );
    check_finish(
        Diff::new(entry!(0x00df_d260, finish::finish_00dfd260(Ptr, u32))),
        2,
        Some(0x00d5_9830),
    );
    check_finish(
        Diff::new(entry!(0x00df_d300, finish::finish_00dfd300(Ptr, u32))),
        2,
        Some(0x00e3_dbd0),
    );
    check_finish(
        Diff::new(entry!(0x00df_d570, finish::finish_00dfd570(Ptr, u32))),
        2,
        Some(0x00e3_df50),
    );
    check_finish(
        Diff::new(entry!(0x00df_d600, finish::finish_00dfd600(Ptr, u32))),
        2,
        Some(0x00e3_e380),
    );
    check_finish(
        Diff::new(entry!(0x00df_d770, finish::finish_00dfd770(Ptr, u32))),
        2,
        Some(0x00cb_0a70),
    );
    check_finish(
        Diff::new(entry!(0x00df_d990, finish::finish_00dfd990(Ptr, u32))),
        2,
        Some(0x00cb_0a70),
    );
    check_finish(
        Diff::new(entry!(0x00df_da10, finish::finish_00dfda10(Ptr, u32))),
        2,
        Some(0x00cb_0a70),
    );
    check_finish(
        Diff::new(entry!(0x00df_da50, finish::finish_00dfda50(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_dad0, finish::finish_00dfdad0(Ptr, u32))),
        2,
        Some(0x00cb_0a70),
    );
    check_finish(
        Diff::new(entry!(0x00df_db50, finish::finish_00dfdb50(Ptr))),
        1,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_db70, finish::finish_00dfdb70(Ptr))),
        1,
        None,
    );
    check_finish(
        Diff::new(entry!(
            0x00df_dd30,
            finish::hkx_attribute_group_finish_loaded_object(Ptr, u32)
        )),
        2,
        Some(0x00cb_0a70),
    );
    check_finish(
        Diff::new(entry!(
            0x00df_dd60,
            finish::hkx_attribute_finish_loaded_object(Ptr, u32)
        )),
        2,
        Some(0x00e3_f900),
    );
    check_finish(
        Diff::new(entry!(
            0x00df_de30,
            finish::hk_trace_stream_finish_loaded_object(Ptr, u32)
        )),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(
            0x00df_dec0,
            finish::hk_monitor_stream_string_map_string_map_finish_loaded_object(Ptr, u32)
        )),
        2,
        Some(0x00e0_bf30),
    );
}

#[test]
fn finish_from_00dfdef0() {
    check_finish(
        Diff::new(entry!(
            0x00df_def0,
            finish::hk_monitor_stream_string_map_finish_loaded_object(Ptr, u32)
        )),
        2,
        Some(0x00e0_f700),
    );
    check_finish(
        Diff::new(entry!(
            0x00df_df70,
            finish::hk_monitor_stream_color_table_color_pair_finish_loaded_object(Ptr, u32)
        )),
        2,
        Some(0x00cb_0a70),
    );
    check_finish(
        Diff::new(entry!(
            0x00df_dfb0,
            finish::hk_monitor_stream_color_table_finish_loaded_object(Ptr, u32)
        )),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(
            0x00df_e250,
            finish::hka_ragdoll_instance_finish_loaded_object(Ptr, u32)
        )),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(
            0x00df_e2d0,
            finish::hka_skeleton_mapper_finish_loaded_object(Ptr, u32)
        )),
        2,
        Some(0x00ce_5360),
    );
    check_finish(
        Diff::new(entry!(
            0x00df_e340,
            finish::hka_interleaved_uncompressed_animation_finish_loaded_object(Ptr, u32)
        )),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_e410, finish::finish_00dfe410(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_e490, finish::finish_00dfe490(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_e500, finish::finish_00dfe500(u32, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_e690, finish::finish_00dfe690(u32, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_e700, finish::finish_00dfe700(Ptr, u32) -> u32)),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_e990, finish::finish_00dfe990(Ptr, u32))),
        2,
        Some(0x00cb_0a70),
    );
    check_finish(
        Diff::new(entry!(0x00df_eb60, finish::finish_00dfeb60(Ptr, u32) -> u32)),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_ebd0, finish::finish_00dfebd0(Ptr))),
        1,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_ec10, finish::finish_00dfec10(Ptr))),
        1,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_ec70, finish::finish_00dfec70(Ptr))),
        1,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_ec90, finish::finish_00dfec90(Ptr))),
        1,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_ecd0, finish::finish_00dfecd0(Ptr))),
        1,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_ed10, finish::finish_00dfed10(Ptr))),
        1,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_ee00, finish::finish_00dfee00(Ptr, u32) -> u32)),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_eea0, finish::finish_00dfeea0(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_eee0, finish::finish_00dfeee0(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_eff0, finish::finish_00dfeff0(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_f0d0, finish::finish_00dff0d0(Ptr, u32))),
        2,
        None,
    );
}

#[test]
fn finish_from_00dff170() {
    check_finish(
        Diff::new(entry!(0x00df_f170, finish::finish_00dff170(Ptr, u32))),
        2,
        Some(0x00e4_5010),
    );
    check_finish(
        Diff::new(entry!(0x00df_f2e0, finish::finish_00dff2e0(Ptr, u32))),
        2,
        Some(0x00e4_5120),
    );
    check_finish(
        Diff::new(entry!(0x00df_f4c0, finish::finish_00dff4c0(Ptr, u32))),
        2,
        Some(0x00e4_6300),
    );
    check_finish(
        Diff::new(entry!(0x00df_f520, finish::finish_00dff520(Ptr, u32))),
        2,
        Some(0x00e4_66a0),
    );
    check_finish(
        Diff::new(entry!(0x00df_f5e0, finish::finish_00dff5e0(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_f600, finish::finish_00dff600(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_f620, finish::finish_00dff620(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00df_f890, finish::finish_00dff890(u32, u32))),
        2,
        Some(0x00df_f8d0),
    );
    check_finish(
        Diff::new(entry!(0x00df_fa50, finish::finish_00dffa50(Ptr, u32))),
        2,
        Some(0x00df_fa90),
    );
    check_finish(
        Diff::new(entry!(0x00df_fb80, finish::finish_00dffb80(Ptr, u32))),
        2,
        Some(0x00e4_6f20),
    );
    check_finish(
        Diff::new(entry!(0x00df_fc80, finish::finish_00dffc80(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(
            0x00df_fda0,
            finish::hkp_velocity_constraint_motor_finish_loaded_object(Ptr, u32)
        )),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(
            0x00df_fe40,
            finish::hkp_spring_damper_constraint_motor_finish_loaded_object(Ptr, u32)
        )),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(
            0x00df_fee0,
            finish::hkp_position_constraint_motor_finish_loaded_object(Ptr, u32)
        )),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(
            0x00df_ff80,
            finish::hkp_malleable_constraint_data_finish_loaded_object(Ptr, u32)
        )),
        2,
        Some(0x00cd_f760),
    );
    check_finish(
        Diff::new(entry!(
            0x00df_ffe0,
            finish::hkp_linear_parametric_curve_finish_loaded_object(Ptr, u32)
        )),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00e0_00c0, finish::finish_00e000c0(Ptr, u32))),
        2,
        Some(0x00d5_0c00),
    );
    check_finish(
        Diff::new(entry!(0x00e0_0180, finish::finish_00e00180(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00e0_0350, finish::finish_00e00350(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00e0_0810, finish::finish_00e00810(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(
            0x00e0_0d10,
            finish::hkp_default_convex_list_filter_finish_loaded_object(Ptr, u32)
        )),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(
            0x00e0_0d50,
            finish::hkp_cylinder_shape_finish_loaded_object(Ptr, u32)
        )),
        2,
        Some(0x00d5_7b20),
    );
    check_finish(
        Diff::new(entry!(
            0x00e0_0db0,
            finish::hkp_convex_vertices_connectivity_finish_loaded_object(Ptr, u32)
        )),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00e0_0f70, finish::finish_00e00f70(Ptr, u32))),
        2,
        Some(0x00e0_0fb0),
    );
}

#[test]
fn finish_from_00e01530() {
    check_finish(
        Diff::new(entry!(0x00e0_1530, finish::finish_00e01530(Ptr))),
        1,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00e0_1570, finish::finish_00e01570(Ptr))),
        1,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00e0_15b0, finish::finish_00e015b0(Ptr))),
        1,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00e0_1660, finish::finish_00e01660(Ptr))),
        1,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00e0_16a0, finish::finish_00e016a0(Ptr))),
        1,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00e0_18e0, finish::finish_00e018e0(Ptr, u32) -> u32)),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00e0_19f0, finish::finish_00e019f0(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00e0_1a30, finish::finish_00e01a30(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00e0_1b10, finish::finish_00e01b10(Ptr, u32) -> u32)),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00e0_1cf0, finish::finish_00e01cf0(Ptr, u32))),
        2,
        Some(0x00cb_0a70),
    );
    check_finish(
        Diff::new(entry!(0x00e0_1e20, finish::finish_00e01e20(Ptr, u32))),
        2,
        Some(0x00e4_ad00),
    );
    check_finish(
        Diff::new(entry!(0x00e0_1f50, finish::finish_00e01f50(Ptr, u32) -> u32)),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00e0_20c0, finish::finish_00e020c0(Ptr, u32))),
        2,
        Some(0x00e4_ae80),
    );
    check_finish(
        Diff::new(entry!(0x00e0_2280, finish::finish_00e02280(Ptr, u32))),
        2,
        Some(0x00cb_0a70),
    );
    check_finish(
        Diff::new(entry!(0x00e0_2360, finish::finish_00e02360(Ptr, u32) -> u32)),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00e0_23a0, finish::finish_00e023a0(Ptr, u32) -> u32)),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00e0_2480, finish::finish_00e02480(Ptr))),
        1,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00e0_24c0, finish::finish_00e024c0(Ptr))),
        1,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00e0_2500, finish::finish_00e02500(Ptr))),
        1,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00e0_2540, finish::finish_00e02540(Ptr))),
        1,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00e0_2580, finish::finish_00e02580(Ptr))),
        1,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00e0_2630, finish::finish_00e02630(Ptr, u32) -> u32)),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00e0_26e0, finish::finish_00e026e0(Ptr, u32))),
        2,
        None,
    );
    check_finish(
        Diff::new(entry!(0x00e0_2700, finish::finish_00e02700(Ptr, u32))),
        2,
        Some(0x00e4_af80),
    );
}

#[test]
fn finish_from_00e02780() {
    check_finish(
        Diff::new(entry!(0x00e0_2780, finish::finish_00e02780(Ptr, u32))),
        2,
        None,
    );
}

#[test]
fn probe_from_00d1f1a0() {
    check_probe(
        Diff::new(entry!(0x00d1_f1a0, finish::probe_vtable_00d1f1a0() -> u32)),
        Some(0x00c9_ce00),
    );
    check_probe(
        Diff::new(entry!(0x00d4_9550, finish::probe_vtable_00d49550() -> u32)),
        Some(0x00c9_ce00),
    );
    check_probe(
        Diff::new(entry!(0x00d4_b1a0, finish::probe_vtable_00d4b1a0() -> u32)),
        None,
    );
    check_probe(
        Diff::new(entry!(0x00d4_b200, finish::probe_vtable_00d4b200() -> u32)),
        None,
    );
    check_probe(
        Diff::new(entry!(0x00d4_b260, finish::probe_vtable_00d4b260() -> u32)),
        Some(0x00d4_a180),
    );
    check_probe(
        Diff::new(entry!(0x00d4_b330, finish::probe_vtable_00d4b330() -> u32)),
        Some(0x00d5_6f10),
    );
    check_probe(
        Diff::new(entry!(0x00d4_be60, finish::probe_vtable_00d4be60() -> u32)),
        None,
    );
    check_probe(
        Diff::new(entry!(0x00d4_bec0, finish::probe_vtable_00d4bec0() -> u32)),
        Some(0x00d4_ba30),
    );
    check_probe(
        Diff::new(entry!(0x00d4_bf40, finish::probe_vtable_00d4bf40() -> u32)),
        Some(0x00dc_d380),
    );
    check_probe(
        Diff::new(entry!(0x00d6_aec0, finish::probe_vtable_00d6aec0() -> u32)),
        Some(0x00c9_0e00),
    );
    check_probe(
        Diff::new(entry!(0x00dc_ed70, finish::probe_vtable_00dced70() -> u32)),
        Some(0x00d4_dfc0),
    );
    Diff::new(entry!(0x00df_6470, finish::probe_vtable_00df6470() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
    check_probe(
        Diff::new(entry!(0x00df_b2b0, finish::probe_vtable_00dfb2b0() -> u32)),
        Some(0x00df_b2d0),
    );
    check_probe(
        Diff::new(entry!(0x00df_b400, finish::probe_vtable_00dfb400() -> u32)),
        Some(0x00e2_ea20),
    );
    check_probe(
        Diff::new(entry!(0x00df_b460, finish::probe_vtable_00dfb460() -> u32)),
        Some(0x00e2_ebc0),
    );
    check_probe(
        Diff::new(entry!(0x00df_ba80, finish::probe_vtable_00dfba80() -> u32)),
        Some(0x00e3_4800),
    );
    check_probe(
        Diff::new(entry!(0x00df_c7a0, finish::probe_vtable_00dfc7a0() -> u32)),
        Some(0x00e3_b060),
    );
    check_probe(
        Diff::new(entry!(0x00df_c830, finish::probe_vtable_00dfc830() -> u32)),
        Some(0x00df_c850),
    );
    check_probe(
        Diff::new(entry!(0x00df_cb70, finish::probe_vtable_00dfcb70() -> u32)),
        Some(0x00e3_b960),
    );
    check_probe(
        Diff::new(entry!(0x00df_ce10, finish::probe_vtable_00dfce10() -> u32)),
        Some(0x00d5_3df0),
    );
    check_probe(
        Diff::new(entry!(0x00df_cf40, finish::probe_vtable_00dfcf40() -> u32)),
        Some(0x00df_cf60),
    );
    check_probe(
        Diff::new(entry!(0x00df_d200, finish::probe_vtable_00dfd200() -> u32)),
        Some(0x00cf_56f0),
    );
    check_probe(
        Diff::new(entry!(0x00df_d280, finish::probe_vtable_00dfd280() -> u32)),
        Some(0x00d5_9830),
    );
    check_probe(
        Diff::new(entry!(0x00df_d320, finish::probe_vtable_00dfd320() -> u32)),
        Some(0x00e3_dbd0),
    );
}

#[test]
fn probe_from_00dfd630() {
    check_probe(
        Diff::new(entry!(0x00df_d630, finish::probe_vtable_00dfd630() -> u32)),
        Some(0x00e3_e380),
    );
    check_probe(
        Diff::new(entry!(0x00df_da80, finish::probe_vtable_00dfda80() -> u32)),
        None,
    );
    check_probe(
        Diff::new(entry!(0x00df_e280, finish::probe_vtable_00dfe280() -> u32)),
        None,
    );
    check_probe(
        Diff::new(entry!(0x00df_e440, finish::probe_vtable_00dfe440() -> u32)),
        None,
    );
    check_probe(
        Diff::new(entry!(0x00df_f1a0, finish::probe_vtable_00dff1a0() -> u32)),
        Some(0x00e4_5010),
    );
    check_probe(
        Diff::new(entry!(0x00df_f310, finish::probe_vtable_00dff310() -> u32)),
        Some(0x00e4_5120),
    );
    check_probe(
        Diff::new(entry!(0x00df_f4f0, finish::probe_vtable_00dff4f0() -> u32)),
        Some(0x00e4_6300),
    );
    check_probe(
        Diff::new(entry!(0x00df_f550, finish::probe_vtable_00dff550() -> u32)),
        Some(0x00e4_66a0),
    );
    check_probe(
        Diff::new(entry!(0x00df_f8b0, finish::probe_vtable_00dff8b0() -> u32)),
        Some(0x00df_f8d0),
    );
    check_probe(
        Diff::new(entry!(0x00df_fa70, finish::probe_vtable_00dffa70() -> u32)),
        Some(0x00df_fa90),
    );
    check_probe(
        Diff::new(entry!(0x00df_fbb0, finish::probe_vtable_00dffbb0() -> u32)),
        Some(0x00e4_6f20),
    );
    check_probe(
        Diff::new(entry!(0x00df_ffa0, finish::probe_vtable_00dfffa0() -> u32)),
        Some(0x00cd_f760),
    );
    check_probe(
        Diff::new(entry!(0x00e0_00e0, finish::probe_vtable_00e000e0() -> u32)),
        Some(0x00d5_0c00),
    );
    check_probe(
        Diff::new(entry!(0x00e0_03b0, finish::probe_vtable_00e003b0() -> u32)),
        Some(0x00e0_03d0),
    );
    check_probe(
        Diff::new(entry!(0x00e0_04d0, finish::probe_vtable_00e004d0() -> u32)),
        Some(0x00e0_04f0),
    );
    check_probe(
        Diff::new(entry!(0x00e0_05f0, finish::probe_vtable_00e005f0() -> u32)),
        Some(0x00e0_0610),
    );
    check_probe(
        Diff::new(entry!(0x00e0_06b0, finish::probe_vtable_00e006b0() -> u32)),
        Some(0x00e0_06d0),
    );
    check_probe(
        Diff::new(entry!(0x00e0_0a60, finish::probe_vtable_00e00a60() -> u32)),
        Some(0x00e0_0a80),
    );
    check_probe(
        Diff::new(entry!(0x00e0_0b80, finish::probe_vtable_00e00b80() -> u32)),
        Some(0x00e0_0ba0),
    );
    check_probe(
        Diff::new(entry!(0x00e0_0cd0, finish::probe_vtable_00e00cd0() -> u32)),
        Some(0x00dc_d380),
    );
    check_probe(
        Diff::new(entry!(0x00e0_0d70, finish::probe_vtable_00e00d70() -> u32)),
        Some(0x00d5_7b20),
    );
    check_probe(
        Diff::new(entry!(0x00e0_0f90, finish::probe_vtable_00e00f90() -> u32)),
        Some(0x00e0_0fb0),
    );
    check_probe(
        Diff::new(entry!(0x00e0_1230, finish::probe_vtable_00e01230() -> u32)),
        Some(0x00e0_1250),
    );
    check_probe(
        Diff::new(entry!(0x00e0_1e50, finish::probe_vtable_00e01e50() -> u32)),
        Some(0x00e4_ad00),
    );
}

#[test]
fn probe_from_00e020f0() {
    check_probe(
        Diff::new(entry!(0x00e0_20f0, finish::probe_vtable_00e020f0() -> u32)),
        Some(0x00e4_ae80),
    );
    check_probe(
        Diff::new(entry!(0x00e0_2730, finish::probe_vtable_00e02730() -> u32)),
        Some(0x00e4_af80),
    );
}
