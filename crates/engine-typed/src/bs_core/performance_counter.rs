//! `BSCore/run_00aa4d30` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use engine_core::prelude::*;

/// `QueryPerformanceFrequency` import slot (`kernel32`, stdcall: pointer to a 64-bit result).
const QUERY_PERFORMANCE_FREQUENCY: u32 = 0x00fd_f0a4;
/// A `double` divisor (`.rdata`).
const DIVISOR: u32 = 0x0101_7b70;
/// The `float` global that receives the quotient (`.data`).
const RESULT: u32 = 0x011a_c39c;

// Typed from 00aa4d50
/// Read the system performance counter frequency.
pub fn fn_00aa4d50(e: &mut Engine) {
    let frequency = e.with_stack(8, |e, local| {
        e.call(QUERY_PERFORMANCE_FREQUENCY, &args![local]);
        e.mem.u64(local.addr()) as i64
    });
    let ticks = engine_core::units::crt::cvt::fild64(frequency);
    let divisor = X87Ext::load64(e.global::<f64>(DIVISOR));
    let quotient = engine_core::x87::x87_fdiv(ticks, divisor);
    e.mem.set_u32(RESULT, quotient.store32());
}

// Typed from 00aa4d40
/// Returns 0 (thiscall, `RET 0x14`: `this` and five stack words, none of them read).
pub fn fn_00aa4d40(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    0
}

// Typed from 00aa4d30
/// Return zero from the core message hook at offset 0xc.
pub fn fn_00aa4d30(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_4d30, fn_00aa4d30(Ptr)-> u32),
        entry!(0x00aa_4d50, fn_00aa4d50()),
        entry!(0x00aa_4d40, fn_00aa4d40(Ptr, u32, u32, u32, u32, u32)-> u32),
    ]
}
