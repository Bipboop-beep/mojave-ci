//! `NiOBBNode`: covariance/fit builders, tree collision tests, ray queries, and collision reporting.

use super::query_helpers::{
    is_obb_leaf, load_f32, load_f64, make_identity_transform, op_f32, refresh_obb_node, round_f32,
    write_point, DEFAULT_ZERO_POINT, HALF_DOUBLE, OBB_BOX_OFFSET, OBB_LEFT_OFFSET,
    OBB_RIGHT_OFFSET, OBB_ROOT_OFFSET,
};
use engine_core::prelude::*;
use engine_core::typed_call;

const QUARTER_DOUBLE: u32 = 0x0102_90b0;
const SLOT_TEST_COLLISION: u32 = 0x08;
const SLOT_FIND_COLLISIONS: u32 = 0x0c;
const SLOT_FIND_INTERSECTIONS: u32 = 0x10;

fn collision_callback(e: &Engine, object: u32, owner: u32) -> u32 {
    let mut data = e.mem.u32(object.wrapping_add(0x1c));
    if data == 0 {
        data = e.mem.u32(owner.wrapping_add(0x1c));
        if data == 0 {
            return 0;
        }
    }
    e.mem.u32(data.wrapping_add(0x38))
}

fn triangle_corners(e: &Engine, triangles: u32, vertices: u32, t: u32) -> [u32; 3] {
    let base = triangles.wrapping_add(t.wrapping_mul(6));
    [0u32, 2, 4].map(|i| {
        let index = u32::from(e.mem.u16(base.wrapping_add(i)));
        vertices.wrapping_add(index.wrapping_mul(12))
    })
}

fn diagonal_term(e: &Engine, c: u32, corners: [u32; 3], offset: u32) -> f64 {
    let [p0, p1, p2] = corners.map(|p| load_f32(e, p + offset));
    let c = load_f32(e, c + offset);
    let p0p0 = x87_mul(p0, p0);
    let cc = x87_mul(c, c);
    let s = x87_add(cc, p0p0);
    let s = x87_add(s, x87_mul(p1, p1));
    x87_add(s, x87_mul(p2, p2))
}

fn cross_term(
    e: &Engine,
    c: u32,
    corners: [u32; 3],
    first: u32,
    second: u32,
    p0_order: (u32, u32),
) -> f64 {
    let [p0, p1, p2] = corners;
    let a = x87_mul(load_f32(e, c + first), op_f32(e, c + second));
    let b = x87_mul(load_f32(e, p0 + p0_order.0), op_f32(e, p0 + p0_order.1));
    let s = x87_add(a, b);
    let s = x87_add(s, x87_mul(load_f32(e, p1 + first), op_f32(e, p1 + second)));
    x87_add(s, x87_mul(load_f32(e, p2 + first), op_f32(e, p2 + second)))
}

fn project_onto_axes(e: &Engine, point: u32, center: u32, axes: u32) -> [f64; 3] {
    let [dx, dy, dz] = [0u32, 4, 8].map(|i| {
        round_f32(x87_sub(
            load_f32(e, point.wrapping_add(i)),
            op_f32(e, center + i),
        ))
    });
    let a = |i: u32| load_f32(e, axes + 4 * i);
    let m = |i: u32| op_f32(e, axes + 4 * i);
    let s = x87_add(x87_mul(a(0), dx), x87_mul(dy, m(1)));
    let p0 = round_f32(x87_add(s, x87_mul(dz, m(2))));
    let t = x87_add(x87_mul(a(4), dy), x87_mul(a(3), dx));
    let p1 = round_f32(x87_add(t, x87_mul(a(5), dz)));
    let b = x87_mul(dy, m(7));
    let c = x87_mul(dx, a(6));
    let u = x87_add(c, b);
    let p2 = round_f32(x87_add(x87_mul(dz, a(8)), u));
    [p0, p1, p2]
}

