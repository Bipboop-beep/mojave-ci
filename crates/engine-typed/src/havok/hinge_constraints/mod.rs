//! Havok hinge constraints and the malleable constraint in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod bhkhingeconstraint_link;
pub mod bhkhingelimitsconstraint_link;
pub mod bhklimitedhingeconstraint_object;
pub mod bhkmalleableconstraint_object;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00ca_a010,bhkmalleableconstraint_object::hk_malleable_constraint_cinfo_get_viewer_strings(Ptr, u32)),
entry!(0x00ca_a250,bhklimitedhingeconstraint_object::clone_data_copies_the_blocks_and_the_floats(Ptr, u32, u32)),
entry!(0x00ca_a4a0,bhklimitedhingeconstraint_object::bhk_limited_hinge_constraint_create_clone(Ptr, u32) -> u32),
entry!(0x00ca_a6a0,bhklimitedhingeconstraint_object::load_binary_reads_the_blocks_and_defaults_a_zero_friction(Ptr, u32)),
entry!(0x00ca_a960,bhklimitedhingeconstraint_object::get_viewer_strings_lists_the_points_angles_and_motor_state(Ptr, u32)),
entry!(0x00cb_dae0,bhkhingeconstraint_link::factory_builds_a_hinge_constraint_or_nothing() -> u32),
entry!(0x00cb_dd60,bhkhingeconstraint_link::bhk_hinge_constraint_create_clone(Ptr, u32) -> u32),
entry!(0x00cb_df80,bhkhingeconstraint_link::hk_hinge_constraint_cinfo_get_viewer_strings(Ptr, u32)),
entry!(0x00cc_8520,bhkhingelimitsconstraint_link::factory_builds_a_constraint_or_nothing() -> u32),
entry!(0x00cc_86c0,bhkhingelimitsconstraint_link::hk_hinge_limits_constraint_cinfo_create_data(Ptr) -> u32),
entry!(0x00cc_8770,bhkhingelimitsconstraint_link::bhk_hinge_limits_constraint_create_clone(Ptr, u32) -> u32),
entry!(0x00cc_8ad0,bhkhingelimitsconstraint_link::hk_hinge_limits_constraint_cinfo_get_viewer_strings(Ptr, u32)),
]
}
