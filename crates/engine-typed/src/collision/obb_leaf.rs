//! `NiOBBLeaf` and `NiOBBNode` destructor: leaf construction, barycentric/swept triangle queries, and ray picking.

use super::query_helpers::{
    copy_point, diff_point, is_obb_leaf, load_f32, load_f64, make_identity_transform, mm_free,
    op_f32, refresh_obb_node, round_f32, unitize_point, write_point, HALF_DOUBLE, OBB_BOX_OFFSET,
    OBB_LEFT_OFFSET, OBB_RIGHT_OFFSET, OBB_ROOT_OFFSET, OBB_STAMP_OFFSET,
};
use engine_core::prelude::*;
use engine_core::typed_call;

const NI_OBB_NODE_VTABLE: u32 = 0x010f_1b58;
const NI_OBB_LEAF_VTABLE: u32 = 0x010f_1b70;
const THIRD_DOUBLE: u32 = 0x0109_9ee0;
const NO_CONTACT_FLOAT: u32 = 0x0101_6970;
const NEXT_PICK_RECORD: u32 = 0x00e9_9330;

const LEAF_VERTICES_OFFSET: u32 = 0x8c;
const SLOT_DESTRUCTOR: u32 = 0x00;
const SLOT_TEST_COLLISION: u32 = 0x08;
const SLOT_FIND_COLLISIONS: u32 = 0x0c;

#[derive(Clone, Copy)]
enum MotionOrder {
    Mixed,
    Late,
    Loaded,
}

fn motion(e: &Engine, velocity: u32, time: f64, order: MotionOrder) -> [u32; 3] {
    let x = x87_mul(load_f32(e, velocity), time);
    let (y, z) = match order {
        MotionOrder::Mixed => (
            x87_mul(load_f32(e, velocity + 4), time),
            x87_mul(time, op_f32(e, velocity + 8)),
        ),
        MotionOrder::Late => (
            x87_mul(time, op_f32(e, velocity + 4)),
            x87_mul(time, op_f32(e, velocity + 8)),
        ),
        MotionOrder::Loaded => (
            x87_mul(load_f32(e, velocity + 4), time),
            x87_mul(load_f32(e, velocity + 8), time),
        ),
    };
    [x87_store32(x), x87_store32(y), x87_store32(z)]
}

fn offset_point(e: &Engine, point: u32, offset: [u32; 3]) -> [u32; 3] {
    [
        x87_store32(x87_add(load_f32(e, point), x87_m32(offset[0]))),
        x87_store32(x87_add(load_f32(e, point + 4), x87_m32(offset[1]))),
        x87_store32(x87_add(x87_load32(offset[2]), op_f32(e, point + 8))),
    ]
}

fn crossing_point(e: &Engine, p0: u32, p1: u32, f: f64, shift: [u32; 3]) -> [u32; 3] {
    let far = [
        x87_store32(x87_mul(load_f32(e, p1), f)),
        x87_store32(x87_mul(load_f32(e, p1 + 4), f)),
        x87_store32(x87_mul(load_f32(e, p1 + 8), f)),
    ];
    let g = round_f32(x87_sub(1.0, f));
    let near = [
        x87_store32(x87_mul(load_f32(e, p0), g)),
        x87_store32(x87_mul(load_f32(e, p0 + 4), g)),
        x87_store32(x87_mul(g, op_f32(e, p0 + 8))),
    ];
    let sum =
        [0usize, 1, 2].map(|axis| x87_store32(x87_add(x87_load32(near[axis]), x87_m32(far[axis]))));
    [0usize, 1, 2].map(|axis| x87_store32(x87_add(x87_load32(sum[axis]), x87_m32(shift[axis]))))
}

struct Crossing {
    time_a: u32,
    point_a: u32,
    time_b: u32,
    point_b: u32,
}

impl Crossing {
    fn second(&self, e: &mut Engine, time: u32, point: [u32; 3]) {
        e.mem.set_u32(self.time_b, time);
        write_point(e, self.point_b, point);
        let first = load_f32(e, self.time_a);
        let second = load_f32(e, self.time_b);
        if second < first {
            let kept = x87_quiet_bits(e.mem.u32(self.time_a));
            let earlier = x87_quiet_bits(e.mem.u32(self.time_b));
            e.mem.set_u32(self.time_a, earlier);
            e.mem.set_u32(self.time_b, kept);
            for offset in [0u32, 4, 8] {
                let a = e.mem.u32(self.point_a + offset);
                let b = e.mem.u32(self.point_b + offset);
                e.mem.set_u32(self.point_a + offset, b);
                e.mem.set_u32(self.point_b + offset, a);
            }
        }
    }
}

fn widen(minimum: &mut f64, maximum: &mut f64, value: f64) {
    if *minimum > value {
        *minimum = value;
    } else if *maximum < value {
        *maximum = value;
    }
}

// Typed from 00eb6b50
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00eb_8ab0, node_destruct(e, this));
    if flags & 1 != 0 {
        mm_free(e, this.addr());
    }
    this
}

// Typed from 00eb6b70
pub fn has_children(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    u32::from(e.mem.u32(base + OBB_LEFT_OFFSET) != 0 || e.mem.u32(base + OBB_RIGHT_OFFSET) != 0)
}

