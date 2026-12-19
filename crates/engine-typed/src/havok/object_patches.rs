//! Job queues, resource containers and native data patching.
use self::append_text as say;
use super::agents::profile_record;
use super::components::{
    component_release_semaphore as release_semaphore,
    component_router_allocator_2 as utility_router_allocator,
};
use super::convex_transform_shape::copy_bytes;
use super::height_field_bv_tree::{
    allocator as heap_allocator, allocator as patch_router_allocator, allocator as router_allocator,
};
use super::hkpworld_e::{low_byte, low_word};
use engine_core::prelude::*;
layout! {

    pub struct HkDataWorldNative: 0x28 {

        0x04 memory_size: u16,
        0x06 reference_count: u16,


        0x08 class_registry: Ptr,

        0x0c instance_registry: Ptr,

        0x10 classes: Inline<ClassMap>,

        0x20 contents: Ptr,

        0x24 contents_class: Ptr,
    }

    pub struct ClassMap: 0x10 {}

    pub struct HkDataClassNative: 0x14 {
        0x04 memory_size: u16,
        0x06 external_count: u16,
        0x08 reference_count: u32,

        0x0c class: Ptr,

        0x10 world: Ptr<HkDataWorldNative>,
    }

    pub struct HkDataObjectNative: 0x18 {
        0x04 memory_size: u16,
        0x06 external_count: u16,
        0x08 reference_count: u32,

        0x0c object: Ptr,

        0x10 class: Ptr,
        0x14 world: Ptr<HkDataWorldNative>,
    }

    pub struct HkDataArrayNative: 0x2c {
        0x04 memory_size: u16,
        0x06 external_count: u16,
        0x08 reference_count: u32,
        0x0c world: Ptr<HkDataWorldNative>,

        0x10 data: Ptr,
        0x14 count: u32,

        0x18 stride: u32,

        0x1c member_type: u32,

        0x20 class: Ptr,


        0x24 element_type: u32,

        0x28 tuple_size: u32,
    }
}
layout! {

    pub struct HkClassMember: 0x18 {

        0x00 m_name: u32,

        0x08 m_enum: u32,

        0x0c m_type: u8,

        0x0d m_subtype: u8,

        0x10 m_flags: u16,

        0x12 m_offset: u16,
    }



    pub struct Copier: 0x30 {


        0x00 registry: Ptr,

        0x04 packfile: Ptr,


        0x08 flag: u32,

        0x0c native_references: Inline<HkMapBase>,

        0x18 objects: Inline<HkMapBase>,

        0x24 in_progress: Inline<HkArrayBase>,
    }



    pub struct Cloner: 0x14 {


        0x00 destination: Ptr,

        0x04 source: Ptr,


        0x08 objects: Inline<HkMapBase>,
    }



    pub struct MemberInfo: 0x14 {

        0x00 name: u32,


        0x08 type_word: u32,

        0x0c class: u32,

        0x10 tuple_size: u32,
    }
}
struct MessageStream {
    stream: u32,
    buffer: u32,
}
struct SimpleAccessors {
    as_int: u32,
    as_real: u32,
    as_vec: u32,
    as_object: u32,
    as_string: u32,
}
#[derive(Clone, Copy)]
enum NativeStore {
    Bool,
    Byte,
    Word,
    Dword,
    Qword,
    Float,
    Half,
    Vector,
    Matrix { convert: u32, floats: u32 },
    Matrix4,
}
layout! {pub struct HkArrayBase: 0xC {

    0x00 m_data: Ptr,

    0x04 m_size: i32,

    0x08 m_capacityAndFlags: u32,
}}
layout! {pub struct HkMapBase: 0xC {

    0x00 m_elem: u32,


    0x04 m_numElems: u32,

    0x08 m_hashMod: i32,
}}
const ACCESSOR_CONSTRUCT: u32 = 0x00d8_7180;
const ARRAY_ACCESSORS: SimpleAccessors = SimpleAccessors {
    as_int: ARRAY_VALUE_AS_INT,
    as_real: ARRAY_VALUE_AS_REAL,
    as_vec: ARRAY_VALUE_AS_VEC,
    as_object: ARRAY_VALUE_AS_OBJECT,
    as_string: ARRAY_VALUE_AS_STRING,
};
const ARRAY_VALUE_AS_INT: u32 = 0x00db_ac90;
const ARRAY_VALUE_AS_OBJECT: u32 = 0x00db_aca0;
const ARRAY_VALUE_AS_REAL: u32 = 0x00db_ac80;
const ARRAY_VALUE_AS_STRING: u32 = 0x00db_ac70;
const ARRAY_VALUE_AS_VEC: u32 = 0x00db_ac50;
const ATTRIBUTE_NAME: u32 = 0x010c_da84;
const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
const BASE_VTABLE: u32 = 0x0102_e388;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const CLASS_CHAIN_CONTAINS: u32 = 0x00d4_6d80;
const CONVERT_MATRIX_3: u32 = 0x00c6_cd00;
const CONVERT_MATRIX_3_B: u32 = 0x00c6_cd30;
const CONVERT_MATRIX_4: u32 = 0x00c6_cd60;
const DATA_ARRAY_ELEMENT: u32 = 0x00db_ab90;
const DATA_ARRAY_ELEMENT_OV2: u32 = 0x00db_abb0;
const DATA_CLASS_GET_PARENT: u32 = 0x00db_a6a0;
const DEFAULT_FINISH_HOOK: u32 = 0x00d0_4570;
const DEFAULT_POP_HOOK: u32 = 0x00d0_4550;
const DEFAULT_TYPE_HOOK_A: u32 = 0x00d0_43d0;
const DEFAULT_TYPE_HOOK_B: u32 = 0x00d0_43e0;
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
const EMPTY_CAPACITY: u32 = 0x8000_0000;
const ERROR_OBJECT: u32 = 0x0126_8360;
const ERROR_REPORTER: u32 = 0x0126_8360;
const HASH_MULTIPLIER: u32 = 0x9e37_79b1;
const JOB_BYTES: u32 = 0x80;
const JOB_TYPE_LABELS: [u32; 11] = [
    0x010c_c568, // "TtPhysics"
    0x010c_c568, // "TtPhysics"
    0x010c_ce10, // "TtCollision Query"
    0x010c_ce00, // "TtRayCast Query"
    0x010c_cdf4, // "TtAnimation"
    0x010c_cde8, // "TtBehavior"
    0x010c_cde0, // "TtCloth"
    0x010c_cdd0, // "TtPathfinding"
    LABEL_UNKNOWN_JOBS,
    0x010c_cdbc, // "TtCharacter Proxy"
    0x010c_cdb0, // "TtUserJob"
];
const LABEL_ADD_JOB_BATCH: u32 = 0x010c_cd60;
const LABEL_END: u32 = 0x010c_41f8;
const LABEL_FINISH_JOB: u32 = 0x010c_cd84;
const LABEL_GET_NEXT_JOB: u32 = 0x010c_cd90;
const LABEL_NO_JOB_AVAILABLE: u32 = 0x010c_cd70;
const LABEL_UNKNOWN_JOBS: u32 = 0x010c_cda0;
const LARGE_SLOT_SIZE: u32 = 16;
const LOGGER_GLOBAL: u32 = 0x0126_8360;
const MAP_RESERVE: u32 = 0x00cb_1fe0;
const MEMBER_INFO_SIZE: u32 = 0x14;
const MEMBER_TYPE_TABLE: u32 = 0x010d_6b98;
const MEMORY_CONTAINER_VTABLE: u32 = 0x010e_b2c4;
const MEMORY_HANDLE_VTABLE: u32 = 0x010e_b288;
const MESSAGE_HEAD: u32 = 0x010d_6c48;
const MESSAGE_TAIL: u32 = 0x010d_6c70;
const NOT_OWNED: u32 = 0x8000_0000;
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
const OBJECT_VTABLE: u32 = 0x010d_6334;
const QUEUE_CAPACITY_MASK: u32 = 0x3fff_ffff;
const REGISTRY_SINGLETON: u32 = 0x0126_8b08;
const RESOURCE_CONSTRUCT: u32 = 0x00e0_4f10;
const RESOURCE_FILE_NAME: u32 = 0x010e_b1c4;
const RINGS_OFFSET: u32 = 0x2c;
const RING_BYTES: u32 = 0x14;
const SMALL_SLOT_SIZE: u32 = 12;
const SOURCE_FILE: u32 = 0x010d_6c24;
const SOURCE_FILE_NAME: u32 = 0x010d_6394;
const STREAM_APPEND_STRING_PTR: u32 = 0x00cc_05a0;
const STRING_MAP_GET_OR_INSERT: u32 = 0x00d8_7600;
const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;
const TEXT_CANNOT_FIND_MEMBER: u32 = 0x010e_b1ac;
const TEXT_CANNOT_PARENT: u32 = 0x010e_b23c;
const TEXT_CANNOT_SET_CONTENTS: u32 = 0x010d_6544;
const TEXT_CIRCULAR: u32 = 0x010e_b254;
const TEXT_CLASS_MISMATCH: u32 = 0x010e_b20c;
const TEXT_CLASS_MISMATCH_MIDDLE: u32 = 0x010e_b234;
const TEXT_CLASS_OPEN: u32 = 0x010d_64d0;
const TEXT_IGNORE_OBJECT: u32 = 0x010d_64bc;
const TEXT_NOT_A_STRUCT: u32 = 0x010e_b1ec;
const TEXT_NOT_REGISTERED_IGNORE: u32 = 0x010d_656c;
const TEXT_NOT_REGISTERED_PROVIDED: u32 = 0x010d_64dc;
const TEXT_PARENT_TO: u32 = 0x010e_b24c;
const THREAD_INDEX_SLOT: u32 = 0x0126_87c8;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const TLS_SET_VALUE: u32 = 0x00fd_f04c;
const U64_MAP_RESERVE: u32 = 0x00cb_2030;
const UTILITY_ADD_REFERENCE: u32 = 0x00c9_0510;
const UTILITY_CLASS_GET_DECLARED_MEMBER: u32 = 0x00d4_6f80;
const UTILITY_MEMBER_GET_ATTRIBUTE: u32 = 0x00d8_6960;
const UTILITY_REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const WORLD_VTABLE: u32 = 0x010d_6518;

fn add_reference_if_set(e: &mut Engine, object: u32) {
    if object != 0 {
        e.call(UTILITY_ADD_REFERENCE, &args![object]);
    }
}

fn alloc_elements(e: &mut Engine, dest: Ptr<HkArrayBase>, array: Ptr, element_size: u32) {
    let count = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00db_ac00,
        crate::havok::hkdataobject_c::hk_data_array_get_size(e, crate::word_as(array))
    );
    e.set(dest, HkArrayBase::m_size, count);
    let allocator = utility_router_allocator(e, 0x10);
    let (block, granted) = e.with_stack(4, |e, request| {
        e.mem
            .set_i32(request.addr(), count.wrapping_mul(element_size as i32));
        let block = e.vcall(allocator, 0xc, &args![request]).u32();
        (block, e.mem.i32(request.addr()))
    });
    e.set(dest, HkArrayBase::m_size, granted / element_size as i32);
    e.set(dest, HkArrayBase::m_data, Ptr::new(block));
}

pub(in crate::havok) fn allocate(e: &mut Engine, size: u32) -> u32 {
    let allocator = router_allocator(e);
    e.vcall(allocator, 4, &args![size]).u32()
}

fn append_int(e: &mut Engine, stream: u32, value: u32) -> u32 {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0280,
        crate::havok::display_streams::insert_signed_word(
            e,
            crate::word_as(stream),
            crate::word_as(value)
        )
    ))
    .u32()
}

fn append_text(e: &mut Engine, stream: u32, text: u32) -> u32 {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_01c0,
        crate::havok::operations::hkostream_query_offset(
            e,
            crate::word_as(stream),
            crate::word_as(text)
        )
    )
    .addr()
}

fn array_reserve(e: &mut Engine, array: Ptr<HkArrayBase>, wanted: i32, element_size: i32) {
    let allocator = utility_router_allocator(e, 0xc);
    let capacity = (e.get(array, HkArrayBase::m_capacityAndFlags) & CAPACITY_MASK) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let new_capacity = if wanted < doubled { doubled } else { wanted };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(new_capacity),
                crate::word_as(element_size)
            )
        );
    }
}

fn call_finish_hook(e: &mut Engine, this: u32, data: u32, job: u32, answer: u32) -> u32 {
    let hook = e.mem.u32(this + 0x20);
    e.call(hook, &args![this, data, job, answer]).u32()
}

fn call_pop_hook(e: &mut Engine, this: u32, data: u32, job: u32, word: u32) -> u32 {
    let hook = e.mem.u32(this + 0x1c);
    e.call(hook, &args![this, data, job, word]).u32()
}

fn class_derives(e: &mut Engine, class: u32, other: u32) -> u8 {
    e.with_stack(4, |e, out| {
        let result = e
            .call(CLASS_CHAIN_CONTAINS, &args![class, out, other])
            .u32();
        e.mem.u8(result)
    })
}

fn class_has_vtable(e: &mut Engine, class: u32) -> bool {
    e.with_stack(4, |e, flag| {
        let flag = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_70f0, crate::havok::class_metadata::reflection_havok::hk_class_has_vtable(e,crate::word_as(class),crate::word_as(flag)); registers class, flag).u32();
        e.mem.u8(flag) != 0
    })
}

fn clear_array(e: &mut Engine, array: u32, entry_size: u32) {
    let allocator = patch_router_allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(entry_size);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}

fn copy_ints(e: &mut Engine, destination: u32, source: u32, count: i32) {
    for word in 0..count.max(0) as u32 {
        let value = e.mem.u32(source.wrapping_add(4 * word));
        e.mem.set_u32(destination.wrapping_add(4 * word), value);
    }
}

fn copy_job(e: &mut Engine, destination: u32, source: u32) {
    for word in 0..0x20 {
        let value = e.mem.u32(source.wrapping_add(4 * word));
        e.mem.set_u32(destination.wrapping_add(4 * word), value);
    }
}

#[allow(clippy::too_many_arguments)]
fn copy_native_array_strings(
    e: &mut Engine,
    this: Ptr<Copier>,
    dest: Ptr<HkArrayBase>,
    array: Ptr,
    subtype: u32,
    flag: u32,
    value: u32,
    result: &mut u32,
) {
    let mut index = 0i32;
    if engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00db_ac00,
        crate::havok::hkdataobject_c::hk_data_array_get_size(e, crate::word_as(array))
    ) > 0
    {
        loop {
            if *result != 0 {
                break;
            }
            let data = e.get(dest, HkArrayBase::m_data).addr();
            let target = data.wrapping_add((index as u32).wrapping_mul(4));
            let element = e
                .call(DATA_ARRAY_ELEMENT_OV2, &args![array, value, index])
                .u32();
            *result = fill_native_simple_member(
                e,
                this,
                &ARRAY_ACCESSORS,
                target,
                subtype,
                Ptr::new(element),
                0,
                flag,
            );
            index += 1;
            if index
                >= engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00db_ac00,
                    crate::havok::hkdataobject_c::hk_data_array_get_size(e, crate::word_as(array))
                )
            {
                break;
            }
        }
    }
}

fn decrement_u16(e: &mut Engine, address: u32) {
    let value = e.mem.u16(address).wrapping_add(0xffff);
    e.mem.set_u16(address, value);
}

pub(in crate::havok) fn element_address(
    e: &Engine,
    this: Ptr<HkDataArrayNative>,
    index: u32,
) -> u32 {
    let stride = e.get(this, HkDataArrayNative::stride);
    let data = e.get(this, HkDataArrayNative::data).addr();
    stride.wrapping_mul(index).wrapping_add(data)
}

#[allow(clippy::too_many_arguments)]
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
            e.mem.set_u8(target, low_byte(number));
            0
        }
        5 | 6 => {
            let number = e.call(accessors.as_int, &args![value]).u32();
            e.mem.set_u16(target, low_word(number));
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
            typed_call!(crate::havok::FAMILY, 0x00dc_3710, crate::havok::object_patches::copy_matrix(e, Ptr::new(target), Ptr::new(vector)); inline);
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
                if engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a980, crate::havok::hkdataobject_b::hk_data_object_is_null(e, crate::word_as(object)); registers object).u32() != 0 {
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, crate::word_as(object)));
                    return 0;
                }
                {let parameters=args![this, Ptr::<()>::new(pair), Ptr::<()>::new(object), flag]; e.inline_helper().call(0x00dc_4430,&parameters);};
                let native = e.mem.u32(pair);
                if native == 0 {
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, crate::word_as(object)));
                    return 1;
                }
                e.mem.set_u32(target, native);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, crate::word_as(object)));
                0
            })
        }
        0x19 => {
            if member_class == 0 {
                return 0;
            }
            e.with_stack(4, |e, object| {
                let converted = e.call(accessors.as_object, &args![value, object]);
                let failed = typed_call!(crate::havok::FAMILY, 0x00dc_2d60, crate::havok::object_patches::copier_fill_native_members(e, this, target, converted.ptr()); inline) == 1;
                engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, crate::word_as(object)));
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
                if engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a980, crate::havok::hkdataobject_b::hk_data_object_is_null(e, crate::word_as(object)); registers object).u32() == 0 {
                    {let parameters=args![this, Ptr::<()>::new(pair), Ptr::<()>::new(object), flag]; e.inline_helper().call(0x00dc_4430,&parameters);};
                    let native = e.mem.u32(pair);
                    if native == 0 {
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, crate::word_as(object)));
                        return 1;
                    }
                    let class = e.mem.u32(pair + 4);
                    e.mem.set_u32(target, native);
                    e.mem.set_u32(target + 4, class);
                }
                engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, crate::word_as(object)));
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
                    super::FAMILY,
                    0x00cb_1410,
                    super::entity_simulation::hk_string_str_dup(e, string)
                );
                push_package_string(e, this, copy);
            }
            e.mem.set_u32(target, copy);
            0
        }
        0x20 => {
            let real = e.call(accessors.as_real, &args![value]).f32();
            e.mem
                .set_u16(target, low_word(x87_quiet(real).to_bits() >> 16));
            0
        }
        0x21 => {
            let mut copy = 0u32;
            if e.call(accessors.as_string, &args![value]).u32() != 0 {
                let string = e.call(accessors.as_string, &args![value]).u32();
                copy = typed_call!(
                    super::FAMILY,
                    0x00cb_1410,
                    super::entity_simulation::hk_string_str_dup(e, string)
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

fn first_occupied_slot(e: &Engine, map: u32, from: i32) -> i32 {
    let mask = e.mem.i32(map + 8);
    let data = e.mem.u32(map);
    let mut slot = from;
    if mask >= 0 && slot <= mask {
        loop {
            if e.mem.u32(data.wrapping_add((slot as u32).wrapping_mul(8))) != 0xffff_ffff {
                break;
            }
            slot += 1;
            if slot > mask {
                break;
            }
        }
    }
    slot
}

pub(in crate::havok) fn free_storage(
    e: &mut Engine,
    allocator: u32,
    data: u32,
    capacity: u32,
    element_size: u32,
) {
    if (capacity as i32) >= 0 {
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(element_size)],
        );
    }
}

fn grow_if_full(e: &mut Engine, array: u32, element_size: u32) {
    let allocator = heap_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(element_size)
            )
        );
    }
}

fn grown_capacity(capacity: i32) -> i32 {
    if capacity == 0 {
        8
    } else {
        capacity.wrapping_add(capacity)
    }
}

pub(in crate::havok) fn hash(key_low: u32) -> u32 {
    (key_low >> 4).wrapping_mul(HASH_MULTIPLIER)
}

fn heap_alloc(e: &mut Engine, bytes: u32) -> u32 {
    let allocator = queue_heap_allocator(e);
    e.vcall(allocator, 4, &args![bytes]).u32()
}

fn heap_free(e: &mut Engine, block: u32, bytes: u32) {
    let allocator = queue_heap_allocator(e);
    e.vcall(allocator, 8, &args![block, bytes]);
}

fn increment_u16(e: &mut Engine, address: u32) {
    let value = e.mem.u16(address).wrapping_add(1);
    e.mem.set_u16(address, value);
}

fn index_of_pointer(e: &Engine, data: u32, count: i32, item: u32) -> i32 {
    for index in 0..count.max(0) {
        if e.mem.u32(data.wrapping_add(4 * index as u32)) == item {
            return index;
        }
    }
    -1
}

fn init_map(e: &mut Engine, map: u32, reserve: u32) {
    e.mem.set_u32(map, 0);
    e.mem.set_u32(map + 4, 0);
    e.mem.set_u32(map + 8, 0xffff_ffff);
    let allocator = patch_router_allocator(e);
    e.call(reserve, &args![map, allocator, 0u32]);
}

fn init_multimap(e: &mut Engine, multimap: u32, reserve: u32) {
    e.mem.set_u32(multimap, 0);
    e.mem.set_u32(multimap + 4, 0);
    e.mem.set_u32(multimap + 8, 0x8000_0000);
    init_map(e, multimap + 0xc, reserve);
    e.mem.set_u32(multimap + 0x18, 0xffff_ffff);
}

fn init_ref_counted(e: &mut Engine, object: u32, size: u16, vtable: u32) {
    e.mem.set_u16(object + 6, 0);
    e.mem.set_u32(object + 8, 0);
    e.mem.set_u16(object + 4, size);
    e.mem.set_u32(object, vtable);
}

fn map_iterator_is_valid(e: &mut Engine, map: u32, iterator: u32) -> bool {
    e.with_stack(4, |e, flag| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_74b0,
            crate::havok::methods::hk_cached_hash_map_is_valid(
                e,
                crate::word_as(map),
                crate::word_as(flag),
                crate::word_as(iterator)
            )
        );
        e.mem.u8(flag.addr()) != 0
    })
}

fn member_info_array_free(e: &mut Engine, array: Ptr<HkArrayBase>) {
    let allocator = utility_router_allocator(e, 0xc);
    let capacity = e.get(array, HkArrayBase::m_capacityAndFlags);
    e.set(array, HkArrayBase::m_size, 0);
    if capacity as i32 >= 0 {
        let data = e.get(array, HkArrayBase::m_data);
        e.vcall(
            allocator,
            0x10,
            &args![
                data,
                (capacity & CAPACITY_MASK).wrapping_mul(MEMBER_INFO_SIZE)
            ],
        );
    }
}

fn member_info_array_new(e: &mut Engine, array: Ptr<HkArrayBase>, count: i32) -> i32 {
    e.set(array, HkArrayBase::m_data, Ptr::NULL);
    e.set(array, HkArrayBase::m_size, 0);
    e.set(array, HkArrayBase::m_capacityAndFlags, NOT_OWNED);
    let allocator = utility_router_allocator(e, 0xc);
    let mut size = 0i32;
    let mut data = 0u32;
    let mut capacity = NOT_OWNED;
    if count != 0 {
        let granted = e.with_stack(4, |e, request| {
            e.mem
                .set_i32(request.addr(), count.wrapping_mul(MEMBER_INFO_SIZE as i32));
            let block = e.vcall(allocator, 0xc, &args![request]).u32();
            (block, e.mem.i32(request.addr()))
        });
        data = granted.0;
        size = granted.1 / MEMBER_INFO_SIZE as i32;
        capacity = if size == 0 { NOT_OWNED } else { size as u32 };
    }
    e.set(array, HkArrayBase::m_data, Ptr::new(data));
    e.set(array, HkArrayBase::m_size, size);
    e.set(array, HkArrayBase::m_capacityAndFlags, capacity);
    zero_member_infos(e, data, 0, size);
    size
}

fn multimap_entry(e: &Engine, multimap: u32, link: i32, field: u32) -> u32 {
    let entries = e.mem.u32(multimap);
    e.mem
        .u32(entries.wrapping_add((link as u32).wrapping_mul(8)) + field)
}

fn native_store(subtype: u32) -> Option<(u32, NativeStore)> {
    Some(match subtype {
        1 => (1, NativeStore::Bool),
        2..=4 => (1, NativeStore::Byte),
        5 | 6 => (2, NativeStore::Word),
        7 | 8 | 0x1e => (4, NativeStore::Dword),
        9 | 10 => (8, NativeStore::Qword),
        0xb => (4, NativeStore::Float),
        0xc | 0xd => (16, NativeStore::Vector),
        0xe => (
            0x30,
            NativeStore::Matrix {
                convert: CONVERT_MATRIX_3,
                floats: 0xc,
            },
        ),
        0xf | 0x10 => (
            0x30,
            NativeStore::Matrix {
                convert: CONVERT_MATRIX_3_B,
                floats: 0xc,
            },
        ),
        0x11 => (0x40, NativeStore::Matrix4),
        0x12 => (
            0x40,
            NativeStore::Matrix {
                convert: CONVERT_MATRIX_4,
                floats: 0x10,
            },
        ),
        0x20 => (2, NativeStore::Half),
        _ => return None,
    })
}

fn next_used_slot(e: &mut Engine, map: Ptr<HkMapBase>, from: i32) -> i32 {
    let last = e.get(map, HkMapBase::m_hashMod);
    let mut index = from;
    if index <= last {
        let table = e.get(map, HkMapBase::m_elem);
        loop {
            let slot = table.wrapping_add((index as u32).wrapping_mul(SMALL_SLOT_SIZE));
            if e.mem.u32(slot) != 0xffff_ffff {
                break;
            }
            index += 1;
            if index > last {
                break;
            }
        }
    }
    index
}

fn open_message_stream(e: &mut Engine) -> MessageStream {
    let stream = e.mem.alloc(0x10);
    let buffer = e.mem.alloc(0x200);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1600,
        crate::havok::methods::hk_err_stream_construct(
            e,
            crate::word_as(stream),
            crate::word_as(buffer),
            0x200u32
        )
    );
    MessageStream { stream, buffer }
}

fn prepare_collected_record(
    e: &mut Engine,
    this: Ptr,
    world: Ptr,
    registry: u32,
    out: Ptr,
    s: u32,
) -> Option<u32> {
    let manager = this.addr();
    let collected = s + 0x24;
    let states = s + 0x58;
    let new_classes = s + 0x48;
    let data = e.mem.u32(collected);
    let uid = u64::from(e.mem.u32(data)) | (u64::from(e.mem.u32(data + 4)) << 32);
    let index = e.mem.i32(data + 8);
    let size = e.mem.i32(collected + 4).wrapping_sub(1);
    e.mem.set_i32(collected + 4, size);
    let bytes = size.wrapping_mul(16);
    if bytes > 0 {
        let mut destination = data;
        let mut source = data + 16;
        for _ in 0..((bytes - 1) >> 3) + 1 {
            for word in 0..2 {
                let value = e.mem.u32(source + word * 4);
                e.mem.set_u32(destination + word * 4, value);
            }
            source += 8;
            destination += 8;
        }
    }
    let patches = e.mem.u32(manager + 0xc);
    let mut state = 2u32;
    if index != -1 {
        let patch = e
            .mem
            .u32(patches.wrapping_add((index as u32).wrapping_mul(4)));
        if e.mem.u32(patch + 8) == 0xffff_ffff {
            state = 1;
        }
    }
    let allocator = patch_router_allocator(e);
    {
        let native_words = args![states, allocator, uid, u64::from(state)];
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1bc0, crate::havok::matrix_and_memory_ops::hkmap_geometry::hk_map_base_insert(e, crate::word_as(native_words[0]), crate::word_as(native_words[1]), crate::word_as(native_words[2]), crate::word_as(native_words[3]), crate::word_as(native_words[4]), crate::word_as(native_words[5])); registers native_words[0], native_words[1], native_words[2], native_words[3], native_words[4], native_words[5])
    };
    if index >= 0 {
        let patches = e.mem.u32(manager + 0xc);
        let patch = e
            .mem
            .u32(patches.wrapping_add((index as u32).wrapping_mul(4)));
        push_back_word(e, out.addr(), patch);
        let patches = e.mem.u32(manager + 0xc);
        let patch = e
            .mem
            .u32(patches.wrapping_add((index as u32).wrapping_mul(4)));
        let new_name = e.mem.u32(patch + 4);
        let name = if new_name != 0 {
            new_name
        } else {
            e.mem.u32(patch)
        };
        let version = e.mem.u32(patch + 0xc);
        typed_call!(crate::havok::FAMILY, 0x00db_94b0, crate::havok::object_patches::collect_referenced_classes(e,
            Ptr::new(collected),
            name,
            version,
            world,
            this,
            Ptr::new(new_classes),
            Ptr::new(states)); inline);
        return None;
    }
    let name = e
        .call(
            0x00db_7d40,
            &engine_core::args![this, (uid & 0xffff_ffff) as u32, (uid >> 32) as u32],
        )
        .u32();
    let version = e
        .call(
            0x00db_7c90,
            &engine_core::args![this, (uid & 0xffff_ffff) as u32, (uid >> 32) as u32],
        )
        .u32();
    if version == 0xffff_ffff {
        return None;
    }
    let class = e.vcall(registry, 0x10, &args![name]).u32();
    if class == 0 {
        release_prepare_locals(e, s, true);
        return Some(1);
    }
    let described = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_7120,
        crate::havok::fields::hk_class_get_described_version(e, crate::word_as(class))
    );
    if described == version {
        let class_name = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_6d40,
            crate::havok::fields::hk_class_get_name(e, crate::word_as(class))
        );
        let known = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_7300,
            crate::havok::hkdataobjectdict_k::hk_data_world_dict_find_class(
                e,
                crate::word_as(s + 0x3c),
                crate::word_as(class_name)
            )
        );
        if known == 0 {
            let arg0 = s + 0x3c;
            engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_8270, crate::havok::data_objects::hk_data_world_dict_wrap_class(e, crate::word_as(arg0), crate::word_as(class)); registers arg0, class);
        }
        return None;
    }
    report_version_mismatch(e, s, class, name, version);
    release_prepare_locals(e, s, true);
    Some(1)
}

fn prepare_copy_missing_classes(e: &mut Engine, world: Ptr, s: u32) {
    let found = s + 0x24;
    let classes = s + 0x30;
    let by_name = s + 0x6c;
    let unused = s + 0x88;
    let valid = s + 0x13;
    e.mem.set_u32(found, 0);
    e.mem.set_u32(found + 4, 0);
    e.mem.set_u32(found + 8, 0x8000_0000);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dc_7390,
        crate::havok::hkdataobjectdict_b::hk_data_world_dict_find_all_classes(
            e,
            crate::word_as(s + 0x3c),
            crate::word_as(found)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7790,
        crate::havok::components::hk_cached_hash_map_hk_cached_hash_map(
            e,
            crate::word_as(by_name),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7790,
        crate::havok::components::hk_cached_hash_map_hk_cached_hash_map(
            e,
            crate::word_as(unused),
            0u32
        )
    );
    let mut index: i32 = 0;
    while index < e.mem.i32(found + 4) {
        let data = e.mem.u32(found);
        let class = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
        let name = e.vcall(class, 8, &args![]).u32();
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_74d0, crate::havok::strings_and_transforms::hkstringmap_native_data::hk_cached_hash_map_insert(e,crate::word_as(by_name),crate::word_as(name),crate::word_as(class)));
        index += 1;
    }
    let mut index: i32 = 0;
    while index < e.mem.i32(classes + 4) {
        let data = e.mem.u32(classes);
        let class = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
        let name = e.vcall(class, 8, &args![]).u32();
        let present = e
            .call(STRING_MAP_GET_WITH_DEFAULT, &args![by_name, name, 0u32])
            .u32();
        if present != 0 {
            let data = e.mem.u32(classes);
            let class = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
            let name = e.vcall(class, 8, &args![]).u32();
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d8_7820,
                crate::havok::data_containers::hk_cached_hash_map_remove(
                    e,
                    crate::word_as(by_name),
                    crate::word_as(name)
                )
            );
        }
        index += 1;
    }
    let mut iterator = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7410, crate::havok::strings_and_transforms::hkstringmap_dispatch::hk_cached_hash_map_get_iterator(e,crate::word_as(by_name)); registers by_name).u32();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_74b0,
        crate::havok::methods::hk_cached_hash_map_is_valid(
            e,
            crate::word_as(by_name),
            crate::word_as(valid),
            crate::word_as(iterator)
        )
    );
    while e.mem.u8(valid) != 0 {
        let class = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_7440,
            crate::havok::components::hk_cached_hash_map_get_value(
                e,
                crate::word_as(by_name),
                crate::word_as(iterator)
            )
        );
        let name = e.vcall(class, 8, &args![]).u32();
        let arg0 = s + 0x3c;
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_85a0, crate::havok::data_objects::hk_data_world_dict_copy_class_from_world(e, crate::word_as(world), crate::word_as(name), crate::word_as(arg0)); registers world, name, arg0);
        iterator = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7480, crate::havok::strings_and_transforms::hkstringmap_dispatch::hk_cached_hash_map_get_next(e,crate::word_as(by_name),crate::word_as(iterator)); registers by_name, iterator).u32();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_74b0,
            crate::havok::methods::hk_cached_hash_map_is_valid(
                e,
                crate::word_as(by_name),
                crate::word_as(valid),
                crate::word_as(iterator)
            )
        );
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_77d0,
        crate::havok::components::hk_cached_hash_map_dtor(e, crate::word_as(unused))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_77d0,
        crate::havok::components::hk_cached_hash_map_dtor(e, crate::word_as(by_name))
    );
    clear_array(e, found, 4);
}

