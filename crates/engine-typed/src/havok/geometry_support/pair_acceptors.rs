use super::shared::all_accept;
use engine_core::prelude::*;

// Typed from 00e49bc0
pub fn two_word_acceptor_asks_last_first_and_stops_at_a_refusal(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    first: u32,
    second: u32,
) -> u32 {
    let this = this.addr();
    let count = e.mem.i32(this.wrapping_add(0x2c));
    all_accept(
        e,
        out,
        (this.wrapping_add(0x28), count),
        8,
        4,
        &[first, second],
    );
    out
}

// Typed from 00e49c20
#[allow(clippy::too_many_arguments)]
pub fn wider_acceptors_pass_all_their_words(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
    word_6: u32,
) -> u32 {
    let this = this.addr();
    let count = e.mem.i32(this.wrapping_add(0x28));
    all_accept(
        e,
        out,
        (this.wrapping_add(0x24), count),
        0xc,
        4,
        &[word_2, word_3, word_4, word_5, word_6],
    );
    out
}
