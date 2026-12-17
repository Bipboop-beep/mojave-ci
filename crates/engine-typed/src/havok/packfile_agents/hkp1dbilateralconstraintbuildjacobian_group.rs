use super::hkp1dbilateralconstraintbuildjacobian_collection::load;
use super::hkp1dbilateralconstraintbuildjacobian_collection::store_quotient;
use super::hkp1dbilateralconstraintbuildjacobian_dispatch::finish_header;
use super::hkp1dbilateralconstraintbuildjacobian_dispatch::write_arms;
use engine_core::prelude::*;
fn bodies_of(e: &Engine, data: u32) -> [u32; 2] {
    [e.mem.u32(data + 0x30), e.mem.u32(data + 0x34)]
}

fn rounded(value: f64) -> f32 {
    crate::native::to_float(value)
}

fn x87_float(e: &Engine, address: u32) -> f32 {
    x87_quiet(e.mem.f32(address))
}

// Typed from 00dcf100
pub fn hk1d_linear_friction_build_jacobian(e: &mut Engine, atoms: u32, data: u32, cursor: u32) {
    let record = e.mem.u32(cursor);
    let bodies = bodies_of(e, data);
    let divisor_source = x87_float(e, data + 0x24);
    let axis = load(e, atoms + 0x10);
    let anchor = load(e, atoms);
    let total = write_arms(e, record, axis, [anchor, anchor], bodies);
    store_quotient(e, record, divisor_source, total);
    let inner = e.mem.u32(atoms + 0x24);
    let product = f64::from(x87_float(e, inner + 4)) * f64::from(x87_float(e, data + 0x20));
    e.mem.set_f32(record + 0xc, rounded(product));
    let record = e.mem.u32(cursor);
    e.mem.set_u32(cursor, record + 0x40);
    let product = f64::from(x87_float(e, atoms + 0x20)) * f64::from(x87_float(e, data + 4));
    e.mem.set_f32(record + 0x30, rounded(product));
    finish_header(e, record, 9);
}
