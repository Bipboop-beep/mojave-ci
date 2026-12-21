//! `BSCore/run_00aa5fc0` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use engine_core::prelude::*;

// Typed from 00aa5fc0
/// Initialize both lock words to zero.
pub fn fn_00aa5fc0(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr() + 4, 0);
    this
}

/// Import slots of KERNEL32 `GetCurrentThreadId` (no words), `InterlockedCompareExchange`
/// (destination, exchange, comparand) and `Sleep` (one word); all stdcall.
const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
const INTERLOCKED_COMPARE_EXCHANGE: u32 = 0x00fd_f1bc;
const SLEEP: u32 = 0x00fd_f104;

// Typed from 00aa5ff0
/// Acquire the two-word lock for the calling thread.
pub fn fn_00aa5ff0(e: &mut Engine, this: Ptr) {
    let lock = this.addr();
    let thread = e.call(GET_CURRENT_THREAD_ID, &args![]).u32();
    if e.mem.u32(lock + 4) == thread {
        let count = e.mem.u32(lock);
        e.mem.set_u32(lock, count.wrapping_add(1));
        return;
    }
    let mut expected = e.mem.u32(lock) & 0x0fff_ffff;
    loop {
        let found = e
            .call(
                INTERLOCKED_COMPARE_EXCHANGE,
                &args![lock, expected.wrapping_add(1), expected],
            )
            .u32();
        if found == expected {
            return;
        }
        e.call(SLEEP, &args![0u32]);
        expected = e.mem.u32(lock) & 0x0fff_ffff;
    }
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_5ff0, fn_00aa5ff0(Ptr)),
        entry!(0x00aa_5fc0, fn_00aa5fc0(Ptr)-> Ptr),
    ]
}