// Typed from 00eb6b90
pub fn construct(
    e: &mut Engine,
    this: Ptr,
    root: u32,
    triangles: Ptr,
    vertices: Ptr,
    leaf_vertices: Ptr,
    triangle: u32,
) -> Ptr {
    let n = this.addr();
    for offset in [
        OBB_ROOT_OFFSET,
        OBB_STAMP_OFFSET,
        OBB_LEFT_OFFSET,
        OBB_RIGHT_OFFSET,
    ] {
        e.mem.set_u32(n + offset, 0);
    }
    e.mem.set_u32(n, NI_OBB_LEAF_VTABLE);
    let first = triangle.wrapping_mul(3) & 0xffff;
    let index = |e: &Engine, k: u32| -> u32 {
        let position = first.wrapping_add(k) & 0xffff;
        u32::from(e.mem.u16(triangles.addr().wrapping_add(position * 2)))
    };
    let indices = [index(e, 0), index(e, 1), index(e, 2)];
    for (k, i) in (0u32..).zip(indices) {
        let kept = leaf_vertices.addr().wrapping_add(i.wrapping_mul(12));
        e.mem.set_u32(n + LEAF_VERTICES_OFFSET + 4 * k, kept);
    }
    let [v0, v1, v2] = indices.map(|i| vertices.addr().wrapping_add(i.wrapping_mul(12)));
    let center = n + OBB_BOX_OFFSET;
    let a0 = n + 0x10;
    let a1 = n + 0x1c;
    let a2 = n + 0x28;
    let s01 = [0u32, 4, 8].map(|i| round_f32(x87_add(load_f32(e, v1 + i), op_f32(e, v0 + i))));
    let sum = [
        round_f32(x87_add(load_f32(e, v2), x87_m32(x87_store32(s01[0])))),
        round_f32(x87_add(load_f32(e, v2 + 4), x87_m32(x87_store32(s01[1])))),
        round_f32(x87_add(s01[2], op_f32(e, v2 + 8))),
    ];
    let third = load_f64(e, THIRD_DOUBLE);
    let middle = [
        x87_store32(x87_mul(sum[0], third)),
        x87_store32(x87_mul(sum[1], third)),
        x87_store32(x87_mul(third, sum[2])),
    ];
    write_point(e, center, middle);
    let edge = [0u32, 4, 8].map(|i| x87_store32(x87_sub(load_f32(e, v1 + i), op_f32(e, v0 + i))));
    write_point(e, a0, edge);
    unitize_point(e, a0);
    let edge = [0u32, 4, 8].map(|i| x87_store32(x87_sub(load_f32(e, v2 + i), op_f32(e, v0 + i))));
    write_point(e, a1, edge);
    let dot = x87_add(
        x87_mul(load_f32(e, a1 + 4), op_f32(e, a0 + 4)),
        x87_mul(load_f32(e, a1), op_f32(e, a0)),
    );
    let dot = round_f32(x87_add(
        dot,
        x87_mul(load_f32(e, a1 + 8), op_f32(e, a0 + 8)),
    ));
    let along = [
        x87_store32(x87_mul(load_f32(e, a0), dot)),
        x87_store32(x87_mul(load_f32(e, a0 + 4), dot)),
        x87_store32(x87_mul(dot, op_f32(e, a0 + 8))),
    ];
    for (i, part) in (0u32..).zip(along) {
        let value = x87_sub(load_f32(e, a1 + 4 * i), x87_m32(part));
        e.mem.set_u32(a1 + 4 * i, x87_store32(value));
    }
    unitize_point(e, a1);
    let x = x87_sub(
        x87_mul(load_f32(e, a0 + 4), op_f32(e, a1 + 8)),
        x87_mul(load_f32(e, a0 + 8), op_f32(e, a1 + 4)),
    );
    let y = x87_sub(
        x87_mul(load_f32(e, a1), op_f32(e, a0 + 8)),
        x87_mul(load_f32(e, a0), op_f32(e, a1 + 8)),
    );
    let z = x87_sub(
        x87_mul(load_f32(e, a0), op_f32(e, a1 + 4)),
        x87_mul(load_f32(e, a1), op_f32(e, a0 + 4)),
    );
    write_point(e, a2, [x87_store32(x), x87_store32(y), x87_store32(z)]);
    let mut low = [0.0f64; 3];
    let mut high = [0.0f64; 3];
    for (k, corner) in [v0, v1, v2].into_iter().enumerate() {
        let [dx, dy, dz] = [0u32, 4, 8]
            .map(|i| round_f32(x87_sub(load_f32(e, corner + i), op_f32(e, center + i))));
        let s = x87_add(
            x87_mul(load_f32(e, a0), dx),
            x87_mul(load_f32(e, a0 + 4), dy),
        );
        let p0 = round_f32(x87_add(x87_mul(load_f32(e, a0 + 8), dz), s));
        let s = if k == 1 {
            x87_add(
                x87_mul(load_f32(e, a1 + 4), dy),
                x87_mul(load_f32(e, a1), dx),
            )
        } else {
            x87_add(x87_mul(load_f32(e, a1 + 4), dy), x87_mul(dx, op_f32(e, a1)))
        };
        let p1 = round_f32(x87_add(s, x87_mul(load_f32(e, a1 + 8), dz)));
        let s = x87_add(
            x87_mul(dx, load_f32(e, a2)),
            x87_mul(dy, load_f32(e, a2 + 4)),
        );
        let p2 = round_f32(x87_add(s, x87_mul(dz, op_f32(e, a2 + 8))));
        for (axis, value) in [p0, p1, p2].into_iter().enumerate() {
            widen(&mut low[axis], &mut high[axis], value);
        }
    }
    let half = load_f64(e, HALF_DOUBLE);
    let size = [0usize, 1, 2].map(|axis| round_f32(x87_sub(high[axis], low[axis])));
    let extents = size.map(|s| x87_store32(x87_mul(s, half)));
    write_point(e, n + 0x34, extents);
    let s0 = round_f32(x87_add(low[0], high[0]));
    let s1 = round_f32(x87_add(low[1], high[1]));
    let s2 = round_f32(x87_add(high[2], low[2]));
    let m0 = round_f32(x87_mul(s0, half));
    let m1 = round_f32(x87_mul(s1, half));
    let m2 = round_f32(x87_mul(half, s2));
    let c2 = [
        round_f32(x87_mul(m2, op_f32(e, a2))),
        round_f32(x87_mul(load_f32(e, a2 + 4), m2)),
        round_f32(x87_mul(m2, op_f32(e, a2 + 8))),
    ];
    let c1 = [
        round_f32(x87_mul(load_f32(e, a1), m1)),
        round_f32(x87_mul(load_f32(e, a1 + 4), m1)),
        round_f32(x87_mul(m1, op_f32(e, a1 + 8))),
    ];
    let c0 = [
        round_f32(x87_mul(load_f32(e, a0), m0)),
        round_f32(x87_mul(load_f32(e, a0 + 4), m0)),
        round_f32(x87_mul(m0, op_f32(e, a0 + 8))),
    ];
    let shift = [0usize, 1, 2].map(|i| round_f32(x87_add(round_f32(x87_add(c0[i], c1[i])), c2[i])));
    e.mem
        .set_u32(center, x87_store32(x87_add(load_f32(e, center), shift[0])));
    e.mem.set_u32(
        center + 4,
        x87_store32(x87_add(load_f32(e, center + 4), shift[1])),
    );
    e.mem.set_u32(
        center + 8,
        x87_store32(x87_add(shift[2], op_f32(e, center + 8))),
    );
    e.with_stack(0x34, |e, transform| {
        make_identity_transform(e, transform.addr());
        typed_call!(
            super::FAMILY,
            0x00eb_a480,
            super::obb_box::transform(e, Ptr::new(center), transform)
        );
    });
    e.mem.set_u32(n + OBB_ROOT_OFFSET, root);
    this
}