// Typed from 00eb8ae0
#[allow(clippy::too_many_arguments)]
pub fn compute_covariance(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    triangles: Ptr,
    vertices: Ptr,
    areas: Ptr,
    centroids: Ptr,
    first: u32,
    last: u32,
    order: Ptr,
) {
    let n = this.addr();
    let mut sums = [0u32; 10];
    let mut counter = first & 0xffff;
    let mut index = counter;
    if (index as i32) <= (last as i32) {
        loop {
            let t = e.mem.u32(order.addr().wrapping_add(index.wrapping_mul(4)));
            let corners = triangle_corners(e, triangles.addr(), vertices.addr(), t);
            let c = centroids.addr().wrapping_add(t.wrapping_mul(12));
            let area = round_f32(load_f32(e, areas.addr().wrapping_add(t.wrapping_mul(4))));
            let add_to = |sums: &mut [u32; 10], slot: usize, value: f64| {
                sums[slot] = x87_store32(x87_add(value, x87_m32(sums[slot])));
            };
            add_to(&mut sums, 0, area);
            let px = round_f32(x87_mul(load_f32(e, c), area));
            let py = round_f32(x87_mul(area, op_f32(e, c + 4)));
            let pz = round_f32(x87_mul(load_f32(e, c + 8), area));
            add_to(&mut sums, 1, px);
            add_to(&mut sums, 2, py);
            add_to(&mut sums, 3, pz);
            add_to(&mut sums, 4, x87_mul(diagonal_term(e, c, corners, 0), area));
            add_to(
                &mut sums,
                5,
                x87_mul(cross_term(e, c, corners, 0, 4, (4, 0)), area),
            );
            add_to(
                &mut sums,
                6,
                x87_mul(cross_term(e, c, corners, 0, 8, (8, 0)), area),
            );
            add_to(&mut sums, 7, x87_mul(diagonal_term(e, c, corners, 4), area));
            add_to(
                &mut sums,
                8,
                x87_mul(cross_term(e, c, corners, 8, 4, (8, 4)), area),
            );
            add_to(&mut sums, 9, x87_mul(area, diagonal_term(e, c, corners, 8)));
            counter = counter.wrapping_add(1);
            index = counter & 0xffff;
            if (index as i32) > (last as i32) {
                break;
            }
        }
    }
    let inverse = round_f32(x87_div(1.0, x87_load32(sums[0])));
    let quarter = load_f64(e, QUARTER_DOUBLE);
    let k = round_f32(x87_mul(quarter, inverse));
    e.mem
        .set_u32(n + 4, x87_store32(x87_mul(x87_load32(sums[1]), inverse)));
    e.mem
        .set_u32(n + 8, x87_store32(x87_mul(x87_load32(sums[2]), inverse)));
    e.mem
        .set_u32(n + 0x0c, x87_store32(x87_mul(inverse, x87_m32(sums[3]))));
    let (mx, my, mz) = (n + 4, n + 8, n + 0x0c);
    let o = out.addr();
    let x = load_f32(e, mx);
    let r0 = x87_sub(x87_mul(k, x87_m32(sums[4])), x87_mul(x, x));
    e.mem.set_u32(o, x87_store32(r0));
    let r1 = x87_store32(x87_sub(
        x87_mul(k, x87_m32(sums[5])),
        x87_mul(load_f32(e, my), op_f32(e, mx)),
    ));
    e.mem.set_u32(o + 4, r1);
    let r2 = x87_store32(x87_sub(
        x87_mul(k, x87_m32(sums[6])),
        x87_mul(load_f32(e, mx), op_f32(e, mz)),
    ));
    e.mem.set_u32(o + 8, r2);
    let y = load_f32(e, my);
    let r4 = x87_sub(x87_mul(k, x87_m32(sums[7])), x87_mul(y, y));
    e.mem.set_u32(o + 0x10, x87_store32(r4));
    let r5 = x87_store32(x87_sub(
        x87_mul(k, x87_m32(sums[8])),
        x87_mul(load_f32(e, my), op_f32(e, mz)),
    ));
    e.mem.set_u32(o + 0x14, r5);
    let z = load_f32(e, mz);
    let kzz = x87_mul(k, x87_load32(sums[9]));
    e.mem
        .set_u32(o + 0x20, x87_store32(x87_sub(kzz, x87_mul(z, z))));
    e.mem.set_u32(o + 0x0c, r1);
    e.mem.set_u32(o + 0x18, r2);
    e.mem.set_u32(o + 0x1c, r5);
}