fn prepare_undo_patch(e: &mut Engine, patch: u32, s: u32) {
    let class = s + 0x20;
    let scratch = s + 0x3c;
    let old_name = e.mem.u32(patch);
    let new_name = e.mem.u32(patch + 4);
    let name = if new_name != 0 { new_name } else { old_name };
    let found = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dc_7300,
        crate::havok::hkdataobjectdict_k::hk_data_world_dict_find_class(
            e,
            crate::word_as(scratch),
            crate::word_as(name)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00db_a650,
        crate::havok::hkdataobject_a::hk_data_class_constructor(
            e,
            crate::word_as(class),
            crate::word_as(found)
        )
    );
    if engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a670, crate::havok::hkdataobject_a::hk_data_class_is_null(e, crate::word_as(class)); registers class).u32() != 0 {
        let info = s + 0x88;
        e.mem.set_u32(info + 0xc, 0);
        e.mem.set_u32(info + 0x10, 0);
        e.mem.set_u32(info + 0x14, 0x8000_0000);
        e.mem.set_u32(info, name);
        let version = e.mem.u32(patch + 8);
        e.mem.set_u32(info + 4, version);
        e.mem.set_u32(info + 8, 0);
        let created = engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_80c0, crate::havok::data_objects::hk_data_world_dict_new_class(e, crate::word_as(scratch), crate::word_as(info)); registers scratch, info).u32();
        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a650, crate::havok::hkdataobject_a::hk_data_class_constructor(e, crate::word_as(s + 0x84), crate::word_as(created)));
        let impl_word = e.mem.u32(s + 0x84);
        e.mem.set_u32(class, impl_word);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a660, crate::havok::hkdataobject_a::hk_data_class_destructor(e, crate::word_as(s + 0x84)));
        clear_array(e, info + 0xc, 16);
    }
    let mut entry_index = e.mem.i32(patch + 0x14).wrapping_sub(1);
    while entry_index >= 0 {
        let entries = e.mem.u32(patch + 0x10);
        let entry = entries.wrapping_add((entry_index as u32).wrapping_mul(8));
        let tag = e.mem.u32(entry);
        let record = e.mem.u32(entry + 4);
        match tag {
            3 => {
                let from = e.mem.u32(record);
                let to = e.mem.u32(record + 4);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_73f0, crate::havok::data_objects::hk_data_world_dict_rename_class_member(e, crate::word_as(scratch), crate::word_as(class), crate::word_as(to), crate::word_as(from)); registers scratch, class, to, from);
            }
            2 => {
                let words = [0, 4, 8, 12].map(|offset| e.mem.u32(record + offset));
                let arg0 = words[0];
                let arg1 = words[1];
                let arg2 = words[2];
                let arg3 = words[3];
                engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_7d20, crate::havok::data_objects::hk_data_world_dict_add_class_member(e, crate::word_as(scratch), crate::word_as(class), crate::word_as(arg0), crate::word_as(arg1), crate::word_as(arg2), crate::word_as(arg3)); registers scratch, class, arg0, arg1, arg2, arg3);
            }
            1 => {
                let member = e.mem.u32(record);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_7600, crate::havok::data_objects::hk_data_world_dict_remove_class_member(e, crate::word_as(scratch), crate::word_as(class), crate::word_as(member)); registers scratch, class, member);
            }
            6 => {
                let depended = e.mem.u32(record);
                let known = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00dc_7300,
                    crate::havok::hkdataobjectdict_k::hk_data_world_dict_find_class(
                        e,
                        crate::word_as(scratch),
                        crate::word_as(depended)
                    )
                );
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00db_a650,
                    crate::havok::hkdataobject_a::hk_data_class_constructor(
                        e,
                        crate::word_as(s + 0x54),
                        crate::word_as(known)
                    )
                );
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00db_a660,
                    crate::havok::hkdataobject_a::hk_data_class_destructor(
                        e,
                        crate::word_as(s + 0x54)
                    )
                );
            }
            7 => {
                let parent_name = e.mem.u32(record);
                if parent_name != 0 {
                    let known = engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00dc_7300,
                        crate::havok::hkdataobjectdict_k::hk_data_world_dict_find_class(
                            e,
                            crate::word_as(scratch),
                            crate::word_as(parent_name)
                        )
                    );
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00db_a650,
                        crate::havok::hkdataobject_a::hk_data_class_constructor(
                            e,
                            crate::word_as(s + 0x7c),
                            crate::word_as(known)
                        )
                    );
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00dc_7cc0,
                        crate::havok::components::hk_data_world_dict_set_class_parent(
                            e,
                            crate::word_as(scratch),
                            crate::word_as(class),
                            crate::word_as(s + 0x7c)
                        )
                    );
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00db_a660,
                        crate::havok::hkdataobject_a::hk_data_class_destructor(
                            e,
                            crate::word_as(s + 0x7c)
                        )
                    );
                } else {
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00db_a650,
                        crate::havok::hkdataobject_a::hk_data_class_constructor(
                            e,
                            crate::word_as(s + 0x80),
                            0u32
                        )
                    );
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00dc_7cc0,
                        crate::havok::components::hk_data_world_dict_set_class_parent(
                            e,
                            crate::word_as(scratch),
                            crate::word_as(class),
                            crate::word_as(s + 0x80)
                        )
                    );
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00db_a660,
                        crate::havok::hkdataobject_a::hk_data_class_destructor(
                            e,
                            crate::word_as(s + 0x80)
                        )
                    );
                }
            }
            _ => {}
        }
        entry_index -= 1;
    }
    if e.mem.u32(patch + 8) == 0xffff_ffff {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_8870,
            crate::havok::data_containers::hk_data_world_dict_remove_class(
                e,
                crate::word_as(scratch),
                crate::word_as(class)
            )
        );
    } else {
        if name != old_name {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00dc_7320,
                crate::havok::hkdataobjectdict_k::hk_data_world_dict_rename_class(
                    e,
                    crate::word_as(scratch),
                    crate::word_as(class),
                    crate::word_as(old_name)
                )
            );
        }
        let version = e.mem.u32(patch + 8);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_72e0,
            crate::havok::hkdataobjectdict_d::set_class_version(
                e,
                crate::word_as(scratch),
                crate::word_as(class),
                crate::word_as(version)
            )
        );
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00db_a660,
        crate::havok::hkdataobject_a::hk_data_class_destructor(e, crate::word_as(class))
    );
}

fn push_back_word(e: &mut Engine, array: u32, value: u32) {
    let allocator = patch_router_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(4u32)
            )
        );
    }
    let data = e.mem.u32(array);
    let size = e.mem.u32(array + 4);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

fn push_package_string(e: &mut Engine, this: Ptr<Copier>, copy: u32) {
    let packfile = e.get(this, Copier::packfile).addr();
    let strings: Ptr<HkArrayBase> = Ptr::new(packfile.wrapping_add(0x34));
    let allocator = utility_router_allocator(e, 0x10);
    let size = e.get(strings, HkArrayBase::m_size);
    let capacity = e.get(strings, HkArrayBase::m_capacityAndFlags) & CAPACITY_MASK;
    if size as u32 == capacity {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(strings),
                crate::word_as(4u32)
            )
        );
    }
    let size = e.get(strings, HkArrayBase::m_size);
    let data = e.get(strings, HkArrayBase::m_data).addr();
    e.mem
        .set_u32(data.wrapping_add((size as u32).wrapping_mul(4)), copy);
    e.set(strings, HkArrayBase::m_size, size.wrapping_add(1));
}

fn push_pointer(e: &mut Engine, array: u32, value: u32) {
    grow_if_full(e, array, 4);
    let size = e.mem.u32(array + 4);
    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(4));
    e.mem.set_u32(slot, value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

fn queue_heap_allocator(e: &mut Engine) -> u32 {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.u32(router.wrapping_add(0x10))
}

fn recompute_first_pass(e: &mut Engine, manager: u32, frame: u32, cache: u32) -> Option<u32> {
    let map_a = frame + 0x40;
    let multimap = frame + 0x18;
    let uid_map = manager + 0x18;
    let pass_two_index = frame + 0x10;
    let mut index: i32 = 0;
    if e.mem.i32(manager + 0x10) <= 0 {
        return None;
    }
    loop {
        e.mem.set_i32(pass_two_index, index);
        let patches = e.mem.u32(manager + 0xc);
        let patch = e
            .mem
            .u32(patches.wrapping_add((index as u32).wrapping_mul(4)));
        if {
            let parameters = args![Ptr::<()>::new(patch)];
            e.inline_helper().call(0x00db_7cb0, &parameters).u32()
        } == 0
        {
            release_recompute_locals(e, frame, false);
            return Some(1);
        }
        let old_version = e.mem.u32(patch + 8);
        if old_version == 0xffff_ffff {
            let current = e.mem.u32(manager + 8);
            let new_name = e.mem.u32(patch + 4);
            let new_version = e.mem.u32(patch + 0xc);
            let uid = uid_get(e, current, new_name, new_version);
            let found = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_1c60,
                crate::havok::world_shapes::hk_map_base_find_key(
                    e,
                    Ptr::new(map_a),
                    crate::crt::words(uid).0,
                    crate::crt::words(uid).1
                )
            ) as i32;
            if found <= e.mem.i32(map_a + 8) {
                release_recompute_locals(e, frame, false);
                return Some(1);
            }
            let allocator = patch_router_allocator(e);
            let value = i64::from(index) as u64;
            {
                let native_words = args![map_a, allocator, uid, value];
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1bc0, crate::havok::matrix_and_memory_ops::hkmap_geometry::hk_map_base_insert(e, crate::word_as(native_words[0]), crate::word_as(native_words[1]), crate::word_as(native_words[2]), crate::word_as(native_words[3]), crate::word_as(native_words[4]), crate::word_as(native_words[5])); registers native_words[0], native_words[1], native_words[2], native_words[3], native_words[4], native_words[5])
            };
        } else {
            let current = e.mem.u32(manager + 8);
            let old_name = e.mem.u32(patch);
            let uid = uid_get(e, current, old_name, old_version);
            let found = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_1c60,
                crate::havok::world_shapes::hk_map_base_find_key(
                    e,
                    Ptr::new(uid_map),
                    crate::crt::words(uid).0,
                    crate::crt::words(uid).1
                )
            ) as i32;
            if found <= e.mem.i32(uid_map + 8) {
                release_recompute_locals(e, frame, false);
                return Some(1);
            }
            let allocator = patch_router_allocator(e);
            let value = i64::from(index) as u64;
            {
                let native_words = args![uid_map, allocator, uid, value];
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1bc0, crate::havok::matrix_and_memory_ops::hkmap_geometry::hk_map_base_insert(e, crate::word_as(native_words[0]), crate::word_as(native_words[1]), crate::word_as(native_words[2]), crate::word_as(native_words[3]), crate::word_as(native_words[4]), crate::word_as(native_words[5])); registers native_words[0], native_words[1], native_words[2], native_words[3], native_words[4], native_words[5])
            };
            let new_version = e.mem.u32(patch + 0xc);
            let new_name = e.mem.u32(patch + 4);
            if new_version == 0xffff_ffff
                || (new_name != 0
                    && engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fa0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(e,crate::word_as(old_name),crate::word_as(new_name)); registers old_name, new_name)
                        .i32()
                        != 0)
            {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00dc_9ec0,
                    crate::havok::components::hk_serialize_multi_map_char_ptr_insert(
                        e,
                        crate::word_as(Ptr::<()>::new(frame + 0x4c)),
                        crate::word_as(old_name),
                        crate::word_as(Ptr::<()>::new(pass_two_index))
                    )
                );
            }
        }
        let new_version = e.mem.u32(patch + 0xc);
        if new_version != 0xffff_ffff {
            let new_name = e.mem.u32(patch + 4);
            let name = if new_name != 0 {
                new_name
            } else {
                e.mem.u32(patch)
            };
            let uid = uid_get(e, cache, name, new_version);
            typed_call!(crate::havok::FAMILY, 0x00db_a360, crate::havok::object_patches::hk_serialize_multi_map_u64_insert(e, Ptr::new(multimap), uid, Ptr::new(pass_two_index)); inline);
        }
        index += 1;
        if index >= e.mem.i32(manager + 0x10) {
            return None;
        }
    }
}

fn recompute_second_pass(e: &mut Engine, this: Ptr, s: u32, cache: u32) -> u32 {
    let manager = this.addr();
    let map_a = s + 0x40;
    let multimap_u64 = s + 0x18;
    let multimap_names = s + 0x4c;
    let multimap_all = s + 0x90;
    let multimap_late = s + 0x74;
    let string_map = s + 0xd8;
    let uid_map = manager + 0x18;
    let own_index = s + 0x10;
    let value_slot = s + 0xac;
    let late_value_slot = s + 0xb0;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7790,
        crate::havok::components::hk_cached_hash_map_hk_cached_hash_map(
            e,
            crate::word_as(string_map),
            0u32
        )
    );
    init_multimap(e, multimap_all, MAP_RESERVE);
    init_multimap(e, multimap_late, MAP_RESERVE);
    let mut k: i32 = 0;
    if e.mem.i32(manager + 0x10) > 0 {
        loop {
            let patches = e.mem.u32(manager + 0xc);
            let patch = e.mem.u32(patches.wrapping_add((k as u32).wrapping_mul(4)));
            let mut name = e.mem.u32(patch);
            let mut version = e.mem.u32(patch + 8);
            if version == 0xffff_ffff {
                name = e.mem.u32(patch + 4);
                version = e.mem.u32(patch + 0xc);
                if name == 0 || version == 0xffff_ffff {
                    release_recompute_locals(e, s, true);
                    return 1;
                }
            }
            let uid = uid_get(e, cache, name, version);
            e.mem.set_u32(s + 0xcc, (uid & 0xffff_ffff) as u32);
            e.mem.set_u32(s + 0xd0, (uid >> 32) as u32);
            if e.mem.u32(patch + 8) == 0xffff_ffff {
                let found = { let native_words = args![map_a, uid, u64::MAX]; engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1cb0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u64_get_with_default(e, crate::word_as(native_words[0]), crate::word_as(native_words[1]), crate::word_as(native_words[2]), crate::word_as(native_words[3]), crate::word_as(native_words[4])); registers native_words[0], native_words[1], native_words[2], native_words[3], native_words[4]) }
                    .i32();
                e.mem.set_i32(own_index, found);
            } else {
                let found = { let native_words = args![uid_map, uid, u64::MAX]; engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1cb0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u64_get_with_default(e, crate::word_as(native_words[0]), crate::word_as(native_words[1]), crate::word_as(native_words[2]), crate::word_as(native_words[3]), crate::word_as(native_words[4])); registers native_words[0], native_words[1], native_words[2], native_words[3], native_words[4]) }
                    .i32();
                e.mem.set_i32(own_index, found);
                let mut link = typed_call!(crate::havok::FAMILY, 0x00db_a210, crate::havok::object_patches::patch_chain_head(e, Ptr::new(multimap_u64), uid); inline);
                while link != -1 {
                    let value = multimap_entry(e, multimap_u64, link, 0);
                    e.mem.set_u32(value_slot, value);
                    let key = e.mem.u32(own_index);
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00dc_9ec0,
                        crate::havok::components::hk_serialize_multi_map_char_ptr_insert(
                            e,
                            crate::word_as(Ptr::<()>::new(multimap_all)),
                            crate::word_as(key),
                            crate::word_as(Ptr::<()>::new(value_slot))
                        )
                    );
                    link = multimap_entry(e, multimap_u64, link, 4) as i32;
                }
            }
            if e.mem.i32(patch + 0x14) > 0 {
                let mut entry_index: i32 = 0;
                loop {
                    let entries = e.mem.u32(patch + 0x10);
                    let entry = entries.wrapping_add((entry_index as u32).wrapping_mul(8));
                    if e.mem.u32(entry) == 6 {
                        let dependency = e.mem.u32(entry + 4);
                        let dependency_name = e.mem.u32(dependency);
                        let dependency_version = e.mem.u32(dependency + 4);
                        let depended = uid_get(e, cache, dependency_name, dependency_version);
                        let depended_index = { let native_words = args![uid_map, depended, u64::MAX]; engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1cb0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u64_get_with_default(e, crate::word_as(native_words[0]), crate::word_as(native_words[1]), crate::word_as(native_words[2]), crate::word_as(native_words[3]), crate::word_as(native_words[4])); registers native_words[0], native_words[1], native_words[2], native_words[3], native_words[4]) }
                            .i32();
                        if depended_index != -1 {
                            engine_core::typed_call!(
                                crate::havok::FAMILY,
                                0x00dc_9ec0,
                                crate::havok::components::hk_serialize_multi_map_char_ptr_insert(
                                    e,
                                    crate::word_as(Ptr::<()>::new(multimap_all)),
                                    depended_index as u32,
                                    crate::word_as(Ptr::<()>::new(own_index))
                                )
                            );
                        }
                        let mut link = typed_call!(crate::havok::FAMILY, 0x00db_a210, crate::havok::object_patches::patch_chain_head(e, Ptr::new(multimap_u64), depended); inline);
                        while link != -1 {
                            let value = multimap_entry(e, multimap_u64, link, 0);
                            e.mem.set_u32(late_value_slot, value);
                            let key = e.mem.u32(own_index);
                            engine_core::typed_call!(
                                crate::havok::FAMILY,
                                0x00dc_9ec0,
                                crate::havok::components::hk_serialize_multi_map_char_ptr_insert(
                                    e,
                                    crate::word_as(Ptr::<()>::new(multimap_all)),
                                    crate::word_as(key),
                                    crate::word_as(Ptr::<()>::new(late_value_slot))
                                )
                            );
                            link = multimap_entry(e, multimap_u64, link, 4) as i32;
                        }
                    }
                    entry_index += 1;
                    if entry_index >= e.mem.i32(patch + 0x14) {
                        break;
                    }
                }
            }
            if e.mem.u32(patch + 8) == 0xffff_ffff
                && engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00dc_8e30,
                    crate::havok::hkdataobjectdict_h::fn_00dc8e30(
                        e,
                        crate::word_as(multimap_names),
                        crate::word_as(name)
                    )
                ) != -1
            {
                let first = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00dc_8e30,
                    crate::havok::hkdataobjectdict_h::fn_00dc8e30(
                        e,
                        crate::word_as(multimap_names),
                        crate::word_as(name)
                    )
                );
                if first != -1 {
                    let last = typed_call!(
                        crate::havok::FAMILY,
                        0x00db_7de0,
                        crate::havok::object_patches::last_patch_index(e, this, uid, 0u32)
                    );
                    let target = if last == -1 {
                        let known = e
                            .call(
                                STRING_MAP_GET_WITH_DEFAULT,
                                &args![string_map, name, last as u32],
                            )
                            .i32();
                        if known != last {
                            release_recompute_locals(e, s, true);
                            return 1;
                        }
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_74d0, crate::havok::strings_and_transforms::hkstringmap_native_data::hk_cached_hash_map_insert(e,crate::word_as(string_map),crate::word_as(name),crate::word_as(k as u32)));
                        multimap_all
                    } else {
                        multimap_late
                    };
                    let mut link = first;
                    loop {
                        let value = multimap_entry(e, multimap_names, link, 0);
                        e.mem.set_u32(late_value_slot, value);
                        if last as u32 != value {
                            let key = e.mem.u32(own_index);
                            engine_core::typed_call!(
                                crate::havok::FAMILY,
                                0x00dc_9ec0,
                                crate::havok::components::hk_serialize_multi_map_char_ptr_insert(
                                    e,
                                    crate::word_as(Ptr::<()>::new(target)),
                                    crate::word_as(key),
                                    crate::word_as(Ptr::<()>::new(late_value_slot))
                                )
                            );
                        }
                        link = multimap_entry(e, multimap_names, link, 4) as i32;
                        if link == -1 {
                            break;
                        }
                    }
                }
            }
            k += 1;
            if k >= e.mem.i32(manager + 0x10) {
                break;
            }
        }
    }

    let late_map = s + 0x80;
    let mut slot = first_occupied_slot(e, late_map, 0);
    while slot <= e.mem.i32(late_map + 8) {
        let data = e.mem.u32(late_map);
        let key = e.mem.u32(data.wrapping_add((slot as u32).wrapping_mul(8)));
        let mut link = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_8e30,
            crate::havok::hkdataobjectdict_h::fn_00dc8e30(
                e,
                crate::word_as(multimap_late),
                crate::word_as(key)
            )
        );
        while link != -1 {
            let visited = s + 0xcc;
            e.mem.set_u32(visited, 0);
            e.mem.set_u32(visited + 4, 0);
            e.mem.set_u32(visited + 8, 0xffff_ffff);
            let allocator = patch_router_allocator(e);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_1fe0,
                crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_reserve(
                    e,
                    crate::word_as(visited),
                    crate::word_as(allocator),
                    crate::word_as(0u32)
                )
            );
            let value = multimap_entry(e, multimap_late, link, 0);
            e.mem.set_u32(late_value_slot, value);
            let reached = typed_call!(
                crate::havok::FAMILY,
                0x00db_7e70,
                crate::havok::object_patches::patch_reachable(
                    e,
                    key,
                    value,
                    Ptr::new(multimap_all),
                    Ptr::new(visited)
                )
            );
            if reached == 0 {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00dc_9ec0,
                    crate::havok::components::hk_serialize_multi_map_char_ptr_insert(
                        e,
                        crate::word_as(Ptr::<()>::new(multimap_all)),
                        crate::word_as(key),
                        crate::word_as(Ptr::<()>::new(late_value_slot))
                    )
                );
            }
            let allocator = patch_router_allocator(e);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_1a90,
                crate::havok::operations::hk_map_base_u32_clear_and_deallocate(
                    e,
                    crate::word_as(visited),
                    crate::word_as(allocator)
                )
            );
            engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words visited);
            link = multimap_entry(e, multimap_late, link, 4) as i32;
        }
        slot = first_occupied_slot(e, late_map, slot + 1);
    }
    recompute_third_pass(e, this, s)
}

fn recompute_third_pass(e: &mut Engine, this: Ptr, s: u32) -> u32 {
    let manager = this.addr();
    let patches_array = manager + 0xc;
    let uid_map = manager + 0x18;
    let multimap_all = s + 0x90;
    let copy = s + 0x34;
    let places = s + 0x68;
    let walk = s + 0xbc;
    e.mem.set_u32(copy, 0);
    e.mem.set_u32(copy + 4, 0);
    e.mem.set_u32(copy + 8, 0x8000_0000);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d9_ec10,
        crate::havok::data_containers::initialize_offset(
            e,
            crate::word_as(copy),
            crate::word_as(patches_array)
        )
    );
    let count = e.mem.i32(copy + 4);
    e.mem.set_u32(places, 0);
    e.mem.set_u32(places + 4, 0);
    e.mem.set_u32(places + 8, 0x8000_0000);
    let allocator = patch_router_allocator(e);
    let capacity = (e.mem.u32(places + 8) & 0x3fff_ffff) as i32;
    if capacity < count {
        let doubled = capacity.wrapping_add(capacity);
        let grown = if count < doubled { doubled } else { count };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(places),
                crate::word_as(grown),
                crate::word_as(4u32)
            )
        );
    }
    let size = e.mem.i32(places + 4);
    let data = e.mem.u32(places);
    for step in 0..count.wrapping_sub(size).max(0) {
        let at = data.wrapping_add((size.wrapping_add(step) as u32).wrapping_mul(4));
        e.mem.set_u32(at, 0xffff_ffff);
    }
    e.mem.set_i32(places + 4, count);
    e.mem.set_u32(walk, 0);
    e.mem.set_u32(walk + 4, 0);
    e.mem.set_u32(walk + 8, 0x8000_0000);
    let mut counter = 0;
    if e.mem.i32(copy + 4) > 0 {
        let mut node = 0;
        loop {
            counter = typed_call!(crate::havok::FAMILY, 0x00db_83c0, crate::havok::object_patches::sort_patch_nodes(e,
                node,
                Ptr::new(places),
                Ptr::new(multimap_all),
                counter,
                Ptr::new(walk),
                Ptr::new(copy)); inline);
            node += 1;
            if node >= e.mem.i32(copy + 4) {
                break;
            }
        }
    }
    let count = e.mem.i32(copy + 4);
    let allocator = patch_router_allocator(e);
    let capacity = (e.mem.u32(patches_array + 8) & 0x3fff_ffff) as i32;
    if capacity < count {
        let doubled = capacity.wrapping_add(capacity);
        let grown = if count < doubled { doubled } else { count };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(patches_array),
                crate::word_as(grown),
                crate::word_as(4u32)
            )
        );
    }
    e.mem.set_i32(patches_array + 4, count);
    if e.mem.i32(copy + 4) > 0 {
        let mut index: i32 = 0;
        loop {
            let places_data = e.mem.u32(places);
            let place = e
                .mem
                .i32(places_data.wrapping_add((index as u32).wrapping_mul(4)));
            if place < 0 {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d9_ec10,
                    crate::havok::data_containers::initialize_offset(
                        e,
                        crate::word_as(patches_array),
                        crate::word_as(copy)
                    )
                );
                clear_array(e, walk, 4);
                clear_array(e, places, 4);
                clear_array(e, copy, 4);
                release_recompute_locals(e, s, true);
                return 1;
            }
            let copy_data = e.mem.u32(copy);
            let patch = e
                .mem
                .u32(copy_data.wrapping_add((index as u32).wrapping_mul(4)));
            let target = e.mem.u32(patches_array);
            e.mem
                .set_u32(target.wrapping_add((place as u32).wrapping_mul(4)), patch);
            index += 1;
            if index >= e.mem.i32(copy + 4) {
                break;
            }
        }
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1e00,
        crate::havok::world_shapes::hkmap_initialize_m_hash_mod(e, crate::word_as(uid_map))
    );
    if e.mem.i32(manager + 0x10) > 0 {
        let mut index: i32 = 0;
        loop {
            let data = e.mem.u32(patches_array);
            let patch = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
            let name = e.mem.u32(patch);
            if name != 0 {
                let version = e.mem.u32(patch + 8);
                let current = e.mem.u32(manager + 8);
                let uid = uid_get(e, current, name, version);
                let allocator = patch_router_allocator(e);
                let value = i64::from(index) as u64;
                {
                    let native_words = args![uid_map, allocator, uid, value];
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1bc0, crate::havok::matrix_and_memory_ops::hkmap_geometry::hk_map_base_insert(e, crate::word_as(native_words[0]), crate::word_as(native_words[1]), crate::word_as(native_words[2]), crate::word_as(native_words[3]), crate::word_as(native_words[4]), crate::word_as(native_words[5])); registers native_words[0], native_words[1], native_words[2], native_words[3], native_words[4], native_words[5])
                };
            }
            index += 1;
            if index >= e.mem.i32(manager + 0x10) {
                break;
            }
        }
    }
    clear_array(e, walk, 4);
    clear_array(e, places, 4);
    clear_array(e, copy, 4);
    release_recompute_locals(e, s, true);
    0
}

fn release_pointers(e: &mut Engine, data: u32, count: i32) {
    let mut index: u32 = 0;
    while (index as i32) < count {
        let slot = data.wrapping_add(4 * index);
        let held = e.mem.u32(slot);
        if held != 0 {
            e.call(UTILITY_REMOVE_REFERENCE, &args![held]);
        }
        e.mem.set_u32(slot, 0);
        index += 1;
    }
}

fn release_prepare_locals(e: &mut Engine, frame: u32, with_collected: bool) {
    if with_collected {
        clear_array(e, frame + 0x24, 16);
    }
    release_u64_map(e, frame + 0x48);
    release_u64_map(e, frame + 0x58);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dc_8080,
        crate::havok::hkdataobjectdict_k::hk_data_world_dict_destruct(
            e,
            crate::word_as(frame + 0x3c)
        )
    );
    clear_array(e, frame + 0x14, 8);
    clear_array(e, frame + 0x30, 4);
}

fn release_recompute_locals(e: &mut Engine, frame: u32, second_pass: bool) {
    if second_pass {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a430,
            crate::havok::components::hk_serialize_multi_map_char_ptr_destructor(
                e,
                crate::word_as(Ptr::<()>::new(frame + 0x74))
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a430,
            crate::havok::components::hk_serialize_multi_map_char_ptr_destructor(
                e,
                crate::word_as(Ptr::<()>::new(frame + 0x90))
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_77d0,
            crate::havok::components::hk_cached_hash_map_dtor(e, crate::word_as(frame + 0xd8))
        );
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00db_a430,
        crate::havok::components::hk_serialize_multi_map_char_ptr_destructor(
            e,
            crate::word_as(Ptr::<()>::new(frame + 0x4c))
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00db_a3d0,
        crate::havok::components::hk_serialize_multi_map_u64_destructor(
            e,
            crate::word_as(Ptr::<()>::new(frame + 0x18))
        )
    );
    release_u64_map(e, frame + 0x40);
}

fn release_u64_map(e: &mut Engine, map: u32) {
    let allocator = patch_router_allocator(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1e40,
        crate::havok::operations::hk_map_base_clear_and_deallocate(
            e,
            crate::word_as(map),
            crate::word_as(allocator)
        )
    );
    engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words map);
}

fn remove_reference_if_set(e: &mut Engine, object: u32) {
    if object != 0 {
        e.call(UTILITY_REMOVE_REFERENCE, &args![object]);
    }
}

fn report_and_close(e: &mut Engine, message: MessageStream, id: u32, line: u32) {
    let error_object = e.mem.u32(ERROR_OBJECT);
    e.vcall(
        error_object,
        0xc,
        &args![1u32, id, message.buffer, SOURCE_FILE_NAME, line],
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_00e0,
        crate::havok::methods::hk_ostream_destruct(e, crate::word_as(message.stream))
    );
    e.mem.free(message.stream);
    e.mem.free(message.buffer);
}

fn report_cannot_find_member(e: &mut Engine, name: u32) {
    report_error(
        e,
        |_| vec![TEXT_CANNOT_FIND_MEMBER, name],
        0xf032_edf1,
        0x92,
    );
}

fn report_error(e: &mut Engine, texts: impl FnOnce(&mut Engine) -> Vec<u32>, id: u32, line: u32) {
    e.with_stack(0x20c, |e, stream| {
        let buffer = stream.addr() + 0xc;
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_1600,
            crate::havok::methods::hk_err_stream_construct(
                e,
                crate::word_as(stream),
                crate::word_as(buffer),
                0x200u32
            )
        );
        let mut current = stream.addr();
        for text in texts(e) {
            current = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_01c0,
                crate::havok::operations::hkostream_query_offset(
                    e,
                    crate::word_as(current),
                    crate::word_as(text)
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
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_00e0,
            crate::havok::methods::hk_ostream_destruct(e, crate::word_as(stream))
        );
    });
}

fn report_version_mismatch(e: &mut Engine, frame: u32, class: u32, name: u32, version: u32) {
    let stream = frame + 0x6c;
    let buffer = frame + 0xa0;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1600,
        crate::havok::methods::hk_err_stream_construct(
            e,
            crate::word_as(stream),
            crate::word_as(buffer),
            0x200u32
        )
    );
    let to = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_7120,
        crate::havok::fields::hk_class_get_described_version(e, crate::word_as(class))
    );
    let found = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_7120,
        crate::havok::fields::hk_class_get_described_version(e, crate::word_as(class))
    );
    let mut out = append_text(e, stream, 0x010d_6168);
    out = append_text(e, out, name);
    out = append_text(e, out, 0x010d_6178);
    out = append_int(e, out, found);
    out = append_text(e, out, 0x010d_6188);
    out = append_int(e, out, version);
    out = append_text(e, out, 0x010d_61a0);
    out = append_text(e, out, name);
    out = append_text(e, out, 0x010d_61e4);
    out = append_int(e, out, version);
    out = append_text(e, out, 0x010d_61f4);
    out = append_int(e, out, to);
    out = append_text(e, out, 0x010d_61fc);
    out = append_int(e, out, version);
    append_text(e, out, 0x010d_6234);
    let handler = e.mem.u32(0x0126_8360);
    e.vcall(
        handler,
        0xc,
        &args![1u32, 0x3f79_ddb1u32, buffer, 0x010d_6144u32, 0x2feu32],
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_00e0,
        crate::havok::methods::hk_ostream_destruct(e, crate::word_as(stream))
    );
}