// Typed from 00eb72b0
pub fn barycentric_weights(e: &mut Engine, a: Ptr, b: Ptr, c: Ptr, point: Ptr, out: Ptr) {
    let diff = |e: &Engine, p: u32| {
        [0u32, 4, 8].map(|offset| {
            round_f32(x87_sub(
                load_f32(e, p.wrapping_add(offset)),
                op_f32(e, c.addr().wrapping_add(offset)),
            ))
        })
    };
    let [ux, uy, uz] = diff(e, a.addr());
    let [vx, vy, vz] = diff(e, b.addr());
    let [wx, wy, wz] = diff(e, point.addr());
    let uu = round_f32(x87_add(
        x87_mul(uz, uz),
        x87_add(x87_mul(ux, ux), x87_mul(uy, uy)),
    ));
    let uv = round_f32(x87_add(
        x87_add(x87_mul(vx, ux), x87_mul(vy, uy)),
        x87_mul(vz, uz),
    ));
    let vv = round_f32(x87_add(
        x87_add(x87_mul(vx, vx), x87_mul(vy, vy)),
        x87_mul(vz, vz),
    ));
    let uw = round_f32(x87_add(
        x87_mul(uz, wz),
        x87_add(x87_mul(uy, wy), x87_mul(ux, wx)),
    ));
    let vw = round_f32(x87_add(
        x87_mul(wz, vz),
        x87_add(x87_mul(vy, wy), x87_mul(vx, wx)),
    ));
    let determinant = x87_sub(x87_mul(vv, uu), x87_mul(uv, uv));
    let inverse = round_f32(x87_div(1.0, determinant));
    let first = x87_store32(x87_mul(x87_sub(x87_mul(vv, uw), x87_mul(vw, uv)), inverse));
    let o = out.addr();
    e.mem.set_u32(o, first);
    let first = x87_load32(first);
    let second = x87_store32(x87_mul(inverse, x87_sub(x87_mul(uu, vw), x87_mul(uv, uw))));
    e.mem.set_u32(o.wrapping_add(4), second);
    let third = x87_sub(x87_sub(1.0, first), x87_load32(second));
    e.mem.set_u32(o.wrapping_add(8), x87_store32(third));
}

