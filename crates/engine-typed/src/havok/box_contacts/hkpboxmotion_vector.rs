use super::hkpballgun_geometry::load_vec;
use super::hkpballgun_geometry::store_vec;
use super::hkpboxmotion_contact::rotation;
use crate::havok::bv_tree_agent3::zip_with;
use crate::havok::contacts::shufps;
use engine_core::prelude::*;
type Vec4 = [f32; 4];

fn reciprocal(x: f32) -> f32 {
    f32::from_bits(x87_store32(x87_div(1.0f64, x87_load32(x.to_bits()))))
}

const ROTATION: u32 = 0x10;

const INVERSE_INERTIA: u32 = 0xc0;

const LOCAL_CLAMP: u32 = 0x0104_da4c;

fn write_diagonal(e: &mut Engine, out: u32, lanes: [f32; 3]) {
    for row in 0..3 {
        store_vec(e, out + 0x10 * row, [0.0; 4]);
    }
    e.mem.set_f32(out, reciprocal(lanes[0]));
    e.mem.set_f32(out + 0x14, reciprocal(lanes[1]));
    e.mem.set_u32(
        out + 0x28,
        x87_store32(x87_div(1.0f64, x87_m32(lanes[2].to_bits()))),
    );
}

fn maxps(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}

fn splat(v: Vec4, lane: u8) -> Vec4 {
    shufps(v, v, 0x55 * lane)
}

const WORLD_CLAMP: u32 = 0x010c_7200;

// Typed from 00d1e6f0
pub fn hkp_box_motion_get_inertia_local(e: &mut Engine, this: Ptr, out: Ptr) {
    let motion = this.addr();
    let inverse = load_vec(e, motion + INVERSE_INERTIA);
    let clamp: f32 = e.global(LOCAL_CLAMP);
    let clamped = zip_with([clamp; 4], inverse, maxps);
    write_diagonal(e, out.addr(), [clamped[0], clamped[1], clamped[2]]);
}

// Typed from 00d1e7b0
pub fn hkp_box_motion_get_inertia_inv_local(e: &mut Engine, this: Ptr, out: Ptr) {
    let motion = this.addr();
    let out = out.addr();
    let diagonal =
        [0u32, 4, 8].map(|lane| x87_quiet_bits(e.mem.u32(motion + INVERSE_INERTIA + lane)));
    for row in 0..3 {
        store_vec(e, out + 0x10 * row, [0.0; 4]);
    }
    e.mem.set_u32(out, diagonal[0]);
    e.mem.set_u32(out + 0x14, diagonal[1]);
    e.mem.set_u32(out + 0x28, diagonal[2]);
}

// Typed from 00d1e850
pub fn hkp_box_motion_get_inertia_inv_world(e: &mut Engine, this: Ptr, out: Ptr) {
    let motion = this.addr();
    let inverse = load_vec(e, motion + INVERSE_INERTIA);
    let (r0, r1, r2) = rotation(e, motion);
    let scaled = [
        mul(splat(inverse, 0), r0),
        mul(splat(inverse, 1), r1),
        mul(splat(inverse, 2), r2),
    ];
    e.with_stack(0x30, |e, local| {
        for (row, vector) in scaled.into_iter().enumerate() {
            store_vec(
                e,
                local.addr() + 0x10 * u32::try_from(row).expect("index fits in a game word"),
                vector,
            );
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cd_5610,
            crate::havok::entity_simulation::hk_matrix3_set_mul_inverse(
                e,
                crate::word_as(out),
                crate::word_as(local),
                crate::word_as(motion + ROTATION)
            )
        );
    });
}

// Typed from 00d1e8c0
pub fn hkp_box_motion_get_inertia_world(e: &mut Engine, this: Ptr, out: Ptr) {
    let motion = this.addr();
    let inverse = load_vec(e, motion + INVERSE_INERTIA);
    let clamp = load_vec(e, WORLD_CLAMP);
    let clamped = zip_with(inverse, clamp, maxps);
    write_diagonal(e, out.addr(), [clamped[0], clamped[1], clamped[2]]);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_5880,
        crate::havok::entity_simulation::hk_matrix3_change_basis(
            e,
            crate::word_as(out),
            crate::word_as(motion + ROTATION)
        )
    );
}

// Typed from 00d1e970
pub fn hkp_box_motion_apply_force_ov2(
    e: &mut Engine,
    this: Ptr,
    delta_time: f32,
    force: Ptr,
    point: Ptr,
) {
    let force = load_vec(e, force.addr());
    let scaled = mul([delta_time; 4], force);
    e.with_stack(0x10, |e, local| {
        store_vec(e, local.addr(), scaled);
        e.vcall(this.addr(), 0x50, &args![local, point]);
    });
}

// Typed from 00d1e9b0
pub fn hkp_box_motion_apply_torque(e: &mut Engine, this: Ptr, delta_time: f32, torque: Ptr) {
    let torque = load_vec(e, torque.addr());
    let scaled = mul([delta_time; 4], torque);
    e.with_stack(0x10, |e, local| {
        store_vec(e, local.addr(), scaled);
        e.vcall(this.addr(), 0x54, &args![local]);
    });
}

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
