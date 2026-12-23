use engine_core::prelude::*;
const KEYFRAMED_MOTION_VTABLE: u32 = 0x010c_6bec;

// Typed from 00d1dfa0
pub fn hkp_keyframed_rigid_motion_construct(
    e: &mut Engine,
    this: Ptr,
    position: Ptr,
    rotation: Ptr,
) -> Ptr {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_6530,
        crate::havok::mopp_compilation::hkpmotion_callback::construct(
            e,
            crate::word_as(this),
            crate::word_as(position),
            crate::word_as(rotation),
            crate::word_as(0u32)
        )
    );
    e.mem.set_u32(this.addr(), KEYFRAMED_MOTION_VTABLE);
    e.mem.set_u32(this.addr() + 0x118, 0);
    e.mem.set_u16(this.addr() + 0x11c, 0);
    e.mem.write(this.addr() + 0xc0, &[0; 16]);
    e.mem.set_u8(this.addr() + 8, 4);
    this
}
