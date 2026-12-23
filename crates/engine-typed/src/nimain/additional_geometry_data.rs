//! `NiAdditionalGeometryData`, `NiAGDDataStream` and `NiAGDDataBlock`: all 26 functions
//! (block/stream lifecycle, accessors, equality, binary load/save and viewer strings).

use super::helpers::{
    append_slot_bool_viewer, append_slot_viewer_text, ni_free, ni_new, store_viewer_string_inline,
    stream_io, stream_io_one,
};
use super::object;
use super::old_screen_space;
use super::palette::{memory_allocate, memory_deallocate};
use crate::geometry::low_half;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiAdditionalGeometryData` field offsets and size.
const REVISION_ID: u32 = 0x08;
const VERTEX_COUNT: u32 = 0x0c;
const STREAM_COUNT: u32 = 0x10;
const STREAMS: u32 = 0x14;
const D3D_STREAM: u32 = 0x18;
const BLOCKS: u32 = 0x1c;
const BLOCKS_BASE: u32 = 0x20;
const BLOCKS_MAX_SIZE: u32 = 0x24;
const BLOCKS_SIZE: u32 = 0x26;
const BLOCKS_E_SIZE: u32 = 0x28;
const BLOCKS_GROW_BY: u32 = 0x2a;
const AGD_OBJECT_SIZE: u32 = 0x2c;

/// `NiAGDDataStream` field offsets and size.
const STREAM_FLAGS: u32 = 0x00;
const STREAM_TYPE: u32 = 0x04;
const STREAM_UNIT_SIZE: u32 = 0x08;
const STREAM_TOTAL_SIZE: u32 = 0x0c;
const STREAM_STRIDE: u32 = 0x10;
const STREAM_BLOCK_INDEX: u32 = 0x14;
const STREAM_BLOCK_OFFSET: u32 = 0x18;
const STREAM_SIZE: u32 = 0x1c;
const STREAM_FIELDS: [u32; 6] = [
    STREAM_TYPE,
    STREAM_UNIT_SIZE,
    STREAM_TOTAL_SIZE,
    STREAM_STRIDE,
    STREAM_BLOCK_INDEX,
    STREAM_BLOCK_OFFSET,
];

/// `NiAGDDataBlock` field offsets, size and virtual slots.
const BLOCK_DATA_SIZE: u32 = 0x04;
const BLOCK_DATA: u32 = 0x08;
const BLOCK_OWN_DATA: u32 = 0x0c;
const BLOCK_BS_HEAP: u32 = 0x0d;
const BLOCK_OBJECT_SIZE: u32 = 0x10;
const BLOCK_SLOT_DELETE: u32 = 0x00;
const BLOCK_SLOT_ALLOCATE: u32 = 0x04;
const BLOCK_SLOT_PROTECT: u32 = 0x08;
const BLOCK_SLOT_END_CHANGE: u32 = 0x0c;
const BLOCK_SLOT_FREE: u32 = 0x10;
const SLOT_CREATE_BLOCK: u32 = 0x90;

/// Vtables.
const NI_ADDITIONAL_GEOMETRY_DATA_VTABLE: u32 = 0x0102_e274;
const NI_AGD_DATA_BLOCK_VTABLE: u32 = 0x0109_cf58;
const BLOCK_ARRAY_VTABLE: u32 = 0x0102_e474;
const BLOCK_ARRAY_BASE_VTABLE: u32 = 0x0102_e46c;

const STREAM_CONSTRUCT: u32 = 0x0063_9940;

/// Viewer-string labels and class name.
const CLASS_NAME: u32 = 0x011f_4a30;
const TEXT_VERTEX_COUNT: u32 = 0x0109_d368;
const TEXT_DATA_STREAM_COUNT: u32 = 0x0109_d354;
const TEXT_DATA_STREAM_INDEX: u32 = 0x0109_d33c;
const TEXT_DATA_BLOCKS_SIZE: u32 = 0x0109_d324;
const TEXT_DATA_BLOCK_INDEX: u32 = 0x0109_d310;
const TEXT_DATA_BLOCK_SIZE: u32 = 0x0109_d2f4;
const TEXT_DATA_BLOCK: u32 = 0x0109_d2dc;
const TEXT_NULL: u32 = 0x0101_f7a8;
const TEXT_TYPE: u32 = 0x0109_d2b4;
const TEXT_UNIT_SIZE: u32 = 0x0109_cffc;
const TEXT_TOTAL_SIZE: u32 = 0x0109_cfe4;
const TEXT_STRIDE: u32 = 0x0109_cfd0;
const TEXT_BLOCK_INDEX: u32 = 0x0109_cfb8;
const TEXT_BLOCK_OFFSET: u32 = 0x0109_cfa0;
const TEXT_KEEP: u32 = 0x0109_cf90;
const TEXT_CONSISTENCY: u32 = 0x0109_cf6c;
const TEXT_MUTABLE: u32 = 0x0109_cf80;
const TEXT_STATIC: u32 = 0x0109_cf88;
const TEXT_UNKNOWN_TYPE: u32 = 0x0109_d014;

/// Maximum stream count that fits in `u32::MAX` without overflowing `count * STREAM_SIZE`.
const MAX_STREAM_COUNT: u32 = u32::MAX / STREAM_SIZE;

fn stream_array_bytes(count: u32) -> u32 {
    if count > MAX_STREAM_COUNT {
        u32::MAX
    } else {
        count * STREAM_SIZE
    }
}

fn new_stream_array(e: &mut Engine, count: u32) -> u32 {
    let array = memory_allocate(e, stream_array_bytes(count));
    if array == 0 {
        return 0;
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(
            e,
            array,
            STREAM_SIZE,
            count as i32,
            STREAM_CONSTRUCT
        )
    );
    array
}

fn block_at(e: &Engine, base: u32, index: u32) -> u32 {
    if index >= u32::from(e.mem.u16(base + BLOCKS_SIZE)) {
        return 0;
    }
    let blocks = e.mem.u32(base + BLOCKS_BASE);
    e.mem.u32(blocks.wrapping_add(index.wrapping_mul(4)))
}

fn stream_type_name(kind: u32) -> Option<u32> {
    let name = match kind {
        0x00 => 0x0109_d2c8,
        0x01 => 0x0109_d2a0,
        0x02 => 0x0109_d28c,
        0x03 => 0x0109_d278,
        0x04 => 0x0109_d264,
        0x05 => 0x0109_d250,
        0x06 => 0x0109_d23c,
        0x07 => 0x0109_d228,
        0x08 => 0x0109_d214,
        0x09 => 0x0109_d200,
        0x0a => 0x0109_d1ec,
        0x0b => 0x0109_d1d8,
        0x0c => 0x0109_d1c4,
        0x0d => 0x0109_d1b0,
        0x0e => 0x0109_d19c,
        0x0f => 0x0109_d188,
        0x10 => 0x0109_d174,
        0x11 => 0x0109_d160,
        0x12 => 0x0109_d14c,
        0x13 => 0x0109_d138,
        0x14 => 0x0109_d124,
        0x15 => 0x0109_d110,
        0x16 => 0x0109_d0fc,
        0x17 => 0x0109_d0e8,
        0x18 => 0x0109_d0d4,
        0x19 => 0x0109_d0c0,
        0x1a => 0x0109_d0ac,
        0x1b => 0x0109_d098,
        0x1c => 0x0109_d084,
        0x1d => 0x0109_d070,
        0x1e => 0x0109_d05c,
        0x1f => 0x0109_d048,
        0x20 => 0x0109_d034,
        0x21 => 0x0109_d020,
        _ => return None,
    };
    Some(name)
}

// Typed from 00a72510
pub fn block_allocate_buffer(e: &mut Engine, _this: Ptr, size: u32) -> u32 {
    if size == 0 {
        return 0;
    }
    memory_allocate(e, size)
}

// Typed from 00a72530
pub fn block_free_buffer(e: &mut Engine, this: Ptr, buffer: u32) {
    let mut block = buffer;
    if block == 0 && e.mem.u8(this.addr() + BLOCK_OWN_DATA) != 0 {
        block = e.mem.u32(this.addr() + BLOCK_DATA);
    }
    memory_deallocate(e, block);
}

// Typed from 00a72550
pub fn get_data_block(e: &mut Engine, this: Ptr, index: u32, size: Ptr) -> u32 {
    e.mem.set_u32(size.addr(), 0);
    let block = block_at(e, this.addr(), index);
    if block == 0 {
        return 0;
    }
    let bytes = e.mem.u32(block.wrapping_add(BLOCK_DATA_SIZE));
    e.mem.set_u32(size.addr(), bytes);
    e.mem.u32(block.wrapping_add(BLOCK_DATA))
}

// Typed from 00a72590
pub fn get_data_block_writable(e: &mut Engine, this: Ptr, index: u32, size: Ptr) -> u32 {
    e.mem.set_u32(size.addr(), 0);
    let block = block_at(e, this.addr(), index);
    if block == 0 {
        return 0;
    }
    let bytes = e.mem.u32(block.wrapping_add(BLOCK_DATA_SIZE));
    e.mem.set_u32(size.addr(), bytes);
    e.vcall(block, BLOCK_SLOT_PROTECT, &args![0u32, 0u32]);
    e.mem.u32(block.wrapping_add(BLOCK_DATA))
}

// Typed from 00a725d0
pub fn end_data_block_change(e: &mut Engine, this: Ptr, index: u32) {
    let base = this.addr();
    let block = block_at(e, base, index);
    if block == 0 {
        return;
    }
    e.vcall(block, BLOCK_SLOT_END_CHANGE, &args![0u32, 0u32]);
    let revision = e.mem.u32(base + REVISION_ID).wrapping_add(1);
    e.mem.set_u32(base + REVISION_ID, revision);
}

// Typed from 00a72600
pub fn remove_data_block(e: &mut Engine, this: Ptr, index: u32, clear_streams: u8) -> bool {
    let base = this.addr();
    let block = block_at(e, base, index);
    if block == 0 {
        return false;
    }
    e.vcall(block, BLOCK_SLOT_FREE, &args![0u32]);
    e.vcall(block, BLOCK_SLOT_DELETE, &args![1u32]);
    e.with_stack(4, |e, null| {
        e.mem.set_u32(null.addr(), 0);
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3aa0,
            crate::scene::frame::texture_array_set_at(e, Ptr::new(base + BLOCKS), index, null)
        );
    });
    if clear_streams != 0 {
        let mut count = e.mem.u32(base + STREAM_COUNT);
        let mut i = 0u32;
        let mut offset = 0u32;
        if count != 0 {
            loop {
                let streams = e.mem.u32(base + STREAMS);
                let entry = streams.wrapping_add(offset);
                if index == e.mem.u32(entry.wrapping_add(STREAM_BLOCK_INDEX))
                    && i < count
                    && streams != 0
                {
                    for field in STREAM_FIELDS {
                        e.mem.set_u32(entry + field, 0);
                    }
                }
                count = e.mem.u32(base + STREAM_COUNT);
                i = i.wrapping_add(1);
                offset = offset.wrapping_add(STREAM_SIZE);
                if i >= count {
                    break;
                }
            }
        }
    }
    true
}

// Typed from 00a726a0
#[allow(clippy::too_many_arguments)]
pub fn set_data_stream(
    e: &mut Engine,
    this: Ptr,
    stream: u32,
    block_index: u32,
    block_offset: u32,
    data_type: u32,
    count: u16,
    unit_size: u32,
    stride: u32,
) -> bool {
    let base = this.addr();
    if count != e.mem.u16(base + VERTEX_COUNT) {
        return false;
    }
    if stream >= e.mem.u32(base + STREAM_COUNT) {
        return false;
    }
    let streams = e.mem.u32(base + STREAMS);
    if streams == 0 {
        return false;
    }
    if block_index > u32::from(e.mem.u16(base + BLOCKS_SIZE)) {
        return false;
    }
    let entry = streams.wrapping_add(stream.wrapping_mul(STREAM_SIZE));
    e.mem.set_u32(entry + STREAM_TYPE, data_type);
    e.mem.set_u32(entry + STREAM_BLOCK_INDEX, block_index);
    e.mem.set_u32(entry + STREAM_BLOCK_OFFSET, block_offset);
    e.mem.set_u32(entry + STREAM_STRIDE, stride);
    e.mem.set_u32(entry + STREAM_UNIT_SIZE, unit_size);
    e.mem.set_u32(
        entry + STREAM_TOTAL_SIZE,
        u32::from(count).wrapping_mul(unit_size),
    );
    true
}

// Typed from 00a72720
#[allow(clippy::too_many_arguments)]
pub fn get_data_stream(
    e: &mut Engine,
    this: Ptr,
    stream: u32,
    data: Ptr,
    data_type: Ptr,
    count: Ptr,
    total_size: Ptr,
    unit_size: Ptr,
    stride: Ptr,
) -> bool {
    let base = this.addr();
    if stream >= e.mem.u32(base + STREAM_COUNT) {
        return false;
    }
    let streams = e.mem.u32(base + STREAMS);
    if streams == 0 {
        return false;
    }
    let entry = streams.wrapping_add(stream.wrapping_mul(STREAM_SIZE));
    let kind = e.mem.u32(entry.wrapping_add(STREAM_TYPE));
    e.mem.set_u32(data_type.addr(), kind);
    if kind == 0 {
        return false;
    }
    let vertices = e.mem.u16(base + VERTEX_COUNT);
    e.mem.set_u16(count.addr(), vertices);
    let total = e.mem.u32(entry + STREAM_TOTAL_SIZE);
    e.mem.set_u32(total_size.addr(), total);
    let unit = e.mem.u32(entry + STREAM_UNIT_SIZE);
    e.mem.set_u32(unit_size.addr(), unit);
    let step = e.mem.u32(entry + STREAM_STRIDE);
    e.mem.set_u32(stride.addr(), step);
    let block_index = e.mem.u32(entry + STREAM_BLOCK_INDEX);
    if block_index > u32::from(e.mem.u16(base + BLOCKS_SIZE)) {
        return false;
    }
    let blocks = e.mem.u32(base + BLOCKS_BASE);
    let block = e.mem.u32(blocks.wrapping_add(block_index.wrapping_mul(4)));
    if block == 0 {
        return false;
    }
    let offset = e.mem.u32(entry + STREAM_BLOCK_OFFSET);
    if e.mem.u32(block + BLOCK_DATA_SIZE) < offset {
        return false;
    }
    let pointer = e.mem.u32(block + BLOCK_DATA).wrapping_add(offset);
    e.mem.set_u32(data.addr(), pointer);
    true
}

// Typed from 00a727b0
pub fn get_data_block_count(e: &mut Engine, this: Ptr) -> u16 {
    e.mem.u16(this.addr() + BLOCKS_SIZE)
}

// Typed from 00a727c0
pub fn create_agd_data_block(e: &mut Engine) -> Ptr {
    let block = memory_allocate(e, BLOCK_OBJECT_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    e.mem.set_u32(block, NI_AGD_DATA_BLOCK_VTABLE);
    e.mem.set_u32(block + BLOCK_DATA_SIZE, 0);
    e.mem.set_u32(block + BLOCK_DATA, 0);
    e.mem.set_u8(block + BLOCK_OWN_DATA, 0);
    Ptr::new(block)
}

// Typed from 00a727f0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let base = this.addr();
    let theirs = other.addr();
    if !typed_call!(super::FAMILY, 0x00a5_d470, object::is_equal(e, this, other)) {
        return false;
    }
    if e.mem.u16(base + VERTEX_COUNT) != e.mem.u16(theirs + VERTEX_COUNT) {
        return false;
    }
    let count = e.mem.u32(base + STREAM_COUNT);
    if count != e.mem.u32(theirs + STREAM_COUNT) {
        return false;
    }
    let mut i = 0u32;
    if count != 0 {
        let mut mine = e.mem.u32(base + STREAMS);
        let mut other_entry = e.mem.u32(theirs + STREAMS);
        loop {
            for field in STREAM_FIELDS {
                if e.mem.u32(mine.wrapping_add(field)) != e.mem.u32(other_entry.wrapping_add(field))
                {
                    return false;
                }
            }
            if e.mem.u8(mine) != e.mem.u8(other_entry) {
                return false;
            }
            i = i.wrapping_add(1);
            other_entry = other_entry.wrapping_add(STREAM_SIZE);
            mine = mine.wrapping_add(STREAM_SIZE);
            if i >= count {
                break;
            }
        }
    }
    let blocks = u32::from(e.mem.u16(base + BLOCKS_SIZE));
    let mut j = 0u32;
    if blocks != 0 {
        let mut other_slot = e.mem.u32(theirs + BLOCKS_BASE);
        let distance = e.mem.u32(base + BLOCKS_BASE).wrapping_sub(other_slot);
        loop {
            let other_block = e.mem.u32(other_slot);
            let my_block = e.mem.u32(distance.wrapping_add(other_slot));
            if other_block == 0 {
                if my_block != 0 {
                    return false;
                }
            } else {
                if my_block == 0 {
                    return false;
                }
                if !engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a7_2440,
                    crate::dispatch::unplaced_b_g2::agd_data_block_is_equal(
                        e,
                        crate::word_as(my_block),
                        crate::word_as(other_block)
                    )
                ) {
                    return false;
                }
            }
            j = j.wrapping_add(1);
            other_slot = other_slot.wrapping_add(4);
            if j >= blocks {
                break;
            }
        }
    }
    true
}

// Typed from 00a728d0
pub fn block_save_binary(
    e: &mut Engine,
    this: Ptr,
    stream: u32,
    block_index: u32,
    entries: u32,
    entry_count: u32,
    vertex_count: u16,
) {
    let block = this.addr();
    let stream_ptr = Ptr::new(stream);
    e.with_stack(0x218, |e, frame| {
        let at = |offset: u32| frame.addr() + offset - 0x10;
        let sizes_word = at(0x10);
        let matched = at(0x14);
        let part_count = at(0x18);
        let size_count = at(0x1c);
        let sorted = at(0x28);
        let element_sizes = at(0xa8);
        let part_starts = at(0x128);
        let part_offsets = at(0x1a8);
        let slot = |array: u32, index: u32| array.wrapping_add(index.wrapping_mul(4));
        e.mem.set_u32(at(0x20), block);
        stream_io_one(
            e,
            stream_ptr,
            true,
            block + BLOCK_DATA_SIZE,
            4,
            sizes_word,
            4,
        );
        let mut found = 0u32;
        e.mem.set_u32(matched, 0);
        if entry_count != 0 {
            let mut entry = entries;
            let mut left = entry_count;
            loop {
                if e.mem.u32(entry.wrapping_add(STREAM_BLOCK_INDEX)) == block_index {
                    e.mem.set_u32(slot(sorted, found), entry);
                    found = found.wrapping_add(1);
                }
                entry = entry.wrapping_add(STREAM_SIZE);
                left = left.wrapping_sub(1);
                if left == 0 {
                    break;
                }
            }
            e.mem.set_u32(matched, found);
        }
        let mut i = 0u32;
        while i < found {
            let mut carried = e.mem.u32(slot(sorted, i));
            let mut k = 0u32;
            while k < i {
                let held = e.mem.u32(slot(sorted, k));
                if e.mem.u32(held.wrapping_add(STREAM_BLOCK_OFFSET))
                    > e.mem.u32(carried.wrapping_add(STREAM_BLOCK_OFFSET))
                {
                    e.mem.set_u32(slot(sorted, k), carried);
                    carried = held;
                }
                k = k.wrapping_add(1);
            }
            e.mem.set_u32(slot(sorted, i), carried);
            i = i.wrapping_add(1);
        }
        let mut start = e.mem.u32(sorted);
        e.mem.set_u32(part_starts, 0);
        e.mem.set_u32(part_offsets, 0);
        let mut parts = 1u32;
        e.mem.set_u32(part_count, parts);
        let multiplier = u32::from(vertex_count);
        let mut index = 1u32;
        while index < found {
            let end = e
                .mem
                .u32(start.wrapping_add(STREAM_STRIDE))
                .wrapping_mul(multiplier)
                .wrapping_add(e.mem.u32(start.wrapping_add(STREAM_BLOCK_OFFSET)));
            let entry = e.mem.u32(slot(sorted, index));
            let offset = e.mem.u32(entry.wrapping_add(STREAM_BLOCK_OFFSET));
            if offset > end {
                e.mem.set_u32(slot(part_starts, parts), index);
                e.mem.set_u32(slot(part_offsets, parts), offset);
                parts = parts.wrapping_add(1);
                e.mem.set_u32(part_count, parts);
                start = entry;
            }
            found = e.mem.u32(matched);
            index = index.wrapping_add(1);
        }
        e.mem.set_u32(slot(part_starts, parts), found);
        stream_io_one(e, stream_ptr, true, part_count, 4, sizes_word, 4);
        let bytes = e.mem.u32(part_count).wrapping_mul(4);
        stream_io_one(e, stream_ptr, true, part_offsets, bytes, sizes_word, 4);
        e.mem.set_u32(matched, 0);
        if e.mem.u32(part_count) == 0 {
            return;
        }
        e.mem.set_u32(at(0x24), multiplier);
        let mut part = 0u32;
        loop {
            let first = e.mem.u32(slot(part_starts, part));
            let last = e.mem.u32(slot(part_starts, part.wrapping_add(1)));
            e.mem.set_u32(sizes_word, 0);
            let mut member = first;
            while member < last {
                let entry = e.mem.u32(slot(sorted, member));
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a7_2330,
                    crate::dispatch::unplaced_b_g2::agd_stream_component_sizes(
                        e,
                        crate::word_as(entry),
                        crate::word_as(element_sizes),
                        crate::word_as(sizes_word),
                        0x20u32
                    )
                );
                member = member.wrapping_add(1);
            }
            let count = e.mem.u32(sizes_word);
            e.mem.set_u32(size_count, count);
            stream_io_one(e, stream_ptr, true, size_count, 4, sizes_word, 4);
            let bytes = e.mem.u32(size_count).wrapping_mul(4);
            stream_io_one(e, stream_ptr, true, element_sizes, bytes, sizes_word, 4);
            let start_entry = e.mem.u32(slot(sorted, first));
            let destination = e
                .mem
                .u32(start_entry.wrapping_add(STREAM_BLOCK_OFFSET))
                .wrapping_add(e.mem.u32(block.wrapping_add(BLOCK_DATA)));
            let count = e.mem.u32(size_count);
            let mut even_sum = 0u32;
            let mut odd_sum = 0u32;
            let mut k = 0u32;
            e.mem.set_u32(sizes_word, 0);
            if (count as i32) >= 2 {
                loop {
                    even_sum = even_sum.wrapping_add(e.mem.u32(slot(element_sizes, k)));
                    odd_sum =
                        odd_sum.wrapping_add(e.mem.u32(slot(element_sizes, k.wrapping_add(1))));
                    k = k.wrapping_add(2);
                    if k >= count.wrapping_sub(1) {
                        break;
                    }
                }
            }
            let mut tail = e.mem.u32(sizes_word);
            if k < count {
                tail = e.mem.u32(slot(element_sizes, k));
            }
            let total = even_sum
                .wrapping_add(odd_sum)
                .wrapping_add(tail)
                .wrapping_mul(e.mem.u32(at(0x24)));
            stream_io(
                e,
                stream_ptr,
                true,
                destination,
                total,
                element_sizes,
                count,
            );
            part = part.wrapping_add(1);
            e.mem.set_u32(matched, part);
            if part >= e.mem.u32(part_count) {
                break;
            }
        }
    });
}

// Typed from 00a72bb0
pub fn set_data_block(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    data: u32,
    size: u32,
    copy: u8,
) -> bool {
    let base = this.addr();
    let mut block = block_at(e, base, index);
    if block == 0 {
        block = e.vcall(base, SLOT_CREATE_BLOCK, &args![]).u32();
        if block == 0 {
            return false;
        }
    } else if e.mem.u32(block + BLOCK_DATA_SIZE) != size {
        e.vcall(block, BLOCK_SLOT_FREE, &args![0u32]);
        e.mem.set_u32(block + BLOCK_DATA, 0);
    }
    if e.mem.u32(block + BLOCK_DATA) == 0 {
        let buffer = if copy != 0 {
            let small = e.mem.u16(base + VERTEX_COUNT) < 0x40;
            e.mem.set_u8(block + BLOCK_BS_HEAP, u8::from(small));
            let buffer = e.vcall(block, BLOCK_SLOT_ALLOCATE, &args![size]).u32();
            if data != 0 {
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_44d0,
                    crate::crt::mem::memcpy(e, buffer, data, size)
                );
            }
            e.vcall(block, BLOCK_SLOT_PROTECT, &args![buffer, 0u32]);
            buffer
        } else {
            data
        };
        e.mem.set_u32(block + BLOCK_DATA_SIZE, size);
        e.mem.set_u32(block + BLOCK_DATA, buffer);
    }
    if index >= u32::from(e.mem.u16(base + BLOCKS_MAX_SIZE)) {
        let grow_by = u32::from(e.mem.u16(base + BLOCKS_GROW_BY));
        typed_call!(
            super::FAMILY,
            0x00a9_0180,
            old_screen_space::element_array_set_size(
                e,
                Ptr::new(base + BLOCKS),
                grow_by.wrapping_add(index)
            )
        );
    }
    e.with_stack(4, |e, element| {
        e.mem.set_u32(element.addr(), block);
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3aa0,
            crate::scene::frame::texture_array_set_at(e, Ptr::new(base + BLOCKS), index, element)
        );
    });
    e.mem.set_u8(block + BLOCK_OWN_DATA, copy);
    true
}

// Typed from 00a72ca0
pub fn set_data_block_count(e: &mut Engine, this: Ptr, count: u32) {
    typed_call!(
        super::FAMILY,
        0x00a9_0180,
        old_screen_space::element_array_set_size(e, Ptr::new(this.addr() + BLOCKS), count)
    );
}

// Typed from 00a72cb0
pub fn stream_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let entry = this.addr();
    let stream_ptr = Ptr::new(stream);
    e.with_stack(4, |e, sizes| {
        for field in STREAM_FIELDS {
            stream_io_one(e, stream_ptr, false, entry + field, 4, sizes.addr(), 4);
        }
        stream_io_one(
            e,
            stream_ptr,
            false,
            entry + STREAM_FLAGS,
            1,
            sizes.addr(),
            1,
        );
    });
}

// Typed from 00a72db0
pub fn stream_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let entry = this.addr();
    let stream_ptr = Ptr::new(stream);
    e.with_stack(4, |e, sizes| {
        for field in STREAM_FIELDS {
            stream_io_one(e, stream_ptr, true, entry + field, 4, sizes.addr(), 4);
        }
        stream_io_one(
            e,
            stream_ptr,
            true,
            entry + STREAM_FLAGS,
            1,
            sizes.addr(),
            1,
        );
    });
}

// Typed from 00a72eb0
pub fn block_load_binary(
    e: &mut Engine,
    this: Ptr,
    stream: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    vertex_count: u16,
) {
    let block = this.addr();
    let stream_ptr = Ptr::new(stream);
    e.with_stack(0x118, |e, frame| {
        let at = |offset: u32| frame.addr() + offset - 0x10;
        let index_word = at(0x10);
        let sizes_word = at(0x14);
        let size_count = at(0x18);
        let part_count = at(0x1c);
        let odd_sum = at(0x20);
        let sizes = at(0x28);
        let offsets = at(0xa8);
        stream_io_one(
            e,
            stream_ptr,
            false,
            block + BLOCK_DATA_SIZE,
            4,
            index_word,
            4,
        );
        let small = vertex_count < 0x40;
        let data_size = e.mem.u32(block + BLOCK_DATA_SIZE);
        e.mem.set_u8(block + BLOCK_BS_HEAP, u8::from(small));
        let buffer = e.vcall(block, BLOCK_SLOT_ALLOCATE, &args![data_size]).u32();
        e.mem.set_u32(block + BLOCK_DATA, buffer);
        e.mem.set_u8(block + BLOCK_OWN_DATA, 1);
        stream_io_one(e, stream_ptr, false, part_count, 4, index_word, 4);
        let parts = e.mem.u32(part_count);
        stream_io_one(
            e,
            stream_ptr,
            false,
            offsets,
            parts.wrapping_mul(4),
            index_word,
            4,
        );
        e.mem.set_u32(index_word, 0);
        if e.mem.u32(part_count) != 0 {
            let multiplier = u32::from(vertex_count);
            loop {
                e.mem.set_u32(odd_sum, 0);
                stream_io_one(e, stream_ptr, false, size_count, 4, sizes_word, 4);
                let count = e.mem.u32(size_count);
                stream_io_one(
                    e,
                    stream_ptr,
                    false,
                    sizes,
                    count.wrapping_mul(4),
                    sizes_word,
                    4,
                );
                let part = e.mem.u32(index_word);
                let offset = e.mem.u32(offsets.wrapping_add(part.wrapping_mul(4)));
                let destination = offset.wrapping_add(e.mem.u32(block + BLOCK_DATA));
                let count = e.mem.u32(size_count);
                let mut k = 0u32;
                let mut even_sum = 0u32;
                e.mem.set_u32(sizes_word, 0);
                if (count as i32) >= 2 {
                    loop {
                        let odd = e
                            .mem
                            .u32(sizes.wrapping_add(k.wrapping_add(1).wrapping_mul(4)));
                        let sum = e.mem.u32(odd_sum).wrapping_add(odd);
                        e.mem.set_u32(odd_sum, sum);
                        even_sum =
                            even_sum.wrapping_add(e.mem.u32(sizes.wrapping_add(k.wrapping_mul(4))));
                        k = k.wrapping_add(2);
                        if k >= count.wrapping_sub(1) {
                            break;
                        }
                    }
                }
                let tail = if k < count {
                    e.mem.u32(sizes.wrapping_add(k.wrapping_mul(4)))
                } else {
                    e.mem.u32(sizes_word)
                };
                let total = e
                    .mem
                    .u32(odd_sum)
                    .wrapping_add(even_sum)
                    .wrapping_add(tail)
                    .wrapping_mul(multiplier);
                stream_io(e, stream_ptr, false, destination, total, sizes, count);
                let next = e.mem.u32(index_word).wrapping_add(1);
                e.mem.set_u32(index_word, next);
                if next >= e.mem.u32(part_count) {
                    break;
                }
            }
        }
    });
    e.vcall(block, BLOCK_SLOT_PROTECT, &args![0u32, 0u32]);
}

// Typed from 00a73080
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, NI_ADDITIONAL_GEOMETRY_DATA_VTABLE);
    if e.mem.u16(base + BLOCKS_SIZE) != 0 {
        let mut i = 0u32;
        loop {
            typed_call!(super::FAMILY, 0x00a7_2600, remove_data_block(e, this, i, 1));
            i = i.wrapping_add(1);
            if i >= u32::from(e.mem.u16(base + BLOCKS_SIZE)) {
                break;
            }
        }
    }
    let streams = e.mem.u32(base + STREAMS);
    if streams != 0 {
        memory_deallocate(e, streams);
    }
    let storage = e.mem.u32(base + BLOCKS_BASE);
    e.mem.set_u32(base + BLOCKS, BLOCK_ARRAY_BASE_VTABLE);
    ni_free(e, storage);
    typed_call!(super::FAMILY, 0x00a5_d3d0, object::destruct(e, this.cast()));
}

// Typed from 00a730e0
pub fn set_data_stream_count(e: &mut Engine, this: Ptr, count: u32) {
    let base = this.addr();
    let old = e.mem.u32(base + STREAMS);
    let new = new_stream_array(e, count);
    e.mem.set_u32(base + STREAMS, new);
    if old != 0 {
        let bytes = e.mem.u32(base + STREAM_COUNT).wrapping_mul(STREAM_SIZE);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(e, new, old, bytes)
        );
        memory_deallocate(e, old);
    }
    e.mem.set_u32(base + STREAM_COUNT, count);
}

// Typed from 00a73160
pub fn load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let base = this.addr();
    let stream_ptr = Ptr::new(stream);
    typed_call!(
        super::FAMILY,
        0x00a5_d610,
        object::load_binary(e, this, stream_ptr)
    );
    e.with_stack(0xc, |e, frame| {
        let flag_word = frame.addr();
        let block_count = frame.addr() + 4;
        let sizes = frame.addr() + 8;
        stream_io_one(e, stream_ptr, false, base + VERTEX_COUNT, 2, sizes, 2);
        stream_io_one(e, stream_ptr, false, base + STREAM_COUNT, 4, sizes, 4);
        let count = e.mem.u32(base + STREAM_COUNT);
        if count != 0 {
            let entries = new_stream_array(e, count);
            e.mem.set_u32(sizes, entries);
            e.mem.set_u32(base + STREAMS, entries);
            if e.mem.u32(base + STREAM_COUNT) != 0 {
                let mut j = 0u32;
                e.mem.set_u32(sizes, 0);
                loop {
                    let entry = e.mem.u32(base + STREAMS).wrapping_add(e.mem.u32(sizes));
                    typed_call!(
                        super::FAMILY,
                        0x00a7_2cb0,
                        stream_load_binary(e, Ptr::new(entry), stream)
                    );
                    let next = e.mem.u32(sizes).wrapping_add(STREAM_SIZE);
                    e.mem.set_u32(sizes, next);
                    j = j.wrapping_add(1);
                    if j >= e.mem.u32(base + STREAM_COUNT) {
                        break;
                    }
                }
            }
        }
        e.mem.set_u32(block_count, 0);
        stream_io_one(e, stream_ptr, false, block_count, 4, sizes, 4);
        let blocks = e.mem.u32(block_count);
        typed_call!(
            super::FAMILY,
            0x00a9_0180,
            old_screen_space::element_array_set_size(e, Ptr::new(base + BLOCKS), blocks)
        );
        let mut i = 0u32;
        while i < e.mem.u32(block_count) {
            stream_io_one(e, stream_ptr, false, flag_word + 3, 1, sizes, 1);
            let slot_of = |e: &Engine, i: u32| {
                e.mem
                    .u32(base + BLOCKS_BASE)
                    .wrapping_add(i.wrapping_mul(4))
            };
            let adjust_count = |e: &mut Engine, delta: u16| {
                let value = e.mem.u16(base + BLOCKS_E_SIZE).wrapping_add(delta);
                e.mem.set_u16(base + BLOCKS_E_SIZE, value);
            };
            if e.mem.u8(flag_word + 3) != 0 {
                let block = e.vcall(base, SLOT_CREATE_BLOCK, &args![]).u32();
                let streams = e.mem.u32(base + STREAMS);
                let stream_count = e.mem.u32(base + STREAM_COUNT);
                let vertices = e.mem.u16(base + VERTEX_COUNT);
                typed_call!(
                    super::FAMILY,
                    0x00a7_2eb0,
                    block_load_binary(
                        e,
                        Ptr::new(block),
                        stream,
                        i,
                        streams,
                        stream_count,
                        vertices
                    )
                );
                if i >= u32::from(e.mem.u16(base + BLOCKS_SIZE)) {
                    e.mem
                        .set_u16(base + BLOCKS_SIZE, low_half(i.wrapping_add(1)));
                    if block != 0 {
                        adjust_count(e, 1);
                    }
                } else if block != 0 {
                    if e.mem.u32(slot_of(e, i)) == 0 {
                        adjust_count(e, 1);
                    }
                } else if e.mem.u32(slot_of(e, i)) != 0 {
                    adjust_count(e, 0xffff);
                }
                let slot = slot_of(e, i);
                e.mem.set_u32(slot, block);
            } else {
                if i >= u32::from(e.mem.u16(base + BLOCKS_SIZE)) {
                    e.mem
                        .set_u16(base + BLOCKS_SIZE, low_half(i.wrapping_add(1)));
                } else if e.mem.u32(slot_of(e, i)) != 0 {
                    adjust_count(e, 0xffff);
                }
                let slot = slot_of(e, i);
                e.mem.set_u32(slot, 0);
            }
            i = i.wrapping_add(1);
        }
    });
}

// Typed from 00a73370
pub fn save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let base = this.addr();
    let stream_ptr = Ptr::new(stream);
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, this.cast(), stream)
    );
    e.with_stack(0x10, |e, frame| {
        let index_word = frame.addr();
        let sizes_local = frame.addr() + 4;
        let block_word = frame.addr() + 8;
        let argument = frame.addr() + 0xc;
        e.mem.set_u32(argument, stream);
        stream_io_one(e, stream_ptr, true, base + VERTEX_COUNT, 2, argument, 2);
        stream_io_one(e, stream_ptr, true, base + STREAM_COUNT, 4, argument, 4);
        if e.mem.u32(base + STREAM_COUNT) != 0 {
            let mut j = 0u32;
            e.mem.set_u32(argument, 0);
            loop {
                let entry = e.mem.u32(base + STREAMS).wrapping_add(e.mem.u32(argument));
                typed_call!(
                    super::FAMILY,
                    0x00a7_2db0,
                    stream_save_binary(e, Ptr::new(entry), stream)
                );
                let next = e.mem.u32(argument).wrapping_add(STREAM_SIZE);
                e.mem.set_u32(argument, next);
                j = j.wrapping_add(1);
                if j >= e.mem.u32(base + STREAM_COUNT) {
                    break;
                }
            }
        }
        let blocks = u32::from(e.mem.u16(base + BLOCKS_SIZE));
        e.mem.set_u32(index_word, blocks);
        stream_io_one(e, stream_ptr, true, index_word, 4, argument, 4);
        e.mem.set_u32(index_word, 0);
        while e.mem.u32(index_word) < u32::from(e.mem.u16(base + BLOCKS_SIZE)) {
            let i = e.mem.u32(index_word);
            let blocks = e.mem.u32(base + BLOCKS_BASE);
            let block = e.mem.u32(blocks.wrapping_add(i.wrapping_mul(4)));
            e.mem.set_u32(block_word, block);
            e.mem.set_u8(argument, u8::from(block != 0));
            stream_io_one(e, stream_ptr, true, argument, 1, sizes_local, 1);
            if e.mem.u8(argument) != 0 {
                let vertices = e.mem.u16(base + VERTEX_COUNT);
                let count = e.mem.u32(base + STREAM_COUNT);
                let entries = e.mem.u32(base + STREAMS);
                let i = e.mem.u32(index_word);
                let block = e.mem.u32(block_word);
                typed_call!(
                    super::FAMILY,
                    0x00a7_28d0,
                    block_save_binary(e, Ptr::new(block), stream, i, entries, count, vertices)
                );
            }
            let next = e.mem.u32(index_word).wrapping_add(1);
            e.mem.set_u32(index_word, next);
        }
    });
}

// Typed from 00a734c0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_d3a0,
        object::construct(e, this.cast())
    );
    e.mem.set_u32(base, NI_ADDITIONAL_GEOMETRY_DATA_VTABLE);
    e.mem.set_u16(base + BLOCKS_GROW_BY, 1);
    e.mem.set_u16(base + BLOCKS_MAX_SIZE, 0);
    e.mem.set_u16(base + BLOCKS_SIZE, 0);
    e.mem.set_u16(base + BLOCKS_E_SIZE, 0);
    e.mem.set_u32(base + BLOCKS_BASE, 0);
    e.mem.set_u32(base + BLOCKS, BLOCK_ARRAY_VTABLE);
    e.mem.set_u32(base + REVISION_ID, 0);
    e.mem.set_u32(base + STREAM_COUNT, 0);
    e.mem.set_u32(base + STREAMS, 0);
    e.mem.set_u16(base + VERTEX_COUNT, 0);
    e.mem.set_u16(base + BLOCKS_SIZE, 0);
    e.mem.set_u16(base + BLOCKS_E_SIZE, 0);
    e.mem.set_u32(base + D3D_STREAM, 0);
    this
}

// Typed from 00a73530
pub fn stream_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let entry = this.addr();
    let strings_ptr = Ptr::new(strings);
    e.with_stack(8, |e, frame| {
        let local = frame.addr();
        let argument = frame.addr() + 4;
        e.mem.set_u32(argument, strings);
        let kind = e.mem.u32(entry + STREAM_TYPE);
        match stream_type_name(kind) {
            Some(name) => {
                let text = super::helpers::viewer_str(e, TEXT_TYPE, Ptr::new(name));
                e.mem.set_u32(local, text);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0096_a610,
                    crate::ai::playercharacter_p4::fn_0096a610(e, strings_ptr, local)
                );
            }
            None => {
                let text = super::helpers::viewer_str(e, TEXT_TYPE, Ptr::new(TEXT_UNKNOWN_TYPE));
                append_slot_viewer_text(e, strings_ptr, local, text);
            }
        }
        for (label, field) in [
            (TEXT_UNIT_SIZE, STREAM_UNIT_SIZE),
            (TEXT_TOTAL_SIZE, STREAM_TOTAL_SIZE),
            (TEXT_STRIDE, STREAM_STRIDE),
            (TEXT_BLOCK_INDEX, STREAM_BLOCK_INDEX),
            (TEXT_BLOCK_OFFSET, STREAM_BLOCK_OFFSET),
        ] {
            let value = e.mem.u32(entry + field);
            let text = super::helpers::viewer_u32(e, label, value);
            append_slot_viewer_text(e, strings_ptr, argument, text);
        }
        let keep = e.mem.u8(entry + STREAM_FLAGS) & 1;
        append_slot_bool_viewer(e, strings_ptr, argument, TEXT_KEEP, keep);
        let consistency = if e.mem.u8(entry + STREAM_FLAGS) & 6 == 2 {
            TEXT_MUTABLE
        } else {
            TEXT_STATIC
        };
        let text = super::helpers::viewer_str(e, TEXT_CONSISTENCY, Ptr::new(consistency));
        append_slot_viewer_text(e, strings_ptr, argument, text);
    });
}

// Typed from 00a73d90
pub fn block_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let block = this.addr();
    let strings_ptr = Ptr::new(strings);
    e.with_stack(8, |e, frame| {
        let local = frame.addr();
        let argument = frame.addr() + 4;
        e.mem.set_u32(argument, strings);
        let size = e.mem.u32(block + BLOCK_DATA_SIZE);
        let text = super::helpers::viewer_u32(e, TEXT_DATA_BLOCK_SIZE, size);
        append_slot_viewer_text(e, strings_ptr, local, text);
        let data = e.mem.u32(block + BLOCK_DATA);
        let text = super::helpers::viewer_ptr(e, TEXT_DATA_BLOCK, data);
        append_slot_viewer_text(e, strings_ptr, argument, text);
    });
}

// Typed from 00a73e20
pub fn create_object(e: &mut Engine) -> Ptr {
    let object = ni_new(e, AGD_OBJECT_SIZE);
    if object == 0 {
        return Ptr::NULL;
    }
    typed_call!(super::FAMILY, 0x00a7_34c0, construct(e, Ptr::new(object)))
}

// Typed from 00a73e40
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let base = this.addr();
    let strings_ptr = Ptr::new(strings);
    e.with_stack(4, |e, frame| {
        let argument = frame.addr();
        e.mem.set_u32(argument, strings);
        typed_call!(
            super::FAMILY,
            0x00a5_d6e0,
            object::get_viewer_strings(e, this, strings_ptr.cast())
        );
        let class_name = e.global::<u32>(CLASS_NAME);
        let text = super::helpers::viewer_class_name(e, Ptr::new(class_name));
        append_slot_viewer_text(e, strings_ptr, argument, text);
        let vertices = u32::from(e.mem.u16(base + VERTEX_COUNT));
        let text = super::helpers::viewer_u16_word(e, TEXT_VERTEX_COUNT, vertices);
        append_slot_viewer_text(e, strings_ptr, argument, text);
        let count = e.mem.u32(base + STREAM_COUNT);
        let text = super::helpers::viewer_u32(e, TEXT_DATA_STREAM_COUNT, count);
        append_slot_viewer_text(e, strings_ptr, argument, text);
        let mut i = 0u32;
        if e.mem.u32(base + STREAM_COUNT) != 0 {
            e.mem.set_u32(argument, 0);
            loop {
                let text = super::helpers::viewer_u32(e, TEXT_DATA_STREAM_INDEX, i);
                store_viewer_string_inline(e, strings, text);
                let offset = e.mem.u32(argument);
                let entry = e.mem.u32(base + STREAMS).wrapping_add(offset);
                typed_call!(
                    super::FAMILY,
                    0x00a7_3530,
                    stream_get_viewer_strings(e, Ptr::new(entry), strings)
                );
                i = i.wrapping_add(1);
                e.mem.set_u32(argument, offset.wrapping_add(STREAM_SIZE));
                if i >= e.mem.u32(base + STREAM_COUNT) {
                    break;
                }
            }
        }
        let blocks = u32::from(e.mem.u16(base + BLOCKS_SIZE));
        let text = super::helpers::viewer_u32(e, TEXT_DATA_BLOCKS_SIZE, blocks);
        store_viewer_string_inline(e, strings, text);
        let mut j = 0u32;
        while j < u32::from(e.mem.u16(base + BLOCKS_SIZE)) {
            let text = super::helpers::viewer_u32(e, TEXT_DATA_BLOCK_INDEX, j);
            store_viewer_string_inline(e, strings, text);
            let block = e.mem.u32(
                e.mem
                    .u32(base + BLOCKS_BASE)
                    .wrapping_add(j.wrapping_mul(4)),
            );
            if block != 0 {
                typed_call!(
                    super::FAMILY,
                    0x00a7_3d90,
                    block_get_viewer_strings(e, Ptr::new(block), strings)
                );
            } else {
                let text = super::helpers::viewer_i32_word(e, TEXT_DATA_BLOCK_SIZE, 0u32);
                store_viewer_string_inline(e, strings, text);
                let text = super::helpers::viewer_str(e, TEXT_DATA_BLOCK, Ptr::new(TEXT_NULL));
                store_viewer_string_inline(e, strings, text);
            }
            j = j.wrapping_add(1);
        }
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a7_2510, block_allocate_buffer(Ptr, u32) -> u32),
        entry!(0x00a7_2530, block_free_buffer(Ptr, u32)),
        entry!(0x00a7_2550, get_data_block(Ptr, u32, Ptr) -> u32),
        entry!(0x00a7_2590, get_data_block_writable(Ptr, u32, Ptr) -> u32),
        entry!(0x00a7_25d0, end_data_block_change(Ptr, u32)),
        entry!(0x00a7_2600, remove_data_block(Ptr, u32, u8) -> bool),
        entry!(
            0x00a7_26a0,
            set_data_stream(Ptr, u32, u32, u32, u32, u16, u32, u32) -> bool
        ),
        entry!(
            0x00a7_2720,
            get_data_stream(Ptr, u32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> bool
        ),
        entry!(0x00a7_27b0, get_data_block_count(Ptr) -> u16),
        entry!(0x00a7_27c0, create_agd_data_block() -> Ptr),
        entry!(0x00a7_27f0, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a7_28d0, block_save_binary(Ptr, u32, u32, u32, u32, u16)),
        entry!(0x00a7_2bb0, set_data_block(Ptr, u32, u32, u32, u8) -> bool),
        entry!(0x00a7_2ca0, set_data_block_count(Ptr, u32)),
        entry!(0x00a7_2cb0, stream_load_binary(Ptr, u32)),
        entry!(0x00a7_2db0, stream_save_binary(Ptr, u32)),
        entry!(0x00a7_2eb0, block_load_binary(Ptr, u32, u32, u32, u32, u16)),
        entry!(0x00a7_3080, destruct(Ptr)),
        entry!(0x00a7_30e0, set_data_stream_count(Ptr, u32)),
        entry!(0x00a7_3160, load_binary(Ptr, u32)),
        entry!(0x00a7_3370, save_binary(Ptr, u32)),
        entry!(0x00a7_34c0, construct(Ptr) -> Ptr),
        entry!(0x00a7_3530, stream_get_viewer_strings(Ptr, u32)),
        entry!(0x00a7_3d90, block_get_viewer_strings(Ptr, u32)),
        entry!(0x00a7_3e20, create_object() -> Ptr),
        entry!(0x00a7_3e40, get_viewer_strings(Ptr, u32)),
    ]
}
