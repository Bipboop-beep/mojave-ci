use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `00403e20` (`thiscall` on a `Setting`): the address of its value; the
/// settings `011ce9b4` and `011ce528` are compared with a timer here.
const SETTING_VALUE: u32 = 0x0040_3e20;
/// `00435e00` (`thiscall`, a float in ST0) on the timer at +0x94; `00435dd0`
/// (no stack words, a float in ST0) and `00435de0` (`thiscall(float)`) build
/// the word stored at +0xE0.
const TIMER_VALUE: u32 = 0x0043_5e00;

/// The timer at +0x94 (`00435e00`) against the value of `setting`.
fn timer_and_setting(e: &mut Engine, this: Ptr, setting: u32) -> (f64, f64) {
    let timer = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5e00,
        crate::cell_refs::reference_updates::extradataobjects_query(
            e,
            crate::word_as(this.addr() + 0x94)
        )
    )
    .into_ret()
    .f64();
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    (x87_load32(e.mem.u32(value)), timer)
}

// Typed from 0097ee90
/// Whether the `011ce9b4` setting is above the timer at +0x94 (`FCOMP;
/// TEST AH,0x41; JNZ`: ordered and greater).
pub fn fn_0097ee90(e: &mut Engine, this: Ptr) -> bool {
    let (setting, timer) = timer_and_setting(e, this, 0x011c_e9b4);
    setting > timer
}

// Typed from 0097eee0
/// Whether the `011ce528` setting is at or below the timer at +0x94
/// (`FCOMP; TEST AH,0x41; JP`: ordered and not greater).
pub fn fn_0097eee0(e: &mut Engine, this: Ptr) -> bool {
    let (setting, timer) = timer_and_setting(e, this, 0x011c_e528);
    setting <= timer
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0097_ee90, fn_0097ee90(Ptr) -> bool),
        entry!(0x0097_eee0, fn_0097eee0(Ptr) -> bool),
    ]
}
