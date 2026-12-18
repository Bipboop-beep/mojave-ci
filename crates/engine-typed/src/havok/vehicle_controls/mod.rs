//! Havok vehicle controls functions in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkpvehicledefaultanalogdriverinput_geometry;
pub mod hkpvehicledefaultanalogdriverinput_scene;
pub mod hkpvehicledefaultbrake_vehicle_motion;
pub mod hkpvehicledefaultengine_numeric;
pub mod hkpvehicledefaultsteering_scene;
pub mod hkpvehicledefaultsuspension_scene;
pub mod hkpvehicledefaulttransmission_scene;
pub mod hkpvehicledefaultvelocitydamper_scene;
pub mod hkpvehiclefrictionsolver_scene;
pub mod hkpvehiclelinearcastbatchingmanager_agent;
pub mod hkpvehiclelinearcastbatchingmanager_scene;
pub mod hkpvehiclelinearcastwheelcollide_geometry;
pub mod hkpvehiclelinearcastwheelcollide_scene;
pub mod hkpvehiclemanager_scene;
pub mod hkpvehicleraycastbatchingmanager_group;
pub mod hkpvehicleraycastwheelcollide_group;
pub mod hkpvehicleviewer_group;
pub mod hkpvehicleviewer_numeric;
pub mod hkpweldingviewer_dispatch;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00d6_2720,hkpweldingviewer_dispatch::releases_every_entity_and_chains_to_the_base(Ptr)),
entry!(0x00d6_3680,hkpvehicleviewer_numeric::hkp_vehicle_viewer_post_simulation_callback(Ptr, u32)),
entry!(0x00d6_3cb0,hkpvehicleviewer_group::releases_the_entities_and_the_array(Ptr)),
entry!(0x00e3_6120,hkpvehiclelinearcastwheelcollide_scene::create_wheel_shape(Ptr<HkpVehicleLinearCastWheelCollide>, f32, f32) -> u32),
entry!(0x00e3_6250,hkpvehiclelinearcastwheelcollide_geometry::determine_nearest_hit(Ptr<HkpVehicleLinearCastWheelCollide>, u32, Ptr) -> u32),
entry!(0x00e3_63a0,hkpvehiclelinearcastwheelcollide_scene::get_num_commands(Ptr<HkpVehicleLinearCastWheelCollide>, u32) -> i32),
entry!(0x00e3_63d0,hkpvehiclelinearcastwheelcollide_scene::build_linear_cast_commands(Ptr<HkpVehicleLinearCastWheelCollide>, u32, u32, u32, u32, u32) -> i32),
entry!(0x00e3_6510,hkpvehiclelinearcastwheelcollide_scene::get_collision_output_from_cast_result(Ptr<HkpVehicleLinearCastWheelCollide>, Ptr, u32, Ptr, Ptr)),
entry!(0x00e3_6670,hkpvehiclelinearcastwheelcollide_scene::get_collision_output_without_hit(Ptr<HkpVehicleLinearCastWheelCollide>, Ptr, u32, Ptr)),
entry!(0x00e3_6700,hkpvehiclelinearcastwheelcollide_scene::calc_aabb_of_wheel(Ptr<HkpVehicleLinearCastWheelCollide>, Ptr, u32, Ptr)),
entry!(0x00e3_67d0,hkpvehiclelinearcastwheelcollide_scene::update_wheel_state(Ptr<HkpVehicleLinearCastWheelCollide>, Ptr, u32)),
entry!(0x00e3_6950,hkpvehiclelinearcastwheelcollide_scene::update_before_collision_detection(Ptr<HkpVehicleLinearCastWheelCollide>, Ptr)),
entry!(0x00e3_69d0,hkpvehiclelinearcastwheelcollide_scene::cast_single_wheel(Ptr<HkpVehicleLinearCastWheelCollide>, Ptr, u32, u32, Ptr) -> Ptr),
entry!(0x00e3_6ab0,hkpvehiclelinearcastwheelcollide_scene::get_phantoms(Ptr<HkpVehicleLinearCastWheelCollide>, Ptr)),
entry!(0x00e3_6b80,hkpvehiclelinearcastwheelcollide_scene::destructor(Ptr<HkpVehicleLinearCastWheelCollide>)),
entry!(0x00e3_6cc0,hkpvehiclelinearcastwheelcollide_scene::init(Ptr<HkpVehicleLinearCastWheelCollide>, Ptr)),
entry!(0x00e3_6e20,hkpvehiclelinearcastwheelcollide_scene::clone_wheel_collide(Ptr<HkpVehicleLinearCastWheelCollide>, Ptr, Ptr) -> Ptr<HkpVehicleLinearCastWheelCollide>),
entry!(0x00e3_97f0,hkpvehicledefaultsuspension_scene::calc_suspension(Ptr<HkpVehicleDefaultSuspension>, u32, Ptr, Ptr, Ptr)),
entry!(0x00e3_98c0,hkpvehicledefaultbrake_vehicle_motion::calc_breaking_info(Ptr<HkpVehicleDefaultBrake>, f32, Ptr, Ptr, Ptr)),
entry!(0x00e4_1f30,hkpvehicleraycastwheelcollide_group::hkp_vehicle_ray_cast_wheel_collide_init(Ptr, u32)),
entry!(0x00e4_1fc0,hkpvehicleraycastwheelcollide_group::hkp_vehicle_ray_cast_wheel_collide_destructor(Ptr)),
entry!(0x00e4_2010,hkpvehicleraycastwheelcollide_group::hkp_vehicle_ray_cast_wheel_collide_calc_wheels_aabb(Ptr, u32, u32)),
entry!(0x00e4_20c0,hkpvehicleraycastwheelcollide_group::hkp_vehicle_ray_cast_wheel_collide_collide_wheels(Ptr, u32, u32, u32)),
entry!(0x00e4_2190,hkpvehicleraycastwheelcollide_group::hkp_vehicle_ray_cast_wheel_collide_get_collision_output_from_cast_result(Ptr, u32, u32, u32, u32)),
entry!(0x00e4_23d0,hkpvehicleraycastwheelcollide_group::hkp_vehicle_ray_cast_wheel_collide_get_collision_output_without_hit(Ptr, u32, u32, u32)),
entry!(0x00e4_2460,hkpvehicleraycastwheelcollide_group::hkp_vehicle_ray_cast_wheel_collide_build_ray_cast_commands(Ptr, u32, u32, u32, u32, u32) -> i32),
entry!(0x00e4_2590,hkpvehicleraycastwheelcollide_group::hkp_vehicle_ray_cast_wheel_collide_clone(Ptr, u32, u32) -> Ptr),
entry!(0x00e4_26b0,hkpvehiclemanager_scene::remove_vehicle(Ptr<HkpVehicleManager>, Ptr)),
entry!(0x00e4_2740,hkpvehiclemanager_scene::destruction_releases_every_vehicle_and_frees_owned_memory(Ptr<HkpVehicleManager>)),
entry!(0x00e4_27b0,hkpvehiclemanager_scene::step_vehicles(Ptr<HkpVehicleManager>, Ptr)),
entry!(0x00e4_2b50,hkpvehicleraycastbatchingmanager_group::hkp_vehicle_ray_cast_batching_manager_build_and_add_cast_jobs(Ptr, u32, u32, i32, u32, u32, u32) -> i32),
entry!(0x00e4_2da0,hkpvehicleraycastbatchingmanager_group::hkp_vehicle_ray_cast_batching_manager_step_vehicles_using_cast_results(Ptr, u32, u32, u32)),
entry!(0x00e4_2fe0,hkpvehiclelinearcastbatchingmanager_scene::the_cast_total_adds_every_colliders_answer(Ptr<HkpVehicleLinearCastBatchingManager>) -> i32),
entry!(0x00e4_30b0,hkpvehiclelinearcastbatchingmanager_agent::build_and_add_cast_jobs(Ptr<HkpVehicleLinearCastBatchingManager>, Ptr, u32, i32, Ptr, u32, u32) -> i32),
entry!(0x00e4_3320,hkpvehiclelinearcastbatchingmanager_agent::step_vehicles_using_cast_results(Ptr<HkpVehicleLinearCastBatchingManager>, Ptr, u32, u32)),
entry!(0x00e4_3540,hkpvehicledefaultanalogdriverinput_scene::calc_accelerator_input(Ptr<HkpVehicleDefaultAnalogDriverInput>, u32, Ptr, Ptr<HkpVehicleDriverInputAnalogStatus>, u32) -> f32),
entry!(0x00e4_35f0,hkpvehicledefaultanalogdriverinput_scene::calc_driver_input(Ptr<HkpVehicleDefaultAnalogDriverInput>, f32, Ptr, Ptr<HkpVehicleDriverInputAnalogStatus>, Ptr)),
entry!(0x00e4_36b0,hkpvehicledefaultanalogdriverinput_scene::calc_steering_input(Ptr<HkpVehicleDefaultAnalogDriverInput>, u32, u32, Ptr<HkpVehicleDriverInputAnalogStatus>, u32) -> f32),
entry!(0x00e4_3780,hkpvehicledefaultanalogdriverinput_geometry::calc_trying_to_reverse(Ptr<HkpVehicleDefaultAnalogDriverInput>, Ptr, u32, Ptr, Ptr<HkpVehicleDriverInputAnalogStatus>, u32) -> Ptr),
entry!(0x00e4_3ae0,hkpvehicledefaultvelocitydamper_scene::apply_velocity_damping(Ptr<HkpVehicleDefaultVelocityDamper>, f32, Ptr)),
entry!(0x00e4_3c80,hkpvehicledefaulttransmission_scene::calc_transmission(Ptr<HkpVehicleDefaultTransmission>, f32, Ptr, Ptr)),
entry!(0x00e4_3d40,hkpvehicledefaulttransmission_scene::calc_transmission_rpm(Ptr<HkpVehicleDefaultTransmission>, Ptr, Ptr) -> f32),
entry!(0x00e4_4010,hkpvehicledefaultsteering_scene::calc_steering(Ptr<HkpVehicleDefaultSteering>, f32, Ptr, Ptr, Ptr)),
entry!(0x00e4_40a0,hkpvehicledefaultengine_numeric::calc_engine_info(Ptr<HkpVehicleDefaultEngine>, u32, u32, Ptr, Ptr, Ptr)),
entry!(0x00e5_93f0,hkpvehiclefrictionsolver_scene::hk_vehicle_friction_description_init_values(Ptr, Ptr)),
]
}