fn resolve_one_link(
    e: &mut Engine,
    this: Ptr,
    resolver: Ptr,
    element: u32,
    found_class_slot: u32,
) -> bool {
    let target = e.mem.u32(element + 4);
    let object = e
        .vcall(resolver.addr(), 0, &args![target, found_class_slot])
        .u32();
    if object == 0 {
        return false;
    }
    let accessor = element + 8;
    let member = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7370,
        crate::havok::fields::hk_class_member_accessor_get_class_member(
            e,
            crate::word_as(accessor)
        )
    );
    let member_class = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_6920,
        crate::havok::fields::hk_class_member_get_class(e, crate::word_as(member))
    );
    let found_class = e.mem.u32(found_class_slot);
    if class_derives(e, member_class, found_class) == 0 && found_class != member_class {
        report_error(
            e,
            |e| {
                let member_class_name = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d4_6d40,
                    crate::havok::fields::hk_class_get_name(e, crate::word_as(member_class))
                );
                let found_class_name = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d4_6d40,
                    crate::havok::fields::hk_class_get_name(e, crate::word_as(found_class))
                );
                vec![
                    TEXT_CLASS_MISMATCH,
                    found_class_name,
                    TEXT_CLASS_MISMATCH_MIDDLE,
                    member_class_name,
                ]
            },
            0xf034_ed21,
            0xb2,
        );
        return false;
    }
    let own_object = e.vcall(this.addr(), 0x18, &args![]).u32();
    if object == own_object {
        return true;
    }
    let pointer = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7210,
        crate::havok::operations::hk_class_member_accessor_as_pointer(
            e,
            crate::word_as(accessor),
            crate::word_as(0u32)
        )
    );
    e.mem.set_u32(pointer, object);
    let name = e.mem.u32(member);
    e.vcall(this.addr(), 0x28, &args![name]);
    false
}

fn ring_of(data: u32, index: u32) -> u32 {
    data.wrapping_add(index.wrapping_mul(RING_BYTES))
        .wrapping_add(RINGS_OFFSET)
}

fn ring_push(e: &mut Engine, data: u32, index: u32, front: bool, job: u32) {
    let ring = ring_of(data, index);
    if front {
        ring_push_front(e, ring, job);
    } else {
        ring_push_back(e, ring, job);
    }
}

fn ring_push_back(e: &mut Engine, ring: u32, job: u32) {
    let capacity = e.mem.i32(ring + 4);
    if e.mem.i32(ring + 0x10) >= capacity {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_56d0,
            crate::havok::components::hkjobqueue_update_mem_copy(
                e,
                crate::word_as(Ptr::<()>::new(ring)),
                crate::word_as(grown_capacity(capacity))
            )
        );
    }
    if e.mem.u32(ring + 0xc) == e.mem.u32(ring + 4) {
        e.mem.set_u32(ring + 0xc, 0);
    }
    let tail = e.mem.u32(ring + 0xc);
    let destination = (tail << 7).wrapping_add(e.mem.u32(ring));
    copy_job(e, destination, job);
    e.mem.set_u32(ring + 0xc, tail.wrapping_add(1));
    let count = e.mem.u32(ring + 0x10).wrapping_add(1);
    e.mem.set_u32(ring + 0x10, count);
}

fn ring_push_front(e: &mut Engine, ring: u32, job: u32) {
    let capacity = e.mem.i32(ring + 4);
    if e.mem.i32(ring + 0x10) >= capacity {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_56d0,
            crate::havok::components::hkjobqueue_update_mem_copy(
                e,
                crate::word_as(Ptr::<()>::new(ring)),
                crate::word_as(grown_capacity(capacity))
            )
        );
    }
    if e.mem.u32(ring + 8) == 0 {
        let capacity = e.mem.u32(ring + 4);
        e.mem.set_u32(ring + 8, capacity);
    }
    let head = e.mem.u32(ring + 8).wrapping_sub(1);
    e.mem.set_u32(ring + 8, head);
    let destination = (head << 7).wrapping_add(e.mem.u32(ring));
    copy_job(e, destination, job);
    let count = e.mem.u32(ring + 0x10).wrapping_add(1);
    e.mem.set_u32(ring + 0x10, count);
}

fn say_pointer(e: &mut Engine, stream: u32, value: u32) -> u32 {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0120,
        crate::havok::display_streams::insert_integer(
            e,
            crate::word_as(stream),
            crate::word_as(value)
        )
    ))
    .u32()
}

fn shift_down(e: &mut Engine, data: u32, index: i32, size: i32) {
    let bytes = size.wrapping_sub(index).wrapping_mul(4);
    let mut slot = data.wrapping_add((index as u32).wrapping_mul(4));
    if bytes > 0 {
        let mut steps = (((bytes - 1) as u32) >> 2) + 1;
        while steps != 0 {
            let next = e.mem.u32(slot.wrapping_add(4));
            e.mem.set_u32(slot, next);
            slot = slot.wrapping_add(4);
            steps -= 1;
        }
    }
}

fn store_native_element(
    e: &mut Engine,
    store: NativeStore,
    element: u32,
    dest: Ptr<HkArrayBase>,
    index: i32,
    element_size: u32,
) {
    let offset = (index as u32).wrapping_mul(element_size);
    match store {
        NativeStore::Bool => {
            let number = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_ac90,
                crate::havok::hkdataobject_c::hk_data_array_value_as_int(
                    e,
                    crate::word_as(element)
                )
            );
            let data = e.get(dest, HkArrayBase::m_data).addr();
            e.mem
                .set_u8(data.wrapping_add(offset), u8::from(number != 0));
        }
        NativeStore::Byte => {
            let number = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_ac90,
                crate::havok::hkdataobject_c::hk_data_array_value_as_int(
                    e,
                    crate::word_as(element)
                )
            );
            let data = e.get(dest, HkArrayBase::m_data).addr();
            e.mem.set_u8(data.wrapping_add(offset), low_byte(number));
        }
        NativeStore::Word => {
            let number = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_ac90,
                crate::havok::hkdataobject_c::hk_data_array_value_as_int(
                    e,
                    crate::word_as(element)
                )
            );
            let data = e.get(dest, HkArrayBase::m_data).addr();
            e.mem.set_u16(data.wrapping_add(offset), low_word(number));
        }
        NativeStore::Dword => {
            let number = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_ac90,
                crate::havok::hkdataobject_c::hk_data_array_value_as_int(
                    e,
                    crate::word_as(element)
                )
            );
            let data = e.get(dest, HkArrayBase::m_data).addr();
            e.mem.set_u32(data.wrapping_add(offset), number);
        }
        NativeStore::Qword => {
            let number = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_ac90,
                crate::havok::hkdataobject_c::hk_data_array_value_as_int(
                    e,
                    crate::word_as(element)
                )
            ))
            .i32();
            let data = e.get(dest, HkArrayBase::m_data).addr();
            e.mem.set_i32(data.wrapping_add(offset), number);
            e.mem
                .set_i32(data.wrapping_add(offset).wrapping_add(4), number >> 31);
        }
        NativeStore::Float => {
            let real = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_ac80,
                crate::havok::hkdataobject_c::hk_data_array_value_as_real(
                    e,
                    crate::word_as(element)
                )
            );
            let data = e.get(dest, HkArrayBase::m_data).addr();
            e.mem.set_f32(data.wrapping_add(offset), x87_quiet(real));
        }
        NativeStore::Half => {
            let real = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_ac80,
                crate::havok::hkdataobject_c::hk_data_array_value_as_real(
                    e,
                    crate::word_as(element)
                )
            );
            let data = e.get(dest, HkArrayBase::m_data).addr();
            e.mem.set_u16(
                data.wrapping_add(offset),
                low_word(x87_quiet(real).to_bits() >> 16),
            );
        }
        NativeStore::Vector => {
            let vector = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_ac50,
                crate::havok::hkdataobject_c::hk_data_array_value_as_vec(
                    e,
                    crate::word_as(element),
                    4u32
                )
            );
            let data = e.get(dest, HkArrayBase::m_data).addr();
            copy_bytes(e, data.wrapping_add(offset), vector, 16);
        }
        NativeStore::Matrix { convert, floats } => {
            let vector = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_ac50,
                crate::havok::hkdataobject_c::hk_data_array_value_as_vec(
                    e,
                    crate::word_as(element),
                    crate::word_as(floats)
                )
            );
            let data = e.get(dest, HkArrayBase::m_data).addr();
            e.call(convert, &args![data.wrapping_add(offset), vector]);
        }
        NativeStore::Matrix4 => {
            let vector = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_ac50,
                crate::havok::hkdataobject_c::hk_data_array_value_as_vec(
                    e,
                    crate::word_as(element),
                    0x10u32
                )
            );
            let data = e.get(dest, HkArrayBase::m_data).addr();
            typed_call!(crate::havok::FAMILY, 0x00dc_3710, crate::havok::object_patches::copy_matrix(e, Ptr::new(data.wrapping_add(offset)), Ptr::new(vector)); inline);
        }
    }
}

fn uid_get(e: &mut Engine, cache: u32, name: u32, version: u32) -> u64 {
    typed_call!(crate::havok::FAMILY, 0x00db_7d60, crate::havok::object_patches::hk_version_patch_manager_uid_from_class_version_get(e, Ptr::new(cache), name, version); inline)
}

fn waiting_slot(data: u32, index: i32) -> u32 {
    data.wrapping_add((index as u32).wrapping_mul(2))
        .wrapping_add(0x22)
}

fn wake_waiting(e: &mut Engine, base: u32, data: u32, index: i32) {
    decrement_u16(e, waiting_slot(data, index));
    let semaphore = e.mem.u32(
        base.wrapping_add((index as u32).wrapping_mul(4))
            .wrapping_add(0x78),
    );
    release_semaphore(e, semaphore);
}

fn with_member_accessor<R>(
    e: &mut Engine,
    owner: u32,
    name: u32,
    f: impl FnOnce(&mut Engine, u32) -> R,
) -> R {
    e.with_stack(8, |e, accessor| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_71a0,
            crate::havok::operations::hk_class_member_accessor_construct_ov2(
                e,
                crate::word_as(accessor),
                crate::word_as(owner + 0xc),
                crate::word_as(name)
            )
        );
        f(e, accessor.addr())
    })
}

fn zero_member_infos(e: &mut Engine, data: u32, from: i32, to: i32) {
    for index in from..to {
        let record = data.wrapping_add((index as u32).wrapping_mul(MEMBER_INFO_SIZE));
        if record != 0 {
            for word in 0..5 {
                e.mem.set_u32(record + 4 * word, 0);
            }
        }
    }
}

// Typed from 00d044c0
pub fn initialize_job_type(
    e: &mut Engine,
    this: Ptr,
    job_type: u32,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
) {
    let entry = job_type
        .wrapping_add(0xf)
        .wrapping_shl(4)
        .wrapping_add(this.addr());
    e.mem.set_u32(entry, a);
    e.mem.set_u32(entry.wrapping_add(4), b);
    e.mem.set_u32(entry.wrapping_add(8), c);
    e.mem.set_u32(entry.wrapping_add(12), d);
}

// Typed from 00d04590
pub fn hk_job_queue_update_job_query_rules(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let group_count = e.mem.i32(base + 0x68);
    let queues = if group_count != 0 { group_count } else { 1 };
    let extra = e.mem.u32(base + 0x1a4);
    e.mem.set_u32(base + 0x48, extra);
    if e.mem.u8(base + 0x5c) == 0 {
        let first = e.mem.u32(base + 0x24);
        e.mem.set_u32(base + 0x28, first);
    } else {
        e.mem.set_u32(base + 0x28, 0);
    }
    let first = e.mem.u32(base + 0x28);
    let after_groups = first.wrapping_add(queues as u32);
    e.mem.set_u32(base + 0x2c, after_groups);
    let shared_start = after_groups.wrapping_add(extra);
    let shared_end = e.mem.u32(base + 0x24).wrapping_add(shared_start);
    e.mem.set_u32(base + 0x4c, first);
    e.mem.set_u32(base + 0x30, shared_start);
    e.mem.set_u32(base + 0x34, shared_end);
    e.mem.set_u32(base + 0x50, shared_start);

    if group_count > 0 {
        let mut thread = 0i32;
        if e.mem.i32(base + 0x60) > 0 {
            loop {
                e.mem.set_u8(base.wrapping_add(thread as u32) + 0xea, 0xff);
                thread += 1;
                if thread >= e.mem.i32(base + 0x60) {
                    break;
                }
            }
        }
        let mut group = 0i32;
        if e.mem.i32(base + 0x68) > 0 {
            let mut offset = 0u32;
            loop {
                let groups = e.mem.u32(base + 0x64);
                let mut member = 0i32;
                if e.mem.i32(groups.wrapping_add(offset) + 4) > 0 {
                    loop {
                        let groups = e.mem.u32(base + 0x64);
                        let low = e.mem.u8(base + 0x28);
                        let list = e.mem.u32(groups.wrapping_add(offset));
                        let thread = e
                            .mem
                            .u32(list.wrapping_add((member as u32).wrapping_mul(4)));
                        e.mem.set_u8(
                            thread.wrapping_add(base).wrapping_add(0xea),
                            low.wrapping_add(low_byte(group as u32)),
                        );
                        let groups = e.mem.u32(base + 0x64);
                        member += 1;
                        if member >= e.mem.i32(groups.wrapping_add(offset) + 4) {
                            break;
                        }
                    }
                }
                group += 1;
                offset = offset.wrapping_add(0xc);
                if group >= e.mem.i32(base + 0x68) {
                    break;
                }
            }
        }
    }
    if e.mem.i32(base + 0x68) == 0 {
        let mut thread = 0i32;
        if e.mem.i32(base + 0x60) > 0 {
            loop {
                let low = e.mem.u8(base + 0x28);
                e.mem.set_u8(base.wrapping_add(thread as u32) + 0xea, low);
                thread += 1;
                if thread >= e.mem.i32(base + 0x60) {
                    break;
                }
            }
        }
    }

    let mut group = 0i32;
    if queues > 0 {
        loop {
            let slot = e
                .mem
                .u32(base + 0x28)
                .wrapping_add(group as u32)
                .wrapping_add(8)
                .wrapping_mul(18)
                .wrapping_add(base);
            let mut cursor = slot;
            let low = e.mem.u8(base + 0x28).wrapping_add(low_byte(group as u32));
            e.mem.set_u8(cursor, low);
            cursor = cursor.wrapping_add(1);
            let mut other = 0i32;
            if e.mem.i32(base + 0x68) > 0 {
                loop {
                    if group != other {
                        let value = e.mem.u8(base + 0x28).wrapping_add(low_byte(other as u32));
                        e.mem.set_u8(cursor, value);
                        cursor = cursor.wrapping_add(1);
                    }
                    other += 1;
                    if other >= e.mem.i32(base + 0x68) {
                        break;
                    }
                }
            }
            let mut shared = 0i32;
            if e.mem.i32(base + 0x24) > 0 {
                loop {
                    let value = e.mem.u8(base + 0x30).wrapping_add(low_byte(shared as u32));
                    e.mem.set_u8(cursor, value);
                    shared += 1;
                    cursor = cursor.wrapping_add(1);
                    if shared >= e.mem.i32(base + 0x24) {
                        break;
                    }
                }
            }
            if e.mem.i32(base + 0x58) == 0 {
                let mut shared = 0i32;
                if e.mem.i32(base + 0x24) > 0 {
                    loop {
                        e.mem.set_u8(cursor, low_byte(shared as u32));
                        shared += 1;
                        cursor = cursor.wrapping_add(1);
                        if shared >= e.mem.i32(base + 0x24) {
                            break;
                        }
                    }
                }
            }
            let mut rule = 0i32;
            if e.mem.i32(base + 0x48) > 0 {
                loop {
                    let value = e.mem.u8(base + 0x2c).wrapping_add(low_byte(rule as u32));
                    e.mem.set_u8(cursor, value);
                    rule += 1;
                    cursor = cursor.wrapping_add(1);
                    if rule >= e.mem.i32(base + 0x48) {
                        break;
                    }
                }
            }
            group += 1;
            e.mem.set_u8(cursor, 0xff);
            if group >= queues {
                break;
            }
        }
    }

    let mut rule = 0i32;
    if e.mem.i32(base + 0x48) > 0 {
        let mut offset = 0u32;
        let mut entry = base + 0x3d;
        loop {
            let rules = e.mem.u32(base + 0x1a0);
            let word = e.mem.u32(rules.wrapping_add(offset));
            e.mem.set_u32(entry.wrapping_sub(5), word);
            let rules = e.mem.u32(base + 0x1a0);
            let subtype = e.mem.u8(rules.wrapping_add(offset).wrapping_add(4));
            e.mem.set_u8(entry.wrapping_sub(1), subtype);
            let queue_index = e.mem.u8(base + 0x2c).wrapping_add(low_byte(rule as u32));
            e.mem.set_u8(entry, queue_index);
            let rules = e.mem.u32(base + 0x1a0);
            let thread = e.mem.u32(rules.wrapping_add(offset).wrapping_add(8));
            let table_slot = thread.wrapping_add(base).wrapping_add(0xea);
            let old_queue = i32::from(e.mem.i8(table_slot));
            e.mem.set_u8(table_slot, queue_index);
            let slot = e
                .mem
                .u32(base + 0x2c)
                .wrapping_add(rule as u32)
                .wrapping_add(8)
                .wrapping_mul(18)
                .wrapping_add(base);
            let mut cursor = slot;
            let value = e.mem.u8(base + 0x2c).wrapping_add(low_byte(rule as u32));
            e.mem.set_u8(cursor, value);
            let mut from = base.wrapping_add(
                (old_queue.wrapping_mul(9).wrapping_add(0x48) as u32).wrapping_mul(2),
            );
            cursor = cursor.wrapping_add(1);
            if e.mem.u8(from) != 0xff {
                loop {
                    let byte = e.mem.u8(from);
                    let new_index = e.mem.u8(entry);
                    if i32::from(byte as i8) != i32::from(new_index) {
                        e.mem.set_u8(cursor, byte);
                        cursor = cursor.wrapping_add(1);
                    }
                    from = from.wrapping_add(1);
                    if e.mem.u8(from) == 0xff {
                        break;
                    }
                }
            }
            rule += 1;
            e.mem.set_u8(cursor, 0xff);
            offset = offset.wrapping_add(0xc);
            entry = entry.wrapping_add(8);
            if rule >= e.mem.i32(base + 0x48) {
                break;
            }
        }
    }

    let mut semaphore_count = e.mem.u32(base + 0x30);
    let main_queue = e.mem.i8(base + 0xea);
    e.mem.set_u32(base + 0x54, i32::from(main_queue) as u32);
    let mut thread = 1i32;
    if e.mem.i32(base + 0x60) > 1 {
        loop {
            if e.mem.u8(base.wrapping_add(thread as u32) + 0xea) == main_queue as u8 {
                e.mem.set_u8(base + 0xea, low_byte(semaphore_count));
                semaphore_count = semaphore_count.wrapping_add(1);
                break;
            }
            thread += 1;
            if thread >= e.mem.i32(base + 0x60) {
                break;
            }
        }
    }

    if e.mem.u8(base + 0x74) != 0 {
        let mut index = 0i32;
        if e.mem.i32(base + 0x8c) > 0 {
            let mut slot = base + 0x78;
            loop {
                let semaphore = e.mem.u32(slot);
                if semaphore != 0 {
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00d0_4370,
                        crate::havok::lifecycle::hk_semaphore_destructor(
                            e,
                            crate::word_as(semaphore)
                        )
                    );
                    heap_free(e, semaphore, 4);
                }
                index += 1;
                slot = slot.wrapping_add(4);
                if index >= e.mem.i32(base + 0x8c) {
                    break;
                }
            }
        }
    }
    e.mem.set_u32(base + 0x8c, semaphore_count);
    let mut index = 0i32;
    if (semaphore_count as i32) > 0 {
        let mut waiting = 0x22u32;
        let mut slot = base + 0x78;
        loop {
            let data = e.mem.u32(base + 0x18);
            e.mem.set_u16(waiting.wrapping_add(data), 0);
            let block = heap_alloc(e, 4);
            let semaphore = if block != 0 {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d0_4350,
                    crate::havok::lifecycle::hk_semaphore_hk_semaphore(
                        e,
                        crate::word_as(block),
                        0u32,
                        1000u32
                    )
                )
                .addr()
            } else {
                0
            };
            e.mem.set_u32(slot, semaphore);
            index += 1;
            waiting = waiting.wrapping_add(2);
            slot = slot.wrapping_add(4);
            if index >= e.mem.i32(base + 0x8c) {
                break;
            }
        }
    }
    e.mem.set_u8(base + 0x74, 1);
}

// Typed from 00d048e0
pub fn wake_job_queue(e: &mut Engine, this: Ptr, data: Ptr) {
    let base = this.addr();
    let data = data.addr();
    let mut index = e.mem.i32(base + 0x4c);
    let end = e.mem.i32(base + 0x50);
    let mut seen_jobs = false;
    if index < end {
        let mut count = data.wrapping_add(
            (index as u32)
                .wrapping_mul(5)
                .wrapping_add(0xf)
                .wrapping_mul(4),
        );
        let mut slot = data
            .wrapping_add((index as u32).wrapping_mul(2))
            .wrapping_add(0x22);
        loop {
            if e.mem.u32(count) != 0 {
                seen_jobs = true;
                if e.mem.u16(slot) != 0 {
                    wake_waiting(e, base, data, index);
                    return;
                }
            }
            index += 1;
            count = count.wrapping_add(0x14);
            slot = slot.wrapping_add(2);
            if index >= end {
                break;
            }
        }
    }
    let shared_end = e.mem.i32(base + 0x34);
    let mut found_jobs = false;
    if index < shared_end {
        let mut count = data.wrapping_add(
            (index as u32)
                .wrapping_mul(5)
                .wrapping_add(0xf)
                .wrapping_mul(4),
        );
        loop {
            if e.mem.u32(count) != 0 {
                found_jobs = true;
                break;
            }
            index += 1;
            count = count.wrapping_add(0x14);
            if index >= shared_end {
                break;
            }
        }
    }
    if found_jobs || seen_jobs {
        let mut index = e.mem.i32(base + 0x4c);
        let queues = e.mem.i32(base + 0x8c);
        if index < queues {
            let mut slot = data
                .wrapping_add((index as u32).wrapping_mul(2))
                .wrapping_add(0x22);
            loop {
                if e.mem.u16(slot) != 0 {
                    wake_waiting(e, base, data, index);
                    return;
                }
                index += 1;
                slot = slot.wrapping_add(2);
                if index >= queues {
                    break;
                }
            }
        }
    }
}

// Typed from 00d04b00
pub fn hk_job_queue_add_job_queue_locked(
    e: &mut Engine,
    this: Ptr,
    data: Ptr,
    job: Ptr,
    flag: u32,
) {
    let index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_4890,
        crate::havok::inertia_vectors::hk_job_queue_get_queue_index_for_job(
            e,
            crate::word_as(this),
            crate::word_as(job)
        )
    ))
    .u32();
    let ring = ring_of(data.addr(), index);
    if flag == 0 {
        typed_call!(
            super::FAMILY,
            0x00d0_57f0,
            prepend_ring(e, Ptr::new(ring), job)
        );
    } else {
        typed_call!(
            super::FAMILY,
            0x00d0_57a0,
            append_ring(e, Ptr::new(ring), job)
        );
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_4990,
        crate::havok::components::hk_job_queue_release_one_waiting_thread(
            e,
            crate::word_as(this),
            crate::word_as(index as i32),
            crate::word_as(data)
        )
    );
}

// Typed from 00d04bd0
pub fn hk_job_queue_add_job_batch(e: &mut Engine, this: Ptr, batch: Ptr, flag: u32) {
    profile_record(e, LABEL_ADD_JOB_BATCH);
    let data = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_4400,
        crate::havok::lifecycle::hk_job_queue_lock_queue(e, crate::word_as(this), 0u32)
    );
    let mut position = 0i32;
    if e.mem.i32(batch.addr() + 4) > 0 {
        loop {
            e.with_stack(JOB_BYTES, |e, copy| {
                let jobs = e.mem.u32(batch.addr());
                let source = e
                    .mem
                    .u32(jobs.wrapping_add((position as u32).wrapping_mul(4)));
                let size = u32::from(e.mem.u16(source + 4));
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00cb_1260,
                    crate::dispatch::forward::hk_string_mem_cpy(
                        e,
                        crate::word_as(copy),
                        crate::word_as(source),
                        crate::word_as(size)
                    )
                );
                let index = {
                    let parameters = args![this, copy];
                    e.inline_helper().call(0x00d0_4890, &parameters).u32()
                };
                ring_push(e, data, index, flag == 0, copy.addr());
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d0_4990,
                    crate::havok::components::hk_job_queue_release_one_waiting_thread(
                        e,
                        crate::word_as(this),
                        crate::word_as(index as i32),
                        crate::word_as(Ptr::<()>::new(data))
                    )
                );
            });
            position += 1;
            if position >= e.mem.i32(batch.addr() + 4) {
                break;
            }
        }
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00d0_4420,
        crate::dispatch::forward::hk_job_queue_unlock_queue(
            e,
            crate::word_as(this),
            crate::word_as(data)
        )
    );
    profile_record(e, LABEL_END);
}

// Typed from 00d04d80
pub fn hk_job_queue_finish_job(e: &mut Engine, this: Ptr, job: Ptr, keep: u32) {
    profile_record(e, LABEL_FINISH_JOB);
    let data = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_4400,
        crate::havok::lifecycle::hk_job_queue_lock_queue(e, crate::word_as(this), 0u32)
    );
    e.with_stack(0x90, |e, answer| {
        let result = call_finish_hook(e, this.addr(), data, job.addr(), answer.addr());
        if result == 0 {
            let next = answer.addr() + 0x10;
            let index = {
                let parameters = args![this, Ptr::<()>::new(next)];
                e.inline_helper().call(0x00d0_4890, &parameters).u32()
            };
            let front = e.mem.u32(answer.addr()) == 0;
            ring_push(e, data, index, front, next);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d0_4990,
                crate::havok::components::hk_job_queue_release_one_waiting_thread(
                    e,
                    crate::word_as(this),
                    crate::word_as(index as i32),
                    crate::word_as(Ptr::<()>::new(data))
                )
            );
        }
    });
    if keep == 0 {
        let job_type = u32::from(e.mem.u8(job.addr() + 1));
        decrement_u16(e, data.wrapping_add(job_type * 2));
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00d0_4420,
        crate::dispatch::forward::hk_job_queue_unlock_queue(
            e,
            crate::word_as(this),
            crate::word_as(data)
        )
    );
    profile_record(e, LABEL_END);
}

// Typed from 00d04e80
pub fn get_next_job(
    e: &mut Engine,
    this: Ptr,
    mut finished: u32,
    job_out: Ptr,
    no_wait: u32,
) -> u32 {
    profile_record(e, LABEL_GET_NEXT_JOB);
    loop {
        let data = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_4400,
            crate::havok::lifecycle::hk_job_queue_lock_queue(e, crate::word_as(this), 0u32)
        );
        let mut fed: i32 = -1;
        if finished != 0 {
            e.with_stack(0x90, |e, answer| {
                let result = call_finish_hook(e, this.addr(), data, finished, answer.addr());
                if result == 0 {
                    let next = answer.addr() + 0x10;
                    let index = {
                        let parameters = args![this, Ptr::<()>::new(next)];
                        e.inline_helper().call(0x00d0_4890, &parameters).u32()
                    };
                    fed = index as i32;
                    let front = e.mem.u32(answer.addr()) == 0;
                    ring_push(e, data, index, front, next);
                }
            });
            let job_type = u32::from(e.mem.u8(finished + 1));
            decrement_u16(e, data.wrapping_add(job_type * 2));
            finished = 0;
        }
        let found = typed_call!(crate::havok::FAMILY, 0x00d0_5840, crate::havok::object_patches::hk_job_queue_find_job_internal(e, this, fed, Ptr::new(data), no_wait, job_out); inline);
        if found != 0xffff_ffff {
            profile_record(e, LABEL_END);
            return found;
        }
    }
}

// Typed from 00d05020
pub fn hk_job_queue_finish_add_and_get_next_job(
    e: &mut Engine,
    this: Ptr,
    type_slot: u32,
    flag: u32,
    job: Ptr,
    no_wait: u32,
) -> u32 {
    profile_record(e, LABEL_GET_NEXT_JOB);
    let mut first = true;
    loop {
        let data = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_4400,
            crate::havok::lifecycle::hk_job_queue_lock_queue(e, crate::word_as(this), 0u32)
        );
        let mut fed: i32 = -1;
        if first {
            decrement_u16(e, data.wrapping_add(type_slot.wrapping_mul(2)));
            let index = {
                let parameters = args![this, job];
                e.inline_helper().call(0x00d0_4890, &parameters).u32()
            };
            fed = index as i32;
            ring_push(e, data, index, flag == 0, job.addr());
            first = false;
        }
        let found = typed_call!(crate::havok::FAMILY, 0x00d0_5840, crate::havok::object_patches::hk_job_queue_find_job_internal(e, this, fed, Ptr::new(data), no_wait, job); inline);
        if found != 0xffff_ffff {
            profile_record(e, LABEL_END);
            return found;
        }
    }
}

// Typed from 00d051b0
pub fn hk_job_queue_process_all_jobs(e: &mut Engine, this: Ptr) -> u32 {
    e.with_stack(JOB_BYTES, |e, job| {
        let mut result = e
            .call(0x00d0_5190, &engine_core::args![this, job, 0u32])
            .u32();
        loop {
            if result != 0 {
                return result;
            }
            let job_type = u32::from(e.mem.u8(job.addr() + 1));
            let label = JOB_TYPE_LABELS
                .get(job_type as usize)
                .copied()
                .unwrap_or(LABEL_UNKNOWN_JOBS);
            profile_record(e, label);
            let table = e.mem.u32(
                job_type
                    .wrapping_add(0xf)
                    .wrapping_shl(4)
                    .wrapping_add(this.addr()),
            );
            let function = e
                .mem
                .u32(table.wrapping_add(u32::from(e.mem.u8(job.addr())).wrapping_mul(4)));
            result = e.call(function, &args![this, job]).u32();
            profile_record(e, LABEL_END);
        }
    })
}

