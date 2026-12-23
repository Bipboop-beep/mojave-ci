use crate::havok::box_contacts::hkpboxboxagent3_vector::profile_record;
use crate::havok::capsule_triangle_agent::copy_vec as copy_vector;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
pub(in crate::havok) fn set_vector_pair(
    e: &mut Engine,
    kind: u32,
    first_object: u32,
    side: u32,
    second_object: u32,
    first_vector: u32,
    second_vector: u32,
) {
    let owner = e.vcall(first_object, 0x40, &args![]).u32();
    if owner == 0 {
        return;
    }
    e.vcall(second_object, 0x18, &args![]);
    profile_record(e, LABEL_START);
    let (modifier, _) = find_or_make_modifier(e, owner, second_object, kind);
    if side == e.mem.u32(owner + 0x14) {
        copy_vector(e, first_vector, modifier + 0x20);
        copy_vector(e, second_vector, modifier + 0x30);
    } else {
        copy_vector(e, second_vector, modifier + 0x20);
        copy_vector(e, first_vector, modifier + 0x30);
    }
    profile_record(e, LABEL_END);
}

const LABEL_END: u32 = 0x010c_41f8;

const LABEL_START: u32 = 0x010c_b7b8;

pub(in crate::havok) fn find_or_make_modifier(
    e: &mut Engine,
    owner: u32,
    entity: u32,
    kind: u32,
) -> (u32, bool) {
    let found = engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_77c0, crate::havok::world_utilities::hkpworldconstraintutil_sdk::hkp_world_constraint_util_find_modifier(e,crate::word_as(Ptr::<()>::new(owner)),crate::word_as(kind)); registers Ptr::<()>::new(owner),
            kind).u32();
    if found != 0 {
        return (found, false);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![MODIFIER_SIZE]).u32();
    let modifier = if block != 0 {
        e.mem.set_u16(
            block,
            u16::from_le_bytes([kind.to_le_bytes()[0], kind.to_le_bytes()[1]]),
        );
        e.mem.set_u16(
            block + 0x10,
            u16::from_le_bytes([
                MODIFIER_SIZE.to_le_bytes()[0],
                MODIFIER_SIZE.to_le_bytes()[1],
            ]),
        );
        block
    } else {
        0
    };
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_7960, crate::havok::world_utilities::hkpworldconstraintutil_service::hkp_world_constraint_util_add_modifier(e,crate::word_as(Ptr::<()>::new(owner)),crate::word_as(Ptr::<()>::new(entity)),crate::word_as(Ptr::<()>::new(modifier))));
    (modifier, true)
}

const MODIFIER_SIZE: u32 = 0x40;

// Typed from 00cdfac0
pub fn a_missing_modifier_is_made_and_filled_on_either_side_2(
    e: &mut Engine,
    first_object: u32,
    side: u32,
    _unused_2: u32,
    second_object: u32,
    first_vector: Ptr,
    second_vector: Ptr,
) {
    set_vector_pair(
        e,
        0x1c,
        first_object,
        side,
        second_object,
        first_vector.addr(),
        second_vector.addr(),
    );
}
