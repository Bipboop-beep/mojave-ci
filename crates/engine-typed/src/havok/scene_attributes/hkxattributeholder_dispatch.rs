use engine_core::prelude::*;
// Typed from 00e5c490
pub fn the_name_search_ignores_case_and_the_flag_bit(e: &mut Engine, this: Ptr, name: u32) -> i32 {
    let base = this.addr();
    let mut index = 0i32;
    while index < e.mem.i32(base + 8) {
        let data = e.mem.u32(base + 4);
        let entry_name = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(8))) & 0xffff_fffe;
        if engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fe0, crate::havok::streams_and_strings::hkstring_sdk::hk_string_str_casecmp(e,crate::word_as(entry_name),crate::word_as(name)); registers entry_name, name).i32() as u32
            == 0
        {
            return index;
        }
        index += 1;
    }
    -1
}
