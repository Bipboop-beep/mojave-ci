use crate::havok::box_contacts::hkpballgun_geometry::load_vec;
use crate::havok::box_contacts::hkpballgun_geometry::store_vec;
use crate::havok::mesh_pools::add_ps;
use crate::havok::mesh_pools::mul_ps;
use crate::havok::mesh_pools::sub_ps;
use engine_core::prelude::*;
const NARROW_TREE_VTABLE: u32 = 0x010d_40ac;

const NONE_NARROW: u16 = 0x7fff;

const ONES_VECTOR: u32 = 0x010c_7170;

fn rcp_estimate(x: f32) -> f32 {
    engine_core::estimate::rcp(x)
}

// Typed from 00d9c180
pub fn narrow_constructor_answers_this(
    e: &mut Engine,
    this: Ptr,
    offset: Ptr,
    extra: Ptr,
    scale: Ptr,
) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me, NARROW_TREE_VTABLE);
    for at in [0x1cu32, 0x20, 0x24, 0x28, 0x2c, 0x30] {
        let value = if at == 0x24 || at == 0x30 {
            0x8000_0000
        } else {
            0
        };
        e.mem.set_u32(me + at, value);
    }
    let first = load_vec(e, offset.addr());
    store_vec(e, me + 0x40, first);
    let second = load_vec(e, extra.addr());
    store_vec(e, me + 0x50, second);
    let third = load_vec(e, scale.addr());
    store_vec(e, me + 0x60, third);
    let mut x = third;
    x[3] = e.mem.f32(ONES_VECTOR + 12);
    let r = x.map(rcp_estimate);
    let refined = sub_ps(add_ps(r, r), mul_ps(mul_ps(r, x), r));
    store_vec(e, me + 0x70, refined);
    e.mem.set_u32(me + 0x10, 0);
    e.mem.set_u32(me + 0x18, 0);
    e.mem.set_u16(me + 0x14, NONE_NARROW);
    this
}
