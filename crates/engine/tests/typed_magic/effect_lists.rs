//! The effect item lists (`magic::effect_item_list`): each test builds `EffectItemList`s in guest
//! memory (the embedded first node, 8-byte nodes after it, a null effect where a variant has one),
//! effect items (their data, setting, conditions and raw cost) and effect
//! settings (flags at `+0x58`, actor value at `+0x9c`, archetype at `+0x98`), and compares the native
//! functions with their translations.
//!
//! What stands in: the effect items' and settings' accessors (reading those fields), the list's
//! append and first-node removal (doing their work), the allocator (failing when the test asks),
//! the plugin file's chunks, the form lookup and its cast (in `Load`'s test), the condition test,
//! the text buffers' copy, append and format, the player's multipliers and the entry points, and
//! the stats menu's status list (its `Register` makes an entry from the effect, its destructor only
//! logs). The usage monitor setting (`00408b50`) and the conditions' address (`00409140`) run as
//! the game's.

use super::{block, link, ret, st0};
use engine_core::extend::{jip_patches, Owner, SiteSlot};
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::magic::{self, effect_item_list as list};
use engine_typed::{crt, scene};

/// The test's own words: whether the allocator fails, the medicine and food answers of the list's
/// vtable, whether `EffectItem::Load` succeeds, the form the lookup finds, the JIP seams' answers.
const CONFIG: u32 = 0x0300_0000;
const ALLOCATION_FAILS: u32 = CONFIG;
const FAIL_ALL: u32 = 1;
const FAIL_ITEM: u32 = 2;
const EFFECT_ITEM_BYTES: u32 = 0x24;
const MEDICINE: u32 = CONFIG + 4;
const FOOD: u32 = CONFIG + 8;
const FOUND_FORM: u32 = CONFIG + 0x10;
const HIDDEN_MAGNITUDE: u32 = CONFIG + 0x14;
const MODIFIED_MAGNITUDE: u32 = CONFIG + 0x18;
/// Where the stand-ins' strings and abbreviations point.
const STRINGS: u32 = 0x0300_1000;
/// The exe's words the code reads: the usage monitor setting, the effect item read last, the
/// player, the SSE2 flag `_ftol2` asks, and the doubles 0.0, 3600.0 and 60.0.
const USAGE_MONITOR: u32 = 0x011c_33f4;
const CURRENT_ITEM: u32 = 0x011c_33d4;
const PLAYER: u32 = 0x011d_ea3c;
const SSE2_AVAILABLE: u32 = 0x0127_0a6c;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const HOUR_DOUBLE: u32 = 0x0101_2640;
const MINUTE_DOUBLE: u32 = 0x0101_2638;
const NEWLINE_TEXT: u32 = 0x0101_2648;
const COMMA_TEXT: u32 = 0x0101_2630;
/// The list vtable's two slots `BuildMenuString` asks (medicine, food), past `.text`.
const MEDICINE_SLOT: u32 = 0x00ff_1000;
const FOOD_SLOT: u32 = 0x00ff_1004;
/// The first word of an effect setting, which the cast stand-in checks.
const SETTING_MARK: u32 = 0x5e77_1a90;
/// The form id the file's `EFID` chunk holds (before the compile index), and what the lookup
/// finds it as.
const SETTING_ID: u32 = 0x0000_0123;
const LOOKED_UP_ID: u32 = 0x0100_0123;
/// The plugin file (a block): its current chunk's tag (`+0`), its data (`+4`, the setting's form
/// id), the chunks moved on (`+8`), the tag of the chunk after it (`+0xc`) and an effect's data
/// (`+0x10`).
const NEXT_CHUNK: u32 = 0xc;
const FILE_DATA: u32 = 0x10;
/// The calls the native effect items make that stand in here: the conditions' difference and
/// load, the chunk's data and the file's byte order.
const CONDITIONS_DIFFER: u32 = 0x0068_0b70;
const CONDITION_LOAD: u32 = 0x0068_0960;
/// `powf`, for the raw cost of an effect with a duration: here its base.
const POWF: u32 = 0x004d_d130;
const CHUNK_DATA: u32 = 0x0047_2890;
const MUST_ENDIAN_CONVERT: u32 = 0x0040_1680;
/// With an actor, `GetCost` scales the cost by the actor's skill (`0066ef20`, every actor value
/// 50) over the double 100.0 (`01017a40`); the skill is the setting's (`0070ec90`, its `+0x64`).
const ACTOR_VALUE: u32 = 0x0066_ef20;
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
const SKILL_VALUE: u32 = 50;
/// What the native effect items call by address here: the stand-ins above, and the setting's
/// skill and the clear (`00403d30`), which run translated.
const ITEM_CALLS: [u32; 8] = [
    CONDITIONS_DIFFER,
    CONDITION_LOAD,
    POWF,
    CHUNK_DATA,
    MUST_ENDIAN_CONVERT,
    ACTOR_VALUE,
    0x0070_ec90,
    0x0040_3d30,
];
/// The plugin file's chunk tags.
const CHUNK_CTDA: u32 = 0x4144_5443;
const CHUNK_EFID: u32 = 0x4449_4645;
/// The most nodes a list walk or bytes a string walk of the stand-ins takes: a list the code under
/// test left circular, or a string it left unterminated, fails the test instead of hanging it.
const WALK_LIMIT: u32 = 0x1000;

/// The C string at `at`.
fn c_string(e: &Engine, at: u32) -> Vec<u8> {
    let mut out = Vec::new();
    for k in at..at + WALK_LIMIT {
        let b = e.mem.u8(k);
        if b == 0 {
            return out;
        }
        out.push(b);
    }
    panic!("the string at {at:08x} has no terminator in {WALK_LIMIT:#x} bytes");
}

