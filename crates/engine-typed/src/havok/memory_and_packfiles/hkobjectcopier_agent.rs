use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const TEXT_UNKNOWN_POD_ARRAY: u32 = 0x010e_a3e4;

fn report_error(
    e: &mut Engine,
    texts: impl FnOnce(&mut Engine) -> Vec<u32>,
    level: u32,
    id: u32,
    line: u32,
    trap: Option<u32>,
) {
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
        let result = e
            .vcall(
                logger,
                0xc,
                &args![level, id, buffer, COPIER_FILE_NAME, line],
            )
            .u32();
        if let (Some(address), true) = (trap, result != 0) {
            panic!("INT3 executed at {address:08x}");
        }
        typed_call!(
            FAMILY,
            0x00cc_00e0,
            crate::havok::methods::hk_ostream_destruct(e, stream.cast())
        );
    });
}

const COPIER_FILE_NAME: u32 = 0x010e_a3c8;

const LOGGER_GLOBAL: u32 = 0x0126_8360;

fn with_temp_zero_buffer(e: &mut Engine, size: u32, body: impl FnOnce(&mut Engine, u32)) {
    e.with_stack(0x10, |e, record| {
        let record = record.addr();
        e.mem.set_u32(record, 0);
        e.mem.set_u32(record + 4, 0);
        e.mem.set_u32(record + 8, 0x8000_0000);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let top = e.mem.u32(router);
        e.mem.set_u32(
            router,
            (size.wrapping_add(0x7f) & 0xffff_ff80).wrapping_add(top),
        );
        e.mem.set_u32(record, top);
        e.mem.set_u32(record + 8, size | 0x8000_0000);
        e.mem.set_u32(record + 0xc, top);
        let allocator = heap_allocator(e);
        let capacity = (e.mem.u32(record + 8) & 0x3fff_ffff) as i32;
        if capacity < size as i32 {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if (size as i32) < doubled {
                doubled
            } else {
                size as i32
            };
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
        let used = e.mem.u32(record + 4);
        let data = e.mem.u32(record);
        let missing = (size as i32).wrapping_sub(used as i32);
        if missing > 0 {
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_61c0,
                crate::crt::mem::memset(
                    e,
                    crate::word_as(data.wrapping_add(used)),
                    crate::word_as(0u32),
                    crate::word_as(missing)
                )
            );
        }
        e.mem.set_u32(record + 4, size);
        let data = e.mem.u32(record);
        body(e, data);
        let saved = e.mem.u32(record + 0xc);
        if saved == e.mem.u32(record) {
            e.mem.set_u32(record + 4, 0);
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, saved);
        let allocator = heap_allocator(e);
        let capacity = e.mem.u32(record + 8);
        e.mem.set_u32(record + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(record);
            e.vcall(allocator, 0x10, &args![data, capacity & 0x3fff_ffff]);
        }
    });
}

use crate::havok::collision_builders::hkpbroadphaseviewer_dispatch::allocator as heap_allocator;

const TEXT_UNKNOWN_TYPE: u32 = 0x010e_a424;

const BODY_FRAME_SIZE: u32 = 0x80;

struct BodyPass {
    this: Ptr,
    class_in: Ptr,
    archive: Ptr,
    class_out: Ptr,
    frame: u32,
}

fn save_body_one(
    e: &mut Engine,
    pass: &BodyPass,
    writer: u32,
    index: i32,
    member: u32,
    data_in: u32,
) {
    let (this, class_in, class_out) = (pass.this, pass.class_in, pass.class_out);
    if e.mem.u16(member + 0x10) & 0x400 != 0 {
        let flags = e.mem.u32(this.addr() + 0x10);
        if flags & 2 != 0 {
            typed_call!(
                FAMILY,
                0x00e0_3460,
                crate::havok::memory_and_packfiles::hkobjectcopier_agent::write_zero(
                    e,
                    this,
                    pass.archive,
                    Ptr::new(member)
                )
            );
            return;
        }
        if flags & 1 != 0 {
            typed_call!(
                FAMILY,
                0x00e0_3240,
                crate::havok::memory_and_packfiles::hkobjectcopier_scene::apply_defaults_for(
                    e,
                    class_out,
                    Ptr::new(member),
                    index as u32,
                    writer
                )
            );
            return;
        }
    }
    let name = e.mem.u32(member);
    let member_in = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6fe0, crate::havok::class_metadata::reflection_havok::hk_class_get_member_by_name(e,crate::word_as(class_in),crate::word_as(name)); registers class_in, name).u32();
    if member_in == 0 || e.vcall(this.addr(), 0x10, &args![member_in, member]).u32() == 0 {
        typed_call!(
            FAMILY,
            0x00e0_3240,
            crate::havok::memory_and_packfiles::hkobjectcopier_scene::apply_defaults_for(
                e,
                class_out,
                Ptr::new(member),
                index as u32,
                writer
            )
        );
        return;
    }
    let in_data = u32::from(e.mem.u16(member_in + 0x12)).wrapping_add(data_in);
    save_body_member(e, pass, member, member_in, in_data);
}

