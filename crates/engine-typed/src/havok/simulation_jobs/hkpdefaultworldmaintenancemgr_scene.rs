use engine_core::prelude::*;
const MINUS_ONE: u32 = 0x0101_2054;

const SLOT_TIME_MOVED: u32 = 0x38;

// Typed from 00d0b3e0
pub fn hkp_default_world_maintenance_mgr_reset_world_time(
    e: &mut Engine,
    this: Ptr,
    world: Ptr,
    step: Ptr,
) {
    let (world, step) = (world.addr(), step.addr());
    let step_start_bits = e.mem.u32(step);
    let step_end_bits = e.mem.u32(step + 4);
    let delta_bits = x87_store32(x87_sub(x87_load32(step_end_bits), x87_m32(step_start_bits)));
    let time_bits = x87_quiet_bits(e.mem.u32(this.addr() + 8));
    e.mem.set_u32(world + 0x1d0, time_bits);
    let raw_time_bits = e.mem.u32(this.addr() + 8);
    e.mem.set_u32(
        world + 0x1d4,
        x87_store32(x87_add(x87_load32(delta_bits), x87_m32(raw_time_bits))),
    );
    e.mem.set_u32(world + 0x1d8, delta_bits);
    e.mem.set_u32(
        world + 0x1dc,
        x87_store32(x87_div(1.0, x87_load32(delta_bits))),
    );
    let moved_bits = x87_store32(x87_sub(
        x87_load32(e.mem.u32(world + 0x1d0)),
        x87_m32(step_start_bits),
    ));
    let moved = f32::from_bits(moved_bits);
    let moved_wide = x87_load32(moved_bits);
    let simulation = e.mem.u32(world + 8);
    let sum = x87_add(moved_wide, x87_m32(e.mem.u32(simulation + 0x14)));
    e.mem.set_u32(simulation + 0x14, x87_store32(sum));
    let start_bits = x87_quiet_bits(e.mem.u32(world + 0x1d0));
    e.mem.set_u32(simulation + 0x18, start_bits);
    let minus_one: f32 = e.global(MINUS_ONE);
    if minus_one != e.mem.f32(simulation + 0x20) {
        let simulation = e.mem.u32(world + 8);
        let sum = x87_add(x87_load32(e.mem.u32(simulation + 0x20)), moved_wide);
        e.mem.set_u32(simulation + 0x20, x87_store32(sum));
    }
    let mut index = 0u32;
    while (e.mem.i32(world + 0x2c)) > index as i32 {
        let island = e.mem.u32(e.mem.u32(world + 0x28) + 4 * index);
        let mut entity_index = 0u32;
        while e.mem.i32(island + 0x4c) > entity_index as i32 {
            let entity = e.mem.u32(e.mem.u32(island + 0x48) + 4 * entity_index);
            let sum = x87_add(moved_wide, x87_m32(e.mem.u32(entity + 0x13c)));
            e.mem.set_u32(entity + 0x13c, x87_store32(sum));
            entity_index += 1;
        }
        let args_world_end = x87_quiet_bits(e.mem.u32(world + 0x1d4));
        let args_step_end = x87_quiet_bits(e.mem.u32(step + 4));
        let routine_word = e.mem.u32(world + 0x78);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_0ed0,
            crate::havok::world_utilities::hkpworldagentutil_sdk::hkp_world_agent_util_warp_time(
                e,
                crate::word_as(Ptr::<()>::new(island)),
                crate::word_as(f32::from_bits(args_step_end)),
                crate::word_as(f32::from_bits(args_world_end)),
                crate::word_as(routine_word)
            )
        );
        index += 1;
    }
    let simulation = e.mem.u32(world + 8);
    e.vcall(simulation, SLOT_TIME_MOVED, &args![moved]);
    let object = e.mem.u32(world + 0x78);
    for word in 0..4 {
        let value = e.mem.u32(world + 0x1d0 + 4 * word);
        e.mem.set_u32(step + 4 * word, value);
        e.mem.set_u32(object + 0x50 + 4 * word, value);
    }
}
