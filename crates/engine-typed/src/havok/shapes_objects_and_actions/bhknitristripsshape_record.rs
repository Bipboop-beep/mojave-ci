use crate::havok::shape_resources::BhkNiTriStripsShape;
use engine_core::prelude::*;
fn part_record(e: &Engine, this: u32, index: u32) -> u32 {
    if this != 0 {
        let havok = e.mem.u32(this + 8);
        if havok != 0 {
            return e.mem.u32(havok + 0x98).wrapping_add(index.wrapping_mul(8));
        }
    }
    EMPTY_SUBPART
}

const EMPTY_SUBPART: u32 = 0x0126_82f0;

fn part_material(e: &Engine, record: u32) -> u32 {
    let data = e.mem.u32(record);
    if data == 0 {
        0
    } else {
        u32::from(e.mem.u16(data + 0xc) >> 6) & 0x1f
    }
}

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
