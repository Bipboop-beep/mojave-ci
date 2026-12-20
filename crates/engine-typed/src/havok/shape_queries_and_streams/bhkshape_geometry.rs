use crate::havok::rigid_body_serialization::bhkserializable_dispatch::create_cinfo;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00c84d00
pub fn bhk_shape_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c8_7650,
        crate::havok::methods::bhk_serializable_load_binary(e, this, stream)
    );
    let (cinfo, _) = create_cinfo(e, this.addr());
    let mut word = e.mem.u32(cinfo);
    if e.mem.u8(stream.addr() + 0x1e5) != 1 {
        word = word.swap_bytes();
    }
    if word as i32 >= 0x24 {
        word = 0;
    }
    e.mem.set_u32(this.addr() + 0x10, word);
    e.mem.set_u32(cinfo, 0);
}
