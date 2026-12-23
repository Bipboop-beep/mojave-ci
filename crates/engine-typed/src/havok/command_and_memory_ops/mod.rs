//! Havok command and memory ops in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkcolor_service;
pub mod hkcommandrouter_packfile_records;
pub mod hkcpujobthreadpool_dispatch;
pub mod hkcpujobthreadpool_link;
pub mod hkcpujobthreadpool_object;
pub mod hkcpujobthreadpool_query;
pub mod hkcpujobthreadpool_service;
pub mod hkcrc32streamwriter_service;
pub mod hkdeepcopier_object_copy;
pub mod hkdefaulterror_callback;
pub mod hkdefaulterror_dispatch;
pub mod hkdisplayaabb_collection;
pub mod hkdisplayaabb_object;
pub mod hkdisplayaabb_sdk;
pub mod hkdisplaybox_collection;
pub mod hkdisplaybox_object;
pub mod hkdisplaybox_sdk;
pub mod hkdisplaycapsule_sdk;
pub mod hkdisplaycone_dispatch;
pub mod hkdisplaycone_service;
pub mod hkdisplayconvex_group;
pub mod hkdisplayconvex_vector;
pub mod hkdisplaycylinder_state;
pub mod hkdisplaycylinder_vector;
pub mod hkdisplayplane_contact;
pub mod hkdisplayplane_link;
pub mod hkdisplayplane_vector;
pub mod hkdisplaysemicircle_dispatch;
pub mod hkdisplaysemicircle_service;
pub mod hkdisplayserializeistream_dispatch;
pub mod hkdisplayserializeistream_group;
pub mod hkdisplayserializeistream_service;
pub mod hkdisplayserializeostream_vector;
pub mod hkdisplaysphere_link;
pub mod hkdisplaysphere_object;
pub mod hkfreelist_dispatch;
pub mod hkfreelist_link;
pub mod hkfreelist_sdk;
pub mod hkfreelist_service;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ca_bb30,hkcolor_service::hk_color_rgb_from_floats(f32, f32, f32, f32) -> u32),
        entry!(0x00d2_2dc0,hkdisplaycapsule_sdk::hk_display_capsule_construct(Ptr, Ptr, Ptr, f32, u32, u32) -> Ptr),
        entry!(
            0x00d2_b3e0,
            hkdefaulterror_dispatch::hk_default_error_show_message(
                Ptr, u32, u32, u32, u32, u32, u8
            )
        ),
        entry!(0x00d2_b4f0,hkdefaulterror_callback::hk_default_error_message(Ptr, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00d2_ce50,hkcpujobthreadpool_dispatch::stop_last_thread_signals_waits_and_closes_it(Ptr) -> u32),
        entry!(
            0x00d2_ce90,
            hkcpujobthreadpool_dispatch::hk_cpu_job_thread_pool_wait_for_completion(Ptr)
        ),
        entry!(
            0x00d2_ced0,
            hkcpujobthreadpool_object::hk_cpu_job_thread_pool_clear_timer_data(Ptr)
        ),
        entry!(
            0x00d2_cf00,
            hkcpujobthreadpool_service::hk_cpu_job_thread_pool_destruct(Ptr)
        ),
        entry!(0x00d2_cfb0,hkcpujobthreadpool_object::hk_worker_thread_func(Ptr) -> u32),
        entry!(0x00d2_d110,hkcpujobthreadpool_service::construct_starts_the_threads_with_ideal_processors_from_the_thread_number(Ptr, Ptr) -> Ptr),
        entry!(0x00d2_d240,hkcpujobthreadpool_query::add_thread_sets_up_the_next_record_and_raises_the_count(Ptr) -> u32),
        entry!(
            0x00d2_d2c0,
            hkcpujobthreadpool_object::hk_cpu_job_thread_pool_append_timer_data(Ptr, Ptr, u32)
        ),
        entry!(
            0x00d2_d330,
            hkcpujobthreadpool_link::hk_cpu_job_thread_pool_set_num_threads(Ptr, i32)
        ),
        entry!(0x00d5_8510,hkdisplaycylinder_vector::hk_display_cylinder_constructor(Ptr, Ptr, Ptr, f32, i32, i32) -> Ptr),
        entry!(
            0x00d5_8590,
            hkdisplaycylinder_state::hk_display_cylinder_build_geometry(Ptr)
        ),
        entry!(0x00db_7810,hkcrc32streamwriter_service::hk_crc32_stream_writer_write(Ptr, Ptr, i32) -> i32),
        entry!(
            0x00dd_72f0,
            hkfreelist_dispatch::hk_free_list_walk_memory_block_list(Ptr, u32, u32, u32, u32)
        ),
        entry!(
            0x00dd_7480,
            hkfreelist_sdk::hk_free_list_get_blocks(Ptr, Ptr, u32)
        ),
        entry!(0x00dd_7540,hkfreelist_service::hk_free_list_add_space(Ptr) -> u32),
        entry!(0x00dd_7680,hkfreelist_sdk::hk_free_list_find_garbage(Ptr) -> u32),
        entry!(
            0x00dd_78f0,
            hkfreelist_link::hk_free_list_walk_memory(Ptr, u32, u32, u32)
        ),
        entry!(
            0x00dd_9660,
            hkcommandrouter_packfile_records::hk_command_router_consume_commands(Ptr, Ptr, Ptr)
        ),
        entry!(0x00dd_a740,hkdisplayserializeostream_vector::hk_display_serialize_o_stream_write_transform(Ptr, u32) -> u32),
        entry!(
            0x00dd_ac80,
            hkdisplayserializeistream_dispatch::hk_display_serialize_i_stream_read_transform(
                Ptr, Ptr
            )
        ),
        entry!(
            0x00dd_acd0,
            hkdisplayserializeistream_service::hk_display_serialize_i_stream_read_geometry(
                Ptr, Ptr
            )
        ),
        entry!(
            0x00dd_ada0,
            hkdisplayserializeistream_group::hk_display_serialize_i_stream_read_display_geometry(
                Ptr, Ptr
            )
        ),
        entry!(
            0x00de_1170,
            hkdisplayaabb_sdk::hk_display_aabb_set_extents(Ptr, Ptr, Ptr)
        ),
        entry!(0x00de_1190,hkdisplayaabb_sdk::construct_with_extents_copies_them_word_by_word(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00de_1210,hkdisplayaabb_sdk::hk_display_aabb_construct(Ptr) -> Ptr),
        entry!(
            0x00de_1260,
            hkdisplayaabb_object::hk_display_aabb_get_wireframe_geometry(Ptr, Ptr, u32)
        ),
        entry!(
            0x00de_15c0,
            hkdisplayaabb_collection::hk_display_aabb_build_geometry(Ptr)
        ),
        entry!(0x00de_1d20,hkdisplayconvex_group::hk_display_convex_constructor(Ptr, Ptr) -> Ptr),
        entry!(
            0x00de_1d70,
            hkdisplayconvex_vector::hk_display_convex_get_wireframe_geometry(Ptr, Ptr, u32)
        ),
        entry!(0x00de_1f50,hkdisplaybox_sdk::hk_display_box_construct(Ptr, Ptr) -> Ptr),
        entry!(0x00de_1fc0,hkdisplaybox_sdk::hk_display_box_construct_ov2(Ptr) -> Ptr),
        entry!(
            0x00de_2010,
            hkdisplaybox_sdk::set_half_extents_and_transform_copies_the_five_vectors(Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00de_2050,
            hkdisplaybox_object::hk_display_box_get_wireframe_geometry(Ptr, Ptr, u32)
        ),
        entry!(
            0x00de_2190,
            hkdisplaybox_collection::hk_display_box_build_geometry(Ptr)
        ),
        entry!(
            0x00de_4af0,
            hkdisplaysemicircle_dispatch::hk_display_semi_circle_generate_points(
                Ptr<HkDisplaySemiCircle>,
                Ptr,
            )
        ),
        entry!(
            0x00de_4c40,
            hkdisplaysemicircle_service::hk_display_semi_circle_get_wireframe_geometry(
                Ptr<HkDisplaySemiCircle>,
                Ptr,
                u32,
            )
        ),
        entry!(
            0x00de_4d20,
            hkdisplaysemicircle_service::hk_display_semi_circle_build_geometry(
                Ptr<HkDisplaySemiCircle>,
            )
        ),
        entry!(0x00de_4e20,hkdisplayplane_contact::hk_display_plane_create_plane_points(Ptr, Ptr) -> Ptr),
        entry!(0x00de_4f20,hkdisplayplane_vector::builds_the_header_and_copies_the_vectors(Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00de_4ff0,hkdisplayplane_vector::builds_the_header_and_zeroes_the_vectors(Ptr) -> Ptr),
        entry!(
            0x00de_5050,
            hkdisplayplane_link::hk_display_plane_get_wireframe_geometry(Ptr, Ptr, u32)
        ),
        entry!(
            0x00de_5110,
            hkdisplayplane_link::hk_display_plane_build_geometry(Ptr)
        ),
        entry!(
            0x00de_54b0,
            hkdisplaycone_dispatch::hk_display_cone_generate_cone_vertices(Ptr, Ptr)
        ),
        entry!(
            0x00de_57a0,
            hkdisplaycone_service::hk_display_cone_build_geometry(Ptr)
        ),
        entry!(
            0x00de_58c0,
            hkdisplaycone_service::hk_display_cone_get_wireframe_geometry(Ptr, Ptr, u32)
        ),
        entry!(0x00e0_af50,hkdisplaysphere_object::hk_display_sphere_constructor(Ptr, Ptr, u32, u32) -> Ptr),
        entry!(
            0x00e0_afe0,
            hkdisplaysphere_link::subdivide_recursive(u32, u32, f32, f32)
        ),
        entry!(
            0x00e0_b360,
            hkdisplaysphere_link::hk_display_sphere_build_geometry(Ptr)
        ),
        entry!(0x00e4_afe0,hkdeepcopier_object_copy::hk_deep_copier_deep_copy(Ptr, Ptr, Ptr, Ptr, Ptr, u32) -> Ptr),
    ]
}

crate::image! {
    pub struct Vector / VectorImage: 0x10 {
        0x0 reserved_0: [u8; 16],
    }
}

crate::image! {
    pub struct HkDisplaySemiCircle / HkDisplaySemiCircleImage: 0xa0 {
        0x0 reserved_0: [u8; 8],
        0x08 geometry: Ptr = u32,
        0xc reserved_c: [u8; 100],
        0x70 startDirection: Inline<Vector> = [u8; 16],
        0x80 center: Inline<Vector> = [u8; 16],
        0x90 startAngle: f32,
        0x94 endAngle: f32,
        0x98 radius: f32,
        0x9c segments: i32,
    }
}
