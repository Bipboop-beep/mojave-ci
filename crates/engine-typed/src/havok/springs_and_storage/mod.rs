//! Havok spring, storage and sphere contact functions in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkpspheretriangleagent_request;
pub mod hkpspheretriangleagent_triangle_contact;
pub mod hkpspheretriangleagent_utility;
pub mod hkpspringaction_agent;
pub mod hkpspringaction_utility;
pub mod hkpstiffspringchaindata_chain_jacobian;
pub mod hkpstiffspringchaindata_dispatch;
pub mod hkpstiffspringdrawer_vector;
pub mod hkpstorageextendedmeshshape_dispatch;
pub mod hkpstorageextendedmeshshape_object;
pub mod hkpstoragesampledheightfieldshape_geometry;
pub mod hkpstoragesampledheightfieldshape_vector;
pub mod hkpswepttransformdisplayviewer_scene;
pub mod hkpsymmetricagentlinearcast_collection;
pub mod hkptoicontactpointviewer_scene;
pub mod scalar;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00d3_d2a0,hkpspheretriangleagent_request::hkp_sphere_triangle_agent_get_penetrations(Ptr, Ptr, Ptr, u32, Ptr)),
entry!(0x00d3_d3e0,hkpspheretriangleagent_request::check_penetration(Ptr, Ptr, u32, Ptr)),
entry!(0x00d3_d520,hkpspheretriangleagent_triangle_contact::find_triangle_contact(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32),
entry!(0x00d3_d6b0,hkpspheretriangleagent_request::hkp_sphere_triangle_agent_get_closest_points(Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d3_d8c0,hkpspheretriangleagent_request::run_closest(Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d3_dbe0,hkpspheretriangleagent_utility::the_direct_entry_is_filled(Ptr) -> u32),
entry!(0x00d3_dc10,hkpspheretriangleagent_utility::the_symmetric_entry_is_filled(Ptr) -> u32),
entry!(0x00d3_dc40,hkpspheretriangleagent_utility::registration_adds_the_symmetric_then_the_direct_entry(Ptr)),
entry!(0x00d3_dca0,hkpspheretriangleagent_utility::the_other_registration_adds_the_same_entries(Ptr)),
entry!(0x00d3_dd90,hkpspheretriangleagent_request::hkp_sphere_triangle_agent_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d4_9750,hkpstoragesampledheightfieldshape_vector::constructor_copies_the_source_and_samples_its_heights(Ptr, Ptr) -> Ptr),
entry!(0x00d4_9850,hkpstoragesampledheightfieldshape_geometry::hkp_storage_sampled_height_field_shape_collide_spheres(Ptr, Ptr, Ptr)),
entry!(0x00d4_9cb0,hkpstorageextendedmeshshape_dispatch::the_shape_destructor_releases_the_pointers_and_subparts_and_frees_the_arrays(Ptr)),
entry!(0x00d4_9dc0,hkpstorageextendedmeshshape_object::hkp_storage_extended_mesh_shape_add_shapes_subpart(Ptr, Ptr) -> u32),
entry!(0x00d4_a180,hkpstorageextendedmeshshape_dispatch::the_loading_constructor_without_the_flag_only_sets_the_vtables(Ptr, u32) -> Ptr),
entry!(0x00d4_a2b0,hkpstorageextendedmeshshape_object::hkp_storage_extended_mesh_shape_add_triangles_subpart(Ptr, Ptr)),
entry!(0x00d4_aa70,hkpstorageextendedmeshshape_object::hkp_storage_extended_mesh_shape_construct_copy(Ptr, Ptr) -> Ptr),
entry!(0x00d4_ad60,hkpstorageextendedmeshshape_object::the_common_part_copy_makes_the_reference_array_equal_to_the_sources(Ptr, Ptr) -> Ptr),
entry!(0x00d4_af60,hkpstorageextendedmeshshape_dispatch::the_triangle_storage_destructor_frees_the_arrays_and_destroys_the_names(Ptr)),
entry!(0x00d4_d390,hkpspringaction_utility::world_space_pivots_go_into_each_entitys_space(Ptr, Ptr, Ptr)),
entry!(0x00d4_d410,hkpspringaction_agent::hkp_spring_action_set_positions_in_body_space(Ptr, Ptr, Ptr)),
entry!(0x00d4_d530,hkpspringaction_agent::hkp_spring_action_apply_action(Ptr, Ptr)),
entry!(0x00d4_f090,scalar::hkp_stiff_spring_constraint_data_get_runtime_info(Ptr, u8, Ptr)),
entry!(0x00d6_3e40,hkpswepttransformdisplayviewer_scene::hkp_swept_transform_display_viewer_post_simulation_callback(Ptr, Ptr)),
entry!(0x00d6_4020,hkpswepttransformdisplayviewer_scene::show_transforms_builds_both_poses_and_hands_them_to_the_handler(Ptr, Ptr)),
entry!(0x00d6_4120,hkpswepttransformdisplayviewer_scene::removing_a_body_drops_both_ids_and_moves_the_last_id_into_the_hole(Ptr, Ptr)),
entry!(0x00d6_41f0,hkpswepttransformdisplayviewer_scene::clearing_a_record_drops_each_id_and_empties_it(Ptr, u32)),
entry!(0x00d6_42c0,hkpswepttransformdisplayviewer_scene::hkp_swept_transform_display_viewer_entity_added_callback(Ptr, Ptr)),
entry!(0x00d6_8310,hkptoicontactpointviewer_scene::hkp_toi_contact_point_viewer_init(Ptr)),
entry!(0x00d6_8350,hkptoicontactpointviewer_scene::the_destructor_removes_each_item_and_runs_the_base_destructor(Ptr)),
entry!(0x00d6_83b0,hkptoicontactpointviewer_scene::hk_toi_contact_point_viewer_display_arrow(Ptr, Ptr, Ptr, u32, u32, u32)),
entry!(0x00da_7070,hkpsymmetricagentlinearcast_collection::hkp_symmetric_agent_flip_collector_add_cd_point(Ptr, Ptr)),
entry!(0x00da_70e0,hkpsymmetricagentlinearcast_collection::hkp_symmetric_agent_flip_cast_collector_add_cd_point(Ptr, Ptr)),
entry!(0x00de_7580,hkpstiffspringdrawer_vector::hkp_stiff_spring_drawer_draw_constraint(Ptr, Ptr, Ptr, u32, u32)),
entry!(0x00e3_b060,hkpstiffspringchaindata_dispatch::the_loaded_object_constructor_runs_the_atom_init_twice_when_the_flag_is_set(Ptr, u32) -> Ptr),
entry!(0x00e3_b0f0,hkpstiffspringchaindata_chain_jacobian::hkp_stiff_spring_chain_data_build_jacobian(Ptr, Ptr, Ptr)),
]
}