// Typed from 00d05490
pub fn hk_job_queue_hk_job_queue(e: &mut Engine, this: Ptr, setup: Ptr) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_6da0,
        crate::havok::lifecycle::hk_critical_section_hk_critical_section(
            e,
            crate::word_as(this),
            0u32
        )
    );
    {
        let parameters = args![Ptr::<()>::new(base + 0x58)];
        e.inline_helper().call(0x00d0_5450, &parameters).ptr::<()>()
    };
    e.mem.set_u32(base + 0x1a0, 0);
    e.mem.set_u32(base + 0x1a4, 0);
    e.mem.set_u32(base + 0x1a8, EMPTY_CAPACITY);
    let thread_slot: u32 = e.global(THREAD_INDEX_SLOT);
    e.call(TLS_SET_VALUE, &args![thread_slot, 0u32]);
    let shared = heap_alloc(e, 0x170);
    if shared != 0 {
        let mut ring = shared + RINGS_OFFSET;
        for _ in 0..16 {
            typed_call!(
                super::FAMILY,
                0x00e4_6e80,
                super::vehicle_meshes::clear_count_2(e, Ptr::new(ring))
            );
            ring = ring.wrapping_add(RING_BYTES);
        }
    }
    e.mem.set_u32(base + 0x18, shared);
    e.mem.set_u8(base + 0x74, 0);
    let data = e.mem.u32(base + 0x18);
    e.mem.set_u8(data.wrapping_add(0x20), 0);
    let data = e.mem.u32(base + 0x18);
    e.mem.set_u32(data.wrapping_add(0x1c), 0);
    typed_call!(crate::havok::FAMILY, 0x00d0_5b50, crate::havok::object_patches::hk_job_queue_hw_setup_operator_(e, Ptr::new(base + 0x58), setup); inline);
    let threads = e.mem.u32(setup.addr() + 0x18);
    e.mem.set_u32(base + 0x24, threads);
    e.mem.set_u32(base + 0x70, 0);
    let mut offset = 0u32;
    while offset < 0x140 {
        let data = e.mem.u32(base + 0x18);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_56d0,
            crate::havok::components::hkjobqueue_update_mem_copy(
                e,
                crate::word_as(Ptr::<()>::new(
                    data.wrapping_add(offset).wrapping_add(RINGS_OFFSET)
                )),
                crate::word_as(0x80i32)
            )
        );
        offset += RING_BYTES;
    }
    let data = e.mem.u32(base + 0x18);
    e.mem.set_u32(data.wrapping_add(0x18), 0);
    let mut thread = 0u32;
    if e.mem.i32(base + 0x24) > 0 {
        let mut entry = base + 0xf0;
        loop {
            e.mem.set_u32(entry + 4, 0);
            e.mem.set_u32(entry, 0);
            e.mem.set_u32(entry + 8, DEFAULT_TYPE_HOOK_A);
            e.mem.set_u32(entry + 0xc, DEFAULT_TYPE_HOOK_B);
            let data = e.mem.u32(base + 0x18);
            e.mem.set_u16(data.wrapping_add(thread.wrapping_mul(2)), 0);
            let data = e.mem.u32(base + 0x18);
            let bit = 1u32.wrapping_shl(thread & 0x1f);
            thread += 1;
            entry = entry.wrapping_add(0x10);
            let mask = e.mem.u32(data.wrapping_add(0x18)) | bit;
            e.mem.set_u32(data.wrapping_add(0x18), mask);
            if (thread as i32) >= e.mem.i32(base + 0x24) {
                break;
            }
        }
    }
    e.mem.set_u32(base + 0x1c, DEFAULT_POP_HOOK);
    e.mem.set_u32(base + 0x20, DEFAULT_FINISH_HOOK);
    e.mem.set_u32(base + 0x8c, 0);
    typed_call!(crate::havok::FAMILY, 0x00d0_4590, crate::havok::object_patches::hk_job_queue_update_job_query_rules(e, this); inline);
    this
}

// Typed from 00d055c0
pub fn destroy_job_storage(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let shared = e.mem.u32(base + 0x18);
    if shared != 0 {
        let mut ring = shared + 0x16c;
        let mut remaining = 0xfi32;
        loop {
            ring = ring.wrapping_sub(RING_BYTES);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d0_56a0,
                crate::havok::components::hkjobqueue_invoke_offset(
                    e,
                    crate::word_as(Ptr::<()>::new(ring))
                )
            );
            remaining -= 1;
            if remaining < 0 {
                break;
            }
        }
        heap_free(e, shared, 0x170);
    }
    if e.mem.u8(base + 0x74) != 0 {
        let mut index = 0i32;
        if e.mem.i32(base + 0x8c) > 0 {
            let mut slot = base + 0x78;
            loop {
                let semaphore = e.mem.u32(slot);
                if semaphore != 0 {
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00d0_4370,
                        crate::havok::lifecycle::hk_semaphore_destructor(
                            e,
                            crate::word_as(semaphore)
                        )
                    );
                    heap_free(e, semaphore, 4);
                }
                index += 1;
                slot = slot.wrapping_add(4);
                if index >= e.mem.i32(base + 0x8c) {
                    break;
                }
            }
        }
    }
    let allocator = queue_heap_allocator(e);
    let capacity = e.mem.u32(base + 0x1a8);
    e.mem.set_u32(base + 0x1a4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(base + 0x1a0);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & QUEUE_CAPACITY_MASK).wrapping_mul(12)],
        );
    }
    e.mem.set_u32(base + 0x1a0, 0);
    e.mem.set_u32(base + 0x1a8, EMPTY_CAPACITY);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_f490,
        crate::havok::inertia_vectors::bhkmultithreadedsystem_update_offset(
            e,
            crate::word_as(base + 0x58)
        )
    );
    e.call(DELETE_CRITICAL_SECTION, &args![this]);
}

// Typed from 00d057a0
pub fn append_ring(e: &mut Engine, ring: Ptr, job: Ptr) {
    ring_push_back(e, ring.addr(), job.addr());
}

// Typed from 00d057f0
pub fn prepend_ring(e: &mut Engine, ring: Ptr, job: Ptr) {
    ring_push_front(e, ring.addr(), job.addr());
}

// Typed from 00d05840
pub fn hk_job_queue_find_job_internal(
    e: &mut Engine,
    this: Ptr,
    fed: i32,
    data: Ptr,
    no_wait: u32,
    job_out: Ptr,
) -> u32 {
    let base = this.addr();
    let data = data.addr();
    let thread_slot: u32 = e.global(THREAD_INDEX_SLOT);
    let number = e.call(TLS_GET_VALUE, &args![thread_slot]).u32();
    let own_queue = if number == 0 {
        e.mem.i32(base + 0x54)
    } else {
        let number = e.call(TLS_GET_VALUE, &args![thread_slot]).u32();
        i32::from(e.mem.i8(number.wrapping_add(base).wrapping_add(0xea)))
    };
    let list_offset = own_queue.wrapping_mul(9).wrapping_add(0x48) as u32;
    let mut list = base.wrapping_add(list_offset.wrapping_mul(2));
    let mut current = i32::from(e.mem.i8(list));

    let mut taken: i32 = -1;
    while current >= 0 {
        let ring = ring_of(data, current as u32);
        list = list.wrapping_add(1);
        if e.mem.i32(ring + 0x10) == 0 {
            current = i32::from(e.mem.i8(list));
            continue;
        }
        e.with_stack(JOB_BYTES, |e, job| {
            let head = e.mem.u32(ring + 8);
            let source = (head << 7).wrapping_add(e.mem.u32(ring));
            copy_job(e, job.addr(), source);
            let head = head.wrapping_add(1);
            e.mem.set_u32(ring + 8, head);
            if head == e.mem.u32(ring + 4) {
                e.mem.set_u32(ring + 8, 0);
            }
            let count = e.mem.u32(ring + 0x10).wrapping_sub(1);
            e.mem.set_u32(ring + 0x10, count);
            let answer = call_pop_hook(e, base, data, job.addr(), job_out.addr());
            if answer == 1 {
                ring_push_front(e, ring, job.addr());
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d0_4990,
                    crate::havok::components::hk_job_queue_release_one_waiting_thread(
                        e,
                        crate::word_as(this),
                        crate::word_as(current),
                        crate::word_as(Ptr::<()>::new(data))
                    )
                );
            }
            let job_type = u32::from(e.mem.u8(job.addr() + 1));
            increment_u16(e, data.wrapping_add(job_type * 2));
        });
        taken = current;
        break;
    }
    if fed != -1 && fed != taken {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_4990,
            crate::havok::components::hk_job_queue_release_one_waiting_thread(
                e,
                crate::word_as(this),
                crate::word_as(fed),
                crate::word_as(Ptr::<()>::new(data))
            )
        );
    }
    if taken >= 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00d0_4420,
            crate::dispatch::forward::hk_job_queue_unlock_queue(
                e,
                crate::word_as(this),
                crate::word_as(data)
            )
        );
        return 0;
    }

    let mut index = e.mem.i32(base + 0x4c);
    let end = e.mem.i32(base + 0x50);
    let mut sum_even = 0u32;
    let mut sum_odd = 0u32;
    if end.wrapping_sub(index) >= 2 {
        let mut pairs = ((end.wrapping_sub(index).wrapping_sub(2) as u32) >> 1).wrapping_add(1);
        let mut count = data.wrapping_add(
            (index as u32)
                .wrapping_mul(5)
                .wrapping_add(0x14)
                .wrapping_mul(4),
        );
        index = index.wrapping_add((pairs as i32).wrapping_mul(2));
        loop {
            sum_even = sum_even.wrapping_add(e.mem.u32(count.wrapping_sub(0x14)));
            sum_odd = sum_odd.wrapping_add(e.mem.u32(count));
            count = count.wrapping_add(0x28);
            pairs = pairs.wrapping_sub(1);
            if pairs == 0 {
                break;
            }
        }
    }
    let last = if index < e.mem.i32(base + 0x50) {
        e.mem.u32(
            data.wrapping_add(
                (index as u32)
                    .wrapping_mul(5)
                    .wrapping_add(0xf)
                    .wrapping_mul(4),
            ),
        )
    } else {
        0
    };
    let total = sum_even.wrapping_add(sum_odd).wrapping_add(last);
    if total == 0 {
        let mut mask = 0u32;
        let threads = e.mem.i32(base + 0x24);
        let mut thread = 0i32;
        if threads > 0 {
            loop {
                let in_use = if e
                    .mem
                    .i16(data.wrapping_add((thread as u32).wrapping_mul(2)))
                    > 0
                {
                    1
                } else {
                    let ring_index = e
                        .mem
                        .u32(base + 0x30)
                        .wrapping_add(thread as u32)
                        .wrapping_add(3)
                        .wrapping_mul(5);
                    let jobs = e.mem.u32(data.wrapping_add(ring_index.wrapping_mul(4)));
                    u32::from(jobs != 0)
                };
                mask |= in_use.wrapping_shl(thread as u32 & 0x1f);
                thread += 1;
                if thread >= threads {
                    break;
                }
            }
        }
        let no_overlap = e.mem.u32(data + 0x18) & mask == 0;
        let mask_is_zero = mask == 0;
        if no_overlap {
            let number = e.call(TLS_GET_VALUE, &args![thread_slot]).u32();
            if number == 0 {
                if mask_is_zero {
                    {
                        let parameters = args![this, Ptr::<()>::new(data)];
                        e.inline_helper().call(0x00d0_44f0, &parameters);
                    };
                }
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00d0_4420,
                    crate::dispatch::forward::hk_job_queue_unlock_queue(
                        e,
                        crate::word_as(this),
                        crate::word_as(data)
                    )
                );
                return 2;
            }
            let own = i32::from(e.mem.i8(base + 0xea));
            let slot = data
                .wrapping_add((own as u32).wrapping_mul(2))
                .wrapping_add(0x22);
            if e.mem.u16(slot) != 0 {
                decrement_u16(e, slot);
                let own = i32::from(e.mem.i8(base + 0xea));
                let semaphore = e.mem.u32(
                    base.wrapping_add((own as u32).wrapping_mul(4))
                        .wrapping_add(0x78),
                );
                release_semaphore(e, semaphore);
            }
        }
        if mask_is_zero && e.mem.u32(data + 0x1c) != 1 {
            {
                let parameters = args![this, Ptr::<()>::new(data)];
                e.inline_helper().call(0x00d0_44f0, &parameters);
            };
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00d0_4420,
                crate::dispatch::forward::hk_job_queue_unlock_queue(
                    e,
                    crate::word_as(this),
                    crate::word_as(data)
                )
            );
            return 2;
        }
    }

    if no_wait == 1 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00d0_4420,
            crate::dispatch::forward::hk_job_queue_unlock_queue(
                e,
                crate::word_as(this),
                crate::word_as(data)
            )
        );
        return 1;
    }
    let number = e.call(TLS_GET_VALUE, &args![thread_slot]).u32();
    let own = i32::from(e.mem.i8(number.wrapping_add(base).wrapping_add(0xea)));
    increment_u16(e, waiting_slot(data, own));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00d0_4420,
        crate::dispatch::forward::hk_job_queue_unlock_queue(
            e,
            crate::word_as(this),
            crate::word_as(data)
        )
    );
    profile_record(e, LABEL_NO_JOB_AVAILABLE);
    let semaphore = e.mem.u32(
        base.wrapping_add((own as u32).wrapping_mul(4))
            .wrapping_add(0x78),
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00d0_43b0,
        crate::dispatch::forward::hkjobqueue_forward_semaphore_acquire(
            e,
            crate::word_as(Ptr::<()>::new(semaphore))
        )
    );
    profile_record(e, LABEL_END);
    0xffff_ffff
}

// Typed from 00d05b50
pub fn hk_job_queue_hw_setup_operator_(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let target = this.addr();
    let other = other.addr();
    let word = e.mem.u32(other);
    e.mem.set_u32(target, word);
    let byte = e.mem.u8(other + 4);
    e.mem.set_u8(target + 4, byte);
    let word = e.mem.u32(other + 8);
    e.mem.set_u32(target + 8, word);
    let array = target + 0xc;
    let allocator = queue_heap_allocator(e);
    let old_size = e.mem.i32(array + 4);
    let new_size = e.mem.i32(other + 0x10);
    let common = if new_size > old_size {
        old_size
    } else {
        new_size
    };
    let capacity = (e.mem.u32(array + 8) & QUEUE_CAPACITY_MASK) as i32;
    if capacity < new_size {
        let doubled = capacity.wrapping_add(capacity);
        let count = if new_size < doubled {
            doubled
        } else {
            new_size
        };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(count as u32),
                crate::word_as(12u32)
            )
        );
    }

    let data = e.mem.u32(array);
    let mut excess = old_size.wrapping_sub(new_size);
    let element = data.wrapping_add((new_size as u32).wrapping_mul(12));
    if excess > 0 {
        let mut slot = element + 8;
        loop {
            let allocator = queue_heap_allocator(e);
            let capacity = e.mem.u32(slot);
            e.mem.set_u32(slot - 4, 0);
            if (capacity as i32) >= 0 {
                let block = e.mem.u32(slot - 8);
                e.vcall(
                    allocator,
                    0x10,
                    &args![block, (capacity & QUEUE_CAPACITY_MASK).wrapping_mul(4)],
                );
            }
            e.mem.set_u32(slot - 8, 0);
            e.mem.set_u32(slot, EMPTY_CAPACITY);
            slot = slot.wrapping_add(12);
            excess -= 1;
            if excess == 0 {
                break;
            }
        }
    }

    let other_data = e.mem.u32(other + 0xc);
    let data = e.mem.u32(array);
    if common > 0 {
        let mut from = other_data.wrapping_add(4);
        let mut slot = data.wrapping_add(8);
        let mut remaining = common;
        loop {
            let allocator = queue_heap_allocator(e);
            let capacity_word = e.mem.u32(slot);
            let capacity = capacity_word & QUEUE_CAPACITY_MASK;
            if (capacity as i32) < e.mem.i32(from) {
                if (capacity_word as i32) >= 0 {
                    let block = e.mem.u32(slot - 8);
                    e.vcall(allocator, 0x10, &args![block, capacity.wrapping_mul(4)]);
                }
                let wanted = e.mem.i32(from).wrapping_mul(4);
                e.with_stack(4, |e, request| {
                    e.mem.set_i32(request.addr(), wanted);
                    let block = e.vcall(allocator, 0xc, &args![request]).u32();
                    let granted = e.mem.i32(request.addr());
                    e.mem.set_u32(slot - 8, block);
                    e.mem.set_i32(slot, granted / 4);
                });
            }
            let size = e.mem.u32(from);
            let block = e.mem.u32(slot - 8);
            e.mem.set_u32(slot - 4, size);
            let source = e.mem.u32(from - 4);
            copy_ints(e, block, source, size as i32);
            from = from.wrapping_add(12);
            slot = slot.wrapping_add(12);
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }

    let data = e.mem.u32(array);
    let other_data = e.mem.u32(other + 0xc);
    let skip = (common as u32).wrapping_mul(12);
    let mut element = data.wrapping_add(skip);
    let mut from = other_data.wrapping_add(skip);
    let mut remaining = new_size.wrapping_sub(common);
    if remaining <= 0 {
        e.mem.set_i32(array + 4, new_size);
        return this;
    }
    loop {
        if element != 0 {
            e.mem.set_u32(element, 0);
            e.mem.set_u32(element + 4, 0);
            e.mem.set_u32(element + 8, EMPTY_CAPACITY);
            let wanted = e.mem.u32(from + 4);
            let allocator = queue_heap_allocator(e);
            let (block, count, capacity_word) = if wanted == 0 {
                (0, 0, EMPTY_CAPACITY)
            } else {
                e.with_stack(4, |e, request| {
                    e.mem.set_u32(request.addr(), wanted.wrapping_mul(4));
                    let block = e.vcall(allocator, 0xc, &args![request]).u32();
                    let granted = e.mem.i32(request.addr());
                    let count = granted / 4;
                    let capacity_word = if count == 0 {
                        EMPTY_CAPACITY
                    } else {
                        count as u32
                    };
                    (block, count as u32, capacity_word)
                })
            };
            e.mem.set_u32(element, block);
            e.mem.set_u32(element + 4, count);
            e.mem.set_u32(element + 8, capacity_word);
            let source = e.mem.u32(from);
            copy_ints(e, block, source, count as i32);
        }
        element = element.wrapping_add(12);
        from = from.wrapping_add(12);
        remaining -= 1;
        if remaining == 0 {
            break;
        }
    }
    e.mem.set_i32(array + 4, new_size);
    this
}

// Typed from 00db7de0
pub fn last_patch_index(e: &mut Engine, this: Ptr, mut uid: u64, follow_renames: u32) -> i32 {
    let base = this.addr();
    loop {
        let index = { let native_words = args![base + 0x18, uid, u64::MAX]; engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1cb0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u64_get_with_default(e, crate::word_as(native_words[0]), crate::word_as(native_words[1]), crate::word_as(native_words[2]), crate::word_as(native_words[3]), crate::word_as(native_words[4])); registers native_words[0], native_words[1], native_words[2], native_words[3], native_words[4]) }
            .i32();
        if index == -1 {
            return -1;
        }
        let patches = e.mem.u32(base + 0xc);
        let patch = e
            .mem
            .u32(patches.wrapping_add((index as u32).wrapping_mul(4)));
        let version = e.mem.u32(patch + 0xc);
        if version == u32::MAX {
            return index;
        }
        if follow_renames == 0 {
            let name = e.mem.u32(patch + 4);
            if name != 0 {
                let old = e.mem.u32(patch);
                if engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fa0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(e,crate::word_as(old),crate::word_as(name)); registers old, name).i32() != 0 {
                    return index;
                }
            }
        }
        let name = e.mem.u32(patch + 4);
        let cache = e.mem.u32(base + 8);
        uid = typed_call!(
            crate::havok::FAMILY,
            0x00db_7d60,
            crate::havok::object_patches::hk_version_patch_manager_uid_from_class_version_get(
                e,
                Ptr::new(cache),
                name,
                version
            )
        );
    }
}

// Typed from 00db7e70
pub fn patch_reachable(e: &mut Engine, target: u32, node: u32, multimap: Ptr, visited: Ptr) -> u32 {
    let map = visited.addr();
    let index = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_18f0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_find_key(e,crate::word_as(map),crate::word_as(node)); registers map, node).i32();
    if index <= e.mem.i32(map + 8) {
        return 0;
    }
    let allocator = router_allocator(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1870,
        crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(
            e,
            crate::word_as(map),
            crate::word_as(allocator),
            crate::word_as(node),
            crate::word_as(0u32)
        )
    );
    let mut link = typed_call!(
        crate::havok::FAMILY,
        0x00dc_8e30,
        crate::havok::hkdataobjectdict_h::fn_00dc8e30(e, multimap.addr(), node)
    );
    while link != -1 {
        let child = multimap_entry(e, multimap.addr(), link, 0);
        if child == target
            || typed_call!(
                crate::havok::FAMILY,
                0x00db_7e70,
                crate::havok::object_patches::patch_reachable(e, target, child, multimap, visited)
            ) != 0
        {
            return 1;
        }
        link = multimap_entry(e, multimap.addr(), link, 4) as i32;
    }
    0
}

// Typed from 00db7d60
pub fn hk_version_patch_manager_uid_from_class_version_get(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    version: u32,
) -> u64 {
    let base = this.addr();
    let interned = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00db_7d00,
        crate::havok::components::hkversionpatchmanager_query_string_map_get_with_default(
            e,
            crate::word_as(this),
            crate::word_as(name)
        )
    );
    let size = e.mem.u32(base + 0x14);
    let index = e
        .call(STRING_MAP_GET_OR_INSERT, &args![this, interned, size])
        .u32();
    if index == e.mem.u32(base + 0x14) {
        push_back_word(e, base + 0x10, interned);
    }
    (u64::from(version) << 32) | u64::from(index)
}

// Typed from 00db7dd0
pub fn hk_version_patch_manager_get_uid(e: &mut Engine, this: Ptr, name: u32, version: u32) -> u64 {
    let cache = e.mem.u32(this.addr() + 8);
    typed_call!(crate::havok::FAMILY, 0x00db_7d60, crate::havok::object_patches::hk_version_patch_manager_uid_from_class_version_get(e, Ptr::new(cache), name, version); inline)
}

// Typed from 00db7f50
pub fn hk_version_patch_manager_uid_from_class_version_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let map = base + 0x1c;
    e.with_stack(4, |e, valid| {
        let mut iterator = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7410, crate::havok::strings_and_transforms::hkstringmap_dispatch::hk_cached_hash_map_get_iterator(e,crate::word_as(map)); registers map).u32();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_74b0,
            crate::havok::methods::hk_cached_hash_map_is_valid(
                e,
                crate::word_as(map),
                crate::word_as(valid),
                crate::word_as(iterator)
            )
        );
        while e.mem.u8(valid.addr()) != 0 {
            let value = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d8_7440,
                crate::havok::components::hk_cached_hash_map_get_value(
                    e,
                    crate::word_as(map),
                    crate::word_as(iterator)
                )
            );
            let allocator = patch_router_allocator(e);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_56c0,
                crate::havok::world_shapes::hk_memory_router_easy_free(
                    e,
                    crate::word_as(allocator),
                    crate::word_as(value)
                )
            );
            iterator = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7480, crate::havok::strings_and_transforms::hkstringmap_dispatch::hk_cached_hash_map_get_next(e,crate::word_as(map),crate::word_as(iterator)); registers map, iterator).u32();
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d8_74b0,
                crate::havok::methods::hk_cached_hash_map_is_valid(
                    e,
                    crate::word_as(map),
                    crate::word_as(valid),
                    crate::word_as(iterator)
                )
            );
        }
    });
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_77d0,
        crate::havok::components::hk_cached_hash_map_dtor(e, crate::word_as(map))
    );
    clear_array(e, base + 0x10, 4);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_77d0,
        crate::havok::components::hk_cached_hash_map_dtor(e, crate::word_as(this))
    );
}

// Typed from 00db8000
pub fn apply_patches_finally(e: &mut Engine, world: Ptr, patches: Ptr) -> u32 {
    let world_address = world.addr();
    e.with_stack(0x68, |e, frame| {
        let s = frame.addr();
        let class = s + 0xc;
        let mut patch_index = 0;
        while patch_index < e.mem.i32(patches.addr() + 4) {
            let data = e.mem.u32(patches.addr());
            let patch = e
                .mem
                .u32(data.wrapping_add((patch_index as u32).wrapping_mul(4)));
            let old_name = e.mem.u32(patch);
            let name = if old_name != 0 {
                old_name
            } else {
                e.mem.u32(patch + 4)
            };
            e.mem.set_u32(s + 0x10, name);
            if e.mem.u32(patch + 8) == 0xffff_ffff {
                let info = s + 0x48;
                e.mem.set_u32(info, name);
                e.mem.set_u32(info + 4, e.mem.u32(patch + 0xc));
                e.mem.set_u32(info + 8, 0);
                e.mem.set_u32(info + 0xc, 0);
                e.mem.set_u32(info + 0x10, 0);
                e.mem.set_u32(info + 0x14, 0x8000_0000);
                let existing = e.vcall(world_address, 0x24, &args![name]).u32();
                if existing != 0 {
                    clear_array(e, info + 0xc, 16);
                    return 1;
                }
                e.vcall(world_address, 0xc, &args![info]);
                clear_array(e, info + 0xc, 16);
            }
            let found = e.vcall(world_address, 0x24, &args![name]).u32();
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_a650,
                crate::havok::hkdataobject_a::hk_data_class_constructor(
                    e,
                    crate::word_as(class),
                    crate::word_as(found)
                )
            );
            let new_name = e.mem.u32(patch + 4);
            let old_name = e.mem.u32(patch);
            if old_name != 0
                && new_name != 0
                && engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fa0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(e,crate::word_as(old_name),crate::word_as(new_name)); registers old_name, new_name)
                    .i32()
                    != 0
            {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00dc_7320,
                    crate::havok::hkdataobjectdict_k::hk_data_world_dict_rename_class(
                        e,
                        crate::word_as(world),
                        crate::word_as(class),
                        crate::word_as(new_name)
                    )
                );
            }
            let mut entry_index = 0;
            while entry_index < e.mem.i32(patch + 0x14) {
                let entries = e.mem.u32(patch + 0x10);
                let entry = entries.wrapping_add((entry_index as u32).wrapping_mul(8));
                let tag = e.mem.u32(entry);
                let record = e.mem.u32(entry + 4);
                match tag {
                    3 => {
                        let from = e.mem.u32(record);
                        let to = e.mem.u32(record + 4);
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_73f0, crate::havok::data_objects::hk_data_world_dict_rename_class_member(e, crate::word_as(world), crate::word_as(class), crate::word_as(from), crate::word_as(to)); registers world, class, from, to);
                    }
                    1 => {
                        let words = [0, 4, 8, 12].map(|offset| e.mem.u32(record + offset));
                        let arg0 = words[0];
                        let arg1 = words[1];
                        let arg2 = words[2];
                        let arg3 = words[3];
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_7d20, crate::havok::data_objects::hk_data_world_dict_add_class_member(e, crate::word_as(world), crate::word_as(class), crate::word_as(arg0), crate::word_as(arg1), crate::word_as(arg2), crate::word_as(arg3)); registers world, class, arg0, arg1, arg2, arg3);
                    }
                    2 => {
                        let member = e.mem.u32(record);
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_7600, crate::havok::data_objects::hk_data_world_dict_remove_class_member(e, crate::word_as(world), crate::word_as(class), crate::word_as(member)); registers world, class, member);
                    }
                    4 => {
                        let function = e.mem.u32(record + 4);
                        let objects = s + 0x30;
                        e.mem.set_u32(objects, 0);
                        e.mem.set_u32(objects + 4, 0);
                        e.mem.set_u32(objects + 8, 0x8000_0000);
                        engine_core::typed_call!(
                            crate::havok::FAMILY,
                            0x00dc_73c0,
                            crate::havok::hkdataobjectdict_d::find_objects_by_base_class(
                                e,
                                crate::word_as(world),
                                crate::word_as(name),
                                crate::word_as(objects)
                            )
                        );
                        let mut index = 0;
                        while index < e.mem.i32(objects + 4) {
                            let list = e.mem.u32(objects);
                            let object =
                                e.mem.u32(list.wrapping_add((index as u32).wrapping_mul(4)));
                            engine_core::typed_call!(
                                crate::havok::FAMILY,
                                0x00db_a760,
                                crate::havok::hkdataobject_a::hk_data_object_constructor(
                                    e,
                                    crate::word_as(s + 0x18),
                                    crate::word_as(object)
                                )
                            );
                            e.call(function, &args![s + 0x18]);
                            engine_core::typed_call!(
                                crate::havok::FAMILY,
                                0x00db_a7f0,
                                crate::havok::hkdataobject_a::hk_data_object_destructor(
                                    e,
                                    crate::word_as(s + 0x18)
                                )
                            );
                            index += 1;
                        }
                        clear_array(e, objects, 4);
                    }
                    5 => {
                        let target_name = e.mem.u32(record);
                        let target = e.vcall(world_address, 0x24, &args![target_name]).u32();
                        engine_core::typed_call!(
                            crate::havok::FAMILY,
                            0x00db_a650,
                            crate::havok::hkdataobject_a::hk_data_class_constructor(
                                e,
                                crate::word_as(s + 0x24),
                                crate::word_as(target)
                            )
                        );
                        let objects = s + 0x3c;
                        e.mem.set_u32(objects, 0);
                        e.mem.set_u32(objects + 4, 0);
                        e.mem.set_u32(objects + 8, 0x8000_0000);
                        engine_core::typed_call!(
                            crate::havok::FAMILY,
                            0x00dc_73a0,
                            crate::havok::hkdataobjectdict_d::find_objects_by_exact_class(
                                e,
                                crate::word_as(world),
                                crate::word_as(name),
                                crate::word_as(objects)
                            )
                        );
                        let mut index = 0;
                        while index < e.mem.i32(objects + 4) {
                            let list = e.mem.u32(objects);
                            let object =
                                e.mem.u32(list.wrapping_add((index as u32).wrapping_mul(4)));
                            engine_core::typed_call!(
                                crate::havok::FAMILY,
                                0x00db_a760,
                                crate::havok::hkdataobject_a::hk_data_object_constructor(
                                    e,
                                    crate::word_as(s + 0x20),
                                    crate::word_as(object)
                                )
                            );
                            engine_core::typed_call!(
                                crate::havok::FAMILY,
                                0x00dc_7dc0,
                                crate::havok::hkdataobjectdict_d::cast_object(
                                    e,
                                    crate::word_as(world),
                                    crate::word_as(s + 0x20),
                                    crate::word_as(s + 0x24)
                                )
                            );
                            engine_core::typed_call!(
                                crate::havok::FAMILY,
                                0x00db_a7f0,
                                crate::havok::hkdataobject_a::hk_data_object_destructor(
                                    e,
                                    crate::word_as(s + 0x20)
                                )
                            );
                            index += 1;
                        }
                        clear_array(e, objects, 4);
                        engine_core::typed_call!(
                            crate::havok::FAMILY,
                            0x00db_a660,
                            crate::havok::hkdataobject_a::hk_data_class_destructor(
                                e,
                                crate::word_as(s + 0x24)
                            )
                        );
                    }
                    7 => {
                        let parent_name = e.mem.u32(record + 4);
                        let parent = if parent_name != 0 {
                            e.vcall(world_address, 0x24, &args![parent_name]).u32()
                        } else {
                            0
                        };
                        engine_core::typed_call!(
                            crate::havok::FAMILY,
                            0x00db_a650,
                            crate::havok::hkdataobject_a::hk_data_class_constructor(
                                e,
                                crate::word_as(s + 0x1c),
                                crate::word_as(parent)
                            )
                        );
                        engine_core::typed_call!(
                            crate::havok::FAMILY,
                            0x00dc_7cc0,
                            crate::havok::components::hk_data_world_dict_set_class_parent(
                                e,
                                crate::word_as(world),
                                crate::word_as(class),
                                crate::word_as(s + 0x1c)
                            )
                        );
                        engine_core::typed_call!(
                            crate::havok::FAMILY,
                            0x00db_a660,
                            crate::havok::hkdataobject_a::hk_data_class_destructor(
                                e,
                                crate::word_as(s + 0x1c)
                            )
                        );
                    }
                    _ => {}
                }
                entry_index += 1;
            }
            let new_version = e.mem.u32(patch + 0xc);
            let old_version = e.mem.u32(patch + 8);
            if new_version == 0xffff_ffff {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_8870, crate::havok::data_containers::hk_data_world_dict_remove_class(e, crate::word_as(world), crate::word_as(class)));
            } else if old_version != 0xffff_ffff && old_version != new_version {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00dc_72e0,
                    crate::havok::hkdataobjectdict_d::set_class_version(
                        e,
                        crate::word_as(world),
                        crate::word_as(class),
                        crate::word_as(new_version)
                    )
                );
            }
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_a660,
                crate::havok::hkdataobject_a::hk_data_class_destructor(e, crate::word_as(class))
            );
            patch_index += 1;
        }
        0
    })
}

