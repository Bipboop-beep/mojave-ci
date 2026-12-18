//! `NiSphereBV`: lifecycle, serialization, world-data update, sphere-triangle queries, and viewer strings.

use super::query_helpers::{
    load_f32, mm_alloc, negated_bits, op_f32, scale_point, unitize_point, DEFAULT_ZERO_POINT,
};
use crate::nimain::helpers::{
    append_viewer_text, format_viewer_string, ni_alloc, stream_io_stack, NI_SPRINTF,
};
use engine_core::prelude::*;
use engine_core::typed::leaf;
use engine_core::typed_call;

const NI_SPHERE_BV_VTABLE: u32 = 0x010f_1854;
const NI_SPHERE_BV_SIZE: u32 = 0x14;

const SPHERE_BV_FORMAT: u32 = 0x010f_18a4;
const CENTER_NAME: u32 = 0x010f_1898;
const RADIUS_FORMAT: u32 = 0x010f_1884;
const RADIUS_SCALE: u32 = 0x0101_7a40;

const SQR_DISTANCE_POINT_TRIANGLE: u32 = 0x00eb_5450;
const APPROACH_THRESHOLD: u32 = 0x0101_1d78;
const PLANE_MARGIN: u32 = 0x0101_6978;
const MINIMUM_MOTION: u32 = 0x0101_dae8;
const PSEUDODISTANCE_THRESHOLD: u32 = 0x0101_41cc;
const DERIVATIVE_TIME_STEP: u32 = 0x0101_7d00;
const SPHERE_TRI_INTERSECTOR_SIZE: u32 = 0x6c;
const INTERSECTOR_MAX_ITERATIONS: u32 = 0x20;

const BV_SLOT_TYPE: u32 = 0x0c;
const SPHERE_CENTER: u32 = 0x04;
const SPHERE_RADIUS: u32 = 0x10;
const XFORM_TRANSLATE: u32 = 0x24;
const XFORM_SCALE: u32 = 0x30;

// Typed from 00eab820
pub fn equals(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if e.vcall(other.addr(), BV_SLOT_TYPE, &args![]).u32() != 0 {
        return false;
    }
    typed_call!(
        crate::culling::FAMILY,
        0x00a9_2660,
        crate::culling::update::bound_equal(
            e,
            Ptr::new(other.addr().wrapping_add(SPHERE_CENTER)),
            Ptr::new(this.addr().wrapping_add(SPHERE_CENTER)),
        )
    )
}

// Typed from 00eab860
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, this, stream.addr())
    );
    typed_call!(
        super::FAMILY,
        0x00a6_9ac0,
        super::primitives::sphere_load_binary(
            e,
            Ptr::new(this.addr().wrapping_add(SPHERE_CENTER)),
            stream,
        )
    );
}

// Typed from 00eab880
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        crate::collision::FAMILY,
        0x00e9_cb10,
        crate::collision::bounding_volume::save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    typed_call!(
        super::FAMILY,
        0x00eb_5410,
        super::primitives::sphere_save_binary(
            e,
            Ptr::new(this.addr().wrapping_add(SPHERE_CENTER)),
            stream,
        )
    );
}

// Typed from 00eab8a0
pub fn construct(e: &mut Engine, this: Ptr, radius: f32, center: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, NI_SPHERE_BV_VTABLE);
    let x = e.mem.u32(center.addr());
    e.mem.set_u32(base + SPHERE_CENTER, x);
    let y = e.mem.u32(center.addr().wrapping_add(4));
    e.mem.set_u32(base + SPHERE_CENTER + 4, y);
    let z = e.mem.u32(center.addr().wrapping_add(8));
    e.mem
        .set_u32(base + SPHERE_RADIUS, x87_quiet_bits(radius.to_bits()));
    e.mem.set_u32(base + SPHERE_CENTER + 8, z);
    this
}

// Typed from 00eab8d0
pub fn copy(e: &mut Engine, this: Ptr, other: Ptr) {
    for offset in [4u32, 8, 0x0c, 0x10] {
        let word = e.mem.u32(other.addr().wrapping_add(offset));
        e.mem.set_u32(this.addr().wrapping_add(offset), word);
    }
}

