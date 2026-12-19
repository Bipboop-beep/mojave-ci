use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00e0cc90
pub fn the_color_table_finds_a_color_by_name_ignoring_case(
    e: &mut Engine,
    this: Ptr,
    name: u32,
) -> u32 {
    let this = this.addr();
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(this + 0xc) {
        let entries = e.mem.u32(this + 8);
        let string = e.mem.u32(entries.wrapping_add(index.wrapping_mul(8))) & 0xffff_fffe;
        if typed_call!(
            FAMILY,
            0x00cb_0fe0,
            crate::havok::streams_and_strings::hkstring_sdk::hk_string_str_casecmp(e, string, name)
        ) as u32
            == 0
        {
            let entries = e.mem.u32(this + 8);
            return e.mem.u32(entries.wrapping_add(index.wrapping_mul(8)) + 4);
        }
        index += 1;
    }
    e.mem.u32(this + 0x14)
}
