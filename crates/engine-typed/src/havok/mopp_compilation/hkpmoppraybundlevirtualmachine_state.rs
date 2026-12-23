use crate::havok::mopp_compilation::hkpmoppraybundlevirtualmachine_bundle_walk::ld;
use engine_core::prelude::*;

use crate::havok::mopp_compilation::hkpmoppraybundlevirtualmachine_bundle_walk::st;

// Typed from 00dd4a90
pub fn copies_of_the_state_and_the_block(e: &mut Engine, dest: u32, source: u32) {
    for vector in 0..6 {
        let v = ld(e, source + 0x10 * vector);
        st(e, dest + 0x10 * vector, v);
    }
    for word in 0..4 {
        let value = e.mem.u32(source + 0x60 + 4 * word);
        e.mem.set_u32(dest + 0x60 + 4 * word, value);
    }
}
