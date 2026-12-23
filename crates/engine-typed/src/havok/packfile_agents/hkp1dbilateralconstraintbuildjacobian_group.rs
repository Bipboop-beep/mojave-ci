use super::hkp1dbilateralconstraintbuildjacobian_collection::load;
use super::hkp1dbilateralconstraintbuildjacobian_collection::store_quotient;
use super::hkp1dbilateralconstraintbuildjacobian_dispatch::finish_header_mem;
use super::hkp1dbilateralconstraintbuildjacobian_dispatch::write_arms;
use engine_core::prelude::*;
fn bodies_of(e: &Engine, data: u32) -> [u32; 2] {
    [e.mem.u32(data + 0x30), e.mem.u32(data + 0x34)]
}

// Typed from 00dcf100
pub fn hk1d_linear_friction_build_jacobian(e: &mut Engine, atoms: u32, data: u32, cursor: u32) {
    let record = e.mem.u32(cursor);
    let bodies = bodies_of(e, data);
    let divisor_source = x87_quiet_bits(e.mem.u32(data + 0x24));
    let axis = load(e, atoms + 0x10);
    let anchor = load(e, atoms);
    let total = write_arms(e, record, axis, [anchor, anchor], bodies);
    store_quotient(e, record, divisor_source, total);
    let inner = e.mem.u32(atoms + 0x24);
    e.mem.set_u32(
        record + 0xc,
        x87_mul_store32(e.mem.u32(inner + 4), e.mem.u32(data + 0x20)),
    );
    let record = e.mem.u32(cursor);
    e.mem.set_u32(cursor, record + 0x40);
    e.mem.set_u32(
        record + 0x30,
        x87_mul_store32(e.mem.u32(atoms + 0x20), e.mem.u32(data + 4)),
    );
    finish_header_mem(e, record, 9);
}
