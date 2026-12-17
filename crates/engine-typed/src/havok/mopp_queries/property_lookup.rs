use engine_core::prelude::*;

// Typed from 00e63ec0
pub fn first_case_insensitive_match_gives_its_value(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    out: u32,
) -> u32 {
    let this = this.addr();
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(this.wrapping_add(0xc)) {
        let table = e.mem.u32(this.wrapping_add(8));
        let string = e.mem.u32(table.wrapping_add(8 * index).wrapping_add(4)) & 0xffff_fffe;
        if e.call(0x00cb_0fe0, &args![name, string]).i32() as u32 == 0 {
            let table = e.mem.u32(this.wrapping_add(8));
            let value = e.mem.u32(table.wrapping_add(8 * index));
            e.mem.set_u32(out, value);
            return 0;
        }
        index += 1;
    }
    1
}
