use crate::havok::caching_shape_phantom::profile_record;
use crate::havok::collision_builders::hkpbvagent_agent::profile_start_record;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LABEL_ST_INTEGRATE_MOTIONS: u32 = 0x010d_3e84;

const LABEL_JOB_END: u32 = 0x0107_6f38;

const LABEL_LT_INTEGRATE: u32 = 0x010c_c5c4;

// Typed from 00d943d0
pub fn hk_cpu_integrate_motion_job(e: &mut Engine, owner: Ptr, second: u32, job: Ptr) -> u32 {
    profile_start_record(e, LABEL_LT_INTEGRATE, LABEL_ST_INTEGRATE_MOTIONS);
    let owner = owner.addr();
    let job = job.addr();
    let count = u32::from(e.mem.u16(job + 0x34));
    let index = u32::from(e.mem.u16(job + 0x36));
    let set = e.mem.u32(job + 0x18);
    let accumulators = (index + 1)
        .wrapping_shl(7)
        .wrapping_add(e.mem.u32(set + 0x30));
    let motions = e.mem.u32(set + 0x50).wrapping_add(index.wrapping_mul(4));
    let state = e.mem.u32(owner);
    let result = if e.mem.u8(job + 0x3c) != 0 {
        typed_call!(
            FAMILY,
            0x00d2_8a30,
            crate::havok::motion::apply_forces_and_step(
                e,
                Ptr::new(state.wrapping_add(0x1e0)),
                Ptr::new(state.wrapping_add(0x1d0)),
                Ptr::new(state.wrapping_add(0x200)),
                Ptr::new(motions),
                count as i32,
                0xe0u32
            )
        )
    } else {
        typed_call!(
            FAMILY,
            0x00d2_9bf0,
            crate::havok::motion::apply_accumulators(
                e,
                Ptr::new(state.wrapping_add(0x1e0)),
                Ptr::new(state.wrapping_add(0x1d0)),
                Ptr::new(accumulators),
                Ptr::new(motions),
                count as i32,
                0xe0u32
            )
        )
    };
    e.mem.set_u32(job + 0x38, result as u32);
    let world = e.mem.u32(e.mem.u32(owner) + 0x78);
    typed_call!(
        FAMILY,
        0x00d1_a330,
        crate::havok::simulation_jobs::hkpentityaabbutil_group::hkp_entity_aabb_util_entity_batch_recalc_aabb(
            e,
            Ptr::new(world),
            Ptr::new(motions),
            count as i32
        )
    );
    profile_record(e, LABEL_JOB_END);
    typed_call!(
        FAMILY,
        0x00d0_4e80,
        crate::havok::object_patches::get_next_job(e, Ptr::new(second), job, Ptr::new(job), 0u32)
    )
}
