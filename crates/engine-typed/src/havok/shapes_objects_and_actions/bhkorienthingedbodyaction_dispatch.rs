use super::BhkOrientHingedBodyAction;
use crate::havok::rigid_body_serialization::bhkprismaticconstraint_record::copy_aligned_vector;
use engine_core::prelude::*;

// Typed from 00cb84a0
pub fn copies_the_vectors_and_the_quieted_floats(
    e: &mut Engine,
    this: Ptr<BhkOrientHingedBodyAction>,
    cinfo: Ptr,
) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_67d0, crate::havok::unary_action::fill_cinfo(e, crate::word_as(this), crate::word_as(cinfo)); words this, cinfo);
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