// Typed from 00eb7440
#[allow(clippy::too_many_arguments)]
pub fn edge_plane_crossing(
    e: &mut Engine,
    time: f32,
    normal: Ptr,
    constant: f32,
    velocity: Ptr,
    p0: Ptr,
    p1: Ptr,
    time_a: Ptr,
    point_a: Ptr,
    time_b: Ptr,
    point_b: Ptr,
) -> u32 {
    let n = normal.addr();
    let v = velocity.addr();
    let (p0, p1) = (p0.addr(), p1.addr());
    let out = Crossing {
        time_a: time_a.addr(),
        point_a: point_a.addr(),
        time_b: time_b.addr(),
        point_b: point_b.addr(),
    };
    let t = x87_load32(time.to_bits());
    let c = x87_load32(constant.to_bits());
    let span = x87_store32(x87_sub(t, 0.0));
    let at_start = [0u32, 4, 8].map(|offset| x87_store32(x87_mul(load_f32(e, v + offset), 0.0)));
    let start0 = [
        x87_store32(x87_add(load_f32(e, p0), x87_m32(at_start[0]))),
        x87_store32(x87_add(load_f32(e, p0 + 4), x87_m32(at_start[1]))),
        x87_store32(x87_add(load_f32(e, p0 + 8), x87_m32(at_start[2]))),
    ];
    let dot_yxz = |e: &Engine, p: &[u32]| {
        x87_store32(x87_add(
            x87_add(
                x87_mul(x87_load32(p[1]), op_f32(e, n + 4)),
                x87_mul(x87_load32(p[0]), op_f32(e, n)),
            ),
            x87_mul(x87_load32(p[2]), op_f32(e, n + 8)),
        ))
    };
    let dot_xyz = |e: &Engine, p: &[u32]| {
        x87_store32(x87_add(
            x87_add(
                x87_mul(x87_load32(p[0]), op_f32(e, n)),
                x87_mul(x87_load32(p[1]), op_f32(e, n + 4)),
            ),
            x87_mul(x87_load32(p[2]), op_f32(e, n + 8)),
        ))
    };
    let s0 = round_f32(x87_sub(x87_load32(dot_yxz(e, &start0)), c));
    let start1 = offset_point(e, p1, at_start);
    let s1 = round_f32(x87_sub(x87_load32(dot_xyz(e, &start1)), c));
    let at_end = [0u32, 4, 8].map(|offset| x87_store32(x87_mul(load_f32(e, v + offset), t)));
    let end0 = offset_point(e, p0, at_end);
    let s2 = round_f32(x87_sub(x87_load32(dot_xyz(e, &end0)), c));
    let end1 = offset_point(e, p1, at_end);
    let s3 = round_f32(x87_sub(x87_m32(dot_xyz(e, &end1)), c));

    let mut found = false;
    if x87_mul(s1, s0) <= 0.0 {
        if s0 == 0.0 && s1 == 0.0 {
            e.mem.set_u32(out.time_a, 0);
            e.mem.set_u32(out.time_b, 0);
            let at = load_f32(e, out.time_a);
            write_point(
                e,
                out.point_a,
                offset_point(e, p0, motion(e, v, at, MotionOrder::Mixed)),
            );
            let at = load_f32(e, out.time_b);
            write_point(
                e,
                out.point_b,
                offset_point(e, p1, motion(e, v, at, MotionOrder::Mixed)),
            );
            return 1;
        }
        e.mem.set_u32(out.time_a, 0);
        found = true;
        let f = round_f32(x87_div(s0, x87_sub(s0, s1)));
        let shift = motion(e, v, 0.0, MotionOrder::Loaded);
        write_point(e, out.point_a, crossing_point(e, p0, p1, f, shift));
    }
    for (here, there, vertex, first_order) in [
        (s0, s2, p0, MotionOrder::Mixed),
        (s1, s3, p1, MotionOrder::Late),
    ] {
        if !(x87_mul(there, here) <= 0.0) {
            continue;
        }
        if here == 0.0 && there == 0.0 {
            e.mem.set_u32(out.time_a, 0);
            e.mem.set_u32(out.time_b, x87_store32(t));
            let at = load_f32(e, out.time_a);
            write_point(
                e,
                out.point_a,
                offset_point(e, vertex, motion(e, v, at, first_order)),
            );
            let at = load_f32(e, out.time_b);
            write_point(
                e,
                out.point_b,
                offset_point(e, vertex, motion(e, v, at, MotionOrder::Late)),
            );
            return 1;
        }
        let along = x87_mul(here, x87_m32(span));
        let at = round_f32(x87_add(x87_div(along, x87_sub(here, there)), 0.0));
        let point = offset_point(e, vertex, motion(e, v, at, MotionOrder::Loaded));
        if found {
            out.second(e, x87_store32(at), point);
            return 1;
        }
        e.mem.set_u32(out.time_a, x87_store32(at));
        write_point(e, out.point_a, point);
        found = true;
    }
    if x87_mul(s3, s2) <= 0.0 {
        if s2 == 0.0 && s3 == 0.0 {
            e.mem.set_u32(out.time_a, x87_store32(t));
            e.mem.set_u32(out.time_b, x87_store32(t));
            let at = load_f32(e, out.time_a);
            write_point(
                e,
                out.point_a,
                offset_point(e, p0, motion(e, v, at, MotionOrder::Late)),
            );
            let at = load_f32(e, out.time_b);
            write_point(
                e,
                out.point_b,
                offset_point(e, p1, motion(e, v, at, MotionOrder::Late)),
            );
            return 1;
        }
        let f = round_f32(x87_div(s2, x87_sub(s2, s3)));
        let shift = motion(e, v, t, MotionOrder::Loaded);
        let point = crossing_point(e, p0, p1, f, shift);
        if found {
            out.second(e, x87_store32(t), point);
            return 1;
        }
        e.mem.set_u32(out.time_a, x87_store32(t));
        write_point(e, out.point_a, point);
        found = true;
    }
    if !found {
        return 0;
    }
    let first = x87_quiet_bits(e.mem.u32(out.time_a));
    e.mem.set_u32(out.time_b, first);
    copy_point(e, out.point_b, out.point_a);
    1
}

