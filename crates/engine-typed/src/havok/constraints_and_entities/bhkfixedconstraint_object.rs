use crate::havok::actions::enter_scope;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DEFAULT_TRANSFORM: u32 = 0x0126_8370;

const FIXED_CINFO_BLOCK_VTABLE: u32 = 0x010c_9f54;

const HOLDER_BASE_VTABLE: u32 = 0x0108_ffb4;

const WRAPPER_VTABLE: u32 = 0x010c_8288;

// Typed from 00cc81c0
pub fn bhk_fixed_constraint_fix_constraint(e: &mut Engine, object: Ptr, scale: f32) -> u32 {
    let (word, saved) = enter_scope(e);
    let this = object.addr();
    // The wrapper and, right after it, the holder, as laid out in the exe's frame.
    let made = e.with_stack(0x30, |e, frame| {
        let wrapper = frame.addr();
        let holder = wrapper + 0x14;
        e.mem.set_u32(holder + 4, 0);
        e.mem.set_u32(holder + 8, 1);
        e.mem.set_u32(holder + 0xc, 0);
        e.mem.set_u32(holder + 0x10, 0);
        e.mem.set_u32(holder, FIXED_CINFO_BLOCK_VTABLE);
        let first = e.vcall(this, 0xd0, &args![]).u32();
        let first_body = if first != 0 {
            e.mem.u32(first + 0xc)
        } else {
            0
        };
        let second = e.vcall(this, 0xcc, &args![]).u32();
        let second_value = if second == 0 {
            0
        } else {
            let second_body = e.mem.u32(second + 0xc);
            if second_body == 0 {
                0
            } else {
                e.mem.u32(second_body + 8)
            }
        };
        e.mem.set_u32(holder + 0xc, second_value);
        let first_value = if first_body == 0 {
            0
        } else {
            e.mem.u32(first_body + 8)
        };
        e.mem.set_u32(holder + 0x10, first_value);
        let third = e.vcall(this, 0xcc, &args![]).u32();
        let transform = if third == 0 {
            DEFAULT_TRANSFORM
        } else {
            third + 0xf0
        };
        typed_call!(FAMILY,0x00cc_7fe0, crate::havok::entity_simulation::hk_fixed_constraint_cinfo_fix(e, Ptr::new(holder), transform));
        let below_one = 1.0 > scale;
        let made = if below_one {
            e.mem.set_u32(wrapper + 4, 0);
            e.mem.set_u32(wrapper + 8, 1);
            e.mem.set_u32(wrapper + 0xc, 0);
            e.mem.set_u32(wrapper + 0x10, 0);
            e.mem.set_u32(wrapper, WRAPPER_VTABLE);
            typed_call!(FAMILY,0x00ca_9da0, crate::havok::world_shapes::hk_malleable_constraint_cinfo_create_data(e, Ptr::new(wrapper)));
            let data = e.mem.u32(holder + 4);
            typed_call!(FAMILY,0x00ca_9e50, crate::havok::methods::hk_malleable_constraint_cinfo_set_wrapped_constraint_data(e, Ptr::new(wrapper), data));
            let scale_bits = x87_quiet_bits(scale.to_bits());
            let copied_a = e.mem.u32(holder + 0xc);
            let copied_b = e.mem.u32(holder + 0x10);
            e.mem.set_u32(wrapper + 0xc, copied_a);
            e.mem.set_u32(wrapper + 0x10, copied_b);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00ca_9840, crate::dispatch::methods::set_offset_2(e, crate::word_as(wrapper), crate::word_as(scale_bits)); words wrapper, scale_bits);
            let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, crate::word_as(0x10u32)); registers 0x10u32).u32();
            let made = if block != 0 {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_9a10, crate::havok::components::bhkragdolltemplate_construct_2(e, crate::word_as(block), crate::word_as(wrapper)); registers block, wrapper).u32()
            } else {
                0
            };
            e.mem.set_u32(wrapper, HOLDER_BASE_VTABLE);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_9ac0, crate::havok::bhk_constraint::hk_constraint_cinfo_set_data(e, crate::word_as(wrapper), crate::word_as(0u32)); words wrapper, 0u32);
            made
        } else {
            let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, crate::word_as(0x10u32)); registers 0x10u32).u32();
            if block != 0 {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_7dc0, crate::havok::constraints_and_entities::bhkfixedconstraint_link::constructor_builds_the_generic_part_then_attaches_the_holder(e, crate::word_as(block), crate::word_as(holder)); registers block, holder).u32()
            } else {
                0
            }
        };
        e.mem.set_u32(holder, HOLDER_BASE_VTABLE);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_9ac0, crate::havok::bhk_constraint::hk_constraint_cinfo_set_data(e, crate::word_as(holder), crate::word_as(0u32)); words holder, 0u32);
        made
    });
    e.mem.set_u32(word, saved);
    made
}
