use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const STRING_ALLOCATOR_SLOT: u32 = 0x0c;

use crate::havok::array_growth_helpers::support_94_a_full_array_is_grown_through_the_array_routine_first_scene::push_word_with;

// Typed from 00d61910
pub fn splits_at_the_separator(e: &mut Engine, this: Ptr, separator: u8, pieces: Ptr) -> i32 {
    let data = e.mem.u32(this.addr());
    push_word_with(e, pieces.addr(), data, STRING_ALLOCATOR_SLOT);
    let mut count = e.mem.i32(pieces.addr().wrapping_add(4));
    let mut found = typed_call!(FAMILY,0x00d6_1600, crate::havok::array_growth_helpers::support_94_finds_a_character_below_the_end_dispatch::finds_a_character_below_the_end(e, this, separator, 1_i32, 0x7fff_ffff_i32));
    while found >= 0 {
        let data = e.mem.u32(this.addr());
        e.mem.set_u8(data.wrapping_add(found as u32), 0);
        let data = e.mem.u32(this.addr());
        let next = data.wrapping_add(found as u32).wrapping_add(1);
        push_word_with(e, pieces.addr(), next, STRING_ALLOCATOR_SLOT);
        count = e.mem.i32(pieces.addr().wrapping_add(4));
        found = typed_call!(FAMILY,0x00d6_1600, crate::havok::array_growth_helpers::support_94_finds_a_character_below_the_end_dispatch::finds_a_character_below_the_end(e, this, separator, found.wrapping_add(1), 0x7fff_ffff_i32));
    }
    count
}