// Typed from 00eb7dc0
#[allow(clippy::too_many_arguments)]
pub fn edge_triangle_contact(
    e: &mut Engine,
    p0: Ptr,
    p1: Ptr,
    triangle: Ptr,
    normal: Ptr,
    constant: f32,
    velocity: Ptr,
    time: f32,
    best_time: Ptr,
    best_point: Ptr,
) -> u32 {
    e.with_stack(0x3c, |e, locals| {
        let base = locals.addr();
        let (time_a, time_b) = (base + 4, base + 8);
        let (point_a, point_b) = (base + 0x0c, base + 0x18);
        let (weights_b, weights_a) = (base + 0x24, base + 0x30);
        let quiet_time = x87_quiet_bits(time.to_bits());
        let quiet_const = x87_quiet_bits(constant.to_bits());
        let found = typed_call!(
            super::FAMILY,
            0x00eb_7440,
            edge_plane_crossing(
                e,
                f32::from_bits(quiet_time),
                normal,
                f32::from_bits(quiet_const),
                velocity,
                p0,
                p1,
                Ptr::new(time_a),
                Ptr::new(point_a),
                Ptr::new(time_b),
                Ptr::new(point_b),
            );
            words quiet_time, normal, quiet_const, velocity, p0, p1, time_a, point_a, time_b, point_b
        );
        if found == 0 {
            return 0;
        }
        let t = triangle.addr();
        let vertices = [e.mem.u32(t), e.mem.u32(t + 4), e.mem.u32(t + 8)].map(Ptr::new);
        typed_call!(
            super::FAMILY,
            0x00eb_72b0,
            barycentric_weights(
                e,
                vertices[0],
                vertices[1],
                vertices[2],
                Ptr::new(point_a),
                Ptr::new(weights_a),
            )
        );
        typed_call!(
            super::FAMILY,
            0x00eb_72b0,
            barycentric_weights(
                e,
                vertices[0],
                vertices[1],
                vertices[2],
                Ptr::new(point_b),
                Ptr::new(weights_b),
            )
        );
        let a = [
            load_f32(e, weights_a),
            load_f32(e, weights_a + 4),
            load_f32(e, weights_a + 8),
        ];
        let b = [weights_b, weights_b + 4, weights_b + 8];
        let best = best_time.addr();
        let cut = |axis: usize, b_value: f64| {
            let k = round_f32(x87_div(a[axis], x87_sub(a[axis], b_value)));
            (k, x87_sub(1.0, k))
        };
        let keep = |e: &mut Engine, k: f64, rest: f64, late_z: bool| {
            let at = round_f32(x87_add(
                x87_mul(k, op_f32(e, time_b)),
                x87_mul(load_f32(e, time_a), rest),
            ));
            if !(load_f32(e, best) > at) {
                return 1;
            }
            e.mem.set_u32(best, x87_store32(at));
            let z = if late_z {
                x87_mul(k, load_f32(e, point_b + 8))
            } else {
                x87_mul(k, op_f32(e, point_b + 8))
            };
            let far = [
                x87_store32(x87_mul(load_f32(e, point_b), k)),
                x87_store32(x87_mul(load_f32(e, point_b + 4), k)),
                x87_store32(z),
            ];
            let rest = round_f32(rest);
            let near = [
                x87_store32(x87_mul(load_f32(e, point_a), rest)),
                x87_store32(x87_mul(load_f32(e, point_a + 4), rest)),
                x87_store32(x87_mul(rest, op_f32(e, point_a + 8))),
            ];
            let point = [0usize, 1, 2]
                .map(|axis| x87_store32(x87_add(x87_load32(near[axis]), x87_m32(far[axis]))));
            write_point(e, best_point.addr(), point);
            1
        };
        if a[0] < 0.0 {
            let b0 = load_f32(e, b[0]);
            if b0 < 0.0 {
                return 0;
            }
            let (k, rest) = cut(0, b0);
            let second = round_f32(x87_add(x87_mul(load_f32(e, b[1]), k), x87_mul(a[1], rest)));
            if !(second >= 0.0) {
                return 0;
            }
            let third = round_f32(x87_add(x87_mul(load_f32(e, b[2]), k), x87_mul(a[2], rest)));
            if !(third >= 0.0) {
                return 0;
            }
            return keep(e, k, rest, false);
        }
        if a[1] < 0.0 {
            let b1 = load_f32(e, b[1]);
            if b1 < 0.0 {
                return 0;
            }
            let (k, rest) = cut(1, b1);
            let first = round_f32(x87_add(x87_mul(k, op_f32(e, b[0])), x87_mul(a[0], rest)));
            if !(first >= 0.0) {
                return 0;
            }
            let third = round_f32(x87_add(x87_mul(load_f32(e, b[2]), k), x87_mul(a[2], rest)));
            if !(third >= 0.0) {
                return 0;
            }
            return keep(e, k, rest, true);
        }
        if a[2] < 0.0 {
            let b2 = load_f32(e, b[2]);
            if b2 < 0.0 {
                return 0;
            }
            let (k, rest) = cut(2, b2);
            let first = round_f32(x87_add(x87_mul(k, op_f32(e, b[0])), x87_mul(a[0], rest)));
            if !(first >= 0.0) {
                return 0;
            }
            let second = round_f32(x87_add(x87_mul(load_f32(e, b[1]), k), x87_mul(a[1], rest)));
            if !(second >= 0.0) {
                return 0;
            }
            return keep(e, k, rest, true);
        }
        let at = load_f32(e, time_a);
        if !(load_f32(e, best) > at) {
            return 1;
        }
        e.mem.set_u32(best, x87_store32(at));
        copy_point(e, best_point.addr(), point_a);
        1
    })
}

