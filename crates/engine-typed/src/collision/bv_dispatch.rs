//! Bounding-volume table dispatch, sphere/box conversions, and moving sphere-sphere intersection
//! (`run_00e9c8c0` and `run_00eab9d0`, 10 functions).

use super::box_bv;
use super::bv_common::{
    copy_point, copy_words, dbl, is_nan_r, load_r, negated_bits, spill_r, use_x87, NiBoxBV,
    DEFAULT_AXIS_X, DEFAULT_AXIS_Y, DEFAULT_AXIS_Z, DEFAULT_EXTENTS, HALF_DOUBLE, MEMORY_ALLOCATE,
    MEMORY_MANAGER, ZERO_POINT,
};
use super::pick_query;
use super::FAMILY;
use crate::native::{Main24, Real};
use crate::{crt, dispatch};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// Dispatch table globals filled by `NiCollision` startup (`00e98ff0`).
const TEST_TABLE: u32 = 0x0126_fa94;
const FIND_TABLE: u32 = 0x0126_fa98;
const TRI_TEST_TABLE: u32 = 0x0126_fa9c;
const TRI_FIND_TABLE: u32 = 0x0126_faa0;
/// Static `NiSphereBV` filled by fast sphere conversion (`00e9c7d0`).
const STATIC_SPHERE: u32 = 0x0126_fa68;
/// `NiSphereBV` vtable (`010f1854`) and constructor (`00eab8a0`).
const NI_SPHERE_BV_VTABLE: u32 = 0x010f_1854;
/// Double ~1e-5 (`0101dae8`) and float `2^-23` (`0104da4c`) for moving sphere-sphere find.
const PARALLEL_TOLERANCE: u32 = 0x0101_dae8;
const SMALL_THRESHOLD: u32 = 0x0104_da4c;

#[inline]
fn volume_type(e: &mut Engine, volume: Ptr) -> u32 {
    e.vcall(volume.addr(), 0xc, &args![]).u32()
}

#[inline]
fn pair_entry(e: &Engine, table: u32, row: u32, column: u32) -> u32 {
    let base = e.mem.u32(table);
    let index = row.wrapping_mul(6).wrapping_add(column);
    e.mem.u32(base.wrapping_add(index.wrapping_mul(4)))
}

fn write_words3(e: &mut Engine, at: u32, words: [u32; 3]) {
    for (i, word) in (0u32..).zip(words) {
        e.mem.set_u32(at.wrapping_add(4 * i), word);
    }
}

fn write_sphere_normals(e: &mut Engine, normal: [u32; 3], first: u32, second: u32) {
    write_words3(e, first, normal);
    typed_call!(
        dispatch::FAMILY,
        0x004a_0c10,
        dispatch::math::normalize(e, Ptr::new(first))
    );
    let negated = [0u32, 4, 8].map(|i| negated_bits(e.mem.u32(first.wrapping_add(i))));
    write_words3(e, second, negated);
}

// Typed from 00e9c7d0
/// `NiBoundingVolume::ConvertToSphereBV_Fast`.
pub fn convert_to_sphere_bv_fast(e: &mut Engine, radius: f32, center: Ptr) -> Ptr {
    e.mem
        .set_u32(STATIC_SPHERE + 0x10, x87_quiet_bits(radius.to_bits()));
    copy_point(e, STATIC_SPHERE + 4, center.addr());
    Ptr::new(STATIC_SPHERE)
}

// Typed from 00e9c800
/// `NiBoundingVolume::ConvertToSphereBV_Safe`.
pub fn convert_to_sphere_bv_safe(e: &mut Engine, radius: f32, center: Ptr) -> Ptr {
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x14u32])
        .u32();
    let volume = if block != 0 {
        engine_core::typed_call!(crate::collision::FAMILY, 0x00ea_b8a0, crate::collision::sphere_bv::construct(e, crate::word_as(block), crate::word_as(1.0f32), crate::word_as(ZERO_POINT)); registers block, 1.0f32, ZERO_POINT)
            .u32()
    } else {
        0
    };
    e.mem
        .set_u32(volume.wrapping_add(0x10), x87_quiet_bits(radius.to_bits()));
    copy_point(e, volume.wrapping_add(4), center.addr());
    Ptr::new(volume)
}

