use engine_core::prelude::*;
const BASE_VTABLE: u32 = 0x010d_7c10;

const VTABLE: u32 = 0x010d_7c34;

pub(in crate::havok) fn free_segments(e: &mut Engine, base: u32) {
    let sentinel = base + 0xa4;
    let mut segment = word(e, base + 0xa8);
    if segment != sentinel {
        loop {
            let size = word(e, segment + 0xc);
            let server = word(e, base + 0x98);
            let next = word(e, segment + 4);
            e.vcall(server, 0x10, &args![segment, size]);
            segment = next;
            if next == sentinel {
                break;
            }
        }
    }
}

fn word(e: &Engine, address: u32) -> u32 {
    e.mem.u32(address)
}

pub(in crate::havok) fn bin_address(base: u32, index: u32) -> u32 {
    base.wrapping_add(0x18).wrapping_add(index.wrapping_mul(4))
}

use crate::havok::kdtree_and_streams::hklargeblockallocator_allocation_checks::put;

// Typed from 00dd7e00
pub fn hk_large_block_allocator_compute_tree_index(_e: &mut Engine, size: u32) -> i32 {
    let high = size >> 8;
    if high == 0 {
        return 0;
    }
    if high > 0xffff {
        return 0x1f;
    }
    let first = (high.wrapping_add(0xffff_ff00) >> 16) & 8;
    let mut value = high << first;
    let second = (value.wrapping_add(0xffff_f000) >> 16) & 4;
    value <<= second;
    let third = (value.wrapping_add(0xffff_c000) >> 16) & 2;
    value <<= third;
    let position = (value >> 15)
        .wrapping_sub(third)
        .wrapping_sub(first.wrapping_add(second))
        .wrapping_add(14);
    let next_bit = (size >> (position.wrapping_add(7) & 31)) & 1;
    next_bit.wrapping_add(position.wrapping_mul(2)) as i32
}

// Typed from 00dd7e70
pub fn is_the_base_two_logarithm_of_a_power_of_two(_e: &mut Engine, value: u32) -> u32 {
    let mut v = value.wrapping_sub(1);
    let mut sum = (v >> 12) & 0x10;
    v >>= sum;
    let step = (v >> 5) & 8;
    v >>= step;
    sum += step;
    let step = (v >> 2) & 4;
    v >>= step;
    sum += step;
    let step = (v >> 1) & 2;
    v >>= step;
    sum += step;
    let last = (v >> 1) & 1;
    v >>= last;
    v.wrapping_add(sum).wrapping_add(last)
}

// Typed from 00dd7ec0
pub fn hk_large_block_allocator_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    free_segments(e, this.addr());
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}

// Typed from 00dd80d0
pub fn hk_large_block_allocator_unlink_large_chunk(e: &mut Engine, this: Ptr, chunk: Ptr) {
    let base = this.addr();
    let node = chunk.addr();
    let mut replacement = word(e, node + 0xc);
    let parent = word(e, node + 0x18);
    if replacement == node {
        let mut slot = node + 0x14;
        let mut current = word(e, slot);
        let mut has_child = true;
        if current == 0 {
            slot = node + 0x10;
            current = word(e, slot);
            if current == 0 {
                replacement = 0;
                has_child = false;
            }
        }
        if has_child {
            loop {
                if word(e, current + 0x14) != 0 {
                    slot = current + 0x14;
                } else if word(e, current + 0x10) != 0 {
                    slot = current + 0x10;
                } else {
                    break;
                }
                current = word(e, slot);
            }
            put(e, slot, 0);
            replacement = current;
        }
    } else {
        let previous = word(e, node + 8);
        put(e, previous + 0xc, replacement);
        put(e, replacement + 8, previous);
    }
    if parent == 0 {
        return;
    }
    let index = word(e, node + 0x1c);
    let bin = bin_address(base, index);
    if node == word(e, bin) {
        put(e, bin, replacement);
        if replacement == 0 {
            let bitmap = word(e, base + 8) & !1u32.wrapping_shl(index);
            put(e, base + 8, bitmap);
            return;
        }
    } else {
        if word(e, parent + 0x10) == node {
            put(e, parent + 0x10, replacement);
        } else {
            put(e, parent + 0x14, replacement);
        }
        if replacement == 0 {
            return;
        }
    }
    put(e, replacement + 0x18, parent);
    let first_child = word(e, node + 0x10);
    if first_child != 0 {
        put(e, replacement + 0x10, first_child);
        put(e, first_child + 0x18, replacement);
    }
    let second_child = word(e, node + 0x14);
    if second_child != 0 {
        put(e, replacement + 0x14, second_child);
        put(e, second_child + 0x18, replacement);
    }
}
