use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn new_constraint(e: &mut Engine) -> u32 {
    let object = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(0x10u32)); registers 0x10u32).u32();
    if object == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, Ptr::new(object))
    );
    e.mem.set_u32(object, VTABLE_CONSTRAINT);
    e.mem.set_u32(object + 0xc, 0);
    increment_count(e, COUNT_CONSTRAINT);
    e.mem.set_u32(object, VTABLE_RAGDOLL_CONSTRAINT);
    increment_count(e, COUNT_RAGDOLL_CONSTRAINT);
    object
}

const COUNT_CONSTRAINT: u32 = 0x0126_8188;

const COUNT_RAGDOLL_CONSTRAINT: u32 = 0x0126_860c;

const VTABLE_CONSTRAINT: u32 = 0x0108_febc;

const VTABLE_RAGDOLL_CONSTRAINT: u32 = 0x010c_8bec;

fn increment_count(e: &mut Engine, counter: u32) {
    let value: u32 = e.global(counter);
    e.set_global(counter, value.wrapping_add(1));
}

// Typed from 00cc67a0
pub fn factory_builds_the_object_or_answers_null(e: &mut Engine) -> Ptr {
    Ptr::new(new_constraint(e))
}