fn save_body_member(e: &mut Engine, pass: &BodyPass, member: u32, member_in: u32, in_data: u32) {
    let (this, archive, frame) = (pass.this, pass.archive, pass.frame);
    let ty = e.mem.u8(member + 0xc);
    let pointer_size = u32::from(e.mem.u8(this.addr() + 0xc));
    match ty {
        1..=0x12 | 0x20 => {
            let count_in = typed_call!(
                FAMILY,
                0x00e0_3100,
                crate::havok::methods::calc_c_array_size(e, Ptr::new(member_in))
            );
            let count_out = typed_call!(
                FAMILY,
                0x00e0_3100,
                crate::havok::methods::calc_c_array_size(e, Ptr::new(member))
            );
            let size = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_6980, crate::havok::class_and_stream_ops::hkclassmember_service::hk_class_member_get_size_in_bytes(e,crate::word_as(Ptr::<()>::new(member))); registers Ptr::<()>::new(member)).i32();
            let count = typed_call!(
                FAMILY,
                0x00e0_49c0,
                crate::havok::methods::hkobjectcopier_get(e, count_in, count_out)
            );
            let element_size = size / count_out;
            typed_call!(
                FAMILY,
                0x00e0_3170,
                crate::havok::memory_and_packfiles::hkobjectcopier_agent::write_pod_array(
                    e,
                    u32::from(ty),
                    count,
                    element_size as u32,
                    archive,
                    Ptr::new(in_data)
                )
            );
        }
        0x13 => {}
        0x14 | 0x15 | 0x1d | 0x21 => {
            let mut remaining = typed_call!(
                FAMILY,
                0x00e0_3100,
                crate::havok::methods::calc_c_array_size(e, Ptr::new(member))
            );
            e.mem.set_u32(frame + BODY_ZERO_FIRST, 0);
            e.mem.set_u32(frame + BODY_ZERO_FIRST + 4, 0);
            if remaining > 0 {
                while remaining != 0 {
                    typed_call!(
                        FAMILY,
                        0x00d6_07b0,
                        crate::havok::methods::hk_oarchive_write_raw(
                            e,
                            archive,
                            Ptr::new(frame + BODY_ZERO_FIRST),
                            pointer_size
                        )
                    );
                    remaining -= 1;
                }
            }
        }
        0x16 | 0x1a | 0x1b => {
            e.mem.set_u32(frame + BODY_ZERO_FIRST, 0);
            e.mem.set_u32(frame + BODY_ZERO_FIRST + 4, 0);
            let value = if ty == 0x1b {
                typed_call!(
                    FAMILY,
                    0x00d6_0600,
                    crate::havok::display_streams::hk_oarchive_write_array_generic(
                        e,
                        archive,
                        Ptr::new(frame + BODY_ZERO_FIRST),
                        pointer_size as i32,
                        1u32 as i32
                    )
                );
                if e.mem.u32(in_data) != 0 {
                    e.mem.u32(in_data + 8)
                } else {
                    let class_in = pass.class_in;
                    report_error(
                        e,
                        |e| {
                            let name = e.mem.u32(member_in);
                            let class_name = typed_call!(
                                FAMILY,
                                0x00d4_6d40,
                                crate::havok::fields::hk_class_get_name(e, class_in)
                            );
                            vec![
                                TEXT_NO_CLASS_PREFIX,
                                class_name,
                                TEXT_NO_CLASS_MIDDLE,
                                name,
                                TEXT_NO_CLASS_SUFFIX,
                            ]
                        },
                        1,
                        0xabba_5a55,
                        0x1b8,
                        None,
                    );
                    0
                }
            } else if e.mem.u8(member + 0xd) == 0 {
                0
            } else {
                e.mem.u32(in_data + 4)
            };
            e.mem.set_u32(frame + BODY_ZERO_SECOND, 0);
            e.mem.set_u32(frame + BODY_ZERO_SECOND + 4, 0);
            typed_call!(
                FAMILY,
                0x00d6_0600,
                crate::havok::display_streams::hk_oarchive_write_array_generic(
                    e,
                    archive,
                    Ptr::new(frame + BODY_ZERO_SECOND),
                    pointer_size as i32,
                    1u32 as i32
                )
            );
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d6_0940,
                crate::havok::display_streams::hk_oarchive_write32(
                    e,
                    crate::word_as(archive),
                    crate::word_as(value)
                )
            );
            if ty == 0x16 {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d6_0940,
                    crate::havok::display_streams::hk_oarchive_write32(
                        e,
                        crate::word_as(archive),
                        crate::word_as(value | 0x8000_0000)
                    )
                );
            }
        }
        0x18 => {
            if e.mem.u32(member_in + 8) == 0 || e.mem.u32(member + 8) == 0 {
                return;
            }
            let count_in = typed_call!(
                FAMILY,
                0x00e0_3100,
                crate::havok::methods::calc_c_array_size(e, Ptr::new(member_in))
            );
            let count_out = typed_call!(
                FAMILY,
                0x00e0_3100,
                crate::havok::methods::calc_c_array_size(e, Ptr::new(member))
            );
            let mut remaining = typed_call!(
                FAMILY,
                0x00e0_49c0,
                crate::havok::methods::hkobjectcopier_get(e, count_in, count_out)
            );
            let enum_in = typed_call!(
                FAMILY,
                0x00d8_6930,
                crate::havok::fields::hkclassmember_read_u32_at_8(e, Ptr::new(member_in))
            );
            let enum_out = typed_call!(
                FAMILY,
                0x00d8_6930,
                crate::havok::fields::hkclassmember_read_u32_at_8(e, Ptr::new(member))
            );
            let size = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_6980, crate::havok::class_and_stream_ops::hkclassmember_service::hk_class_member_get_size_in_bytes(e,crate::word_as(Ptr::<()>::new(member_in))); registers Ptr::<()>::new(member_in)).i32();
            let element_size = size / count_in;
            if remaining <= 0 {
                return;
            }
            let mut pointer = in_data;
            while remaining != 0 {
                let value = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_6b80, crate::havok::class_and_stream_ops::hkclassmember_link::hk_class_member_get_enum_value(e,crate::word_as(Ptr::<()>::new(member_in)),crate::word_as(Ptr::<()>::new(pointer))); registers Ptr::<()>::new(member_in),
                        Ptr::<()>::new(pointer)).i32() as u32;
                e.mem.set_u32(frame + BODY_ENUM_VALUE, 0);
                let found = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_7570, crate::havok::class_and_stream_ops::hkclassenum_group::hk_class_enum_get_name_of_value(e,crate::word_as(Ptr::<()>::new(enum_in)),crate::word_as(value),crate::word_as(frame + BODY_ENUM_NAME)); registers Ptr::<()>::new(enum_in),
                        value,
                        frame + BODY_ENUM_NAME).u32();
                if found == 0 {
                    let name = e.mem.u32(frame + BODY_ENUM_NAME);
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00db_75b0, crate::havok::class_and_stream_ops::hkclassenum_group::hk_class_enum_get_value_of_name(e,crate::word_as(Ptr::<()>::new(enum_out)),crate::word_as(name),crate::word_as(frame + BODY_ENUM_VALUE)); registers Ptr::<()>::new(enum_out),
                            name,
                            frame + BODY_ENUM_VALUE).u32();
                }
                let written = e.mem.u32(frame + BODY_ENUM_VALUE);
                write_by_size(e, archive, element_size, written);
                pointer = pointer.wrapping_add(element_size as u32);
                remaining -= 1;
            }
        }
        0x19 => {
            let class_in_member = typed_call!(
                FAMILY,
                0x00d8_6920,
                crate::havok::fields::hk_class_member_get_class(e, Ptr::new(member_in))
            );
            let class_out_member = typed_call!(
                FAMILY,
                0x00d8_6920,
                crate::havok::fields::hk_class_member_get_class(e, Ptr::new(member))
            );
            if class_in_member == 0 || class_out_member == 0 {
                return;
            }
            let count_out = typed_call!(
                FAMILY,
                0x00e0_3100,
                crate::havok::methods::calc_c_array_size(e, Ptr::new(member))
            );
            let count_in = typed_call!(
                FAMILY,
                0x00e0_3100,
                crate::havok::methods::calc_c_array_size(e, Ptr::new(member_in))
            );
            let count = typed_call!(
                FAMILY,
                0x00e0_49c0,
                crate::havok::methods::hkobjectcopier_get(e, count_in, count_out)
            );
            let mut i: i32 = 0;
            while i < count {
                let size = typed_call!(
                    FAMILY,
                    0x00d4_70d0,
                    crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class_in_member))
                ) as u32;
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00e0_36b0,
                    save_body(
                        e,
                        this,
                        Ptr::<()>::new(size.wrapping_mul(i as u32).wrapping_add(in_data)),
                        Ptr::new(class_in_member),
                        archive,
                        Ptr::new(class_out_member),
                    )
                );
                i += 1;
            }
        }
        0x1c => {
            for lane in 0..4 {
                e.mem.set_u32(frame + BODY_ZERO_FIRST + 4 * lane, 0);
            }
            let count_out = typed_call!(
                FAMILY,
                0x00e0_3100,
                crate::havok::methods::calc_c_array_size(e, Ptr::new(member))
            );
            let count_in = typed_call!(
                FAMILY,
                0x00e0_3100,
                crate::havok::methods::calc_c_array_size(e, Ptr::new(member_in))
            );
            let mut remaining = typed_call!(
                FAMILY,
                0x00e0_49c0,
                crate::havok::methods::hkobjectcopier_get(e, count_in, count_out)
            );
            while remaining > 0 {
                typed_call!(
                    FAMILY,
                    0x00d6_0600,
                    crate::havok::display_streams::hk_oarchive_write_array_generic(
                        e,
                        archive,
                        Ptr::new(frame + BODY_ZERO_FIRST),
                        pointer_size as i32,
                        2u32 as i32
                    )
                );
                remaining -= 1;
            }
        }
        0x1e => {
            let count_in = typed_call!(
                FAMILY,
                0x00e0_3100,
                crate::havok::methods::calc_c_array_size(e, Ptr::new(member_in))
            );
            let count_out = typed_call!(
                FAMILY,
                0x00e0_3100,
                crate::havok::methods::calc_c_array_size(e, Ptr::new(member))
            );
            let count = typed_call!(
                FAMILY,
                0x00e0_49c0,
                crate::havok::methods::hkobjectcopier_get(e, count_in, count_out)
            );
            typed_call!(
                FAMILY,
                0x00e0_3300,
                crate::havok::vehicle_meshes::write_ulong_array(
                    e,
                    Ptr::new(in_data),
                    count,
                    archive,
                    pointer_size as i32
                )
            );
        }
        0x1f => save_body_flags(e, pass, member, member_in, in_data),
        _ => {
            report_error(
                e,
                |_| vec![TEXT_UNKNOWN_MEMBER],
                3,
                0x641e_3e03,
                0x225,
                Some(0x00e0_3d4d),
            );
        }
    }
}

