use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The constants the two functions below read: `double` 256.0, 8.0, 32.0,
/// 255.0 and 1.5 (their values in the file's data).
const DOUBLE_256: u32 = 0x0102_31d8;
const DOUBLE_8: u32 = 0x0102_40b0;
const DOUBLE_32: u32 = 0x0102_f070;
const DOUBLE_255: u32 = 0x0101_e568;
/// `00404040` (cdecl, one float; a float in ST0), whose result the first
/// function truncates (`FISTP` under round-toward-zero).
const ROUND_HELPER: u32 = 0x0040_4040;

/// `00404040` on `value`, truncated to its low byte (`FNSTCW`, `OR 0xC00`,
/// `FLDCW`, `FISTP`, `FLDCW`).
fn rounded_byte(e: &mut Engine, value: u32) -> u8 {
    let result = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4040,
        crate::draw_f::helpers::float_floor(e, crate::word_as(x87_quiet_bits(value)))
    )
    .into_ret()
    .f64();
    engine_core::x87::fistp_chop(result) as u8
}

// Typed from 00982630
/// Splits the distance between the points at +0x28 and +0x34 of `source`
/// (`00439ef0`, `00457990`) into a count (byte 0) and a step (byte 1): up to
/// 256 the step is `00404040(d / 8)` and the count `00404040(d / step)`;
/// beyond (or for a NaN) the step is 32 and the count `00404040(d / 32)`,
/// or 255 when that quotient is above 255 (`RET 4`).
pub fn fn_00982630(e: &mut Engine, this: Ptr, source: Ptr) {
    let at = this.addr();
    let distance = e.with_stack(0xc, |e, difference| {
        let result = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(source.addr() + 0x28),
                crate::word_as(difference),
                crate::word_as(source.addr() + 0x34)
            )
        )
        .addr();
        x87_store32(
            typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(result))
            )
            .into_ret()
            .f64(),
        )
    });
    // `FCOMP 256.0; TEST AH,0x41; JP`: above 256 or unordered goes on below.
    if x87_load32(distance) <= e.mem.f64(DOUBLE_256) {
        let quotient = x87_store32(x87_div(x87_load32(distance), e.mem.f64(DOUBLE_8)));
        let step = rounded_byte(e, quotient);
        e.mem.set_u8(at + 1, step);
        let step = f64::from(e.mem.u8(at + 1));
        let quotient = x87_store32(x87_div(x87_m32(distance), step));
        let count = rounded_byte(e, quotient);
        e.mem.set_u8(at, count);
        return;
    }
    let quotient = x87_store32(x87_div(x87_load32(distance), e.mem.f64(DOUBLE_32)));
    // `FCOMP 255.0; TEST AH,0x41; JNZ`: only above 255 (ordered) is capped.
    if x87_load32(quotient) > e.mem.f64(DOUBLE_255) {
        e.mem.set_u8(at, 0xff);
    } else {
        let count = rounded_byte(e, quotient);
        e.mem.set_u8(at, count);
    }
    e.mem.set_u8(at + 1, 0x20);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0098_2630, fn_00982630(Ptr, Ptr))]
}
