//! `NiOBBRoot` and `NiOBBox`: root lifecycle/dispatch, box transforms, ray/box intersection, and contact finding.

use super::query_helpers::{
    add_points, copy_point, load_f32, load_f64, mm_free, op_f32, product_f32, round_f32,
    scale_point, unitize_point,
};
use engine_core::prelude::*;
use engine_core::typed::leaf;
use engine_core::typed_call;

const NI_OBB_ROOT_VTABLE: u32 = 0x010f_1b44;
const ROOT_TREE_OFFSET: u32 = 0x08;
const ROOT_STAMP_OFFSET: u32 = 0x50;
const SLOT_DESTRUCTOR: u32 = 0x00;
const SLOT_TEST_COLLISION: u32 = 0x08;
const SLOT_FIND_COLLISIONS: u32 = 0x0c;

const FLAT_EXTENT_LIMIT: u32 = 0x0103_2980;
const RAY_START_FLOAT: u32 = 0x0101_5f5c;
const RAY_END_FLOAT: u32 = 0x0101_6970;
const PARALLEL_RAY_LIMIT: u32 = 0x0109_a3a0;
const PARALLEL_EDGE_LIMIT: u32 = 0x0109_59f4;

const EDGE_SLOTS: [[u32; 8]; 9] = [
    [0x128, 0x140, 0x158, 0x170, 0x470, 0x2f0, 0x3b0, 0x2d8],
    [0x188, 0x1a0, 0x1b8, 0x1d0, 0x428, 0x320, 0x3c8, 0x308],
    [0x1e8, 0x200, 0x218, 0xa4, 0x458, 0x350, 0x3e0, 0x338],
    [0x248, 0x260, 0x278, 0x290, 0xb0, 0x380, 0x3f8, 0x368],
    [0xbc, 0xec, 0x11c, 0x14c, 0x164, 0x134, 0x104, 0xd4],
    [0x17c, 0x1ac, 0x1dc, 0x20c, 0x224, 0x1f4, 0x1c4, 0x194],
    [0x23c, 0x26c, 0x29c, 0x2cc, 0x2e4, 0x2b4, 0x284, 0x254],
    [0x2fc, 0x32c, 0x35c, 0x38c, 0x3a4, 0x374, 0x344, 0x314],
    [0x3bc, 0x3ec, 0x41c, 0x44c, 0x464, 0x434, 0x404, 0x3d4],
];

type SweptTerm = (f64, f64, f64, f64, u32);
type EdgePair = ([(u32, f64); 4], (usize, f64), (usize, f64));

enum Sweep {
    Separated,
    Contact(f64, i32),
    Overlapping,
}

struct FirstContact {
    time: f64,
    axis: u32,
    side: i32,
}

impl FirstContact {
    fn take(&mut self, axis: u32, sweep: Sweep) -> bool {
        match sweep {
            Sweep::Separated => false,
            Sweep::Contact(time, side) => {
                if time > self.time {
                    *self = FirstContact { time, axis, side };
                }
                true
            }
            Sweep::Overlapping => true,
        }
    }
}

fn sum3_products(e: &Engine, terms: [(u32, u32); 3]) -> f64 {
    let [a, b, c] = terms.map(|(loaded, multiplier)| product_f32(e, loaded, multiplier));
    x87_add(x87_add(a, b), c)
}

fn stored_abs(value: f64) -> f64 {
    round_f32(value).abs()
}

fn project(e: &Engine, axis: u32, vector: [f64; 3]) -> f64 {
    let term = |i: u32| x87_mul(load_f32(e, axis + 4 * i), vector[i as usize]);
    round_f32(x87_add(x87_add(term(0), term(1)), term(2)))
}

fn face_separates(start: f64, end: f64, radius: f64) -> bool {
    if radius < start && end > radius {
        return true;
    }
    let minus = round_f32(-radius);
    minus > start && end < minus
}

fn edge_separates(start: f64, end: f64, radius: f64) -> bool {
    if radius < start {
        return end > radius;
    }
    let minus = round_f32(-radius);
    minus > start && end < minus
}

fn edge_radius(e: &Engine, terms: [(u32, f64); 4]) -> f64 {
    let [a, b, c, d] = terms.map(|(extent, c)| stored_abs(x87_mul(load_f32(e, extent), c)));
    round_f32(x87_add(round_f32(x87_add(a, b)), round_f32(x87_add(c, d))))
}