const BODY_ENUM_NAME: u32 = 0x18;

const BODY_ENUM_VALUE: u32 = 0x1c;

const BODY_ZERO_FIRST: u32 = 0x30;

const BODY_ZERO_SECOND: u32 = 0x50;

const TEXT_NO_CLASS_MIDDLE: u32 = 0x010e_a4ac;

const TEXT_NO_CLASS_PREFIX: u32 = 0x010e_a47c;

const TEXT_NO_CLASS_SUFFIX: u32 = 0x0104_4c28;

const TEXT_UNKNOWN_MEMBER: u32 = 0x010e_a448;

fn save_body_flags(e: &mut Engine, pass: &BodyPass, member: u32, member_in: u32, in_data: u32) {
    let (archive, frame) = (pass.archive, pass.frame);
    if e.mem.u32(member_in + 8) == 0 || e.mem.u32(member + 8) == 0 {
        return;
    }
    let count_in = typed_call!(
        FAMILY,
        0x00e0_3100,
        crate::havok::methods::calc_c_array_size(e, Ptr::new(member_in))
    );
    let count_out = typed_call!(
        FAMILY,
        0x00e0_3100,
        crate::havok::methods::calc_c_array_size(e, Ptr::new(member))
    );
    let mut remaining = typed_call!(
        FAMILY,
        0x00e0_49c0,
        crate::havok::methods::hkobjectcopier_get(e, count_in, count_out)
    );
    let enum_in = typed_call!(
        FAMILY,
        0x00d8_6930,
        crate::havok::fields::hkclassmember_read_u32_at_8(e, Ptr::new(member_in))
    );
    let enum_out = typed_call!(
        FAMILY,
        0x00d8_6930,
        crate::havok::fields::hkclassmember_read_u32_at_8(e, Ptr::new(member))
    );
    let size = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_6980, crate::havok::class_and_stream_ops::hkclassmember_service::hk_class_member_get_size_in_bytes(e,crate::word_as(Ptr::<()>::new(member_in))); registers Ptr::<()>::new(member_in)).i32();
    let element_size = size / count_in;
    if remaining <= 0 {
        return;
    }
    let names = frame + BODY_NAMES;
    let mut pointer = in_data;
    while remaining != 0 {
        let value = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_6b80, crate::havok::class_and_stream_ops::hkclassmember_link::hk_class_member_get_enum_value(e,crate::word_as(Ptr::<()>::new(member_in)),crate::word_as(Ptr::<()>::new(pointer))); registers Ptr::<()>::new(member_in),
                Ptr::<()>::new(pointer)).i32() as u32;
        e.mem.set_u32(names, 0);
        e.mem.set_u32(names + 4, 0);
        e.mem.set_u32(names + 8, 0x8000_0000);
        e.mem.set_u32(frame + BODY_REMAINDER, 0);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_76f0,
            crate::havok::class_and_stream_ops::hkclassenum_group::hk_class_enum_decompose_flags(
                e,
                crate::word_as(Ptr::<()>::new(enum_in)),
                crate::word_as(value),
                crate::word_as(names),
                crate::word_as(frame + BODY_REMAINDER)
            )
        );
        let mut result: u32 = 0;
        let mut i: i32 = 0;
        if e.mem.u32(names + 4) as i32 > 0 {
            loop {
                let list = e.mem.u32(names);
                let name = e.mem.u32(list.wrapping_add(4 * i as u32));
                let found = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_75b0, crate::havok::class_and_stream_ops::hkclassenum_group::hk_class_enum_get_value_of_name(e,crate::word_as(Ptr::<()>::new(enum_out)),crate::word_as(name),crate::word_as(frame + BODY_FLAG_VALUE)); registers Ptr::<()>::new(enum_out),
                        name,
                        frame + BODY_FLAG_VALUE).u32();
                let looked_up = e.mem.u32(frame + BODY_FLAG_VALUE);
                if found == 0 {
                    result |= looked_up;
                } else {
                    let remainder = e.mem.u32(frame + BODY_REMAINDER);
                    e.mem.set_u32(frame + BODY_REMAINDER, remainder | looked_up);
                }
                i += 1;
                if i >= e.mem.u32(names + 4) as i32 {
                    break;
                }
            }
        }
        let remainder = e.mem.u32(frame + BODY_REMAINDER);
        if remainder != 0 {
            e.mem.set_u32(frame + BODY_SECOND_REMAINDER, 0);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00db_76f0, crate::havok::class_and_stream_ops::hkclassenum_group::hk_class_enum_decompose_flags(e,crate::word_as(Ptr::<()>::new(enum_out)),crate::word_as(remainder),crate::word_as(names),crate::word_as(frame + BODY_SECOND_REMAINDER)));
            result |= e.mem.u32(frame + BODY_SECOND_REMAINDER);
        }
        write_by_size(e, archive, element_size, result);
        pointer = pointer.wrapping_add(element_size as u32);
        let allocator = heap_allocator(e);
        let capacity = e.mem.u32(names + 8);
        e.mem.set_u32(names + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(names);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & 0x3fff_ffff).wrapping_mul(4)],
            );
        }
        remaining -= 1;
        e.mem.set_u32(names, 0);
        e.mem.set_u32(names + 8, 0x8000_0000);
    }
}

