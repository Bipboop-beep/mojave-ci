use super::hkpbuildjacobianfromatoms_link::angular_pair;
use crate::havok::box_contacts::hkpballsocketchaindata_chain_jacobian::load_vec;
use crate::havok::box_contacts::hkpballsocketchaindata_chain_jacobian::store_vec;
use engine_core::prelude::*;
fn angular_motor_begin(e: &mut Engine, info: u32, vector: u32, record: u32, out: u32) {
    let sum = angular_pair(e, info, vector, record);
    let epsilon = x87_load64(e.mem.u64(EPSILON));
    let total_bits = x87_store32(x87_add(x87_load32(sum.to_bits()), epsilon));
    let inverse_bits = x87_store32(x87_div(1.0, x87_load32(total_bits)));
    e.mem.set_u32(record + 0xc, inverse_bits);
    e.mem.set_u32(out, inverse_bits);
}

const EPSILON: u32 = 0x010c_9300;

const LINEAR_BILATERAL_USER_TAU: u32 = 0x00dc_f880;

fn linear_input_block(
    e: &mut Engine,
    atom: u32,
    bodies: u32,
    other: u32,
    callee: u32,
    tail: [u32; 2],
) {
    e.with_stack(0x40, |e, block| {
        let block = block.addr();
        let first = load_vec(e, other + 0x30);
        store_vec(e, block, first);
        let second = load_vec(e, bodies + 0x30);
        store_vec(e, block + 0x10, second);
        let axis = u32::from(e.mem.u8(atom + 2)) << 4;
        let third = load_vec(e, bodies + axis);
        store_vec(e, block + 0x20, third);
        let tau = x87_quiet(e.mem.f32(atom + 4));
        e.mem.set_f32(block + 0x30, tau);
        let limit = x87_quiet(e.mem.f32(atom + 8));
        e.mem.set_f32(block + 0x34, limit);
        e.call(callee, &args![block, tail[0], tail[1]]);
    });
}

const LINEAR_LIMIT: u32 = 0x00dc_fa30;

// Typed from 00d6cc80
pub fn begin_angular_motor(e: &mut Engine, info: Ptr, record: Ptr, vector: Ptr, out: Ptr) {
    angular_motor_begin(e, info.addr(), vector.addr(), record.addr(), out.addr());
}

// Typed from 00d6cd70
pub fn hk1d_angular_velocity_motor_begin_jacobian(
    e: &mut Engine,
    vector: Ptr,
    info: Ptr,
    record: Ptr,
    out: Ptr,
) {
    angular_motor_begin(e, info.addr(), vector.addr(), record.addr(), out.addr());
}

// Typed from 00d6d220
pub fn build_linear_bilateral_input(
    e: &mut Engine,
    atom: Ptr,
    bodies: Ptr,
    a: u32,
    other: Ptr,
    b: u32,
) {
    linear_input_block(
        e,
        atom.addr(),
        bodies.addr(),
        other.addr(),
        LINEAR_BILATERAL_USER_TAU,
        [a, b],
    );
}

// Typed from 00d6d280
pub fn build_linear_limit_input(
    e: &mut Engine,
    atom: Ptr,
    bodies: Ptr,
    a: u32,
    other: Ptr,
    b: u32,
) {
    linear_input_block(
        e,
        atom.addr(),
        bodies.addr(),
        other.addr(),
        LINEAR_LIMIT,
        [a, b],
    );
}
