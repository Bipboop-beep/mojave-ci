//! `BSAudio/run_00aea770` (Xbox PDB source unit), subsystem `BSAudio`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

/// The listener's virtual tables (RTTI `BSWin32AudioListener`, then its base
/// `BSAudioListener`).
const WIN32_LISTENER_VTABLE: u32 = 0x010a_3b7c;
const LISTENER_VTABLE: u32 = 0x010a_3bb4;
/// `timeGetTime` (import slot).
const TIME_GET_TIME: u32 = 0x00fd_f334;
/// The `double` the game scales its units into the listener's (`010a3be8`).
const UNIT_SCALE: u32 = 0x010a_3be8;
/// The heap the deleting destructor frees into (`011f6238`) and its free (`00aa4060`,
/// `thiscall`, one word).
const HEAP: u32 = 0x011f_6238;
const HEAP_FREE: u32 = 0x00aa_4060;

// Typed from 00aea770
// Translation incomplete: 00aea770 - the FS:[0] exception frame (C++ unwinding during destruction) is not translated
/// Clean up the Windows listener's audio interface.
pub fn fn_00aea770(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, WIN32_LISTENER_VTABLE);
    let listener = e.mem.u32(base.wrapping_add(0x48));
    if listener != 0 {
        e.vcall(listener, 8, &args![]);
        e.mem.set_u32(base.wrapping_add(0x48), 0);
    }
    e.mem.set_u32(base, LISTENER_VTABLE);
    e.mem.set_u32(base.wrapping_add(0x44), 0);
}

// Typed from 00aea810
/// Update the stored listener coordinates from the input vector.
pub fn fn_00aea810(e: &mut Engine, this: Ptr, position: Ptr) {
    let base = this.addr();
    let now = e.call(TIME_GET_TIME, &args![]).u32();
    let distance = e.with_stack(12, |e, difference| {
        engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e,crate::word_as(position),crate::word_as(difference),crate::word_as(base.wrapping_add(4))));
        engine_core::typed_call!(crate::pathing::FAMILY, 0x0045_7990, crate::pathing::point::length(e,crate::word_as(difference)); registers difference).f64()
    });
    // `IMUL` by 1000, then `FILD qword` of the product with a zero high word.
    let milliseconds = now
        .wrapping_sub(e.mem.u32(base.wrapping_add(0x34)))
        .wrapping_mul(1000);
    let speed = rounded(distance / f64::from(milliseconds));
    let speed = rounded(speed * e.global::<f64>(UNIT_SCALE));
    e.mem.set_u32(base.wrapping_add(0x38), store_float(speed));
    let source = position.addr();
    for word in 0..3u32 {
        let value = e.mem.u32(source.wrapping_add(word * 4));
        e.mem.set_u32(base.wrapping_add(4 + word * 4), value);
    }
    e.mem.set_u32(base.wrapping_add(0x34), now);
}

// Typed from 00aea890
/// Borrow the Windows listener's position storage.
pub fn fn_00aea890(_e: &mut Engine, this: Ptr) -> u32 {
    this.addr().wrapping_add(4)
}

/// A `float` field scaled by the unit scale and stored as a `float` (`FLD`, `FMUL double`,
/// `FSTP`), as the bits pushed.
fn scaled(e: &Engine, at: u32) -> u32 {
    let value = x87_load32(e.mem.u32(at));
    store_float(rounded(value * e.global::<f64>(UNIT_SCALE)))
}

// Typed from 00aea8b0
/// Submit listener settings to DirectSound.
pub fn fn_00aea8b0(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(0x48)) == 0 {
        return;
    }
    // Pushed last to first: +8, +0xc, +4.
    let y = scaled(e, base.wrapping_add(8));
    let z = scaled(e, base.wrapping_add(0xc));
    let x = scaled(e, base.wrapping_add(4));
    let listener = e.mem.u32(base.wrapping_add(0x48));
    e.vcall(listener, 0x38, &args![x, z, y, 1u32]);
    // `FLD`/`FSTP` copies: a signalling NaN arrives quieted.
    let copy = |e: &Engine, offset: u32| x87_quiet_bits(e.mem.u32(base.wrapping_add(offset)));
    let words = [
        copy(e, 0x58),
        copy(e, 0x60),
        copy(e, 0x5c),
        copy(e, 0x4c),
        copy(e, 0x54),
        copy(e, 0x50),
    ];
    let listener = e.mem.u32(base.wrapping_add(0x48));
    e.vcall(
        listener,
        0x34,
        &args![words[0], words[1], words[2], words[3], words[4], words[5], 1u32],
    );
    let listener = e.mem.u32(base.wrapping_add(0x48));
    e.vcall(listener, 0x44, &args![]);
}

