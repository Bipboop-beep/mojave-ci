use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn report_missing_handler(e: &mut Engine, f: u32, key: u32) {
    e.mem.set_u32(f + 0x40, f + 0x4c);
    e.mem.set_u32(f + 0x44, 0);
    e.mem.set_u32(f + 0x48, 0x8000_0080);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0xc);
    let mut capacity = (e.mem.u32(f + 0x48) & 0x3fff_ffff) as i32;
    if capacity < 1 {
        capacity = capacity.wrapping_add(capacity);
        if capacity <= 1 {
            capacity = 1;
        }
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(f + 0x40),
                capacity,
                1i32
            )
        );
    }
    let data = e.mem.u32(f + 0x40);
    e.mem.set_u32(f + 0x44, 1);
    e.mem.set_u8(data, 0);
    let data = e.mem.u32(f + 0x40);
    e.mem.set_u8(data, 0);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_1d00, crate::havok::streams_and_strings::formatting_text_replace::format_string_buffer(e, &args![f + 0x40, NO_HANDLER_FORMAT, key]); words f + 0x40, NO_HANDLER_FORMAT, key);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0xc);
    e.mem.set_u32(f + 0x44, 0);
    let capacity_word = e.mem.u32(f + 0x48);
    if (capacity_word as i32) >= 0 {
        let data = e.mem.u32(f + 0x40);
        e.vcall(allocator, 0x10, &args![data, capacity_word & 0x3fff_ffff]);
    }
}

const NO_HANDLER_FORMAT: u32 = 0x010d_7cb0;

// Typed from 00dd9660
pub fn hk_command_router_consume_commands(e: &mut Engine, this: Ptr, out: Ptr, archive: Ptr) {
    e.with_stack(0xe0, |e, frame| {
        let f = frame.addr();
        // The frame, as the exe lays it out: the isOk out byte (+0x1B), the handler out word
        // (+0x1C), the router (+0x20), the command word (+0x24), eight bytes (+0x28), a quad
        // vector (+0x30), the message array (+0x40: data, size, capacity word) and its local
        // storage (+0x4C).
        e.mem.set_u32(f + 0x20, this.addr());
        loop {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_8fe0, crate::havok::geometry_and_allocators::hkiarchive_record::hk_i_archive_read_array_generic(e,crate::word_as(archive.cast::<()>()),crate::word_as(f + 0x24),crate::word_as(1u32),crate::word_as(1i32)));
            let command = e.mem.u32(f + 0x24);
            let command_byte = command.to_le_bytes()[0];
            if command_byte != 0xf0 {
                let key = u32::from(command_byte);
                let map = e.mem.u32(f + 0x20).wrapping_add(8);
                let missing = typed_call!(FAMILY,0x00cb_1980, crate::havok::components::hk_map_base_u32_get(e, Ptr::new(map), key, Ptr::new(f + 0x1c)));
                let handler = e.mem.u32(f + 0x1c);
                if missing == 0 && handler != 0 {
                    e.vcall(handler, 0xc, &args![command]);
                } else {
                    if command_byte == 0xb0 {
                        typed_call!(FAMILY,0x00dd_ac60, crate::havok::components::hk_display_serialize_i_stream_read_quad_vector4(e, archive, Ptr::new(f + 0x30)));
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_8fe0, crate::havok::geometry_and_allocators::hkiarchive_record::hk_i_archive_read_array_generic(e,crate::word_as(archive.cast::<()>()),crate::word_as(f + 0x28),crate::word_as(8u32),crate::word_as(1i32)));
                    } else if command_byte == 0xb1 {
                        typed_call!(FAMILY,0x00dd_ac60, crate::havok::components::hk_display_serialize_i_stream_read_quad_vector4(e, archive, Ptr::new(f + 0x30)));
                    }
                    report_missing_handler(e, f, key);
                }
            }
            let ok = typed_call!(FAMILY,0x00dd_90e0, crate::havok::methods::hk_i_archive_is_ok(e, archive.cast(), Ptr::new(f + 0x1b))).addr();
            if e.mem.u8(ok) == 0 || command_byte == 0xf0 {
                break;
            }
        }
        e.mem.set_u8(out.addr(), 1);
    });
}