// Typed from 00eab900
pub fn update_world_data(e: &mut Engine, this: Ptr, model: Ptr, transform: Ptr) {
    let t = transform.addr();
    let m = model.addr();
    let mut rotated = [0u32; 3];
    for (row, slot) in (0u32..).zip(rotated.iter_mut()) {
        let r = t.wrapping_add(12 * row);
        let second = x87_mul(load_f32(e, r.wrapping_add(4)), op_f32(e, m.wrapping_add(8)));
        let first = x87_mul(load_f32(e, r), op_f32(e, m.wrapping_add(4)));
        let third = x87_mul(
            load_f32(e, r.wrapping_add(8)),
            op_f32(e, m.wrapping_add(0x0c)),
        );
        *slot = x87_store32(x87_add(x87_add(second, first), third));
    }
    let scale_bits = x87_store32(load_f32(e, t.wrapping_add(XFORM_SCALE)));
    let scale = x87_load32(scale_bits);
    let scaled = [
        x87_store32(x87_mul(x87_load32(rotated[0]), scale)),
        x87_store32(x87_mul(x87_load32(rotated[1]), scale)),
        x87_store32(x87_mul(scale, x87_m32(rotated[2]))),
    ];
    let mut world = [0u32; 3];
    for (axis, slot) in (0u32..).zip(world.iter_mut()) {
        let translation = load_f32(e, t.wrapping_add(XFORM_TRANSLATE + 4 * axis));
        *slot = x87_store32(x87_add(translation, x87_m32(scaled[axis as usize])));
    }
    let base = this.addr();
    e.mem.set_u32(base + SPHERE_CENTER, world[0]);
    e.mem.set_u32(base + SPHERE_CENTER + 4, world[1]);
    e.mem.set_u32(base + SPHERE_CENTER + 8, world[2]);
    let radius = x87_mul(
        load_f32(e, m.wrapping_add(SPHERE_RADIUS)),
        op_f32(e, t.wrapping_add(XFORM_SCALE)),
    );
    e.mem.set_u32(base + SPHERE_RADIUS, x87_store32(radius));
}