fn write_by_size(e: &mut Engine, archive: Ptr, element_size: i32, value: u32) {
    match element_size {
        1 => typed_call!(
            FAMILY,
            0x00d6_05b0,
            crate::havok::memory_and_packfiles::hkoarchive_callback::hk_oarchive_write8(e, archive, crate::word_as(value)); words archive, value
        ),
        2 => engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_0900, crate::havok::display_streams::hk_oarchive_write16(e,crate::word_as(archive),crate::word_as(value)); registers archive, value).u32(),
        4 => engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_0940, crate::havok::display_streams::hk_oarchive_write32(e,crate::word_as(archive),crate::word_as(value)); registers archive, value).u32(),
        _ => return,
    };
}

const BODY_FLAG_VALUE: u32 = 0x20;

const BODY_NAMES: u32 = 0x00;

const BODY_REMAINDER: u32 = 0x10;

const BODY_SECOND_REMAINDER: u32 = 0x14;

const EXTRAS_FRAME_SIZE: u32 = 0x40;

struct ExtrasPass {
    this: Ptr,
    archive: Ptr,
    base: u32,
    reloc: Ptr,
    depth: u32,
    frame: u32,
}

pub(in crate::havok) fn grow_if_full(e: &mut Engine, array: u32, element_size: u32) {
    let allocator = heap_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                element_size as i32
            )
        );
    }
}

