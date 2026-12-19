use engine_core::prelude::*;
// Typed from 00e31650
pub fn fills_the_ramp_between_start_and_end(
    e: &mut Engine,
    count: i32,
    array: u32,
    start: f32,
    end: f32,
) {
    let data = e.mem.u32(array);
    let start = x87_quiet(start);
    let end = x87_quiet(end);
    e.mem.set_f32(data, start);
    e.mem
        .set_f32(data.wrapping_add((count as u32).wrapping_mul(4)), end);
    let divisor = f64::from(count as f32);
    let difference = f64::from(end) - f64::from(start);
    for k in 1..count {
        let value =
            crate::native::to_float((f64::from(k) / divisor) * difference + f64::from(start));
        e.mem
            .set_f32(data.wrapping_add((k as u32).wrapping_mul(4)), value);
    }
}