// Typed from 00e9c850
/// `NiBoundingVolume::ConvertToBoxBV`.
pub fn convert_to_box_bv(e: &mut Engine, count: u32, points: Ptr) -> Ptr {
    if count & 0xffff == 0 || points.is_null() {
        return Ptr::NULL;
    }
    e.with_stack(0x3c, |e, fitted| {
        typed_call!(
            FAMILY,
            0x00ea_df30,
            pick_query::fit_box_from_points(e, fitted, count, points)
        );
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x40u32])
            .u32();
        let volume = if block != 0 {
            typed_call!(
                FAMILY,
                0x00ea_0820,
                box_bv::construct(
                    e,
                    Ptr::<NiBoxBV>::new(block),
                    Ptr::new(DEFAULT_EXTENTS),
                    Ptr::new(ZERO_POINT),
                    Ptr::new(DEFAULT_AXIS_X),
                    Ptr::new(DEFAULT_AXIS_Y),
                    Ptr::new(DEFAULT_AXIS_Z)
                )
            )
            .addr()
        } else {
            0
        };
        copy_words(e, volume.wrapping_add(4), fitted.addr(), 15);
        Ptr::new(volume)
    })
}

// Typed from 00e9c8c0
/// `NiBoundingVolume::TestIntersect` (volume pair dispatch through `ms_pfnTestFuncTable`).
pub fn test_volume_pair(
    e: &mut Engine,
    time: f32,
    first: Ptr,
    first_velocity: Ptr,
    second: Ptr,
    second_velocity: Ptr,
) -> u8 {
    let time = x87_quiet_bits(time.to_bits());
    let first_type = volume_type(e, first);
    let second_type = volume_type(e, second);
    let test = pair_entry(e, TEST_TABLE, first_type, second_type);
    if test != 0 {
        return e
            .call(
                test,
                &args![time, first, first_velocity, second, second_velocity],
            )
            .u8();
    }
    let second_type = volume_type(e, second);
    let first_type = volume_type(e, first);
    let test = pair_entry(e, TEST_TABLE, second_type, first_type);
    e.call(
        test,
        &args![time, second, second_velocity, first, first_velocity],
    )
    .u8()
}

// Typed from 00e9c950
/// `NiBoundingVolume::FindIntersect` (volume pair dispatch through `ms_pfnFindFuncTable`).
#[allow(clippy::too_many_arguments)]
pub fn find_volume_pair(
    e: &mut Engine,
    time: f32,
    first: Ptr,
    first_velocity: Ptr,
    second: Ptr,
    second_velocity: Ptr,
    out_time: Ptr,
    out_point: Ptr,
    calculate_normals: u32,
    first_normal: Ptr,
    second_normal: Ptr,
) -> u8 {
    let time = x87_quiet_bits(time.to_bits());
    let first_type = volume_type(e, first);
    let second_type = volume_type(e, second);
    let find = pair_entry(e, FIND_TABLE, first_type, second_type);
    if find != 0 {
        return e
            .call(
                find,
                &args![
                    time,
                    first,
                    first_velocity,
                    second,
                    second_velocity,
                    out_time,
                    out_point,
                    calculate_normals,
                    first_normal,
                    second_normal
                ],
            )
            .u8();
    }
    let second_type = volume_type(e, second);
    let first_type = volume_type(e, first);
    let find = pair_entry(e, FIND_TABLE, second_type, first_type);
    e.call(
        find,
        &args![
            time,
            second,
            second_velocity,
            first,
            first_velocity,
            out_time,
            out_point,
            calculate_normals,
            second_normal,
            first_normal
        ],
    )
    .u8()
}

// Typed from 00e9ca10
/// `NiBoundingVolume::TestTriIntersect` (dispatch through `ms_pfnTriTestFuncTable`).
#[allow(clippy::too_many_arguments)]
pub fn test_volume_triangle(
    e: &mut Engine,
    time: f32,
    volume: Ptr,
    velocity: Ptr,
    vertex0: Ptr,
    vertex1: Ptr,
    vertex2: Ptr,
    triangle_velocity: Ptr,
) -> u8 {
    let time = x87_quiet_bits(time.to_bits());
    let kind = volume_type(e, volume);
    let table = e.mem.u32(TRI_TEST_TABLE);
    let test = e.mem.u32(table.wrapping_add(kind.wrapping_mul(4)));
    e.call(
        test,
        &args![
            time,
            volume,
            velocity,
            vertex0,
            vertex1,
            vertex2,
            triangle_velocity
        ],
    )
    .u8()
}

