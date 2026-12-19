use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d86b80
pub fn hk_class_member_get_enum_value(e: &mut Engine, this: Ptr, value: Ptr) -> i32 {
    match typed_call!(
        FAMILY,
        0x00d8_6980,
        crate::havok::class_and_stream_ops::hkclassmember_service::hk_class_member_get_size_in_bytes(e, this)
    ) {
        1 => i32::from(e.mem.i8(value.addr())),
        2 => i32::from(e.mem.i16(value.addr())),
        4 => e.mem.i32(value.addr()),
        _ => 0,
    }
}
