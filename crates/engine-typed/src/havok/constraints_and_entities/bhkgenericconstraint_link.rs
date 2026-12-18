use crate::havok::actions::enter_scope;
use crate::havok::constraint_tools::hkpconstraintchainutil_conversion::allocate_sized as havok_allocate;
use crate::havok::constraints_and_entities::bhkfixedconstraint_link::clone_constraint;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const GENERIC_COUNT: u32 = 0x0126_8f74;

const GENERIC_VTABLE: u32 = 0x010c_9e5c;

fn clone_generic_data(
    e: &mut Engine,
    this: Ptr,
    data: u32,
    context: u32,
    complete_clone: impl FnOnce(&mut Engine, Ptr, u32, u32) -> u32,
) -> u32 {
    let (word, saved) = enter_scope(e);
    let data = if data == 0 {
        let block = havok_allocate(e, GENERIC_DATA_SIZE);
        typed_call!(
            FAMILY,
            0x00d5_0c90,
            crate::havok::collision_agents::hkp_generic_constraint_data(e, Ptr::new(block))
        )
        .addr()
    } else {
        data
    };
    let result = complete_clone(e, this, data, context);
    e.mem.set_u32(word, saved);
    result
}

const GENERIC_DATA_CONSTRUCT: u32 = 0x00d5_0c90;

const GENERIC_DATA_SIZE: u32 = 0x58;

pub(in crate::havok) fn create_data_block(e: &mut Engine, this: Ptr, size: u32, construct: u32) {
    let (word, saved) = enter_scope(e);
    if e.mem.u32(this.addr() + 4) == 0 {
        let block = havok_allocate(e, size);
        let data = e.call(construct, &args![block]).u32();
        e.mem.set_u32(this.addr() + 4, data);
    }
    e.mem.set_u32(word, saved);
}

const GENERIC_CLASSES: &[(u32, u32)] = &[(GENERIC_VTABLE, GENERIC_COUNT)];

// Typed from 00d50140
pub fn create_data_builds_the_block_once(e: &mut Engine, this: Ptr) -> u32 {
    create_data_block(e, this, GENERIC_DATA_SIZE, GENERIC_DATA_CONSTRUCT);
    GENERIC_DATA_SIZE
}

// Typed from 00d501f0
pub fn bhk_generic_constraint_create_clone(e: &mut Engine, this: Ptr, context: u32) -> u32 {
    clone_constraint(e, this, context, GENERIC_CLASSES)
}

// Typed from 00cc7f30
pub fn clone_fixed_data(e: &mut Engine, this: Ptr, data: u32, context: u32) -> u32 {
    clone_generic_data(e, this, data, context, |e, obj, block, ctx| {
        typed_call!(
            FAMILY,
            0x00d5_0090,
            crate::havok::constraint_context::hk_generic_constraint_cinfo_clone_data(
                e, obj, block, ctx
            )
        )
    })
}
