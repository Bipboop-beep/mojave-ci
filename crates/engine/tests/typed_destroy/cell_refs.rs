use super::check_destroy;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::cell_refs::{destroy, CELL_REFS};

#[test]
fn destroy_from_00439290() {
    check_destroy(
        Diff::new(
            entry!(0x0043_9290, destroy::ni_property_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        )
        .family(&CELL_REFS),
        0x0043_92c0,
    );
    check_destroy(Diff::new(entry!(0x0043_92f0, destroy::ni_alpha_property_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x0043_9320);
    check_destroy(Diff::new(entry!(0x0043_be30, destroy::queued_texture_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x0043_bf80);
    check_destroy(
        Diff::new(
            entry!(0x0043_c800, destroy::queued_model_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        )
        .family(&CELL_REFS),
        0x0043_c830,
    );
    check_destroy(
        Diff::new(
            entry!(0x0043_d150, destroy::bs_stream_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        )
        .family(&CELL_REFS),
        0x0043_d090,
    );
    check_destroy(Diff::new(entry!(0x0043_d580, destroy::queued_tree_billboard_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x0043_d5b0);
    check_destroy(
        Diff::new(entry!(0x0043_d640, destroy::destroy_0043d640(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x0051_d400,
    );
    check_destroy(Diff::new(entry!(0x0043_d8c0, destroy::queued_tree_model_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x0043_d8f0);
    check_destroy(
        Diff::new(entry!(0x0043_e180, destroy::destroy_0043e180(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x0043_e1b0,
    );
    check_destroy(Diff::new(entry!(0x0043_e600, destroy::queued_anim_idle_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x0043_e630);
    check_destroy(
        Diff::new(entry!(0x0043_e8f0, destroy::destroy_0043e8f0(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x0043_e920,
    );
    check_destroy(
        Diff::new(
            entry!(0x0043_eb80, destroy::queued_head_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        )
        .family(&CELL_REFS),
        0x0043_ebb0,
    );
    check_destroy(
        Diff::new(
            entry!(0x0043_f030, destroy::queued_helmet_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        )
        .family(&CELL_REFS),
        0x0043_f080,
    );
    check_destroy(
        Diff::new(entry!(0x0043_fe10, destroy::destroy_0043fe10(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x0043_fe40,
    );
    check_destroy(
        Diff::new(entry!(0x0044_0610, destroy::destroy_00440610(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x0044_0640,
    );
    check_destroy(Diff::new(entry!(0x0044_0680, destroy::attach_distant_3d_task_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x0044_06b0);
    check_destroy(
        Diff::new(entry!(0x0044_0e80, destroy::destroy_00440e80(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x0044_0eb0,
    );
    check_destroy(
        Diff::new(entry!(0x0044_14c0, destroy::destroy_004414c0(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x0044_14f0,
    );
    check_destroy(
        Diff::new(entry!(0x0044_1950, destroy::destroy_00441950(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x0044_1980,
    );
    check_destroy(
        Diff::new(entry!(0x0044_1b50, destroy::destroy_00441b50(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x0044_1b80,
    );
    check_destroy(Diff::new(entry!(0x0044_1cf0, destroy::queued_file_load_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x0044_1d20);
    check_destroy(Diff::new(entry!(0x0044_2010, destroy::queued_face_gen_file_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x0044_2040);
    check_destroy(Diff::new(entry!(0x0044_2290, destroy::background_clone_thread_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x0044_22c0);
    check_destroy(
        Diff::new(entry!(0x0044_31f0, destroy::destroy_004431f0(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x0043_ab70,
    );
}

#[test]
fn destroy_from_00443240() {
    check_destroy(
        Diff::new(entry!(0x0044_3240, destroy::destroy_00443240(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x0043_b750,
    );
    check_destroy(
        Diff::new(entry!(0x0044_59e0, destroy::destroy_004459e0(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x004b_c5f0,
    );
    check_destroy(Diff::new(entry!(0x0044_6a10, destroy::queued_replacement_kf_list_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x0043_dc50);
    check_destroy(
        Diff::new(entry!(0x0044_b1f0, destroy::destroy_0044b1f0(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x0043_bb80,
    );
    check_destroy(Diff::new(entry!(0x0044_d740, destroy::lock_free_queue_queued_reference_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x0044_d770);
    check_destroy(Diff::new(entry!(0x0044_d810, destroy::lock_free_queue_attach_distant_3d_task_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x0044_d840);
    check_destroy(Diff::new(entry!(0x0044_f4c0, destroy::setting_t_ini_setting_collection_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x0044_f4f0);
    check_destroy(
        Diff::new(entry!(0x0044_f6d0, destroy::destroy_0044f6d0(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x0044_f650,
    );
    check_destroy(Diff::new(entry!(0x0045_0630, destroy::bs_temp_node_manager_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x00c4_4e20);
    check_destroy(
        Diff::new(entry!(0x0045_0b90, destroy::destroy_00450b90(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x0044_2aa0,
    );
    check_destroy(
        Diff::new(entry!(0x0045_0bc0, destroy::destroy_00450bc0(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x00c4_4b70,
    );
    check_destroy(
        Diff::new(entry!(0x0045_0bf0, destroy::destroy_00450bf0(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x0085_6870,
    );
    check_destroy(
        Diff::new(entry!(0x0045_0c20, destroy::destroy_00450c20(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x0045_d970,
    );
    check_destroy(
        Diff::new(entry!(0x0045_0d50, destroy::destroy_00450d50(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x004e_19c0,
    );
    check_destroy(Diff::new(entry!(0x0049_ed40, destroy::ni_stencil_property_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x0049_ed70);
    check_destroy(Diff::new(entry!(0x0049_f880, destroy::nested_point3_array_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x0049_f670);
    check_destroy(
        Diff::new(entry!(0x0049_ffc0, destroy::destroy_0049ffc0(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x0049_fe20,
    );
    check_destroy(
        Diff::new(entry!(0x004a_0490, destroy::destroy_004a0490(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x004a_2cf0,
    );
    check_destroy(
        Diff::new(entry!(0x004a_3b90, destroy::destroy_004a3b90(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x004a_3bc0,
    );
    check_destroy(
        Diff::new(entry!(0x004a_4410, destroy::destroy_004a4410(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x00c4_ed40,
    );
    check_destroy(Diff::new(entry!(0x004a_6110, destroy::bs_occlusion_plane_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x004a_7090);
    check_destroy(
        Diff::new(
            entry!(0x004a_62d0, destroy::bs_portal_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        )
        .family(&CELL_REFS),
        0x004a_6310,
    );
    check_destroy(Diff::new(entry!(0x004a_7060, destroy::bs_multi_bound_aabb_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x004a_7c20);
    check_destroy(Diff::new(entry!(0x004a_7100, destroy::bs_multi_bound_obb_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x004a_7130);
}

#[test]
fn destroy_from_004a71f0() {
    check_destroy(
        Diff::new(entry!(0x004a_71f0, destroy::destroy_004a71f0(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x004a_7220,
    );
    check_destroy(Diff::new(entry!(0x004a_7bf0, destroy::bs_multi_bound_sphere_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x004a_7c20);
    check_destroy(Diff::new(entry!(0x004a_fbc0, destroy::ni_t_pointer_map_object_object_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x004a_ffa0);
    check_destroy(Diff::new(entry!(0x004a_fbf0, destroy::ni_t_pointer_map_object_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x004b_00a0);
    check_destroy(Diff::new(entry!(0x004b_01c0, destroy::ni_t_map_base_object_object_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x004b_0000);
    check_destroy(Diff::new(entry!(0x004b_01f0, destroy::ni_t_map_base_object_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x004b_0100);
    check_destroy(Diff::new(entry!(0x004d_5850, destroy::lip_synch_anim_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x004d_5080);
    check_destroy(Diff::new(entry!(0x004d_e3f0, destroy::setting_t_ini_pref_setting_collection_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x004d_e420);
    check_destroy(Diff::new(entry!(0x004d_eae0, destroy::bs_splatter_extra_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x004d_eb10);
    check_destroy(
        Diff::new(entry!(0x004e_52c0, destroy::destroy_004e52c0(u32, u32) -> u32))
            .family(&CELL_REFS),
        0x004e_d3e0,
    );
    check_destroy(Diff::new(entry!(0x004e_bb00, destroy::image_space_effect_param_scalar_deleting_destructor(u32, u32) -> u32)).family(&CELL_REFS), 0x004e_ba90);
    check_destroy(Diff::new(entry!(0x004e_d830, destroy::ni_t_pointer_map_tes_object_refr_p_tes_object_refr_p_scalar_deleting_destructor(u32, u32) -> u32)).family(&CELL_REFS), 0x004e_d9d0);
    check_destroy(Diff::new(entry!(0x004e_d860, destroy::ni_t_pointer_map_tes_water_form_p_bool_scalar_deleting_destructor(u32, u32) -> u32)).family(&CELL_REFS), 0x004e_dad0);
    check_destroy(Diff::new(entry!(0x004e_d890, destroy::ni_t_pointer_map_tes_object_refr_p_wading_water_data_p_scalar_deleting_destructor(u32, u32) -> u32)).family(&CELL_REFS), 0x004e_dbd0);
    check_destroy(Diff::new(entry!(0x004e_dd20, destroy::ni_t_map_base_tes_object_refr_p_tes_object_refr_p_scalar_deleting_destructor(u32, u32) -> u32)).family(&CELL_REFS), 0x004e_da30);
    check_destroy(Diff::new(entry!(0x004e_dd50, destroy::ni_t_map_base_tes_water_form_p_bool_scalar_deleting_destructor(u32, u32) -> u32)).family(&CELL_REFS), 0x004e_db30);
    check_destroy(Diff::new(entry!(0x004e_dd80, destroy::ni_t_map_base_tes_object_refr_p_wading_water_data_p_scalar_deleting_destructor(u32, u32) -> u32)).family(&CELL_REFS), 0x004e_dc30);
    check_destroy(
        Diff::new(entry!(0x0052_7c40, destroy::destroy_00527c40(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x0052_7c70,
    );
    check_destroy(
        Diff::new(entry!(0x0052_7f90, destroy::destroy_00527f90(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x0052_7e50,
    );
    check_destroy(Diff::new(entry!(0x0053_9fd0, destroy::ni_binary_extra_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x0053_a000);
    check_destroy(Diff::new(entry!(0x0054_07d0, destroy::ni_t_pointer_map_grass_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x0054_09b0);
    check_destroy(
        Diff::new(entry!(0x0054_0a40, destroy::destroy_00540a40(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x0054_0800,
    );
    check_destroy(Diff::new(entry!(0x0054_0aa0, destroy::ni_t_map_base_grass_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x0054_0a10);
    check_destroy(
        Diff::new(entry!(0x0054_17e0, destroy::destroy_005417e0(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x0054_1810,
    );
}

#[test]
fn destroy_from_00541a30() {
    check_destroy(
        Diff::new(entry!(0x0054_1a30, destroy::destroy_00541a30(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x0054_1a60,
    );
    check_destroy(
        Diff::new(entry!(0x0054_51d0, destroy::destroy_005451d0(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x0054_5200,
    );
    check_destroy(Diff::new(entry!(0x0054_ab30, destroy::check_within_multi_bound_task_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x0054_ab60);
    check_destroy(
        Diff::new(entry!(0x0055_8df0, destroy::destroy_00558df0(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x0055_8f20,
    );
    check_destroy(
        Diff::new(entry!(0x0055_a3d0, destroy::destroy_0055a3d0(Ptr, u32) -> Ptr))
            .family(&CELL_REFS),
        0x0055_a430,
    );
    check_destroy(Diff::new(entry!(0x0057_a8a0, destroy::extra_anim_note_receiver_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x0057_a8d0);
    check_destroy(Diff::new(entry!(0x0057_cac0, destroy::ni_t_map_base_u32_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS), 0x0057_ca30);
}
