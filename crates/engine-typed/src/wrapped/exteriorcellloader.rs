use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 005282d0
/// Waits for each queued task and finishes those that loaded.
pub fn fn_005282d0(e: &mut Engine, this: Ptr) {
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
                e.mem.set_u32(item.addr() + 4, 0);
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
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0052_89b0,
                        crate::cell_refs::exterior_loader::fn_005289b0(
                            e,
                            crate::word_as(manager),
                            crate::word_as(task)
                        )
                    );
                    // The task is read from the pointer for each use.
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

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0052_82d0, fn_005282d0(Ptr))]
}