fn swept_separates(e: &Engine, distance: f64, terms: [SweptTerm; 3], own: f64) -> bool {
    let [a, b, c] = terms.map(|(p, cp, q, cq, extent)| {
        let t = stored_abs(x87_sub(x87_mul(p, cp), x87_mul(q, cq)));
        x87_mul(t, op_f32(e, extent))
    });
    let radius = round_f32(x87_add(round_f32(x87_add(x87_add(a, b), c)), own));
    radius < distance
}

fn swept_own(e: &Engine, first: (f64, u32), second: (f64, u32)) -> f64 {
    round_f32(x87_add(
        x87_mul(first.0, op_f32(e, first.1)),
        x87_mul(second.0, op_f32(e, second.1)),
    ))
}

fn axis_products(e: &Engine, a: u32, b: u32) -> [[f64; 3]; 3] {
    [0u32, 1, 2].map(|i| {
        [0u32, 1, 2].map(|j| {
            let (p, q) = (b + 0x48 + 0x0c * j, a + 0x48 + 0x0c * i);
            round_f32(sum3_products(e, [(p, q), (p + 4, q + 4), (p + 8, q + 8)]))
        })
    })
}

fn edge_pairs(a: u32, b: u32, c: &[[f64; 3]; 3]) -> [EdgePair; 9] {
    let (ax, ay, az) = (a + 0x6c, a + 0x70, a + 0x74);
    let (bx, by, bz) = (b + 0x6c, b + 0x70, b + 0x74);
    [
        (
            [(by, c[0][2]), (bz, c[0][1]), (ay, c[2][0]), (az, c[1][0])],
            (2, c[1][0]),
            (1, c[2][0]),
        ),
        (
            [(bx, c[0][2]), (bz, c[0][0]), (ay, c[2][1]), (az, c[1][1])],
            (2, c[1][1]),
            (1, c[2][1]),
        ),
        (
            [(bx, c[0][1]), (by, c[0][0]), (ay, c[2][2]), (az, c[1][2])],
            (2, c[1][2]),
            (1, c[2][2]),
        ),
        (
            [(ax, c[2][0]), (az, c[0][0]), (by, c[1][2]), (bz, c[1][1])],
            (0, c[2][0]),
            (2, c[0][0]),
        ),
        (
            [(bx, c[1][2]), (bz, c[1][0]), (ax, c[2][1]), (az, c[0][1])],
            (0, c[2][1]),
            (2, c[0][1]),
        ),
        (
            [(bx, c[1][1]), (by, c[1][0]), (ax, c[2][2]), (az, c[0][2])],
            (0, c[2][2]),
            (2, c[0][2]),
        ),
        (
            [(by, c[2][2]), (bz, c[2][1]), (ax, c[1][0]), (ay, c[0][0])],
            (1, c[0][0]),
            (0, c[1][0]),
        ),
        (
            [(bx, c[2][2]), (bz, c[2][0]), (ax, c[1][1]), (ay, c[0][1])],
            (1, c[0][1]),
            (0, c[1][1]),
        ),
        (
            [(bx, c[2][1]), (by, c[2][0]), (ax, c[1][2]), (ay, c[0][2])],
            (1, c[0][2]),
            (0, c[1][2]),
        ),
    ]
}

fn sweep(start: f64, end: f64, radius: f64, time: f64) -> Sweep {
    if radius < start {
        if end > radius {
            return Sweep::Separated;
        }
        let at = x87_div(x87_mul(x87_sub(radius, start), time), x87_sub(end, start));
        return Sweep::Contact(round_f32(at), 1);
    }
    let minus = round_f32(-radius);
    if minus > start {
        if end < minus {
            return Sweep::Separated;
        }
        let at = x87_div(x87_mul(x87_sub(minus, start), time), x87_sub(end, start));
        return Sweep::Contact(round_f32(at), -1);
    }
    Sweep::Overlapping
}

fn signed_extent(e: &Engine, c: f64, polarity: i32, side: i32, extent: u32) -> f64 {
    let factor = if c > 0.0 {
        polarity * side
    } else if c < 0.0 {
        -polarity * side
    } else {
        return 0.0;
    };
    round_f32(x87_mul(f64::from(factor), op_f32(e, extent)))
}

fn permutation_sign(i: usize, m: usize) -> i32 {
    if (i + 1) % 3 == m {
        1
    } else {
        -1
    }
}

