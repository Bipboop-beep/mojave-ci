//! World casts, motion, curves and hinge constraints in FalloutNV.exe 1.4.0.525.
use crate::havok::box_contacts::HkArrayBase;
use engine_core::prelude::*;
pub mod hkpkdtreeworldlinearcaster_traversal;
pub mod hkpkdtreeworldmanager_numeric;
pub mod hkpkeyframedrigidmotion_scene;
pub mod hkpkeyframedrigidmotion_sdk;
pub mod hkplatformobjectwriter_agent;
pub mod hkplatformobjectwriter_scene;
pub mod hkplimitedhingeconstraintdata_query;
pub mod hkplimitedhingeconstraintdata_scene;
pub mod hkplinearparametriccurve_computation;
pub mod hkplinearparametriccurve_geometry;
pub mod hkplinearparametriccurve_link;
pub mod hkplinearparametriccurve_record;
pub mod hkplinkedcollidable_dispatch;
pub mod scalar_havok;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00cb_8a90,scalar_havok::hkp_limited_hinge_constraint_data_set_body_to_notify(Ptr, u32) -> Ptr),
entry!(0x00cb_8b60,hkplimitedhingeconstraintdata_scene::hkp_limited_hinge_constraint_data_set_in_world_space(Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00cb_8da0,hkplimitedhingeconstraintdata_scene::hkp_limited_hinge_constraint_data_set_in_body_space(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00cb_9020,hkplimitedhingeconstraintdata_query::hkp_limited_hinge_constraint_data_is_valid(Ptr, Ptr) -> Ptr),
entry!(0x00d0_8210,hkplinkedcollidable_dispatch::hkp_linked_collidable_sort_entries(Ptr<HkpLinkedCollidable>)),
entry!(0x00d0_8260,hkplinkedcollidable_dispatch::hkp_linked_collidable_get_collision_entries_sorted(Ptr<HkpLinkedCollidable>, Ptr<HkArrayBase>)),
entry!(0x00d0_a6a0,hkpkdtreeworldmanager_numeric::gather_collidables_from_world(Ptr, Ptr)),
entry!(0x00d0_a810,hkpkdtreeworldmanager_numeric::runs_a_job_on_the_queue_and_waits(Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d0_ac70,hkpkdtreeworldmanager_numeric::update_from_world(Ptr, Ptr, Ptr)),
entry!(0x00d1_dfa0,hkpkeyframedrigidmotion_sdk::hkp_keyframed_rigid_motion_construct(Ptr, Ptr, Ptr) -> Ptr),
entry!(0x00d1_e010,hkpkeyframedrigidmotion_scene::hkp_keyframed_rigid_motion_get_inertia_local(Ptr, Ptr)),
entry!(0x00d1_e030,hkpkeyframedrigidmotion_scene::hkp_keyframed_rigid_motion_get_inertia_world(Ptr, Ptr)),
entry!(0x00d1_e050,hkpkeyframedrigidmotion_scene::hkp_keyframed_rigid_motion_get_inertia_inv_local(Ptr, Ptr)),
entry!(0x00d1_e070,hkpkeyframedrigidmotion_scene::hkp_keyframed_rigid_motion_get_inertia_inv_world(Ptr, Ptr)),
entry!(0x00d9_8430,hkpkdtreeworldlinearcaster_traversal::hkp_kd_tree_world_linear_caster_add_mid_phase_hit(Ptr, Ptr, Ptr) -> Ptr),
entry!(0x00e0_2a80,hkplatformobjectwriter_agent::hk_platform_object_writer_write_object(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32),
entry!(0x00e0_2bb0,hkplatformobjectwriter_scene::hk_platform_object_writer_construct(Ptr, Ptr) -> Ptr),
entry!(0x00e0_2cb0,hkplatformobjectwriter_scene::hk_platform_object_writer_cache_get(Ptr, u32, u32) -> u32),
entry!(0x00e0_2d40,hkplatformobjectwriter_scene::hk_platform_object_writer_cache_destruct(Ptr)),
entry!(0x00e0_2de0,hkplatformobjectwriter_scene::hk_platform_object_writer_cache_construct(Ptr) -> Ptr),
entry!(0x00e4_7440,hkplinearparametriccurve_record::hkp_linear_parametric_curve_get_point(Ptr<HkpLinearParametricCurve>, f32, Ptr)),
entry!(0x00e4_74e0,hkplinearparametriccurve_link::hkp_linear_parametric_curve_get_nearest_point(Ptr<HkpLinearParametricCurve>, f32, Ptr, Ptr) -> f32),
entry!(0x00e4_78d0,hkplinearparametriccurve_geometry::hkp_linear_parametric_curve_get_tangent(Ptr<HkpLinearParametricCurve>, f32, Ptr)),
entry!(0x00e4_7c30,hkplinearparametriccurve_link::hkp_linear_parametric_curve_get_length_from_start(Ptr<HkpLinearParametricCurve>, f32) -> f32),
entry!(0x00e4_7cb0,hkplinearparametriccurve_link::hkp_linear_parametric_curve_get_binormal(Ptr<HkpLinearParametricCurve>, f32, Ptr)),
entry!(0x00e4_7e80,hkplinearparametriccurve_computation::append_point_and_accumulated_distance(Ptr<HkpLinearParametricCurve>, Ptr) -> u32),
entry!(0x00e4_7fa0,hkplinearparametriccurve_record::hkp_linear_parametric_curve_get_points_to_draw(Ptr<HkpLinearParametricCurve>, Ptr<HkArrayBase>)),
entry!(0x00e4_8090,hkplinearparametriccurve_link::hkp_linear_parametric_curve_clone(Ptr<HkpLinearParametricCurve>) -> Ptr<HkpLinearParametricCurve>),
]
}

crate::image! {
    pub struct HkpLinearParametricCurve / HkpLinearParametricCurveImage: 0x40 {
        0x0 reserved_0: [u8; 8],
        0x08 m_smoothingFactor: f32,
        0x0C m_closedLoop: u8,
        0xd reserved_d: [u8; 3],
        0x10 m_dirNotParallelToTangentAlongWholePath: Inline<[f32; 4]> = [u8; 16],
        0x20 m_points: Inline<HkArrayBase> = [u8; 12],
        0x2C m_distance: Inline<HkArrayBase> = [u8; 12],
        0x38 reserved_38: [u8; 8],
    }
}

crate::image! {
    pub struct HkpLinkedCollidable / HkpLinkedCollidableImage: 0x60 {
        0x0 reserved_0: [u8; 16],
        0x10 m_ownerOffset: i8,
        0x11 reserved_11: [u8; 63],
        0x50 m_collisionEntries: Inline<HkArrayBase> = [u8; 12],
        0x5c reserved_5c: [u8; 4],
    }
}
