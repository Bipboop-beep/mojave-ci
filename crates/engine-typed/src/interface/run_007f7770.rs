use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `FOPipboyManager`'s vtable (`010780ac`).
const FO_PIPBOY_MANAGER_VTABLE: u32 = 0x0107_80ac;
/// `FORenderedMenu`'s constructor (`007faa20`), destructor (`007fad10`)
/// and clean-up (`007fadf0`) (unit run_007fa8d0).
const RENDERED_MENU_CONSTRUCTOR: u32 = 0x007f_aa20;
/// The `NiPointer` constructor (`00633c90`, thiscall: the pointer),
/// assignment (`0066b0d0`), destructor (`0045cec0`) and the array element
/// constructor (`006694e0`).
const NI_POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
const NI_POINTER_DESTRUCT: u32 = 0x0045_cec0;
const NI_POINTER_ELEMENT_CONSTRUCT: u32 = 0x0066_94e0;
/// `` `eh vector constructor iterator' `` (`00ec782f`) and `` `eh vector
/// destructor iterator' `` (`00ec5fce`) (stdcall).
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
/// The `BSSoundHandle` constructor (`0041a250`) and destructor
/// (`00483710`).
const SOUND_HANDLE_CONSTRUCTOR: u32 = 0x0041_a250;
/// The game time in milliseconds (`00825c00`, thiscall on `011f6394`).
const TIME_GLOBALS: u32 = 0x011f_6394;
const GET_MILLISECONDS: u32 = 0x0082_5c00;

/// The Pip-Boy's three button, glow and knob pointer arrays.
const BUTTONS: u32 = 0xe8;
const BUTTON_GLOWS: u32 = 0xf4;
const KNOBS: u32 = 0x100;
/// The knobs' positions, targets and rates (three floats each).
const KNOB_POSITIONS: u32 = 0x10c;
const KNOB_TARGETS: u32 = 0x118;
const KNOB_RATES: u32 = 0x124;

// Typed from 007f7a70
/// The `FOPipboyManager` constructor (no PDB name): the `FORenderedMenu`
/// constructor, the vtable, the Pip-Boy nodes (+0xD8 .. +0xE4) and the
/// button, glow and knob arrays (three pointers each) empty, the hum sound
/// handle (+0x154); all of them dropped again, the knob positions, targets
/// and rates 0, the flags +0x144, +0x150, +0x160, +0x161 and +0x162
/// cleared, partial-screen geometry used ([`fn_007f7c90`] with 1) and the
/// third-person screen (+0xE0) dropped. Returns `this`.
pub fn fn_007f7a70(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    typed_call!(
        crate::interface::FAMILY,
        0x007f_aa20,
        crate::interface::run_007fa8d0::fn_007faa20(e, crate::word_as(this))
    );
    e.mem.set_u32(t, FO_PIPBOY_MANAGER_VTABLE);
    for offset in [0xd8u32, 0xdc, 0xe0, 0xe4] {
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(t + offset),
                crate::word_as(0u32)
            )
        );
    }
    for array in [BUTTONS, BUTTON_GLOWS, KNOBS] {
        e.call(
            VECTOR_CONSTRUCTOR_ITERATOR,
            &args![
                t + array,
                4u32,
                3u32,
                NI_POINTER_ELEMENT_CONSTRUCT,
                NI_POINTER_DESTRUCT
            ],
        );
    }
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(e, crate::word_as(t + 0x154))
    );
    for offset in [0xd8u32, 0xdc, 0xe4] {
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(t + offset),
                crate::word_as(0u32)
            )
        );
    }
    for i in 0..3u32 {
        for array in [BUTTONS, BUTTON_GLOWS, KNOBS] {
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(t + array + 4 * i),
                    crate::word_as(0u32)
                )
            );
        }
        for array in [KNOB_POSITIONS, KNOB_TARGETS, KNOB_RATES] {
            e.mem.set_f32(t + array + 4 * i, 0.0);
        }
    }
    for offset in [0x144u32, 0x150, 0x160, 0x161] {
        e.mem.set_u8(t + offset, 0);
    }
    typed_call!(
        crate::interface::FAMILY,
        0x007f_7c90,
        crate::interface::fields::write_u8_at_2a(e, crate::word_as(this), crate::word_as(1u8))
    );
    e.mem.set_u8(t + 0x162, 0);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(t + 0xe0), crate::word_as(0u32))
    );
    this
}
const PAIR_011F4980: u32 = 0x011f_4980;
const WAVE_004E44D0: u32 = 0x004e_44d0;

