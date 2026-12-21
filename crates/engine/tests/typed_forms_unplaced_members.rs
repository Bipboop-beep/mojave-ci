//! The differential test of the forms family's small members between its units
//! (`engine_typed::forms::unplaced_members`) against their translations.
//!
//! The record and member getters run on a block of `0x6b`. `TESLeveledList`'s copy, compare and
//! save run on a world from a seed: two leveled lists (vtable slots 0x10 and 0x14 and the flag
//! getters answering bytes the seed sets, the word at +0x10), each with an embedded list of none to
//! five entries (now and then a null entry), each entry with its form, its two 16-bit fields and an
//! extra data or keyframe or none. The second list is the first with one change the seed picks, so
//! the compare reaches every exit.
//!
//! What stands in: the cast (the object's word), the list's clear, head, set-first and insert-after,
//! the allocator (blocks of `0x6b`, failing on the call the test names), the entry's and extra
//! data's constructors, the flag getters and setters, the save buffer's change flags and mask test, its form id and byte writes (each kept in
//! a log), the counted value's start and finish and the keyframe's time.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::forms::{unplaced_members, FORMS};

/// Where the stand-ins count and keep what they were handed.
const CONTROL: u32 = 0x0350_0000;
const C_ALLOC: u32 = 0;
const C_FAIL_AT: u32 = 1;
const C_INSERT: u32 = 2;
const C_SAVE_BYTES: u32 = 3;
const C_SET_FIRST: u32 = 5;
const C_FORM_ID: u32 = 6;
/// The save log: each written byte run appended here.
const LOG: u32 = CONTROL + 0x100;
const LOG_END: u32 = CONTROL + 0x80;
const KEYFRAME_TIME: u32 = 8;

/// The exe's globals the members read.
const DEFAULT_TRIPLE: u32 = 0x011f_426c;
const FORM_TYPE_TABLE: u32 = 0x0118_7004;
const NO_TIME: u32 = 0x0101_2054;
const LOAD_ERROR_SEEN: u32 = 0x0120_2d63;
/// The double 1.0 an extra data's empty test compares its float with (0040e9d9).
const ONE: u32 = 0x0101_2070;

/// A leveled list: its vtable, the embedded list node (+4), the flags byte (+0xd; all levels 1,
/// each item 2, use all 4), the word at +0x10, the script-added list (+0x14), the answers of its
/// slots, the cast's answer, and where the extra data setter keeps what it was handed.
const L_NODE: u32 = 4;
const L_FLAGS: u32 = 0xd;
const L_WORD_10: u32 = 0x10;
const L_SCRIPT_ADDED: u32 = 0x14;
const L_SLOT_10: u32 = 0x20;
const L_SLOT_14: u32 = 0x24;
const L_CAST: u32 = 0x28;
const L_SET: u32 = 0x34;
const L_SIZE: u32 = 0x50;
/// A save buffer's change flags (unaligned, +0x17).
const BUFFER_FLAGS: u32 = 0x17;
/// Where the stand-in slots are registered.
const VT_FN: u32 = 0x00ff_e000;

/// The `typed_call!`s into families these Diffs do not name: the allocator, the extra data byte
/// setter, the save buffer's kind and mask test, the form id save, `__RTDynamicCast` (stood in),
/// the script-added list's clear. Each has its own test.
const BY_ADDRESS: &[u32] = &[
    0x0047_0470,
    0x0040_1000,
    0x0040_1030,
    0x00ec_43fb,
    0x0042_e680,
    0x0042_8110,
    0x0042_80f0,
    0x0086_5df0,
];

struct Draw(u32);

