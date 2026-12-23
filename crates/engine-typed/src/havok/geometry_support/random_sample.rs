use engine_core::prelude::*;
use engine_core::x87::x87_step;
// Typed from 00e62ac0
pub fn advance_sample(e: &mut Engine, seed: u32) -> Ret {
    let next = seed.wrapping_mul(0x3e39_b193);
    let sample = 0x3039u32.wrapping_sub(next) & 0x7fff_ffff;
    let scaled = (x87_step(f64::from(sample)) * e.mem.f64(0x0102_29b8)).value();
    let rounded = if crate::native::float_precision() {
        crate::native::round_to_24_bits(scaled)
    } else {
        scaled
    };
    Ret {
        eax: next,
        st0: f64::from(crate::native::to_float(rounded)),
        ..Ret::default()
    }
}