crate::image! {
    pub struct HkpVehicleDefaultAnalogDriverInput / HkpVehicleDefaultAnalogDriverInputImage: 0x18 {
        0x0 reserved_0: [u8; 8],
        0x08 m_slope_change_point_x: f32,
        0x0c m_initial_slope: f32,
        0x10 m_dead_zone: f32,
        0x14 m_auto_reverse: u8,
        0x15 reserved_15: [u8; 3],
    }
}

crate::image! {
    pub struct HkpVehicleDefaultBrake / HkpVehicleDefaultBrakeImage: 0x18 {
        0x0 reserved_0: [u8; 8],
        0x08 m_wheel_braking_properties: Ptr = u32,
        0xc reserved_c: [u8; 8],
        0x14 m_wheels_min_time_to_block: f32,
    }
}

crate::image! {
    pub struct HkpVehicleDefaultEngine / HkpVehicleDefaultEngineImage: 0x30 {
        0x0 reserved_0: [u8; 8],
        0x08 m_min_rpm: f32,
        0x0c m_opt_rpm: f32,
        0x10 m_max_rpm: f32,
        0x14 m_max_torque: f32,
        0x18 m_torque_factor_at_min_rpm: f32,
        0x1c m_torque_factor_at_max_rpm: f32,
        0x20 m_resistance_factor_at_min_rpm: f32,
        0x24 m_resistance_factor_at_opt_rpm: f32,
        0x28 m_resistance_factor_at_max_rpm: f32,
        0x2c m_clutch_slip_rpm: f32,
    }
}

