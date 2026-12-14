//! The reference's persistence and animation members (`00565260` to `00566970`) against their
//! translations, on a world built from a seed: a reference filled with `0x6b` (form flags `0x20`
//! and `0x400` or not), its base form (none, or one of the types the members ask about, with an id
//! among those that persist, 7 and others), its loaded 3D and node (none or a tree two deep whose
//! objects have a controller or not and lists of items), its process (none, levels 0, 1, 2 and -1),
//! its child cell, its class (stand-in slots, `TESObjectREFR`'s own bodies or the actors' true
//! body), the player (the reference or another) and the exe's constants the members read.
//!
//! What stands in: every callee that is not this family's, each answering what the seed picked (a
//! word, a fresh object, a float in `ST0`, or the bits of a word, one per call), or doing what the
//! members rely on: the list walk, the node's children, the copies and formats write into their
//! buffer, the fixed string and the update record fill their block, the sequence lookup answers by
//! name. The virtual slots answer a word kept in their object (slot 0x22c by its argument).

use super::{float_ret, ret, Draw};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::cell_refs::{refr_animation, CELL_REFS};

const SLOT_FN: u32 = 0x00ff_c000;
/// The answers of the callees (a word each in [`CALLEES`]' order) and their call counts after them.
const ANSWERS: u32 = 0x0351_0000;
const COUNTS: u32 = ANSWERS + 0x800;
/// Control words: the reference, the two sequences the lookup answers.
const REF_WORD: u32 = ANSWERS + 0xf00;
const IDLE_A_ANSWER: u32 = ANSWERS + 0xf04;
const IDLE_B_ANSWER: u32 = ANSWERS + 0xf08;
/// The two idle names' texts (the words the `.data` pointers hold).
const IDLE_A_TEXT: u32 = 0x0a1d_0010;
const IDLE_B_TEXT: u32 = 0x0a1d_0020;

const OBJECT_SIZE: u32 = 0x700;
const SLOT_ANSWERS: u32 = 0x200;
/// An object's first controller, its children's count and array.
const CONTROLLER: u32 = 0x6e0;
const CHILD_COUNT: u32 = 0x6e4;
const CHILDREN: u32 = 0x6e8;
const PATTERN: u32 = 0x6b6b_6b6b;

/// The base form's ids: ones that persist (all eleven of `MustRefPersist`'s table) and ones that
/// do not.
const BASE_IDS: [u32; 16] = [
    7, 4, 0x3b, 0x3c, 0x1_2345, 3, 7, 0x10, 5, 6, 0x12, 0x15, 0x1f, 0x23, 0x24, 0x34,
];

const SLOTS: [u32; 33] = [
    0, 0xc, 0x14, 0x48, 0x94, 0xa4, 0xc8, 0x100, 0x130, 0x148, 0x160, 0x18c, 0x1a0, 0x1cc, 0x1d0,
    0x1e8, 0x218, 0x21c, 0x22c, 0x458, 0x474, 0x10, 0x4, 0x8, 0x88, 0x1e4, 0x228, 0x1c4, 0x240,
    0x24c, 0x1f4, 0x4c, 0xfc,
];
/// The process's slot that `SetAnimation` (`00572e50`) hands the new animation to.
const PROCESS_SET_ANIMATION: u32 = 0x820;

/// The globals the members read.
const DATA_HANDLER: u32 = 0x011c_3f2c;
const MODEL_LOADER: u32 = 0x011c_3b3c;
const MODEL_LOADER_OBJECT: u32 = 0x0b50_0000;
const BIPEDS: [u32; 2] = [0x0c70_0000, 0x0c80_0000];
const BIPED_SIZE: u32 = 0x2b4;
const IDLE_MANAGER: u32 = 0x011c_b6a0;
const LOADING: u32 = 0x011d_df38;
const SAVE_GAME: u32 = 0x011d_e45c;
const PLAYER: u32 = 0x011d_ea3c;
const MINUS_ONE: u32 = 0x0101_2054;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const FLOAT_MAX: u32 = 0x0102_f510;
const TYPE_NAMES: u32 = 0x0118_7004;
const WEAPON_INDEX_TABLE: u32 = 0x0118_a838;
const HOLSTER_PREFIXES: u32 = 0x0119_77a4;
const NAME_IDLE_A: u32 = 0x0119_77d8;
const NAME_IDLE_B: u32 = 0x0119_7820;

#[derive(Clone, Copy)]
enum Pick {
    Word(u32),
    Object,
}
use Pick::{Object, Word};

