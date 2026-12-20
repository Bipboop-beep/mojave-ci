use engine_core::prelude::*;

const LISTENER_VTABLE: u32 = 0x010d_7f04;
const ADD_REFERENCE: u32 = 0x00c9_0510;

const BASE_VTABLE_SECONDARY: u32 = 0x010d_1508;

const PHYSICS_TEXT: u32 = 0x010c_b2c0;

const VIEWER_VTABLE_LISTENER: u32 = 0x010d_7f14;

const VIEWER_VTABLE_PRIMARY: u32 = 0x010d_7f44;

const VIEWER_VTABLE_SECONDARY: u32 = 0x010d_7f24;

// Typed from 00ddccb0
pub fn hkp_world_viewer_base_construct(e: &mut Engine, this: Ptr, contexts: Ptr) -> Ptr {
    let me = this.addr();
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me + 8, BASE_VTABLE_SECONDARY);
    e.mem.set_u8(me + 0xc, 1);
    e.mem.set_u32(me + 0x20, LISTENER_VTABLE);
    e.mem.set_u32(me, VIEWER_VTABLE_PRIMARY);
    e.mem.set_u32(me + 8, VIEWER_VTABLE_SECONDARY);
    e.mem.set_u32(me + 0x20, VIEWER_VTABLE_LISTENER);
    e.mem.set_u32(me + 0x24, 0);
    let count = e.mem.i32(contexts.addr() + 4);
    let mut index = 0i32;
    if count > index {
        loop {
            let data = e.mem.u32(contexts.addr());
            let object = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
            let name = e.vcall(object, 4, &args![]).u32();
            let equal = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fa0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(e, crate::word_as(PHYSICS_TEXT), crate::word_as(name)); registers PHYSICS_TEXT, name).u32() == 0;
            if equal {
                let data = e.mem.u32(contexts.addr());
                let object = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
                // The exe tests the object for null here (giving 0), but it has just called
                // through the same pointer's vtable, so a null object never gets this far.
                let context = if object != 0 {
                    object.wrapping_sub(8)
                } else {
                    0
                };
                e.mem.set_u32(me + 0x24, context);
                break;
            }
            index += 1;
            if index >= count {
                break;
            }
        }
    }
    let context = e.mem.u32(me + 0x24);
    if context != 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_2470, crate::havok::physics_context::hkpphysicscontext_listener::a_listener_is_added_once_growing_the_array_when_it_is_full(e, crate::word_as(context), crate::word_as(me + 0x20)); words context, me + 0x20);
        let context = e.mem.u32(me + 0x24);
        e.call(ADD_REFERENCE, &args![context]);
    }
    this
}
