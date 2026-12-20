use super::hkplinearparametriccurve_computation::count;
use super::hkplinearparametriccurve_computation::load;
use super::hkplinearparametriccurve_computation::store;
use super::hkplinearparametriccurve_geometry::float_to_int;
use super::hkplinearparametriccurve_geometry::point;
use super::hkplinearparametriccurve_link::lerp;
use super::HkpLinearParametricCurve;
use crate::havok::box_contacts::HkArrayBase;
use crate::havok::collision_builders::hkpbroadphaseviewer_dispatch::allocator;
use engine_core::prelude::*;

const CAPACITY_MASK: u32 = 0x3fff_ffff;

// Typed from 00e47440
pub fn hkp_linear_parametric_curve_get_point(
    e: &mut Engine,
    this: Ptr<HkpLinearParametricCurve>,
    parameter: f32,
    result: Ptr,
) {
    let index = if parameter < 0.0 {
        0
    } else {
        float_to_int(e, parameter)
    };
    let fraction = f32::from_bits(x87_store32(x87_sub(
        x87_load32(parameter.to_bits()),
        index as f64,
    )));
    let next = index.wrapping_add(1);
    if next >= count(e, this) {
        let from = point(e, this, index);
        store(e, result.addr(), from);
    } else {
        let from = point(e, this, index);
        let to = point(e, this, next);
        let blended = lerp(e, from, to, fraction);
        store(e, result.addr(), blended);
    }
}

// Typed from 00e47fa0
pub fn hkp_linear_parametric_curve_get_points_to_draw(
    e: &mut Engine,
    this: Ptr<HkpLinearParametricCurve>,
    points: Ptr<HkArrayBase>,
) {
    let allocator = allocator(e);
    let flags = e.get(points, HkArrayBase::m_capacityAndFlags);
    let capacity = flags & CAPACITY_MASK;
    if (capacity as i32) < count(e, this) {
        if (flags as i32) >= 0 {
            let data = e.get(points, HkArrayBase::m_data);
            e.vcall(allocator, 0x10, &args![data, capacity << 4]);
        }
        let bytes = (count(e, this) as u32) << 4;
        e.with_stack(4, |e, size| {
            e.mem.set_u32(size.addr(), bytes);
            let block = e.vcall(allocator, 0xc, &args![size]).u32();
            e.set(points, HkArrayBase::m_data, Ptr::new(block));
            let got = e.mem.i32(size.addr());
            let capacity = (got.wrapping_add((got >> 31) & 0xf)) >> 4;
            e.set(points, HkArrayBase::m_capacityAndFlags, capacity as u32);
        });
    }
    let total = count(e, this);
    let destination = e.get(points, HkArrayBase::m_data).addr();
    e.set(points, HkArrayBase::m_size, total);
    let source = e.mem.u32(this.addr() + 0x20);
    let mut index = 0u32;
    while (index as i32) < total {
        let lanes = load(e, source.wrapping_add(index << 4));
        store(e, destination.wrapping_add(index << 4), lanes);
        index += 1;
    }
}
