use engine_core::prelude::*;
const SHARED: u32 = 0x128;

const THREAD_COUNT: u32 = 0x130;

pub(in crate::havok) fn create_thread(e: &mut Engine, this: u32, record: u32) -> u32 {
    let extra = e.mem.u32(this + 0x140);
    let stack_size = e.mem.u32(this + 0x144);
    typed_call!(
        crate::havok::FAMILY,
        0x00d8_7940,
        crate::havok::unplaced_b_g5::start_worker_thread(
            e,
            Ptr::new(record + 8),
            WORKER_THREAD_FUNCTION,
            record,
            Ptr::new(extra),
            stack_size
        )
    )
}

pub(in crate::havok) fn processor_count(e: &mut Engine) -> i32 {
    e.with_stack(0x24, |e, info| {
        e.call(API_GET_SYSTEM_INFO, &args![info]);
        e.mem.i32(info.addr() + 0x14)
    })
}

use crate::havok::command_and_memory_ops::hkcpujobthreadpool_dispatch::record;

const API_GET_SYSTEM_INFO: u32 = 0x00fd_f0f8;

const WORKER_THREAD_FUNCTION: u32 = 0x00d2_cfb0;

// Typed from 00d2d240
pub fn add_thread_sets_up_the_next_record_and_raises_the_count(e: &mut Engine, this: Ptr) -> u32 {
    let pool = this.addr();
    let count = e.mem.u32(pool + THREAD_COUNT);
    let r = record(pool, count);
    e.mem.set_u32(r, pool + SHARED);
    e.mem.set_u32(r + 0x28, 0);
    e.mem.set_u32(r + 0x2c, 0);
    e.mem.set_u8(r + 0x20, 0);
    e.mem.set_u8(r + 0x21, 0);
    e.mem.set_u32(r + 0x18, count.wrapping_add(1));
    let processors = processor_count(e);
    // A processor count of 0 divides by zero (#DE) in the exe.
    let ideal = (e.mem.i32(r + 0x18) % processors) as u32;
    e.mem.set_u32(r + 0x1c, ideal);
    let created = create_thread(e, pool, r);
    let count = e.mem.u32(pool + THREAD_COUNT);
    e.mem.set_u32(pool + THREAD_COUNT, count.wrapping_add(1));
    created
}