// Typed from 00aea990
/// Save the listener's orientation vectors.
pub fn fn_00aea990(e: &mut Engine, this: Ptr, front: Ptr, up: Ptr) {
    let base = this.addr();
    for word in 0..3u32 {
        let value = e.mem.u32(up.addr().wrapping_add(word * 4));
        e.mem.set_u32(base.wrapping_add(0x4c + word * 4), value);
    }
    for word in 0..3u32 {
        let value = e.mem.u32(front.addr().wrapping_add(word * 4));
        e.mem.set_u32(base.wrapping_add(0x58 + word * 4), value);
    }
}

// Typed from 00aea9d0
/// Forward the rolloff setting to the DirectSound listener.
pub fn fn_00aea9d0(e: &mut Engine, this: Ptr, factor: f32) {
    let listener = e.mem.u32(this.addr().wrapping_add(0x48));
    if listener != 0 {
        let factor = x87_quiet_bits(factor.to_bits());
        e.vcall(listener, 0x3c, &args![factor, 1u32]);
    }
}

// Typed from 00aeaa80
/// Destroy the Windows listener and optionally free its memory.
pub fn fn_00aeaa80(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00ae_a770, fn_00aea770(e, this));
    if flags & 1 != 0 {
        e.call(HEAP_FREE, &args![HEAP, this]);
    }
    this
}

// Typed from 00aea800
/// Leave the listener unchanged in virtual slot 1.
pub fn fn_00aea800(_e: &mut Engine, _this: Ptr) {}

// Typed from 00aeaa10
/// Copy velocity locally before updating the device listener.
pub fn fn_00aeaa10(e: &mut Engine, this: Ptr, velocity: Ptr) {
    let base = this.addr();
    let source = velocity.addr();
    for i in 0..3u32 {
        let word = e.mem.u32(source.wrapping_add(4 * i));
        e.mem.set_u32(base.wrapping_add(0x28 + 4 * i), word);
    }
    let listener = e.mem.u32(base.wrapping_add(0x48));
    if listener != 0 {
        let z = x87_quiet_bits(e.mem.u32(source.wrapping_add(8)));
        let y = x87_quiet_bits(e.mem.u32(source.wrapping_add(4)));
        let x = x87_quiet_bits(e.mem.u32(source));
        e.vcall(listener, 0x40, &args![x, y, z, 1u32]);
    }
}

// Typed from 00aeaab0
/// Restore the base listener state during destruction.
pub fn fn_00aeaab0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), LISTENER_VTABLE);
    e.mem.set_u32(this.addr().wrapping_add(0x44), 0);
}

use crate::native::rounded;

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ae_a800, fn_00aea800(Ptr)),
        entry!(0x00ae_aa10, fn_00aeaa10(Ptr, Ptr)),
        entry!(0x00ae_aab0, fn_00aeaab0(Ptr)),
        entry!(0x00ae_a770, fn_00aea770(Ptr)),
        entry!(0x00ae_a810, fn_00aea810(Ptr, Ptr)),
        entry!(0x00ae_a890, fn_00aea890(Ptr)-> u32),
        entry!(0x00ae_a8b0, fn_00aea8b0(Ptr)),
        entry!(0x00ae_a990, fn_00aea990(Ptr, Ptr, Ptr)),
        entry!(0x00ae_a9d0, fn_00aea9d0(Ptr, f32)),
        entry!(0x00ae_aa80, fn_00aeaa80(Ptr, u32)-> Ptr),
    ]
}