// Typed from 00eb9180
#[allow(clippy::too_many_arguments)]
pub fn test_collision(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
    this_owner: u32,
    other_owner: u32,
    depth: u32,
    other_depth: u32,
    this_stamp: u32,
    other_stamp: u32,
) -> bool {
    let o = other.addr();
    if o == 0 {
        return false;
    }
    let base = this.addr();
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
    if depth == 0 || other_depth == 0 {
        return true;
    }
    let test = |e: &mut Engine, node: u32, against: u32, d: u32, od: u32| {
        e.vcall(
            node,
            SLOT_TEST_COLLISION,
            &args![
                against,
                this_owner,
                other_owner,
                d,
                od,
                this_stamp,
                other_stamp
            ],
        )
        .bool()
    };
    if is_obb_leaf(e, base) {
        let has_children = typed_call!(
            super::FAMILY,
            0x00eb_6b70,
            super::obb_leaf::has_children(e, other)
        ) != 0;
        if is_obb_leaf(e, o) || !has_children {
            return true;
        }
        let next = other_depth.wrapping_sub(1);
        let left = e.mem.u32(o + OBB_LEFT_OFFSET);
        if test(e, base, left, depth, next) {
            return true;
        }
        let right = e.mem.u32(o + OBB_RIGHT_OFFSET);
        return test(e, base, right, depth, next);
    }
    let other_is_leaf = is_obb_leaf(e, o);
    let left = e.mem.u32(base + OBB_LEFT_OFFSET);
    if left == 0 || e.mem.u32(base + OBB_RIGHT_OFFSET) == 0 {
        return true;
    }
    if other_is_leaf {
        let next = depth.wrapping_sub(1);
        if test(e, left, o, next, other_depth) {
            return true;
        }
        let right = e.mem.u32(base + OBB_RIGHT_OFFSET);
        return test(e, right, o, next, other_depth);
    }
    let (next, other_next) = (depth.wrapping_sub(1), other_depth.wrapping_sub(1));
    for (mine, theirs) in [
        (OBB_LEFT_OFFSET, OBB_LEFT_OFFSET),
        (OBB_LEFT_OFFSET, OBB_RIGHT_OFFSET),
        (OBB_RIGHT_OFFSET, OBB_LEFT_OFFSET),
        (OBB_RIGHT_OFFSET, OBB_RIGHT_OFFSET),
    ] {
        let child = e.mem.u32(base + mine);
        let against = e.mem.u32(o + theirs);
        if test(e, child, against, next, other_next) {
            return true;
        }
    }
    false
}

// Typed from 00eb9430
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
    let inside = typed_call!(
        super::FAMILY,
        0x00eb_f610,
        super::obb_box::test_intersection_ray(
            e,
            Ptr::new(base + OBB_BOX_OFFSET),
            origin,
            direction,
        );
        registers base + OBB_BOX_OFFSET, origin, direction
    )
    .u32();
    if inside == 0 {
        return inside;
    }
    for side in [OBB_LEFT_OFFSET, OBB_RIGHT_OFFSET] {
        let child = e.mem.u32(base + side);
        if child == 0 {
            continue;
        }
        let found = e
            .vcall(
                child,
                SLOT_FIND_INTERSECTIONS,
                &args![origin, direction, pick, hit, owner, stamp],
            )
            .u32();
        if (found as i32) >= 1 {
            return found;
        }
    }
    0
}

