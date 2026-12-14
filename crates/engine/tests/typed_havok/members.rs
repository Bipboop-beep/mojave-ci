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

/// What bhkSerializable's GetViewerStrings (`00c878c0`) reads and calls before it appends its
/// class name: bhkRefObject's GetViewerStrings (`00c87de0`) and the class's RTTI word
/// (`01268134`). The name lookup and the string array's calls stay with the caller.
pub(super) fn viewer_strings_calls(e: &mut Engine) {
    const REF_OBJECT_GET_VIEWER_STRINGS: u32 = 0x00c8_7de0;
    const CLASS_RTTI: u32 = 0x0126_8134;
    const CLASS_NAME: u32 = 0x5151_0134;
    e.register(REF_OBJECT_GET_VIEWER_STRINGS, |_, _| Ret::default());
    if !e.mem.is_mapped(CLASS_RTTI) {
        e.map(CLASS_RTTI, 4);
    }
    e.mem.set_u32(CLASS_RTTI, CLASS_NAME);
}

#[path = "cloning.rs"]
mod cloning;
pub(super) use cloning::{clone_receiver, copy_members};