// Typed from 00e9ca50
/// `NiBoundingVolume::FindTriIntersect` (dispatch through `ms_pfnTriFindFuncTable`).
#[allow(clippy::too_many_arguments)]
pub fn find_volume_triangle(
    e: &mut Engine,
    time: f32,
    volume: Ptr,
    velocity: Ptr,
    vertex0: Ptr,
    vertex1: Ptr,
    vertex2: Ptr,
    triangle_velocity: Ptr,
    out_time: Ptr,
    out_point: Ptr,
    calculate_normals: u32,
    first_normal: Ptr,
    second_normal: Ptr,
) -> u8 {
    let time = x87_quiet_bits(time.to_bits());
    let kind = volume_type(e, volume);
    let table = e.mem.u32(TRI_FIND_TABLE);
    let find = e.mem.u32(table.wrapping_add(kind.wrapping_mul(4)));
    e.call(
        find,
        &args![
            time,
            volume,
            velocity,
            vertex0,
            vertex1,
            vertex2,
            triangle_velocity,
            out_time,
            out_point,
            calculate_normals,
            first_normal,
            second_normal
        ],
    )
    .u8()
}

fn diff3_in<R: Real>(e: &Engine, b: u32, a: u32) -> [R; 3] {
    [0u32, 4, 8].map(|offset| {
        spill_r(load_r::<R>(e, b.wrapping_add(offset)) - load_r::<R>(e, a.wrapping_add(offset)))
    })
}

fn sphere_sphere_test_in<R: Real>(
    e: &Engine,
    time: f32,
    sphere0: Ptr,
    velocity0: Ptr,
    sphere1: Ptr,
    velocity1: Ptr,
) -> bool {
    let (first, second) = (sphere0.addr(), sphere1.addr());
    let [vx, vy, vz] = diff3_in::<R>(e, velocity1.addr(), velocity0.addr());
    let a = spill_r((vy * vy + vx * vx) + vz * vz);
    let [dx, dy, dz] = diff3_in::<R>(e, second.wrapping_add(4), first.wrapping_add(4));
    let c = spill_r((dy * dy + dx * dx) + dz * dz);
    let reach = spill_r(
        load_r::<R>(e, first.wrapping_add(0x10)) + load_r::<R>(e, second.wrapping_add(0x10)),
    );
    let r2 = spill_r(reach * reach);
    if a > R::ZERO {
        let b = spill_r((vx * dx + vy * dy) + vz * dz);
        if b <= R::ZERO {
            let t = R::load(time.to_bits());
            if (-t) * a <= b {
                let closest = c * a - b * b;
                return a * r2 >= closest;
            }
            let end = (t * a + (b + b)) * t + c;
            return r2 >= end;
        }
    }
    r2 >= c
}

// Typed from 00eab9d0
/// `NiSphereBV::SphereSphereTestIntersect`.
pub fn sphere_sphere_test_intersect(
    e: &mut Engine,
    time: f32,
    sphere0: Ptr,
    velocity0: Ptr,
    sphere1: Ptr,
    velocity1: Ptr,
) -> bool {
    if use_x87() {
        sphere_sphere_test_in::<Main24>(e, time, sphere0, velocity0, sphere1, velocity1)
    } else {
        sphere_sphere_test_in::<f64>(e, time, sphere0, velocity0, sphere1, velocity1)
    }
}

// Typed from 00eac170
/// `NiSphereBV::CreateFromStream` loader callback.
pub fn sphere_load_from_stream(e: &mut Engine, stream: Ptr) -> Ptr {
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x14u32])
        .u32();
    if block != 0 {
        e.mem.set_u32(block, NI_SPHERE_BV_VTABLE);
        for offset in [0u32, 4] {
            let word = e.mem.u32(ZERO_POINT + offset);
            e.mem.set_u32(block + 4 + offset, word);
        }
        e.mem.set_u32(block + 0x10, 1.0f32.to_bits());
        let z = e.mem.u32(ZERO_POINT + 8);
        e.mem.set_u32(block + 0xc, z);
    }
    e.vcall(block, 0, &args![stream]);
    Ptr::new(block)
}

