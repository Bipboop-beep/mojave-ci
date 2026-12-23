use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00db7810
pub fn hk_crc32_stream_writer_write(e: &mut Engine, this: Ptr, data: Ptr, length: i32) -> i32 {
    let mut crc = e.mem.u32(this.addr() + 8);
    let mut index = 0i32;
    while index < length {
        let byte = u32::from(e.mem.u8(data.addr().wrapping_add(index as u32)));
        let step = typed_call!(
            FAMILY,
            0x00db_7790,
            crate::havok::data_containers::hkcrc32streamwriter_get_count(e, (byte ^ crc) & 0xff)
        );
        crc = (crc >> 8) ^ step;
        index += 1;
    }
    e.mem.set_u32(this.addr() + 8, crc);
    length
}