fn write_contact_point(
    e: &mut Engine,
    frame: u32,
    from: (u32, u32, u32),
    coefficients: [f64; 3],
    time: u32,
    slots: [u32; 8],
    out: u32,
) {
    let (center, velocity, axes) = from;
    let [x, y, z] = coefficients.map(x87_store32);
    let along_z = scale_point(e, frame + slots[0], z, axes + 0x18);
    let along_y = scale_point(e, frame + slots[1], y, axes + 0x0c);
    let along_x = scale_point(e, frame + slots[2], x, axes);
    let moved = scale_point(e, frame + slots[3], time, velocity);
    let mut point = center;
    for (slot, term) in slots[4..].iter().zip([moved, along_x, along_y, along_z]) {
        point = add_points(e, point, frame + slot, term);
    }
    copy_point(e, out, point);
}

// Typed from 00eb5fc0
pub fn root_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    let tree = e.mem.u32(base + ROOT_TREE_OFFSET);
    e.mem.set_u32(base, NI_OBB_ROOT_VTABLE);
    if tree != 0 {
        e.vcall(tree, SLOT_DESTRUCTOR, &args![1u32]);
    }
    if flags & 1 != 0 {
        mm_free(e, base);
    }
    this
}

// Typed from 00eb5ff0
pub fn root_test_collision(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) -> u8 {
    if this == other {
        return 0;
    }
    let tree = e.mem.u32(this.addr() + ROOT_TREE_OFFSET);
    let stamp = e.mem.u32(this.addr() + ROOT_STAMP_OFFSET);
    let other_stamp = e.mem.u32(other.addr() + ROOT_STAMP_OFFSET);
    let other_tree = e.mem.u32(other.addr() + ROOT_TREE_OFFSET);
    e.vcall(
        tree,
        SLOT_TEST_COLLISION,
        &args![other_tree, first, second, third, fourth, stamp, other_stamp],
    )
    .u8()
}

// Typed from 00eb6030
#[allow(clippy::too_many_arguments)]
pub fn root_find_collisions(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
    sixth: u32,
    seventh: u32,
) -> u32 {
    if this == other {
        return 0;
    }
    let tree = e.mem.u32(this.addr() + ROOT_TREE_OFFSET);
    let stamp = e.mem.u32(this.addr() + ROOT_STAMP_OFFSET);
    let other_stamp = e.mem.u32(other.addr() + ROOT_STAMP_OFFSET);
    let other_tree = e.mem.u32(other.addr() + ROOT_TREE_OFFSET);
    e.vcall(
        tree,
        SLOT_FIND_COLLISIONS,
        &args![
            other_tree,
            first,
            second,
            third,
            fourth,
            fifth,
            sixth,
            stamp,
            other_stamp,
            seventh
        ],
    )
    .u32()
}

