use engine_core::prelude::*;
// Typed from 00db78a0
pub fn every_object_with_a_word_is_told_its_value(
    e: &mut Engine,
    this: u32,
    array: u32,
    values: u32,
) {
    if e.mem.u32(array) == 0 {
        return;
    }
    let mut at = array;
    let offset = values.wrapping_sub(array);
    loop {
        let value = e.mem.u32(at.wrapping_add(offset));
        if value == 0 {
            return;
        }
        let first = e.mem.u32(e.mem.u32(at) + 0xc);
        if first != 0 {
            e.vcall(this, 0xc, &args![first, value]);
        }
        at += 4;
        if e.mem.u32(at) == 0 {
            return;
        }
    }
}
