use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The table of the 0x2b `MiscStat*` pointers (`.data`; `miscstats.cpp`).
const MISC_STAT_TABLE: u32 = 0x011c_6d50;
/// Number of entries in the table.
const MISC_STAT_COUNT: u32 = 0x2b;

// Typed from 004d60c0
/// Clears the `iVal` (+4) of every stat in the `MiscStat` table at
/// `011c6d50` whose entry is set (`cdecl`, no parameters; the engine map
/// gives it no name).
pub fn fn_004d60c0(e: &mut Engine) {
    for index in 0..MISC_STAT_COUNT {
        let stat = e.mem.u32(MISC_STAT_TABLE + index * 4);
        if stat != 0 {
            e.mem.set_u32(stat + 4, 0);
        }
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x004d_60c0, fn_004d60c0())]
}
