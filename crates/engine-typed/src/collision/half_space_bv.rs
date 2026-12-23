//! `NiHalfSpaceBV`: lifecycle, plane updates, serialization, test/find collision queries, and viewer strings.

use super::query_helpers::{
    abs_bits, add_points, copy_point, diff_point, load_f32, load_f64, mm_alloc, negated_bits,
    op_f32, point_times_scalar, product_f32, scale_point, sum3_bits, write_point,
    DEFAULT_ZERO_POINT, HALF_DOUBLE,
};
use crate::nimain::helpers::{append_viewer_text, format_viewer_string};
use engine_core::prelude::*;
use engine_core::typed_call;

const NI_HALF_SPACE_BV_VTABLE: u32 = 0x010f_1728;
const NI_HALF_SPACE_BV_SIZE: u32 = 0x20;
const HALF_SPACE_BV_TYPE: u32 = 5;
const HALF_SPACE_BV_FORMAT: u32 = 0x010f_1758;
const DEFAULT_NORMAL: u32 = 0x011a_9478;
const OPPOSITE_NORMALS_LIMIT: u32 = 0x010c_b650;
const AXIS_THRESHOLD: u32 = 0x0101_7d00;
const END_MARGIN: u32 = 0x0101_7cf8;

const FIELD_PLANE: u32 = 0x04;
const FIELD_CONSTANT: u32 = 0x10;
const FIELD_CENTER: u32 = 0x14;
const BV_SLOT_LOAD_BINARY: u32 = 0x00;
const BV_SLOT_TYPE: u32 = 0x0c;

fn plane_distance(e: &Engine, plane_volume: u32, dot: u32) -> u32 {
    x87_store32(x87_sub(
        x87_load32(dot),
        op_f32(e, plane_volume.wrapping_add(FIELD_CONSTANT)),
    ))
}

fn plane_normals(e: &mut Engine, half_space: u32, first_normal: u32, second_normal: u32) {
    for offset in [0u32, 4, 8] {
        let word = e.mem.u32(half_space.wrapping_add(FIELD_PLANE + offset));
        e.mem.set_u32(second_normal.wrapping_add(offset), word);
    }
    let negated =
        [0u32, 4, 8].map(|offset| negated_bits(e.mem.u32(second_normal.wrapping_add(offset))));
    write_point(e, first_normal, negated);
}

fn reaches_in_time(time: u32, distance: f64, reach: f64, speed: u32) -> bool {
    let speed = x87_load32(speed);
    if speed <= 0.0 {
        return false;
    }
    reach <= x87_add(distance, x87_mul(speed, x87_m32(time)))
}

fn finish_sphere_contact_point(
    e: &mut Engine,
    sphere: u32,
    sphere_velocity: u32,
    out_time: u32,
    out_point: u32,
    second_normal: u32,
) {
    let radius = load_f32(e, sphere.wrapping_add(0x10));
    let reach = [
        x87_store32(x87_mul(radius, op_f32(e, second_normal))),
        x87_store32(x87_mul(load_f32(e, second_normal.wrapping_add(4)), radius)),
        x87_store32(x87_mul(radius, op_f32(e, second_normal.wrapping_add(8)))),
    ];
    let contact = load_f32(e, out_time);
    let motion = [
        x87_store32(x87_mul(load_f32(e, sphere_velocity), contact)),
        x87_store32(x87_mul(contact, op_f32(e, sphere_velocity.wrapping_add(4)))),
        x87_store32(x87_mul(contact, op_f32(e, sphere_velocity.wrapping_add(8)))),
    ];
    let moved = [
        x87_store32(x87_add(
            x87_load32(motion[0]),
            op_f32(e, sphere.wrapping_add(4)),
        )),
        x87_store32(x87_add(
            load_f32(e, sphere.wrapping_add(8)),
            x87_m32(motion[1]),
        )),
        x87_store32(x87_add(
            load_f32(e, sphere.wrapping_add(0x0c)),
            x87_m32(motion[2]),
        )),
    ];
    for axis in 0..3u32 {
        let idx = axis as usize;
        let point = x87_store32(x87_add(x87_load32(moved[idx]), x87_m32(reach[idx])));
        e.mem.set_u32(out_point.wrapping_add(4 * axis), point);
    }
}

fn push_along_axis(e: &mut Engine, box_volume: u32, out: u32, axis: u32, add: bool) {
    let a = box_volume.wrapping_add(0x10 + 12 * axis);
    let extent = x87_load32(x87_quiet_bits(
        e.mem.u32(box_volume.wrapping_add(0x34 + 4 * axis)),
    ));
    if add {
        let offset = [
            x87_store32(x87_mul(load_f32(e, a), extent)),
            x87_store32(x87_mul(load_f32(e, a.wrapping_add(4)), extent)),
            x87_store32(x87_mul(extent, op_f32(e, a.wrapping_add(8)))),
        ];
        for component in 0..2u32 {
            let slot = out.wrapping_add(4 * component);
            let sum = x87_store32(x87_add(
                load_f32(e, slot),
                x87_m32(offset[component as usize]),
            ));
            e.mem.set_u32(slot, sum);
        }
        let slot = out.wrapping_add(8);
        let sum = x87_store32(x87_add(x87_load32(offset[2]), op_f32(e, slot)));
        e.mem.set_u32(slot, sum);
    } else {
        let offset = [
            x87_store32(x87_mul(extent, op_f32(e, a))),
            x87_store32(x87_mul(load_f32(e, a.wrapping_add(4)), extent)),
            x87_store32(x87_mul(extent, op_f32(e, a.wrapping_add(8)))),
        ];
        for component in 0..3u32 {
            let slot = out.wrapping_add(4 * component);
            let rest = x87_store32(x87_sub(
                load_f32(e, slot),
                x87_m32(offset[component as usize]),
            ));
            e.mem.set_u32(slot, rest);
        }
    }
}

// Typed from 00e9e670
pub fn type_id(_e: &mut Engine, _this: Ptr) -> u32 {
    HALF_SPACE_BV_TYPE
}

// Typed from 00e9cb50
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
            Ptr::new(this.addr().wrapping_add(FIELD_PLANE)),
            stream,
        )
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9be0,
        crate::nimain::color::color_load_binary(
            e,
            Ptr::new(this.addr().wrapping_add(FIELD_CENTER)),
            stream,
        )
    );
}

