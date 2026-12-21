use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};


// Typed from 004483a0
/// The loaded file the map at `this + 0x24` has for `name` (virtual
/// function 8), or 0. (The engine map names this `LoadedFile::IncRefCount`,
/// a folded name; the body is a map lookup.)
pub fn fn_004483a0(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    let map = e.mem.u32(this.addr() + 0x24);
    e.with_stack(4, |e, out| {
        if e.vcall(map, 8, &args![name, out]).bool() {
            e.mem.u32(out.addr())
        } else {
            0
        }
    })
}

// Typed from 004483e0
/// The same lookup as [`fn_004483a0`] in the map at `this + 4`.
pub fn fn_004483e0(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    let map = e.mem.u32(this.addr() + 4);
    e.with_stack(4, |e, out| {
        if e.vcall(map, 8, &args![name, out]).bool() {
            e.mem.u32(out.addr())
        } else {
            0
        }
    })
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0044_83a0, fn_004483a0(Ptr, u32) -> u32),
        entry!(0x0044_83e0, fn_004483e0(Ptr, u32) -> u32),
    ]
}
