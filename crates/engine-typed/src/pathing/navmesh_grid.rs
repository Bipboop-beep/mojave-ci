//! `NavMeshGrid::Load` (`0069da40`): the search grid read from a navmesh's chunk.

use engine_core::prelude::*;
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `NavMeshGrid` (Xbox PDB), 0x28 bytes: the search grid, embedded in the
    /// mesh at [`MESH_GRID_OFFSET`]. `GridData` is an array of
    /// `iGridSize * iGridSize` 16-byte `BSSimpleArray<unsigned short>`, one
    /// per cell, listing the triangles that touch the cell.
    pub struct NavMeshGrid: 0x28 {
        /// `iGridSize` (Xbox PDB): cells per side.
        0x00 iGridSize: u32,
        /// `fColumnSectionLen` (Xbox PDB).
        0x04 fColumnSectionLen: f32,
        /// `fRowSectionLen` (Xbox PDB).
        0x08 fRowSectionLen: f32,
        /// `GridBoundsMin.x` (Xbox PDB).
        0x0C GridBoundsMin_x: f32,
        /// `GridBoundsMin.y` (Xbox PDB).
        0x10 GridBoundsMin_y: f32,
        /// `GridBoundsMin.z` (Xbox PDB).
        0x14 GridBoundsMin_z: f32,
        /// `GridBoundsMax.x` (Xbox PDB).
        0x18 GridBoundsMax_x: f32,
        /// `GridBoundsMax.y` (Xbox PDB).
        0x1C GridBoundsMax_y: f32,
        /// `GridBoundsMax.z` (Xbox PDB).
        0x20 GridBoundsMax_z: f32,
        /// `GridData` (Xbox PDB): the cell array.
        0x24 GridData: Ptr,
    }
}

/// `00ec782f(array, element size, count, constructor, destructor)`: the
/// compiler's vector constructor iterator (callee cleans the stack).
const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;
/// `006917d0(this)`: constructor of a cell.
const CELL_CONSTRUCT: u32 = 0x0069_17d0;
/// `00691800(this)`: destructor of a cell.
const CELL_DESTRUCT: u32 = 0x0069_1800;

/// Size in bytes of the grid header read from the file: `iGridSize` and the
/// eight floats up to `GridBoundsMax` (the grid pointer is not part of it).
const HEADER_SIZE: u32 = 0x24;
/// Size in bytes of one cell.
const CELL_SIZE: u32 = 0x10;

/// Bytes the game asks for to hold the count word and `cells` cells: the
/// product with 16 plus 4, or `0xFFFFFFFF` when either step overflows.
fn allocation_bytes(cells: u32) -> u32 {
    cells
        .checked_mul(CELL_SIZE)
        .and_then(|bytes| bytes.checked_add(4))
        .unwrap_or(u32::MAX)
}

/// The 16-bit value at `address`, copied to a local (dc4f, dc52) that is swapped when `file`
/// has the other byte order (asked again for each value; dc78, dc7c): the word in the chunk stays as it was.
fn read_short(e: &mut Engine, address: u32, file: Ptr) -> u16 {
    let value = e.mem.u16(address);
    if !typed_call!(
        crate::forms::FAMILY,
        0x0040_1680,
        crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(file))
    )
    .into_ret()
    .bool()
    {
        return value;
    }
    e.with_stack(4, |e, local| {
        e.mem.set_u16(local.addr(), value);
        typed_call!(
            crate::magic::FAMILY,
            0x0040_7a90,
            crate::magic::effect_setting::swap_half(e, crate::word_as(local), crate::word_as(0u32))
        );
        e.mem.u16(local.addr())
    })
}

/// The address of cell `index`: the game reads `GridData` for each use.
fn cell_address(e: &Engine, this: Ptr<NavMeshGrid>, index: u32) -> u32 {
    e.get(this, NavMeshGrid::GridData)
        .addr()
        .wrapping_add(index.wrapping_mul(CELL_SIZE))
}

// Typed from 0069da40
/// `NavMeshGrid::Load`: header and cells from a navmesh chunk. The file's byte order is asked
/// again for every value, and the cell array is read from the grid at each use.
pub fn fn_0069da40(
    e: &mut Engine,
    this: Ptr<NavMeshGrid>,
    data: u32,
    _unused_2: u32,
    file: Ptr,
) -> bool {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(this),
            crate::word_as(data),
            crate::word_as(HEADER_SIZE)
        )
    );
    let swaps = typed_call!(
        crate::forms::FAMILY,
        0x0040_1680,
        crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(file))
    )
    .into_ret()
    .bool();
    if swaps {
        for word in 0..9u32 {
            typed_call!(
                crate::crt::FAMILY,
                0x0040_1080,
                crate::crt::game_wrappers::swap_word_in_place(
                    e,
                    crate::word_as(this.addr().wrapping_add(4 * word)),
                    crate::word_as(0u32)
                )
            );
        }
    }
    let grid_size = e.get(this, NavMeshGrid::iGridSize);
    if grid_size == 0 {
        e.set(this, NavMeshGrid::GridData, Ptr::NULL);
        return false;
    }
    let cells = grid_size.wrapping_mul(grid_size);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(allocation_bytes(cells)))
    )
    .into_ret()
    .u32();
    let grid = if block == 0 {
        0
    } else {
        e.mem.set_u32(block, cells);
        e.call(
            VECTOR_CONSTRUCT,
            &args![
                block.wrapping_add(4),
                CELL_SIZE,
                cells,
                CELL_CONSTRUCT,
                CELL_DESTRUCT
            ],
        );
        block.wrapping_add(4)
    };
    e.set(this, NavMeshGrid::GridData, Ptr::new(grid));
    let mut cursor = data.wrapping_add(HEADER_SIZE);
    for cell_index in 0..cells {
        // The file's byte order is asked for again for each cell and for its triangles.
        let count = read_short(e, cursor, file);
        cursor = cursor.wrapping_add(2);
        let cell = cell_address(e, this, cell_index);
        typed_call!(
            crate::pathing::FAMILY,
            0x005e_ee80,
            crate::pathing::navmesh_loadsave::unsigned_short_set_size(
                e,
                crate::word_as(cell),
                crate::word_as(u32::from(count)),
                crate::word_as(1u32)
            )
        );
        if count > 0 {
            if typed_call!(
                crate::forms::FAMILY,
                0x0040_1680,
                crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                    e,
                    crate::word_as(file)
                )
            )
            .into_ret()
            .bool()
            {
                for triangle in 0..count {
                    let address = cursor.wrapping_add(u32::from(triangle) * 2);
                    typed_call!(
                        crate::magic::FAMILY,
                        0x0040_7a90,
                        crate::magic::effect_setting::swap_half(
                            e,
                            crate::word_as(address),
                            crate::word_as(0u32)
                        )
                    );
                }
            }
            let cell = cell_address(e, this, cell_index);
            let destination = typed_call!(
                crate::forms::FAMILY,
                0x005e_eda0,
                crate::forms::unplaced_a_005::recipes_ragdoll::simple_array_elem_2(
                    e,
                    crate::word_as(cell),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            let size = u32::from(count) * 2;
            typed_call!(
                crate::crt::FAMILY,
                0x0040_1460,
                crate::crt::mem::memcpy_wrapper(
                    e,
                    crate::word_as(destination),
                    crate::word_as(cursor),
                    crate::word_as(size)
                )
            );
            cursor = cursor.wrapping_add(size);
        }
    }
    true
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x0069_da40,
        fn_0069da40(Ptr<NavMeshGrid>, u32, u32, Ptr) -> bool
    )]
}
