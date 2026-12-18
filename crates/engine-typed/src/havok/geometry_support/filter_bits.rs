use engine_core::prelude::*;
// Typed from 00e49040
pub fn bit_test_answers_its_out_pointer(
    e: &mut Engine,
    _this: Ptr,
    out: u32,
    bits: u32,
    index: u32,
) -> u32 {
    let word_index = e.mem.u32(bits).wrapping_add(index / 31);
    let bit = index % 31;
    let word = e.mem.u32(
        bits.wrapping_add(word_index.wrapping_mul(4))
            .wrapping_add(4),
    );
    e.mem.set_u8(out, u8::from(word & (1 << bit) != 0));
    out
}
