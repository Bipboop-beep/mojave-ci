use crate::havok::animation_tracks::cross;
use crate::havok::box_contacts::hkpballgun_geometry::load_vec;
use crate::havok::box_contacts::hkpballgun_geometry::store_vec;
use crate::havok::bv_tree_agent3::zip_with;
use crate::havok::capsule_triangle_agent::copy_vec;
use crate::havok::contacts::shufps;
use crate::havok::ragdoll::inverse_length;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];

const ATOM_SCALE_TABLE: u32 = 0x010c_7948;

pub(super) fn add_epsilon(e: &mut Engine, record: u32) {
    let epsilon = x87_load64(e.mem.u64(EPSILON));
    let old = x87_load32(e.mem.u32(record));
    e.mem.set_u32(record, x87_store32(x87_add(old, epsilon)));
}

fn dispatch_atom(
    e: &mut Engine,
    atom: &mut u32,
    kind: u16,
    schema: u32,
    rows_a: u32,
    rows_b: u32,
    cursor: Ptr,
) {
    let advance = |e: &mut Engine, offset: u32, by: u32| {
        let value = e.mem.u32(schema + offset).wrapping_add(by);
        e.mem.set_u32(schema + offset, value);
    };
    match kind {
        1 => {
            let record = e.mem.u32(cursor.addr());
            e.mem.set_u32(cursor.addr(), record.wrapping_sub(0x10));
            let callee = e.mem.u32(*atom + 4);
            let argument = e.mem.u32(*atom + 8);
            e.call(callee, &args![argument, schema, cursor.addr()]);
            advance(e, 0x64, 0xc_3500);
            advance(e, 0x74, 0xc_3500);
            *atom += 0xc;
        }
        2 => {
            let matrix_b = body_matrix(e, schema + 0x38);
            transform_rows(e, matrix_b, *atom + 0x10, rows_b);
            let translation_b = load_vec(e, e.mem.u32(schema + 0x38) + 0x30);
            let base_b = load_vec(e, rows_b + 0x30);
            store_vec(e, rows_b + 0x30, add_lanes(base_b, translation_b));
            let matrix_a = body_matrix(e, schema + 0x3c);
            transform_rows(e, matrix_a, *atom + 0x50, rows_a);
            let translation_a = load_vec(e, e.mem.u32(schema + 0x3c) + 0x30);
            let base_a = load_vec(e, rows_a + 0x30);
            store_vec(e, rows_a + 0x30, add_lanes(base_a, translation_a));
            *atom += 0x90;
        }
        3 => {
            let point_b = load_vec(e, *atom + 0x10);
            let moved_b = body_point(e, point_b, schema + 0x38);
            store_vec(e, rows_b + 0x30, moved_b);
            let point_a = load_vec(e, *atom + 0x20);
            let moved_a = body_point(e, point_a, schema + 0x3c);
            store_vec(e, rows_a + 0x30, moved_a);
            *atom += 0x30;
        }
        4 => {
            let base = *atom;
            let matrix_b = body_matrix(e, schema + 0x38);
            transform_rows(e, matrix_b, base + 0x10, rows_b);
            let matrix_a = body_matrix(e, schema + 0x3c);
            transform_rows(e, matrix_a, base + 0x40, rows_a);
            *atom = base + 0x70;
        }
        5 => {
            typed_call!(FAMILY,0x00d6_ced0, crate::havok::collision_builders::hkpbuildjacobianfromatoms_link::the_atom_supplies_the_limit_and_the_scale_of_three_records(e, Ptr::<()>::new(*atom), Ptr::new(schema), Ptr::new(rows_b), Ptr::new(rows_a), cursor));
            advance(e, 0x64, 0x18);
            advance(e, 0x74, 0x18);
            *atom += 8;
        }
        6 => {
            atom_distance(e, *atom, schema - 0x60, cursor);
            advance(e, 0x64, 8);
            advance(e, 0x74, 8);
            *atom += 8;
        }
        7..=9 => {
            atom_linear(e, *atom, kind, schema - 0x60, cursor);
            advance(e, 0x64, 8);
            advance(e, 0x74, 8);
            *atom += if kind == 7 { 4 } else { 0xc };
        }
        0xa => {
            atom_linear_friction(e, *atom, schema - 0x60, cursor);
            advance(e, 0x64, 8);
            advance(e, 0x74, 8);
            *atom += 8;
        }
        0xb => {
            atom_linear_motor(e, *atom, schema - 0x60, cursor);
            advance(e, 0x64, 8);
            advance(e, 0x74, 8);
            *atom += 0x10;
        }
        0xc => {
            atom_angular_pair(e, *atom, schema - 0x60, cursor);
            advance(e, 0x64, 0x10);
            advance(e, 0x74, 0x10);
            *atom += 4;
        }
        0xd => {
            atom_angular_run(e, *atom, schema - 0x60, cursor);
            let count = u32::from(e.mem.u8(*atom + 3));
            *atom += 4;
            advance(e, 0x64, count * 8);
            advance(e, 0x74, count * 8);
        }
        0xe => {
            let written = atom_angle_limit(e, *atom, schema - 0x60);
            advance(e, 0x64, 8);
            advance(e, 0x74, 8);
            *atom += 0x10;
            if written {
                angle_record(e, schema - 0x60, cursor);
            } else {
                placeholder_loaded(e, cursor);
            }
        }
        0xf => {
            atom_angle_cone(e, *atom, schema - 0x60);
            advance(e, 0x64, 8);
            advance(e, 0x74, 8);
            *atom += 0x14;
            angle_record(e, schema - 0x60, cursor);
        }
        0x10 => {
            let written = atom_angle_twist(e, *atom, schema - 0x60);
            advance(e, 0x64, 8);
            advance(e, 0x74, 8);
            *atom += 0x14;
            if written {
                angle_record(e, schema - 0x60, cursor);
            } else {
                placeholder_loaded(e, cursor);
            }
        }
        0x12 => {
            atom_angular_motor(e, *atom, schema - 0x60, cursor);
            advance(e, 0x64, 8);
            advance(e, 0x74, 8);
            *atom += 0x14;
        }
        0x13 => {
            atom_ragdoll_motor(e, *atom, schema - 0x60, cursor);
            advance(e, 0x64, 0x18);
            advance(e, 0x74, 0x18);
            *atom += 0x50;
        }
        0x11 => {
            atom_angular_friction(e, *atom, schema - 0x60, cursor);
            let count = u32::from(e.mem.u8(*atom + 4));
            *atom += 0xc;
            advance(e, 0x64, count * 8);
            advance(e, 0x74, count * 8);
        }
        0x1b => {
            let record = e.mem.u32(cursor.addr());
            e.mem.set_u32(cursor.addr(), record.wrapping_sub(0x10));
            *atom += 0x20;
        }
        0x14 => {
            atom_length(e, *atom, schema - 0x60, cursor);
            advance(e, 0x64, 8);
            advance(e, 0x74, 8);
            *atom += 0x40;
        }
        0x17 => {
            atom_contact_lowering(e, *atom, schema - 0x60, cursor);
            *atom += 0x30;
        }
        0x18 => {
            atom_body_scaling(e, *atom, schema - 0x60, cursor);
            *atom += 0x40;
        }
        0x19 => {
            atom_surface_viscosity(e, *atom, schema - 0x60, cursor);
            *atom += 0x20;
        }
        0x1a => {
            atom_moving_surface(e, *atom, schema - 0x60, cursor);
            *atom += 0x30;
        }
        0x1c => {
            atom_centre_of_mass(e, *atom, schema - 0x60, cursor);
            *atom += 0x40;
        }

        _ => {}
    }
}

const EPSILON: u32 = 0x010c_9300;

fn angle_record(e: &mut Engine, fp: u32, cursor: Ptr) {
    let weight = fld(e, fp + 0x13c);
    let record = e.mem.u32(cursor.addr());
    let sum = angular_pair(e, fp + SCHEMA, fp + 0x120, record);
    e.mem.set_u32(fp + 0x298, sum.to_bits());
    let epsilon = epsilon_on_stack(e);
    let mass = through_float(x87_add(x87_load32(sum.to_bits()), epsilon));
    fstp(e, fp + 0x10, mass);
    fstp(e, record + 0xc, x87_div(weight, mass));
    let negated = -fld(e, fp + SCHEMA + 8);
    fstp(e, fp + 0x10, negated);
    let angle = fld(e, fp + 0x138);
    let c = fld(e, fp + 0x10);
    fstp(e, record + 0x1c, x87_mul(angle, c));
    let record = e.mem.u32(cursor.addr());
    e.mem.set_u32(cursor.addr(), record + 0x30);
    let first = x87_mul(x87_mul(fld(e, fp + 0x130), c), weight);
    fstp(e, record + 0x20, first);
    let second = x87_mul(x87_mul(c, m32(e, fp + 0x134)), weight);
    fstp(e, record + 0x24, second);
    fstp(e, record + 0x28, weight);
    let sum = x87_add(epsilon, m32(e, record));
    fstp(e, record, sum);
    e.mem.set_u8(record, 0xd);
}

