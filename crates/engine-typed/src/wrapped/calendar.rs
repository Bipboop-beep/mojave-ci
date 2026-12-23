use engine_core::prelude::*;
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `Calendar` (Xbox PDB), 0x1C bytes on the Xbox; the PC build adds one
    /// byte at +0x1C.
    pub struct Calendar: 0x20 {
        /// `pGameYear` (Xbox PDB): `TESGlobal*`.
        0x00 pGameYear: Ptr,
        /// `pGameMonth` (Xbox PDB): `TESGlobal*`.
        0x04 pGameMonth: Ptr,
        /// `pGameDay` (Xbox PDB): `TESGlobal*`.
        0x08 pGameDay: Ptr,
        /// `pGameHour` (Xbox PDB): `TESGlobal*`.
        0x0C pGameHour: Ptr,
        /// `pGameDaysPassed` (Xbox PDB): `TESGlobal*`.
        0x10 pGameDaysPassed: Ptr,
        /// `pTimeScale` (Xbox PDB): `TESGlobal*`.
        0x14 pTimeScale: Ptr,
        /// `iMidnightsPassed` (Xbox PDB).
        0x18 iMidnightsPassed: u32,
        /// PC only (not in the Xbox PDB): set by `00867a20`, cleared by the
        /// update once it has rewritten the days-passed global.
        0x1C bDaysPassedStale: bool,
    }
}
/// `3600.0` (`double`): seconds per hour.
const SECONDS_PER_HOUR: u32 = 0x0101_2640;
/// `1.0` (`double`).
const ONE: u32 = 0x0101_2070;
/// `24.0` (`double`): hours per day.
const HOURS_PER_DAY: u32 = 0x0103_56d8;
/// `12.0` (`double`): months per year.
const MONTHS_PER_YEAR: u32 = 0x0103_5710;
/// `Calendar::Update`'s function-local `static float` holding the hour of
/// the previous update, and the guard bit (bit 0 of the word after it) that
/// says it has been initialized.
const LAST_HOUR: u32 = 0x011d_e7e4;
const LAST_HOUR_INITIALIZED: u32 = 0x011d_e7e8;

/// `TESGlobal`'s value in ST0, as a `float`.
fn global_value(e: &mut Engine, global: Ptr) -> f32 {
    typed_call!(
        crate::multibound::FAMILY,
        0x0052_6ac0,
        crate::multibound::bsmultiboundcapsule::fn_00526ac0(e, crate::word_as(global))
    )
    .into_ret()
    .f32()
}

fn set_global_value(e: &mut Engine, global: Ptr, value: f32) {
    typed_call!(
        crate::forms::FAMILY,
        0x0046_dce0,
        crate::forms::fields::tesdatahandler_write_f32_at_24(
            e,
            crate::word_as(global),
            crate::word_as(value)
        )
    );
}

/// `_ftol2_sse` on a `float`.
fn float_to_int(e: &mut Engine, value: f32) -> i32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value as f64)
    )
    .into_ret()
    .i32()
}

// Typed from 00867a40
/// Moves the calendar on by some seconds of real time, up to the year.
pub fn fn_00867a40(e: &mut Engine, this: Ptr<Calendar>, seconds: f32) {
    let time_scale_global = e.get(this, Calendar::pTimeScale);
    let time_scale = global_value(e, time_scale_global);
    let seconds_per_hour: f64 = e.global(SECONDS_PER_HOUR);
    let elapsed_hours =
        (x87_step(f64::from(time_scale)) * f64::from(seconds) / seconds_per_hour).single();

    let hour_global = e.get(this, Calendar::pGameHour);
    let hour = global_value(e, hour_global);
    let mut new_hour = (x87_step(f64::from(hour)) + f64::from(elapsed_hours)).single();

    // `Calendar::Update`'s `static float` (initialized on the first call).
    if e.global::<u32>(LAST_HOUR_INITIALIZED) & 1 == 0 {
        let flags: u32 = e.global(LAST_HOUR_INITIALIZED);
        e.set_global(LAST_HOUR_INITIALIZED, flags | 1);
        e.set_global(LAST_HOUR, new_hour);
    }

    let one: f64 = e.global(ONE);
    let hours_per_day: f64 = e.global(HOURS_PER_DAY);
    let last_hour: f32 = e.global(LAST_HOUR);
    if e.get(this, Calendar::bDaysPassedStale)
        || (x87_step(f64::from(last_hour)) + one).value() < f64::from(new_hour)
    {
        let days_passed_global = e.get(this, Calendar::pGameDaysPassed);
        let whole_days_value = global_value(e, days_passed_global);
        let whole_days = float_to_int(e, whole_days_value);
        let days_passed = (x87_step(f64::from(whole_days))
            + x87_step(f64::from(new_hour)) / hours_per_day)
            .single();
        let days_passed_global = e.get(this, Calendar::pGameDaysPassed);
        set_global_value(e, days_passed_global, days_passed);
        e.set(this, Calendar::bDaysPassedStale, false);
    }

    if f64::from(new_hour) > hours_per_day {
        let day_global = e.get(this, Calendar::pGameDay);
        let mut day = global_value(e, day_global);
        let month_global = e.get(this, Calendar::pGameMonth);
        let mut month = global_value(e, month_global);
        let year_global = e.get(this, Calendar::pGameYear);
        let mut year = global_value(e, year_global);

        let month_index = i8::from_ne_bytes([crate::crt::low_byte(crate::crt::unsigned(
            float_to_int(e, month),
        ))]);
        let days_in_month = typed_call!(
            crate::forms::FAMILY,
            0x004b_10d0,
            crate::forms::record_values::get_limit(e, crate::word_as(month_index as i32))
        )
        .into_ret()
        .u16();

        while f64::from(new_hour) > hours_per_day {
            new_hour = (x87_step(f64::from(new_hour)) - hours_per_day).single();
            day = (x87_step(f64::from(day)) + one).single();
        }

        if f64::from(day) > f64::from(days_in_month) {
            day = (x87_step(f64::from(day)) - f64::from(days_in_month)).single();
            month = (x87_step(f64::from(month)) + one).single();
            let months_per_year: f64 = e.global(MONTHS_PER_YEAR);
            if f64::from(month) >= months_per_year {
                month = (x87_step(f64::from(month)) - months_per_year).single();
                year = (x87_step(f64::from(year)) + one).single();
                let year_global = e.get(this, Calendar::pGameYear);
                set_global_value(e, year_global, year);
            }
            let month_global = e.get(this, Calendar::pGameMonth);
            set_global_value(e, month_global, month);
        }
        let day_global = e.get(this, Calendar::pGameDay);
        set_global_value(e, day_global, day);

        let midnights = e.get(this, Calendar::iMidnightsPassed);
        e.set(this, Calendar::iMidnightsPassed, midnights.wrapping_add(1));
    }

    let days_passed_global = e.get(this, Calendar::pGameDaysPassed);
    let days_passed = global_value(e, days_passed_global);
    let days_passed = (x87_step(f64::from(days_passed))
        + x87_step(f64::from(elapsed_hours)) / hours_per_day)
        .single();
    let days_passed_global = e.get(this, Calendar::pGameDaysPassed);
    set_global_value(e, days_passed_global, days_passed);

    e.set_global(LAST_HOUR, new_hour);
    let hour_global = e.get(this, Calendar::pGameHour);
    set_global_value(e, hour_global, new_hour);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0086_7a40, fn_00867a40(Ptr<Calendar>, f32))]
}
