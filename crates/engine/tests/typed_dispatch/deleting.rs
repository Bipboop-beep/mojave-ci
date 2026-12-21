//! Check teardown with and without the low bit, independently of the other flag bits.
use super::{ni_allocator, ret};
use engine_core::{
    prelude::*,
    typed::diff::{Case, Diff, Input},
};
use engine_typed::{
    crt::CRT,
    dispatch::{deleting, DISPATCH},
};

const FLAGS: &[Input] = &[Input::Of(&[0, 1, 0xffff_fffe, u32::MAX])];
fn object(body: Option<u32>) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, c| {
        let object = e.mem.alloc(0x400);
        e.mem.set_u32(object, 0x6b6b_6b6b);
        if let Some(target) = body {
            e.register(target, |e, a| {
                e.mem.set_u32(a[0], 0xd00d_4343);
                ret(0x2394)
            });
        }
        ni_allocator::install(e);
        e.register(ni_allocator::FREE, |e, a| {
            assert_eq!(a[2], 3);
            e.mem.set_u32(a[1] + 4, a[3]);
            ret(0)
        });
        e.register(0x00aa_4060, |e, a| {
            assert_eq!(a[0], 0x011f_6238);
            e.mem.set_u32(a[1] + 4, 0xfeed_babe);
            ret(0)
        });
        vec![object, c.word(0)]
    }
}

fn extra_data(e: &mut Engine, c: &Case) -> Vec<u32> {
    let args = object(None)(e, c);
    e.map(0x0109_b000, 0x1000);
    e.map(0x011f_4000, 0x1000);
    e.mem.set_u32(0x011f_4400, 7);
    e.register(0x00fd_f1c4, |e, a| {
        let next = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], next);
        ret(next)
    });
    args
}