fn save_extras_member(
    e: &mut Engine,
    pass: &ExtrasPass,
    member: u32,
    member_in: u32,
    in_data: u32,
) {
    let (this, archive, base, reloc, depth) =
        (pass.this, pass.archive, pass.base, pass.reloc, pass.depth);
    let ty = e.mem.u8(member + 0xc);
    let member_offset = u32::from(e.mem.u16(member + 0x12));
    let pointer_out = u32::from(e.mem.u8(this.addr() + 0xc));
    match ty {
        0x1d => {
            let text = e.mem.u32(in_data);
            if text != 0 {
                typed_call!(
                    FAMILY,
                    0x00e0_3e20,
                    crate::havok::components::save_cstring(
                        e,
                        archive,
                        reloc,
                        Ptr::new(text),
                        member_offset.wrapping_add(base)
                    )
                );
            }
        }
        0x21 => {
            let text = e.mem.u32(in_data) & 0xffff_fffe;
            if text != 0 {
                typed_call!(
                    FAMILY,
                    0x00e0_3e20,
                    crate::havok::components::save_cstring(
                        e,
                        archive,
                        reloc,
                        Ptr::new(text),
                        member_offset.wrapping_add(base)
                    )
                );
            }
        }
        0x14 => save_extras_pointer_array(e, pass, member, member_in, in_data),
        0x16 | 0x17 | 0x1a => save_extras_array(e, pass, member, member_in, in_data),
        0x19 => {
            let class_in_member = typed_call!(
                FAMILY,
                0x00d8_6920,
                crate::havok::fields::hk_class_member_get_class(e, Ptr::new(member_in))
            );
            let class_out_member = typed_call!(
                FAMILY,
                0x00d8_6920,
                crate::havok::fields::hk_class_member_get_class(e, Ptr::new(member))
            );
            if class_in_member == 0 || class_out_member == 0 {
                return;
            }
            let count_in = typed_call!(
                FAMILY,
                0x00e0_3100,
                crate::havok::methods::calc_c_array_size(e, Ptr::new(member_in))
            );
            let count_out = typed_call!(
                FAMILY,
                0x00e0_3100,
                crate::havok::methods::calc_c_array_size(e, Ptr::new(member))
            );
            let count = typed_call!(
                FAMILY,
                0x00e0_49c0,
                crate::havok::methods::hkobjectcopier_get(e, count_in, count_out)
            );
            let mut i: i32 = 0;
            while i < count {
                let size_in = typed_call!(
                    FAMILY,
                    0x00d4_70d0,
                    crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class_in_member))
                ) as u32;
                let size_out = typed_call!(
                    FAMILY,
                    0x00d4_70d0,
                    crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class_out_member))
                ) as u32;
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00e0_3ea0,
                    save_extras(
                        e,
                        this,
                        Ptr::new(size_in.wrapping_mul(i as u32).wrapping_add(in_data)),
                        Ptr::new(class_in_member),
                        archive,
                        Ptr::new(class_out_member),
                        size_out
                            .wrapping_mul(i as u32)
                            .wrapping_add(member_offset)
                            .wrapping_add(base),
                        reloc,
                        depth,
                    )
                );
                i += 1;
            }
        }
        0x1b => {
            let class = e.mem.u32(in_data);
            if class == 0 {
                return;
            }
            typed_call!(
                FAMILY,
                0x00e0_4a00,
                crate::havok::memory_and_packfiles::hkobjectcopier_scene::hk_relocation_info_add_global(
                    e,
                    reloc,
                    member_offset.wrapping_add(base),
                    class,
                    SHARED_ARGUMENT,
                    1
                )
            );
            let position = archive_position(e, archive);
            add_local(
                e,
                reloc,
                member_offset.wrapping_add(pointer_out).wrapping_add(base),
                position,
            );
            let elements = e.mem.u32(in_data + 4);
            let mut i: i32 = 0;
            while i < e.mem.u32(in_data + 8) as i32 {
                let size = typed_call!(
                    FAMILY,
                    0x00d4_70d0,
                    crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class))
                ) as u32;
                typed_call!(
                    FAMILY,
                    0x00e0_36b0,
                    crate::havok::memory_and_packfiles::hkobjectcopier_agent::save_body(
                        e,
                        this,
                        Ptr::<()>::new(size.wrapping_mul(i as u32).wrapping_add(elements)),
                        Ptr::new(class),
                        archive,
                        Ptr::new(class)
                    )
                );
                i += 1;
            }
            i = 0;
            while i < e.mem.u32(in_data + 8) as i32 {
                let size = typed_call!(
                    FAMILY,
                    0x00d4_70d0,
                    crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class))
                ) as u32;
                let size_again = typed_call!(
                    FAMILY,
                    0x00d4_70d0,
                    crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class))
                ) as u32;
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00e0_3ea0,
                    save_extras(
                        e,
                        this,
                        Ptr::new(size_again.wrapping_mul(i as u32).wrapping_add(elements)),
                        Ptr::new(class),
                        archive,
                        Ptr::new(class),
                        size.wrapping_mul(i as u32).wrapping_add(position),
                        reloc,
                        depth,
                    )
                );
                i += 1;
            }
        }
        0x1c => {
            let count_in = typed_call!(
                FAMILY,
                0x00e0_3100,
                crate::havok::methods::calc_c_array_size(e, Ptr::new(member_in))
            );
            let count_out = typed_call!(
                FAMILY,
                0x00e0_3100,
                crate::havok::methods::calc_c_array_size(e, Ptr::new(member))
            );
            let count = typed_call!(
                FAMILY,
                0x00e0_49c0,
                crate::havok::methods::hkobjectcopier_get(e, count_in, count_out)
            );
            let pointer_in = u32::from(e.mem.u8(this.addr() + 8));
            let mut i: u32 = 0;
            let mut odd: u32 = 1;
            while (i as i32) < count {
                let first = e
                    .mem
                    .u32(in_data.wrapping_add(i.wrapping_mul(pointer_in).wrapping_mul(2)));
                let second = e
                    .mem
                    .u32(in_data.wrapping_add(odd.wrapping_mul(pointer_in)));
                if first != 0 {
                    typed_call!(
                        FAMILY,
                        0x00e0_4a00,
                        crate::havok::memory_and_packfiles::hkobjectcopier_scene::hk_relocation_info_add_global(
                            e,
                            reloc,
                            member_offset
                                .wrapping_add(base)
                                .wrapping_add(pointer_out.wrapping_mul(i).wrapping_mul(2)),
                            first,
                            second,
                            0
                        )
                    );
                }
                if second != 0 {
                    typed_call!(
                        FAMILY,
                        0x00e0_4a00,
                        crate::havok::memory_and_packfiles::hkobjectcopier_scene::hk_relocation_info_add_global(
                            e,
                            reloc,
                            member_offset
                                .wrapping_add(base)
                                .wrapping_add(pointer_out.wrapping_mul(odd)),
                            second,
                            SHARED_ARGUMENT,
                            0
                        )
                    );
                }
                odd = odd.wrapping_add(2);
                i += 1;
            }
        }
        0x13 => report_error(
            e,
            |_| vec![TEXT_TYPE_ZERO],
            3,
            0x641e_3e05,
            0x39e,
            Some(0x00e0_4834),
        ),
        1..=0x12 | 0x15 | 0x18 | 0x1e | 0x1f | 0x20 => {}
        _ => report_error(
            e,
            |_| vec![TEXT_UNKNOWN_MEMBER],
            3,
            0x641e_3e05,
            0x3a3,
            Some(0x00e0_4883),
        ),
    }
}

const SHARED_ARGUMENT: u32 = 0x0126_cae8;

const TEXT_TYPE_ZERO: u32 = 0x010e_a4b0;

fn add_local(e: &mut Engine, reloc: Ptr, from: u32, to: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00db_d820,
        crate::havok::binary_serialization::hkbinarypackfilewriter_link::add_local(
            e,
            crate::word_as(reloc),
            crate::word_as(from),
            crate::word_as(to)
        )
    );
}

fn archive_position(e: &mut Engine, archive: Ptr) -> u32 {
    let writer = typed_call!(
        FAMILY,
        0x00d6_0800,
        crate::havok::fields::hk_oarchive_get_stream_writer(e, archive)
    );
    e.vcall(writer, 0x20, &args![]).u32()
}

