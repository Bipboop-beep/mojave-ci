//! Collision filtering and contact records used by the phantom cast.
use engine_core::prelude::*;

// Typed from 00632d00
pub fn controller_state(e: &mut Engine, controller: Ptr) -> u32 {
    e.mem.u32(controller.addr() + 0x600)
}

// Typed from 00632dc0
pub fn copy_hit_vectors(e: &mut Engine, dest: Ptr, source: Ptr) -> Ptr {
    for offset in [0, 16] {
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3c90,
            crate::dispatch::math::copy_16(e, dest.byte_add(offset), source.byte_add(offset))
        );
    }
    dest
}

// Typed from 00632df0
pub fn set_cast_layers(e: &mut Engine, _caster: Ptr) -> u32 {
    // Preserve the returned register when the filter call is replaced.
    typed_call!(crate::havok::FAMILY,0x00c8_2870,crate::havok::collision_filter::bhk_collision_filter_set_multi_layer_collision(e,0x28u32,0x700e_ef7eu32,0u32); registers 0x28u32,0x700e_ef7eu32,0u32).u32()
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0063_2d00,controller_state(Ptr)->u32),
        entry!(0x0063_2dc0,copy_hit_vectors(Ptr,Ptr)->Ptr),
        entry!(0x0063_2df0,set_cast_layers(Ptr)->u32),
    ]
}
