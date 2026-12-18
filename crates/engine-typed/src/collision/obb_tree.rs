//! `NiOBBRoot` and `NiOBBNode` tree construction (`00eb5f10`, `00eb8dc0`, `00eb9fa0`, `00eba1b0`).

use super::bv_common::{
    copy_point, dbl, load_r, spill_r, store_r, use_x87, HALF_DOUBLE, MEMORY_ALLOCATE,
    MEMORY_DEALLOCATE, MEMORY_MANAGER, ZERO_POINT,
};
use super::FAMILY;
use crate::native::{Main24, Real};
use crate::{crt, dispatch};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// Vtables, object sizes, and `NiOBBNode` field offsets.
const NI_OBB_ROOT_VTABLE: u32 = 0x010f_1b44;
const NODE_VTABLE: u32 = 0x010f_1b58;
const NODE_SIZE: u32 = 0x8c;
const LEAF_SIZE: u32 = 0x98;
const NODE_BOX_ROOT: u32 = 0x7c;
const NODE_LEFT: u32 = 0x80;
const NODE_RIGHT: u32 = 0x84;
const NODE_CHANGE_STAMP: u32 = 0x88;

/// Double `0x3FD5555560000000` (widened float `1/3`) in `.rdata`.
const ONE_THIRD_DOUBLE: u32 = 0x0109_9ee0;

fn new_node(e: &mut Engine) -> u32 {
    let node = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, NODE_SIZE])
        .u32();
    if node != 0 {
        e.mem.set_u32(node, NODE_VTABLE);
        e.mem.set_u32(node + NODE_BOX_ROOT, 0);
        e.mem.set_u32(node + NODE_LEFT, 0);
        e.mem.set_u32(node + NODE_RIGHT, 0);
        e.mem.set_u32(node + NODE_CHANGE_STAMP, 0);
    }
    node
}

fn new_leaf(
    e: &mut Engine,
    root: Ptr,
    triangles: Ptr,
    vertices: Ptr,
    leaf_vertices: Ptr,
    out: Ptr,
    slot: i32,
) -> u32 {
    let leaf = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, LEAF_SIZE])
        .u32();
    if leaf == 0 {
        return 0;
    }
    let triangle = u32::from(
        e.mem
            .u16(out.addr().wrapping_add((slot as u32).wrapping_mul(4))),
    );
    engine_core::typed_call!(crate::collision::FAMILY, 0x00eb_6b90, crate::collision::obb_leaf::construct(e, crate::word_as(leaf), crate::word_as(root), crate::word_as(triangles), crate::word_as(vertices), crate::word_as(leaf_vertices), crate::word_as(triangle)); registers leaf, root, triangles, vertices, leaf_vertices, triangle)
    .u32()
}

// Typed from 00eb5f10
/// `NiOBBRoot::NiOBBRoot`.
pub fn obb_root_construct(
    e: &mut Engine,
    this: Ptr,
    depth: u32,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, NI_OBB_ROOT_VTABLE);
    let depth16: u16 = crate::word_as(depth);
    let tree = if depth16 > 1 {
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, NODE_SIZE])
            .u32();
        if block == 0 {
            0
        } else {
            typed_call!(
                FAMILY,
                0x00eb_a1b0,
                obb_node_construct(
                    e,
                    Ptr::new(block),
                    this,
                    crate::word_as(depth),
                    Ptr::new(first),
                    Ptr::new(second),
                    Ptr::new(third),
                    crate::word_as(fourth)
                );
                words block, this, depth, first, second, third, fourth
            )
            .addr()
        }
    } else {
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, LEAF_SIZE])
            .u32();
        if block == 0 {
            0
        } else {
            engine_core::typed_call!(crate::collision::FAMILY, 0x00eb_6b90, crate::collision::obb_leaf::construct(e, crate::word_as(block), crate::word_as(this), crate::word_as(first), crate::word_as(second), crate::word_as(third), crate::word_as(0u32)); registers block, this, first, second, third, 0u32)
            .u32()
        }
    };
    e.mem.set_u32(base + 8, tree);
    e.mem.set_u32(base + 4, 0);
    copy_point(e, base + 0x10, ZERO_POINT);
    typed_call!(
        dispatch::FAMILY,
        0x00a8_6bf0,
        dispatch::math::make_identity(e, Ptr::new(base + 0x1c))
    );
    e.mem.set_u8(base + 0xc, 0);
    e.mem.set_u32(base + 0x50, 0);
    this
}

