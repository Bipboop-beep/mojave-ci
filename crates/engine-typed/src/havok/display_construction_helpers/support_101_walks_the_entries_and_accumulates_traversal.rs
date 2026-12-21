use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00df6850
pub fn walks_the_entries_and_accumulates(e: &mut Engine, owner: u32, job: u32) -> u32 {
    crate::havok::hkpworld_k::profile_record(e, 0x010d_b904);
    let count = e.mem.i32(job + 0x30);
    let mut entry = e.mem.u32(job + 0x2c);
    if count > 0 {
        e.with_stack(4, |e, cell| {
            let cell = cell.addr();
            for _ in 0..count {
                let kept = e.mem.u32(entry + 0x24);
                let mut budget = e.mem.u32(entry + 0x20);
                e.mem.set_u32(entry + 0x28, 0);
                e.mem.set_u32(cell, kept);
                let first = e.mem.u32(job + 0x20);
                if first != 0 {
                    let used = typed_call!(FAMILY,0x00d1_d540, crate::havok::operations::hkaabbtreequeryutils_query_4(e, Ptr::new(first), Ptr::new(entry), Ptr::new(cell), budget as i32));
                    let total = e.mem.u32(entry + 0x28).wrapping_add(used);
                    e.mem.set_u32(entry + 0x28, total);
                    budget = budget.wrapping_sub(used);
                }
                let second = e.mem.u32(job + 0x24);
                if second != 0 {
                    let used = typed_call!(FAMILY,0x00d1_d4d0, crate::havok::operations::hkaabbtreequeryutils_query_2(e, Ptr::new(second), Ptr::new(entry), Ptr::new(cell), budget as i32));
                    let total = e.mem.u32(entry + 0x28).wrapping_add(used);
                    e.mem.set_u32(entry + 0x28, total);
                    budget = budget.wrapping_sub(used);
                }
                let third = e.mem.u32(job + 0x28);
                if third != 0 {
                    let used = engine_core::typed_call!(crate::havok::FAMILY, 0x00d1_b930, crate::havok::pair_sorting_helpers::support_92_sorts_the_pairs_by_unsigned_first_word_link::queries_into_the_cursor(e,crate::word_as(third),crate::word_as(entry),crate::word_as(cell),crate::word_as(budget)); registers third, entry, cell, budget).u32();
                    let total = e.mem.u32(entry + 0x28).wrapping_add(used);
                    e.mem.set_u32(entry + 0x28, total);
                }
                entry = entry.wrapping_add(0x30);
            }
        });
    }
    crate::havok::hkpworld_k::profile_record(e, 0x010c_41f8);
    typed_call!(
        FAMILY,
        0x00d0_4e80,
        crate::havok::object_patches::get_next_job(e, Ptr::new(owner), job, Ptr::new(job), 0u32)
    )
}

// Typed from 00df6950
pub fn calls_the_helper_for_each_pointer_of_each_entry(
    e: &mut Engine,
    owner: u32,
    job: u32,
) -> u32 {
    crate::havok::hkpworld_k::profile_record(e, 0x010d_b918);
    let count = e.mem.i32(job + 0x28);
    let mut entry = e.mem.u32(job + 0x24);
    if count > 0 {
        e.with_stack(4, |e, cell| {
            let cell = cell.addr();
            for _ in 0..count {
                let kept = e.mem.u32(entry + 0x24);
                let mut budget = e.mem.u32(entry + 0x20);
                e.mem.set_u32(entry + 0x28, 0);
                e.mem.set_u32(cell, kept);
                if e.mem.i32(job + 0x2c) > 0 {
                    let mut index = 0u32;
                    loop {
                        let pointer = e.mem.u32(job + 0x30 + 4 * index);
                        if pointer != 0 {
                            let used = engine_core::typed_call!(crate::havok::FAMILY, 0x00d1_b930, crate::havok::pair_sorting_helpers::support_92_sorts_the_pairs_by_unsigned_first_word_link::queries_into_the_cursor(e,crate::word_as(pointer),crate::word_as(entry),crate::word_as(cell),crate::word_as(budget)); registers pointer, entry, cell, budget).u32();
                            let total = e.mem.u32(entry + 0x28).wrapping_add(used);
                            e.mem.set_u32(entry + 0x28, total);
                            budget = budget.wrapping_sub(used);
                        }
                        index += 1;
                        if (index as i32) >= e.mem.i32(job + 0x2c) {
                            break;
                        }
                    }
                }
                entry = entry.wrapping_add(0x30);
            }
        });
    }
    crate::havok::hkpworld_k::profile_record(e, 0x010c_41f8);
    typed_call!(
        FAMILY,
        0x00d0_4e80,
        crate::havok::object_patches::get_next_job(e, Ptr::new(owner), job, Ptr::new(job), 0u32)
    )
}