/// `text` written at `at`, terminated.
fn put_string(e: &mut Engine, at: u32, text: &[u8]) {
    for (i, b) in text.iter().enumerate() {
        e.mem.set_u8(at + i as u32, *b);
    }
    e.mem.set_u8(at + text.len() as u32, 0);
}

/// The list's append (`00905820`, the address of the item): the item in the embedded node when it
/// is empty, else in a new node after the last.
fn append(e: &mut Engine, list: u32, item: u32) {
    if e.mem.u32(list) == 0 && e.mem.u32(list + 4) == 0 {
        e.mem.set_u32(list, item);
        return;
    }
    let mut node = list;
    for _ in 0..WALK_LIMIT {
        if e.mem.u32(node + 4) == 0 {
            break;
        }
        node = e.mem.u32(node + 4);
    }
    assert_eq!(
        e.mem.u32(node + 4),
        0,
        "the list at {list:08x} has no end in {WALK_LIMIT:#x} nodes"
    );
    let added = block(e, 8, &[item, 0]);
    e.mem.set_u32(node + 4, added);
}

/// The exe's pages and the stand-ins.
/// The crt family's addresses: the tests that stand in its game wrappers (`00406cc0` to
/// `00406d50`) send the family by address, its members running translated on both sides.
fn crt_members() -> Vec<u32> {
    (crt::CRT.funcs)().iter().map(|f| f.0).collect()
}

/// The actor value infos' table and how many of its entries the tests fill.
const ACTOR_VALUE_INFOS: u32 = 0x011d_61c8;
const ACTOR_VALUE_COUNT: u32 = 0x80;

