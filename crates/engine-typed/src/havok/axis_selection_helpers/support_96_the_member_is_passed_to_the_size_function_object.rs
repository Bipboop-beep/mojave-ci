use engine_core::prelude::*;

// Typed from 00d86bc0
pub fn the_member_is_passed_to_the_size_function(
    e: &mut Engine,
    member: u32,
    target: u32,
    value: u32,
) {
    match engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_6980, crate::havok::class_and_stream_ops::hkclassmember_service::hk_class_member_get_size_in_bytes(e,crate::word_as(member)); registers member).u32() {
        1 => e.mem.set_u8(target, value.to_le_bytes()[0]),
        2 => e.mem.set_u16(
            target,
            u16::from_le_bytes([value.to_le_bytes()[0], value.to_le_bytes()[1]]),
        ),
        4 => e.mem.set_u32(target, value),
        _ => {}
    }
}
