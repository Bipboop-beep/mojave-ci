use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn construct_rigid_body(e: &mut Engine) -> u32 {
    let object = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(0x1cu32)); registers 0x1cu32).u32();
    if object == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, Ptr::new(object))
    );
    e.mem.set_u32(object, BHK_SERIALIZABLE_VTABLE);
    e.mem.set_u32(object + 0xc, 0);
    e.mem.set_u32(object + 0x10, 0);
    count_object(e, SERIALIZABLE_COUNT);
    e.mem.set_u32(object, BHK_ENTITY_VTABLE);
    count_object(e, ENTITY_COUNT);
    e.mem.set_u32(object, BHK_RIGID_BODY_VTABLE);
    e.mem.set_u32(object + 0x14, 0);
    e.mem.set_u32(object + 0x18, 0);
    count_object(e, RIGID_BODY_COUNT);
    object
}

const BHK_ENTITY_VTABLE: u32 = 0x0103_02bc;

const BHK_RIGID_BODY_VTABLE: u32 = 0x0103_01b4;

const BHK_SERIALIZABLE_VTABLE: u32 = 0x0103_0394;

const ENTITY_COUNT: u32 = 0x0126_81fc;

const RIGID_BODY_COUNT: u32 = 0x0126_81bc;

const SERIALIZABLE_COUNT: u32 = 0x0126_810c;

fn count_object(e: &mut Engine, counter: u32) {
    let count = e.mem.u32(counter);
    e.mem.set_u32(counter, count.wrapping_add(1));
}

// Typed from 00c8ed70
pub fn constructs_an_empty_rigid_body(e: &mut Engine) -> u32 {
    construct_rigid_body(e)
}