fn world(e: &mut Engine) {
    for page in [
        0x0101_2000,
        0x011c_3000,
        0x011d_e000,
        0x0127_0000,
        CONFIG,
        STRINGS,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f64(ZERO_DOUBLE, 0.0);
    e.mem.set_f64(HOUR_DOUBLE, 3600.0);
    e.mem.set_f64(MINUTE_DOUBLE, 60.0);
    put_string(e, NEWLINE_TEXT, b"\n");
    put_string(e, COMMA_TEXT, b", ");
    const CACHED_OWNER: u32 = 0xa8;
    const RADIATION_MULT: u32 = 0x19c;
    const OWNER_MEDICINE_SLOT: u32 = 0x14;
    const OWNER_FOOD_SLOT: u32 = 0x18;
    const MEDICINE_MULTIPLIER: u32 = 0x00ff_a100;
    const FOOD_MULTIPLIER: u32 = 0x00ff_a110;
    let player = block(e, RADIATION_MULT + 4, &[0x7a7a_0001]);
    let owner_table = e.mem.alloc(OWNER_FOOD_SLOT + 4);
    e.mem.set_u32(player + CACHED_OWNER, owner_table);
    e.mem
        .set_u32(owner_table + OWNER_MEDICINE_SLOT, MEDICINE_MULTIPLIER);
    e.mem
        .set_u32(owner_table + OWNER_FOOD_SLOT, FOOD_MULTIPLIER);
    e.mem.set_f32(player + RADIATION_MULT, 0.600_000_3);
    // Halfway between two singles. Scaling by five before rounding changes the stored product.
    e.register(MEDICINE_MULTIPLIER, |_, _| st0(1.5 - 2f64.powi(-24)));
    // Scaling -5 by this ST0 produces different integer magnitudes at 24 and 53 bits.
    e.register(FOOD_MULTIPLIER, |_, _| st0(0.999_999_952_316_284_1));
    e.mem.set_u32(PLAYER, player);
    // The list's first-node removal.
    e.register(0x0063_f7b0, |e, a| {
        let next = e.mem.u32(a[0] + 4);
        if next == 0 {
            e.mem.set_u32(a[0], 0);
        } else {
            let (item, after) = (e.mem.u32(next), e.mem.u32(next + 4));
            e.mem.set_u32(a[0], item);
            e.mem.set_u32(a[0] + 4, after);
        }
        ret(0)
    });
    e.register(0x005a_e380, |e, a| {
        let mut n = 0;
        let mut node = a[0];
        for _ in 0..WALK_LIMIT {
            if node == 0 {
                return ret(n);
            }
            if e.mem.u32(node) != 0 {
                n += 1;
            }
            node = e.mem.u32(node + 4);
        }
        panic!(
            "the list at {:08x} has no end in {WALK_LIMIT:#x} nodes",
            a[0]
        );
    });
    // The memory manager's allocation (`operator new`'s, native in the CRT family) and
    // `operator delete`.
    e.register(0x00aa_3e40, |e, a| {
        let failure = e.mem.u32(ALLOCATION_FAILS);
        if failure == FAIL_ALL || (failure == FAIL_ITEM && a[1] == EFFECT_ITEM_BYTES) {
            ret(0)
        } else {
            ret(e.mem.alloc(a[1]))
        }
    });
    e.register(0x0040_1030, |_, _| ret(0));
    // The effect items' comparison (`004042a0`, native) asks whether their conditions differ:
    // when their first conditions do.
    e.register(CONDITIONS_DIFFER, |e, a| {
        let first = |e: &Engine, list: u32| e.mem.u32(list);
        ret(u32::from(first(e, a[0]) != first(e, a[1])))
    });
    // The list's cost floors its total through `00404040`: here a quarter more.
    e.register(0x0040_4040, |_, a| {
        st0(f64::from(f32::from_bits(a[0])) * 1.25)
    });
    super::item_cost_calls(e);
    e.register_double(POWF, |_, a| st0(f64::from(f32::from_bits(a[0]))));
    // `EffectItem::Load` (`00404120`, native): the conditions load, the chunk's data (the
    // effect's five words from the file's `+0x10`) and a file in its own byte order.
    e.register_double(CONDITION_LOAD, |_, _| ret(1));
    e.register_double(CHUNK_DATA, |e, a| {
        for k in 0..a[2] / 4 {
            let word = e.mem.u32(a[0] + FILE_DATA + 4 * k);
            e.mem.set_u32(a[1] + 4 * k, word);
        }
        ret(1)
    });
    e.register_double(MUST_ENDIAN_CONVERT, |_, _| ret(0));
    e.map(HUNDRED_DOUBLE & !0xfff, 0x1000);
    e.mem.set_f64(HUNDRED_DOUBLE, 100.0);
    e.register_double(ACTOR_VALUE, |_, _| ret(SKILL_VALUE));
    // The effect setting: its flags, actor value, archetype and name.
    e.register(0x0040_3e60, |e, a| {
        ret(u32::from(e.mem.u32(a[0] + 0x58) & a[1] != 0))
    });
    e.register(0x0058_6150, |e, a| ret(e.mem.u32(a[0] + 0x9c)));
    // Each archetype the settings name (up to the largest `archetype_flagged` tries) has its
    // number as its flags.
    const LAST_ARCHETYPE: u32 = 0x83;
    super::archetype_flags(
        e,
        (0..=LAST_ARCHETYPE).map(|archetype| (archetype, archetype)),
    );
    e.register(0x005b_5e40, |_, _| ret(0));
    // The conditions: true unless their first word is odd.
    e.register(0x0068_0c60, |e, a| {
        e.mem.set_u8(a[3], 0x5a);
        let first = e.mem.u32(a[0]);
        ret(u32::from(first == 0 || e.mem.u32(first) & 1 == 0))
    });
    // The plugin file: the chunk's tag at +0, its data at +4, the chunks moved on at +8.
    e.register(0x0047_26b0, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x0047_27f0, |e, a| {
        let data = e.mem.u32(a[0] + 4);
        e.mem.set_u32(a[1], data);
        ret(1)
    });
    // The next chunk: the file's chunks moved on (`+8`) and its tag the next one (`+0xc`).
    e.register(0x0047_26f0, |e, a| {
        let n = e.mem.u32(a[0] + 8);
        e.mem.set_u32(a[0] + 8, n + 1);
        let next = e.mem.u32(a[0] + NEXT_CHUNK);
        e.mem.set_u32(a[0], next);
        ret(1)
    });
    e.register(0x0048_5d50, |e, a| {
        let id = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], id | 0x0100_0000);
        ret(0)
    });
    e.register(0x0048_39c0, |e, a| {
        ret(if a[0] == LOOKED_UP_ID {
            e.mem.u32(FOUND_FORM)
        } else {
            0
        })
    });
    // The text buffers: copy, append (both bounded by the size) and a format that writes `"v"`.
    e.register(0x0040_6d30, |e, a| {
        let text = c_string(e, a[2]);
        let n = text.len().min(a[1] as usize - 1);
        put_string(e, a[0], &text[..n]);
        ret(0)
    });
    e.register(0x0040_6d50, |e, a| {
        let mut text = c_string(e, a[0]);
        text.extend(c_string(e, a[2]));
        text.truncate(a[1] as usize - 1);
        put_string(e, a[0], &text);
        ret(0)
    });
    e.register(0x0040_6d00, |e, a| {
        put_string(e, a[0], b"v");
        ret(1)
    });
    // The actor values: odd ones negate (their info's flag word at +0x44 has 0x200; the magic
    // family's `00406d70` reads it), their abbreviation is a pointer.
    e.map(ACTOR_VALUE_INFOS & !0xfff, 0x1000);
    let (even, odd) = (e.mem.alloc(0x48), e.mem.alloc(0x48));
    e.mem.set_u32(even + 0x44, !0x200);
    e.mem.set_u32(odd + 0x44, 0x200);
    for index in 0..ACTOR_VALUE_COUNT {
        let info = if index & 1 != 0 { odd } else { even };
        e.mem.set_u32(ACTOR_VALUE_INFOS + 4 * index, info);
    }
    e.register(0x0066_eb00, |_, a| ret(STRINGS + 0x800 + a[0]));
    // The duration's whole part (`00406cc0`, through the runtime's `floor`) and its rounding
    // (`00406d90`) run as they are, the crt family's: `floor`'s constants where the exe has them
    // (`__sse2_available`, on the mapped page at `01270a6c`, stays 0: its x87 body).
    e.map(0x010f_1000, 0x1000);
    e.map(0x011c_2000, 0x1000);
    e.mem.set_u64(0x010f_1f30, 1.0f64.to_bits());
    e.mem.set_u64(0x010f_1f40, 0x433);
    e.mem.set_u64(0x010f_1f50, (-1.0f64).to_bits());
    e.mem.set_u64(0x010f_1f60, (-0.0f64).to_bits());
    e.mem.set_u64(0x010f_1f70, 0x7ff);
    e.mem.set_u16(0x011c_2408, 0x173f);
    e.register(0x005e_58f0, |e, a| {
        let value = f32::from_bits(e.mem.u32(a[2]));
        e.mem.set_u32(a[2], (value * 2.0).to_bits());
        ret(0)
    });
    // The list's vtable slots.
    e.register(MEDICINE_SLOT, |e, _| ret(e.mem.u32(MEDICINE)));
    e.register(FOOD_SLOT, |e, _| ret(e.mem.u32(FOOD)));
    // The stats menu's status list: its constructor, `Register` (an entry with the effect's
    // magnitude, duration and actor value, appended) and destructor.
    e.register(0x0040_6db0, |e, a| {
        e.mem.set_u32(a[0], 0x0101_2650);
        e.mem.set_u32(a[0] + 4, 0);
        e.mem.set_u32(a[0] + 8, 0);
        ret(a[0])
    });
    e.register(0x007e_0b20, |e, a| {
        let item = a[1];
        let words = [
            e.mem.u32(item),
            0,
            e.mem.u32(item + 8),
            0,
            e.mem.u32(item + 0x10),
        ];
        let entry = block(e, 0x14, &words);
        append(e, a[0] + 4, entry);
        ret(0)
    });
    e.register(0x0040_6de0, |e, a| {
        e.mem.set_u32(a[0], 0x0101_2651);
        ret(0)
    });
}

