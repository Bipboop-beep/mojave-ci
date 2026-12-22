use engine_core::prelude::*;

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `E_FAIL`.
const E_FAIL: u32 = 0x8000_4005;
const MOD_SAMPLES_PER_SECOND: u32 = 0x15a;

// PC-only fields of `BSWin32GameSound` (offsets from the PC code; meanings from the DirectSound
// calls made on them).
/// The `IDirectSound8` the sound was made with.
const DIRECT_SOUND: u32 = 0x198;
/// The sound's `IDirectSoundBuffer8`.
const BUFFER: u32 = 0x19c;

fn field(e: &Engine, this: Ptr, offset: u32) -> u32 {
    e.mem.u32(this.addr().wrapping_add(offset))
}

/// A COM call through the `IDirectSoundBuffer`-style object at `this + offset`.
fn com(e: &mut Engine, this: Ptr, offset: u32, slot: u32, words: &[u32]) -> u32 {
    let object = field(e, this, offset);
    e.vcall(object, slot, words).u32()
}

// Typed from 00af01e0
/// Vtable slot `0x64` (`SetFrequency`, `RET 4`): `iModSamplesPerSecond * ratio` truncated (a
/// 64-bit integer store, its low word), clamped to `[100, 200000]`, goes to the buffer's
/// `SetFrequency` (slot `0x44`) when there are a buffer and a device. Answers whether that
/// succeeded (`E_FAIL` without them).
pub fn fn_00af01e0(e: &mut Engine, this: Ptr, ratio: f32) -> u32 {
    let mut result = E_FAIL;
    let rate = f64::from(e.mem.u16(this.addr() + MOD_SAMPLES_PER_SECOND));
    let product = x87_mul(rate, x87_m32(ratio.to_bits()));
    let frequency =
        crate::pathing::low_word(x87_fistp64_chop(X87Ext::load64(product))).clamp(100, 200_000);
    if field(e, this, BUFFER) != 0 && field(e, this, DIRECT_SOUND) != 0 {
        result = com(e, this, BUFFER, 0x44, &[frequency]);
    }
    u32::from(result as i32 >= 0)
}

// Typed from 00af0290
/// The sound's speed relative to its own sample rate, 1.0 without a buffer.
pub fn fn_00af0290(e: &mut Engine, this: Ptr) -> f64 {
    let mut result = E_FAIL;
    let mut ratio = 1.0f32.to_bits();
    e.with_stack(4, |e, frequency| {
        let frequency = frequency.addr();
        if field(e, this, BUFFER) != 0 && field(e, this, DIRECT_SOUND) != 0 {
            result = com(e, this, BUFFER, 0x20, &[frequency]);
        }
        if result as i32 >= 0 {
            let value = f64::from(e.mem.u32(frequency));
            let rate = f64::from(e.mem.u16(this.addr() + MOD_SAMPLES_PER_SECOND));
            ratio = x87_store32(x87_div(value, rate));
        }
    });
    x87_load32(ratio)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00af_01e0, fn_00af01e0(Ptr, f32) -> u32),
        entry!(0x00af_0290, fn_00af0290(Ptr) -> f64),
    ]
}
