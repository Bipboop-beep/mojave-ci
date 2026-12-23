use crate::havok::caching_shape_phantom::profile_record;
use crate::havok::collision_builders::hkpbvagent_agent::profile_start_record;
use crate::havok::collision_utilities::hkpcollectioncollectionagent3_collection_pairs::profile_number as profile_value_record;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LABEL_LT_NARROW_PHASE: u32 = 0x010d_3de4;

const LABEL_MINUM_CMDS: u32 = 0x010d_3dc8;

const LABEL_ST_POST_COLLIDE: u32 = 0x010d_3dd4;

const LABEL_JOB_END: u32 = 0x0107_6f38;

// Typed from 00d931a0
pub fn hk_cpu_post_collide_job(e: &mut Engine, owner: Ptr, second: u32, job: Ptr) -> u32 {
    profile_start_record(e, LABEL_LT_NARROW_PHASE, LABEL_ST_POST_COLLIDE);
    let owner = owner.addr();
    let job = job.addr();
    let world = e.mem.u32(job + 0x14);
    let lock_object = e.mem.u32(owner);
    typed_call!(
        FAMILY,
        0x00c9_11d0,
        crate::havok::hkpworld_b::lock_island_for_constraint_update(
            e,
            Ptr::new(lock_object),
            world
        )
    );
    let count = e.mem.i32(e.mem.u32(job + 0x20));
    let mut index = 0i32;
    while index < count {
        let table = e.mem.u32(job + 0x20);
        let block = e.mem.u32(table.wrapping_add(0xc).wrapping_add(
            (i32::from(i16::from_le_bytes(
                (index).to_le_bytes()[..2].try_into().unwrap(),
            )) * 4) as u32,
        ));
        let widest = e.mem.i32(world + 8).max(e.mem.i32(block));
        e.mem.set_u32(world + 8, widest as u32);
        for (offset, word) in [(0xc, 4), (0x10, 8), (0x14, 0xc)] {
            let total = e
                .mem
                .u32(world + offset)
                .wrapping_add(e.mem.u32(block + word));
            e.mem.set_u32(world + offset, total);
        }
        let size = e.mem.u32(block + 0x14);
        if size != 0 {
            profile_value_record(e, LABEL_MINUM_CMDS, (size >> 4) as i32);
            let commands = block
                .wrapping_add(0x10)
                .wrapping_add(e.mem.u32(block + 0x10));
            let lock_object = e.mem.u32(owner);
            typed_call!(
                FAMILY,
                0x00df_25f0,
                crate::havok::allocator_tables::invoke_apply_record(
                    e,
                    lock_object,
                    Ptr::new(commands),
                    size
                )
            );
        }
        index += 1;
    }
    let table = e.mem.u32(job + 0x20);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_65b0, crate::havok::counted_block_helpers::support_97_the_counted_block_frees_each_pointer_and_then_itself_sdk::the_counted_block_frees_each_pointer_and_then_itself(e,crate::word_as(Ptr::<()>::new(table))));
    let lock_object = e.mem.u32(owner);
    typed_call!(
        FAMILY,
        0x00c9_1210,
        crate::havok::hkpworld_b::unlock_island_for_constraint_update(
            e,
            Ptr::new(lock_object),
            world
        )
    );
    profile_record(e, LABEL_JOB_END);
    if second != 0 {
        typed_call!(
            FAMILY,
            0x00d0_4e80,
            crate::havok::object_patches::get_next_job(
                e,
                Ptr::new(second),
                job,
                Ptr::new(job),
                0u32
            )
        )
    } else {
        2
    }
}
