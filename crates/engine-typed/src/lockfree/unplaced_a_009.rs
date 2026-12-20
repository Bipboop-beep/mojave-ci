//! Lock-free map key helper converted from batch `unplaced-a-009`.

use engine_core::{entry, AbiFn, Engine, Ptr};

use super::layout::LockFreeMap;

// Typed from 00665f10
/// `LockFreeMap::CopyKeyDirect`: returns the pointer key unchanged.
pub fn copy_key_direct(_e: &mut Engine, _this: Ptr<LockFreeMap>, key: u32) -> u32 {
    key
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x0066_5f10,
        copy_key_direct(Ptr<LockFreeMap>, u32) -> u32
    )]
}
