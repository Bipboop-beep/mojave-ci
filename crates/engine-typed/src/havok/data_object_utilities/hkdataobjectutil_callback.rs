use super::Copier;
use super::HkArrayBase;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ARRAY_ACCESSORS: SimpleAccessors = SimpleAccessors {
    as_int: ARRAY_VALUE_AS_INT,
    as_real: ARRAY_VALUE_AS_REAL,
    as_vec: ARRAY_VALUE_AS_VEC,
    as_object: ARRAY_VALUE_AS_OBJECT,
    as_string: ARRAY_VALUE_AS_STRING,
};

#[allow(clippy::too_many_arguments)] // Preserve the upstream calling convention.
fn fill_native_simple_member(
    e: &mut Engine,
    this: Ptr<Copier>,
    accessors: &SimpleAccessors,
    target: u32,
    subtype: u32,
    value: Ptr,
    member_class: u32,
    flag: u32,
) -> u32 {
    match subtype {
        1 => {
            let number = e.call(accessors.as_int, &args![value]).u32();
            e.mem.set_u8(target, u8::from(number != 0));
            0
        }
        2..=4 => {
            let number = e.call(accessors.as_int, &args![value]).u32();
            e.mem.set_u8(target, number.to_le_bytes()[0]);
            0
        }
        5 | 6 => {
            let number = e.call(accessors.as_int, &args![value]).u32();
            e.mem.set_u16(
                target,
                u16::from_le_bytes([number.to_le_bytes()[0], number.to_le_bytes()[1]]),
            );
            0
        }
        7 | 8 | 0x1e => {
            let number = e.call(accessors.as_int, &args![value]).u32();
            e.mem.set_u32(target, number);
            0
        }
        9 | 10 => {
            let number = e.call(accessors.as_int, &args![value]).i32();
            e.mem.set_i32(target, number);
            e.mem.set_i32(target + 4, number >> 31);
            0
        }
        0xb => {
            let real = e.call(accessors.as_real, &args![value]).f32();
            e.mem.set_f32(target, x87_quiet(real));
            0
        }
        0xc | 0xd => {
            let vector = e.call(accessors.as_vec, &args![value, 4u32]).u32();
            copy_bytes(e, target, vector, 16);
            0
        }
        0xe => {
            let vector = e.call(accessors.as_vec, &args![value, 0xcu32]).u32();
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c6_cd00,
                crate::havok::character_controller::fn_00c6cd00(
                    e,
                    crate::word_as(target),
                    crate::word_as(vector)
                )
            );
            0
        }
        0xf | 0x10 => {
            let vector = e.call(accessors.as_vec, &args![value, 0xcu32]).u32();
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c6_cd30,
                crate::havok::character_controller::fn_00c6cd30(
                    e,
                    crate::word_as(target),
                    crate::word_as(vector)
                )
            );
            0
        }
        0x11 => {
            let vector = e.call(accessors.as_vec, &args![value, 0x10u32]).u32();
            typed_call!(
                FAMILY,
                0x00dc_3710,
                crate::havok::object_patches::copy_matrix(e, Ptr::new(target), Ptr::new(vector))
            );
            0
        }
        0x12 => {
            let vector = e.call(accessors.as_vec, &args![value, 0x10u32]).u32();
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c6_cd60,
                crate::havok::character_controller::fn_00c6cd60(
                    e,
                    crate::word_as(target),
                    crate::word_as(vector)
                )
            );
            0
        }
        0x14 => {
            if member_class == 0 {
                return 0;
            }
            e.with_stack(0xc, |e, frame| {
                let object = frame.addr();
                let pair = frame.addr() + 4;
                e.call(accessors.as_object, &args![value, object]);
                if typed_call!(
                    FAMILY,
                    0x00db_a980,
                    crate::havok::hkdataobject_b::hk_data_object_is_null(e, Ptr::new(object))
                ) {
                    typed_call!(
                        FAMILY,
                        0x00db_a7f0,
                        crate::havok::hkdataobject_a::hk_data_object_destructor(
                            e,
                            Ptr::new(object)
                        )
                    );
                    return 0;
                }
                engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_4430, crate::havok::data_object_utilities::hkdataobjectutil_geometry::copier_find_or_copy(e,crate::word_as(this),crate::word_as(pair),crate::word_as(object),crate::word_as(flag)));
                let native = e.mem.u32(pair);
                if native == 0 {
                    typed_call!(
                        FAMILY,
                        0x00db_a7f0,
                        crate::havok::hkdataobject_a::hk_data_object_destructor(
                            e,
                            Ptr::new(object)
                        )
                    );
                    return 1;
                }
                e.mem.set_u32(target, native);
                typed_call!(
                    FAMILY,
                    0x00db_a7f0,
                    crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(object))
                );
                0
            })
        }
        0x19 => {
            if member_class == 0 {
                return 0;
            }
            e.with_stack(4, |e, object| {
                let converted = e.call(accessors.as_object, &args![value, object]);
                let failed = engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_2d60, crate::havok::object_patches::copier_fill_native_members(e,crate::word_as(this),crate::word_as(target),crate::word_as(converted.ptr::<()>())); registers this, target, converted.ptr::<()>())
                    .u32()
                    == 1;
                typed_call!(
                    FAMILY,
                    0x00db_a7f0,
                    crate::havok::hkdataobject_a::hk_data_object_destructor(e, object)
                );
                u32::from(failed)
            })
        }
        0x1c => {
            if e.get(this, Copier::flag) != 0 {
                return 1;
            }
            e.with_stack(0xc, |e, frame| {
                let object = frame.addr();
                let pair = frame.addr() + 4;
                e.call(accessors.as_object, &args![value, object]);
                if !typed_call!(
                    FAMILY,
                    0x00db_a980,
                    crate::havok::hkdataobject_b::hk_data_object_is_null(e, Ptr::new(object))
                ) {
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_4430, crate::havok::data_object_utilities::hkdataobjectutil_geometry::copier_find_or_copy(e,crate::word_as(this),crate::word_as(pair),crate::word_as(object),crate::word_as(flag)));
                    let native = e.mem.u32(pair);
                    if native == 0 {
                        typed_call!(
                            FAMILY,
                            0x00db_a7f0,
                            crate::havok::hkdataobject_a::hk_data_object_destructor(
                                e,
                                Ptr::new(object)
                            )
                        );
                        return 1;
                    }
                    let class = e.mem.u32(pair + 4);
                    e.mem.set_u32(target, native);
                    e.mem.set_u32(target + 4, class);
                }
                typed_call!(
                    FAMILY,
                    0x00db_a7f0,
                    crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(object))
                );
                0
            })
        }
        0x1d => {
            if e.get(this, Copier::flag) != 0 {
                return 1;
            }
            let mut copy = 0u32;
            if e.call(accessors.as_string, &args![value]).u32() != 0 {
                let string = e.call(accessors.as_string, &args![value]).u32();
                copy = typed_call!(
                    FAMILY,
                    0x00cb_1410,
                    crate::havok::entity_simulation::hk_string_str_dup(e, string)
                );
                push_package_string(e, this, copy);
            }
            e.mem.set_u32(target, copy);
            0
        }
        0x20 => {
            let real = e.call(accessors.as_real, &args![value]).f32();
            e.mem.set_u16(
                target,
                u16::from_le_bytes(x87_quiet(real).to_le_bytes()[2..].try_into().unwrap()),
            );
            0
        }
        0x21 => {
            let mut copy = 0u32;
            if e.call(accessors.as_string, &args![value]).u32() != 0 {
                let string = e.call(accessors.as_string, &args![value]).u32();
                copy = typed_call!(
                    FAMILY,
                    0x00cb_1410,
                    crate::havok::entity_simulation::hk_string_str_dup(e, string)
                );
                push_package_string(e, this, copy);
            }
            e.mem.set_u32(target, copy);
            if e.get(this, Copier::flag) != 0 {
                e.mem.set_u32(target, copy | 1);
            }
            0
        }
        _ => 1,
    }
}

