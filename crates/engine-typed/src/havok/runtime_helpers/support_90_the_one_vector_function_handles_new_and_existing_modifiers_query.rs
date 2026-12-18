use crate::havok::box_contacts::hkpboxboxagent3_vector::profile_record;
use crate::havok::capsule_triangle_agent::copy_vec as copy_vector;
use crate::havok::runtime_helpers::support_90_a_missing_modifier_is_made_and_filled_on_either_side_2_forward::find_or_make_modifier;
use engine_core::prelude::*;
const LABEL_END: u32 = 0x010c_41f8;

const LABEL_START: u32 = 0x010c_b7b8;

const ONE: u32 = 0x0101_2068;

// Typed from 00cdf960
pub fn the_one_vector_function_handles_new_and_existing_modifiers(
    e: &mut Engine,
    first_object: u32,
    side: u32,
    second_object: u32,
    vector: Ptr,
) {
    let owner = e.vcall(first_object, 0x40, &args![]).u32();
    if owner == 0 {
        return;
    }
    e.vcall(second_object, 0x18, &args![]);
    profile_record(e, LABEL_START);
    let (modifier, made) = find_or_make_modifier(e, owner, second_object, 0x18);
    let same_side = side == e.mem.u32(owner + 0x14);
    if made {
        let one = e.mem.u32(ONE);
        let (vector_at, ones_at) = if same_side {
            (modifier + 0x20, modifier + 0x30)
        } else {
            (modifier + 0x30, modifier + 0x20)
        };
        copy_vector(e, vector.addr(), vector_at);
        for lane in 0..4 {
            e.mem.set_u32(ones_at + 4 * lane, one);
        }
    } else {
        let target = if same_side { 0x20 } else { 0x30 };
        copy_vector(e, vector.addr(), modifier + target);
        let first = x87_m32(e.mem.u32(modifier + 0x2c));
        if first == 0.0 {
            let second = x87_m32(e.mem.u32(modifier + 0x3c));
            if second == 0.0 {
                e.mem.set_u32(modifier + 0x2c, 0x3f80_0000);
                e.mem.set_u32(modifier + 0x3c, 0x3f80_0000);
            }
        }
    }
    profile_record(e, LABEL_END);
}
