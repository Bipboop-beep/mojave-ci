//! Havok vehicle instance functions in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkpvehicleinstance_group;
pub mod hkpvehicleinstance_numeric;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00e3_71d0,
            hkpvehicleinstance_group::hkp_vehicle_instance_apply_suspension_forces_at_wheel(
                Ptr, f32, u32, f32
            )
        ),
        entry!(
            0x00e3_7350,
            hkpvehicleinstance_group::hkp_vehicle_instance_get_axle_params_from_wheel(
                Ptr, u32, f32, f32, f32, u32
            )
        ),
        entry!(
            0x00e3_75a0,
            hkpvehicleinstance_group::hkp_vehicle_instance_per_wheel_behavior(
                Ptr, f32, u32, u32, u32, u32
            )
        ),
        entry!(
            0x00e3_7740,
            hkpvehicleinstance_group::hkp_vehicle_instance_prepare_friction_solver_params(
                Ptr, u32, u32
            )
        ),
        entry!(0x00e3_7820,hkpvehicleinstance_group::hkp_vehicle_instance_calc_kmph(Ptr) -> f32),
        entry!(0x00e3_7880,hkpvehicleinstance_group::hkp_vehicle_instance_calc_mph(Ptr) -> f32),
        entry!(
            0x00e3_7940,
            hkpvehicleinstance_group::hkp_vehicle_instance_update_before_collision_detection(Ptr)
        ),
        entry!(
            0x00e3_7aa0,
            hkpvehicleinstance_group::hkp_vehicle_instance_update_wheels(Ptr, u32, u32)
        ),
        entry!(
            0x00e3_7d60,
            hkpvehicleinstance_group::hkp_vehicle_instance_get_axle_params(
                Ptr, u32, u32, u32, u32, u32
            )
        ),
        entry!(
            0x00e3_80c0,
            hkpvehicleinstance_group::combines_the_columns_and_calls_the_motion(Ptr, u32)
        ),
        entry!(
            0x00e3_8140,
            hkpvehicleinstance_numeric::clamps_the_velocities_to_the_limit(Ptr, f32, u32, u32)
        ),
        entry!(
            0x00e3_8310,
            hkpvehicleinstance_group::hkp_vehicle_instance_apply_results_to_wheel_info(
                Ptr, f32, u32, u32
            )
        ),
        entry!(
            0x00e3_84e0,
            hkpvehicleinstance_group::hkp_vehicle_instance_calc_current_position_and_rotation(
                Ptr, u32, u32, u32, u32, u32
            )
        ),
        entry!(
            0x00e3_85e0,
            hkpvehicleinstance_group::hkp_vehicle_instance_simulate_vehicle(
                Ptr, u32, u32, u32, u32
            )
        ),
        entry!(
            0x00e3_87e0,
            hkpvehicleinstance_numeric::hkp_vehicle_instance_init(Ptr)
        ),
        entry!(
            0x00e3_8a30,
            hkpvehicleinstance_group::round_trips_the_wheel_flags_and_the_float(Ptr, f32, u32, u32)
        ),
        entry!(
            0x00e3_8d50,
            hkpvehicleinstance_group::round_trips_the_wheel_floats(Ptr, f32, u32)
        ),
        entry!(
            0x00e3_8e60,
            hkpvehicleinstance_group::hkp_vehicle_instance_update_components(
                Ptr, u32, u32, u32, u32, u32
            )
        ),
        entry!(
            0x00e3_9030,
            hkpvehicleinstance_group::hkp_vehicle_instance_step_vehicle_using_wheel_collide_output(
                Ptr, u32, u32
            )
        ),
        entry!(
            0x00e3_9190,
            hkpvehicleinstance_group::hkp_vehicle_instance_step_vehicle(Ptr, u32)
        ),
        entry!(0x00e3_9480,hkpvehicleinstance_group::copies_the_instance_state(Ptr, u32) -> Ptr),
    ]
}
