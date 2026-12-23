use engine_core::prelude::*;
const ADD_RAY_HIT_HOOK: u32 = 0x0126_ec04;

// Typed from 00df8990
pub fn hkp_fixed_buffer_ray_hit_collector_add_ray_hit(
    e: &mut Engine,
    this: u32,
    first: u32,
    second: u32,
) -> u32 {
    let target: u32 = e.global(ADD_RAY_HIT_HOOK);
    e.call(target, &args![first, second, this]).u32()
}