// Typed from 00e9cb80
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
            Ptr::new(this.addr().wrapping_add(FIELD_PLANE)),
            stream,
        )
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_9780,
        crate::nimain::color::color_save_binary(
            e,
            Ptr::new(this.addr().wrapping_add(FIELD_CENTER)),
            stream,
        )
    );
}

// Typed from 00e9cbb0
pub fn set_plane(e: &mut Engine, this: Ptr, plane: Ptr) {
    let p = plane.addr();
    let constant = load_f32(e, p.wrapping_add(0x0c));
    e.with_stack(12, |e, normal| {
        copy_point(e, normal.addr(), p);
        let length = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_7910,
            crate::cell_refs::tes::ni_point3_unitize_get_length(e, normal.cast());
            registers normal
        )
        .f64();
        let quotient = x87_store32(x87_div(constant, length));
        let base = this.addr();
        let x = e.mem.u32(normal.addr());
        e.mem.set_u32(base + FIELD_PLANE, x);
        let y = e.mem.u32(normal.addr() + 4);
        e.mem.set_u32(base + FIELD_PLANE + 4, y);
        let z = e.mem.u32(normal.addr() + 8);
        e.mem.set_u32(base + FIELD_PLANE + 8, z);
        e.mem
            .set_u32(base + FIELD_CONSTANT, x87_quiet_bits(quotient));
    });
}

// Typed from 00e9cc10
pub fn copy(e: &mut Engine, this: Ptr, other: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00e9_cbb0,
        set_plane(e, this, Ptr::new(other.addr().wrapping_add(FIELD_PLANE)))
    );
}

// Typed from 00e9cc20
pub fn equals(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if e.vcall(other.addr(), BV_SLOT_TYPE, &args![]).u32() != HALF_SPACE_BV_TYPE {
        return false;
    }
    typed_call!(
        crate::culling::FAMILY,
        0x00a9_2660,
        crate::culling::update::bound_equal(
            e,
            Ptr::new(other.addr().wrapping_add(FIELD_PLANE)),
            Ptr::new(this.addr().wrapping_add(FIELD_PLANE)),
        )
    )
}

// Typed from 00e9cc60
pub fn update_world_data(e: &mut Engine, this: Ptr, model: Ptr, transform: Ptr) {
    let t = transform.addr();
    let m = model.addr();
    let mut normal = [0u32; 3];
    for (row, slot) in (0u32..).zip(normal.iter_mut()) {
        let r = t.wrapping_add(12 * row);
        *slot = sum3_bits([
            product_f32(e, r.wrapping_add(4), m.wrapping_add(8)),
            product_f32(e, r, m.wrapping_add(4)),
            product_f32(e, r.wrapping_add(8), m.wrapping_add(0x0c)),
        ]);
    }
    let along = sum3_bits([
        x87_mul(load_f32(e, t.wrapping_add(0x28)), x87_m32(normal[1])),
        x87_mul(load_f32(e, t.wrapping_add(0x24)), x87_m32(normal[0])),
        x87_mul(load_f32(e, t.wrapping_add(0x2c)), x87_m32(normal[2])),
    ]);
    let scaled = product_f32(e, t.wrapping_add(0x30), m.wrapping_add(0x10));
    let constant = x87_store32(x87_add(x87_load32(along), scaled));
    let base = this.addr();
    e.mem.set_u32(base + FIELD_PLANE, normal[0]);
    e.mem.set_u32(base + FIELD_PLANE + 4, normal[1]);
    e.mem.set_u32(base + FIELD_PLANE + 8, normal[2]);
    e.mem
        .set_u32(base + FIELD_CONSTANT, x87_quiet_bits(constant));
}

// Typed from 00e9cd10
pub fn test_sphere(
    e: &mut Engine,
    time: f32,
    half_space: Ptr,
    velocity: Ptr,
    sphere: Ptr,
    sphere_velocity: Ptr,
) -> bool {
    let n = half_space.addr();
    let c = sphere.addr();
    let dot = sum3_bits([
        product_f32(e, c.wrapping_add(8), n.wrapping_add(8)),
        product_f32(e, c.wrapping_add(4), n.wrapping_add(4)),
        product_f32(e, c.wrapping_add(0x0c), n.wrapping_add(0x0c)),
    ]);
    let distance = x87_load32(plane_distance(e, n, dot));
    let reach = x87_load32(negated_bits(e.mem.u32(c.wrapping_add(0x10))));
    if reach <= distance {
        return true;
    }
    let relative = diff_point(e, sphere_velocity.addr(), velocity.addr());
    let speed = sum3_bits([
        x87_mul(load_f32(e, n.wrapping_add(8)), x87_m32(relative[1])),
        x87_mul(x87_load32(relative[0]), op_f32(e, n.wrapping_add(4))),
        x87_mul(load_f32(e, n.wrapping_add(0x0c)), x87_m32(relative[2])),
    ]);
    reaches_in_time(time.to_bits(), distance, reach, speed)
}

// Typed from 00e9cde0
pub fn test_box(
    e: &mut Engine,
    time: f32,
    half_space: Ptr,
    velocity: Ptr,
    box_volume: Ptr,
    box_velocity: Ptr,
) -> bool {
    let n = half_space.addr();
    let b = box_volume.addr();
    let mut projected = [0u32; 3];
    for (axis, slot) in (0u32..).zip(projected.iter_mut()) {
        let a = b.wrapping_add(0x10 + 12 * axis);
        let along = sum3_bits([
            product_f32(e, a.wrapping_add(4), n.wrapping_add(8)),
            product_f32(e, a, n.wrapping_add(4)),
            product_f32(e, a.wrapping_add(8), n.wrapping_add(0x0c)),
        ]);
        *slot = x87_store32(x87_mul(
            x87_load32(along),
            op_f32(e, b.wrapping_add(0x34 + 4 * axis)),
        ));
    }
    let first = abs_bits(projected[1]);
    let second = abs_bits(projected[0]);
    let third = abs_bits(projected[2]);
    let extent = x87_store32(x87_add(
        x87_add(x87_load32(first), x87_m32(second)),
        x87_m32(third),
    ));
    let dot = sum3_bits([
        product_f32(e, b.wrapping_add(8), n.wrapping_add(8)),
        product_f32(e, b.wrapping_add(4), n.wrapping_add(4)),
        product_f32(e, b.wrapping_add(0x0c), n.wrapping_add(0x0c)),
    ]);
    let distance = x87_load32(plane_distance(e, n, dot));
    let reach = x87_load32(negated_bits(extent));
    if reach <= distance {
        return true;
    }
    let relative = diff_point(e, box_velocity.addr(), velocity.addr());
    let speed = sum3_bits([
        x87_mul(load_f32(e, n.wrapping_add(8)), x87_m32(relative[1])),
        x87_mul(x87_load32(relative[0]), op_f32(e, n.wrapping_add(4))),
        x87_mul(x87_load32(relative[2]), op_f32(e, n.wrapping_add(0x0c))),
    ]);
    reaches_in_time(time.to_bits(), distance, reach, speed)
}