/// The cast (`__RTDynamicCast`, the crt family's): finds the objects marked as settings. Only
/// `Load`'s test casts, and it leaves the crt family out; the tests that name it watch the cast.
fn cast(e: &mut Engine) {
    e.register(0x00ec_43fb, |e, a| {
        ret(if a[0] != 0 && e.mem.u32(a[0]) == SETTING_MARK {
            a[0]
        } else {
            0
        })
    });
}

/// An effect setting: its flags, actor value (and whether it has one), archetype and script word.
pub(super) fn setting(
    e: &mut Engine,
    flags: u32,
    actor_value: u32,
    has_value: u32,
    archetype: u32,
) -> u32 {
    let s = e.mem.alloc(0xb0);
    e.mem.set_u32(s, SETTING_MARK);
    const NAME: u32 = 0x3c;
    let text = e.mem.alloc(8);
    put_string(e, text, b"Effect");
    e.mem.set_u32(s + NAME, text);
    e.mem.set_u32(s + 0x58, flags);
    e.mem.set_u32(s + 0x5c, has_value);
    e.mem.set_u32(s + 0x60, 0x5c00 + archetype);
    e.mem.set_u32(s + 0x98, archetype);
    e.mem.set_u32(s + 0x9c, actor_value);
    s
}

/// An effect item (magnitude, area, duration, range, actor value), its setting, its first
/// condition word and its cost (a double at `+0x28`, past the item).
pub(super) fn item(e: &mut Engine, data: [u32; 5], setting: u32, condition: u32, cost: f64) -> u32 {
    let i = e.mem.alloc(0x30);
    for (k, w) in data.iter().enumerate() {
        e.mem.set_u32(i + 4 * k as u32, *w);
    }
    e.mem.set_u32(i + 0x14, setting);
    e.mem.set_u32(i + 0x18, (cost as f32).to_bits());
    const CONDITIONS: u32 = 0x1c;
    const CONDITION_BYTES: u32 = 0x1c;
    if condition != 0 {
        let first = e.mem.alloc(CONDITION_BYTES);
        e.mem.set_u32(first, condition);
        e.mem.set_u32(i + CONDITIONS, first);
    }
    e.mem.set_f64(i + 0x28, cost);
    i
}

/// An `EffectItemList` of `items` (the first in the embedded node, 0 for a null effect), its
/// vtable's two slots and a hostile count.
fn list_of(e: &mut Engine, items: &[u32], hostile: u32) -> u32 {
    let vtable = block(e, 0x10, &[MEDICINE_SLOT, FOOD_SLOT, 0, 0]);
    let list = block(e, 0x10, &[vtable, 0, 0, hostile]);
    link(e, list + 4, items, false);
    list
}

/// The effects every list draws on.
struct Effects {
    plain: u32,
    hostile: u32,
    left_out: u32,
    named: u32,
    monitor: u32,
    radiation: u32,
    entry_point: u32,
    unlisted: u32,
    negative: u32,
    tiny: u32,
    faint: u32,
    radiation_negative: u32,
}

/// The settings and effects: a plain one (range 0, negated actor value 5, 90 seconds), a hostile and
/// detrimental one (range 2, 2 hours), a left-out hostile one (range 1, 2 minutes), one shown by name
/// (range 1), the usage monitor, a radiation one (actor value 0x36, range 2, 5400 seconds), one of
/// actor value 0x10 (range 0, 45 seconds), one whose conditions fail, one of a negative magnitude
/// (range 2), one of a tiny raw cost, one of magnitude 1 (actor
/// value 8) that the food multiplier scales to 0, and a radiation one of a negative magnitude.
fn effects(e: &mut Engine) -> Effects {
    let plain = setting(e, 0, 5, 1, 1);
    let hostile = setting(e, 1 | 4, 6, 1, 1);
    let left_out = setting(e, 0x0040_0000 | 1, 5, 0, 2);
    let named = setting(e, 0x2000, 6, 1, 1);
    let monitor = setting(e, 0, 6, 0, 4);
    e.mem.set_u32(USAGE_MONITOR, monitor);
    let radiation = setting(e, 0, 0x36, 1, 1);
    let entry_point = setting(e, 0, 0x10, 1, 3);
    let tiny_cost = 2f64.powi(-24) + 2f64.powi(-60);
    Effects {
        plain: item(e, [5, 0, 90, 0, 5], plain, 0, 1.0),
        hostile: item(e, [3, 2, 7200, 2, 6], hostile, 2, 7.7),
        left_out: item(e, [2, 1, 120, 1, 5], left_out, 0, 9.9),
        named: item(e, [4, 0, 0, 1, 6], named, 0, 2.5),
        monitor: item(e, [1, 0, 0, 0, 6], monitor, 0, 0.5),
        radiation: item(e, [10, 0, 5400, 2, 0x36], radiation, 0, 3.25),
        entry_point: item(e, [7, 3, 45, 0, 0x10], entry_point, 0, -2.5),
        unlisted: item(e, [9, 0, 30, 0, 6], plain, 3, 4.0),
        negative: item(e, [0xffff_fffd, 0, 0, 2, 6], hostile, 0, -6.0),
        tiny: item(e, [0, 0, 0, 0, 6], plain, 0, tiny_cost),
        faint: item(e, [1, 0, 0, 0, 8], plain, 0, 0.25),
        radiation_negative: item(e, [0xffff_fffc, 0, 0, 2, 0x36], radiation, 0, 1.25),
    }
}

/// The lists [`list_variant`] builds, and those without a null effect (which `GetCost`,
/// `GetCostliestEffect` and `GetUsageMonitorEffect` read without a test, as the exe does).
const VARIANTS: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
const WITHOUT_NULLS: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 10];

