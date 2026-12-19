use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const NATIVE_PROCESS_ID: u32 = 0x0126_8fc4;

const PC_PROCESS_ID: u32 = 0x0126_8fc0;

fn snapshot_worlds(e: &mut Engine, t: u32, frame: u32) {
    let buffer = frame + BUFFER;
    let writer = frame + WRITER;
    e.mem.set_u32(buffer, 0);
    e.mem.set_u32(buffer + 4, 0);
    e.mem.set_u32(buffer + 8, NOT_OWNED);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(buffer + 8) & 0x3fff_ffff;
    if (capacity as i32) < BUFFER_SIZE {
        let doubled = (capacity as i32).wrapping_mul(2);
        let request = if doubled > BUFFER_SIZE {
            doubled
        } else {
            BUFFER_SIZE
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(buffer),
                request,
                1u32 as i32
            )
        );
    }
    typed_call!(
        FAMILY,
        0x00cc_06f0,
        crate::havok::components::hk_array_stream_writer_constructor(
            e,
            Ptr::new(writer),
            Ptr::new(buffer),
            1u32
        )
    );
    let tag = if e.mem.u8(t + 0x20) == 0 {
        TAG_CLEAR
    } else {
        TAG_SET
    };
    let context = e.mem.u32(t + 0x1c);
    if e.mem.i32(context + 0x70) > 0 {
        let mut index = 0u32;
        loop {
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            let capacity = e.mem.u32(buffer + 8) & 0x3fff_ffff;

            if (capacity as i32) < 0 {
                let doubled = (capacity as i32).wrapping_mul(2);
                let request = if doubled <= 0 { 0 } else { doubled };
                typed_call!(
                    FAMILY,
                    0x00c9_08c0,
                    crate::havok::world::reserve(
                        e,
                        Ptr::new(allocator),
                        Ptr::new(buffer),
                        request,
                        1u32 as i32
                    )
                );
            }
            e.mem.set_u32(buffer + 4, 0);
            let context = e.mem.u32(t + 0x1c);
            let bodies = e.mem.u32(context + 0x6c);
            let body = e.mem.u32(bodies.wrapping_add(index.wrapping_mul(4)));
            let word = (allocator & 0xffff_ff00) | 1;
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_0d60, crate::havok::entity_simulation::hkp_havok_snapshot_save(e, crate::word_as(frame + RESULT_BYTE), crate::word_as(body), crate::word_as(writer), crate::word_as(word), crate::word_as(tag), crate::word_as(0u32)); words frame + RESULT_BYTE, body, writer, word, tag, 0u32);
            let size = e.mem.i32(buffer + 4);
            if size >= 1 {
                let archive = e.mem.u32(t + 0xc);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_0960, crate::havok::display_streams::hk_oarchive_write32u(e, crate::word_as(archive), crate::word_as(size.wrapping_add(9))); words archive, size.wrapping_add(9));
                let archive = e.mem.u32(t + 0xc);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_05d0, crate::havok::memory_and_packfiles::hkoarchive_callback::writes_the_low_byte(e,crate::word_as(Ptr::<()>::new(archive)),crate::word_as(0xd0u8)); registers Ptr::<()>::new(archive),
                        0xd0u8).u32();
                for byte in 0..4 {
                    let value = e.mem.u8(tag + byte) as u32;
                    let archive = e.mem.u32(t + 0xc);
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_05d0, crate::havok::memory_and_packfiles::hkoarchive_callback::writes_the_low_byte(e,crate::word_as(Ptr::<()>::new(archive)),crate::word_as(value.to_le_bytes()[0])); registers Ptr::<()>::new(archive),
                            value.to_le_bytes()[0]).u32();
                }
                let archive = e.mem.u32(t + 0xc);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_0940, crate::havok::display_streams::hk_oarchive_write32(e, crate::word_as(archive), crate::word_as(size)); words archive, size);
                let data = e.mem.u32(buffer);
                let archive = e.mem.u32(t + 0xc);
                typed_call!(
                    FAMILY,
                    0x00d6_07b0,
                    crate::havok::methods::hk_oarchive_write_raw(
                        e,
                        Ptr::new(archive),
                        Ptr::new(data),
                        size as u32
                    )
                );
            }
            index += 1;
            let context = e.mem.u32(t + 0x1c);
            if index as i32 >= e.mem.i32(context + 0x70) {
                break;
            }
        }
    }
    typed_call!(
        FAMILY,
        0x00cc_0780,
        crate::havok::components::hk_array_stream_writer_destructor(e, Ptr::new(writer))
    );
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(buffer + 8);
    e.mem.set_u32(buffer + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(buffer);
        e.vcall(allocator, 0x10, &args![data, capacity & 0x3fff_ffff]);
    }
}

const BUFFER: u32 = 4;

const BUFFER_SIZE: i32 = 0x19000;

const NOT_OWNED: u32 = 0x8000_0000;

const RESULT_BYTE: u32 = 0;

const TAG_CLEAR: u32 = 0x011b_7b88;

const TAG_SET: u32 = 0x010d_6ae8;

const WRITER: u32 = 0x10;

// Typed from 00d63040
pub fn hkp_world_snapshot_viewer_step(e: &mut Engine, this: Ptr, _unused_2: u32) {
    let t = this.addr();
    if e.mem.u32(t + 0xc) != 0 {
        e.with_stack(0x24, |e, frame| snapshot_worlds(e, t, frame.addr()));
    }
    let next = e.mem.u32(t + 0x14);
    if next != 0 {
        let id: u32 = if e.mem.u8(t + 0x20) != 0 {
            e.global(PC_PROCESS_ID)
        } else {
            e.global(NATIVE_PROCESS_ID)
        };
        e.vcall(next, 0x18, &args![id]);
    }
}
