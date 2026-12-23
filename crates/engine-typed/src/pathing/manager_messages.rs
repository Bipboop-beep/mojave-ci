//! The path manager's small message and flag helpers: the task read lock's release, the cancellation
//! flag, the task-queue enqueue, the named message constructor, the task stop, and the owned
//! implementation's forwarders.

use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

// Callees.

/// The impl's reader/writer lock offset (the path tasks' read side).
const TASK_READ_LOCK: u32 = 0x0c2c;
/// The impl's task queue offset.
const TASK_QUEUE: u32 = 0x0c10;
/// The impl's cancel-paths flag offset.
const CANCEL_PATHS: u32 = 0x0c34;

// Typed from 006eb7b0
/// Releases a read hold on the reader/writer lock at +0x0c2c (`00aa62c0`, an
/// `InterlockedDecrement` of the reader count): the pair of each [`super::manager_state::try_read_lock`]
/// that succeeded.
pub fn read_unlock(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_62c0,
        crate::bs_core::lock_ops::fn_00aa62c0(e, crate::word_as(this.addr() + TASK_READ_LOCK))
    );
}

// Typed from 006eb7d0
/// The path cancellation flag byte (+0x0c34).
pub fn cancel_flag(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + CANCEL_PATHS)
}

// Typed from 006eb7f0
/// Enqueues a message on the task queue (vtable slot 4 of the queue at +0x0c10).
pub fn enqueue_message(e: &mut Engine, this: Ptr, message: u32) {
    e.vcall(this.addr() + TASK_QUEUE, 4, &args![message]);
}

// Typed from 006eb820
/// Constructs the named Pathing/BuildPath message (`0045d260` on +4) and clears the state word.
/// Returns `this`.
pub fn build_path_message_new(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x0045_d260,
        crate::bs_core::bsperformancetimer::bs_performance_timer_manager_register(
            e,
            crate::word_as(this.addr() + 4),
            crate::word_as(0x0103_a1bcu32),
            crate::word_as(0x0106_d624u32),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    );
    e.mem.set_u32(this.addr(), 0);
    this
}

// Typed from 006eb850
/// Stops the owned task with flag 1 when non-null.
pub fn stop_task(e: &mut Engine, this: Ptr) {
    let task = e.mem.u32(this.addr());
    if task != 0 {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_b890,
            crate::pathing::path_messages::delete_manager_impl(
                e,
                crate::word_as(task),
                crate::word_as(1u32)
            )
        );
    }
}
