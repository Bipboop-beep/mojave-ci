use crate::havok::caching_shape_phantom::profile_record;
use crate::havok::collision_builders::hkpbvagent_agent::profile_start_record;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn solver_state(e: &Engine, owner: Ptr) -> u32 {
    e.mem.u32(owner.addr())
}

const LABEL_JOB_END: u32 = 0x0107_6f38;

const LABEL_LT_INTEGRATE: u32 = 0x010c_c5c4;

const LABEL_ST_SOLVE: u32 = 0x010d_3ea4;

fn zero_blocks(e: &mut Engine, at: u32, blocks: u32) {
    for block in 0..blocks {
        for word in 0..4 {
            e.mem.set_u32(at.wrapping_add(16 * block + 4 * word), 0);
        }
    }
}

const LABEL_ST_SOLVER_EXPORT: u32 = 0x010d_3eb8;

// Typed from 00d94570
pub fn zeroes_the_block_only_without_a_selector(
    e: &mut Engine,
    owner: Ptr,
    second: u32,
    job: Ptr,
) -> u32 {
    profile_start_record(e, LABEL_LT_INTEGRATE, LABEL_ST_SOLVE);
    let job = job.addr();
    let block = e.mem.u32(job + 0x2c);
    let word_c = e.mem.u32(block + 0xc);
    let word_8 = e.mem.u32(block + 8);
    let data = e.mem.u32(block + 0x10);
    let state = solver_state(e, owner);
    let word_2f8 = e.mem.u32(state + 0x2f8);
    e.mem.set_u32(job + 0x24, word_2f8);
    if e.mem.u32(job + 0x20) == 0 {
        let blocks = e.mem.u32(block + 0x18).wrapping_add(0xf) >> 4;
        zero_blocks(e, data, blocks);
    }
    let flag = e.mem.u32(job + 0x28);
    let selector = e.mem.u32(job + 0x20);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_fb70,
        crate::havok::island_solver::solver::solve_by_steps(
            e,
            crate::word_as(state.wrapping_add(0x1e0)),
            crate::word_as(selector),
            crate::word_as(flag),
            crate::word_as(word_c),
            crate::word_as(word_8),
            crate::word_as(data)
        )
    );
    profile_record(e, LABEL_JOB_END);
    typed_call!(
        FAMILY,
        0x00d0_4e80,
        crate::havok::object_patches::get_next_job(e, Ptr::new(second), job, Ptr::new(job), 0u32)
    )
}

// Typed from 00d947e0
pub fn hk_cpu_solve_constraints_job(e: &mut Engine, owner: Ptr, second: u32, job: Ptr) -> u32 {
    profile_start_record(e, LABEL_LT_INTEGRATE, LABEL_ST_SOLVE);
    let job = job.addr();
    let base = e.mem.u32(job + 0x20);
    let by_the_steps = e.mem.u32(job + 0x28).wrapping_add(base);
    let constraints = e.mem.u32(job + 0x2c).wrapping_add(base);
    let zeroed = e.mem.u32(job + 0x30).wrapping_add(base);
    let blocks = e.mem.u32(job + 0x38).wrapping_mul(4).wrapping_add(0xf) >> 4;
    zero_blocks(e, zeroed, blocks);
    let state = solver_state(e, owner);
    typed_call!(
        FAMILY,
        0x00d8_d030,
        crate::havok::solver::solve_constraints(
            e,
            state.wrapping_add(0x1e0),
            constraints,
            by_the_steps,
            zeroed
        )
    );
    let set = e.mem.u32(job + 0x18);
    e.with_stack(0x44, |e, follow_up| {
        let at = follow_up.addr();
        let job_word = e.mem.u16(job + 0x10);
        e.mem.set_u16(at + 4, 0x40);
        e.mem.set_u16(at + 0x10, job_word);
        let word = e.mem.u32(job + 0x14);
        e.mem.set_u32(at + 0x14, word);
        let word = e.mem.u32(set + 0x78);
        e.mem.set_u32(at + 0x20, word);
        e.mem.set_u16(at + 6, 0xffff);
        let word = e.mem.u32(job + 0x1c);
        e.mem.set_u32(at + 0x1c, word);
        let word = e.mem.u32(set + 0x14);
        e.mem.set_u32(at + 0x30, word);
        e.mem.set_u16(at + 0x36, 0);
        e.mem.set_u8(at + 0x3c, 0);
        let word = e.mem.u16(set + 0x54);
        e.mem.set_u8(at, 0xb);
        e.mem.set_u8(at + 1, 0);
        e.mem.set_u8(at + 2, 2);
        e.mem.set_u32(at + 0x18, set);
        e.mem.set_u16(at + 0x34, word);
        typed_call!(
            FAMILY,
            0x00d0_4b50,
            crate::havok::operations::hk_job_queue_add_job(e, Ptr::new(second), Ptr::new(at), 0u32)
        );
    });
    profile_record(e, LABEL_ST_SOLVER_EXPORT);
    let words = [
        e.mem.u32(set + 0x30),
        e.mem.u32(set + 0x3c),
        e.mem.u32(set + 0x40),
    ];
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00df_0680,
        crate::dispatch::forward::hk_export_impulses_and_rhs(
            e,
            crate::word_as(state.wrapping_add(0x1e0)),
            crate::word_as(words[2]),
            crate::word_as(words[1]),
            crate::word_as(words[0])
        )
    );
    profile_record(e, LABEL_JOB_END);
    typed_call!(
        FAMILY,
        0x00d0_4e80,
        crate::havok::object_patches::get_next_job(e, Ptr::new(second), job, Ptr::new(job), 0u32)
    )
}