fn atom_angle_cone(e: &mut Engine, atom: u32, fp: u32) {
    let other = u32::from(e.mem.u8(atom + 4)) << 4;
    let first = fld(e, atom + 8);
    fstp(e, fp + 0x130, first);
    let axis = u32::from(e.mem.u8(atom + 3)) << 4;
    let second = fld(e, atom + 0xc);
    fstp(e, fp + 0x134, second);
    let row_a = load_vec(e, fp + ROWS_A + axis);
    let sum = add_lanes(load_vec(e, fp + ROWS_B + axis), row_a);
    let length = sum3(mul(sum, sum)).sqrt();
    e.mem.set_u32(fp + 0x278, length.to_bits());
    let loaded = x87_load32(length.to_bits());
    let normal = if compare_status(loaded, m64(e, TINY)) & 0x41 == 0 {
        let half = x87_mul(loaded, m64(e, HALF));
        fstp(e, fp + 0x178, half);
        let inverse = x87_store32(x87_div(1.0, loaded));
        e.mem.set_u32(fp + 0x10, inverse);
        mul([f32::from_bits(inverse); 4], sum)
    } else {
        fstp(e, fp + 0x178, 0.0);
        row_a
    };
    let b = load_vec(e, fp + ROWS_A + other);
    let tangent = cross(normal, b);
    let binormal = cross(tangent, normal);
    store_vec(e, fp + 0x3a0, normal);
    let w = load_vec(e, fp + ROWS_B + other);
    let along = sum3(mul(w, tangent));
    let across = sum3(mul(w, binormal));
    e.mem.set_u32(fp + 0x288, across.to_bits());
    e.mem.set_u32(fp + 0x290, along.to_bits());
    let angle = atan2_of(e, along, across);
    fstp(e, fp + 0x138, angle);
    let weight = x87_mul(fld(e, atom + 0x10), m32(e, fp + SCHEMA + 0x40));
    let half = fld(e, fp + 0x178);
    let weight = x87_mul(x87_mul(weight, half), half);
    store_vec(e, fp + 0x120, normal);
    fstp(e, fp + 0x13c, weight);
}

fn atom_angle_limit(e: &mut Engine, atom: u32, fp: u32) -> bool {
    if e.mem.u8(atom + 2) == 0 {
        return false;
    }
    let axis = u32::from(e.mem.u8(atom + 3));
    let weight = x87_mul(fld(e, atom + 0xc), m32(e, fp + SCHEMA + 0x40));
    let next = u32::from(e.mem.u8(NEXT_AXIS_TABLE + axis));
    let next_b = load_vec(e, fp + ROWS_B + next);
    fstp(e, fp + 0x13c, weight);
    let third = u32::from(e.mem.u8(THIRD_AXIS_TABLE + axis));
    let first = fld(e, atom + 4);
    fstp(e, fp + 0x130, first);
    let second = fld(e, atom + 8);
    let third_a = load_vec(e, fp + ROWS_A + third);
    fstp(e, fp + 0x134, second);
    let dot = sum3(mul(third_a, next_b));
    copy_vec(e, fp + ROWS_B + (axis << 4), fp + 0x120);
    let row_a = load_vec(e, fp + ROWS_A + (axis << 4));
    let turned = sum3(mul(cross(third_a, row_a), next_b));
    e.mem.set_u32(fp + 0x238, turned.to_bits());
    e.mem.set_u32(fp + 0x260, dot.to_bits());
    let angle = atan2_of(e, dot, turned);
    let counter = e.mem.u32(fp + SCHEMA + 0x64);
    fstp(e, fp + 0x138, angle);
    let limit = x87_mul(fld(e, counter + 4), m64(e, MINUS_ONE));
    fstp(e, fp + 0x10, limit);
    let limit = fld(e, fp + 0x10);
    wrap_turns(e, fp + 0x138, limit);
    true
}

fn atom_angle_twist(e: &mut Engine, atom: u32, fp: u32) -> bool {
    let axis = u32::from(e.mem.u8(atom + 3)) << 4;
    let other = u32::from(e.mem.u8(atom + 4)) << 4;
    let a = load_vec(e, fp + ROWS_B + axis);
    let b = load_vec(e, fp + ROWS_A + other);
    let turned = cross(a, b);
    store_vec(e, fp + 0x490, turned);
    let squared = sum3(mul(turned, turned));
    e.mem.set_u32(fp + 0x268, squared.to_bits());
    let loaded = x87_load32(squared.to_bits());
    let small = fld(e, SMALL_FLOAT);
    if !parity_even(compare_status(loaded, small), 0x05) {
        return false;
    }
    let index = u32::from(e.mem.u8(atom + 5));
    let dot = sum3(mul(a, b));
    e.mem.set_u32(fp + 0x270, dot.to_bits());
    let root = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_6040,
        crate::crt::math::ci_sqrt(e, loaded)
    );
    fstp(e, fp + 0x30, root);
    let length = f32::from_bits(e.mem.u32(fp + 0x30));
    let angle = atan2_of(e, length, dot);
    let scaled = x87_mul(angle, m32(e, ANGLE_SCALE_TABLE + 4 * index));
    let index = u32::from(e.mem.u8(atom + 5));
    let value = x87_add(scaled, m32(e, ANGLE_OFFSET_TABLE + 4 * index));
    let sign_at = AXIS_SIGN_TABLE.wrapping_sub(4 * index);
    let slot = u32::from(e.mem.u8(atom + 6));
    fstp(e, fp + 0x5c, value);
    let sign = fld(e, sign_at);
    fstp(e, fp + 0x3c, sign);
    let sign = f32::from_bits(e.mem.u32(fp + 0x3c));
    let weight = x87_mul(fld(e, atom + 0x10), m32(e, fp + SCHEMA + 0x40));
    fstp(e, fp + 0x13c, weight);
    let inverse = x87_div(1.0, fld(e, fp + 0x30));
    fstp(e, fp + 0x10, inverse);
    let value = fld(e, fp + 0x5c);
    fstp(e, fp + 0x138, value);
    let inverse = f32::from_bits(e.mem.u32(fp + 0x10));
    let first = fld(e, atom + 8);
    fstp(e, fp + 0x130, first);
    let second = fld(e, atom + 0xc);
    let axis_vector = mul(mul([inverse; 4], load_vec(e, fp + 0x490)), [sign; 4]);
    fstp(e, fp + 0x134, second);
    store_vec(e, fp + 0x120, axis_vector);
    if slot > 1 {
        twist_limit(e, fp, slot, value);
    }
    true
}

fn atom_angular_friction(e: &mut Engine, atom: u32, fp: u32, cursor: Ptr) {
    let enabled = e.mem.u8(atom + 2) != 0;
    if enabled && parity_even(compare_status(0.0, m32(e, atom + 8)), 0x44) {
        let row = u32::from(e.mem.u8(atom + 3)) << 4;
        let marker = u32::from(e.mem.u8(atom + 4));
        let block = fp + 0x360;
        let friction = fld(e, atom + 8);
        fstp(e, block + 8, friction);
        let counter = e.mem.u32(fp + SCHEMA + 0x64);
        e.mem.set_u32(block, fp + ROWS_B + row);
        e.mem.set_u32(block + 0xc, marker);
        e.mem.set_u32(block + 4, counter);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_efb0, crate::havok::packfile_agents::hkp1dbilateralconstraintbuildjacobian_object::hk1d_angular_friction_build_jacobian(e,crate::word_as(block),crate::word_as(fp + SCHEMA),crate::word_as(cursor.addr())));
    } else {
        let marker = e.mem.u8(atom + 4);
        placeholder_from_stack(e, cursor, marker);
    }
}

fn atom_angular_motor(e: &mut Engine, atom: u32, fp: u32, cursor: Ptr) {
    let counter = e.mem.u32(fp + SCHEMA + 0x64);
    let value = (e.mem.u16(atom + 6) as i16 as i32 as u32).wrapping_add(counter);
    e.mem.set_u32(fp + 0x34, value);
    let motor = e.mem.u32(atom + 0x10);
    let flag = (e.mem.u16(atom + 4) as i16 as i32 as u32).wrapping_add(counter);
    e.mem.set_u32(fp + 0x30, flag);
    e.mem.set_u32(fp + 0x5c, motor);
    if motor == 0 || e.mem.u8(atom + 2) == 0 {
        placeholder_from_stack(e, cursor, 1);
        return;
    }
    let axis = u32::from(e.mem.u8(atom + 3));
    let next = u32::from(e.mem.u8(NEXT_AXIS_TABLE + axis));
    let third = u32::from(e.mem.u8(THIRD_AXIS_TABLE + axis));
    let third_a = load_vec(e, fp + ROWS_A + third);
    let next_b = load_vec(e, fp + ROWS_B + next);
    let dot = sum3(mul(next_b, third_a));
    let row_a = load_vec(e, fp + ROWS_A + (axis << 4));
    e.mem.set_u32(fp + 0x2fc, dot.to_bits());
    let turned = sum3(mul(cross(third_a, row_a), next_b));
    e.mem.set_u32(fp + 0x2ac, turned.to_bits());
    let angle = atan2_of(e, dot, turned);
    fstp(e, fp + 0x2c, angle);
    let offset = e.mem.u16(atom + 8);
    let angle = if offset != 0 {
        let at = (offset as i16 as i32 as u32)
            .wrapping_add(e.mem.u32(fp + SCHEMA + 0x64))
            .wrapping_add(4);
        let limit = x87_mul(fld(e, at), m64(e, MINUS_ONE));
        fstp(e, fp + 0x10, limit);
        let limit = fld(e, fp + 0x10);
        wrap_turns(e, fp + 0x2c, limit)
    } else {
        fld(e, fp + 0x2c)
    };
    if e.mem.u8(flag) == 0 {
        fstp(e, value, angle);
    }
    fstp(e, fp + 0x148, 0.0);
    fstp(e, fp + 0x14c, 0.0);
    let axis_at = fp + ROWS_B + (axis << 4);
    e.mem.set_u32(fp + 0x10, axis_at);
    let record = motor_begin(e, fp, cursor, axis_at, fp + 0x23c, fp + 0x10);
    let counter = e.mem.u32(fp + SCHEMA + 0x64);
    let target = fld(e, atom + 0xc);
    e.mem.set_u32(fp + 0x144, fp + SCHEMA);
    let bound = e.mem.u32(counter);
    e.mem.set_u32(fp + 0x148, bound);
    let bound = e.mem.u32(counter + 4);
    let remaining = x87_sub(target, m32(e, value));
    e.mem.set_u32(fp + 0x14c, bound);
    fstp(e, fp + 0x150, remaining);
    let passed = x87_sub(m32(e, value), angle);
    fstp(e, fp + 0x154, passed);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dc_fff0,
        crate::havok::mopp_compilation::hkpmotorbuildjacobian_sdk::hk_calc_motor_data(
            e,
            crate::word_as(Ptr::<()>::new(motor)),
            crate::word_as(Ptr::<()>::new(fp + 0x140)),
            crate::word_as(Ptr::<()>::new(fp + 0x200))
        )
    );
    let weight = x87_mul(fld(e, fp + 0x200), m32(e, fp + SCHEMA + 8));
    fstp(e, record + 0x1c, weight);
    motor_commit_record(e, fp, cursor, true);
    let now = fld(e, value);
    let wanted = fld(e, atom + 0xc);
    if parity_even(compare_status(wanted, now), 0x44) || e.mem.u8(flag) == 0 {
        let wanted = fld(e, atom + 0xc);
        fstp(e, value, wanted);
        e.mem.set_u8(flag, 1);
    }
}