// Typed from 00eba480
pub fn transform(e: &mut Engine, this: Ptr, transform: Ptr) {
    let b = this.addr();
    let t = transform.addr();
    let rotated = [
        sum3_products(e, [(t, b), (t + 4, b + 4), (t + 8, b + 8)]),
        sum3_products(e, [(t + 0x0c, b), (t + 0x10, b + 4), (t + 0x14, b + 8)]),
        sum3_products(e, [(t + 0x1c, b + 4), (t + 0x18, b), (t + 0x20, b + 8)]),
    ]
    .map(x87_store32);
    let scale = round_f32(load_f32(e, t + 0x30));
    let scaled = [
        x87_store32(x87_mul(x87_load32(rotated[0]), scale)),
        x87_store32(x87_mul(x87_load32(rotated[1]), scale)),
        x87_store32(x87_mul(scale, x87_m32(rotated[2]))),
    ];
    for (axis, word) in (0u32..).zip(scaled.iter()) {
        let offset = 4 * axis;
        let center = x87_add(load_f32(e, t + 0x24 + offset), x87_m32(*word));
        e.mem.set_u32(b + 0x3c + offset, x87_store32(center));
    }
    let x0 = sum3_products(e, [(t, b + 0x0c), (b + 0x10, t + 4), (t + 8, b + 0x14)]);
    let y0 = sum3_products(
        e,
        [
            (t + 0x0c, b + 0x0c),
            (b + 0x10, t + 0x10),
            (t + 0x14, b + 0x14),
        ],
    );
    let z0 = sum3_products(
        e,
        [
            (b + 0x10, t + 0x1c),
            (t + 0x18, b + 0x0c),
            (t + 0x20, b + 0x14),
        ],
    );
    for (offset, value) in [(0x48u32, x0), (0x4c, y0), (0x50, z0)] {
        e.mem.set_u32(b + offset, x87_store32(value));
    }
    let x1 = sum3_products(e, [(b + 0x1c, t + 4), (b + 0x18, t), (b + 0x20, t + 8)]);
    let y1 = sum3_products(
        e,
        [
            (b + 0x1c, t + 0x10),
            (b + 0x18, t + 0x0c),
            (t + 0x14, b + 0x20),
        ],
    );
    let z1 = sum3_products(
        e,
        [
            (b + 0x1c, t + 0x1c),
            (b + 0x18, t + 0x18),
            (b + 0x20, t + 0x20),
        ],
    );
    for (offset, value) in [(0x54u32, x1), (0x58, y1), (0x5c, z1)] {
        e.mem.set_u32(b + offset, x87_store32(value));
    }
    let x2 = sum3_products(e, [(b + 0x24, t), (b + 0x28, t + 4), (b + 0x2c, t + 8)]);
    let y2 = sum3_products(
        e,
        [
            (b + 0x24, t + 0x0c),
            (b + 0x28, t + 0x10),
            (t + 0x14, b + 0x2c),
        ],
    );
    let z2 = sum3_products(
        e,
        [
            (t + 0x1c, b + 0x28),
            (t + 0x18, b + 0x24),
            (b + 0x2c, t + 0x20),
        ],
    );
    for (offset, value) in [(0x60u32, x2), (0x64, y2), (0x68, z2)] {
        e.mem.set_u32(b + offset, x87_store32(value));
    }
    for axis in 0..3u32 {
        let extent = product_f32(e, b + 0x30 + 4 * axis, t + 0x30);
        e.mem.set_u32(b + 0x6c + 4 * axis, x87_store32(extent));
    }
}

