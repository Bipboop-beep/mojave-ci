use engine_core::{Engine, Ret};
pub(super) fn reference_calls(e: &mut Engine) {
    const LOCK: u32 = 0x00c9_0490;
    const INCREMENT: u32 = 0x00c9_0510;
    const DECREMENT: u32 = 0x00c9_05b0;
    reference_lock(e);
    for address in [LOCK, INCREMENT, DECREMENT] {
        e.register(address, |_, _| Ret::default());
    }
}

pub(super) fn reference_lock(e: &mut Engine) {
    const LOCK_RECORD: u32 = 0x0126_81d4;
    const TLS_INDEX: u32 = LOCK_RECORD + 4;
    const DEPTH: u32 = 0xc;
    const LOCK_BYTES: u32 = 0x30;
    const TLS_SET_VALUE: u32 = 0x00fd_f04c;
    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
    if !e.mem.is_mapped(LOCK_RECORD) {
        e.map(LOCK_RECORD, 8);
    }
    let lock = e.mem.alloc(LOCK_BYTES);
    e.mem.set_u32(LOCK_RECORD, lock);
    e.mem.set_u32(TLS_INDEX, 0);
    e.mem.set_u32(lock + DEPTH, 1);
    for address in [TLS_SET_VALUE, LEAVE_CRITICAL_SECTION] {
        e.register(address, |_, _| Ret::default());
    }
}

#[path = "cloning.rs"]
mod cloning;
pub(super) use cloning::{clone_receiver, copy_members};
