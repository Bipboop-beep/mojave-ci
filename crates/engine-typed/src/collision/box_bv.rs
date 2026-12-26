//! `NiBoxBV` (21 functions; the moving box-triangle contact finder `00ea3d60`
//! lives in `box_tri_find`): construction, copying, cloning, streaming, world-data update,
//! viewer strings, normal computation, and box-sphere, box-capsule, box-box, and box-triangle
//! intersection tests and contact finders.

use super::bounding_volume;
use super::bv_common::{
    abs_r, abs_stored, append_formatted_viewer_string, copy_point, copy_words, dbl,
    intersector_find_volume, intersector_hit, load_r, negated_bits, spill_r, store_r, use_x87,
    NiBoxBV, DEFAULT_AXIS_X, DEFAULT_AXIS_Y, DEFAULT_AXIS_Z, DEFAULT_EXTENTS, DERIVATIVE_TIME_STEP,
    INTERSECTOR_TEST, MEMORY_ALLOCATE, MEMORY_DEALLOCATE, MEMORY_MANAGER, ONE_DOUBLE,
    PARALLEL_LIMIT, PSEUDODISTANCE_THRESHOLD, ZERO_POINT,
};
use super::{distance_ext, intersector_ctors, FAMILY};
use crate::native::{Main24, Real};
use crate::{dispatch, forms, pathing, scene};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const CENTER: u32 = 0x04;
const AXES: u32 = 0x10;
const EXTENTS: u32 = 0x34;

const NI_BOX_BV_VTABLE: u32 = 0x010f_1814;
const NI_BOUNDING_VOLUME_VTABLE: u32 = 0x010f_16f4;
const BOX_BV_FORMAT: u32 = 0x010f_1844;

/// Static constants used by `NiBoxBV`.
const FLT_EPSILON: u32 = 0x0104_da4c;
const PROBE_RADIUS: u32 = 0x0101_3ea4;
const CLAMP_FACTOR: u32 = 0x0106_d508;
const TIME_SLACK: u32 = 0x010c_9300;
const HALF_FLOAT: u32 = 0x0101_6248;

// Typed from 00e9e840
/// `NiBoxBV::operator!=` (`operator_` in engine map): negates virtual `operator==` (slot `+0x24`).
pub fn not_equal(e: &mut Engine, this: Ptr<NiBoxBV>, other: Ptr) -> bool {
    !e.vcall(this.addr(), 0x24, &args![other]).bool()
}

// Typed from 00ea07a0
/// `NiBoxBV::operator==` (Xbox PDB).
pub fn equal(e: &mut Engine, this: Ptr<NiBoxBV>, other: Ptr) -> bool {
    if e.vcall(other.addr(), 0xc, &args![]).u32() != 1 {
        return false;
    }
    typed_call!(
        FAMILY,
        0x00ea_e520,
        bounding_volume::box_equal(
            e,
            Ptr::new(other.addr() + CENTER),
            Ptr::new(this.addr() + CENTER)
        )
    )
}

// Typed from 00ea07e0
/// `NiBoxBV::LoadBinary` (Xbox PDB).
pub fn load_binary(e: &mut Engine, this: Ptr<NiBoxBV>, stream: Ptr) {
    typed_call!(
        scene::FAMILY,
        0x00a8_9af0,
        scene::helpers::nothing(e, Ptr::new(this.addr()), stream.addr())
    );
    typed_call!(
        FAMILY,
        0x00ea_e5d0,
        bounding_volume::box_load_binary(e, Ptr::new(this.addr() + CENTER), stream)
    );
}

// Typed from 00ea0800
/// `NiBoxBV::SaveBinary` (Xbox PDB).
pub fn save_binary(e: &mut Engine, this: Ptr<NiBoxBV>, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00e9_cb10,
        bounding_volume::save_binary(e, Ptr::new(this.addr()), stream)
    );
    typed_call!(
        FAMILY,
        0x00ea_e630,
        bounding_volume::box_save_binary(e, Ptr::new(this.addr() + CENTER), stream)
    );
}

// Typed from 00ea0820
/// `NiBoxBV` constructor from extents, center and three axes.
pub fn construct(
    e: &mut Engine,
    this: Ptr<NiBoxBV>,
    extents: Ptr,
    center: Ptr,
    axis_x: Ptr,
    axis_y: Ptr,
    axis_z: Ptr,
) -> Ptr<NiBoxBV> {
    let base = this.addr();
    e.set(this, NiBoxBV::m_vtable, NI_BOX_BV_VTABLE);
    copy_point(e, base + CENTER, center.addr());
    for axis in 0..3u32 {
        let word = x87_quiet_bits(e.mem.u32(extents.addr() + 4 * axis));
        e.mem.set_u32(base + EXTENTS + 4 * axis, word);
    }
    copy_point(e, base + AXES, axis_x.addr());
    copy_point(e, base + AXES + 0xc, axis_y.addr());
    copy_point(e, base + AXES + 0x18, axis_z.addr());
    this
}

// Typed from 00ea08a0
/// `NiBoxBV::Copy` (Xbox PDB): copies the 15 words of `m_kBox`.
pub fn copy(e: &mut Engine, this: Ptr<NiBoxBV>, other: Ptr<NiBoxBV>) {
    copy_words(e, this.addr() + CENTER, other.addr() + CENTER, 15);
}

fn update_world_data_in<R: Real>(e: &mut Engine, out: u32, m: u32, t: u32) {
    // FLD quiets a signalling NaN. FMUL dword reads the second operand
    // directly from memory, and which side it reads varies by component.
    let ld = |a: u32| load_r::<R>(e, a);
    let op = |a: u32| R::operand(e.mem.u32(a));
    let c0 = spill_r((ld(m + 8) * op(t + 4) + ld(m + 4) * op(t)) + ld(m + 0xc) * op(t + 8));
    let c1 =
        spill_r((ld(m + 8) * op(t + 0x10) + ld(t + 0xc) * op(m + 4)) + ld(m + 0xc) * op(t + 0x14));
    let c2 =
        spill_r((ld(m + 4) * op(t + 0x18) + ld(t + 0x1c) * op(m + 8)) + ld(m + 0xc) * op(t + 0x20));
    let scale = spill_r(ld(t + 0x30));
    let s0 = spill_r(c0 * scale);
    let s1 = spill_r(c1 * scale);
    let s2 = spill_r(scale * c2);
    let center = [
        (ld(t + 0x24) + s0).store(),
        (ld(t + 0x28) + s1).store(),
        (ld(t + 0x2c) + s2).store(),
    ];
    for (i, w) in (0u32..).zip(center.iter()) {
        e.mem.set_u32(out + 4 + 4 * i, *w);
    }
    let a0 = [
        ((ld(m + 0x14) * op(t + 4) + ld(m + 0x10) * op(t)) + ld(t + 8) * op(m + 0x18)).store(),
        ((ld(m + 0x10) * op(t + 0xc) + ld(m + 0x14) * op(t + 0x10)) + ld(m + 0x18) * op(t + 0x14))
            .store(),
        ((ld(m + 0x10) * op(t + 0x18) + ld(m + 0x14) * op(t + 0x1c)) + ld(t + 0x20) * op(m + 0x18))
            .store(),
    ];
    for (i, w) in (0u32..).zip(a0.iter()) {
        e.mem.set_u32(out + 0x10 + 4 * i, *w);
    }
    e.mem
        .set_u32(out + 0x34, (ld(m + 0x34) * op(t + 0x30)).store());
    let a1 = [
        ((ld(t) * op(m + 0x1c) + ld(m + 0x20) * op(t + 4)) + ld(t + 8) * op(m + 0x24)).store(),
        ((ld(m + 0x20) * op(t + 0x10) + ld(t + 0xc) * op(m + 0x1c)) + ld(m + 0x24) * op(t + 0x14))
            .store(),
        ((ld(t + 0x1c) * op(m + 0x20) + ld(m + 0x1c) * op(t + 0x18)) + ld(t + 0x20) * op(m + 0x24))
            .store(),
    ];
    for (i, w) in (0u32..).zip(a1.iter()) {
        e.mem.set_u32(out + 0x1c + 4 * i, *w);
    }
    e.mem
        .set_u32(out + 0x38, (ld(m + 0x38) * op(t + 0x30)).store());
    let a2 = [
        ((ld(t) * op(m + 0x28) + ld(t + 4) * op(m + 0x2c)) + ld(m + 0x30) * op(t + 8)).store(),
        ((ld(t + 0xc) * op(m + 0x28) + ld(t + 0x10) * op(m + 0x2c)) + ld(m + 0x30) * op(t + 0x14))
            .store(),
        ((ld(t + 0x1c) * op(m + 0x2c) + ld(m + 0x28) * op(t + 0x18)) + ld(m + 0x30) * op(t + 0x20))
            .store(),
    ];
    for (i, w) in (0u32..).zip(a2.iter()) {
        e.mem.set_u32(out + 0x28 + 4 * i, *w);
    }
    e.mem
        .set_u32(out + 0x3c, (ld(m + 0x3c) * op(t + 0x30)).store());
}

// Typed from 00ea08c0
/// `NiBoxBV::UpdateWorldData` (Xbox PDB).
pub fn update_world_data(e: &mut Engine, this: Ptr<NiBoxBV>, model: Ptr<NiBoxBV>, transform: Ptr) {
    // Main24 follows the current control word and preserves x87 NaN
    // selection even when the precision is 53 bits.
    update_world_data_in::<Main24>(e, this.addr(), model.addr(), transform.addr());
}

// Typed from 00ea3950
/// Box-sphere `Find` test via `NiBoxSphereIntersector` (`00eb3c40`).
#[allow(clippy::too_many_arguments)]
pub fn box_sphere_find_intersect(
    e: &mut Engine,
    time: f32,
    first: Ptr,
    first_velocity: Ptr,
    second: Ptr,
    second_velocity: Ptr,
    out_time: Ptr,
    out_point: Ptr,
    want_normals: bool,
    out_normal: Ptr,
    out_normal_negated: Ptr,
) -> bool {
    intersector_find_volume(
        e,
        0x50,
        time,
        first_velocity,
        second_velocity,
        out_time,
        out_point,
        want_normals,
        out_normal,
        out_normal_negated,
        |e, intersector, max_time, step, threshold, max_iter| {
            typed_call!(
                FAMILY,
                0x00eb_3c40,
                intersector_ctors::box_sphere_construct(
                    e,
                    intersector,
                    first,
                    second,
                    max_time,
                    step,
                    threshold,
                    max_iter
                )
            );
        },
    )
}