// Typed from 00e9cf50
pub fn test_capsule(
    e: &mut Engine,
    time: f32,
    half_space: Ptr,
    velocity: Ptr,
    capsule: Ptr,
    capsule_velocity: Ptr,
) -> bool {
    let n = half_space.addr();
    let c = capsule.addr();
    let dot = sum3_bits([
        product_f32(e, c.wrapping_add(0x24), n.wrapping_add(8)),
        product_f32(e, c.wrapping_add(0x20), n.wrapping_add(4)),
        product_f32(e, c.wrapping_add(0x28), n.wrapping_add(0x0c)),
    ]);
    let start = x87_load32(plane_distance(e, n, dot));
    let reach = x87_load32(negated_bits(e.mem.u32(c.wrapping_add(0x38))));
    if reach <= start {
        return true;
    }
    let along = sum3_bits([
        product_f32(e, c.wrapping_add(0x30), n.wrapping_add(8)),
        product_f32(e, c.wrapping_add(0x2c), n.wrapping_add(4)),
        product_f32(e, c.wrapping_add(0x34), n.wrapping_add(0x0c)),
    ]);
    let end = x87_load32(x87_store32(x87_add(x87_load32(along), start)));
    if end >= reach {
        return true;
    }
    let relative = diff_point(e, capsule_velocity.addr(), velocity.addr());
    let speed = x87_load32(sum3_bits([
        x87_mul(load_f32(e, n.wrapping_add(8)), x87_m32(relative[1])),
        x87_mul(x87_load32(relative[0]), op_f32(e, n.wrapping_add(4))),
        x87_mul(load_f32(e, n.wrapping_add(0x0c)), x87_m32(relative[2])),
    ]));
    if speed <= 0.0 {
        return false;
    }
    let moved = x87_add(
        x87_mul(speed, x87_m32(time.to_bits())),
        op_f32(e, c.wrapping_add(0x38)),
    );
    let limit = x87_load32(x87_store32(-moved));
    limit <= start || end >= limit
}

// Typed from 00e9d070
pub fn test_half_space(
    e: &mut Engine,
    time: f32,
    half_space: Ptr,
    velocity: Ptr,
    other: Ptr,
    other_velocity: Ptr,
) -> bool {
    let a = half_space.addr();
    let b = other.addr();
    let dot = sum3_bits([
        product_f32(e, b.wrapping_add(8), a.wrapping_add(8)),
        product_f32(e, a.wrapping_add(4), b.wrapping_add(4)),
        product_f32(e, b.wrapping_add(0x0c), a.wrapping_add(0x0c)),
    ]);
    if x87_load32(dot) > e.mem.f64(OPPOSITE_NORMALS_LIMIT) {
        return true;
    }
    let own_constant = load_f32(e, a.wrapping_add(FIELD_CONSTANT));
    if -load_f32(e, b.wrapping_add(FIELD_CONSTANT)) >= own_constant {
        return true;
    }
    let relative = diff_point(e, other_velocity.addr(), velocity.addr());
    let speed = x87_load32(sum3_bits([
        x87_mul(load_f32(e, a.wrapping_add(4)), x87_m32(relative[0])),
        x87_mul(load_f32(e, a.wrapping_add(8)), x87_m32(relative[1])),
        x87_mul(load_f32(e, a.wrapping_add(0x0c)), x87_m32(relative[2])),
    ]));
    if speed <= 0.0 {
        return false;
    }
    let constant = load_f32(e, a.wrapping_add(FIELD_CONSTANT));
    let moved = x87_mul(speed, x87_load32(time.to_bits()));
    let other_constant = load_f32(e, b.wrapping_add(FIELD_CONSTANT));
    constant <= x87_sub(moved, other_constant)
}

// Typed from 00e9d150
#[allow(clippy::too_many_arguments)]
pub fn test_triangle(
    e: &mut Engine,
    time: f32,
    half_space: Ptr,
    velocity: Ptr,
    vertex0: Ptr,
    vertex1: Ptr,
    vertex2: Ptr,
    triangle_velocity: Ptr,
) -> bool {
    let n = half_space.addr();
    let distance = |e: &Engine, p: u32| {
        let dot = sum3_bits([
            product_f32(e, p.wrapping_add(4), n.wrapping_add(8)),
            product_f32(e, p, n.wrapping_add(4)),
            product_f32(e, p.wrapping_add(8), n.wrapping_add(0x0c)),
        ]);
        x87_load32(plane_distance(e, n, dot))
    };
    let first = distance(e, vertex0.addr());
    if first >= 0.0 {
        return true;
    }
    let second = distance(e, vertex1.addr());
    if second >= 0.0 {
        return true;
    }
    let third = distance(e, vertex2.addr());
    if third >= 0.0 {
        return true;
    }
    let relative = diff_point(e, triangle_velocity.addr(), velocity.addr());
    let speed = x87_load32(sum3_bits([
        x87_mul(load_f32(e, n.wrapping_add(8)), x87_m32(relative[1])),
        x87_mul(load_f32(e, n.wrapping_add(4)), x87_m32(relative[0])),
        x87_mul(load_f32(e, n.wrapping_add(0x0c)), x87_m32(relative[2])),
    ]));
    if speed <= 0.0 {
        return false;
    }
    let moved = x87_load32(x87_store32(x87_mul(speed, -x87_load32(time.to_bits()))));
    moved <= first || second >= moved || moved <= third
}

