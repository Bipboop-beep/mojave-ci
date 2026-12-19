use super::Cloner;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const OBJECT_VALUE_AS_OBJECT: u32 = 0x00db_a9d0;

const OBJECT_VALUE_AS_INT: u32 = 0x00db_a990;

const OBJECT_VALUE_AS_REAL: u32 = 0x00db_aa00;

const OBJECT_VALUE_AS_STRING: u32 = 0x00db_a9c0;

const OBJECT_VALUE_AS_VEC: u32 = 0x00db_a9a0;

const OBJECT_CLONE: CloneAccessors = CloneAccessors {
    get_type: OBJECT_VALUE_GET_TYPE,
    as_int: OBJECT_VALUE_AS_INT,
    as_real: OBJECT_VALUE_AS_REAL,
    as_vec: OBJECT_VALUE_AS_VEC,
    as_object: OBJECT_VALUE_AS_OBJECT,
    as_string: OBJECT_VALUE_AS_STRING,
    set_int: OBJECT_VALUE_SET_INT,
    set_real: OBJECT_VALUE_SET_REAL,
    set_vec: OBJECT_VALUE_SET_VEC,
    set_object: OBJECT_VALUE_SET_OBJECT,
    set_string: OBJECT_VALUE_SET_STRING,
};

fn copy_simple_value(
    e: &mut Engine,
    this: Ptr<Cloner>,
    accessors: &CloneAccessors,
    destination_implementation: u32,
    destination_index: u32,
    source: Ptr,
) {
    e.with_stack(0x10, |e, frame| {
        let destination = frame.addr();
        let object_a = frame.addr() + 8;
        let object_b = frame.addr() + 0xc;
        e.mem.set_u32(destination, destination_implementation);
        e.mem.set_u32(destination + 4, destination_index);
        match e.call(accessors.get_type, &args![source]).u32() {
            1 | 2 => {
                let number = e.call(accessors.as_int, &args![source]).u32();
                e.call(accessors.set_int, &args![destination, number]);
            }
            3 => {
                let real = e.call(accessors.as_real, &args![source]).f32();
                e.call(accessors.set_real, &args![destination, x87_quiet(real)]);
            }
            4..=7 => {
                let floats = e
                    .call(accessors.get_type, &args![source])
                    .i32()
                    .wrapping_mul(4)
                    .wrapping_sub(12);
                let vector = e.call(accessors.as_vec, &args![source, floats]).u32();
                e.call(accessors.set_vec, &args![destination, vector, floats]);
            }
            8 | 9 => {
                let object = e.call(accessors.as_object, &args![source, object_a]).u32();
                let copy = typed_call!(
                    FAMILY,
                    0x00dc_5970,
                    crate::havok::allocator_tables::cloner_copy_object(
                        e,
                        this.cast(),
                        Ptr::new(object_b),
                        Ptr::new(object)
                    )
                )
                .cast::<()>();
                e.call(accessors.set_object, &args![destination, copy]);
                typed_call!(
                    FAMILY,
                    0x00db_a7f0,
                    crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(object_b))
                );
                typed_call!(
                    FAMILY,
                    0x00db_a7f0,
                    crate::havok::hkdataobject_a::hk_data_object_destructor(e, Ptr::new(object_a))
                );
            }
            10 => {
                let string = e.call(accessors.as_string, &args![source]).u32();
                e.call(accessors.set_string, &args![destination, string]);
            }
            _ => {}
        }
    });
}

struct CloneAccessors {
    get_type: u32,
    as_int: u32,
    as_real: u32,
    as_vec: u32,
    as_object: u32,
    as_string: u32,
    set_int: u32,
    set_real: u32,
    set_vec: u32,
    set_object: u32,
    set_string: u32,
}

const OBJECT_VALUE_GET_TYPE: u32 = 0x00db_a920;

const OBJECT_VALUE_SET_INT: u32 = 0x00db_aa30;

const OBJECT_VALUE_SET_OBJECT: u32 = 0x00db_aa50;

const OBJECT_VALUE_SET_REAL: u32 = 0x00db_aab0;

const OBJECT_VALUE_SET_STRING: u32 = 0x00db_ab30;

const OBJECT_VALUE_SET_VEC: u32 = 0x00db_ab10;

// Typed from 00dc5ab0
pub fn cloner_copy_simple_value_object_value(
    e: &mut Engine,
    this: Ptr<Cloner>,
    destination_implementation: u32,
    destination_index: u32,
    source: Ptr,
) {
    copy_simple_value(
        e,
        this,
        &OBJECT_CLONE,
        destination_implementation,
        destination_index,
        source,
    );
}
