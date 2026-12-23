//! Stand-ins for the callees of a function under test. What a function passes to a callee the
//! comparison sees by itself, so a stand-in only has to answer, and to answer differently from one
//! call to the next where a loop or a second read depends on it.
#![allow(dead_code)]

use engine_core::prelude::*;

pub const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

/// Where the slots of [`object`] point: nothing else is registered there.
const SLOTS: u32 = 0x00fe_0000;

pub fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

pub fn ret_f(st0: f64) -> Ret {
    Ret {
        st0,
        ..Ret::default()
    }
}

/// A stand-in at each address that answers `eax`.
pub fn stand_ins(e: &mut Engine, addresses: &[u32], eax: u32) {
    for &address in addresses {
        e.register_double(address, move |_, _| ret(eax));
    }
}

/// A stand-in that answers `answers` one after the other, and the last one from then on.
pub fn in_turn(e: &mut Engine, address: u32, answers: &[u32]) {
    let answers = answers.to_vec();
    let mut next = 0;
    e.register_double(address, move |_, _| {
        let answer = answers[next];
        next = (next + 1).min(answers.len() - 1);
        ret(answer)
    });
}

/// As [`in_turn`], in ST0.
pub fn floats_in_turn(e: &mut Engine, address: u32, answers: &[f64]) {
    let answers = answers.to_vec();
    let mut next = 0;
    e.register_double(address, move |_, _| {
        let answer = answers[next];
        next = (next + 1).min(answers.len() - 1);
        ret_f(answer)
    });
}

/// A stand-in that writes `words` where its argument `argument` points and answers `eax`.
pub fn writes(e: &mut Engine, address: u32, argument: usize, words: &[u32], eax: u32) {
    let words = words.to_vec();
    e.register_double(address, move |e, a| {
        for (k, word) in words.iter().enumerate() {
            e.mem.set_u32(a[argument] + 4 * k as u32, *word);
        }
        ret(eax)
    });
}

/// A stand-in that answers `eax` and keeps what its arguments point to, `(argument, words)` each,
/// one call after the other in a block the comparison sees: a caller's local holds what it should.
pub fn keeps(e: &mut Engine, address: u32, kept: &[(usize, u32)], eax: u32) {
    let kept = kept.to_vec();
    let mut at = e.mem.alloc(0x1000);
    let end = at + 0x1000;
    e.register_double(address, move |e, a| {
        for &(argument, words) in &kept {
            for k in 0..words {
                let word = e.mem.u32(a[argument] + 4 * k);
                assert!(at < end, "more was handed over than there is room for");
                e.mem.set_u32(at, word);
                at += 4;
            }
        }
        ret(eax)
    });
}

/// A block that starts with `words` and holds 0x6b bytes behind them.
pub fn block(e: &mut Engine, size: u32, words: &[u32]) -> u32 {
    let at = e.mem.alloc(size.max(4 * words.len() as u32));
    for offset in 0..size {
        e.mem.set_u8(at + offset, 0x6b);
    }
    for (k, word) in words.iter().enumerate() {
        e.mem.set_u32(at + 4 * k as u32, *word);
    }
    at
}

/// A block of floats, no two alike, none with a short mantissa.
pub fn floats(e: &mut Engine, size: u32) -> u32 {
    let at = e.mem.alloc(size);
    for offset in (0..size).step_by(4) {
        let sign = if offset % 12 == 4 { -1.0 } else { 1.0 };
        e.mem
            .set_f32(at + offset, sign * (0.137 + offset as f32 * 0.0713));
    }
    at
}

/// Gives `object` a vtable of its own whose slots (byte offset, answer) answer. `kind` tells the
/// objects of one test apart.
pub fn vtable(e: &mut Engine, object: u32, kind: u32, slots: &[(u32, u32)]) {
    let table = e.mem.alloc(0x500);
    e.mem.set_u32(object, table);
    for &(slot, answer) in slots {
        let address = slot_address(kind, slot);
        e.mem.set_u32(table + slot, address);
        stand_ins(e, &[address], answer);
    }
}

/// The address the slot of a `kind` object calls: a test puts its own stand-in there.
pub fn slot_address(kind: u32, slot: u32) -> u32 {
    SLOTS + kind * 0x1000 + slot
}
