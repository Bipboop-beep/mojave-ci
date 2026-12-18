//! Havok scene attributes functions in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkversionutil_link;
pub mod hkversionutil_service;
pub mod hkversionutil_sweep;
pub mod hkversionutil_vertex_match;
pub mod hkvisualdebugger_agent;
pub mod hkvisualdebugger_dispatch;
pub mod hkvisualdebugger_link;
pub mod hkvisualdebugger_sdk;
pub mod hkvisualdebugger_service;
pub mod hkxattributegroup_link;
pub mod hkxattributegroup_service;
pub mod hkxattributeholder_dispatch;
pub mod hkxattributeholder_link;
pub mod hkxattributeholder_sdk;
pub mod hkxattributeholder_service;
pub mod hkxenvironment_dispatch;
pub mod hkxenvironment_service;
pub mod hkxmaterial_dispatch;
pub mod hkxmaterialshaderset_dispatch;
pub mod hkxmesh_dispatch;
pub mod hkxmeshsection_agent;
pub mod hkxmeshsectionclass_dispatch;
pub mod hkxnode_dispatch;
pub mod hkxnodeselectionsetclass_dispatch;
pub mod hkxscene_dispatch;
pub mod hkxvertexbuffer_dispatch;
pub mod hkxvertexbuffer_link;
pub mod hkxvertexbuffer_query;
pub mod hkxvertexbuffer_service;
pub mod hkxvertexdescription_vertex_match;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00cd_0d00,
            hkvisualdebugger_agent::hk_visual_debugger_serve(Ptr, u32)
        ),
        entry!(
            0x00cd_0e60,
            hkvisualdebugger_dispatch::hk_visual_debugger_delete_client(Ptr, u32)
        ),
        entry!(
            0x00cd_0ec0,
            hkvisualdebugger_agent::hk_visual_debugger_step(Ptr, f32)
        ),
        entry!(
            0x00cd_10a0,
            hkvisualdebugger_sdk::the_key_removal_calls_the_listeners_only_when_it_found_the_key(
                Ptr, u32
            )
        ),
        entry!(
            0x00cd_1140,
            hkvisualdebugger_sdk::the_listener_removal_takes_the_function_and_its_user_word(
                Ptr, u32
            )
        ),
        entry!(
            0x00cd_11a0,
            hkvisualdebugger_agent::hk_visual_debugger_shutdown(Ptr)
        ),
        entry!(
            0x00cd_12b0,
            hkvisualdebugger_service::the_sweep_deletes_the_clients_whose_first_word_is_null(Ptr)
        ),
        entry!(
            0x00cd_1330,
            hkvisualdebugger_sdk::a_registration_is_stored_and_announced_to_the_listeners(
                Ptr, u32, u32, u32, u32
            )
        ),
        entry!(
            0x00cd_1440,
            hkvisualdebugger_service::hk_visual_debugger_create_client(Ptr, u32, u32, u32)
        ),
        entry!(
            0x00cd_1520,
            hkvisualdebugger_agent::hk_visual_debugger_poll_for_new_clients(Ptr)
        ),
        entry!(0x00cd_1780,hkvisualdebugger_agent::hk_visual_debugger_hk_visual_debugger(Ptr, Ptr, u32) -> Ptr),
        entry!(
            0x00cd_1970,
            hkvisualdebugger_link::hk_visual_debugger_destructor(Ptr)
        ),
        entry!(0x00dc_1100,hkversionutil_vertex_match::packfile_object_copier_are_members_compatible(Ptr, Ptr, Ptr) -> u32),
        entry!(
            0x00dc_1230,
            hkversionutil_sweep::the_map_starts_as_zero_zero_minus_one(Ptr, u32)
        ),
        entry!(0x00dc_12c0,hkversionutil_service::copy_some_objects(Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00dc_15a0,hkversionutil_link::hk_version_util_copy_objects(Ptr, Ptr, Ptr) -> u32),
        entry!(
            0x00e0_1d40,
            hkxnodeselectionsetclass_dispatch::hkx_node_selection_set_destructor(Ptr)
        ),
        entry!(
            0x00e0_1f70,
            hkxmeshsectionclass_dispatch::both_arrays_and_both_references_are_released_in_order(
                Ptr
            )
        ),
        entry!(0x00e3_dee0,hkxvertexdescription_vertex_match::hkx_vertex_description_operator_eq(Ptr, Ptr) -> bool),
        entry!(0x00e3_df60,hkxvertexbuffer_dispatch::hkx_vertex_description_get_element_decl(Ptr, u16, i32) -> u32),
        entry!(0x00e3_dfb0,hkxvertexbuffer_query::hkx_vertex_buffer_get_vertex_data_ptr(Ptr, Ptr) -> u32),
        entry!(
            0x00e3_e030,
            hkxvertexbuffer_link::hkx_vertex_buffer_copy_vertex(Ptr, Ptr, i32, i32)
        ),
        entry!(
            0x00e3_e3a0,
            hkxvertexbuffer_service::hkx_vertex_buffer_set_num_vertices(Ptr, i32, Ptr)
        ),
        entry!(0x00e3_e950,hkxattributeholder_sdk::hkx_attribute_holder_hkx_attribute_holder(Ptr, Ptr) -> Ptr),
        entry!(0x00e3_ed80, hkxnode_dispatch::hkx_node_destructor(Ptr)),
        entry!(
            0x00e3_f110,
            hkxmaterial_dispatch::hkx_material_destructor(Ptr)
        ),
        entry!(0x00e3_f230,hkxenvironment_dispatch::hkx_environment_find_variable_by_name(Ptr, u32) -> i32),
        entry!(0x00e3_f3b0,hkxenvironment_service::hkx_environment_set_variable(Ptr, u32, u32) -> u32),
        entry!(0x00e4_a750, hkxscene_dispatch::hkx_scene_destructor(Ptr)),
        entry!(
            0x00e4_ad10,
            hkxmesh_dispatch::the_two_reference_arrays_are_cleared_in_order(Ptr)
        ),
        entry!(
            0x00e4_ae90,
            hkxmaterialshaderset_dispatch::the_references_are_released_and_the_array_given_back(
                Ptr
            )
        ),
        entry!(0x00e5_c490,hkxattributeholder_dispatch::the_name_search_ignores_case_and_the_flag_bit(Ptr, u32) -> i32),
        entry!(0x00e5_c4d0,hkxattributeholder_service::hkx_attribute_holder_find_attribute_variant_by_name(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00e5_c540,hkxattributeholder_link::hkx_attribute_holder_find_attribute_object_by_name(Ptr, u32, u32) -> u32),
        entry!(0x00e5_cb40,hkxattributegroup_service::hkx_attribute_group_get_quaternion_value(Ptr, u32, u8, Ptr) -> u32),
        entry!(0x00e5_cc00,hkxattributegroup_service::hkx_attribute_group_get_matrix_value(Ptr, u32, u8, Ptr) -> u32),
        entry!(0x00e5_cce0,hkxattributegroup_link::hkx_attribute_group_assign(Ptr, Ptr) -> Ptr),
        entry!(
            0x00e6_1480,
            hkxmeshsection_agent::hkx_mesh_section_collect_vertex_positions(Ptr, Ptr)
        ),
        entry!(
            0x00e6_1530,
            hkxmeshsection_agent::hkx_mesh_section_append_geometry(Ptr, Ptr, u32)
        ),
    ]
}