/// One of the test lists: 0 empty; 1 one plain effect; 2 plain, hostile, left out; 3 hostile, left
/// out (so every effect hostile or left out); 4 every kind of effect for the menu text; 5 the usage
/// monitor after two; 6 raw costs summing to 1.75, then the tiny one; 7 a null effect between a
/// left-out and a hostile one; 8 a null effect first, then a plain one; 9 one left-out effect after a
/// null one; 10 raw costs summing below zero.
fn list_variant(e: &mut Engine, x: &Effects, variant: u32) -> u32 {
    let items: Vec<u32> = match variant {
        0 => vec![],
        1 => vec![x.plain],
        2 => vec![x.plain, x.hostile, x.left_out],
        3 => vec![x.hostile, x.left_out],
        4 => vec![
            x.monitor,
            x.plain,
            x.named,
            x.hostile,
            x.unlisted,
            x.radiation,
            x.named,
            x.entry_point,
            x.left_out,
            x.negative,
            x.faint,
            x.radiation_negative,
        ],
        5 => vec![x.plain, x.left_out, x.monitor, x.hostile],
        6 => vec![x.entry_point, x.radiation, x.plain, x.tiny],
        7 => vec![x.left_out, 0, x.hostile],
        8 => vec![0, x.plain],
        9 => vec![0, x.left_out],
        _ => vec![x.negative, x.plain, x.left_out],
    };
    let hostile = items
        .iter()
        .filter(|&&i| i != 0 && e.mem.u32(e.mem.u32(i + 0x14) + 0x58) & 1 != 0)
        .count() as u32;
    list_of(e, &items, hostile)
}

/// A test list of the case's first word, in the world.
fn the_list(e: &mut Engine, case: &Case) -> (Effects, u32) {
    world(e);
    let x = effects(e);
    let list = list_variant(e, &x, case.word(0));
    (x, list)
}

/// The families every test here has on: this one, the leaves, the scene's `00825c00` and the AI
/// family's list append (`00905820`), whose `operator new` goes by address to the allocation
/// stand-in.
trait MagicFamilies {
    fn magic(self) -> Self;
}

impl MagicFamilies for Diff {
    fn magic(self) -> Diff {
        self.family(&magic::MAGIC)
            .family(&leaf::LEAVES)
            .family(&scene::SCENE)
            .goes_by_address(&ITEM_CALLS)
            .goes_by_address(&super::ITEM_COST_CALLS)
            .family_with_doubles(&engine_typed::ai::AI)
            .goes_by_address(&[0x0040_1000])
    }
}

#[test]
fn magic_item_constructor() {
    Diff::new(entry!(0x0040_2c90, list::magic_item_new(Ptr) -> Ptr))
        .magic()
        .goes_by_address(&[0x0096_a2d0])
        .goes_by_address(&[0x0040_2d30])
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            vec![block(e, 0x20, &[0x1111_1111; 8])]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_effect_list_constructor() {
    Diff::new(entry!(
        0x0040_56a0,
        list::new(Ptr<list::EffectItemList>) -> Ptr<list::EffectItemList>
    ))
    .magic()
    .goes_by_address(&[0x0096_a2d0])
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        world(e);
        vec![block(e, 0x10, &[0x1111_1111; 4])]
    })
    .run()
    .assert_same();
}

#[test]
fn magic_effect_item_delete() {
    Diff::new(entry!(
        0x0040_59d0,
        list::delete_effect_item(Ptr<list::EffectItem>, u32) -> Ptr<list::EffectItem>
    ))
    .magic()
    .goes_by_address(&[0x0068_08b0, 0x0068_0fe0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_ffff])])
    .setup(|e, case| {
        world(e);
        let x = effects(e);
        vec![x.plain, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn magic_status_list_delete() {
    Diff::new(entry!(0x0040_6e40, list::status_list_delete(Ptr, u32) -> Ptr))
        .magic()
        .goes_by_address(&[0x0040_6de0])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_ffff])])
        .setup(|e, case| {
            world(e);
            vec![block(e, 0xc, &[0x0101_2650, 0, 0]), case.word(0)]
        })
        .run()
        .assert_same();
}

/// `Load` of each chunk: a condition with and without an effect read last (hostile or not, the
/// load's answer either way), an effect found or not, allocated or not, loaded or not, with and
/// without a name, and a chunk of neither kind.
#[test]
fn magic_effect_list_load() {
    // The chunk (CTDA, EFID, another), the effect read last (none, plain, hostile), whether the form
    // is a setting (none, a setting, another form), the allocation fails, the item loads, a name.
    const EFID: u32 = 1;
    const VALID_SETTING: u32 = 1;
    Diff::new(entry!(
        0x0040_5760,
        list::load(Ptr<list::EffectItemList>, u32, u32)
    ))
    .magic()
    .goes_by_address(&[0x0048_5d50, 0x0048_39c0])
    .goes_by_address(&[super::SETTING_ACTOR_VALUE])
    .goes_by_address(&[0x0068_08b0, 0x0068_0fe0])
    // The warning's copy of the setting name (`BSStringT::Set`, native).
    .goes_by_address(&[0x0044_a670, 0x0040_1000, 0x0040_1460, 0x0040_1030])
    .goes_by_address(&[
        0x0040_3e60,
        0x0047_26b0,
        0x0047_26f0,
        0x0047_27f0,
        0x0068_0890,
    ])
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, FAIL_ALL, FAIL_ITEM]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .max_cases(1000)
    // The failed load copies the setting name for a warning. At 004038e1 the copy
    // writes to the null buffer if this second allocation also fails.
    .expect_stops(|c| c.word(0) == EFID && c.word(2) == VALID_SETTING && c.word(3) == FAIL_ALL)
    .setup(|e, case| {
        world(e);
        cast(e);
        let x = effects(e);
        let list = list_variant(e, &x, 1);
        let chunk = [CHUNK_CTDA, CHUNK_EFID, 0x4c4c_5546][case.word(0) as usize];
        // The item loads from an `EFID` chunk after it, and fails on any other.
        let next = [0x4c4c_5546, CHUNK_EFID][case.word(4) as usize];
        let file = block(
            e,
            FILE_DATA + 0x14,
            &[chunk, SETTING_ID, 0, next, 3, 1, 60, 2, 6],
        );
        let current = [0, x.plain, x.hostile][case.word(1) as usize];
        e.mem.set_u32(CURRENT_ITEM, current);
        let other_form = block(e, 0x10, &[0x0f0f_0f0f]);
        let plain_setting = e.mem.u32(x.plain + 0x14);
        let form = [0, plain_setting, other_form][case.word(2) as usize];
        e.mem.set_u32(FOUND_FORM, form);
        e.mem.set_u32(ALLOCATION_FAILS, case.word(3));
        let name = if case.word(5) == 0 { 0 } else { STRINGS + 0x40 };
        vec![list, file, name]
    })
    .run()
    .assert_same();
}

