//! BSShader: shader slot.
use engine_core::prelude::*;

// Typed from 00b81730
pub fn apply(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for index in 0..0x4au32 {
        let word = e.mem.u32(base + 0x6c + 4 * index);
        e.vcall(base, 0x128, &args![word]);
    }
}
