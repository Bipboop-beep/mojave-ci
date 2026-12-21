use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `LipSynchAnim` (Xbox PDB), 0x10 bytes (the PC code allocates 0x10 and
    /// uses these offsets).
    pub struct LipSynchAnim: 0x10 {
        /// `iNumFrames` (Xbox PDB).
        0x00 iNumFrames: u32,
        /// `iStartingFrame` (Xbox PDB).
        0x04 iStartingFrame: i32,
        /// `ppPhonemes` (Xbox PDB): `float **`, one row of 16 per frame.
        0x08 ppPhonemes: u32,
        /// `ppModifiers` (Xbox PDB): `float **`, one row of 17 per frame.
        0x0C ppModifiers: u32,
    }
}

/// `1/30` (`double`).
const FRAME_TIME_DOUBLE: u32 = 0x0102_09a8;

// Typed from 004d5a90
/// No map name: the animation's start time in seconds: for a negative
/// starting frame its negation times 1/30 (`double`), else 0; returned as
/// a `float`.
pub fn fn_004d5a90(e: &mut Engine, this: Ptr<LipSynchAnim>) -> f32 {
    let start = e.get(this, LipSynchAnim::iStartingFrame);
    let value = if start < 0 {
        let frames = start.wrapping_mul(-1);
        x87_mul(f64::from(frames), e.global::<f64>(FRAME_TIME_DOUBLE))
    } else {
        0.0
    };
    f32::from_bits(x87_store32(value))
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x004d_5a90, fn_004d5a90(Ptr<LipSynchAnim>) -> f32)]
}
