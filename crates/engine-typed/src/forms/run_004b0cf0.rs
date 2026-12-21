use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The table of the twelve months' day counts (`u16` each).
const DAYS_PER_MONTH_01188ECC: u32 = 0x0118_8ecc;

// Typed from 004b10f0
/// The day of the year (`cdecl`, two words, the low words read; the engine map gives it no name):
/// a month above 12 becomes 11 (12 itself stays and reads the word after the table), a day at or
/// past the month's count from the table at `01188ecc` becomes the count minus 1, and the counts
/// of the months before it are added to the day (in `u16` arithmetic).
pub fn fn_004b10f0(e: &mut Engine, day: u16, month: u16) -> u16 {
    let mut month = month;
    let mut day = day;
    if month > 12 {
        month = 11;
    }
    let count = |e: &Engine, index: u32| e.mem.u16(DAYS_PER_MONTH_01188ECC + index * 2);
    let month_days = count(e, u32::from(month));
    if day >= month_days {
        day = month_days.wrapping_sub(1);
    }
    let mut result = day;
    for index in 0..u32::from(month) {
        result = result.wrapping_add(count(e, index));
    }
    result
}
/// The `u16` table of the first day of each of the twelve months (day of
/// the year), and the `u16` after it: the days in the year.
const MONTH_STARTS_01188EE4: u32 = 0x0118_8ee4;
const DAYS_PER_YEAR_01188EFC: u32 = 0x0118_8efc;

// Typed from 004b1070
/// The day of the month of the date (no stack word; the engine map gives it
/// no name): `004b1190` of its day of the year; `AX` is that call's `DX`
/// (the day), the upper half of `EAX` its `EAX`'s.
pub fn fn_004b1070(e: &mut Engine, this: Ptr) -> u32 {
    let day_of_year = u32::from(e.mem.u16(this.addr()));
    let split = typed_call!(crate::forms::FAMILY, 0x004b_1190, crate::forms::run_004b0cf0::fn_004b1190(e, crate::word_as(day_of_year)))/*?u64*/;
    let month = split as u32;
    let day = (split >> 32) as u32;
    (month & 0xffff_0000) | (day & 0xffff)
}

// Typed from 004b10a0
/// The month of the date (no stack word; the engine map gives it no name):
/// the `EAX` of `004b1190` of its day of the year.
pub fn fn_004b10a0(e: &mut Engine, this: Ptr) -> u32 {
    let day_of_year = u32::from(e.mem.u16(this.addr()));
    typed_call!(crate::forms::FAMILY, 0x004b_1190, crate::forms::run_004b0cf0::fn_004b1190(e, crate::word_as(day_of_year)))/*?u64*/ as u32
}

// Typed from 004b1190
/// Splits a day of the year (`cdecl`, one word, its low 16 bits read; the
/// engine map gives it no name) into month and day: a day above the year's
/// count (`u16` at `01188efc`) becomes the count minus 1 (in `u16`); the
/// month is the last of the twelve whose first day (`u16` table at
/// `01188ee4`, entries 1 to 11 compared) is not above the day, 0 when none
/// is. Answers `EAX` = the month and `DX` = the day minus the month's first
/// day. The upper half of `EDX` is a stack word the exe never writes; the
/// translation leaves it 0 (its two callers, `004b1070` and `004b10a0`,
/// never read it).
pub fn fn_004b1190(e: &mut Engine, day_of_year: u32) -> u64 {
    let start = |e: &Engine, month: u16| {
        e.mem
            .u16(MONTH_STARTS_01188EE4.wrapping_add(u32::from(month) * 2))
    };
    let days_per_year = e.mem.u16(DAYS_PER_YEAR_01188EFC);
    let mut day = day_of_year as u16;
    if day > days_per_year {
        day = days_per_year.wrapping_sub(1);
    }
    let mut month: u16 = 1;
    while month < 12 && day >= start(e, month) {
        month += 1;
    }
    month -= 1;
    let rest = day.wrapping_sub(start(e, month));
    u64::from(month) | (u64::from(rest) << 32)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004b_1070, fn_004b1070(Ptr) -> u32),
        entry!(0x004b_10a0, fn_004b10a0(Ptr) -> u32),
        entry!(0x004b_10f0, fn_004b10f0(u16, u16) -> u16),
        entry!(0x004b_1190, fn_004b1190(u32) -> u64),
    ]
}
