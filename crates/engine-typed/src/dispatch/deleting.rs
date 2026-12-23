//! Scalar deleting destructors. Each slot returns the object even after releasing its storage.
use crate::shader::program_factory::{free_mm_if_deleting, free_sized_if_deleting};
use engine_core::prelude::*;

// Typed from 00a0bde0
pub fn delete_tile_3d(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_0650,
        crate::dispatch::tile_3d::destroy(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00a0c090
pub fn delete_tile_extra(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_abe0,
        crate::dispatch::tile_graph::extra_destructor(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, 0x14)
}

// Typed from 00a0d5c0
pub fn delete_tile_string_map(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00a0_d2a0,
        super::menu_maps::destroy_tile_strings(e, this)
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00a11d80
pub fn delete_print_data_array(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00a1_1d00,
        super::menu_arrays::destroy_prints(e, this)
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00a1c100
pub fn delete_button_icon_array(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00a1_bf80,
        super::menu_arrays::destroy_icons(e, this)
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00a1e170
pub fn delete_menu(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c520,
        crate::dispatch::menu_lifetime::destroy(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00a1ea70
pub fn delete_xml_map(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00a1_e900,
        super::menu_maps::destroy_xml_strings(e, this)
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00a1ec40
pub fn delete_build_map(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00a1_ec70,
        super::menu_maps::destroy_build_strings(e, this)
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00a219e0
pub fn delete_radial_tile(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_1690,
        crate::dispatch::radial_tile::destroy(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00af2fc0
pub fn delete_save_data(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::crt::FAMILY,
        0x00af_2f20,
        crate::crt::platform::destruct_save_data_utility(e, this)
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00af33c0
pub fn delete_system_utility(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00af_3120,
        super::fields::destroy_system_utility(e, this.addr())
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00af3440
pub fn delete_message_dialog(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00af_3420,
        super::fields::destroy_message_dialog(e, this.addr())
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00af37a0
pub fn delete_strings(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00af_35c0,
        super::fields::destroy_strings(e, this.addr())
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00af3950
pub fn delete_cache_drive(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00af_3900,
        super::fields::destroy_cache_drive(e, this.addr())
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00af3a10
pub fn delete_game_data(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00af_39c0,
        super::fields::destroy_game_data(e, this.addr())
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00af3af0
pub fn delete_disc_boot(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00af_3a80,
        super::fields::destroy_disc_boot(e, this.addr())
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00af3ba0
pub fn delete_system_info(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00af_3b50,
        super::fields::destroy_system_info(e, this.addr())
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00afc6c0
pub fn delete_archive_file(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00af_b520,
        crate::archives::member::destroy(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00afc6f0
pub fn delete_compressed_file(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00af_bfe0,
        crate::archives::member::destroy_compressed(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00afcd90
pub fn delete_hash_array(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00af_cdc0,
        crate::archives::records::destroy_hash_array(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00b01d20
pub fn delete_file_cache(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00b0_1c20,
        crate::archives::file_cache::destroy_win32_cache(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00b02640
pub fn delete_tasklet_manager(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00b0_1f00,
        crate::archives::tasklets::destroy_manager(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00b02970
pub fn delete_task_group(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00b0_2860,
        crate::archives::tasklets::destroy_group(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00b4ed40
pub fn delete_fade_node(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::culling::FAMILY,
        0x00b4_e1e0,
        crate::culling::fade::destroy(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, 0xe4)
}

// Typed from 00b5a480
pub fn delete_effect_a410(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b5_9c20,
        crate::shader::projection::destroy(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00b5a700
pub fn delete_effect_a590(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b5_a110,
        crate::shader::projection::destroy_pair(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00b63e70
pub fn delete_room_map(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_3d80,
        crate::shader::accumulator_passes::destroy_room(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00b67580
pub fn delete_lighting_data(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_6850,
        crate::shader::lighting_textures::destroy_arrays(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, 0x14)
}

// Typed from 00b675a0
pub fn delete_lighting_material(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_69f0,
        crate::shader::lighting_textures::destroy_effect_data(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, 0x74)
}

// Typed from 00b68fb0
pub fn delete_lighting_property(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_7380,
        crate::shader::lighting_textures::destroy(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, 0x104)
}

// Typed from 00b6adb0
pub fn delete_shader_targets(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_a520,
        crate::shader::water_property::destroy(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, 0x150)
}

// Typed from 00b6b160
pub fn delete_target_group(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_aef0,
        crate::shader::target_stack::destroy(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, 0x40)
}

// Typed from 00b7ce60
pub fn delete_shadow_light_shader(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x00b7_9de0,
        super::unplaced_b_g4_a::fn_00b79de0(e, this)
    );
    free_sized_if_deleting(e, this, flags, 0x8c)
}

// Typed from 00b86db0
pub fn delete_water_shader(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b8_24b0,
        crate::shader::water_programs::destroy(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, 0x250)
}

// Typed from 00b8a360
pub fn delete_sky_shader(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b8_8670,
        crate::shader::sky_programs::destroy(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, 0xf0)
}

// Typed from 00b8aaf0
pub fn delete_shader_parameters(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b8_a8e0,
        crate::shader::effect_parameters::delete(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00b9b380
pub fn delete_image_shader(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b9_aa80,
        crate::shader::batch_lists::destroy_renderer(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, 0x98)
}

// Typed from 00b9b930
pub fn delete_effect_b830(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b9_b450,
        crate::shader::noise_passes::destroy(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00ba1230
pub fn delete_effect_0400(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_0400,
        crate::shader::displacement::destroy(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00ba1750
pub fn delete_water_fft(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_12d0,
        crate::shader::water_fft::destroy(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00ba46a0
pub fn delete_effect_4190(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_4190,
        crate::shader::effect_passes::destroy_pair(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00ba4920
pub fn delete_effect_4480(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_4480,
        crate::shader::effect_passes::destroy_composite(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00ba6370
pub fn delete_particle_shader(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_5740,
        crate::shader::particle_programs::destroy(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, 0x12c)
}

// Typed from 00baced0
pub fn delete_tall_grass_shader(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_a570,
        crate::shader::grass_programs::destroy(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, 0x1e0)
}

// Typed from 00bad560
pub fn delete_hdr(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_d400,
        crate::shader::hdr::destroy(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00bb2bb0
pub fn delete_leaf_shader(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bb_1c10,
        crate::shader::leaf_programs::destroy(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, 0x38c)
}

// Typed from 00bb6e00
pub fn delete_distant_tree_shader(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bb_6300,
        crate::shader::tree_programs::destroy(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, 0xfc)
}

// Typed from 00bb7f60
pub fn delete_tile_property(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bb_7d70,
        crate::shader::tile_clone::destroy(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, 0xb0)
}

// Typed from 00bb8990
pub fn delete_effect_8900(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bb_83d0,
        crate::shader::fog_effect::destroy(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00bb91e0
pub fn delete_effect_9180(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bb_8ea0,
        crate::shader::fog_effect::destroy_overlay(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00bbef60
pub fn delete_lighting_shader(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bb_c9c0,
        crate::shader::lighting_programs::destroy(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, 0xa4)
}

// Typed from 00bc06a0
pub fn delete_effect_0360(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bc_0360,
        crate::shader::bolt_effect::destroy(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00bc1540
pub fn delete_bolt_shader(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bc_0f80,
        crate::shader::bolt::destroy(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, 0x194)
}

// Typed from 00bc4e70
pub fn delete_beam_shader(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bc_49a0,
        crate::shader::beam::destroy(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, 0xc0)
}

// Typed from 00bc5980
pub fn delete_volumetric_fog_shader(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bc_5320,
        crate::shader::volume_fog::reset(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, 0xa8)
}

// Typed from 00bd23c0
pub fn delete_debug_shader(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bd_1ab0,
        crate::shader::debug_passes::destroy(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, 0xc0)
}

// Typed from 00bd2fd0
pub fn delete_shader_five(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bd_2c40,
        crate::shader::frond::destroy(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, 0xa8)
}

// Typed from 00bd4d00
pub fn delete_environment_shader(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bd_4570,
        crate::shader::branch::destroy(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, 0x12c)
}

// Typed from 00bd58f0
pub fn delete_distant_lod_shader(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bd_5330,
        crate::shader::lod_passes::destroy(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, 0x100)
}

// Typed from 00bd6fa0
pub fn delete_effect_6f30(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bd_6f30,
        crate::shader::bounded_effect::destroy_base(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00bd71e0
pub fn delete_effect_6fc0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bd_6fc0,
        crate::shader::bounded_effect::destroy(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00bd8480
pub fn delete_shader_74a0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bd_74a0,
        crate::shader::cube_camera::destroy(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, 0x140)
}

// Typed from 00c033f0
pub fn delete_effect_33c0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00c0_3270,
        crate::shader::post_process::destroy(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00c03890
pub fn delete_effect_3810(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00c0_3580,
        crate::shader::post_process::destroy_pair(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00c04710
pub fn delete_effect_4600(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00c0_4620,
        crate::shader::screen_quad::destroy_effect(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00c3ba80
pub fn delete_node_references(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00c3_bab0,
        crate::nimain::bs_stream::destroy_nodes(e, this)
    );
    free_sized_if_deleting(e, this, flags, 0x18)
}

// Typed from 00c3c430
pub fn delete_message_handler(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x00c3_bda0,
        crate::main_unit::messages::destroy_handler(e, this)
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00c3d380
pub fn delete_queued_children(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_c520,
        crate::lockfree::queued_files::destroy_children(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00c3d3b0
pub fn delete_queued_parents(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_c570,
        crate::lockfree::queued_files::destroy_parents(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00c3d3e0
pub fn delete_queued_file(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_c620,
        crate::lockfree::queued_files::destroy(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00c3d410
pub fn delete_file_entry(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cea0,
        crate::lockfree::queued_files::destroy_entry(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00c3d950
pub fn delete_queued_array(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_d930,
        crate::lockfree::queued_files::destroy_array(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00c3f130
pub fn delete_task_thread(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c4_2f00,
        crate::lockfree::retirement::drop_thread(e, this.addr())
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00c43620
pub fn delete_extra_flags(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::nimain::FAMILY,
        0x00c4_3070,
        crate::nimain::flags::destruct(e, this)
    );
    free_sized_if_deleting(e, this, flags, 0x10)
}

// Typed from 00c4f820
pub fn delete_portal_shared_node(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x00c4_f550,
        crate::multibound::portals::destroy_shared(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, 0xc4)
}

// Typed from 00c51590
pub fn delete_particle_manager(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c5_04e0,
        crate::particles::manager::destruct(e, this)
    );
    free_sized_if_deleting(e, this, flags, 0xb8)
}

// Typed from 00c53e10
pub fn delete_bone_lod_controller(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::animation::FAMILY,
        0x00c5_3e40,
        crate::animation::bs_bone_lod::destruct(e, this)
    );
    free_sized_if_deleting(e, this, flags, 0x4c)
}

// Typed from 00c5bae0
pub fn delete_portal_graph(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x00c5_ac00,
        crate::multibound::portals::destroy_graph(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, 0x78)
}

// Typed from 00c5f360
pub fn delete_texture_data(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00c5_ed60,
        crate::nimain::texture_data::destruct(e, this)
    );
    free_sized_if_deleting(e, this, flags, 0x1c)
}

// Typed from 00c617e0
pub fn delete_word_array(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c6_13a0,
        crate::particles::array_tags::destruct(e, this)
    );
    free_sized_if_deleting(e, this, flags, 0x14)
}

// Typed from 00ec19d0
pub fn delete_movie_player(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::draw::FAMILY,
        0x00ec_15e0,
        crate::draw::movie::destroy_player(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00ec2ff0
pub fn delete_movie_string_map(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::draw::FAMILY,
        0x00ec_1a90,
        crate::draw::movie::destroy_strings(e, crate::word_as(this))
    );
    free_mm_if_deleting(e, this, flags)
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a0_bde0, delete_tile_3d(Ptr, u32) -> Ptr),
        entry!(0x00a0_c090, delete_tile_extra(Ptr, u32) -> Ptr),
        entry!(0x00a0_d5c0, delete_tile_string_map(Ptr, u32) -> Ptr),
        entry!(0x00a1_1d80, delete_print_data_array(Ptr, u32) -> Ptr),
        entry!(0x00a1_c100, delete_button_icon_array(Ptr, u32) -> Ptr),
        entry!(0x00a1_e170, delete_menu(Ptr, u32) -> Ptr),
        entry!(0x00a1_ea70, delete_xml_map(Ptr, u32) -> Ptr),
        entry!(0x00a1_ec40, delete_build_map(Ptr, u32) -> Ptr),
        entry!(0x00a2_19e0, delete_radial_tile(Ptr, u32) -> Ptr),
        entry!(0x00af_2fc0, delete_save_data(Ptr, u32) -> Ptr),
        entry!(0x00af_33c0, delete_system_utility(Ptr, u32) -> Ptr),
        entry!(0x00af_3440, delete_message_dialog(Ptr, u32) -> Ptr),
        entry!(0x00af_37a0, delete_strings(Ptr, u32) -> Ptr),
        entry!(0x00af_3950, delete_cache_drive(Ptr, u32) -> Ptr),
        entry!(0x00af_3a10, delete_game_data(Ptr, u32) -> Ptr),
        entry!(0x00af_3af0, delete_disc_boot(Ptr, u32) -> Ptr),
        entry!(0x00af_3ba0, delete_system_info(Ptr, u32) -> Ptr),
        entry!(0x00af_c6c0, delete_archive_file(Ptr, u32) -> Ptr),
        entry!(0x00af_c6f0, delete_compressed_file(Ptr, u32) -> Ptr),
        entry!(0x00af_cd90, delete_hash_array(Ptr, u32) -> Ptr),
        entry!(0x00b0_1d20, delete_file_cache(Ptr, u32) -> Ptr),
        entry!(0x00b0_2640, delete_tasklet_manager(Ptr, u32) -> Ptr),
        entry!(0x00b0_2970, delete_task_group(Ptr, u32) -> Ptr),
        entry!(0x00b4_ed40, delete_fade_node(Ptr, u32) -> Ptr),
        entry!(0x00b5_a480, delete_effect_a410(Ptr, u32) -> Ptr),
        entry!(0x00b5_a700, delete_effect_a590(Ptr, u32) -> Ptr),
        entry!(0x00b6_3e70, delete_room_map(Ptr, u32) -> Ptr),
        entry!(0x00b6_7580, delete_lighting_data(Ptr, u32) -> Ptr),
        entry!(0x00b6_75a0, delete_lighting_material(Ptr, u32) -> Ptr),
        entry!(0x00b6_8fb0, delete_lighting_property(Ptr, u32) -> Ptr),
        entry!(0x00b6_adb0, delete_shader_targets(Ptr, u32) -> Ptr),
        entry!(0x00b6_b160, delete_target_group(Ptr, u32) -> Ptr),
        entry!(0x00b7_ce60, delete_shadow_light_shader(Ptr, u32) -> Ptr),
        entry!(0x00b8_6db0, delete_water_shader(Ptr, u32) -> Ptr),
        entry!(0x00b8_a360, delete_sky_shader(Ptr, u32) -> Ptr),
        entry!(0x00b8_aaf0, delete_shader_parameters(Ptr, u32) -> Ptr),
        entry!(0x00b9_b380, delete_image_shader(Ptr, u32) -> Ptr),
        entry!(0x00b9_b930, delete_effect_b830(Ptr, u32) -> Ptr),
        entry!(0x00ba_1230, delete_effect_0400(Ptr, u32) -> Ptr),
        entry!(0x00ba_1750, delete_water_fft(Ptr, u32) -> Ptr),
        entry!(0x00ba_46a0, delete_effect_4190(Ptr, u32) -> Ptr),
        entry!(0x00ba_4920, delete_effect_4480(Ptr, u32) -> Ptr),
        entry!(0x00ba_6370, delete_particle_shader(Ptr, u32) -> Ptr),
        entry!(0x00ba_ced0, delete_tall_grass_shader(Ptr, u32) -> Ptr),
        entry!(0x00ba_d560, delete_hdr(Ptr, u32) -> Ptr),
        entry!(0x00bb_2bb0, delete_leaf_shader(Ptr, u32) -> Ptr),
        entry!(0x00bb_6e00, delete_distant_tree_shader(Ptr, u32) -> Ptr),
        entry!(0x00bb_7f60, delete_tile_property(Ptr, u32) -> Ptr),
        entry!(0x00bb_8990, delete_effect_8900(Ptr, u32) -> Ptr),
        entry!(0x00bb_91e0, delete_effect_9180(Ptr, u32) -> Ptr),
        entry!(0x00bb_ef60, delete_lighting_shader(Ptr, u32) -> Ptr),
        entry!(0x00bc_06a0, delete_effect_0360(Ptr, u32) -> Ptr),
        entry!(0x00bc_1540, delete_bolt_shader(Ptr, u32) -> Ptr),
        entry!(0x00bc_4e70, delete_beam_shader(Ptr, u32) -> Ptr),
        entry!(0x00bc_5980, delete_volumetric_fog_shader(Ptr, u32) -> Ptr),
        entry!(0x00bd_23c0, delete_debug_shader(Ptr, u32) -> Ptr),
        entry!(0x00bd_2fd0, delete_shader_five(Ptr, u32) -> Ptr),
        entry!(0x00bd_4d00, delete_environment_shader(Ptr, u32) -> Ptr),
        entry!(0x00bd_58f0, delete_distant_lod_shader(Ptr, u32) -> Ptr),
        entry!(0x00bd_6fa0, delete_effect_6f30(Ptr, u32) -> Ptr),
        entry!(0x00bd_71e0, delete_effect_6fc0(Ptr, u32) -> Ptr),
        entry!(0x00bd_8480, delete_shader_74a0(Ptr, u32) -> Ptr),
        entry!(0x00c0_33f0, delete_effect_33c0(Ptr, u32) -> Ptr),
        entry!(0x00c0_3890, delete_effect_3810(Ptr, u32) -> Ptr),
        entry!(0x00c0_4710, delete_effect_4600(Ptr, u32) -> Ptr),
        entry!(0x00c3_ba80, delete_node_references(Ptr, u32) -> Ptr),
        entry!(0x00c3_c430, delete_message_handler(Ptr, u32) -> Ptr),
        entry!(0x00c3_d380, delete_queued_children(Ptr, u32) -> Ptr),
        entry!(0x00c3_d3b0, delete_queued_parents(Ptr, u32) -> Ptr),
        entry!(0x00c3_d3e0, delete_queued_file(Ptr, u32) -> Ptr),
        entry!(0x00c3_d410, delete_file_entry(Ptr, u32) -> Ptr),
        entry!(0x00c3_d950, delete_queued_array(Ptr, u32) -> Ptr),
        entry!(0x00c3_f130, delete_task_thread(Ptr, u32) -> Ptr),
        entry!(0x00c4_3620, delete_extra_flags(Ptr, u32) -> Ptr),
        entry!(0x00c4_f820, delete_portal_shared_node(Ptr, u32) -> Ptr),
        entry!(0x00c5_1590, delete_particle_manager(Ptr, u32) -> Ptr),
        entry!(0x00c5_3e10, delete_bone_lod_controller(Ptr, u32) -> Ptr),
        entry!(0x00c5_bae0, delete_portal_graph(Ptr, u32) -> Ptr),
        entry!(0x00c5_f360, delete_texture_data(Ptr, u32) -> Ptr),
        entry!(0x00c6_17e0, delete_word_array(Ptr, u32) -> Ptr),
        entry!(0x00ec_19d0, delete_movie_player(Ptr, u32) -> Ptr),
        entry!(0x00ec_2ff0, delete_movie_string_map(Ptr, u32) -> Ptr),
    ]
}
