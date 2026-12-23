//! Havok solver and sphere contact functions in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkpsimulationisland_dispatch;
pub mod hkpsimulationisland_group;
pub mod hkpsimulationisland_record;
pub mod hkpsimulationisland_sdk;
pub mod hkpsimulationislandviewer_dispatch;
pub mod hkpsimulationislandviewer_vector;
pub mod hkpsolver_dispatch;
pub mod hkpsolver_group;
pub mod hkpsolver_link;
pub mod hkpsolver_vector;
pub mod hkpsolvercheck_dispatch;
pub mod hkpsolvergettoivelocities_vector;
pub mod hkpsphereboxagent_dispatch;
pub mod hkpsphereboxagent_service;
pub mod hkpspherecapsuleagent_request;
pub mod hkpspherecapsuleagent_triangle;
pub mod hkpspherecapsuleagent_utility;
pub mod hkpspheremotion_link;
pub mod hkpspheremotion_vector;
pub mod hkpsphereshape_geometry;
pub mod hkpsphereshape_link;
pub mod hkpspheresphereagent_dispatch;
pub mod solver;
pub mod solver_output;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00cd_8220,hkpsphereshape_link::hkp_sphere_shape_cast_ray_bundle_impl(Ptr<HkpSphereShape>, Ptr, Ptr, Ptr, Ptr) -> Ptr),
entry!(0x00cd_85c0,hkpsphereshape_geometry::hkp_sphere_util_cast_ray_util(Ptr, f32, Ptr, Ptr) -> Ptr),
entry!(0x00d0_7130,hkpsimulationisland_group::remove_action_nulls_its_slot_and_flags_the_island(Ptr<HkpSimulationIsland>, Ptr)),
entry!(0x00d0_7180,hkpsimulationisland_record::merge_constraint_info_takes_the_larger_schema_and_adds_the_rest(Ptr<HkpSimulationIsland>, Ptr<HkpSimulationIsland>)),
entry!(0x00d0_71b0,hkpsimulationisland_record::remove_entity_moves_the_last_one_into_its_slot(Ptr<HkpSimulationIsland>, Ptr)),
entry!(0x00d0_7210,hkpsimulationisland_record::hkp_simulation_island_calc_content_statistics(Ptr<HkpSimulationIsland>, Ptr, u32)),
entry!(0x00d0_7420,hkpsimulationisland_record::hkp_simulation_island_internal_add_entity(Ptr<HkpSimulationIsland>, Ptr)),
entry!(0x00d0_74c0,hkpsimulationisland_sdk::pairs_entity_indexes_with_ids_in_the_first_pass(u32, u32) -> bool),
entry!(0x00d0_7830,hkpsimulationisland_dispatch::hkp_simulation_island_hkp_simulation_island(Ptr<HkpSimulationIsland>, Ptr) -> Ptr<HkpSimulationIsland>),
entry!(0x00d1_e1d0,hkpspheremotion_vector::hkp_sphere_motion_get_inertia_local(Ptr, Ptr)),
entry!(0x00d1_e230,hkpspheremotion_vector::hkp_sphere_motion_get_inertia_world(Ptr, Ptr)),
entry!(0x00d1_e290,hkpspheremotion_vector::hkp_sphere_motion_set_inertia_local(Ptr, Ptr)),
entry!(0x00d1_e390,hkpspheremotion_vector::hkp_sphere_motion_get_inertia_inv_local(Ptr, Ptr)),
entry!(0x00d1_e3d0,hkpspheremotion_vector::hkp_sphere_motion_get_inertia_inv_world(Ptr, Ptr)),
entry!(0x00d1_e410,hkpspheremotion_vector::hkp_sphere_motion_apply_point_impulse(Ptr, Ptr, Ptr)),
entry!(0x00d1_e520,hkpspheremotion_vector::hkp_sphere_motion_apply_force_ov2(Ptr, f32, Ptr, Ptr)),
entry!(0x00d1_e560,hkpspheremotion_vector::hkp_sphere_motion_apply_torque(Ptr, f32, Ptr)),
entry!(0x00d1_e5a0,hkpspheremotion_link::hkp_sphere_motion_get_projected_point_velocity(Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d3_c440,hkpsphereboxagent_dispatch::hkp_sphere_box_agent_static_get_penetrations(u32, u32, u32, u32)),
entry!(0x00d3_c5b0,hkpsphereboxagent_dispatch::hkp_sphere_box_agent_process_collision(u32, u32, u32, u32, u32)),
entry!(0x00d3_c910,hkpsphereboxagent_dispatch::sphere_box_closest(u32,u32,u32,u32,u32)),
entry!(0x00d3_cc00,hkpsphereboxagent_dispatch::static_sphere_box_closest(u32,u32,u32,u32)),
entry!(0x00d3_d080,hkpsphereboxagent_service::hkp_symmetric_agent_linear_cast_sphere_box_agent_process_collision(u32, u32, u32, u32, u32)),
entry!(0x00d3_e330,hkpspherecapsuleagent_request::hkp_sphere_capsule_agent_static_get_penetrations(Ptr, Ptr, u32, Ptr)),
entry!(0x00d3_e530,hkpspherecapsuleagent_triangle::sphere_capsule_contact(Ptr, Ptr, Ptr, Ptr) -> u32),
entry!(0x00d3_e850,hkpspherecapsuleagent_request::hkp_sphere_capsule_agent_get_closest_points(Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d3_ebe0,hkpspherecapsuleagent_request::check_closest_points(Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d3_ef70,hkpspherecapsuleagent_utility::registration_adds_the_symmetric_then_the_direct_entry(Ptr)),
entry!(0x00d3_f080,hkpspherecapsuleagent_request::hkp_sphere_capsule_agent_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d3_f6a0,hkpspheresphereagent_dispatch::static_penetration(Ptr,Ptr,u32,Ptr)),
entry!(0x00d3_f780,hkpspheresphereagent_dispatch::process_contact_pair(Ptr,Ptr,Ptr,Ptr,Ptr)),
entry!(0x00d3_f980,hkpspheresphereagent_dispatch::closest_pair(Ptr,Ptr,Ptr,Ptr,Ptr)),
entry!(0x00d3_fb20,hkpspheresphereagent_dispatch::static_closest_pair(Ptr,Ptr,Ptr,Ptr)),
entry!(0x00d6_4ae0,hkpsimulationislandviewer_dispatch::destructor_detaches_listeners_and_frees_the_box_arrays(Ptr)),
entry!(0x00d6_4c00,hkpsimulationislandviewer_vector::hkp_simulation_island_viewer_post_simulation_callback(Ptr, u32)),
entry!(0x00d8_92f0,hkpsolver_group::body_integration_follows_the_damping_byte(Ptr, Ptr, Ptr, Ptr, u8)),
entry!(0x00d8_93a0,hkpsolver_dispatch::hk_solver_solve_stiff_spring_chain(u32, u32, u32, u32, u32)),
entry!(0x00d8_9690,hkpsolver_link::hk_solver_solve_ball_and_socket_chain(u32, u32, u32, u32, u32)),
entry!(0x00d8_9ed0,hkpsolver_vector::solver_elements_are_cleared_by_type(u32, u32, u32)),
entry!(0x00d8_9f80,hkpsolver_link::solver_integration_limits_and_advances_each_element_type(u32, i32, u32, u32, u32) -> u32),
entry!(0x00d8_a3a0,hkpsolver_link::hk_solver_solve_powered_chain(u32, u32, u32, u32, u32)),
entry!(0x00d8_aac0,solver::solve_step_jacobians(u32, u32, u32, u32)),
entry!(0x00d8_fb70,solver::solve_by_steps(u32, u32, u32, u32, u32, u32) -> u32),
entry!(0x00d9_f6f0,hkpsolvergettoivelocities_vector::hk_solve_get_toi_violating_constraint_velocity(u32, u32, u32, i32, u32) -> u32),
entry!(0x00de_f570,solver_output::export_rows(u32, u32, u32, u32) ),
entry!(0x00df_22f0,hkpsolvercheck_dispatch::hkp_process_flying_colors(Ptr) -> u32),
]
}

crate::image! {
    pub struct HkpSimulationIsland / HkpSimulationIslandImage: 0x6c {
        0x00 vtable: u32,
        0x04 m_memSizeAndFlags: u16,
        0x06 m_referenceCount: i16,
        0x08 m_maxSizeOfSchema: i32,
        0x0C m_sizeOfSchemas: i32,
        0x10 m_numSolverResults: i32,
        0x14 m_numSolverElemTemps: i32,
        0x18 m_world: Ptr = u32,
        0x1C m_numConstraints: i32,
        0x20 m_storageIndex: u16,
        0x22 m_dirtyListIndex: u16,
        0x24 m_splitCheckFrameCounter: u8,
        0x25 flags: u8,
        0x26 flags2: u8,
        0x27 reserved_27: [u8; 1],
        0x28 m_threadId: u32,
        0x2C m_markCount: u16,
        0x2e reserved_2e: [u8; 2],
        0x30 m_timeSinceLastHighFrequencyCheck: f32,
        0x34 m_timeSinceLastLowFrequencyCheck: f32,
        0x38 m_actions: Ptr = u32,
        0x3C m_actionsSize: i32,
        0x40 m_actionsCapacity: u32,
        0x44 m_timeOfDeactivation: f32,
        0x48 m_entities: Ptr = u32,
        0x4C m_entitiesSize: i32,
        0x50 m_entitiesCapacity: u32,
        0x54 reserved_54: [u8; 4],
        0x58 m_bytesUsedInLastSector: u32,
        0x5C m_sectors: Ptr = u32,
        0x60 m_sectorsSize: i32,
        0x64 m_sectorsCapacity: u32,
        0x68 reserved_68: [u8; 4],
    }
}

crate::image! {
    pub struct HkpSphereShape / HkpSphereShapeImage: 0x20 {
        0x00 vtable: u32,
        0x4 reserved_4: [u8; 12],
        0x10 m_radius: f32,
        0x14 reserved_14: [u8; 12],
    }
}
