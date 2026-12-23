use crate::havok::shape_resources::part_material;
use crate::havok::shape_resources::part_record;
use crate::havok::shape_resources::BhkNiTriStripsShape;
use engine_core::prelude::*;

// Typed from 00ca68d0
pub fn bhk_ni_tri_strips_shape_q_sub_material(
    e: &mut Engine,
    this: Ptr<BhkNiTriStripsShape>,
    index: u32,
) -> u32 {
    if index == 0xffff_ffff {
        return e.get(this, BhkNiTriStripsShape::eMaterial) & 0x1f;
    }
    let record = part_record(e, this.addr(), index >> 0x14);
    part_material(e, record)
}
