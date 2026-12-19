use engine_core::prelude::*;
fn store_empty_relocation_info(e: &mut Engine, at: u32) {
    for array in [0u32, 0xc, 0x18, 0x24] {
        e.mem.set_u32(at + array, 0);
        e.mem.set_u32(at + array + 4, 0);
        e.mem.set_u32(at + array + 8, NOT_OWNED);
    }
    e.mem.set_u32(at + 0x30, 0);
}

const NOT_OWNED: u32 = 0x8000_0000;

// Typed from 00dbd870
pub fn relocation_info_construct(e: &mut Engine, this: Ptr) -> Ptr {
    store_empty_relocation_info(e, this.addr());
    this
}
