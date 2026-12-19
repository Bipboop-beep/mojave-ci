use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const THREAD_COUNT: u32 = 0x130;

pub(in crate::havok) fn record(this: u32, index: u32) -> u32 {
    this.wrapping_add(RECORDS)
        .wrapping_add(index.wrapping_mul(RECORD_SIZE))
}

const RECORDS: u32 = 8;

const RECORD_SIZE: u32 = 0x30;

const PROCESSING: u32 = 0x13c;

// Typed from 00d2ce50
pub fn stop_last_thread_signals_waits_and_closes_it(e: &mut Engine, this: Ptr) -> u32 {
    let pool = this.addr();
    let count = e.mem.u32(pool + THREAD_COUNT).wrapping_sub(1);
    e.mem.set_u32(pool + THREAD_COUNT, count);
    let r = record(pool, count);
    e.mem.set_u8(r + 0x20, 1);
    typed_call!(
        FAMILY,
        0x00d0_4390,
        crate::havok::lifecycle::hk_semaphore_release(e, Ptr::new(r + 0x24), 1u32)
    );
    typed_call!(
        FAMILY,
        0x00d0_4380,
        crate::havok::lifecycle::hk_semaphore_acquire(e, Ptr::new(pool + 0x12c))
    );
    engine_core::typed_call!(crate::main_unit::FAMILY, 0x00d8_7920, crate::main_unit::misc_018::close_handle(e,r + 8); registers r + 8).u32()
}

// Typed from 00d2ce90
pub fn hk_cpu_job_thread_pool_wait_for_completion(e: &mut Engine, this: Ptr) {
    let pool = this.addr();
    if e.mem.u8(pool + PROCESSING) != 0 {
        if e.mem.i32(pool + THREAD_COUNT) > 0 {
            let mut waited = 0;
            loop {
                typed_call!(
                    FAMILY,
                    0x00d0_4380,
                    crate::havok::lifecycle::hk_semaphore_acquire(e, Ptr::new(pool + 0x12c))
                );
                waited += 1;
                if waited >= e.mem.i32(pool + THREAD_COUNT) {
                    break;
                }
            }
        }
        e.mem.set_u8(pool + PROCESSING, 0);
    }
}
