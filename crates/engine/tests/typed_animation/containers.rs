use super::{block, words};
use engine_core::Engine;

/// The map's vtables, copied from the executable's: the `NiTPointerMap` instance's
/// (`0101ded0`: the scalar deleting destructor, the hash, the compare, `SetValue`, the no-op
/// clear, the node allocator, the node free) and the `NiTMapBase`'s (`0101def0`: its own
/// deleting destructor, the same middle, and `_purecall` twice).
const SEQUENCE_MAP_SLOTS: [u32; 7] = [
    0x0049_c080,
    0x0049_c4c0,
    0x0069_1e50,
    0x0049_c4e0,
    0x0045_34f0,
    0x0048_6a90,
    0x0066_6050,
];
const MAP_BASE_SLOTS: [u32; 7] = [
    0x0049_c5a0,
    0x0049_c4c0,
    0x0069_1e50,
    0x0049_c4e0,
    0x0045_34f0,
    0x00ec_60fa,
    0x00ec_60fa,
];

/// Both vtables at their true addresses (the page the executable holds them on, mapped and
/// filled with the slots above); the derived one's address back.
pub(super) fn map_vtables(e: &mut Engine) -> u32 {
    e.map(0x0101_d000, 0x1000);
    words(e, 0x0101_ded0, &SEQUENCE_MAP_SLOTS);
    words(e, 0x0101_def0, &MAP_BASE_SLOTS);
    0x0101_ded0
}

/// The map's parts at `map`: the vtable, the bucket count, the bucket array and the nodes
/// (next, key, value), each put at the head of its key's bucket.
pub(super) fn fill_map(e: &mut Engine, map: u32, vt: u32, buckets: u32, entries: &[(u32, u32)]) {
    let table = e.mem.alloc(4 * buckets.max(1));
    words(e, map, &[vt, buckets, table, entries.len() as u32]);
    for &(k, v) in entries {
        let at = table + 4 * (k % buckets.max(1));
        let head = e.mem.u32(at);
        let node = block(e, 0xc, &[head, k, v]);
        e.mem.set_u32(at, node);
    }
}

/// A doubly-linked list of plain words: head, tail and count at the list, and the nodes (next,
/// prev, element).
pub(super) fn list(e: &mut Engine, elements: &[u32]) -> u32 {
    let nodes: Vec<u32> = elements.iter().map(|_| e.mem.alloc(0xc)).collect();
    for (i, &v) in elements.iter().enumerate() {
        let next = if i + 1 < nodes.len() { nodes[i + 1] } else { 0 };
        let prev = if i > 0 { nodes[i - 1] } else { 0 };
        words(e, nodes[i], &[next, prev, v]);
    }
    let head = nodes.first().copied().unwrap_or(0);
    let tail = nodes.last().copied().unwrap_or(0);
    block(e, 0xc, &[head, tail, elements.len() as u32])
}

pub(super) fn install_sequence_map(e: &mut Engine, this: u32, entries: &[(u32, u32)]) {
    const SEQUENCES: u32 = 0xdc;
    let vt = map_vtables(e);
    let map = e.mem.alloc(0x10);
    fill_map(e, map, vt, 5, entries);
    e.mem.set_u32(this + SEQUENCES, map);
}
