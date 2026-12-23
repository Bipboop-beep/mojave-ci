use engine_core::prelude::*;
// Typed from 00cf4f00
pub fn clear_collision_bit(e: &mut Engine, this: Ptr, index: u32) {
    let word_at = this.addr() + 0x50 + (index >> 5) * 4;
    let before = e.mem.u32(word_at);
    let after = !(1u32 << (index & 0x1f)) & before;
    if before != after {
        e.mem.set_u32(word_at, after);
        let count = e.mem.u16(this.addr() + 0x26);
        e.mem.set_u16(this.addr() + 0x26, count.wrapping_add(1));
    }
}

// Typed from 00cf4f30
pub fn set_collision_bit(e: &mut Engine, this: Ptr, index: u32) {
    let word_at = this.addr() + 0x50 + (index >> 5) * 4;
    let before = e.mem.u32(word_at);
    let after = (1u32 << (index & 0x1f)) | before;
    if before != after {
        e.mem.set_u32(word_at, after);
        let count = e.mem.u16(this.addr() + 0x26);
        e.mem
            .set_u16(this.addr() + 0x26, count.wrapping_add(0xffff));
    }
}

// Typed from 00cf5080
pub fn read_key_second(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    let data = e.mem.u32(this.addr() + 8);
    e.mem.u32(data.wrapping_add(key << 4).wrapping_add(4))
}

// Typed from 00cf50a0
pub fn store_indexed_word(e: &mut Engine, this: Ptr, index: u32, value: u32) {
    let data = e.mem.u32(this.addr() + 0x18);
    e.mem
        .set_u32(data.wrapping_add(index << 4).wrapping_add(4), value);
}