// Typed from 00db83c0
pub fn sort_patch_nodes(
    e: &mut Engine,
    node: i32,
    state: Ptr,
    multimap: Ptr,
    count: i32,
    stack: Ptr,
    carried: Ptr,
) -> i32 {
    let node_slot = |e: &Engine, node: i32| {
        e.mem
            .u32(state.addr())
            .wrapping_add((node as u32).wrapping_mul(4))
    };
    let slot = node_slot(e, node);
    if e.mem.i32(slot) != -1 {
        return count;
    }
    e.mem.set_i32(slot, -2);
    push_back_word(e, stack.addr(), node as u32);
    let mut count = count;
    let mut link = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dc_8e30,
        crate::havok::hkdataobjectdict_h::fn_00dc8e30(
            e,
            crate::word_as(multimap),
            crate::word_as(node)
        )
    );
    while link != -1 {
        let entries = e.mem.u32(multimap.addr());
        let child = e
            .mem
            .i32(entries.wrapping_add((link as u32).wrapping_mul(8)));
        let child_state = e.mem.i32(node_slot(e, child));
        if child_state == -2 {
            push_back_word(e, stack.addr(), child as u32);
            e.with_stack(0x8c, |e, buffer| {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_bd80, crate::havok::binary_serialization::hkbasesystem_group::string_buffer_construction_points_at_its_own_storage_and_holds_one_zero_byte(e,crate::word_as(buffer)));
                let size = e.mem.u32(stack.addr() + 4);
                e.mem.set_u32(stack.addr() + 4, size.wrapping_sub(1));
                let router = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c8_5750,
                    crate::havok::agents::memory_router(e)
                );
                let other = e.mem.u32(router + 0xc);
                let capacity = e.mem.u32(buffer.addr() + 8);
                e.mem.set_u32(buffer.addr() + 4, 0);
                if capacity & 0x8000_0000 == 0 {
                    let data = e.mem.u32(buffer.addr());
                    e.vcall(other, 0x10, &args![data, capacity & 0x3fff_ffff]);
                }
            });
        } else if child_state == -1 {
            count = typed_call!(crate::havok::FAMILY, 0x00db_83c0, crate::havok::object_patches::sort_patch_nodes(e, child, state, multimap, count, stack, carried); inline);
        }
        let entries = e.mem.u32(multimap.addr());
        link = e
            .mem
            .i32(entries.wrapping_add((link as u32).wrapping_mul(8)) + 4);
    }
    let size = e.mem.u32(stack.addr() + 4);
    e.mem.set_u32(stack.addr() + 4, size.wrapping_sub(1));
    let slot = node_slot(e, node);
    e.mem.set_i32(slot, count);
    count.wrapping_add(1)
}

// Typed from 00db8670
pub fn hk_version_patch_manager_recompute_patch_dependencies(e: &mut Engine, this: Ptr) -> u32 {
    let manager = this.addr();
    e.with_stack(0xe8, |e, frame| {
        let s = frame.addr();
        let map_a = s + 0x40;
        let multimap_u64 = s + 0x18;
        let multimap_names = s + 0x4c;
        let uid_map = manager + 0x18;
        init_map(e, map_a, U64_MAP_RESERVE);
        init_multimap(e, multimap_u64, U64_MAP_RESERVE);
        let cache = e.mem.u32(manager + 8);
        init_multimap(e, multimap_names, MAP_RESERVE);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_1e00,
            crate::havok::world_shapes::hkmap_initialize_m_hash_mod(e, crate::word_as(uid_map))
        );
        if let Some(result) = recompute_first_pass(e, manager, s, cache) {
            return result;
        }
        recompute_second_pass(e, this, s, cache)
    })
}

// Typed from 00db94b0
#[allow(clippy::too_many_arguments)]
pub fn collect_referenced_classes(
    e: &mut Engine,
    collected: Ptr,
    name: u32,
    version: u32,
    world: Ptr,
    manager: Ptr,
    new_classes: Ptr,
    states: Ptr,
) {
    let uid = typed_call!(crate::havok::FAMILY, 0x00db_7dd0, crate::havok::object_patches::hk_version_patch_manager_get_uid(e, manager, name, version); inline);
    let class = e.vcall(world.addr(), 0x24, &args![name]).u32();
    let mut index = -1;
    if class == 0 || e.vcall(class, 0xc, &args![]).u32() != version {
        index = { let native_words = args![new_classes, uid, u64::MAX]; engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1cb0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u64_get_with_default(e, crate::word_as(native_words[0]), crate::word_as(native_words[1]), crate::word_as(native_words[2]), crate::word_as(native_words[3]), crate::word_as(native_words[4])); registers native_words[0], native_words[1], native_words[2], native_words[3], native_words[4]) }
            .i32();
    }
    let state = { let native_words = args![states, uid, 0u64]; engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1cb0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u64_get_with_default(e, crate::word_as(native_words[0]), crate::word_as(native_words[1]), crate::word_as(native_words[2]), crate::word_as(native_words[3]), crate::word_as(native_words[4])); registers native_words[0], native_words[1], native_words[2], native_words[3], native_words[4]) }
        .i32();
    if index == -1 || state == 1 {
        index = { let native_words = args![manager.addr() + 0x18, uid, u64::MAX]; engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1cb0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u64_get_with_default(e, crate::word_as(native_words[0]), crate::word_as(native_words[1]), crate::word_as(native_words[2]), crate::word_as(native_words[3]), crate::word_as(native_words[4])); registers native_words[0], native_words[1], native_words[2], native_words[3], native_words[4]) }
            .i32();
    }
    if state != 2 {
        e.with_stack(0x10, |e, record| {
            e.mem.set_u32(record.addr(), (uid & 0xffff_ffff) as u32);
            e.mem.set_u32(record.addr() + 4, (uid >> 32) as u32);
            e.mem.set_i32(record.addr() + 8, index);
            if !typed_call!(crate::havok::FAMILY, 0x00db_a230, crate::havok::object_patches::find_patch_record(e, collected, record); inline) {
                typed_call!(crate::havok::FAMILY, 0x00db_a4d0, crate::havok::object_patches::insert_patch_record(e, collected, record); inline);
            }
        });
    }
    if index >= 0 {
        let patches = e.mem.u32(manager.addr() + 0xc);
        let patch = e
            .mem
            .u32(patches.wrapping_add((index as u32).wrapping_mul(4)));
        let mut entry_index = e.mem.i32(patch + 0x14) - 1;
        while entry_index >= 0 {
            let entries = e.mem.u32(patch + 0x10);
            let entry = entries.wrapping_add((entry_index as u32).wrapping_mul(8));
            if e.mem.u32(entry) == 6 {
                let dependency = e.mem.u32(entry + 4);
                let dependency_name = e.mem.u32(dependency);
                let dependency_version = e.mem.u32(dependency + 4);
                typed_call!(crate::havok::FAMILY, 0x00db_94b0, crate::havok::object_patches::collect_referenced_classes(e,
                    collected,
                    dependency_name,
                    dependency_version,
                    world,
                    manager,
                    new_classes,
                    states); inline);
            }
            entry_index -= 1;
        }
    }
}

// Typed from 00db95c0
pub fn hk_version_patch_manager_prepare_patches(
    e: &mut Engine,
    this: Ptr,
    world: Ptr,
    registry: Ptr,
    out: Ptr,
) -> u32 {
    let manager = this.addr();
    e.with_stack(0x2a0, |e, frame| {
        let s = frame.addr();
        let classes = s + 0x30;
        let pairs = s + 0x14;
        let collected = s + 0x24;
        let new_classes = s + 0x48;
        let states = s + 0x58;
        e.mem.set_u32(classes, 0);
        e.mem.set_u32(classes + 4, 0);
        e.mem.set_u32(classes + 8, 0x8000_0000);
        e.vcall(world.addr(), 0x20, &args![classes]);
        let count = e.mem.i32(classes + 4);
        e.mem.set_u32(pairs, 0);
        e.mem.set_u32(pairs + 4, 0);
        e.mem.set_u32(pairs + 8, 0x8000_0000);
        let allocator = patch_router_allocator(e);
        let capacity = (e.mem.u32(pairs + 8) & 0x3fff_ffff) as i32;
        if capacity < count {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_08c0, crate::havok::world::reserve(e, crate::word_as(allocator), crate::word_as(pairs), crate::word_as(count), crate::word_as(8u32)));
        }
        let mut index: i32 = 0;
        if e.mem.i32(classes + 4) > 0 {
            loop {
                let data = e.mem.u32(classes);
                let class = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
                let name = e.vcall(class, 8, &args![]).u32();
                let data = e.mem.u32(classes);
                let class = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
                let version = e.vcall(class, 0xc, &args![]).u32();
                let pair_data = e.mem.u32(pairs);
                let size = e.mem.u32(pairs + 4);
                let slot = pair_data.wrapping_add(size.wrapping_mul(8));
                if slot != 0 {
                    e.mem.set_u32(slot, name);
                    e.mem.set_u32(slot + 4, version);
                }
                e.mem.set_u32(pairs + 4, size.wrapping_add(1));
                index += 1;
                if index >= e.mem.i32(classes + 4) {
                    break;
                }
            }
        }
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_8030, crate::havok::components::hk_data_world_dict_construct(e, crate::word_as(s + 0x3c)));
        init_map(e, states, U64_MAP_RESERVE);
        init_map(e, new_classes, U64_MAP_RESERVE);
        let mut index: i32 = 0;
        if e.mem.i32(manager + 0x10) > 0 {
            loop {
                let patches = e.mem.u32(manager + 0xc);
                let patch = e
                    .mem
                    .u32(patches.wrapping_add((index as u32).wrapping_mul(4)));
                if {let parameters=args![Ptr::<()>::new(patch)]; e.inline_helper().call(0x00db_7cb0,&parameters).u32()} == 0 {
                    release_prepare_locals(e, s, false);
                    return 1;
                }
                if e.mem.u32(patch + 8) == 0xffff_ffff {
                    let cache = e.mem.u32(manager + 8);
                    let new_name = e.mem.u32(patch + 4);
                    let new_version = e.mem.u32(patch + 0xc);
                    let uid = uid_get(e, cache, new_name, new_version);
                    let found = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1c60, crate::havok::world_shapes::hk_map_base_find_key(e, Ptr::new(new_classes), crate::crt::words(uid).0, crate::crt::words(uid).1)) as i32;
                    if found <= e.mem.i32(new_classes + 8) {
                        release_prepare_locals(e, s, false);
                        return 1;
                    }
                    let allocator = patch_router_allocator(e);
                    let value = i64::from(index) as u64;
                    { let native_words = args![new_classes, allocator, uid, value]; engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1bc0, crate::havok::matrix_and_memory_ops::hkmap_geometry::hk_map_base_insert(e, crate::word_as(native_words[0]), crate::word_as(native_words[1]), crate::word_as(native_words[2]), crate::word_as(native_words[3]), crate::word_as(native_words[4]), crate::word_as(native_words[5])); registers native_words[0], native_words[1], native_words[2], native_words[3], native_words[4], native_words[5]) };
                }
                index += 1;
                if index >= e.mem.i32(manager + 0x10) {
                    break;
                }
            }
        }
        e.mem.set_u32(out.addr() + 4, 0);
        e.mem.set_u32(collected, 0);
        e.mem.set_u32(collected + 4, 0);
        e.mem.set_u32(collected + 8, 0x8000_0000);
        if e.mem.i32(pairs + 4) > 0 {
            let mut index: i32 = 0;
            loop {
                let data = e.mem.u32(pairs);
                let entry = data.wrapping_add((index as u32).wrapping_mul(8));
                let name = e.mem.u32(entry);
                let version = e.mem.u32(entry + 4);
                typed_call!(crate::havok::FAMILY, 0x00db_94b0, crate::havok::object_patches::collect_referenced_classes(e,
                    Ptr::new(collected),
                    name,
                    version,
                    world,
                    this,
                    Ptr::new(new_classes),
                    Ptr::new(states)); inline);
                index += 1;
                if index >= e.mem.i32(pairs + 4) {
                    break;
                }
            }
            while e.mem.u32(collected + 4) != 0 {
                if let Some(result) =
                    prepare_collected_record(e, this, world, registry.addr(), out, s)
                {
                    return result;
                }
            }
        }
        clear_array(e, collected, 16);
        let mut undo = e.mem.i32(out.addr() + 4).wrapping_sub(1);
        while undo >= 0 {
            let data = e.mem.u32(out.addr());
            let patch = e.mem.u32(data.wrapping_add((undo as u32).wrapping_mul(4)));
            prepare_undo_patch(e, patch, s);
            undo -= 1;
        }
        prepare_copy_missing_classes(e, world, s);
        release_prepare_locals(e, s, false);
        0
    })
}

// Typed from 00dba0d0
pub fn hk_version_patch_manager_apply_patches(
    e: &mut Engine,
    this: Ptr,
    world: Ptr,
    registry: Ptr,
) -> u32 {
    let base = this.addr();
    let mut registry = registry.addr();
    if registry == 0 {
        let object = e.mem.u32(0x0126_8b08);
        registry = e.vcall(object, 0x10, &args![]).u32();
    }
    e.call(UTILITY_ADD_REFERENCE, &args![registry]);
    if e.mem.u32(base + 0x1c) & 0x7fff_ffff == 0 && e.mem.u32(base + 0x10) != 0 {
        let result = typed_call!(crate::havok::FAMILY, 0x00db_8670, crate::havok::object_patches::hk_version_patch_manager_recompute_patch_dependencies(e, this); inline);
        if result == 1 {
            return 1;
        }
    }
    e.with_stack(0xc, |e, patches| {
        e.mem.set_u32(patches.addr(), 0);
        e.mem.set_u32(patches.addr() + 4, 0);
        e.mem.set_u32(patches.addr() + 8, 0x8000_0000);
        let mut result =
            typed_call!(crate::havok::FAMILY, 0x00db_95c0, crate::havok::object_patches::hk_version_patch_manager_prepare_patches(e, this, world, Ptr::new(registry), patches); inline);
        if result == 0 {
            result = typed_call!(crate::havok::FAMILY, 0x00db_8000, crate::havok::object_patches::apply_patches_finally(e, world, patches); inline);
        }
        e.call(UTILITY_REMOVE_REFERENCE, &args![registry]);
        clear_array(e, patches.addr(), 4);
        result
    })
}

// Typed from 00dba210
pub fn patch_chain_head(e: &mut Engine, this: Ptr, uid: u64) -> i32 {
    { let native_words = args![this.addr() + 0xc, uid, u64::MAX]; engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1cb0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u64_get_with_default(e, crate::word_as(native_words[0]), crate::word_as(native_words[1]), crate::word_as(native_words[2]), crate::word_as(native_words[3]), crate::word_as(native_words[4])); registers native_words[0], native_words[1], native_words[2], native_words[3], native_words[4]) }
    .i32()
}

// Typed from 00dba230
pub fn find_patch_record(e: &mut Engine, this: Ptr, key: Ptr) -> bool {
    let base = this.addr();
    let size = e.mem.i32(base + 4);
    if size > 0 {
        let low = e.mem.u32(key.addr());
        let high = e.mem.u32(key.addr() + 4);
        let mut entry = e.mem.u32(base);
        let mut index = 0;
        while index < size {
            if low == e.mem.u32(entry) && high == e.mem.u32(entry + 4) {
                return true;
            }
            index += 1;
            entry = entry.wrapping_add(16);
        }
    }
    false
}

// Typed from 00dba360
pub fn hk_serialize_multi_map_u64_insert(e: &mut Engine, this: Ptr, key: u64, value: Ptr) {
    let base = this.addr();
    let head = { let native_words = args![base + 0xc, key, u64::MAX]; engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1cb0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u64_get_with_default(e, crate::word_as(native_words[0]), crate::word_as(native_words[1]), crate::word_as(native_words[2]), crate::word_as(native_words[3]), crate::word_as(native_words[4])); registers native_words[0], native_words[1], native_words[2], native_words[3], native_words[4]) }
        .u32();
    let index = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00db_e710,
        crate::havok::components::hk_serialize_multi_map_u64_get_free_index(
            e,
            crate::word_as(this)
        )
    );
    let entry = e.mem.u32(base).wrapping_add((index as u32).wrapping_mul(8));
    let item = e.mem.u32(value.addr());
    e.mem.set_u32(entry, item);
    e.mem.set_u32(entry + 4, head);
    let allocator = patch_router_allocator(e);
    {
        let native_words = args![base + 0xc, allocator, key, i64::from(index) as u64];
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1bc0, crate::havok::matrix_and_memory_ops::hkmap_geometry::hk_map_base_insert(e, crate::word_as(native_words[0]), crate::word_as(native_words[1]), crate::word_as(native_words[2]), crate::word_as(native_words[3]), crate::word_as(native_words[4]), crate::word_as(native_words[5])); registers native_words[0], native_words[1], native_words[2], native_words[3], native_words[4], native_words[5])
    };
}

// Typed from 00dba4d0
pub fn insert_patch_record(e: &mut Engine, this: Ptr, item: Ptr) {
    let base = this.addr();
    let key = e.mem.i32(item.addr() + 8);
    let mut index = 0;
    if e.mem.i32(base + 4) > 0 {
        let mut entry = e.mem.u32(base);
        loop {
            if key < e.mem.i32(entry + 8) {
                let allocator = patch_router_allocator(e);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00db_a340,
                    crate::havok::operations::hkversionpatchmanager_invoke_2(
                        e,
                        crate::word_as(this),
                        crate::word_as(allocator),
                        crate::word_as(index),
                        item.addr()
                    )
                );
                return;
            }
            index += 1;
            entry = entry.wrapping_add(16);
            if index >= e.mem.i32(base + 4) {
                break;
            }
        }
    }
    let allocator = patch_router_allocator(e);
    let capacity = e.mem.u32(base + 8) & 0x3fff_ffff;
    if e.mem.u32(base + 4) == capacity {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(this),
                crate::word_as(16u32)
            )
        );
    }
    let size = e.mem.u32(base + 4);
    let slot = e.mem.u32(base).wrapping_add(size.wrapping_mul(16));
    if slot != 0 {
        for word in 0..4 {
            let value = e.mem.u32(item.addr() + word * 4);
            e.mem.set_u32(slot.wrapping_add(word * 4), value);
        }
    }
    e.mem.set_u32(base + 4, size.wrapping_add(1));
}

// Typed from 00dbb260
pub fn hk_native_data_object_impl_create(
    e: &mut Engine,
    world: Ptr<HkDataWorldNative>,
    pair: u32,
) -> u32 {
    let class = e.mem.u32(pair + 4);
    if class != 0 {
        let world_vtable = e.mem.u32(world.addr());
        let name = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_6d40,
            crate::havok::fields::hk_class_get_name(e, crate::word_as(class))
        );
        let find_class = e.mem.u32(world_vtable + 0x24);
        let found = e.call(find_class, &args![world, name]).u32();
        if found == 0 {
            let message = open_message_stream(e);
            let class = e.mem.u32(pair + 4);
            let name = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d4_6d40,
                crate::havok::fields::hk_class_get_name(e, crate::word_as(class))
            );
            let object = e.mem.u32(pair);
            let stream = say(e, message.stream, TEXT_IGNORE_OBJECT);
            let stream = say_pointer(e, stream, object);
            let stream = say(e, stream, TEXT_CLASS_OPEN);
            let stream = say(e, stream, name);
            say(e, stream, TEXT_NOT_REGISTERED_PROVIDED);
            report_and_close(e, message, 0x1800_473a, 0x2c7);
            e.mem.set_u32(pair, 0);
            e.mem.set_u32(pair + 4, 0);
        } else {
            let found_class = e.mem.u32(found + 0xc);
            e.mem.set_u32(pair + 4, found_class);
        }
    }
    let object = allocate(e, 0x18);
    init_ref_counted(e, object, 0x18, OBJECT_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_73d0,
        crate::havok::lifecycle::hk_class_accessor_construct(
            e,
            crate::word_as(object + 0xc),
            crate::word_as(pair)
        )
    );
    e.mem.set_u32(object + 0x14, world.addr());
    object
}

// Typed from 00dbb360
pub fn hk_data_world_native_constructor(
    e: &mut Engine,
    this: Ptr<HkDataWorldNative>,
) -> Ptr<HkDataWorldNative> {
    let me = this.addr();
    e.set(this, HkDataWorldNative::reference_count, 1);
    e.mem.set_u32(me, WORLD_VTABLE);
    e.set(this, HkDataWorldNative::class_registry, Ptr::NULL);
    e.set(this, HkDataWorldNative::instance_registry, Ptr::NULL);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7790,
        crate::havok::components::hk_cached_hash_map_hk_cached_hash_map(
            e,
            crate::word_as(me + 0x10),
            crate::word_as(me & 0xffff_ff00)
        )
    );
    e.set(this, HkDataWorldNative::contents_class, Ptr::NULL);
    e.set(this, HkDataWorldNative::contents, Ptr::NULL);
    let singleton = e.mem.u32(REGISTRY_SINGLETON);
    let registry = e.vcall(singleton, 0x14, &args![]).u32();
    add_reference_if_set(e, registry);
    let held = e.get(this, HkDataWorldNative::instance_registry).addr();
    remove_reference_if_set(e, held);
    e.set(
        this,
        HkDataWorldNative::instance_registry,
        Ptr::new(registry),
    );
    let singleton = e.mem.u32(REGISTRY_SINGLETON);
    let registry = e.vcall(singleton, 0x10, &args![]).u32();
    add_reference_if_set(e, registry);
    let held = e.get(this, HkDataWorldNative::class_registry).addr();
    remove_reference_if_set(e, held);
    e.set(this, HkDataWorldNative::class_registry, Ptr::new(registry));
    this
}

// Typed from 00dbb3f0
pub fn hk_data_world_native_destructor(e: &mut Engine, this: Ptr<HkDataWorldNative>) {
    let me = this.addr();
    let map = me + 0x10;
    e.mem.set_u32(me, WORLD_VTABLE);
    let mut iterator = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7410, crate::havok::strings_and_transforms::hkstringmap_dispatch::hk_cached_hash_map_get_iterator(e,crate::word_as(map)); registers map).u32();
    let mut valid = map_iterator_is_valid(e, map, iterator);
    while valid {
        let value = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_7440,
            crate::havok::components::hk_cached_hash_map_get_value(
                e,
                crate::word_as(map),
                crate::word_as(iterator)
            )
        );
        if value != 0 {
            e.vcall(value, 0, &args![1u32]);
        }
        iterator = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7480, crate::havok::strings_and_transforms::hkstringmap_dispatch::hk_cached_hash_map_get_next(e,crate::word_as(map),crate::word_as(iterator)); registers map, iterator).u32();
        valid = map_iterator_is_valid(e, map, iterator);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_77d0,
        crate::havok::components::hk_cached_hash_map_dtor(e, crate::word_as(map))
    );
    let held = e.get(this, HkDataWorldNative::instance_registry).addr();
    remove_reference_if_set(e, held);
    e.set(this, HkDataWorldNative::instance_registry, Ptr::NULL);
    let held = e.get(this, HkDataWorldNative::class_registry).addr();
    remove_reference_if_set(e, held);
    e.set(this, HkDataWorldNative::class_registry, Ptr::NULL);
    e.mem.set_u32(me, BASE_OBJECT_VTABLE);
}

// Typed from 00dbb730
pub fn hk_data_world_native_set_contents(
    e: &mut Engine,
    this: Ptr<HkDataWorldNative>,
    object: u32,
    class: u32,
) {
    let me = this.addr();
    e.set(this, HkDataWorldNative::contents, Ptr::new(object));
    let found = if class_has_vtable(e, class) {
        let instance_registry = e.get(this, HkDataWorldNative::instance_registry).addr();
        let instance_vtable = e.mem.u32(instance_registry);
        let name_registry = e.get(this, HkDataWorldNative::class_registry).addr();
        let class_of_object = e.mem.u32(instance_vtable + 0x10);
        let hk_class = e
            .call(class_of_object, &args![instance_registry, object])
            .u32();
        if hk_class != 0 {
            let name_vtable = e.mem.u32(name_registry);
            let name = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d4_6d40,
                crate::havok::fields::hk_class_get_name(e, crate::word_as(hk_class))
            );
            let lookup = e.mem.u32(name_vtable + 0x10);
            e.call(lookup, &args![name_registry, name]).u32()
        } else {
            0
        }
    } else {
        let name_registry = e.get(this, HkDataWorldNative::class_registry).addr();
        let name_vtable = e.mem.u32(name_registry);
        let name = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_6d40,
            crate::havok::fields::hk_class_get_name(e, crate::word_as(class))
        );
        let lookup = e.mem.u32(name_vtable + 0x10);
        e.call(lookup, &args![name_registry, name]).u32()
    };
    e.set(this, HkDataWorldNative::contents_class, Ptr::new(found));
    if found == 0 {
        let message = open_message_stream(e);
        let name = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_6d40,
            crate::havok::fields::hk_class_get_name(e, crate::word_as(class))
        );
        let stream = say(e, message.stream, TEXT_CANNOT_SET_CONTENTS);
        let stream = say_pointer(e, stream, object);
        let stream = say(e, stream, TEXT_CLASS_OPEN);
        let stream = say(e, stream, name);
        say(e, stream, TEXT_NOT_REGISTERED_IGNORE);
        report_and_close(e, message, 0x1800_473b, 0x2fc);
        e.mem.set_u32(me + 0x20, 0);
    }
}

// Typed from 00dbb840
pub fn hk_data_world_native_find_all_classes(
    e: &mut Engine,
    this: Ptr<HkDataWorldNative>,
    out: u32,
) {
    let me = this.addr();
    let registry = e.get(this, HkDataWorldNative::class_registry).addr();
    if registry == 0 {
        return;
    }
    e.with_stack(12, |e, local| {
        let local = local.addr();
        e.mem.set_u32(local, 0);
        e.mem.set_u32(local + 4, 0);
        e.mem.set_u32(local + 8, 0x8000_0000);
        e.vcall(registry, 0x14, &args![local]);
        let count = e.mem.i32(local + 4);
        let mut index = 0;
        while index < count {
            let data = e.mem.u32(local);
            let hk_class = e.mem.u32(data + index as u32 * 4);
            let flags = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d4_7280,
                crate::havok::fields::hk_class_get_flags(e, crate::word_as(hk_class))
            );
            if e.mem.u8(flags) & 1 == 0 {
                let world_vtable = e.mem.u32(me);
                let data = e.mem.u32(local);
                let hk_class = e.mem.u32(data + index as u32 * 4);
                let name = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d4_6d40,
                    crate::havok::fields::hk_class_get_name(e, crate::word_as(hk_class))
                );
                let find_class = e.mem.u32(world_vtable + 0x24);
                let class = e.call(find_class, &args![this, name]).u32();
                let allocator = router_allocator(e);
                if e.mem.u32(out + 4) == e.mem.u32(out + 8) & 0x3fff_ffff {
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00c9_0940,
                        crate::havok::world::reserve_more(
                            e,
                            crate::word_as(allocator),
                            crate::word_as(out),
                            crate::word_as(4u32)
                        )
                    );
                }
                let size = e.mem.u32(out + 4);
                let slot = e.mem.u32(out).wrapping_add(size.wrapping_mul(4));
                e.mem.set_u32(slot, class);
                e.mem.set_u32(out + 4, size.wrapping_add(1));
            }
            index += 1;
        }
        let allocator = router_allocator(e);
        let capacity = e.mem.u32(local + 8);
        e.mem.set_u32(local + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(local);
            let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
    });
}

// Typed from 00dbbab0
pub fn hk_data_object_native_access_by_name(
    e: &mut Engine,
    this: Ptr<HkDataObjectNative>,
    out: Ptr,
    name: u32,
) -> Ptr {
    with_member_accessor(e, this.addr(), name, |_, _| {});
    e.mem.set_u32(out.addr() + 4, name);
    e.mem.set_u32(out.addr(), this.addr());
    out
}

// Typed from 00dbbae0
pub fn hk_data_object_native_has_member(
    e: &mut Engine,
    this: Ptr<HkDataObjectNative>,
    name: u32,
) -> bool {
    with_member_accessor(e, this.addr(), name, |e, accessor| {
        e.with_stack(4, |e, flag| {
            let flag = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d8_71e0,
                crate::havok::methods::hk_class_member_accessor_is_ok(
                    e,
                    crate::word_as(accessor),
                    crate::word_as(flag)
                )
            );
            e.mem.u8(flag) != 0
        })
    })
}

// Typed from 00dbbb60
pub fn hk_data_object_native_as_vec(
    e: &mut Engine,
    this: Ptr<HkDataObjectNative>,
    name: u32,
    _unused_2: u32,
) -> u32 {
    with_member_accessor(e, this.addr(), name, |e, accessor| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_7200,
            crate::havok::fields::hk_class_member_accessor_get_address(e, crate::word_as(accessor))
        )
    })
}

// Typed from 00dbbca0
pub fn hk_data_array_native_as_real(
    e: &mut Engine,
    this: Ptr<HkDataArrayNative>,
    index: u32,
) -> f32 {
    let member_type = e.get(this, HkDataArrayNative::member_type);
    if member_type == 0xb {
        let address = element_address(e, this, index);
        f32::from_bits(x87_quiet_bits(e.mem.u32(address)))
    } else if member_type == 0x20 {
        let address = element_address(e, this, index);
        let half = i32::from(e.mem.i16(address));
        f32::from_bits(x87_quiet_bits((half << 16) as u32))
    } else {
        0.0
    }
}

// Typed from 00dbbd70
pub fn hk_data_array_native_as_int64(
    e: &mut Engine,
    this: Ptr<HkDataArrayNative>,
    index: u32,
) -> u64 {
    let address = element_address(e, this, index);
    e.mem.u64(address)
}

// Typed from 00dc1c50
pub fn hk_data_object_util_get_type_from_member_type(
    e: &mut Engine,
    member_type: u32,
    subtype: u32,
    class: Ptr,
    array: u32,
) -> u32 {
    let (kind, sub) = if member_type == 0x18 || member_type == 0x1f {
        (subtype, 0)
    } else {
        (member_type, subtype)
    };
    let mut result: u32 = e.global(MEMBER_TYPE_TABLE.wrapping_add(kind.wrapping_mul(4)));
    if result == 0x10 && sub <= 0x21 {
        if sub == 4 {
            result = 0x11;
        } else if sub == 0x19 {
            let mut plain = true;
            let mut index = 0i32;
            let mut count = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f00, crate::havok::class_metadata::reflection_havok::hk_class_get_num_members(e,crate::word_as(class)); registers class).i32();
            if count > 0 {
                loop {
                    let member = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f20, crate::havok::class_metadata::reflection_havok::hk_class_get_member(e,crate::word_as(class),crate::word_as(index)); registers class, index).u32();
                    let member_kind = u32::from(e.mem.u8(member + 0xc));
                    if member_kind == 0x16 || (member_kind > 0x19 && member_kind <= 0x1b) {
                        plain = false;
                        break;
                    }
                    index += 1;
                    count = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f00, crate::havok::class_metadata::reflection_havok::hk_class_get_num_members(e,crate::word_as(class)); registers class).i32();
                    if index >= count {
                        break;
                    }
                }
            }
            result = u32::from(plain) + 0x18;
        } else {
            let value: u32 = e.global(MEMBER_TYPE_TABLE.wrapping_add(sub.wrapping_mul(4)));
            result = value | 0x10;
        }
    }
    if array != 0 {
        result |= 0x20;
    }
    result
}

