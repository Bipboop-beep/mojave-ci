//! Havok animation and bounds in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkaabb_callback;
pub mod hkaabbtreequeryutils_movement;
pub mod hkaabbutil_link;
pub mod hkaabbutil_sweep;
pub mod hkaanimation_movement;
pub mod hkaanimation_numeric;
pub mod hkaanimationcontainerclass_sweep;
pub mod hkablockdecode_packed_samples;
pub mod hkadefaultanimatedreferenceframe_reference_frame;
pub mod hkadelta_packed_samples;
pub mod hkadetectragdollpenetration_animation_contacts;
pub mod hkaexpandreal_packed_samples;
pub mod hkafootplacementiksolver_sdk;
pub mod hkafootplacementiksolver_sweep;
pub mod hkafootstepanalysisinfo_animation_contacts;
pub mod hkafootstepanalysisinfo_dispatch;
pub mod hkainterleaveduncompressedanimation_group;
pub mod hkakeyframehierarchyutility_keyframe_limits;
pub mod hkakeyframehierarchyutility_link;
pub mod hkalookatiksolver_look_at;
pub mod hkalookatiksolver_sweep;
pub mod hkameshbinding_dispatch;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00cb_eaf0,hkaabbutil_sweep::hk_aabb_util_calc_aabb(Ptr, i32, i32, Ptr)),
entry!(0x00cb_eb70,hkaabbutil_sweep::hk_aabb_util_calc_aabb_ov2(Ptr, i32, Ptr)),
entry!(0x00cb_ebf0,hkaabbutil_sweep::bounds_of_pointed_to_vectors_for_no_vectors(Ptr, i32, Ptr)),
entry!(0x00cb_ec90,hkaabbutil_link::hk_aabb_util_init_offset_aabb_input(Ptr, Ptr)),
entry!(0x00cd_8820,hkafootplacementiksolver_sdk::the_first_constructor_is_reachable_through_the_uniform_form(Ptr, Ptr) -> Ptr),
entry!(0x00cd_8920,hkafootplacementiksolver_sweep::the_second_constructor_sets_words_vectors_and_floats(Ptr) -> Ptr),
entry!(0x00ce_0110,hkalookatiksolver_sweep::spherical_to_cartesian_uses_the_helpers_in_the_exe_order(Ptr)),
entry!(0x00ce_01c0,hkalookatiksolver_sweep::cartesian_to_spherical_computes_length_and_angles(Ptr)),
entry!(0x00ce_0290,hkalookatiksolver_look_at::hka_look_at_ik_solver_solve(Ptr, Ptr, Ptr, f32, Ptr, Ptr) -> Ptr),
entry!(0x00d1_bd00,hkaabbtreequeryutils_movement::cast_ray_narrow(Ptr, Ptr, Ptr, Ptr, f32)),
entry!(0x00d1_bfa0,hkaabbtreequeryutils_movement::cast_four_rays_narrow(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d1_c2b0,hkaabbtreequeryutils_movement::cast_padded_ray_narrow(Ptr, u32, Ptr, Ptr, f32, Ptr, i32) -> u32),
entry!(0x00d1_c560,hkaabbtreequeryutils_movement::query_aabb_narrow_applies_scale_and_offset(Ptr, Ptr, Ptr, Ptr, Ptr, i32) -> u32),
entry!(0x00d1_ca00,hkaabbtreequeryutils_movement::cast_four_rays_float16(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d1_cc50,hkaabbtreequeryutils_movement::cast_padded_ray_float16(Ptr, u32, Ptr, Ptr, f32, Ptr, i32) -> u32),
entry!(0x00d1_ce50,hkaabbtreequeryutils_movement::query_aabb_float16(Ptr, Ptr, Ptr, Ptr, Ptr, i32) -> u32),
entry!(0x00d1_d0b0,hkaabbtreequeryutils_movement::cast_ray_wide(Ptr, Ptr, Ptr, Ptr, f32)),
entry!(0x00d1_d240,hkaabbtreequeryutils_movement::query_aabb_wide(Ptr, Ptr, Ptr, Ptr, Ptr, i32) -> u32),
entry!(0x00d1_d5a0,hkaabbtreequeryutils_movement::hk_aabb_tree_query_utils_query_tree_collision_uint(Ptr, Ptr, Ptr) -> u32),
entry!(0x00d1_d890,hkaabbtreequeryutils_movement::hk_aabb_tree_query_utils_query_tree_collision_ov2_uint(Ptr, Ptr, Ptr) -> u32),
entry!(0x00d1_fb00,hkadetectragdollpenetration_animation_contacts::hka_detect_ragdoll_penetration_detect_penetration(Ptr, Ptr, Ptr, Ptr) -> Ptr),
entry!(0x00d6_b330,hkakeyframehierarchyutility_keyframe_limits::limit_vector_length(Ptr, f32)),
entry!(0x00d6_b3c0,hkakeyframehierarchyutility_keyframe_limits::calculate_limit_ratio(Ptr, f32, f32) -> f32),
entry!(0x00d6_b510,hkakeyframehierarchyutility_keyframe_limits::build_bone_transforms(Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d6_b8e0,hkakeyframehierarchyutility_link::apply_key_frame(f32, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d6_bec0,hkakeyframehierarchyutility_keyframe_limits::calculate_rotation_difference(Ptr, Ptr, Ptr)),
entry!(0x00da_0b30,hkaabb_callback::hk_aabb_is_valid(Ptr, Ptr) -> Ptr),
entry!(0x00df_e720,hkaanimationcontainerclass_sweep::container_destructor_releases_the_five_arrays_in_order(Ptr)),
entry!(0x00e2_f280,hkaanimation_numeric::hka_animation_get_num_annotations(Ptr, f32, f32) -> i32),
entry!(0x00e2_f3e0,hkaanimation_numeric::hka_animation_get_annotations(Ptr, f32, f32, Ptr, u32) -> u32),
entry!(0x00e2_f500,hkaanimation_movement::hka_animation_hka_animation(Ptr, Ptr) -> Ptr),
entry!(0x00e2_f680,hkaanimation_movement::track_assign_into_an_empty_track_constructs_every_annotation(Ptr, Ptr) -> Ptr),
entry!(0x00e3_4820,hkameshbinding_dispatch::hka_mesh_binding_destructor(Ptr)),
entry!(0x00e3_f990,hkainterleaveduncompressedanimation_group::get_num_original_frames(Ptr) -> i32),
entry!(0x00e3_f9b0,hkainterleaveduncompressedanimation_group::sample_individual_transform_tracks(Ptr, f32, Ptr, u32, Ptr)),
entry!(0x00e3_fb60,hkainterleaveduncompressedanimation_group::sample_individual_float_tracks(Ptr, f32, Ptr, u32, Ptr)),
entry!(0x00e3_fd20,hkainterleaveduncompressedanimation_group::get_data_chunks(Ptr, u32, u32, Ptr, u32)),
entry!(0x00e3_fda0,hkainterleaveduncompressedanimation_group::sample_partial_with_data_chunks(u32, f32, u32, u32, u32, u32, Ptr, u32)),
entry!(0x00e3_ffc0,hkainterleaveduncompressedanimation_group::sample_partial_tracks(Ptr, f32, u32, u32, u32, u32, u32)),
entry!(0x00e4_0800,hkafootstepanalysisinfo_dispatch::hka_footstep_analysis_info(Ptr, u32, f32, f32, f32, u32, u32, u32, u32, u32) -> Ptr),
entry!(0x00e4_0ec0,hkafootstepanalysisinfo_animation_contacts::append_footstep_analysis(Ptr, u32, f32, f32, f32, u32, u32, u32, u32, u32) -> u32),
entry!(0x00e4_0fd0,hkafootstepanalysisinfo_dispatch::container_destructor(Ptr)),
entry!(0x00e4_1100,hkadefaultanimatedreferenceframe_reference_frame::hka_default_animated_reference_frame_get_reference_frame(Ptr, f32, Ptr)),
entry!(0x00e4_1220,hkadefaultanimatedreferenceframe_reference_frame::hka_default_animated_reference_frame_project(Ptr, Ptr, Ptr, Ptr)),
entry!(0x00e4_13d0,hkadefaultanimatedreferenceframe_reference_frame::hka_default_animated_reference_frame_get_delta_reference_frame(Ptr, f32, f32, i32, Ptr)),
entry!(0x00e4_1830,hkadefaultanimatedreferenceframe_reference_frame::hka_default_animated_reference_frame_hka_default_animated_reference_frame(Ptr, Ptr) -> Ptr),
entry!(0x00e4_1bf0,hkadefaultanimatedreferenceframe_reference_frame::sample_transform_track(Ptr, f32, Ptr, u32, f32)),
entry!(0x00e5_1660,hkaexpandreal_packed_samples::hk_expand_real(Ptr, Ptr, Ptr, u32)),
entry!(0x00e5_1a60,hkablockdecode_packed_samples::hk_block_decode(u32, Ptr, Ptr, u32) -> u32),
entry!(0x00e5_92a0,hkadelta_packed_samples::hk_inverse_delta_transform(Ptr, u32)),
]
}

pub(in crate::havok) fn quiet(bits: u32) -> u32 {
    if f32::from_bits(bits).is_nan() {
        bits | 0x0040_0000
    } else {
        bits
    }
}

// A loaded NaN is already quiet. A signaling memory operand loses to it.
// For two quiet NaNs compare payloads, preferring positive on a tie.
fn combine(left: f64, memory: u32, op: impl FnOnce(f64, f64) -> f64) -> f64 {
    let right = f64::from(f32::from_bits(quiet(memory)));
    if left.is_nan() {
        if right.is_nan()
            && memory & 0x0040_0000 != 0
            && (right.to_bits() << 1, right.is_sign_positive())
                > (left.to_bits() << 1, left.is_sign_positive())
        {
            return right;
        }
        return left;
    }
    if right.is_nan() {
        return right;
    }
    op(left, right)
}
