use super::DestroyDiff;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::cell_refs::{destroy, CELL_REFS};

#[test]
fn destroy_from_00439290() {
    Diff::new(
        entry!(0x0043_9290, destroy::ni_property_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0043_92c0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0043_92f0, destroy::ni_alpha_property_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0043_9320)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0043_be30, destroy::queued_texture_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0043_bf80)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0043_c800, destroy::queued_model_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0043_c830)
    .run()
    .assert_same();
    Diff::new(entry!(0x0043_d150, destroy::bs_stream_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_destroy(0x0043_d090)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_d580, destroy::queued_tree_billboard_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_destroy(0x0043_d5b0).run().assert_same();
    Diff::new(
        entry!(0x0043_d640, destroy::modelloader_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0051_d400)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0043_d8c0, destroy::queued_tree_model_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0043_d8f0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0043_e180, destroy::modelloader_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0043_e1b0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0043_e600, destroy::queued_anim_idle_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0043_e630)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0043_e8f0, destroy::modelloader_scalar_deleting_destructor_3(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0043_e920)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0043_eb80, destroy::queued_head_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0043_ebb0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0043_f030, destroy::queued_helmet_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0043_f080)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0043_fe10, destroy::modelloader_scalar_deleting_destructor_4(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0043_fe40)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0044_0610, destroy::modelloader_scalar_deleting_destructor_5(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0044_0640)
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_0680, destroy::attach_distant_3d_task_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_destroy(0x0044_06b0).run().assert_same();
    Diff::new(
        entry!(0x0044_0e80, destroy::modelloader_scalar_deleting_destructor_6(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0044_0eb0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0044_14c0, destroy::modelloader_scalar_deleting_destructor_7(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0044_14f0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0044_1950, destroy::modelloader_scalar_deleting_destructor_8(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0044_1980)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0044_1b50, destroy::modelloader_scalar_deleting_destructor_9(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0044_1b80)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0044_1cf0, destroy::queued_file_load_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0044_1d20)
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_2010, destroy::queued_face_gen_file_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_destroy(0x0044_2040).run().assert_same();
    Diff::new(entry!(0x0044_2290, destroy::background_clone_thread_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_destroy(0x0044_22c0).run().assert_same();
    Diff::new(
        entry!(0x0044_31f0, destroy::modelloader_scalar_deleting_destructor_10(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0043_ab70)
    .run()
    .assert_same();
}

#[test]
fn destroy_from_00443240() {
    Diff::new(
        entry!(0x0044_3240, destroy::modelloader_scalar_deleting_destructor_11(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0043_b750)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0044_59e0, destroy::modelloader_scalar_deleting_destructor_12(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x004b_c5f0)
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_6a10, destroy::queued_replacement_kf_list_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_destroy(0x0043_dc50).run().assert_same();
    Diff::new(
        entry!(0x0044_b1f0, destroy::modelloader_scalar_deleting_destructor_13(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0043_bb80)
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_d740, destroy::lock_free_queue_queued_reference_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_destroy(0x0044_d770).run().assert_same();
    Diff::new(entry!(0x0044_d810, destroy::lock_free_queue_attach_distant_3d_task_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_destroy(0x0044_d840).run().assert_same();
    Diff::new(entry!(0x0044_f4c0, destroy::setting_t_ini_setting_collection_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_destroy(0x0044_f4f0).run().assert_same();
    Diff::new(
        entry!(0x0044_f6d0, destroy::modelloader_scalar_deleting_destructor_14(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0044_f650)
    .run()
    .assert_same();
    Diff::new(entry!(0x0045_0630, destroy::bs_temp_node_manager_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_destroy(0x00c4_4e20).run().assert_same();
    Diff::new(entry!(0x0045_0b90, destroy::tes_scalar_deleting_destructor_1(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_destroy(0x0044_2aa0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_0bc0, destroy::tes_scalar_deleting_destructor_2(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_destroy(0x00c4_4b70)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_0bf0, destroy::tes_scalar_deleting_destructor_3(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_destroy(0x0085_6870)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_0c20, destroy::tes_scalar_deleting_destructor_4(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_destroy(0x0045_d970)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_0d50, destroy::tes_scalar_deleting_destructor_5(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_destroy(0x004e_19c0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0049_ed40, destroy::ni_stencil_property_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_destroy(0x0049_ed70).run().assert_same();
    Diff::new(entry!(0x0049_f880, destroy::nested_point3_array_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_destroy(0x0049_f670).run().assert_same();
    Diff::new(entry!(0x0049_ffc0, destroy::scalar_deleting_destructor_8(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_destroy(0x0049_fe20)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x004a_0490, destroy::bgsdecalmanager_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x004a_2cf0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x004a_3b90, destroy::bgsdecalmanager_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x004a_3bc0)
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_4410, destroy::scalar_deleting_destructor_9(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_destroy(0x00c4_ed40)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_6110, destroy::bs_occlusion_plane_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_destroy(0x004a_7090).run().assert_same();
    Diff::new(entry!(0x004a_62d0, destroy::bs_portal_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_destroy(0x004a_6310)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_7060, destroy::bs_multi_bound_aabb_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_destroy(0x004a_7c20).run().assert_same();
    Diff::new(entry!(0x004a_7100, destroy::bs_multi_bound_obb_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_destroy(0x004a_7130).run().assert_same();
}

#[test]
fn destroy_from_004a71f0() {
    Diff::new(
        entry!(0x004a_71f0, destroy::bgsprimitive_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x004a_7220)
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_7bf0, destroy::bs_multi_bound_sphere_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_destroy(0x004a_7c20).run().assert_same();
    Diff::new(entry!(0x004a_fbc0, destroy::ni_t_pointer_map_object_object_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_destroy(0x004a_ffa0).run().assert_same();
    Diff::new(entry!(0x004a_fbf0, destroy::ni_t_pointer_map_object_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_destroy(0x004b_00a0).run().assert_same();
    Diff::new(entry!(0x004b_01c0, destroy::ni_t_map_base_object_object_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_destroy(0x004b_0000).run().assert_same();
    Diff::new(entry!(0x004b_01f0, destroy::ni_t_map_base_object_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_destroy(0x004b_0100).run().assert_same();
    Diff::new(
        entry!(0x004d_5850, destroy::lip_synch_anim_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x004d_5080)
    .run()
    .assert_same();
    Diff::new(entry!(0x004d_e3f0, destroy::setting_t_ini_pref_setting_collection_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_destroy(0x004d_e420).run().assert_same();
    Diff::new(entry!(0x004d_eae0, destroy::bs_splatter_extra_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_destroy(0x004d_eb10).run().assert_same();
    Diff::new(entry!(0x004e_52c0, destroy::teswater_scalar_deleting_destructor(u32, u32) -> u32))
        .family(&CELL_REFS)
        .with_destroy(0x004e_d3e0)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_bb00, destroy::image_space_effect_param_scalar_deleting_destructor(u32, u32) -> u32)).family(&CELL_REFS).with_destroy(0x004e_ba90).run().assert_same();
    Diff::new(entry!(0x004e_d830, destroy::ni_t_pointer_map_tes_object_refr_p_tes_object_refr_p_scalar_deleting_destructor(u32, u32) -> u32)).family(&CELL_REFS).with_destroy(0x004e_d9d0).run().assert_same();
    Diff::new(entry!(0x004e_d860, destroy::ni_t_pointer_map_tes_water_form_p_bool_scalar_deleting_destructor(u32, u32) -> u32)).family(&CELL_REFS).with_destroy(0x004e_dad0).run().assert_same();
    Diff::new(entry!(0x004e_d890, destroy::ni_t_pointer_map_tes_object_refr_p_wading_water_data_p_scalar_deleting_destructor(u32, u32) -> u32)).family(&CELL_REFS).with_destroy(0x004e_dbd0).run().assert_same();
    Diff::new(entry!(0x004e_dd20, destroy::ni_t_map_base_tes_object_refr_p_tes_object_refr_p_scalar_deleting_destructor(u32, u32) -> u32)).family(&CELL_REFS).with_destroy(0x004e_da30).run().assert_same();
    Diff::new(entry!(0x004e_dd50, destroy::ni_t_map_base_tes_water_form_p_bool_scalar_deleting_destructor(u32, u32) -> u32)).family(&CELL_REFS).with_destroy(0x004e_db30).run().assert_same();
    Diff::new(entry!(0x004e_dd80, destroy::ni_t_map_base_tes_object_refr_p_wading_water_data_p_scalar_deleting_destructor(u32, u32) -> u32)).family(&CELL_REFS).with_destroy(0x004e_dc30).run().assert_same();
    Diff::new(entry!(0x0052_7c40, destroy::exteriorcellloader_scalar_deleting_destructor_1(Ptr, u32) -> Ptr))
            .family(&CELL_REFS).with_destroy(0x0052_7c70).run().assert_same();
    Diff::new(entry!(0x0052_7f90, destroy::exteriorcellloader_scalar_deleting_destructor_2(Ptr, u32) -> Ptr))
            .family(&CELL_REFS).with_destroy(0x0052_7e50).run().assert_same();
    Diff::new(entry!(0x0053_9fd0, destroy::ni_binary_extra_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_destroy(0x0053_a000).run().assert_same();
    Diff::new(entry!(0x0054_07d0, destroy::ni_t_pointer_map_grass_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_destroy(0x0054_09b0).run().assert_same();
    Diff::new(entry!(0x0054_0a40, destroy::tesland_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_destroy(0x0054_0800)
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_0aa0, destroy::ni_t_map_base_grass_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_destroy(0x0054_0a10).run().assert_same();
    Diff::new(
        entry!(0x0054_17e0, destroy::tesobjectcell_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0054_1810)
    .run()
    .assert_same();
}

#[test]
fn destroy_from_00541a30() {
    Diff::new(
        entry!(0x0054_1a30, destroy::tesobjectcell_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0054_1a60)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0054_51d0, destroy::tesobjectcell_scalar_deleting_destructor_3(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0054_5200)
    .run()
    .assert_same();
    Diff::new(entry!(0x0054_ab30, destroy::check_within_multi_bound_task_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_destroy(0x0054_ab60).run().assert_same();
    Diff::new(
        entry!(0x0055_8df0, destroy::tesobjectcell_scalar_deleting_destructor_4(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0055_8f20)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0055_a3d0, destroy::tesobjectrefr_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0055_a430)
    .run()
    .assert_same();
    Diff::new(entry!(0x0057_a8a0, destroy::extra_anim_note_receiver_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_destroy(0x0057_a8d0).run().assert_same();
    Diff::new(
        entry!(0x0057_cac0, destroy::ni_t_map_base_u32_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_destroy(0x0057_ca30)
    .run()
    .assert_same();
}