// Typed from 00eb94e0
#[allow(clippy::too_many_arguments)]
pub fn fit_box(
    e: &mut Engine,
    this: Ptr,
    root: u32,
    triangles: Ptr,
    vertices: Ptr,
    areas: Ptr,
    centroids: Ptr,
    first: u32,
    last: u32,
    order: Ptr,
) {
    let n = this.addr();
    let center = n + OBB_BOX_OFFSET;
    let axes = n + 0x10;
    e.with_stack(0xc8, |e, frame| {
        let f = frame.addr();
        let covariance = f + 0x70;
        typed_call!(
            super::FAMILY,
            0x00eb_8ae0,
            compute_covariance(
                e,
                this,
                Ptr::new(covariance),
                triangles,
                vertices,
                areas,
                centroids,
                first,
                last,
                order,
            )
        );
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_9980,
            crate::nimain::matrix3::eigen_solve_symmetric(
                e,
                Ptr::new(covariance),
                Ptr::new(f + 0x64),
                Ptr::new(axes),
            )
        );
        let mut low = [0u32; 3];
        let mut high = [0u32; 3];
        let mut counter = first & 0xffff;
        let mut index = counter;
        if (index as i32) <= (last as i32) {
            loop {
                let t = e.mem.u32(order.addr().wrapping_add(index.wrapping_mul(4)));
                for corner in triangle_corners(e, triangles.addr(), vertices.addr(), t) {
                    let projection = project_onto_axes(e, corner, center, axes);
                    for axis in 0..3 {
                        let p = projection[axis];
                        if x87_load32(low[axis]) > p {
                            low[axis] = x87_store32(p);
                        } else if x87_load32(high[axis]) < p {
                            high[axis] = x87_store32(p);
                        }
                    }
                }
                counter = counter.wrapping_add(1);
                index = counter & 0xffff;
                if (index as i32) > (last as i32) {
                    break;
                }
            }
        }
        let half = load_f64(e, HALF_DOUBLE);
        for axis in 0..3u32 {
            let idx = axis as usize;
            let size = round_f32(x87_sub(x87_load32(high[idx]), x87_load32(low[idx])));
            let extent = x87_store32(x87_mul(size, half));
            e.mem.set_u32(n + 0x34 + 4 * axis, extent);
        }
        let middle = [0usize, 1, 2]
            .map(|axis| round_f32(x87_add(x87_load32(low[axis]), x87_load32(high[axis]))));
        let m0 = round_f32(x87_mul(middle[0], half));
        let m1 = round_f32(x87_mul(middle[1], half));
        let m2 = round_f32(x87_mul(half, middle[2]));
        let scaled = |e: &Engine, row: u32, m: f64| -> [f64; 3] {
            let at = axes + row;
            [
                round_f32(x87_mul(load_f32(e, at), m)),
                round_f32(x87_mul(load_f32(e, at + 4), m)),
                round_f32(x87_mul(m, op_f32(e, at + 8))),
            ]
        };
        let c2 = scaled(e, 0x18, m2);
        let c1 = scaled(e, 0x0c, m1);
        let c0 = scaled(e, 0, m0);
        let shift =
            [0usize, 1, 2].map(|i| round_f32(x87_add(round_f32(x87_add(c0[i], c1[i])), c2[i])));
        e.mem
            .set_u32(center, x87_store32(x87_add(shift[0], op_f32(e, center))));
        e.mem.set_u32(
            center + 4,
            x87_store32(x87_add(shift[1], op_f32(e, center + 4))),
        );
        e.mem.set_u32(
            center + 8,
            x87_store32(x87_add(load_f32(e, center + 8), shift[2])),
        );
        let transform = f + 0x94;
        make_identity_transform(e, transform);
        typed_call!(
            super::FAMILY,
            0x00eb_a480,
            super::obb_box::transform(e, Ptr::new(center), Ptr::new(transform))
        );
        e.mem.set_u32(n + OBB_ROOT_OFFSET, root);
    });
}