// Typed from 00eb8250
pub fn triangle_edges_contact(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    velocity: Ptr,
    time: f32,
    best_time: Ptr,
    best_point: Ptr,
) -> u32 {
    let f = first.addr();
    let s = second.addr();
    let b0 = e.mem.u32(s);
    let b1 = e.mem.u32(s + 4);
    let b2 = e.mem.u32(s + 8);
    let edge = |e: &Engine, to: u32| {
        [0u32, 4, 8]
            .map(|offset| round_f32(x87_sub(load_f32(e, to + offset), op_f32(e, b0 + offset))))
    };
    let [ax, ay, az] = edge(e, b1);
    let [bx, by, bz] = edge(e, b2);
    let normal = [
        x87_store32(x87_sub(x87_mul(bz, ay), x87_mul(by, az))),
        x87_store32(x87_sub(x87_mul(az, bx), x87_mul(bz, ax))),
        x87_store32(x87_sub(x87_mul(ax, by), x87_mul(bx, ay))),
    ];
    let constant = x87_store32(x87_add(
        x87_add(
            x87_mul(load_f32(e, b0 + 4), x87_m32(normal[1])),
            x87_mul(load_f32(e, b0), x87_m32(normal[0])),
        ),
        x87_mul(load_f32(e, b0 + 8), x87_m32(normal[2])),
    ));
    let time_bits = x87_quiet_bits(time.to_bits());
    let const_bits = x87_quiet_bits(constant);
    let a = [e.mem.u32(f), e.mem.u32(f + 4), e.mem.u32(f + 8)];
    e.with_stack(12, |e, n| {
        write_point(e, n.addr(), normal);
        let mut found = 0u32;
        for (from, to) in [(a[0], a[1]), (a[0], a[2]), (a[1], a[2])] {
            found |= typed_call!(
                super::FAMILY,
                0x00eb_7dc0,
                edge_triangle_contact(
                    e,
                    Ptr::new(from),
                    Ptr::new(to),
                    second,
                    n,
                    f32::from_bits(const_bits),
                    velocity,
                    f32::from_bits(time_bits),
                    best_time,
                    best_point,
                );
                words from, to, second, n, const_bits, velocity, time_bits, best_time, best_point
            );
        }
        found
    })
}

// Typed from 00eb83b0
pub fn leaves_triangle_contact(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    out_time: Ptr,
    out_point: Ptr,
) -> u32 {
    let a_root = e.mem.u32(first.addr() + OBB_ROOT_OFFSET);
    let b_root = e.mem.u32(second.addr() + OBB_ROOT_OFFSET);
    let va = a_root.wrapping_add(0x10);
    let vb = b_root.wrapping_add(0x10);
    let span = x87_quiet_bits(e.mem.u32(a_root.wrapping_add(4)));
    let no_contact = x87_quiet_bits(e.mem.u32(NO_CONTACT_FLOAT));
    e.with_stack(0x2c, |e, locals| {
        let base = locals.addr();
        let (best_a, best_b) = (base, base + 4);
        let (point_a, point_b) = (base + 8, base + 0x14);
        let relative = base + 0x20;
        let verts_a = first.addr() + LEAF_VERTICES_OFFSET;
        let verts_b = second.addr() + LEAF_VERTICES_OFFSET;
        e.mem.set_u32(best_a, no_contact);
        write_point(e, relative, diff_point(e, va, vb));
        let found_a = typed_call!(
            super::FAMILY,
            0x00eb_8250,
            triangle_edges_contact(
                e,
                Ptr::new(verts_a),
                Ptr::new(verts_b),
                Ptr::new(relative),
                f32::from_bits(span),
                Ptr::new(best_a),
                Ptr::new(point_a),
            );
            words verts_a, verts_b, relative, span, best_a, point_a
        );
        e.mem.set_u32(best_b, no_contact);
        write_point(e, relative, diff_point(e, vb, va));
        let found_b = typed_call!(
            super::FAMILY,
            0x00eb_8250,
            triangle_edges_contact(
                e,
                Ptr::new(verts_b),
                Ptr::new(verts_a),
                Ptr::new(relative),
                f32::from_bits(span),
                Ptr::new(best_b),
                Ptr::new(point_b),
            );
            words verts_b, verts_a, relative, span, best_b, point_b
        );
        let point = if found_a != 0 {
            let a_time = load_f32(e, best_a);
            if found_b != 0 {
                let b_time = load_f32(e, best_b);
                if b_time >= a_time {
                    e.mem.set_u32(out_time.addr(), x87_store32(a_time));
                    let shift = motion(e, vb, a_time, MotionOrder::Mixed);
                    [0u32, 1, 2].map(|axis| {
                        x87_store32(x87_add(
                            load_f32(e, point_a + 4 * axis),
                            x87_m32(shift[axis as usize]),
                        ))
                    })
                } else {
                    e.mem.set_u32(out_time.addr(), x87_store32(b_time));
                    let shift = motion(e, va, b_time, MotionOrder::Mixed);
                    [0u32, 1, 2].map(|axis| {
                        x87_store32(x87_add(
                            load_f32(e, point_b + 4 * axis),
                            x87_m32(shift[axis as usize]),
                        ))
                    })
                }
            } else {
                e.mem.set_u32(out_time.addr(), x87_store32(a_time));
                let shift = motion(e, vb, a_time, MotionOrder::Mixed);
                [0u32, 1, 2].map(|axis| {
                    x87_store32(x87_add(
                        x87_load32(shift[axis as usize]),
                        op_f32(e, point_a + 4 * axis),
                    ))
                })
            }
        } else if found_b != 0 {
            let b_time = load_f32(e, best_b);
            e.mem.set_u32(out_time.addr(), x87_store32(b_time));
            let shift = motion(e, va, b_time, MotionOrder::Mixed);
            [0u32, 1, 2].map(|axis| {
                x87_store32(x87_add(
                    x87_load32(shift[axis as usize]),
                    op_f32(e, point_b + 4 * axis),
                ))
            })
        } else {
            return 0;
        };
        write_point(e, out_point.addr(), point);
        1
    })
}