#[allow(clippy::too_many_arguments, clippy::neg_cmp_op_on_partial_ord)]
fn sphere_sphere_find_in<R: Real>(
    e: &mut Engine,
    time: f32,
    sphere0: Ptr,
    velocity0: Ptr,
    sphere1: Ptr,
    velocity1: Ptr,
    out_time: Ptr,
    out_point: Ptr,
    normals: u8,
    out_normal0: Ptr,
    out_normal1: Ptr,
) -> bool {
    let (s0, s1) = (sphere0.addr(), sphere1.addr());
    let (v0, v1) = (velocity0.addr(), velocity1.addr());
    let (time_out, point_out) = (out_time.addr(), out_point.addr());
    let (n0, n1) = (out_normal0.addr(), out_normal1.addr());
    let [vx, vy, vz] = diff3_in::<R>(e, v1, v0);
    let a = spill_r(vz * vz + (vy * vy + vx * vx));
    let [dx, dy, dz] = diff3_in::<R>(e, s1.wrapping_add(4), s0.wrapping_add(4));
    let offset = [dx.store(), dy.store(), dz.store()];
    let c = spill_r((dx * dx + dy * dy) + dz * dz);
    let reach =
        spill_r(load_r::<R>(e, s1.wrapping_add(0x10)) + load_r::<R>(e, s0.wrapping_add(0x10)));
    let r2 = spill_r(reach * reach);
    let t = R::load(time.to_bits());
    let b = if a > R::ZERO {
        let s = vx * dx + vy * dy;
        Some(spill_r(vz * dz + s))
    } else {
        None
    };
    if let Some(b) = b.filter(|b| *b <= R::ZERO) {
        if !((-t) * a <= b) {
            let x = a * t + (b + b);
            let end = t * x + c;
            let tolerance = dbl::<R>(e, PARALLEL_TOLERANCE);
            if !(tolerance + r2 >= end) {
                return false;
            }
        }
        let q = spill_r(c - r2);
        let disc = spill_r(b * b - a * q);
        if disc < R::ZERO || is_nan_r(disc) {
            return false;
        }
        if q <= R::ZERO {
            e.mem.set_u32(time_out, 0);
            let half = dbl::<R>(e, HALF_DOUBLE);
            let sum = [4u32, 8, 0xc].map(|i| {
                spill_r(load_r::<R>(e, s0.wrapping_add(i)) + load_r::<R>(e, s1.wrapping_add(i)))
            });
            let point = [
                (sum[0] * half).store(),
                (sum[1] * half).store(),
                (half * sum[2]).store(),
            ];
            write_words3(e, point_out, point);
            if normals != 0 {
                let normal = if c > load_r::<R>(e, SMALL_THRESHOLD) {
                    offset
                } else {
                    [0u32, 4, 8].map(|i| e.mem.u32(DEFAULT_AXIS_X + i))
                };
                write_sphere_normals(e, normal, n0, n1);
            }
            return true;
        }
        let root = spill_r(R::narrow(typed_call!(
            crt::FAMILY,
            0x00ec_6040,
            crt::math::ci_sqrt(e, disc.wide())
        )));
        let first = spill_r(-((root + b) / a));
        e.mem.set_u32(time_out, first.store());
        if R::ZERO > first {
            e.mem.set_u32(time_out, 0);
        } else if t < first {
            e.mem.set_u32(time_out, t.store());
        }
        let at = load_r::<R>(e, time_out);
        let moved = [spill_r(at * vx), spill_r(vy * at), spill_r(at * vz)];
        let moved_offset = [0usize, 1, 2].map(|i| spill_r(moved[i] + [dx, dy, dz][i]));
        let share = spill_r(load_r::<R>(e, s0.wrapping_add(0x10)) / reach);
        let toward = [
            spill_r(moved_offset[0] * share),
            spill_r(moved_offset[1] * share),
            spill_r(share * moved_offset[2]),
        ];
        let moved0 = [0u32, 4, 8].map(|i| spill_r(at * load_r::<R>(e, v0.wrapping_add(i))));
        let center0 = [0u32, 1, 2]
            .map(|i| spill_r(load_r::<R>(e, s0.wrapping_add(4 + 4 * i)) + moved0[i as usize]));
        let point = [0usize, 1, 2].map(|i| (center0[i] + toward[i]).store());
        write_words3(e, point_out, point);
        if normals != 0 {
            write_sphere_normals(e, moved_offset.map(R::store), n0, n1);
        }
        return true;
    }
    if !(r2 >= c) {
        return false;
    }
    e.mem.set_u32(time_out, 0);
    let speed_squared = |v: u32| {
        let [x, y, z] = [0u32, 4, 8].map(|i| load_r::<R>(e, v.wrapping_add(i)));
        spill_r(z * z + (x * x + y * y))
    };
    let w1 = speed_squared(v1);
    let w0 = speed_squared(v0);
    let (moving, still, normal_at, opposite) = if w0 < w1 {
        (s1, s0, n0, n1)
    } else {
        (s0, s1, n1, n0)
    };
    let normal = [4u32, 8, 0xc].map(|i| {
        (load_r::<R>(e, moving.wrapping_add(i)) - load_r::<R>(e, still.wrapping_add(i))).store()
    });
    write_words3(e, normal_at, normal);
    typed_call!(
        dispatch::FAMILY,
        0x004a_0c10,
        dispatch::math::normalize(e, Ptr::new(normal_at))
    );
    let radius = spill_r(load_r::<R>(e, still.wrapping_add(0x10)));
    let point = if w0 < w1 {
        let along = [
            spill_r(load_r::<R>(e, normal_at) * radius),
            spill_r(load_r::<R>(e, normal_at + 4) * radius),
            spill_r(radius * load_r::<R>(e, normal_at + 8)),
        ];
        [0u32, 1, 2]
            .map(|i| (load_r::<R>(e, still.wrapping_add(4 + 4 * i)) + along[i as usize]).store())
    } else {
        let along = [
            spill_r(radius * load_r::<R>(e, normal_at)),
            spill_r(load_r::<R>(e, normal_at + 4) * radius),
            spill_r(radius * load_r::<R>(e, normal_at + 8)),
        ];
        [
            (along[0] + load_r::<R>(e, still.wrapping_add(4))).store(),
            (load_r::<R>(e, still.wrapping_add(8)) + along[1]).store(),
            (load_r::<R>(e, still.wrapping_add(0xc)) + along[2]).store(),
        ]
    };
    write_words3(e, point_out, point);
    let negated = [0u32, 4, 8].map(|i| negated_bits(e.mem.u32(normal_at.wrapping_add(i))));
    write_words3(e, opposite, negated);
    true
}

