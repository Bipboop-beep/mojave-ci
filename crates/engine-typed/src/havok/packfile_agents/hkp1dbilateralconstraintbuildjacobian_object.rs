use super::hkp1dbilateralconstraintbuildjacobian_collection::add_lanes;
use super::hkp1dbilateralconstraintbuildjacobian_collection::load;
use super::hkp1dbilateralconstraintbuildjacobian_collection::mul;
use super::hkp1dbilateralconstraintbuildjacobian_collection::rotate;
use super::hkp1dbilateralconstraintbuildjacobian_collection::store;
use super::hkp1dbilateralconstraintbuildjacobian_dispatch::finish_header;
use super::hkp1dbilateralconstraintbuildjacobian_dispatch::negated;
use engine_core::prelude::*;
const HEADER_ADDEND: u32 = 0x010c_9300;

fn bodies_of(e: &Engine, data: u32) -> [u32; 2] {
    [e.mem.u32(data + 0x30), e.mem.u32(data + 0x34)]
}

fn lane_sum(lanes: Lanes) -> f32 {
    lanes[2] + (lanes[1] + lanes[0])
}

fn rounded(value: f64) -> f32 {
    crate::native::to_float(value)
}

fn x87_float(e: &Engine, address: u32) -> f32 {
    x87_quiet(e.mem.f32(address))
}

type Lanes = [f32; 4];

// Typed from 00dcefb0
pub fn hk1d_angular_friction_build_jacobian(e: &mut Engine, block: u32, info: u32, cursor: u32) {
    let axes = e.mem.u32(block);
    let pairs = e.mem.u32(block + 4);
    let mut record = e.mem.u32(cursor);
    let mut remaining = (e.mem.u32(block + 0xc) as i32).wrapping_sub(1);
    if remaining < 0 {
        e.mem.set_u32(cursor, record);
        return;
    }
    let addend = e.mem.f64(HEADER_ADDEND);
    let (mut axis_at, mut pair_at) = (axes, pairs + 4);
    loop {
        let axis = load(e, axis_at);
        let opposite = negated(e, axis);
        let bodies = bodies_of(e, info);
        let first = rotate(e, bodies[0], axis);
        store(e, record, first);
        let second = rotate(e, bodies[1], opposite);
        store(e, record + 0x10, second);
        let first = load(e, record);
        let terms = add_lanes(
            mul(mul(first, first), load(e, bodies[0] + 0x30)),
            mul(mul(second, second), load(e, bodies[1] + 0x30)),
        );
        let sum = lane_sum(terms);
        let denominator = rounded(f64::from(sum) + addend);
        let this_record = record;
        record += 0x30;
        axis_at += 0x10;
        remaining -= 1;
        e.mem.set_f32(
            this_record + 0xc,
            rounded(1.0 / f64::from(x87_quiet(denominator))),
        );
        let pair_second = f64::from(x87_float(e, pair_at));
        pair_at += 8;
        e.mem.set_f32(
            this_record + 0x1c,
            rounded(pair_second * f64::from(x87_float(e, info + 8))),
        );
        e.mem.set_f32(
            this_record + 0x20,
            rounded(f64::from(x87_float(e, info + 4)) * f64::from(x87_float(e, block + 8))),
        );
        finish_header(e, this_record, 0xe);
        if remaining < 0 {
            break;
        }
    }
    e.mem.set_u32(cursor, record);
}
