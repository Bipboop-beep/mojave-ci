pub(super) use crate::havok::aabb_tree_ops::hkaabbtree_tree::release_array;
pub(super) use crate::havok::box_contacts::hkpballgun_geometry::load_vec;
pub(super) use crate::havok::box_contacts::hkpballgun_geometry::store_vec;
pub(super) use crate::havok::box_contacts::hkpboxboxagent_collection::rounded;
pub(super) use crate::havok::bv_tree_agent3::zip_with;
pub(super) use crate::havok::capsule_shape::inverse_length;
pub(super) use crate::havok::collision_builders::hkpbroadphaseviewer_dispatch::allocator;
pub(super) use crate::havok::geometry_support::corner_weights::shufps;
pub(super) use crate::havok::geometry_support::corner_weights::subps;
pub(super) use crate::havok::geometry_support::referenced_arrays::add_reference;
pub(super) use crate::havok::geometry_support::referenced_arrays::remove_reference;
pub(super) use crate::havok::geometry_support::shared::maxps;
pub(super) use crate::havok::geometry_support::shared::minps;
pub(super) use crate::havok::geometry_support::shared::mulps;
pub(super) use crate::havok::geometry_support::wavelet_analysis::addps;

pub(super) const CAPACITY_MASK: u32 = 0x3fff_ffff;
pub(super) const DEGENERATE_TOLERANCE: u32 = 0x011b_2e90;

pub(super) const LANE_THREE: u32 = 0x0101_1d78;
pub(super) const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

pub(super) const ZERO: u32 = 0x0101_1d78;
use engine_core::prelude::*;
type Vec4 = [f32; 4];

pub(super) fn high_mask(shift: u32) -> u32 {
    1u32.wrapping_shl(0x20u32.wrapping_sub(shift))
        .wrapping_sub(1)
}

pub(super) fn load_rows(e: &Engine, source: u32) -> [Vec4; 4] {
    std::array::from_fn(|row| {
        load_vec(
            e,
            source.wrapping_add(16 * u32::try_from(row).expect("index fits in a game word")),
        )
    })
}
pub(super) fn store_rows(e: &mut Engine, target: u32, rows: &[Vec4; 4]) {
    for (row, vector) in rows.iter().enumerate() {
        store_vec(
            e,
            target.wrapping_add(16 * u32::try_from(row).expect("index fits in a game word")),
            *vector,
        );
    }
}
pub(super) fn cross(first: Vec4, second: Vec4) -> Vec4 {
    let plus = zip_with(yzx(first), zxy(second), |a, b| a * b);
    let minus = zip_with(zxy(first), yzx(second), |a, b| a * b);
    zip_with(plus, minus, |a, b| a - b)
}

pub(super) fn yzx(v: Vec4) -> Vec4 {
    [v[1], v[2], v[0], v[3]]
}
pub(super) fn zxy(v: Vec4) -> Vec4 {
    [v[2], v[0], v[1], v[3]]
}

pub(super) fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

pub(super) fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}

pub(super) fn assign_object(e: &mut Engine, target: u32, source: u32) {
    if target == source {
        return;
    }
    let object = e.mem.u32(source);
    add_reference(e, object);
    let old = e.mem.u32(target);
    remove_reference(e, old);
    e.mem.set_u32(target, object);
}
pub(super) fn heap_entry(base: u32, index: i32) -> u32 {
    base.wrapping_add((index as u32).wrapping_mul(12))
        .wrapping_sub(12)
}

pub(super) fn scaled_offset(e: &Engine, parts: [f32; 3], scale: f32, base: u32) -> Vec4 {
    let lane_three = f32::from_bits(e.mem.u32(LANE_THREE));
    let packed = [parts[0], parts[1], parts[2], lane_three];
    let scaled = mulps(packed, [scale; 4]);
    addps(scaled, load_vec(e, base))
}
pub(super) fn quantised_parts(e: &Engine, address: u32) -> [f32; 3] {
    [
        f32::from(e.mem.u16(address)),
        f32::from(e.mem.u16(address.wrapping_add(2))),
        f32::from(e.mem.u16(address.wrapping_add(4))),
    ]
}

pub(super) fn first_triangle_that_is_not_degenerate(
    e: &mut Engine,
    this: u32,
    start: i32,
    flag_offset: u32,
) -> i32 {
    let mut index = start;
    while index < e.mem.u32(this + 0x18) as i32 {
        let records = e.mem.u32(this + 0x14);
        let record = records.wrapping_add((index as u32).wrapping_shl(4));
        let vertices = e.mem.u32(this + 8);
        let corner = |e: &Engine, field: u32| {
            e.mem
                .u32(record + field)
                .wrapping_shl(4)
                .wrapping_add(vertices)
        };
        let (first, second, third) = (corner(e, 0), corner(e, 4), corner(e, 8));
        let tolerance = x87_quiet_bits(e.mem.u32(DEGENERATE_TOLERANCE));
        let flag = e.with_stack(4, |e, temporary| {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_b8d0, crate::havok::transform_and_triangle::hkptriangleutil_scene::hkp_triangle_util_is_degenerate(e,crate::word_as(Ptr::<()>::new(temporary.addr() + flag_offset)),crate::word_as(Ptr::<()>::new(first)),crate::word_as(Ptr::<()>::new(second)),crate::word_as(Ptr::<()>::new(third)),crate::word_as(f32::from_bits(tolerance))); registers Ptr::<()>::new(temporary.addr() + flag_offset),
                    Ptr::<()>::new(first),
                    Ptr::<()>::new(second),
                    Ptr::<()>::new(third),
                    f32::from_bits(tolerance))
            .ptr::<()>()
            .addr()
        });
        if e.mem.u8(flag) == 0 {
            return index;
        }
        index = index.wrapping_add(1);
    }
    -1
}
