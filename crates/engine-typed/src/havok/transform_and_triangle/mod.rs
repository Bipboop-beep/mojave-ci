//! Havok transform and triangle functions in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkptransformagent_agent;
pub mod hkptransformagent_dispatch;
pub mod hkptransformagent_forward;
pub mod hkptransformagent_scene;
pub mod hkptransformcollapseutil_agent;
pub mod hkptransformcollapseutil_scene;
pub mod hkptransformshape_callback;
pub mod hkptransformshape_dispatch;
pub mod hkptransformshape_record;
pub mod hkptriangleshape_contact;
pub mod hkptriangleshape_geometry;
pub mod hkptriangleshape_link;
pub mod hkptriangleshape_record;
pub mod hkptriangleutil_scene;
pub mod hkptrisampledheightfieldbvtreeshape_numeric;
pub mod hkptypedbroadphasedispatcher_dispatch;
pub mod hkptyremarksinfo_agent;
pub mod hkptyremarksinfo_scene;
pub mod hkpvehiclecastbatchingmanager_scene;
pub mod hkpvehicledata_vehicle_motion;
pub mod hkpvehicledefaultaerodynamics_scene;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00ce_b8d0,hkptriangleutil_scene::hkp_triangle_util_is_degenerate(Ptr, Ptr, Ptr, Ptr, f32) -> Ptr),
entry!(0x00cf_5900,hkptransformshape_callback::calc_size_for_spu(Ptr<HkpTransformShape>, u32, i32) -> i32),
entry!(0x00cf_5950,hkptransformshape_dispatch::set_transform_copies_the_matrix_and_sets_the_quaternion(Ptr<HkpTransformShape>, Ptr)),
entry!(0x00cf_5a20,hkptransformshape_record::get_maximum_projection(Ptr<HkpTransformShape>, Ptr) -> f32),
entry!(0x00cf_5b20,hkptransformshape_record::cast_ray_impl(Ptr<HkpTransformShape>, Ptr, Ptr, Ptr) -> Ptr),
entry!(0x00cf_5cc0,hkptransformshape_record::cast_ray_with_collector_impl(Ptr<HkpTransformShape>, Ptr, Ptr, u32)),
entry!(0x00cf_7130,hkptypedbroadphasedispatcher_dispatch::hkp_typed_broad_phase_dispatcher_remove_duplicates(Ptr, Ptr)),
entry!(0x00d2_0050,hkptriangleshape_record::hkp_triangle_shape_get_aabb_impl(Ptr<HkpTriangleShape>, Ptr, f32, Ptr)),
entry!(0x00d2_0110,hkptriangleshape_contact::hkp_triangle_shape_get_collision_spheres_impl(Ptr<HkpTriangleShape>, Ptr) -> Ptr),
entry!(0x00d2_03f0,hkptriangleshape_geometry::hkp_triangle_shape_weld_contact_point_impl(Ptr<HkpTriangleShape>, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> u32),
entry!(0x00d2_0a70,hkptriangleshape_geometry::hkp_triangle_shape_cast_ray_impl(Ptr<HkpTriangleShape>, Ptr, Ptr, Ptr) -> Ptr),
entry!(0x00d2_0e70,hkptriangleshape_link::hkp_triangle_shape_cast_ray_bundle_impl(Ptr<HkpTriangleShape>, Ptr, Ptr, Ptr, Ptr) -> Ptr),
entry!(0x00d2_6e50,hkptrisampledheightfieldbvtreeshape_numeric::query_aabb(Ptr<HkpTriSampledHeightFieldBvTreeShape>, Ptr, Ptr)),
entry!(0x00d4_2a70,hkptransformagent_forward::creation_makes_the_child_agent_and_fills_the_header_1(Ptr, Ptr, Ptr, u32) -> Ptr),
entry!(0x00d4_2b50,hkptransformagent_agent::hkp_transform_agent_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d4_2d60,hkptransformagent_agent::static_linear_cast_passes_both_collectors(Ptr, Ptr, Ptr, u32, u32)),
entry!(0x00d4_2de0,hkptransformagent_forward::hkp_transform_agent_get_closest_points(Ptr, Ptr, Ptr, Ptr, u32)),
entry!(0x00d4_2e50,hkptransformagent_forward::static_queries_pick_the_table_word_by_the_types_2(Ptr, Ptr, Ptr, u32)),
entry!(0x00d4_2ed0,hkptransformagent_forward::hkp_transform_agent_get_penetrations(Ptr, Ptr, Ptr, Ptr, u32)),
entry!(0x00d4_2f40,hkptransformagent_forward::static_queries_pick_the_table_word_by_the_types_1(Ptr, Ptr, Ptr, u32)),
entry!(0x00d4_2fc0,hkptransformagent_agent::hkp_transform_agent_update_shape_collection_filter(Ptr, Ptr, Ptr, u32, u32)),
entry!(0x00d4_3030,hkptransformagent_forward::creation_makes_the_child_agent_and_fills_the_header_2(Ptr, Ptr, Ptr, u32) -> Ptr),
entry!(0x00d4_3120,hkptransformagent_scene::registration_hands_the_dispatcher_both_entries(Ptr)),
entry!(0x00d4_31b0,hkptransformagent_dispatch::hkp_motion_state_copy_constructor(Ptr, Ptr) -> Ptr),
entry!(0x00d7_3590,hkptransformcollapseutil_scene::transform_transform_shape(Ptr, Ptr) -> u32),
entry!(0x00d7_37d0,hkptransformcollapseutil_agent::collect_child_shapes(Ptr, Ptr)),
entry!(0x00d7_38f0,hkptransformcollapseutil_agent::shared_shapes_add_shape(Ptr, Ptr) -> u32),
entry!(0x00d7_39f0,hkptransformcollapseutil_agent::collapse_transform_shape(Ptr, Ptr, Ptr, Ptr) -> u32),
entry!(0x00d7_4480,hkptransformcollapseutil_agent::collapse_shapes_recursively(Ptr, Ptr, Ptr, Ptr) -> u32),
entry!(0x00d7_4850,hkptransformcollapseutil_agent::collapse_holders(Ptr, Ptr, Ptr) -> u32),
entry!(0x00d7_48d0,hkptransformcollapseutil_scene::collapse_holder(Ptr, Ptr, Ptr) -> u32),
entry!(0x00d7_4980,hkptransformcollapseutil_agent::shared_shapes_get_use_count(Ptr, Ptr) -> u32),
entry!(0x00d7_49c0,hkptransformcollapseutil_agent::shared_shapes_set_replacement(Ptr, Ptr, Ptr) -> u32),
entry!(0x00d7_4aa0,hkptransformcollapseutil_agent::shared_shapes_clear(Ptr)),
entry!(0x00d7_4b20,hkptransformcollapseutil_agent::shared_shapes_build(Ptr, Ptr) -> Ptr),
entry!(0x00e3_9ab0,hkpvehicledata_vehicle_motion::hkp_vehicle_data_init(Ptr, u32, u32)),
entry!(0x00e3_9e60,hkptyremarksinfo_scene::point_lookup_wraps_round_the_ring(Ptr<HkpTyremarksWheel>, i32) -> Ptr),
entry!(0x00e3_9e90,hkptyremarksinfo_scene::get_wheel_tyremarks_strips(Ptr<HkpTyremarksInfo>, u32, i32, Ptr)),
entry!(0x00e3_9ee0,hkptyremarksinfo_scene::calc_content_statistics(Ptr<HkpTyremarksInfo>, Ptr, u32)),
entry!(0x00e3_9f50,hkptyremarksinfo_scene::adding_a_point_stores_it_and_advances_the_ring(Ptr<HkpTyremarksWheel>, Ptr)),
entry!(0x00e3_9fd0,hkptyremarksinfo_agent::update_tyremarks_info(Ptr<HkpTyremarksInfo>, f32, Ptr)),
entry!(0x00e4_2910,hkpvehiclecastbatchingmanager_scene::update_before_collision_detection(Ptr<HkpVehicleCastBatchingManager>)),
entry!(0x00e4_42e0,hkpvehicledefaultaerodynamics_scene::calc_aerodynamic_lift(Ptr<HkpVehicleDefaultAerodynamics>, f32) -> f32),
entry!(0x00e4_4340,hkpvehicledefaultaerodynamics_scene::calc_aerodynamic_drag(Ptr<HkpVehicleDefaultAerodynamics>, f32) -> f32),
entry!(0x00e4_4370,hkpvehicledefaultaerodynamics_scene::calc_aerodynamics(Ptr<HkpVehicleDefaultAerodynamics>, u32, Ptr, Ptr)),
]
}