// Typed from 00eb9a50
pub fn report_collision(e: &mut Engine, _this: Ptr, record: Ptr) -> u32 {
    let r = record.addr();
    let mut first = 0u32;
    let mut second = 0u32;
    let object = e.mem.u32(r);
    if object != 0 {
        let report = collision_callback(e, object, e.mem.u32(r + 8));
        if report != 0 {
            first = e.call(report, &args![record]).u32();
        }
    }
    let other = e.mem.u32(r + 4);
    if other != 0 {
        let report = collision_callback(e, other, e.mem.u32(r + 0x0c));
        if report != 0 {
            let object = e.mem.u32(r);
            e.mem.set_u32(r, other);
            e.mem.set_u32(r + 4, object);
            for offset in [0u32, 4, 8] {
                let a = e.mem.u32(r + 0x20 + offset);
                let b = e.mem.u32(r + 0x2c + offset);
                e.mem.set_u32(r + 0x20 + offset, b);
                e.mem.set_u32(r + 0x2c + offset, a);
            }
            second = e.call(report, &args![record]).u32();
        }
    }
    if first == 0 && second == 0 {
        return 0;
    }
    if first == 2 || second == 2 {
        2
    } else {
        1
    }
}

// Typed from 00eb9b00
#[allow(clippy::too_many_arguments)]
pub fn box_box_collision(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
    first: u32,
    second: u32,
    this_owner: u32,
    other_owner: u32,
    hit: Ptr,
) -> u32 {
    let base = this.addr();
    let o = other.addr();
    e.with_stack(0x40, |e, record| {
        let r = record.addr();
        e.mem.set_u32(r, first);
        e.mem.set_u32(r + 0x0c, other_owner);
        e.mem.set_u32(r + 0x38, 0);
        e.mem.set_u32(r + 0x3c, 0);
        e.mem.set_u32(r + 4, second);
        e.mem.set_u32(r + 8, this_owner);
        let mine = e.mem.u32(base + OBB_ROOT_OFFSET).wrapping_add(0x10);
        let theirs = e.mem.u32(o + OBB_ROOT_OFFSET).wrapping_add(0x10);
        let still = |e: &Engine, velocity: u32| {
            (0..3u32).all(|axis| {
                load_f32(e, DEFAULT_ZERO_POINT + 4 * axis)
                    == load_f32(e, velocity.wrapping_add(4 * axis))
            })
        };
        let resting = still(e, mine)
            && (0..3u32).all(|axis| {
                load_f32(e, theirs.wrapping_add(4 * axis))
                    == load_f32(e, DEFAULT_ZERO_POINT + 4 * axis)
            });
        if resting {
            e.mem.set_u32(r + 0x10, 0);
            let sum = [0u32, 4, 8].map(|offset| {
                x87_store32(x87_add(
                    load_f32(e, o + 0x40 + offset),
                    op_f32(e, base + 0x40 + offset),
                ))
            });
            let half = load_f64(e, HALF_DOUBLE);
            let point = [
                x87_store32(x87_mul(x87_load32(sum[0]), half)),
                x87_store32(x87_mul(x87_load32(sum[1]), half)),
                x87_store32(x87_mul(half, x87_m32(sum[2]))),
            ];
            write_point(e, r + 0x14, point);
        } else {
            let contacted = typed_call!(
                super::FAMILY,
                0x00eb_c2a0,
                super::obb_box::find_contact(
                    e,
                    Ptr::new(base + OBB_BOX_OFFSET),
                    Ptr::new(o + OBB_BOX_OFFSET),
                    Ptr::new(r + 0x10),
                    Ptr::new(r + 0x14),
                );
                registers base + OBB_BOX_OFFSET, o + OBB_BOX_OFFSET, r + 0x10, r + 0x14
            )
            .u32();
            if contacted == 0 {
                return 0;
            }
        }
        e.mem.set_u8(hit.addr(), 1);
        typed_call!(
            super::FAMILY,
            0x00eb_f4a0,
            super::obb_box::normal_at(
                e,
                Ptr::new(base + OBB_BOX_OFFSET),
                Ptr::new(r + 0x14),
                Ptr::new(r + 0x20),
            )
        );
        typed_call!(
            super::FAMILY,
            0x00eb_f4a0,
            super::obb_box::normal_at(
                e,
                Ptr::new(o + OBB_BOX_OFFSET),
                Ptr::new(r + 0x14),
                Ptr::new(r + 0x2c),
            )
        );
        typed_call!(
            super::FAMILY,
            0x00eb_9a50,
            report_collision(e, this, record)
        )
    })
}

