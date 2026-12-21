use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 00717e50
/// Answers `this + 4`. The engine map names this folded body
/// `BaseProcess::GetActorPackageThatIsRunning` (the PC `BaseProcess`
/// vtable has it in slot +0x278, where it answers the embedded
/// `CurrentPackage`); other units call it on other objects.
pub fn fn_00717e50(_e: &mut Engine, this: Ptr) -> u32 {
    this.addr().wrapping_add(4)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0071_7e50, fn_00717e50(Ptr) -> u32)]
}