// Typed from 00eba680
pub fn test_intersection(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let (a, b) = (this.addr(), other.addr());
    e.with_stack(0x6c, |e, frame| {
        let frame = frame.addr();
        let (d_at, v_at, n_at) = (frame + 0x3c, frame + 0x30, frame + 0x18);
        let (root_b, root_a) = (e.mem.u32(b + 0x78), e.mem.u32(a + 0x78));
        for i in [0u32, 4, 8] {
            let d = x87_sub(load_f32(e, b + 0x3c + i), op_f32(e, a + 0x3c + i));
            e.mem.set_u32(d_at + i, x87_store32(d));
        }
        for i in [0u32, 4, 8] {
            let v = x87_sub(load_f32(e, root_b + 0x10 + i), op_f32(e, root_a + 0x10 + i));
            e.mem.set_u32(v_at + i, x87_store32(v));
        }
        let time = round_f32(load_f32(e, root_a + 4));
        let d = [0u32, 4, 8].map(|i| load_f32(e, d_at + i));
        let v = [0u32, 4, 8].map(|i| load_f32(e, v_at + i));
        let axis_a = |i: usize| a + 0x48 + [0u32, 0x0c, 0x18][i];
        let axis_b = |j: usize| b + 0x48 + [0u32, 0x0c, 0x18][j];
        let extent_a = |i: usize| a + 0x6c + [0u32, 4, 8][i];
        let extent_b = |j: usize| b + 0x6c + [0u32, 4, 8][j];
        let c = axis_products(e, a, b);
        let start = [0usize, 1, 2].map(|i| project(e, axis_a(i), d));
        let end = [0usize, 1, 2]
            .map(|i| round_f32(x87_add(x87_mul(project(e, axis_a(i), v), time), start[i])));
        for i in [0usize, 1, 2] {
            let [p, q, r] =
                [0usize, 1, 2].map(|j| stored_abs(x87_mul(load_f32(e, extent_b(j)), c[i][j])));
            let sum = round_f32(x87_add(x87_add(p, q), r));
            let radius = round_f32(x87_add(sum, load_f32(e, extent_a(i)).abs()));
            if face_separates(start[i], end[i], radius) {
                return false;
            }
        }
        for j in [0usize, 1, 2] {
            let s0 = project(e, axis_b(j), d);
            let s1 = round_f32(x87_add(x87_mul(project(e, axis_b(j), v), time), s0));
            let [p, q, r] =
                [0usize, 1, 2].map(|i| stored_abs(x87_mul(load_f32(e, extent_a(i)), c[i][j])));
            let sum = round_f32(x87_add(x87_add(p, q), r));
            let radius = round_f32(x87_add(sum, load_f32(e, extent_b(j)).abs()));
            if face_separates(s0, s1, radius) {
                return false;
            }
        }
        let (ax, ay, az) = (extent_a(0), extent_a(1), extent_a(2));
        let (bx, by, bz) = (extent_b(0), extent_b(1), extent_b(2));
        for (terms, (p, cp), (q, cq)) in edge_pairs(a, b, &c) {
            let radius = edge_radius(e, terms);
            let s0 = round_f32(x87_sub(x87_mul(start[p], cp), x87_mul(start[q], cq)));
            let s1 = round_f32(x87_sub(x87_mul(end[p], cp), x87_mul(end[q], cq)));
            if edge_separates(s0, s1, radius) {
                return false;
            }
        }
        typed_call!(
            crate::forms::FAMILY,
            0x004b_3800,
            crate::forms::impact_records::compute_cross_product(
                e,
                Ptr::new(v_at),
                Ptr::new(n_at),
                Ptr::new(d_at),
            )
        );
        let dot = |e: &mut Engine, lhs: u32, rhs: u32| {
            round_f32(
                typed_call!(leaf::FAMILY, 0x004b_6190, leaf::point3_dot(e, lhs, rhs))
                    .into_ret()
                    .f64(),
            )
        };
        let distance = |e: &mut Engine, axis: u32| {
            round_f32(
                typed_call!(leaf::FAMILY, 0x004b_6190, leaf::point3_dot(e, axis, n_at))
                    .into_ret()
                    .f64()
                    .abs(),
            )
        };
        let q1 = dot(e, v_at, axis_a(1));
        let q2 = dot(e, v_at, axis_a(2));
        let (aq1, aq2) = (q1.abs(), q2.abs());
        let n = distance(e, axis_a(0));
        let own = swept_own(e, (aq2, ay), (aq1, az));
        let terms = [
            (q2, c[1][1], q1, c[2][1], by),
            (q2, c[1][0], q1, c[2][0], bx),
            (q2, c[1][2], q1, c[2][2], bz),
        ];
        if swept_separates(e, n, terms, own) {
            return false;
        }
        let q0 = dot(e, v_at, axis_a(0));
        let aq0 = q0.abs();
        let n = distance(e, axis_a(1));
        let own = swept_own(e, (aq2, ax), (aq0, az));
        let terms = [
            (q0, c[2][1], q2, c[0][1], by),
            (q0, c[2][0], q2, c[0][0], bx),
            (q0, c[2][2], q2, c[0][2], bz),
        ];
        if swept_separates(e, n, terms, own) {
            return false;
        }
        let n = distance(e, axis_a(2));
        let own = swept_own(e, (aq1, ax), (aq0, ay));
        let terms = [
            (q1, c[0][1], q0, c[1][1], by),
            (q1, c[0][0], q0, c[1][0], bx),
            (q1, c[0][2], q0, c[1][2], bz),
        ];
        if swept_separates(e, n, terms, own) {
            return false;
        }
        let r1 = dot(e, v_at, axis_b(1));
        let r2 = dot(e, v_at, axis_b(2));
        let (ar1, ar2) = (r1.abs(), r2.abs());
        let n = distance(e, axis_b(0));
        let own = swept_own(e, (ar1, bz), (ar2, by));
        let terms = [
            (r2, c[0][1], r1, c[0][2], ax),
            (r2, c[1][1], r1, c[1][2], ay),
            (r2, c[2][1], r1, c[2][2], az),
        ];
        if swept_separates(e, n, terms, own) {
            return false;
        }
        let r0 = dot(e, v_at, axis_b(0));
        let ar0 = r0.abs();
        let n = distance(e, axis_b(1));
        let own = swept_own(e, (ar0, bz), (ar2, bx));
        let terms = [
            (r0, c[0][2], r2, c[0][0], ax),
            (r0, c[1][2], r2, c[1][0], ay),
            (r0, c[2][2], r2, c[2][0], az),
        ];
        if swept_separates(e, n, terms, own) {
            return false;
        }
        let n = distance(e, axis_b(2));
        let own = swept_own(e, (ar0, by), (ar1, bx));
        let terms = [
            (r1, c[0][0], r0, c[0][1], ax),
            (r1, c[1][0], r0, c[1][1], ay),
            (r1, c[2][0], r0, c[2][1], az),
        ];
        !swept_separates(e, n, terms, own)
    })
}