// Typed from 00dc1d30
pub fn copier_copy_into_native_array(
    e: &mut Engine,
    this: Ptr<Copier>,
    dest: Ptr<HkArrayBase>,
    member: Ptr<HkClassMember>,
    array: Ptr,
) -> u32 {
    const VALUE: u32 = 0x00;
    const OBJECT_TEMP: u32 = 0x08;
    const PAIR: u32 = 0x10;
    if engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00db_ac00,
        crate::havok::hkdataobject_c::hk_data_array_get_size(e, crate::word_as(array))
    ) == 0
    {
        if e.get(member, HkClassMember::m_type) == 0x16 {
            e.set(dest, HkArrayBase::m_capacityAndFlags, NOT_OWNED);
        }
        return 0;
    }
    e.with_stack(0x20, |e, frame| {
        let f = frame.addr();
        let flag = u32::from((!e.get(member, HkClassMember::m_flags) >> 9) & 1);
        let subtype = u32::from(e.get(member, HkClassMember::m_subtype));
        if subtype > 0x21 {
            return 1;
        }
        let mut result = 0u32;
        let mut element_size = 0i32;
        let add_chunk = match subtype {
            0 => false,
            0x14 | 0x1c => {
                let size = if subtype == 0x14 { 4 } else { 8 };
                alloc_elements(e, dest, array, size);
                element_size = size as i32;
                let count = e.get(dest, HkArrayBase::m_size);
                let data = e.get(dest, HkArrayBase::m_data).addr();
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x00cb_1280, crate::dispatch::forward::hk_string_mem_set(e, crate::word_as(data), crate::word_as(0u32), crate::word_as(count.wrapping_mul(size as i32))));
                let mut index = 0i32;
                if engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, crate::word_as(array))) > 0 {
                    loop {
                        let element = e
                            .call(DATA_ARRAY_ELEMENT_OV2, &args![array, f + VALUE, index])
                            .u32();
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_aca0, crate::havok::hkdataobject_d::data_array_value_as_object(e, crate::word_as(element), crate::word_as(f + OBJECT_TEMP)));
                        if engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a980, crate::havok::hkdataobject_b::hk_data_object_is_null(e, crate::word_as(f + OBJECT_TEMP)); registers f + OBJECT_TEMP).u32() == 0 {
                            {let parameters=args![this,
                                Ptr::<()>::new(f + PAIR),
                                Ptr::<()>::new(f + OBJECT_TEMP),
                                flag]; e.inline_helper().call(0x00dc_4430,&parameters);};
                            let native = e.mem.u32(f + PAIR);
                            if native == 0 {
                                result = 1;
                            } else {
                                let data = e.get(dest, HkArrayBase::m_data).addr();
                                let slot = data.wrapping_add((index as u32).wrapping_mul(size));
                                e.mem.set_u32(slot, native);
                                if subtype == 0x1c {
                                    let class = e.mem.u32(f + PAIR + 4);
                                    e.mem.set_u32(slot + 4, class);
                                }
                            }
                        }
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, crate::word_as(f + OBJECT_TEMP)));
                        index += 1;
                        if index >= engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, crate::word_as(array))) {
                            break;
                        }
                    }
                }
                true
            }
            0x19 => {
                let first = e
                    .call(DATA_ARRAY_ELEMENT_OV2, &args![array, f + VALUE, 0i32])
                    .u32();
                let object = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_aca0, crate::havok::hkdataobject_d::data_array_value_as_object(e, crate::word_as(first), crate::word_as(f + OBJECT_TEMP))).addr();
                let class = typed_call!(crate::havok::FAMILY, 0x00dc_3a80, crate::havok::object_patches::copier_get_member_class_and_check(e, this, member, Ptr::new(object)); inline);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, crate::word_as(f + OBJECT_TEMP)));
                if class == 0 {
                    false
                } else {
                    let count = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, crate::word_as(array)));
                    e.set(dest, HkArrayBase::m_size, count);
                    let object_size = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_70d0, crate::havok::fields::hk_class_get_object_size(e, crate::word_as(class)));
                    let total = object_size.wrapping_mul(e.get(dest, HkArrayBase::m_size));
                    let allocator = utility_router_allocator(e, 0x10);
                    let block = e.with_stack(4, |e, request| {
                        e.mem.set_i32(request.addr(), total);
                        e.vcall(allocator, 0xc, &args![request]).u32()
                    });
                    e.set(dest, HkArrayBase::m_data, Ptr::new(block));
                    element_size = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_70d0, crate::havok::fields::hk_class_get_object_size(e, crate::word_as(class)));
                    let object_size = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_70d0, crate::havok::fields::hk_class_get_object_size(e, crate::word_as(class)));
                    let count = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, crate::word_as(array)));
                    let data = e.get(dest, HkArrayBase::m_data).addr();
                    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00cb_1280, crate::dispatch::forward::hk_string_mem_set(e, crate::word_as(data), crate::word_as(0u32), crate::word_as(object_size.wrapping_mul(count))));
                    let mut index = 0i32;
                    if engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, crate::word_as(array))) > 0 {
                        loop {
                            if result != 0 {
                                break;
                            }
                            let size = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_70d0, crate::havok::fields::hk_class_get_object_size(e, crate::word_as(class)));
                            let data = e.get(dest, HkArrayBase::m_data).addr();
                            let target = data.wrapping_add(size.wrapping_mul(index) as u32);
                            let element = e
                                .call(DATA_ARRAY_ELEMENT_OV2, &args![array, f + VALUE, index])
                                .u32();
                            let object =
                                engine_core::typed_call!(crate::havok::FAMILY, 0x00db_aca0, crate::havok::hkdataobject_d::data_array_value_as_object(e, crate::word_as(element), crate::word_as(f + OBJECT_TEMP)));
                            result = typed_call!(crate::havok::FAMILY, 0x00dc_2d60, crate::havok::object_patches::copier_fill_native_members(e, this, target, object.cast()); inline);
                            engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, crate::word_as(f + OBJECT_TEMP)));
                            index += 1;
                            if index >= engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, crate::word_as(array))) {
                                break;
                            }
                        }
                    }
                    element_size > 0
                }
            }
            0x1d => {
                alloc_elements(e, dest, array, 4);
                copy_native_array_strings(
                    e,
                    this,
                    dest,
                    array,
                    subtype,
                    flag,
                    f + VALUE,
                    &mut result,
                );

                alloc_elements(e, dest, array, 4);
                element_size = 4;
                copy_native_array_strings(
                    e,
                    this,
                    dest,
                    array,
                    subtype,
                    flag,
                    f + VALUE,
                    &mut result,
                );
                true
            }
            0x21 => {
                alloc_elements(e, dest, array, 4);
                element_size = 4;
                copy_native_array_strings(
                    e,
                    this,
                    dest,
                    array,
                    subtype,
                    flag,
                    f + VALUE,
                    &mut result,
                );
                true
            }
            _ => match native_store(subtype) {
                Some((size, store)) => {
                    alloc_elements(e, dest, array, size);
                    element_size = size as i32;
                    let mut index = 0i32;
                    if engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, crate::word_as(array))) > 0 {
                        loop {
                            let element = e
                                .call(DATA_ARRAY_ELEMENT_OV2, &args![array, f + VALUE, index])
                                .u32();
                            store_native_element(e, store, element, dest, index, size);
                            index += 1;
                            if index >= engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, crate::word_as(array))) {
                                break;
                            }
                        }
                    }
                    true
                }
                None => return 1,
            },
        };
        if add_chunk {
            let size = e.get(dest, HkArrayBase::m_size);
            let data = e.get(dest, HkArrayBase::m_data).addr();
            let packfile = e.get(this, Copier::packfile);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_3ce0, crate::havok::components::hk_packfile_data_add_chunk(e, crate::word_as(packfile), crate::word_as(data), size.wrapping_mul(element_size) as u32, 0x18u32));
        }
        if e.get(member, HkClassMember::m_type) == 0x16 {
            let size = e.get(dest, HkArrayBase::m_size);
            e.set(dest, HkArrayBase::m_capacityAndFlags, size as u32);
            if e.get(this, Copier::flag) == 0 {
                e.set(
                    dest,
                    HkArrayBase::m_capacityAndFlags,
                    (size as u32) | NOT_OWNED,
                );
            }
        }
        result
    })
}

// Typed from 00dc2d60
pub fn copier_fill_native_members(
    e: &mut Engine,
    this: Ptr<Copier>,
    target: u32,
    object: Ptr,
) -> u32 {
    const CLASS_TEMP: u32 = 0x00;
    const VALUE: u32 = 0x08;
    const ARRAY_TEMP: u32 = 0x10;
    const OBJECT_TEMP: u32 = 0x14;
    const ELEMENT: u32 = 0x18;
    const ELEMENT_2: u32 = 0x20;
    e.with_stack(0x30, |e, frame| {
        let f = frame.addr();
        let mut result = 0u32;
        let class_ret = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a850, crate::havok::hkdataobject_a::hk_data_object_get_class(e, crate::word_as(object), crate::word_as(f + CLASS_TEMP))).addr();
        let class_name = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a680, crate::havok::hkdataobject_a::hk_data_class_get_name(e, crate::word_as(class_ret)));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a660, crate::havok::hkdataobject_a::hk_data_class_destructor(e, crate::word_as(f + CLASS_TEMP)));
        let registry = e.get(this, Copier::registry).addr();
        let mut class = e.vcall(registry, 0x10, &args![class_name]).u32();
        while class != 0 {
            let mut member_number = 0i32;
            if engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f70, crate::havok::fields::hk_class_get_num_declared_members(e, crate::word_as(class))) > 0 {
                loop {
                    let member = e
                        .call(UTILITY_CLASS_GET_DECLARED_MEMBER, &args![class, member_number])
                        .u32();
                    let member_ptr: Ptr<HkClassMember> = Ptr::new(member);
                    let field =
                        target.wrapping_add(u32::from(e.get(member_ptr, HkClassMember::m_offset)));
                    let name = e.get(member_ptr, HkClassMember::m_name);
                    let member_type = u32::from(e.get(member_ptr, HkClassMember::m_type));
                    if engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a910, crate::havok::hkdataobject_b::hk_data_object_has_member(e, crate::word_as(object), crate::word_as(name))) == 0 {
                        if member_type == 0x16 {
                            e.mem.set_u32(field + 8, 0x8000_0000);
                        }
                    } else {
                        let value = f + VALUE;
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a870, crate::havok::hkdataobject_a::hk_data_object_operator(e, crate::word_as(object), crate::word_as(value), crate::word_as(name)));
                        let mut array_size =
                            engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_6940, crate::havok::methods::hk_class_member_get_cstyle_array_size(e, crate::word_as(member)));
                        if array_size == 0 {
                            array_size = 1;
                        }
                        let element_size =
                            engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_6980, crate::havok::class_and_stream_ops::hkclassmember_service::hk_class_member_get_size_in_bytes(e,crate::word_as(member)); registers member).i32() / array_size;
                        let flag = u32::from((!e.get(member_ptr, HkClassMember::m_flags) >> 9) & 1);
                        match member_type {
                            1..=0x12 | 0x19 | 0x1c | 0x1d | 0x1e | 0x20 | 0x21 => {
                                if array_size == 1 {
                                    let member_class =
                                        engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_6920, crate::havok::fields::hk_class_member_get_class(e, crate::word_as(member)));
                                    result = fill_native_simple_member(
                                        e,
                                        this,
                                        &OBJECT_ACCESSORS,
                                        field,
                                        member_type,
                                        Ptr::new(value),
                                        member_class,
                                        flag,
                                    );
                                } else {
                                    engine_core::typed_call!(crate::havok::FAMILY, 0x00db_afb0, crate::havok::hkdataobject_d::object_value_as_array(e, crate::word_as(value), crate::word_as(f + ARRAY_TEMP)));
                                    let mut element_number = 0i32;
                                    let mut destination = field;
                                    let mut size =
                                        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, crate::word_as(f + ARRAY_TEMP)));
                                    if size > 0 {
                                        loop {
                                            if result != 0 {
                                                break;
                                            }
                                            let member_class =
                                                engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_6920, crate::havok::fields::hk_class_member_get_class(e, crate::word_as(member)));
                                            let element = e
                                                .call(
                                                    DATA_ARRAY_ELEMENT,
                                                    &args![
                                                        f + ARRAY_TEMP,
                                                        f + ELEMENT,
                                                        element_number
                                                    ],
                                                )
                                                .u32();
                                            let done = fill_native_simple_member(
                                                e,
                                                this,
                                                &ARRAY_ACCESSORS,
                                                destination,
                                                member_type,
                                                Ptr::new(element),
                                                member_class,
                                                flag,
                                            );
                                            element_number += 1;
                                            destination =
                                                destination.wrapping_add(element_size as u32);
                                            result = done;
                                            size = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, crate::word_as(f + ARRAY_TEMP)));
                                            if element_number >= size {
                                                break;
                                            }
                                        }
                                    }
                                    engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ab70, crate::havok::hkdataobject_c::hk_data_array_destructor(e, crate::word_as(f + ARRAY_TEMP)));
                                }
                            }
                            0x14 => {
                                let subtype =
                                    u32::from(e.get(member_ptr, HkClassMember::m_subtype));
                                if subtype == 2 {
                                    if array_size == 1 {
                                        result = fill_native_simple_member(
                                            e,
                                            this,
                                            &OBJECT_ACCESSORS,
                                            field,
                                            0x1d,
                                            Ptr::new(value),
                                            0,
                                            flag,
                                        );
                                    } else {
                                        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_afb0, crate::havok::hkdataobject_d::object_value_as_array(e, crate::word_as(value), crate::word_as(f + ARRAY_TEMP)));
                                        let mut element_number = 0i32;
                                        let mut destination = field;
                                        let size = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, crate::word_as(f + ARRAY_TEMP)));
                                        if size > 0 {
                                            loop {
                                                if result != 0 {
                                                    break;
                                                }
                                                let element = e
                                                    .call(
                                                        DATA_ARRAY_ELEMENT,
                                                        &args![
                                                            f + ARRAY_TEMP,
                                                            f + ELEMENT,
                                                            element_number
                                                        ],
                                                    )
                                                    .u32();
                                                let done = fill_native_simple_member(
                                                    e,
                                                    this,
                                                    &ARRAY_ACCESSORS,
                                                    destination,
                                                    0x1d,
                                                    Ptr::new(element),
                                                    0,
                                                    flag,
                                                );
                                                destination =
                                                    destination.wrapping_add(element_size as u32);
                                                result = done;
                                                element_number += 1;
                                                let size = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, crate::word_as(f + ARRAY_TEMP)));
                                                if element_number >= size {
                                                    break;
                                                }
                                            }
                                        }
                                        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ab70, crate::havok::hkdataobject_c::hk_data_array_destructor(e, crate::word_as(f + ARRAY_TEMP)));
                                    }
                                } else if subtype == 0x19 {
                                    if array_size == 1 {
                                        let object_ptr = e
                                            .call(
                                                OBJECT_VALUE_AS_OBJECT,
                                                &args![value, f + OBJECT_TEMP],
                                            )
                                            .u32();
                                        let member_class = typed_call!(crate::havok::FAMILY, 0x00dc_3a80, crate::havok::object_patches::copier_get_member_class_and_check(e,
                                            this,
                                            member_ptr,
                                            Ptr::new(object_ptr)); inline);
                                        result = fill_native_simple_member(
                                            e,
                                            this,
                                            &OBJECT_ACCESSORS,
                                            field,
                                            member_type,
                                            Ptr::new(value),
                                            member_class,
                                            flag,
                                        );
                                        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, crate::word_as(f + OBJECT_TEMP)));
                                    } else {
                                        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_afb0, crate::havok::hkdataobject_d::object_value_as_array(e, crate::word_as(value), crate::word_as(f + ARRAY_TEMP)));
                                        let mut element_number = 0i32;
                                        let mut destination = field;
                                        let size = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, crate::word_as(f + ARRAY_TEMP)));
                                        if size > 0 {
                                            loop {
                                                if result != 0 {
                                                    break;
                                                }
                                                let first = e
                                                    .call(
                                                        DATA_ARRAY_ELEMENT,
                                                        &args![
                                                            f + ARRAY_TEMP,
                                                            f + ELEMENT,
                                                            element_number
                                                        ],
                                                    )
                                                    .u32();
                                                let object_ptr = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_aca0, crate::havok::hkdataobject_d::data_array_value_as_object(e, crate::word_as(first), crate::word_as(f + OBJECT_TEMP))).addr();
                                                let member_class =
                                                    typed_call!(crate::havok::FAMILY, 0x00dc_3a80, crate::havok::object_patches::copier_get_member_class_and_check(e,
                                                        this,
                                                        member_ptr,
                                                        Ptr::new(object_ptr)); inline);
                                                let second = e
                                                    .call(
                                                        DATA_ARRAY_ELEMENT,
                                                        &args![
                                                            f + ARRAY_TEMP,
                                                            f + ELEMENT_2,
                                                            element_number
                                                        ],
                                                    )
                                                    .u32();
                                                result = fill_native_simple_member(
                                                    e,
                                                    this,
                                                    &ARRAY_ACCESSORS,
                                                    destination,
                                                    member_type,
                                                    Ptr::new(second),
                                                    member_class,
                                                    flag,
                                                );
                                                engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, crate::word_as(f + OBJECT_TEMP)));
                                                element_number += 1;
                                                destination =
                                                    destination.wrapping_add(element_size as u32);
                                                let size = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, crate::word_as(f + ARRAY_TEMP)));
                                                if element_number >= size {
                                                    break;
                                                }
                                            }
                                        }
                                        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ab70, crate::havok::hkdataobject_c::hk_data_array_destructor(e, crate::word_as(f + ARRAY_TEMP)));
                                    }
                                }
                            }
                            0x16 | 0x1a => {
                                if e.get(this, Copier::flag) != 0 {
                                    let subtype =
                                        u32::from(e.get(member_ptr, HkClassMember::m_subtype));
                                    if member_type == 0x1a || subtype == 0x1c || subtype == 0x1d {
                                        return 1;
                                    }
                                }
                                let array = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_afb0, crate::havok::hkdataobject_d::object_value_as_array(e, crate::word_as(value), crate::word_as(f + ARRAY_TEMP))).addr();
                                result = typed_call!(crate::havok::FAMILY, 0x00dc_1d30, crate::havok::object_patches::copier_copy_into_native_array(e,
                                    this,
                                    Ptr::new(field),
                                    member_ptr,
                                    Ptr::new(array)); inline);
                                engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ab70, crate::havok::hkdataobject_c::hk_data_array_destructor(e, crate::word_as(f + ARRAY_TEMP)));
                            }
                            0x18 | 0x1f => {
                                result = e
                                    .call(
                                        0x00dc_1bf0,
                                        &engine_core::args![
                                            field,
                                            member_ptr,
                                            Ptr::<()>::new(value),
                                            class
                                        ],
                                    )
                                    .u32();
                            }
                            0x1b => {
                                if e.get(this, Copier::flag) != 0 {
                                    return 1;
                                }
                                engine_core::typed_call!(crate::havok::FAMILY, 0x00db_afb0, crate::havok::hkdataobject_d::object_value_as_array(e, crate::word_as(value), crate::word_as(f + ARRAY_TEMP)));
                                let first = e
                                    .call(
                                        DATA_ARRAY_ELEMENT,
                                        &args![f + ARRAY_TEMP, f + ELEMENT, 0i32],
                                    )
                                    .u32();
                                let object_ptr = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_aca0, crate::havok::hkdataobject_d::data_array_value_as_object(e, crate::word_as(first), crate::word_as(f + OBJECT_TEMP))).addr();
                                let member_class = typed_call!(crate::havok::FAMILY, 0x00dc_3a80, crate::havok::object_patches::copier_get_member_class_and_check(e,
                                    this,
                                    member_ptr,
                                    Ptr::new(object_ptr)); inline);
                                e.mem.set_u32(field, member_class);
                                engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, crate::word_as(f + OBJECT_TEMP)));
                                let count =
                                    engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, crate::word_as(f + ARRAY_TEMP)));
                                e.mem.set_i32(field + 8, count);
                                let class_of_members = e.mem.u32(field);
                                let object_size = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_70d0, crate::havok::fields::hk_class_get_object_size(e, crate::word_as(class_of_members)));
                                let total = e.mem.i32(field + 8).wrapping_mul(object_size);
                                let allocator = utility_router_allocator(e, 0x10);
                                let (block, granted) = e.with_stack(4, |e, request| {
                                    e.mem.set_i32(request.addr(), total);
                                    let block = e.vcall(allocator, 0xc, &args![request]).u32();
                                    (block, e.mem.i32(request.addr()))
                                });
                                e.mem.set_u32(field + 4, block);
                                engine_core::typed_call!(crate::dispatch::FAMILY, 0x00cb_1280, crate::dispatch::forward::hk_string_mem_set(e, crate::word_as(block), crate::word_as(0u32), crate::word_as(granted)));
                                let packfile = e.get(this, Copier::packfile);
                                let chunk_size = e.mem.i32(field + 8).wrapping_mul(object_size);
                                engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_3ce0, crate::havok::components::hk_packfile_data_add_chunk(e, crate::word_as(packfile), crate::word_as(block), chunk_size as u32, 6u32));
                                let mut index = 0i32;
                                let mut offset = 0u32;
                                if e.mem.i32(field + 8) > 0 {
                                    loop {
                                        if result != 0 {
                                            break;
                                        }
                                        let native = e.mem.u32(field + 4).wrapping_add(offset);
                                        let element = e
                                            .call(
                                                DATA_ARRAY_ELEMENT,
                                                &args![f + ARRAY_TEMP, f + ELEMENT_2, index],
                                            )
                                            .u32();
                                        let converted = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_aca0, crate::havok::hkdataobject_d::data_array_value_as_object(e, crate::word_as(element), crate::word_as(f + OBJECT_TEMP)));
                                        result = typed_call!(crate::havok::FAMILY, 0x00dc_2d60, crate::havok::object_patches::copier_fill_native_members(e,
                                            this,
                                            native,
                                            converted.cast()); inline);
                                        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, crate::word_as(f + OBJECT_TEMP)));
                                        offset = offset.wrapping_add(object_size as u32);
                                        index += 1;
                                        if index >= e.mem.i32(field + 8) {
                                            break;
                                        }
                                    }
                                }
                                engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ab70, crate::havok::hkdataobject_c::hk_data_array_destructor(e, crate::word_as(f + ARRAY_TEMP)));
                            }
                            _ => return 1,
                        }
                        if result == 1 {
                            return 1;
                        }
                    }
                    member_number += 1;
                    if member_number >= engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f70, crate::havok::fields::hk_class_get_num_declared_members(e, crate::word_as(class)))
                    {
                        break;
                    }
                }
            }
            class = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6d50, crate::havok::fields::hk_class_get_parent(e, crate::word_as(class)));
        }
        result
    })
}

// Typed from 00dc3300
pub fn hk_data_object_util_to_resource_with_registry(
    e: &mut Engine,
    object: Ptr,
    registry: Ptr,
) -> u32 {
    const PAIR: u32 = 0x00;
    const CLASS: u32 = 0x08;
    const KEY: u32 = 0x10;
    const OBJECT_TEMP: u32 = 0x18;
    const CLASS_TEMP: u32 = 0x1c;
    e.with_stack(0x80, |e, frame| {
        let f = frame.addr();
        let copier_block = f + 0x40;
        let copier: Ptr<Copier> = Ptr::new(copier_block);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_4f20, crate::havok::components::copier_constructor(e, crate::word_as(copier), crate::word_as(registry), 0u32));
        if engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a980, crate::havok::hkdataobject_b::hk_data_object_is_null(e, crate::word_as(object)); registers object).u32() != 0 {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_43a0, crate::havok::components::copier_destructor(e, crate::word_as(copier)));
            return 0;
        }
        let allocator = utility_router_allocator(e, 0x10);
        let block = e.vcall(allocator, 4, &args![0x64u32]).u32();
        e.mem.set_u16(block + 4, 0x64);
        let package = engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_5700, crate::havok::packfile_agents::hkpackfiledata_sdk::hkp_packfile_data_construct(e,crate::word_as(block)); registers block).u32();
        let old = e.get(copier, Copier::packfile).addr();
        if old != 0 && old != package {
            e.call(UTILITY_REMOVE_REFERENCE, &args![old]);
        }
        e.set(copier, Copier::packfile, Ptr::new(package));
        {let parameters=args![copier, Ptr::<()>::new(f + PAIR), object, 0]; e.inline_helper().call(0x00dc_4430,&parameters);};
        let (native, class) = (e.mem.u32(f + PAIR), e.mem.u32(f + PAIR + 4));
        if native == 0 || class == 0 {
            let old = e.get(copier, Copier::packfile).addr();
            if old != 0 {
                e.call(UTILITY_REMOVE_REFERENCE, &args![old]);
            }
            e.set(copier, Copier::packfile, Ptr::NULL);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_43a0, crate::havok::components::copier_destructor(e, crate::word_as(copier)));
            return 0;
        }
        let class_ret = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a850, crate::havok::hkdataobject_a::hk_data_object_get_class(e, crate::word_as(object), crate::word_as(f + CLASS))).addr();
        let world = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a6c0, crate::havok::hkdataobject_a::hk_data_class_get_world(e, crate::word_as(class_ret)));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a660, crate::havok::hkdataobject_a::hk_data_class_destructor(e, crate::word_as(f + CLASS)));
        let objects = copier.at(Copier::objects);
        let mut index = {let parameters=args![objects]; e.inline_helper().call(0x00dc_35e0,&parameters).i32()};
        while index <= e.get(objects, HkMapBase::m_hashMod) {
            let table = e.get(objects, HkMapBase::m_elem);
            let slot = table.wrapping_add((index as u32).wrapping_mul(SMALL_SLOT_SIZE));
            let (key_low, key_high) = (e.mem.u32(slot), e.mem.u32(slot + 4));
            e.mem.set_u32(f + KEY, key_low);
            e.mem.set_u32(f + KEY + 4, key_high);
            e.vcall(world, 0x28, &args![f + OBJECT_TEMP, f + KEY]);
            let class_ret = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a850, crate::havok::hkdataobject_a::hk_data_object_get_class(e, crate::word_as(f + OBJECT_TEMP), crate::word_as(f + CLASS_TEMP))).addr();
            let class_name = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a680, crate::havok::hkdataobject_a::hk_data_class_get_name(e, crate::word_as(class_ret)));
            engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a660, crate::havok::hkdataobject_a::hk_data_class_destructor(e, crate::word_as(f + CLASS_TEMP)));
            let registry = e.get(copier, Copier::registry).addr();
            let hk_class = e.vcall(registry, 0x10, &args![class_name]).u32();
            let table = e.get(objects, HkMapBase::m_elem);
            let native_object = e.mem.u32(
                table
                    .wrapping_add((index as u32).wrapping_mul(SMALL_SLOT_SIZE))
                    .wrapping_add(8),
            );
            let package = e.get(copier, Copier::packfile).addr();
            let name = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6d40, crate::havok::fields::hk_class_get_name(e, crate::word_as(hk_class)));
            let allocator = utility_router_allocator(e, 0x10);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1870, crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(e,crate::word_as(package.wrapping_add(0x10)),crate::word_as(allocator),crate::word_as(native_object),crate::word_as(name)));
            engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, crate::word_as(f + OBJECT_TEMP)));
            index = next_used_slot(e, objects, index + 1);
        }
        let package = e.get(copier, Copier::packfile).addr();
        let class_name = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6d40, crate::havok::fields::hk_class_get_name(e, crate::word_as(class)));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_5100, crate::havok::fields::write_u32_at_8(e, crate::word_as(package), crate::word_as(native), crate::word_as(class_name)));
        let package = e.get(copier, Copier::packfile).addr();
        e.call(UTILITY_ADD_REFERENCE, &args![package]);
        let old = e.get(copier, Copier::packfile).addr();
        if old != 0 {
            e.call(UTILITY_REMOVE_REFERENCE, &args![old]);
        }
        e.set(copier, Copier::packfile, Ptr::NULL);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_43a0, crate::havok::components::copier_destructor(e, crate::word_as(copier)));
        package
    })
}

// Typed from 00dc3600
pub fn insert_small_map(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    allocator: Ptr,
    key_low: u32,
    key_high: u32,
    value: u32,
) {
    let count = (e.get(this, HkMapBase::m_numElems) & 0x7fff_ffff) as i32;
    let hash_mod = e.get(this, HkMapBase::m_hashMod);
    if count.wrapping_add(count) > hash_mod {
        let slots = hash_mod.wrapping_add(hash_mod).wrapping_add(2);
        typed_call!(crate::havok::FAMILY, 0x00dc_3bf0, crate::havok::object_patches::resize_small_map(e, this, allocator, slots); inline);
    }
    let mask = e.get(this, HkMapBase::m_hashMod) as u32;
    let table = e.get(this, HkMapBase::m_elem);
    let mut slot = hash(key_low) & mask;
    let mut added = 1u32;
    loop {
        let address = table.wrapping_add(slot.wrapping_mul(SMALL_SLOT_SIZE));
        if e.mem.u32(address) == 0xffff_ffff {
            break;
        }
        if e.mem.u32(address) == key_low && e.mem.u32(address + 4) == key_high {
            added = 0;
            break;
        }
        slot = slot.wrapping_add(1) & mask;
    }
    let count_word = e.get(this, HkMapBase::m_numElems);
    e.set(this, HkMapBase::m_numElems, count_word.wrapping_add(added));
    let address = table.wrapping_add(slot.wrapping_mul(SMALL_SLOT_SIZE));
    e.mem.set_u32(address, key_low);
    e.mem.set_u32(address + 4, key_high);
    e.mem.set_u32(address + 8, value);
}

// Typed from 00dc36b0
pub fn hk_map_base_get_with_default(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    key_low: u32,
    key_high: u32,
    default: u32,
) -> u32 {
    let mask = e.get(this, HkMapBase::m_hashMod);
    if mask > 0 {
        let table = e.get(this, HkMapBase::m_elem);
        let mask = mask as u32;
        let mut slot = hash(key_low) & mask;
        loop {
            let address = table.wrapping_add(slot.wrapping_mul(SMALL_SLOT_SIZE));
            if e.mem.u32(address) == 0xffff_ffff {
                break;
            }
            if e.mem.u32(address) == key_low && e.mem.u32(address + 4) == key_high {
                return e.mem.u32(address + 8);
            }
            slot = slot.wrapping_add(1) & mask;
        }
    }
    default
}

// Typed from 00dc3710
pub fn copy_matrix(e: &mut Engine, this: Ptr, source: Ptr) {
    copy_bytes(e, this.addr(), source.addr(), 0x40);
}

// Typed from 00dc39b0
pub fn resize_large_map(e: &mut Engine, this: Ptr<HkMapBase>, allocator: Ptr, slots: i32) {
    let slots = if slots > 8 { slots } else { 8 };
    let flags = e.get(this, HkMapBase::m_numElems) & NOT_OWNED;
    let old_table = e.get(this, HkMapBase::m_elem);
    let old_slots = e.get(this, HkMapBase::m_hashMod).wrapping_add(1);
    let bytes = (slots as u32).wrapping_mul(LARGE_SLOT_SIZE);
    let table = e.vcall(allocator.addr(), 4, &args![bytes]).u32();
    e.set(this, HkMapBase::m_elem, table);
    for index in 0..slots as u32 {
        let table = e.get(this, HkMapBase::m_elem);
        e.mem.set_u32(
            table.wrapping_add(index.wrapping_mul(LARGE_SLOT_SIZE)),
            0xffff_ffff,
        );
    }
    e.set(this, HkMapBase::m_numElems, 0);
    e.set(this, HkMapBase::m_hashMod, slots.wrapping_sub(1));
    for index in 0..old_slots.max(0) as u32 {
        let slot = old_table.wrapping_add(index.wrapping_mul(LARGE_SLOT_SIZE));
        if e.mem.u32(slot) != 0xffff_ffff {
            let words = (
                e.mem.u32(slot),
                e.mem.u32(slot + 4),
                e.mem.u32(slot + 8),
                e.mem.u32(slot + 0xc),
            );
            {
                let parameters = args![this, allocator, words.0, words.1, words.2, words.3];
                e.inline_helper().call(0x00dc_3740, &parameters);
            };
        }
    }
    if flags == 0 {
        e.vcall(
            allocator.addr(),
            8,
            &args![old_table, (old_slots as u32).wrapping_mul(LARGE_SLOT_SIZE)],
        );
    }
}

