//! Havok matrix and memory ops in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkmap_dispatch;
pub mod hkmap_geometry;
pub mod hkmap_group;
pub mod hkmap_link;
pub mod hkmap_map_storage;
pub mod hkmathtypes_computation;
pub mod hkmathtypes_streaming;
pub mod hkmathutil_callback;
pub mod hkmatrix3_dispatch;
pub mod hkmatrix3_link;
pub mod hkmatrix3_numeric;
pub mod hkmatrix3_sdk;
pub mod hkmatrix3_service;
pub mod hkmatrix3_state;
pub mod hkmatrix3_vector;
pub mod hkmemoryallocator_object;
pub mod hkmemorymeshshape_dispatch;
pub mod hkmemorymeshshape_object;
pub mod hkmemorymeshshape_sdk;
pub mod hkmemoryrouter_sdk;
pub mod hkmemorystreamreader_object;
pub mod hkmemorystreamreader_sdk;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c8_5620,hkmemoryrouter_sdk::hk_memory_router_aligned_alloc(u32, u32, u32) -> u32),
        entry!(0x00cb_17f0,hkmap_group::size_helpers(i32) -> u32),
        entry!(
            0x00cb_1830,
            hkmap_group::hk_map_base_u32_construct(Ptr<HkMapBase>, u32, u32) -> Ptr<HkMapBase>
        ),
        entry!(
            0x00cb_1870,
            hkmap_map_storage::hk_map_base_u32_insert(Ptr<HkMapBase>, Ptr, u32, u32)
        ),
        entry!(
            0x00cb_18f0,
            hkmap_group::hk_map_base_u32_find_key(Ptr<HkMapBase>, u32) -> u32
        ),
        entry!(
            0x00cb_1930,
            hkmap_group::hk_map_base_u32_get_with_default(Ptr<HkMapBase>, u32, u32) -> u32
        ),
        entry!(
            0x00cb_19b0,
            hkmap_group::hk_map_base_u32_remove(Ptr<HkMapBase>, u32)
        ),
        entry!(
            0x00cb_1a60,
            hkmap_group::clear_empties_the_slots_and_keeps_the_ownership_flag(Ptr<HkMapBase>)
        ),
        entry!(
            0x00cb_1ac0,
            hkmap_map_storage::hk_map_base_u32_resize_table(Ptr<HkMapBase>, Ptr, i32)
        ),
        entry!(
            0x00cb_1bc0,
            hkmap_geometry::hk_map_base_insert(Ptr<HkMapBase>, Ptr, u32, u32, u32, u32)
        ),
        entry!(
            0x00cb_1cb0,
            hkmap_group::hk_map_base_u64_get_with_default(
                Ptr<HkMapBase>,
                u32,
                u32,
                u32,
                u32,
            ) -> u64
        ),
        entry!(
            0x00cb_1d20,
            hkmap_dispatch::remove_moves_displaced_elements_back(Ptr<HkMapBase>, u32)
        ),
        entry!(
            0x00cb_1e70,
            hkmap_link::hk_map_base_resize_table(Ptr<HkMapBase>, Ptr, i32)
        ),
        entry!(
            0x00cb_1f40,
            hkmap_group::hk_map_base_u32_find_or_insert_key(Ptr<HkMapBase>, Ptr, u32, u32) -> u32
        ),
        entry!(
            0x00cb_1fe0,
            hkmap_group::hk_map_base_u32_reserve(Ptr<HkMapBase>, Ptr, i32)
        ),
        entry!(
            0x00cb_2030,
            hkmap_group::hk_map_base_u64_reserve(Ptr<HkMapBase>, Ptr, i32)
        ),
        entry!(
            0x00cb_f1e0,
            hkmemoryallocator_object::hk_memory_allocator_block_alloc_batch(Ptr, Ptr, i32, u32)
        ),
        entry!(
            0x00cb_f220,
            hkmemoryallocator_object::hk_memory_allocator_block_free_batch(Ptr, Ptr, i32, u32)
        ),
        entry!(0x00cb_fd80,hkmathtypes_streaming::hk_math_hk_floor(f32) -> f32),
        entry!(0x00cb_fe20,hkmathtypes_computation::hk_math_hk_floor_to_int(f32) -> i32),
        entry!(0x00cb_fef0,hkmathtypes_computation::hk_math_hk_float_to_int(f32) -> i32),
        entry!(0x00cb_ff80,hkmathtypes_computation::hk_math_atan2f_approximation(f32, f32) -> f32),
        entry!(
            0x00cd_4bf0,
            hkmatrix3_vector::matrix_transpose_times_matrix(Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00cd_4c70,
            hkmatrix3_sdk::columns_scaled_by_lane_zero_of_a_vector(Ptr, Ptr)
        ),
        entry!(
            0x00cd_4d40,
            hkmatrix3_sdk::hk_matrix3_set_mul(Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00cd_4d90,
            hkmatrix3_sdk::add_mul_adds_the_scaled_columns(Ptr, Ptr, Ptr)
        ),
        entry!(0x00cd_4f10,hkmatrix3_service::hk_matrix3_invert(Ptr, f32) -> u32),
        entry!(
            0x00cd_5050,
            hkmatrix3_dispatch::hk_matrix3_invert_symmetric(Ptr)
        ),
        entry!(0x00cd_5140, hkmatrix3_sdk::hk_matrix3_add(Ptr, Ptr)),
        entry!(0x00cd_5180, hkmatrix3_state::hk_matrix3_sub(Ptr, Ptr)),
        entry!(
            0x00cd_5270,
            hkmatrix3_dispatch::jacobi_rotation_of_a_nonzero_element(u32, u32, Ptr, Ptr)
        ),
        entry!(
            0x00cd_5400,
            hkmatrix3_numeric::largest_element_above_the_diagonal(Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00cd_54d0,
            hkmatrix3_dispatch::rotation_matrix_from_a_record(Ptr, Ptr)
        ),
        entry!(
            0x00cd_55b0,
            hkmatrix3_dispatch::hk_matrix3_set_mul_ov2(Ptr, Ptr, Ptr)
        ),
        entry!(0x00cd_56c0,hkmatrix3_link::diagonalising_a_symmetric_matrix(Ptr, Ptr, Ptr, i32, f32) -> u32),
        entry!(
            0x00d7_2e90,
            hkmathutil_callback::hk_math_util_decompose_4x4_col_transform(
                u32,
                Ptr<HkMathUtilDecomposition>,
            )
        ),
        entry!(0x00e0_5a80,hkmemorystreamreader_sdk::hk_memory_stream_reader_read(Ptr, Ptr, i32) -> i32),
        entry!(0x00e0_5af0,hkmemorystreamreader_object::hk_memory_stream_reader_skip(Ptr, i32) -> i32),
        entry!(
            0x00e4_a040,
            hkmemorymeshshape_sdk::hk_memory_mesh_shape_lock_section(Ptr, u32, u32, Ptr)
        ),
        entry!(
            0x00e4_a0c0,
            hkmemorymeshshape_object::hk_memory_mesh_shape_calc_content_statistics(Ptr, Ptr, u32)
        ),
        entry!(
            0x00e4_a460,
            hkmemorymeshshape_dispatch::hk_memory_mesh_shape_destructor(Ptr)
        ),
    ]
}

crate::image! {
    pub struct HkMapBase / HkMapBaseImage: 0xC {
        0x00 m_elem: u32,
        0x04 m_numElems: u32,
        0x08 m_hashMod: i32,
    }
}

crate::image! {
    pub struct HkMathUtilDecomposition / HkMathUtilDecompositionImage: 0x100 {
        0x0 reserved_0: [u8; 48],
        0x30 hasScale: bool,
        0x31 hasSkew: bool,
        0x32 flips: bool,
        0x33 reserved_33: [u8; 205],
    }
}
