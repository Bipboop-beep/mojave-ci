use engine_core::prelude::*;
fn float_at_target(e: &mut Engine, this_addr: u32) -> f32 {
    let target = e.mem.u32(this_addr + 0x14);
    x87_quiet(e.mem.f32(target + 4))
}

// Typed from 00df7230
pub fn null_record_returns_the_float_only(e: &mut Engine, this: Ptr, node: Ptr) -> f32 {
    let this_addr = this.addr();
    let record = e.mem.u32(node.addr());
    if record != 0 {
        let previous = e.mem.u32(this_addr + 0x18);
        if previous != node.addr() {
            let holder = e.mem.u32(this_addr + 0x10) + 8;
            // The flag is the frame's `node` argument slot (`ESP+0x18` at the call): slot 4
            // writes it there and answers its address, and the byte is tested through that
            // address, so the test is made while the slot is there. (Scoped to the slot call
            // alone, the byte was read from a freed block.)
            let set = e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), node.addr());
                let flag = e.vcall(holder, 4, &args![slot, previous, node]).u32();
                e.mem.u8(flag) != 0
            });
            if !set {
                return float_at_target(e, this_addr);
            }
            let table = e.mem.u32(this_addr + 0x20);
            let index = e.mem.u32(this_addr + 0x1c).wrapping_add(0xd);
            let selector = index
                .wrapping_shl(5)
                .wrapping_add(e.mem.u32(record + 0xc))
                .wrapping_add(table);
            let which = u32::from(e.mem.u8(selector));
            let entry = table
                .wrapping_add(which.wrapping_mul(0x14))
                .wrapping_add(0x9ac);
            let function = e.mem.u32(entry);
            let target = e.mem.u32(this_addr + 0x14);
            // 00df727c: `this + 0x18` read again after the slot-4 call, not the word passed to it.
            let current = e.mem.u32(this_addr + 0x18);
            e.call(
                function,
                &args![current, node, this_addr + 0x20, target, 0u32],
            );
        }
    }
    float_at_target(e, this_addr)
}
