use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `MiscStat` (Xbox PDB), 8 bytes; the PC code uses the same offsets.
    pub struct MiscStat: 0x08 {
        /// `pDisplayName` (Xbox PDB): `SettingT<GameSettingCollection>*`.
        0x00 pDisplayName: u32,
        /// `iVal` (Xbox PDB).
        0x04 iVal: i32,
    }
}

/// The table of 0x2b `MiscStat*` pointers (`.data`); its first slot is the "built" test.
const MISC_STAT_TABLE: u32 = 0x011c_6d50;
/// The table of the 0x2b name pointers handed to the constructor (`.data`).
const MISC_STAT_NAMES: u32 = 0x0118_9280;
/// Number of entries in both tables.
const MISC_STAT_COUNT: u32 = 0x2b;
/// `operator new` (`00401000`, one word).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `MiscStat::MiscStat` (Xbox PDB, `004d5b60`): `this` plus name, index and a third word
/// (`RET 0xc`).
const MISC_STAT_CONSTRUCTOR: u32 = 0x004d_5b60;

// Typed from 004d5c80
/// Unnamed in the engine map (unit `miscstats.cpp`): builds the table of `MiscStat` objects
/// once. If the first table slot is empty, for each of the 0x2b indices it allocates 8 bytes
/// and, when the allocation succeeded, constructs a `MiscStat` in it with the name pointer
/// at `MISC_STAT_NAMES[index]`, the index and 0 (a failed allocation stores null), and stores
/// the result in the table. Returns `this`, which it does not otherwise read.
pub fn fn_004d5c80(e: &mut Engine, this: Ptr) -> Ptr {
    if e.global::<u32>(MISC_STAT_TABLE) != 0 {
        return this;
    }
    for index in 0..MISC_STAT_COUNT {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(8u32))
        )
        .into_ret()
        .u32();
        let stat = if block != 0 {
            let name = e.global::<u32>(MISC_STAT_NAMES + index * 4);
            typed_call!(
                crate::forms::FAMILY,
                0x004d_5b60,
                crate::forms::methods::misc_stat_construct(
                    e,
                    crate::word_as(block),
                    crate::word_as(name),
                    crate::word_as(index),
                    crate::word_as(0u32)
                )
            )
            .addr()
        } else {
            0
        };
        e.set_global(MISC_STAT_TABLE + index * 4, stat);
    }
    this
}
/// Fills bytes (`00403d30(dest, value, count)`).
const FILL_BYTES: u32 = 0x0040_3d30;
/// The log call (`005b5e40`, cdecl with a format; does nothing in this
/// build) and `ModVal`'s message ("MENUS: Unable to modify miscellaneous
/// st...").
const LOG: u32 = 0x005b_5e40;
/// The save buffer's write (`00865e50(data, size, 0)`, `thiscall` on the
/// buffer; `bgssavegamebuffer.cpp` by the map).
const SAVE_WRITE: u32 = 0x0086_5e50;

/// The stat at `index` of the table (any `i32`: the code indexes without a
/// lower bound).
fn stat_slot(index: i32) -> u32 {
    MISC_STAT_TABLE.wrapping_add((index as u32).wrapping_mul(4))
}

// Typed from 004d5d50
/// Deletes every `MiscStat` of the table (`004d5dd0` with flags 1) and
/// clears the table's 0xac bytes.
pub fn fn_004d5d50(e: &mut Engine) {
    for index in 0..MISC_STAT_COUNT as i32 {
        let stat = e.mem.u32(stat_slot(index));
        if stat != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x004d_5dd0,
                crate::forms::destroy::miscstats_scalar_deleting_destructor(
                    e,
                    crate::word_as(Ptr::<()>::new(stat)),
                    crate::word_as(1u32)
                )
            );
        }
    }
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(MISC_STAT_TABLE),
            crate::word_as(0u32),
            crate::word_as(0xacu32)
        )
    );
}

// Typed from 004d5fa0
/// Saves the stats (cdecl): writes the count 0x2b, then each stat's `iVal`
/// (0 for a missing stat), each as 4 bytes through the save buffer's write
/// (`00865e50`).
pub fn fn_004d5fa0(e: &mut Engine, buffer: Ptr) {
    e.with_stack(8, |e, locals| {
        let count = locals.addr();
        let value = locals.addr() + 4;
        e.mem.set_u32(count, MISC_STAT_COUNT);
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(count),
                crate::word_as(4u32),
                crate::word_as(0u32)
            )
        );
        let mut index: u32 = 0;
        while index < e.mem.u32(count) {
            let stat = e.mem.u32(stat_slot(index as i32));
            let v = if stat != 0 {
                e.get(Ptr::<MiscStat>::new(stat), MiscStat::iVal) as u32
            } else {
                0
            };
            e.mem.set_u32(value, v);
            typed_call!(
                crate::save::FAMILY,
                0x0086_5e50,
                crate::save::savegame_buffer::save_bytes(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(value),
                    crate::word_as(4u32),
                    crate::word_as(0u32)
                )
            );
            index += 1;
        }
    });
}