crate::image! {
    pub struct HkpVehicleDefaultSteering / HkpVehicleDefaultSteeringImage: 0x18 {
        0x0 reserved_0: [u8; 8],
        0x08 m_max_steering_angle: f32,
        0x0c m_max_speed_full_steering_angle: f32,
        0x10 m_does_wheel_steer: Ptr = u32,
        0x14 m_does_wheel_steer_size: i32,
    }
}

crate::image! {
    pub struct HkpVehicleDefaultSuspension / HkpVehicleDefaultSuspensionImage: 0x20 {
        0x0 reserved_0: [u8; 8],
        0x08 m_wheel_params: Ptr = u32,
        0xc reserved_c: [u8; 8],
        0x14 m_wheel_spring_params: Ptr = u32,
        0x18 reserved_18: [u8; 8],
    }
}

crate::image! {
    pub struct HkpVehicleDefaultTransmission / HkpVehicleDefaultTransmissionImage: 0x34 {
        0x0 reserved_0: [u8; 8],
        0x08 m_downshift_rpm: f32,
        0x0c m_upshift_rpm: f32,
        0x10 m_primary_transmission_ratio: f32,
        0x14 m_clutch_delay_time: f32,
        0x18 m_reverse_gear_ratio: f32,
        0x1c m_gears_ratio: Ptr = u32,
        0x20 m_gears_ratio_size: i32,
        0x24 reserved_24: [u8; 4],
        0x28 m_wheels_torque_ratio: Ptr = u32,
        0x2c m_wheels_torque_ratio_size: i32,
        0x30 reserved_30: [u8; 4],
    }
}

