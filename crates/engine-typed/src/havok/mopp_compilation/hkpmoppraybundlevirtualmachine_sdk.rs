use crate::havok::mopp_compilation::hkpmoppraybundlevirtualmachine_bundle_walk::ld;
use engine_core::prelude::*;

use crate::havok::mopp_compilation::hkpmoppraybundlevirtualmachine_bundle_walk::st;

// Typed from 00dd4a50
pub fn copies_of_the_state_and_the_block(e: &mut Engine, dest: u32, source: u32) {
    let first = ld(e, source);
    st(e, dest, first);
    let word = e.mem.u32(source + 0x10);
    e.mem.set_u32(dest + 0x10, word);
    let scale = ld(e, source + 0x20);
    st(e, dest + 0x20, scale);
    let word = e.mem.u32(source + 0x30);
    e.mem.set_u32(dest + 0x30, word);
    let word = e.mem.u32(source + 0x34);
    e.mem.set_u32(dest + 0x34, word);
}
