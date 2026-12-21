use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 00528110
/// Walks tasks, invoking vtable slot `0x14` on tasks whose state is 5.
/// Exception registration and unwinding are compiler generated and omitted.
pub fn fn_00528110(e: &mut Engine, this: Ptr) {
    e.with_stack(16, |e, stack| {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0052_8c70,
            crate::cell_refs::lifecycle::exteriorcellloader_construct_2(e, crate::word_as(stack))
        );
        while !typed_call!(
            crate::lockfree::FAMILY,
            0x006e_bde0,
            crate::lockfree::map::iterator_at_end(e, crate::word_as(stack))
        )
        .into_ret()
        .bool()
        {
            e.with_stack(8, |e, item| {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0052_8cb0,
                    crate::forms::fallout_shared::store_counted(
                        e,
                        crate::word_as(item),
                        crate::word_as(0u32)
                    )
                );
                let removed = typed_call!(
                    crate::lockfree::FAMILY,
                    0x0090_6570,
                    crate::lockfree::map::iterate_lip_task_map(
                        e,
                        crate::word_as(this),
                        crate::word_as(stack),
                        crate::word_as(item.addr() + 4),
                        crate::word_as(item),
                        crate::word_as(1u32)
                    )
                )
                .into_ret()
                .bool();
                if removed {
                    let task = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
                    if typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0052_87e0,
                        crate::cell_refs::methods::exteriorcellloader_get_offset(
                            e,
                            crate::word_as(task)
                        )
                    )
                    .into_ret()
                    .bool()
                    {
                        // 0052819e-005281b4: the task is read again from the pointer.
                        let task = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
                        e.vcall(task, 0x14, &args![]);
                    }
                }
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_cbf0,
                    crate::cell_refs::queue::task_pointer_release(e, crate::word_as(item))
                );
            });
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0052_8800,
            crate::cell_refs::fields::exteriorcellloader_install_vtable(e, crate::word_as(stack))
        );
    });
}

// Typed from 005281f0
/// Tries to cancel every task and returns the number that refused cancellation.
/// Exception registration and unwinding are compiler generated and omitted.
pub fn exterior_cell_loader_try_cancel_tasks(e: &mut Engine, this: Ptr) -> i32 {
    let mut refused = 0;
    e.with_stack(16, |e, stack| {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0052_8c70,
            crate::cell_refs::lifecycle::exteriorcellloader_construct_2(e, crate::word_as(stack))
        );
        while !typed_call!(
            crate::lockfree::FAMILY,
            0x006e_bde0,
            crate::lockfree::map::iterator_at_end(e, crate::word_as(stack))
        )
        .into_ret()
        .bool()
        {
            e.with_stack(8, |e, item| {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0052_8cb0,
                    crate::forms::fallout_shared::store_counted(
                        e,
                        crate::word_as(item),
                        crate::word_as(0u32)
                    )
                );
                let removed = typed_call!(
                    crate::lockfree::FAMILY,
                    0x0090_6570,
                    crate::lockfree::map::iterate_lip_task_map(
                        e,
                        crate::word_as(this),
                        crate::word_as(stack),
                        crate::word_as(item.addr() + 4),
                        crate::word_as(item),
                        crate::word_as(1u32)
                    )
                )
                .into_ret()
                .bool();
                if removed {
                    let task = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
                    let manager = e.global::<u32>(0x0120_2d98);
                    if !typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0052_8870,
                        crate::cell_refs::exterior_loader::fn_00528870(
                            e,
                            crate::word_as(Ptr::<()>::new(manager)),
                            crate::word_as(Ptr::<()>::new(task)),
                            crate::word_as(0)
                        )
                    )
                    .into_ret()
                    .bool()
                    {
                        refused += 1;
                    }
                }
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_cbf0,
                    crate::cell_refs::queue::task_pointer_release(e, crate::word_as(item))
                );
            });
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0052_8800,
            crate::cell_refs::fields::exteriorcellloader_install_vtable(e, crate::word_as(stack))
        );
    });
    refused
}

// Typed from 00528870
/// Attempts to move a task into the cancelled state, runs its cancellation
/// callback on success, and waits while it is transitioning through state 3.
pub fn fn_00528870(e: &mut Engine, manager: Ptr, task: Ptr, context: u32) -> bool {
    loop {
        let state = e.mem.u32(task.addr() + 0x0c);
        match state {
            0 | 1 | 5 => {
                if !typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_9190,
                    crate::cell_refs::loader_members::task_change_state(
                        e,
                        crate::word_as(task),
                        crate::word_as(state),
                        crate::word_as(6u32)
                    )
                )
                .into_ret()
                .bool()
                {
                    continue;
                }
                if state == 1 {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0092_c870,
                        crate::cell_refs::queue::add_ref(e, crate::word_as(task))
                    );
                    typed_call!(
                        crate::lockfree::FAMILY,
                        0x0044_e050,
                        crate::lockfree::library::uncount_item(
                            e,
                            crate::word_as(manager),
                            crate::word_as(task)
                        )
                    );
                    e.vcall(task.addr(), 0x0c, &args![state, context]);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0044_dd60,
                        crate::forms::queued_maps::release_task(e, crate::word_as(task))
                    );
                } else {
                    e.vcall(task.addr(), 0x0c, &args![state, context]);
                }
                return true;
            }
            2 => {
                while e.mem.u32(task.addr() + 0x0c) == 3 {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0040_fca0,
                        crate::dispatch::forward::forward_sleep_import(e, crate::word_as(0u32))
                    );
                }
            }
            3 | 4 => return false,
            6.. => return true,
        }
    }
}

// Typed from 005289b0
/// Waits while a task is in the running or cancellation-transition state.
pub fn fn_005289b0(e: &mut Engine, _manager: Ptr, task: Ptr) {
    while matches!(e.mem.u32(task.addr() + 0x0c), 3 | 5) {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_fca0,
            crate::dispatch::forward::forward_sleep_import(e, crate::word_as(0u32))
        );
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0052_8110, fn_00528110(Ptr)),
        entry!(0x0052_81f0, exterior_cell_loader_try_cancel_tasks(Ptr) -> i32),
        entry!(0x0052_8870, fn_00528870(Ptr, Ptr, u32) -> bool),
        entry!(0x0052_89b0, fn_005289b0(Ptr, Ptr)),
    ]
}
