use engine_core::prelude::*;

const FAKE_MAP_HASH: u32 = 0x00ff_a108;
const FAKE_MAP_KEYS_EQ: u32 = 0x00ff_a10c;
const FAKE_MAP_SET_VAL: u32 = 0x00ff_a110;
const FAKE_MAP_NEW_ITEM: u32 = 0x00ff_a114;

/// Allocates a working 4-bucket `NiTPointerMap` with all required vtable slots (`+4/+8/+c/+14`).
pub(super) fn make_pointer_map(e: &mut Engine, entries: &[(u32, u8)]) -> u32 {
    e.register(FAKE_MAP_HASH, |_, a| (a[1] % 4).into_ret());
    e.register(FAKE_MAP_KEYS_EQ, |_, a| u32::from(a[1] == a[2]).into_ret());
    e.register(FAKE_MAP_SET_VAL, |e, a| {
        e.mem.set_u32(a[1] + 4, a[2]);
        e.mem.set_u32(a[1] + 8, a[3]);
        Ret::default()
    });
    e.register(FAKE_MAP_NEW_ITEM, |e, _| e.mem.alloc(0xc).into_ret());
    let vt = e.mem.alloc(0x20);
    e.mem.set_u32(vt + 0x04, FAKE_MAP_HASH);
    e.mem.set_u32(vt + 0x08, FAKE_MAP_KEYS_EQ);
    e.mem.set_u32(vt + 0x0c, FAKE_MAP_SET_VAL);
    e.mem.set_u32(vt + 0x14, FAKE_MAP_NEW_ITEM);
    let table = e.mem.alloc(16);
    for &(k, v) in entries {
        let bucket = (k % 4) * 4;
        let item = e.mem.alloc(0xc);
        e.mem.set_u32(item, e.mem.u32(table + bucket));
        e.mem.set_u32(item + 4, k);
        e.mem.set_u8(item + 8, v);
        e.mem.set_u32(table + bucket, item);
    }
    let map = e.mem.alloc(0x10);
    e.mem.set_u32(map, vt);
    e.mem.set_u32(map + 4, 4);
    e.mem.set_u32(map + 8, table);
    map
}
