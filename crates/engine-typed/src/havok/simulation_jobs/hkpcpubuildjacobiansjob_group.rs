use crate::havok::caching_shape_phantom::profile_record;
use crate::havok::collision_builders::hkpbvagent_agent::profile_start_record;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const EPSILON: u32 = 0x010c_9300;

const LABEL_ST_BUILD_JACOBIANS: u32 = 0x010d_3ec8;

const LABEL_JOB_END: u32 = 0x0107_6f38;

const LABEL_LT_INTEGRATE: u32 = 0x010c_c5c4;

// Typed from 00d94a80
pub fn hk_cpu_build_jacobians_job(e: &mut Engine, owner: Ptr, second: u32, job: Ptr) -> u32 {
    profile_start_record(e, LABEL_LT_INTEGRATE, LABEL_ST_BUILD_JACOBIANS);
    let owner = owner.addr();
    let job = job.addr();
    let block = e.mem.u32(job + 0x20);
    e.with_stack(0x90, |e, frame| {
        let input = frame.addr();
        let cursor_cell = input + 0x80;
        let flag_cell = input + 0x84;
        for word in 0..0x20 {
            let value = e.mem.u32(owner + 0x10 + 4 * word);
            e.mem.set_u32(input + 4 * word, value);
        }
        let limit = e.mem.u32(block + 0x10);
        let count = e.mem.i32(block + 0x14);
        let base = e.mem.u32(block + 8);
        let cursor = e.mem.u32(block + 0xc);
        let mut record = block.wrapping_add(0x18);
        let marker = e.mem.u8(job + 0x28) != 0 && e.mem.u32(block) != 0;
        e.mem.set_u32(cursor_cell, cursor);
        for _ in 0..count.max(0) {
            let first = u32::from(e.mem.u16(record + 0x18));
            let second_index = u32::from(e.mem.u16(record + 0x1a));
            let word = e.mem.u32(record + 0xc);
            e.mem.set_u32(input + 0x38, word);
            let word = e.mem.u32(record + 0x10);
            e.mem.set_u32(input + 0x3c, word);
            e.mem.set_u32(input + 0x30, (first << 7).wrapping_add(base));
            e.mem
                .set_u32(input + 0x34, (second_index << 7).wrapping_add(base));
            e.mem.set_u32(input + 0x6c, first);
            e.mem.set_u32(input + 0x70, second_index);
            let word = e.mem.u32(record + 4);
            e.mem.set_u32(input + 0x60, word);
            let word = e.mem.u32(record + 8);
            e.mem.set_u32(input + 0x64, word);
            e.mem.set_u32(input + 0x74, word);
            let value = u32::from(e.mem.u16(record + 0x14));
            let atoms = e.mem.u32(record);
            record = record.wrapping_add(0x1c);
            if e.mem.u16(atoms) == 0x16 {
                e.mem.set_u8(flag_cell, 1);
                let flag = e.mem.u32(flag_cell);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_2190, crate::havok::simple_contacts::hkpsimplecontactconstraintinfo_link::hk_simple_contact_constraint_data_build_jacobian(e,crate::word_as(Ptr::<()>::new(atoms)),crate::word_as(Ptr::<()>::new(input)),crate::word_as(flag.to_le_bytes()[0]),crate::word_as(Ptr::<()>::new(cursor_cell))));
            } else {
                typed_call!(FAMILY,0x00d6_f460, crate::havok::collision_builders::hkpbuildjacobianfromatoms_link::hk_solver_build_jacobian_from_atoms_not_contact(e, Ptr::new(atoms), value, Ptr::new(input), Ptr::new(cursor_cell)));
            }
        }
        let cursor = e.mem.u32(cursor_cell);
        if marker {
            let gap = (limit as i32).wrapping_sub(cursor as i32);
            if gap > 0 {
                let old = x87_quiet(e.mem.f32(cursor));
                e.mem.set_u32(cursor + 4, gap as u32);
                let epsilon: f64 = e.global(EPSILON);
                e.mem.set_f32(cursor, crate::native::to_float(f64::from(old) + epsilon));
                e.mem.set_u8(cursor, 2);
            }
        } else {
            e.mem.set_u32(cursor, 0);
        }
    });
    profile_record(e, LABEL_JOB_END);
    typed_call!(
        FAMILY,
        0x00d0_4e80,
        crate::havok::object_patches::get_next_job(e, Ptr::new(second), job, Ptr::new(job), 0u32)
    )
}
