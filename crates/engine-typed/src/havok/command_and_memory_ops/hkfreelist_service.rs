use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00dd7540
pub fn hk_free_list_add_space(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let spare = e.mem.u32(base + 0x10);
    if spare != 0 {
        let next = e.mem.u32(spare);
        e.mem.set_u32(base + 0x10, next);
        let first = e.mem.u32(spare + 8);
        e.mem.set_u32(base + 0x20, first);
        let count = e.mem.u32(spare + 0xc);
        let element_size = e.mem.u32(base + 4);
        let end = count
            .wrapping_mul(element_size)
            .wrapping_add(e.mem.u32(spare + 8));
        e.mem.set_u32(base + 0x24, end);
        let head = e.mem.u32(base + 0xc);
        e.mem.set_u32(spare, head);
        let element_size = e.mem.u32(base + 4);
        let used = e.mem.u32(base + 0x28).wrapping_sub(1);
        e.mem.set_u32(base + 0x28, used);
        e.mem.set_u32(base + 0xc, spare);
        let cursor = e.mem.u32(base + 0x20);
        e.mem
            .set_u32(base + 0x20, element_size.wrapping_add(cursor));
        return cursor;
    }
    let block_size = e.mem.u32(base + 0x14);
    let element_size = e.mem.u32(base + 4);
    let elements = if block_size == 0 {
        Some((0x100 / element_size).max(1))
    } else if block_size < e.mem.u32(base + 0x1c) {
        let count = block_size / element_size;
        Some(if count < 8 { 8 } else { count + (count >> 1) })
    } else {
        None
    };
    if let Some(elements) = elements {
        let alignment = e.mem.u32(base + 0x18);
        let size = typed_call!(
            FAMILY,
            0x00dd_73d0,
            crate::havok::methods::hkfreelist_construct(
                e,
                element_size.wrapping_mul(elements),
                alignment
            )
        );
        e.mem.set_u32(base + 0x14, size);
    }
    let allocator = e.mem.u32(base + 0x30);
    let size = e.mem.u32(base + 0x14);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    if block == 0 {
        return 0;
    }
    let allocator = e.mem.u32(base + 0x30);
    let size = e.mem.u32(base + 0x14);
    let allocated = e.vcall(allocator, 0x10, &args![block, size]).u32();
    e.mem.set_u32(block + 4, allocated);
    let alignment = e.mem.u32(base + 0x18);
    let first = alignment.wrapping_add(block).wrapping_add(0xf) & !alignment.wrapping_sub(1);
    e.mem.set_u32(block + 8, first);
    let element_size = e.mem.u32(base + 4);
    let count = allocated.wrapping_sub(first).wrapping_add(block) / element_size;
    e.mem.set_u32(block + 0xc, count);
    let head = e.mem.u32(base + 0xc);
    e.mem.set_u32(base + 0x20, first);
    let count = e.mem.u32(block + 0xc);
    let element_size = e.mem.u32(base + 4);
    let end = count
        .wrapping_mul(element_size)
        .wrapping_add(e.mem.u32(block + 8));
    e.mem.set_u32(base + 0x24, end);
    e.mem.set_u32(block, head);
    let element_size = e.mem.u32(base + 4);
    e.mem.set_u32(base + 0xc, block);
    let count = e.mem.u32(block + 0xc);
    let total = e.mem.u32(base + 0x2c).wrapping_add(count);
    e.mem.set_u32(base + 0x2c, total);
    let count = e.mem.u32(block + 0xc);
    let cursor = e.mem.u32(base + 0x20);
    let used = e.mem.u32(base + 0x28).wrapping_add(count.wrapping_sub(1));
    e.mem.set_u32(base + 0x28, used);
    e.mem
        .set_u32(base + 0x20, element_size.wrapping_add(cursor));
    cursor
}