fn atom_angular_pair(e: &mut Engine, atom: u32, fp: u32, cursor: Ptr) {
    let axis = u32::from(e.mem.u8(atom + 2));
    let next = u32::from(e.mem.u8(NEXT_AXIS_TABLE + axis));
    let third = u32::from(e.mem.u8(THIRD_AXIS_TABLE + axis));
    let block = fp + 0x300;
    copy_vec(e, fp + ROWS_B + (axis << 4), block);
    let next_row = fp + ROWS_A + next;
    let third_row = fp + ROWS_A + third;
    copy_vec(e, next_row, block + 0x20);
    e.mem.set_u32(fp + 0x10, third_row);
    copy_vec(e, third_row, block + 0x10);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_ee80, crate::havok::packfile_agents::hkp1dbilateralconstraintbuildjacobian_dispatch::the_one_row_angular_record_negates_the_axis_for_the_second_body(e,crate::word_as(block),crate::word_as(fp + SCHEMA),crate::word_as(cursor.addr())));
    copy_vec(e, third_row, block + 0x20);
    let negated = negate(e, load_vec(e, next_row));
    store_vec(e, block + 0x10, negated);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_ee80, crate::havok::packfile_agents::hkp1dbilateralconstraintbuildjacobian_dispatch::the_one_row_angular_record_negates_the_axis_for_the_second_body(e,crate::word_as(block),crate::word_as(fp + SCHEMA),crate::word_as(cursor.addr())));
}

fn atom_angular_run(e: &mut Engine, atom: u32, fp: u32, cursor: Ptr) {
    let block = fp + 0x1c0;
    e.mem.set_u32(fp + 0x30, atom + 3);
    let mut index = u32::from(e.mem.u8(atom + 2));
    let mut limit = index + u32::from(e.mem.u8(atom + 3));
    while (index as i32) < (limit as i32) {
        let first = u32::from(e.mem.u8(AXIS_OFFSET_TABLE + index));
        let second = u32::from(e.mem.u8(AXIS_OFFSET_TABLE + 1 + index));
        copy_vec(e, fp + ROWS_B + first, block + 0x10);
        let third = u32::from(e.mem.u8(AXIS_OFFSET_TABLE + 2 + index));
        copy_vec(e, fp + ROWS_B + second, block);
        copy_vec(e, fp + ROWS_A + third, block + 0x20);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_ee80, crate::havok::packfile_agents::hkp1dbilateralconstraintbuildjacobian_dispatch::the_one_row_angular_record_negates_the_axis_for_the_second_body(e,crate::word_as(block),crate::word_as(fp + SCHEMA),crate::word_as(cursor.addr())));
        limit = u32::from(e.mem.u8(atom + 2)) + u32::from(e.mem.u8(atom + 3));
        index += 1;
    }
}

fn atom_body_scaling(e: &mut Engine, atom: u32, fp: u32, cursor: Ptr) {
    let copy = fp + 0x700;
    copy_schema(e, fp, copy);
    let next = e.mem.u32(atom + 0x14);
    let id = u32::from(e.mem.u16(atom + 0x12));
    copy_vec(e, atom + 0x20, fp + 0x340);
    copy_vec(e, atom + 0x30, fp + 0x330);
    let (copy_a, copy_b) = (fp + 0x4b0, fp + 0x3b0);
    let body_a = e.mem.u32(fp + SCHEMA + 0x30);
    typed_call!(
        FAMILY,
        0x00d7_1f90,
        crate::havok::geometry_vectors::hkpbuildjacobianfromatoms_initialize_offset(
            e,
            Ptr::new(copy_a),
            Ptr::new(body_a)
        )
    );
    let body_b = e.mem.u32(fp + SCHEMA + 0x34);
    typed_call!(
        FAMILY,
        0x00d7_1f90,
        crate::havok::geometry_vectors::hkpbuildjacobianfromatoms_initialize_offset(
            e,
            Ptr::new(copy_b),
            Ptr::new(body_b)
        )
    );
    let scaled_a = mul(load_vec(e, copy_a + 0x30), load_vec(e, fp + 0x340));
    e.mem.set_u32(copy + 0x30, copy_a);
    store_vec(e, copy_a + 0x30, scaled_a);
    let scaled_b = mul(load_vec(e, copy_b + 0x30), load_vec(e, fp + 0x330));
    e.mem.set_u32(copy + 0x34, copy_b);
    store_vec(e, copy_b + 0x30, scaled_b);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_ed90, crate::havok::object_dispatch_helpers::support_98_a_record_of_two_vectors_is_appended_and_its_first_word_tagged_sdk::a_record_of_two_vectors_is_appended_and_its_first_word_tagged(e,crate::word_as(copy_a + 0x30),crate::word_as(copy_b + 0x30),crate::word_as(cursor.addr())));
    child_jacobian(e, next, id, copy, fp + 0x250, 1, cursor);
    let body_b = e.mem.u32(fp + SCHEMA + 0x34);
    let body_a = e.mem.u32(fp + SCHEMA + 0x30);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_ed90, crate::havok::object_dispatch_helpers::support_98_a_record_of_two_vectors_is_appended_and_its_first_word_tagged_sdk::a_record_of_two_vectors_is_appended_and_its_first_word_tagged(e,crate::word_as(body_a + 0x30),crate::word_as(body_b + 0x30),crate::word_as(cursor.addr())));
}

