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
        e.call(0x00d6_05d0, &args![this, byte | 0x80]).u32();
        byte = (value.to_le_bytes()[0]) & 0x7f;
        value >>= 7;
    }
    e.call(
        0x00d6_05d0,
        &args![this, (low & 0xffff_ff00) | u32::from(byte)],
    )
    .u32();
}