const ARRAY_VALUE_AS_INT: u32 = 0x00db_ac90;

const ARRAY_VALUE_AS_OBJECT: u32 = 0x00db_aca0;

const ARRAY_VALUE_AS_REAL: u32 = 0x00db_ac80;

const ARRAY_VALUE_AS_STRING: u32 = 0x00db_ac70;

const ARRAY_VALUE_AS_VEC: u32 = 0x00db_ac50;

struct SimpleAccessors {
    as_int: u32,
    as_real: u32,
    as_vec: u32,
    as_object: u32,
    as_string: u32,
}

fn copy_bytes(e: &mut Engine, destination: u32, source: u32, bytes: u32) {
    let data = e.mem.bytes(source, bytes);
    e.mem.write(destination, &data);
}

fn push_package_string(e: &mut Engine, this: Ptr<Copier>, copy: u32) {
    let packfile = e.get(this, Copier::packfile).addr();
    let strings: Ptr<HkArrayBase> = Ptr::new(packfile.wrapping_add(0x34));
    let allocator = router_allocator(e, 0x10);
    let size = e.get(strings, HkArrayBase::m_size);
    let capacity = e.get(strings, HkArrayBase::m_capacityAndFlags) & CAPACITY_MASK;
    if size as u32 == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), strings.cast(), 4u32 as i32)
        );
    }
    let size = e.get(strings, HkArrayBase::m_size);
    let data = e.get(strings, HkArrayBase::m_data).addr();
    e.mem
        .set_u32(data.wrapping_add((size as u32).wrapping_mul(4)), copy);
    e.set(strings, HkArrayBase::m_size, size.wrapping_add(1));
}