// Typed from 00ea3c50
/// Box-capsule `Find` test via `NiBoxCapsuleIntersector` (`00eb3890`).
#[allow(clippy::too_many_arguments)]
pub fn box_capsule_find_intersect(
    e: &mut Engine,
    time: f32,
    first: Ptr,
    first_velocity: Ptr,
    second: Ptr,
    second_velocity: Ptr,
    out_time: Ptr,
    out_point: Ptr,
    want_normals: bool,
    out_normal: Ptr,
    out_normal_negated: Ptr,
) -> bool {
    intersector_find_volume(
        e,
        0x50,
        time,
        first_velocity,
        second_velocity,
        out_time,
        out_point,
        want_normals,
        out_normal,
        out_normal_negated,
        |e, intersector, max_time, step, threshold, max_iter| {
            typed_call!(
                FAMILY,
                0x00eb_3890,
                intersector_ctors::box_capsule_construct(
                    e,
                    intersector,
                    first,
                    second,
                    max_time,
                    step,
                    threshold,
                    max_iter
                )
            );
        },
    )
}

fn center_offset_in<R: Real>(e: &Engine, b: u32, other: u32) -> [R; 3] {
    [0u32, 4, 8]
        .map(|offset| spill_r(load_r::<R>(e, other + 4 + offset) - load_r::<R>(e, b + 4 + offset)))
}

#[allow(clippy::neg_cmp_op_on_partial_ord)]
fn center_inside_in<R: Real>(e: &Engine, b: u32, d: [R; 3]) -> bool {
    let ld = |a: u32| load_r::<R>(e, a);
    let p0 = (ld(b + 0x14) * d[1] + d[0] * ld(b + 0x10)) + ld(b + 0x18) * d[2];
    if !(ld(b + 0x34) >= abs_stored(p0)) {
        return false;
    }
    let p1 = (ld(b + 0x20) * d[1] + ld(b + 0x1c) * d[0]) + ld(b + 0x24) * d[2];
    if !(ld(b + 0x38) >= abs_stored(p1)) {
        return false;
    }
    let p2 = (d[1] * ld(b + 0x2c) + d[0] * ld(b + 0x28)) + ld(b + 0x30) * d[2];
    ld(b + 0x3c) >= abs_stored(p2)
}

fn box_capsule_test_in<R: Real>(
    e: &mut Engine,
    time: f32,
    first: Ptr,
    first_velocity: Ptr,
    second: Ptr,
    second_velocity: Ptr,
) -> bool {
    let d = center_offset_in::<R>(e, first.addr(), second.addr());
    if center_inside_in::<R>(e, first.addr(), d) {
        return true;
    }
    let threshold = f32::from_bits(x87_quiet_bits(e.mem.u32(PSEUDODISTANCE_THRESHOLD)));
    let step = f32::from_bits(x87_quiet_bits(e.mem.u32(DERIVATIVE_TIME_STEP)));
    let maximum_time = f32::from_bits(x87_quiet_bits(time.to_bits()));
    e.with_stack(0x50, |e, intersector| {
        typed_call!(
            FAMILY,
            0x00eb_3890,
            intersector_ctors::box_capsule_construct(
                e,
                intersector,
                first,
                second,
                maximum_time,
                step,
                threshold,
                0x20
            )
        );
        e.call(
            INTERSECTOR_TEST,
            &args![intersector, first_velocity, second_velocity],
        );
        let hit = intersector_hit(e, intersector);
        typed_call!(
            FAMILY,
            0x00ea_e6d0,
            intersector_ctors::intersector_destruct(e, intersector)
        );
        hit
    })
}

// Typed from 00ea2030
/// Box-capsule intersection test.
pub fn box_capsule_test_intersect(
    e: &mut Engine,
    time: f32,
    first: Ptr,
    first_velocity: Ptr,
    second: Ptr,
    second_velocity: Ptr,
) -> bool {
    if use_x87() {
        box_capsule_test_in::<Main24>(e, time, first, first_velocity, second, second_velocity)
    } else {
        box_capsule_test_in::<f64>(e, time, first, first_velocity, second, second_velocity)
    }
}

#[allow(clippy::too_many_arguments, clippy::neg_cmp_op_on_partial_ord)]
fn get_normal_in<R: Real>(
    e: &mut Engine,
    b: u32,
    out: u32,
    signs: [i32; 3],
    vx: f32,
    vy: f32,
    vz: f32,
) -> Ptr {
    copy_point(e, out, ZERO_POINT);
    let (vx, vy, vz) = (
        R::load(vx.to_bits()),
        R::load(vy.to_bits()),
        R::load(vz.to_bits()),
    );
    let still = load_r::<R>(e, ZERO_POINT) == vx
        && load_r::<R>(e, ZERO_POINT + 4) == vy
        && load_r::<R>(e, ZERO_POINT + 8) == vz;
    let epsilon = load_r::<R>(e, FLT_EPSILON);
    let mut applied = 0u32;
    for (axis, sign) in (0u32..).zip(signs.iter()) {
        let a = b + AXES + 0xc * axis;
        let projection = match axis {
            0 => (load_r::<R>(e, a + 4) * vy + load_r::<R>(e, a) * vx) + load_r::<R>(e, a + 8) * vz,
            1 => (load_r::<R>(e, a + 4) * vy + vx * load_r::<R>(e, a)) + load_r::<R>(e, a + 8) * vz,
            _ => (vy * load_r::<R>(e, a + 4) + vx * load_r::<R>(e, a)) + vz * load_r::<R>(e, a + 8),
        };
        if !still && !(abs_stored(projection) > epsilon) {
            continue;
        }
        if *sign == 1 {
            store_r(e, out, load_r::<R>(e, out) + load_r::<R>(e, a));
            store_r(e, out + 4, load_r::<R>(e, a + 4) + load_r::<R>(e, out + 4));
            store_r(e, out + 8, load_r::<R>(e, a + 8) + load_r::<R>(e, out + 8));
            applied += 1;
        } else if *sign == -1 {
            for offset in [0u32, 4, 8] {
                store_r(
                    e,
                    out + offset,
                    load_r::<R>(e, out + offset) - load_r::<R>(e, a + offset),
                );
            }
            applied += 1;
        }
    }
    if applied != 1 {
        typed_call!(
            dispatch::FAMILY,
            0x004a_0c10,
            dispatch::math::normalize(e, Ptr::new(out))
        );
    }
    Ptr::new(out)
}

// Typed from 00ea3a60
/// `NiBoxBV::GetNormal` (Xbox PDB).
#[allow(clippy::too_many_arguments)]
pub fn get_normal(
    e: &mut Engine,
    this: Ptr<NiBoxBV>,
    out: Ptr,
    first: i32,
    second: i32,
    third: i32,
    velocity_x: f32,
    velocity_y: f32,
    velocity_z: f32,
) -> Ptr {
    if use_x87() {
        get_normal_in::<Main24>(
            e,
            this.addr(),
            out.addr(),
            [first, second, third],
            velocity_x,
            velocity_y,
            velocity_z,
        )
    } else {
        get_normal_in::<f64>(
            e,
            this.addr(),
            out.addr(),
            [first, second, third],
            velocity_x,
            velocity_y,
            velocity_z,
        )
    }
}

fn construct_default(e: &mut Engine, block: u32) -> Ptr<NiBoxBV> {
    typed_call!(
        FAMILY,
        0x00ea_0820,
        construct(
            e,
            Ptr::new(block),
            Ptr::new(DEFAULT_EXTENTS),
            Ptr::new(ZERO_POINT),
            Ptr::new(DEFAULT_AXIS_X),
            Ptr::new(DEFAULT_AXIS_Y),
            Ptr::new(DEFAULT_AXIS_Z)
        )
    )
}

// Typed from 00ea7490
/// `NiBoxBV` stream loader.
pub fn load_from_stream(e: &mut Engine, stream: Ptr) -> Ptr<NiBoxBV> {
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x40u32])
        .u32();
    let volume = if block != 0 {
        construct_default(e, block)
    } else {
        Ptr::NULL
    };
    e.vcall(volume.addr(), 0, &args![stream]);
    volume
}

// Typed from 00ea74f0
/// `NiBoxBV::Create` (Xbox PDB).
pub fn create(e: &mut Engine) -> Ptr<NiBoxBV> {
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x40u32])
        .u32();
    if block == 0 {
        return Ptr::NULL;
    }
    construct_default(e, block)
}

// Typed from 00ea7d10
/// `NiBoxBV::Clone` (Xbox PDB).
pub fn clone(e: &mut Engine, this: Ptr<NiBoxBV>) -> Ptr<NiBoxBV> {
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x40u32])
        .u32();
    if block == 0 {
        return Ptr::NULL;
    }
    e.mem.set_u32(block, NI_BOX_BV_VTABLE);
    copy_words(e, block + CENTER, this.addr() + CENTER, 15);
    Ptr::new(block)
}

// Typed from 00eab7b0
/// `NiBoxBV::AddViewerStrings` (Xbox PDB).
pub fn add_viewer_strings(e: &mut Engine, _this: Ptr<NiBoxBV>, name: Ptr, strings: Ptr) {
    append_formatted_viewer_string(e, name, 0xa, BOX_BV_FORMAT, strings);
}