/// The game time in milliseconds as a `float` (`FILD qword` of the zero-extended word,
/// `FSTP dword`).
fn milliseconds_as_float(e: &mut Engine) -> u32 {
    let now = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(TIME_GLOBALS))
    )
    .into_ret()
    .u32();
    x87_store32(f64::from(now))
}

// Typed from 007f78f0
/// Unnamed (`thiscall`, `RET 0xc`: three pointers to float pairs): marks the wave
/// running (+0x28); the durations (+0x30), amplitudes (+0x38) and frequencies (+0x40)
/// copied from the pairs (as words), the start (+0x2c) the game time in milliseconds,
/// and the outputs (+0x48) the pair at `011f4980`.
pub fn fn_007f78f0(e: &mut Engine, this: Ptr, durations: u32, amplitudes: u32, frequencies: u32) {
    let base = this.addr();
    e.mem.set_u8(base + 0x28, 1);
    for (source, offset) in [
        (durations, 0x30u32),
        (amplitudes, 0x38),
        (frequencies, 0x40),
    ] {
        let first = e.mem.u32(source);
        let second = e.mem.u32(source + 4);
        e.mem.set_u32(base + offset, first);
        e.mem.set_u32(base + offset + 4, second);
    }
    let start = milliseconds_as_float(e);
    e.mem.set_u32(base + 0x2c, start);
    let first = e.global::<u32>(PAIR_011F4980);
    e.mem.set_u32(base + 0x48, first);
    let second = e.global::<u32>(PAIR_011F4980 + 4);
    e.mem.set_u32(base + 0x4c, second);
}

// Typed from 007f7970
/// Unnamed (`thiscall`, `RET 4`: the time in milliseconds as a `float`): the elapsed
/// time since the start (+0x2c). Past both durations (+0x30, +0x34) the wave stops
/// (+0x28 cleared, `007f7a50(0, 0)`). Otherwise each output (+0x48, +0x4c) is the wave
/// `004e44d0(elapsed * frequency)` times the amplitude times what is left of the
/// duration (`1 - elapsed / duration`).
pub fn fn_007f7970(e: &mut Engine, this: Ptr, now: f32) {
    let base = this.addr();
    let elapsed = x87_store32(x87_sub(
        x87_load32(now.to_bits()),
        x87_m32(e.mem.u32(base + 0x2c)),
    ));
    // FCOMPP of each duration against the elapsed time; TEST AH,5: done only when
    // both are below it.
    let done = x87_load32(e.mem.u32(base + 0x30)) < x87_load32(elapsed)
        && x87_load32(e.mem.u32(base + 0x34)) < x87_load32(elapsed);
    if done {
        e.mem.set_u8(base + 0x28, 0);
        let zero = x87_store32(0.0);
        typed_call!(
            crate::interface::FAMILY,
            0x007f_7a50,
            crate::interface::methods::initialize_offset_x(
                e,
                crate::word_as(f32::from_bits(zero)),
                crate::word_as(f32::from_bits(zero))
            )
        );
        return;
    }
    // The fractions left at `EBP - 0xc` and `EBP - 8`.
    let left = |e: &Engine, duration: u32| {
        let quotient = x87_div(x87_load32(elapsed), x87_m32(e.mem.u32(base + duration)));
        x87_store32(x87_sub(1.0, quotient))
    };
    let first_left = left(e, 0x30);
    let second_left = left(e, 0x34);
    for (frequency, amplitude, fraction, output) in [
        (0x40u32, 0x38u32, first_left, 0x48u32),
        (0x44, 0x3c, second_left, 0x4c),
    ] {
        let phase = x87_store32(x87_mul(
            x87_load32(elapsed),
            x87_m32(e.mem.u32(base + frequency)),
        ));
        let wave = typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_44d0,
            crate::cell_refs::reference_updates::teswater_query_crt_sin(
                e,
                crate::word_as(x87_quiet_bits(phase))
            )
        )
        .into_ret()
        .f64();
        let value = x87_mul(
            x87_mul(wave, x87_m32(e.mem.u32(base + amplitude))),
            x87_m32(fraction),
        );
        e.mem.set_u32(base + output, x87_store32(value));
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x007f_78f0, fn_007f78f0(Ptr, u32, u32, u32)),
        entry!(0x007f_7970, fn_007f7970(Ptr, f32)),
        entry!(0x007f_7a70, fn_007f7a70(Ptr) -> Ptr),
    ]
}