// Typed from 00e9d2c0
#[allow(clippy::too_many_arguments)]
pub fn find_sphere(
    e: &mut Engine,
    time: f32,
    half_space: Ptr,
    velocity: Ptr,
    sphere: Ptr,
    sphere_velocity: Ptr,
    out_time: Ptr,
    out_point: Ptr,
    calculate_normals: bool,
    first_normal: Ptr,
    second_normal: Ptr,
) -> bool {
    let n = half_space.addr();
    let c = sphere.addr();
    let dot = sum3_bits([
        product_f32(e, c.wrapping_add(8), n.wrapping_add(8)),
        product_f32(e, n.wrapping_add(4), c.wrapping_add(4)),
        product_f32(e, c.wrapping_add(0x0c), n.wrapping_add(0x0c)),
    ]);
    let distance = x87_load32(plane_distance(e, n, dot));
    let reach = x87_load32(negated_bits(e.mem.u32(c.wrapping_add(0x10))));
    if reach <= distance {
        e.mem.set_u32(out_time.addr(), 0);
        let offset = [
            x87_store32(x87_mul(load_f32(e, n.wrapping_add(4)), distance)),
            x87_store32(x87_mul(load_f32(e, n.wrapping_add(8)), distance)),
            x87_store32(x87_mul(distance, op_f32(e, n.wrapping_add(0x0c)))),
        ];
        let mut point = [0u32; 3];
        for (axis, slot) in (0u32..).zip(point.iter_mut()) {
            *slot = x87_store32(x87_sub(
                load_f32(e, c.wrapping_add(4 + 4 * axis)),
                x87_m32(offset[axis as usize]),
            ));
        }
        write_point(e, out_point.addr(), point);
        if calculate_normals {
            plane_normals(e, n, first_normal.addr(), second_normal.addr());
        }
        return true;
    }
    let relative = diff_point(e, sphere_velocity.addr(), velocity.addr());
    let speed = x87_load32(sum3_bits([
        x87_mul(load_f32(e, n.wrapping_add(4)), x87_m32(relative[0])),
        x87_mul(load_f32(e, n.wrapping_add(8)), x87_m32(relative[1])),
        x87_mul(load_f32(e, n.wrapping_add(0x0c)), x87_m32(relative[2])),
    ]));
    if speed <= 0.0 {
        return false;
    }
    let moved = x87_add(x87_mul(speed, x87_m32(time.to_bits())), distance);
    if !PartialOrd::ge(&moved, &reach) {
        return false;
    }
    let total = x87_add(distance, load_f32(e, c.wrapping_add(0x10)));
    let contact = x87_store32(-x87_div(total, speed));
    e.mem.set_u32(out_time.addr(), contact);
    if calculate_normals {
        plane_normals(e, n, first_normal.addr(), second_normal.addr());
    }
    finish_sphere_contact_point(
        e,
        c,
        sphere_velocity.addr(),
        out_time.addr(),
        out_point.addr(),
        second_normal.addr(),
    );
    true
}

// Typed from 00e9d540
#[allow(clippy::too_many_arguments)]
pub fn find_box(
    e: &mut Engine,
    time: f32,
    half_space: Ptr,
    velocity: Ptr,
    box_volume: Ptr,
    box_velocity: Ptr,
    out_time: Ptr,
    out_point: Ptr,
    calculate_normals: bool,
    first_normal: Ptr,
    second_normal: Ptr,
) -> bool {
    let n = half_space.addr();
    let b = box_volume.addr();
    let axis_dot = |e: &Engine, axis: u32, swapped: bool| {
        let a = b.wrapping_add(0x10 + 12 * axis);
        let middle = if swapped {
            product_f32(e, a, n.wrapping_add(4))
        } else {
            product_f32(e, n.wrapping_add(4), a)
        };
        let along = sum3_bits([
            product_f32(e, a.wrapping_add(4), n.wrapping_add(8)),
            middle,
            product_f32(e, a.wrapping_add(8), n.wrapping_add(0x0c)),
        ]);
        x87_store32(x87_mul(
            x87_load32(along),
            op_f32(e, b.wrapping_add(0x34 + 4 * axis)),
        ))
    };
    let projected = [
        axis_dot(e, 0, false),
        axis_dot(e, 1, false),
        axis_dot(e, 2, true),
    ];
    let magnitude1 = abs_bits(projected[1]);
    let first = x87_load32(projected[0]);
    let magnitude0 = x87_load32(x87_store32(first.abs()));
    let magnitude2 = abs_bits(projected[2]);
    let extent = x87_load32(x87_store32(x87_add(
        x87_add(magnitude0, x87_m32(magnitude1)),
        x87_m32(magnitude2),
    )));
    let dot = sum3_bits([
        product_f32(e, b.wrapping_add(8), n.wrapping_add(8)),
        product_f32(e, n.wrapping_add(4), b.wrapping_add(4)),
        product_f32(e, b.wrapping_add(0x0c), n.wrapping_add(0x0c)),
    ]);
    let distance = x87_load32(plane_distance(e, n, dot));
    let reach = x87_load32(x87_store32(-extent));
    if reach <= distance {
        e.mem.set_u32(out_time.addr(), 0);
        let offset = [
            x87_store32(x87_mul(load_f32(e, n.wrapping_add(4)), distance)),
            x87_store32(x87_mul(load_f32(e, n.wrapping_add(8)), distance)),
            x87_store32(x87_mul(distance, op_f32(e, n.wrapping_add(0x0c)))),
        ];
        let mut point = [0u32; 3];
        for (axis, slot) in (0u32..).zip(point.iter_mut()) {
            *slot = x87_store32(x87_sub(
                load_f32(e, b.wrapping_add(4 + 4 * axis)),
                x87_m32(offset[axis as usize]),
            ));
        }
        write_point(e, out_point.addr(), point);
        if calculate_normals {
            plane_normals(e, n, first_normal.addr(), second_normal.addr());
        }
        return true;
    }
    let relative = diff_point(e, box_velocity.addr(), velocity.addr());
    let speed = x87_load32(sum3_bits([
        x87_mul(load_f32(e, n.wrapping_add(4)), x87_m32(relative[0])),
        x87_mul(load_f32(e, n.wrapping_add(8)), x87_m32(relative[1])),
        x87_mul(x87_load32(relative[2]), op_f32(e, n.wrapping_add(0x0c))),
    ]));
    if speed <= 0.0 {
        return false;
    }
    let moved = x87_add(x87_mul(speed, x87_m32(time.to_bits())), distance);
    if !PartialOrd::ge(&moved, &reach) {
        return false;
    }
    let contact = x87_store32(-x87_div(x87_add(extent, distance), speed));
    e.mem.set_u32(out_time.addr(), contact);
    let contact = x87_load32(contact);
    let v = box_velocity.addr();
    let motion = [
        x87_store32(x87_mul(load_f32(e, v), contact)),
        x87_store32(x87_mul(load_f32(e, v.wrapping_add(4)), contact)),
        x87_store32(x87_mul(contact, op_f32(e, v.wrapping_add(8)))),
    ];
    let out = out_point.addr();
    let point = [
        x87_store32(x87_add(load_f32(e, b.wrapping_add(4)), x87_m32(motion[0]))),
        x87_store32(x87_add(x87_load32(motion[1]), op_f32(e, b.wrapping_add(8)))),
        x87_store32(x87_add(
            x87_load32(motion[2]),
            op_f32(e, b.wrapping_add(0x0c)),
        )),
    ];
    write_point(e, out, point);
    let threshold = load_f32(e, AXIS_THRESHOLD);
    if threshold < magnitude0 {
        push_along_axis(e, b, out, 0, 0.0 < first);
    }
    if threshold < x87_m32(magnitude1) {
        push_along_axis(e, b, out, 1, 0.0 < x87_m32(projected[1]));
    }
    if threshold < x87_m32(magnitude2) {
        push_along_axis(e, b, out, 2, 0.0 < x87_m32(projected[2]));
    }
    if calculate_normals {
        let negated = [4u32, 8, 0x0c].map(|offset| negated_bits(e.mem.u32(n.wrapping_add(offset))));
        write_point(e, first_normal.addr(), negated);
        let normal = diff_point(e, out, b.wrapping_add(4));
        write_point(e, second_normal.addr(), normal);
    }
    true
}

