//! Havok spline and track analysis in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkasplinecompressedanimation_vector;
pub mod hkasplinecompressedanimationctor_sdk;
pub mod hkatrackanalysis_dispatch;
pub mod hkatrackanalysis_link;
pub mod hkatrackanalysis_sdk;
pub mod hkatwojointsiksolver_dispatch;
pub mod hkatwojointsiksolver_joint_chain;
pub mod hkawaveletcompressedanimationclass_box_query;
pub mod hkawaveletcompressedanimationclass_query;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00cd_b910,hkatwojointsiksolver_dispatch::opposite_directions_are_left_to_the_other_function(Ptr, f32, u32, u32)),
entry!(0x00cd_bae0,hkatwojointsiksolver_joint_chain::hka_two_joints_ik_solver_solve(u32, u32, u32) -> u32),
entry!(0x00df_b5a0,hkawaveletcompressedanimationclass_query::hka_annotation_track_destructor(Ptr) -> u32),
entry!(0x00df_b610,hkawaveletcompressedanimationclass_box_query::hka_animation_sample_partial_tracks(Ptr, u32, u32, u32, u32, u32, u32)),
entry!(0x00df_b670,hkawaveletcompressedanimationclass_box_query::hka_animation_get_data_chunks(Ptr, u32, u32, u32, u32)),
entry!(0x00df_b720,hkawaveletcompressedanimationclass_query::hka_animation_destructor(Ptr)),
entry!(0x00e3_1650,hkasplinecompressedanimationctor_sdk::fills_the_ramp_between_start_and_end(i32, u32, f32, f32)),
entry!(0x00e3_3960,hkasplinecompressedanimation_vector::reads_an_animated_curve_a_static_element_or_the_identity(u32, u32, f32, f32, u8, u32, u32)),
entry!(0x00e4_e570,hkatrackanalysis_link::calc_dynamic_stats_qs_transform(u32, u32, u32)),
entry!(0x00e4_e660,hkatrackanalysis_sdk::analysis_stats_display_report(Ptr)),
entry!(0x00e4_ead0,hkatrackanalysis_link::transform_statistics_derive_the_static_dofs(u32, u32, u32)),
entry!(0x00e4_ebb0,hkatrackanalysis_link::statistics_with_float_tracks(u32, u32, u32, u32, u32)),
entry!(0x00e4_ecb0,hkatrackanalysis_sdk::dynamic_channels_become_padded_rows(Ptr, u32)),
entry!(0x00e4_f640,hkatrackanalysis_dispatch::track_analysis_recompose(Ptr, u32, u32)),
]
}
