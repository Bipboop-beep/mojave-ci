use crate::havok::springs_and_storage::hkpswepttransformdisplayviewer_scene::element as word_at;
use engine_core::prelude::*;
const SLOT_BLOCK_ALLOC: u32 = 4;

const SLOT_BLOCK_FREE: u32 = 8;

const ALLOCATOR: u32 = 4;

const LARGEST_ROW_SIZE: i32 = 0x2000;

const SLOT_BLOCK_ALLOC_BATCH: u32 = 0x18;

const SLOT_BLOCK_FREE_BATCH: u32 = 0x1c;

const ROW_COUNT: u32 = 0x10;

pub(in crate::havok) fn class_size_field(this: u32, class: i32) -> u32 {
    word_at(this.wrapping_add(CLASS_SIZE), class)
}

pub(in crate::havok) fn pop_block(e: &mut Engine, this: u32, class: i32) -> u32 {
    let head = e.mem.u32(row_field(this, class, ROW_HEAD));
    if head != 0 {
        let count = e.mem.i32(row_field(this, class, ROW_COUNT));
        e.mem
            .set_i32(row_field(this, class, ROW_COUNT), count.wrapping_sub(1));
        let next = e.mem.u32(head);
        e.mem.set_u32(row_field(this, class, ROW_HEAD), next);
    }
    head
}

pub(in crate::havok) fn row_field(this: u32, class: i32, field: u32) -> u32 {
    this.wrapping_add((class as u32).wrapping_mul(8))
        .wrapping_add(field)
}

const CLASS_SIZE: u32 = 0x94;

const ROW_HEAD: u32 = 0xc;

const SLOT_GET_ALLOCATED_SIZE: u32 = 0x2c;

pub(in crate::havok) fn class_of(e: &Engine, this: u32, size: i32) -> i32 {
    if size <= 0x280 {
        let index = size.wrapping_add(0xf) >> 4;
        let table = this.wrapping_add(SMALL_CLASS_TABLE);
        i32::from(e.mem.i8(table.wrapping_add(index as u32)))
    } else {
        let index = size.wrapping_sub(1) >> 10;
        e.mem
            .i32(word_at(this.wrapping_add(LARGE_CLASS_TABLE), index))
    }
}

const LARGE_CLASS_TABLE: u32 = 0x104;

const SMALL_CLASS_TABLE: u32 = 0xd8;

// Typed from 00d2c030
pub fn hk_thread_memory_block_alloc_batch(
    e: &mut Engine,
    this: Ptr,
    blocks: Ptr,
    count: i32,
    size: i32,
) {
    if size > LARGEST_ROW_SIZE {
        let allocator = e.mem.u32(this.addr() + ALLOCATOR);
        e.vcall(
            allocator,
            SLOT_BLOCK_ALLOC_BATCH,
            &args![blocks, count, size],
        );
        return;
    }
    let mut index = 0i32;
    while index < count {
        let block = e.vcall(this.addr(), SLOT_BLOCK_ALLOC, &args![size]).u32();
        e.mem.set_u32(word_at(blocks.addr(), index), block);
        index += 1;
    }
}

// Typed from 00d2c090
pub fn hk_thread_memory_block_free_batch(
    e: &mut Engine,
    this: Ptr,
    blocks: Ptr,
    count: i32,
    size: i32,
) {
    if size > LARGEST_ROW_SIZE {
        let allocator = e.mem.u32(this.addr() + ALLOCATOR);
        e.vcall(
            allocator,
            SLOT_BLOCK_FREE_BATCH,
            &args![blocks, count, size],
        );
        return;
    }
    let mut index = 0i32;
    while index < count {
        let block = e.mem.u32(word_at(blocks.addr(), index));
        e.vcall(this.addr(), SLOT_BLOCK_FREE, &args![block, size]);
        index += 1;
    }
}

// Typed from 00d2c520
pub fn the_row_emptier_pops_blocks_and_stores_a_null_for_a_null_head(
    e: &mut Engine,
    this: Ptr,
    class: i32,
) {
    let base = this.addr();
    let block_size = e.mem.u32(class_size_field(base, class));
    let mut count = e.mem.i32(row_field(base, class, ROW_COUNT));
    while count > 0 {
        let batch = count.min(4);
        let allocator = e.mem.u32(base + ALLOCATOR);
        e.with_stack(0x10, |e, blocks| {
            let mut index = 0i32;
            while index < batch {
                let popped = pop_block(e, base, class);
                e.mem.set_u32(word_at(blocks.addr(), index), popped);
                index += 1;
            }
            e.vcall(
                allocator,
                SLOT_BLOCK_FREE_BATCH,
                &args![blocks, batch, block_size],
            );
        });
        count = count.wrapping_sub(batch);
    }
}

// Typed from 00d2c680
pub fn hk_thread_memory_get_allocated_size(
    e: &mut Engine,
    this: Ptr,
    block: u32,
    size: i32,
) -> u32 {
    let base = this.addr();
    let mut size = size;
    if size <= LARGEST_ROW_SIZE {
        let class = class_of(e, base, size);
        size = e.mem.i32(class_size_field(base, class));
    }
    let allocator = e.mem.u32(base + ALLOCATOR);
    e.vcall(allocator, SLOT_GET_ALLOCATED_SIZE, &args![block, size])
        .u32()
}
