use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Import slots.
/// `XInputGetState`.
const XINPUT_GET_STATE_SLOT: u32 = 0x00fd_f394;

// Typed from 009f996e
/// Import thunk for the slot `00fdf394` (the import is
/// `XInputGetState`): stdcall, the two words (the caller at 00a2304c pushes
/// a user index and the address of a state block) go unchanged to the import
/// and its result comes back.
pub fn fn_009f996e(e: &mut Engine, user_index: u32, state: Ptr) -> u32 {
    e.call(XINPUT_GET_STATE_SLOT, &args![user_index, state])
        .u32()
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x009f_996e, fn_009f996e(u32, Ptr) -> u32)]
}
