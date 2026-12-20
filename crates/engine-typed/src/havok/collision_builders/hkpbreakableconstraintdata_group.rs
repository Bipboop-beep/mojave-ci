use crate::havok::box_contacts::hkpballgun_geometry::load_vec;
use crate::havok::box_contacts::hkpballgun_geometry::store_vec;
use crate::havok::bv_tree_agent3::zip_with;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const WRAPPED: u32 = 0x18;

const RUNTIME_COUNT: u32 = 0x1e;

const RUNTIME_OFFSET: u32 = 0x1c;

const THRESHOLD: u32 = 0x20;

const CONTACT_ATOM_TYPE: u16 = 0x16;

const REMOVE_WHEN_BROKEN: u32 = 0x24;

const REVERT_VELOCITY: u32 = 0x25;

fn blend_row(e: &mut Engine, row: u32, saved: Vec4, factor: f32) {
    let ones = load_vec(e, ONES_VECTOR);
    let remaining = zip_with(ones, [factor; 4], |x, y| x - y);
    let kept = zip_with(saved, remaining, |x, y| x * y);
    let current = zip_with(load_vec(e, row), [factor; 4], |x, y| x * y);
    store_vec(e, row, zip_with(kept, current, |x, y| x + y));
}

const ONES_VECTOR: u32 = 0x010e_c7f0;

type Vec4 = [f32; 4];

const ZERO_F32: u32 = 0x0101_1d78;

// Typed from 00d4e0f0
pub fn hkp_breakable_constraint_data_build_jacobian(
    e: &mut Engine,
    this: Ptr,
    params: Ptr,
    third: u32,
) {
    let data = this.addr();
    let params_address = params.addr();
    let flag = u32::from(e.mem.u16(data + RUNTIME_OFFSET)) + e.mem.u32(params_address + 0x64);
    if e.mem.u8(flag) != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00d4_de30,
            crate::dispatch::forward::hkpbreakableconstraintdata_forward_build_atoms(
                e,
                params.addr(),
                third
            )
        );
        if e.mem.u8(data + REMOVE_WHEN_BROKEN) != 0 {
            let instance = e.mem.u32(params_address + 0x60);
            let world = e.mem.u32(e.mem.u32(instance + 0x14) + 8);
            e.with_stack(4, |e, result| {
                e.mem.set_u32(result.addr(), third);
                typed_call!(
                    FAMILY,
                    0x00c9_7e80,
                    crate::havok::hkpworld_g::remove_constraint(
                        e,
                        Ptr::new(world),
                        result,
                        instance
                    )
                );
            });
        }
        return;
    }
    let body_a = e.mem.u32(params_address + 0x30);
    let body_b = e.mem.u32(params_address + 0x34);
    let snapshot = [
        (0x04, body_a, 0x10),
        (0x08, body_a, 0x14),
        (0x0c, body_a, 0x18),
        (0x10, body_b, 0x10),
        (0x14, body_b, 0x14),
        (0x18, body_b, 0x18),
        (0x1c, body_a, 0x20),
        (0x20, body_a, 0x24),
        (0x24, body_a, 0x28),
        (0x28, body_b, 0x20),
        (0x2c, body_b, 0x24),
        (0x30, body_b, 0x28),
    ];
    for (to, body, from) in snapshot {
        let word = x87_quiet_bits(e.mem.u32(body + from));
        e.mem.set_u32(flag + to, word);
    }
    let wrapped = e.mem.u32(data + WRAPPED);
    e.with_stack(0x18, |e, info| {
        e.vcall(wrapped, 0x3c, &args![info]);
        let atoms = e.mem.u32(info.addr() + 0x10);
        let size = e.mem.u32(info.addr() + 0x14);
        if e.mem.u16(atoms) == CONTACT_ATOM_TYPE {
            let marked = (params_address & 0xffff_ff00) | 1;
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_2190, crate::havok::simple_contacts::hkpsimplecontactconstraintinfo_link::hk_simple_contact_constraint_data_build_jacobian(e,crate::word_as(Ptr::<()>::new(atoms)),crate::word_as(params),crate::word_as(marked.to_le_bytes()[0]),crate::word_as(Ptr::<()>::new(third))));
        } else {
            typed_call!(FAMILY,0x00d6_f460, crate::havok::collision_builders::hkpbuildjacobianfromatoms_link::hk_solver_build_jacobian_from_atoms_not_contact(e, Ptr::new(atoms), size, params, Ptr::new(third)));
        }
    });
}

// Typed from 00d4e1e0
pub fn hkp_breakable_constraint_data_build_jacobian_callback(
    e: &mut Engine,
    this: Ptr,
    params: Ptr,
) {
    let data = this.addr();
    let params_address = params.addr();
    let results = e.mem.u32(params_address + 0x64);
    let flag = u32::from(e.mem.u16(data + RUNTIME_OFFSET)) + results;
    let count = u32::from(e.mem.u16(data + RUNTIME_COUNT));
    if e.mem.u8(flag) == 0 {
        let mut sum_bits = 0u32;
        for index in 0..count {
            let value = x87_load32(e.mem.u32(results + 8 * index));
            sum_bits = x87_store32(x87_add(x87_mul(value, value), x87_m32(sum_bits)));
        }
        let threshold = x87_load32(e.mem.u32(data + THRESHOLD));
        let sum = x87_load32(sum_bits);
        if x87_mul(threshold, threshold) < sum {
            let magnitude_bits = x87_quiet_bits(x87_store32(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_6040,
                crate::crt::math::ci_sqrt(e, sum)
            )));
            let magnitude = f32::from_bits(magnitude_bits);
            let instance = e.mem.u32(params_address + 0x60);
            typed_call!(
                FAMILY,
                0x00d4_e020,
                crate::havok::collision_agents::hkpbreakableconstraintdata_update_instance_broken(
                    e,
                    this,
                    Ptr::new(instance),
                    1u8,
                    magnitude
                )
            );
            if e.mem.u8(data + REVERT_VELOCITY) != 0 {
                let reciprocal_bits = x87_store32(x87_div(1.0, x87_load32(magnitude_bits)));
                let factor_bits = x87_store32(x87_mul(
                    x87_load32(reciprocal_bits),
                    x87_m32(e.mem.u32(data + THRESHOLD)),
                ));
                let factor = f32::from_bits(factor_bits);
                let zero: f32 = e.global(ZERO_F32);
                let body_a = e.mem.u32(params_address + 0x30);
                let body_b = e.mem.u32(params_address + 0x34);
                let saved = |e: &Engine, from: u32| -> Vec4 {
                    [
                        e.mem.f32(flag + from),
                        e.mem.f32(flag + from + 4),
                        e.mem.f32(flag + from + 8),
                        zero,
                    ]
                };
                let a_first = saved(e, 0x04);
                let b_first = saved(e, 0x10);
                let a_second = saved(e, 0x1c);
                let b_second = saved(e, 0x28);
                blend_row(e, body_a + 0x10, a_first, factor);
                blend_row(e, body_b + 0x10, b_first, factor);
                blend_row(e, body_a + 0x20, a_second, factor);
                blend_row(e, body_b + 0x20, b_second, factor);
            }
        }
    }
    for index in 0..count {
        e.mem.set_u32(results + 8 * index, 0);
    }
}
