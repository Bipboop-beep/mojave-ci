use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

fn make_step_info(start: f32, end: f32) -> [u32; 4] {
    let start = x87_quiet(start);
    let end = x87_quiet(end);
    let delta = crate::native::to_float(f64::from(end) - f64::from(start));
    let inverse = if delta == 0.0 {
        0.0
    } else {
        crate::native::to_float(1.0f64 / f64::from(delta))
    };
    [
        start.to_bits(),
        end.to_bits(),
        delta.to_bits(),
        inverse.to_bits(),
    ]
}

fn release_world_lock(e: &mut Engine, world: u32) {
    let count = e.mem.u32(world + 0x94).wrapping_sub(1);
    e.mem.set_u32(world + 0x94, count);
    if count != 0 || e.mem.u8(world + 0x9c) != 0 {
        return;
    }
    if e.mem.u32(world + 0x8c) != 0 {
        typed_call!(
            FAMILY,
            0x00c9_1120,
            crate::havok::hkpworld_c::flush_pending_operations(e, Ptr::new(world))
        );
    }
    if e.mem.u32(world + 0xa4) == 1 && e.mem.u32(world + 0x90) != 0 {
        typed_call!(
            FAMILY,
            0x00c9_1140,
            crate::havok::hkpworld_c::flush_body_operations(e, Ptr::new(world))
        );
    }
}

fn store_step_info(e: &mut Engine, at: u32, info: [u32; 4]) {
    for (index, word) in info.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(index).expect("index fits in a game word"),
            word,
        );
    }
}

// Typed from 00cfa470
pub fn hkp_simulation_reintegrate_and_recollide_entities(
    e: &mut Engine,
    this: Ptr,
    entities: u32,
    count: i32,
    world: u32,
    flags: u32,
) {
    e.mem
        .set_u32(world + 0x94, e.mem.u32(world + 0x94).wrapping_add(1));
    let start = typed_call!(
        FAMILY,
        0x00c9_1020,
        crate::havok::hkpworld_a::current_time(e, Ptr::new(world))
    );
    let end = typed_call!(
        FAMILY,
        0x00c9_1030,
        crate::havok::hkpworld_a::current_psi_time(e, Ptr::new(world))
    );
    let info = make_step_info(start, end);
    let collision_input = e.mem.u32(world + 0x78);
    store_step_info(e, collision_input + 0x50, info);
    let integrate = flags & 1 != 0;
    if integrate {
        for index in 0..count.max(0) as u32 {
            let entity = e.mem.u32(entities + 4 * index);
            if e.mem.u8(entity + 0xe8) != 5 {
                let time = typed_call!(
                    FAMILY,
                    0x00c9_1020,
                    crate::havok::hkpworld_a::current_time(e, Ptr::new(world))
                );
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_1b10, crate::havok::strings_and_transforms::hkswepttransformutil_link::hk_swept_transform_util_back_step_motion_state(e,crate::word_as(time),crate::word_as(entity + 0xf0)));
            }
        }
        e.with_stack(0x10, |e, step| {
            store_step_info(e, step.addr(), info);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d2_8680,
                crate::havok::contact_storage::hkprigidmotionutil_scene::hk_rigid_motion_util_step(
                    e,
                    crate::word_as(step),
                    crate::word_as(entities),
                    crate::word_as(count),
                    crate::word_as(0xe0u32)
                )
            );
        });
        let collision_input = e.mem.u32(world + 0x78);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d1_a330, crate::havok::simulation_jobs::hkpentityaabbutil_group::hkp_entity_aabb_util_entity_batch_recalc_aabb(e,crate::word_as(collision_input),crate::word_as(entities),crate::word_as(count)));
    }
    if flags & 2 != 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_9c60, crate::havok::simple_contacts::hkpsimulation_simulation_steps::hkp_simulation_collide_entities_broad_phase_discrete(e,crate::word_as(entities),crate::word_as(count),crate::word_as(world)));
    }
    if flags & 4 != 0 {
        let collision_input = e.mem.u32(world + 0x78);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00cf_a400,
            crate::dispatch::forward::hkpsimulation_forward(
                e,
                crate::word_as(this),
                crate::word_as(entities),
                crate::word_as(count),
                crate::word_as(collision_input),
                crate::word_as(0)
            )
        );
    } else if integrate {
        e.vcall(this.addr(), 0x20, &args![entities, count, world, 2u32]);
    }
    release_world_lock(e, world);
}

// Typed from 00cfa5f0
pub fn hkp_simulation_collide_entities_discrete(
    e: &mut Engine,
    this: Ptr,
    entities: u32,
    count: i32,
    world: u32,
    step_info: Ptr,
    word: u32,
) {
    let collision_input = e.mem.u32(world + 0x78);
    e.with_stack(0x80, |e, local| {
        let copy = local.addr();
        for index in 0..0x14u32 {
            let value = e.mem.u32(collision_input + 4 * index);
            e.mem.set_u32(copy + 4 * index, value);
        }
        e.mem.set_u32(copy + 0x64, 0);
        typed_call!(FAMILY,0x00cf_a7d0, crate::havok::constraint_context::initialize_offset(e, local, Ptr::new(collision_input)));
        for index in 0..4u32 {
            let value = e.mem.u32(step_info.addr() + 4 * index);
            e.mem.set_u32(copy + 0x50 + 4 * index, value);
        }
        e.mem
            .set_u32(world + 0x94, e.mem.u32(world + 0x94).wrapping_add(1));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_9c60, crate::havok::simple_contacts::hkpsimulation_simulation_steps::hkp_simulation_collide_entities_broad_phase_discrete(e,crate::word_as(entities),crate::word_as(count),crate::word_as(world)));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00cf_a400, crate::dispatch::forward::hkpsimulation_forward(e,crate::word_as(this),crate::word_as(entities),crate::word_as(count),crate::word_as(copy),crate::word_as(word)));
        release_world_lock(e, world);
        let block = e.mem.u32(copy + 0x64);
        if block != 0 {
            let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            e.vcall(allocator, 8, &args![block, 0x200u32]);
        }
    });
}
