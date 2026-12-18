use super::BhkOrientHingedBodyAction;
use engine_core::prelude::*;
const BASE_COPY_CINFO: u32 = 0x00c8_67d0;

fn copy_aligned_vector(e: &mut Engine, from: u32, to: u32) {
    assert_eq!(
        from & 0xf,
        0,
        "MOVAPS source {from:#010x} is not 16-byte aligned"
    );
    assert_eq!(
        to & 0xf,
        0,
        "MOVAPS destination {to:#010x} is not 16-byte aligned"
    );
    for word in 0..4 {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}

// Typed from 00cb84a0
pub fn copies_the_vectors_and_the_quieted_floats(
    e: &mut Engine,
    this: Ptr<BhkOrientHingedBodyAction>,
    cinfo: Ptr,
) {
    e.call(BASE_COPY_CINFO, &args![this, cinfo]);
    let havok = if this.is_null() {
        0
    } else {
        e.get(this, BhkOrientHingedBodyAction::phkObject).addr()
    };
    let dest = cinfo.addr();
    copy_aligned_vector(e, havok + 0x20, dest + 0x10);
    copy_aligned_vector(e, havok + 0x30, dest + 0x20);
    let value = x87_quiet_bits(e.mem.u32(havok + 0x50));
    e.mem.set_u32(dest + 0x30, value);
    let value = x87_quiet_bits(e.mem.u32(havok + 0x54));
    e.mem.set_u32(dest + 0x34, value);
}
