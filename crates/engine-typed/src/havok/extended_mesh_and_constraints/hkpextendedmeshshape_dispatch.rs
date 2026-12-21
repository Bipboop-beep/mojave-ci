use engine_core::prelude::*;
const EXTENDED_MESH_SHAPE_TYPE: u32 = 0xe;

const INITIAL_HALF_EXTENTS: u32 = 0x0104_e148;

const INITIAL_SCALING: u32 = 0x0101_2068;

use crate::havok::mesh_geometry::init_extended_mesh_shape;

// Typed from 00d569c0
pub fn hkp_extended_mesh_shape_construct(
    e: &mut Engine,
    this: Ptr,
    radius: f32,
    key_bits: u32,
) -> Ptr {
    let me = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_1410,
        crate::havok::lifecycle::hkp_shape_collection_constructor(
            e,
            crate::word_as(me),
            crate::word_as(EXTENDED_MESH_SHAPE_TYPE),
            crate::word_as(1u32)
        )
    );
    init_extended_mesh_shape(e, me);
    e.mem.set_f32(me + 0xe4, x87_quiet(radius));
    let scaling = e.mem.u32(INITIAL_SCALING);
    for lane in 0..4 {
        e.mem.set_u32(me + 0x80 + 4 * lane, scaling);
    }
    let half_extents = e.mem.u32(INITIAL_HALF_EXTENTS);
    e.mem.set_u32(me + 0xdc, 0);
    e.mem.set_u32(me + 0xe0, 0);
    e.mem.set_u32(me + 0xb0, key_bits);
    e.mem.set_u8(me + 0xd8, 6);
    for lane in 0..4 {
        e.mem.set_u32(me + 0x90 + 4 * lane, half_extents);
    }
    for lane in 0..4 {
        e.mem.set_u32(me + 0xa0 + 4 * lane, 0);
    }
    this
}
