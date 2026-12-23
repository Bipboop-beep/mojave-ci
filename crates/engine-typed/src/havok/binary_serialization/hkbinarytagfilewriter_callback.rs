use engine_core::prelude::*;
// Typed from 00dbe790
pub fn varint_bytes(e: &mut Engine, this: Ptr, low: u32, high: i32) {
    let mut value = (u64::from(high as u32) << 32) | u64::from(low);
    if high < 0 {
        value = value.wrapping_neg();
        value = (value << 1) | 1;
    } else {
        value <<= 1;
    }
    let mut byte = (value.to_le_bytes()[0]) & 0x7f;
    value >>= 7;
    while value != 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_05d0, crate::havok::memory_and_packfiles::hkoarchive_callback::writes_the_low_byte(e,crate::word_as(this),crate::word_as(byte | 0x80)); registers this, byte | 0x80).u32();
        byte = (value.to_le_bytes()[0]) & 0x7f;
        value >>= 7;
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_05d0, crate::havok::memory_and_packfiles::hkoarchive_callback::writes_the_low_byte(e,crate::word_as(this),crate::word_as((low & 0xffff_ff00) | u32::from(byte))); registers this, (low & 0xffff_ff00) | u32::from(byte))
    .u32();
}