// Typed from 00ebc2a0
pub fn find_contact(e: &mut Engine, this: Ptr, other: Ptr, out_time: Ptr, out_point: Ptr) -> bool {
    let (a, b) = (this.addr(), other.addr());
    e.with_stack(0x490, |e, frame| {
        let frame = frame.addr();
        let (d_at, v_at, wide) = (frame + 0x48, frame + 0x54, frame + 0x20);
        for i in [0u32, 4, 8] {
            let d = x87_sub(load_f32(e, b + 0x3c + i), op_f32(e, a + 0x3c + i));
            e.mem.set_u32(d_at + i, x87_store32(d));
        }
        let (root_b, root_a) = (e.mem.u32(b + 0x78), e.mem.u32(a + 0x78));
        for i in [0u32, 4, 8] {
            let v = x87_sub(load_f32(e, root_b + 0x10 + i), op_f32(e, root_a + 0x10 + i));
            e.mem.set_u32(v_at + i, x87_store32(v));
        }
        let time = round_f32(load_f32(e, root_a + 4));
        let d = [0u32, 4, 8].map(|i| load_f32(e, d_at + i));
        let v = [0u32, 4, 8].map(|i| load_f32(e, v_at + i));
        let axis_a = |i: usize| a + 0x48 + [0u32, 0x0c, 0x18][i];
        let axis_b = |j: usize| b + 0x48 + [0u32, 0x0c, 0x18][j];
        let extent_a = |i: usize| a + 0x6c + [0u32, 4, 8][i];
        let extent_b = |j: usize| b + 0x6c + [0u32, 4, 8][j];
        let c = axis_products(e, a, b);
        let mut first = FirstContact {
            time: 0.0,
            axis: 0,
            side: 0,
        };
        let start = [0usize, 1, 2].map(|i| project(e, axis_a(i), d));
        let end = [0usize, 1, 2]
            .map(|i| round_f32(x87_add(x87_mul(project(e, axis_a(i), v), time), start[i])));
        // Matches FalloutNV.exe: axes 1..3 each test their own radius against start[0]/end[0].
        for (axis, i) in (1u32..).zip([0usize, 1, 2]) {
            let [p, q, r] =
                [0usize, 1, 2].map(|j| stored_abs(x87_mul(load_f32(e, extent_b(j)), c[i][j])));
            let sum = round_f32(x87_add(x87_add(p, q), r));
            let radius = round_f32(x87_add(sum, load_f32(e, extent_a(i)).abs()));
            if !first.take(axis, sweep(start[0], end[0], radius, time)) {
                return false;
            }
        }
        for (axis, j) in (4u32..).zip([0usize, 1, 2]) {
            let s0 = project(e, axis_b(j), d);
            let s1 = round_f32(x87_add(x87_mul(project(e, axis_b(j), v), time), s0));
            let [p, q, r] =
                [0usize, 1, 2].map(|i| stored_abs(x87_mul(load_f32(e, extent_a(i)), c[i][j])));
            let sum = round_f32(x87_add(x87_add(p, q), r));
            let radius = round_f32(x87_add(sum, load_f32(e, extent_b(j)).abs()));
            if !first.take(axis, sweep(s0, s1, radius, time)) {
                return false;
            }
        }
        for (axis, (terms, (p, cp), (q, cq))) in (7u32..).zip(edge_pairs(a, b, &c)) {
            let radius = edge_radius(e, terms);
            let s0 = round_f32(x87_sub(x87_mul(start[p], cp), x87_mul(start[q], cq)));
            let s1 = round_f32(x87_sub(x87_mul(end[p], cp), x87_mul(end[q], cq)));
            if !first.take(axis, sweep(s0, s1, radius, time)) {
                return false;
            }
        }
        let latest = x87_store32(first.time);
        e.mem.set_u32(out_time.addr(), latest);
        let velocity_a = e.mem.u32(a + 0x78) + 0x10;
        let side = first.side;
        let (slots, from, coefficients) = match first.axis {
            1..=3 => {
                let i = first.axis as usize - 1;
                let [x, y, z] =
                    [0usize, 1, 2].map(|j| signed_extent(e, c[i][j], -1, side, extent_b(j)));
                let slots = [0x54, 0x30, 0x410, 0x230, 0x47c, 0x20, 0x3c, 0x48];
                (slots, (b + 0x3c, root_b + 0x10, b + 0x48), [x, y, z])
            }
            4..=6 => {
                let j = first.axis as usize - 4;
                let [x, y, z] =
                    [0usize, 1, 2].map(|i| signed_extent(e, c[i][j], 1, side, extent_a(i)));
                let slots = [0x440, 0x2a8, 0x398, 0x2c0, 0x110, 0xf8, 0xe0, 0xc8];
                (slots, (a + 0x3c, velocity_a, a + 0x48), [x, y, z])
            }
            7..=15 => {
                let pair = first.axis as usize - 7;
                let (i, j) = (pair / 3, pair % 3);
                let mut coef_a = [0.0f64; 3];
                for m in (0..3).filter(|&m| m != i) {
                    let n = 3 - i - m;
                    let polarity = -permutation_sign(i, m);
                    coef_a[m] = signed_extent(e, c[n][j], polarity, side, extent_a(m));
                }
                let mut coef_b = [0.0f64; 3];
                for k in (0..3).filter(|&k| k != j) {
                    let l = 3 - j - k;
                    let polarity = -permutation_sign(j, k);
                    coef_b[k] = signed_extent(e, c[i][l], polarity, side, extent_b(k));
                }
                let cij = c[i][j];
                let den = round_f32(x87_sub(1.0, x87_mul(cij, cij)));
                let mut along = 0.0;
                if round_f32(den.abs()) > op_f32(e, PARALLEL_EDGE_LIMIT) {
                    let moved = scale_point(e, frame + 0x94, latest, v_at);
                    let shifted = [0u32, 4, 8]
                        .map(|k| x87_store32(x87_add(load_f32(e, d_at + k), op_f32(e, moved + k))));
                    for (k, word) in (0u32..).zip(shifted) {
                        e.mem.set_u32(v_at + 4 * k, word);
                        e.mem.set_u32(d_at + 4 * k, word);
                    }
                    let (lo, hi) = match i {
                        0 => (1, 2),
                        1 => (0, 2),
                        _ => (0, 1),
                    };
                    let first_term = x87_mul(coef_a[hi], c[hi][j]);
                    let sum = x87_add(first_term, x87_mul(coef_a[lo], c[lo][j]));
                    e.mem.set_u64(wide, sum.to_bits());
                    let on_b = typed_call!(
                        leaf::FAMILY,
                        0x004b_6190,
                        leaf::point3_dot(e, axis_b(j), d_at)
                    )
                    .into_ret()
                    .f64();
                    let gap = round_f32(x87_sub(load_f64(e, wide), on_b));
                    let scaled = x87_mul(gap, cij);
                    e.mem.set_u64(wide, scaled.to_bits());
                    let on_a = typed_call!(
                        leaf::FAMILY,
                        0x004b_6190,
                        leaf::point3_dot(e, axis_a(i), d_at)
                    )
                    .into_ret()
                    .f64();
                    let mut total = x87_add(on_a, load_f64(e, wide));
                    for k in (0..3).filter(|&k| k != j) {
                        total = x87_add(total, x87_mul(coef_b[k], c[i][k]));
                    }
                    along = round_f32(x87_div(total, x87_m32(x87_store32(den))));
                }
                coef_a[i] = along;
                let slots = EDGE_SLOTS[pair];
                (slots, (a + 0x3c, velocity_a, a + 0x48), coef_a)
            }
            _ => return true,
        };
        write_contact_point(
            e,
            frame,
            from,
            coefficients,
            latest,
            slots,
            out_point.addr(),
        );
        true
    })
}