fn atom_centre_of_mass(e: &mut Engine, atom: u32, fp: u32, cursor: Ptr) {
    let copy = fp + 0x680;
    copy_schema(e, fp, copy);
    let next = e.mem.u32(atom + 0x14);
    let id = u32::from(e.mem.u16(atom + 0x12));
    let (turned_a, turned_b) = (fp + 0x370, fp + 0x390);
    let matrix_a = e.mem.u32(fp + SCHEMA + 0x38);
    typed_call!(
        FAMILY,
        0x00c7_f700,
        crate::havok::maths::set_rotated_dir(
            e,
            Ptr::new(turned_a),
            Ptr::new(matrix_a),
            Ptr::new(atom + 0x20)
        )
    );
    let matrix_b = e.mem.u32(fp + SCHEMA + 0x3c);
    typed_call!(
        FAMILY,
        0x00c7_f700,
        crate::havok::maths::set_rotated_dir(
            e,
            Ptr::new(turned_b),
            Ptr::new(matrix_b),
            Ptr::new(atom + 0x30)
        )
    );
    let (copy_a, copy_b) = (fp + 0x4b0, fp + 0x3b0);
    let body_a = e.mem.u32(fp + SCHEMA + 0x30);
    typed_call!(
        FAMILY,
        0x00d7_1f90,
        crate::havok::geometry_vectors::hkpbuildjacobianfromatoms_initialize_offset(
            e,
            Ptr::new(copy_a),
            Ptr::new(body_a)
        )
    );
    let body_b = e.mem.u32(fp + SCHEMA + 0x34);
    typed_call!(
        FAMILY,
        0x00d7_1f90,
        crate::havok::geometry_vectors::hkpbuildjacobianfromatoms_initialize_offset(
            e,
            Ptr::new(copy_b),
            Ptr::new(body_b)
        )
    );
    let moved_a = add_lanes(load_vec(e, turned_a), load_vec(e, copy_a + 0x40));
    store_vec(e, copy_a + 0x40, moved_a);
    let moved_b = add_lanes(load_vec(e, turned_b), load_vec(e, copy_b + 0x40));
    e.mem.set_u32(copy + 0x34, copy_b);
    store_vec(e, copy_b + 0x40, moved_b);
    e.mem.set_u32(copy + 0x30, copy_a);
    let (m1, m2, scratch) = (fp + 0x140, fp + 0x200, fp + 0x300);
    typed_call!(
        FAMILY,
        0x00cd_4cc0,
        crate::havok::inertia_vectors::hk_matrix3_set_cross_skew_symmetric(
            e,
            Ptr::new(m1),
            Ptr::new(turned_a)
        )
    );
    typed_call!(
        FAMILY,
        0x00cd_4cc0,
        crate::havok::inertia_vectors::hk_matrix3_set_cross_skew_symmetric(
            e,
            Ptr::new(m2),
            Ptr::new(turned_b)
        )
    );
    for (matrix, body_copy) in [(m1, copy_a), (m2, copy_b)] {
        for row in 0..3 {
            copy_vec(e, matrix + 0x10 * row, scratch + 0x10 * row);
        }
        typed_call!(
            FAMILY,
            0x00cd_5610,
            crate::havok::entity_simulation::hk_matrix3_set_mul_inverse(
                e,
                Ptr::new(matrix),
                Ptr::new(scratch),
                Ptr::new(body_copy + 0x50)
            )
        );
    }
    let minus_one = e.mem.u32(MINUS_ONE_FLOAT);
    let (scaled_1, scaled_2) = (fp + 0x1c0, fp + 0x440);
    for (matrix, scaled, factor) in [(m1, scaled_1, fp + 0x480), (m2, scaled_2, fp + 0x470)] {
        for row in 0..3 {
            copy_vec(e, matrix + 0x10 * row, scaled + 0x10 * row);
        }
        store_bits(e, factor, [minus_one, 0, 0, 0]);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_4c70, crate::havok::matrix_and_memory_ops::hkmatrix3_sdk::columns_scaled_by_lane_zero_of_a_vector(e,crate::word_as(Ptr::<()>::new(scaled)),crate::word_as(Ptr::<()>::new(factor))));
    }
    let (product_a, product_b) = (fp + 0x4a0, fp + 0x430);
    typed_call!(
        FAMILY,
        0x00c7_f750,
        crate::havok::maths::set_mul3(
            e,
            Ptr::new(product_a),
            Ptr::new(scaled_1),
            Ptr::new(copy_a + 0x20)
        )
    );
    typed_call!(
        FAMILY,
        0x00c7_f750,
        crate::havok::maths::set_mul3(
            e,
            Ptr::new(product_b),
            Ptr::new(scaled_2),
            Ptr::new(copy_b + 0x20)
        )
    );
    let linear_a = add_lanes(load_vec(e, copy_a + 0x10), load_vec(e, product_a));
    store_vec(e, copy_a + 0x10, linear_a);
    let linear_b = add_lanes(load_vec(e, copy_b + 0x10), load_vec(e, product_b));
    store_vec(e, copy_b + 0x10, linear_b);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_ee10, crate::havok::packfile_agents::hkp1dbilateralconstraintbuildjacobian_state::hk_set_center_of_mass_build_jacobian(e,crate::word_as(scaled_1),crate::word_as(scaled_2),crate::word_as(cursor.addr())));
    child_jacobian(e, next, id, copy, fp + 0x234, 1, cursor);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_ee10, crate::havok::packfile_agents::hkp1dbilateralconstraintbuildjacobian_state::hk_set_center_of_mass_build_jacobian(e,crate::word_as(m1),crate::word_as(m2),crate::word_as(cursor.addr())));
}

fn atom_contact_lowering(e: &mut Engine, atom: u32, fp: u32, cursor: Ptr) {
    let position = e.mem.u32(cursor.addr());
    e.mem.set_u32(cursor.addr(), position.wrapping_sub(0x10));
    let scale = fld(e, atom + 0x20);
    fstp(e, fp + 0x38, scale);
    let copy = fp + 0x600;
    copy_schema(e, fp, copy);
    let scale = fld(e, fp + 0x38);
    fstp(e, copy + 0x24, x87_mul(scale, m32(e, fp + SCHEMA + 0x24)));
    fstp(e, copy + 0x40, x87_mul(scale, m32(e, fp + SCHEMA + 0x40)));
    let id = u32::from(e.mem.u16(atom + 0x12));
    e.mem.set_u32(fp + 0x38, id);
    fstp(e, copy + 0x44, x87_mul(scale, m32(e, fp + SCHEMA + 0x44)));
    let node = modifier_target(e, atom);
    let count = u32::from(e.mem.u16(node + 4));
    let skip = u32::from(e.mem.u16(node + 6));
    let stride = u32::from(e.mem.u8(node + 0xa));
    e.mem.set_u32(fp + 0x3c, count);
    let mut target = (skip << 5).wrapping_add(node).wrapping_add(0x30);
    let mut done = 0u32;
    if (count as i32) >= 4 {
        let groups = ((count - 4) >> 2) + 1;
        done = groups * 4;
        let mut entry = node + 0x6c;
        for _ in 0..groups {
            for step in 0..4u32 {
                let at = entry.wrapping_sub(0x20).wrapping_add(0x20 * step);
                lower_target(e, atom, fp, at, target.wrapping_add(0x10));
                target = target.wrapping_add(stride);
            }
            entry = entry.wrapping_add(0x80);
        }
    }
    e.mem.set_u32(fp + 0x30, done);
    if (done as i32) < (count as i32) {
        let mut entry = (done << 5).wrapping_add(node).wrapping_add(0x4c);
        target = target.wrapping_add(0x10);
        for _ in done..count {
            lower_target(e, atom, fp, entry, target);
            target = target.wrapping_add(stride);
            entry = entry.wrapping_add(0x20);
        }
    }
    let next = e.mem.u32(atom + 0x14);
    child_jacobian(e, next, id, copy, fp + 0x240, 1, cursor);
}

fn atom_distance(e: &mut Engine, atom: u32, fp: u32, cursor: Ptr) {
    let pivot_b = load_vec(e, fp + PIVOT_B);
    let pivot_a = load_vec(e, fp + PIVOT_A);
    store_vec(e, fp + 0x300, pivot_b);
    store_vec(e, fp + 0x310, pivot_a);
    let difference = sub(pivot_b, pivot_a);
    let squares = mul(difference, difference);
    let length = (squares[2] + (squares[1] + squares[0])).sqrt();
    let loaded = x87_load32(length.to_bits());
    e.mem.set_u32(fp + 0x30, length.to_bits());
    let small = fld(e, SMALL_FLOAT);
    if parity_even(compare_status(loaded, small), 0x41) {
        let inverse = f32::from_bits(x87_store32(x87_div(1.0, loaded)));
        store_vec(e, fp + 0x320, mul([inverse; 4], difference));
    } else {
        copy_vec(e, AXIS_TABLE, fp + 0x320);
        e.mem.set_u32(fp + 0x30, x87_store32(0.0));
    }
    let scale = x87_store32(x87_sub(fld(e, atom + 4), m32(e, fp + 0x30)));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_f5b0, crate::havok::packfile_agents::hkp1dbilateralconstraintbuildjacobian_state::scaled_records_agree_and_differ_in_the_header_and_cursor_ov2(e,crate::word_as(fp + 0x300),crate::word_as(fp + SCHEMA),crate::word_as(cursor.addr()),crate::word_as(f32::from_bits(scale))));
}

fn atom_length(e: &mut Engine, atom: u32, fp: u32, cursor: Ptr) {
    let far_b = load_vec(e, atom + 0x20);
    let near = load_vec(e, atom + 0x10);
    let pivot_a = load_vec(e, fp + PIVOT_A);
    let offset = fld(e, atom + 0x30);
    let record = e.mem.u32(cursor.addr());
    fstp(e, fp + 0x570, offset);
    let scale = fld(e, atom + 0x34);
    store_vec(e, fp + 0x560, far_b);
    fstp(e, fp + 0x574, scale);
    let first_difference = sub(near, load_vec(e, fp + PIVOT_B));
    let second_difference = sub(pivot_a, far_b);
    let axis = load_vec(e, AXIS_TABLE);
    let first = length_direction(e, first_difference, axis, fp + 0x2a4);
    let negated_axis = negate(e, axis);
    let second = length_direction(e, second_difference, negated_axis, fp + 0x26c);
    let body_a = e.mem.u32(fp + SCHEMA + 0x30);
    let scale = fld(e, fp + 0x574);
    let body_b = e.mem.u32(fp + SCHEMA + 0x34);
    fstp(e, fp + 0x5f4, scale);
    let weight = fld(e, fp + SCHEMA + 8);
    let scale_lanes = [f32::from_bits(e.mem.u32(fp + 0x5f4)); 4];
    let pivot_b = load_vec(e, fp + PIVOT_B);
    fstp(e, fp + 0x5f8, weight);
    let pivot_a = load_vec(e, fp + PIVOT_A);
    let numerator = fld(e, fp + SCHEMA + 0x24);
    store_vec(e, record, first);
    fstp(e, fp + 0x5fc, numerator);
    let scaled = mul(scale_lanes, second);
    store_vec(e, record + 0x10, scaled);
    store_vec(e, fp + 0x590, pivot_b);
    let arm_a = sub(pivot_b, load_vec(e, body_a + 0x40));
    let arm_b = sub(pivot_a, load_vec(e, body_b + 0x40));
    let turn_a = cross(arm_a, first);
    let turn_b = cross(scaled, arm_b);
    let angular_a = rotate_rows(turn_a, body_rows(e, body_a));
    store_vec(e, record + 0x20, angular_a);
    let angular_b = rotate_rows(turn_b, body_rows(e, body_b));
    store_vec(e, record + 0x30, angular_b);
    let terms = add_lanes(
        mul(mul(angular_b, angular_b), load_vec(e, body_b + 0x30)),
        mul(mul(angular_a, angular_a), load_vec(e, body_a + 0x30)),
    );
    let inertia = sum3(terms);
    e.mem.set_u32(fp + 0x294, inertia.to_bits());
    let epsilon = epsilon_on_stack(e);
    let numerator = fld(e, fp + 0x5fc);
    fstp(e, fp + 0x38, x87_mul(scale, scale));
    let first_length = {
        let d = sub(near, load_vec(e, fp + 0x590));
        let s = mul(d, d);
        (s[2] + (s[1] + s[0])).sqrt()
    };
    e.mem.set_u32(fp + 0x2a8, first_length.to_bits());
    let mass = x87_mul(fld(e, fp + 0x38), m32(e, body_b + 0x3c));
    let mass = x87_add(x87_add(mass, m32(e, body_a + 0x3c)), epsilon);
    fstp(e, fp + 0x38, mass);
    let denominator = x87_add(fld(e, fp + 0x38), m32(e, fp + 0x294));
    fstp(e, fp + 0x38, denominator);
    let quotient = x87_div(numerator, m32(e, fp + 0x38));
    let second_length = {
        let d = sub(pivot_a, load_vec(e, fp + 0x560));
        let s = mul(d, d);
        (s[2] + (s[1] + s[0])).sqrt()
    };
    e.mem.set_u32(fp + 0x274, second_length.to_bits());
    fstp(e, record + 0x2c, quotient);
    let reach = x87_add(x87_mul(scale, m32(e, fp + 0x274)), m32(e, fp + 0x2a8));
    fstp(e, fp + 0x38, reach);
    let excess = x87_sub(fld(e, fp + 0x38), m32(e, fp + 0x570));
    fstp(e, fp + 0x38, excess);
    let error = x87_mul(fld(e, fp + 0x38), m32(e, fp + 0x5f8));
    fstp(e, record + 0xc, error);
    let record = e.mem.u32(cursor.addr());
    e.mem.set_u32(cursor.addr(), record + 0x40);
    let sum = x87_add(epsilon, m32(e, record));
    fstp(e, record, sum);
    e.mem.set_u8(record, 0xb);
}