/// `AddEffect`: every kind of effect onto lists with and without the usage monitor.
#[test]
fn magic_effect_list_add_effect() {
    Diff::new(entry!(
        0x0040_5d20,
        list::add_effect(Ptr<list::EffectItemList>, u32)
    ))
    .magic()
    .goes_by_address(&[0x0040_3e60])
    .inputs(&[Input::Of(&[0, 1, 2, 5]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let (x, list) = the_list(e, case);
        let effect = [x.plain, x.hostile, x.monitor, x.left_out][case.word(1) as usize];
        vec![list, effect]
    })
    .run()
    .assert_same();
}

#[test]
fn magic_effect_list_is_hostile() {
    Diff::new(entry!(
        0x0040_5d80,
        list::is_hostile(Ptr<list::EffectItemList>) -> bool
    ))
    .magic()
    .inputs(&[Input::Of(&[0, 1, 2, 0x7fff_ffff, 0x8000_0000, 0xffff_ffff])])
    .setup(|e, case| {
        world(e);
        vec![block(e, 0x10, &[0, 0, 0, case.word(0)])]
    })
    .run()
    .assert_same();
}

#[test]
fn magic_effect_list_can_be_poison() {
    Diff::new(entry!(
        0x0040_5da0,
        list::can_be_poison(Ptr<list::EffectItemList>) -> bool
    ))
    .magic()
    .goes_by_address(&[super::SETTING_FLAG])
    .inputs(&[Input::Of(VARIANTS)])
    .setup(|e, case| vec![the_list(e, case).1])
    .run()
    .assert_same();
}

#[test]
fn magic_effect_left_out() {
    Diff::new(entry!(
        0x0040_5e40,
        list::item_setting_flagged(Ptr<list::EffectItem>) -> bool
    ))
    .magic()
    .goes_by_address(&[super::SETTING_FLAG])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        let x = effects(e);
        vec![[x.plain, x.left_out, x.hostile][case.word(0) as usize]]
    })
    .run()
    .assert_same();
}

