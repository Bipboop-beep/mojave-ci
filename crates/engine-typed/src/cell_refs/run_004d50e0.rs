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

/// `LipSynchAnim::fPhonemeCoefficients` (Xbox PDB static), the 16 phoneme
/// weights' scales.
const PHONEME_COEFFICIENTS: u32 = 0x0118_9230;
/// `5.0` and `2.0` (`double`).
const FIVE: u32 = 0x0102_0998;
const TWO: u32 = 0x0101_1590;

/// Phoneme `index`'s weight in the row of frame `row` (a float's bits).
fn weight(e: &Engine, rows: u32, row: u32, index: u32) -> u32 {
    let row = e.mem.u32(rows.wrapping_add(row.wrapping_mul(4)));
    e.mem.u32(row.wrapping_add(index.wrapping_mul(4)))
}

fn coefficient(e: &Engine, index: u32) -> u32 {
    e.mem.u32(PHONEME_COEFFICIENTS + index * 4)
}

// Typed from 004d50e0
/// No map name: the lip-sync value of the animation at game frame `frame`:
/// the strongest scaled phoneme of that frame (weight times its
/// coefficient; the first of equals), its weight smoothed over the
/// neighbouring frames (five frames when two exist on each side, else the
/// frame and the previous one, else the frame and the next one, else the
/// frame alone), times its coefficient. 0 for a frame before the start
/// (the difference negative) or past the last.
pub fn fn_004d50e0(e: &mut Engine, this: Ptr<LipSynchAnim>, frame: u32) -> f32 {
    let index = frame.wrapping_sub(e.get(this, LipSynchAnim::iStartingFrame) as u32);
    let count = e.get(this, LipSynchAnim::iNumFrames);
    if (index as i32) < 0 || index >= count {
        return 0.0;
    }
    let rows = e.get(this, LipSynchAnim::ppPhonemes);
    let mut best = 0u32;
    let mut best_value = x87_store32(x87_mul(
        x87_load32(weight(e, rows, index, 0)),
        x87_m32(coefficient(e, 0)),
    ));
    for phoneme in 1..0x10u32 {
        let value = x87_mul(
            x87_load32(weight(e, rows, index, phoneme)),
            x87_m32(coefficient(e, phoneme)),
        );
        if x87_load32(best_value) < value {
            best = phoneme;
            best_value = x87_store32(x87_mul(
                x87_load32(weight(e, rows, index, phoneme)),
                x87_m32(coefficient(e, phoneme)),
            ));
        }
    }
    let rows = e.get(this, LipSynchAnim::ppPhonemes);
    let count = e.get(this, LipSynchAnim::iNumFrames);
    let value = if index as i32 > 1 && index < count.wrapping_sub(2) {
        let mut sum = x87_load32(weight(e, rows, index, best));
        for row in [
            index.wrapping_sub(1),
            index.wrapping_add(1),
            index.wrapping_sub(2),
            index.wrapping_add(2),
        ] {
            sum = x87_add(sum, x87_m32(weight(e, rows, row, best)));
        }
        x87_store32(x87_div(sum, e.global::<f64>(FIVE)))
    } else if index as i32 > 0 {
        let sum = x87_add(
            x87_load32(weight(e, rows, index, best)),
            x87_m32(weight(e, rows, index.wrapping_sub(1), best)),
        );
        x87_store32(x87_div(sum, e.global::<f64>(TWO)))
    } else if index < count.wrapping_sub(1) {
        let sum = x87_add(
            x87_load32(weight(e, rows, index, best)),
            x87_m32(weight(e, rows, index.wrapping_add(1), best)),
        );
        x87_store32(x87_div(sum, e.global::<f64>(TWO)))
    } else {
        x87_quiet_bits(weight(e, rows, index, best))
    };
    let result = x87_store32(x87_mul(x87_load32(value), x87_m32(coefficient(e, best))));
    f32::from_bits(result)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x004d_50e0,
        fn_004d50e0(Ptr<LipSynchAnim>, u32) -> f32
    )]
}
