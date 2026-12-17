//! Havok contact serialization and shape functions in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkprigidmotionutil_scene;
pub mod hkprocessfactory_scene;
pub mod hkpsavecontactpointsendianutil_geometry;
pub mod hkpsavecontactpointsendianutil_scene;
pub mod hkpsavecontactpointsendianutil_utility;
pub mod hkpsavecontactpointsutil_group;
pub mod hkpsavecontactpointsutil_saved_contacts;
pub mod hkpsavecontactpointsutil_scene;
pub mod hkpserializeddisplaymarkerlistclass_utility;
pub mod hkpshape_link;
pub mod hkpshape_object;
pub mod hkpshapecollection_group;
pub mod hkpshapecollection_scene;
pub mod hkpshapecollectionagent_collection;
pub mod hkpshapecollectionagent_scene;
pub mod hkpshapedisplaybuilder_display_shapes;
pub mod hkpshapedisplayviewer_geometry;
pub mod hkpshapedisplayviewer_scene;
pub mod hkpshapedisplayviewer_utility;
pub mod hkpshapeinfoclass_dispatch;
pub mod terrain_cast_havok;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00c9_e400,hkpshape_link::hkp_shape_cast_ray_bundle_impl(Ptr, Ptr, Ptr, u32, Ptr) -> Ptr),
entry!(0x00c9_e560,hkpshape_object::hkp_shape_get_maximum_projection(Ptr, Ptr) -> f32),
entry!(0x00d2_1450,hkpshapecollection_group::walk_without_a_filter_remembers_the_last_hitting_key(Ptr, Ptr, Ptr, Ptr) -> Ptr),
entry!(0x00d2_15d0,hkpshapecollection_scene::hkp_shape_collection_get_aabb_impl(Ptr, Ptr, f32, Ptr)),
entry!(0x00d2_4b50,terrain_cast_havok::cast(Ptr, Ptr, u32, u8, f32, Ptr) ),
entry!(0x00d2_8680,hkprigidmotionutil_scene::hk_rigid_motion_util_step(Ptr, Ptr, i32, u32)),
entry!(0x00d4_36f0,hkpshapecollectionagent_scene::hkp_shape_collection_agent_cleanup(Ptr, u32)),
entry!(0x00d4_3730,hkpshapecollectionagent_scene::hkp_shape_collection_agent_invalidate_tim(Ptr, u32)),
entry!(0x00d4_3760,hkpshapecollectionagent_scene::hkp_shape_collection_agent_warp_time(Ptr, f32, f32, u32)),
entry!(0x00d4_37a0,hkpshapecollectionagent_collection::hkp_shape_collection_agent_process_collision(Ptr, Ptr, u32, u32, u32)),
entry!(0x00d4_3880,hkpshapecollectionagent_collection::hkp_shape_collection_agent_get_closest_points(Ptr, Ptr, u32, u32, u32)),
entry!(0x00d4_3960,hkpshapecollectionagent_collection::the_static_closest_points_walk_dispatches_through_the_table_at_0x9a8(Ptr, Ptr, Ptr, u32)),
entry!(0x00d4_3b90,hkpshapecollectionagent_collection::the_filtered_keys_are_dispatched_through_the_table(Ptr, Ptr, Ptr, u32, u32)),
entry!(0x00d4_3dc0,hkpshapecollectionagent_collection::the_static_penetrations_walk_stops_when_the_flag_is_set(Ptr, Ptr, Ptr, u32)),
entry!(0x00d4_3f10,hkpshapecollectionagent_scene::hkp_shape_collection_agent_update_shape_collection_filter(Ptr, Ptr, Ptr, Ptr, u32)),
entry!(0x00d6_52c0,hkpshapedisplayviewer_geometry::property_choice_takes_the_first_record_that_is_present(Ptr, u8, Ptr) -> u32),
entry!(0x00d6_53f0,hkpshapedisplayviewer_scene::hkp_shape_display_viewer_synchronize_transforms(Ptr, Ptr, Ptr)),
entry!(0x00d6_55e0,hkpshapedisplayviewer_utility::list_index_finds_the_entry_with_the_key(Ptr, u32) -> i32),
entry!(0x00d6_5610,hkpshapedisplayviewer_utility::display_update_hands_the_transform_words_to_the_handler(Ptr, Ptr)),
entry!(0x00d6_5640,hkpshapedisplayviewer_utility::entity_removed_drops_the_display_id_from_the_list(Ptr, Ptr)),
entry!(0x00d6_5750,hkpshapedisplayviewer_utility::list_clear_hands_every_item_to_the_handler_and_empties(Ptr, u32)),
entry!(0x00d6_57d0,hkpshapedisplayviewer_scene::hkp_shape_display_viewer_constructor(Ptr, Ptr) -> Ptr),
entry!(0x00d6_5970,hkpshapedisplayviewer_utility::registration_registers_the_listeners_and_announces_the_bodies(Ptr, Ptr)),
entry!(0x00d6_5ad0,hkpshapedisplayviewer_scene::hkp_shape_display_viewer_entity_added_callback(Ptr, Ptr)),
entry!(0x00d6_6180,hkpshapedisplayviewer_utility::display_id_is_the_property_value_or_an_address_in(Ptr) -> u32),
entry!(0x00dc_d550,hkpsavecontactpointsutil_saved_contacts::hkp_save_contact_points_util_serialize_entry(Ptr, u8, Ptr, Ptr, Ptr, Ptr, Ptr) -> u32),
entry!(0x00dc_d6a0,hkpsavecontactpointsutil_group::hkp_save_contact_points_util_destroy_old_entry(u32, Ptr, u32, u32, Ptr) -> u32),
entry!(0x00dc_d720,hkpsavecontactpointsutil_saved_contacts::hkp_save_contact_points_util_serialize_collision_entry(Ptr, Ptr, Ptr, Ptr) -> u32),
entry!(0x00dc_d950,hkpsavecontactpointsutil_scene::hkp_save_contact_points_util_deserialize_1n_track(Ptr, u32, Ptr) -> u32),
entry!(0x00dc_da40,hkpsavecontactpointsutil_scene::serializes_every_entry_of_every_item(Ptr, Ptr, Ptr)),
entry!(0x00dc_dc00,hkpsavecontactpointsutil_scene::hkp_save_contact_points_util_save_contact_points(Ptr, Ptr, i32, Ptr)),
entry!(0x00dc_de10,hkpsavecontactpointsutil_scene::hkp_save_contact_points_util_deserialize_entry(Ptr, u32, Ptr, Ptr, Ptr) -> u32),
entry!(0x00dc_df70,hkpsavecontactpointsutil_scene::hkp_save_contact_points_util_serialize_1n_track(Ptr, Ptr, Ptr) -> u32),
entry!(0x00dc_e180,hkpsavecontactpointsutil_saved_contacts::hkp_save_contact_points_util_deserialize_collision_entry(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> u32),
entry!(0x00dc_ea10,hkpsavecontactpointsutil_saved_contacts::hkp_save_contact_points_util_load_contact_points_internal(Ptr, Ptr, Ptr, Ptr)),
entry!(0x00dd_9380,hkprocessfactory_scene::hk_process_factory_register_process(Ptr, u32, u32) -> u32),
entry!(0x00dd_fd10,hkpshapedisplaybuilder_display_shapes::hkp_shape_display_builder_build_shape_display(Ptr, Ptr, Ptr, Ptr)),
entry!(0x00df_f010,hkpserializeddisplaymarkerlistclass_utility::destructor_releases_the_objects_and_frees_an_owned_array(Ptr)),
entry!(0x00e0_0830,hkpshapeinfoclass_dispatch::hkp_shape_info_destructor(Ptr)),
entry!(0x00e0_5e50,hkpsavecontactpointsendianutil_utility::the_second_swapper_swaps_three_dwords_and_hands_the_next(Ptr)),
entry!(0x00e0_5eb0,hkpsavecontactpointsendianutil_utility::the_third_swapper_swaps_two_dwords(Ptr)),
entry!(0x00e0_5f60,hkpsavecontactpointsendianutil_utility::the_three_words_and_five_dwords_are_swapped(Ptr)),
entry!(0x00e0_5fe0,hkpsavecontactpointsendianutil_utility::four_words_are_swapped(Ptr)),
entry!(0x00e0_6010,hkpsavecontactpointsendianutil_geometry::the_counted_block_swaps_records_then_trailing_words(Ptr)),
entry!(0x00e0_6070,hkpsavecontactpointsendianutil_scene::hkp_save_contact_points_endian_util_swap_endian_type_in_entry(Ptr, Ptr, Ptr, u8, Ptr, Ptr)),
entry!(0x00e0_61c0,hkpsavecontactpointsendianutil_scene::hkp_save_contact_points_endian_util_swap_endian_type_in_1n_track(Ptr, Ptr)),
entry!(0x00e0_62a0,hkpsavecontactpointsendianutil_scene::hkp_save_contact_points_endian_util_swap_endian_type_in_collision_entry(Ptr, Ptr)),
]
}
