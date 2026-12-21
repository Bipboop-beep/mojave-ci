use engine_core::prelude::*;
const SEARCH_LIMIT: u32 = 0x0105_6528;

const SEARCH_STEP: u32 = 0x0101_6408;

fn fistp(value: f32) -> i32 {
    engine_core::x87::fistp(f64::from(value))
}

// Typed from 00d571d0
pub fn the_search_stops_at_the_first_step_that_rounds_to_one(e: &mut Engine) -> f32 {
    let step: f64 = e.global(SEARCH_STEP);
    let limit: f32 = e.global(SEARCH_LIMIT);
    let mut value = 0.0f32;
    while fistp(value) == 0 {
        value = f32::from_bits(x87_store32(x87_add(x87_load32(value.to_bits()), step)));
        if limit.partial_cmp(&value) != Some(std::cmp::Ordering::Greater) {
            return 1.0;
        }
    }
    value
}
