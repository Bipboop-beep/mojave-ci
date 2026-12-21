//! Havok path and plane constraints in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkppointtopathconstraintdata_callback;
pub mod hkppointtopathconstraintdata_vector;
pub mod hkppointtopathdrawer_path_display;
pub mod hkppointtoplaneconstraintdata_link;
pub mod hkppoweredchaindata_conversion;
pub mod hkppoweredchaindata_dispatch;
pub mod hkppredgskagent3_conversion;
pub mod hkppredgskagent3_group;
pub mod hkppredgskcylinderagent3_callback;
pub mod hkppredgskcylinderagent3_object;
pub mod hkppredgskcylinderagent3_predictive_contacts;
pub mod hkppredgskfagent_predictive_contacts;
pub mod hkpprimitivedrawer_link;
pub mod hkpprismaticconstraintdata_callback;
pub mod hkpprismaticconstraintdata_contact;
pub mod hkpprismaticconstraintdata_geometry;
pub mod hkpprojectilegun_link;
pub mod hkpprojectilegun_query;
pub mod hkppulleyconstraintdata_geometry;
pub mod scalar_havok;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00d4_0a10,hkppredgskcylinderagent3_object::replace_cylinders_with_capsules_in_cd_bodies(Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d4_0be0,hkppredgskcylinderagent3_callback::separating_distance_using_capsule_representations(Ptr, Ptr, Ptr) -> f32),
entry!(0x00d4_0d80,hkppredgskcylinderagent3_predictive_contacts::pred_gsk_cylinder_agent3_process(Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr),
entry!(0x00d4_18d0,hkppredgskagent3_group::hkp_pred_gsk_agent3_create(Ptr, Ptr, Ptr) -> u32),
entry!(0x00d4_1930,hkppredgskagent3_conversion::hkp_pred_gsk_agent3_sep_normal(Ptr, u32, Ptr, Ptr)),
entry!(0x00d4_2020,hkppredgskfagent_predictive_contacts::pred_gskf_agent_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d4_f8f0,hkpprismaticconstraintdata_geometry::world_space_setup_builds_a_basis_from_the_axis(Ptr, u32, u32, u32, u32)),
entry!(0x00d4_fba0,hkpprismaticconstraintdata_contact::prismatic_set_in_body_space(Ptr, u32, u32, u32, u32, u32, u32)),
entry!(0x00d4_fdd0,hkpprismaticconstraintdata_callback::prismatic_is_valid(Ptr, u32) -> u32),
entry!(0x00d8_4780,scalar_havok::point_to_plane_get_runtime_info(Ptr, u8, Ptr)),
entry!(0x00d8_47c0,hkppointtoplaneconstraintdata_link::world_space_variant_transforms_the_pivot_twice_and_rotates_the_normal(Ptr, u32, u32, u32, u32) -> u32),
entry!(0x00de_7020,hkppointtopathdrawer_path_display::hkp_point_to_path_drawer_draw_constraint(Ptr, u32, u32, u32, u32)),
entry!(0x00de_e870,hkppointtopathconstraintdata_vector::point_to_path_set_in_world_space(Ptr, u32, u32, u32, u32, u32)),
entry!(0x00de_ea00,hkppointtopathconstraintdata_vector::the_body_space_setter_stores_the_path_and_the_pivots(Ptr, u32, u32, u32)),
entry!(0x00de_ea90,hkppointtopathconstraintdata_callback::point_to_path_build_jacobian(Ptr, u32, u32)),
entry!(0x00de_ef60,scalar_havok::pulley_get_runtime_info(Ptr, u8, Ptr)),
entry!(0x00de_ef90,hkppulleyconstraintdata_geometry::pulley_is_valid(Ptr, u32) -> u32),
entry!(0x00e1_0a20,hkpprimitivedrawer_link::hkp_primitive_drawer_draw_semi_circle(Ptr, Ptr, Ptr, Ptr, f32, f32, f32, i32, u32, u32, u32)),
entry!(0x00e1_0bf0,hkpprimitivedrawer_link::crosshair_draws_a_line_along_each_row(Ptr, Ptr, Ptr, f32, u32, u32, u32)),
entry!(0x00e1_0d50,hkpprimitivedrawer_link::hkp_primitive_drawer_display_arrow(Ptr, Ptr, Ptr, Ptr, u32, f32, u32, u32)),
entry!(0x00e1_0f60,hkpprimitivedrawer_link::hkp_primitive_drawer_display_cone(Ptr, f32, Ptr, Ptr, Ptr, i32, u32, f32, u32, u32)),
entry!(0x00e1_1180,hkpprimitivedrawer_link::hkp_primitive_drawer_display_plane(Ptr, Ptr, Ptr, Ptr, u32, f32, u32, u32)),
entry!(0x00e3_b680,hkppoweredchaindata_dispatch::quaternion_difference_flips_when_the_dot_product_is_negative(u32, u32, u32)),
entry!(0x00e3_b960,hkppoweredchaindata_dispatch::flag_constructor_initialises_the_atom_twice_only_when_the_flag_is_set(Ptr, u32) -> Ptr),
entry!(0x00e3_b9a0,hkppoweredchaindata_dispatch::destructor_releases_every_motor_and_frees_the_array(Ptr)),
entry!(0x00e3_ba40,hkppoweredchaindata_conversion::powered_chain_build_jacobian(Ptr, u32, u32)),
entry!(0x00e4_4990,hkpprojectilegun_link::hkp_gun_projectile_fly_true(Ptr, f32, f32)),
entry!(0x00e4_4bc0,hkpprojectilegun_query::hkp_projectile_gun_fire_gun(Ptr, u32, u32)),
entry!(0x00e4_4be0,hkpprojectilegun_query::hkp_projectile_gun_step_gun(Ptr, f32, u32, u32, u32, u32, u32)),
entry!(0x00e4_4ef0,hkpprojectilegun_link::finished_projectiles_are_released_by_moving_the_last_into_their_place(Ptr)),
]
}
