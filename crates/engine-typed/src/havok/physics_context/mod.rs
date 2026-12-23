//! Havok shape and simulation functions in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkpphantom_dispatch;
pub mod hkpphantom_sdk;
pub mod hkpphantom_service;
pub mod hkpphantomdisplayviewer_geometry;
pub mod hkpphantomdisplayviewer_scene;
pub mod hkpphysicscontext_listener;
pub mod hkpphysicscontext_query;
pub mod hkpphysicsdata_geometry;
pub mod hkpphysicsdata_scene;
pub mod hkpphysicssystem_callback;
pub mod hkpphysicssystem_dispatch;
pub mod hkpphysicssystem_link;
pub mod hkpphysicssystem_sdk;
pub mod hkpphysicssystem_service;
pub mod hkpphysicssystemwithcontacts_object;
pub mod hkpplaneshape_callback;
pub mod hkpplaneshape_group;
pub mod hkpplaneshape_vector;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00cd_1ed0,hkpphysicscontext_listener::hkp_physics_context_register_all_physics_processes()),
entry!(0x00cd_1f30,hkpphysicscontext_listener::announce_entity(Ptr,u32)),
entry!(0x00cd_1f70,hkpphysicscontext_listener::announce_phantom(Ptr,u32)),
entry!(0x00cd_1fb0,hkpphysicscontext_listener::the_constraint_thunks_skip_constraints_whose_data_answers_eleven(Ptr, u32)),
entry!(0x00cd_2020,hkpphysicscontext_listener::the_action_thunks_pass_the_object_on_through_the_owner(Ptr, u32)),
entry!(0x00cd_2080,hkpphysicscontext_listener::unhooking_a_world_removes_its_record_and_tells_the_listeners(Ptr, u32)),
entry!(0x00cd_2210,hkpphysicscontext_query::a_listener_is_removed_by_moving_the_last_one_into_its_place(Ptr, u32)),
entry!(0x00cd_2260,hkpphysicscontext_listener::removing_a_world_tells_the_listeners_and_unhooks_it(Ptr, u32)),
entry!(0x00cd_22f0,hkpphysicscontext_listener::hooking_a_world_appends_and_announces_a_record(Ptr, u32)),
entry!(0x00cd_2470,hkpphysicscontext_listener::a_listener_is_added_once_growing_the_array_when_it_is_full(Ptr, u32)),
entry!(0x00cd_24d0,hkpphysicscontext_listener::switching_the_process_context_unhooks_and_hooks_every_world(Ptr, u32)),
entry!(0x00cd_2530,hkpphysicscontext_listener::adding_a_world_hooks_the_deletion_listener_and_tells_the_listeners(Ptr, u32)),
entry!(0x00cd_2690,hkpphysicscontext_listener::the_destructor_removes_the_worlds_and_frees_owned_arrays(Ptr)),
entry!(0x00d0_5f60,hkpphysicssystem_service::physics_system_transform(Ptr, Ptr)),
entry!(0x00d0_6090,hkpphysicssystem_dispatch::physics_system_remove_all(Ptr)),
entry!(0x00d0_6130,hkpphysicssystem_callback::physics_system_remove_rigid_body(Ptr, i32)),
entry!(0x00d0_61b0,hkpphysicssystem_callback::physics_system_remove_constraint(Ptr, i32)),
entry!(0x00d0_61f0,hkpphysicssystem_callback::physics_system_remove_action(Ptr, i32)),
entry!(0x00d0_6290,hkpphysicssystem_sdk::assignment_copies_the_arrays_the_name_and_the_trailing_fields(Ptr, Ptr)),
entry!(0x00d0_6720,hkpphysicssystem_link::physics_system_clone(Ptr) -> Ptr),
entry!(0x00d0_7910,hkpphantom_dispatch::the_unnamed_listener_call_does_not_sweep_nulls(Ptr)),
entry!(0x00d0_7950,hkpphantom_dispatch::hkp_phantom_set_bounding_volume_data(Ptr, Ptr)),
entry!(0x00d0_7a90,hkpphantom_dispatch::hkp_phantom_remove_null_overlap_listeners(Ptr)),
entry!(0x00d0_7af0,hkpphantom_dispatch::null_phantom_listeners_are_swept_out(Ptr)),
entry!(0x00d0_7b50,hkpphantom_service::hkp_phantom_fire_phantom_removed(Ptr)),
entry!(0x00d0_7b90,hkpphantom_service::hkp_phantom_fire_phantom_added(Ptr)),
entry!(0x00d0_7bd0,hkpphantom_service::hkp_phantom_fire_phantom_shape_set(Ptr)),
entry!(0x00d0_7c10,hkpphantom_sdk::remove_listener_shifts_the_rest_down(Ptr, u32)),
entry!(0x00d0_7c80,hkpphantom_sdk::hkp_phantom_remove_phantom_overlap_listener(Ptr, u32)),
entry!(0x00d0_7ec0,hkpphantom_service::hkp_phantom_update_broad_phase(Ptr, Ptr)),
entry!(0x00d4_bf70,hkpphysicsdata_scene::try_move_entity(Ptr, Ptr, u32)),
entry!(0x00d4_c000,hkpphysicsdata_scene::find_by_name_ignores_case_and_unnamed_entries(Ptr, u32) -> u32),
entry!(0x00d4_c0c0,hkpphysicsdata_geometry::hkp_physics_data_create_world(Ptr, u8) -> Ptr),
entry!(0x00d4_c250,hkpphysicsdata_scene::hkp_physics_data_destruct(Ptr)),
entry!(0x00d4_c3b0,hkpphysicsdata_scene::hkp_physics_data_split_physics_systems(Ptr, Ptr)),
entry!(0x00d5_4f90,hkpplaneshape_group::plane_shape_cast_ray_with_collector_impl(Ptr, u32, u32, u32)),
entry!(0x00d5_5000,hkpplaneshape_callback::plane_shape_cast_sphere(Ptr, u32, u32, u32)),
entry!(0x00d5_5160,hkpplaneshape_vector::plane_shape_collide_spheres(Ptr, u32, u32)),
entry!(0x00d5_52f0,hkpplaneshape_callback::plane_shape_cast_ray_impl(Ptr, u32, u32, u32) -> u32),
entry!(0x00d6_6530,hkpphantomdisplayviewer_scene::hkp_phantom_display_viewer_phantom_added_callback(Ptr, Ptr)),
entry!(0x00d6_67b0,hkpphantomdisplayviewer_geometry::hkp_phantom_display_viewer_post_simulation_callback(Ptr, Ptr)),
entry!(0x00dc_ebd0,hkpphysicssystemwithcontacts_object::assignment_copies_the_words_into_storage_that_is_large_enough(Ptr, Ptr)),
]
}
