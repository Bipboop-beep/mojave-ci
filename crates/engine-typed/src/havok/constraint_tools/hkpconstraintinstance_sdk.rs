use super::hkpconstraintdrawer_link::copy_vector;
use crate::havok::collision_builders::hkpbroadphaseviewer_dispatch::allocator as memory_allocator;
use engine_core::prelude::*;


// Typed from 00cf3d00
pub fn set_modifier_vectors(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) {
    let found = engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_77c0, crate::havok::world_utilities::hkpworldconstraintutil_sdk::hkp_world_constraint_util_find_modifier(e,crate::word_as(this),crate::word_as(0x18u32)); registers this, 0x18u32).u32();
    if found != 0 {
        copy_vector(e, first.addr(), found + 0x20);
        copy_vector(e, second.addr(), found + 0x30);
        return;
    }
    let allocator = memory_allocator(e);
    let record = e.vcall(allocator, 4, &args![0x40u32]).u32();
    if record != 0 {
        e.mem.set_u16(record, 0x18);
        e.mem.set_u16(record + 0x10, 0x40);
    }
    copy_vector(e, first.addr(), record + 0x20);
    copy_vector(e, second.addr(), record + 0x30);
    let owner = e.mem.u32(this.addr() + 8);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_7960, crate::havok::world_utilities::hkpworldconstraintutil_service::hkp_world_constraint_util_add_modifier(e,crate::word_as(this),crate::word_as(owner),crate::word_as(record)));
}
