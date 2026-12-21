use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The `NiPointer` assignment (`0066b0d0`, `thiscall (pointer, object)`),
/// the `NiPointer` destructor (`0045cec0`, `thiscall`), the pointer getter
/// (`00559450`, `thiscall`, answers the word at `this`) and the member
/// destructor of +8 (`00872f30`, `thiscall`).
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
/// `operator new` (`00aa13e0`, `cdecl (size)`) and the constructors of
/// the three objects `008d6bb0` makes: `BSMultiBoundSphere` (`00c4fb10`),
/// `BSMultiBound` (`00c35e00`) and `BSMultiBoundNode` (`00c46970`), all
/// `thiscall`.
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const MULTI_BOUND_SPHERE_CONSTRUCTOR: u32 = 0x00c4_fb10;
const MULTI_BOUND_CONSTRUCTOR: u32 = 0x00c3_5e00;
const MULTI_BOUND_NODE_CONSTRUCTOR: u32 = 0x00c4_6970;
/// The member at +8's two setters (`0041fd00` and `00a694a0`, `thiscall
/// (member, value)`), the value read from the object (`0045bbe0`,
/// `thiscall`), and the two links between the new objects (`004addc0` and
/// `00439920`, `thiscall (object, other)`).
const FIRST_SETTER: u32 = 0x0041_fd00;
const OBJECT_VALUE: u32 = 0x0045_bbe0;
const SECOND_SETTER: u32 = 0x00a6_94a0;
const LINK_SHAPE: u32 = 0x004a_ddc0;
const LINK_BOUND: u32 = 0x0043_9920;
/// The three `NiPointer`s: the sphere (+0xA0), the bound (+0x9C) and the
/// node (+0x98).
const SPHERE: u32 = 0xa0;
const BOUND: u32 = 0x9c;
const NODE: u32 = 0x98;

/// `operator new(size)` then `constructor` on the block; null when the
/// allocation fails.
fn new_object(e: &mut Engine, size: u32, constructor: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(size))
    )
    .into_ret()
    .u32();
    if block == 0 {
        return 0;
    }
    e.call(constructor, &args![block]).u32()
}

// Typed from 008d6bb0
/// The full set-up for `object` (the engine map has no name): the member
/// at +8 is given the object (`0041fd00`) and the object's value
/// (`0045bbe0`, `00a694a0`); a new `BSMultiBoundSphere` (0x1C bytes), a new
/// `BSMultiBound` (0x10) and a new `BSMultiBoundNode` (0xB4) go into the
/// pointers at +0xA0, +0x9C and +0x98 (null when an allocation fails); the
/// bound gets the sphere (`004addc0`) and the node the bound (`00439920`).
pub fn fn_008d6bb0(e: &mut Engine, this: Ptr, target: u32) {
    let object = this.addr();
    typed_call!(
        crate::magic::FAMILY,
        0x0041_fd00,
        crate::magic::fields::non_actor_magic_caster_set_current_spell(
            e,
            crate::word_as(object + 8),
            crate::word_as(target)
        )
    );
    let value = typed_call!(
        crate::draw::FAMILY,
        0x0045_bbe0,
        crate::draw::packet::camera_port(e, crate::word_as(target))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::culling::FAMILY,
        0x00a6_94a0,
        crate::culling::process::set_frustum(e, crate::word_as(object + 8), crate::word_as(value))
    );
    let sphere = new_object(e, 0x1c, MULTI_BOUND_SPHERE_CONSTRUCTOR);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(object + SPHERE),
            crate::word_as(sphere)
        )
    );
    let bound = new_object(e, 0x10, MULTI_BOUND_CONSTRUCTOR);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(object + BOUND),
            crate::word_as(bound)
        )
    );
    let node = new_object(e, 0xb4, MULTI_BOUND_NODE_CONSTRUCTOR);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(object + NODE),
            crate::word_as(node)
        )
    );
    let sphere = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, object + SPHERE)
    );
    let bound = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, object + BOUND)
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_ddc0,
        crate::cell_refs::components::ni_pointer_call_member_offset(
            e,
            crate::word_as(bound),
            crate::word_as(sphere)
        )
    );
    let bound = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, object + BOUND)
    );
    let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, object + NODE));
    typed_call!(
        crate::facegen::FAMILY,
        0x0043_9920,
        crate::facegen::ninode::set_animation_data(e, crate::word_as(node), crate::word_as(bound))
    );
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x008d_6bb0, fn_008d6bb0(Ptr, u32))]
}