// Typed from 00e9da30
#[allow(clippy::too_many_arguments)]
pub fn find_capsule(
    e: &mut Engine,
    time: f32,
    half_space: Ptr,
    velocity: Ptr,
    capsule: Ptr,
    capsule_velocity: Ptr,
    out_time: Ptr,
    out_point: Ptr,
    calculate_normals: bool,
    first_normal: Ptr,
    second_normal: Ptr,
) -> bool {
    let n = half_space.addr();
    let normal = n.wrapping_add(FIELD_PLANE);
    let c = capsule.addr();
    let origin = c.wrapping_add(0x20);
    let direction = c.wrapping_add(0x2c);
    let radius = c.wrapping_add(0x38);
    let dot = sum3_bits([
        product_f32(e, origin.wrapping_add(4), n.wrapping_add(8)),
        product_f32(e, origin, normal),
        product_f32(e, origin.wrapping_add(8), n.wrapping_add(0x0c)),
    ]);
    let start = x87_load32(plane_distance(e, n, dot));
    let end = [
        x87_store32(x87_add(load_f32(e, origin), op_f32(e, direction))),
        x87_store32(x87_add(
            load_f32(e, direction.wrapping_add(4)),
            op_f32(e, origin.wrapping_add(4)),
        )),
        x87_store32(x87_add(
            load_f32(e, direction.wrapping_add(8)),
            op_f32(e, origin.wrapping_add(8)),
        )),
    ];
    let dot = sum3_bits([
        x87_mul(load_f32(e, normal), x87_m32(end[0])),
        x87_mul(load_f32(e, normal.wrapping_add(4)), x87_m32(end[1])),
        x87_mul(load_f32(e, normal.wrapping_add(8)), x87_m32(end[2])),
    ]);
    let finish = x87_load32(plane_distance(e, n, dot));
    let time_bits = x87_quiet_bits(time.to_bits());
    if (start < 0.0 && finish > 0.0) || (start > 0.0 && finish < 0.0) {
        e.mem.set_u32(out_time.addr(), 0);
        let along = x87_load32(x87_store32(x87_div(start, x87_sub(start, finish))));
        let offset = [
            x87_store32(x87_mul(load_f32(e, direction), along)),
            x87_store32(x87_mul(load_f32(e, direction.wrapping_add(4)), along)),
            x87_store32(x87_mul(along, op_f32(e, direction.wrapping_add(8)))),
        ];
        let mut point = [0u32; 3];
        for (axis, slot) in (0u32..).zip(point.iter_mut()) {
            *slot = x87_store32(x87_add(
                load_f32(e, origin.wrapping_add(4 * axis)),
                x87_m32(offset[axis as usize]),
            ));
        }
        write_point(e, out_point.addr(), point);
        if calculate_normals {
            plane_normals(e, n, first_normal.addr(), second_normal.addr());
        }
        return true;
    }
    let reach = x87_load32(negated_bits(e.mem.u32(radius)));
    let touching_start = reach <= start;
    if touching_start || reach <= finish {
        e.mem.set_u32(out_time.addr(), 0);
        return e.with_stack(0x14, |e, sphere| {
            typed_call!(
                super::FAMILY,
                0x00ea_b8a0,
                super::sphere_bv::construct(e, sphere, 1.0f32, Ptr::new(DEFAULT_ZERO_POINT))
            );
            let s = sphere.addr();
            e.mem.set_u32(s + 0x10, x87_quiet_bits(e.mem.u32(radius)));
            if touching_start {
                let end_reaches = -load_f32(e, radius) <= finish;
                let center = if end_reaches {
                    c.wrapping_add(4)
                } else {
                    origin
                };
                copy_point(e, s + 4, center);
            } else {
                let center = [0u32, 4, 8].map(|offset| {
                    x87_store32(x87_add(
                        load_f32(e, origin.wrapping_add(offset)),
                        op_f32(e, direction.wrapping_add(offset)),
                    ))
                });
                write_point(e, s + 4, center);
            }
            typed_call!(
                super::FAMILY,
                0x00e9_d2c0,
                find_sphere(e, crate::word_as(time_bits), half_space, velocity, sphere, capsule_velocity, out_time, out_point, crate::word_as(u32::from(calculate_normals)), first_normal, second_normal);
                words time_bits,
                half_space,
                velocity,
                sphere,
                capsule_velocity,
                out_time,
                out_point,
                u32::from(calculate_normals),
                first_normal,
                second_normal
            )
        });
    }
    let relative = diff_point(e, capsule_velocity.addr(), velocity.addr());
    let speed = x87_load32(sum3_bits([
        x87_mul(load_f32(e, normal.wrapping_add(4)), x87_m32(relative[1])),
        x87_mul(load_f32(e, normal), x87_m32(relative[0])),
        x87_mul(load_f32(e, normal.wrapping_add(8)), x87_m32(relative[2])),
    ]));
    if speed <= 0.0 {
        return false;
    }
    let limit = x87_add(x87_mul(speed, x87_m32(time_bits)), op_f32(e, radius));
    let limit = x87_load32(x87_store32(-limit));
    if !PartialOrd::le(&limit, &start) && !PartialOrd::le(&limit, &finish) {
        return false;
    }
    let margin = load_f64(e, END_MARGIN);
    let v = capsule_velocity.addr();
    let radius_bits = x87_quiet_bits(e.mem.u32(radius));
    e.with_stack(0x40, |e, scratch| {
        let scratch = scratch.addr();
        let (scaled, motion, sum, result) =
            (scratch, scratch + 0x0c, scratch + 0x18, scratch + 0x24);
        let first_end = scratch + 0x30;
        if x87_add(finish, margin) < start {
            let contact = x87_store32(-x87_div(x87_add(start, op_f32(e, radius)), speed));
            e.mem.set_u32(out_time.addr(), x87_quiet_bits(contact));
            point_times_scalar(e, normal, scaled, radius_bits);
            scale_point(e, motion, contact, v);
            add_points(e, origin, sum, motion);
            add_points(e, sum, result, scaled);
            copy_point(e, out_point.addr(), result);
        } else {
            let start_margin = x87_add(start, margin);
            let contact = x87_store32(-x87_div(x87_add(finish, op_f32(e, radius)), speed));
            if start_margin < finish {
                e.mem.set_u32(out_time.addr(), x87_quiet_bits(contact));
                point_times_scalar(e, normal, scaled, radius_bits);
                scale_point(e, motion, contact, v);
                add_points(e, origin, first_end, direction);
                add_points(e, first_end, sum, motion);
                add_points(e, sum, result, scaled);
                copy_point(e, out_point.addr(), result);
            } else {
                let contact = x87_quiet_bits(contact);
                e.mem.set_u32(out_time.addr(), contact);
                let half = load_f64(e, HALF_DOUBLE);
                let offset = [
                    x87_store32(x87_mul(load_f32(e, direction), half)),
                    x87_store32(x87_mul(load_f32(e, direction.wrapping_add(4)), half)),
                    x87_store32(x87_mul(half, op_f32(e, direction.wrapping_add(8)))),
                ];
                let middle = [0u32, 1, 2].map(|axis| {
                    x87_store32(x87_add(
                        load_f32(e, origin.wrapping_add(4 * axis)),
                        x87_m32(offset[axis as usize]),
                    ))
                });
                scale_point(e, motion, contact, v);
                let moved = [0u32, 1, 2].map(|axis| {
                    x87_store32(x87_add(
                        load_f32(e, motion + 4 * axis),
                        x87_m32(middle[axis as usize]),
                    ))
                });
                point_times_scalar(e, normal, scaled, radius_bits);
                let point = [0u32, 1, 2].map(|axis| {
                    x87_store32(x87_add(
                        load_f32(e, scaled + 4 * axis),
                        x87_m32(moved[axis as usize]),
                    ))
                });
                write_point(e, out_point.addr(), point);
            }
        }
    });
    if calculate_normals {
        plane_normals(e, n, first_normal.addr(), second_normal.addr());
    }
    true
}

