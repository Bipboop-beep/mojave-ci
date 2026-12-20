use engine_core::prelude::*;
// Typed from 00e3c240
pub fn set_table_tag(e: &mut Engine, this: Ptr, index: u32, value: u16) {
    let table = e.mem.u32(this.addr() + 0x24);
    e.mem.set_u16(
        index.wrapping_shl(4).wrapping_add(table).wrapping_add(0xc),
        value,
    );
}

// Typed from 00e3d060
pub fn set_shape_tag(e: &mut Engine, this: Ptr, key: u32, value: u16) {
    let this = this.addr();
    let shift = e.mem.u32(this.wrapping_add(0x1c));
    let high = key.wrapping_shr(shift);
    if high == 0 {
        let slot = (e.mem.u32(this.wrapping_add(0x20)) & key).wrapping_shl(4);
        let table = e.mem.u32(this.wrapping_add(0x6c));
        e.mem
            .set_u16(slot.wrapping_add(table).wrapping_add(0xc), value);
        return;
    }
    let low = e.mem.u32(this.wrapping_add(0x24)) & key;
    let entries = e.mem.u32(this.wrapping_add(0x78));
    let mut entry = high.wrapping_sub(1);
    let tag = e.mem.u16(
        entry
            .wrapping_mul(0x50)
            .wrapping_add(entries)
            .wrapping_add(0x44),
    );
    if tag != 0xffff {
        entry = u32::from(tag);
    }
    let target = e.mem.u32(
        entry
            .wrapping_mul(0x50)
            .wrapping_add(entries)
            .wrapping_add(0x34),
    );
    e.mem
        .set_u16(target.wrapping_add(low.wrapping_mul(2)), value);
}