#[allow(clippy::too_many_arguments)]
fn split_range_in<R: Real>(
    e: &mut Engine,
    this: Ptr,
    centroids: Ptr,
    first: u32,
    last: u32,
    indices: Ptr,
    left_end: Ptr,
    right_start: Ptr,
    out: Ptr,
) {
    let (first_i, last_i) = (first as i32, last as i32);
    let mid = first_i.wrapping_add(last_i) / 2;
    let (l, r) = (left_end.addr(), right_start.addr());
    e.mem.set_u32(l, first.wrapping_sub(1));
    e.mem.set_u32(r, last.wrapping_add(1));
    let n = this.addr();
    let center = n.wrapping_add(4);
    let place = |e: &mut Engine, row: u32, position: i32| {
        let t = e.mem.u32(
            indices
                .addr()
                .wrapping_add((position as u32).wrapping_mul(4)),
        );
        let c = centroids.addr().wrapping_add(t.wrapping_mul(12));
        let [dx, dy, dz] = [0u32, 4, 8]
            .map(|i| spill_r(load_r::<R>(e, c.wrapping_add(i)) - load_r::<R>(e, center + i)));
        let s = load_r::<R>(e, row + 4) * dy + load_r::<R>(e, row) * dx;
        let dot = spill_r(s + dz * load_r::<R>(e, row + 8));
        let left = if dot > R::ZERO {
            true
        } else if dot < R::ZERO {
            false
        } else {
            position <= mid
        };
        let slot = if left {
            let end = e.mem.u32(l).wrapping_add(1);
            e.mem.set_u32(l, end);
            end
        } else {
            let start = e.mem.u32(r).wrapping_sub(1);
            e.mem.set_u32(r, start);
            start
        };
        e.mem
            .set_u32(out.addr().wrapping_add(slot.wrapping_mul(4)), t);
    };
    let mut axis = 0u32;
    loop {
        if !((e.mem.u32(l) as i32) < first_i || (e.mem.u32(r) as i32) > last_i) {
            break;
        }
        e.mem.set_u32(l, first.wrapping_sub(1));
        e.mem.set_u32(r, last.wrapping_add(1));
        let row = n.wrapping_add(0x10 + 0xc * axis);
        let mut i = first_i;
        if last_i.wrapping_sub(first_i).wrapping_add(1) >= 4 {
            loop {
                for k in 0..4 {
                    place(e, row, i.wrapping_add(k));
                }
                i = i.wrapping_add(4);
                if i > last_i.wrapping_sub(3) {
                    break;
                }
            }
        }
        while i <= last_i {
            place(e, row, i);
            i = i.wrapping_add(1);
        }
        axis += 1;
        if axis >= 3 {
            break;
        }
    }
    if axis == 3 && ((e.mem.u32(l) as i32) < first_i || (e.mem.u32(r) as i32) > last_i) {
        e.mem.set_u32(l, mid as u32);
        e.mem.set_u32(r, mid.wrapping_add(1) as u32);
        if first_i <= last_i {
            let count = last.wrapping_sub(first).wrapping_add(1);
            for k in 0..count {
                let at = first.wrapping_add(k).wrapping_mul(4);
                let t = e.mem.u32(indices.addr().wrapping_add(at));
                e.mem.set_u32(out.addr().wrapping_add(at), t);
            }
        }
    }
}

// Typed from 00eb8dc0
/// `NiOBBNode::DivideTriangles`: partitions triangle indices across the node's box axes.
#[allow(clippy::too_many_arguments)]
pub fn obb_node_split_range(
    e: &mut Engine,
    this: Ptr,
    centroids: Ptr,
    first: u32,
    last: u32,
    indices: Ptr,
    left_end: Ptr,
    right_start: Ptr,
    out: Ptr,
) {
    if use_x87() {
        split_range_in::<Main24>(
            e,
            this,
            centroids,
            first,
            last,
            indices,
            left_end,
            right_start,
            out,
        );
    } else {
        split_range_in::<f64>(
            e,
            this,
            centroids,
            first,
            last,
            indices,
            left_end,
            right_start,
            out,
        );
    }
}

