use engine_core::prelude::*;
fn add_word(e: &mut Engine, at: u32, delta: u32) {
    let value = e.mem.u32(at).wrapping_add(delta);
    e.mem.set_u32(at, value);
}

// Typed from 00e0a070
pub fn hkp_mopp_default_splitter_release_node(e: &mut Engine, this: Ptr, node: Ptr) {
    let me = this.addr();
    let node = node.addr();
    if node == 0 {
        return;
    }
    let (head, count) = if e.mem.u8(node + 4) != 0 {
        (me + 0x18, me + 0x1c)
    } else {
        (me + 0x10, me + 0x14)
    };
    let next = e.mem.u32(head);
    e.mem.set_u32(node, next);
    add_word(e, count, 1);
    e.mem.set_u32(head, node);
}
