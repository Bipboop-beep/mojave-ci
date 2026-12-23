use crate::havok::actions::enter_scope;
use crate::havok::wheel_constraint::bump;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FIXED_COUNT: u32 = 0x0126_8624;

const FIXED_VTABLE: u32 = 0x010c_9d7c;

const GENERIC_CLASSES: &[(u32, u32)] = &[(GENERIC_VTABLE, GENERIC_COUNT)];

const GENERIC_COUNT: u32 = 0x0126_8f74;

const GENERIC_VTABLE: u32 = 0x010c_9e5c;

pub(in crate::havok) fn construct_constraint(
    e: &mut Engine,
    block: u32,
    classes: &[(u32, u32)],
) -> u32 {
    if block == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, Ptr::new(block))
    );
    e.mem.set_u32(block, CONSTRAINT_BASE_VTABLE);
    e.mem.set_u32(block + 0xc, 0);
    bump(e, CONSTRAINT_COUNT);
    for &(vtable, counter) in classes {
        e.mem.set_u32(block, vtable);
        bump(e, counter);
    }
    block
}

const CONSTRAINT_BASE_VTABLE: u32 = 0x0108_febc;

const CONSTRAINT_COUNT: u32 = 0x0126_8188;

const FIXED_CLASSES: &[(u32, u32)] =
    &[(GENERIC_VTABLE, GENERIC_COUNT), (FIXED_VTABLE, FIXED_COUNT)];

pub(in crate::havok) fn new_constraint(e: &mut Engine, classes: &[(u32, u32)]) -> u32 {
    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, crate::word_as(0x10u32)); registers 0x10u32).u32();
    construct_constraint(e, block, classes)
}

pub(in crate::havok) fn clone_constraint(
    e: &mut Engine,
    this: Ptr,
    context: u32,
    classes: &[(u32, u32)],
) -> u32 {
    let (word, saved) = enter_scope(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let clone = new_constraint(e, classes);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_9730, crate::havok::bhk_constraint::bhk_constraint_copy_members(e, crate::word_as(this), crate::word_as(clone), crate::word_as(context)); words this, clone, context);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00cc7dc0
pub fn constructor_builds_the_generic_part_then_attaches_the_holder(
    e: &mut Engine,
    this: Ptr,
    holder: u32,
) -> Ptr {
    construct_constraint(e, this.addr(), GENERIC_CLASSES);
    e.mem.set_u32(this.addr(), FIXED_VTABLE);
    let adjusted = if holder == 0 { 0 } else { holder + 4 };
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_9dd0, crate::havok::bhk_constraint::bhk_constraint_init(e, crate::word_as(this), crate::word_as(adjusted)); words this, adjusted);
    bump(e, FIXED_COUNT);
    this
}

// Typed from 00cc7e70
pub fn factory_builds_a_fixed_constraint_or_nothing(e: &mut Engine) -> u32 {
    new_constraint(e, FIXED_CLASSES)
}

// Typed from 00cc80d0
pub fn bhk_fixed_constraint_create_clone(e: &mut Engine, this: Ptr, context: u32) -> u32 {
    clone_constraint(e, this, context, FIXED_CLASSES)
}