fn save_extras_array(e: &mut Engine, pass: &ExtrasPass, member: u32, member_in: u32, in_data: u32) {
    let ExtrasPass {
        this,
        archive,
        base,
        reloc,
        depth,
        frame,
    } = *pass;
    if e.mem.u32(in_data + 4) == 0 {
        return;
    }
    let subtype = e.mem.u8(member + 0xd);
    if subtype == 0 {
        return;
    }
    let member_offset = u32::from(e.mem.u16(member + 0x12));
    let pointer_out = u32::from(e.mem.u8(this.addr() + 0xc));
    let array_data = e.mem.u32(in_data);
    let count = e.mem.u32(in_data + 4) as i32;
    match subtype {
        0x14 => {
            let position = archive_position(e, archive);
            add_local(e, reloc, member_offset.wrapping_add(base), position);
            e.mem.set_u32(frame + EXTRAS_ZERO, 0);
            e.mem.set_u32(frame + EXTRAS_ZERO + 4, 0);
            let stride = typed_call!(
                FAMILY,
                0x00d8_6b40,
                crate::havok::geometry_vectors::hk_class_member_get_array_member_size(
                    e,
                    Ptr::new(member_in)
                )
            );
            if e.mem.u32(in_data + 4) as i32 > 0 {
                let mut offset: i32 = 0;
                let mut i: i32 = 0;
                loop {
                    let list = e.mem.u32(in_data);
                    let pointer = e.mem.u32(list.wrapping_add(offset as u32));
                    if pointer != 0 {
                        let writer = typed_call!(
                            FAMILY,
                            0x00d6_0800,
                            crate::havok::fields::hk_oarchive_get_stream_writer(e, archive)
                        );
                        let class = typed_call!(
                            FAMILY,
                            0x00d8_6920,
                            crate::havok::fields::hk_class_member_get_class(e, Ptr::new(member_in))
                        );
                        let position = e.vcall(writer, 0x20, &args![]).u32();
                        typed_call!(
                            FAMILY,
                            0x00e0_4a00,
                            crate::havok::memory_and_packfiles::hkobjectcopier_scene::hk_relocation_info_add_global(
                                e, reloc, position, pointer, class, 0
                            )
                        );
                    }
                    typed_call!(
                        FAMILY,
                        0x00d6_07b0,
                        crate::havok::methods::hk_oarchive_write_raw(
                            e,
                            archive,
                            Ptr::new(frame + EXTRAS_ZERO),
                            pointer_out
                        )
                    );
                    offset = offset.wrapping_add(stride);
                    i += 1;
                    if i >= e.mem.u32(in_data + 4) as i32 {
                        break;
                    }
                }
            }
        }
        0x1d | 0x21 => {
            let position = archive_position(e, archive);
            add_local(e, reloc, member_offset.wrapping_add(base), position);
            e.mem.set_u32(frame + EXTRAS_ZERO, 0);
            e.mem.set_u32(frame + EXTRAS_ZERO + 4, 0);
            let start = archive_position(e, archive);
            let mut i: i32 = 0;
            while i < e.mem.u32(in_data + 4) as i32 {
                typed_call!(
                    FAMILY,
                    0x00d6_07b0,
                    crate::havok::methods::hk_oarchive_write_raw(
                        e,
                        archive,
                        Ptr::new(frame + EXTRAS_ZERO),
                        pointer_out
                    )
                );
                i += 1;
            }
            i = 0;
            while i < e.mem.u32(in_data + 4) as i32 {
                let list = e.mem.u32(in_data);
                let mut text = e.mem.u32(list.wrapping_add(4 * i as u32));
                if subtype == 0x21 {
                    text &= 0xffff_fffe;
                }
                if text != 0 {
                    let offset = pointer_out.wrapping_mul(i as u32).wrapping_add(start);
                    typed_call!(
                        FAMILY,
                        0x00e0_3e20,
                        crate::havok::components::save_cstring(
                            e,
                            archive,
                            reloc,
                            Ptr::new(text),
                            offset
                        )
                    );
                }
                i += 1;
            }
        }
        0x19 => {
            let position = archive_position(e, archive);
            add_local(e, reloc, member_offset.wrapping_add(base), position);
            let class_in_member = typed_call!(
                FAMILY,
                0x00d8_6920,
                crate::havok::fields::hk_class_member_get_class(e, Ptr::new(member_in))
            );
            let class_out_member = typed_call!(
                FAMILY,
                0x00d8_6920,
                crate::havok::fields::hk_class_member_get_class(e, Ptr::new(member))
            );
            if class_in_member == 0 || class_out_member == 0 {
                return;
            }
            let mut i: i32 = 0;
            while i < e.mem.u32(in_data + 4) as i32 {
                let size = typed_call!(
                    FAMILY,
                    0x00d4_70d0,
                    crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class_in_member))
                ) as u32;
                typed_call!(
                    FAMILY,
                    0x00e0_36b0,
                    crate::havok::memory_and_packfiles::hkobjectcopier_agent::save_body(
                        e,
                        this,
                        Ptr::<()>::new(size.wrapping_mul(i as u32).wrapping_add(array_data)),
                        Ptr::new(class_in_member),
                        archive,
                        Ptr::new(class_out_member)
                    )
                );
                i += 1;
            }
            i = 0;
            while i < e.mem.u32(in_data + 4) as i32 {
                let size_out = typed_call!(
                    FAMILY,
                    0x00d4_70d0,
                    crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class_out_member))
                ) as u32;
                let size_in = typed_call!(
                    FAMILY,
                    0x00d4_70d0,
                    crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class_in_member))
                ) as u32;
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00e0_3ea0,
                    save_extras(
                        e,
                        this,
                        Ptr::new(size_in.wrapping_mul(i as u32).wrapping_add(array_data)),
                        Ptr::new(class_in_member),
                        archive,
                        Ptr::new(class_out_member),
                        size_out.wrapping_mul(i as u32).wrapping_add(position),
                        reloc,
                        depth,
                    )
                );
                i += 1;
            }
        }
        0x1c => {
            let position = archive_position(e, archive);
            add_local(e, reloc, member_offset.wrapping_add(base), position);
            let mut i: i32 = 0;
            while i < e.mem.u32(in_data + 4) as i32 {
                for lane in 0..4 {
                    e.mem.set_u32(frame + EXTRAS_ZERO + 4 * lane, 0);
                }
                typed_call!(
                    FAMILY,
                    0x00d6_0600,
                    crate::havok::display_streams::hk_oarchive_write_array_generic(
                        e,
                        archive,
                        Ptr::new(frame + EXTRAS_ZERO),
                        pointer_out as i32,
                        2u32 as i32
                    )
                );
                i += 1;
            }
            let mut i: i32 = 0;
            while i < e.mem.u32(in_data + 4) as i32 {
                let list = e.mem.u32(in_data);
                let first = e.mem.u32(list.wrapping_add(8 * i as u32));
                let offset = pointer_out.wrapping_mul(i as u32).wrapping_mul(2);
                if first != 0 {
                    let second = e.mem.u32(list.wrapping_add(8 * i as u32) + 4);
                    typed_call!(
                        FAMILY,
                        0x00e0_4a00,
                        crate::havok::memory_and_packfiles::hkobjectcopier_scene::hk_relocation_info_add_global(
                            e,
                            reloc,
                            position.wrapping_add(offset),
                            first,
                            second,
                            0
                        )
                    );
                }
                let list = e.mem.u32(in_data);
                let second = e.mem.u32(list.wrapping_add(8 * i as u32) + 4);
                if second != 0 {
                    typed_call!(
                        FAMILY,
                        0x00e0_4a00,
                        crate::havok::memory_and_packfiles::hkobjectcopier_scene::hk_relocation_info_add_global(
                            e,
                            reloc,
                            pointer_out.wrapping_add(offset).wrapping_add(position),
                            second,
                            SHARED_ARGUMENT,
                            0
                        )
                    );
                }
                i += 1;
            }
        }
        _ => {
            let position = archive_position(e, archive);
            add_local(e, reloc, member_offset.wrapping_add(base), position);
            let pointer = e.mem.u32(in_data);
            if subtype == 0x1e {
                typed_call!(
                    FAMILY,
                    0x00e0_3300,
                    crate::havok::vehicle_meshes::write_ulong_array(
                        e,
                        Ptr::new(pointer),
                        count,
                        archive,
                        pointer_out as i32
                    )
                );
            } else {
                let element_size = typed_call!(
                    FAMILY,
                    0x00d8_6b40,
                    crate::havok::geometry_vectors::hk_class_member_get_array_member_size(
                        e,
                        Ptr::new(member)
                    )
                ) as u32;
                typed_call!(
                    FAMILY,
                    0x00e0_3170,
                    crate::havok::memory_and_packfiles::hkobjectcopier_agent::write_pod_array(
                        e,
                        u32::from(subtype),
                        count,
                        element_size,
                        archive,
                        Ptr::new(pointer)
                    )
                );
            }
        }
    }
}

