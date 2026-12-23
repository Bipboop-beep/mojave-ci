use engine_core::prelude::*;
// Typed from 00ddcdd0
pub fn set_packed_field(_e: &mut Engine, word: u32, index: u32, value: u32) -> u32 {
    let shift = index.wrapping_mul(5) & 0x1f;
    (!(0x1fu32 << shift) & word) | (value << shift)
}

// Typed from 00ddcdf0
pub fn read_packed_field(_e: &mut Engine, word: u32, index: u32) -> u32 {
    let shift = (i32::from(index.to_le_bytes()[0] as i8) * 5) as u32 & 0x1f;
    (u32::from(u16::from_le_bytes([
        word.to_le_bytes()[0],
        word.to_le_bytes()[1],
    ])) >> shift)
        & 0x1f
}