// Typed from 00eb9fa0
/// `NiOBBNode::CreateRecursive`: builds an OBB subtree over `indices[first..=last]`.
#[allow(clippy::too_many_arguments)]
pub fn obb_node_build_subtree(
    e: &mut Engine,
    this: Ptr,
    root: Ptr,
    triangles: Ptr,
    vertices: Ptr,
    leaf_vertices: Ptr,
    areas: Ptr,
    centroids: Ptr,
    first: i32,
    last: i32,
    indices: Ptr,
    scratch: Ptr,
    min_split: i32,
) {
    e.with_stack(12, |e, slots| {
        let first_slot = slots.addr();
        let last_slot = slots.addr() + 4;
        let left_last_slot = slots.addr() + 8;
        e.mem.set_u32(first_slot, first as u32);
        e.mem.set_u32(last_slot, last as u32);
        e.mem.set_u32(left_last_slot, indices.addr());

        engine_core::typed_call!(
            crate::collision::FAMILY,
            0x00eb_94e0,
            crate::collision::obb_node::fit_box(
                e,
                crate::word_as(this),
                crate::word_as(root),
                crate::word_as(triangles),
                crate::word_as(vertices),
                crate::word_as(areas),
                crate::word_as(centroids),
                crate::word_as(first),
                crate::word_as(last),
                crate::word_as(indices)
            )
        );
        let mut node = this;
        let mut low = first;
        let mut indices = indices;
        let mut out = scratch;
        if last.wrapping_sub(low) < min_split {
            e.mem.set_u32(node.addr() + NODE_LEFT, 0);
            e.mem.set_u32(node.addr() + NODE_RIGHT, 0);
            return;
        }
        loop {
            let high = e.mem.u32(last_slot) as i32;
            typed_call!(
                FAMILY,
                0x00eb_8dc0,
                obb_node_split_range(
                    e,
                    node,
                    centroids,
                    low as u32,
                    high as u32,
                    indices,
                    Ptr::new(left_last_slot),
                    Ptr::new(first_slot),
                    out
                )
            );
            let left_last = e.mem.u32(left_last_slot) as i32;
            if low < left_last {
                let child = new_node(e);
                e.mem.set_u32(node.addr() + NODE_LEFT, child);
                typed_call!(
                    FAMILY,
                    0x00eb_9fa0,
                    obb_node_build_subtree(
                        e,
                        Ptr::new(child),
                        root,
                        triangles,
                        vertices,
                        leaf_vertices,
                        areas,
                        centroids,
                        low,
                        left_last,
                        out,
                        indices,
                        min_split
                    )
                );
            } else if low == left_last {
                let leaf = new_leaf(e, root, triangles, vertices, leaf_vertices, out, low);
                e.mem.set_u32(node.addr() + NODE_LEFT, leaf);
            }

            let right_first = e.mem.u32(first_slot) as i32;
            let high = e.mem.u32(last_slot) as i32;
            if right_first >= high {
                if right_first == high {
                    let leaf = new_leaf(e, root, triangles, vertices, leaf_vertices, out, high);
                    e.mem.set_u32(node.addr() + NODE_RIGHT, leaf);
                }
                return;
            }
            let child = new_node(e);
            let high = e.mem.u32(last_slot) as i32;
            e.mem.set_u32(node.addr() + NODE_RIGHT, child);
            std::mem::swap(&mut indices, &mut out);
            node = Ptr::new(child);
            low = right_first;
            engine_core::typed_call!(
                crate::collision::FAMILY,
                0x00eb_94e0,
                crate::collision::obb_node::fit_box(
                    e,
                    crate::word_as(node),
                    crate::word_as(root),
                    crate::word_as(triangles),
                    crate::word_as(vertices),
                    crate::word_as(areas),
                    crate::word_as(centroids),
                    crate::word_as(low),
                    crate::word_as(high),
                    crate::word_as(indices)
                )
            );
            let span = (e.mem.u32(last_slot) as i32).wrapping_sub(e.mem.u32(first_slot) as i32);
            if span < min_split {
                e.mem.set_u32(node.addr() + NODE_LEFT, 0);
                e.mem.set_u32(node.addr() + NODE_RIGHT, 0);
                return;
            }
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn obb_node_construct_in<R: Real>(
    e: &mut Engine,
    this: Ptr,
    root: Ptr,
    count: u16,
    triangles: Ptr,
    vertices: Ptr,
    leaf_vertices: Ptr,
    min_split: i32,
) -> Ptr {
    let count = u32::from(count);
    e.mem.set_u32(this.addr(), NODE_VTABLE);
    e.mem.set_u32(this.addr() + NODE_BOX_ROOT, 0);
    let areas = typed_call!(
        dispatch::FAMILY,
        0x00aa_1070,
        dispatch::runtime_objects::allocate_bytes(e, count * 4)
    )
    .addr();
    let centroids = e
        .call(
            MEMORY_ALLOCATE,
            &args![MEMORY_MANAGER, count.saturating_mul(12)],
        )
        .u32();

    let mut index = 0u32;
    let mut area = areas;
    let mut centroid = centroids;
    for _ in 0..count {
        let vertex = |e: &Engine, idx: u32| {
            let number = u32::from(e.mem.u16(triangles.addr() + (idx & 0xffff) * 2));
            vertices.addr().wrapping_add(number * 12)
        };
        let p0 = vertex(e, index);
        index = index.wrapping_add(1);
        let p1 = vertex(e, index);
        index = index.wrapping_add(1);
        let p2 = vertex(e, index);
        index = index.wrapping_add(1);

        let edge1 = [0u32, 4, 8].map(|k| spill_r(load_r::<R>(e, p1 + k) - load_r::<R>(e, p0 + k)));
        let edge2 = [0u32, 4, 8].map(|k| spill_r(load_r::<R>(e, p2 + k) - load_r::<R>(e, p0 + k)));
        let nx = spill_r(edge2[2] * edge1[1] - edge1[2] * edge2[1]);
        let ny = spill_r(edge1[2] * edge2[0] - edge2[2] * edge1[0]);
        let nz = spill_r(edge2[1] * edge1[0] - edge2[0] * edge1[1]);
        let length_squared = spill_r((ny * ny + nx * nx) + nz * nz);
        let length = spill_r(R::narrow(typed_call!(
            crt::FAMILY,
            0x00ec_6040,
            crt::math::ci_sqrt(e, length_squared.wide())
        )));
        let half = dbl::<R>(e, HALF_DOUBLE);
        store_r(e, area, length * half);
        area = area.wrapping_add(4);

        let pair = [0u32, 4, 8].map(|k| spill_r(load_r::<R>(e, p0 + k) + load_r::<R>(e, p1 + k)));
        let sum = [(0usize, 0u32), (1, 4), (2, 8)]
            .map(|(axis, offset)| spill_r(load_r::<R>(e, p2 + offset) + pair[axis]));
        let third = dbl::<R>(e, ONE_THIRD_DOUBLE);
        store_r(e, centroid, sum[0] * third);
        store_r(e, centroid + 4, sum[1] * third);
        store_r(e, centroid + 8, third * sum[2]);
        centroid = centroid.wrapping_add(12);
    }

    let indices = typed_call!(
        dispatch::FAMILY,
        0x00aa_1070,
        dispatch::runtime_objects::allocate_bytes(e, count * 4)
    )
    .addr();
    for i in 0..count {
        e.mem.set_u32(indices.wrapping_add(i * 4), i);
    }
    let scratch = typed_call!(
        dispatch::FAMILY,
        0x00aa_1070,
        dispatch::runtime_objects::allocate_bytes(e, count * 4)
    )
    .addr();
    typed_call!(
        FAMILY,
        0x00eb_9fa0,
        obb_node_build_subtree(
            e,
            this,
            root,
            triangles,
            vertices,
            leaf_vertices,
            Ptr::new(areas),
            Ptr::new(centroids),
            0,
            count.wrapping_sub(1) as i32,
            Ptr::new(indices),
            Ptr::new(scratch),
            min_split
        )
    );
    typed_call!(
        dispatch::FAMILY,
        0x00aa_10f0,
        dispatch::object_callbacks::release(e, Ptr::new(scratch))
    );
    typed_call!(
        dispatch::FAMILY,
        0x00aa_10f0,
        dispatch::object_callbacks::release(e, Ptr::new(indices))
    );
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, centroids]);
    typed_call!(
        dispatch::FAMILY,
        0x00aa_10f0,
        dispatch::object_callbacks::release(e, Ptr::new(areas))
    );
    e.mem.set_u32(this.addr() + NODE_CHANGE_STAMP, 0);
    this
}

// Typed from 00eba1b0
/// `NiOBBNode::NiOBBNode`: computes triangle areas/centroids and builds the OBB tree.
#[allow(clippy::too_many_arguments)]
pub fn obb_node_construct(
    e: &mut Engine,
    this: Ptr,
    root: Ptr,
    count: u16,
    triangles: Ptr,
    vertices: Ptr,
    leaf_vertices: Ptr,
    min_split: i32,
) -> Ptr {
    if use_x87() {
        obb_node_construct_in::<Main24>(
            e,
            this,
            root,
            count,
            triangles,
            vertices,
            leaf_vertices,
            min_split,
        )
    } else {
        obb_node_construct_in::<f64>(
            e,
            this,
            root,
            count,
            triangles,
            vertices,
            leaf_vertices,
            min_split,
        )
    }
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00eb_5f10, obb_root_construct(Ptr, u32, u32, u32, u32, u32) -> Ptr),
        entry!(0x00eb_8dc0, obb_node_split_range(Ptr, Ptr, u32, u32, Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00eb_9fa0, obb_node_build_subtree(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, i32, i32, Ptr, Ptr, i32)),
        entry!(0x00eb_a1b0, obb_node_construct(Ptr, Ptr, u16, Ptr, Ptr, Ptr, i32) -> Ptr),
    ]
}