// Typed from 00e9dfa0
#[allow(clippy::too_many_arguments)]
pub fn find_half_space(
    e: &mut Engine,
    time: f32,
    half_space: Ptr,
    velocity: Ptr,
    other: Ptr,
    other_velocity: Ptr,
    out_time: Ptr,
    out_point: Ptr,
    calculate_normals: bool,
    first_normal: Ptr,
    second_normal: Ptr,
) -> bool {
    let a = half_space.addr();
    let b = other.addr();
    let dot = x87_load32(sum3_bits([
        product_f32(e, b.wrapping_add(4), a.wrapping_add(4)),
        product_f32(e, b.wrapping_add(8), a.wrapping_add(8)),
        product_f32(e, b.wrapping_add(0x0c), a.wrapping_add(0x0c)),
    ]));
    if dot > e.mem.f64(OPPOSITE_NORMALS_LIMIT) {
        let squared = x87_mul(dot, dot);
        let inverse = x87_load32(x87_store32(x87_div(1.0, x87_sub(1.0, squared))));
        let own = load_f32(e, a.wrapping_add(FIELD_CONSTANT));
        let towards = x87_sub(
            own,
            x87_mul(load_f32(e, b.wrapping_add(FIELD_CONSTANT)), dot),
        );
        let own_scale = x87_load32(x87_store32(x87_mul(towards, inverse)));
        let other_constant = load_f32(e, b.wrapping_add(FIELD_CONSTANT));
        let product_own = x87_mul(dot, load_f32(e, a.wrapping_add(FIELD_CONSTANT)));
        let other_scale = x87_load32(x87_store32(x87_mul(
            x87_sub(other_constant, product_own),
            inverse,
        )));
        e.mem.set_u32(out_time.addr(), 0);
        let along_other = [
            x87_store32(x87_mul(load_f32(e, b.wrapping_add(4)), other_scale)),
            x87_store32(x87_mul(load_f32(e, b.wrapping_add(8)), other_scale)),
            x87_store32(x87_mul(other_scale, op_f32(e, b.wrapping_add(0x0c)))),
        ];
        let along_own = [
            x87_store32(x87_mul(load_f32(e, a.wrapping_add(4)), own_scale)),
            x87_store32(x87_mul(load_f32(e, a.wrapping_add(8)), own_scale)),
            x87_store32(x87_mul(own_scale, op_f32(e, a.wrapping_add(0x0c)))),
        ];
        let point = [
            x87_store32(x87_add(x87_load32(along_own[0]), x87_m32(along_other[0]))),
            x87_store32(x87_add(x87_load32(along_other[1]), x87_m32(along_own[1]))),
            x87_store32(x87_add(x87_load32(along_own[2]), x87_m32(along_other[2]))),
        ];
        write_point(e, out_point.addr(), point);
        if calculate_normals {
            let negated =
                [4u32, 8, 0x0c].map(|offset| negated_bits(e.mem.u32(a.wrapping_add(offset))));
            write_point(e, first_normal.addr(), negated);
            let negated =
                [4u32, 8, 0x0c].map(|offset| negated_bits(e.mem.u32(b.wrapping_add(offset))));
            write_point(e, second_normal.addr(), negated);
        }
        return true;
    }
    let own_constant = load_f32(e, a.wrapping_add(FIELD_CONSTANT));
    if -load_f32(e, b.wrapping_add(FIELD_CONSTANT)) >= own_constant {
        e.mem.set_u32(out_time.addr(), 0);
        let gap = x87_load32(x87_store32(x87_sub(
            load_f32(e, a.wrapping_add(FIELD_CONSTANT)),
            op_f32(e, b.wrapping_add(FIELD_CONSTANT)),
        )));
        let point = [
            x87_store32(x87_mul(load_f32(e, a.wrapping_add(4)), gap)),
            x87_store32(x87_mul(load_f32(e, a.wrapping_add(8)), gap)),
            x87_store32(x87_mul(gap, op_f32(e, a.wrapping_add(0x0c)))),
        ];
        write_point(e, out_point.addr(), point);
        if calculate_normals {
            copy_point(e, second_normal.addr(), a.wrapping_add(FIELD_PLANE));
            copy_point(e, first_normal.addr(), b.wrapping_add(FIELD_PLANE));
        }
        return true;
    }
    let relative = diff_point(e, other_velocity.addr(), velocity.addr());
    let speed = x87_load32(sum3_bits([
        x87_mul(load_f32(e, a.wrapping_add(8)), x87_m32(relative[1])),
        x87_mul(load_f32(e, a.wrapping_add(4)), x87_m32(relative[0])),
        x87_mul(load_f32(e, a.wrapping_add(0x0c)), x87_m32(relative[2])),
    ]));
    if speed <= 0.0 {
        return false;
    }
    let own_constant = load_f32(e, a.wrapping_add(FIELD_CONSTANT));
    let moved = x87_sub(
        x87_mul(speed, x87_m32(time.to_bits())),
        op_f32(e, b.wrapping_add(FIELD_CONSTANT)),
    );
    if !PartialOrd::ge(&moved, &own_constant) {
        return false;
    }
    let total = x87_add(
        load_f32(e, b.wrapping_add(FIELD_CONSTANT)),
        op_f32(e, a.wrapping_add(FIELD_CONSTANT)),
    );
    let contact = x87_store32(x87_div(total, speed));
    e.mem.set_u32(out_time.addr(), contact);
    let contact = x87_load32(contact);
    let v = velocity.addr();
    let motion = [
        x87_store32(x87_mul(contact, op_f32(e, v))),
        x87_store32(x87_mul(load_f32(e, v.wrapping_add(4)), contact)),
        x87_store32(x87_mul(contact, op_f32(e, v.wrapping_add(8)))),
    ];
    let constant = x87_load32(x87_quiet_bits(e.mem.u32(a.wrapping_add(FIELD_CONSTANT))));
    let on_plane = [
        x87_store32(x87_mul(load_f32(e, a.wrapping_add(4)), constant)),
        x87_store32(x87_mul(load_f32(e, a.wrapping_add(8)), constant)),
        x87_store32(x87_mul(constant, op_f32(e, a.wrapping_add(0x0c)))),
    ];
    let point = [0usize, 1, 2]
        .map(|axis| x87_store32(x87_add(x87_load32(on_plane[axis]), x87_m32(motion[axis]))));
    write_point(e, out_point.addr(), point);
    if calculate_normals {
        copy_point(e, second_normal.addr(), a.wrapping_add(FIELD_PLANE));
        copy_point(e, first_normal.addr(), b.wrapping_add(FIELD_PLANE));
    }
    true
}