// Typed from 00eb9cc0
#[allow(clippy::too_many_arguments)]
pub fn find_collisions(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
    first: u32,
    second: u32,
    this_owner: u32,
    other_owner: u32,
    depth: u32,
    other_depth: u32,
    this_stamp: u32,
    other_stamp: u32,
    hit: Ptr,
) -> u32 {
    let o = other.addr();
    if o == 0 {
        return 0;
    }
    let base = this.addr();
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
        return 0;
    }
    let box_box = |e: &mut Engine| {
        typed_call!(
            super::FAMILY,
            0x00eb_9b00,
            box_box_collision(e, this, other, first, second, this_owner, other_owner, hit)
        )
    };
    if depth == 0 || other_depth == 0 {
        return box_box(e);
    }
    let find = |e: &mut Engine, node: u32, against: u32, d: u32, od: u32| {
        e.vcall(
            node,
            SLOT_FIND_COLLISIONS,
            &args![
                against,
                first,
                second,
                this_owner,
                other_owner,
                d,
                od,
                this_stamp,
                other_stamp,
                hit
            ],
        )
        .u32()
    };
    if is_obb_leaf(e, base) {
        let has_children = typed_call!(
            super::FAMILY,
            0x00eb_6b70,
            super::obb_leaf::has_children(e, other)
        ) != 0;
        if is_obb_leaf(e, o) || !has_children {
            let found = box_box(e);
            return if (found as i32) < 1 { 0 } else { found };
        }
        let next = other_depth.wrapping_sub(1);
        let left = e.mem.u32(o + OBB_LEFT_OFFSET);
        let found = find(e, base, left, depth, next);
        if (found as i32) >= 1 {
            return found;
        }
        let right = e.mem.u32(o + OBB_RIGHT_OFFSET);
        let found = find(e, base, right, depth, next);
        return if (found as i32) < 1 { 0 } else { found };
    }
    is_obb_leaf(e, o);
    let left = e.mem.u32(base + OBB_LEFT_OFFSET);
    let next = depth.wrapping_sub(1);
    if left == 0 || e.mem.u32(base + OBB_RIGHT_OFFSET) == 0 {
        return box_box(e);
    }
    let found = find(e, left, o, next, other_depth);
    if (found as i32) >= 1 {
        return found;
    }
    let right = e.mem.u32(base + OBB_RIGHT_OFFSET);
    let found = find(e, right, o, next, other_depth);
    if (found as i32) < 1 {
        0
    } else {
        found
    }
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00eb_8ae0,
            compute_covariance(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u32, u32, Ptr)
        ),
        entry!(
            0x00eb_9180,
            test_collision(Ptr, Ptr, u32, u32, u32, u32, u32, u32) -> bool
        ),
        entry!(
            0x00eb_9430,
            find_intersections(Ptr, Ptr, Ptr, Ptr, Ptr, u32, u32) -> u32
        ),
        entry!(
            0x00eb_94e0,
            fit_box(Ptr, u32, Ptr, Ptr, Ptr, Ptr, u32, u32, Ptr)
        ),
        entry!(0x00eb_9a50, report_collision(Ptr, Ptr) -> u32),
        entry!(
            0x00eb_9b00,
            box_box_collision(Ptr, Ptr, u32, u32, u32, u32, Ptr) -> u32
        ),
        entry!(
            0x00eb_9cc0,
            find_collisions(Ptr, Ptr, u32, u32, u32, u32, u32, u32, u32, u32, Ptr) -> u32
        ),
    ]
}