#[test]
fn menu() {
    Diff::new(entry!(0x00a0_bde0, deleting::delete_tile_3d(Ptr, u32) -> Ptr))
        .family_with_doubles(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .setup(object(Some(0x00a2_0650)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_c090, deleting::delete_tile_extra(Ptr, u32) -> Ptr))
        .family_with_doubles(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .setup(object(Some(0x00a0_abe0)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_d5c0, deleting::delete_tile_string_map(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(super::menu_maps::MAP_CASES)
        .setup(super::menu_maps::map)
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_1d80, deleting::delete_print_data_array(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .setup(object(None))
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_c100, deleting::delete_button_icon_array(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .setup(object(None))
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_e170, deleting::delete_menu(Ptr, u32) -> Ptr))
        .family_with_doubles(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .setup(object(Some(0x00a1_c520)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_ea70, deleting::delete_xml_map(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(super::menu_maps::MAP_CASES)
        .setup(super::menu_maps::map)
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_ec40, deleting::delete_build_map(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(super::menu_maps::MAP_CASES)
        .setup(super::menu_maps::map)
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_19e0, deleting::delete_radial_tile(Ptr, u32) -> Ptr))
        .family_with_doubles(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .setup(object(Some(0x00a2_1690)))
        .run()
        .assert_same();
}

#[test]
fn utilities() {
    Diff::new(entry!(0x00af_2fc0, deleting::delete_save_data(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .setup(object(None))
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_33c0, deleting::delete_system_utility(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .setup(object(None))
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_3440, deleting::delete_message_dialog(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .setup(object(None))
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_37a0, deleting::delete_strings(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .setup(object(None))
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_3950, deleting::delete_cache_drive(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .setup(object(None))
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_3a10, deleting::delete_game_data(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .setup(object(None))
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_3af0, deleting::delete_disc_boot(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .setup(object(None))
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_3ba0, deleting::delete_system_info(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .setup(object(None))
        .run()
        .assert_same();
}

#[test]
fn files() {
    Diff::new(entry!(0x00af_c6c0, deleting::delete_archive_file(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .setup(object(Some(0x00af_b520)))
        .goes_by_address(&[0x00af_b520])
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_c6f0, deleting::delete_compressed_file(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .setup(object(Some(0x00af_bfe0)))
        .goes_by_address(&[0x00af_bfe0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_cd90, deleting::delete_hash_array(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .setup(object(Some(0x00af_cdc0)))
        .goes_by_address(&[0x00af_cdc0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_1d20, deleting::delete_file_cache(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .setup(object(Some(0x00b0_1c20)))
        .goes_by_address(&[0x00b0_1c20])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_2640, deleting::delete_tasklet_manager(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .goes_by_address(&[0x00b0_1f00])
        .setup(object(Some(0x00b0_1f00)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_2970, deleting::delete_task_group(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .goes_by_address(&[0x00b0_2860])
        .setup(object(Some(0x00b0_2860)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_ed40, deleting::delete_fade_node(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .setup(object(Some(0x00b4_e1e0)))
        .goes_by_address(&[0x00b4_e1e0])
        .run()
        .assert_same();
}

#[test]
fn lighting() {
    Diff::new(entry!(0x00b5_a480, deleting::delete_effect_a410(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00b5_9c20)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_a700, deleting::delete_effect_a590(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00b5_a110)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_3e70, deleting::delete_room_map(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00b6_3d80)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_7580, deleting::delete_lighting_data(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00b6_6850)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_75a0, deleting::delete_lighting_material(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00b6_69f0)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_8fb0, deleting::delete_lighting_property(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00b6_7380)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_adb0, deleting::delete_shader_targets(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00b6_a520)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_b160, deleting::delete_target_group(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00b6_aef0)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b7_ce60, deleting::delete_shadow_light_shader(Ptr, u32) -> Ptr))
        .family_with_doubles(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .setup(object(Some(0x00b7_9de0)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_6db0, deleting::delete_water_shader(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00b8_24b0)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_a360, deleting::delete_sky_shader(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00b8_8670)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_aaf0, deleting::delete_shader_parameters(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00b8_a8e0)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b9_b380, deleting::delete_image_shader(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00b9_aa80)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b9_b930, deleting::delete_effect_b830(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00b9_b450)))
        .run()
        .assert_same();
}

#[test]
fn effects() {
    Diff::new(entry!(0x00ba_1230, deleting::delete_effect_0400(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00ba_0400)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_1750, deleting::delete_water_fft(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00ba_12d0)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_46a0, deleting::delete_effect_4190(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00ba_4190)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_4920, deleting::delete_effect_4480(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00ba_4480)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_6370, deleting::delete_particle_shader(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00ba_5740)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_ced0, deleting::delete_tall_grass_shader(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00ba_a570)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_d560, deleting::delete_hdr(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00ba_d400)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_2bb0, deleting::delete_leaf_shader(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00bb_1c10)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_6e00, deleting::delete_distant_tree_shader(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00bb_6300)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_7f60, deleting::delete_tile_property(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00bb_7d70)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_8990, deleting::delete_effect_8900(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00bb_83d0)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_91e0, deleting::delete_effect_9180(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00bb_8ea0)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_ef60, deleting::delete_lighting_shader(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00bb_c9c0)))
        .run()
        .assert_same();
}

#[test]
fn shaders() {
    Diff::new(entry!(0x00bc_06a0, deleting::delete_effect_0360(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00bc_0360)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_1540, deleting::delete_bolt_shader(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00bc_0f80)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_4e70, deleting::delete_beam_shader(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00bc_49a0)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_5980, deleting::delete_volumetric_fog_shader(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00bc_5320)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_23c0, deleting::delete_debug_shader(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00bd_1ab0)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_2fd0, deleting::delete_shader_five(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00bd_2c40)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_4d00, deleting::delete_environment_shader(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00bd_4570)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_58f0, deleting::delete_distant_lod_shader(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00bd_5330)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_6fa0, deleting::delete_effect_6f30(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00bd_6f30)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_71e0, deleting::delete_effect_6fc0(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00bd_6fc0)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_8480, deleting::delete_shader_74a0(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00bd_74a0)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00c0_33f0, deleting::delete_effect_33c0(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00c0_3270)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00c0_3890, deleting::delete_effect_3810(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00c0_3580)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00c0_4710, deleting::delete_effect_4600(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .setup(object(Some(0x00c0_4620)))
        .run()
        .assert_same();
}

#[test]
fn scene_and_tasks() {
    Diff::new(entry!(0x00c3_ba80, deleting::delete_node_references(Ptr, u32) -> Ptr))
        .goes_by_address(&[0x00c3_bab0])
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .setup(object(Some(0x00c3_bab0)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_c430, deleting::delete_message_handler(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .goes_by_address(&[0x00c3_bda0])
        .setup(object(Some(0x00c3_bda0)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_d380, deleting::delete_queued_children(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .goes_by_address(&[0x00c3_c520])
        .setup(object(Some(0x00c3_c520)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_d3b0, deleting::delete_queued_parents(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .goes_by_address(&[0x00c3_c570])
        .setup(object(Some(0x00c3_c570)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_d3e0, deleting::delete_queued_file(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .goes_by_address(&[0x00c3_c620])
        .setup(object(Some(0x00c3_c620)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_d410, deleting::delete_file_entry(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .goes_by_address(&[0x00c3_cea0])
        .setup(object(Some(0x00c3_cea0)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_d950, deleting::delete_queued_array(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .goes_by_address(&[0x00c3_d930])
        .setup(object(Some(0x00c3_d930)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_f130, deleting::delete_task_thread(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .goes_by_address(&[0x00c4_2f00])
        .setup(object(Some(0x00c4_2f00)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_3620, deleting::delete_extra_flags(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family(&engine_typed::nimain::NIMAIN)
        .setup(extra_data)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_f820, deleting::delete_portal_shared_node(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .goes_by_address(&[0x00c4_f550])
        .setup(object(Some(0x00c4_f550)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_1590, deleting::delete_particle_manager(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .goes_by_address(&[0x00c5_04e0])
        .setup(object(Some(0x00c5_04e0)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_3e10, deleting::delete_bone_lod_controller(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .goes_by_address(&[0x00c5_3e40])
        .setup(object(Some(0x00c5_3e40)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_bae0, deleting::delete_portal_graph(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .goes_by_address(&[0x00c5_ac00])
        .setup(object(Some(0x00c5_ac00)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_f360, deleting::delete_texture_data(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .setup(object(Some(0x00c5_ed60)))
        .goes_by_address(&[0x00c5_ed60])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_17e0, deleting::delete_word_array(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .family(&engine_typed::particles::PARTICLES)
        .family(&engine_typed::nimain::NIMAIN)
        .setup(|e, c| {
            let args = extra_data(e, c);
            let values = e.mem.alloc(8);
            e.mem.set_u32(args[0] + 0x10, values);
            e.register_double(ni_allocator::FREE, move |e, a| {
                if a[1] == values {
                    assert_eq!(a[2], 9);
                } else {
                    assert_eq!(a[2], 3);
                    e.mem.set_u32(a[1] + 4, a[3]);
                }
                ret(0)
            });
            args
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_19d0, deleting::delete_movie_player(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .goes_by_address(&[0x00ec_15e0])
        .setup(object(Some(0x00ec_15e0)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_2ff0, deleting::delete_movie_string_map(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(FLAGS)
        .goes_by_address(&[0x00ec_1a90])
        .setup(object(Some(0x00ec_1a90)))
        .run()
        .assert_same();
}