/// `00404dc0` (`cdecl`, two strings): 0 when they match.
const STRING_COMPARE: u32 = 0x0040_4dc0;
/// `007dc0a0` (`cdecl`, the address of a stat index; unit `statsmenu.cpp`
/// by the engine map): steps the index.
const NEXT_STAT: u32 = 0x007d_c0a0;
/// `"MENUS: Miscellaneous stat %s could not be found.  Returning MS_COUNT."`.
const STAT_NOT_FOUND: u32 = 0x0102_0da8;
/// The load buffer's read (`00864980`, `thiscall`: destination, size;
/// `bgsloadgamebuffer.cpp` by the engine map).
const LOAD_READ: u32 = 0x0086_4980;

// Typed from 004d5eb0
/// `MiscStatManager::GetIDByName` (Xbox PDB name in the engine map; `cdecl`,
/// one word): the index of the stat whose name (`MISC_STAT_NAMES`, null
/// entries skipped) matches `name` (`00404dc0`), the index stepped by
/// `007dc0a0` through its stack address; past the last (a signed compare
/// with 0x2b) the not-found message is logged (`005b5e40`) and 0x2b
/// (`MS_COUNT`) answered.
pub fn misc_stat_manager_get_id_by_name(e: &mut Engine, name: u32) -> i32 {
    e.with_stack(4, |e, index_at| loop {
        let index = e.mem.i32(index_at.addr());
        if index >= MISC_STAT_COUNT as i32 {
            e.call(LOG, &args![STAT_NOT_FOUND, name]);
            return MISC_STAT_COUNT as i32;
        }
        let entry = MISC_STAT_NAMES.wrapping_add((index as u32).wrapping_mul(4));
        let stat_name = e.mem.u32(entry);
        if stat_name != 0 && e.call(STRING_COMPARE, &args![stat_name, name]).u32() == 0 {
            return index;
        }
        typed_call!(
            crate::interface::FAMILY,
            0x007d_c0a0,
            crate::interface::stats_menu::fn_007dc0a0(e, crate::word_as(index_at))
        );
    })
}

// Typed from 004d5f20
/// Sets every stat's `iVal` from the 0x2b words at `values` (`cdecl`, one
/// word; the engine map gives it no name). The table's entries are not
/// checked for null.
pub fn fn_004d5f20(e: &mut Engine, values: u32) {
    for index in 0..MISC_STAT_COUNT as i32 {
        let stat = e.mem.u32(stat_slot(index));
        let value = e.mem.u32(values.wrapping_add(index as u32 * 4));
        e.mem.set_u32(stat.wrapping_add(4), value);
    }
}

// Typed from 004d5f60
/// Copies every stat's `iVal` into the 0x2b words at `values` (`cdecl`,
/// one word; the engine map gives it no name). The table's entries are not
/// checked for null.
pub fn fn_004d5f60(e: &mut Engine, values: u32) {
    for index in 0..MISC_STAT_COUNT as i32 {
        let stat = e.mem.u32(stat_slot(index));
        let value = e.mem.u32(stat.wrapping_add(4));
        e.mem.set_u32(values.wrapping_add(index as u32 * 4), value);
    }
}

// Typed from 004d6020
/// `MiscStatManager::LoadGame` (Xbox PDB name in the engine map; `cdecl`,
/// the load buffer): the count is 0x15 unless the buffer's version (its
/// virtual slot 0, a byte) is 11 or more, when it is read (`00864980`, 4
/// bytes). With a count up to 0x1000000, that many words are read (each
/// into a word cleared first); the first 0x2b go into the stats' `iVal`s
/// whose table entry is set.
pub fn misc_stat_manager_load_game(e: &mut Engine, buffer: u32) {
    e.with_stack(8, |e, locals| {
        let count_at = locals.addr();
        let value_at = locals.addr() + 4;
        e.mem.set_u32(count_at, 0x15);
        let version = e.vcall(buffer, 0, &args![]).u8();
        if version >= 0xb {
            typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(count_at),
                    crate::word_as(4u32)
                )
            );
        }
        if e.mem.u32(count_at) > 0x0100_0000 {
            return;
        }
        let mut index = 0u32;
        while index < e.mem.u32(count_at) {
            e.mem.set_u32(value_at, 0);
            typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(value_at),
                    crate::word_as(4u32)
                )
            );
            if index < MISC_STAT_COUNT {
                let stat = e.mem.u32(stat_slot(index as i32));
                if stat != 0 {
                    let value = e.mem.u32(value_at);
                    e.mem.set_u32(stat + 4, value);
                }
            }
            index += 1;
        }
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004d_5c80, fn_004d5c80(Ptr) -> Ptr),
        entry!(0x004d_5d50, fn_004d5d50()),
        entry!(0x004d_5eb0, misc_stat_manager_get_id_by_name(u32) -> i32),
        entry!(0x004d_5f20, fn_004d5f20(u32)),
        entry!(0x004d_5f60, fn_004d5f60(u32)),
        entry!(0x004d_5fa0, fn_004d5fa0(Ptr)),
        entry!(0x004d_6020, misc_stat_manager_load_game(u32)),
    ]
}