fn atom_linear(e: &mut Engine, atom: u32, kind: u16, fp: u32, cursor: Ptr) {
    let block = fp + 0x1c0;
    let row = u32::from(e.mem.u8(atom + 2)) << 4;
    copy_vec(e, fp + PIVOT_B, block);
    if kind != 7 {
        let tau = fld(e, atom + 4);
        fstp(e, block + 0x30, tau);
        let limit = fld(e, atom + 8);
        fstp(e, block + 0x34, limit);
    }
    copy_vec(e, fp + PIVOT_A, block + 0x10);
    copy_vec(e, fp + ROWS_A + row, block + 0x20);
    let callee = match kind {
        7 => LINEAR_BILATERAL,
        8 => LINEAR_BILATERAL_USER_TAU,
        _ => LINEAR_LIMIT,
    };
    e.call(callee, &args![block, fp + SCHEMA, cursor.addr()]);
}

fn atom_linear_friction(e: &mut Engine, atom: u32, fp: u32, cursor: Ptr) {
    let enabled = e.mem.u8(atom + 2) != 0;
    if enabled && compare_status(0.0, m32(e, atom + 4)) & 0x05 == 0x01 {
        let row = u32::from(e.mem.u8(atom + 3)) << 4;
        let block = fp + 0x1c0;
        let friction = fld(e, atom + 4);
        let counter = e.mem.u32(fp + SCHEMA + 0x64);
        fstp(e, block + 0x20, friction);
        copy_vec(e, fp + PIVOT_B, block);
        copy_vec(e, fp + ROWS_A + row, block + 0x10);
        e.mem.set_u32(block + 0x24, counter);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_f100, crate::havok::packfile_agents::hkp1dbilateralconstraintbuildjacobian_group::hk1d_linear_friction_build_jacobian(e,crate::word_as(block),crate::word_as(fp + SCHEMA),crate::word_as(cursor.addr())));
    } else {
        placeholder_from_stack(e, cursor, 1);
    }
}

fn atom_linear_motor(e: &mut Engine, atom: u32, fp: u32, cursor: Ptr) {
    let counter = e.mem.u32(fp + SCHEMA + 0x64);
    let flag = (e.mem.u16(atom + 4) as i16 as i32 as u32).wrapping_add(counter);
    let value = (e.mem.u16(atom + 6) as i16 as i32 as u32).wrapping_add(counter);
    e.mem.set_u32(fp + 0x30, flag);
    let motor = e.mem.u32(atom + 0xc);
    if e.mem.u8(atom + 2) == 0 || motor == 0 {
        placeholder_from_stack(e, cursor, 1);
        return;
    }
    e.mem.set_u32(fp + 0x10, motor);
    if e.mem.u8(flag) == 0 {
        let target = fld(e, atom + 8);
        fstp(e, value, target);
    }
    let record = e.mem.u32(cursor.addr());
    let block = fp + 0x140;
    fstp(e, block + 8, 0.0);
    fstp(e, block + 0xc, 0.0);
    e.mem.set_u32(fp + 0x3c, record);
    let row = u32::from(e.mem.u8(atom + 3)) << 4;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_0260, crate::havok::mopp_compilation::hkpmotorbuildjacobian_vector::hk1d_linear_velocity_motor_begin_jacobian(e,crate::word_as(Ptr::<()>::new(fp + ROWS_A + row)),crate::word_as(Ptr::<()>::new(fp + PIVOT_B)),crate::word_as(Ptr::<()>::new(fp + SCHEMA)),crate::word_as(Ptr::<()>::new(record)),crate::word_as(Ptr::<()>::new(block))));
    let pivot_a = load_vec(e, fp + PIVOT_A);
    let remaining = x87_sub(fld(e, atom + 8), m32(e, value));
    let pivot_b = load_vec(e, fp + PIVOT_B);
    e.mem.set_u32(block + 4, fp + SCHEMA);
    let counter = e.mem.u32(fp + SCHEMA + 0x64);
    let first = e.mem.u32(counter);
    e.mem.set_u32(block + 8, first);
    let second = e.mem.u32(counter + 4);
    fstp(e, block + 0x10, remaining);
    let current = fld(e, value);
    let row = u32::from(e.mem.u8(atom + 3)) << 4;
    let products = mul(sub(pivot_b, pivot_a), load_vec(e, fp + ROWS_A + row));
    let along = products[2] + (products[1] + products[0]);
    e.mem.set_u32(block + 0xc, second);
    e.mem.set_u32(fp + 0x264, along.to_bits());
    let passed = x87_sub(current, m32(e, fp + 0x264));
    fstp(e, block + 0x14, passed);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dc_fff0,
        crate::havok::mopp_compilation::hkpmotorbuildjacobian_sdk::hk_calc_motor_data(
            e,
            crate::word_as(Ptr::<()>::new(motor)),
            crate::word_as(Ptr::<()>::new(block)),
            crate::word_as(Ptr::<()>::new(fp + 0x200))
        )
    );
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_03c0, crate::havok::mopp_compilation::hkpmotorbuildjacobian_sdk::hk1d_linear_velocity_motor_commit_jacobian(e,crate::word_as(Ptr::<()>::new(fp + 0x200)),crate::word_as(Ptr::<()>::new(fp + SCHEMA)),crate::word_as(Ptr::<()>::new(record)),crate::word_as(Ptr::<()>::new(cursor.addr()))));
    let now = fld(e, value);
    let target = fld(e, atom + 8);
    let status = compare_status(target, now);
    if parity_even(status, 0x44) || e.mem.u8(flag) == 0 {
        let target = fld(e, atom + 8);
        fstp(e, value, target);
        e.mem.set_u8(flag, 1);
    }
}

fn atom_moving_surface(e: &mut Engine, atom: u32, fp: u32, cursor: Ptr) {
    copy_vec(e, atom + 0x20, fp + 0xe0);
    let copy = fp + 0x800;
    copy_schema(e, fp, copy);
    let node = e.mem.u32(atom + 0x14);
    let position = e.mem.u32(cursor.addr());
    e.mem.set_u32(cursor.addr(), position.wrapping_sub(0x10));
    let skip = u32::from(e.mem.u16(node + 6));
    let flag = e.mem.u8(node + 0xa);
    let value = (skip << 5).wrapping_add(node).wrapping_add(0x30);
    typed_call!(FAMILY,0x00d6_ea30,crate::havok::collision_builders::hkpbuildjacobianfromatoms_spatial::both_header_records_hold_the_ids_the_value_and_the_flag(e,Ptr::new(fp+SCHEMA),cursor,f32::from_bits(value),flag));
    let second_body = e.mem.u32(fp + SCHEMA + 0x6c) == 0;
    e.mem.set_u8(fp + 0x5b, u8::from(second_body));
    let body_copy = fp + 0x3b0;
    let velocity = if second_body {
        let body = e.mem.u32(fp + SCHEMA + 0x34);
        typed_call!(
            FAMILY,
            0x00d7_2030,
            crate::havok::constraint_context::initialize_step_2(
                e,
                Ptr::new(body_copy),
                Ptr::new(body)
            )
        );
        let mask = load_bits(e, SIGN_MASK_XYZ);
        let velocity = load_vec(e, fp + 0xe0);
        let flipped: Vec4 =
            std::array::from_fn(|lane| f32::from_bits(velocity[lane].to_bits() ^ mask[lane]));
        e.mem.set_u32(fp + SCHEMA + 0x34, body_copy);
        store_vec(e, fp + 0xe0, flipped);
        flipped
    } else {
        let body = e.mem.u32(fp + SCHEMA + 0x30);
        typed_call!(
            FAMILY,
            0x00d7_2030,
            crate::havok::constraint_context::initialize_step_2(
                e,
                Ptr::new(body_copy),
                Ptr::new(body)
            )
        );
        let velocity = load_vec(e, fp + 0xe0);
        e.mem.set_u32(fp + SCHEMA + 0x30, body_copy);
        velocity
    };
    copy_vec(e, node + 0x40, fp + 0x350);
    let normal = load_vec(e, fp + 0x350);
    let flag_word = u32::from(second_body);
    let along = sum3(mul(normal, velocity));
    e.mem.set_u32(fp + 0x38, flag_word);
    let rest = sub(velocity, mul([along; 4], normal));
    let pushed = negate(e, rest);
    store_vec(e, fp + 0xf0, pushed);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_edd0, crate::havok::packfile_agents::hkp1dbilateralconstraintbuildjacobian_state::hk_add_velocity_build_jacobian(e,crate::word_as(fp + 0xf0),crate::word_as(flag_word),crate::word_as(cursor.addr())));
    let moved = add_lanes(load_vec(e, fp + 0xf0), load_vec(e, body_copy + 0x10));
    e.mem.set_u8(fp + 0x258, 0);
    let contact_flag = e.mem.u32(fp + 0x258);
    store_vec(e, body_copy + 0x10, moved);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_2190, crate::havok::simple_contacts::hkpsimplecontactconstraintinfo_link::hk_simple_contact_constraint_data_build_jacobian(e,crate::word_as(Ptr::<()>::new(node)),crate::word_as(Ptr::<()>::new(copy)),crate::word_as(contact_flag.to_le_bytes()[0]),crate::word_as(Ptr::<()>::new(cursor.addr()))));
    let flag_word = e.mem.u32(fp + 0x38);
    let opposite = negate(e, load_vec(e, fp + 0xf0));
    store_vec(e, fp + 0xf0, opposite);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_edd0, crate::havok::packfile_agents::hkp1dbilateralconstraintbuildjacobian_state::hk_add_velocity_build_jacobian(e,crate::word_as(fp + 0xf0),crate::word_as(flag_word),crate::word_as(cursor.addr())));
}

