//! Havok extended mesh and constraints in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkpextendedmeshshape_dispatch;
pub mod hkpextendedmeshshape_query;
pub mod hkpfirstpersongun_geometry;
pub mod hkpfirstpersongun_scene;
pub mod hkpgenericconstraintdata_dispatch;
pub mod hkpgenericconstraintdata_forward;
pub mod hkpgenericconstraintdata_generic_constraints;
pub mod hkpgenericconstraintdata_service;
pub mod hkpgenericconstraintdata_state;
pub mod hkpgravitygun_agent;
pub mod hkpgravitygun_movement;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00d5_0450,hkpgenericconstraintdata_dispatch::passes_the_two_axis_sums_to_the_arc_tangent(Ptr, u32) -> f64),
        entry!(
            0x00d5_0570,
            hkpgenericconstraintdata_state::copies_vectors_into_the_slots_from_start(
                Ptr, i32, i32, Ptr
            )
        ),
        entry!(
            0x00d5_05c0,
            hkpgenericconstraintdata_forward::set_linear_friction_w(Ptr, Ptr, Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d5_0640,
            hkpgenericconstraintdata_generic_constraints::hatch_scheme(Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d5_0c50,
            hkpgenericconstraintdata_service::releases_the_objects_and_empties_the_member(Ptr)
        ),
        entry!(
            0x00d5_0d00,
            hkpgenericconstraintdata_forward::builds_the_pivots_and_register_block_1(
                Ptr, Ptr, Ptr, Ptr, Ptr, u32
            )
        ),
        entry!(
            0x00d5_0d60,
            hkpgenericconstraintdata_forward::builds_two_blocks_the_second_from_the_first_call_1(
                Ptr, Ptr, Ptr, Ptr, Ptr, u32
            )
        ),
        entry!(
            0x00d5_0ec0,
            hkpgenericconstraintdata_forward::scales_the_cross_product_and_adds_the_dot_1(
                Ptr, Ptr, Ptr, Ptr, Ptr, u32
            )
        ),
        entry!(
            0x00d5_1100,
            hkpgenericconstraintdata_forward::set_linear_limit_w(Ptr, Ptr, Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d5_1170,
            hkpgenericconstraintdata_generic_constraints::angular_limit(
                Ptr, Ptr, Ptr, Ptr, Ptr, u32
            )
        ),
        entry!(
            0x00d5_1270,
            hkpgenericconstraintdata_forward::set_linear_motor_w(Ptr, Ptr, Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d5_1410,
            hkpgenericconstraintdata_generic_constraints::set_angular_motor_w(
                Ptr, Ptr, Ptr, Ptr, Ptr, u32
            )
        ),
        entry!(0x00d5_6660,hkpextendedmeshshape_query::shapes_subpart_construct(Ptr, u32, i32, u32) -> Ptr),
        entry!(0x00d5_69c0,hkpextendedmeshshape_dispatch::hkp_extended_mesh_shape_construct(Ptr, f32, u32) -> Ptr),
        entry!(0x00e4_5a60,hkpgravitygun_agent::pick_body(Ptr, Ptr, u32, Ptr) -> u32),
        entry!(
            0x00e4_5c90,
            hkpgravitygun_movement::step_targets_move_a_held_body_toward_its_slot(
                Ptr, f32, Ptr, Ptr
            )
        ),
        entry!(0x00e4_5e60,hkpgravitygun_movement::release_slot_removes_a_held_body_and_scales_its_float(Ptr, i32) -> u32),
        entry!(
            0x00e4_5ee0,
            hkpgravitygun_movement::gravity_gun_push(Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00e4_5fc0, hkpgravitygun_movement::reset(Ptr, u32)),
        entry!(
            0x00e4_6080,
            hkpgravitygun_movement::gravity_gun_pull(Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00e4_6140,
            hkpgravitygun_agent::step_gun(Ptr, f32, Ptr, Ptr, Ptr, u8, u8)
        ),
        entry!(0x00e4_6260,hkpgravitygun_movement::hkp_gravity_gun(Ptr) -> Ptr),
        entry!(
            0x00e4_63d0,
            hkpfirstpersongun_geometry::hkp_first_person_gun_calc_velocity_to_target(
                Ptr, Ptr, Ptr, f32, Ptr
            )
        ),
        entry!(0x00e4_64e0,hkpfirstpersongun_geometry::hkp_first_person_gun_sweep_sphere(Ptr, Ptr, f32, Ptr, Ptr) -> u32),
        entry!(
            0x00e4_66e0,
            hkpfirstpersongun_scene::hkp_first_person_gun_destructor(Ptr)
        ),
    ]
}
