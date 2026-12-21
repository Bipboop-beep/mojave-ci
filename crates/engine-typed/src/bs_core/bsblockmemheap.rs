//! `BSCore/bsblockmemheap` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use engine_core::prelude::*;

// Typed from 00aa4860
/// Bind an allocation address to its memory page.
pub fn bs_map_base_block_mem_page_set_at(e: &mut Engine, this: Ptr, key: u32, value: u32) {
    let base = this.addr();
    let bucket = e.vcall(base, 0x4, &args![key]).u32();
    let table = e.mem.u32(base.wrapping_add(8));
    let mut node = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
    while node != 0 {
        let node_key = e.mem.u32(node.wrapping_add(4));
        if e.vcall(base, 0x8, &args![key, node_key]).bool() {
            e.vcall(base, 0x10, &args![node]);
            e.vcall(base, 0xc, &args![node, key, value]);
            return;
        }
        node = e.mem.u32(node);
    }
    let node = e.vcall(base, 0x14, &args![]).u32();
    e.vcall(base, 0xc, &args![node, key, value]);
    let table = e.mem.u32(base.wrapping_add(8));
    let head = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
    e.mem.set_u32(node, head);
    let table = e.mem.u32(base.wrapping_add(8));
    e.mem
        .set_u32(table.wrapping_add(bucket.wrapping_mul(4)), node);
    let count = e.mem.u32(base.wrapping_add(0xc));
    e.mem.set_u32(base.wrapping_add(0xc), count.wrapping_add(1));
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x00aa_4860,
        bs_map_base_block_mem_page_set_at(Ptr, u32, u32)
    )]
}
