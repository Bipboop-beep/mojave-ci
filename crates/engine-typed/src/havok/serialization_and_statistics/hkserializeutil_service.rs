use engine_core::prelude::*;
use crate::havok::FAMILY;
use engine_core::typed_call;
const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;
const WORLD_CONSTRUCTOR: u32 = 0x00db_b360;
const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;

const LISTENER_VTABLE: u32 = 0x010c_f9b4;


const DEPRECATED_LOADER_SINGLETON: u32 = 0x0126_9b74;

const FORMAT_PACKFILE: u32 = 2;

const MEMORY_COMPARE: u32 = 0x00cb_1290;

const MESSAGE_WRONG_PLATFORM: u32 = 0x010c_f9d8;

const NATIVE_PACKFILE_LOAD: u32 = 0x00dc_0cd0;

const PLATFORM_LAYOUT_RULES: u32 = 0x011b_7b88;

fn release_storage(e: &mut Engine, allocator: u32, data: u32, bytes: u32) {
    e.vcall(allocator, 0x10, &args![data, bytes]);
}

fn report_error(e: &mut Engine, error_details: u32, code: u32, message: u32) {
    if error_details != 0 {
        e.mem.set_u32(error_details, code);
        e.call(STRING_PTR_ASSIGN, &args![error_details + 4, message]);
    }
}


// Typed from 00d485a0
pub fn hk_serialize_util_save_tagfile(
    e: &mut Engine,
    object: u32,
    class: u32,
    stream: u32,
    _unused_3: u32,
    forwarded_listener: u32,
) -> u32 {
    // The exe's frame (`SUB ESP,0x38`, one push): 0x3c bytes, the listener at +0x4 (00d485d7)
    // and the world at +0x14 (00d485a4). The handle is the last argument's own slot, +0x50 past
    // the return address at +0x3c (`LEA EDX,[ESP+0x50]`, 00d485ce).
    e.with_stack(0x54, |e, frame| {
        let frame = frame.addr();
        let listener = frame + 4;
        let world = frame + 0x14;
        let handle = frame + 0x50;
        for (slot, word) in [object, class, stream, _unused_3].into_iter().enumerate() {
            e.mem.set_u32(
                frame + 0x40 + u32::try_from(slot).expect("index fits in a game word") * 4,
                word,
            );
        }
        e.call(WORLD_CONSTRUCTOR, &args![world]);
        typed_call!(
            FAMILY,
            0x00db_b730,
            crate::havok::object_patches::hk_data_world_native_set_contents(
                e,
                Ptr::new(world),
                object,
                class
            )
        );
        e.mem.set_u32(handle, forwarded_listener);
        e.mem.set_u16(listener + 6, 1);
        e.mem.set_u32(listener, LISTENER_VTABLE);
        e.mem.set_u32(listener + 8, forwarded_listener);
        e.mem.set_u32(listener + 0xc, world);
        let contents = typed_call!(
            FAMILY,
            0x00db_b620,
            crate::havok::components::hk_data_world_native_get_contents(
                e,
                Ptr::new(world),
                Ptr::new(handle)
            )
        )
        .addr();
        let result = typed_call!(
            FAMILY,
            0x00d4_8560,
            crate::havok::serialization_and_statistics::hkserializeutil_dispatch::saves_through_the_writer_vtable_word(
                e, stream, listener, contents
            )
        );
        typed_call!(
            FAMILY,
            0x00db_a7f0,
            crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(handle))
        );
        e.mem.set_u32(listener, BASE_OBJECT_VTABLE);
        typed_call!(
            FAMILY,
            0x00db_b3f0,
            crate::havok::object_patches::hk_data_world_native_destructor(
                e,
                Ptr::new(world)
            )
        );
        result
    })
}

// Typed from 00d48760
pub fn load_packfile(
    e: &mut Engine,
    error_details: u32,
    header: u32,
    stream: u32,
    type_info_registry: u32,
) -> u32 {
    if e.mem.u32(header) == FORMAT_PACKFILE {
        let differs = e
            .call(
                MEMORY_COMPARE,
                &args![header + 8, PLATFORM_LAYOUT_RULES, 4u32],
            )
            .u32();
        if differs != 0 {
            report_error(e, error_details, 3, MESSAGE_WRONG_PLATFORM);
            return 0;
        }
        let version = typed_call!(
            FAMILY,
            0x00dc_0fb0,
            crate::havok::callbacks::hk_version_util_get_current_version(e)
        );
        if typed_call!(
            FAMILY,
            0x00d4_9350,
            crate::havok::methods::hk_string_ptr_operator_ov3(
                e,
                Ptr::<()>::new(header + 4),
                version
            )
        ) {
            // The exe's frame (`SUB ESP,0xc`, three pushes): 0x18 bytes, the buffer array at
            // +0xc (00d487a4).
            return e.with_stack(0x18, |e, frame| {
                let buffer = frame.addr() + 0xc;
                e.mem.set_u32(buffer, 0);
                e.mem.set_u32(buffer + 4, 0);
                e.mem.set_u32(buffer + 8, 0x8000_0000);
                typed_call!(
                    FAMILY,
                    0x00d4_8680,
                    crate::havok::collision_agents::load_stream_into_buffer(
                        e, stream, buffer
                    )
                );
                let data = e.mem.u32(buffer);
                let size = e.mem.u32(buffer + 4);
                let resource = e
                    .call(NATIVE_PACKFILE_LOAD, &args![data, size, type_info_registry])
                    .u32();
                let router =
                    typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
                let flags = e.mem.u32(buffer + 8);
                let allocator = e.mem.u32(router + 0xc);
                e.mem.set_u32(buffer + 4, 0);
                if (flags as i32) >= 0 {
                    let data = e.mem.u32(buffer);
                    release_storage(e, allocator, data, flags & 0x3fff_ffff);
                }
                resource
            });
        }
    }
    let singleton = e.mem.u32(DEPRECATED_LOADER_SINGLETON);
    e.vcall(singleton, 0x14, &args![stream, header, error_details])
        .u32()
}
