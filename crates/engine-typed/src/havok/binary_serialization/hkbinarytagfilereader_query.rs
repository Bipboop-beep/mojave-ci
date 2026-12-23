use crate::havok::binary_serialization::hkbinarytagfilereader_geometry::read_variable_integer;
use engine_core::prelude::*;

// Typed from 00dc5bd0
pub fn read_int_32(e: &mut Engine, this: u32) -> u32 {
    u32::from_le_bytes(
        (read_variable_integer(e, this)).to_le_bytes()[..4]
            .try_into()
            .unwrap(),
    )
}
