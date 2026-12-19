use engine_core::prelude::*;
fn copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
    for word in 0..words {
        let value = e.mem.u32(from.wrapping_add(4 * word));
        e.mem.set_u32(to.wrapping_add(4 * word), value);
    }
}

// Typed from 00d50570
pub fn copies_vectors_into_the_slots_from_start(
    e: &mut Engine,
    this: Ptr,
    start: i32,
    count: i32,
    source: Ptr,
) {
    let end = start.wrapping_add(count);
    if start < end {
        let mut offset = (start as u32) << 4;
        let mut from = source.addr();
        for _ in 0..end.wrapping_sub(start) as u32 {
            let array = e.mem.u32(this.addr() + 0x28);
            copy_words(e, from, array.wrapping_add(offset), 4);
            offset = offset.wrapping_add(0x10);
            from = from.wrapping_add(0x10);
        }
    }
}
