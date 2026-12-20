use super::shared::all_accept;
use engine_core::prelude::*;

// Typed from 00e49c90
pub fn wider_acceptors_pass_all_their_words(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
) -> u32 {
    let this = this.addr();
    let count = e.mem.i32(this.wrapping_add(0x24));
    all_accept(
        e,
        out,
        (this.wrapping_add(0x20), count),
        0x10,
        0,
        &[word_2, word_3, word_4, word_5],
    );
    out
}

// Typed from 00e49cf0
#[allow(clippy::too_many_arguments)]
pub fn wider_acceptors_pass_all_their_words_ov2(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
    word_6: u32,
    word_7: u32,
    word_8: u32,
) -> u32 {
    let this = this.addr();
    let count = e.mem.i32(this.wrapping_add(0x28));
    all_accept(
        e,
        out,
        (this.wrapping_add(0x24), count),
        0xc,
        0,
        &[word_2, word_3, word_4, word_5, word_6, word_7, word_8],
    );
    out
}

// Typed from 00e49d60
pub fn wider_acceptors_pass_all_their_words_ov3(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    first: u32,
    second: u32,
) -> u32 {
    let this = this.addr();
    let count = e.mem.i32(this.wrapping_add(0x20));
    all_accept(
        e,
        out,
        (this.wrapping_add(0x1c), count),
        0x14,
        4,
        &[first, second],
    );
    out
}