fn atom_ragdoll_motor(e: &mut Engine, atom: u32, fp: u32, cursor: Ptr) {
    let counter = e.mem.u32(fp + SCHEMA + 0x64);
    let flags = (e.mem.u16(atom + 4) as i16 as i32 as u32).wrapping_add(counter);
    let values = (e.mem.u16(atom + 6) as i16 as i32 as u32).wrapping_add(counter);
    e.mem.set_u32(fp + 0x34, values);
    if e.mem.u8(atom + 2) == 0 {
        placeholder_from_stack(e, cursor, 3);
        return;
    }
    let matrix = e.mem.u32(fp + SCHEMA + 0x3c);
    typed_call!(
        FAMILY,
        0x00cd_5530,
        crate::havok::operations::hk_matrix3_set_mul_mat3_mat3(
            e,
            Ptr::new(fp + 0x1c0),
            Ptr::new(matrix),
            Ptr::new(atom + 0x10)
        )
    );
    fstp(e, fp + 0x148, 0.0);
    fstp(e, fp + 0x14c, 0.0);
    e.mem.set_u32(fp + 0x144, fp + SCHEMA);
    for (index, (axis, other)) in [(0u32, 1u32), (1, 0), (2, 0)].into_iter().enumerate() {
        e.mem.set_u32(
            fp + 0x100 + 4 * u32::try_from(index).expect("index fits in a game word"),
            axis,
        );
        e.mem.set_u32(
            fp + 0x110 + 4 * u32::try_from(index).expect("index fits in a game word"),
            other,
        );
    }
    e.mem.set_u32(fp + 0x3c, 0);
    e.mem.set_u32(fp + 0x5c, flags);
    e.mem.set_u32(fp + 0x30, atom + 0x40);
    e.mem.set_u32(fp + 0x2c, 0);
    loop {
        let motor = e.mem.u32(e.mem.u32(fp + 0x30));
        e.mem.set_u32(fp + 0x38, motor);
        if motor == 0 {
            placeholder_loaded(e, cursor);
        } else {
            ragdoll_motor_axis(e, fp, cursor, motor);
        }
        let flag = e.mem.u32(fp + 0x5c).wrapping_add(1);
        e.mem.set_u32(fp + 0x5c, flag);
        let next = e.mem.u32(fp + 0x30).wrapping_add(4);
        e.mem.set_u32(fp + 0x30, next);
        let slot = e.mem.u32(fp + 0x2c).wrapping_add(4);
        e.mem.set_u32(fp + 0x2c, slot);
        let pair = e.mem.u32(fp + 0x3c).wrapping_add(8);
        e.mem.set_u32(fp + 0x3c, pair);
        if (pair as i32) >= 0x18 {
            break;
        }
    }
}

fn atom_surface_viscosity(e: &mut Engine, atom: u32, fp: u32, cursor: Ptr) {
    let position = e.mem.u32(cursor.addr());
    e.mem.set_u32(cursor.addr(), position.wrapping_sub(0x10));
    let copy = fp + 0x780;
    copy_schema(e, fp, copy);
    let id = u32::from(e.mem.u16(atom + 0x12));
    let node = modifier_target(e, atom);
    typed_call!(
        FAMILY,
        0x00d7_2090,
        crate::havok::lifecycle::hk_simple_contact_constraint_data_add_a_little_surface_viscosity(
            e,
            Ptr::new(node + 0x10)
        )
    );
    let next = e.mem.u32(atom + 0x14);
    child_jacobian(e, next, id, copy, fp + 0x248, 1, cursor);
}

fn body_matrix(e: &Engine, pointer_slot: u32) -> [Vec4; 3] {
    let base = e.mem.u32(pointer_slot);
    [
        load_vec(e, base),
        load_vec(e, base + 0x10),
        load_vec(e, base + 0x20),
    ]
}

fn body_point(e: &Engine, point: Vec4, pointer_slot: u32) -> Vec4 {
    let [row0, row1, row2] = body_matrix(e, pointer_slot);
    let row3 = load_vec(e, e.mem.u32(pointer_slot) + 0x30);
    add_lanes(
        add_lanes(mul(splat(point, 1), row1), mul(splat(point, 0), row0)),
        add_lanes(mul(splat(point, 2), row2), row3),
    )
}

fn placeholder_loaded(e: &mut Engine, cursor: Ptr) {
    let record = e.mem.u32(cursor.addr());
    let first = fld(e, record);
    e.mem.set_u8(record + 4, 1);
    let sum = x87_add(first, m64(e, EPSILON));
    fstp(e, record, sum);
    e.mem.set_u8(record, 3);
    e.mem.set_u32(cursor.addr(), record + 0x10);
}

fn transform_rows(e: &mut Engine, matrix: [Vec4; 3], source: u32, rows: u32) {
    for row in 0..4u32 {
        let turned = rotate_rows(load_vec(e, source + 0x10 * row), matrix);
        store_vec(e, rows + 0x10 * row, turned);
    }
}

const ANGLE_OFFSET_TABLE: u32 = 0x010d_33d8;

const ANGLE_SCALE_TABLE: u32 = 0x010d_33e0;

const AXIS_OFFSET_TABLE: u32 = 0x010d_33c0;

const AXIS_SIGN_TABLE: u32 = 0x010d_33e4;

const AXIS_TABLE: u32 = 0x0126_8370;

const HALF: u32 = 0x0101_1588;

const LINEAR_BILATERAL: u32 = 0x00dc_f280;

const LINEAR_BILATERAL_USER_TAU: u32 = 0x00dc_f880;

const LINEAR_LIMIT: u32 = 0x00dc_fa30;

const MINUS_ONE: u32 = 0x0101_a6b0;

const MINUS_ONE_FLOAT: u32 = 0x0101_2054;

const NEXT_AXIS_TABLE: u32 = 0x010d_33c1;

const PIVOT_A: u32 = 0x1b0;

const PIVOT_B: u32 = 0x2e0;

const ROWS_A: u32 = 0x180;

const ROWS_B: u32 = 0x2b0;

const SCHEMA: u32 = 0x60;

const SIGN_MASK_XYZ: u32 = 0x010c_4c00;

const SMALL_FLOAT: u32 = 0x0104_da4c;

const THIRD_AXIS_TABLE: u32 = 0x010d_33c2;

const TINY: u32 = 0x010d_33d0;

pub(super) fn angular_pair(e: &mut Engine, info: u32, vector: u32, record: u32) -> f32 {
    let body_a = e.mem.u32(info + 0x30);
    let body_b = e.mem.u32(info + 0x34);
    let v = load_vec(e, vector);
    let negated = negate(e, v);
    let rows_a = body_rows(e, body_a);
    let rows_b = body_rows(e, body_b);
    let angular_a = rotate_rows(v, rows_a);
    store_vec(e, record, angular_a);
    let angular_b = rotate_rows(negated, rows_b);
    store_vec(e, record + 0x10, angular_b);
    let terms = add_lanes(
        mul(mul(angular_a, angular_a), load_vec(e, body_a + 0x30)),
        mul(mul(angular_b, angular_b), load_vec(e, body_b + 0x30)),
    );
    sum3(terms)
}

fn atan2_of(e: &mut Engine, first: f32, second: f32) -> f64 {
    let words = [
        x87_quiet_bits(first.to_bits()),
        x87_quiet_bits(second.to_bits()),
    ];
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_ff80, crate::havok::matrix_and_memory_ops::hkmathtypes_computation::hk_math_atan2f_approximation(e,crate::word_as(words[0]),crate::word_as(words[1])); registers words[0], words[1])
        .f64()
}

fn body_rows(e: &Engine, body: u32) -> [Vec4; 3] {
    [
        load_vec(e, body + 0x50),
        load_vec(e, body + 0x60),
        load_vec(e, body + 0x70),
    ]
}

