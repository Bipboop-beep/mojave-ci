//! MOPP region and mesh queries, and packed quaternion operations.
use engine_core::prelude::*;
pub mod mesh_pieces;
pub mod mopp_regions;
pub mod property_lookup;
pub mod quantize;
pub mod quaternion_dispatch;
pub mod quaternion_group;
pub mod quaternion_link;
pub mod quaternion_object;
pub mod quaternion_sdk;
pub mod query_frames;
pub mod subtree;
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00e5_2920,
            quaternion_sdk::unpack_24_decodes_seven_bit_fields_around_the_largest(Ptr, Ptr)
        ),
        entry!(0x00e6_3ec0, property_lookup::first_case_insensitive_match_gives_its_value(Ptr, u32, u32) -> u32),
        entry!(
            0x00e5_2880,
            quaternion_object::unpack_16_scales_the_four_nibbles_and_normalizes(Ptr, Ptr)
        ),
        entry!(0x00e5_2fa0, quaternion_dispatch::compute_packed_nurbs_offsets(u32, Ptr, u32, u32) -> u32),
        entry!(
            0x00e5_2320,
            quaternion_link::pack_32_writes_the_sign_bits_alone_when_xyz_are_zero(Ptr, Ptr)
        ),
        entry!(
            0x00e5_2590,
            quaternion_link::pack_40_makes_the_12_bit_fields_by_hand(Ptr, Ptr)
        ),
        entry!(
            0x00e5_26f0,
            quaternion_link::pack_48_makes_the_15_bit_fields_by_hand(Ptr, Ptr)
        ),
        entry!(
            0x00e5_2a70,
            quaternion_link::unpack_32_builds_the_polar_form_and_applies_the_signs(Ptr, Ptr)
        ),
        entry!(
            0x00e5_2c30,
            quaternion_group::pack_40_and_its_unpacker_round_trip(Ptr, Ptr)
        ),
        entry!(
            0x00e5_2d90,
            quaternion_group::pack_48_and_its_unpacker_round_trip(Ptr, Ptr)
        ),
        entry!(
            0x00e6_5ee0,
            subtree::a_property_makes_the_local_record_current(Ptr, Ptr, Ptr)
        ),
        entry!(0x00e6_6600, subtree::walk_near_subtree(Ptr, Ptr, Ptr)),
        entry!(0x00e6_6290, subtree::walk_far_subtree(Ptr, Ptr, Ptr)),
        entry!(
            0x00e6_4f00,
            quantize::axes_are_quantised_relative_to_the_origin_and_the_radius_is_scaled(
                Ptr, u32, u32, u32
            )
        ),
        entry!(0x00e5_cf00, query_frames::intersects_obb(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00e5_cf40, query_frames::collect_bounds(u32, u32, u32)),
        entry!(0x00e5_cf70, query_frames::collect_mesh(Ptr, Ptr, u32)),
        entry!(0x00e5_cfb0, query_frames::collect_property(Ptr, u32)),
        entry!(
            0x00e5_cfe0,
            query_frames::query_obb(Ptr, Ptr, Ptr, f32, Ptr)
        ),
        entry!(0x00e5_d010, query_frames::query_aabb(Ptr, Ptr, Ptr)),
        entry!(0x00e5_d040, query_frames::modify_aabb(Ptr, Ptr, Ptr)),
        entry!(0x00e6_0690, mesh_pieces::collection_child(Ptr, u32, Ptr) ->u32),
        entry!(0x00e6_06e0, mesh_pieces::spheres(Ptr, Ptr) ->u32),
        entry!(
            0x00e6_0730,
            mesh_pieces::indexed_vertices(Ptr, Ptr, i32, Ptr)
        ),
        entry!(0x00e6_0800, mesh_pieces::world_bounds(Ptr, Ptr, f32, Ptr)),
        entry!(0x00e6_08d0, mesh_pieces::support(Ptr, Ptr, Ptr)),
        entry!(0x00e6_09c0, mesh_pieces::cast(Ptr, Ptr, Ptr, Ptr) ->Ptr),
        entry!(0x00e6_0b00, mesh_pieces::collect(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00e6_0c20, mesh_pieces::destroy_collection(Ptr, u8) ->Ptr),
        entry!(0x00e5_d070, mopp_regions::query_planes(Ptr, Ptr, u32, u32)),
        entry!(0x00e5_d360, mopp_regions::split_planes(Ptr, Ptr, u32, u32)),
        entry!(0x00e5_d650, mopp_regions::query_sphere(Ptr, Ptr, u32, u32)),
        entry!(0x00e5_d710, mopp_regions::split_sphere(Ptr, Ptr, u32, u32)),
        entry!(0x00e5_d7d0, mopp_regions::walk_planes(Ptr, Ptr, Ptr, Ptr)),
        entry!(
            0x00e5_e430,
            mopp_regions::partition_planes(Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00e5_f070, mopp_regions::walk_sphere(Ptr, Ptr, Ptr, Ptr)),
        entry!(
            0x00e5_fb50,
            mopp_regions::partition_sphere(Ptr, Ptr, Ptr, Ptr)
        ),
    ]
}