impl Draw {
    fn next(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (self.0 >> 16) % n
    }
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn count(e: &mut Engine, k: u32) -> u32 {
    let at = CONTROL + 4 * k;
    let n = e.mem.u32(at) + 1;
    e.mem.set_u32(at, n);
    n
}

/// `n` bytes of `0x6b`.
fn block(e: &mut Engine, n: u32) -> u32 {
    let b = e.mem.alloc(n);
    for i in 0..n {
        e.mem.set_u8(b + i, 0x6b);
    }
    b
}

/// Appends `n` bytes from `at` to the log.
fn log_bytes(e: &mut Engine, at: u32, n: u32) {
    let end = e.mem.u32(LOG_END);
    for i in 0..n {
        let b = e.mem.u8(at + i);
        e.mem.set_u8(LOG + end + i, b);
    }
    e.mem.set_u32(LOG_END, end + n);
}

fn answer_at<const AT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0] + AT))
}

fn keep<const AT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0] + AT, a[1]);
    Ret::default()
}

fn globals(e: &mut Engine) {
    e.map(CONTROL, 0x1000);
    for page in [0x011f_4000, 0x0118_7000, 0x0101_2000, 0x0120_2000] {
        e.map(page, 0x1000);
    }
    for i in 0..3 {
        e.mem.set_u32(DEFAULT_TRIPLE + 4 * i, 0x0a0b_0c00 + i);
    }
    for t in 0..0x79 {
        e.mem
            .set_u32(FORM_TYPE_TABLE + 12 * t, 0x0101_0000 + t * 0x10);
    }
    e.mem.set_u32(NO_TIME, (-1.0f32).to_bits());
    e.mem.set_f64(ONE, 1.0);
    e.mem.set_u32(LOAD_ERROR_SEEN - 3, 0x6b6b_6b6b);
    e.mem.set_u32(LOAD_ERROR_SEEN + 1, 0x6b6b_6b6b);
}

fn stand_ins(e: &mut Engine) {
    globals(e);
    e.register(VT_FN + 0x10, answer_at::<L_SLOT_10>);
    e.register(VT_FN + 0x14, answer_at::<L_SLOT_14>);
    e.register(0x00ec_43fb, |e, a| {
        ret(if a[0] == 0 {
            0
        } else {
            e.mem.u32(a[0] + L_CAST)
        })
    });
    // The lists' emptying (`00487900`) runs: an entry's delete, and the head's removal, which
    // pulls the next node's item and link into the head.
    e.register(0x0063_f7b0, |e, a| {
        let next = e.mem.u32(a[0] + 4);
        let (item, link) = if next == 0 {
            (0, 0)
        } else {
            (e.mem.u32(next), e.mem.u32(next + 4))
        };
        e.mem.set_u32(a[0], item);
        e.mem.set_u32(a[0] + 4, link);
        Ret::default()
    });
    e.register(0x0040_1000, |e, a| {
        if count(e, C_ALLOC) == e.mem.u32(CONTROL + 4 * C_FAIL_AT) {
            ret(0)
        } else {
            ret(block(e, a[0]))
        }
    });
    e.register(0x005a_e3d0, |e, a| {
        count(e, C_SET_FIRST);
        let item = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], item);
        Ret::default()
    });
    e.register(0x0090_5820, |e, a| {
        count(e, C_INSERT);
        let node = block(e, 8);
        let item = e.mem.u32(a[1]);
        let next = e.mem.u32(a[0] + 4);
        e.mem.set_u32(node, item);
        e.mem.set_u32(node + 4, next);
        e.mem.set_u32(a[0] + 4, node);
        Ret::default()
    });
    e.register(0x0042_e680, keep::<L_SET>);
    e.register(0x0042_8110, |e, a| {
        let flags = e.mem.u32(a[0] + BUFFER_FLAGS);
        e.mem.set_u32(a[1], flags);
        ret(a[1])
    });
    e.register(0x0042_80f0, |e, a| {
        ret(u32::from(e.mem.u32(a[0]) & a[1] != 0))
    });
    e.register(0x0086_5f20, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x0086_5ff0, |e, a| {
        e.mem.set_u32(CONTROL + 0x40, a[1]);
        e.mem.set_u32(CONTROL + 0x44, a[2]);
        Ret::default()
    });
    e.register(0x0086_5df0, |e, a| {
        count(e, C_FORM_ID);
        e.mem.set_u32(LOG_END + 4, a[1]);
        log_bytes(e, LOG_END + 4, 4);
        Ret::default()
    });
    e.register(0x0086_5e50, |e, a| {
        count(e, C_SAVE_BYTES);
        log_bytes(e, a[1], a[2]);
        Ret::default()
    });
    // The exe's getter loads the keyframe's +8 field; widened to a double so the store rounds it.
    e.register(0x0048_8d50, |e, a| Ret {
        st0: e.mem.f64(a[0] + KEYFRAME_TIME),
        ..Ret::default()
    });
}