const CAPACITY_MASK: u32 = 0x3fff_ffff;

fn router_allocator(e: &mut Engine, field: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + field)
}

const OBJECT_ACCESSORS: SimpleAccessors = SimpleAccessors {
    as_int: OBJECT_VALUE_AS_INT,
    as_real: OBJECT_VALUE_AS_REAL,
    as_vec: OBJECT_VALUE_AS_VEC,
    as_object: OBJECT_VALUE_AS_OBJECT,
    as_string: OBJECT_VALUE_AS_STRING,
};

const OBJECT_VALUE_AS_INT: u32 = 0x00db_a990;

const OBJECT_VALUE_AS_OBJECT: u32 = 0x00db_a9d0;

const OBJECT_VALUE_AS_REAL: u32 = 0x00db_aa00;

const OBJECT_VALUE_AS_STRING: u32 = 0x00db_a9c0;

const OBJECT_VALUE_AS_VEC: u32 = 0x00db_a9a0;

// Typed from 00dc4a80
pub fn copier_fill_native_simple_member_array_value(
    e: &mut Engine,
    this: Ptr<Copier>,
    target: u32,
    subtype: u32,
    value: Ptr,
    member_class: u32,
    flag: u32,
) -> u32 {
    fill_native_simple_member(
        e,
        this,
        &ARRAY_ACCESSORS,
        target,
        subtype,
        value,
        member_class,
        flag,
    )
}

// Typed from 00dc4fa0
pub fn copier_fill_native_simple_member_object_value(
    e: &mut Engine,
    this: Ptr<Copier>,
    target: u32,
    subtype: u32,
    value: Ptr,
    member_class: u32,
    flag: u32,
) -> u32 {
    fill_native_simple_member(
        e,
        this,
        &OBJECT_ACCESSORS,
        target,
        subtype,
        value,
        member_class,
        flag,
    )
}