// Typed from 00eabb20
/// `NiSphereBV::SphereSphereFindIntersect`.
#[allow(clippy::too_many_arguments)]
pub fn sphere_sphere_find_intersect(
    e: &mut Engine,
    time: f32,
    sphere0: Ptr,
    velocity0: Ptr,
    sphere1: Ptr,
    velocity1: Ptr,
    out_time: Ptr,
    out_point: Ptr,
    normals: u8,
    out_normal0: Ptr,
    out_normal1: Ptr,
) -> bool {
    if use_x87() {
        sphere_sphere_find_in::<Main24>(
            e,
            time,
            sphere0,
            velocity0,
            sphere1,
            velocity1,
            out_time,
            out_point,
            normals,
            out_normal0,
            out_normal1,
        )
    } else {
        sphere_sphere_find_in::<f64>(
            e,
            time,
            sphere0,
            velocity0,
            sphere1,
            velocity1,
            out_time,
            out_point,
            normals,
            out_normal0,
            out_normal1,
        )
    }
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e9_c7d0, convert_to_sphere_bv_fast(f32, Ptr) -> Ptr),
        entry!(0x00e9_c800, convert_to_sphere_bv_safe(f32, Ptr) -> Ptr),
        entry!(0x00e9_c850, convert_to_box_bv(u32, Ptr) -> Ptr),
        entry!(0x00e9_c8c0, test_volume_pair(f32, Ptr, Ptr, Ptr, Ptr) -> u8),
        entry!(0x00e9_c950, find_volume_pair(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u32, Ptr, Ptr) -> u8),
        entry!(0x00e9_ca10, test_volume_triangle(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> u8),
        entry!(0x00e9_ca50, find_volume_triangle(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u32, Ptr, Ptr) -> u8),
        entry!(0x00ea_b9d0, sphere_sphere_test_intersect(f32, Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00ea_bb20, sphere_sphere_find_intersect(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u8, Ptr, Ptr) -> bool),
        entry!(0x00ea_c170, sphere_load_from_stream(Ptr) -> Ptr),
    ]
}