// Typed from 00dc3a80
pub fn copier_get_member_class_and_check(
    e: &mut Engine,
    this: Ptr<Copier>,
    member: Ptr<HkClassMember>,
    object: Ptr,
) -> u32 {
    if engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a980, crate::havok::hkdataobject_b::hk_data_object_is_null(e, crate::word_as(object)); registers object).u32() != 0 {
        return 0;
    }
    let member_class = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_6920,
        crate::havok::fields::hk_class_member_get_class(e, crate::word_as(member))
    );
    e.with_stack(8, |e, frame| {
        let handle = frame.addr();
        let base_out = frame.addr() + 4;
        let class = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a850,
            crate::havok::hkdataobject_a::hk_data_object_get_class(
                e,
                crate::word_as(object),
                crate::word_as(handle)
            )
        )
        .addr();
        let name = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a680,
            crate::havok::hkdataobject_a::hk_data_class_get_name(e, crate::word_as(class))
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a660,
            crate::havok::hkdataobject_a::hk_data_class_destructor(e, crate::word_as(handle))
        );
        let registry = e.get(this, Copier::registry).addr();
        let object_class = if name != 0 {
            e.vcall(registry, 0x10, &args![name]).u32()
        } else {
            0
        };
        if member_class == 0 {
            return object_class;
        }
        if object_class == 0 {
            return 0;
        }
        let member_class_name = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_6d40,
            crate::havok::fields::hk_class_get_name(e, crate::word_as(member_class))
        );
        if engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fa0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(e,crate::word_as(member_class_name),crate::word_as(name)); registers member_class_name, name)
            .u32()
            == 0
        {
            return member_class;
        }
        let is_base = e
            .call(
                CLASS_CHAIN_CONTAINS,
                &args![member_class, base_out, object_class],
            )
            .u32();
        if e.mem.u8(is_base) != 0 {
            return object_class;
        }
        let attribute = e
            .call(UTILITY_MEMBER_GET_ATTRIBUTE, &args![member, ATTRIBUTE_NAME])
            .u32();
        if attribute == 0 {
            return member_class;
        }
        let first = e.mem.u32(attribute);
        let attribute_name = e.mem.u32(first);
        let attribute_class = e.vcall(registry, 0x10, &args![attribute_name]).u32();
        let is_base = e
            .call(
                CLASS_CHAIN_CONTAINS,
                &args![attribute_class, base_out, object_class],
            )
            .u32();
        if e.mem.u8(is_base) != 0 {
            object_class
        } else {
            attribute_class
        }
    })
}

// Typed from 00dc3bf0
pub fn resize_small_map(e: &mut Engine, this: Ptr<HkMapBase>, allocator: Ptr, slots: i32) {
    let slots = if slots > 8 { slots } else { 8 };
    let flags = e.get(this, HkMapBase::m_numElems) & NOT_OWNED;
    let old_table = e.get(this, HkMapBase::m_elem);
    let old_slots = e.get(this, HkMapBase::m_hashMod).wrapping_add(1);
    let bytes = (slots as u32).wrapping_mul(SMALL_SLOT_SIZE);
    let table = e.vcall(allocator.addr(), 4, &args![bytes]).u32();
    e.set(this, HkMapBase::m_elem, table);
    for index in 0..slots as u32 {
        let table = e.get(this, HkMapBase::m_elem);
        e.mem.set_u32(
            table.wrapping_add(index.wrapping_mul(SMALL_SLOT_SIZE)),
            0xffff_ffff,
        );
    }
    e.set(this, HkMapBase::m_numElems, 0);
    e.set(this, HkMapBase::m_hashMod, slots.wrapping_sub(1));
    for index in 0..old_slots.max(0) as u32 {
        let slot = old_table.wrapping_add(index.wrapping_mul(SMALL_SLOT_SIZE));
        if e.mem.u32(slot) != 0xffff_ffff {
            let (low, high, value) = (e.mem.u32(slot), e.mem.u32(slot + 4), e.mem.u32(slot + 8));
            typed_call!(crate::havok::FAMILY, 0x00dc_3600, crate::havok::object_patches::insert_small_map(e, this, allocator, low, high, value); inline);
        }
    }
    if flags == 0 {
        e.vcall(
            allocator.addr(),
            8,
            &args![old_table, (old_slots as u32).wrapping_mul(SMALL_SLOT_SIZE)],
        );
    }
}

// Typed from 00dc3d40
pub fn cloner_copy_array(
    e: &mut Engine,
    this: Ptr<Cloner>,
    destination: Ptr,
    source: Ptr,
    count: i32,
) {
    const VALUE_SOURCE: u32 = 0x00;
    const VALUE_DESTINATION: u32 = 0x08;
    const OBJECT_TEMP: u32 = 0x10;
    const OBJECT_COPY: u32 = 0x14;
    const CLASS: u32 = 0x18;
    const MEMBERS: u32 = 0x20;
    const ARRAY_A: u32 = 0x30;
    const ARRAY_B: u32 = 0x34;
    const ARRAY_C: u32 = 0x38;
    const ARRAY_D: u32 = 0x3c;
    const ARRAY_E: u32 = 0x40;
    const VALUE_A: u32 = 0x48;
    const VALUE_B: u32 = 0x50;
    const VALUE_C: u32 = 0x58;
    const VALUE_X: u32 = 0x60;
    const VALUE_Y: u32 = 0x68;
    e.with_stack(0x80, |e, frame| {
        let f = frame.addr();
        let mut lifetime_flag = 0u32;
        match engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ac10, crate::havok::hkdataobject_c::hk_data_array_get_type(e, crate::word_as(source))) {
            1 | 2 => {
                for index in 0..count.max(0) {
                    let element = e
                        .call(
                            DATA_ARRAY_ELEMENT_OV2,
                            &args![source, f + VALUE_SOURCE, index],
                        )
                        .u32();
                    let number = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ac90, crate::havok::hkdataobject_c::hk_data_array_value_as_int(e, crate::word_as(element)));
                    let target = e
                        .call(
                            DATA_ARRAY_ELEMENT,
                            &args![destination, f + VALUE_DESTINATION, index],
                        )
                        .u32();
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ada0, crate::havok::hkdataobject_d::data_array_value_operator_ov3(e, crate::word_as(target), crate::word_as(number)));
                }
            }
            3 => {
                for index in 0..count.max(0) {
                    let element = e
                        .call(
                            DATA_ARRAY_ELEMENT_OV2,
                            &args![source, f + VALUE_SOURCE, index],
                        )
                        .u32();
                    let real = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ac80, crate::havok::hkdataobject_c::hk_data_array_value_as_real(e, crate::word_as(element)));
                    let target = e
                        .call(
                            DATA_ARRAY_ELEMENT,
                            &args![destination, f + VALUE_DESTINATION, index],
                        )
                        .u32();
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ad20, crate::havok::hkdataobject_d::data_array_value_operator_ov2(e, crate::word_as(target), crate::word_as(x87_quiet(real))));
                }
            }
            4..=7 => {
                let floats = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ac10, crate::havok::hkdataobject_c::hk_data_array_get_type(e, crate::word_as(source))))
                    .i32()
                    .wrapping_mul(4)
                    .wrapping_sub(12);
                for index in 0..count.max(0) {
                    let element = e
                        .call(
                            DATA_ARRAY_ELEMENT_OV2,
                            &args![source, f + VALUE_SOURCE, index],
                        )
                        .u32();
                    let vector = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ac50, crate::havok::hkdataobject_c::hk_data_array_value_as_vec(e, crate::word_as(element), crate::word_as(floats)));
                    let target = e
                        .call(
                            DATA_ARRAY_ELEMENT,
                            &args![destination, f + VALUE_DESTINATION, index],
                        )
                        .u32();
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ad60, crate::havok::hkdataobject_d::data_array_value_set_vec(e, crate::word_as(target), crate::word_as(vector), crate::word_as(floats)));
                }
            }
            8 => {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00db_abe0, crate::havok::hkdataobject_c::hk_data_array_set_size(e, crate::word_as(destination), crate::word_as(count)));
                for index in 0..count.max(0) {
                    let element = e
                        .call(
                            DATA_ARRAY_ELEMENT_OV2,
                            &args![source, f + VALUE_SOURCE, index],
                        )
                        .u32();
                    let object = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_aca0, crate::havok::hkdataobject_d::data_array_value_as_object(e, crate::word_as(element), crate::word_as(f + OBJECT_TEMP))).addr();
                    let copy =
                        {let parameters=args![this, Ptr::<()>::new(f + OBJECT_COPY), Ptr::<()>::new(object)]; e.inline_helper().call(0x00dc_5970,&parameters).ptr::<()>()};
                    let target = e
                        .call(
                            DATA_ARRAY_ELEMENT,
                            &args![destination, f + VALUE_DESTINATION, index],
                        )
                        .u32();
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ad00, crate::havok::hkdataobject_d::data_array_value_operator(e, crate::word_as(target), crate::word_as(copy)));
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, crate::word_as(f + OBJECT_COPY)));
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, crate::word_as(f + OBJECT_TEMP)));
                }
            }
            9 => {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00db_abe0, crate::havok::hkdataobject_c::hk_data_array_set_size(e, crate::word_as(destination), crate::word_as(count)));
                engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ac20, crate::havok::hkdataobject_c::hk_data_array_get_class(e, crate::word_as(source), crate::word_as(f + CLASS)));
                let member_count = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a730, crate::havok::hkdataobject_a::hk_data_class_get_num_members(e, crate::word_as(f + CLASS)));
                let members: Ptr<HkArrayBase> = Ptr::new(f + MEMBERS);
                let size = member_info_array_new(e, members, member_count);
                let data = e.get(members, HkArrayBase::m_data).addr();
                zero_member_infos(e, data, size, member_count);
                e.set(members, HkArrayBase::m_size, member_count);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00db_aed0, crate::havok::hkdataobject_d::class_get_all_member_info(e, crate::word_as(f + CLASS), crate::word_as(members)));
                if member_count > 0 {
                    let mut offset = 0u32;
                    for _ in 0..member_count {
                        let data = e.get(members, HkArrayBase::m_data).addr();
                        let member: Ptr<MemberInfo> = Ptr::new(data.wrapping_add(offset));
                        let type_word = e.get(member, MemberInfo::type_word);
                        if type_word & 0xf != 0 {
                            let name = e.get(member, MemberInfo::name);
                            engine_core::typed_call!(crate::havok::FAMILY, 0x00db_aea0, crate::havok::hkdataobject_d::array_slot_1c_handle(e, crate::word_as(destination), crate::word_as(f + ARRAY_A), crate::word_as(name)));
                            engine_core::typed_call!(crate::havok::FAMILY, 0x00db_aea0, crate::havok::hkdataobject_d::array_slot_1c_handle(e, crate::word_as(source), crate::word_as(f + ARRAY_B), crate::word_as(name)));
                            if type_word & 0x30 != 0 {
                                for index in 0..count.max(0) {
                                    let sub_count = if type_word & 0x10 != 0 {
                                        lifetime_flag |= 1;
                                        let element = e
                                            .call(
                                                DATA_ARRAY_ELEMENT,
                                                &args![f + ARRAY_A, f + VALUE_A, index],
                                            )
                                            .u32();
                                        let array = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_acd0, crate::havok::hkdataobject_d::data_array_value_as_array(e, crate::word_as(element), crate::word_as(f + ARRAY_C))).addr();
                                        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ac00, crate::havok::hkdataobject_c::hk_data_array_get_size(e, crate::word_as(array)))
                                    } else {
                                        e.get(member, MemberInfo::tuple_size) as i32
                                    };
                                    if lifetime_flag & 1 != 0 {
                                        lifetime_flag &= !1;
                                        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ab70, crate::havok::hkdataobject_c::hk_data_array_destructor(e, crate::word_as(f + ARRAY_C)));
                                    }
                                    let element = e
                                        .call(
                                            DATA_ARRAY_ELEMENT,
                                            &args![f + ARRAY_A, f + VALUE_B, index],
                                        )
                                        .u32();
                                    engine_core::typed_call!(crate::havok::FAMILY, 0x00db_acd0, crate::havok::hkdataobject_d::data_array_value_as_array(e, crate::word_as(element), crate::word_as(f + ARRAY_D)));
                                    let element = e
                                        .call(
                                            DATA_ARRAY_ELEMENT,
                                            &args![f + ARRAY_B, f + VALUE_C, index],
                                        )
                                        .u32();
                                    let source_array = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_acd0, crate::havok::hkdataobject_d::data_array_value_as_array(e, crate::word_as(element), crate::word_as(f + ARRAY_E))).addr();
                                    typed_call!(crate::havok::FAMILY, 0x00dc_3d40, crate::havok::object_patches::cloner_copy_array(e,
                                        this,
                                        Ptr::new(f + ARRAY_D),
                                        Ptr::new(source_array),
                                        sub_count); inline);
                                    engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ab70, crate::havok::hkdataobject_c::hk_data_array_destructor(e, crate::word_as(f + ARRAY_E)));
                                    engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ab70, crate::havok::hkdataobject_c::hk_data_array_destructor(e, crate::word_as(f + ARRAY_D)));
                                }
                            } else {
                                for index in 0..count.max(0) {
                                    let target = e
                                        .call(
                                            DATA_ARRAY_ELEMENT,
                                            &args![f + ARRAY_A, f + VALUE_X, index],
                                        )
                                        .u32();
                                    let element = e
                                        .call(
                                            DATA_ARRAY_ELEMENT,
                                            &args![f + ARRAY_B, f + VALUE_Y, index],
                                        )
                                        .u32();
                                    let (implementation, element_index) =
                                        (e.mem.u32(target), e.mem.u32(target + 4));
                                    {let parameters=args![this,
                                        implementation,
                                        element_index,
                                        Ptr::<()>::new(element)]; e.inline_helper().call(0x00dc_37f0,&parameters);};
                                }
                            }
                            engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ab70, crate::havok::hkdataobject_c::hk_data_array_destructor(e, crate::word_as(f + ARRAY_B)));
                            engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ab70, crate::havok::hkdataobject_c::hk_data_array_destructor(e, crate::word_as(f + ARRAY_A)));
                        }
                        offset = offset.wrapping_add(MEMBER_INFO_SIZE);
                    }
                }
                member_info_array_free(e, members);
                e.set(members, HkArrayBase::m_data, Ptr::NULL);
                e.set(members, HkArrayBase::m_capacityAndFlags, NOT_OWNED);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a660, crate::havok::hkdataobject_a::hk_data_class_destructor(e, crate::word_as(f + CLASS)));
            }
            10 => {
                for index in 0..count.max(0) {
                    let element = e
                        .call(
                            DATA_ARRAY_ELEMENT_OV2,
                            &args![source, f + VALUE_SOURCE, index],
                        )
                        .u32();
                    let string = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ac70, crate::havok::hkdataobject_c::hk_data_array_value_as_string(e, crate::word_as(element)));
                    let target = e
                        .call(
                            DATA_ARRAY_ELEMENT,
                            &args![destination, f + VALUE_DESTINATION, index],
                        )
                        .u32();
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00db_adc0, crate::havok::hkdataobject_d::data_array_value_operator_ov4(e, crate::word_as(target), crate::word_as(string)));
                }
            }
            _ => {}
        }
    });
}

// Typed from 00dc4710
pub fn copier_to_object(
    e: &mut Engine,
    this: Ptr<Copier>,
    object: Ptr,
    registry_argument: Ptr,
) -> u32 {
    const PAIR: u32 = 0x00;
    const CLASS: u32 = 0x08;
    const KEY: u32 = 0x10;
    const OBJECT_TEMP: u32 = 0x18;
    const CLASS_TEMP: u32 = 0x1c;
    const BOOL_OUT: u32 = 0x20;
    const STREAM: u32 = 0x30;
    const BUFFER: u32 = 0x40;
    let allocator = utility_router_allocator(e, 0x10);
    let block = e.vcall(allocator, 4, &args![0x64u32]).u32();
    e.mem.set_u16(block + 4, 0x64);
    let package = engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_5700, crate::havok::packfile_agents::hkpackfiledata_sdk::hkp_packfile_data_construct(e,crate::word_as(block)); registers block).u32();
    let old = e.get(this, Copier::packfile).addr();
    if old != 0 && old != package {
        e.call(UTILITY_REMOVE_REFERENCE, &args![old]);
    }
    e.set(this, Copier::packfile, Ptr::new(package));
    e.with_stack(0x250, |e, frame| {
        let f = frame.addr();
        {
            let parameters = args![this, Ptr::<()>::new(f + PAIR), object, 1];
            e.inline_helper().call(0x00dc_4430, &parameters);
        };
        let class_ret = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a850,
            crate::havok::hkdataobject_a::hk_data_object_get_class(
                e,
                crate::word_as(object),
                crate::word_as(f + CLASS)
            )
        )
        .addr();
        let world = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a6c0,
            crate::havok::hkdataobject_a::hk_data_class_get_world(e, crate::word_as(class_ret))
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a660,
            crate::havok::hkdataobject_a::hk_data_class_destructor(e, crate::word_as(f + CLASS))
        );
        if e.mem.u32(f + PAIR) == 0 {
            let package = e.get(this, Copier::packfile).addr();
            e.mem.set_u32(package + 0x30, 0);
            let package = e.get(this, Copier::packfile).addr();
            if package != 0 {
                e.call(UTILITY_REMOVE_REFERENCE, &args![package]);
            }
            e.set(this, Copier::packfile, Ptr::NULL);
            return 0;
        }
        let objects = this.at(Copier::objects);

        let mut index = next_used_slot(e, objects, 0);
        while index <= e.get(objects, HkMapBase::m_hashMod) {
            let table = e.get(objects, HkMapBase::m_elem);
            let slot = table.wrapping_add((index as u32).wrapping_mul(SMALL_SLOT_SIZE));
            let (key_low, key_high) = (e.mem.u32(slot), e.mem.u32(slot + 4));
            e.mem.set_u32(f + KEY, key_low);
            e.mem.set_u32(f + KEY + 4, key_high);
            e.vcall(world, 0x28, &args![f + OBJECT_TEMP, f + KEY]);
            let class_ret = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_a850,
                crate::havok::hkdataobject_a::hk_data_object_get_class(
                    e,
                    crate::word_as(f + OBJECT_TEMP),
                    crate::word_as(f + CLASS_TEMP)
                )
            )
            .addr();
            let class_name = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_a680,
                crate::havok::hkdataobject_a::hk_data_class_get_name(e, crate::word_as(class_ret))
            );
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_a660,
                crate::havok::hkdataobject_a::hk_data_class_destructor(
                    e,
                    crate::word_as(f + CLASS_TEMP)
                )
            );
            let registry = e.get(this, Copier::registry).addr();
            let class = e.vcall(registry, 0x10, &args![class_name]).u32();
            let table = e.get(objects, HkMapBase::m_elem);
            let native = e.mem.u32(
                table
                    .wrapping_add((index as u32).wrapping_mul(SMALL_SLOT_SIZE))
                    .wrapping_add(8),
            );
            let references = this.at(Copier::native_references);
            let count = low_word(
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(references),crate::word_as(native),crate::word_as(0u32)); registers references, native, 0u32)
                .u32(),
            );
            if (count as i16) > 0 {
                let size = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d4_70d0,
                    crate::havok::fields::hk_class_get_object_size(e, crate::word_as(class))
                ))
                .u32();
                e.mem.set_u16(native + 4, low_word(size));
                e.mem.set_u16(native + 6, count);
            }
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_a7f0,
                crate::havok::hkdataobject_a::hk_data_object_destructor(
                    e,
                    crate::word_as(f + OBJECT_TEMP)
                )
            );
            index = next_used_slot(e, objects, index + 1);
        }

        let mut index = next_used_slot(e, objects, 0);
        while index <= e.get(objects, HkMapBase::m_hashMod) {
            let table = e.get(objects, HkMapBase::m_elem);
            let slot = table.wrapping_add((index as u32).wrapping_mul(SMALL_SLOT_SIZE));
            let (key_low, key_high) = (e.mem.u32(slot), e.mem.u32(slot + 4));
            e.mem.set_u32(f + KEY, key_low);
            e.mem.set_u32(f + KEY + 4, key_high);
            e.vcall(world, 0x28, &args![f + OBJECT_TEMP, f + KEY]);
            let class_ret = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_a850,
                crate::havok::hkdataobject_a::hk_data_object_get_class(
                    e,
                    crate::word_as(f + OBJECT_TEMP),
                    crate::word_as(f + CLASS_TEMP)
                )
            )
            .addr();
            let class_name = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_a680,
                crate::havok::hkdataobject_a::hk_data_class_get_name(e, crate::word_as(class_ret))
            );
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_a660,
                crate::havok::hkdataobject_a::hk_data_class_destructor(
                    e,
                    crate::word_as(f + CLASS_TEMP)
                )
            );
            let registry = e.get(this, Copier::registry).addr();
            let class = e.vcall(registry, 0x10, &args![class_name]).u32();
            let table = e.get(objects, HkMapBase::m_elem);
            let native = e.mem.u32(
                table
                    .wrapping_add((index as u32).wrapping_mul(SMALL_SLOT_SIZE))
                    .wrapping_add(8),
            );
            let name = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d4_6d40,
                crate::havok::fields::hk_class_get_name(e, crate::word_as(class))
            );
            let finished = e
                .vcall(registry_argument.addr(), 0x10, &args![native, name])
                .u32();
            let has_vtable = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_70f0, crate::havok::class_metadata::reflection_havok::hk_class_has_vtable(e,crate::word_as(class),crate::word_as(f + BOOL_OUT)); registers class, f + BOOL_OUT)
                .u32();
            if e.mem.u8(has_vtable) != 0 && finished == 0 {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cb_1600,
                    crate::havok::methods::hk_err_stream_construct(
                        e,
                        crate::word_as(f + STREAM),
                        crate::word_as(f + BUFFER),
                        0x200u32
                    )
                );
                let name = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d4_6d40,
                    crate::havok::fields::hk_class_get_name(e, crate::word_as(class))
                );
                let first = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cc_01c0,
                    crate::havok::operations::hkostream_query_offset(
                        e,
                        crate::word_as(f + STREAM),
                        crate::word_as(MESSAGE_HEAD)
                    )
                )
                .addr();
                let second = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cc_01c0,
                    crate::havok::operations::hkostream_query_offset(
                        e,
                        crate::word_as(first),
                        crate::word_as(name)
                    )
                )
                .addr();
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cc_01c0,
                    crate::havok::operations::hkostream_query_offset(
                        e,
                        crate::word_as(second),
                        crate::word_as(MESSAGE_TAIL)
                    )
                );
                let reporter = e.global::<u32>(ERROR_REPORTER);
                e.vcall(
                    reporter,
                    0xc,
                    &args![1u32, 0x7c30_3834u32, f + BUFFER, SOURCE_FILE, 0x133u32],
                );
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cc_00e0,
                    crate::havok::methods::hk_ostream_destruct(e, crate::word_as(f + STREAM))
                );
            }
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_a7f0,
                crate::havok::hkdataobject_a::hk_data_object_destructor(
                    e,
                    crate::word_as(f + OBJECT_TEMP)
                )
            );
            index = next_used_slot(e, objects, index + 1);
        }
        let allocator = utility_router_allocator(e, 0x10);
        let resource_block = e.vcall(allocator, 4, &args![0x18u32]).u32();
        e.mem.set_u16(resource_block + 4, 0x18);
        let resource = e
            .call(RESOURCE_CONSTRUCT, &args![resource_block, f + PAIR])
            .u32();
        let registry = e.get(this, Copier::registry);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_4eb0,
            crate::havok::components::hkobjectresource_update_argument(
                e,
                crate::word_as(resource),
                crate::word_as(registry)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_4ee0,
            crate::havok::components::hkobjectresource_update_argument_2(
                e,
                crate::word_as(resource),
                crate::word_as(registry_argument)
            )
        );
        let package = e.get(this, Copier::packfile).addr();
        e.mem.set_u32(package + 0x30, 0);
        e.mem.set_u32(package + 0x38, 0);
        e.mem.set_u32(package + 0x44, 0);
        let package = e.get(this, Copier::packfile).addr();
        if package != 0 {
            e.call(UTILITY_REMOVE_REFERENCE, &args![package]);
        }
        e.set(this, Copier::packfile, Ptr::NULL);
        resource
    })
}

// Typed from 00dc5440
pub fn cloner_find_dest_class(e: &mut Engine, this: Ptr<Cloner>, name: u32) -> u32 {
    let destination = e.get(this, Cloner::destination).addr();
    let source = e.get(this, Cloner::source).addr();
    let existing = e.vcall(destination, 0x24, &args![name]).u32();
    if existing != 0 {
        return existing;
    }
    const CLASS_TEMP: u32 = 0x10;
    const PARENT: u32 = 0x14;
    const PARENT_2: u32 = 0x18;
    const MEMBER: u32 = 0x1c;
    e.with_stack(0x40, |e, frame| {
        let f = frame.addr();
        let records: Ptr<HkArrayBase> = Ptr::new(f);
        e.set(records, HkArrayBase::m_data, Ptr::NULL);
        e.set(records, HkArrayBase::m_size, 0);
        e.set(records, HkArrayBase::m_capacityAndFlags, NOT_OWNED);

        let allocator = utility_router_allocator(e, 0xc);
        let capacity = (e.get(records, HkArrayBase::m_capacityAndFlags) & CAPACITY_MASK) as i32;
        if capacity < 10 {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if doubled > 10 { doubled } else { 10 };
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_08c0, crate::havok::world::reserve(e, crate::word_as(allocator), crate::word_as(records), crate::word_as(wanted), crate::word_as(0x18i32)));
        }

        let mut current = name;
        while current != 0 {
            if e.vcall(destination, 0x24, &args![current]).u32() != 0 {
                break;
            }
            let source_class = e.vcall(source, 0x24, &args![current]).u32();
            engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a650, crate::havok::hkdataobject_a::hk_data_class_constructor(e, crate::word_as(f + CLASS_TEMP), crate::word_as(source_class)));
            let allocator = utility_router_allocator(e, 0xc);
            let size = e.get(records, HkArrayBase::m_size);
            let capacity = e.get(records, HkArrayBase::m_capacityAndFlags) & CAPACITY_MASK;
            if size as u32 == capacity {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_0940, crate::havok::world::reserve_more(e, crate::word_as(allocator), crate::word_as(records), crate::word_as(0x18u32)));
            }
            let size = e.get(records, HkArrayBase::m_size);
            let data = e.get(records, HkArrayBase::m_data).addr();
            let record = data.wrapping_add((size as u32).wrapping_mul(0x18));
            if record != 0 {
                e.mem.set_u32(record + 0xc, 0);
                e.mem.set_u32(record + 0x10, 0);
                e.mem.set_u32(record + 0x14, NOT_OWNED);
            }
            let size = e.get(records, HkArrayBase::m_size);
            let data = e.get(records, HkArrayBase::m_data).addr();
            let record = data.wrapping_add((size as u32).wrapping_mul(0x18));
            e.set(records, HkArrayBase::m_size, size.wrapping_add(1));
            engine_core::typed_call!(crate::havok::FAMILY, 0x00db_afe0, crate::havok::hkdataobject_d::class_get_cinfo(e, crate::word_as(f + CLASS_TEMP), crate::word_as(record)));
            let parent = e
                .call(DATA_CLASS_GET_PARENT, &args![f + CLASS_TEMP, f + PARENT])
                .u32();
            let mut next_name = 0u32;
            if engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a670, crate::havok::hkdataobject_a::hk_data_class_is_null(e, crate::word_as(parent)); registers parent).u32() == 0 {
                let parent_2 = e
                    .call(DATA_CLASS_GET_PARENT, &args![f + CLASS_TEMP, f + PARENT_2])
                    .u32();
                next_name = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a680, crate::havok::hkdataobject_a::hk_data_class_get_name(e, crate::word_as(parent_2)));
                engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a660, crate::havok::hkdataobject_a::hk_data_class_destructor(e, crate::word_as(f + PARENT_2)));
            }
            engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a660, crate::havok::hkdataobject_a::hk_data_class_destructor(e, crate::word_as(f + PARENT)));
            engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a660, crate::havok::hkdataobject_a::hk_data_class_destructor(e, crate::word_as(f + CLASS_TEMP)));
            current = next_name;
        }

        let mut index = e.get(records, HkArrayBase::m_size).wrapping_sub(1);
        while index >= 0 {
            let data = e.get(records, HkArrayBase::m_data).addr();
            let record = data.wrapping_add((index as u32).wrapping_mul(0x18));
            e.vcall(destination, 0xc, &args![record]);
            index -= 1;
        }

        let source_class = e.vcall(source, 0x24, &args![name]).u32();
        let mut member_number = 0i32;
        if e.vcall(source_class, 0x24, &args![]).i32() > 0 {
            loop {
                for word in 0..5 {
                    e.mem.set_u32(f + MEMBER + 4 * word, 0);
                }
                e.vcall(source_class, 0x28, &args![member_number, f + MEMBER]);
                let member_class = e.mem.u32(f + MEMBER + 0xc);
                if member_class != 0 {
                    let member_class_name = e.vcall(member_class, 8, &args![]).u32();
                    typed_call!(crate::havok::FAMILY, 0x00dc_5440, crate::havok::object_patches::cloner_find_dest_class(e, this, member_class_name); inline);
                }
                member_number += 1;
                if member_number >= e.vcall(source_class, 0x24, &args![]).i32() {
                    break;
                }
            }
        }
        let result = e.vcall(destination, 0x24, &args![name]).u32();

        let allocator = utility_router_allocator(e, 0xc);
        let count = e.get(records, HkArrayBase::m_size);
        if count > 0 {
            let mut offset = 0u32;
            for _ in 0..count {
                let member_allocator = utility_router_allocator(e, 0x10);
                let data = e.get(records, HkArrayBase::m_data).addr();
                let record = data.wrapping_add(offset);
                let capacity = e.mem.u32(record + 0x14);
                e.mem.set_u32(record + 0x10, 0);
                if capacity as i32 >= 0 {
                    let members = e.mem.u32(record + 0xc);
                    e.vcall(
                        member_allocator,
                        0x10,
                        &args![members, (capacity & CAPACITY_MASK) << 4],
                    );
                }
                e.mem.set_u32(record + 0xc, 0);
                e.mem.set_u32(record + 0x14, NOT_OWNED);
                offset = offset.wrapping_add(0x18);
            }
        }
        let capacity = e.get(records, HkArrayBase::m_capacityAndFlags);
        e.set(records, HkArrayBase::m_size, 0);
        if capacity as i32 >= 0 {
            let data = e.get(records, HkArrayBase::m_data);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & CAPACITY_MASK).wrapping_mul(0x18)],
            );
        }
        result
    })
}

