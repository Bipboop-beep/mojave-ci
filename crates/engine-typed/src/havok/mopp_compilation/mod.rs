//! Havok mopp compilation in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkpmoppcodegenerator_object;
pub mod hkpmoppcompiler_link;
pub mod hkpmoppdefaultsplitter_dispatch;
pub mod hkpmoppdefaultsplitter_link;
pub mod hkpmoppdefaultsplitter_sdk;
pub mod hkpmoppearlyexitobbvirtualmachine_callback;
pub mod hkpmoppearlyexitobbvirtualmachine_scene;
pub mod hkpmoppearlyexitobbvirtualmachine_tree_queries;
pub mod hkpmoppkdopgeometriesvirtualmachine_geometry;
pub mod hkpmopplongrayvirtualmachine_sdk;
pub mod hkpmopplongrayvirtualmachine_tree_queries;
pub mod hkpmoppmodifyvirtualmachine_scene;
pub mod hkpmoppobbvirtualmachine_link;
pub mod hkpmoppobbvirtualmachine_tree_queries;
pub mod hkpmoppraybundlevirtualmachine_bundle_walk;
pub mod hkpmoppraybundlevirtualmachine_query;
pub mod hkpmoppraybundlevirtualmachine_sdk;
pub mod hkpmoppraybundlevirtualmachine_state;
pub mod hkpmoppraybundlevirtualmachine_sweep;
pub mod hkpmoppraybundlevirtualmachine_vector;
pub mod hkpmoppshapemediator_shape_bounds;
pub mod hkpmoppspherevirtualmachine_scene;
pub mod hkpmotion_callback;
pub mod hkpmotion_object;
pub mod hkpmotion_sdk;
pub mod hkpmotoraction_callback;
pub mod hkpmotoraction_object;
pub mod hkpmotorbuildjacobian_sdk;
pub mod hkpmotorbuildjacobian_vector;
pub mod hkpmountedballgun_geometry;
pub mod hkpmousepickingviewer_dispatch;
pub mod hkpmousespringaction_collection;
pub mod hkpmousespringaction_group;
pub mod hkpmousespringaction_numeric;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00c8_6330,hkpmotion_object::hkp_motion_set_mass(Ptr, f32)),
entry!(0x00c8_6430,hkpmotion_sdk::hkp_motion_get_mass(Ptr) -> f32),
entry!(0x00c8_64f0,hkpmotion_sdk::hkp_motion_apply_linear_impulse(Ptr, Ptr)),
entry!(0x00c8_6530,hkpmotion_callback::construct(Ptr, Ptr, u32, u8) -> Ptr),
entry!(0x00cb_b1e0,hkpmousespringaction_numeric::hkp_mouse_spring_action_apply_action(Ptr, Ptr)),
entry!(0x00cb_b560,hkpmousespringaction_collection::hkp_mouse_spring_action_hkp_mouse_spring_action_ov2(Ptr, Ptr, Ptr, u32, u32, u32, u32, u32) -> Ptr),
entry!(0x00cb_b790,hkpmousespringaction_group::hkp_mouse_spring_action_clone(Ptr, Ptr, Ptr) -> u32),
entry!(0x00d4_d720,hkpmotoraction_callback::hkp_motor_action_hkp_motor_action(Ptr, u32, Ptr, u32, u32) -> Ptr),
entry!(0x00d4_d860,hkpmotoraction_object::hkp_motor_action_apply_action(Ptr, Ptr)),
entry!(0x00d6_6d00,hkpmousepickingviewer_dispatch::hkp_mouse_picking_viewer_pick_object(Ptr, Ptr, u32, u32, Ptr) -> Ptr),
entry!(0x00dc_fff0,hkpmotorbuildjacobian_sdk::hk_calc_motor_data(Ptr, Ptr, Ptr)),
entry!(0x00dd_0260,hkpmotorbuildjacobian_vector::hk1d_linear_velocity_motor_begin_jacobian(Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00dd_03c0,hkpmotorbuildjacobian_sdk::hk1d_linear_velocity_motor_commit_jacobian(Ptr, Ptr, Ptr, Ptr)),
entry!(0x00dd_1400,hkpmoppobbvirtualmachine_tree_queries::hkp_mopp_obb_virtual_machine_query_aabb_on_tree(Ptr, Ptr, Ptr, i32)),
entry!(0x00dd_1bf0,hkpmoppobbvirtualmachine_link::hkp_mopp_obb_virtual_machine_query_obb(Ptr, Ptr, Ptr, Ptr, f32, Ptr)),
entry!(0x00dd_1f30,hkpmopplongrayvirtualmachine_tree_queries::hkp_mopp_long_ray_virtual_machine_query_ray_on_tree(Ptr, Ptr, u32, Ptr, u32)),
entry!(0x00dd_2df0,hkpmopplongrayvirtualmachine_sdk::long_ray_query_fills_the_machine_and_reports_the_hit(Ptr, Ptr, u32, Ptr, Ptr, u32) -> Ptr),
entry!(0x00dd_2fd0,hkpmoppraybundlevirtualmachine_vector::reciprocal_pair_gives_the_fractions(u32, u32, u32, u32)),
entry!(0x00dd_3120,hkpmoppraybundlevirtualmachine_query::ascending_count_needs_half_of_the_active_rays(u32, u32, u32) -> u32),
entry!(0x00dd_3210,hkpmoppraybundlevirtualmachine_bundle_walk::query_ray_on_tree(Ptr<HkpMoppRayBundleVirtualMachine>, u32, u32, u32, u32)),
entry!(0x00dd_4870,hkpmoppraybundlevirtualmachine_sweep::query_ray_bundle(Ptr<HkpMoppRayBundleVirtualMachine>, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr),
entry!(0x00dd_4a50,hkpmoppraybundlevirtualmachine_sdk::copies_of_the_state_and_the_block(u32, u32)),
entry!(0x00dd_4a90,hkpmoppraybundlevirtualmachine_state::copies_of_the_state_and_the_block(u32, u32)),
entry!(0x00dd_4bb0,hkpmoppcompiler_link::the_command_word_reads_and_writes_big_endian_at_one_to_four(Ptr) -> u32),
entry!(0x00dd_4cb0,hkpmoppcompiler_link::hkp_mopp_compiler_compile(Ptr, Ptr, u32, i32) -> Ptr),
entry!(0x00dd_52d0,hkpmoppshapemediator_shape_bounds::hkp_mopp_shape_mediator_project_primitives(Ptr, Ptr, u32, Ptr, i32, Ptr, Ptr)),
entry!(0x00dd_5440,hkpmoppshapemediator_shape_bounds::hkp_mopp_shape_mediator_find_extents(Ptr, Ptr, u32, Ptr, i32, Ptr, Ptr)),
entry!(0x00e0_64f0,hkpmoppcodegenerator_object::hkp_mopp_code_generator_compile_code(Ptr) -> Ptr),
entry!(0x00e0_9670,hkpmoppdefaultsplitter_dispatch::inserting_keeps_the_queue_in_descending_key_order(Ptr, Ptr)),
entry!(0x00e0_97a0,hkpmoppdefaultsplitter_dispatch::taking_off_removes_the_nodes_below_the_key_from_the_end(Ptr, f32)),
entry!(0x00e0_98b0,hkpmoppdefaultsplitter_dispatch::properties_give_the_ranges_of_the_keys_and_of_each_property(Ptr, Ptr, Ptr)),
entry!(0x00e0_9970,hkpmoppdefaultsplitter_dispatch::without_a_node_the_axes_are_in_order_and_the_values_zero(Ptr, Ptr, Ptr, Ptr)),
entry!(0x00e0_9be0,hkpmoppdefaultsplitter_link::a_cut_is_found_between_two_separate_primitives(Ptr, Ptr, Ptr, Ptr, Ptr, u32)),
entry!(0x00e0_a070,hkpmoppdefaultsplitter_sdk::hkp_mopp_default_splitter_release_node(Ptr, Ptr)),
entry!(0x00e0_a0b0,hkpmoppdefaultsplitter_link::splitting_keeps_the_records_in_place_when_they_are_in_their_halves(Ptr, Ptr, Ptr, u32, Ptr, Ptr)),
entry!(0x00e0_a270,hkpmoppdefaultsplitter_link::a_single_primitive_becomes_a_leaf_of_its_parent(Ptr, u32, Ptr, u32, u32) -> Ptr),
entry!(0x00e0_a550,hkpmoppdefaultsplitter_link::hkp_mopp_default_splitter_build_tree(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr),
entry!(0x00e0_a6c0,hkpmoppdefaultsplitter_dispatch::the_size_cost_is_the_fourth_power_of_the_scaled_distance(Ptr, Ptr) -> f32),
entry!(0x00e0_a750,hkpmoppdefaultsplitter_link::the_side_costs_are_zero_on_their_own_side_of_the_middle(Ptr, Ptr) -> f32),
entry!(0x00e0_a850,hkpmoppdefaultsplitter_link::the_side_costs_are_zero_on_their_own_side_of_the_middle_ov2(Ptr, Ptr) -> f32),
entry!(0x00e0_a950,hkpmoppdefaultsplitter_link::case_0_rotates_four_records(Ptr, u32, Ptr, u32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00e0_acb0,hkpmoppdefaultsplitter_link::balancing_does_nothing_without_a_tail_and_otherwise_projects_the_widest_other_axis(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00e4_51b0,hkpmountedballgun_geometry::hkp_mounted_ball_gun_fire_gun(Ptr, u32, Ptr)),
entry!(0x00e6_3f10,hkpmoppearlyexitobbvirtualmachine_tree_queries::stop_at_first_leaf(Ptr, Ptr, Ptr)),
entry!(0x00e6_45b0,hkpmoppearlyexitobbvirtualmachine_callback::generate(Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00e6_47e0,hkpmoppearlyexitobbvirtualmachine_scene::the_obb_query_answers_its_result_pointer(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr),
entry!(0x00e6_4870,hkpmoppspherevirtualmachine_scene::hkp_mopp_sphere_virtual_machine_query_sphere_on_tree(Ptr, Ptr, Ptr)),
entry!(0x00e6_5080,hkpmoppkdopgeometriesvirtualmachine_geometry::hkp_mopp_k_dop_geometries_virtual_machine_add_hit(Ptr, u32, u32)),
entry!(0x00e6_5140,hkpmoppkdopgeometriesvirtualmachine_geometry::hkp_mopp_k_dop_geometries_virtual_machine_query_mopp_k_dop_geometries_recurse(Ptr, Ptr, Ptr)),
entry!(0x00e6_6950,hkpmoppmodifyvirtualmachine_scene::hkp_mopp_modify_virtual_machine_query_modication_points_recursive(Ptr, Ptr, Ptr, Ptr, i32) -> Ptr),
entry!(0x00e6_7230,hkpmoppmodifyvirtualmachine_scene::hkp_mopp_modify_virtual_machine_query_aabb(Ptr, Ptr, Ptr, Ptr)),
]
}

crate::image! {
    pub struct HkpMoppRayBundleVirtualMachine / HkpMoppRayBundleVirtualMachineImage: 0xe0 {
        0x0 reserved_0: [u8; 16],
        0x10 m_info: Ptr = u32,
        0x14 reserved_14: [u8; 28],
        0x30 m_rays: Ptr = u32,
        0x34 reserved_34: [u8; 140],
        0xc0 m_output: Ptr = u32,
        0xc4 reserved_c4: [u8; 8],
        0xcc m_container: Ptr = u32,
        0xd0 m_chunkMask: u32,
        0xd4 reserved_d4: [u8; 12],
    }
}

fn quiet_bits(bits: u32) -> u32 {
    if f32::from_bits(bits).is_nan() {
        bits | 0x0040_0000
    } else {
        bits
    }
}

fn quiet(value: f32) -> f32 {
    f32::from_bits(quiet_bits(value.to_bits()))
}