// Typed from 00ebf4a0
pub fn normal_at(e: &mut Engine, this: Ptr, point: Ptr, normal: Ptr) {
    let b = this.addr();
    let out = normal.addr();
    let unitized = e.with_stack(12, |e, local| {
        for offset in [0u32, 4, 8] {
            let extent = x87_store32(load_f32(e, b + 0x6c + offset));
            e.mem.set_u32(local.addr() + offset, extent);
        }
        unitize_point(e, local.addr());
        [0u32, 4, 8].map(|offset| load_f32(e, local.addr() + offset))
    });
    let flat = load_f64(e, FLAT_EXTENT_LIMIT);
    for (axis, extent) in (0u32..).zip(unitized.iter()) {
        if *extent <= flat {
            copy_point(e, out, b + 0x48 + 0x0c * axis);
            return;
        }
    }
    let p = point.addr();
    let [dx, dy, dz] = [0u32, 4, 8].map(|offset| {
        round_f32(x87_sub(
            load_f32(e, p.wrapping_add(offset)),
            op_f32(e, b + 0x3c + offset),
        ))
    });
    let along = |e: &Engine, axis: u32| {
        let x = x87_mul(load_f32(e, axis), dx);
        let y = x87_mul(load_f32(e, axis + 4), dy);
        let z = x87_mul(load_f32(e, axis + 8), dz);
        x87_add(x87_add(x, y), z)
    };
    let first = round_f32(along(e, b + 0x48));
    let e0 = load_f32(e, b + 0x6c);
    e.mem
        .set_u32(out, x87_store32(x87_div(first, x87_mul(e0, e0))));
    let second = x87_store32(along(e, b + 0x54));
    let e1 = load_f32(e, b + 0x70);
    let value = x87_div(x87_m32(second), x87_mul(e1, e1));
    e.mem.set_u32(out.wrapping_add(4), x87_store32(value));
    let third = x87_store32(along(e, b + 0x60));
    let e2 = load_f32(e, b + 0x74);
    let value = x87_div(x87_m32(third), x87_mul(e2, e2));
    e.mem.set_u32(out.wrapping_add(8), x87_store32(value));
    unitize_point(e, out);
}