crate::image! {
    pub struct HkpTransformShape / HkpTransformShapeImage: 0x70 {
        0x0 reserved_0: [u8; 20],
        0x14 m_childShape: Ptr = u32,
        0x18 reserved_18: [u8; 88],
    }
}

crate::image! {
    pub struct HkpTriangleShape / HkpTriangleShapeImage: 0x60 {
        0x00 vtable: u32,
        0x4 reserved_4: [u8; 12],
        0x10 m_radius: f32,
        0x14 m_weldingInfo: u16,
        0x16 m_weldingType: u8,
        0x17 m_isExtruded: u8,
        0x18 reserved_18: [u8; 72],
    }
}

crate::image! {
    pub struct HkpTyremarksInfo / HkpTyremarksInfoImage: 0x18 {
        0x0 reserved_0: [u8; 8],
        0x08 m_min_tyremark_energy: f32,
        0x0c m_max_tyremark_energy: f32,
        0x10 m_tyremarks_wheel: Ptr = u32,
        0x14 m_tyremarks_wheel_size: i32,
    }
}

crate::image! {
    pub struct HkpTyremarksWheel / HkpTyremarksWheelImage: 0x1c {
        0x0 reserved_0: [u8; 8],
        0x08 m_current_position: i32,
        0x0c m_num_points: i32,
        0x10 m_tyremark_points: Ptr = u32,
        0x14 m_tyremark_points_size: u32,
        0x18 m_tyremark_points_capacity: u32,
    }
}

crate::image! {
    pub struct HkpTriSampledHeightFieldBvTreeShape / HkpTriSampledHeightFieldBvTreeShapeImage: 0x30 {
        0x0 reserved_0: [u8; 24],
        0x18 m_child_shape: Ptr = u32,
        0x1c m_child_size: u32,
        0x20 m_want_aabb_rejection_test: u8,
        0x21 reserved_21: [u8; 15],
    }
}

crate::image! {
    pub struct HkpVehicleCastBatchingManager / HkpVehicleCastBatchingManagerImage: 0x18 {
        0x0 reserved_0: [u8; 8],
        0x08 m_registered_vehicles: Ptr = u32,
        0x0c m_registered_vehicles_size: i32,
        0x10 reserved_10: [u8; 4],
        0x14 m_total_num_wheels: u16,
        0x16 reserved_16: [u8; 2],
    }
}

crate::image! {
    pub struct HkpVehicleDefaultAerodynamics / HkpVehicleDefaultAerodynamicsImage: 0x30 {
        0x0 reserved_0: [u8; 8],
        0x08 m_air_density: f32,
        0x0c m_frontal_area: f32,
        0x10 m_drag_coefficient: f32,
        0x14 m_lift_coefficient: f32,
        0x18 reserved_18: [u8; 24],
    }
}