fn save_extras_pointer_array(
    e: &mut Engine,
    pass: &ExtrasPass,
    member: u32,
    member_in: u32,
    in_data: u32,
) {
    let (this, archive, base, reloc) = (pass.this, pass.archive, pass.base, pass.reloc);
    let count_out = typed_call!(
        FAMILY,
        0x00e0_3100,
        crate::havok::methods::calc_c_array_size(e, Ptr::new(member))
    );
    let count_in = typed_call!(
        FAMILY,
        0x00e0_3100,
        crate::havok::methods::calc_c_array_size(e, Ptr::new(member_in))
    );
    let count = typed_call!(
        FAMILY,
        0x00e0_49c0,
        crate::havok::methods::hkobjectcopier_get(e, count_in, count_out)
    );
    let count_in = typed_call!(
        FAMILY,
        0x00e0_3100,
        crate::havok::methods::calc_c_array_size(e, Ptr::new(member_in))
    );
    let size = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_6980, crate::havok::class_and_stream_ops::hkclassmember_service::hk_class_member_get_size_in_bytes(e,crate::word_as(Ptr::<()>::new(member_in))); registers Ptr::<()>::new(member_in)).i32();
    let stride = size / count_in;
    let mut pointer = in_data;
    let mut i: i32 = 0;
    if count <= 0 {
        return;
    }
    while i < count {
        let value = e.mem.u32(pointer);
        if value != 0 {
            let offset = u32::from(e.mem.u8(this.addr() + 0xc))
                .wrapping_mul(i as u32)
                .wrapping_add(u32::from(e.mem.u16(member + 0x12)));
            if e.mem.u8(member + 0xd) == 2 {
                typed_call!(
                    FAMILY,
                    0x00e0_3e20,
                    crate::havok::components::save_cstring(
                        e,
                        archive,
                        reloc,
                        Ptr::new(value),
                        offset.wrapping_add(base)
                    )
                );
            } else {
                let class = typed_call!(
                    FAMILY,
                    0x00d8_6920,
                    crate::havok::fields::hk_class_member_get_class(e, Ptr::new(member))
                );
                typed_call!(
                    FAMILY,
                    0x00e0_4a00,
                    crate::havok::memory_and_packfiles::hkobjectcopier_scene::hk_relocation_info_add_global(
                        e,
                        reloc,
                        offset.wrapping_add(base),
                        value,
                        class,
                        0
                    )
                );
            }
        }
        pointer = pointer.wrapping_add(stride as u32);
        i += 1;
    }
}

const EXTRAS_ZERO: u32 = 0x00;

// Typed from 00e03170
pub fn write_pod_array(
    e: &mut Engine,
    member_type: u32,
    count: i32,
    element_size: u32,
    archive: Ptr,
    data: Ptr,
) {
    let (size, count) = match member_type {
        0x0c..=0x12 => (4, count.wrapping_mul((element_size >> 2) as i32)),
        1..=0x0b | 0x20 => (element_size, count),
        _ => {
            report_error(
                e,
                |_| vec![TEXT_UNKNOWN_POD_ARRAY],
                3,
                0x747e_1e03,
                0xfb,
                Some(0x00e0_31fa),
            );
            return;
        }
    };
    typed_call!(
        FAMILY,
        0x00d6_0600,
        crate::havok::display_streams::hk_oarchive_write_array_generic(
            e,
            archive,
            data,
            size as i32,
            count
        )
    );
}

// Typed from 00e03360
pub fn pad_up(e: &mut Engine, alignment: u32, writer: Ptr) {
    let position = e.vcall(writer.addr(), 0x20, &args![]).u32();
    with_temp_zero_buffer(e, alignment, |e, data| {
        let misalignment = alignment.wrapping_sub(1) & position;
        if misalignment != 0 {
            e.vcall(
                writer.addr(),
                0x10,
                &args![data, alignment.wrapping_sub(misalignment)],
            );
        }
    });
}

