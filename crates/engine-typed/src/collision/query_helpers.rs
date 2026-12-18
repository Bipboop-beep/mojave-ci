//! Shared helpers for the `NiCollision` query and bounding-volume modules.

use engine_core::prelude::*;
use engine_core::typed_call;

pub(super) const MEMORY_MANAGER: u32 = 0x011f_6238;
pub(super) const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
pub(super) const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
pub(super) const DEFAULT_ZERO_POINT: u32 = 0x011f_426c;
pub(super) const HALF_DOUBLE: u32 = 0x0101_1588;

pub(super) const OBB_BOX_OFFSET: u32 = 0x04;
pub(super) const OBB_ROOT_OFFSET: u32 = 0x7c;
pub(super) const OBB_LEFT_OFFSET: u32 = 0x80;
pub(super) const OBB_RIGHT_OFFSET: u32 = 0x84;
pub(super) const OBB_STAMP_OFFSET: u32 = 0x88;
pub(super) const OWNER_WORLD_XFORM: u32 = 0x68;
pub(super) const SLOT_OBB_IS_LEAF: u32 = 0x04;

#[inline]
pub(super) fn load_f32(e: &Engine, address: u32) -> f64 {
    x87_load32(e.mem.u32(address))
}

#[inline]
pub(super) fn op_f32(e: &Engine, address: u32) -> f64 {
    x87_m32(e.mem.u32(address))
}

#[inline]
pub(super) fn round_f32(value: f64) -> f64 {
    x87_load32(x87_store32(value))
}

#[inline]
pub(super) fn load_f64(e: &Engine, address: u32) -> f64 {
    x87_load64(e.mem.u64(address))
}

#[inline]
pub(super) fn negated_bits(bits: u32) -> u32 {
    x87_quiet_bits(bits) ^ 0x8000_0000
}

#[inline]
pub(super) fn abs_bits(bits: u32) -> u32 {
    x87_quiet_bits(bits) & 0x7fff_ffff
}

pub(super) fn copy_point(e: &mut Engine, to: u32, from: u32) {
    for offset in [0u32, 4, 8] {
        let word = e.mem.u32(from.wrapping_add(offset));
        e.mem.set_u32(to.wrapping_add(offset), word);
    }
}

pub(super) fn write_point(e: &mut Engine, out: u32, words: [u32; 3]) {
    for (axis, word) in words.iter().enumerate() {
        e.mem.set_u32(out.wrapping_add(4 * axis as u32), *word);
    }
}

pub(super) fn diff_point(e: &Engine, a: u32, b: u32) -> [u32; 3] {
    [0u32, 4, 8].map(|offset| {
        x87_store32(x87_sub(
            load_f32(e, a.wrapping_add(offset)),
            op_f32(e, b.wrapping_add(offset)),
        ))
    })
}

#[inline]
pub(super) fn product_f32(e: &Engine, loaded: u32, multiplier: u32) -> f64 {
    x87_mul(load_f32(e, loaded), op_f32(e, multiplier))
}

#[inline]
pub(super) fn sum3_bits(products: [f64; 3]) -> u32 {
    x87_store32(x87_add(x87_add(products[0], products[1]), products[2]))
}

pub(super) fn mm_alloc(e: &mut Engine, size: u32) -> u32 {
    e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32()
}

pub(super) fn mm_free(e: &mut Engine, block: u32) {
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, block]);
}

pub(super) fn unitize_point(e: &mut Engine, point: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_0c10,
        crate::dispatch::math::normalize(e, Ptr::new(point))
    );
}

pub(super) fn scale_point(e: &mut Engine, out: u32, factor_bits: u32, point: u32) -> u32 {
    typed_call!(
        crate::pathing::FAMILY,
        0x004a_3760,
        crate::pathing::point::scaled(
            e,
            Ptr::new(out),
            f32::from_bits(factor_bits),
            Ptr::new(point)
        )
    )
    .addr()
}

pub(super) fn add_points(e: &mut Engine, left: u32, out: u32, right: u32) -> u32 {
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9e90,
        crate::pathing::point::add(e, Ptr::new(left), Ptr::new(out), Ptr::new(right))
    )
    .addr()
}

pub(super) fn point_times_scalar(e: &mut Engine, left: u32, out: u32, factor_bits: u32) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_bb20,
        crate::dispatch::math::times(
            e,
            Ptr::new(left),
            Ptr::new(out),
            f32::from_bits(factor_bits)
        )
    )
    .addr()
}

pub(super) fn make_identity_transform(e: &mut Engine, transform: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a8_6bf0,
        crate::dispatch::math::make_identity(e, Ptr::new(transform))
    );
}

pub(super) fn refresh_obb_node(e: &mut Engine, node: u32, owner: u32, stamp: u32) {
    if stamp != e.mem.u32(node.wrapping_add(OBB_STAMP_OFFSET)) {
        typed_call!(
            super::FAMILY,
            0x00eb_a480,
            super::obb_box::transform(
                e,
                Ptr::new(node.wrapping_add(OBB_BOX_OFFSET)),
                Ptr::new(owner.wrapping_add(OWNER_WORLD_XFORM))
            )
        );
        e.mem.set_u32(node.wrapping_add(OBB_STAMP_OFFSET), stamp);
    }
}

pub(super) fn is_obb_leaf(e: &mut Engine, node: u32) -> bool {
    e.vcall(node, SLOT_OBB_IS_LEAF, &args![]).bool()
}