#[test]
fn magic_setting_left_out() {
    Diff::new(entry!(0x0040_5e60, list::setting_flagged(Ptr) -> bool))
        .magic()
        .goes_by_address(&[super::SETTING_FLAG])
        .inputs(&[Input::Of(&[0, 0x0040_0000, 0x0040_0001, 0xffbf_ffff])])
        .setup(|e, case| {
            world(e);
            vec![setting(e, case.word(0), 0, 0, 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_effect_list_has_script() {
    Diff::new(entry!(
        0x0040_5e80,
        list::has_script(Ptr<list::EffectItemList>, u32) -> bool
    ))
    .magic()
    .goes_by_address(&[super::SETTING_FLAG])
    .inputs(&[Input::Of(VARIANTS), Input::Of(&[0x5c01, 0x5c02, 0x5c03, 0])])
    .setup(|e, case| vec![the_list(e, case).1, case.word(1)])
    .run()
    .assert_same();
}

#[test]
fn magic_effect_list_has_target_effect() {
    Diff::new(entry!(
        0x0040_5f30,
        list::has_target_effect(Ptr<list::EffectItemList>) -> bool
    ))
    .magic()
    .goes_by_address(&[super::SETTING_FLAG])
    .inputs(&[Input::Of(VARIANTS)])
    .setup(|e, case| vec![the_list(e, case).1])
    .run()
    .assert_same();
}

#[test]
fn magic_effect_list_has_touch_effect() {
    Diff::new(entry!(
        0x0040_5fe0,
        list::has_touch_effect(Ptr<list::EffectItemList>) -> bool
    ))
    .magic()
    .goes_by_address(&[super::SETTING_FLAG])
    .inputs(&[Input::Of(VARIANTS)])
    .setup(|e, case| vec![the_list(e, case).1])
    .run()
    .assert_same();
}

#[test]
fn magic_effect_list_has_self_effect() {
    Diff::new(entry!(
        0x0040_6090,
        list::has_self_effect(Ptr<list::EffectItemList>) -> bool
    ))
    .magic()
    .goes_by_address(&[super::SETTING_FLAG])
    .inputs(&[Input::Of(VARIANTS)])
    .setup(|e, case| vec![the_list(e, case).1])
    .run()
    .assert_same();
}

#[test]
fn magic_effect_list_has_effect_with_flag() {
    Diff::new(entry!(
        0x0040_6140,
        list::has_effect_with_flag(Ptr<list::EffectItemList>, u32) -> bool
    ))
    .magic()
    .goes_by_address(&[super::SETTING_FLAG])
    .inputs(&[
        Input::Of(VARIANTS),
        Input::Of(&[0, 1, 4, 0x2000, 0x0040_0000, 0xffff_ffff]),
    ])
    .setup(|e, case| vec![the_list(e, case).1, case.word(1)])
    .run()
    .assert_same();
}

#[test]
fn magic_effect_list_usage_monitor_effect() {
    Diff::new(entry!(
        0x0040_6200,
        list::usage_monitor_effect(Ptr<list::EffectItemList>) -> u32
    ))
    .magic()
    .inputs(&[Input::Of(&[0, 1, 2, 4, 5, 6])])
    .setup(|e, case| vec![the_list(e, case).1])
    .run()
    .assert_same();
}

#[test]
fn magic_effect_list_has_left_out_effect() {
    Diff::new(entry!(
        0x0040_62a0,
        list::has_left_out_effect(Ptr<list::EffectItemList>) -> bool
    ))
    .magic()
    .goes_by_address(&[super::SETTING_FLAG])
    .inputs(&[Input::Of(VARIANTS)])
    .setup(|e, case| vec![the_list(e, case).1])
    .run()
    .assert_same();
}

/// `00406340` deletes the effects and their nodes: on every list, its null effects stepped over.
#[test]
fn magic_effect_list_clear() {
    Diff::new(entry!(0x0040_6340, list::clear(Ptr<list::EffectItemList>)))
        .magic()
        .goes_by_address(&[0x0063_f7b0])
        .goes_by_address(&[0x0068_08b0, 0x0068_0fe0])
        .inputs(&[Input::Of(VARIANTS)])
        .setup(|e, case| vec![the_list(e, case).1])
        .run()
        .assert_same();
}

/// `00405b10` empties the list and copies `source`'s effects (the allocation failing or not).
#[test]
fn magic_effect_list_copy_from() {
    Diff::new(entry!(
        0x0040_5b10,
        list::copy_from(Ptr<list::EffectItemList>, u32)
    ))
    .magic()
    .goes_by_address(&[0x0063_f7b0])
    .goes_by_address(&[0x0068_08b0, 0x0068_0fe0])
    .goes_by_address(&[0x0040_3e60, 0x0068_0890])
    .goes_by_address(&[0x0043_7730, 0x0058_6150, 0x0068_0a70])
    .inputs(&[Input::Of(&[0, 2]), Input::Of(VARIANTS), Input::Of(&[0, 1])])
    // Even a failed allocation is passed to AddEffect, which reads the new item's setting.
    .expect_stops(|case| case.word(1) != 0 && case.word(2) != 0)
    .setup(|e, case| {
        let (x, list) = the_list(e, case);
        let source = list_variant(e, &x, case.word(1));
        e.mem.set_u32(ALLOCATION_FAILS, case.word(2));
        vec![list, source]
    })
    .run()
    .assert_same();
}

/// The pairs of lists `00405a00` compares (this, other): empty ones, other counts, the same
/// effects, effects that differ at the first or a later pair, null effects on either side. A list
/// with a node more than the other and as many effects would read past the other's end, as the exe
/// would: none of those.
const DIFFER_PAIRS: &[(u32, u32)] = &[
    (0, 0),
    (0, 1),
    (1, 1),
    (2, 2),
    (2, 5),
    (3, 2),
    (7, 3),
    (3, 7),
    (7, 7),
    (8, 9),
    (9, 8),
    (8, 8),
    (1, 8),
    (6, 4),
    (4, 4),
    (5, 2),
];

/// `00405a00` against lists of the same and other counts, alike or differing.
#[test]
fn magic_effect_list_differs() {
    Diff::new(entry!(
        0x0040_5a00,
        list::differs(Ptr<list::EffectItemList>, u32) -> bool
    ))
    .magic()
    .goes_by_address(&[0x0040_3e60])
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
    ])])
    .setup(|e, case| {
        world(e);
        let x = effects(e);
        let (this, other) = DIFFER_PAIRS[case.word(0) as usize];
        let list = list_variant(e, &x, this);
        let other = list_variant(e, &x, other);
        vec![list, other]
    })
    .run()
    .assert_same();
}

#[test]
fn magic_effect_list_effect_score() {
    Diff::new(entry!(
        0x0040_5c00,
        list::effect_score(Ptr<list::EffectItemList>, u32, u32, u32) -> f32
    ))
    .magic()
    .goes_by_address(&[super::SETTING_FLAG, super::SETTING_ACTOR_VALUE])
    .inputs(&[
        Input::Of(VARIANTS),
        Input::Of(&[1, 2, 3]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[5, 6, 0x36, 0x4d]),
    ])
    .setup(|e, case| {
        let (_, list) = the_list(e, case);
        vec![list, case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

/// `GetCost` of every list without null effects, for two actors, with the double zero at 0.0 or
/// above every sum: each effect costs at least 1.0, so only the raised zero has a sum below it.
#[test]
fn magic_effect_list_cost() {
    const ABOVE_EVERY_SUM: f64 = 1000.0;
    Diff::new(entry!(
        0x0040_63e0,
        list::cost(Ptr<list::EffectItemList>, u32) -> f32
    ))
    .magic()
    .goes_by_address(&[super::SETTING_FLAG, 0x0040_4040])
    .inputs(&[Input::Of(WITHOUT_NULLS), Input::Of(&[0, 1]), Input::Flag])
    .setup(|e, case| {
        let list = the_list(e, case).1;
        if case.word(2) != 0 {
            e.mem.set_f64(ZERO_DOUBLE, ABOVE_EVERY_SUM);
        }
        vec![list, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn magic_setting_archetype_flagged() {
    Diff::new(entry!(0x0040_64b0, list::archetype_flagged(Ptr) -> bool))
        .magic()
        .inputs(&[Input::Of(&[0, 1, 4, 0x7c, 0x80, 0x83])])
        .setup(|e, case| {
            world(e);
            vec![setting(e, 0, 0, 0, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn magic_effect_list_costliest_effect() {
    Diff::new(entry!(
        0x0040_64d0,
        list::costliest_effect(Ptr<list::EffectItemList>, u32, u8) -> u32
    ))
    .magic()
    .goes_by_address(&crt_members())
    .goes_by_address(&[super::SETTING_FLAG, 0x0040_4040])
    .inputs(&[
        Input::Of(WITHOUT_NULLS),
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 1, 0x100]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        let (_, list) = the_list(e, case);
        e.mem.set_u32(SSE2_AVAILABLE, case.word(3));
        vec![list, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn magic_effect_list_associated_skill() {
    Diff::new(entry!(
        0x0040_65e0,
        list::associated_skill(Ptr<list::EffectItemList>) -> u32
    ))
    .magic()
    .goes_by_address(&crt_members())
    .goes_by_address(&[super::SETTING_FLAG, 0x0040_4040])
    .goes_by_address(&[0x0070_ec90])
    .inputs(&[Input::Of(WITHOUT_NULLS)])
    .setup(|e, case| {
        let (_, list) = the_list(e, case);
        e.mem.set_u32(SSE2_AVAILABLE, 1);
        vec![list]
    })
    .run()
    .assert_same();
}

/// G86: hides the effects of the magnitude in [`HIDDEN_MAGNITUDE`], else no answer.
fn hidden_seam(e: &mut Engine, a: &[u32]) -> Option<u32> {
    let hidden = e.mem.u32(HIDDEN_MAGNITUDE);
    (hidden != 0).then(|| u32::from(e.mem.u32(a[0]) == hidden))
}

/// G107: is handed the list (no answer read).
fn menu_list_seam(e: &mut Engine, a: &[u32]) -> Option<u32> {
    e.mem.set_u32(CONFIG + 0x20, a[0]);
    Some(1)
}

/// G67: answers [`MODIFIED_MAGNITUDE`] plus the magnitude so far for actor value 6 and 0 for
/// radiation (0x36), nothing for the others.
fn skill_modifiers_seam(e: &mut Engine, a: &[u32]) -> Option<u32> {
    match a[2] {
        6 => Some(e.mem.u32(MODIFIED_MAGNITUDE).wrapping_add(a[1])),
        0x36 => Some(0),
        _ => None,
    }
}

/// `BuildMenuString` of every list, with the medicine and food multipliers on or off, under the
/// exe's code and under JIP LN NVSE's three seams (with and without handlers).
#[test]
fn magic_effect_list_build_menu_string() {
    Diff::new(entry!(
        0x0040_6620,
        list::build_menu_string(Ptr<list::EffectItemList>, u32, u32)
    ))
    .magic()
    .goes_by_address(&crt_members())
    .goes_by_address(&[0x007e_0b20, 0x0040_6de0, 0x0040_6db0])
    .goes_by_address(&[0x0066_eb00])
    .goes_by_address(&[super::SETTING_FLAG])
    .goes_by_address(&[0x0040_1030, 0x0044_a670])
    .inputs(&[
        Input::Of(VARIANTS),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0x100, 8]),
    ])
    .max_cases(1000)
    .setup(|e, case| {
        let (_, list) = the_list(e, case);
        e.mem.set_u32(MEDICINE, case.word(1));
        e.mem.set_u32(FOOD, case.word(2));
        e.mem.set_u32(SSE2_AVAILABLE, 1);
        let jip = case.word(3);
        if jip != 0 {
            e.set_jip_patches(if jip == 3 {
                jip_patches::INSTALLED
            } else {
                jip_patches::FIXES
            });
        }
        if jip == 2 {
            e.on_site(SiteSlot::new(Owner::Jip, 0x0040_6720), hidden_seam);
            e.on_site(SiteSlot::new(Owner::Jip, 0x0040_686d), menu_list_seam);
            e.on_site(SiteSlot::new(Owner::Jip, 0x0040_69d4), skill_modifiers_seam);
            e.mem.set_u32(HIDDEN_MAGNITUDE, 4);
            e.mem.set_u32(MODIFIED_MAGNITUDE, 100);
        }
        let text = block(e, 0x100, &[0x7777_7777; 64]);
        vec![list, text, case.word(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn magic_effect_list_effect_item_index() {
    Diff::new(entry!(
        0x0040_6e70,
        list::effect_item_index(Ptr<list::EffectItemList>, u32) -> u8
    ))
    .magic()
    .inputs(&[Input::Of(VARIANTS), Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        let (x, list) = the_list(e, case);
        let effect = [0, x.plain, x.hostile, x.left_out, x.monitor][case.word(1) as usize];
        vec![list, effect]
    })
    .run()
    .assert_same();
}

/// `GetEffectItemIndex` on a list of 260 effects: the byte index wraps.
#[test]
fn magic_effect_list_effect_item_index_wraps() {
    Diff::new(entry!(
        0x0040_6e70,
        list::effect_item_index(Ptr<list::EffectItemList>, u32) -> u8
    ))
    .magic()
    .inputs(&[Input::Of(&[0, 255, 256, 259])])
    .setup(|e, case| {
        world(e);
        let items: Vec<u32> = (0..260).map(|k| 0x4000_0000 + k).collect();
        let list = list_of(e, &items, 0);
        vec![list, items[case.word(0) as usize]]
    })
    .run()
    .assert_same();
}

#[test]
fn magic_effect_list_effect_item_at() {
    Diff::new(entry!(
        0x0040_6ee0,
        list::effect_item_at(Ptr<list::EffectItemList>, u8) -> u32
    ))
    .magic()
    .inputs(&[
        Input::Of(VARIANTS),
        Input::Of(&[0, 1, 2, 3, 9, 10, 0xff, 0x101]),
    ])
    .setup(|e, case| vec![the_list(e, case).1, case.word(1)])
    .run()
    .assert_same();
}
