use super::hkp1dbilateralconstraintbuildjacobian_collection::add_lanes;
use super::hkp1dbilateralconstraintbuildjacobian_collection::cross;
use super::hkp1dbilateralconstraintbuildjacobian_collection::load;
use super::hkp1dbilateralconstraintbuildjacobian_collection::mass_term;
use super::hkp1dbilateralconstraintbuildjacobian_collection::mul;
use super::hkp1dbilateralconstraintbuildjacobian_collection::rotate;
use super::hkp1dbilateralconstraintbuildjacobian_collection::store;
use super::hkp1dbilateralconstraintbuildjacobian_collection::store_quotient;
use super::hkp1dbilateralconstraintbuildjacobian_collection::sub;
use crate::havok::box_contacts::hkpboxboxagent_collection::rounded as round_result;
use engine_core::prelude::*;
const HEADER_ADDEND: u32 = 0x010c_9300;

fn bodies_of(e: &Engine, data: u32) -> [u32; 2] {
    [e.mem.u32(data + 0x30), e.mem.u32(data + 0x34)]
}

fn lane_sum(lanes: Lanes) -> f32 {
    lanes[2] + (lanes[1] + lanes[0])
}

pub(super) fn negated(e: &Engine, vector: Lanes) -> Lanes {
    let mask = [0, 1, 2, 3].map(|lane| e.mem.u32(NEGATION_MASK + 4 * lane));
    [0, 1, 2, 3].map(|lane| f32::from_bits(vector[lane].to_bits() ^ mask[lane]))
}

fn rounded(value: f64) -> f32 {
    crate::native::to_float(value)
}

fn x87_float(e: &Engine, address: u32) -> f32 {
    x87_quiet(e.mem.f32(address))
}

type Lanes = [f32; 4];

const NEGATION_MASK: u32 = 0x010c_44d0;

pub(super) fn finish_header(e: &mut Engine, record: u32, tag: u8) {
    let addend = e.mem.f64(HEADER_ADDEND);
    let first = f64::from(x87_float(e, record));
    e.mem.set_f32(record, rounded(addend + first));
    e.mem.set_u8(record, tag);
}

pub(super) fn write_arms(
    e: &mut Engine,
    record: u32,
    axis: Lanes,
    anchors: [Lanes; 2],
    bodies: [u32; 2],
) -> f32 {
    store(e, record, axis);
    let first_offset = sub(anchors[0], load(e, bodies[0] + 0x40));
    let second_offset = sub(anchors[1], load(e, bodies[1] + 0x40));
    let first_arm = rotate(e, bodies[0], cross(first_offset, axis));
    let second_arm = rotate(e, bodies[1], cross(axis, second_offset));
    store(e, record + 0x10, first_arm);
    store(e, record + 0x20, second_arm);
    let sum = mass_term(e, bodies[0], bodies[1], first_arm, second_arm);
    let addend = e.mem.f64(HEADER_ADDEND);
    let total = rounded(f64::from(sum) + addend);
    e.mem.set_f32(record + 0x2c, total);
    total
}

// Typed from 00dcee80
pub fn the_one_row_angular_record_negates_the_axis_for_the_second_body(
    e: &mut Engine,
    block: u32,
    info: u32,
    cursor: u32,
) {
    let record = e.mem.u32(cursor);
    let axis = load(e, block + 0x10);
    let opposite = negated(e, axis);
    let bodies = bodies_of(e, info);
    let tau = x87_float(e, info + 0x24);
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
    let addend = e.mem.f64(HEADER_ADDEND);
    let denominator = rounded(f64::from(sum) + addend);
    e.mem.set_f32(
        record + 0xc,
        rounded(round_result(
            f64::from(tau) / f64::from(x87_quiet(denominator)),
        )),
    );
    let stored = store_float(round_result(
        round_result(
            round_result(x87_load32(e.mem.u32(block + 0x24)) * x87_m32(e.mem.u32(block + 4)))
                + round_result(x87_load32(e.mem.u32(block)) * x87_m32(e.mem.u32(block + 0x20))),
        ) + round_result(x87_load32(e.mem.u32(block + 0x28)) * x87_m32(e.mem.u32(block + 8))),
    ));
    let negative = -x87_load32(stored);
    e.mem.set_f32(
        record + 0x1c,
        f32::from_bits(store_float(round_result(
            negative * x87_m32(e.mem.u32(info + 0x20)),
        ))),
    );
    e.mem.set_u32(cursor, record + 0x20);
    let first_word = f64::from(x87_float(e, record));
    e.mem.set_f32(record, rounded(addend + first_word));
    e.mem.set_u8(record, 0xc);
}

// Typed from 00dcf280
pub fn hk1d_linear_bilateral_constraint_build_jacobian(
    e: &mut Engine,
    atoms: u32,
    data: u32,
    cursor: u32,
) {
    let record = e.mem.u32(cursor);
    let bodies = bodies_of(e, data);
    let numerator = x87_float(e, data + 0x24);
    let factor = x87_float(e, data + 0x20);
    let axis = load(e, atoms + 0x20);
    let anchor = load(e, atoms);
    let total = write_arms(e, record, axis, [anchor, anchor], bodies);
    store_quotient(e, record, numerator, total);
    let self_difference = mul(sub(anchor, anchor), axis);
    let dot = lane_sum(self_difference);
    e.mem
        .set_f32(record + 0xc, rounded(f64::from(dot) * f64::from(factor)));
    let difference = mul(sub(load(e, atoms + 0x10), anchor), axis);
    let dot = lane_sum(difference);
    e.mem
        .set_f32(record + 0xc, rounded(f64::from(factor) * f64::from(dot)));
    let record = e.mem.u32(cursor);
    e.mem.set_u32(cursor, record + 0x30);
    finish_header(e, record, 5);
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
