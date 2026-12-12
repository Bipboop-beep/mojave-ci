use engine_core::{Engine, Ret};
pub(super) fn reference_calls(e: &mut Engine) {
    const LOCK: u32 = 0x00c9_0490;
    const UNLOCK: u32 = 0x00c9_04e0;
    const INCREMENT: u32 = 0x00c9_0510;
    const DECREMENT: u32 = 0x00c9_05b0;
    for address in [LOCK, UNLOCK, INCREMENT, DECREMENT] {
        e.register(address, |_, _| Ret::default());
    }
}

#[path = "cloning.rs"]
mod cloning;
pub(super) use cloning::{clone_receiver, copy_members};