// Typed from 00eb85d0
#[allow(clippy::too_many_arguments)]
pub fn triangle_collision(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
    hit: Ptr,
) -> u32 {
    e.with_stack(0x40, |e, record| {
        let r = record.addr();
        e.mem.set_u32(r + 4, second);
        e.mem.set_u32(r + 8, third);
        e.mem.set_u32(r + 0x38, 0);
        e.mem.set_u32(r + 0x3c, 0);
        e.mem.set_u32(r, first);
        e.mem.set_u32(r + 0x0c, fourth);
        let found = typed_call!(
            super::FAMILY,
            0x00eb_83b0,
            leaves_triangle_contact(e, this, other, Ptr::new(r + 0x10), Ptr::new(r + 0x14))
        );
        if found == 0 {
            return 0;
        }
        e.mem.set_u8(hit.addr(), 1);
        e.mem.set_u32(r + 0x38, this.addr() + LEAF_VERTICES_OFFSET);
        e.mem.set_u32(r + 0x3c, other.addr() + LEAF_VERTICES_OFFSET);
        typed_call!(
            super::FAMILY,
            0x00eb_f4a0,
            super::obb_box::normal_at(
                e,
                Ptr::new(this.addr() + OBB_BOX_OFFSET),
                Ptr::new(r + 0x14),
                Ptr::new(r + 0x20),
            )
        );
        typed_call!(
            super::FAMILY,
            0x00eb_f4a0,
            super::obb_box::normal_at(
                e,
                Ptr::new(other.addr() + OBB_BOX_OFFSET),
                Ptr::new(r + 0x14),
                Ptr::new(r + 0x2c),
            )
        );
        typed_call!(
            super::FAMILY,
            0x00eb_9a50,
            super::obb_node::report_collision(e, this, record)
        )
    })
}

// Typed from 00eb8680
#[allow(clippy::too_many_arguments)]
pub fn test_collision(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
    this_owner: u32,
    other_owner: u32,
    context: u32,
    depth: u32,
    this_stamp: u32,
    other_stamp: u32,
) -> bool {
    let base = this.addr();
    let o = other.addr();
    refresh_obb_node(e, base, this_owner, this_stamp);
    refresh_obb_node(e, o, other_owner, other_stamp);
    let overlap = typed_call!(
        super::FAMILY,
        0x00eb_a680,
        super::obb_box::test_intersection(
            e,
            Ptr::new(base + OBB_BOX_OFFSET),
            Ptr::new(o + OBB_BOX_OFFSET),
        );
        registers base + OBB_BOX_OFFSET, o + OBB_BOX_OFFSET
    )
    .u32();
    if overlap == 0 {
        return false;
    }
    if is_obb_leaf(e, o) || depth == 0 {
        return true;
    }
    let left = e.mem.u32(o + OBB_LEFT_OFFSET);
    if left == 0 && e.mem.u32(o + OBB_RIGHT_OFFSET) == 0 {
        return true;
    }
    let next = depth.wrapping_sub(1);
    let words = |child: u32| {
        args![
            child,
            this_owner,
            other_owner,
            context,
            next,
            this_stamp,
            other_stamp
        ]
    };
    if e.vcall(base, SLOT_TEST_COLLISION, &words(left)).bool() {
        return true;
    }
    let right = e.mem.u32(o + OBB_RIGHT_OFFSET);
    e.vcall(base, SLOT_TEST_COLLISION, &words(right)).bool()
}

// Typed from 00eb8790
#[allow(clippy::too_many_arguments)]
pub fn find_collisions(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
    first: u32,
    second: u32,
    this_owner: u32,
    other_owner: u32,
    limit: u32,
    depth: u32,
    this_stamp: u32,
    other_stamp: u32,
    hit: Ptr,
) -> u32 {
    let base = this.addr();
    let o = other.addr();
    refresh_obb_node(e, base, this_owner, this_stamp);
    refresh_obb_node(e, o, other_owner, other_stamp);
    let overlap = typed_call!(
        super::FAMILY,
        0x00eb_a680,
        super::obb_box::test_intersection(
            e,
            Ptr::new(base + OBB_BOX_OFFSET),
            Ptr::new(o + OBB_BOX_OFFSET),
        );
        registers base + OBB_BOX_OFFSET, o + OBB_BOX_OFFSET
    )
    .u32();
    if overlap == 0 {
        return overlap;
    }
    let box_box = |e: &mut Engine| {
        typed_call!(
            super::FAMILY,
            0x00eb_9b00,
            super::obb_node::box_box_collision(
                e,
                this,
                other,
                first,
                second,
                this_owner,
                other_owner,
                hit,
            )
        )
    };
    if is_obb_leaf(e, o) {
        if (limit as i32) < 0 && (depth as i32) < 0 {
            return typed_call!(
                super::FAMILY,
                0x00eb_85d0,
                triangle_collision(e, this, other, first, second, this_owner, other_owner, hit)
            );
        }
        return box_box(e);
    }
    let left = e.mem.u32(o + OBB_LEFT_OFFSET);
    if depth == 0 || (left == 0 && e.mem.u32(o + OBB_RIGHT_OFFSET) == 0) {
        return box_box(e);
    }
    let next = depth.wrapping_sub(1);
    let words = |child: u32| {
        args![
            child,
            first,
            second,
            this_owner,
            other_owner,
            limit,
            next,
            this_stamp,
            other_stamp,
            hit
        ]
    };
    let found = e.vcall(base, SLOT_FIND_COLLISIONS, &words(left)).u32();
    if (found as i32) >= 1 {
        return found;
    }
    let right = e.mem.u32(o + OBB_RIGHT_OFFSET);
    let found = e.vcall(base, SLOT_FIND_COLLISIONS, &words(right)).u32();
    if (found as i32) < 1 {
        0
    } else {
        found
    }
}