crate::image! {
    pub struct HkpVehicleDefaultVelocityDamper / HkpVehicleDefaultVelocityDamperImage: 0x14 {
        0x0 reserved_0: [u8; 8],
        0x08 m_normal_spin_damping: f32,
        0x0c m_collision_spin_damping: f32,
        0x10 m_collision_threshold: f32,
    }
}

crate::image! {
    pub struct HkpVehicleDriverInputAnalogStatus / HkpVehicleDriverInputAnalogStatusImage: 0x14 {
        0x0 reserved_0: [u8; 4],
        0x04 m_mem_size: u16,
        0x06 m_reference_count: u16,
        0x08 m_position_x: f32,
        0x0c m_position_y: f32,
        0x10 m_handbrake_enabled: u8,
        0x11 m_reverse_button_pressed: u8,
        0x12 reserved_12: [u8; 2],
    }
}

crate::image! {
    pub struct HkpVehicleLinearCastBatchingManager / HkpVehicleLinearCastBatchingManagerImage: 0x18 {
        0x0 reserved_0: [u8; 8],
        0x08 m_registered_vehicles: Ptr = u32,
        0x0c m_registered_vehicles_size: i32,
        0x10 reserved_10: [u8; 4],
        0x14 m_total_num_wheels: u16,
        0x16 reserved_16: [u8; 2],
    }
}

crate::image! {
    pub struct HkpVehicleLinearCastWheelCollide / HkpVehicleLinearCastWheelCollideImage: 0x34 {
        0x0 reserved_0: [u8; 12],
        0x0c m_collision_filter_info: u32,
        0x10 m_wheel_states: Ptr = u32,
        0x14 m_wheel_states_size: i32,
        0x18 m_wheel_states_capacity_and_flags: u32,
        0x1c reserved_1c: [u8; 12],
        0x28 m_chassis: Ptr = u32,
        0x2c m_max_extra_penetration: f32,
        0x30 m_start_point_tolerance: f32,
    }
}

crate::image! {
    pub struct HkpVehicleManager / HkpVehicleManagerImage: 0x14 {
        0x0 reserved_0: [u8; 8],
        0x08 m_registered_vehicles: Ptr = u32,
        0x0c m_registered_vehicles_size: i32,
        0x10 m_registered_vehicles_capacity: u32,
    }
}
