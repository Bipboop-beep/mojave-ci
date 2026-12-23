use engine_core::prelude::*;

/// A sequence: the vtable, a count of items, the item and ID tag arrays, and words at the fields
/// the tests read.
pub(super) fn sequence_with_tags(e: &mut Engine, count: u32, vtable: u32) -> u32 {
    let this = e.mem.alloc(0x80);
    e.mem.set_u32(this, vtable);
    e.mem.set_u32(this + 0xc, count);
    let items = e.mem.alloc(0x10 * count.max(1));
    for i in 0..count {
        e.mem.set_u32(items + 0x10 * i, vtable);
        e.mem
            .set_u8(items + 0x10 * i + 0xd, (i as u8).wrapping_add(3));
    }
    e.mem.set_u32(this + 0x14, items);
    let tags = e.mem.alloc(0x14 * count.max(1));
    e.mem.set_u32(this + 0x18, tags);
    this
}