// Typed from 00e9e2c0
#[allow(clippy::too_many_arguments)]
pub fn find_triangle(
    e: &mut Engine,
    time: f32,
    half_space: Ptr,
    velocity: Ptr,
    vertex0: Ptr,
    vertex1: Ptr,
    vertex2: Ptr,
    triangle_velocity: Ptr,
    out_time: Ptr,
    out_point: Ptr,
    calculate_normals: bool,
    first_normal: Ptr,
    second_normal: Ptr,
) -> bool {
    let n = half_space.addr();
    let normal = n.wrapping_add(FIELD_PLANE);
    let vertices = [vertex0.addr(), vertex1.addr(), vertex2.addr()];
    let mut distances = [0f64; 3];
    for (index, vertex) in vertices.iter().enumerate() {
        let p = *vertex;
        let middle = if index == 2 {
            product_f32(e, p, normal)
        } else {
            product_f32(e, normal, p)
        };
        let dot = sum3_bits([
            product_f32(e, p.wrapping_add(4), n.wrapping_add(8)),
            middle,
            product_f32(e, p.wrapping_add(8), n.wrapping_add(0x0c)),
        ]);
        distances[index] = x87_load32(plane_distance(e, n, dot));
        if distances[index] >= 0.0 {
            e.mem.set_u32(out_time.addr(), 0);
            copy_point(e, out_point.addr(), p);
            if calculate_normals {
                plane_normals(e, n, first_normal.addr(), second_normal.addr());
            }
            return true;
        }
    }
    let [first, second, third] = distances;
    let relative = diff_point(e, triangle_velocity.addr(), velocity.addr());
    let speed = x87_load32(sum3_bits([
        x87_mul(load_f32(e, normal.wrapping_add(4)), x87_m32(relative[1])),
        x87_mul(load_f32(e, normal), x87_m32(relative[0])),
        x87_mul(load_f32(e, normal.wrapping_add(8)), x87_m32(relative[2])),
    ]));
    if speed <= 0.0 {
        return false;
    }
    let time = x87_load32(time.to_bits());
    let moved = x87_load32(x87_store32(x87_mul(-time, speed)));
    if !PartialOrd::le(&moved, &first)
        && !PartialOrd::le(&moved, &second)
        && !PartialOrd::le(&moved, &third)
    {
        return false;
    }
    let (vertex, distance) = if first >= second {
        if third <= first {
            (vertices[0], first)
        } else {
            (vertices[2], third)
        }
    } else if third <= second {
        (vertices[1], second)
    } else {
        (vertices[2], third)
    };
    let contact = x87_store32(x87_div(-distance, speed));
    e.mem.set_u32(out_time.addr(), contact);
    e.with_stack(0x18, |e, scratch| {
        let motion = scratch.addr();
        let point = motion + 0x0c;
        scale_point(e, motion, x87_store32(time), triangle_velocity.addr());
        add_points(e, vertex, point, motion);
        copy_point(e, out_point.addr(), point);
    });
    if calculate_normals {
        plane_normals(e, n, first_normal.addr(), second_normal.addr());
    }
    true
}