// Typed from 00eb8930
#[allow(clippy::too_many_arguments)]
pub fn find_intersections(
    e: &mut Engine,
    this: Ptr,
    origin: Ptr,
    direction: Ptr,
    pick: Ptr,
    hit: Ptr,
    owner: u32,
    stamp: u32,
) -> u32 {
    let base = this.addr();
    refresh_obb_node(e, base, owner, stamp);
    let p = pick.addr();
    let cull = (stamp & 0xffff_ff00) | u32::from(e.mem.u8(p + 0x10));
    e.with_stack(0x24, |e, locals| {
        let v_out = locals.addr();
        let u_out = v_out + 4;
        let t_out = v_out + 8;
        let point = v_out + 0x0c;
        let normal = v_out + 0x18;
        let v0 = e.mem.u32(base + LEAF_VERTICES_OFFSET);
        let v1 = e.mem.u32(base + LEAF_VERTICES_OFFSET + 4);
        let v2 = e.mem.u32(base + LEAF_VERTICES_OFFSET + 8);
        let found = typed_call!(
            crate::dispatch::FAMILY,
            0x00ea_db90,
            crate::dispatch::ray::ray_hits_triangle(
                e,
                origin,
                direction,
                Ptr::new(v0),
                Ptr::new(v1),
                Ptr::new(v2),
                cull,
                Ptr::new(point),
                Ptr::new(t_out),
                Ptr::new(u_out),
                Ptr::new(v_out),
            );
            registers origin, direction, v0, v1, v2, cull, point, t_out, u_out, v_out
        )
        .u8();
        e.mem.set_u8(hit.addr(), found);
        if found == 0 {
            return;
        }
        let record = e.call(NEXT_PICK_RECORD, &args![p + 0x18, owner]).u32();
        copy_point(e, record.wrapping_add(8), point);
        let distance = x87_quiet_bits(e.mem.u32(t_out));
        e.mem.set_u32(record.wrapping_add(0x14), distance);
        if e.mem.u8(p + 0x31) == 0 {
            return;
        }
        let v0 = e.mem.u32(base + LEAF_VERTICES_OFFSET);
        let v1 = e.mem.u32(base + LEAF_VERTICES_OFFSET + 4);
        let v2 = e.mem.u32(base + LEAF_VERTICES_OFFSET + 8);
        let edge = |e: &Engine, to: u32| {
            [0u32, 4, 8].map(|offset| {
                round_f32(x87_sub(
                    load_f32(e, to.wrapping_add(offset)),
                    op_f32(e, v0.wrapping_add(offset)),
                ))
            })
        };
        let [ax, ay, az] = edge(e, v1);
        let [bx, by, bz] = edge(e, v2);
        let x = x87_store32(x87_sub(x87_mul(bz, ay), x87_mul(az, by)));
        let y = x87_store32(x87_sub(x87_mul(az, bx), x87_mul(bz, ax)));
        let z = x87_store32(x87_sub(x87_mul(by, ax), x87_mul(bx, ay)));
        write_point(e, normal, [x, y, z]);
        unitize_point(e, normal);
        copy_point(e, record.wrapping_add(0x28), normal);
    });
    0
}

// Typed from 00eb8ab0
pub fn node_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let left = e.mem.u32(base + OBB_LEFT_OFFSET);
    e.mem.set_u32(base, NI_OBB_NODE_VTABLE);
    if left == 0 {
        return;
    }
    e.vcall(left, SLOT_DESTRUCTOR, &args![1u32]);
    let right = e.mem.u32(base + OBB_RIGHT_OFFSET);
    if right != 0 {
        e.vcall(right, SLOT_DESTRUCTOR, &args![1u32]);
    }
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00eb_6b50, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00eb_6b70, has_children(Ptr) -> u32),
        entry!(0x00eb_6b90, construct(Ptr, u32, Ptr, Ptr, Ptr, u32) -> Ptr),
        entry!(0x00eb_72b0, barycentric_weights(Ptr, Ptr, Ptr, Ptr, Ptr)),
        entry!(
            0x00eb_7440,
            edge_plane_crossing(f32, Ptr, f32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> u32
        ),
        entry!(
            0x00eb_7dc0,
            edge_triangle_contact(Ptr, Ptr, Ptr, Ptr, f32, Ptr, f32, Ptr, Ptr) -> u32
        ),
        entry!(
            0x00eb_8250,
            triangle_edges_contact(Ptr, Ptr, Ptr, f32, Ptr, Ptr) -> u32
        ),
        entry!(0x00eb_83b0, leaves_triangle_contact(Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(
            0x00eb_85d0,
            triangle_collision(Ptr, Ptr, u32, u32, u32, u32, Ptr) -> u32
        ),
        entry!(
            0x00eb_8680,
            test_collision(Ptr, Ptr, u32, u32, u32, u32, u32, u32) -> bool
        ),
        entry!(
            0x00eb_8790,
            find_collisions(Ptr, Ptr, u32, u32, u32, u32, u32, u32, u32, u32, Ptr) -> u32
        ),
        entry!(
            0x00eb_8930,
            find_intersections(Ptr, Ptr, Ptr, Ptr, Ptr, u32, u32) -> u32
        ),
        entry!(0x00eb_8ab0, node_destruct(Ptr)),
    ]
}
