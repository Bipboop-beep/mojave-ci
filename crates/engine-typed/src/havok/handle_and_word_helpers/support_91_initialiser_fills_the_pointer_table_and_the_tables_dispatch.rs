use engine_core::prelude::*;
// Typed from 00cf6f90
pub fn initialiser_fills_the_pointer_table_and_the_tables(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    let inner = base.wrapping_add(0x100);
    e.mem.set_u16(inner + 6, 1);
    e.mem.set_u32(inner + 8, 0x010c_63bc);
    e.mem.set_u32(inner, 0x010c_c4e0);
    e.mem.set_u32(inner + 8, 0x010c_c4d0);
    let target = if inner != 0 {
        base.wrapping_add(0x108)
    } else {
        0
    };
    for word in 0..64 {
        e.mem.set_u32(base + 4 * word, target);
    }
    this
}