fn child_jacobian(
    e: &mut Engine,
    next: u32,
    id: u32,
    copy: u32,
    flag_at: u32,
    flag: u8,
    cursor: Ptr,
) {
    if e.mem.u16(next) == 0x16 {
        e.mem.set_u8(flag_at, flag);
        let word = e.mem.u32(flag_at);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_2190, crate::havok::simple_contacts::hkpsimplecontactconstraintinfo_link::hk_simple_contact_constraint_data_build_jacobian(e,crate::word_as(Ptr::<()>::new(next)),crate::word_as(Ptr::<()>::new(copy)),crate::word_as(word.to_le_bytes()[0]),crate::word_as(Ptr::<()>::new(cursor.addr()))));
    } else {
        typed_call!(FAMILY,0x00d6_f460, crate::havok::collision_builders::hkpbuildjacobianfromatoms_link::hk_solver_build_jacobian_from_atoms_not_contact(e, Ptr::new(next), id, Ptr::new(copy), Ptr::new(cursor.addr())));
    }
}

fn compare_status(a: f64, b: f64) -> u8 {
    if a.is_nan() || b.is_nan() {
        0x45
    } else if a < b {
        0x01
    } else if a == b {
        0x40
    } else {
        0
    }
}

fn copy_schema(e: &mut Engine, fp: u32, to: u32) {
    for word in 0..0x20 {
        let value = e.mem.u32(fp + SCHEMA + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}

fn epsilon_on_stack(e: &Engine) -> f64 {
    x87_load64(e.mem.u64(EPSILON))
}

pub(in crate::havok) fn fld(e: &Engine, address: u32) -> f64 {
    x87_load32(e.mem.u32(address))
}

pub(in crate::havok) fn fstp(e: &mut Engine, address: u32, value: f64) {
    e.mem.set_u32(address, x87_store32(value));
}

fn length_direction(e: &mut Engine, difference: Vec4, fallback: Vec4, squared_at: u32) -> Vec4 {
    let squares = mul(difference, difference);
    let squared = squares[2] + (squares[1] + squares[0]);
    e.mem.set_u32(squared_at, squared.to_bits());
    let small = fld(e, SMALL_FLOAT);
    if parity_even(compare_status(small, m32(e, squared_at)), 0x05) {
        fallback
    } else {
        mul([inverse_length(e, squared); 4], difference)
    }
}

fn lower_target(e: &mut Engine, atom: u32, fp: u32, entry: u32, target: u32) {
    let value = fld(e, entry);
    fstp(e, fp + 0x2c, value);
    let product = x87_mul(fld(e, atom + 0x24), m32(e, fp + SCHEMA + 4));
    let product = x87_mul(product, m32(e, fp + SCHEMA));
    let quotient = x87_div(product, m32(e, atom + 0x20));
    fstp(e, fp + 0x34, quotient);
    let lowered = x87_add(fld(e, fp + 0x34), m32(e, fp + 0x2c));
    if compare_status(fld(e, target), lowered) & 0x41 == 0 {
        fstp(e, target, lowered);
    }
}

fn m32(e: &Engine, address: u32) -> f64 {
    x87_m32(e.mem.u32(address))
}

pub(in crate::havok) fn m64(e: &Engine, address: u32) -> f64 {
    f64::from_bits(e.mem.u64(address))
}

fn modifier_target(e: &Engine, atom: u32) -> u32 {
    let mut node = atom;
    loop {
        node = e.mem.u32(node + 0x14);
        if e.mem.u16(node) < 0x17 {
            return node;
        }
    }
}

fn motor_begin(
    e: &mut Engine,
    fp: u32,
    cursor: Ptr,
    axis_at: u32,
    sum_at: u32,
    scratch: u32,
) -> u32 {
    let record = e.mem.u32(cursor.addr());
    let sum = angular_pair(e, fp + SCHEMA, axis_at, record);
    e.mem.set_u32(sum_at, sum.to_bits());
    let mass = through_float(x87_add(x87_load32(sum.to_bits()), m64(e, EPSILON)));
    fstp(e, scratch, mass);
    let inverse = through_float(x87_div(1.0, mass));
    fstp(e, scratch, inverse);
    fstp(e, record + 0xc, inverse);
    fstp(e, fp + 0x140, inverse);
    record
}

fn motor_commit_record(e: &mut Engine, fp: u32, cursor: Ptr, tau_first: bool) {
    let second = e.mem.u32(cursor.addr());
    let sum = x87_add(fld(e, second), m64(e, EPSILON));
    fstp(e, second, sum);
    e.mem.set_u8(second, 0xf);
    let first = if tau_first {
        let tau = fld(e, fp + SCHEMA + 4);
        e.mem.set_u32(cursor.addr(), second + 0x40);
        x87_mul(tau, m32(e, fp + 0x208))
    } else {
        let out = fld(e, fp + 0x208);
        e.mem.set_u32(cursor.addr(), second + 0x40);
        x87_mul(out, m32(e, fp + SCHEMA + 4))
    };
    fstp(e, second + 0x20, first);
    let product = x87_mul(fld(e, fp + 0x20c), m32(e, fp + SCHEMA + 4));
    fstp(e, second + 0x24, product);
    for (to, from) in [(0x28, 0x204), (0x2c, 0x210), (0x30, 0x214)] {
        let value = fld(e, fp + from);
        fstp(e, second + to, value);
    }
}

pub(super) fn negate(e: &Engine, v: Vec4) -> Vec4 {
    let mask = load_bits(e, SIGN_MASK);
    std::array::from_fn(|lane| f32::from_bits(v[lane].to_bits() ^ mask[lane]))
}

fn parity_even(status: u8, mask: u8) -> bool {
    (status & mask).count_ones() % 2 == 0
}

fn placeholder_from_stack(e: &mut Engine, cursor: Ptr, marker: u8) {
    let record = e.mem.u32(cursor.addr());
    let sum = x87_add(epsilon_on_stack(e), m32(e, record));
    e.mem.set_u8(record + 4, marker);
    fstp(e, record, sum);
    e.mem.set_u8(record, 3);
    e.mem.set_u32(cursor.addr(), record + 0x10);
}

fn ragdoll_motor_axis(e: &mut Engine, fp: u32, cursor: Ptr, motor: u32) {
    let slot = e.mem.u32(fp + 0x2c);
    let other = e.mem.u32(fp + 0x110 + slot) << 4;
    let axis = e.mem.u32(fp + 0x100 + slot) << 4;
    let row_a = load_vec(e, fp + ROWS_A + axis);
    let sum = add_lanes(load_vec(e, fp + ROWS_B + axis), row_a);
    e.mem.set_u32(fp + 0x40, axis);
    let other_a = fp + ROWS_A + other;
    e.mem.set_u32(fp + 0x10, other_a);
    let normal = ragdoll_axis(e, sum, row_a, fp + 0x280, fp + 0x27c);
    let b = load_vec(e, other_a);
    let tangent = cross(normal, b);
    let binormal = cross(tangent, normal);
    let w = load_vec(e, fp + ROWS_B + other);
    let along = sum3(mul(w, tangent));
    let across = sum3(mul(w, binormal));
    e.mem.set_u32(fp + 0x244, across.to_bits());
    e.mem.set_u32(fp + 0x29c, along.to_bits());
    let first_angle = atan2_of(e, along, across);
    fstp(e, fp + 0x25c, first_angle);
    let axis = e.mem.u32(fp + 0x40);
    let row_a = load_vec(e, fp + ROWS_A + axis);
    let sum = add_lanes(load_vec(e, fp + 0x1c0 + axis), row_a);
    let normal = ragdoll_axis(e, sum, row_a, fp + 0x284, fp + 0x40);
    let product_other = fp + 0x1c0 + other;
    let b = load_vec(e, e.mem.u32(fp + 0x10));
    store_vec(e, fp + 0x380, normal);
    let tangent = cross(normal, b);
    let binormal = cross(tangent, normal);
    let w = load_vec(e, product_other);
    let along = sum3(mul(w, tangent));
    let across = sum3(mul(w, binormal));
    e.mem.set_u32(fp + 0x254, across.to_bits());
    e.mem.set_u32(fp + 0x2a0, along.to_bits());
    let second_angle = atan2_of(e, along, across);
    fstp(e, fp + 0x17c, second_angle);
    let flag = e.mem.u32(fp + 0x5c);
    let first = fld(e, fp + 0x25c);
    if e.mem.u8(flag) == 0 {
        let value_at = e.mem.u32(fp + 0x34).wrapping_add(e.mem.u32(fp + 0x2c));
        fstp(e, value_at, first);
        e.mem.set_u8(flag, 1);
    }
    let record = motor_begin(e, fp, cursor, fp + 0x380, fp + 0x28c, fp + 0x40);
    let pair = e.mem.u32(fp + 0x3c);
    let counter = e.mem.u32(fp + SCHEMA + 0x64);
    let second = fld(e, fp + 0x17c);
    let bound = e.mem.u32(pair.wrapping_add(counter));
    e.mem.set_u32(fp + 0x148, bound);
    let bound = e.mem.u32(pair.wrapping_add(counter).wrapping_add(4));
    let value_at = e.mem.u32(fp + 0x2c).wrapping_add(e.mem.u32(fp + 0x34));
    e.mem.set_u32(fp + 0x14c, bound);
    fstp(e, fp + 0x150, x87_sub(second, m32(e, value_at)));
    fstp(e, fp + 0x154, x87_sub(m32(e, value_at), first));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dc_fff0,
        crate::havok::mopp_compilation::hkpmotorbuildjacobian_sdk::hk_calc_motor_data(
            e,
            crate::word_as(Ptr::<()>::new(motor)),
            crate::word_as(Ptr::<()>::new(fp + 0x140)),
            crate::word_as(Ptr::<()>::new(fp + 0x200))
        )
    );
    let weight = x87_mul(fld(e, fp + 0x200), m32(e, fp + SCHEMA + 8));
    let value_at = e.mem.u32(fp + 0x2c).wrapping_add(e.mem.u32(fp + 0x34));
    fstp(e, record + 0x1c, weight);
    motor_commit_record(e, fp, cursor, false);
    let now = fld(e, value_at);
    let second = fld(e, fp + 0x17c);
    if parity_even(compare_status(second, now), 0x44) {
        fstp(e, value_at, second);
    }
}

pub(super) fn rotate_rows(c: Vec4, rows: [Vec4; 3]) -> Vec4 {
    add_lanes(
        add_lanes(mul(splat(c, 0), rows[0]), mul(splat(c, 1), rows[1])),
        mul(splat(c, 2), rows[2]),
    )
}

fn through_float(value: f64) -> f64 {
    x87_load32(x87_store32(value))
}

fn twist_limit(e: &mut Engine, fp: u32, slot: u32, value: f64) {
    let counter = e.mem.u32(fp + SCHEMA + 0x64);
    let slot_at = counter.wrapping_add(slot);
    let limit = fld(e, slot_at);
    fstp(e, fp + 0x2c, limit);
    let negated = -fld(e, counter + 4);
    fstp(e, fp + 0x10, negated);
    let a = fld(e, fp + 0x2c);
    fstp(e, fp + 0x34, x87_sub(value, a));
    let c = fld(e, fp + 0x10);
    let x = fld(e, fp + 0x34);
    fstp(e, fp + 0x3c, x87_sub(c, x));
    let half = x87_load64(e.mem.u64(HALF));
    let half_m = x87_mul(fld(e, fp + SCHEMA + 0xc), half);
    fstp(e, fp + 0x30, half_m);
    fstp(e, fp + 0x10, x87_mul(a, m64(e, LIMIT_SCALE)));
    let scaled = fld(e, fp + 0x10);
    let half_m = fld(e, fp + 0x30);
    if parity_even(compare_status(half_m, scaled), 0x05) {
        fstp(e, fp + 0x30, half_m);
    } else {
        fstp(e, fp + 0x30, scaled);
    }
    let bound = fld(e, fp + 0x30);
    fstp(e, fp + 0x2c, x87_sub(a, bound));
    fstp(e, fp + 0x34, x87_add(x, bound));
    let y = fld(e, fp + 0x3c);
    let blend = x87_mul(half, x87_add(half_m, x87_add(bound, bound)));
    fstp(e, fp + 0x10, blend);
    let blend = fld(e, fp + 0x10);
    if !parity_even(compare_status(blend, -y), 0x05) && parity_even(compare_status(0.0, c), 0x44) {
        let low = x87_sub(fld(e, fp + 0x2c), y);
        fstp(e, fp + 0x2c, low);
        let high = x87_add(y, m32(e, fp + 0x34));
        fstp(e, fp + 0x34, high);
    }
    let small = fld(e, SMALL_FLOAT);
    if compare_status(small, m32(e, fp + 0x2c)) & 0x05 != 0x01 {
        fstp(e, fp + 0x2c, small);
    }
    let low = fld(e, fp + 0x2c);
    fstp(e, slot_at, low);
    let high = fld(e, fp + 0x34);
    fstp(e, fp + 0x138, high);
}

fn wrap_turns(e: &mut Engine, angle_at: u32, limit: f64) -> f64 {
    let pi = x87_load64(e.mem.u64(PI));
    let two_pi = x87_load64(e.mem.u64(TWO_PI));
    let mut angle = fld(e, angle_at);
    if compare_status(pi, x87_sub(limit, angle)) & 0x05 == 0x01 {
        loop {
            fstp(e, angle_at, x87_add(angle, two_pi));
            angle = fld(e, angle_at);
            if compare_status(x87_sub(limit, angle), pi) != 0 {
                break;
            }
        }
    }
    while compare_status(x87_sub(angle, limit), pi) & 0x41 == 0 {
        fstp(e, angle_at, x87_sub(angle, two_pi));
        angle = fld(e, angle_at);
    }
    angle
}

const LIMIT_SCALE: u32 = 0x0103_c7c8;

const PI: u32 = 0x0101_ff40;

const TWO_PI: u32 = 0x0101_ff48;

fn ragdoll_axis(
    e: &mut Engine,
    sum: Vec4,
    fallback: Vec4,
    length_at: u32,
    inverse_at: u32,
) -> Vec4 {
    let length = sum3(mul(sum, sum)).sqrt();
    e.mem.set_u32(length_at, length.to_bits());
    let loaded = x87_load32(length.to_bits());
    if compare_status(loaded, m64(e, TINY)) & 0x41 == 0 {
        let inverse = x87_store32(x87_div(1.0, loaded));
        e.mem.set_u32(inverse_at, inverse);
        mul([f32::from_bits(inverse); 4], sum)
    } else {
        fallback
    }
}

const SIGN_MASK: u32 = 0x010c_44d0;

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}