// Typed from 00e03460
pub fn write_zero(e: &mut Engine, this: Ptr, archive: Ptr, member: Ptr) {
    let ty = e.mem.u8(member.addr() + 0xc);
    let pointer_size = u32::from(e.mem.u8(this.addr() + 0xc));
    let mut size: u32 = 0;
    match ty {
        1..=0x12 | 0x18 | 0x1f | 0x20 => {
            size = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_6980, crate::havok::class_and_stream_ops::hkclassmember_service::hk_class_member_get_size_in_bytes(e,crate::word_as(member)); registers member).i32() as u32;
        }
        0x14 | 0x15 | 0x1e => {
            size = (typed_call!(
                FAMILY,
                0x00e0_3100,
                crate::havok::methods::calc_c_array_size(e, member)
            ) as u32)
                .wrapping_mul(pointer_size);
        }
        0x16 | 0x17 | 0x1a | 0x1b => {
            if ty == 0x1b {
                size = pointer_size;
            }
            size = size.wrapping_add(pointer_size).wrapping_add(4);
            if ty == 0x16 {
                e.with_stack(0x200, |e, zeros| {
                    typed_call!(
                        FAMILY,
                        0x00d6_07b0,
                        crate::havok::methods::hk_oarchive_write_raw(e, archive, zeros, size)
                    );
                });
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d6_0960,
                    crate::havok::display_streams::hk_oarchive_write32u(
                        e,
                        crate::word_as(archive),
                        crate::word_as(0x8000_0000u32)
                    )
                );
                return;
            }
        }
        0x19 => {
            let class = typed_call!(
                FAMILY,
                0x00d8_6910,
                crate::havok::fields::hk_class_member_get_struct_class(e, member)
            );
            let object_size = typed_call!(
                FAMILY,
                0x00d4_70d0,
                crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class))
            ) as u32;
            size = object_size.wrapping_mul(typed_call!(
                FAMILY,
                0x00e0_3100,
                crate::havok::methods::calc_c_array_size(e, member)
            ) as u32);
        }
        0x1c => {
            size = (typed_call!(
                FAMILY,
                0x00e0_3100,
                crate::havok::methods::calc_c_array_size(e, member)
            ) as u32)
                .wrapping_mul(pointer_size);
            size = size.wrapping_add(size);
        }
        _ => {
            report_error(
                e,
                |_| vec![TEXT_UNKNOWN_TYPE],
                3,
                0x5ef4_e5a4,
                0xa8,
                Some(0x00e0_3586),
            );
        }
    }
    with_temp_zero_buffer(e, size, |e, data| {
        typed_call!(
            FAMILY,
            0x00d6_07b0,
            crate::havok::methods::hk_oarchive_write_raw(e, archive, Ptr::new(data), size)
        );
    });
}

// Typed from 00e036b0
pub fn save_body(
    e: &mut Engine,
    this: Ptr,
    data_in: Ptr,
    class_in: Ptr,
    archive: Ptr,
    class_out: Ptr,
) -> u32 {
    let writer = typed_call!(
        FAMILY,
        0x00d6_0800,
        crate::havok::fields::hk_oarchive_get_stream_writer(e, archive)
    );
    let start = e.vcall(writer, 0x20, &args![]).u32();
    e.with_stack(BODY_FRAME_SIZE, |e, frame| {
        let pass = BodyPass {
            this,
            class_in,
            archive,
            class_out,
            frame: frame.addr(),
        };
        let mut index: i32 = 0;
        if engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f00, crate::havok::class_metadata::reflection_havok::hk_class_get_num_members(e,crate::word_as(class_out)); registers class_out).i32() > 0
        {
            loop {
                let member = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f20, crate::havok::class_metadata::reflection_havok::hk_class_get_member(e,crate::word_as(class_out),crate::word_as(index)); registers class_out, index).u32();
                let offset = u32::from(e.mem.u16(member + 0x12)).wrapping_add(start);
                e.vcall(writer, 0x1c, &args![offset, 0u32]);
                save_body_one(e, &pass, writer, index, member, data_in.addr());
                index += 1;
                if index
                    >= engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f00, crate::havok::class_metadata::reflection_havok::hk_class_get_num_members(e,crate::word_as(class_out)); registers class_out).i32()
                {
                    break;
                }
            }
        }
    });
    let writer = typed_call!(
        FAMILY,
        0x00d6_0800,
        crate::havok::fields::hk_oarchive_get_stream_writer(e, archive)
    );
    let object_size = typed_call!(
        FAMILY,
        0x00d4_70d0,
        crate::havok::fields::hk_class_get_object_size(e, class_out)
    ) as u32;
    e.vcall(writer, 0x1c, &args![object_size.wrapping_add(start), 0u32]);
    start
}

// Typed from 00e03ea0
#[allow(clippy::too_many_arguments)] // Preserve the upstream calling convention.
pub fn save_extras(
    e: &mut Engine,
    this: Ptr,
    data: Ptr,
    class_in: Ptr,
    archive: Ptr,
    class_out: Ptr,
    base: u32,
    reloc: Ptr,
    depth: u32,
) {
    if depth == 0 {
        let name = typed_call!(
            FAMILY,
            0x00d4_6d40,
            crate::havok::fields::hk_class_get_name(e, class_out)
        );
        let array = reloc.addr() + 0x18;
        grow_if_full(e, array, 8);
        let size = e.mem.u32(array + 4);
        let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(8));
        e.mem.set_u32(slot, base);
        e.mem.set_u32(slot + 4, name);
        e.mem.set_u32(array + 4, size.wrapping_add(1));
    }
    e.with_stack(EXTRAS_FRAME_SIZE, |e, frame| {
        let pass = ExtrasPass {
            this,
            archive,
            base,
            reloc,
            depth: depth.wrapping_add(1),
            frame: frame.addr(),
        };
        let mut index: i32 = 0;
        if engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f00, crate::havok::class_metadata::reflection_havok::hk_class_get_num_members(e,crate::word_as(class_out)); registers class_out).i32() <= 0
        {
            return;
        }
        loop {
            let member = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f20, crate::havok::class_metadata::reflection_havok::hk_class_get_member(e,crate::word_as(class_out),crate::word_as(index)); registers class_out, index).u32();
            let name = e.mem.u32(member);
            let member_in = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6fe0, crate::havok::class_metadata::reflection_havok::hk_class_get_member_by_name(e,crate::word_as(class_in),crate::word_as(name)); registers class_in, name).u32();
            if member_in != 0 {
                let in_data = u32::from(e.mem.u16(member_in + 0x12)).wrapping_add(data.addr());
                let compatible = e.vcall(this.addr(), 0x10, &args![member_in, member]).u32();
                let skipped =
                    e.mem.u8(this.addr() + 0x10) & 2 != 0 && e.mem.u16(member + 0x10) & 0x400 != 0;
                if compatible != 0 && !skipped {
                    save_extras_member(e, &pass, member, member_in, in_data);
                    let writer = typed_call!(
                        FAMILY,
                        0x00d6_0800,
                        crate::havok::fields::hk_oarchive_get_stream_writer(e, archive)
                    );
                    typed_call!(
                        FAMILY,
                        0x00db_cdd0,
                        crate::havok::binary_serialization::hkbinarypackfilewriter_link::pad_up(e, 0x10, writer)
                    );
                }
            }
            index += 1;
            if index
                >= engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f00, crate::havok::class_metadata::reflection_havok::hk_class_get_num_members(e,crate::word_as(class_out)); registers class_out).i32()
            {
                break;
            }
        }
    });
}