// Typed from 00dc56f0
pub fn cloner_get_class_member_infos(
    e: &mut Engine,
    this: Ptr<Cloner>,
    out: Ptr<HkArrayBase>,
    destination_class: Ptr,
    source_class: Ptr,
) {
    e.with_stack(0xc, |e, block| {
        let source_members: Ptr<HkArrayBase> = block.cast();
        e.set(source_members, HkArrayBase::m_data, Ptr::NULL);
        e.set(source_members, HkArrayBase::m_size, 0);
        e.set(source_members, HkArrayBase::m_capacityAndFlags, NOT_OWNED);
        let source_count = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a730, crate::havok::hkdataobject_a::hk_data_class_get_num_members(e, crate::word_as(source_class)));
        array_reserve(e, source_members, source_count, MEMBER_INFO_SIZE as i32);
        let size = e.get(source_members, HkArrayBase::m_size);
        let data = e.get(source_members, HkArrayBase::m_data).addr();
        zero_member_infos(e, data, size, source_count);
        e.set(source_members, HkArrayBase::m_size, source_count);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_aed0, crate::havok::hkdataobject_d::class_get_all_member_info(e, crate::word_as(source_class), crate::word_as(source_members)));
        let destination_count = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a730, crate::havok::hkdataobject_a::hk_data_class_get_num_members(e, crate::word_as(destination_class)));
        array_reserve(e, out, destination_count, MEMBER_INFO_SIZE as i32);
        let size = e.get(out, HkArrayBase::m_size);
        let data = e.get(out, HkArrayBase::m_data).addr();
        zero_member_infos(e, data, size, destination_count);
        e.set(out, HkArrayBase::m_size, destination_count);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_aed0, crate::havok::hkdataobject_d::class_get_all_member_info(e, crate::word_as(destination_class), crate::word_as(out)));
        let mut index = 0i32;
        let mut offset = 0u32;
        if engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a730, crate::havok::hkdataobject_a::hk_data_class_get_num_members(e, crate::word_as(source_class)))
            > 0
        {
            loop {
                let source_data = e.get(source_members, HkArrayBase::m_data).addr();
                let source_member_class = e
                    .mem
                    .u32(source_data.wrapping_add(offset).wrapping_add(0xc));
                if source_member_class != 0 {
                    let data = e.get(out, HkArrayBase::m_data).addr();
                    let record = data.wrapping_add(offset);
                    if e.mem.u32(record + 0xc) == 0 {
                        let class_name = e.vcall(source_member_class, 8, &args![]).u32();
                        let found = typed_call!(crate::havok::FAMILY, 0x00dc_5440, crate::havok::object_patches::cloner_find_dest_class(e, this, class_name); inline);
                        e.mem.set_u32(record + 0xc, found);
                    }
                }
                index += 1;
                offset = offset.wrapping_add(MEMBER_INFO_SIZE);
                if index
                    >= engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a730, crate::havok::hkdataobject_a::hk_data_class_get_num_members(e, crate::word_as(source_class)))
                {
                    break;
                }
            }
        }
        member_info_array_free(e, source_members);
    });
}

// Typed from 00dc58a0
pub fn cloner_copy_object_members(
    e: &mut Engine,
    this: Ptr<Cloner>,
    destination: Ptr,
    source: Ptr,
) {
    e.with_stack(0x14, |e, frame| {
        let destination_class = frame.addr();
        let source_class = frame.addr() + 4;
        let records: Ptr<HkArrayBase> = Ptr::new(frame.addr() + 8);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a850, crate::havok::hkdataobject_a::hk_data_object_get_class(e, crate::word_as(destination), crate::word_as(destination_class)));
        e.set(records, HkArrayBase::m_data, Ptr::NULL);
        e.set(records, HkArrayBase::m_size, 0);
        e.set(records, HkArrayBase::m_capacityAndFlags, NOT_OWNED);
        let source_ret = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a850, crate::havok::hkdataobject_a::hk_data_object_get_class(e, crate::word_as(source), crate::word_as(source_class))).addr();
        typed_call!(crate::havok::FAMILY, 0x00dc_56f0, crate::havok::object_patches::cloner_get_class_member_infos(e,
            this,
            records,
            Ptr::new(destination_class),
            Ptr::new(source_ret)); inline);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a660, crate::havok::hkdataobject_a::hk_data_class_destructor(e, crate::word_as(source_class)));
        let mut index = 0i32;
        let mut offset = 0u32;
        if e.get(records, HkArrayBase::m_size) > 0 {
            loop {
                let data = e.get(records, HkArrayBase::m_data).addr();
                {let parameters=args![this,
                    destination,
                    source,
                    Ptr::<()>::new(data.wrapping_add(offset))]; e.inline_helper().call(0x00dc_4210,&parameters);};
                index += 1;
                offset = offset.wrapping_add(MEMBER_INFO_SIZE);
                if index >= e.get(records, HkArrayBase::m_size) {
                    break;
                }
            }
        }
        member_info_array_free(e, records);
        e.set(records, HkArrayBase::m_data, Ptr::NULL);
        e.set(records, HkArrayBase::m_capacityAndFlags, NOT_OWNED);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a660, crate::havok::hkdataobject_a::hk_data_class_destructor(e, crate::word_as(destination_class)));
    });
}

// Typed from 00e2e0b0
pub fn hk_memory_resource_handle_get_external_links(e: &mut Engine, this: Ptr, out: Ptr) {
    let out = out.addr();
    e.mem.set_u32(out + 4, 0);
    let links = e.mem.u32(this.addr() + 0x14) as i32;
    let allocator = heap_allocator(e);
    let capacity = (e.mem.u32(out + 8) & 0x3fff_ffff) as i32;
    if capacity < links {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if links < doubled { doubled } else { links };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(out),
                crate::word_as(wanted),
                crate::word_as(0x10u32)
            )
        );
    }
    e.with_stack(0x300, |e, frame| {
        let component = frame.addr();
        let temporary = frame.addr() + 0x2f8;
        let mut index: i32 = 0;
        if e.mem.u32(this.addr() + 0x14) as i32 <= 0 {
            return;
        }
        loop {
            let size = e.mem.u32(out + 4);
            let record = size.wrapping_mul(0x10).wrapping_add(e.mem.u32(out));
            e.mem.set_u32(out + 4, size.wrapping_add(1));
            let table = e.mem.u32(this.addr() + 0x10);
            let mut path = e
                .mem
                .u32(table.wrapping_add((index as u32).wrapping_mul(8)))
                & 0xffff_fffe;
            let mut object = e.mem.u32(this.addr() + 8);
            let mut class = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d4_77a0,
                crate::havok::methods::hk_ref_variant_get_class(e, crate::word_as(this.addr() + 8))
            );
            let mut failed = false;
            let mut dot = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00cb_1140,
                crate::dispatch::forward::hk_string_str_chr(
                    e,
                    crate::word_as(path),
                    crate::word_as(0x2eu32)
                )
            )
            .addr();
            while dot != 0 {
                let length = dot.wrapping_sub(path);
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00cb_1260,
                    crate::dispatch::forward::hk_string_mem_cpy(
                        e,
                        crate::word_as(component),
                        crate::word_as(path),
                        crate::word_as(length)
                    )
                );
                e.mem.set_u8(component.wrapping_add(length), 0);
                path = path.wrapping_add(length).wrapping_add(1);
                let member = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6fe0, crate::havok::class_metadata::reflection_havok::hk_class_get_member_by_name(e,crate::word_as(class),crate::word_as(component)); registers class, component).u32();
                if member == 0 {
                    failed = true;
                    break;
                }
                if e.mem.u8(member + 0xc) != 0x19 {
                    report_error(e, |_| vec![TEXT_NOT_A_STRUCT, component], 0xf032_edfe, 0x80);
                    failed = true;
                    break;
                }
                class = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d8_6920,
                    crate::havok::fields::hk_class_member_get_class(e, crate::word_as(member))
                );
                object = object.wrapping_add(u32::from(e.mem.u16(member + 0x12)));
                dot = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00cb_1140,
                    crate::dispatch::forward::hk_string_str_chr(
                        e,
                        crate::word_as(path),
                        crate::word_as(0x2eu32)
                    )
                )
                .addr();
            }
            if !failed {
                let member = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6fe0, crate::havok::class_metadata::reflection_havok::hk_class_get_member_by_name(e,crate::word_as(class),crate::word_as(path)); registers class, path).u32();
                if member == 0 {
                    failed = true;
                } else {
                    e.mem.set_u32(record, path);
                    let accessor = e
                        .call(ACCESSOR_CONSTRUCT, &args![temporary, object, member])
                        .u32();
                    let data = e.mem.u32(accessor);
                    e.mem.set_u32(record + 8, data);
                    let accessor_member = e.mem.u32(accessor + 4);
                    e.mem.set_u32(record + 0xc, accessor_member);
                    let table = e.mem.u32(this.addr() + 0x10);
                    let target = e.mem.u32(
                        table
                            .wrapping_add((index as u32).wrapping_mul(8))
                            .wrapping_add(4),
                    ) & 0xffff_fffe;
                    e.mem.set_u32(record + 4, target);
                }
            }
            if failed {
                let size = e.mem.u32(out + 4);
                e.mem.set_u32(out + 4, size.wrapping_sub(1));
                report_cannot_find_member(e, path);
            }
            index += 1;
            if index >= e.mem.u32(this.addr() + 0x14) as i32 {
                break;
            }
        }
    });
}

// Typed from 00e2e2e0
pub fn collect_resources(e: &mut Engine, this: Ptr, array: Ptr) {
    let mut child = e.vcall(this.addr(), 0x34, &args![0u32, 0u32]).u32();
    while child != 0 {
        typed_call!(crate::havok::FAMILY, 0x00e2_e2e0, crate::havok::object_patches::collect_resources(e, Ptr::new(child), array); inline);
        child = e.vcall(this.addr(), 0x34, &args![0u32, child]).u32();
    }
    let mut resource = e.vcall(this.addr(), 0x20, &args![0u32, 0u32, 0u32]).u32();
    while resource != 0 {
        push_pointer(e, array.addr(), resource);
        resource = e
            .vcall(this.addr(), 0x20, &args![0u32, 0u32, resource])
            .u32();
    }
}

// Typed from 00e2e380
pub fn collect_containers(e: &mut Engine, this: Ptr, array: Ptr) {
    push_pointer(e, array.addr(), this.addr());
    let mut child = e.vcall(this.addr(), 0x34, &args![0u32, 0u32]).u32();
    while child != 0 {
        typed_call!(crate::havok::FAMILY, 0x00e2_e380, crate::havok::object_patches::collect_containers(e, Ptr::new(child), array); inline);
        child = e.vcall(this.addr(), 0x34, &args![0u32, child]).u32();
    }
}

// Typed from 00e2e3f0
pub fn hk_memory_resource_handle_clear_external_links(e: &mut Engine, this: Ptr) {
    let count = e.mem.u32(this.addr() + 0x14) as i32;
    let mut link = e.mem.u32(this.addr() + 0x10);
    if count > 0 {
        let mut remaining = count;
        while remaining != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_0c00,
                crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(link + 4))
            );
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_0c00,
                crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(link))
            );
            link = link.wrapping_add(8);
            remaining -= 1;
        }
    }
    e.mem.set_u32(this.addr() + 0x14, 0);
}

// Typed from 00e2e430
pub fn hk_memory_resource_handle_remove_external_link(e: &mut Engine, this: Ptr, name: u32) {
    let mut index: i32 = 0;
    if e.mem.u32(this.addr() + 0x14) as i32 <= 0 {
        return;
    }
    loop {
        let table = e.mem.u32(this.addr() + 0x10);
        let link_name = e
            .mem
            .u32(table.wrapping_add((index as u32).wrapping_mul(8)))
            & 0xffff_fffe;
        if engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fa0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(e,crate::word_as(link_name),crate::word_as(name)); registers link_name, name)
            .i32()
            == 0
        {
            break;
        }
        index += 1;
        if index >= e.mem.u32(this.addr() + 0x14) as i32 {
            return;
        }
    }
    let offset = (index as u32).wrapping_mul(8);
    let link = e.mem.u32(this.addr() + 0x10).wrapping_add(offset);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(link + 4))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(link))
    );
    let count = e.mem.u32(this.addr() + 0x14).wrapping_sub(1);
    e.mem.set_u32(this.addr() + 0x14, count);
    if count as i32 != index {
        let table = e.mem.u32(this.addr() + 0x10);
        let last = table.wrapping_add(count.wrapping_mul(8));
        let slot = table.wrapping_add(offset);
        for word in 0..2 {
            let value = e.mem.u32(last + 4 * word);
            e.mem.set_u32(slot + 4 * word, value);
        }
    }
}

// Typed from 00e2e4c0
pub fn hk_resource_handle_try_to_resolve_links(e: &mut Engine, this: Ptr, resolver: Ptr) {
    e.with_stack(0x10, |e, links| {
        let links = links.addr();
        e.mem.set_u32(links, 0);
        e.mem.set_u32(links + 4, 0);
        e.mem.set_u32(links + 8, 0x8000_0000);
        e.vcall(this.addr(), 0x2c, &args![links]);
        let mut index = (e.mem.u32(links + 4) as i32).wrapping_sub(1);
        if index >= 0 {
            let mut offset = (index as u32) << 4;
            loop {
                let element = e.mem.u32(links).wrapping_add(offset);
                let stop = e.with_stack(4, |e, class_slot| {
                    resolve_one_link(e, this, resolver, element, class_slot.addr())
                });
                if stop {
                    break;
                }
                index -= 1;
                offset = offset.wrapping_sub(0x10);
                if index < 0 {
                    break;
                }
            }
        }
        let allocator = heap_allocator(e);
        let capacity = e.mem.u32(links + 8);
        e.mem.set_u32(links + 4, 0);
        let data = e.mem.u32(links);
        free_storage(e, allocator, data, capacity, 0x10);
    });
}

// Typed from 00e2e670
pub fn hk_memory_resource_container_destroy_resource(e: &mut Engine, this: Ptr, resource: Ptr) {
    let resource = resource.addr();
    if resource != 0 {
        e.call(UTILITY_ADD_REFERENCE, &args![resource]);
    }
    let count = e.mem.u32(this.addr() + 0x14) as i32;
    let data = e.mem.u32(this.addr() + 0x10);
    let index = index_of_pointer(e, data, count, resource);
    if resource != 0 {
        e.call(UTILITY_REMOVE_REFERENCE, &args![resource]);
    }
    if index > -1 {
        let data = e.mem.u32(this.addr() + 0x10);
        let slot = data.wrapping_add((index as u32).wrapping_mul(4));
        let held = e.mem.u32(slot);
        if held != 0 {
            e.call(UTILITY_REMOVE_REFERENCE, &args![held]);
        }
        e.mem.set_u32(slot, 0);
        let size = e.mem.u32(this.addr() + 0x14).wrapping_sub(1);
        e.mem.set_u32(this.addr() + 0x14, size);
        let data = e.mem.u32(this.addr() + 0x10);
        shift_down(e, data, index, size as i32);
    }
}

// Typed from 00e2e710
pub fn hk_memory_resource_container_destroy_container(e: &mut Engine, this: Ptr, container: Ptr) {
    let container = container.addr();
    if container != 0 {
        e.call(UTILITY_ADD_REFERENCE, &args![container]);
    }
    let count = e.mem.u32(this.addr() + 0x20) as i32;
    let data = e.mem.u32(this.addr() + 0x1c);
    let index = index_of_pointer(e, data, count, container);
    if container != 0 {
        e.call(UTILITY_REMOVE_REFERENCE, &args![container]);
    }
    if index > -1 {
        let data = e.mem.u32(this.addr() + 0x1c);
        let offset = (index as u32).wrapping_mul(4);
        let held = e.mem.u32(data.wrapping_add(offset));
        if held != 0 {
            e.call(UTILITY_REMOVE_REFERENCE, &args![held]);
        }
        e.mem.set_u32(data.wrapping_add(offset), 0);
        let size = e.mem.u32(this.addr() + 0x20).wrapping_sub(1);
        e.mem.set_u32(this.addr() + 0x20, size);
        if size as i32 != index {
            let data = e.mem.u32(this.addr() + 0x1c);
            let last = e.mem.u32(data.wrapping_add(size.wrapping_mul(4)));
            e.mem.set_u32(data.wrapping_add(offset), last);
        }
    }
}

// Typed from 00e2e790
pub fn hk_memory_resource_container_parent_to(e: &mut Engine, this: Ptr, new_parent: Ptr) -> u32 {
    let me = this.addr();
    let mut cursor = new_parent.addr();
    while cursor != 0 {
        if cursor == me {
            e.with_stack(0x20c, |e, stream| {
                let buffer = stream.addr() + 0xc;
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cb_1600,
                    crate::havok::methods::hk_err_stream_construct(
                        e,
                        crate::word_as(stream),
                        crate::word_as(buffer),
                        0x200u32
                    )
                );
                let mut current = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cc_01c0,
                    crate::havok::operations::hkostream_query_offset(
                        e,
                        crate::word_as(stream),
                        crate::word_as(TEXT_CANNOT_PARENT)
                    )
                )
                .addr();
                current = e
                    .call(STREAM_APPEND_STRING_PTR, &args![current, me + 8])
                    .u32();
                current = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cc_01c0,
                    crate::havok::operations::hkostream_query_offset(
                        e,
                        crate::word_as(current),
                        crate::word_as(TEXT_PARENT_TO)
                    )
                )
                .addr();
                current = e
                    .call(
                        STREAM_APPEND_STRING_PTR,
                        &args![current, new_parent.addr() + 8],
                    )
                    .u32();
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cc_01c0,
                    crate::havok::operations::hkostream_query_offset(
                        e,
                        crate::word_as(current),
                        crate::word_as(TEXT_CIRCULAR)
                    )
                );
                let logger = e.mem.u32(LOGGER_GLOBAL);
                e.vcall(
                    logger,
                    0xc,
                    &args![1u32, 0xabba_4554u32, buffer, RESOURCE_FILE_NAME, 0x198u32],
                );
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cc_00e0,
                    crate::havok::methods::hk_ostream_destruct(e, crate::word_as(stream))
                );
            });
            return 1;
        }
        cursor = e.vcall(cursor, 0x24, &args![]).u32();
    }
    e.call(UTILITY_ADD_REFERENCE, &args![this]);
    if me != 0 {
        e.call(UTILITY_ADD_REFERENCE, &args![this]);
    }
    let old_parent = e.mem.u32(me + 0xc);
    let count = e.mem.u32(old_parent + 0x20) as i32;
    let data = e.mem.u32(old_parent + 0x1c);
    let index = index_of_pointer(e, data, count, me);
    e.call(UTILITY_REMOVE_REFERENCE, &args![this]);
    let old_parent = e.mem.u32(me + 0xc);
    let array = old_parent + 0x1c;
    let data = e.mem.u32(array);
    let slot = data.wrapping_add((index as u32).wrapping_mul(4));
    let held = e.mem.u32(slot);
    if held != 0 {
        e.call(UTILITY_REMOVE_REFERENCE, &args![held]);
    }
    e.mem.set_u32(slot, 0);
    let size = e.mem.u32(array + 4).wrapping_sub(1);
    e.mem.set_u32(array + 4, size);
    let data = e.mem.u32(array);
    shift_down(e, data, index, size as i32);
    e.call(UTILITY_ADD_REFERENCE, &args![this]);
    let array = new_parent.addr() + 0x1c;
    grow_if_full(e, array, 4);
    let size = e.mem.u32(array + 4);
    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(4));
    if slot != 0 {
        e.call(UTILITY_ADD_REFERENCE, &args![this]);
        e.mem.set_u32(slot, me);
    }
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    e.call(UTILITY_REMOVE_REFERENCE, &args![this]);
    e.mem.set_u32(me + 0xc, new_parent.addr());
    e.call(UTILITY_REMOVE_REFERENCE, &args![this]);
    0
}

// Typed from 00e2e960
pub fn hk_resource_container_try_to_resolve_links(e: &mut Engine, this: Ptr, resolver: Ptr) {
    e.with_stack(0x10, |e, array| {
        let array = array.addr();
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        typed_call!(crate::havok::FAMILY, 0x00e2_e2e0, crate::havok::object_patches::collect_resources(e, this, Ptr::new(array)); inline);
        let mut index: i32 = 0;
        while index < e.mem.u32(array + 4) as i32 {
            let resource = e.mem.u32(e.mem.u32(array).wrapping_add(4 * index as u32));
            e.vcall(resource, 0x34, &args![resolver]);
            index += 1;
        }
        let allocator = heap_allocator(e);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        let data = e.mem.u32(array);
        free_storage(e, allocator, data, capacity, 4);
    });
}

// Typed from 00e2ea40
pub fn hk_memory_resource_handle_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), MEMORY_HANDLE_VTABLE);
    let allocator = heap_allocator(e);
    let count = e.mem.u32(this.addr() + 0x14) as i32;
    let mut link = e.mem.u32(this.addr() + 0x10);
    if count > 0 {
        let mut remaining = count;
        while remaining != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_0c00,
                crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(link + 4))
            );
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_0c00,
                crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(link))
            );
            link = link.wrapping_add(8);
            remaining -= 1;
        }
    }
    let capacity = e.mem.u32(this.addr() + 0x18);
    e.mem.set_u32(this.addr() + 0x14, 0);
    let data = e.mem.u32(this.addr() + 0x10);
    free_storage(e, allocator, data, capacity, 8);
    e.mem.set_u32(this.addr() + 0x10, 0);
    e.mem.set_u32(this.addr() + 0x18, 0x8000_0000);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(this.addr() + 0xc))
    );
    let object = e.mem.u32(this.addr() + 8);
    if object != 0 {
        e.call(UTILITY_REMOVE_REFERENCE, &args![object]);
    }
    e.mem.set_u32(this.addr() + 8, 0);
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}

// Typed from 00e2ec00
pub fn hk_memory_resource_container_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), MEMORY_CONTAINER_VTABLE);
    let allocator = heap_allocator(e);
    let count = e.mem.u32(this.addr() + 0x20) as i32;
    let data = e.mem.u32(this.addr() + 0x1c);
    release_pointers(e, data, count);
    let capacity = e.mem.u32(this.addr() + 0x24);
    e.mem.set_u32(this.addr() + 0x20, 0);
    let data = e.mem.u32(this.addr() + 0x1c);
    free_storage(e, allocator, data, capacity, 4);
    e.mem.set_u32(this.addr() + 0x1c, 0);
    e.mem.set_u32(this.addr() + 0x24, 0x8000_0000);
    let allocator = heap_allocator(e);
    let count = e.mem.u32(this.addr() + 0x14) as i32;
    let data = e.mem.u32(this.addr() + 0x10);
    release_pointers(e, data, count);
    let capacity = e.mem.u32(this.addr() + 0x18);
    e.mem.set_u32(this.addr() + 0x14, 0);
    let data = e.mem.u32(this.addr() + 0x10);
    free_storage(e, allocator, data, capacity, 4);
    e.mem.set_u32(this.addr() + 0x10, 0);
    e.mem.set_u32(this.addr() + 0x18, 0x8000_0000);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(this.addr() + 8))
    );
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}

// Typed from 00e2efe0
pub fn hk_memory_resource_container_create_container(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    let existing = e.vcall(this.addr(), 0x34, &args![name, 0u32]).u32();
    if existing != 0 {
        return existing;
    }
    let allocator = heap_allocator(e);
    let block = e.vcall(allocator, 4, &args![0x28u32]).u32();
    e.mem.set_u16(block + 4, 0x28);
    let container = e
        .call(
            0x00e2_eb70,
            &engine_core::args![Ptr::<()>::new(block), name],
        )
        .u32();
    if container != 0 {
        e.call(UTILITY_ADD_REFERENCE, &args![container]);
    }
    let array = this.addr() + 0x1c;
    grow_if_full(e, array, 4);
    let size = e.mem.u32(array + 4);
    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(4));
    if slot != 0 {
        if container != 0 {
            e.call(UTILITY_ADD_REFERENCE, &args![container]);
        }
        e.mem.set_u32(slot, container);
    }
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    if container != 0 {
        e.call(UTILITY_REMOVE_REFERENCE, &args![container]);
    }
    e.mem.set_u32(container + 0xc, this.addr());
    e.call(UTILITY_REMOVE_REFERENCE, &args![container]);
    container
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00d0_44c0,
            initialize_job_type(Ptr, u32, u32, u32, u32, u32)
        ),
        entry!(0x00d0_4590, hk_job_queue_update_job_query_rules(Ptr)),
        entry!(0x00d0_48e0, wake_job_queue(Ptr, Ptr)),
        entry!(
            0x00d0_4b00,
            hk_job_queue_add_job_queue_locked(Ptr, Ptr, Ptr, u32)
        ),
        entry!(0x00d0_4bd0, hk_job_queue_add_job_batch(Ptr, Ptr, u32)),
        entry!(0x00d0_4d80, hk_job_queue_finish_job(Ptr, Ptr, u32)),
        entry!(0x00d0_4e80, get_next_job(Ptr, u32, Ptr, u32) -> u32),
        entry!(0x00d0_5020, hk_job_queue_finish_add_and_get_next_job(Ptr, u32, u32, Ptr, u32) -> u32),
        entry!(0x00d0_51b0, hk_job_queue_process_all_jobs(Ptr) -> u32),
        entry!(0x00d0_5490, hk_job_queue_hk_job_queue(Ptr, Ptr) -> Ptr),
        entry!(0x00d0_55c0, destroy_job_storage(Ptr)),
        entry!(0x00d0_57a0, append_ring(Ptr, Ptr)),
        entry!(0x00d0_57f0, prepend_ring(Ptr, Ptr)),
        entry!(0x00d0_5840, hk_job_queue_find_job_internal(Ptr, i32, Ptr, u32, Ptr) -> u32),
        entry!(0x00d0_5b50, hk_job_queue_hw_setup_operator_(Ptr, Ptr) -> Ptr),
        entry!(0x00db_7de0, last_patch_index(Ptr,u64,u32) -> i32),
        entry!(0x00db_7e70, patch_reachable(u32,u32,Ptr,Ptr) -> u32),
        entry!(0x00db_7d60, hk_version_patch_manager_uid_from_class_version_get(Ptr, u32, u32) -> u64),
        entry!(0x00db_7dd0, hk_version_patch_manager_get_uid(Ptr, u32, u32) -> u64),
        entry!(
            0x00db_7f50,
            hk_version_patch_manager_uid_from_class_version_destructor(Ptr)
        ),
        entry!(0x00db_8000, apply_patches_finally(Ptr, Ptr) -> u32),
        entry!(0x00db_83c0, sort_patch_nodes(i32, Ptr, Ptr, i32, Ptr, Ptr) -> i32),
        entry!(0x00db_8670, hk_version_patch_manager_recompute_patch_dependencies(Ptr) -> u32),
        entry!(
            0x00db_94b0,
            collect_referenced_classes(Ptr, u32, u32, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00db_95c0, hk_version_patch_manager_prepare_patches(Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00db_a0d0, hk_version_patch_manager_apply_patches(Ptr, Ptr, Ptr) -> u32),
        entry!(0x00db_a210, patch_chain_head(Ptr, u64) -> i32),
        entry!(0x00db_a230, find_patch_record(Ptr, Ptr) -> bool),
        entry!(
            0x00db_a360,
            hk_serialize_multi_map_u64_insert(Ptr, u64, Ptr)
        ),
        entry!(0x00db_a4d0, insert_patch_record(Ptr, Ptr)),
        entry!(
            0x00db_b260,
            hk_native_data_object_impl_create(Ptr<HkDataWorldNative>, u32) -> u32
        ),
        entry!(
            0x00db_b360,
            hk_data_world_native_constructor(Ptr<HkDataWorldNative>) -> Ptr<HkDataWorldNative>
        ),
        entry!(
            0x00db_b3f0,
            hk_data_world_native_destructor(Ptr<HkDataWorldNative>)
        ),
        entry!(
            0x00db_b730,
            hk_data_world_native_set_contents(Ptr<HkDataWorldNative>, u32, u32)
        ),
        entry!(
            0x00db_b840,
            hk_data_world_native_find_all_classes(Ptr<HkDataWorldNative>, u32)
        ),
        entry!(
            0x00db_bab0,
            hk_data_object_native_access_by_name(Ptr<HkDataObjectNative>, Ptr, u32) -> Ptr
        ),
        entry!(
            0x00db_bae0,
            hk_data_object_native_has_member(Ptr<HkDataObjectNative>, u32) -> bool
        ),
        entry!(
            0x00db_bb60,
            hk_data_object_native_as_vec(Ptr<HkDataObjectNative>, u32, u32) -> u32
        ),
        entry!(
            0x00db_bca0,
            hk_data_array_native_as_real(Ptr<HkDataArrayNative>, u32) -> f32
        ),
        entry!(
            0x00db_bd70,
            hk_data_array_native_as_int64(Ptr<HkDataArrayNative>, u32) -> u64
        ),
        entry!(0x00dc_1c50, hk_data_object_util_get_type_from_member_type(u32, u32, Ptr, u32) -> u32),
        entry!(
            0x00dc_1d30,
            copier_copy_into_native_array(
                Ptr<Copier>,
                Ptr<HkArrayBase>,
                Ptr<HkClassMember>,
                Ptr,
            ) -> u32
        ),
        entry!(
            0x00dc_2d60,
            copier_fill_native_members(Ptr<Copier>, u32, Ptr) -> u32
        ),
        entry!(0x00dc_3300, hk_data_object_util_to_resource_with_registry(Ptr, Ptr) -> u32),
        entry!(
            0x00dc_3600,
            insert_small_map(Ptr<HkMapBase>, Ptr, u32, u32, u32)
        ),
        entry!(
            0x00dc_36b0,
            hk_map_base_get_with_default(Ptr<HkMapBase>, u32, u32, u32) -> u32
        ),
        entry!(0x00dc_3710, copy_matrix(Ptr, Ptr)),
        entry!(0x00dc_39b0, resize_large_map(Ptr<HkMapBase>, Ptr, i32)),
        entry!(
            0x00dc_3a80,
            copier_get_member_class_and_check(Ptr<Copier>, Ptr<HkClassMember>, Ptr) -> u32
        ),
        entry!(0x00dc_3bf0, resize_small_map(Ptr<HkMapBase>, Ptr, i32)),
        entry!(0x00dc_3d40, cloner_copy_array(Ptr<Cloner>, Ptr, Ptr, i32)),
        entry!(0x00dc_4710, copier_to_object(Ptr<Copier>, Ptr, Ptr) -> u32),
        entry!(0x00dc_5440, cloner_find_dest_class(Ptr<Cloner>, u32) -> u32),
        entry!(
            0x00dc_56f0,
            cloner_get_class_member_infos(Ptr<Cloner>, Ptr<HkArrayBase>, Ptr, Ptr)
        ),
        entry!(
            0x00dc_58a0,
            cloner_copy_object_members(Ptr<Cloner>, Ptr, Ptr)
        ),
        entry!(
            0x00e2_e0b0,
            hk_memory_resource_handle_get_external_links(Ptr, Ptr)
        ),
        entry!(0x00e2_e2e0, collect_resources(Ptr, Ptr)),
        entry!(0x00e2_e380, collect_containers(Ptr, Ptr)),
        entry!(
            0x00e2_e3f0,
            hk_memory_resource_handle_clear_external_links(Ptr)
        ),
        entry!(
            0x00e2_e430,
            hk_memory_resource_handle_remove_external_link(Ptr, u32)
        ),
        entry!(
            0x00e2_e4c0,
            hk_resource_handle_try_to_resolve_links(Ptr, Ptr)
        ),
        entry!(
            0x00e2_e670,
            hk_memory_resource_container_destroy_resource(Ptr, Ptr)
        ),
        entry!(
            0x00e2_e710,
            hk_memory_resource_container_destroy_container(Ptr, Ptr)
        ),
        entry!(0x00e2_e790, hk_memory_resource_container_parent_to(Ptr, Ptr) -> u32),
        entry!(
            0x00e2_e960,
            hk_resource_container_try_to_resolve_links(Ptr, Ptr)
        ),
        entry!(0x00e2_ea40, hk_memory_resource_handle_destructor(Ptr)),
        entry!(0x00e2_ec00, hk_memory_resource_container_destructor(Ptr)),
        entry!(0x00e2_efe0, hk_memory_resource_container_create_container(Ptr, u32) -> u32),
    ]
}
