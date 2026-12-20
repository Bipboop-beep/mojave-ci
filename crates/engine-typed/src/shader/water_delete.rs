//! BSShader: water delete.
use engine_core::prelude::*;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_FREE: u32 = 0x00aa_4060;

const ARRAY_VTABLE_010B7F00: u32 = 0x010b_7f00;

const ARRAY_DEALLOCATE_SLOT_010B7F08: u32 = 0x010b_7f08;

// Typed from 00ba11e0
pub fn delete(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    let base = this.addr();
    let buffer = e.mem.u32(base + 4);
    e.mem.set_u32(base, ARRAY_VTABLE_010B7F00);
    if buffer != 0 {
        let deallocate = e.mem.u32(ARRAY_DEALLOCATE_SLOT_010B7F08);
        e.call(deallocate, &args![base, buffer]);
        e.mem.set_u32(base + 4, 0);
        e.mem.set_u32(base + 0xc, 0);
        e.mem.set_u32(base + 8, 0);
    }
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![MEMORY_MANAGER, this]);
    }
    this
}
