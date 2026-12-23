use super::hkpbuildjacobianfromatoms_link::add_epsilon;
use super::hkpbuildjacobianfromatoms_link::negate;
use super::hkpbuildjacobianfromatoms_link::rotate_rows;
use crate::havok::animation_tracks::cross;
use crate::havok::box_contacts::hkpballsocketchaindata_chain_jacobian::load_vec;
use crate::havok::box_contacts::hkpballsocketchaindata_chain_jacobian::store_vec;
use crate::havok::bv_tree_agent3::zip_with;
use crate::havok::ragdoll::inverse_length;
use engine_core::prelude::*;
pub(super) fn spring_record(
    e: &mut Engine,
    info: u32,
    cursor: Ptr,
    points: [Vec4; 4],
    offset: f32,
    scale: f32,
) {
    let [p0, p1, p2, p3] = points;
    let first_difference = sub(p2, p0);
    let second_difference = sub(p1, p3);
    let record = e.mem.u32(cursor.addr());
    let small = x87_quiet(e.global::<f32>(SMALL_FLOAT));
    let axis_x = load_vec(e, AXIS_TABLE);
    let first_squared = sum3(mul(first_difference, first_difference));
    let body_a = e.mem.u32(info + 0x30);
    let body_b = e.mem.u32(info + 0x34);
    let first = if small < first_squared {
        mul([inverse_length(e, first_squared); 4], first_difference)
    } else {
        axis_x
    };
    let second_squared = sum3(mul(second_difference, second_difference));
    let second = if small < second_squared {
        mul([inverse_length(e, second_squared); 4], second_difference)
    } else {
        negate(e, axis_x)
    };
    let info_weight = x87_quiet(e.mem.f32(info + 8));
    let info_numerator = x87_quiet(e.mem.f32(info + 0x24));
    let scaled = mul([scale; 4], second);
    store_vec(e, record + 0x10, scaled);
    store_vec(e, record, first);
    let arm_a = sub(p0, load_vec(e, body_a + 0x40));
    let arm_b = sub(p1, load_vec(e, body_b + 0x40));
    let turn_a = cross(arm_a, first);
    let turn_b = cross(scaled, arm_b);
    let rows_a = body_rows(e, body_a);
    let angular_a = rotate_rows(turn_a, rows_a);
    store_vec(e, record + 0x20, angular_a);
    let rows_b = body_rows(e, body_b);
    let angular_b = rotate_rows(turn_b, rows_b);
    store_vec(e, record + 0x30, angular_b);
    let inverse_a = load_vec(e, body_a + 0x30);
    let inverse_b = load_vec(e, body_b + 0x30);
    let terms = add_lanes(
        mul(mul(angular_a, angular_a), inverse_a),
        mul(mul(angular_b, angular_b), inverse_b),
    );
    let inertia = sum3(terms);
    let scale_ext = x87_load32(scale.to_bits());
    let scale_squared_bits = x87_store32(x87_mul(scale_ext, scale_ext));
    let mass_a_bits = e.mem.u32(body_a + 0x3c);
    let mass_b_bits = e.mem.u32(body_b + 0x3c);
    let epsilon = x87_load64(e.mem.u64(EPSILON));
    let mass_term_bits = x87_store32(x87_add(
        x87_add(
            x87_mul(x87_load32(scale_squared_bits), x87_m32(mass_b_bits)),
            x87_m32(mass_a_bits),
        ),
        epsilon,
    ));
    let denominator_bits = x87_store32(x87_add(
        x87_load32(mass_term_bits),
        x87_m32(inertia.to_bits()),
    ));
    let first_length = sum3(mul(first_difference, first_difference)).sqrt();
    let second_length = sum3(mul(second_difference, second_difference)).sqrt();
    e.mem.set_u32(
        record + 0x2c,
        x87_store32(x87_div(
            x87_load32(info_numerator.to_bits()),
            x87_load32(denominator_bits),
        )),
    );
    let reach_bits = x87_store32(x87_add(
        x87_mul(x87_m32(second_length.to_bits()), scale_ext),
        x87_m32(first_length.to_bits()),
    ));
    let excess_bits = x87_store32(x87_sub(x87_load32(reach_bits), x87_m32(offset.to_bits())));
    e.mem.set_u32(
        record + 0xc,
        x87_store32(x87_mul(
            x87_load32(excess_bits),
            x87_m32(info_weight.to_bits()),
        )),
    );
    let next = e.mem.u32(cursor.addr());
    e.mem.set_u32(cursor.addr(), next.wrapping_add(0x40));
    add_epsilon(e, next);
    e.mem.set_u8(next, 0xb);
}

const AXIS_TABLE: u32 = 0x0126_8370;

const EPSILON: u32 = 0x010c_9300;

const SMALL_FLOAT: u32 = 0x0104_da4c;

fn body_rows(e: &Engine, body: u32) -> [Vec4; 3] {
    [
        load_vec(e, body + 0x50),
        load_vec(e, body + 0x60),
        load_vec(e, body + 0x70),
    ]
}

fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}

type Vec4 = [f32; 4];

fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

pub(super) fn header_record(e: &mut Engine, info: u32, cursor: Ptr, value: f32, flag: u8) {
    let record = e.mem.u32(cursor.addr());
    add_epsilon(e, record);
    let high = u16::from_le_bytes(
        (e.mem.u32(info + 0x70)).to_le_bytes()[..2]
            .try_into()
            .unwrap(),
    );
    e.mem.set_u16(record + 6, high);
    let id = e.mem.u32(info + 0x60);
    e.mem.set_u32(record + 0xc, id);
    let low = u16::from_le_bytes(
        (e.mem.u32(info + 0x6c)).to_le_bytes()[..2]
            .try_into()
            .unwrap(),
    );
    e.mem.set_u16(record + 4, low);
    e.mem.set_u32(record + 8, value.to_bits());
    e.mem.set_u8(record, 1);
    e.mem.set_u8(record + 1, flag);
    e.mem.set_u32(cursor.addr(), record + 0x10);
}

// Typed from 00d6e6b0
pub fn the_length_record_of_three_blocks_matches_the_one_block_form(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    info: Ptr,
    third: Ptr,
    cursor: Ptr,
) {
    let (first, second, third) = (first.addr(), second.addr(), third.addr());
    let offset = x87_quiet(e.mem.f32(first + 0x30));
    let points = [
        load_vec(e, second + 0x30),
        load_vec(e, third + 0x30),
        load_vec(e, first + 0x10),
        load_vec(e, first + 0x20),
    ];
    let scale = x87_quiet(e.mem.f32(first + 0x34));
    spring_record(e, info.addr(), cursor, points, offset, scale);
}

// Typed from 00d6ea30
pub fn both_header_records_hold_the_ids_the_value_and_the_flag(
    e: &mut Engine,
    info: Ptr,
    cursor: Ptr,
    value: f32,
    flag: u8,
) {
    header_record(e, info.addr(), cursor, value, flag);
}
