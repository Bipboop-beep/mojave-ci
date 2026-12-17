use engine_core::prelude::*;
// Typed from 00e48830
pub fn the_group_filter_answers_its_out_pointer(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    first: u32,
    second: u32,
) -> u32 {
    let this = this.addr();
    if (first ^ second) & 0xffff_0000 != 0 || first & 0xffff_0000 == 0 {
        let word = e.mem.u32(this.wrapping_add(0x34 + 4 * (first & 0x1f)));
        e.mem
            .set_u8(out, u8::from(word & (1 << (second & 0x1f)) != 0));
        return out;
    }
    let hit = (((second >> 5) ^ first) & 0x3e0 != 0) && (((first >> 5) ^ second) & 0x3e0 != 0);
    e.mem.set_u8(out, u8::from(hit));
    out
}