/// Doubles a keyframe answers: one rounding up at 24 bits, a signalling NaN, past `f32::MAX`, a
/// tie that rounds to even, and one whose low word is the float 1.0 that, with no word at +0,
/// makes an extra data empty (0040e9ca, 0040e9d6).
const TIMES: [u64; 5] = [
    0x3ff0_0000_1000_0001,
    0x7ff0_0000_0000_0001,
    0x47f0_0000_0000_0000,
    0x3ff0_0000_1000_0000,
    0x3ff0_0000_3f80_0000,
];

/// An entry: form, fields, and an extra data (empty or not, differing word) or keyframe or none.
fn entry(e: &mut Engine, d: &mut Draw) -> u32 {
    let entry = block(e, 0xc);
    e.mem.set_u32(entry, 0x0001_0000 + d.next(3));
    e.mem.set_u16(entry + 4, [0, 1, 0xffff][d.next(3) as usize]);
    e.mem.set_u16(entry + 6, [2, 0x8000][d.next(2) as usize]);
    let extra = match d.next(3) {
        0 => 0,
        _ => {
            let x = block(e, 0x10);
            e.mem.set_u32(x, d.next(2));
            e.mem.set_u32(x + 4, d.next(2));
            e.mem.set_u64(
                x + KEYFRAME_TIME,
                TIMES[d.next(TIMES.len() as u32) as usize],
            );
            x
        }
    };
    e.mem.set_u32(entry + 8, extra);
    entry
}

/// A leveled list's object: its vtable, answers and fields; its list left empty.
fn leveled(e: &mut Engine, d: &mut Draw, vt: u32) -> u32 {
    let l = block(e, L_SIZE);
    e.mem.set_u32(l, vt);
    e.mem.set_u32(l + L_NODE, 0);
    e.mem.set_u32(l + L_NODE + 4, 0);
    e.mem.set_u32(l + L_WORD_10, 0x00c0_0000 + d.next(2));
    e.mem
        .set_u32(l + L_SLOT_10, [0, 1, 0x100][d.next(3) as usize]);
    e.mem.set_u32(l + L_SLOT_14, d.next(2));
    e.mem.set_u8(l + L_FLAGS, d.next(8) as u8);
    e.mem.set_u32(l + L_SCRIPT_ADDED, 0);
    e.mem.set_u32(l + L_SCRIPT_ADDED + 4, 0);
    e.mem.set_u32(l + L_CAST, l);
    l
}

/// Fills `list`'s embedded list with `entries` (a null among them stays).
fn fill(e: &mut Engine, list: u32, entries: &[u32]) {
    let mut node = list + L_NODE;
    for (i, &item) in entries.iter().enumerate() {
        e.mem.set_u32(node, item);
        if i + 1 < entries.len() {
            let next = block(e, 8);
            e.mem.set_u32(node + 4, next);
            node = next;
        } else {
            e.mem.set_u32(node + 4, 0);
        }
    }
}

struct World {
    this: u32,
    other: u32,
}

