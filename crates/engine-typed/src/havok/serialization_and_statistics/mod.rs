//! Havok serialization and statistics functions in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkserializeutil_conversion;
pub mod hkserializeutil_dispatch;
pub mod hkserializeutil_link;
pub mod hkserializeutil_query;
pub mod hkserializeutil_service;
pub mod hkserverprocesshandler_dispatch;
pub mod hkserverprocesshandler_link;
pub mod hkserverprocesshandler_object;
pub mod hkserverprocesshandler_sdk;
pub mod hkserverprocesshandler_service;
pub mod hksingleton_object;
pub mod hksocket_sdk;
pub mod hksolverallocator_callback;
pub mod hksolverallocator_computation;
pub mod hksolverallocator_geometry;
pub mod hkstacktracer_dispatch;
pub mod hkstacktracer_geometry;
pub mod hkstaticclassnameregistry_object;
pub mod hkstaticclassnameregistry_sdk;
pub mod hkstatisticscollectorutil_link;
pub mod hkstatisticsprocess_dispatch;
pub mod hkstatisticsprocess_object;
pub mod hkstatisticsprocess_sweep;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00cf_6030,hkstatisticscollectorutil_link::hk_statistics_collector_util_add_object(u32, u32, u32, u32)),
entry!(0x00cf_60d0,hkstatisticscollectorutil_link::hk_statistics_collector_util_add_object_contents(u32, u32, u32, u32)),
entry!(0x00cf_6210,hkstatisticscollectorutil_link::find_object_name(u32, u32) -> u32),
entry!(0x00cf_6380,hkstatisticscollectorutil_link::hk_statistics_collector_util_is_class_simple(u32, u32) -> u32),
entry!(0x00cf_63c0,hkstatisticscollectorutil_link::hk_statistics_collector_util_add_homogeneous_array_contents(u32, u32, u32, i32, u32)),
entry!(0x00cf_6460,hkstatisticscollectorutil_link::hk_statistics_collector_util_add_array_contents(u32, u32, i32, u32)),
entry!(0x00cf_6580,hkstatisticscollectorutil_link::hk_statistics_collector_util_add_class_contents(u32, u32, u32)),
entry!(0x00cf_6a00,hksingleton_object::hk_singleton_init_node_populate(u32, u32)),
entry!(0x00cf_6a90,hksingleton_object::hk_singleton_init_node_depopulate(u32, u32)),
entry!(0x00d2_b740,hksocket_sdk::hk_socket_reader_adapter_read(u32, u32, i32) -> i32),
entry!(0x00d2_b7b0,hksocket_sdk::hk_socket_writer_adapter_write(u32, u32, i32) -> i32),
entry!(0x00d2_b850,hksocket_sdk::hk_socket_constructor(Ptr) -> Ptr),
entry!(0x00d4_8560,hkserializeutil_dispatch::saves_through_the_writer_vtable_word(u32, u32, u32) -> u32),
entry!(0x00d4_85a0,hkserializeutil_service::hk_serialize_util_save_tagfile(u32, u32, u32, u32, u32) -> u32),
entry!(0x00d4_8760,hkserializeutil_service::load_packfile(u32, u32, u32, u32) -> u32),
entry!(0x00d4_8840,hkserializeutil_link::load_new_packfile_on_heap(u32, u32, u32, u32, u32) -> u32),
entry!(0x00d4_8950,hkserializeutil_dispatch::check_tagfile_world(u32, u32, u32, u32) -> u32),
entry!(0x00d4_8af0,hkserializeutil_query::hk_serialize_util_detect_format(u32, u32)),
entry!(0x00d4_8d30,hkserializeutil_link::hk_serialize_util_load(u32, u32, u32) -> u32),
entry!(0x00d4_8f00,hkserializeutil_link::hk_serialize_util_load_ov2(u32, u32, u32, u32) -> u32),
entry!(0x00d4_8fc0,hkserializeutil_link::hk_serialize_util_load_on_heap(u32, u32, u32, u32) -> u32),
entry!(0x00d4_9240,hkserializeutil_link::hk_serialize_util_is_loadable(u32) -> u32),
entry!(0x00d4_93a0,hkserializeutil_dispatch::hk_structure_layout_layout_rules_operator(u32, u32, u32) -> u32),
entry!(0x00d4_9420,hkserializeutil_conversion::forwarding_packfile_listerer_add_data_object_callback(Ptr<ForwardingPackfileListerer>, u32, u32) -> u32),
entry!(0x00d5_e9b0,hksolverallocator_geometry::hk_solver_allocator_buf_alloc(Ptr, u32) -> u32),
entry!(0x00d5_eb10,hksolverallocator_computation::hk_solver_allocator_buf_free(Ptr, u32, u32)),
entry!(0x00d5_ecc0,hksolverallocator_callback::allocator(Ptr, u32, i32, i32, u32, i32)),
entry!(0x00d6_0c10,hkserverprocesshandler_sdk::hk_server_process_handler_consume_command(u32, u8)),
entry!(0x00d6_0ca0,hkserverprocesshandler_object::hk_server_process_handler_register_process(u32, u32, u32) -> u32),
entry!(0x00d6_0d40,hkserverprocesshandler_dispatch::finds_the_index_of_a_process_by_id(u32, u32) -> i32),
entry!(0x00d6_0d80,hkserverprocesshandler_sdk::registers_every_known_process_name_with_its_index(u32) -> u32),
entry!(0x00d6_0dd0,hkserverprocesshandler_object::steps_the_processes_last_first_then_consumes_commands(u32, f32)),
entry!(0x00d6_0e20,hkserverprocesshandler_service::removes_the_process_by_swapping_in_the_last(u32, u32) -> u32),
entry!(0x00d6_0e80,hkserverprocesshandler_service::adds_a_new_process_and_registers_it(u32, u32) -> u32),
entry!(0x00d6_0f30,hkserverprocesshandler_object::hk_server_process_handler_constructor(u32, u32, u32, u32) -> u32),
entry!(0x00d6_10e0,hkserverprocesshandler_link::hk_server_process_handler_destructor(u32)),
entry!(0x00da_2b50,hkstacktracer_dispatch::hk_stack_tracer_call_tree_get_call_stack(Ptr, i32, u32, i32) -> i32),
entry!(0x00da_2bd0,hkstacktracer_geometry::hk_stack_tracer_call_tree_insert_call_stack(Ptr, u32, i32) -> i32),
entry!(0x00db_7ae0,hkstaticclassnameregistry_object::hk_static_class_name_registry_get_class_by_name(Ptr, u32) -> u32),
entry!(0x00db_7b70,hkstaticclassnameregistry_sdk::hk_static_class_name_registry_get_classes(Ptr, u32)),
entry!(0x00dd_bf00,hkstatisticsprocess_dispatch::hk_statistics_process_hk_statistics_process(Ptr, u32) -> Ptr),
entry!(0x00dd_c0b0,hkstatisticsprocess_dispatch::destructor_body_frees_owned_arrays_and_restores_the_base_vtables(Ptr)),
entry!(0x00dd_c1c0,hkstatisticsprocess_object::hk_statistics_process_step(Ptr, f32)),
entry!(0x00dd_c870,hkstatisticsprocess_sweep::hk_monitor_stream_string_map_destructor(Ptr)),
]
}

crate::image! {
    pub struct ForwardingPackfileListerer / ForwardingPackfileListererImage: 0x10 {
        0x0 reserved_0: [u8; 8],
        0x08 forwarded_listener: Ptr = u32,
        0x0c world: Ptr = u32,
    }
}