// Typed from 00e9e680
pub fn construct(e: &mut Engine, this: Ptr, point: Ptr, normal: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, NI_HALF_SPACE_BV_VTABLE);
    typed_call!(
        crate::culling::FAMILY,
        0x00a6_9940,
        crate::culling::camera::plane_new(e, Ptr::new(base.wrapping_add(FIELD_PLANE)))
    );
    let p = point.addr();
    copy_point(e, base + FIELD_CENTER, p);
    e.with_stack(0x10, |e, plane| {
        typed_call!(
            crate::culling::FAMILY,
            0x00a6_9940,
            crate::culling::camera::plane_new(e, plane)
        );
        let n = normal.addr();
        let constant = sum3_bits([
            product_f32(e, p.wrapping_add(4), n.wrapping_add(4)),
            product_f32(e, p, n),
            product_f32(e, p.wrapping_add(8), n.wrapping_add(8)),
        ]);
        copy_point(e, plane.addr(), n);
        e.mem.set_u32(plane.addr() + 0x0c, constant);
        typed_call!(super::FAMILY, 0x00e9_cbb0, set_plane(e, this, plane));
    });
    this
}

// Typed from 00e9e700
pub fn create(e: &mut Engine) -> Ptr {
    let block = mm_alloc(e, NI_HALF_SPACE_BV_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        super::FAMILY,
        0x00e9_e680,
        construct(
            e,
            Ptr::new(block),
            Ptr::new(DEFAULT_ZERO_POINT),
            Ptr::new(DEFAULT_NORMAL),
        )
    )
}

// Typed from 00e9e730
pub fn clone(e: &mut Engine, this: Ptr) -> Ptr {
    let block = mm_alloc(e, NI_HALF_SPACE_BV_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    let copy = Ptr::new(block);
    e.mem.set_u32(block, NI_HALF_SPACE_BV_VTABLE);
    typed_call!(
        crate::culling::FAMILY,
        0x00a6_9940,
        crate::culling::camera::plane_new(e, Ptr::new(block + FIELD_PLANE))
    );
    typed_call!(
        super::FAMILY,
        0x00e9_cbb0,
        set_plane(e, copy, Ptr::new(this.addr().wrapping_add(FIELD_PLANE)))
    );
    copy_point(e, block + FIELD_CENTER, this.addr() + FIELD_CENTER);
    copy
}

// Typed from 00e9e780
pub fn create_from_stream(e: &mut Engine, stream: Ptr) -> Ptr {
    let block = mm_alloc(e, NI_HALF_SPACE_BV_SIZE);
    let volume = if block != 0 {
        typed_call!(
            super::FAMILY,
            0x00e9_e680,
            construct(
                e,
                Ptr::new(block),
                Ptr::new(DEFAULT_ZERO_POINT),
                Ptr::new(DEFAULT_NORMAL),
            )
        )
    } else {
        Ptr::NULL
    };
    e.vcall(volume.addr(), BV_SLOT_LOAD_BINARY, &args![stream]);
    volume
}

// Typed from 00e9e7d0
pub fn add_viewer_strings(e: &mut Engine, _this: Ptr, name: Ptr, strings: Ptr) {
    let line = format_viewer_string(e, name, 0x10, Some(HALF_SPACE_BV_FORMAT));
    append_viewer_text(e, strings, line.addr());
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e9_e670, type_id(Ptr) -> u32),
        entry!(0x00e9_cb50, load_binary(Ptr, Ptr)),
        entry!(0x00e9_cb80, save_binary(Ptr, Ptr)),
        entry!(0x00e9_cbb0, set_plane(Ptr, Ptr)),
        entry!(0x00e9_cc10, copy(Ptr, Ptr)),
        entry!(0x00e9_cc20, equals(Ptr, Ptr) -> bool),
        entry!(0x00e9_cc60, update_world_data(Ptr, Ptr, Ptr)),
        entry!(0x00e9_cd10, test_sphere(f32, Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00e9_cde0, test_box(f32, Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00e9_cf50, test_capsule(f32, Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(
            0x00e9_d070,
            test_half_space(f32, Ptr, Ptr, Ptr, Ptr) -> bool
        ),
        entry!(
            0x00e9_d150,
            test_triangle(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> bool
        ),
        entry!(
            0x00e9_d2c0,
            find_sphere(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, bool, Ptr, Ptr) -> bool
        ),
        entry!(
            0x00e9_d540,
            find_box(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, bool, Ptr, Ptr) -> bool
        ),
        entry!(
            0x00e9_da30,
            find_capsule(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, bool, Ptr, Ptr) -> bool
        ),
        entry!(
            0x00e9_dfa0,
            find_half_space(f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, bool, Ptr, Ptr) -> bool
        ),
        entry!(
            0x00e9_e2c0,
            find_triangle(
                f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, bool, Ptr, Ptr
            ) -> bool
        ),
        entry!(0x00e9_e680, construct(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00e9_e700, create() -> Ptr),
        entry!(0x00e9_e730, clone(Ptr) -> Ptr),
        entry!(0x00e9_e780, create_from_stream(Ptr) -> Ptr),
        entry!(0x00e9_e7d0, add_viewer_strings(Ptr, Ptr, Ptr)),
    ]
}
