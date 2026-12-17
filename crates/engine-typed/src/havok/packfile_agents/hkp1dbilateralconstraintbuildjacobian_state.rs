use super::hkp1dbilateralconstraintbuildjacobian_collection::load;
use super::hkp1dbilateralconstraintbuildjacobian_collection::mul;
use super::hkp1dbilateralconstraintbuildjacobian_collection::store;
use super::hkp1dbilateralconstraintbuildjacobian_collection::store_quotient;
use super::hkp1dbilateralconstraintbuildjacobian_collection::sub;
use super::hkp1dbilateralconstraintbuildjacobian_dispatch::finish_header;
use super::hkp1dbilateralconstraintbuildjacobian_dispatch::write_arms;
use engine_core::prelude::*;

type Lanes = [f32; 4];

fn rounded(value: f64) -> f32 {
    crate::native::to_float(value)
}

fn x87_float(e: &Engine, address: u32) -> f32 {
    x87_quiet(e.mem.f32(address))
}

fn write_scaled_record(e: &mut Engine, atoms: u32, data: u32, record: u32, scale: f32) {
    let bodies = bodies_of(e, data);
    let numerator = x87_float(e, data + 0x24);
    let axis = load(e, atoms + 0x20);
    let anchor = load(e, atoms);
    let total = write_arms(e, record, axis, [anchor, anchor], bodies);
    store_quotient(e, record, numerator, total);
    let product = f64::from(x87_float(e, data + 0x20)) * f64::from(scale);
    e.mem.set_f32(record + 0xc, rounded(product));
}

fn bodies_of(e: &Engine, data: u32) -> [u32; 2] {
    [e.mem.u32(data + 0x30), e.mem.u32(data + 0x34)]
}

fn lane_sum(lanes: Lanes) -> f32 {
    lanes[2] + (lanes[1] + lanes[0])
}

// Typed from 00dcedd0
pub fn hk_add_velocity_build_jacobian(e: &mut Engine, vector: u32, value: u32, cursor: u32) {
    let record = e.mem.u32(cursor);
    let lanes = load(e, vector);
    store(e, record, lanes);
    e.mem.set_u32(record + 0x10, value);
    finish_header(e, record, 0x1a);
    e.mem.set_u32(cursor, record + 0x20);
}

// Typed from 00dcee10
pub fn hk_set_center_of_mass_build_jacobian(e: &mut Engine, first: u32, second: u32, cursor: u32) {
    let record = e.mem.u32(cursor);
    for row in 0..3 {
        let lanes = load(e, first + 0x10 * row);
        store(e, record + 0x10 * row, lanes);
    }
    for row in 0..3 {
        let lanes = load(e, second + 0x10 * row);
        store(e, record + 0x30 + 0x10 * row, lanes);
    }
    finish_header(e, record, 0x1b);
    e.mem.set_u32(cursor, record + 0x60);
}

// Typed from 00dcf460
pub fn scaled_records_agree_and_differ_in_the_header_and_cursor(
    e: &mut Engine,
    atoms: u32,
    data: u32,
    record: u32,
    scale: f32,
) {
    write_scaled_record(e, atoms, data, record, scale);
}

// Typed from 00dcf5b0
pub fn scaled_records_agree_and_differ_in_the_header_and_cursor_ov2(
    e: &mut Engine,
    atoms: u32,
    data: u32,
    cursor: u32,
    scale: f32,
) {
    let record = e.mem.u32(cursor);
    write_scaled_record(e, atoms, data, record, scale);
    let record = e.mem.u32(cursor);
    e.mem.set_u32(cursor, record + 0x30);
    finish_header(e, record, 5);
}

// Typed from 00dcf720
pub fn scaled_records_agree_and_differ_in_the_header_and_cursor_ov3(
    e: &mut Engine,
    atoms: u32,
    data: u32,
    record: u32,
    scale: f32,
) {
    write_scaled_record(e, atoms, data, record, scale);
}

// Typed from 00dcf880
pub fn hk1d_linear_bilateral_constraint_user_tau_build_jacobian(
    e: &mut Engine,
    atoms: u32,
    data: u32,
    cursor: u32,
) {
    let record = e.mem.u32(cursor);
    let bodies = bodies_of(e, data);
    let factor = x87_float(e, data + 0x20);
    let axis = load(e, atoms + 0x20);
    let first_anchor = load(e, atoms);
    let second_anchor = load(e, atoms + 0x10);
    let total = write_arms(e, record, axis, [first_anchor, second_anchor], bodies);
    store_quotient(e, record, 1.0, total);
    let dot = lane_sum(mul(sub(second_anchor, first_anchor), axis));
    e.mem
        .set_f32(record + 0xc, rounded(f64::from(dot) * f64::from(factor)));
    let record = e.mem.u32(cursor);
    e.mem
        .set_u32(record + 0x30, x87_quiet_bits(e.mem.u32(atoms + 0x30)));
    e.mem
        .set_u32(record + 0x34, x87_quiet_bits(e.mem.u32(atoms + 0x34)));
    e.mem.set_u32(cursor, record + 0x40);
    finish_header(e, record, 7);
}

// Typed from 00dcfa30
pub fn hk1d_linear_limit_build_jacobian(e: &mut Engine, atoms: u32, data: u32, cursor: u32) {
    let record = e.mem.u32(cursor);
    let bodies = bodies_of(e, data);
    let numerator = x87_float(e, data + 0x24);
    let factor = x87_float(e, data + 0x20);
    let axis = load(e, atoms + 0x20);
    let first_anchor = load(e, atoms);
    let second_anchor = load(e, atoms + 0x10);
    let total = write_arms(e, record, axis, [first_anchor, second_anchor], bodies);
    store_quotient(e, record, numerator, total);
    let dot = lane_sum(mul(sub(second_anchor, first_anchor), axis));
    e.mem
        .set_f32(record + 0xc, rounded(f64::from(dot) * f64::from(factor)));
    let negated = -x87_float(e, data + 0x20);
    let first = x87_float(e, atoms + 0x30);
    let second = x87_float(e, atoms + 0x34);
    let record = e.mem.u32(cursor);
    e.mem.set_u32(cursor, record + 0x40);
    e.mem.set_f32(
        record + 0x30,
        rounded(f64::from(first) * f64::from(negated)),
    );
    e.mem.set_f32(
        record + 0x34,
        rounded(f64::from(negated) * f64::from(second)),
    );
    finish_header(e, record, 8);
}