// Typed from 00eac1d0
/// `NiBoxBV::_scalar_deleting_destructor_` (Xbox PDB).
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr<NiBoxBV>, flags: u32) -> Ptr<NiBoxBV> {
    e.set(this, NiBoxBV::m_vtable, NI_BOUNDING_VOLUME_VTABLE);
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

fn box_sphere_test_in<R: Real>(
    e: &mut Engine,
    time: f32,
    b: u32,
    first_velocity: u32,
    s: u32,
    second_velocity: u32,
) -> bool {
    let d = center_offset_in::<R>(e, b, s);
    if center_inside_in::<R>(e, b, d) {
        return true;
    }
    e.with_stack(0x40, |e, frame| {
        let f = frame.addr();
        let relative = [0u32, 4, 8].map(|offset| {
            spill_r(
                load_r::<R>(e, second_velocity + offset) - load_r::<R>(e, first_velocity + offset),
            )
        });
        let [rx, ry, rz] = relative;
        let still = load_r::<R>(e, ZERO_POINT) == rx
            && load_r::<R>(e, ZERO_POINT + 4) == ry
            && load_r::<R>(e, ZERO_POINT + 8) == rz;
        let (out_a, out_b, out_c, out_d) = (f, f + 4, f + 8, f + 0xc);
        let dist = if still {
            typed_call!(
                FAMILY,
                0x00eb_42e0,
                distance_ext::point_box(
                    e,
                    Ptr::new(s + 4),
                    Ptr::new(b + 4),
                    Ptr::new(out_a),
                    Ptr::new(out_c),
                    Ptr::new(out_d)
                )
            )
        } else {
            let t = R::load(time.to_bits());
            let segment = f + 0x10;
            copy_point(e, segment, s + 4);
            store_r(e, segment + 0xc, rx * t);
            store_r(e, segment + 0x10, ry * t);
            store_r(e, segment + 0x14, t * rz);
            typed_call!(
                FAMILY,
                0x00eb_50f0,
                distance_ext::segment_box(
                    e,
                    Ptr::new(segment),
                    Ptr::new(b + 4),
                    Ptr::new(out_b),
                    Ptr::new(out_a),
                    Ptr::new(out_c),
                    Ptr::new(out_d)
                )
            )
        };
        let dist = spill_r(R::narrow(dist));
        let radius = load_r::<R>(e, s + 0x10);
        dist <= radius * radius
    })
}

// Typed from 00ea7530
/// Box-sphere intersection test.
pub fn box_sphere_test_intersect(
    e: &mut Engine,
    time: f32,
    first: Ptr,
    first_velocity: Ptr,
    second: Ptr,
    second_velocity: Ptr,
) -> bool {
    if use_x87() {
        box_sphere_test_in::<Main24>(
            e,
            time,
            first.addr(),
            first_velocity.addr(),
            second.addr(),
            second_velocity.addr(),
        )
    } else {
        box_sphere_test_in::<f64>(
            e,
            time,
            first.addr(),
            first_velocity.addr(),
            second.addr(),
            second_velocity.addr(),
        )
    }
}

fn clamp_to_extent_in<R: Real>(e: &Engine, p: R, extent: u32, factor: R) -> R {
    let full = load_r::<R>(e, extent);
    if full * factor < p {
        return spill_r(full);
    }
    let negated = spill_r(-full);
    if negated * factor > p {
        return spill_r(negated);
    }
    p
}

fn clamp_point_into_box_in<R: Real>(
    e: &mut Engine,
    b: u32,
    v: u32,
    time_at: u32,
    point: u32,
    second: bool,
) {
    let ld = |e: &Engine, a: u32| load_r::<R>(e, a);
    let tt = load_r::<R>(e, time_at);
    let moved = [
        spill_r(ld(e, v) * tt),
        spill_r(ld(e, v + 4) * tt),
        spill_r(tt * ld(e, v + 8)),
    ];
    let c = [
        spill_r(moved[0] + ld(e, b + 4)),
        spill_r(ld(e, b + 8) + moved[1]),
        spill_r(ld(e, b + 0xc) + moved[2]),
    ];
    let d = [
        spill_r(ld(e, point) - c[0]),
        spill_r(ld(e, point + 4) - c[1]),
        spill_r(ld(e, point + 8) - c[2]),
    ];
    let a = |i: u32| b + 0x10 + 4 * i;
    let (p0, p1, p2) = if second {
        (
            ld(e, a(2)) * d[2] + (ld(e, a(1)) * d[1] + d[0] * ld(e, a(0))),
            (ld(e, a(4)) * d[1] + ld(e, a(3)) * d[0]) + ld(e, a(5)) * d[2],
            d[2] * ld(e, a(8)) + (d[1] * ld(e, a(7)) + d[0] * ld(e, a(6))),
        )
    } else {
        (
            ld(e, a(2)) * d[2] + (ld(e, a(0)) * d[0] + ld(e, a(1)) * d[1]),
            (ld(e, a(4)) * d[1] + d[0] * ld(e, a(3))) + ld(e, a(5)) * d[2],
            (d[0] * ld(e, a(6)) + d[1] * ld(e, a(7))) + d[2] * ld(e, a(8)),
        )
    };
    let factor = dbl::<R>(e, CLAMP_FACTOR);
    let p0 = clamp_to_extent_in(e, spill_r(p0), b + 0x34, factor);
    let p1 = clamp_to_extent_in(e, spill_r(p1), b + 0x38, factor);
    let p2 = clamp_to_extent_in(e, spill_r(p2), b + 0x3c, factor);
    let q2 = [
        spill_r(if second {
            p2 * ld(e, a(6))
        } else {
            ld(e, a(6)) * p2
        }),
        spill_r(ld(e, a(7)) * p2),
        spill_r(p2 * ld(e, a(8))),
    ];
    let q1 = [
        spill_r(ld(e, a(3)) * p1),
        spill_r(ld(e, a(4)) * p1),
        spill_r(p1 * ld(e, a(5))),
    ];
    let q0 = [
        spill_r(ld(e, a(0)) * p0),
        spill_r(ld(e, a(1)) * p0),
        spill_r(p0 * ld(e, a(2))),
    ];
    let r = [
        spill_r(c[0] + q0[0]),
        spill_r(q0[1] + c[1]),
        spill_r(q0[2] + c[2]),
    ];
    for axis in 0..3u32 {
        let idx = axis as usize;
        let s = spill_r(r[idx] + q1[idx]);
        store_r(e, point + 4 * axis, s + q2[idx]);
    }
}

#[allow(clippy::too_many_arguments)]
fn clamp_contact_point_in<R: Real>(
    e: &mut Engine,
    time: f32,
    a: Ptr,
    a_velocity: Ptr,
    b: Ptr,
    b_velocity: Ptr,
    contact_time: Ptr,
    point: Ptr,
) {
    let time = f32::from_bits(x87_quiet_bits(time.to_bits()));
    e.with_stack(0x14, |e, sphere| {
        let s = sphere.addr();
        engine_core::typed_call!(
            crate::collision::FAMILY,
            0x00ea_b8a0,
            crate::collision::sphere_bv::construct(
                e,
                crate::word_as(s),
                crate::word_as(1.0f32),
                crate::word_as(ZERO_POINT)
            )
        );
        let radius = x87_quiet_bits(e.mem.u32(PROBE_RADIUS));
        e.mem.set_u32(s + 0x10, radius);
        copy_point(e, s + 4, point.addr());
        let zero = Ptr::new(ZERO_POINT);
        if !typed_call!(
            FAMILY,
            0x00ea_7530,
            box_sphere_test_intersect(e, time, a, a_velocity, sphere, zero)
        ) {
            clamp_point_into_box_in::<R>(
                e,
                a.addr(),
                a_velocity.addr(),
                contact_time.addr(),
                point.addr(),
                false,
            );
        }
        if !typed_call!(
            FAMILY,
            0x00ea_7530,
            box_sphere_test_intersect(e, time, b, b_velocity, sphere, zero)
        ) {
            clamp_point_into_box_in::<R>(
                e,
                b.addr(),
                b_velocity.addr(),
                contact_time.addr(),
                point.addr(),
                true,
            );
        }
    });
}

// Typed from 00ea7730
/// Clamps a box-box contact point inside both moved boxes when outside a 0.01 probe sphere.
#[allow(clippy::too_many_arguments)]
pub fn clamp_contact_point(
    e: &mut Engine,
    time: f32,
    a: Ptr,
    a_velocity: Ptr,
    b: Ptr,
    b_velocity: Ptr,
    contact_time: Ptr,
    point: Ptr,
) {
    if use_x87() {
        clamp_contact_point_in::<Main24>(
            e,
            time,
            a,
            a_velocity,
            b,
            b_velocity,
            contact_time,
            point,
        );
    } else {
        clamp_contact_point_in::<f64>(e, time, a, a_velocity, b, b_velocity, contact_time, point);
    }
}

#[allow(clippy::neg_cmp_op_on_partial_ord)]
fn axis_separated_in<R: Real>(
    e: &mut Engine,
    r: R,
    d0: R,
    d1_above: impl FnOnce(&mut Engine) -> R,
    d1_below: impl FnOnce(&mut Engine) -> R,
) -> bool {
    if r < d0 {
        return d1_above(e) > r;
    }
    let negated = spill_r(-r);
    if !(negated > d0) {
        return false;
    }
    negated > d1_below(e)
}

#[allow(clippy::neg_cmp_op_on_partial_ord)]
fn box_box_test_in<R: Real>(e: &mut Engine, time: f32, a: u32, av: u32, b: u32, bv: u32) -> bool {
    e.with_stack(0x30, |e, frame| {
        let f = frame.addr();
        let (block, v_copy, t1_copy, t_copy) = (f, f + 0xc, f + 0x18, f + 0x24);
        let ld = |e: &Engine, x: u32| load_r::<R>(e, x);
        let v = [0u32, 4, 8].map(|k| spill_r(ld(e, bv + k) - ld(e, av + k)));
        let t = [0u32, 4, 8].map(|k| spill_r(ld(e, b + 4 + k) - ld(e, a + 4 + k)));
        for k in 0..3 {
            store_r(e, v_copy + 4 * k, v[k as usize]);
            store_r(e, t_copy + 4 * k, t[k as usize]);
        }
        let time = R::load(time.to_bits());
        let moved = [
            spill_r(v[0] * time),
            spill_r(v[1] * time),
            spill_r(time * v[2]),
        ];
        let t1 = [0usize, 1, 2].map(|k| spill_r(moved[k] + t[k]));
        for k in 0..3 {
            let bits = t1[k as usize].store();
            e.mem.set_u32(block + 4 * k, bits);
            e.mem.set_u32(t1_copy + 4 * k, bits);
        }
        let axis_a = |i: u32| a + AXES + 0xc * i;
        let axis_b = |j: u32| b + AXES + 0xc * j;
        let extent_a = |i: u32| a + EXTENTS + 4 * i;
        let extent_b = |j: u32| b + EXTENTS + 4 * j;
        let dot = |e: &Engine, terms: [(u32, u32); 3]| {
            (ld(e, terms[0].0) * ld(e, terms[0].1) + ld(e, terms[1].0) * ld(e, terms[1].1))
                + ld(e, terms[2].0) * ld(e, terms[2].1)
        };
        let (a0, a1, a2) = (axis_a(0), axis_a(1), axis_a(2));
        let (b0, b1, b2) = (axis_b(0), axis_b(1), axis_b(2));
        let c = [
            [
                spill_r(dot(e, [(b0, a0), (b0 + 4, a0 + 4), (b0 + 8, a0 + 8)])),
                spill_r(dot(e, [(b1 + 4, a0 + 4), (b1, a0), (b1 + 8, a0 + 8)])),
                spill_r(dot(e, [(b2 + 4, a0 + 4), (b2, a0), (b2 + 8, a0 + 8)])),
            ],
            [
                spill_r(dot(e, [(a1 + 4, b0 + 4), (b0, a1), (a1 + 8, b0 + 8)])),
                spill_r(dot(e, [(b1 + 4, a1 + 4), (a1, b1), (b1 + 8, a1 + 8)])),
                spill_r(dot(e, [(b2 + 4, a1 + 4), (b2, a1), (b2 + 8, a1 + 8)])),
            ],
            [
                spill_r(dot(e, [(a2 + 4, b0 + 4), (a2, b0), (a2 + 8, b0 + 8)])),
                spill_r(dot(e, [(b1 + 4, a2 + 4), (b1, a2), (b1 + 8, a2 + 8)])),
                spill_r(dot(e, [(b2 + 4, a2 + 4), (b2, a2), (b2 + 8, a2 + 8)])),
            ],
        ];
        let abs_c = c.map(|row| row.map(|val| spill_r(abs_r(val))));
        let project_a = |e: &Engine, i: u32, p: [R; 3]| {
            let axis = axis_a(i);
            if i == 0 {
                (p[0] * ld(e, axis) + p[1] * ld(e, axis + 4)) + ld(e, axis + 8) * p[2]
            } else {
                (ld(e, axis + 4) * p[1] + p[0] * ld(e, axis)) + ld(e, axis + 8) * p[2]
            }
        };
        let d_a = [0, 1, 2].map(|i| spill_r(project_a(e, i, t)));
        let d1_a = [0, 1, 2].map(|i| spill_r(project_a(e, i, t1)));
        for i in 0..3u32 {
            let iu = i as usize;
            let radius_b = spill_r(
                (ld(e, extent_b(1)) * abs_c[iu][1] + ld(e, extent_b(0)) * abs_c[iu][0])
                    + abs_c[iu][2] * ld(e, extent_b(2)),
            );
            let r = spill_r(radius_b + ld(e, extent_a(i)));
            let d1 = d1_a[iu];
            if axis_separated_in(e, r, d_a[iu], |_| d1, |_| d1) {
                return false;
            }
        }
        let project_b = |e: &Engine, j: u32, p: [R; 3]| {
            let axis = axis_b(j);
            match j {
                0 => (p[1] * ld(e, axis + 4) + p[0] * ld(e, axis)) + ld(e, axis + 8) * p[2],
                1 => (ld(e, axis + 4) * p[1] + p[0] * ld(e, axis)) + ld(e, axis + 8) * p[2],
                _ => (p[0] * ld(e, axis) + p[1] * ld(e, axis + 4)) + ld(e, axis + 8) * p[2],
            }
        };
        for j in 0..3u32 {
            let ju = j as usize;
            let d0 = spill_r(project_b(e, j, t));
            let radius_a = spill_r(
                (ld(e, extent_a(1)) * abs_c[1][ju] + ld(e, extent_a(0)) * abs_c[0][ju])
                    + ld(e, extent_a(2)) * abs_c[2][ju],
            );
            let r = spill_r(radius_a + ld(e, extent_b(j)));
            let above = |e: &mut Engine| spill_r(project_b(e, j, t1));
            let separated = if j == 0 {
                axis_separated_in(e, r, d0, above, |e| spill_r(project_b(e, 0, t1)))
            } else {
                axis_separated_in(e, r, d0, above, |e| {
                    R::narrow(f64::from(typed_call!(
                        leaf::FAMILY,
                        0x004b_6190,
                        leaf::point3_dot(e, axis_b(j), t1_copy)
                    )))
                })
            };
            if separated {
                return false;
            }
        }
        let (da, d1a) = (d_a, d1_a);
        let e_a = [0u32, 1, 2].map(extent_a);
        let e_b = [0u32, 1, 2].map(extent_b);
        let crosses: [(R, R, R, R); 9] = [
            (
                spill_r(da[2] * c[1][0] - c[2][0] * da[1]),
                d1a[2] * c[1][0] - c[2][0] * d1a[1],
                spill_r(ld(e, e_b[1]) * abs_c[0][2] + abs_c[0][1] * ld(e, e_b[2])),
                spill_r(ld(e, e_a[2]) * abs_c[1][0] + ld(e, e_a[1]) * abs_c[2][0]),
            ),
            (
                spill_r(da[2] * c[1][1] - c[2][1] * da[1]),
                d1a[2] * c[1][1] - c[2][1] * d1a[1],
                spill_r(ld(e, e_b[0]) * abs_c[0][2] + abs_c[0][0] * ld(e, e_b[2])),
                spill_r(ld(e, e_a[2]) * abs_c[1][1] + ld(e, e_a[1]) * abs_c[2][1]),
            ),
            (
                spill_r(da[2] * c[1][2] - c[2][2] * da[1]),
                d1a[2] * c[1][2] - c[2][2] * d1a[1],
                spill_r(ld(e, e_a[2]) * abs_c[1][2] + ld(e, e_a[1]) * abs_c[2][2]),
                spill_r(ld(e, e_b[1]) * abs_c[0][0] + ld(e, e_b[0]) * abs_c[0][1]),
            ),
            (
                spill_r(c[2][0] * da[0] - da[2] * c[0][0]),
                c[2][0] * d1a[0] - d1a[2] * c[0][0],
                spill_r(ld(e, e_b[1]) * abs_c[1][2] + abs_c[1][1] * ld(e, e_b[2])),
                spill_r(ld(e, e_a[2]) * abs_c[0][0] + ld(e, e_a[0]) * abs_c[2][0]),
            ),
            (
                spill_r(c[2][1] * da[0] - da[2] * c[0][1]),
                c[2][1] * d1a[0] - d1a[2] * c[0][1],
                spill_r(ld(e, e_b[0]) * abs_c[1][2] + abs_c[1][0] * ld(e, e_b[2])),
                spill_r(ld(e, e_a[2]) * abs_c[0][1] + ld(e, e_a[0]) * abs_c[2][1]),
            ),
            (
                spill_r(c[2][2] * da[0] - da[2] * c[0][2]),
                c[2][2] * d1a[0] - d1a[2] * c[0][2],
                spill_r(ld(e, e_b[1]) * abs_c[1][0] + ld(e, e_b[0]) * abs_c[1][1]),
                spill_r(ld(e, e_a[2]) * abs_c[0][2] + ld(e, e_a[0]) * abs_c[2][2]),
            ),
            (
                spill_r(da[1] * c[0][0] - c[1][0] * da[0]),
                c[0][0] * d1a[1] - c[1][0] * d1a[0],
                spill_r(ld(e, e_b[1]) * abs_c[2][2] + abs_c[2][1] * ld(e, e_b[2])),
                spill_r(ld(e, e_a[1]) * abs_c[0][0] + ld(e, e_a[0]) * abs_c[1][0]),
            ),
            (
                spill_r(da[1] * c[0][1] - c[1][1] * da[0]),
                c[0][1] * d1a[1] - c[1][1] * d1a[0],
                spill_r(ld(e, e_b[0]) * abs_c[2][2] + abs_c[2][0] * ld(e, e_b[2])),
                spill_r(ld(e, e_a[1]) * abs_c[0][1] + ld(e, e_a[0]) * abs_c[1][1]),
            ),
            (
                spill_r(da[1] * c[0][2] - da[0] * c[1][2]),
                c[0][2] * d1a[1] - d1a[0] * c[1][2],
                spill_r(ld(e, e_b[1]) * abs_c[2][0] + ld(e, e_b[0]) * abs_c[2][1]),
                spill_r(ld(e, e_a[1]) * abs_c[0][2] + ld(e, e_a[0]) * abs_c[1][2]),
            ),
        ];
        for (d0, d1, first, second) in crosses {
            let r = spill_r(first + second);
            if axis_separated_in(e, r, d0, |_| d1, |_| d1) {
                return false;
            }
        }
        typed_call!(
            forms::FAMILY,
            0x004b_3800,
            forms::impact_records::compute_cross_product(
                e,
                Ptr::new(v_copy),
                Ptr::new(block),
                Ptr::new(t_copy)
            )
        );
        let dot_call = |e: &mut Engine, this: u32, other: u32| -> R {
            R::narrow(f64::from(typed_call!(
                leaf::FAMILY,
                0x004b_6190,
                leaf::point3_dot(e, this, other)
            )))
        };
        let abs_v = |value: R| spill_r(abs_r(value));
        let n1 = spill_r(dot_call(e, v_copy, a1));
        let n2 = spill_r(dot_call(e, v_copy, a2));
        let (abs_n2, abs_n1) = (abs_v(n2), abs_v(n1));
        let reach = abs_v(dot_call(e, a0, block));
        let k = [
            abs_v(spill_r(n2 * c[1][1] - n1 * c[2][1])),
            abs_v(spill_r(n2 * c[1][0] - n1 * c[2][0])),
            abs_v(spill_r(n2 * c[1][2] - n1 * c[2][2])),
        ];
        let radius = spill_r(
            spill_r((k[0] * ld(e, e_b[1]) + k[1] * ld(e, e_b[0])) + k[2] * ld(e, e_b[2]))
                + spill_r(ld(e, e_a[2]) * abs_n1 + ld(e, e_a[1]) * abs_n2),
        );
        if radius < reach {
            return false;
        }
        let n0 = spill_r(dot_call(e, v_copy, a0));
        let abs_n0 = abs_v(n0);
        let reach = abs_v(dot_call(e, a1, block));
        let k = [
            abs_v(spill_r(n0 * c[2][1] - n2 * c[0][1])),
            abs_v(spill_r(n0 * c[2][0] - n2 * c[0][0])),
            abs_v(spill_r(n0 * c[2][2] - n2 * c[0][2])),
        ];
        let radius = spill_r(
            spill_r((k[0] * ld(e, e_b[1]) + k[1] * ld(e, e_b[0])) + k[2] * ld(e, e_b[2]))
                + spill_r(abs_n2 * ld(e, e_a[0]) + ld(e, e_a[2]) * abs_n0),
        );
        if radius < reach {
            return false;
        }
        let reach = abs_v(dot_call(e, a2, block));
        let k = [
            abs_v(spill_r(n1 * c[0][1] - n0 * c[1][1])),
            abs_v(spill_r(n1 * c[0][0] - n0 * c[1][0])),
            abs_v(spill_r(n1 * c[0][2] - n0 * c[1][2])),
        ];
        let radius = spill_r(
            spill_r((k[0] * ld(e, e_b[1]) + k[1] * ld(e, e_b[0])) + k[2] * ld(e, e_b[2]))
                + spill_r(abs_n1 * ld(e, e_a[0]) + ld(e, e_a[1]) * abs_n0),
        );
        if radius < reach {
            return false;
        }
        let m1 = spill_r(dot_call(e, v_copy, b1));
        let m2 = spill_r(dot_call(e, v_copy, b2));
        let (abs_m2, abs_m1) = (abs_v(m2), abs_v(m1));
        let reach = abs_v(dot_call(e, b0, block));
        let k = [
            abs_v(spill_r(m2 * c[1][1] - m1 * c[1][2])),
            abs_v(spill_r(m2 * c[0][1] - m1 * c[0][2])),
            abs_v(spill_r(m2 * c[2][1] - m1 * c[2][2])),
        ];
        let radius = spill_r(
            spill_r((k[0] * ld(e, e_a[1]) + k[1] * ld(e, e_a[0])) + k[2] * ld(e, e_a[2]))
                + spill_r(abs_m1 * ld(e, e_b[2]) + abs_m2 * ld(e, e_b[1])),
        );
        if radius < reach {
            return false;
        }
        let m0 = spill_r(dot_call(e, v_copy, b0));
        let abs_m0 = abs_v(m0);
        let reach = abs_v(dot_call(e, b1, block));
        let k = [
            abs_v(spill_r(m0 * c[1][2] - m2 * c[1][0])),
            abs_v(spill_r(m0 * c[0][2] - m2 * c[0][0])),
            abs_v(spill_r(m0 * c[2][2] - m2 * c[2][0])),
        ];
        let radius = spill_r(
            spill_r((k[0] * ld(e, e_a[1]) + k[1] * ld(e, e_a[0])) + k[2] * ld(e, e_a[2]))
                + spill_r(abs_m0 * ld(e, e_b[2]) + abs_m2 * ld(e, e_b[0])),
        );
        if radius < reach {
            return false;
        }
        let reach = abs_v(dot_call(e, b2, block));
        let k = [
            abs_v(spill_r(m1 * c[1][0] - m0 * c[1][1])),
            abs_v(spill_r(m1 * c[0][0] - m0 * c[0][1])),
            abs_v(spill_r(m1 * c[2][0] - m0 * c[2][1])),
        ];
        let radius = spill_r(
            spill_r((k[0] * ld(e, e_a[1]) + k[1] * ld(e, e_a[0])) + k[2] * ld(e, e_a[2]))
                + spill_r(abs_m0 * ld(e, e_b[1]) + abs_m1 * ld(e, e_b[0])),
        );
        !(radius < reach)
    })
}

// Typed from 00ea0ad0
/// Moving box-box SAT intersection test.
pub fn box_box_test_intersect(
    e: &mut Engine,
    time: f32,
    a: Ptr,
    a_velocity: Ptr,
    b: Ptr,
    b_velocity: Ptr,
) -> bool {
    if use_x87() {
        box_box_test_in::<Main24>(
            e,
            time,
            a.addr(),
            a_velocity.addr(),
            b.addr(),
            b_velocity.addr(),
        )
    } else {
        box_box_test_in::<f64>(
            e,
            time,
            a.addr(),
            a_velocity.addr(),
            b.addr(),
            b_velocity.addr(),
        )
    }
}

#[allow(clippy::neg_cmp_op_on_partial_ord)]
fn triangle_box_axis_separated<R: Real>(p: R, q1: R, q2: R, w: R, extent: R, time: R) -> bool {
    let moved = |x: R| x + w * time;
    if extent < p {
        let lowest = if q1 > R::ZERO {
            if q2 >= R::ZERO {
                return extent < moved(p);
            }
            spill_r(p + q2)
        } else if q2 <= q1 {
            spill_r(p + q2)
        } else {
            spill_r(p + q1)
        };
        return extent < lowest && extent < moved(lowest);
    }
    let negated = spill_r(-extent);
    if !(negated > p) {
        return false;
    }
    let highest = if q1 <= R::ZERO {
        if q2 <= R::ZERO {
            return moved(p) < negated;
        }
        spill_r(p + q2)
    } else if q2 >= q1 {
        spill_r(p + q2)
    } else {
        spill_r(p + q1)
    };
    highest < negated && moved(highest) < negated
}

#[allow(clippy::neg_cmp_op_on_partial_ord)]
fn triangle_edge_axis_separated<R: Real>(d: R, k: R, radius: R, w: R, time: R) -> bool {
    let moved = |x: R| x + w * time;
    if radius < d {
        if k >= R::ZERO {
            return moved(d) > radius;
        }
        let lowest = spill_r(d + k);
        return lowest > radius && moved(lowest) > radius;
    }
    let negated = spill_r(-radius);
    if !(negated > d) {
        return false;
    }
    if k <= R::ZERO {
        return moved(d) < negated;
    }
    let highest = spill_r(d + k);
    highest < negated && moved(highest) < negated
}

#[allow(clippy::too_many_arguments)]
fn box_tri_test_in<R: Real>(
    e: &mut Engine,
    time: f32,
    b: u32,
    bv: u32,
    v0: u32,
    v1: u32,
    v2: u32,
    tv: u32,
) -> bool {
    e.with_stack(0x48, |e, frame| {
        let f = frame.addr();
        let (l_copy, w_at, out, e1_copy, e2_copy, d_copy) =
            (f, f + 0xc, f + 0x18, f + 0x24, f + 0x30, f + 0x3c);
        let ld = |e: &Engine, x: u32| load_r::<R>(e, x);
        let dot = |p: [R; 3], q: [R; 3]| spill_r((p[0] * q[0] + p[1] * q[1]) + p[2] * q[2]);
        let cross = |p: [R; 3], q: [R; 3]| {
            [
                spill_r(p[1] * q[2] - p[2] * q[1]),
                spill_r(p[2] * q[0] - p[0] * q[2]),
                spill_r(p[0] * q[1] - p[1] * q[0]),
            ]
        };
        let difference =
            |e: &Engine, p: u32, q: u32| [0u32, 4, 8].map(|k| spill_r(ld(e, p + k) - ld(e, q + k)));
        let store = |e: &mut Engine, at: u32, v: [R; 3]| {
            for (k, x) in (0u32..).zip(v.iter()) {
                store_r(e, at + 4 * k, *x);
            }
        };
        let w = difference(e, tv, bv);
        let e1 = difference(e, v1, v0);
        let e2 = difference(e, v2, v0);
        store(e, w_at, w);
        store(e, e1_copy, e1);
        store(e, e2_copy, e2);
        let n = cross(e1, e2);
        let d = difference(e, v0, b + CENTER);
        store(e, d_copy, d);
        let axis = |e: &Engine, i: u32| {
            let a = b + AXES + 0xc * i;
            [ld(e, a), ld(e, a + 4), ld(e, a + 8)]
        };
        let extent = |e: &Engine, i: u32| ld(e, b + EXTENTS + 4 * i);
        let t = R::load(time.to_bits());
        let axes = [axis(e, 0), axis(e, 1), axis(e, 2)];
        let ext = [extent(e, 0), extent(e, 1), extent(e, 2)];
        let na = axes.map(|a| dot(a, n));
        let term = |x: R, y: R| spill_r(abs_r(spill_r(x * y)));
        let radius = spill_r((term(ext[1], na[1]) + term(ext[0], na[0])) + term(na[2], ext[2]));
        if triangle_edge_axis_separated(dot(d, n), R::ZERO, radius, dot(w, n), t) {
            return false;
        }
        let mut q1 = [R::ZERO; 3];
        let mut q2 = [R::ZERO; 3];
        for i in 0..3 {
            let a = axes[i];
            let p = dot(a, d);
            q1[i] = dot(a, e1);
            q2[i] = dot(a, e2);
            if triangle_box_axis_separated(p, q1[i], q2[i], dot(a, w), ext[i], t) {
                return false;
            }
        }
        let q3 = [0usize, 1, 2].map(|i| spill_r(q2[i] - q1[i]));
        let edge_radius = |i: usize, q: [R; 3]| {
            let (j, k) = match i {
                0 => (1, 2),
                1 => (0, 2),
                _ => (0, 1),
            };
            spill_r(term(ext[j], q[k]) + term(ext[k], q[j]))
        };
        let product = |e: &mut Engine, i: u32, edge: u32| {
            let at = typed_call!(
                forms::FAMILY,
                0x004b_3800,
                forms::impact_records::compute_cross_product(
                    e,
                    Ptr::new(b + AXES + 0xc * i),
                    Ptr::new(out),
                    Ptr::new(edge)
                )
            )
            .addr();
            copy_point(e, l_copy, at);
            [ld(e, l_copy), ld(e, l_copy + 4), ld(e, l_copy + 8)]
        };
        for (i_u32, &k) in (0u32..).zip(na.iter()) {
            let i = i_u32 as usize;
            let (d1, w1) = if i == 0 {
                let l = cross(axes[0], e1);
                (dot(l, d), dot(l, w))
            } else {
                let l = product(e, i_u32, e1_copy);
                (dot(l, d), dot(l, w))
            };
            if triangle_edge_axis_separated(d1, k, edge_radius(i, q1), w1, t) {
                return false;
            }
            let (d2, w2) = match i {
                0 => {
                    let l = cross(axes[0], e2);
                    (dot(l, d), dot(l, w))
                }
                1 => {
                    let l = product(e, 1, e2_copy);
                    (dot(l, d), dot(l, w))
                }
                _ => {
                    product(e, 2, e2_copy);
                    let d2 = R::narrow(f64::from(typed_call!(
                        leaf::FAMILY,
                        0x004b_6190,
                        leaf::point3_dot(e, l_copy, d_copy)
                    )));
                    let w2 = R::narrow(f64::from(typed_call!(
                        leaf::FAMILY,
                        0x004b_6190,
                        leaf::point3_dot(e, l_copy, w_at)
                    )));
                    (spill_r(d2), spill_r(w2))
                }
            };
            if triangle_edge_axis_separated(d2, -k, edge_radius(i, q2), w2, t) {
                return false;
            }
            let d3 = spill_r(d2 - d1);
            let w3 = spill_r(w2 - w1);
            if triangle_edge_axis_separated(d3, -k, edge_radius(i, q3), w3, t) {
                return false;
            }
        }
        true
    })
}

// Typed from 00ea2190
/// Moving box-triangle SAT intersection test.
#[allow(clippy::too_many_arguments)]
pub fn box_tri_test_intersect(
    e: &mut Engine,
    time: f32,
    bx: Ptr,
    box_velocity: Ptr,
    v0: Ptr,
    v1: Ptr,
    v2: Ptr,
    triangle_velocity: Ptr,
) -> bool {
    if use_x87() {
        box_tri_test_in::<Main24>(
            e,
            time,
            bx.addr(),
            box_velocity.addr(),
            v0.addr(),
            v1.addr(),
            v2.addr(),
            triangle_velocity.addr(),
        )
    } else {
        box_tri_test_in::<f64>(
            e,
            time,
            bx.addr(),
            box_velocity.addr(),
            v0.addr(),
            v1.addr(),
            v2.addr(),
            triangle_velocity.addr(),
        )
    }
}

const FIND_FRAME: u32 = 0x1f8;
const FIND_V_COPY: u32 = 0xd8;
const FIND_D_POINT: u32 = 0x54;
const FIND_CENTRE_SUM: u32 = 0xe4;
const FIND_HALF_SUM: u32 = 0xa8;

struct BoxFind<R: Real> {
    time: u32,
    a: u32,
    va: u32,
    b: u32,
    vb: u32,
    out_time: u32,
    point: u32,
    want_normals: bool,
    normal: u32,
    negated: u32,
    frame: u32,
    c: [[R; 3]; 3],
    t: [R; 3],
    axis: u32,
    side: i32,
}

#[allow(clippy::too_many_arguments, clippy::neg_cmp_op_on_partial_ord)]
fn find_axis_in<R: Real>(
    e: &mut Engine,
    s: &mut BoxFind<R>,
    axis: u32,
    r: R,
    d0: R,
    d1: impl FnOnce() -> R,
    time_above: R,
    time: R,
) -> bool {
    let (t, side) = if r < d0 {
        let d1 = d1();
        if d1 > r {
            return true;
        }
        let t = spill_r(((r - d0) * time_above) / (d1 - d0));
        (t, 1)
    } else {
        let negated = spill_r(-r);
        if !(negated > d0) {
            return false;
        }
        let d1 = d1();
        if negated > d1 {
            return true;
        }
        let t = spill_r(((r + d0) * (-time)) / (d1 - d0));
        (t, -1)
    };
    let current = if axis == 1 {
        R::ZERO
    } else {
        load_r::<R>(e, s.out_time)
    };
    let slack = dbl::<R>(e, TIME_SLACK);
    if current + slack < t {
        store_r(e, s.out_time, t);
        s.axis = axis;
        s.side = side;
    }
    false
}

fn signed_extent_in<R: Real>(e: &Engine, c: R, positive: i32, extent: u32) -> R {
    if c > R::ZERO {
        spill_r(R::narrow(f64::from(positive)) * load_r::<R>(e, extent))
    } else if c < R::ZERO {
        spill_r(R::narrow(f64::from(positive.wrapping_neg())) * load_r::<R>(e, extent))
    } else {
        R::ZERO
    }
}

fn store_contact_point_in<R: Real>(
    e: &mut Engine,
    s: &BoxFind<R>,
    bx: u32,
    velocity: u32,
    k: [R; 3],
    velocity_x_loaded: bool,
) {
    for component in 0..3u32 {
        let moved = if component == 0 && velocity_x_loaded {
            load_r::<R>(e, velocity) * load_r::<R>(e, s.out_time)
        } else {
            load_r::<R>(e, s.out_time) * load_r::<R>(e, velocity + 4 * component)
        };
        let mut sum = moved + load_r::<R>(e, bx + CENTER + 4 * component);
        for (axis, &offset) in (0u32..).zip(k.iter()) {
            let field = bx + AXES + 0xc * axis + 4 * component;
            sum = sum + offset * load_r::<R>(e, field);
        }
        store_r(e, s.point + 4 * component, sum);
    }
}

fn store_negated_point(e: &mut Engine, to: u32, from: u32) {
    let words = [0u32, 4, 8].map(|k| negated_bits(e.mem.u32(from + k)));
    for (k, word) in (0u32..).zip(words.iter()) {
        e.mem.set_u32(to + 4 * k, *word);
    }
}

fn finish_normal_in<R: Real>(e: &mut Engine, s: &BoxFind<R>) -> bool {
    if !s.want_normals {
        return true;
    }
    let length = spill_r(R::narrow(f64::from(typed_call!(
        pathing::FAMILY,
        0x004a_7290,
        pathing::point::length_squared(e, Ptr::new(s.normal))
    ))));
    let one = dbl::<R>(e, ONE_DOUBLE);
    let off = spill_r(abs_r(spill_r(length - one)));
    let epsilon = load_r::<R>(e, FLT_EPSILON);
    if epsilon < off {
        if epsilon < length {
            typed_call!(
                dispatch::FAMILY,
                0x004a_0c10,
                dispatch::math::normalize(e, Ptr::new(s.normal))
            );
        } else {
            copy_point(e, s.normal, DEFAULT_AXIS_X);
        }
    }
    store_negated_point(e, s.negated, s.normal);
    true
}

fn find_overlap_in<R: Real>(e: &mut Engine, s: &BoxFind<R>) -> bool {
    let f = s.frame;
    let sum = typed_call!(
        pathing::FAMILY,
        0x0043_9e90,
        pathing::point::add(
            e,
            Ptr::new(s.a + CENTER),
            Ptr::new(f + FIND_CENTRE_SUM),
            Ptr::new(s.b + CENTER)
        )
    )
    .addr();
    let half = f32::from_bits(x87_quiet_bits(e.mem.u32(HALF_FLOAT)));
    let point = typed_call!(
        pathing::FAMILY,
        0x004a_3760,
        pathing::point::scaled(e, Ptr::new(f + FIND_HALF_SUM), half, Ptr::new(sum))
    )
    .addr();
    copy_point(e, s.point, point);
    if !s.want_normals {
        return true;
    }
    let normal = typed_call!(
        pathing::FAMILY,
        0x0043_9ef0,
        pathing::point::subtract(
            e,
            Ptr::new(s.point),
            Ptr::new(f + FIND_V_COPY),
            Ptr::new(s.a + CENTER)
        )
    )
    .addr();
    copy_point(e, s.normal, normal);
    finish_normal_in(e, s)
}

fn find_face_in<R: Real>(e: &mut Engine, s: &BoxFind<R>, of_a: bool, idx: u32) -> bool {
    let iu = idx as usize;
    let (target_box, target_vel, other_box, other_vel) = if of_a {
        (s.b, s.vb, s.a, s.va)
    } else {
        (s.a, s.va, s.b, s.vb)
    };
    let k = [0u32, 1, 2].map(|n| {
        let nu = n as usize;
        let (c_val, sign) = if of_a {
            (s.c[iu][nu], s.side.wrapping_neg())
        } else {
            (s.c[nu][iu], s.side)
        };
        signed_extent_in(e, c_val, sign, target_box + EXTENTS + 4 * n)
    });
    store_contact_point_in(e, s, target_box, target_vel, k, of_a);
    let passed_time = f32::from_bits(x87_quiet_bits(s.time));
    typed_call!(
        FAMILY,
        0x00ea_7730,
        clamp_contact_point(
            e,
            passed_time,
            Ptr::new(target_box),
            Ptr::new(target_vel),
            Ptr::new(other_box),
            Ptr::new(other_vel),
            Ptr::new(s.out_time),
            Ptr::new(s.point)
        )
    );
    if !s.want_normals {
        return true;
    }
    let axis = other_box + AXES + 0xc * idx;
    if s.side < 0 {
        store_negated_point(e, s.normal, axis);
    } else {
        copy_point(e, s.normal, axis);
    }
    store_negated_point(e, s.negated, s.normal);
    true
}

struct EdgeCase {
    i: usize,
    j: usize,
    a_terms: [(usize, [usize; 2], bool); 2],
    b_terms: [(usize, [usize; 2], bool); 2],
    scale: u32,
    negative: u32,
    positive: u32,
}

const EDGE_CASES: [EdgeCase; 9] = [
    EdgeCase {
        i: 0,
        j: 0,
        a_terms: [(1, [2, 0], true), (2, [1, 0], false)],
        b_terms: [(1, [0, 2], true), (2, [0, 1], false)],
        scale: 0x1d4,
        negative: 0x9c,
        positive: 0x54,
    },
    EdgeCase {
        i: 0,
        j: 1,
        a_terms: [(1, [2, 1], true), (2, [1, 1], false)],
        b_terms: [(0, [0, 2], false), (2, [0, 0], true)],
        scale: 0xf0,
        negative: 0x44,
        positive: 0x1c,
    },
    EdgeCase {
        i: 0,
        j: 2,
        a_terms: [(1, [2, 2], true), (2, [1, 2], false)],
        b_terms: [(0, [0, 1], true), (1, [0, 0], false)],
        scale: 0x1ec,
        negative: 0x28,
        positive: 0x108,
    },
    EdgeCase {
        i: 1,
        j: 0,
        a_terms: [(0, [2, 0], false), (2, [0, 0], true)],
        b_terms: [(1, [1, 2], true), (2, [1, 1], false)],
        scale: 0x180,
        negative: 0x120,
        positive: 0x1e0,
    },
    EdgeCase {
        i: 1,
        j: 1,
        a_terms: [(0, [2, 1], false), (2, [0, 1], true)],
        b_terms: [(0, [1, 2], false), (2, [1, 0], true)],
        scale: 0x138,
        negative: 0x198,
        positive: 0x150,
    },
    EdgeCase {
        i: 1,
        j: 2,
        a_terms: [(0, [2, 2], false), (2, [0, 2], true)],
        b_terms: [(0, [1, 1], true), (1, [1, 0], false)],
        scale: 0x1c8,
        negative: 0x168,
        positive: 0x1b0,
    },
    EdgeCase {
        i: 2,
        j: 0,
        a_terms: [(0, [1, 0], true), (1, [0, 0], false)],
        b_terms: [(1, [2, 2], true), (2, [2, 1], false)],
        scale: 0xfc,
        negative: 0x114,
        positive: 0x12c,
    },
    EdgeCase {
        i: 2,
        j: 1,
        a_terms: [(0, [1, 1], true), (1, [0, 1], false)],
        b_terms: [(0, [2, 2], false), (2, [2, 0], true)],
        scale: 0x144,
        negative: 0x15c,
        positive: 0x174,
    },
    EdgeCase {
        i: 2,
        j: 2,
        a_terms: [(0, [1, 2], true), (1, [0, 2], false)],
        b_terms: [(0, [2, 1], true), (1, [2, 0], false)],
        scale: 0x18c,
        negative: 0x1a4,
        positive: 0x1bc,
    },
];

fn find_edge_in<R: Real>(e: &mut Engine, s: &BoxFind<R>, edge: &EdgeCase) -> bool {
    let (i, j, c, f) = (edge.i, edge.j, s.c, s.frame);
    let u32_idx = |n: usize| u32::try_from(n).unwrap_or(0);
    let a_axis = |n: usize| s.a + AXES + 0xc * u32_idx(n);
    let b_axis = |n: usize| s.b + AXES + 0xc * u32_idx(n);
    let mut ka = [R::ZERO; 3];
    let mut kb = [R::ZERO; 3];
    for (n, [row, column], negated) in edge.a_terms {
        let positive = if negated {
            s.side.wrapping_neg()
        } else {
            s.side
        };
        ka[n] = signed_extent_in(e, c[row][column], positive, s.a + EXTENTS + 4 * u32_idx(n));
    }
    for (n, [row, column], negated) in edge.b_terms {
        let positive = if negated {
            s.side.wrapping_neg()
        } else {
            s.side
        };
        kb[n] = signed_extent_in(e, c[row][column], positive, s.b + EXTENTS + 4 * u32_idx(n));
    }
    let denominator = spill_r(R::ONE - c[i][j] * c[i][j]);
    ka[i] = if spill_r(abs_r(denominator)) > load_r::<R>(e, PARALLEL_LIMIT) {
        let contact = f32::from_bits(x87_quiet_bits(e.mem.u32(s.out_time)));
        let moved = typed_call!(
            pathing::FAMILY,
            0x004a_3760,
            pathing::point::scaled(
                e,
                Ptr::new(f + edge.scale),
                contact,
                Ptr::new(f + FIND_V_COPY)
            )
        )
        .addr();
        store_r(e, f + FIND_D_POINT, s.t[0] + load_r::<R>(e, moved));
        store_r(e, f + FIND_D_POINT + 4, load_r::<R>(e, moved + 4) + s.t[1]);
        store_r(e, f + FIND_D_POINT + 8, load_r::<R>(e, moved + 8) + s.t[2]);
        let [(p0, _, _), (p1, _, _)] = edge.a_terms;
        let q = ka[p0] * c[p0][j] + ka[p1] * c[p1][j];
        let dot_b = R::narrow(f64::from(typed_call!(
            leaf::FAMILY,
            0x004b_6190,
            leaf::point3_dot(e, b_axis(j), f + FIND_D_POINT)
        )));
        let r1 = spill_r(q - dot_b);
        let r1c = r1 * c[i][j];
        let dot_a = R::narrow(f64::from(typed_call!(
            leaf::FAMILY,
            0x004b_6190,
            leaf::point3_dot(e, a_axis(i), f + FIND_D_POINT)
        )));
        let [(s0, _, _), (s1, _, _)] = edge.b_terms;
        let sum = ((dot_a + r1c) + kb[s0] * c[i][s0]) + kb[s1] * c[i][s1];
        spill_r(sum / denominator)
    } else {
        R::ZERO
    };
    store_contact_point_in(e, s, s.a, s.va, ka, false);
    let passed_time = f32::from_bits(x87_quiet_bits(s.time));
    typed_call!(
        FAMILY,
        0x00ea_7730,
        clamp_contact_point(
            e,
            passed_time,
            Ptr::new(s.a),
            Ptr::new(s.va),
            Ptr::new(s.b),
            Ptr::new(s.vb),
            Ptr::new(s.out_time),
            Ptr::new(s.point)
        )
    );
    if !s.want_normals {
        return true;
    }
    if s.side < 0 {
        let normal = typed_call!(
            forms::FAMILY,
            0x004b_3800,
            forms::impact_records::compute_cross_product(
                e,
                Ptr::new(a_axis(i)),
                Ptr::new(f + edge.negative),
                Ptr::new(b_axis(j))
            )
        )
        .addr();
        store_negated_point(e, s.normal, normal);
    } else {
        let normal = typed_call!(
            forms::FAMILY,
            0x004b_3800,
            forms::impact_records::compute_cross_product(
                e,
                Ptr::new(a_axis(i)),
                Ptr::new(f + edge.positive),
                Ptr::new(b_axis(j))
            )
        )
        .addr();
        copy_point(e, s.normal, normal);
    }
    finish_normal_in(e, s)
}

#[allow(clippy::too_many_arguments)]
fn box_box_find_in<R: Real>(
    e: &mut Engine,
    time: f32,
    a: u32,
    va: u32,
    b: u32,
    vb: u32,
    ot: u32,
    out_point: u32,
    want_normals: bool,
    out_normal: u32,
    out_normal_negated: u32,
) -> bool {
    e.with_stack(FIND_FRAME, |e, frame| {
        let f = frame.addr();
        let ld = |e: &Engine, x: u32| load_r::<R>(e, x);
        let time_l = R::load(time.to_bits());
        let v = [
            spill_r(ld(e, vb) - ld(e, va)),
            spill_r(ld(e, vb + 4) - ld(e, va + 4)),
            spill_r(ld(e, vb + 8) - ld(e, va + 8)),
        ];
        for (k, x) in (0u32..).zip(v.iter()) {
            store_r(e, f + FIND_V_COPY + 4 * k, *x);
        }
        let t = [
            spill_r(ld(e, b + 4) - ld(e, a + 4)),
            spill_r(ld(e, b + 8) - ld(e, a + 8)),
            spill_r(ld(e, b + 0xc) - ld(e, a + 0xc)),
        ];
        let m = [
            spill_r(v[0] * time_l),
            spill_r(v[1] * time_l),
            spill_r(time_l * v[2]),
        ];
        let t1 = [
            spill_r(t[0] + m[0]),
            spill_r(m[1] + t[1]),
            spill_r(m[2] + t[2]),
        ];
        e.mem.set_u32(ot, 0);
        let mut s = BoxFind {
            time: time.to_bits(),
            a,
            va,
            b,
            vb,
            out_time: ot,
            point: out_point,
            want_normals,
            normal: out_normal,
            negated: out_normal_negated,
            frame: f,
            c: [[R::ZERO; 3]; 3],
            t,
            axis: 0,
            side: 0,
        };
        let mut c = [[R::ZERO; 3]; 3];
        let mut ac = [[R::ZERO; 3]; 3];
        let mut da = [R::ZERO; 3];
        let mut d1a = [R::ZERO; 3];
        c[0] = [
            spill_r(
                (ld(e, b + 0x14) * ld(e, a + 0x14) + ld(e, b + 0x10) * ld(e, a + 0x10))
                    + ld(e, b + 0x18) * ld(e, a + 0x18),
            ),
            spill_r(
                (ld(e, b + 0x20) * ld(e, a + 0x14) + ld(e, b + 0x1c) * ld(e, a + 0x10))
                    + ld(e, b + 0x24) * ld(e, a + 0x18),
            ),
            spill_r(
                (ld(e, b + 0x2c) * ld(e, a + 0x14) + ld(e, a + 0x10) * ld(e, b + 0x28))
                    + ld(e, b + 0x30) * ld(e, a + 0x18),
            ),
        ];
        da[0] = spill_r((t[0] * ld(e, a + 0x10) + t[1] * ld(e, a + 0x14)) + t[2] * ld(e, a + 0x18));
        d1a[0] =
            spill_r((ld(e, a + 0x10) * t1[0] + t1[1] * ld(e, a + 0x14)) + t1[2] * ld(e, a + 0x18));
        ac[0] = c[0].map(abs_r);
        let rb = spill_r(
            (ld(e, b + 0x38) * ac[0][1] + ld(e, b + 0x34) * ac[0][0]) + ac[0][2] * ld(e, b + 0x3c),
        );
        let r = spill_r(rb + ld(e, a + 0x34));
        if find_axis_in(e, &mut s, 1, r, da[0], || d1a[0], time_l, time_l) {
            return false;
        }
        c[1] = [
            spill_r(
                (ld(e, a + 0x20) * ld(e, b + 0x14) + ld(e, b + 0x10) * ld(e, a + 0x1c))
                    + ld(e, a + 0x24) * ld(e, b + 0x18),
            ),
            spill_r(
                (ld(e, b + 0x20) * ld(e, a + 0x20) + ld(e, b + 0x1c) * ld(e, a + 0x1c))
                    + ld(e, b + 0x24) * ld(e, a + 0x24),
            ),
            spill_r(
                (ld(e, b + 0x2c) * ld(e, a + 0x20) + ld(e, b + 0x28) * ld(e, a + 0x1c))
                    + ld(e, b + 0x30) * ld(e, a + 0x24),
            ),
        ];
        da[1] = spill_r((ld(e, a + 0x20) * t[1] + t[0] * ld(e, a + 0x1c)) + ld(e, a + 0x24) * t[2]);
        d1a[1] =
            spill_r((ld(e, a + 0x20) * t1[1] + ld(e, a + 0x1c) * t1[0]) + ld(e, a + 0x24) * t1[2]);
        ac[1] = c[1].map(abs_r);
        let rb = spill_r(
            (ld(e, b + 0x38) * ac[1][1] + ld(e, b + 0x34) * ac[1][0]) + ac[1][2] * ld(e, b + 0x3c),
        );
        let r = spill_r(rb + ld(e, a + 0x38));
        if find_axis_in(e, &mut s, 2, r, da[1], || d1a[1], time_l, time_l) {
            return false;
        }
        c[2] = [
            spill_r(
                (ld(e, a + 0x2c) * ld(e, b + 0x14) + ld(e, a + 0x28) * ld(e, b + 0x10))
                    + ld(e, a + 0x30) * ld(e, b + 0x18),
            ),
            spill_r(
                (ld(e, b + 0x20) * ld(e, a + 0x2c) + ld(e, b + 0x1c) * ld(e, a + 0x28))
                    + ld(e, b + 0x24) * ld(e, a + 0x30),
            ),
            spill_r(
                (ld(e, b + 0x2c) * ld(e, a + 0x2c) + ld(e, b + 0x28) * ld(e, a + 0x28))
                    + ld(e, b + 0x30) * ld(e, a + 0x30),
            ),
        ];
        da[2] = spill_r((ld(e, a + 0x2c) * t[1] + t[0] * ld(e, a + 0x28)) + ld(e, a + 0x30) * t[2]);
        d1a[2] =
            spill_r((ld(e, a + 0x2c) * t1[1] + ld(e, a + 0x28) * t1[0]) + ld(e, a + 0x30) * t1[2]);
        ac[2] = c[2].map(abs_r);
        let rb = spill_r(
            (ld(e, b + 0x38) * ac[2][1] + ld(e, b + 0x34) * ac[2][0]) + ac[2][2] * ld(e, b + 0x3c),
        );
        let r = spill_r(rb + ld(e, a + 0x3c));
        if find_axis_in(e, &mut s, 3, r, da[2], || d1a[2], time_l, time_l) {
            return false;
        }
        s.c = c;
        let db0 =
            spill_r((ld(e, b + 0x10) * t[0] + t[1] * ld(e, b + 0x14)) + t[2] * ld(e, b + 0x18));
        let d1b0 =
            spill_r((ld(e, b + 0x10) * t1[0] + t1[1] * ld(e, b + 0x14)) + t1[2] * ld(e, b + 0x18));
        let ra = spill_r(
            (ld(e, a + 0x38) * ac[1][0] + ac[0][0] * ld(e, a + 0x34)) + ld(e, a + 0x3c) * ac[2][0],
        );
        let r = spill_r(ra + ld(e, b + 0x34));
        if find_axis_in(e, &mut s, 4, r, db0, || d1b0, time_l, time_l) {
            return false;
        }
        let db1 =
            spill_r((ld(e, b + 0x20) * t[1] + t[0] * ld(e, b + 0x1c)) + ld(e, b + 0x24) * t[2]);
        let d1b1 =
            spill_r((ld(e, b + 0x20) * t1[1] + ld(e, b + 0x1c) * t1[0]) + ld(e, b + 0x24) * t1[2]);
        let ra = spill_r(
            (ld(e, a + 0x38) * ac[1][1] + ac[0][1] * ld(e, a + 0x34)) + ld(e, a + 0x3c) * ac[2][1],
        );
        let r = spill_r(ra + ld(e, b + 0x38));
        if find_axis_in(e, &mut s, 5, r, db1, || d1b1, time_l, time_l) {
            return false;
        }
        let db2 =
            spill_r(t[2] * ld(e, b + 0x30) + (t[0] * ld(e, b + 0x28) + t[1] * ld(e, b + 0x2c)));
        let d1b2 =
            spill_r((t1[1] * ld(e, b + 0x2c) + t1[0] * ld(e, b + 0x28)) + ld(e, b + 0x30) * t1[2]);
        let ra = spill_r(
            (ld(e, a + 0x38) * ac[1][2] + ac[0][2] * ld(e, a + 0x34)) + ld(e, a + 0x3c) * ac[2][2],
        );
        let r = spill_r(ra + ld(e, b + 0x3c));
        if find_axis_in(e, &mut s, 6, r, db2, || d1b2, time_l, time_l) {
            return false;
        }
        let cross = |p: R, x: R, q: R, y: R| spill_r(p * x - q * y);
        let pair = |x: R, y: R| spill_r(x + y);
        let (eb, ea) = (|k: u32| b + EXTENTS + 4 * k, |k: u32| a + EXTENTS + 4 * k);
        let cross_axes: [(u32, R, R, R); 9] = [
            (
                7,
                cross(da[2], c[1][0], c[2][0], da[1]),
                pair(
                    pair(ld(e, eb(1)) * ac[0][2], ac[0][1] * ld(e, eb(2))),
                    pair(ld(e, ea(1)) * ac[2][0], ld(e, ea(2)) * ac[1][0]),
                ),
                cross(c[1][0], d1a[2], c[2][0], d1a[1]),
            ),
            (
                8,
                cross(da[2], c[1][1], c[2][1], da[1]),
                pair(
                    pair(ld(e, ea(1)) * ac[2][1], ld(e, ea(2)) * ac[1][1]),
                    pair(ac[0][2] * ld(e, eb(0)), ac[0][0] * ld(e, eb(2))),
                ),
                cross(c[1][1], d1a[2], c[2][1], d1a[1]),
            ),
            (
                9,
                cross(da[2], c[1][2], c[2][2], da[1]),
                pair(
                    pair(ld(e, ea(1)) * ac[2][2], ld(e, ea(2)) * ac[1][2]),
                    pair(ld(e, eb(1)) * ac[0][0], ld(e, eb(0)) * ac[0][1]),
                ),
                cross(c[1][2], d1a[2], c[2][2], d1a[1]),
            ),
            (
                10,
                cross(c[2][0], da[0], da[2], c[0][0]),
                pair(
                    pair(ld(e, eb(1)) * ac[1][2], ac[1][1] * ld(e, eb(2))),
                    pair(ld(e, ea(2)) * ac[0][0], ac[2][0] * ld(e, ea(0))),
                ),
                cross(c[2][0], d1a[0], c[0][0], d1a[2]),
            ),
            (
                11,
                cross(c[2][1], da[0], da[2], c[0][1]),
                pair(
                    pair(ld(e, ea(2)) * ac[0][1], ac[2][1] * ld(e, ea(0))),
                    pair(ld(e, eb(0)) * ac[1][2], ac[1][0] * ld(e, eb(2))),
                ),
                cross(c[2][1], d1a[0], c[0][1], d1a[2]),
            ),
            (
                12,
                cross(c[2][2], da[0], da[2], c[0][2]),
                pair(
                    pair(ld(e, ea(2)) * ac[0][2], ac[2][2] * ld(e, ea(0))),
                    pair(ld(e, eb(1)) * ac[1][0], ld(e, eb(0)) * ac[1][1]),
                ),
                cross(c[2][2], d1a[0], c[0][2], d1a[2]),
            ),
            (
                13,
                cross(da[1], c[0][0], c[1][0], da[0]),
                pair(
                    pair(ld(e, eb(1)) * ac[2][2], ac[2][1] * ld(e, eb(2))),
                    pair(ld(e, ea(1)) * ac[0][0], ac[1][0] * ld(e, ea(0))),
                ),
                cross(d1a[1], c[0][0], c[1][0], d1a[0]),
            ),
            (
                14,
                cross(da[1], c[0][1], c[1][1], da[0]),
                pair(
                    pair(ld(e, eb(0)) * ac[2][2], ac[2][0] * ld(e, eb(2))),
                    pair(ld(e, ea(1)) * ac[0][1], ac[1][1] * ld(e, ea(0))),
                ),
                cross(d1a[1], c[0][1], c[1][1], d1a[0]),
            ),
            (
                15,
                cross(da[1], c[0][2], da[0], c[1][2]),
                pair(
                    pair(ld(e, eb(1)) * ac[2][0], ld(e, eb(0)) * ac[2][1]),
                    pair(ld(e, ea(1)) * ac[0][2], ac[1][2] * ld(e, ea(0))),
                ),
                cross(d1a[1], c[0][2], d1a[0], c[1][2]),
            ),
        ];
        for (axis_id, d0, r, d1) in cross_axes {
            if find_axis_in(e, &mut s, axis_id, r, d0, || d1, time_l, time_l) {
                return false;
            }
        }
        match s.axis {
            0 => find_overlap_in(e, &s),
            1..=3 => find_face_in(e, &s, true, s.axis - 1),
            4..=6 => find_face_in(e, &s, false, s.axis - 4),
            7..=15 => find_edge_in(e, &s, &EDGE_CASES[s.axis as usize - 7]),
            _ => finish_normal_in(e, &s),
        }
    })
}

// Typed from 00ea7d40
/// Moving box-box contact finder.
#[allow(clippy::too_many_arguments)]
pub fn box_box_find_intersect(
    e: &mut Engine,
    time: f32,
    a: Ptr,
    a_velocity: Ptr,
    b: Ptr,
    b_velocity: Ptr,
    out_time: Ptr,
    out_point: Ptr,
    want_normals: bool,
    out_normal: Ptr,
    out_normal_negated: Ptr,
) -> bool {
    if use_x87() {
        box_box_find_in::<Main24>(
            e,
            time,
            a.addr(),
            a_velocity.addr(),
            b.addr(),
            b_velocity.addr(),
            out_time.addr(),
            out_point.addr(),
            want_normals,
            out_normal.addr(),
            out_normal_negated.addr(),
        )
    } else {
        box_box_find_in::<f64>(
            e,
            time,
            a.addr(),
            a_velocity.addr(),
            b.addr(),
            b_velocity.addr(),
            out_time.addr(),
            out_point.addr(),
            want_normals,
            out_normal.addr(),
            out_normal_negated.addr(),
        )
    }
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e9_e840, not_equal(Ptr<NiBoxBV>, Ptr) -> bool),
        entry!(0x00ea_07a0, equal(Ptr<NiBoxBV>, Ptr) -> bool),
        entry!(0x00ea_07e0, load_binary(Ptr<NiBoxBV>, Ptr)),
        entry!(0x00ea_0800, save_binary(Ptr<NiBoxBV>, Ptr)),
        entry!(0x00ea_0820, construct(Ptr<NiBoxBV>, Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr<NiBoxBV>),
        entry!(0x00ea_08a0, copy(Ptr<NiBoxBV>, Ptr<NiBoxBV>)),
        entry!(0x00ea_08c0, update_world_data(Ptr<NiBoxBV>, Ptr<NiBoxBV>, Ptr)),
        entry!(0x00ea_0ad0, box_box_test_intersect(f32, Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00ea_2030, box_capsule_test_intersect(f32, Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00ea_2190, box_tri_test_intersect(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00ea_3950, box_sphere_find_intersect(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, bool, Ptr, Ptr) -> bool),
        entry!(0x00ea_3a60, get_normal(Ptr<NiBoxBV>, Ptr, i32, i32, i32, f32, f32, f32) -> Ptr),
        entry!(0x00ea_3c50, box_capsule_find_intersect(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, bool, Ptr, Ptr) -> bool),
        entry!(0x00ea_7490, load_from_stream(Ptr) -> Ptr<NiBoxBV>),
        entry!(0x00ea_74f0, create() -> Ptr<NiBoxBV>),
        entry!(0x00ea_7530, box_sphere_test_intersect(f32, Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00ea_7730, clamp_contact_point(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00ea_7d10, clone(Ptr<NiBoxBV>) -> Ptr<NiBoxBV>),
        entry!(0x00ea_7d40, box_box_find_intersect(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, bool, Ptr, Ptr) -> bool),
        entry!(0x00ea_b7b0, add_viewer_strings(Ptr<NiBoxBV>, Ptr, Ptr)),
        entry!(0x00ea_c1d0, scalar_deleting_destructor(Ptr<NiBoxBV>, u32) -> Ptr<NiBoxBV>),
    ]
}
