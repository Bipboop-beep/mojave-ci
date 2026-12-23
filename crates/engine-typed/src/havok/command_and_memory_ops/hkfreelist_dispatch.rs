use engine_core::prelude::*;
// Typed from 00dd72f0
pub fn hk_free_list_walk_memory_block_list(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    callback: u32,
    context_a: u32,
    context_b: u32,
) {
    let base = this.addr();
    let mut block = first;
    if block == 0 {
        return;
    }
    let mut size = e.mem.u32(base + 4);
    loop {
        let count = e.mem.u32(block + 0xc);
        let mut element = e.mem.u32(block + 8);
        let end = size.wrapping_mul(count).wrapping_add(element);
        if element < end {
            loop {
                let element_size = e.mem.u32(base + 4);
                e.call(
                    callback,
                    &args![
                        element,
                        element_size,
                        block & 0xffff_ff00,
                        context_a,
                        context_b
                    ],
                );
                size = e.mem.u32(base + 4);
                element = element.wrapping_add(size);
                if element >= end {
                    break;
                }
            }
        }
        block = e.mem.u32(block);
        if block == 0 {
            break;
        }
    }
}
