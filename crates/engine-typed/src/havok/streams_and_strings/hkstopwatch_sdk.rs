use engine_core::prelude::*;
const SYSTEM_CLOCK: u32 = 0x0126_9cc0;

// Typed from 00d60550
pub fn hk_stopwatch_divide64(_e: &mut Engine, dividend: u64, divisor: u64) -> f32 {
    let quotient = x87_div(dividend as i64 as f64, divisor as i64 as f64);
    x87_quiet(f32::from_bits(x87_store32(quotient)))
}

// Typed from 00d60570
pub fn hk_stopwatch_get_tick_counter(e: &mut Engine) -> u64 {
    let clock = e.mem.u32(SYSTEM_CLOCK);
    e.vcall(clock, 0xc, &args![]).u64()
}
