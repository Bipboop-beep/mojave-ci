//! Package-specific actor state, dependent value invalidation and task thread teardown.
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

// Typed from 008c6ca0
/// Only five package kinds have per-actor data. Allocation failure skips construction.
pub fn create_package_data(e: &mut Engine, kind: u32) -> Ptr {
    let size = match kind {
        2 => 0x18u32,
        12 => 0x64,
        13 => 0x38,
        14 => 0x14,
        16 => 8,
        _ => return Ptr::NULL,
    };
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, size)
    );
    if block.is_null() {
        return Ptr::NULL;
    }
    match kind {
        2 => typed_call!(
            crate::ai::FAMILY,
            0x009f_0900,
            crate::ai::lifecycle::construct_8(e, block)
        ),
        12 => typed_call!(
            crate::ai::FAMILY,
            0x009f_3900,
            crate::ai::combat_groups::sand_box_actor_package_data_construct(e, block)
        ),
        13 => typed_call!(
            crate::ai::FAMILY,
            0x009f_29a0,
            crate::ai::lifecycle::patrol_actor_package_data_construct(e, block)
        ),
        14 => typed_call!(
            crate::ai::FAMILY,
            0x009f_27a0,
            crate::ai::lifecycle::guard_actor_package_data_construct(e, block)
        ),
        16 => typed_call!(
            crate::forms::FAMILY,
            0x0067_d8f0,
            crate::forms::methods::actor_package_data_construct(e, block)
        ),
        _ => unreachable!(),
    }
}

// Typed from 008c6f70
/// Mark the first byte of each valid eight-byte cache entry. Both the count
/// and the indices are signed in the original loop.
pub fn invalidate_dependents(e: &mut Engine, cache: Ptr, value: u32) {
    e.with_stack(4, |e, count| {
        e.mem.set_u32(count.addr(), 0);
        let list = typed_call!(
            crate::forms::FAMILY,
            0x0066_edc0,
            crate::forms::actorvalue::actor_value_get_dependent_actor_values(
                e,
                value,
                count.addr()
            )
        );
        let count = e.mem.i32(count.addr());
        if list == 0 || count <= 0 {
            return;
        }
        for i in 0..count.unsigned_abs() {
            let index = e.mem.u32(list.wrapping_add(i.wrapping_mul(4)));
            if index < 0x4d {
                e.mem.set_u8(cache.addr().wrapping_add(index * 8), 1);
            }
        }
    });
}

// Typed from 008c73a0
/// Signalling and waiting can each change the thread slot. Read it again
/// before each call, then close the twelve stage events and eight other events.
pub fn release_task_threads(e: &mut Engine, manager: Ptr) {
    for offset in [0, 4] {
        let slot = manager.addr() + offset;
        let thread = e.mem.u32(slot);
        if thread == 0 {
            continue;
        }
        typed_call!(
            crate::ai::FAMILY, 0x008c_74b0,
            crate::ai::process_tasks::ailineartaskthreadmanager_release(e, Ptr::new(thread)); inline
        );
        let thread = e.mem.u32(slot);
        typed_call!(
            crate::dispatch::FAMILY,
            0x008c_7490,
            crate::dispatch::forward::ailineartaskthreadmanager_forward_to_member_semaphore_wait(
                e,
                Ptr::new(thread)
            )
        );
        let thread = e.mem.u32(slot);
        if thread != 0 {
            e.vcall(thread, 0, &args![1u32]);
        }
        e.mem.set_u32(slot, 0);
    }
    for i in 0..20 {
        let handle = e.mem.u32(manager.addr() + 0x3c + 4 * i);
        e.call(0x00fd_f07c, &args![handle]);
    }
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x008c_6ca0, create_package_data(u32) -> Ptr),
        entry!(0x008c_6f70, invalidate_dependents(Ptr, u32)),
        entry!(0x008c_73a0, release_task_threads(Ptr)),
    ]
}