// Typed from 00ebf610
pub fn test_intersection_ray(e: &mut Engine, this: Ptr, origin: Ptr, direction: Ptr) -> bool {
    let b = this.addr();
    let o = origin.addr();
    let u = direction.addr();
    let mut entry = x87_store32(load_f32(e, RAY_START_FLOAT));
    let mut exit = round_f32(load_f32(e, RAY_END_FLOAT));
    let extents =
        [0x6cu32, 0x70, 0x74].map(|offset| x87_store32(round_f32(load_f32(e, b + offset).abs())));
    let [d0, d1, d2] = [0u32, 4, 8].map(|offset| {
        round_f32(x87_sub(
            load_f32(e, b + 0x3c + offset),
            op_f32(e, o.wrapping_add(offset)),
        ))
    });
    let parallel = load_f64(e, PARALLEL_RAY_LIMIT);
    for (index, extent) in (0u32..).zip(extents.iter()) {
        let axis = b + 0x48 + 0x0c * index;
        let s = x87_store32(x87_add(
            x87_add(
                x87_mul(d1, op_f32(e, axis + 4)),
                x87_mul(d0, op_f32(e, axis)),
            ),
            x87_mul(d2, op_f32(e, axis + 8)),
        ));
        let f = round_f32(sum3_products(
            e,
            [
                (u, axis),
                (axis + 4, u.wrapping_add(4)),
                (u.wrapping_add(8), axis + 8),
            ],
        ));
        if round_f32(f.abs()) > parallel {
            let inverse = round_f32(x87_div(1.0, f));
            let start = x87_load32(s);
            let near = round_f32(x87_mul(x87_add(x87_load32(*extent), start), inverse));
            let far = round_f32(x87_mul(x87_sub(start, x87_m32(*extent)), inverse));
            let (high, low) = if far < near {
                (round_f32(near), round_f32(far))
            } else {
                (far, near)
            };
            if x87_load32(entry) < low {
                entry = x87_store32(low);
            }
            if high < exit {
                exit = round_f32(high);
            }
            if x87_load32(entry) > exit || 0.0 > exit {
                return false;
            }
        } else if x87_load32(*extent) < round_f32(x87_load32(s).abs()) {
            return false;
        }
    }
    true
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00eb_5fc0,
            root_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(
            0x00eb_5ff0,
            root_test_collision(Ptr, Ptr, u32, u32, u32, u32) -> u8
        ),
        entry!(
            0x00eb_6030,
            root_find_collisions(Ptr, Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00eb_a480, transform(Ptr, Ptr)),
        entry!(0x00eb_a680, test_intersection(Ptr, Ptr) -> bool),
        entry!(0x00eb_c2a0, find_contact(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00eb_f4a0, normal_at(Ptr, Ptr, Ptr)),
        entry!(0x00eb_f610, test_intersection_ray(Ptr, Ptr, Ptr) -> bool),
    ]
}
