//! `NiTriShapeData`: constructors, triangle/strip accessors, equality, shared-normal memory
//! blocks, destructors, binary streaming and viewer strings.

use super::helpers::{
    append_slot_viewer_text, low_u16, ni_alloc, ni_free, ni_sized_delete, stream_io_one,
    viewer_class_name, viewer_ptr, viewer_u32,
};
use super::tri_based_geom_data;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiTriShapeData` vtable, RTTI record and size.
const TRI_SHAPE_DATA_VTABLE: u32 = 0x0109_dac4;
const TRI_SHAPE_DATA_RTTI: u32 = 0x011f_4a88;
const TRI_SHAPE_DATA_SIZE: u32 = 0x58;

/// `NiTriShapeData` field offsets.
const TRIANGLES_OFFSET: u32 = 0x40;
const TRI_LIST_LENGTH_OFFSET: u32 = 0x44;
const TRI_LIST_OFFSET: u32 = 0x48;
const SHARED_NORMALS_OFFSET: u32 = 0x4c;
const SHARED_NORMALS_SIZE_OFFSET: u32 = 0x50;
const SNA_MEMORY_BLOCKS_OFFSET: u32 = 0x54;

/// `NiTriShapeData::SharedNormalArray` (8 bytes) and `SNAMemBlock` (0x14 bytes) layout.
const SHARED_NORMAL_ENTRY_SIZE: u32 = 8;
const SNA_BLOCK_SIZE: u32 = 0x14;
const SNA_BLOCK_CURSOR_OFFSET: u32 = 0x04;
const SNA_BLOCK_CAPACITY_OFFSET: u32 = 0x08;
const SNA_BLOCK_FREE_OFFSET: u32 = 0x0c;
const SNA_BLOCK_NEXT_OFFSET: u32 = 0x10;

/// Overridable memory manager (`HeapReplacer`) singleton and methods.
const MEMORY_MANAGER_OBJECT: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;

/// Element constructor address passed to `eh_vector_constructor_iterator`.
const SHARED_NORMAL_ARRAY_CONSTRUCT: u32 = 0x00a7_b870;

/// `NiStream` version offset and threshold adding the triangle-list presence byte.
const STREAM_VERSION_OFFSET: u32 = 0xd8;
const VERSION_HAS_TRIANGLES_FLAG: u32 = 0x0a00_0111;

/// Viewer-string labels.
const TEXT_TRI_LIST_LENGTH: u32 = 0x0109_db88;
const TEXT_TRI_LIST: u32 = 0x0109_db78;

fn new_sna_memory_block(e: &mut Engine, entries: u32) -> u32 {
    let block = e
        .call(
            MEMORY_MANAGER_ALLOCATE,
            &args![MEMORY_MANAGER_OBJECT, SNA_BLOCK_SIZE],
        )
        .u32();
    if block == 0 {
        return 0;
    }
    let memory = ni_alloc(e, entries.wrapping_mul(2));
    e.mem.set_u32(block, memory);
    e.mem.set_u32(block + SNA_BLOCK_CURSOR_OFFSET, memory);
    e.mem.set_u32(block + SNA_BLOCK_CAPACITY_OFFSET, entries);
    e.mem.set_u32(block + SNA_BLOCK_FREE_OFFSET, entries);
    e.mem.set_u32(block + SNA_BLOCK_NEXT_OFFSET, 0);
    block
}

// Typed from 00a7b630
#[allow(clippy::too_many_arguments)]
pub fn construct_with_arrays(
    e: &mut Engine,
    this: Ptr,
    vertex_count: u32,
    vertices: u32,
    normals: u32,
    colors: u32,
    textures: u32,
    texture_sets: u32,
    data_flags: u32,
    triangle_count: u32,
    triangles: u32,
) -> Ptr {
    typed_call!(
        crate::geometry::FAMILY,
        0x00a8_a920,
        crate::geometry::nimain_objects::tri_based_geom_data_construct(
            e,
            this,
            vertex_count,
            vertices,
            normals,
            colors,
            textures,
            texture_sets,
            data_flags,
            triangle_count
        )
    );
    let base = this.addr();
    let length = u32::from(e.mem.u16(base + TRIANGLES_OFFSET)) * 3;
    e.mem.set_u32(base + TRI_LIST_OFFSET, triangles);
    e.mem.set_u32(base + SHARED_NORMALS_OFFSET, 0);
    e.mem.set_u32(base + SNA_MEMORY_BLOCKS_OFFSET, 0);
    e.mem.set_u32(base, TRI_SHAPE_DATA_VTABLE);
    e.mem.set_u32(base + TRI_LIST_LENGTH_OFFSET, length);
    e.mem.set_u16(base + SHARED_NORMALS_SIZE_OFFSET, 0);
    this
}

// Typed from 00a7b690
pub fn construct_default(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00a8_a970,
        tri_based_geom_data::construct(e, this)
    );
    let base = this.addr();
    e.mem.set_u32(base + TRI_LIST_LENGTH_OFFSET, 0);
    e.mem.set_u32(base + TRI_LIST_OFFSET, 0);
    e.mem.set_u32(base + SHARED_NORMALS_OFFSET, 0);
    e.mem.set_u32(base + SNA_MEMORY_BLOCKS_OFFSET, 0);
    e.mem.set_u32(base, TRI_SHAPE_DATA_VTABLE);
    e.mem.set_u16(base + SHARED_NORMALS_SIZE_OFFSET, 0);
    this
}

// Typed from 00a7b6c0
pub fn replace_triangles(e: &mut Engine, this: Ptr, triangle_count: u32, triangles: u32) {
    let base = this.addr();
    let old = e.mem.u32(base + TRI_LIST_OFFSET);
    if triangles != old && old != 0 {
        ni_free(e, old);
    }
    let count = low_u16(triangle_count);
    e.mem.set_u16(base + TRIANGLES_OFFSET, count);
    e.mem.set_u32(base + TRI_LIST_OFFSET, triangles);
    e.mem
        .set_u32(base + TRI_LIST_LENGTH_OFFSET, u32::from(count) * 3);
}

// Typed from 00a7b700
pub fn set_triangles(e: &mut Engine, this: Ptr, triangle_count: u32, triangles: u32) {
    let base = this.addr();
    let count = low_u16(triangle_count);
    e.mem.set_u16(base + TRIANGLES_OFFSET, count);
    e.mem
        .set_u32(base + TRI_LIST_LENGTH_OFFSET, u32::from(count) * 3);
    e.mem.set_u32(base + TRI_LIST_OFFSET, triangles);
}

// Typed from 00a7b720
pub fn get_triangle_indices(
    e: &mut Engine,
    this: Ptr,
    triangle: u32,
    first: Ptr,
    second: Ptr,
    third: Ptr,
) {
    let index = u32::from(low_u16(triangle)) * 3;
    for (offset, out) in [(0u32, first), (1, second), (2, third)] {
        let list = e.mem.u32(this.addr() + TRI_LIST_OFFSET);
        let value = e.mem.u16(list.wrapping_add((index + offset) * 2));
        e.mem.set_u16(out.addr(), value);
    }
}

// Typed from 00a7b760
pub fn get_strip_data(
    e: &mut Engine,
    this: Ptr,
    strips: u32,
    strip_lengths: u32,
    tri_list: u32,
    tri_list_length: u32,
) {
    let base = this.addr();
    let triangles = e.mem.u16(base + TRIANGLES_OFFSET);
    e.mem.set_u16(strips, triangles);
    e.mem.set_u32(strip_lengths, 0);
    let list = e.mem.u32(base + TRI_LIST_OFFSET);
    e.mem.set_u32(tri_list, list);
    let triangles = u32::from(e.mem.u16(base + TRIANGLES_OFFSET));
    e.mem.set_u32(tri_list_length, triangles * 3);
}

// Typed from 00a7b7e0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let base_equal = typed_call!(
        super::FAMILY,
        0x00a8_a9c0,
        tri_based_geom_data::is_equal(e, this, other)
    );
    if !base_equal {
        return false;
    }
    let length = e.mem.u32(this.addr() + TRI_LIST_LENGTH_OFFSET);
    if length != e.mem.u32(other.addr() + TRI_LIST_LENGTH_OFFSET) {
        return false;
    }
    let mut theirs = e.mem.u32(other.addr() + TRI_LIST_OFFSET);
    let mut mine = e.mem.u32(this.addr() + TRI_LIST_OFFSET);
    let mut bytes = length.wrapping_add(length);
    while bytes >= 4 {
        if e.mem.u32(mine) != e.mem.u32(theirs) {
            return false;
        }
        bytes -= 4;
        theirs = theirs.wrapping_add(4);
        mine = mine.wrapping_add(4);
    }
    for i in 0..bytes {
        if e.mem.u8(theirs.wrapping_add(i)) != e.mem.u8(mine.wrapping_add(i)) {
            return false;
        }
    }
    true
}

// Typed from 00a7b870
pub fn construct_shared_normal_entry(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u16(this.addr(), 0);
    e.mem.set_u32(this.addr() + 4, 0);
    this
}

// Typed from 00a7b880
pub fn delete_sna_memory_block(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let memory = e.mem.u32(this.addr());
    ni_free(e, memory);
    let next = e.mem.u32(this.addr() + SNA_BLOCK_NEXT_OFFSET);
    if next != 0 {
        typed_call!(
            super::FAMILY,
            0x00a7_b880,
            delete_sna_memory_block(e, Ptr::new(next), 1)
        );
    }
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER_OBJECT, this]);
    }
    this
}

// Typed from 00a7b8c0
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let list = e.mem.u32(base + TRI_LIST_OFFSET);
    e.mem.set_u32(base, TRI_SHAPE_DATA_VTABLE);
    if list != 0 {
        ni_free(e, list);
    }
    let blocks = e.mem.u32(base + SNA_MEMORY_BLOCKS_OFFSET);
    if blocks != 0 {
        let memory = e.mem.u32(blocks);
        ni_free(e, memory);
        let next = e.mem.u32(blocks + SNA_BLOCK_NEXT_OFFSET);
        if next != 0 {
            typed_call!(
                super::FAMILY,
                0x00a7_b880,
                delete_sna_memory_block(e, Ptr::new(next), 1)
            );
        }
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER_OBJECT, blocks]);
    }
    let shared = e.mem.u32(base + SHARED_NORMALS_OFFSET);
    e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER_OBJECT, shared]);
    typed_call!(
        crate::geometry::FAMILY,
        0x00a8_a990,
        crate::geometry::nimain_objects::tri_based_geom_data_destruct(e, this)
    );
}

// Typed from 00a7b920
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00a7_b8c0, destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), TRI_SHAPE_DATA_SIZE);
    }
    this
}

// Typed from 00a7b940
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a8_aa30,
        tri_based_geom_data::load_binary(e, this, stream)
    );
    e.with_stack(0x14, |e, locals| {
        let l = locals.addr();
        let argument = l;
        e.mem.set_u32(argument, stream.addr());
        stream_io_one(e, stream, false, base + TRI_LIST_LENGTH_OFFSET, 4, l + 8, 4);
        if e.mem.u32(stream.addr() + STREAM_VERSION_OFFSET) >= VERSION_HAS_TRIANGLES_FLAG {
            stream_io_one(e, stream, false, argument, 1, l + 8, 1);
        } else {
            e.mem.set_u8(argument, 1);
        }
        if e.mem.u8(argument) != 0 {
            let length = e.mem.u32(base + TRI_LIST_LENGTH_OFFSET);
            if length != 0 {
                let list = ni_alloc(e, length.wrapping_mul(2));
                let bytes = e.mem.u32(base + TRI_LIST_LENGTH_OFFSET).wrapping_mul(2);
                e.mem.set_u32(base + TRI_LIST_OFFSET, list);
                stream_io_one(e, stream, false, list, bytes, l + 8, 2);
            }
        }
        stream_io_one(
            e,
            stream,
            false,
            base + SHARED_NORMALS_SIZE_OFFSET,
            2,
            l + 8,
            2,
        );
        let count_u16 = e.mem.u16(base + SHARED_NORMALS_SIZE_OFFSET);
        let count = u32::from(count_u16);
        if count == 0 {
            return;
        }
        let array = e
            .call(
                MEMORY_MANAGER_ALLOCATE,
                &args![
                    MEMORY_MANAGER_OBJECT,
                    count
                        .checked_mul(SHARED_NORMAL_ENTRY_SIZE)
                        .unwrap_or(u32::MAX)
                ],
            )
            .u32();
        let array = if array != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1050,
                crate::dispatch::math::construct_array(
                    e,
                    array,
                    SHARED_NORMAL_ENTRY_SIZE,
                    i32::from(count_u16),
                    SHARED_NORMAL_ARRAY_CONSTRUCT
                )
            );
            array
        } else {
            0
        };
        e.mem.set_u32(base + SHARED_NORMALS_OFFSET, array);
        let entries = u32::from(e.mem.u16(base + SHARED_NORMALS_SIZE_OFFSET));
        let first = new_sna_memory_block(e, entries);
        e.mem.set_u32(base + SNA_MEMORY_BLOCKS_OFFSET, first);

        let mut index = 0u32;
        while low_u16(index) < e.mem.u16(base + SHARED_NORMALS_SIZE_OFFSET) {
            stream_io_one(e, stream, false, l + 4, 2, l + 0x10, 2);
            let mut entry_count = e.mem.u16(l + 4);
            let mut cursor = 0u32;
            if entry_count != 0 {
                let mut block = e.mem.u32(base + SNA_MEMORY_BLOCKS_OFFSET);
                while block != 0
                    && u32::from(entry_count) > e.mem.u32(block + SNA_BLOCK_FREE_OFFSET)
                {
                    block = e.mem.u32(block + SNA_BLOCK_NEXT_OFFSET);
                }
                if block == 0 {
                    let head = e.mem.u32(base + SNA_MEMORY_BLOCKS_OFFSET);
                    let size = e.mem.u32(head + SNA_BLOCK_CAPACITY_OFFSET).wrapping_mul(2);
                    block = new_sna_memory_block(e, size);
                    let head = e.mem.u32(base + SNA_MEMORY_BLOCKS_OFFSET);
                    e.mem.set_u32(block + SNA_BLOCK_NEXT_OFFSET, head);
                    entry_count = e.mem.u16(l + 4);
                    e.mem.set_u32(base + SNA_MEMORY_BLOCKS_OFFSET, block);
                }
                cursor = e.mem.u32(block + SNA_BLOCK_CURSOR_OFFSET);
                let free = e
                    .mem
                    .u32(block + SNA_BLOCK_FREE_OFFSET)
                    .wrapping_sub(u32::from(entry_count));
                e.mem.set_u32(block + SNA_BLOCK_FREE_OFFSET, free);
                let taken = u32::from(e.mem.u16(l + 4));
                e.mem.set_u32(
                    block + SNA_BLOCK_CURSOR_OFFSET,
                    cursor.wrapping_add(taken * 2),
                );
                let bytes = u32::from(e.mem.u16(l + 4)) * 2;
                stream_io_one(e, stream, false, cursor, bytes, l + 0x10, 2);
                entry_count = e.mem.u16(l + 4);
            }
            let shared = e.mem.u32(base + SHARED_NORMALS_OFFSET);
            let slot = shared.wrapping_add(u32::from(low_u16(index)) * SHARED_NORMAL_ENTRY_SIZE);
            let (stored_count, stored_pointer) = if entry_count != 0 && cursor != 0 {
                (entry_count, cursor)
            } else {
                (0, 0)
            };
            e.mem.set_u32(slot + 4, stored_pointer);
            index = index.wrapping_add(1);
            e.mem.set_u16(slot, stored_count);
        }
    });
}

// Typed from 00a7bbe0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a8_aa70,
        tri_based_geom_data::save_binary(e, this, stream)
    );
    e.with_stack(0x10, |e, locals| {
        let l = locals.addr();
        let argument = l;
        e.mem.set_u32(argument, stream.addr());
        stream_io_one(e, stream, true, base + TRI_LIST_LENGTH_OFFSET, 4, l + 8, 4);
        let has_list = e.mem.u32(base + TRI_LIST_OFFSET) != 0;
        e.mem.set_u8(argument, u8::from(has_list));
        stream_io_one(e, stream, true, argument, 1, l + 8, 1);
        if e.mem.u8(argument) != 0 {
            let bytes = e.mem.u32(base + TRI_LIST_LENGTH_OFFSET).wrapping_mul(2);
            let list = e.mem.u32(base + TRI_LIST_OFFSET);
            stream_io_one(e, stream, true, list, bytes, l + 8, 2);
        }
        stream_io_one(
            e,
            stream,
            true,
            base + SHARED_NORMALS_SIZE_OFFSET,
            2,
            l + 8,
            2,
        );
        let mut index = 0u32;
        while low_u16(index) < e.mem.u16(base + SHARED_NORMALS_SIZE_OFFSET) {
            let offset = u32::from(low_u16(index)) * SHARED_NORMAL_ENTRY_SIZE;
            let shared = e.mem.u32(base + SHARED_NORMALS_OFFSET);
            let count = u32::from(e.mem.u16(shared.wrapping_add(offset)));
            e.mem.set_u32(l + 4, count);
            stream_io_one(e, stream, true, l + 4, 2, l + 0x0c, 2);
            let count = e.mem.u16(l + 4);
            if count != 0 {
                let shared = e.mem.u32(base + SHARED_NORMALS_OFFSET);
                let indices = e.mem.u32(shared.wrapping_add(offset) + 4);
                stream_io_one(e, stream, true, indices, u32::from(count) * 2, l + 0x0c, 2);
            }
            index = index.wrapping_add(1);
        }
    });
}

// Typed from 00a7bd60
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a8_aab0,
        tri_based_geom_data::get_viewer_strings(e, this, strings)
    );
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.global::<u32>(TRI_SHAPE_DATA_RTTI);
        let text = viewer_class_name(e, Ptr::new(class_name));
        append_slot_viewer_text(e, strings, slot, text);

        let length = e.mem.u32(this.addr() + TRI_LIST_LENGTH_OFFSET);
        let text = viewer_u32(e, TEXT_TRI_LIST_LENGTH, length);
        append_slot_viewer_text(e, strings, slot, text);

        let list = e.mem.u32(this.addr() + TRI_LIST_OFFSET);
        let text = viewer_ptr(e, TEXT_TRI_LIST, list);
        append_slot_viewer_text(e, strings, slot, text);
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00a7_b630,
            construct_with_arrays(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> Ptr
        ),
        entry!(0x00a7_b690, construct_default(Ptr) -> Ptr),
        entry!(0x00a7_b6c0, replace_triangles(Ptr, u32, u32)),
        entry!(0x00a7_b700, set_triangles(Ptr, u32, u32)),
        entry!(0x00a7_b720, get_triangle_indices(Ptr, u32, Ptr, Ptr, Ptr)),
        entry!(0x00a7_b760, get_strip_data(Ptr, u32, u32, u32, u32)),
        entry!(0x00a7_b7e0, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a7_b870, construct_shared_normal_entry(Ptr) -> Ptr),
        entry!(0x00a7_b880, delete_sna_memory_block(Ptr, u32) -> Ptr),
        entry!(0x00a7_b8c0, destruct(Ptr)),
        entry!(0x00a7_b920, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a7_b940, load_binary(Ptr, Ptr)),
        entry!(0x00a7_bbe0, save_binary(Ptr, Ptr)),
        entry!(0x00a7_bd60, get_viewer_strings(Ptr, Ptr)),
    ]
}