fn splat(v: Vec4, lane: u8) -> Vec4 {
    shufps(v, v, 0x55 * lane)
}

// Typed from 00d6ced0
pub fn the_atom_supplies_the_limit_and_the_scale_of_three_records(
    e: &mut Engine,
    atom: Ptr,
    info: Ptr,
    a: Ptr,
    b: Ptr,
    cursor: Ptr,
) {
    let limit = x87_quiet(e.mem.f32(atom.addr() + 4));
    let kind = u32::from(e.mem.u8(atom.addr() + 3));
    let scale = x87_quiet(e.mem.f32(ATOM_SCALE_TABLE + kind * 4));
    let (a, b) = (
        Ptr::<()>::new(a.addr() + 0x30),
        Ptr::<()>::new(b.addr() + 0x30),
    );
    typed_call!(FAMILY,0x00d6_c630,crate::havok::collision_builders::hkpbuildjacobianfromatoms_sweep::limit_records_add_the_rotation_error_and_tag_the_limit(e,info,a,b,cursor,limit,scale));
}

// Typed from 00d6f460
pub fn hk_solver_build_jacobian_from_atoms_not_contact(
    e: &mut Engine,
    atoms: Ptr,
    size: u32,
    info: Ptr,
    cursor: Ptr,
) {
    // The 0x80-byte schema copy and the two bodies' 0x40-byte rotation blocks live in one frame
    // at the exe's own offsets (schema `+0x60`, body from `info.word[0xf]` at `+0x180`, body from
    // `info.word[0xe]` at `+0x2b0`), so the records' pointer arithmetic lands where the exe's
    // does.
    let end = atoms.addr().wrapping_add(size);
    let mut atom = atoms.addr();
    e.with_stack(0x880, |e, frame| {
        let schema = frame.addr() + 0x60;
        let rows_a = frame.addr() + 0x180;
        let rows_b = frame.addr() + 0x2b0;
        for word in 0..0x20 {
            let value = e.mem.u32(info.addr() + 4 * word);
            e.mem.set_u32(schema + 4 * word, value);
        }
        let body_b = e.mem.u32(schema + 0x38);
        for word in 0..0x10 {
            let value = e.mem.u32(body_b + 4 * word);
            e.mem.set_u32(rows_b + 4 * word, value);
        }
        let body_a = e.mem.u32(schema + 0x3c);
        for word in 0..0x10 {
            let value = e.mem.u32(body_a + 4 * word);
            e.mem.set_u32(rows_a + 4 * word, value);
        }

        // The opening record: three counters' current values, `FLT_EPSILON` added to the first
        // float, the tag 1 and the flag 8.
        let record = e.mem.u32(cursor.addr());
        e.mem.set_u32(record + 8, e.mem.u32(schema + 0x64));
        e.mem.set_u16(
            record + 4,
            u16::from_le_bytes(
                (e.mem.u32(schema + 0x6c)).to_le_bytes()[..2]
                    .try_into()
                    .unwrap(),
            ),
        );
        e.mem.set_u16(
            record + 6,
            u16::from_le_bytes(
                (e.mem.u32(schema + 0x70)).to_le_bytes()[..2]
                    .try_into()
                    .unwrap(),
            ),
        );
        add_epsilon(e, record);
        e.mem.set_u8(record, 1);
        e.mem.set_u32(record + 0xc, e.mem.u32(schema + 0x60));
        e.mem.set_u8(record + 1, 8);
        e.mem.set_u32(cursor.addr(), record + 0x10);

        if end <= atom {
            return;
        }
        loop {
            let mut kind = e.mem.u16(atom);
            // Type 0 realigns the atom pointer up to the next 16 bytes and re-reads.
            while kind == 0 {
                atom = (atom + 0xf) & !0xf;
                kind = e.mem.u16(atom);
            }
            if kind <= 0x1c {
                dispatch_atom(e, &mut atom, kind, schema, rows_a, rows_b, cursor);
            }
            // Types 0x15, 0x16 and anything above 0x1c are no-ops that do not advance the atom
            // pointer (the exe loops on them; a well-formed stream never contains them).
            if end <= atom {
                return;
            }
        }
    });
}

use crate::havok::maths::sum3;

fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}

pub(in crate::havok) fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_u32(addr + 4 * u32::try_from(lane).expect("four lanes"), value);
    }
}

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}

fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
