use engine_core::prelude::*;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

// Typed from 00cd0e60
pub fn hk_visual_debugger_delete_client(e: &mut Engine, this: Ptr, index: u32) {
    let base = this.addr();
    let entry = e.mem.u32(base + 0x10).wrapping_add(index.wrapping_mul(8));
    let client = e.mem.u32(entry + 4);
    if client != 0 {
        e.call(REMOVE_REFERENCE, &args![client]);
    }
    let first = e.mem.u32(entry);
    if first != 0 {
        e.call(REMOVE_REFERENCE, &args![first]);
    }
    let count = e.mem.u32(base + 0x14).wrapping_sub(1);
    e.mem.set_u32(base + 0x14, count);
    if count != index {
        let data = e.mem.u32(base + 0x10);
        let target = data.wrapping_add(index.wrapping_mul(8));
        let last = data.wrapping_add(count.wrapping_mul(8));
        for word in 0..2 {
            let moved = e.mem.u32(last + 4 * word);
            e.mem.set_u32(target + 4 * word, moved);
        }
    }
}