// Typed from 00eac200
pub fn create(e: &mut Engine) -> Ptr {
    let block = mm_alloc(e, NI_SPHERE_BV_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    e.mem.set_u32(block, NI_SPHERE_BV_VTABLE);
    let x = e.mem.u32(DEFAULT_ZERO_POINT);
    e.mem.set_u32(block + SPHERE_CENTER, x);
    let y = e.mem.u32(DEFAULT_ZERO_POINT + 4);
    e.mem.set_u32(block + SPHERE_CENTER + 4, y);
    let z = e.mem.u32(DEFAULT_ZERO_POINT + 8);
    e.mem.set_u32(block + SPHERE_RADIUS, 1.0f32.to_bits());
    e.mem.set_u32(block + SPHERE_CENTER + 8, z);
    Ptr::new(block)
}

// Typed from 00eac240
#[allow(clippy::too_many_arguments)]
pub fn sphere_tri_test_intersect(
    e: &mut Engine,
    time: f32,
    sphere: Ptr,
    sphere_velocity: Ptr,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    triangle_velocity: Ptr,
) -> bool {
    e.with_stack(0x24 + 12 + 24 + 12, |e, frame| {
        let triangle = frame.addr();
        let segment = triangle + 0x24;
        let scratch = segment + 24;
        for axis in 0..3u32 {
            let word = e.mem.u32(first.addr().wrapping_add(4 * axis));
            e.mem.set_u32(triangle + 4 * axis, word);
        }
        for axis in 0..3u32 {
            let edge = x87_sub(
                load_f32(e, second.addr().wrapping_add(4 * axis)),
                op_f32(e, first.addr().wrapping_add(4 * axis)),
            );
            e.mem.set_u32(triangle + 0x0c + 4 * axis, x87_store32(edge));
        }
        for axis in 0..3u32 {
            let edge = x87_sub(
                load_f32(e, third.addr().wrapping_add(4 * axis)),
                op_f32(e, first.addr().wrapping_add(4 * axis)),
            );
            e.mem.set_u32(triangle + 0x18 + 4 * axis, x87_store32(edge));
        }
        let mut relative = [0u32; 3];
        for (axis, slot) in (0u32..).zip(relative.iter_mut()) {
            let offset = 4 * axis;
            let difference = x87_sub(
                load_f32(e, sphere_velocity.addr().wrapping_add(offset)),
                op_f32(e, triangle_velocity.addr().wrapping_add(offset)),
            );
            *slot = x87_store32(difference);
        }
        let mut still = true;
        for (axis, slot) in (0u32..).zip(relative.iter()) {
            let zero = load_f32(e, DEFAULT_ZERO_POINT + 4 * axis);
            if x87_load32(*slot) != zero {
                still = false;
                break;
            }
        }
        let center = sphere.addr().wrapping_add(SPHERE_CENTER);
        let squared_distance = if still {
            engine_core::typed_call!(crate::collision::FAMILY, 0x00eb_5450, crate::collision::distance::point_triangle(e, crate::word_as(center), crate::word_as(triangle), crate::word_as(scratch), crate::word_as(scratch + 4)); registers center, triangle, scratch, scratch + 4)
            .f64()
        } else {
            let scale = x87_load32(time.to_bits());
            for axis in 0..3u32 {
                let word = e.mem.u32(center.wrapping_add(4 * axis));
                e.mem.set_u32(segment + 4 * axis, word);
            }
            let x = x87_store32(x87_mul(x87_load32(relative[0]), scale));
            let y = x87_store32(x87_mul(x87_load32(relative[1]), scale));
            let z = x87_store32(x87_mul(scale, x87_load32(relative[2])));
            e.mem.set_u32(segment + 12, x);
            e.mem.set_u32(segment + 16, y);
            e.mem.set_u32(segment + 20, z);
            engine_core::typed_call!(crate::collision::FAMILY, 0x00eb_1d20, crate::collision::distance::segment_triangle(e, crate::word_as(segment), crate::word_as(triangle), crate::word_as(scratch), crate::word_as(scratch + 4), crate::word_as(scratch + 8)); registers segment, triangle, scratch, scratch + 4, scratch + 8)
            .f64()
        };
        let distance = x87_load32(x87_store32(squared_distance));
        let radius = load_f32(e, sphere.addr().wrapping_add(SPHERE_RADIUS));
        distance <= x87_mul(radius, radius)
    })
}

// Typed from 00eac3f0
#[allow(clippy::too_many_arguments)]
pub fn sphere_tri_find_intersect(
    e: &mut Engine,
    time: f32,
    sphere: Ptr,
    sphere_velocity: Ptr,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    triangle_velocity: Ptr,
    out_time: Ptr,
    out_point: Ptr,
    want_normals: bool,
    out_normal: Ptr,
    out_normal_negated: Ptr,
) -> bool {
    let sphere_base = sphere.addr();
    let radius = load_f32(e, sphere_base.wrapping_add(SPHERE_RADIUS));
    let radius_squared = x87_store32(x87_mul(radius, radius));
    e.with_stack(0x68, |e, frame| {
        let triangle = frame.addr();
        let s_out = triangle + 0x24;
        let t_out = triangle + 0x28;
        let center = triangle + 0x2c;
        let unit = triangle + 0x38;
        let result_a = triangle + 0x44;
        let result_b = triangle + 0x50;
        let velocity = triangle + 0x5c;
        for axis in 0..3u32 {
            let word = e.mem.u32(sphere_base.wrapping_add(4 + 4 * axis));
            e.mem.set_u32(center + 4 * axis, word);
            let word = e.mem.u32(first.addr().wrapping_add(4 * axis));
            e.mem.set_u32(triangle + 4 * axis, word);
        }
        for axis in 0..3u32 {
            let edge = x87_sub(
                load_f32(e, second.addr().wrapping_add(4 * axis)),
                op_f32(e, first.addr().wrapping_add(4 * axis)),
            );
            e.mem.set_u32(triangle + 0x0c + 4 * axis, x87_store32(edge));
        }
        for axis in 0..3u32 {
            let edge = x87_sub(
                load_f32(e, third.addr().wrapping_add(4 * axis)),
                op_f32(e, first.addr().wrapping_add(4 * axis)),
            );
            e.mem.set_u32(triangle + 0x18 + 4 * axis, x87_store32(edge));
        }
        let distance = e
            .call(
                SQR_DISTANCE_POINT_TRIANGLE,
                &args![center, triangle, s_out, t_out],
            )
            .f64();
        let difference = x87_store32(x87_sub(distance, x87_load32(radius_squared)));
        if x87_load32(difference) <= 0.0 {
            e.mem.set_u32(out_time.addr(), 0);
            let t = load_f32(e, t_out);
            let s = load_f32(e, s_out);
            let along_second = [
                x87_store32(x87_mul(load_f32(e, triangle + 0x18), t)),
                x87_store32(x87_mul(load_f32(e, triangle + 0x1c), t)),
                x87_store32(x87_mul(t, op_f32(e, triangle + 0x20))),
            ];
            let along_first = [
                x87_store32(x87_mul(load_f32(e, triangle + 0x0c), s)),
                x87_store32(x87_mul(load_f32(e, triangle + 0x10), s)),
                x87_store32(x87_mul(s, op_f32(e, triangle + 0x14))),
            ];
            let mut on_plane = [0u32; 3];
            for axis in 0..3u32 {
                let idx = axis as usize;
                on_plane[idx] = x87_store32(x87_add(
                    load_f32(e, triangle + 4 * axis),
                    x87_m32(along_first[idx]),
                ));
            }
            for axis in 0..3u32 {
                let idx = axis as usize;
                let point = x87_store32(x87_add(
                    x87_load32(on_plane[idx]),
                    x87_m32(along_second[idx]),
                ));
                e.mem
                    .set_u32(out_point.addr().wrapping_add(4 * axis), point);
            }
            if !want_normals {
                return true;
            }
            let normal = typed_call!(
                super::FAMILY,
                0x00eb_3830,
                super::primitives::trigon_get_normal(e, Ptr::new(triangle), Ptr::new(result_a))
            )
            .addr();
            for axis in 0..3u32 {
                let word = e.mem.u32(normal.wrapping_add(4 * axis));
                e.mem
                    .set_u32(out_normal_negated.addr().wrapping_add(4 * axis), word);
            }
            for axis in 0..3u32 {
                let word = e.mem.u32(out_normal_negated.addr().wrapping_add(4 * axis));
                e.mem
                    .set_u32(out_normal.addr().wrapping_add(4 * axis), negated_bits(word));
            }
            return true;
        }

        let mut moving = [0u32; 3];
        for (axis, slot) in (0u32..).zip(moving.iter_mut()) {
            let offset = 4 * axis;
            let difference = x87_sub(
                load_f32(e, sphere_velocity.addr().wrapping_add(offset)),
                op_f32(e, triangle_velocity.addr().wrapping_add(offset)),
            );
            *slot = x87_store32(difference);
            e.mem.set_u32(velocity + offset, *slot);
        }
        let (vx, vy, vz) = (
            x87_load32(moving[0]),
            x87_load32(moving[1]),
            x87_load32(moving[2]),
        );
        let speed_squared = x87_store32(x87_add(
            x87_add(x87_mul(vx, vx), x87_mul(vy, vy)),
            x87_mul(vz, vz),
        ));
        let motion = x87_mul(x87_load32(speed_squared), x87_m32(time.to_bits()));
        if motion <= e.mem.f64(MINIMUM_MOTION) {
            return false;
        }
        let edge0 = [
            load_f32(e, triangle + 0x0c),
            load_f32(e, triangle + 0x10),
            load_f32(e, triangle + 0x14),
        ];
        let edge1 = [
            load_f32(e, triangle + 0x18),
            load_f32(e, triangle + 0x1c),
            load_f32(e, triangle + 0x20),
        ];
        let normal = [
            x87_store32(x87_sub(
                x87_mul(edge0[1], edge1[2]),
                x87_mul(edge0[2], edge1[1]),
            )),
            x87_store32(x87_sub(
                x87_mul(edge0[2], edge1[0]),
                x87_mul(edge0[0], edge1[2]),
            )),
            x87_store32(x87_sub(
                x87_mul(edge0[0], edge1[1]),
                x87_mul(edge0[1], edge1[0]),
            )),
        ];
        for (axis, word) in (0u32..).zip(normal.iter()) {
            e.mem.set_u32(unit + 4 * axis, negated_bits(*word));
        }
        let (a, b, c) = (
            load_f32(e, unit),
            load_f32(e, unit + 4),
            load_f32(e, unit + 8),
        );
        let (cx, cy, cz) = (
            op_f32(e, center),
            load_f32(e, center + 4),
            load_f32(e, center + 8),
        );
        let center_distance = x87_store32(x87_add(
            x87_mul(cz, c),
            x87_add(x87_mul(cy, b), x87_mul(a, cx)),
        ));
        let vertex_distance = x87_store32(x87_add(
            x87_add(
                x87_mul(a, op_f32(e, first.addr())),
                x87_mul(load_f32(e, first.addr().wrapping_add(4)), b),
            ),
            x87_mul(c, op_f32(e, first.addr().wrapping_add(8))),
        ));
        let plane_distance = x87_store32(x87_sub(
            x87_load32(center_distance),
            x87_m32(vertex_distance),
        ));
        let plane_distance = x87_load32(plane_distance);
        let distance_squared = x87_mul(plane_distance, plane_distance);
        let normal_squared = x87_store32(x87_add(
            x87_add(x87_mul(a, a), x87_mul(b, b)),
            x87_mul(c, c),
        ));
        let reach = x87_store32(x87_mul(
            x87_load32(radius_squared),
            x87_load32(normal_squared),
        ));
        if x87_load32(reach) < distance_squared {
            unitize_point(e, unit);
            let u = [
                load_f32(e, unit),
                load_f32(e, unit + 4),
                load_f32(e, unit + 8),
            ];
            let speed = x87_add(
                x87_add(
                    x87_mul(u[0], op_f32(e, velocity)),
                    x87_mul(u[1], op_f32(e, velocity + 4)),
                ),
                x87_mul(u[2], op_f32(e, velocity + 8)),
            );
            let speed = x87_load32(x87_store32(speed));
            let threshold = op_f32(e, APPROACH_THRESHOLD);
            let against = x87_load32(vertex_distance) < x87_load32(center_distance);
            if against {
                if speed >= threshold {
                    return false;
                }
            } else if speed <= threshold {
                return false;
            }
            let radius_bits = x87_quiet_bits(e.mem.u32(sphere_base.wrapping_add(SPHERE_RADIUS)));
            let scaled = scale_point(e, result_a, radius_bits, unit);
            let mut contact = [0u32; 3];
            for (axis, slot) in (0u32..).zip(contact.iter_mut()) {
                let offset = 4 * axis;
                *slot = if against {
                    x87_store32(x87_sub(
                        load_f32(e, center + offset),
                        op_f32(e, scaled.wrapping_add(offset)),
                    ))
                } else {
                    x87_store32(x87_add(
                        load_f32(e, scaled.wrapping_add(offset)),
                        op_f32(e, center + offset),
                    ))
                };
            }
            let unit_x = load_f32(e, unit);
            let unit_y = load_f32(e, unit + 4);
            let unit_z = load_f32(e, unit + 8);
            let plane_constant = x87_store32(x87_add(
                x87_add(
                    x87_mul(unit_x, op_f32(e, first.addr())),
                    x87_mul(load_f32(e, first.addr().wrapping_add(4)), unit_y),
                ),
                x87_mul(unit_z, op_f32(e, first.addr().wrapping_add(8))),
            ));
            let margin = x87_add(x87_load32(plane_constant), e.mem.f64(PLANE_MARGIN));
            let contact_height = x87_load32(x87_store32(x87_add(
                x87_add(
                    x87_mul(unit_y, x87_load32(contact[1])),
                    x87_mul(unit_x, x87_load32(contact[0])),
                ),
                x87_mul(unit_z, x87_m32(contact[2])),
            )));
            if contact_height > margin {
                let time_bits = x87_quiet_bits(time.to_bits());
                let travelled = scale_point(e, result_b, time_bits, velocity);
                for (axis, word) in (0u32..).zip(contact.iter()) {
                    let offset = 4 * axis;
                    let moved = x87_store32(x87_add(
                        load_f32(e, travelled.wrapping_add(offset)),
                        x87_m32(*word),
                    ));
                    e.mem.set_u32(result_a + offset, moved);
                }
                let height = typed_call!(
                    leaf::FAMILY,
                    0x004b_6190,
                    leaf::point3_dot(e, unit, result_a)
                )
                .into_ret()
                .f64();
                if height > margin {
                    return false;
                }
            }
        }

        e.with_stack(SPHERE_TRI_INTERSECTOR_SIZE, |e, intersector| {
            let maximum_time = x87_quiet_bits(time.to_bits());
            let derivative_step = x87_quiet_bits(e.mem.u32(DERIVATIVE_TIME_STEP));
            let threshold = x87_quiet_bits(e.mem.u32(PSEUDODISTANCE_THRESHOLD));
            engine_core::typed_call!(crate::collision::FAMILY, 0x00eb_5e30, crate::collision::intersector_ctors::sphere_tri_construct(e, crate::word_as(intersector), crate::word_as(sphere), crate::word_as(first), crate::word_as(second), crate::word_as(third), crate::word_as(maximum_time), crate::word_as(derivative_step), crate::word_as(threshold), crate::word_as(INTERSECTOR_MAX_ITERATIONS)));
            typed_call!(
                super::FAMILY,
                0x00ea_e7a0,
                super::intersector_base::find(e, intersector, sphere_velocity, triangle_velocity)
            );
            let contact_time = typed_call!(
                super::FAMILY,
                0x00ea_e6f0,
                super::intersector_base::contact_time(e, intersector)
            );
            e.mem.set_u32(out_time.addr(), x87_store32(contact_time));
            let kind = engine_core::typed_call!(crate::shader::FAMILY, 0x00be_0aa0, crate::shader::program_creator_hlsl::get_code(e, crate::word_as(intersector)); registers intersector).u32();
            if kind != 3 && kind != 2 {
                engine_core::typed_call!(crate::collision::FAMILY, 0x00ea_e6d0, crate::collision::intersector_ctors::intersector_destruct(e, crate::word_as(intersector)));
                return false;
            }
            let point = typed_call!(
                super::FAMILY,
                0x00ea_e700,
                super::intersector_base::contact_point(e, intersector)
            )
            .addr();
            for axis in 0..3u32 {
                let word = e.mem.u32(point.wrapping_add(4 * axis));
                e.mem.set_u32(out_point.addr().wrapping_add(4 * axis), word);
            }
            if want_normals {
                let normal = typed_call!(
                    super::FAMILY,
                    0x00ea_e710,
                    super::intersector_base::contact_normal(e, intersector)
                )
                .addr();
                for axis in 0..3u32 {
                    let word = e.mem.u32(normal.wrapping_add(4 * axis));
                    e.mem
                        .set_u32(out_normal.addr().wrapping_add(4 * axis), word);
                }
                for axis in 0..3u32 {
                    let word = e.mem.u32(out_normal.addr().wrapping_add(4 * axis));
                    e.mem.set_u32(
                        out_normal_negated.addr().wrapping_add(4 * axis),
                        negated_bits(word),
                    );
                }
            }
            engine_core::typed_call!(crate::collision::FAMILY, 0x00ea_e6d0, crate::collision::intersector_ctors::intersector_destruct(e, crate::word_as(intersector)));
            true
        })
    })
}

// Typed from 00eacac0
pub fn clone(e: &mut Engine, this: Ptr) -> Ptr {
    let block = mm_alloc(e, NI_SPHERE_BV_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    e.mem.set_u32(block, NI_SPHERE_BV_VTABLE);
    for offset in [4u32, 8, 0x0c, 0x10] {
        let word = e.mem.u32(this.addr().wrapping_add(offset));
        e.mem.set_u32(block.wrapping_add(offset), word);
    }
    Ptr::new(block)
}

// Typed from 00eacb00
pub fn load_legacy_from_stream(e: &mut Engine, stream: Ptr) -> Ptr {
    e.with_stack(12 * 3 + 12, |e, blocks| {
        let center = blocks.addr();
        for offset in [0u32, 12, 24] {
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_9be0,
                crate::nimain::color::color_load_binary(e, Ptr::new(center + offset), stream)
            );
        }
        let floats = center + 36;
        for index in 0..3u32 {
            stream_io_stack(e, stream, false, floats + 4 * index, 4);
        }
        let block = mm_alloc(e, NI_SPHERE_BV_SIZE);
        if block == 0 {
            return Ptr::NULL;
        }
        e.mem.set_u32(block, NI_SPHERE_BV_VTABLE);
        let radius = x87_quiet_bits(e.mem.u32(floats + 8));
        let x = e.mem.u32(center);
        e.mem.set_u32(block + SPHERE_CENTER, x);
        let y = e.mem.u32(center + 4);
        e.mem.set_u32(block + SPHERE_CENTER + 4, y);
        let z = e.mem.u32(center + 8);
        e.mem.set_u32(block + SPHERE_RADIUS, radius);
        e.mem.set_u32(block + SPHERE_CENTER + 8, z);
        Ptr::new(block)
    })
}

// Typed from 00eacbe0
pub fn add_viewer_strings(e: &mut Engine, this: Ptr, name: Ptr, strings: Ptr) {
    let line = format_viewer_string(e, name, 0x0d, Some(SPHERE_BV_FORMAT));
    append_viewer_text(e, strings, line.addr());
    let center = typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9af0,
        crate::nimain::point3::get_viewer_string(
            e,
            Ptr::new(this.addr().wrapping_add(SPHERE_CENTER)),
            Ptr::new(CENTER_NAME),
        )
    )
    .addr();
    append_viewer_text(e, strings, center);
    let size = u32::try_from(e.mem.cstr(name.addr()).len())
        .unwrap_or(u32::MAX)
        .wrapping_add(0x1e);
    let line = ni_alloc(e, size);
    let scale = e.mem.f64(RADIUS_SCALE);
    let radius = load_f32(e, this.addr().wrapping_add(SPHERE_RADIUS));
    let scaled = x87_mul(radius, scale);
    let whole = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, scaled)
    );
    let truncated = i32::from_ne_bytes(crate::crt::low_word(whole).to_ne_bytes());
    let value = x87_div(f64::from(truncated), scale);
    e.call(NI_SPRINTF, &args![line, size, RADIUS_FORMAT, value]);
    append_viewer_text(e, strings, line);
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ea_b820, equals(Ptr, Ptr) -> bool),
        entry!(0x00ea_b860, load_binary(Ptr, Ptr)),
        entry!(0x00ea_b880, save_binary(Ptr, Ptr)),
        entry!(0x00ea_b8a0, construct(Ptr, f32, Ptr) -> Ptr),
        entry!(0x00ea_b8d0, copy(Ptr, Ptr)),
        entry!(0x00ea_b900, update_world_data(Ptr, Ptr, Ptr)),
        entry!(0x00ea_c200, create() -> Ptr),
        entry!(
            0x00ea_c240,
            sphere_tri_test_intersect(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> bool
        ),
        entry!(
            0x00ea_c3f0,
            sphere_tri_find_intersect(
                f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, bool, Ptr, Ptr
            ) -> bool
        ),
        entry!(0x00ea_cac0, clone(Ptr) -> Ptr),
        entry!(0x00ea_cb00, load_legacy_from_stream(Ptr) -> Ptr),
        entry!(0x00ea_cbe0, add_viewer_strings(Ptr, Ptr, Ptr)),
    ]
}