/// How a callee answers.
#[derive(Clone, Copy)]
enum Kind {
    /// One of the picks for the whole run.
    Fixed(&'static [Pick]),
    /// A word of random bits, the next bit each call.
    Bits,
    /// A float in `ST0` from the picks' bits.
    Float(&'static [Pick]),
}
use Kind::{Bits, Fixed, Float};

/// Natives of other families this file's typed code reaches with `typed_call!`; their own
/// differential tests run them.
const BATCH_NATIVES: &[u32] = &[
    0x008a_1760,
    0x008a_16d0,
    0x008a_6970,
    0x0040_1170,
    0x0040_6d30,
    0x0040_6d50,
    0x0057_10c0,
    0x0057_15d0,
    0x0057_1760,
    0x0057_26e0,
    0x005f_bdd0,
];

const NONE: &[Pick] = &[Word(0)];
const MAYBE_OBJECT: &[Pick] = &[Word(0), Object, Object];
const AN_OBJECT: &[Pick] = &[Object];
const POINTER: &[Pick] = &[Word(0x0c00_1000), Word(0x0c00_2000)];
/// `0.0` as +0 and -0, a denormal, a NaN and values either side of it.
const VALUES: &[Pick] = &[
    Word(0),
    Word(0x8000_0000),
    Word(1),
    Word(0x7fc0_0000),
    Word(0x3f80_0000),
    Word(0xbf80_0000),
];
const TIMES: &[Pick] = &[Word(0x3fa0_0000), Word(0xc2c8_0001), Word(0x3f80_0001)];

const CALLEES: &[(u32, Kind)] = &[
    (0x004f_ede0, Bits),
    (0x0051_94d0, Bits),
    (0x0041_8460, Fixed(&[Word(0), Word(0x100), Word(0x1234)])),
    (
        0x0048_4e60,
        Fixed(&[Word(0), Word(0x0f00_0001), Word(0x0f00_0002)]),
    ),
    (0x0047_c850, Bits),
    (0x0042_26e0, Bits),
    (0x0047_1c20, Bits),
    (0x0040_5430, Bits),
    (0x00ec_43fb, Fixed(MAYBE_OBJECT)),
    (0x004b_f220, Fixed(&[Word(0), Object, Object, Object])),
    (
        0x004d_0490,
        Fixed(&[Word(0), Word(1), Word(0x100), Word(0x2ff)]),
    ),
    // The extra list's animation (`00418220`), which `SetAnimation` (`00572e50`) compares with
    // the new one.
    (0x0041_8220, Fixed(&[Word(0), Object, Object, Object])),
    (0x0057_15d0, Fixed(POINTER)),
    (0x00ec_6e30, Fixed(&[Word(0), Word(0x0c00_1010)])),
    (0x00ec_7ec0, Bits),
    (0x005b_5e40, Fixed(NONE)),
    (0x008a_1760, Fixed(&[Word(0x0e00_0001), Word(0x0e00_0002)])),
    (0x004c_0bf0, Bits),
    (0x0057_26e0, Fixed(NONE)),
    (0x0065_3270, Fixed(&[Word(0), Object, Object, Object])),
    (0x0048_4b90, Fixed(NONE)),
    (0x0047_a490, Bits),
    (0x0057_2d30, Bits),
    (0x0042_ce10, Bits),
    (0x0041_b3a0, Bits),
    (0x0084_a6d0, Bits),
    (0x0047_aec0, Bits),
    (0x0047_aa40, Fixed(NONE)),
    (0x0048_fef0, Fixed(NONE)),
    (0x0049_5d20, Fixed(AN_OBJECT)),
    (0x0047_aab0, Fixed(NONE)),
    (0x0098_adb0, Fixed(NONE)),
    (0x0075_9450, Float(TIMES)),
    (0x00a5_9c60, Fixed(NONE)),
    (0x0059_bb30, Bits),
    // The part lock's entry (`004538a0`), which `RemoveAllParts` (`004aae70`) takes.
    (0x0045_38a0, Fixed(NONE)),
    (0x0040_1000, Fixed(&[Word(0), Object, Object, Object])),
    (0x0048_f810, Fixed(AN_OBJECT)),
    (0x0057_10c0, Fixed(NONE)),
    (0x0048_ffd0, Bits),
    (0x004f_8960, Fixed(VALUES)),
    (0x0047_fd90, Bits),
    (0x0071_7e50, Fixed(&[Word(0x0b00_0004)])),
    (0x0049_0330, Fixed(NONE)),
    (0x005f_bdd0, Fixed(NONE)),
    (0x0049_1180, Fixed(NONE)),
    (0x004c_8c10, Fixed(&[Word(0), Object, Object, Object])),
    (0x0056_6950, Bits),
    (0x0055_d520, Fixed(POINTER)),
    (0x00ec_7750, Bits),
    (0x008c_7aa0, Fixed(&[Word(1), Word(0x101), Word(0)])),
    (0x0045_37b0, Fixed(&[Word(0x0e10_0000)])),
    (0x0087_b360, Fixed(NONE)),
    (0x0057_1760, Fixed(NONE)),
    (0x0055_85e0, Fixed(&[Word(0), Word(0x0e20_0000)])),
    (0x0049_6940, Fixed(&[Word(0x0e30_0000)])),
    (0x008a_6970, Bits),
    (0x0095_0a60, Fixed(&[Word(0x0e40_0000)])),
    (0x008a_16d0, Fixed(&[Word(0), Word(1), Word(0x1ff)])),
    (0x008b_70d0, Fixed(&[Word(0x0e50_0000)])),
    (0x00a5_c570, Fixed(MAYBE_OBJECT)),
    (0x0047_aa60, Fixed(NONE)),
    (0x0041_8200, Fixed(&[Word(0), Object, Object])),
    (0x0041_ae10, Fixed(NONE)),
    (0x0040_4eb0, Fixed(NONE)),
    (0x0044_7300, Fixed(&[Word(0x0b20_0000)])),
    (0x0040_4ee0, Fixed(NONE)),
    (0x005a_e3d0, Fixed(NONE)),
    (0x0060_0700, Fixed(&[Word(0x0b30_0000)])),
    (0x008a_1710, Fixed(&[Word(0), Word(0x0b40_0000)])),
    (0x005f_0cc0, Fixed(&[Word(0), Word(1), Word(2)])),
];

/// The `typed_call!`s into families these Diffs do not name: here they go to their stand-ins.
const BY_ADDRESS: &[u32] = &[
    0x0040_4eb0,
    0x0040_4ee0,
    0x005d_43c0,
    0x0041_8460,
    0x004f_8960,
    0x0041_0220,
    0x0044_a670,
    0x0040_1000,
    0x0048_4e60,
    0x0047_c850,
    0x0042_26e0,
    0x0042_5fd0,
    0x005f_36f0,
    0x0040_77c0,
    0x0043_b230,
    0x0043_0830,
    0x0057_cbe0,
    0x0043_b480,
    0x0043_b4a0,
    0x0042_ce10,
    0x0041_b3a0,
    0x0043_fcd0,
    0x00ec_7ec0,
    0x0041_8200,
    0x0041_ae10,
    0x0043_d410,
    // `SetAnimation`'s (`00572e50`) callees in other families: the form's change flag, the
    // process level's change and the extra list's animation, its set and its removal.
    0x0093_1920,
    0x0041_8220,
    0x0041_8c40,
    0x0041_adf0,
    // The part lock's entry and exit and the model loader's recursive lock, which
    // `RemoveAllParts` (`004aae70`) takes.
    0x0045_38a0,
    0x0045_38c0,
    0x0040_fbf0,
    0x0040_fba0,
    // The animation family's idle manager (`typed_animation_idles` runs it).
    0x0049_6940,
    0x00a5_9c60,
    0x0065_3270,
    0x0048_4b90,
    0x0057_2d30,
    0x008c_71b0,
    0x0047_aa40,
    0x0049_5d20,
    0x0056_6950,
    0x008b_70d0,
    0x008c_7aa0,
    0x0045_37b0,
    0x0055_85e0,
    0x0095_0a60,
    0x00a5_c570,
    0x0047_aa60,
    0x008a_1710,
    0x005f_0cc0,
    0x0040_5430,
];

fn answer_at(addr: u32) -> u32 {
    let i = CALLEES.iter().position(|&(a, _)| a == addr);
    ANSWERS + 4 * i.expect("a callee of CALLEES") as u32
}

fn object(e: &mut Engine, vtable: u32) -> u32 {
    let o = e.mem.alloc(OBJECT_SIZE);
    for at in (0..OBJECT_SIZE).step_by(4) {
        e.mem.set_u32(o + at, PATTERN);
    }
    e.mem.set_u32(o, vtable);
    o
}

fn answer(e: &mut Engine, object: u32, slot: u32, value: u32) {
    e.mem.set_u32(object + SLOT_ANSWERS + slot, value);
}

/// A copy or format into a buffer: a word of what it was handed at its start (not into page 0).
fn write_buffer(e: &mut Engine, a: &[u32]) -> Ret {
    if a[0] >= 0x1_0000 {
        e.mem.set_u32(a[0], a[1] ^ a[2].rotate_left(7));
    }
    ret(a[0])
}

fn stand_ins(e: &mut Engine) {
    crate::locks::install(e);
    e.register(0x00a5_b690, |_, a| ret(a[0]));
    e.register(0x0042_1c30, super::nothing);
    // `EnterCriticalSection` and `LeaveCriticalSection`: the world space's persistent data
    // (004538eb).
    for import in [0x00fd_f05c, 0x00fd_f100] {
        e.register(import, super::nothing);
    }
    e.map(0x0109_b220, 4);
    e.register_double(0x0044_7850, |e, a| {
        const NODE_SIZE: u32 = 8;
        const NEXT: u32 = 4;
        let destination = if a[2] == 0 {
            e.mem.alloc(NODE_SIZE)
        } else {
            a[2]
        };
        let mut tail = destination;
        while e.mem.u32(tail + NEXT) != 0 {
            tail = e.mem.u32(tail + NEXT);
        }
        let mut source = a[1];
        while source != 0 {
            if e.mem.u32(tail) != 0 {
                let next = e.mem.alloc(NODE_SIZE);
                e.mem.set_u32(tail + NEXT, next);
                tail = next;
            }
            let text = e.mem.cstr(e.mem.u32(source));
            let copy = e.mem.alloc(text.len() as u32 + 1);
            e.mem.set_cstr(copy, &text);
            e.mem.set_u32(tail, copy);
            source = e.mem.u32(source + NEXT);
        }
        ret(destination)
    });
    for (i, &(addr, kind)) in (0u32..).zip(CALLEES) {
        let at = answer_at(addr);
        let count = COUNTS + 4 * i;
        match kind {
            Fixed(_) => e.register_double(addr, move |e, _| ret(e.mem.u32(at))),
            Float(_) => e.register_double(addr, move |e, _| float_ret(e.mem.u32(at))),
            Bits => e.register_double(addr, move |e, _| {
                let n = e.mem.u32(count);
                e.mem.set_u32(count, n + 1);
                ret((e.mem.u32(at) >> (n % 32)) & 1)
            }),
        }
    }
    for slot in SLOTS {
        e.register_double(SLOT_FN + slot, move |e, a| {
            let word = e.mem.u32(a[0] + SLOT_ANSWERS + slot);
            if slot == 0x22c && a.len() > 1 {
                ret((word >> (a[1] & 1)) & 1)
            } else {
                ret(word)
            }
        });
    }
    e.register(0x0043_fcd0, |e, a| {
        ret(e.mem.u32(a[0] + SLOT_ANSWERS + 0x1d0))
    });
    e.register(0x0043_b230, |e, a| ret(e.mem.u32(a[0] + CONTROLLER)));
    e.register(0x0043_0830, |_, a| ret(a[0] + 0x24));
    e.register(0x0045_38c0, |_, _| ret(0));
    e.register(0x0057_cbe0, |e, a| {
        let node = e.mem.u32(a[1]);
        let next = e.mem.u32(node);
        e.mem.set_u32(a[1], next);
        ret(node + 8)
    });
    e.register(0x0043_b480, |e, a| {
        ret(u32::from(e.mem.u16(a[0] + CHILD_COUNT)))
    });
    e.register(0x0043_b4a0, |e, a| {
        let items = e.mem.u32(a[0] + CHILDREN);
        ret(e.mem.u32(items + 4 * a[1]))
    });
    e.register(0x008c_71b0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x0047_a520, |e, a| {
        let name = e.mem.u32(a[1]);
        ret(match name {
            IDLE_A_TEXT => e.mem.u32(IDLE_A_ANSWER),
            IDLE_B_TEXT => e.mem.u32(IDLE_B_ANSWER),
            _ => 0xdead,
        })
    });
    e.register(0x0043_d410, |e, a| {
        for i in 0..3 {
            e.mem.set_u32(a[0] + 4 * i, a[1 + i as usize]);
        }
        ret(a[0])
    });
    for addr in [0x0040_6d30, 0x0040_6d50, 0x00ec_623a] {
        e.register(addr, write_buffer);
    }
    // `strrchr` on a buffer: a place in it or none, from the answer word's low bits.
    e.register(0x0040_ab30, |e, a| {
        let n = e.mem.u32(REF_WORD + 0xc);
        e.mem.set_u32(REF_WORD + 0xc, n + 1);
        let off =
            [0x20, 0, 0x40, 0x80][((e.mem.u32(REF_WORD + 0x10) >> (2 * (n % 16))) & 3) as usize];
        ret(if off == 0 { 0 } else { a[0] + off })
    });
    // `SetAnimation` (`00572e50`) runs. A new animation, which the process (slot 0x820, at
    // 00572f38) or the extra list (`00418c40`, at 00572f7d) takes, leaves the reference's 3D gone
    // now and then.
    fn take_animation(e: &mut Engine, a: &[u32]) -> Ret {
        if a[1] != 0 && e.mem.u32(REF_WORD + 0x14) & 4 != 0 {
            let r = e.mem.u32(REF_WORD);
            e.mem.set_u32(r + SLOT_ANSWERS + 0x1d0, 0);
        }
        ret(0)
    }
    e.register(SLOT_FN + PROCESS_SET_ANIMATION, take_animation);
    e.register(0x0041_8c40, take_animation);
    for addr in [0x0093_1920, 0x0041_adf0] {
        e.register(addr, |_, _| ret(0));
    }
    // `PlayerCharacter::GetBiped(1)`: the player's own biped or another.
    e.register(0x0095_0b00, |e, a| {
        ret(if e.mem.u32(REF_WORD + 0x14) & 1 != 0 {
            e.mem.u32(a[0] + SLOT_ANSWERS + 0x1e8)
        } else {
            0x0e60_0000
        })
    });
    // The player's reference (`0047b200`): the reference or another.
    e.register(0x0047_b200, |e, _| {
        ret(if e.mem.u32(REF_WORD + 0x14) & 2 != 0 {
            e.mem.u32(REF_WORD)
        } else {
            0x0e70_0000
        })
    });
}

fn vtable(e: &mut Engine, own: &[(u32, u32)]) -> u32 {
    let vt = e.mem.alloc(PROCESS_SET_ANIMATION + 4);
    for slot in SLOTS {
        e.mem.set_u32(vt + slot, SLOT_FN + slot);
    }
    e.mem
        .set_u32(vt + PROCESS_SET_ANIMATION, SLOT_FN + PROCESS_SET_ANIMATION);
    for &(slot, body) in own {
        e.mem.set_u32(vt + slot, body);
    }
    vt
}

fn bits(d: &mut Draw) -> u32 {
    d.next(0x1_0000) | (d.next(0x1_0000) << 16)
}

/// A node: a controller or none, a list of items (each with a controller or none) and children
/// while `depth` lasts.
fn node(e: &mut Engine, d: &mut Draw, vt: u32, depth: u32) -> u32 {
    let n = object(e, vt);
    e.mem.set_u16(n + CHILD_COUNT, 0);
    let c = [0, 0, 0x0c10_0000, 0][d.next(4) as usize];
    e.mem.set_u32(n + CONTROLLER, c);
    let mut head = 0;
    for _ in 0..d.next(4) {
        let item = if d.next(5) == 0 {
            0
        } else {
            let i = object(e, vt);
            e.mem
                .set_u32(i + CONTROLLER, [0, 0, 0, 0x0c20_0000][d.next(4) as usize]);
            i
        };
        let list_node = e.mem.alloc(0xc);
        e.mem.set_u32(list_node, head);
        e.mem.set_u32(list_node + 4, PATTERN);
        e.mem.set_u32(list_node + 8, item);
        head = list_node;
    }
    e.mem.set_u32(n + 0x24, head);
    let children = if depth == 0 || d.next(3) == 0 {
        0
    } else {
        let k = d.next(4);
        let items = e.mem.alloc(4 * k.max(1));
        for i in 0..k {
            let child = if d.next(4) == 0 {
                0
            } else {
                node(e, d, vt, depth - 1)
            };
            e.mem.set_u32(items + 4 * i, child);
        }
        e.mem.set_u16(n + CHILD_COUNT, k as u16);
        e.mem.set_u32(n + CHILDREN, items);
        n
    };
    answer(e, n, 0xc, children);
    n
}

/// The world of a seed: its reference.
fn world(e: &mut Engine, seed: u32) -> u32 {
    let mut d = Draw(seed.wrapping_mul(0x2545_f491) ^ 0x0056_59f0);
    e.map(ANSWERS, 0x1000);
    for page in [
        0x0101_2000,
        0x0102_f000,
        0x0118_7000,
        0x0118_a000,
        0x0119_7000,
        0x011c_3000,
        0x011c_a000,
        0x011c_b000,
        0x011d_d000,
        0x011d_e000,
    ] {
        e.map(page, 0x1000);
    }
    const WORLD_SPACE: u32 = 0x0d00_0000;
    const WORLD_SPACE_SIZE: u32 = 0x100;
    const WORLD_SPACES: [u32; 2] = [WORLD_SPACE, WORLD_SPACE + WORLD_SPACE_SIZE];
    e.map(WORLD_SPACE, 2 * WORLD_SPACE_SIZE);
    for world in WORLD_SPACES {
        super::terrain_fixture::persistent_ref_map(e, world);
    }
    const EQUIPPED: u32 = 0x0b40_0000;
    const WEAPON_SELECTOR: u32 = 0xf4;
    e.map(EQUIPPED, WEAPON_SELECTOR + 1);
    e.mem.set_u8(EQUIPPED + WEAPON_SELECTOR, (seed & 3) as u8);
    stand_ins(e);
    let vt = vtable(e, &[]);
    for &(addr, kind) in CALLEES {
        let value = match kind {
            Bits => bits(&mut d),
            Fixed(picks) | Float(picks) => match picks[d.next(picks.len() as u32) as usize] {
                Word(w) => w,
                Object => object(e, vt),
            },
        };
        e.mem.set_u32(answer_at(addr), value);
    }
    e.mem.set_u32(REF_WORD + 0x10, bits(&mut d));
    e.mem.set_u32(
        REF_WORD + 0x14,
        d.next(8) & if d.next(3) == 0 { 7 } else { 3 },
    );
    // The exe's constants.
    e.set_global(MINUS_ONE, -1.0f32);
    e.set_global(ZERO_DOUBLE, 0.0f64);
    e.set_global(FLOAT_MAX, f32::MAX);
    for k in 0..0x100 {
        e.mem.set_u32(TYPE_NAMES + 12 * k, 0x0a00_0000 + k);
    }
    for i in 0..4 {
        e.mem.set_u32(WEAPON_INDEX_TABLE + 4 * i, (i + seed) % 4);
    }
    let text = e.mem.alloc(8);
    e.mem.set_u32(text, 0x0058_4150);
    let empty = e.mem.alloc(4);
    e.mem.set_u32(empty, 0);
    for (i, p) in [0, text, empty, text].into_iter().enumerate() {
        e.mem.set_u32(HOLSTER_PREFIXES + 4 * i as u32, p);
    }
    const HEADER: u32 = 8;
    for name in [IDLE_A_TEXT, IDLE_B_TEXT] {
        e.map(name - HEADER, HEADER);
        e.mem.set_u32(name - HEADER, 7);
    }
    e.mem.set_u32(NAME_IDLE_A, IDLE_A_TEXT);
    e.mem.set_u32(NAME_IDLE_B, IDLE_B_TEXT);
    let sequences = [0, 0, 0x0c30_0000, 0x0c40_0000];
    e.mem.set_u32(IDLE_A_ANSWER, sequences[d.next(4) as usize]);
    e.mem.set_u32(IDLE_B_ANSWER, sequences[d.next(4) as usize]);
    for g in [DATA_HANDLER, SAVE_GAME, LOADING] {
        let o = object(e, vt);
        e.set_global(g, o);
    }
    // The model loader and the bipeds whose parts `RemoveAllParts` (`004aae70`) removes: the
    // loader's first word (004aaefa) and its lock (+0x20, 004afb8c), and the bipeds' 20 slots (+0x2c
    // and +0x16c, 16 bytes each), their parts none (+8, which 004ab02a tests).
    e.map(MODEL_LOADER_OBJECT, 0x40);
    e.mem
        .set_u32(MODEL_LOADER_OBJECT, MODEL_LOADER_OBJECT + 0x10);
    for biped in BIPEDS {
        e.map(biped, BIPED_SIZE);
    }
    e.set_global(MODEL_LOADER, MODEL_LOADER_OBJECT);
    e.set_global(IDLE_MANAGER, 0x0b60_0000u32);
    const DISK_LIST: u32 = 0x0b20_0000;
    const ROOT_LIST: u32 = 0x0b30_0000;
    const NODE_SIZE: u32 = 8;
    const NEXT: u32 = 4;
    e.map(DISK_LIST, NODE_SIZE);
    e.map(ROOT_LIST, 2 * NODE_SIZE);
    for (index, name) in [b"idle.kf".as_slice(), b"walk.kf".as_slice()]
        .iter()
        .enumerate()
    {
        let text = e.mem.alloc(name.len() as u32 + 1);
        e.mem.set_cstr(text, name);
        let node = ROOT_LIST + index as u32 * NODE_SIZE;
        e.mem.set_u32(node, text);
        e.mem
            .set_u32(node + NEXT, if index == 0 { node + NODE_SIZE } else { 0 });
    }

    let class = match d.next(3) {
        0 => vt,
        1 => vtable(e, &[(0x100, 0x0047_c850), (0x1d0, 0x0043_fcd0)]),
        _ => vtable(e, &[(0x100, 0x008d_0360), (0x1d0, 0x0043_fcd0)]),
    };
    let r = object(e, class);
    const ACTOR_VALUES: u32 = 0xa4;
    const VALUE_SLOT: u32 = 8;
    let health = e.mem.u32(answer_at(0x004f_8960));
    e.mem.set_u32(r + ACTOR_VALUES, vt);
    answer(e, r + ACTOR_VALUES, VALUE_SLOT, health);
    let extra = e.mem.alloc(0x10);
    e.mem.set_u32(extra + 0xc, health);
    e.register_double(0x0041_0220, move |_, _| ret(extra));
    let idle = e.mem.u32(answer_at(0x0060_0700));
    e.map(idle, 8);
    e.mem.set_u32(idle, IDLE_A_TEXT);
    e.mem.set_u32(idle + 4, 0);
    e.register(0x0044_a670, |_, _| ret(7));
    e.mem.set_u32(REF_WORD, r);
    // Its extra list (+0x44) empty, its head and type bitmap to +0x60: `AddLightToScene`
    // (`005728c0`), which a persistent cell's add calls, looks a light up in it (`00418250`).
    for offset in (0x48..0x64).step_by(4) {
        e.mem.set_u32(r + offset, 0);
    }
    // `SetAnimation`'s actor test (slot 0xfc): an actor's class or not.
    answer(
        e,
        r,
        0xfc,
        u32::from(e.mem.u32(class + 0x100) == 0x008d_0360),
    );
    e.mem.set_u32(
        r + 8,
        [0, 0x20, 0x400, 0x0420, 0x0800_0400, 0][d.next(6) as usize],
    );
    let base = if d.next(8) == 0 {
        0
    } else {
        let b = object(e, vt);
        let kind =
            [0x2a, 0x2b, 0x28, 0x1c, 0x16, 0x23, 0x04, 0x15, 0x2a, 0x2b][d.next(10) as usize];
        e.mem.set_u8(b + 4, kind);
        e.mem
            .set_u32(b + 0xc, BASE_IDS[d.next(BASE_IDS.len() as u32) as usize]);
        e.mem.set_u32(b + 0xdc, vt);
        e.mem.set_u32(b + 0xdc + SLOT_ANSWERS + 0x14, 0x0c00_3000);
        answer(e, b, 0x94, [0, 1, 0x100, 0x2ff][d.next(4) as usize]);
        answer(e, b, 0x130, 0x0c00_4000 + seed);
        b
    };
    e.mem.set_u32(r + 0x20, base);
    let loaded = if d.next(6) == 0 {
        0
    } else {
        node(e, &mut d, vt, 2)
    };
    answer(e, r, 0x1d0, loaded);
    // The loaded 3D's node: itself (its slot 0xc set by `node`) or none.
    if loaded != 0 && d.next(6) == 0 {
        answer(e, loaded, 0xc, 0);
    } else if loaded != 0 {
        answer(e, loaded, 0xc, loaded);
    }
    let process = if d.next(4) == 0 { 0 } else { object(e, vt) };
    if process != 0 {
        e.mem.set_u32(
            process + 0x28,
            [0, 1, 2, u32::MAX, 0, 1][d.next(6) as usize],
        );
        let weapon = if d.next(3) == 0 { 0 } else { object(e, vt) };
        if weapon != 0 {
            let equipped = object(e, vt);
            e.mem.set_u8(equipped + WEAPON_SELECTOR, d.next(4) as u8);
            e.mem.set_u32(weapon + 8, equipped);
        }
        answer(e, process, 0x148, weapon);
        answer(e, process, 0x474, u32::from(d.next(4) == 0));
    }
    e.mem.set_u32(r + 0x68, process);
    // The child cell (+0x18) and its parent cell: none, or a cell persistent or not (form flag
    // 0x400 at +8, which `005516c0` reads) with a world space at +0xc0 (`0054ddd0` reads it when
    // the interior test `00425fd0` says exterior).
    e.mem.set_u32(r + 0x18, vt);
    let cell = if d.next(3) == 0 {
        0
    } else {
        let c = object(e, vt);
        const CELL_FLAGS: u32 = 0x24;
        const PERSISTENT: u32 = 0x400;
        const FORM_FLAGS: u32 = 8;
        // A persistent cell needs an exterior world for RemovePersistentRef.
        let persistent = d.next(2) != 0;
        e.mem
            .set_u32(c + FORM_FLAGS, if persistent { PERSISTENT } else { 0 });
        e.mem
            .set_u8(c + CELL_FLAGS, u8::from(!persistent && seed & 1 != 0));
        // Its reference lock free (owner and count): the removal takes it (`00541ac0`).
        const CELL_LOCK: u32 = 0x80;
        e.mem.set_u32(c + CELL_LOCK, 0);
        e.mem.set_u32(c + CELL_LOCK + 4, 0);
        // Its reference list (+0xac, item and next) empty, which the removal walks.
        const REFERENCES: u32 = 0xac;
        e.mem.set_u32(c + REFERENCES, 0);
        e.mem.set_u32(c + REFERENCES + 4, 0);
        // Not loaded (`pLoadedData`, +0xc4): the removal's list steps stop there.
        const LOADED_DATA: u32 = 0xc4;
        e.mem.set_u32(c + LOADED_DATA, 0);
        const CELL_WORLD: u32 = 0xc0;
        const WORLD_PERSISTENT_CELL: u32 = 0x34;
        let world = WORLD_SPACES[d.next(2) as usize];
        e.mem.set_u32(c + CELL_WORLD, world);
        e.mem.set_u32(world + WORLD_PERSISTENT_CELL, c);
        c
    };
    e.mem.set_u32(r + 0x18 + SLOT_ANSWERS, cell);
    // `pParentCell`, the same cell: the removal's encounter zone reads it (00567d44).
    const PARENT_CELL: u32 = 0x40;
    e.mem.set_u32(r + PARENT_CELL, cell);
    let biped = [0, BIPEDS[0], BIPEDS[1]][d.next(3) as usize];
    answer(e, r, 0x1e8, biped);
    // Its position (`GetPos`, +0x1f4), which a fixed persistent reference's removal keys its cell by
    // (00587ea1).
    let position = e.mem.alloc(12);
    for (i, coordinate) in [4097.0f32, -1.0, 0.0].into_iter().enumerate() {
        e.mem.set_f32(position + 4 * i as u32, coordinate);
    }
    answer(e, r, 0x1f4, position);
    answer(e, r, 0x100, [0, 1, 0x100, 1][d.next(4) as usize]);
    for slot in [0x218, 0x21c, 0x1a0, 0x22c] {
        answer(e, r, slot, d.next(4));
    }
    let player = if d.next(3) == 0 { r } else { object(e, vt) };
    e.set_global(PLAYER, player);
    // Every fresh object's +8 flags word is the pattern; a manager's cumulative byte varies.
    let manager = e.mem.u32(answer_at(0x0065_3270));
    if manager != 0 {
        e.mem
            .set_u8(manager + 0x68, [0, 1, 0x80][d.next(3) as usize]);
    }
    let saved = e.mem.u32(answer_at(0x0041_8200));
    if saved != 0 {
        // A time, a signalling NaN and a negative one.
        e.mem.set_u32(
            saved + 0x10,
            [0x3fc0_0000, 0x7fa0_0001, 0xc120_0000][d.next(3) as usize],
        );
    }
    r
}

/// The world of a seed for `InitAnimation`, which reads the base form's type unchecked: a
/// reference without one is deleted, so the exe returns before that read.
fn animation_world(e: &mut Engine, seed: u32) -> u32 {
    let r = world(e, seed);
    if e.mem.u32(r + 0x20) == 0 {
        let flags = e.mem.u32(r + 8);
        e.mem.set_u32(r + 8, flags | 0x20);
    }
    // The exe asks an actor's process for its drawn state after slot 0x21c (`00566812`) with no
    // test for a null process.
    if e.mem.u32(r + 0x68) == 0 {
        e.mem.set_u32(r + SLOT_ANSWERS + 0x21c, 0);
    }
    r
}

const SEEDS: std::ops::Range<u32> = 0..480;

trait Case {
    fn animation_case(self) -> Diff;
    fn on_reference(self) -> Diff;
}

impl Case for Diff {
    fn animation_case(self) -> Diff {
        self.family(&CELL_REFS)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
    }

    fn on_reference(self) -> Diff {
        let seeds: Vec<u32> = SEEDS.collect();
        self.animation_case()
            .inputs(&[Input::Of(Box::leak(seeds.into_boxed_slice()))])
            .max_cases(SEEDS.len())
            .setup(|e, case| vec![world(e, case.word(0))])
    }
}

fn seeds_and(words: &'static [u32]) -> [Input; 2] {
    let seeds: Vec<u32> = SEEDS.collect();
    [
        Input::Of(Box::leak(seeds.into_boxed_slice())),
        Input::Of(words),
    ]
}

#[test]
fn must_ref_persist() {
    Diff::new(entry!(0x0056_5260, refr_animation::must_ref_persist(u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .on_reference()
        .goes_by_address(&[0x0046_1580, 0x0051_94d0])
        .goes_by_address(&[0x004f_ede0])
        .run()
        .assert_same();
}

#[test]
fn get_ref_persists() {
    Diff::new(entry!(0x0056_53d0, refr_animation::get_ref_persists(u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn persistent_flag() {
    Diff::new(entry!(0x0056_5450, refr_animation::persistent_flag(u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .on_reference()
        .run()
        .assert_same();
}

/// `persists` 0, 1, a byte with its high bit and a word whose low byte is 0.
#[test]
fn set_ref_persists() {
    Diff::new(entry!(
        0x0056_5480,
        refr_animation::set_ref_persists(u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    // The persistent data add's and removal's translations run the key helper (`00587440`, called
    // at 00587d99 and 00587eaa) as a plain function.
    .translation_calls_plainly(&[0x0058_7440])
    // What the world space's persistent add and removal reach through the cell's `AddReference`
    // (`00548230`) and `RemoveReference` (`0054ca90`) in the other families.
    .goes_by_address(&[
        0x0056_4e60,
        0x005d_43c0,
        0x0042_1c30,
        0x008d_6f30,
        0x0046_10d0,
        0x0054_1ac0,
        0x0096_04f0,
        0x0054_1ae0,
        0x0045_0ff0,
        0x0041_d390,
        0x00ec_43fb,
        0x0057_28c0,
        0x0088_5a30,
    ])
    .animation_case()
    .inputs(&seeds_and(&[0, 1, 0x80, 0x100]))
    .max_cases(SEEDS.len() * 4)
    .setup(|e, case| vec![world(e, case.word(0)), case.word(1)])
    .goes_by_address(&[0x0045_38a0, 0x0045_38c0, 0x0085_3130])
    .run()
    .assert_same();
}

/// On the reference's loaded 3D (a tree, or none).
#[test]
fn has_time_controllers() {
    Diff::new(entry!(0x0056_5580, refr_animation::has_time_controllers(u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .on_reference()
        .setup(|e, case| {
            let r = world(e, case.word(0));
            vec![e.mem.u32(r + SLOT_ANSWERS + 0x1d0)]
        })
        .run()
        .assert_same();
}

#[test]
fn map_remove() {
    Diff::new(entry!(0x0056_5670, refr_animation::map_remove(u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .animation_case()
        .inputs(&seeds_and(&[0, 1, 0x1234_5678, u32::MAX]))
        .max_cases(SEEDS.len() * 4)
        .setup(|e, case| {
            world(e, case.word(0));
            vec![case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn base_slot_94() {
    Diff::new(entry!(0x0056_5690, refr_animation::base_slot_94(u32) -> u8))
        .goes_by_address(BATCH_NATIVES)
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn has_script_or_inventory() {
    Diff::new(entry!(0x0056_56d0, refr_animation::has_script_or_inventory(u32) -> u8))
        .goes_by_address(&[0x004b_f220])
        .goes_by_address(BATCH_NATIVES)
        .on_reference()
        // `HasContainer` (`0055d310`) reads the base form's type in place.
        .ignore_calls(&[0x0040_1170])
        .goes_by_address(&[0x004d_0490])
        .run()
        .assert_same();
}

#[test]
fn init_animation() {
    Diff::new(entry!(0x0056_59f0, refr_animation::init_animation(u32)))
        .goes_by_address(&[0x00ec_43fb, 0x004b_f220])
        .goes_by_address(BATCH_NATIVES)
        .on_reference()
        .goes_by_address(&[
            0x0048_f810,
            0x0048_fef0,
            0x0049_0330,
            0x0049_1180,
            0x0084_a6d0,
            0x0087_b360,
        ])
        .goes_by_address(&[0x005d_43c0, 0x0075_9450, 0x0098_adb0])
        .goes_by_address(&[0x0040_ab30, 0x0044_7300])
        .goes_by_address(&[0x0047_fd90])
        .goes_by_address(&[0x0040_19a0, 0x0047_aab0, 0x004c_0bf0])
        .setup(|e, case| vec![animation_world(e, case.word(0))])
        .stack_bytes(0x400)
        .goes_by_address(&[0x0047_b200, 0x004c_8c10])
        .run()
        .assert_same();
}

/// On the controller manager the world's cast answers (its cumulative byte varies).
#[test]
fn manager_byte_68() {
    Diff::new(entry!(0x0056_6910, refr_animation::manager_byte_68(u32) -> u8))
        .goes_by_address(BATCH_NATIVES)
        .on_reference()
        .setup(|e, case| {
            world(e, case.word(0));
            let manager = e.mem.u32(answer_at(0x0065_3270));
            vec![if manager == 0 { ANSWERS } else { manager }]
        })
        .run()
        .assert_same();
}

#[test]
fn set_controller_flag_40() {
    Diff::new(entry!(
        0x0056_6930,
        refr_animation::set_controller_flag_40(u32, u8)
    ))
    .goes_by_address(BATCH_NATIVES)
    .animation_case()
    .inputs(&seeds_and(&[0, 1, 0x80, 0x100]))
    .max_cases(SEEDS.len() * 4)
    .setup(|e, case| vec![world(e, case.word(0)), case.word(1)])
    .run()
    .assert_same();
}

/// `selector` 0, 1 and a word, against the creature's weapon entry.
#[test]
fn build_kf_file_list() {
    Diff::new(entry!(0x0056_6970, refr_animation::build_kf_file_list(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .animation_case()
        .goes_by_address(&[0x0040_ab30, 0x0044_7300])
        .inputs(&seeds_and(&[0, 1, 0x0e00_0007]))
        .max_cases(SEEDS.len() * 3)
        .setup(|e, case| vec![world(e, case.word(0)), case.word(1)])
        .stack_bytes(0x500)
        .run()
        .assert_same();
}

/// A call log: each call's address and words.
type Log = Vec<(u32, Vec<u32>)>;
/// A branch: its name, the function, the call that shows it and one of that call's words.
type Mark = (&'static str, u32, u32, Option<(usize, u32)>);

/// The calls of one run of `addr` on the translation.
fn log_of(seed: u32, addr: u32, extra: Option<u32>) -> Log {
    let mut e = Engine::new_untyped_for_test();
    let r = animation_world(&mut e, seed);
    e.call_log = Some(Vec::new());
    match extra {
        Some(w) => e.call(addr, &args![r, w]),
        None => e.call(addr, &args![r]),
    };
    e.call_log.take().unwrap_or_default()
}

/// The branches of `InitAnimation` and `BuildKFFileList` the Diffs' seeds reach, each shown by a
/// call (and one of its words) in some seed's log.
#[test]
fn the_seeds_reach_every_branch() {
    let marks: &[Mark] = &[
        (
            "skeleton warning",
            0x0056_59f0,
            0x005b_5e40,
            Some((0, 0x0102_ff48)),
        ),
        (
            "cumulative manager",
            0x0056_59f0,
            0x005b_5e40,
            Some((0, 0x0102_fee8)),
        ),
        (
            "idle not looping",
            0x0056_59f0,
            0x005b_5e40,
            Some((0, 0x0102_feb4)),
        ),
        ("3D gone", 0x0056_59f0, 0x005b_5e40, Some((0, 0x0102_fe74))),
        (
            "NPC idle missing",
            0x0056_59f0,
            0x005b_5e40,
            Some((0, 0x0102_fdd0)),
        ),
        (
            "creature idle missing",
            0x0056_59f0,
            0x005b_5e40,
            Some((0, 0x0102_fe20)),
        ),
        ("light set", 0x0056_59f0, 0x0057_26e0, None),
        ("node motion cleared", 0x0056_59f0, 0x00ff_c0a4, None),
        ("first sequence started", 0x0056_59f0, 0x0049_5d20, None),
        ("open state", 0x0056_59f0, 0x0047_aec0, None),
        ("open state changed", 0x0056_59f0, 0x0084_a6d0, None),
        ("special animations", 0x0056_59f0, 0x0049_0330, None),
        ("creature 3D", 0x0056_59f0, 0x005f_bdd0, None),
        ("animation updated", 0x0056_59f0, 0x0049_1180, None),
        ("worn item", 0x0056_59f0, 0x00ff_c160, None),
        ("manager attach", 0x0056_59f0, 0x0087_b360, None),
        ("actor attach", 0x0056_59f0, 0x0057_1760, None),
        ("Lily", 0x0056_59f0, 0x00ec_7750, None),
        ("animation state", 0x0056_59f0, 0x00ff_c18c, None),
        ("process 0x458", 0x0056_59f0, 0x00ff_c458, None),
        ("drawn state", 0x0056_59f0, 0x00ff_c1cc, None),
        ("controller flag", 0x0056_59f0, 0x0047_aa60, None),
        ("saved time", 0x0056_59f0, 0x0041_ae10, None),
        ("KF from the model", 0x0056_6970, 0x0044_7330, None),
        (
            "creature MTIdle",
            0x0056_6970,
            0x0040_6d30,
            Some((2, 0x0101_6fa0)),
        ),
        ("holster", 0x0056_6970, 0x00ec_623a, Some((1, 0x0101_6f90))),
        ("death", 0x0056_6970, 0x0040_6d30, Some((2, 0x0101_6f74))),
        (
            "child idles",
            0x0056_6970,
            0x0040_6d30,
            Some((2, 0x0101_6f58)),
        ),
        (
            "female idles",
            0x0056_6970,
            0x0040_6d30,
            Some((2, 0x0101_6f38)),
        ),
        (
            "male idles",
            0x0056_6970,
            0x0040_6d30,
            Some((2, 0x0101_6f1c)),
        ),
        (
            "male locomotion",
            0x0056_6970,
            0x0040_6d30,
            Some((2, 0x0102_ffe4)),
        ),
        ("weapon selector", 0x0056_6970, 0x0044_6390, None),
        ("selector 1", 0x0056_6970, 0x008a_6970, None),
    ];
    let logs: Vec<(u32, Log)> = SEEDS
        .flat_map(|s| {
            [
                (0x0056_59f0, log_of(s, 0x0056_59f0, None)),
                (0x0056_6970, log_of(s, 0x0056_6970, Some(1))),
            ]
        })
        .collect();
    let missing: Vec<&str> = marks
        .iter()
        .filter(|&&(_, under, addr, word)| {
            !logs.iter().any(|(f, log)| {
                *f == under
                    && log.iter().any(|(a, w)| {
                        *a == addr && word.map_or(true, |(i, v)| w.get(i) == Some(&v))
                    })
            })
        })
        .map(|m| m.0)
        .collect();
    assert!(missing.is_empty(), "no seed reaches: {missing:?}");
}