/// The two lists of a seed.
fn world(e: &mut Engine, seed: u32) -> World {
    stand_ins(e);
    let mut d = Draw(seed);
    let vt = e.mem.alloc(0x20);
    e.mem.set_u32(vt + 0x10, VT_FN + 0x10);
    e.mem.set_u32(vt + 0x14, VT_FN + 0x14);
    d.next(3);
    e.mem.set_u32(CONTROL + 4 * C_FAIL_AT, u32::MAX);
    let this = leveled(e, &mut d, vt);
    let n = d.next(6) as usize;
    let mut entries: Vec<u32> = (0..n).map(|_| entry(e, &mut d)).collect();
    if n > 1 && d.next(4) == 0 {
        entries[d.next(n as u32) as usize] = 0;
    }
    fill(e, this, &entries);
    // The other: a copy of this one's fields and entries, then one change.
    let other = block(e, L_SIZE);
    for i in (0..L_SIZE).step_by(4) {
        let w = e.mem.u32(this + i);
        e.mem.set_u32(other + i, w);
    }
    e.mem.set_u32(other + L_CAST, other);
    let mut copies: Vec<u32> = entries
        .iter()
        .map(|&x| {
            if x == 0 {
                return 0;
            }
            let c = block(e, 0xc);
            for i in (0..0xc).step_by(4) {
                let w = e.mem.u32(x + i);
                e.mem.set_u32(c + i, w);
            }
            c
        })
        .collect();
    let change = d.next(16);
    let pick = |d: &mut Draw, v: &Vec<u32>| {
        v.iter()
            .position(|&x| x != 0)
            .map(|i| (i + d.next(2) as usize).min(v.len() - 1))
    };
    match change {
        0 => e.mem.set_u32(other + L_CAST, 0),
        1 => e.mem.set_u8(other + L_FLAGS, e.mem.u8(this + L_FLAGS) ^ 1),
        2 => e
            .mem
            .set_u32(other + L_SLOT_14, 1 - e.mem.u32(this + L_SLOT_14)),
        3 => e.mem.set_u32(other + L_SLOT_10, 7),
        4 => e.mem.set_u8(other + L_FLAGS, e.mem.u8(this + L_FLAGS) ^ 4),
        5 => e.mem.set_u32(other + L_WORD_10, 0x00d0_0000),
        6 => {
            copies.pop();
        }
        7 => copies.push(entry(e, &mut d)),
        8..=12 => {
            if let Some(i) = pick(&mut d, &copies) {
                let c = copies[i];
                if c != 0 {
                    match change {
                        8 => e.mem.set_u32(c, 0x0002_0000),
                        9 => e.mem.set_u16(c + 6, 3),
                        10 => e.mem.set_u16(c + 4, 9),
                        11 => {
                            let x = if e.mem.u32(c + 8) == 0 {
                                let y = block(e, 0x10);
                                e.mem.set_u32(y, d.next(2));
                                e.mem.set_f32(y + KEYFRAME_TIME, 1.0);
                                y
                            } else {
                                0
                            };
                            e.mem.set_u32(c + 8, x);
                        }
                        _ => {
                            let x = e.mem.u32(c + 8);
                            if x != 0 {
                                let y = block(e, 0x10);
                                e.mem.set_u32(y, e.mem.u32(x));
                                e.mem.set_u32(y + 4, 1 - (e.mem.u32(x + 4) & 1));
                                e.mem.set_u32(c + 8, y);
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
    fill(e, other, &copies);
    if copies.is_empty() {
        e.mem.set_u32(other + L_NODE, 0);
        e.mem.set_u32(other + L_NODE + 4, 0);
    }
    World { this, other }
}

/// Whether an extra data is empty as 0040e9c0 tests it: no word at +0 (0040e9ca) and 1.0 at +8
/// (0040e9d6).
fn extra_empty(e: &Engine, extra: u32) -> bool {
    e.mem.u32(extra) == 0 && e.mem.f32(extra + KEYFRAME_TIME) == 1.0
}

/// The allocation copying `list` makes for its first extra data, counted from 1: the copy
/// (004887a0) allocates each entry up to the first null one (00488831), then a copy of its extra
/// data when it has one that is not empty (004888a5, 004888b3).
fn first_extra_allocation(e: &Engine, list: u32) -> Option<u32> {
    let mut allocations = 0;
    let mut node = list + L_NODE;
    while node != 0 {
        let entry = e.mem.u32(node);
        if entry == 0 {
            return None;
        }
        allocations += 1;
        let extra = e.mem.u32(entry + 8);
        if extra != 0 && !extra_empty(e, extra) {
            return Some(allocations + 1);
        }
        node = e.mem.u32(node + 4);
    }
    None
}

/// After `source` was copied into `this`: how many copies got an extra data, and how many got
/// none though their source entry had one.
fn extras_copied(e: &Engine, this: u32, source: u32) -> (u32, u32) {
    let (mut copied, mut skipped) = (0, 0);
    let (mut to, mut from) = (this + L_NODE, source + L_NODE);
    while to != 0 && from != 0 {
        let (copy, entry) = (e.mem.u32(to), e.mem.u32(from));
        if copy == 0 || entry == 0 {
            break;
        }
        match (e.mem.u32(copy + 8), e.mem.u32(entry + 8)) {
            (0, 0) => {}
            (0, _) => skipped += 1,
            _ => copied += 1,
        }
        to = e.mem.u32(to + 4);
        from = e.mem.u32(from + 4);
    }
    (copied, skipped)
}

/// Seeds enough that every exit of the compare and every branch of the copy is taken. 193 and 205
/// give the other list's entry an extra data where this one's has none, empty and not, for the
/// compare's test of it (00488bb0 to 00488bc5); no seed up to 128 does.
const SEEDS: &[u32] = &[
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
    27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50,
    51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74,
    75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98,
    99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117,
    118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 193, 205,
];

/// A save buffer with change flags: bit 31 alone, all but bit 31, all bits.
const BUFFER_FLAG_WORDS: &[u32] = &[0x8000_0000, 0x7fff_ffff, u32::MAX];

/// The settings the tests of a leveled list share.
trait Leveled {
    fn leveled(self) -> Diff;
}

impl Leveled for Diff {
    fn leveled(self) -> Diff {
        self.family_with_doubles(&FORMS)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            // The leveled list's head (`00717e50`) is taken in place.
            .ignore_calls(&[0x0071_7e50])
            .inputs(&[Input::Of(SEEDS)])
            .setup(|e, case| {
                let w = world(e, case.word(0));
                vec![w.this, w.other]
            })
    }
}

/// A block of `0x6b` with distinct words at the fields the getters and flag test read.
fn object(e: &mut Engine, case: &engine_core::typed::diff::Case) -> Vec<u32> {
    globals(e);
    let o = block(e, 0x200);
    e.mem.set_u32(o + 0x30, case.word(0));
    e.mem.set_u32(o + 0xa0, case.word(0));
    // The member at +0xb8 holds actor base data whose fatigue (+8) is a distinct half word.
    let data = block(e, 0x10);
    e.mem.set_u16(data + 8, (case.word(0) >> 8) as u16);
    e.mem.set_u32(o + 0xb8, data);
    vec![o]
}

/// Words for the object's fields: bit 0 alone, all but bit 0, a signalling NaN, a denormal, -1.0.
const OBJECT_WORDS: &[u32] = &[1, 0xffff_fffe, 0x7f80_0001, 0x0000_0001, 0xbf80_0000, 0];

/// The settings the tests of an object's members share.
trait OnObject {
    fn on_object(self) -> Diff;
}

impl OnObject for Diff {
    fn on_object(self) -> Diff {
        self.family(&FORMS)
            .family(&leaf::LEAVES)
            .inputs(&[Input::Of(OBJECT_WORDS)])
            .setup(object)
    }
}

#[test]
fn construct_record() {
    Diff::new(entry!(0x0045_6540, unplaced_members::construct_record(u32) -> u32))
        .on_object()
        .run()
        .assert_same();
}

#[test]
fn float_a0() {
    Diff::new(entry!(0x0045_65f0, unplaced_members::float_a0(u32) -> f32))
        .on_object()
        .allow_nan_payloads()
        .run()
        .assert_same();
}

#[test]
fn flag_bit_0() {
    Diff::new(entry!(0x0045_6610, unplaced_members::flag_bit_0(u32) -> bool))
        .on_object()
        .run()
        .assert_same();
}

#[test]
fn member_fatigue() {
    Diff::new(entry!(0x0045_6650, unplaced_members::member_fatigue(u32) -> u16))
        .on_object()
        .run()
        .assert_same();
}

/// The getters' receivers: null, low, near the top of memory and all ones.
const RECEIVERS: &[u32] = &[0, 0x1000, 0xffff_ff00, u32::MAX];

#[test]
fn member_178() {
    Diff::new(entry!(0x0046_0fb0, unplaced_members::member_178(u32) -> u32))
        .family(&FORMS)
        .inputs(&[Input::Of(RECEIVERS)])
        .run()
        .assert_same();
}

#[test]
fn member_128() {
    Diff::new(entry!(0x0046_1070, unplaced_members::member_128(u32) -> u32))
        .family(&FORMS)
        .inputs(&[Input::Of(RECEIVERS)])
        .run()
        .assert_same();
}

#[test]
fn member_28() {
    Diff::new(entry!(0x0046_10d0, unplaced_members::member_28(u32) -> u32))
        .family(&FORMS)
        .inputs(&[Input::Of(RECEIVERS)])
        .run()
        .assert_same();
}

#[test]
fn member_70() {
    Diff::new(entry!(0x0046_10f0, unplaced_members::member_70(u32) -> u32))
        .family(&FORMS)
        .inputs(&[Input::Of(RECEIVERS)])
        .run()
        .assert_same();
}

#[test]
fn member_78() {
    Diff::new(entry!(0x0046_1110, unplaced_members::member_78(u32) -> u32))
        .family(&FORMS)
        .inputs(&[Input::Of(RECEIVERS)])
        .run()
        .assert_same();
}

#[test]
fn member_68() {
    Diff::new(entry!(0x0046_1130, unplaced_members::member_68(u32) -> u32))
        .family(&FORMS)
        .inputs(&[Input::Of(RECEIVERS)])
        .run()
        .assert_same();
}

#[test]
fn member_98() {
    Diff::new(entry!(0x0046_1150, unplaced_members::member_98(u32) -> u32))
        .family(&FORMS)
        .inputs(&[Input::Of(RECEIVERS)])
        .run()
        .assert_same();
}

#[test]
fn member_e8() {
    Diff::new(entry!(0x0046_1190, unplaced_members::member_e8(u32) -> u32))
        .family(&FORMS)
        .inputs(&[Input::Of(RECEIVERS)])
        .run()
        .assert_same();
}

#[test]
fn form_type_name() {
    Diff::new(entry!(0x0046_12b0, unplaced_members::form_type_name(u8) -> u32))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0, 5, 0x78, 0x79, 0x80, 0xff, 0x1_0005])])
        .setup(|e, case| {
            globals(e);
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn set_load_error_seen() {
    Diff::new(entry!(0x0046_1300, unplaced_members::set_load_error_seen()))
        .family(&FORMS)
        .setup(|e, _| {
            globals(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn set_byte_24() {
    Diff::new(entry!(0x0046_1310, unplaced_members::set_byte_24(u32, u8)))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0, 1, 0x80, 0x1234_5601])])
        .setup(|e, case| {
            let o = block(e, 0x28);
            vec![o, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_leveled_list() {
    Diff::new(entry!(
        0x0048_87a0,
        unplaced_members::copy_leveled_list(u32, u32)
    ))
    .goes_by_address(&[0x0090_5820])
    .leveled()
    .goes_by_address(&[0x0063_f7b0])
    .run()
    .assert_same();
}

// The failed allocation writes a null destination at 004888f2. The call at
// 00488902 still copies into it, so neither run can reach the list insertion.
#[test]
fn copying_extra_data_stops_when_its_allocation_fails() {
    Diff::new(entry!(
        0x0048_87a0,
        unplaced_members::copy_leveled_list(u32, u32)
    ))
    .goes_by_address(&[0x0090_5820])
    .leveled()
    .goes_by_address(&[0x0063_f7b0])
    .inputs(&[Input::Of(&[2, 3, 6])])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let fail_at = first_extra_allocation(e, w.other).expect("the copy allocates an extra data");
        e.mem.set_u32(CONTROL + 4 * C_FAIL_AT, fail_at);
        vec![w.this, w.other]
    })
    .expect_stops(|_| true)
    .run()
    .assert_same();
}

#[test]
fn compare_leveled_list() {
    Diff::new(entry!(
        0x0048_89d0,
        unplaced_members::compare_leveled_list(u32, u32) -> bool
    ))
    .leveled()
    .run()
    .assert_same();
}

#[test]
fn save_leveled_list() {
    Diff::new(entry!(
        0x0048_8c50,
        unplaced_members::save_leveled_list(u32, u32)
    ))
    .family_with_doubles(&FORMS)
    .family(&leaf::LEAVES)
    .goes_by_address(BY_ADDRESS)
    .goes_by_address(&[0x0086_5e50, 0x0086_5f20, 0x0086_5ff0])
    .inputs(&[Input::Of(SEEDS), Input::Of(BUFFER_FLAG_WORDS)])
    .max_cases(SEEDS.len() * BUFFER_FLAG_WORDS.len())
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let buffer = block(e, 0x20);
        e.mem.set_u32(buffer, 0x40 + case.word(0));
        e.mem.set_u32(buffer + BUFFER_FLAGS, case.word(1));
        // The saved list sits at +0x14 of the object: this world's list moved there.
        let this = block(e, 0x20);
        let head = e.mem.u32(w.this + L_NODE);
        let next = e.mem.u32(w.this + L_NODE + 4);
        e.mem.set_u32(this + 0x14, head);
        e.mem.set_u32(this + 0x18, next);
        vec![this, buffer]
    })
    .run()
    .assert_same();
}

/// The native copy, compare and save on the Diffs' own seeds reach every branch and run their
/// loops more than once.
#[test]
fn the_seeds_reach_every_branch() {
    let mut inserts = 0;
    let mut set_first = 0;
    let (mut copied_extras, mut skipped_extras) = (0, 0);
    let mut null_cast = 0;
    let mut compare = [0u32; 2];
    let mut saved_entries = 0;
    for &seed in SEEDS {
        let mut e = Engine::new();
        let w = world(&mut e, seed);
        let cast = e.mem.u32(w.other + L_CAST) != 0;
        if !cast {
            null_cast += 1;
        }
        unplaced_members::copy_leveled_list(&mut e, w.this, w.other);
        let read = |e: &Engine, k: u32| e.mem.u32(CONTROL + 4 * k);
        inserts += read(&e, C_INSERT);
        set_first += read(&e, C_SET_FIRST);
        if cast {
            let (copied, skipped) = extras_copied(&e, w.this, w.other);
            copied_extras += copied;
            skipped_extras += skipped;
        }
        let mut e = Engine::new();
        let w = world(&mut e, seed);
        compare[usize::from(unplaced_members::compare_leveled_list(
            &mut e, w.this, w.other,
        ))] += 1;
        let mut e = Engine::new();
        let w = world(&mut e, seed);
        let buffer = block(&mut e, 0x20);
        e.mem.set_u32(buffer + BUFFER_FLAGS, 0x8000_0000);
        let this = block(&mut e, 0x20);
        let head = e.mem.u32(w.this + L_NODE);
        let next = e.mem.u32(w.this + L_NODE + 4);
        e.mem.set_u32(this + 0x14, head);
        e.mem.set_u32(this + 0x18, next);
        unplaced_members::save_leveled_list(&mut e, this, buffer);
        saved_entries += e.mem.u32(CONTROL + 0x40);
    }
    assert!(null_cast > 0);
    assert!(inserts > SEEDS.len() as u32);
    assert!(set_first > 0);
    assert!(copied_extras > 0 && skipped_extras > 0);
    assert!(compare[0] > 0 && compare[1] > 0, "{compare:?}");
    assert!(saved_entries > SEEDS.len() as u32);
}
