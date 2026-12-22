use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};
/// The task manager (`01202d98`).
const TASK_MANAGER: u32 = 0x0120_2d98;
/// The object of `TES::GetCellPriority` (`011dea10`).
const TES_GLOBAL: u32 = 0x011d_ea10;

// Typed from 00446b50
/// Gives each queued reference its cell's priority again, the highest to one in `cell` whose 3D is critical.
pub fn fn_00446b50(e: &mut Engine, this: Ptr, cell: Ptr) {
    e.with_stack(0x10, |e, iterator| {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_cc10,
            crate::cell_refs::components::modelloader_construct_4(e, crate::word_as(iterator))
        );
        while !typed_call!(
            crate::lockfree::FAMILY,
            0x006e_bde0,
            crate::lockfree::map::iterator_at_end(e, crate::word_as(iterator))
        )
        .into_ret()
        .bool()
        {
            e.with_stack(8, |e, slots| {
                let key = slots;
                let value = slots.byte_add(4);
                e.mem.set_u32(key.addr(), 0);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0052_8cb0,
                    crate::forms::fallout_shared::store_counted(
                        e,
                        crate::word_as(value),
                        crate::word_as(0u32)
                    )
                );
                let map = e.mem.u32(this.addr() + 8);
                let more = typed_call!(
                    crate::lockfree::FAMILY,
                    0x0090_6570,
                    crate::lockfree::map::iterate_lip_task_map(
                        e,
                        crate::word_as(map),
                        crate::word_as(iterator),
                        crate::word_as(key),
                        crate::word_as(value),
                        crate::word_as(1u32)
                    )
                )
                .into_ret()
                .bool();
                if more {
                    let reference = e.mem.u32(key.addr());
                    let entry_cell = typed_call!(
                        crate::ai_queries::FAMILY,
                        0x008d_6f30,
                        crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
                    )
                    .into_ret()
                    .u32();
                    if entry_cell != 0 {
                        let task =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, value));
                        let current = typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0043_cc60,
                            crate::cell_refs::model_requests::task_priority_byte(
                                e,
                                crate::word_as(task)
                            )
                        )
                        .into_ret()
                        .u32();
                        let critical = entry_cell == cell.addr() && {
                            let reference = e.mem.u32(key.addr());
                            typed_call!(
                                crate::cell_refs::FAMILY,
                                0x0057_2350,
                                crate::cell_refs::queue::is_3d_critical(
                                    e,
                                    crate::word_as(reference)
                                )
                            )
                            .into_ret()
                            .bool()
                        };
                        let wanted = if critical {
                            0
                        } else {
                            let tes = e.global::<u32>(TES_GLOBAL);
                            typed_call!(
                                crate::cell_refs::FAMILY,
                                0x0045_8be0,
                                crate::cell_refs::tes_p2::tes_get_cell_priority(
                                    e,
                                    crate::word_as(tes),
                                    crate::word_as(entry_cell),
                                    crate::word_as(0u32)
                                )
                            )
                            .into_ret()
                            .u32()
                        };
                        if current != wanted {
                            let task =
                                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, value));
                            e.vcall(task, 0x1c, &args![wanted]);
                        }
                    }
                }
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_cbf0,
                    crate::cell_refs::queue::task_pointer_release(e, crate::word_as(value))
                );
            });
        }
        typed_call!(
            crate::lockfree::FAMILY,
            0x0044_99c0,
            crate::lockfree::instances::reference_iterator_drop(e, crate::word_as(iterator))
        );
    });
}
/// The two timeouts (`0101712c`: 5.0, `01017130`: 100000.0) `00448cc0`
/// picks between.
const SHORT_TIMEOUT: u32 = 0x0101_712c;
const LONG_TIMEOUT: u32 = 0x0101_7130;

// Typed from 00448cc0
/// Finishes queued models until none is left or the time is up. True when none is left.
pub fn fn_00448cc0(e: &mut Engine, this: Ptr) -> bool {
    // The hitch log's timer (main only; no effect on the game).
    let _timed = engine_core::hitch::Timed::main(engine_core::hitch::Count::LoaderWalkNs);
    e.with_stack(0x10, |e, timer| {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_8e00,
            crate::cell_refs::loader_members::timer_new(e, crate::word_as(timer))
        );
        let manager = e.global::<u32>(TASK_MANAGER);
        let seconds = if typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_8de0,
            crate::cell_refs::loader_members::not_in_play(e, crate::word_as(manager))
        )
        .into_ret()
        .bool()
        {
            e.global::<f32>(LONG_TIMEOUT)
        } else {
            e.global::<f32>(SHORT_TIMEOUT)
        };
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_8e30,
            crate::cell_refs::loader_members::timer_reset(
                e,
                crate::word_as(timer),
                crate::word_as(seconds)
            )
        );
        e.with_stack(0x10, |e, iterator| {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_cc10,
                crate::cell_refs::components::modelloader_construct_4(e, crate::word_as(iterator))
            );
            while !typed_call!(
                crate::lockfree::FAMILY,
                0x006e_bde0,
                crate::lockfree::map::iterator_at_end(e, crate::word_as(iterator))
            )
            .into_ret()
            .bool()
                && !typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_8e70,
                    crate::cell_refs::loader_members::timer_expired(e, crate::word_as(timer))
                )
                .into_ret()
                .bool()
            {
                e.with_stack(4, |e, key| {
                    e.with_stack(4, |e, task| {
                        e.mem.set_u32(key.addr(), 0);
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0052_8cb0,
                            crate::forms::fallout_shared::store_counted(
                                e,
                                crate::word_as(task),
                                crate::word_as(0u32)
                            )
                        );
                        let map = e.mem.u32(this.addr() + 0xc);
                        if typed_call!(
                            crate::lockfree::FAMILY,
                            0x0044_b8d0,
                            crate::lockfree::map::iterate(
                                e,
                                crate::word_as(map),
                                crate::word_as(iterator),
                                crate::word_as(key),
                                crate::word_as(task),
                                crate::word_as(1u32)
                            )
                        )
                        .into_ret()
                        .bool()
                        {
                            let queued =
                                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, task));
                            e.vcall(queued, 0x20, &args![]);
                        }
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0044_cbf0,
                            crate::cell_refs::queue::task_pointer_release(e, crate::word_as(task))
                        );
                    });
                });
            }
            let done = typed_call!(
                crate::lockfree::FAMILY,
                0x006e_bde0,
                crate::lockfree::map::iterator_at_end(e, crate::word_as(iterator))
            )
            .into_ret()
            .bool();
            typed_call!(
                crate::lockfree::FAMILY,
                0x0044_99c0,
                crate::lockfree::instances::reference_iterator_drop(e, crate::word_as(iterator))
            );
            done
        })
    })
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0044_6b50, fn_00446b50(Ptr, Ptr)),
        entry!(0x0044_8cc0, fn_00448cc0(Ptr) -> bool),
    ]
}
