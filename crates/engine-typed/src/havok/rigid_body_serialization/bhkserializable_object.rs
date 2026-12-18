use crate::havok::rigid_body_serialization::bhkserializable_dispatch::create_cinfo;
use engine_core::prelude::*;

const VSLOT_POST_INIT: u32 = 0xa4;

const VSLOT_SET_CINFO: u32 = 0xb0;

// Typed from 00c87600
pub fn bhk_serializable_copy_members(e: &mut Engine, this: Ptr, clone: Ptr, process: Ptr) {
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d450, crate::nimain::object::copy_members(e, crate::word_as(this), crate::word_as(clone), crate::word_as(process)); words this, clone, process);
    let (cinfo, _) = create_cinfo(e, this.addr());
    e.vcall(clone.addr(), VSLOT_SET_CINFO, &args![cinfo]);
    e.vcall(this.addr(), VSLOT_POST_INIT, &args![1u32]);
}
