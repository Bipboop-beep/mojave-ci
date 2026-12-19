//! Havok geometry and allocators in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod convex_pair_havok;
pub mod hkfreelistallocator_dispatch;
pub mod hkfreelistallocator_link;
pub mod hkfreelistallocator_object;
pub mod hkfreelistallocator_service;
pub mod hkfreelistmemorysystem_dispatch;
pub mod hkfreelistmemorysystem_object;
pub mod hkfreelistmemorysystem_sdk;
pub mod hkfreelistmemorysystem_service;
pub mod hkgeometryprocessing_dispatch;
pub mod hkgeometryprocessing_face_selection;
pub mod hkgeometryprocessing_link;
pub mod hkgeometryprocessing_service;
pub mod hkgeometryprocessing_triangle;
pub mod hkgeometryutility_extent;
pub mod hkgeometryutils_link;
pub mod hkgsk_dispatch;
pub mod hkgsk_face_selection;
pub mod hkgsk_simplex_contacts;
pub mod hkiarchive_record;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00cd_06f0,
            hkfreelistmemorysystem_sdk::hk_free_list_memory_system_get_memory_statistics(Ptr, Ptr)
        ),
        entry!(
            0x00cd_0830,
            hkfreelistmemorysystem_object::hk_free_list_memory_system_thread_init(
                Ptr, u32, u32, u32
            )
        ),
        entry!(
            0x00cd_09d0,
            hkfreelistmemorysystem_dispatch::hk_free_list_memory_system_destructor(Ptr)
        ),
        entry!(0x00cd_0a60,hkfreelistmemorysystem_object::hk_free_list_memory_system_hk_free_list_memory_system(Ptr) -> Ptr),
        entry!(
            0x00cd_0b30,
            hkfreelistmemorysystem_service::hk_free_list_memory_system_print_statistics(Ptr, u32)
        ),
        entry!(
            0x00cd_0c80,
            hkfreelistmemorysystem_dispatch::hk_memory_system_print_statistics_input_destructor(
                Ptr
            )
        ),
        entry!(0x00d5_ad90,hkgeometryutility_extent::near_unit_coordinate(u32, f32) -> bool),
        entry!(0x00d5_b0c0,hkgeometryutility_extent::oriented_half_volume(u32, u32, u32, u32) -> f32),
        entry!(
            0x00d5_f750,
            hkfreelistallocator_link::hk_free_list_allocator_get_memory_statistics(Ptr, Ptr)
        ),
        entry!(0x00d5_f890,hkfreelistallocator_object::hk_free_list_allocator_is_ok(Ptr, Ptr) -> Ptr),
        entry!(
            0x00d5_f9f0,
            hkfreelistallocator_object::hk_free_list_allocator_block_free_batch(Ptr, u32, i32, u32)
        ),
        entry!(
            0x00d5_fac0,
            hkfreelistallocator_link::hk_free_list_allocator_garbage_collect(Ptr)
        ),
        entry!(
            0x00d5_fbb0,
            hkfreelistallocator_object::hk_free_list_allocator_optimize(Ptr)
        ),
        entry!(
            0x00d5_fd70,
            hkfreelistallocator_object::hk_free_list_allocator_block_alloc_batch(
                Ptr, u32, i32, u32
            )
        ),
        entry!(
            0x00d5_feb0,
            hkfreelistallocator_link::hk_free_list_allocator_incremental_garbage_collect(Ptr, i32)
        ),
        entry!(
            0x00d5_ff50,
            hkfreelistallocator_service::hk_free_list_allocator_quit(Ptr)
        ),
        entry!(
            0x00d5_ffd0,
            hkfreelistallocator_link::hk_free_list_allocator_destructor(Ptr)
        ),
        entry!(0x00d6_0020,hkfreelistallocator_dispatch::a_new_size_appends_a_list_and_a_known_size_gives_it_back(Ptr, u32, u32, u32) -> u32),
        entry!(0x00d6_00c0,hkfreelistallocator_object::hk_free_list_allocator_walk_memory(Ptr, u32, u32) -> u32),
        entry!(0x00d6_0270,hkfreelistallocator_service::hk_free_list_allocator_hk_free_list_allocator(Ptr, u32) -> Ptr),
        entry!(
            0x00da_16d0,
            hkgeometryutils_link::hk_geometry_utils_create_capsule_geometry(
                u32, u32, f32, i32, i32, u32, u32
            )
        ),
        entry!(
            0x00dd_8fe0,
            hkiarchive_record::hk_i_archive_read_array_generic(Ptr<HkIArchive>, u32, u32, i32)
        ),
        entry!(
            0x00de_9650,
            hkgeometryprocessing_face_selection::square_to_direction(u32, u32)
        ),
        entry!(
            0x00de_98c0,
            hkgeometryprocessing_face_selection::direction_to_square(u32, u32)
        ),
        entry!(0x00de_9f10,hkgeometryprocessing_face_selection::hk_geometry_processing_squared_distance_from_point_to_triangle(u32, u32, u32, u32, u32, u32) -> f32),
        entry!(0x00de_a450,hkgeometryprocessing_face_selection::segment_distance(u32, u32, u32, u32, u32, u32) -> f32),
        entry!(0x00de_a810,hkgeometryprocessing_link::the_support_search_finds_the_vertex_with_the_largest_dot_product(u32, u32, u32) -> u32),
        entry!(0x00de_a980,hkgeometryprocessing_triangle::triangle_quality(u32, u32, u32) -> f32),
        entry!(0x00de_ab10,hkgeometryprocessing_triangle::hk_geometry_processing_check_triangles_intersection(u32, u32) -> bool),
        entry!(0x00de_dbb0,hkgeometryprocessing_dispatch::sampling_keeps_points_the_shape_accepts(u32, u32, u32, u32) -> bool),
        entry!(
            0x00de_dcf0,
            hkgeometryprocessing_link::vectors_are_transposed_four_to_a_block(u32, u32)
        ),
        entry!(0x00de_df10,hkgeometryprocessing_service::the_relaxation_without_iterations_only_samples_the_shape(u32, i32, u32, i32, u32, u32) -> bool),
        entry!(0x00e4_b810,hkgsk_face_selection::find_closest_triangle_ov2(u32, u32, f32) -> i32),
        entry!(0x00e4_bbe0,hkgsk_simplex_contacts::hk_gsk_process_edge_triangle(u32, u32, u32, u32, u32, u8, u32) -> u32),
        entry!(0x00e4_c230,hkgsk_simplex_contacts::hk_gsk_handle_penetration(u32, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00e4_c730,convex_pair_havok::closest(u32, u32, u32, u32) ->u32),
        entry!(0x00e4_da90,hkgsk_dispatch::hk_gsk_check_triangle_boundaries_1(u32, u32, u32, u32) -> u32),
    ]
}

crate::image! {
    pub struct HkIArchive / HkIArchiveImage: 0x10 {
        0x0 reserved_0: [u8; 8],
        0x08 reader: Ptr = u32,
        0x0c swapBytes: bool,
        0xd reserved_d: [u8; 3],
    }
}

fn quiet_bits(bits: u32) -> u32 {
    if f32::from_bits(bits).is_nan() {
        bits | 0x0040_0000
    } else {
        bits
    }
}

fn quiet(value: f32) -> f32 {
    f32::from_bits(quiet_bits(value.to_bits()))
}
