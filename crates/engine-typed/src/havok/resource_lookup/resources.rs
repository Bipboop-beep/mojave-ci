use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn report_error(e: &mut Engine, texts: impl FnOnce(&mut Engine) -> Vec<u32>, id: u32, line: u32) {
    e.with_stack(0x20c, |e, stream| {
        let buffer = stream.addr() + 0xc;
        typed_call!(
            FAMILY,
            0x00cb_1600,
            crate::havok::methods::hk_err_stream_construct(e, stream, buffer, 0x200u32)
        );
        let mut current = stream.addr();
        for text in texts(e) {
            current = typed_call!(
                FAMILY,
                0x00cc_01c0,
                crate::havok::operations::hkostream_query_offset(
                    e,
                    Ptr::new(current),
                    Ptr::new(text)
                )
            )
            .addr();
        }
        let logger = e.mem.u32(LOGGER_GLOBAL);
        e.vcall(
            logger,
            0xc,
            &args![1u32, id, buffer, RESOURCE_FILE_NAME, line],
        );
        typed_call!(
            FAMILY,
            0x00cc_00e0,
            crate::havok::methods::hk_ostream_destruct(e, stream.cast())
        );
    });
}

const LOGGER_GLOBAL: u32 = 0x0126_8360;

const RESOURCE_FILE_NAME: u32 = 0x010e_b1c4;

fn free_storage(e: &mut Engine, allocator: u32, data: u32, capacity: u32, element_size: u32) {
    if (capacity as i32) >= 0 {
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(element_size)],
        );
    }
}

const TEXT_CLASS_MISMATCH: u32 = 0x010e_b20c;

const TEXT_CLASS_MISMATCH_MIDDLE: u32 = 0x010e_b234;

fn class_derives(e: &mut Engine, class: u32, other: u32) -> u8 {
    e.with_stack(4, |e, out| {
        let result = typed_call!(
            FAMILY,
            0x00d4_6d80,
            crate::havok::collision_agents::hkclass_update_str_cmp(
                e,
                Ptr::new(class),
                out,
                Ptr::new(other)
            )
        );
        e.mem.u8(result)
    })
}

fn resource_name_matches(e: &mut Engine, resource: u32, name: u32) -> bool {
    e.with_stack(0x90, |e, frame| {
        let record = frame.addr();
        let in_place = record + 0x10;
        e.mem.set_u32(record, in_place);
        e.mem.set_u32(record + 4, 0);
        e.mem.set_u32(record + 8, 0x8000_0080);
        let allocator = temporary_allocator(e);
        let capacity = (e.mem.u32(record + 8) & 0x3fff_ffff) as i32;
        if capacity < 1 {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if doubled > 1 { doubled } else { 1 };
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(record),
                    wanted,
                    1u32 as i32
                )
            );
        }
        e.mem.set_u32(record + 4, 1);
        let data = e.mem.u32(record);
        e.mem.set_u8(data, 0);
        e.mem.set_u8(data, 0);
        let text = e.vcall(resource, 0x10, &args![record]).u32();
        let equal = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fa0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(e,crate::word_as(Ptr::<()>::new(name)),crate::word_as(Ptr::<()>::new(text))); registers Ptr::<()>::new(name), Ptr::<()>::new(text))
            .i32()
            == 0;
        let allocator = temporary_allocator(e);
        let capacity = e.mem.u32(record + 8);
        e.mem.set_u32(record + 4, 0);
        let data = e.mem.u32(record);
        free_storage(e, allocator, data, capacity, 1);
        equal
    })
}

fn temporary_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0xc)
}

// Typed from 00e2edb0
pub fn find_resource_by_name(e: &mut Engine, this: Ptr, name: u32, class: u32, after: u32) -> u32 {
    let mut index: i32 = 0;
    while after != 0 && index < e.mem.u32(this.addr() + 0x14) as i32 {
        let slot = e
            .mem
            .u32(this.addr() + 0x10)
            .wrapping_add((index as u32).wrapping_mul(4));
        index += 1;
        if e.mem.u32(slot) == after {
            break;
        }
    }
    while index < e.mem.u32(this.addr() + 0x14) as i32 {
        let list = e.mem.u32(this.addr() + 0x10);
        let resource = e.mem.u32(list.wrapping_add((index as u32).wrapping_mul(4)));
        let named = name == 0 || resource_name_matches(e, resource, name);
        if named {
            if class == 0 {
                return resource;
            }
            let resource_class = e.vcall(resource, 0x1c, &args![]).u32();
            if class == resource_class {
                return resource;
            }
            if class_derives(e, class, resource_class) != 0 {
                return resource;
            }
            if name != 0 {
                report_error(
                    e,
                    |e| {
                        let resource_class_name = typed_call!(
                            FAMILY,
                            0x00d4_6d40,
                            crate::havok::fields::hk_class_get_name(e, Ptr::new(resource_class))
                        );
                        let class_name = typed_call!(
                            FAMILY,
                            0x00d4_6d40,
                            crate::havok::fields::hk_class_get_name(e, Ptr::new(class))
                        );
                        vec![
                            TEXT_CLASS_MISMATCH,
                            class_name,
                            TEXT_CLASS_MISMATCH_MIDDLE,
                            resource_class_name,
                        ]
                    },
                    0xf034_ed22,
                    0x138,
                );
                return 0;
            }
        }
        index += 1;
    }
    0
}
