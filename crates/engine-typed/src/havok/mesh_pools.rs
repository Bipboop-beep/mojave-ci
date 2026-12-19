//! Mesh construction, pooled topology and triangle operations.
use super::height_field_bv_tree::allocator as memory_allocator;
use super::sdk::{load4 as load_vec, store4 as store_vec, Lanes as Vec4};
use engine_core::prelude::*;
use engine_core::{estimate::rcp as rcp_estimate, x87::rsqrt_estimate};
struct Located {
    case: u32,
    triangle: u32,
    corner: u32,
    next: u32,
    previous: u32,
}
const ELEMENT_NEXT: u32 = 0;
const ELEMENT_PREVIOUS: u32 = 4;
const ERROR_REPORTER: u32 = 0x0126_8360;
const GET_DETERMINANT: u32 = 0x00cd_51c0;
const LARGEST_FLOAT: u32 = 0x0104_da48;
const LOCATE_MESSAGE: u32 = 0x010e_afd4;
const LOCATE_SOURCE_FILE: u32 = 0x010e_af60;
const MESH_CONVEX_HULL: u32 = 0xe4;
const MESH_DIRTY_FLAG: u32 = 0x101;
const MESH_EDGE_TOLERANCE: u32 = 0x104;
const MESH_NORMAL_TOLERANCE: u32 = 0x108;
const MESH_TRIANGLE_COUNT: u32 = 0x30;
const MESH_TRIANGLE_HEAD: u32 = 0x2c;
const MESH_TRIANGLE_POOL: u32 = 0x20;
const MESH_VERTEX_COUNT: u32 = 0x18;
const MESH_VERTEX_HEAD: u32 = 0x14;
const MESH_VERTEX_POOL: u32 = 0x08;
const NORMALIZED_TOLERANCE: u32 = 0x0101_41cc;
const OVERLAP_QUERY_COUNTER: u32 = 0x0126_ec00;
const POOL_COUNT: u32 = 0x10;
const POOL_HEAD: u32 = 0x0c;
const POOL_MESSAGE_HASH: u32 = 0x9035_5365;
const POOL_MESSAGE_TEXT: u32 = 0x010d_365c;
const POOL_SOURCE_FILE: u32 = 0x010d_35f0;
const PROJECTION_SCALE: u32 = 0x0104_a494;
const SMALLEST_FLOAT: u32 = 0x0104_e148;
const THIRD: u32 = 0x0106_c2e0;
const TRIANGLE_INDEX: u32 = 0x30;
const TRIANGLE_LINK_0: u32 = 0x14;
const TRIANGLE_PART: u32 = 0x34;
const TRIANGLE_PLANE: u32 = 0x20;
const TRIANGLE_VERTEX_0: u32 = 0x08;
const TRIANGLE_VERTEX_1: u32 = 0x0c;
const TRIANGLE_VERTEX_2: u32 = 0x10;
const VERTEX_POSITION: u32 = 0x10;
const ZERO_LANES: u32 = 0x010c_7160;
const ZERO_VECTOR: u32 = 0x0126_7e30;

fn add_located_distance(e: &mut Engine, this: Ptr, point: Vec4, sum_bits: &mut u32) {
    e.with_stack(0x30, |e, frame| {
        store_vec(e, frame.addr(), point);
        let distance = {
            let parameters = args![this, frame.addr(), Ptr::<()>::new(frame.addr() + 0x10), 0];
            e.inline_helper().call(0x00e1_3660, &parameters).f32()
        };
        let root = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_6040,
            crate::crt::math::ci_sqrt(e, f64::from(distance))
        ))
        .st0;
        let root_bits = x87_store32(root);
        *sum_bits = x87_store32(x87_add(x87_load32(root_bits), x87_m32(*sum_bits)));
    });
}

pub(in crate::havok) fn add_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] + b[lane])
}

pub(crate) fn apply_edge_flip(e: &mut Engine, triangle: u32, corner: u32) {
    let previous = previous_corner(corner);
    let p = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous);
    let a = e
        .mem
        .u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(previous));
    let (first_owner, first_edge) = edge_mark_owner(e, triangle, previous, p, a);
    let first_marked = edge_is_marked(e, first_owner, first_edge);
    if first_marked {
        clear_edge_mark(e, first_owner, first_edge);
    }
    let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner);
    let edge = link & 3;
    let neighbour = link & 0xffff_fffc;
    let apex_slot = previous_corner(edge);
    let vertex_o = e.mem.u32(neighbour + TRIANGLE_VERTEX_0 + 4 * apex_slot);
    let vertex_q = e
        .mem
        .u32(neighbour + TRIANGLE_VERTEX_0 + 4 * next_corner(apex_slot));
    let (second_owner, second_edge) = edge_mark_owner(e, neighbour, apex_slot, vertex_o, vertex_q);
    let second_marked = edge_is_marked(e, second_owner, second_edge);
    if second_marked {
        clear_edge_mark(e, second_owner, second_edge);
    }

    let new_vertex = e.mem.u32(neighbour + TRIANGLE_VERTEX_0 + 4 * apex_slot);
    e.mem
        .set_u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner, new_vertex);
    let old_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous);
    e.mem
        .set_u32(neighbour + TRIANGLE_VERTEX_0 + 4 * edge, old_vertex);
    let across = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * previous);
    let across_edge = across & 3;
    let across_triangle = across & 0xffff_fffc;
    e.mem.set_u32(
        neighbour + TRIANGLE_LINK_0 + 4 * edge,
        across_triangle.wrapping_add(across_edge),
    );
    if across_triangle != 0 {
        e.mem.set_u32(
            across_triangle + TRIANGLE_LINK_0 + 4 * across_edge,
            edge.wrapping_add(neighbour),
        );
    }
    let around = e.mem.u32(neighbour + TRIANGLE_LINK_0 + 4 * apex_slot);
    let around_edge = around & 3;
    let around_triangle = around & 0xffff_fffc;
    e.mem.set_u32(
        triangle + TRIANGLE_LINK_0 + 4 * corner,
        around_triangle.wrapping_add(around_edge),
    );
    if around_triangle != 0 {
        e.mem.set_u32(
            around_triangle + TRIANGLE_LINK_0 + 4 * around_edge,
            corner.wrapping_add(triangle),
        );
    }
    e.mem.set_u32(
        triangle + TRIANGLE_LINK_0 + 4 * previous,
        neighbour.wrapping_add(apex_slot),
    );
    if neighbour != 0 {
        e.mem.set_u32(
            neighbour + TRIANGLE_LINK_0 + 4 * apex_slot,
            previous.wrapping_add(triangle),
        );
    }
    if first_marked {
        let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * previous);
        let slot = next_corner(link & 3);
        let owner = link & 0xffff_fffc;
        let from = e.mem.u32(owner + TRIANGLE_VERTEX_0 + 4 * slot);
        let to = e.mem.u32(owner + TRIANGLE_VERTEX_0 + 4 * next_corner(slot));
        let (mark_owner, mark_edge) = edge_mark_owner(e, owner, slot, from, to);
        set_edge_mark(e, mark_owner, mark_edge);
    }
    if second_marked {
        let slot = next_corner(previous);
        let from = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * slot);
        let to = e
            .mem
            .u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(slot));
        let (mark_owner, mark_edge) = edge_mark_owner(e, triangle, slot, from, to);
        set_edge_mark(e, mark_owner, mark_edge);
    }
}

pub(in crate::havok) fn array_free_storage(
    e: &mut Engine,
    allocator: u32,
    array: u32,
    element_bytes: u32,
) {
    let capacity = e.mem.u32(array + 8);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(element_bytes);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}

fn array_free_storage_with_capacity(
    e: &mut Engine,
    allocator: u32,
    array: u32,
    capacity: u32,
    element_bytes: u32,
) {
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(element_bytes);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}

pub(crate) fn array_next_box_slot(e: &mut Engine, array: u32) -> u32 {
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(0x20u32)
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let slot = (size << 5).wrapping_add(e.mem.u32(array));
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    slot
}

pub(crate) fn array_push_pair(e: &mut Engine, array: u32, first: u32, second: u32) {
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(8u32)
            )
        );
    }
    let data = e.mem.u32(array);
    let size = e.mem.u32(array + 4);
    let slot = data.wrapping_add(size.wrapping_mul(8));
    if slot != 0 {
        e.mem.set_u32(slot, first);
        e.mem.set_u32(slot + 4, second);
    }
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

fn array_push_vec(e: &mut Engine, array: u32, source: u32) {
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(0x10u32)
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    super::ragdoll::copy_vec(e, source, data + size * 16);
    e.mem.set_u32(array + 4, size + 1);
}

pub(crate) fn array_push_word(e: &mut Engine, array: u32, value: u32) {
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(4u32)
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem.set_u32(data + size * 4, value);
    e.mem.set_u32(array + 4, size + 1);
}

pub(crate) fn array_reserve_for_append(
    e: &mut Engine,
    allocator: u32,
    array: u32,
    count: i32,
    element_size: u32,
) -> i32 {
    let new_size = e.mem.i32(array + 4).wrapping_add(count);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < new_size {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if new_size < doubled {
            doubled
        } else {
            new_size
        };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(wanted),
                crate::word_as(element_size)
            )
        );
    }
    new_size
}

pub(crate) fn assertion_report(
    e: &mut Engine,
    text: u32,
    hash: u32,
    file: u32,
    line: u32,
    int3_address: u32,
) {
    e.with_stack(0x20c, |e, frame| {
        let buffer = frame.addr() + 0xc;
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_1600,
            crate::havok::methods::hk_err_stream_construct(
                e,
                crate::word_as(frame),
                crate::word_as(buffer),
                0x200u32
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_01c0,
            crate::havok::operations::hkostream_query_offset(
                e,
                crate::word_as(frame),
                crate::word_as(text)
            )
        );
        let reporter = e.mem.u32(ERROR_REPORTER);
        let handled = e
            .vcall(reporter, 0x0c, &args![3u32, hash, buffer, file, line])
            .u32();
        if handled != 0 {
            panic!("INT3 at {int3_address:08x}");
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_00e0,
            crate::havok::methods::hk_ostream_destruct(e, crate::word_as(frame))
        );
    });
}

fn clear_edge_mark(e: &mut Engine, triangle: u32, edge: u32) {
    let flags = e.mem.u16(triangle + 0x20);
    let mask = !((1u32.wrapping_shl(edge) & 7) as u16) | 0xfff8;
    e.mem.set_u16(triangle + 0x20, flags & mask);
}

fn cross_ps(first: Vec4, second: Vec4) -> Vec4 {
    let negative = mul_ps(shuffle_d2(second), shuffle_c9(first));
    let positive = mul_ps(shuffle_c9(second), shuffle_d2(first));
    sub_ps(negative, positive)
}

fn cycle_assertion(e: &mut Engine, int3_address: u32) {
    assertion_report(
        e,
        LOCATE_MESSAGE,
        0xb8c6_6b5f,
        LOCATE_SOURCE_FILE,
        0x34f,
        int3_address,
    );
}

pub(crate) fn edge_is_marked(e: &Engine, triangle: u32, edge: u32) -> bool {
    (u32::from(e.mem.u16(triangle + 0x20)) & 7 & 1u32.wrapping_shl(edge)) as u8 != 0
}

pub(crate) fn edge_mark_owner(
    e: &Engine,
    triangle: u32,
    edge: u32,
    from: u32,
    to: u32,
) -> (u32, u32) {
    if !vertex_not_above(e, from, to) {
        let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * edge);
        if link & 0xffff_fffc != 0 {
            return (link & 0xffff_fffc, link & 3);
        }
    }
    (triangle, edge)
}

fn edge_table_bucket(e: &Engine, table: u32, hash: u32) -> u32 {
    let bucket = hash % e.mem.u32(table + 4);
    e.mem.u32(table).wrapping_add(bucket.wrapping_mul(12))
}

pub(in crate::havok) fn fcom_ah(st0: f64, st1: f64) -> u8 {
    if st0.is_nan() || st1.is_nan() {
        0x45
    } else if st0 > st1 {
        0
    } else if st0 < st1 {
        0x01
    } else {
        0x40
    }
}

fn find_edge_entry(e: &Engine, bucket: u32, vertex_a: u32, vertex_b: u32) -> Option<i32> {
    let size = e.mem.i32(bucket + 4);
    if size <= 0 {
        return None;
    }
    let entries = e.mem.u32(bucket);
    (0..size).find(|&position| {
        let entry = entries.wrapping_add(12 * position as u32);
        e.mem.u32(entry) == vertex_a && e.mem.u32(entry + 4) == vertex_b
    })
}

pub(crate) fn finish_local_hk_map(e: &mut Engine, map: u32) {
    let allocator = memory_allocator(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1a90,
        crate::havok::operations::hk_map_base_u32_clear_and_deallocate(
            e,
            crate::word_as(map),
            crate::word_as(allocator)
        )
    );
    engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words map);
}

fn flip_edge_if_needed(e: &mut Engine, triangle: u32, corner: u32) -> bool {
    let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner);
    if link & 0xffff_fffc == 0 {
        return false;
    }
    let vertex_a = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
    let vertex_b = e
        .mem
        .u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(corner));
    let (owner, owner_edge) = if vertex_not_above(e, vertex_a, vertex_b) {
        (triangle, corner)
    } else {
        (link & 0xffff_fffc, link & 3)
    };
    if edge_is_marked(e, owner, owner_edge) {
        return false;
    }
    let previous = previous_corner(corner);
    let edge = link & 3;
    let neighbour = link & 0xffff_fffc;
    let apex_slot = previous_corner(edge);
    let vertex_o = e.mem.u32(neighbour + TRIANGLE_VERTEX_0 + 4 * apex_slot);
    let vertex_p = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous);
    let corner_of = |vertex: u32| (e.mem.i32(vertex + 8), e.mem.i32(vertex + 0xc));
    let (ax, ay) = {
        let (x, y) = corner_of(vertex_a);
        let (ox, oy) = corner_of(vertex_o);
        (x.wrapping_sub(ox), y.wrapping_sub(oy))
    };
    let (px, py) = {
        let (x, y) = corner_of(vertex_p);
        let (ox, oy) = corner_of(vertex_o);
        (x.wrapping_sub(ox), y.wrapping_sub(oy))
    };
    let (bx, by) = {
        let (x, y) = corner_of(vertex_b);
        let (ox, oy) = corner_of(vertex_o);
        (x.wrapping_sub(ox), y.wrapping_sub(oy))
    };
    let p_squared = px.wrapping_mul(px).wrapping_add(py.wrapping_mul(py));
    let cross_ab = ax.wrapping_mul(by).wrapping_sub(ay.wrapping_mul(bx));
    let a_squared = ax.wrapping_mul(ax).wrapping_add(ay.wrapping_mul(ay));
    let cross_bp = py.wrapping_mul(bx).wrapping_sub(px.wrapping_mul(by));
    let b_squared = bx.wrapping_mul(bx).wrapping_add(by.wrapping_mul(by));
    let cross_pa = px.wrapping_mul(ay).wrapping_sub(py.wrapping_mul(ax));
    let determinant = i64::from(p_squared)
        .wrapping_mul(i64::from(cross_ab))
        .wrapping_add(i64::from(a_squared).wrapping_mul(i64::from(cross_bp)))
        .wrapping_add(i64::from(b_squared).wrapping_mul(i64::from(cross_pa)));

    if determinant.wrapping_neg() >= 0 {
        return false;
    }
    let (owner, owner_edge) = if vertex_not_above(e, vertex_a, vertex_b) {
        (triangle, corner)
    } else {
        (link & 0xffff_fffc, link & 3)
    };
    if edge_is_marked(e, owner, owner_edge) {
        return false;
    }
    if orientation(
        e,
        vertex_p,
        vertex_a,
        e.mem.i32(vertex_o + 8),
        e.mem.i32(vertex_o + 0xc),
    ) <= 0
    {
        return false;
    }
    let neighbour_b = e.mem.u32(neighbour + TRIANGLE_VERTEX_0 + 4 * edge);
    if orientation(
        e,
        vertex_o,
        neighbour_b,
        e.mem.i32(vertex_p + 8),
        e.mem.i32(vertex_p + 0xc),
    ) <= 0
    {
        return false;
    }
    apply_edge_flip(e, triangle, corner);
    true
}

fn follow_link(e: &Engine, triangle: u32, index: u32) -> Option<(u32, u32)> {
    let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * index);
    if link & 0xffff_fffc == 0 {
        None
    } else {
        Some((link & 0xffff_fffc, link & 3))
    }
}

fn hk_map_init(e: &mut Engine, map: u32) {
    e.mem.set_u32(map, 0);
    e.mem.set_u32(map + 4, 0);
    e.mem.set_u32(map + 8, 0xffff_ffff);
}

pub(crate) fn is_normalized_3(e: &mut Engine, vector: u32, flag: u32, tolerance: u32) -> bool {
    let at = engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_f520, crate::havok::strings_and_transforms::hkvector4_map_storage::hk_vector4_is_normalized3(e,crate::word_as(vector),crate::word_as(flag),crate::word_as(tolerance)); registers vector, flag, tolerance)
        .u32();
    e.mem.u8(at) != 0
}

fn join_across_and_clear(e: &mut Engine, a: u32, a_edge: u32, b: u32, b_edge: u32) {
    let b_link = e.mem.u32(b + TRIANGLE_LINK_0 + 4 * b_edge);
    if a != b_link & 0xffff_fffc {
        let a_link = e.mem.u32(a + TRIANGLE_LINK_0 + 4 * a_edge);
        let (mut first, mut first_edge) = (a_link & 0xffff_fffc, a_link & 3);
        let (mut second, mut second_edge) = (b_link & 0xffff_fffc, b_link & 3);
        if second != 0 {
            std::mem::swap(&mut first, &mut second);
            std::mem::swap(&mut first_edge, &mut second_edge);
        }
        if first != 0 {
            e.mem.set_u32(
                first + TRIANGLE_LINK_0 + 4 * first_edge,
                second_edge.wrapping_add(second),
            );
            if second != 0 {
                e.mem.set_u32(
                    second + TRIANGLE_LINK_0 + 4 * second_edge,
                    first_edge.wrapping_add(first),
                );
            }
        }
    }
    link_to_static_pair(e, b, b_edge);
    link_to_static_pair(e, a, a_edge);
}

fn join_edges(e: &mut Engine, first: (u32, u32), second: (u32, u32)) {
    if first.0 == 0 {
        return;
    }
    e.mem.set_u32(
        first.0 + TRIANGLE_LINK_0 + 4 * first.1,
        second.1.wrapping_add(second.0),
    );
    if second.0 != 0 {
        e.mem.set_u32(
            second.0 + TRIANGLE_LINK_0 + 4 * second.1,
            first.1.wrapping_add(first.0),
        );
    }
}

pub(crate) fn link_to_static_pair(e: &mut Engine, triangle: u32, edge: u32) {
    let (target, target_edge) = static_zero_pair(e);
    e.mem.set_u32(
        triangle + TRIANGLE_LINK_0 + edge.wrapping_mul(4),
        target_edge.wrapping_add(target),
    );
    let target = e.mem.u32(0x0126_ebe8);
    if target != 0 {
        let target_edge = e.mem.u32(0x0126_ebec);
        e.mem.set_u32(
            target
                .wrapping_add(TRIANGLE_LINK_0)
                .wrapping_add(target_edge.wrapping_mul(4)),
            edge.wrapping_add(triangle),
        );
    }
}

pub(crate) fn local_hk_map(e: &mut Engine, map: u32) {
    hk_map_init(e, map);
    let allocator = memory_allocator(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1fe0,
        crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_reserve(
            e,
            crate::word_as(map),
            crate::word_as(allocator),
            crate::word_as(0u32)
        )
    );
}

fn locate_walk(e: &mut Engine, this: u32, first: (u32, u32), x: i32, y: i32) -> Option<Located> {
    let mut outer = e.mem.u32(this + 0x34);
    if outer == 0 {
        return None;
    }
    let budget = e.mem.i32(this + 0x38);
    let (mut triangle, mut corner) = first;
    loop {
        let vertex = |e: &Engine, triangle: u32, corner: u32| e.mem.u32(triangle + 8 + 4 * corner);
        let from = vertex(e, triangle, corner);
        let to = vertex(e, triangle, next_corner(corner));
        let mut carried = orientation(e, from, to, x, y);
        while carried < 0 {
            let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner);
            triangle = link & 0xffff_fffc;
            corner = next_corner(link & 3);
            let from = vertex(e, triangle, corner);
            let to = vertex(e, triangle, next_corner(corner));
            carried = orientation(e, from, to, x, y);
        }
        let mut remaining = budget;
        while remaining > 0 {
            let next = next_corner(corner);
            let previous = previous_corner(corner);
            let corner_vertex = vertex(e, triangle, corner);
            let next_vertex = vertex(e, triangle, next);
            let previous_vertex = vertex(e, triangle, previous);
            let d0 = orientation(e, next_vertex, previous_vertex, x, y);
            let d1 = orientation(e, previous_vertex, corner_vertex, x, y);
            let (worst, crossing) = if d0 >= d1 { (d1, previous) } else { (d0, next) };
            if worst >= 0 {
                let case = if d1 != 0 { 0 } else { 4 }
                    + if d0 != 0 { 0 } else { 2 }
                    + u32::from(carried == 0);
                return Some(Located {
                    case,
                    triangle,
                    corner,
                    next,
                    previous,
                });
            }
            let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * crossing);
            carried = worst.wrapping_neg();
            corner = link & 3;
            triangle = link & 0xffff_fffc;
            remaining -= 1;
        }
        triangle = outer;
        outer = e.mem.u32(outer);
        corner = 0;
        if outer == 0 {
            return None;
        }
    }
}

pub(crate) fn locate_zero_pair(e: &mut Engine) -> (u32, u32) {
    if e.mem.u8(0x0126_ebfc) & 1 == 0 {
        let guard = e.mem.u32(0x0126_ebfc);
        e.mem.set_u32(0x0126_ebfc, guard | 1);
        e.mem.set_u32(0x0126_ebf4, 0);
        e.mem.set_u32(0x0126_ebf8, 0);
    }
    (e.mem.u32(0x0126_ebf4), e.mem.u32(0x0126_ebf8))
}

fn located_signed_distance(e: &mut Engine, this: Ptr, point: u32, located: u32, flag: u32) -> u32 {
    let squared = {
        let parameters = args![this, point, Ptr::<()>::new(located), flag];
        e.inline_helper().call(0x00e1_3660, &parameters).f32()
    };
    let root = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_6040,
        crate::crt::math::ci_sqrt(e, f64::from(squared))
    ))
    .st0;
    let distance = x87_quiet_bits(x87_store32(root));
    if e.mem.u8(flag) != 0 {
        distance ^ 0x8000_0000
    } else {
        distance
    }
}

pub(crate) fn max_ps(dst: Vec4, src: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dst[lane] > src[lane] {
            dst[lane]
        } else {
            src[lane]
        }
    })
}

pub(crate) fn min_ps(dst: Vec4, src: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dst[lane] < src[lane] {
            dst[lane]
        } else {
            src[lane]
        }
    })
}

pub(in crate::havok) fn mul_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
}

fn neighbour_pairs(
    e: &Engine,
    triangle: u32,
    next: u32,
    previous: u32,
) -> ((u32, u32), (u32, u32)) {
    let across_next = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * next);
    let across_previous = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * previous);
    let next_pair = (across_next & 0xffff_fffc, across_next & 3);
    let previous_pair = (across_previous & 0xffff_fffc, across_previous & 3);
    if previous_pair.0 != 0 {
        (previous_pair, next_pair)
    } else {
        (next_pair, previous_pair)
    }
}

fn new_vertex_with_position(e: &mut Engine, this: Ptr, position: Ptr) -> u32 {
    e.with_stack(0x48, |e, source| {
        e.mem.set_u32(source.addr() + 0x40, 0xffff_ffff);
        e.mem.set_u32(source.addr() + 0x44, 0xffff_ffff);

        let vertex = typed_call!(crate::havok::FAMILY, 0x00e2_4140, crate::havok::mesh_pools::add_vertex_copy(e, Ptr::new(this.addr() + MESH_VERTEX_POOL), source); inline);
        super::ragdoll::copy_vec(e,ZERO_VECTOR,vertex + 0x30);
        super::ragdoll::copy_vec(e,position.addr(),vertex + VERTEX_POSITION);
        vertex
    })
}

fn next_corner(k: u32) -> u32 {
    (9i32 >> (k.wrapping_mul(2) & 31)) as u32 & 3
}

pub(crate) fn orientation(e: &Engine, from: u32, to: u32, x: i32, y: i32) -> i32 {
    let (xa, ya) = (e.mem.i32(from + 8), e.mem.i32(from + 0xc));
    let (xb, yb) = (e.mem.i32(to + 8), e.mem.i32(to + 0xc));
    xb.wrapping_sub(xa)
        .wrapping_mul(y.wrapping_sub(ya))
        .wrapping_sub(yb.wrapping_sub(ya).wrapping_mul(x.wrapping_sub(xa)))
}

fn parity_even(masked: u8) -> bool {
    masked.count_ones() % 2 == 0
}

fn pool_assertion(e: &mut Engine, int3_address: u32) {
    assertion_report(
        e,
        POOL_MESSAGE_TEXT,
        POOL_MESSAGE_HASH,
        POOL_SOURCE_FILE,
        0xaf,
        int3_address,
    );
}

pub(crate) fn pool_link_front(e: &mut Engine, pool: u32, element: u32) {
    e.mem.set_u32(element + ELEMENT_PREVIOUS, 0);
    let head = e.mem.u32(pool + POOL_HEAD);
    e.mem.set_u32(element + ELEMENT_NEXT, head);
    let head = e.mem.u32(pool + POOL_HEAD);
    if head != 0 {
        e.mem.set_u32(head + ELEMENT_PREVIOUS, element);
    }
    let count = e.mem.u32(pool + POOL_COUNT);
    e.mem.set_u32(pool + POOL_COUNT, count.wrapping_add(1));
    e.mem.set_u32(pool + POOL_HEAD, element);
}

fn pool_new_block(e: &mut Engine, pool: u32, block_size: u32, stride: u32) -> u32 {
    let allocator = memory_allocator(e);
    let block = e.vcall(allocator, 4, &args![block_size]).u32();
    let mut previous = 0u32;
    let mut element = block + block_size - 8 - stride;
    let mut head = 0u32;
    for _ in 0..32 {
        e.mem.set_u32(element, previous);
        head = element;
        previous = element;
        element = element.wrapping_sub(stride);
    }
    e.mem.set_u32(block + block_size - 4, 0);
    e.mem.set_u32(block + block_size - 8, head);
    array_push_word(e, pool, block);
    let size = e.mem.i32(pool + 4);
    if size > 1 {
        let data = e.mem.u32(pool);
        let last_slot = data + (size as u32) * 4 - 4;
        let last = e.mem.u32(last_slot);
        let first = e.mem.u32(data);
        e.mem.set_u32(data, last);
        e.mem.set_u32(last_slot, first);
    }
    block
}

fn pool_release(
    e: &mut Engine,
    pool: u32,
    element: u32,
    block_size: u32,
    stride: u32,
    int3_address: u32,
) {
    if element == 0 {
        return;
    }
    let last_element = block_size - 8 - stride;
    let count = e.mem.i32(pool + 4);
    let data = e.mem.u32(pool);
    let mut found = None;
    let mut index = 0;
    while index < count {
        let block = e.mem.u32(data + 4 * index as u32);
        if element >= block && element <= block + last_element {
            found = Some(index as u32);
            break;
        }
        index += 1;
    }
    let Some(index) = found else {
        pool_assertion(e, int3_address);
        return;
    };
    let block = e.mem.u32(data + 4 * index);
    let live = e.mem.u32(block + block_size - 4).wrapping_sub(1);
    e.mem.set_u32(block + block_size - 4, live);
    if live != 0 {
        return;
    }
    let data = e.mem.u32(pool);
    let block = e.mem.u32(data + 4 * index);
    let allocator = memory_allocator(e);
    e.vcall(allocator, 8, &args![block, block_size]);
    let size = e.mem.i32(pool + 4).wrapping_sub(1);
    e.mem.set_i32(pool + 4, size);
    if size as u32 != index {
        let data = e.mem.u32(pool);
        let last = e.mem.u32(data + 4 * size as u32);
        e.mem.set_u32(data + 4 * index, last);
    }
}

pub(crate) fn pool_take_element(
    e: &mut Engine,
    pool: u32,
    block_size: u32,
    new_block: impl FnOnce(&mut Engine) -> u32,
) -> u32 {
    let free_head = block_size - 8;
    let mut block = 0;
    let mut usable = false;
    if e.mem.i32(pool + 4) != 0 {
        let data = e.mem.u32(pool);
        block = e.mem.u32(data);
        usable = e.mem.u32(block + free_head) != 0;
    }
    if !usable {
        block = new_block(e);
    }
    let element = e.mem.u32(block + free_head);
    let next_free = e.mem.u32(element);
    let live = e.mem.u32(block + free_head + 4);
    e.mem.set_u32(block + free_head + 4, live.wrapping_add(1));
    e.mem.set_u32(block + free_head, next_free);
    element
}

fn previous_corner(k: u32) -> u32 {
    (0x12i32 >> (k.wrapping_mul(2) & 31)) as u32 & 3
}

fn projected_point(direction: Vec4, position: Vec4, scale: f32) -> Vec4 {
    let along = sum_of_three(mul_ps(direction, position)) * scale;
    add_ps(mul_ps([along; 4], direction), position)
}

fn release_router_scratch_array(e: &mut Engine, array: u32, saved: u32) {
    if saved == e.mem.u32(array) {
        e.mem.set_u32(array + 4, 0);
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.set_u32(router, saved);
    let allocator = memory_allocator(e);
    e.mem.set_u32(array + 4, 0);
    array_free_storage(e, allocator, array, 4);
}

fn set_edge_mark(e: &mut Engine, triangle: u32, edge: u32) {
    let flags = e.mem.u16(triangle + 0x20);
    let bit = (1u32.wrapping_shl(edge) & 7) as u16;
    e.mem
        .set_u16(triangle + 0x20, (((bit | flags) ^ flags) & 7) ^ flags);
}

fn shuffle_c9(v: Vec4) -> Vec4 {
    [v[1], v[2], v[0], v[3]]
}

fn shuffle_d2(v: Vec4) -> Vec4 {
    [v[2], v[0], v[1], v[3]]
}

pub(crate) fn static_zero_pair(e: &mut Engine) -> (u32, u32) {
    if e.mem.u8(0x0126_ebf0) & 1 == 0 {
        let guard = e.mem.u32(0x0126_ebf0);
        e.mem.set_u32(0x0126_ebf0, guard | 1);
        e.mem.set_u32(0x0126_ebe8, 0);
        e.mem.set_u32(0x0126_ebec, 0);
    }
    (e.mem.u32(0x0126_ebe8), e.mem.u32(0x0126_ebec))
}

pub(in crate::havok) fn sub_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] - b[lane])
}

fn sum_of_three(p: Vec4) -> f32 {
    p[2] + (p[1] + p[0])
}

fn triangle_cross_length(e: &Engine, triangle: u32) -> f32 {
    let v0 = e.mem.u32(triangle + TRIANGLE_VERTEX_0);
    let p0 = load_vec(e, v0 + VERTEX_POSITION);
    let v1 = e.mem.u32(triangle + TRIANGLE_VERTEX_1);
    let p1 = load_vec(e, v1 + VERTEX_POSITION);
    let v2 = e.mem.u32(triangle + TRIANGLE_VERTEX_2);
    let p2 = load_vec(e, v2 + VERTEX_POSITION);
    let cross = cross_ps(sub_ps(p1, p0), sub_ps(p2, p0));
    sum_of_three(mul_ps(cross, cross)).sqrt()
}

pub(crate) fn triangle_hint_cell(e: &Engine, triangle: u32) -> u32 {
    let third = |sum: i32| -> i32 {
        let high = ((i64::from(sum) * 0x5555_5556) >> 32) as i32;
        high.wrapping_add(((high as u32) >> 31) as i32)
    };
    let vertex = |slot: u32| e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * slot);
    let sum = |offset: u32| {
        e.mem
            .i32(vertex(0) + offset)
            .wrapping_add(e.mem.i32(vertex(1) + offset))
            .wrapping_add(e.mem.i32(vertex(2) + offset))
    };
    let y = (third(sum(0xc)) >> 11).wrapping_shl(4);
    let x = third(sum(8)) >> 11;
    y.wrapping_add(x) as u32
}

fn triangle_scaled_area(e: &Engine, triangle: u32, scale: f64) -> u32 {
    let v0 = e.mem.u32(triangle + TRIANGLE_VERTEX_0);
    let p0 = load_vec(e, v0 + VERTEX_POSITION);
    let v1 = e.mem.u32(triangle + TRIANGLE_VERTEX_1);
    let p1 = load_vec(e, v1 + VERTEX_POSITION);
    let v2 = e.mem.u32(triangle + TRIANGLE_VERTEX_2);
    let p2 = load_vec(e, v2 + VERTEX_POSITION);
    let first = sub_ps(p1, p0);
    let second = sub_ps(p2, p0);
    let cross = cross_ps(first, second);
    let length = sum_of_three(mul_ps(cross, cross)).sqrt();
    x87_store32(x87_mul(x87_load32(length.to_bits()), scale))
}

pub(crate) fn unlink_from_pool(e: &mut Engine, pool: u32, element: u32) {
    let next = e.mem.u32(element + ELEMENT_NEXT);
    let previous = e.mem.u32(element + ELEMENT_PREVIOUS);
    if next != 0 {
        e.mem.set_u32(next + ELEMENT_PREVIOUS, previous);
    }
    if previous != 0 {
        e.mem.set_u32(previous + ELEMENT_NEXT, next);
    } else {
        e.mem.set_u32(pool + POOL_HEAD, next);
    }
    let count = e.mem.u32(pool + POOL_COUNT);
    e.mem.set_u32(pool + POOL_COUNT, count.wrapping_sub(1));
}

pub(crate) fn vertex_not_above(e: &Engine, from: u32, to: u32) -> bool {
    let (from_x, to_x) = (e.mem.i32(from + 8), e.mem.i32(to + 8));
    if from_x != to_x {
        return from_x < to_x;
    }
    e.mem.i32(from + 0xc) <= e.mem.i32(to + 0xc)
}

// Typed from 00e11530
pub fn vertex_bounds(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let head = e.mem.u32(this.addr() + MESH_VERTEX_HEAD);
    let first = load_vec(e, head + VERTEX_POSITION);
    store_vec(e, out.addr(), first);
    store_vec(e, out.addr() + 0x10, first);
    if head == 0 {
        return out;
    }
    let mut minimum = first;
    let mut maximum = first;
    let mut vertex = head;
    while vertex != 0 {
        let position = load_vec(e, vertex + VERTEX_POSITION);
        vertex = e.mem.u32(vertex + ELEMENT_NEXT);
        minimum = min_ps(minimum, position);
        maximum = max_ps(maximum, position);
    }
    store_vec(e, out.addr(), minimum);
    store_vec(e, out.addr() + 0x10, maximum);
    out
}

// Typed from 00e11570
pub fn extreme_vertex(e: &mut Engine, this: Ptr, out: Ptr, direction: Ptr) -> Ptr {
    let head = e.mem.u32(this.addr() + MESH_VERTEX_HEAD);
    for word in 0..4 {
        let value = e.mem.u32(head + VERTEX_POSITION + 4 * word);
        e.mem.set_u32(out.addr() + 4 * word, value);
    }
    let direction = load_vec(e, direction.addr());
    let current = load_vec(e, out.addr());
    let mut best = sum_of_three(mul_ps(current, direction));
    let mut vertex = head;
    let mut index = 0u32;
    while vertex != 0 {
        let position = load_vec(e, vertex + VERTEX_POSITION);
        let candidate = sum_of_three(mul_ps(position, direction));

        let condition = fcom_ah(f64::from(best), f64::from(candidate));
        if !parity_even(condition & 0x05) {
            best = candidate;
            super::ragdoll::copy_vec(e, vertex + VERTEX_POSITION, out.addr());
            e.mem.set_u32(out.addr() + 0xc, index | 0x3f00_0000);
        }
        vertex = e.mem.u32(vertex + ELEMENT_NEXT);
        index += 1;
    }
    out
}

// Typed from 00e11670
pub fn vertex_center(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let o = out.addr();
    for lane in 0..4 {
        let word = e.mem.u32(ZERO_VECTOR + 4 * lane);
        e.mem.set_u32(o + 4 * lane, word);
    }
    let count = e.mem.i32(this.addr() + MESH_VERTEX_COUNT);
    if count > 0 {
        let head = e.mem.u32(this.addr() + MESH_VERTEX_HEAD);
        if head != 0 {
            let mut sum = load_vec(e, o);
            let mut vertex = head;
            while vertex != 0 {
                let position = load_vec(e, vertex + VERTEX_POSITION);
                vertex = e.mem.u32(vertex + ELEMENT_NEXT);
                sum = add_ps(position, sum);
            }
            store_vec(e, o, sum);
        }
        let reciprocal = f32::from_bits(x87_store32(x87_div(1.0, f64::from(count))));
        let sum = load_vec(e, o);
        store_vec(e, o, mul_ps([reciprocal; 4], sum));
    } else {
        let hull = e.mem.u32(this.addr() + MESH_CONVEX_HULL);
        if hull != 0 {
            let vector = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d7_52d0,
                crate::havok::operations::hkgpconvexhull_query_implementation(
                    e,
                    crate::word_as(hull)
                )
            )
            .addr();
            super::ragdoll::copy_vec(e, vector, o);
        }
    }
    out
}

// Typed from 00e11710
pub fn mesh_set_plane(
    e: &mut Engine,
    this: Ptr,
    a: Ptr,
    b: Ptr,
    c: Ptr,
    out: Ptr,
    check: u8,
) -> u8 {
    let checking = check != 0;
    let tolerance = f64::from(x87_quiet(e.mem.f32(this.addr() + MESH_EDGE_TOLERANCE)));
    let pa = load_vec(e, a.addr());
    let pb = load_vec(e, b.addr());
    let mut ok = 1u8;
    let edge_b = sub_ps(pb, pa);
    if checking {
        let squared = sum_of_three(mul_ps(edge_b, edge_b));
        let condition = fcom_ah(f64::from(squared), tolerance);
        if !parity_even(condition & 0x41) {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00e1_1500,
                crate::havok::fields::hkgpmesh_write_u8_at_100_2(
                    e,
                    crate::word_as(this),
                    a.addr(),
                    b.addr()
                )
            );
            ok = 0;
        }
    }
    let pc = load_vec(e, c.addr());
    let edge_c = sub_ps(pc, pa);
    if checking {
        let squared = sum_of_three(mul_ps(edge_c, edge_c));
        let condition = fcom_ah(f64::from(squared), tolerance);
        if !parity_even(condition & 0x41) {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00e1_1500,
                crate::havok::fields::hkgpmesh_write_u8_at_100_2(
                    e,
                    crate::word_as(this),
                    a.addr(),
                    c.addr()
                )
            );
            ok = 0;
        }
    }
    let pb = load_vec(e, b.addr());
    let pc = load_vec(e, c.addr());
    let edge_bc = sub_ps(pc, pb);
    if checking {
        let squared = sum_of_three(mul_ps(edge_bc, edge_bc));
        let condition = fcom_ah(f64::from(squared), tolerance);
        if !parity_even(condition & 0x41) {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00e1_1500,
                crate::havok::fields::hkgpmesh_write_u8_at_100_2(
                    e,
                    crate::word_as(this),
                    c.addr(),
                    b.addr()
                )
            );
            ok = 0;
        }
    }

    let shuffle_c9 = |v: Vec4| [v[1], v[2], v[0], v[3]];
    let shuffle_d2 = |v: Vec4| [v[2], v[0], v[1], v[3]];
    let positive = mul_ps(shuffle_c9(edge_c), shuffle_d2(edge_b));
    let negative = mul_ps(shuffle_d2(edge_c), shuffle_c9(edge_b));
    let normal = sub_ps(negative, positive);
    store_vec(e, out.addr(), normal);
    let length = sum_of_three(mul_ps(normal, normal)).sqrt();

    let stored_length = x87_quiet(length);
    e.mem.set_f32(out.addr() + 0xc, stored_length);
    if checking {
        let normal_tolerance = f64::from(x87_quiet(e.mem.f32(this.addr() + MESH_NORMAL_TOLERANCE)));
        let condition = fcom_ah(normal_tolerance, f64::from(stored_length));
        if condition & 0x41 == 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00e1_14f0,
                crate::havok::fields::hkgpmesh_write_u8_at_100_1(
                    e,
                    crate::word_as(this),
                    a.addr(),
                    b.addr(),
                    c.addr()
                )
            );
            ok = 0;
        }
    }
    let length = x87_quiet(e.mem.f32(out.addr() + 0xc));
    let reciprocal = f32::from_bits(x87_store32(x87_div(1.0, f64::from(length))));
    let normal = load_vec(e, out.addr());
    let scaled = mul_ps([reciprocal; 4], normal);
    store_vec(e, out.addr(), scaled);
    let along = mul_ps(load_vec(e, a.addr()), scaled);
    let offset = e.mem.f32(ZERO_LANES) - sum_of_three(along);
    e.mem.set_f32(out.addr() + 0xc, x87_quiet(offset));
    ok
}

// Typed from 00e11990
pub fn classify_vertices(e: &mut Engine, this: Ptr, plane: Ptr, slot: u32) -> u32 {
    let mut vertex = e.mem.u32(this.addr() + MESH_VERTEX_HEAD);
    let mut positive = false;
    let mut negative = false;
    while vertex != 0 {
        let plane_vector = load_vec(e, plane.addr());
        let position = load_vec(e, vertex + VERTEX_POSITION);
        let sum = sum_of_three(mul_ps(position, plane_vector));
        let distance = sum + plane_vector[3];
        let mut kept = f64::from(x87_quiet(distance));
        let squared = f32::from_bits(x87_store32(x87_mul(kept, kept)));
        let tolerance = f64::from(x87_quiet(e.mem.f32(this.addr() + MESH_EDGE_TOLERANCE)));
        let condition = fcom_ah(tolerance, f64::from(x87_quiet(squared)));
        if condition & 0x01 == 0 {
            kept = 0.0;
        }
        let stored = f32::from_bits(x87_store32(kept));
        e.mem.set_f32(vertex + 0x30 + 4 * slot, stored);
        let condition = fcom_ah(f64::from(stored), 0.0);
        if !parity_even(condition & 0x05) {
            negative = true;
        } else {
            let condition = fcom_ah(f64::from(stored), 0.0);
            if condition & 0x41 == 0 {
                positive = true;
            }
        }
        vertex = e.mem.u32(vertex + ELEMENT_NEXT);
    }
    u32::from(positive) + if negative { 2 } else { 0 }
}

// Typed from 00e11d80
pub fn set_vertex_channel(e: &mut Engine, this: Ptr, index: u32, value: f32) {
    let mut vertex = e.mem.u32(this.addr() + MESH_VERTEX_HEAD);
    if vertex == 0 {
        return;
    }
    let stored = x87_quiet(value);
    while vertex != 0 {
        e.mem.set_f32(vertex + 0x30 + 4 * index, stored);
        vertex = e.mem.u32(vertex + ELEMENT_NEXT);
    }
}

// Typed from 00e11e10
pub fn weighted_vertex_normals(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let mut vertex = e.mem.u32(t + MESH_VERTEX_HEAD);
    while vertex != 0 {
        super::ragdoll::copy_vec(e, ZERO_VECTOR, vertex + 0x20);
        vertex = e.mem.u32(vertex + ELEMENT_NEXT);
    }
    e.with_stack(0x10, |e, frame| {
        let flag = frame.addr();
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            let tolerance = x87_quiet_bits(e.mem.u32(NORMALIZED_TOLERANCE));
            if is_normalized_3(e, triangle + TRIANGLE_PLANE, flag, tolerance) {
                for corner in 0..3u32 {
                    let own = e.mem.u32(triangle + 8 + 4 * corner);
                    let position = load_vec(e, own + VERTEX_POSITION);
                    let before = e.mem.u32(triangle + 8 + 4 * ((corner + 1) % 3));
                    let edge_a = sub_ps(load_vec(e, before + VERTEX_POSITION), position);
                    let after = e.mem.u32(triangle + 8 + 4 * ((corner + 2) % 3));
                    let edge_b = sub_ps(load_vec(e, after + VERTEX_POSITION), position);
                    let squared_a = sum_of_three(mul_ps(edge_a, edge_a));
                    if !parity_even(fcom_ah(f64::from(x87_quiet(squared_a)), 0.0) & 0x44) {
                        continue;
                    }
                    let root = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_6040,
                        crate::crt::math::ci_sqrt(e, f64::from(x87_quiet(squared_a)))
                    ))
                    .st0;
                    let root = x87_load32(x87_store32(root));
                    let inverse_a = f32::from_bits(x87_store32(x87_div(1.0, root)));
                    let unit_a = mul_ps([inverse_a; 4], edge_a);
                    let squared_b = sum_of_three(mul_ps(edge_b, edge_b));
                    if !parity_even(fcom_ah(f64::from(x87_quiet(squared_b)), 0.0) & 0x44) {
                        continue;
                    }
                    let root = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_6040,
                        crate::crt::math::ci_sqrt(e, f64::from(x87_quiet(squared_b)))
                    ))
                    .st0;
                    let root = x87_load32(x87_store32(root));
                    let inverse_b = f32::from_bits(x87_store32(x87_div(1.0, root)));
                    let unit_b = mul_ps(mul_ps([inverse_b; 4], edge_b), unit_a);
                    let dot = sum_of_three(unit_b);
                    let angle = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00c7_4a70,
                        crate::havok::maths::acos(e, crate::word_as(x87_quiet_bits(dot.to_bits())))
                    ))
                    .st0;
                    let angle = f32::from_bits(x87_store32(angle));
                    let plane = load_vec(e, triangle + TRIANGLE_PLANE);
                    let accumulated = load_vec(e, own + 0x20);
                    store_vec(
                        e,
                        own + 0x20,
                        add_ps(mul_ps([angle; 4], plane), accumulated),
                    );
                }
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        let mut vertex = e.mem.u32(t + MESH_VERTEX_HEAD);
        if vertex != 0 {
            let three = e.mem.f32(0x0101_7718);
            let half = e.mem.f32(0x0101_6248);
            while vertex != 0 {
                let normal = load_vec(e, vertex + 0x20);
                let tolerance = x87_quiet_bits(e.mem.u32(NORMALIZED_TOLERANCE));
                let squared = sum_of_three(mul_ps(normal, normal));
                let estimate = rsqrt_estimate(squared);
                let refined = (half * estimate) * (three - (squared * estimate) * estimate);
                let scale = if squared == 0.0 { 0.0 } else { refined };
                let scaled = mul_ps([scale; 4], normal);
                store_vec(e, vertex + 0x20, scaled);
                if !is_normalized_3(e, vertex + 0x20, flag, tolerance) {
                    super::ragdoll::copy_vec(e, ZERO_VECTOR, vertex + 0x20);
                }
                e.mem.set_f32(vertex + 0x2c, 0.0);
                vertex = e.mem.u32(vertex + ELEMENT_NEXT);
            }
        }
    });
    e.mem.set_u8(t + MESH_DIRTY_FLAG, 1);
}

// Typed from 00e122d0
pub fn triangle_edge_from_vertex(e: &mut Engine, this: Ptr, out: Ptr, a: u32, b: u32) {
    let mut triangle = e.mem.u32(this.addr() + MESH_TRIANGLE_HEAD);
    while triangle != 0 {
        for (start, end, index) in [(2u32, 0u32, 2u32), (0, 1, 0), (1, 2, 1)] {
            if e.mem.u32(triangle + 8 + 4 * start) == a && e.mem.u32(triangle + 8 + 4 * end) == b {
                e.mem.set_u32(out.addr(), triangle);
                e.mem.set_u32(out.addr() + 4, index);
                return;
            }
        }
        triangle = e.mem.u32(triangle + ELEMENT_NEXT);
    }
    let (low, high) = static_zero_pair(e);
    e.mem.set_u32(out.addr(), low);
    e.mem.set_u32(out.addr() + 4, high);
}

// Typed from 00e12360
pub fn sort_by_decreasing_area(e: &mut Engine, this: Ptr, scale: f32) {
    let t = this.addr();
    let scale = f64::from(x87_quiet(scale));
    loop {
        let mut current = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        let mut previous_area = triangle_scaled_area(e, current, scale);
        let mut swapped = false;
        if e.mem.u32(current + ELEMENT_NEXT) == 0 {
            return;
        }
        loop {
            let next = e.mem.u32(current + ELEMENT_NEXT);
            let area = triangle_scaled_area(e, next, scale);
            let condition = fcom_ah(x87_load32(previous_area), x87_load32(area));
            if !parity_even(condition & 0x05) {
                let before = e.mem.u32(next + ELEMENT_PREVIOUS);
                if before != 0 {
                    let after = e.mem.u32(next + ELEMENT_NEXT);
                    let earlier = e.mem.u32(before + ELEMENT_PREVIOUS);
                    if after != 0 {
                        e.mem.set_u32(after + ELEMENT_PREVIOUS, before);
                        e.mem.set_u32(before + ELEMENT_NEXT, after);
                    } else {
                        e.mem.set_u32(before + ELEMENT_NEXT, 0);
                    }
                    if earlier != 0 {
                        e.mem.set_u32(earlier + ELEMENT_NEXT, next);
                        e.mem.set_u32(next + ELEMENT_PREVIOUS, earlier);
                    } else {
                        e.mem.set_u32(t + MESH_TRIANGLE_HEAD, next);
                        e.mem.set_u32(next + ELEMENT_PREVIOUS, 0);
                    }
                    e.mem.set_u32(before + ELEMENT_PREVIOUS, next);
                    e.mem.set_u32(next + ELEMENT_NEXT, before);
                }
                swapped = true;
            }
            previous_area = x87_store32(x87_load32(area));
            current = next;
            if e.mem.u32(current + ELEMENT_NEXT) == 0 {
                break;
            }
        }
        if !swapped {
            return;
        }
    }
}

// Typed from 00e124d0
pub fn join_free_edges(e: &mut Engine, _unused_this: Ptr, edges: Ptr) {
    let a = edges.addr();
    if e.mem.i32(a + 4) <= 0 {
        return;
    }
    let mut i = 0i32;
    let mut start = 1i32;
    loop {
        let mut linked = false;
        if start < e.mem.i32(a + 4) {
            let data = e.mem.u32(a);
            let mut j = start;
            let mut entry = data.wrapping_add((j as u32).wrapping_mul(8));
            loop {
                let slot_i = data.wrapping_add((i as u32).wrapping_mul(8));
                let triangle_j = e.mem.u32(entry);
                if triangle_j == 0 {
                    linked = true;
                } else {
                    let edge_i = e.mem.u32(slot_i + 4);
                    let triangle_i = e.mem.u32(slot_i);
                    let edge_j = e.mem.u32(entry + 4);
                    let end_j = (9i32 >> (edge_j.wrapping_mul(2) & 31)) as u32 & 3;
                    if e.mem.u32(triangle_i + 8 + 4 * edge_i)
                        == e.mem.u32(triangle_j + 8 + 4 * end_j)
                    {
                        let end_i = (9i32 >> (edge_i.wrapping_mul(2) & 31)) as u32 & 3;
                        let triangle_i = e.mem.u32(slot_i);
                        if e.mem.u32(triangle_i + 8 + 4 * end_i)
                            == e.mem.u32(triangle_j + 8 + 4 * edge_j)
                        {
                            linked = true;
                        }
                    }
                }
                if linked {
                    let triangle_i = e.mem.u32(slot_i);
                    let edge_i = e.mem.u32(slot_i + 4);
                    let edge_j = e.mem.u32(entry + 4);
                    e.mem.set_u32(
                        triangle_i
                            .wrapping_add(0x14)
                            .wrapping_add(edge_i.wrapping_mul(4)),
                        triangle_j.wrapping_add(edge_j),
                    );
                    let other = e.mem.u32(entry);
                    if other != 0 {
                        let triangle_i = e.mem.u32(slot_i);
                        let edge_i = e.mem.u32(slot_i + 4);
                        let edge_j = e.mem.u32(entry + 4);
                        e.mem.set_u32(
                            other
                                .wrapping_add(0x14)
                                .wrapping_add(edge_j.wrapping_mul(4)),
                            triangle_i.wrapping_add(edge_i),
                        );
                    }
                    for removed in [j, i] {
                        let size = e.mem.i32(a + 4).wrapping_sub(1);
                        e.mem.set_i32(a + 4, size);
                        if size != removed {
                            let data = e.mem.u32(a);
                            let from = data.wrapping_add((size as u32).wrapping_mul(8));
                            let to = data.wrapping_add((removed as u32).wrapping_mul(8));
                            for word in 0..2u32 {
                                let value = e.mem.u32(from + 4 * word);
                                e.mem.set_u32(to + 4 * word, value);
                            }
                        }
                    }
                    break;
                }
                j += 1;
                entry = entry.wrapping_add(8);
                if j >= e.mem.i32(a + 4) {
                    break;
                }
            }
        }
        if !linked {
            i += 1;
            start += 1;
        }
        if i >= e.mem.i32(a + 4) {
            return;
        }
    }
}

// Typed from 00e126c0
pub fn mesh_append_to_geometry(e: &mut Engine, this: Ptr, geometry: Ptr, flip: u8) {
    let t = this.addr();
    let g = geometry.addr();
    if e.mem.i32(t + MESH_TRIANGLE_COUNT) <= 0 {
        return;
    }
    let base = e.mem.u32(g + 4);
    let vertex_count = e.mem.i32(t + MESH_VERTEX_COUNT);
    let allocator = memory_allocator(e);
    let old_vertices = e.mem.u32(g + 4);
    array_reserve_for_append(e, allocator, g, vertex_count, 0x10);
    let size = e.mem.i32(g + 4).wrapping_add(vertex_count);
    e.mem.set_i32(g + 4, size);
    let triangle_count = e.mem.i32(t + MESH_TRIANGLE_COUNT);
    let mut vertex_destination = (old_vertices << 4).wrapping_add(e.mem.u32(g));
    let triangles = g + 0xc;
    let allocator = memory_allocator(e);
    let old_triangles = e.mem.u32(triangles + 4);
    array_reserve_for_append(e, allocator, triangles, triangle_count, 0x10);
    let size = e.mem.i32(triangles + 4).wrapping_add(triangle_count);
    e.mem.set_i32(triangles + 4, size);
    let mut triangle_destination = (old_triangles << 4).wrapping_add(e.mem.u32(triangles));
    e.with_stack(0x10, |e, map| {
        let map = map.addr();
        hk_map_init(e, map);
        let allocator = memory_allocator(e);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1fe0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_reserve(e,crate::word_as(map),crate::word_as(allocator),crate::word_as(0u32)));
        let wanted = e.mem.u32(t + MESH_VERTEX_COUNT).wrapping_add(1);
        let allocator = memory_allocator(e);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1fe0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_reserve(e,crate::word_as(map),crate::word_as(allocator),crate::word_as(wanted)));
        let mut vertex = e.mem.u32(t + MESH_VERTEX_HEAD);
        while vertex != 0 {
            let index = (e.mem.u32(map + 4) & 0x7fff_ffff).wrapping_add(base);
            let allocator = memory_allocator(e);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1870, crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(e,crate::word_as(map),crate::word_as(allocator),crate::word_as(vertex),crate::word_as(index)));
            super::ragdoll::copy_vec(e,vertex + VERTEX_POSITION,vertex_destination);
            vertex = e.mem.u32(vertex + ELEMENT_NEXT);
            vertex_destination = vertex_destination.wrapping_add(0x10);
        }
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            for slot in 0..3u32 {
                let corner = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * slot);
                let index = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(map),crate::word_as(corner),crate::word_as(0xffff_ffffu32)); registers map, corner, 0xffff_ffffu32)
                    .u32();
                e.mem.set_u32(triangle_destination + 4 * slot, index);
            }
            let tail = e.mem.u32(triangle + 0x38);
            e.mem.set_u32(triangle_destination + 0xc, tail);
            if flip != 0 {
                let second = e.mem.u32(triangle_destination + 8);
                let first = e.mem.u32(triangle_destination + 4);
                e.mem.set_u32(triangle_destination + 4, second);
                e.mem.set_u32(triangle_destination + 8, first);
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
            triangle_destination = triangle_destination.wrapping_add(0x10);
        }
        let allocator = memory_allocator(e);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1a90, crate::havok::operations::hk_map_base_u32_clear_and_deallocate(e, crate::word_as(map), crate::word_as(allocator)));
        engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words map);
    });
}

// Typed from 00e12890
pub fn collect_triangles(e: &mut Engine, this: Ptr, array: Ptr, reset: u8) {
    let t = this.addr();
    let a = array.addr();
    e.mem.set_u32(a + 4, 0);
    let count = e.mem.i32(t + 0x30);
    let allocator = memory_allocator(e);
    let capacity = (e.mem.u32(a + 8) & 0x3fff_ffff) as i32;
    if capacity < count {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(a),
                crate::word_as(count),
                crate::word_as(4u32)
            )
        );
    }
    let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
    while triangle != 0 {
        if reset != 0 {
            e.mem.set_u32(triangle + TRIANGLE_PART, 0xffff_ffff);
        }
        let size = e.mem.u32(a + 4);
        let data = e.mem.u32(a);
        e.mem.set_u32(data + size * 4, triangle);
        e.mem.set_u32(a + 4, size + 1);
        triangle = e.mem.u32(triangle + ELEMENT_NEXT);
    }
    let size = e.mem.i32(a + 4);
    if size > 1 {
        let data = e.mem.u32(a);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e2_2a50,
            crate::havok::mesh_pools::sort_triangles(
                e,
                crate::word_as(data),
                crate::word_as(0u32),
                crate::word_as(size - 1),
                0u32
            )
        );
    }
}

// Typed from 00e12960
pub fn mesh_flood_fill_detached_parts(e: &mut Engine, this: Ptr) -> i32 {
    let t = this.addr();
    let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
    while triangle != 0 {
        e.mem.set_u32(triangle + TRIANGLE_INDEX, 0xffff_ffff);
        triangle = e.mem.u32(triangle + ELEMENT_NEXT);
    }
    e.with_stack(0x10, |e, stack| {
        let array = stack.addr();
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        let mut parts = 0u32;
        let mut current = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while current != 0 {
            if e.mem.u32(current + TRIANGLE_INDEX) == 0xffff_ffff {
                e.mem.set_u32(array + 4, 0);
                for edge in 0..3u32 {
                    array_push_pair(e, array, current, edge);
                }
                e.mem.set_u32(current + TRIANGLE_INDEX, parts);
                parts = parts.wrapping_add(1);
                loop {
                    let size = e.mem.u32(array + 4);
                    let data = e.mem.u32(array);
                    let top = data.wrapping_add(size.wrapping_mul(8));
                    let edge = e.mem.u32(top.wrapping_sub(4));
                    let owner = e.mem.u32(top.wrapping_sub(8));
                    let link = e.mem.u32(owner.wrapping_add(edge.wrapping_mul(4)) + 0x14);
                    let neighbour = link & 0xffff_fffc;
                    let neighbour_edge = link & 3;
                    e.mem.set_u32(array + 4, size.wrapping_sub(1));
                    if neighbour != 0 && e.mem.u32(neighbour + TRIANGLE_INDEX) == 0xffff_ffff {
                        let shift = (neighbour_edge * 2) & 31;
                        e.mem
                            .set_u32(neighbour + TRIANGLE_INDEX, parts.wrapping_sub(1));
                        let next = (9i32 >> shift) as u32 & 3;
                        array_push_pair(e, array, neighbour, next);
                        let previous = (0x12i32 >> shift) as u32 & 3;
                        array_push_pair(e, array, neighbour, previous);
                    }
                    if e.mem.u32(array + 4) == 0 {
                        break;
                    }
                }
            }
            current = e.mem.u32(current + ELEMENT_NEXT);
        }
        let allocator = memory_allocator(e);
        e.mem.set_u32(array + 4, 0);
        array_free_storage(e, allocator, array, 8);
        parts as i32
    })
}

// Typed from 00e12bc0
pub fn substitute_vertex(e: &mut Engine, this: Ptr, from: u32, to: u32) {
    let t = this.addr();
    e.with_stack(0x10, |e, stack| {
        let array = stack.addr();
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            for slot in 0..3u32 {
                let corner = triangle + TRIANGLE_VERTEX_0 + 4 * slot;
                let vertex = e.mem.u32(corner);
                if vertex == from {
                    array_push_word(e, array, triangle);
                    e.mem.set_u32(corner, to);
                } else if vertex == to {
                    array_push_word(e, array, triangle);
                }
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        let count = e.mem.i32(array + 4);
        let mut first = 0u32;
        while first < count.max(0) as u32 {
            let data = e.mem.u32(array);
            let x = e.mem.u32(data + 4 * first);
            let mut second = first + 1;
            while (second as i32) < count {
                let data = e.mem.u32(array);
                let y = e.mem.u32(data + 4 * second);
                for k in 0..3u32 {
                    if e.mem.u32(x + TRIANGLE_LINK_0 + 4 * k) & 0xffff_fffc != 0 {
                        continue;
                    }
                    let start = e.mem.u32(x + TRIANGLE_VERTEX_0 + 4 * k);
                    let end_slot = (9i32 >> ((2 * k) & 31)) as u32 & 3;

                    for (link, start_slot, end_vertex) in [(0u32, 1u32, 0u32), (1, 2, 1), (2, 0, 2)]
                    {
                        if e.mem.u32(y + TRIANGLE_LINK_0 + 4 * link) & 0xffff_fffc != 0 {
                            continue;
                        }
                        if start != e.mem.u32(y + TRIANGLE_VERTEX_0 + 4 * start_slot) {
                            continue;
                        }
                        let end = e.mem.u32(x + TRIANGLE_VERTEX_0 + 4 * end_slot);
                        if end != e.mem.u32(y + TRIANGLE_VERTEX_0 + 4 * end_vertex) {
                            continue;
                        }
                        e.mem
                            .set_u32(x + TRIANGLE_LINK_0 + 4 * k, y.wrapping_add(link));
                        e.mem
                            .set_u32(y + TRIANGLE_LINK_0 + 4 * link, k.wrapping_add(x));
                    }
                }
                second += 1;
            }
            first += 1;
        }
        let next = e.mem.u32(from + ELEMENT_NEXT);
        let previous = e.mem.u32(from + ELEMENT_PREVIOUS);
        let pool = t + MESH_VERTEX_POOL;
        if next != 0 {
            e.mem.set_u32(next + ELEMENT_PREVIOUS, previous);
        }
        if previous != 0 {
            e.mem.set_u32(previous + ELEMENT_NEXT, next);
        } else {
            e.mem.set_u32(pool + POOL_HEAD, next);
        }
        let vertices = e.mem.u32(pool + POOL_COUNT);
        e.mem.set_u32(pool + POOL_COUNT, vertices.wrapping_sub(1));
        typed_call!(crate::havok::FAMILY, 0x00e2_2f90, crate::havok::mesh_pools::release_pool_element(e, Ptr::new(pool), from); inline);
        let allocator = memory_allocator(e);
        e.mem.set_u32(array + 4, 0);
        array_free_storage(e, allocator, array, 4);
    });
}

// Typed from 00e12e10
pub fn remove_triangle_pair(
    e: &mut Engine,
    this: Ptr,
    a: u32,
    a_edge: u32,
    b: u32,
    b_edge: u32,
) -> bool {
    let t = this.addr();
    let (mut a_edge, mut b_edge) = (a_edge, b_edge);
    for _ in 0..3 {
        join_across_and_clear(e, a, a_edge, b, b_edge);
        a_edge = (9i32 >> (a_edge.wrapping_mul(2) & 31)) as u32 & 3;
        b_edge = (0x12i32 >> (b_edge.wrapping_mul(2) & 31)) as u32 & 3;
    }
    let pool = t + MESH_TRIANGLE_POOL;
    unlink_from_pool(e, pool, a);
    typed_call!(crate::havok::FAMILY, 0x00e2_2f90, crate::havok::mesh_pools::release_pool_element(e, Ptr::new(pool), a); inline);
    unlink_from_pool(e, pool, b);
    typed_call!(crate::havok::FAMILY, 0x00e2_2f90, crate::havok::mesh_pools::release_pool_element(e, Ptr::new(pool), b); inline);
    true
}

// Typed from 00e13750
pub fn mesh_rebuild_convex_hull(e: &mut Engine, this: Ptr) -> bool {
    let t = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e1_14c0,
        crate::havok::methods::hkgpmesh_destruct(e, crate::word_as(this))
    );
    if e.mem.i32(t + MESH_VERTEX_COUNT) <= 3 {
        return true;
    }
    e.with_stack(0x20, |e, frame| {
        let array = frame;
        let config = frame.byte_add(0xc);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_4d40,
            crate::havok::components::hkgp_convex_hull_build_config_build_config(
                e,
                crate::word_as(config)
            )
        );
        e.mem.set_u8(config.addr() + 9, 0);
        e.mem.set_u8(config.addr() + 0xa, 1);
        let allocator = memory_allocator(e);
        let hull = e.vcall(allocator, 4, &args![0x14u32]).u32();
        e.mem.set_u16(hull + 4, 0x14);
        let hull = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_6ca0,
            crate::havok::operations::hkgp_convex_hull_construct(e, crate::word_as(hull))
        )
        .addr();
        e.mem.set_u32(t + MESH_CONVEX_HULL, hull);
        e.mem.set_u32(array.addr(), 0);
        e.mem.set_u32(array.addr() + 4, 0);
        e.mem.set_u32(array.addr() + 8, 0x8000_0000);
        {
            let parameters = args![this, array];
            e.inline_helper().call(0x00e1_2640, &parameters).i32()
        };
        let size = e.mem.u32(array.addr() + 4);
        let data = e.mem.u32(array.addr());
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_71c0,
            crate::havok::data_containers::hkgp_convex_hull_build(
                e,
                crate::word_as(hull),
                crate::word_as(data),
                crate::word_as(size),
                crate::word_as(config)
            )
        );
        let dimensions = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_4e10,
            crate::havok::methods::hkgp_convex_hull_get_dimensions(e, crate::word_as(hull))
        ))
        .u32();
        let built = dimensions == 3;
        if !built {
            let hull = e.mem.u32(t + MESH_CONVEX_HULL);
            if hull != 0 {
                e.vcall(hull, 0, &args![1u32]);
            }
            e.mem.set_u32(t + MESH_CONVEX_HULL, 0);
        }
        let allocator = memory_allocator(e);
        let capacity = e.mem.u32(array.addr() + 8);
        e.mem.set_u32(array.addr() + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array.addr());
            let bytes = (capacity & 0x3fff_ffff) << 4;
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
        built
    })
}

// Typed from 00e13870
pub fn corner_determinant(e: &mut Engine, triangle: Ptr, index: u32) -> f32 {
    let t = triangle.addr();
    let link = e.mem.u32(t + TRIANGLE_LINK_0 + 4 * index);
    let neighbour_index = link & 3;
    let neighbour = link & 0xffff_fffc;
    if neighbour == 0 {
        return 0.0;
    }
    let own = e.mem.u32(t + 8 + 4 * index);
    let p = load_vec(e, own + VERTEX_POSITION);
    let other = e.mem.u32(neighbour + 8 + 4 * neighbour_index);
    let q = load_vec(e, other + VERTEX_POSITION);
    let previous = (0x12i32 >> ((2 * index) & 31)) as u32 & 3;
    let neighbour_previous = (0x12i32 >> ((2 * neighbour_index) & 31)) as u32 & 3;
    let own_previous = e.mem.u32(t + 8 + 4 * previous);
    let r = load_vec(e, own_previous + VERTEX_POSITION);
    let far = e.mem.u32(neighbour + 8 + 4 * neighbour_previous);
    let s = load_vec(e, far + VERTEX_POSITION);
    e.with_stack(0x40, |e, frame| {
        let columns = frame.addr();
        store_vec(e, columns, sub_ps(q, p));
        store_vec(e, columns + 0x10, sub_ps(r, p));
        store_vec(e, columns + 0x20, sub_ps(s, p));
        let at = e
            .call(GET_DETERMINANT, &args![columns, columns + 0x30])
            .u32();
        x87_quiet(e.mem.f32(at))
    })
}

// Typed from 00e13f10
pub fn remove_triangle(e: &mut Engine, this: Ptr, triangle: u32) {
    for slot in 0..3u32 {
        let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * slot);
        if link & 0xffff_fffc != 0 {
            let neighbour = link & 0xffff_fffc;
            let neighbour_slot = link & 3;
            e.mem
                .set_u32(neighbour + TRIANGLE_LINK_0 + 4 * neighbour_slot, 0);
        }
        e.mem.set_u32(triangle + TRIANGLE_LINK_0 + 4 * slot, 0);
    }
    let next = e.mem.u32(triangle + ELEMENT_NEXT);
    let previous = e.mem.u32(triangle + ELEMENT_PREVIOUS);
    let pool = this.addr() + MESH_TRIANGLE_POOL;
    if next != 0 {
        e.mem.set_u32(next + ELEMENT_PREVIOUS, previous);
    }
    if previous != 0 {
        e.mem.set_u32(previous + ELEMENT_NEXT, next);
        let count = e.mem.u32(pool + POOL_COUNT);
        e.mem.set_u32(pool + POOL_COUNT, count.wrapping_sub(1));
    } else {
        let count = e.mem.u32(pool + POOL_COUNT);
        e.mem.set_u32(pool + POOL_COUNT, count.wrapping_sub(1));
        e.mem.set_u32(pool + POOL_HEAD, next);
    }
    typed_call!(crate::havok::FAMILY, 0x00e2_2f90, crate::havok::mesh_pools::release_pool_element(e, Ptr::new(pool), triangle); inline);
}

// Typed from 00e13fa0
pub fn mesh_normalize(
    e: &mut Engine,
    this: Ptr,
    centre_out: Ptr,
    extent_out: Ptr,
    size: f32,
) -> f32 {
    let t = this.addr();
    let zero = e.mem.f32(0x0101_1d78);
    store_vec(e, centre_out.addr(), [zero; 4]);
    let one = e.mem.f32(0x0101_2068);
    store_vec(e, extent_out.addr(), [one; 4]);
    if e.mem.u32(t + MESH_VERTEX_COUNT) == 0 {
        return x87_quiet(e.mem.f32(extent_out.addr()));
    }
    let had_hull = e.mem.u32(t + MESH_CONVEX_HULL) != 0;
    let head = e.mem.u32(t + MESH_VERTEX_HEAD);
    let first = load_vec(e, head + VERTEX_POSITION);
    let mut minimum = first;
    let mut maximum = first;
    let mut vertex = head;
    while vertex != 0 {
        let position = load_vec(e, vertex + VERTEX_POSITION);
        vertex = e.mem.u32(vertex + ELEMENT_NEXT);
        minimum = min_ps(minimum, position);
        maximum = max_ps(maximum, position);
    }
    let sum = add_ps(maximum, minimum);
    store_vec(e, centre_out.addr(), sum);
    let half = e.mem.f32(0x0102_295c);
    store_vec(e, centre_out.addr(), mul_ps([half; 4], sum));
    store_vec(e, extent_out.addr(), sub_ps(maximum, minimum));

    let mut biggest = x87_quiet(e.mem.f32(extent_out.addr()));
    for lane in 1..3u32 {
        let later = x87_quiet(e.mem.f32(extent_out.addr() + 4 * lane));
        let condition = fcom_ah(f64::from(later), f64::from(biggest));
        if !parity_even(condition & 0x05) {
        } else {
            biggest = later;
        }
    }
    for lane in 0..3u32 {
        e.mem.set_f32(extent_out.addr() + 4 * lane, biggest);
    }
    {
        let parameters = args![this, centre_out];
        e.inline_helper().call(0x00e1_1ca0, &parameters);
    };
    let inverse = f32::from_bits(x87_store32(x87_div(1.0, f64::from(x87_quiet(size)))));
    let extent = load_vec(e, extent_out.addr());
    let scaled = mul_ps([inverse; 4], extent);
    store_vec(e, extent_out.addr(), scaled);
    let fourth = e.mem.f32(0x010c_7170 + 12);
    let divisor: Vec4 = [scaled[0], scaled[1], scaled[2], fourth];
    let estimate: Vec4 = std::array::from_fn(|lane| rcp_estimate(divisor[lane]));
    let refined: Vec4 = std::array::from_fn(|lane| {
        let product = (estimate[lane] * divisor[lane]) * estimate[lane];
        (estimate[lane] + estimate[lane]) - product
    });
    store_vec(e, extent_out.addr(), refined);
    {
        let parameters = args![this, extent_out];
        e.inline_helper().call(0x00e1_1b00, &parameters);
    };
    {
        let parameters = args![this];
        e.inline_helper().call(0x00e1_1a60, &parameters);
    };
    store_vec(e, extent_out.addr(), scaled);
    let minus_one = e.mem.f32(0x0101_2054);
    let centre = load_vec(e, centre_out.addr());
    store_vec(e, centre_out.addr(), mul_ps([minus_one; 4], centre));
    if had_hull {
        typed_call!(crate::havok::FAMILY, 0x00e1_3750, crate::havok::mesh_pools::mesh_rebuild_convex_hull(e, this); inline);
    }
    x87_quiet(e.mem.f32(extent_out.addr()))
}

// Typed from 00e14160
pub fn sum_projected_distances(e: &mut Engine, this: Ptr, direction: Ptr, limit: f32) -> f32 {
    let t = this.addr();
    let mut sum_bits = 0u32;
    let limit = f64::from(x87_quiet(limit));
    let scale = e.mem.f32(PROJECTION_SCALE);
    let mut vertex = e.mem.u32(t + MESH_VERTEX_HEAD);
    while vertex != 0 {
        let dir = load_vec(e, direction.addr());
        let position = load_vec(e, vertex + VERTEX_POSITION);
        let point = projected_point(dir, position, scale);
        add_located_distance(e, this, point, &mut sum_bits);
        let condition = fcom_ah(limit, x87_load32(sum_bits));
        if !parity_even(condition & 0x41) {
            break;
        }
        vertex = e.mem.u32(vertex + ELEMENT_NEXT);
    }
    let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
    while triangle != 0 {
        let v0 = e.mem.u32(triangle + TRIANGLE_VERTEX_0);
        let v1 = e.mem.u32(triangle + TRIANGLE_VERTEX_1);
        let v2 = e.mem.u32(triangle + TRIANGLE_VERTEX_2);
        let p0 = load_vec(e, v0 + VERTEX_POSITION);
        let p1 = load_vec(e, v1 + VERTEX_POSITION);
        let third = e.mem.f32(THIRD);
        let p2 = load_vec(e, v2 + VERTEX_POSITION);
        let centroid = mul_ps(add_ps(add_ps(p1, p0), p2), [third; 4]);
        let dir = load_vec(e, direction.addr());
        let scale = e.mem.f32(PROJECTION_SCALE);
        let point = projected_point(dir, centroid, scale);
        add_located_distance(e, this, point, &mut sum_bits);
        let condition = fcom_ah(limit, x87_load32(sum_bits));
        if !parity_even(condition & 0x41) {
            break;
        }
        triangle = e.mem.u32(triangle + ELEMENT_NEXT);
    }
    x87_quiet(f32::from_bits(sum_bits))
}

// Typed from 00e142d0
pub fn fit_plane(e: &mut Engine, this: Ptr, out: Ptr) -> f32 {
    let hull = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e1_14a0,
        crate::havok::fields::hkgpmesh_read_u32_at_e4(e, crate::word_as(this))
    );
    let direction_at = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d7_5600,
        crate::havok::convex_hulls::mass_block_at_150(e, crate::word_as(hull))
    );
    let quarter = e.mem.f64(0x0102_90b0);
    let half_factor = e.mem.f64(0x0101_1588);
    e.with_stack(0x40, |e, frame| {
        let direction = frame.addr();
        let point = frame.addr() + 0x10;
        let normal = frame.addr() + 0x20;
        for word in 0..4u32 {
            let value = e.mem.u32(direction_at + 4 * word);
            e.mem.set_u32(direction + 4 * word, value);
        }

        let mut u0 = 0u32;
        let mut v0 = 0u32;
        let mut square = 0x3f80_0000u32;
        let mut best = 0u32;
        for _ in 0..7 {
            let size = x87_sub(x87_load32(square), x87_m32(u0));
            let size_quarter = x87_store32(x87_mul(size, quarter));
            let half = x87_store32(x87_mul(x87_load32(size_quarter), half_factor));
            let size = x87_store32(size);
            best = x87_quiet_bits(e.mem.u32(0x0104_da48));
            let mut best_x = 0i32;
            let mut best_y = 0i32;
            for y in 0..4i32 {
                let v = x87_store32(x87_add(
                    x87_add(
                        x87_mul(x87_mul(f64::from(y), quarter), x87_m32(size)),
                        x87_m32(v0),
                    ),
                    x87_m32(half),
                ));
                for x in 0..4i32 {
                    let u = x87_store32(x87_add(
                        x87_add(
                            x87_mul(x87_mul(quarter, f64::from(x)), x87_m32(size)),
                            x87_m32(u0),
                        ),
                        x87_m32(half),
                    ));
                    e.mem.set_u32(point, u);
                    e.mem.set_u32(point + 4, x87_quiet_bits(v));
                    e.mem.set_u32(point + 8, 0);
                    e.mem.set_u32(point + 0xc, 0);
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00de_9650, crate::havok::geometry_and_allocators::hkgeometryprocessing_face_selection::square_to_direction(e,crate::word_as(point),crate::word_as(normal)));
                    let along = sum_of_three(mul_ps(load_vec(e, normal), load_vec(e, direction)));
                    let offset = e.mem.f32(ZERO_LANES) - along;
                    e.mem
                        .set_u32(normal + 0xc, x87_quiet_bits(offset.to_bits()));
                    let limit = f32::from_bits(x87_quiet_bits(best));
                    let score = typed_call!(crate::havok::FAMILY, 0x00e1_4160, crate::havok::mesh_pools::sum_projected_distances(e, this, Ptr::new(normal), limit); inline);
                    let condition = fcom_ah(f64::from(limit), f64::from(x87_quiet(score)));
                    if condition & 0x41 == 0 {
                        super::ragdoll::copy_vec(e,normal,out.addr());
                        best = x87_quiet_bits(score.to_bits());
                        best_x = x;
                        best_y = y;
                    }
                }
            }
            let across = x87_mul(x87_mul(f64::from(best_x), quarter), x87_load32(size));
            u0 = x87_store32(x87_add(across, x87_load32(u0)));
            let down = x87_mul(x87_load32(size), x87_mul(f64::from(best_y), quarter));
            v0 = x87_store32(x87_add(down, x87_load32(v0)));
            square = x87_store32(x87_add(x87_load32(size_quarter), x87_m32(u0)));
        }
        x87_quiet(f32::from_bits(best))
    })
}

// Typed from 00e144d0
pub fn move_toward_mesh(
    e: &mut Engine,
    this: Ptr,
    limit: f32,
    direction: Ptr,
    point: Ptr,
    count: i32,
) -> f32 {
    let half = x87_store32(x87_mul(x87_load32(limit.to_bits()), e.mem.f64(0x0101_1588)));
    e.with_stack(0x20, |e, frame| {
        let located = frame.addr();
        let side = frame.addr() + 0x10;
        for word in 0..4u32 {
            let value = e.mem.u32(ZERO_VECTOR + 4 * word);
            e.mem.set_u32(located + 4 * word, value);
        }
        e.mem.set_u8(side, 0);
        if count <= 0 {
            return 0.0;
        }
        let negative_half = x87_quiet_bits(half) ^ 0x8000_0000;
        let mut count = count;
        let mut signed: u32;
        loop {
            let squared = {
                let parameters = args![this, point.addr(), Ptr::<()>::new(located), side];
                e.inline_helper().call(0x00e1_3660, &parameters).f32()
            };
            let root = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_6040,
                crate::crt::math::ci_sqrt(e, f64::from(squared))
            ))
            .st0;
            let distance = x87_load32(x87_store32(root));
            let low = x87_load32(negative_half);
            let clamped = if fcom_ah(low, distance) & 0x41 == 0 {
                low
            } else {
                let high = x87_load32(half);
                if !parity_even(fcom_ah(high, distance) & 0x05) {
                    high
                } else {
                    distance
                }
            };
            signed = x87_store32(clamped);
            if e.mem.u8(side) != 0 {
                signed = x87_quiet_bits(signed) ^ 0x8000_0000;
            }
            count -= 1;
            let step = x87_store32(x87_sub(x87_load32(limit.to_bits()), x87_load32(signed)));
            let step = f32::from_bits(step);
            let along = load_vec(e, direction.addr());
            let scaled = mul_ps(mul_ps([step; 4], load_vec(e, located)), along);
            let sum = sum_of_three(scaled);
            let moved = add_ps(mul_ps([sum; 4], along), load_vec(e, point.addr()));
            store_vec(e, point.addr(), moved);
            if count == 0 {
                break;
            }
        }
        x87_quiet(f32::from_bits(signed))
    })
}

// Typed from 00e14a90
pub fn mesh_remove_orphan_vertices(e: &mut Engine, this: Ptr) -> u32 {
    let t = this.addr();
    let mut removed = 0u32;
    let mut vertex = e.mem.u32(t + MESH_VERTEX_HEAD);
    while vertex != 0 {
        e.mem.set_f32(vertex + 0x30, 0.0);
        vertex = e.mem.u32(vertex + ELEMENT_NEXT);
    }
    let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
    while triangle != 0 {
        for slot in 0..3u32 {
            let corner = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * slot);
            e.mem.set_f32(corner + 0x30, 1.0);
        }
        triangle = e.mem.u32(triangle + ELEMENT_NEXT);
    }
    let mut vertex = e.mem.u32(t + MESH_VERTEX_HEAD);
    if vertex == 0 {
        return removed;
    }
    while vertex != 0 {
        let current = vertex;
        vertex = e.mem.u32(vertex + ELEMENT_NEXT);

        let value = x87_m32(e.mem.u32(current + 0x30));
        let condition = fcom_ah(0.0, value);
        if !parity_even(condition & 0x44) {
            let next = e.mem.u32(current + ELEMENT_NEXT);
            let previous = e.mem.u32(current + ELEMENT_PREVIOUS);
            let pool = t + MESH_VERTEX_POOL;
            if next != 0 {
                e.mem.set_u32(next + ELEMENT_PREVIOUS, previous);
            }
            if previous != 0 {
                e.mem.set_u32(previous + ELEMENT_NEXT, next);
            } else {
                e.mem.set_u32(pool + POOL_HEAD, next);
            }
            let count = e.mem.u32(pool + POOL_COUNT);
            e.mem.set_u32(pool + POOL_COUNT, count.wrapping_sub(1));
            typed_call!(crate::havok::FAMILY, 0x00e2_2f90, crate::havok::mesh_pools::release_pool_element(e, Ptr::new(pool), current); inline);
            removed += 1;
        }
    }
    if removed != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e1_14c0,
            crate::havok::methods::hkgpmesh_destruct(e, crate::word_as(this))
        );
    }
    removed
}

// Typed from 00e150e0
pub fn flip_part_triangles(e: &mut Engine, this: Ptr, part: u32) {
    let t = this.addr();
    e.with_stack(0x10, |e, frame| {
        let array = frame.addr();
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            if e.mem.u32(triangle + TRIANGLE_INDEX) == part {
                let factor = e.mem.f32(0x0101_2054);
                let plane = load_vec(e, triangle + TRIANGLE_PLANE);
                store_vec(e, triangle + TRIANGLE_PLANE, mul_ps([factor; 4], plane));
                for edge in 0..3u32 {
                    array_push_pair(e, array, triangle, edge);
                }
                let second = e.mem.u32(triangle + TRIANGLE_VERTEX_1);
                let first = e.mem.u32(triangle + TRIANGLE_VERTEX_0);
                e.mem.set_u32(triangle + TRIANGLE_VERTEX_0, second);
                e.mem.set_u32(triangle + TRIANGLE_VERTEX_1, first);
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        let mut index = 0;
        while index < e.mem.i32(array + 4) {
            let data = e.mem.u32(array);
            let owner = e.mem.u32(data + 8 * index as u32);
            let edge = e.mem.u32(data + 8 * index as u32 + 4);
            let link = e.mem.u32(owner + TRIANGLE_LINK_0 + 4 * edge);
            if link & 0xffff_fffc != 0 {
                let neighbour = link & 0xffff_fffc;
                let slot = link & 3;
                e.mem.set_u32(neighbour + TRIANGLE_LINK_0 + 4 * slot, 0);
            }
            e.mem.set_u32(owner + TRIANGLE_LINK_0 + 4 * edge, 0);
            index += 1;
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e1_24d0,
            crate::havok::mesh_pools::join_free_edges(
                e,
                crate::word_as(this),
                crate::word_as(array)
            )
        );
        e.mem.set_u8(t + MESH_DIRTY_FLAG, 0);
        let allocator = memory_allocator(e);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array);
            let bytes = (capacity & 0x3fff_ffff) << 3;
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
    });
}

// Typed from 00e15220
pub fn mesh_enumerate_triangle_overlaps(
    e: &mut Engine,
    this: Ptr,
    a: Ptr,
    b: Ptr,
    c: Ptr,
    out: Ptr,
) {
    let t = this.addr();
    e.with_stack(0xc0, |e, frame| {
        let query = frame.addr();
        let candidate = frame.addr() + 0x30;
        let aabb = frame.addr() + 0x60;
        let collector = frame.addr() + 0x80;
        super::ragdoll::copy_vec(e, a.addr(), query);
        super::ragdoll::copy_vec(e, b.addr(), query + 0x10);
        super::ragdoll::copy_vec(e, c.addr(), query + 0x20);
        e.mem.set_u32(collector, 0x010e_af00);
        e.mem.set_u32(collector + 4, 0);
        e.mem.set_u32(collector + 8, 0);
        e.mem.set_u32(collector + 0xc, 0x8000_0000);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_eb70,
            crate::havok::animation_and_bounds::hkaabbutil_sweep::hk_aabb_util_calc_aabb_ov2(
                e,
                crate::word_as(query),
                crate::word_as(3u32),
                crate::word_as(aabb)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d1_d570,
            crate::havok::operations::hk_aabb_tree_query_utils_query_aabb_uint(
                e,
                crate::word_as(t + 0x40),
                crate::word_as(aabb),
                crate::word_as(collector)
            )
        );
        let mut index = 0;
        while index < e.mem.i32(collector + 8) {
            let data = e.mem.u32(collector + 4);
            let leaf = e.mem.u32(data + 4 * index as u32);
            for slot in 0..3u32 {
                let vertex = e.mem.u32(leaf + 8 + 4 * slot);
                super::ragdoll::copy_vec(e, vertex + VERTEX_POSITION, candidate + 0x10 * slot);
            }
            let hit = engine_core::typed_call!(crate::havok::FAMILY, 0x00de_ab10, crate::havok::geometry_and_allocators::hkgeometryprocessing_triangle::hk_geometry_processing_check_triangles_intersection(e,crate::word_as(query),crate::word_as(candidate)); registers query, candidate).u32();
            if hit != 0 {
                let leaf = e.mem.u32(e.mem.u32(collector + 4) + 4 * index as u32);
                array_push_word(e, out.addr(), leaf);
            }
            index += 1;
        }
        let allocator = memory_allocator(e);
        let capacity = e.mem.u32(collector + 0xc);
        e.mem.set_u32(collector + 8, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(collector + 4);
            let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
    });
}

// Typed from 00e153f0
pub fn get_loop_surface_area(e: &mut Engine, edges: Ptr) -> f32 {
    let a = edges.addr();
    let count = e.mem.i32(a + 4);
    if count == 0 {
        return 0.0;
    }
    e.with_stack(0x40, |e, frame| {
        let array = frame.addr();
        let aabb = frame.addr() + 0x20;
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        let wanted = count.wrapping_mul(2);
        let allocator = memory_allocator(e);
        let mut capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
        if capacity < wanted {
            capacity = capacity.wrapping_add(capacity);
            if wanted >= capacity {
                capacity = wanted;
            }
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    crate::word_as(allocator),
                    crate::word_as(array),
                    crate::word_as(capacity),
                    crate::word_as(0x10u32)
                )
            );
        }
        for index in 0..e.mem.i32(a + 4) {
            let data = e.mem.u32(a);
            let triangle = e.mem.u32(data + 8 * index as u32);
            let edge = e.mem.u32(data + 8 * index as u32 + 4);
            let start = e.mem.u32(triangle + 8 + 4 * edge) + VERTEX_POSITION;
            array_push_vec(e, array, start);
            let next = (9i32 >> ((2 * edge) & 31)) as u32 & 3;
            let end = e.mem.u32(triangle + 8 + 4 * next) + VERTEX_POSITION;
            array_push_vec(e, array, end);
        }
        let positions = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_eb70,
            crate::havok::animation_and_bounds::hkaabbutil_sweep::hk_aabb_util_calc_aabb_ov2(
                e,
                crate::word_as(positions),
                crate::word_as(size),
                crate::word_as(aabb)
            )
        );
        let minimum = load_vec(e, aabb);
        let maximum = load_vec(e, aabb + 0x10);
        let extent = sub_ps(maximum, minimum);
        let result = sum_of_three(extent);
        let allocator = memory_allocator(e);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array);
            let bytes = (capacity & 0x3fff_ffff) << 4;
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
        x87_quiet(result)
    })
}

// Typed from 00e155b0
pub fn validate_edges(e: &mut Engine, records: Ptr, count: i32) -> u32 {
    e.with_stack(0x10, |e, stack| {
        let array = stack.addr();
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let saved = e.mem.u32(router);
        e.mem.set_u32(router, saved.wrapping_add(0x100));
        e.mem.set_u32(array, saved);
        e.mem.set_u32(array + 8, 0x8000_0040);
        if count > 0 {
            let mut cursor = records.addr();
            let mut remaining = count;
            loop {
                let record = e.mem.u32(cursor);
                let mut triangle = e.mem.u32(record + 4);
                let mut edge = e.mem.u32(record + 8);
                match e.mem.u32(record) {
                    1 => array_push_word(e, array, triangle),
                    2 => {
                        array_push_word(e, array, triangle);
                        let across = e
                            .mem
                            .u32(triangle.wrapping_add(edge.wrapping_mul(4)) + TRIANGLE_LINK_0)
                            & 0xffff_fffc;
                        if across != 0 {
                            array_push_word(e, array, across);
                        }
                    }
                    3 => loop {
                        array_push_word(e, array, triangle);
                        let previous = (0x12i32 >> (edge.wrapping_mul(2) & 31)) as u32 & 3;
                        let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * previous);
                        edge = link & 3;
                        triangle = link & 0xffff_fffc;
                        if triangle == 0 {
                            break;
                        }
                        let record = e.mem.u32(cursor);
                        let start = e.mem.u32(record + 8).wrapping_add(e.mem.u32(record + 4));
                        if edge.wrapping_add(triangle) == start {
                            break;
                        }
                    },
                    _ => {}
                }
                cursor += 4;
                remaining -= 1;
                if remaining == 0 {
                    break;
                }
            }
        }
        let mut index = 0u32;
        if count > 0 {
            while (index as i32) < count {
                let record = e.mem.u32(records.addr() + 4 * index);
                let triangle = e.mem.u32(record + 4);
                let size = e.mem.i32(array + 4);
                let data = e.mem.u32(array);
                let mut found = None;
                let mut position = 0i32;
                while position < size {
                    if e.mem.u32(data + 4 * position as u32) == triangle {
                        found = Some(position);
                        break;
                    }
                    position += 1;
                }
                match found {
                    Some(position) if position != -1 => index += 1,
                    _ => {
                        release_router_scratch_array(e, array, saved);
                        return 0;
                    }
                }
            }
        }
        release_router_scratch_array(e, array, saved);
        1
    })
}

// Typed from 00e15ab0
pub fn collapse_edge(e: &mut Engine, this: Ptr, triangle: u32, edge: u32, recompute: u8) {
    let t = this.addr();
    let target_slot = (9i32 >> (edge.wrapping_mul(2) & 31)) as u32 & 3;
    let target = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * target_slot);
    let mut current = triangle;
    let mut current_edge = edge;
    loop {
        e.mem
            .set_u32(current + TRIANGLE_VERTEX_0 + 4 * current_edge, target);
        if recompute != 0 {
            {
                let parameters = args![this, Ptr::<()>::new(current)];
                e.inline_helper().call(0x00e1_1910, &parameters).bool()
            };
        }
        let previous = (0x12i32 >> (current_edge.wrapping_mul(2) & 31)) as u32 & 3;
        let link = e.mem.u32(current + TRIANGLE_LINK_0 + 4 * previous);
        current_edge = link & 3;
        current = link & 0xffff_fffc;
        if current == 0 {
            let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * edge);
            let mut slot = (9i32 >> ((link & 3).wrapping_mul(2) & 31)) as u32 & 3;
            let mut other = link & 0xffff_fffc;
            while other != 0 {
                e.mem.set_u32(other + TRIANGLE_VERTEX_0 + 4 * slot, target);
                if recompute != 0 {
                    {
                        let parameters = args![this, Ptr::<()>::new(other)];
                        e.inline_helper().call(0x00e1_1910, &parameters).bool()
                    };
                }
                let link = e.mem.u32(other + TRIANGLE_LINK_0 + 4 * slot);
                slot = (9i32 >> ((link & 3).wrapping_mul(2) & 31)) as u32 & 3;
                other = link & 0xffff_fffc;
            }
            break;
        }
        if current_edge.wrapping_add(current) == edge.wrapping_add(triangle) {
            break;
        }
    }
    let pool = t + MESH_TRIANGLE_POOL;
    let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * edge);
    let across_edge = link & 3;
    let across = link & 0xffff_fffc;
    if across != 0 {
        let next = (9i32 >> (across_edge.wrapping_mul(2) & 31)) as u32 & 3;
        let previous = (0x12i32 >> (across_edge.wrapping_mul(2) & 31)) as u32 & 3;
        let (first, second) = neighbour_pairs(e, across, next, previous);
        if first.0 != 0 {
            join_edges(e, first, second);
            link_to_static_pair(e, across, next);
            link_to_static_pair(e, across, previous);
        }
        let back = e.mem.u32(across + TRIANGLE_LINK_0 + 4 * across_edge);
        if back & 0xffff_fffc != 0 {
            e.mem
                .set_u32((back & 0xffff_fffc) + TRIANGLE_LINK_0 + 4 * (back & 3), 0);
        }
        e.mem.set_u32(across + TRIANGLE_LINK_0 + 4 * across_edge, 0);
        unlink_from_pool(e, pool, across);
        typed_call!(crate::havok::FAMILY, 0x00e2_2f90, crate::havok::mesh_pools::release_pool_element(e, Ptr::new(pool), across); inline);
    }
    let next = (9i32 >> (edge.wrapping_mul(2) & 31)) as u32 & 3;
    let previous = (0x12i32 >> (edge.wrapping_mul(2) & 31)) as u32 & 3;
    let (first, second) = neighbour_pairs(e, triangle, next, previous);
    if first.0 != 0 {
        join_edges(e, first, second);
        link_to_static_pair(e, triangle, next);
        link_to_static_pair(e, triangle, previous);
    }
    unlink_from_pool(e, pool, triangle);
    typed_call!(crate::havok::FAMILY, 0x00e2_2f90, crate::havok::mesh_pools::release_pool_element(e, Ptr::new(pool), triangle); inline);
}

// Typed from 00e15e50
pub fn mesh_rebuild_triangles_tree(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d9_be30,
        crate::havok::operations::hk_aabb_tree_aabb_uint_clear(e, crate::word_as(t + 0x40))
    );
    e.with_stack(0x70, |e, frame| {
        let s = frame.addr();
        let boxes = s + 0x2c;
        let triangles = s + 0x20;
        let remap = s + 0x38;
        let pointers = s + 0x44;
        let bounds = s + 0x50;
        let flag = s + 0x13;
        let mut count = 0u32;
        e.mem.set_u32(boxes, 0);
        e.mem.set_u32(boxes + 4, 0);
        e.mem.set_u32(boxes + 8, 0x8000_0000);
        e.mem.set_u32(triangles, 0);
        e.mem.set_u32(triangles + 4, 0);
        e.mem.set_u32(triangles + 8, 0x8000_0000);
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            let positions = [
                e.mem.u32(triangle + TRIANGLE_VERTEX_0) + VERTEX_POSITION,
                e.mem.u32(triangle + TRIANGLE_VERTEX_1) + VERTEX_POSITION,
                e.mem.u32(triangle + TRIANGLE_VERTEX_2) + VERTEX_POSITION,
            ];
            let tolerance = x87_quiet_bits(e.mem.u32(NORMALIZED_TOLERANCE));
            for (slot, position) in (0u32..).zip(positions) {
                e.mem.set_u32(pointers + 4 * slot, position);
            }
            if is_normalized_3(e, triangle + TRIANGLE_PLANE, flag, tolerance) {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_ebf0, crate::havok::animation_and_bounds::hkaabbutil_sweep::bounds_of_pointed_to_vectors_for_no_vectors(e,crate::word_as(pointers),crate::word_as(3u32),crate::word_as(bounds)));
                let minimum = load_vec(e, bounds);
                let maximum = load_vec(e, bounds + 0x10);
                let extent = sub_ps(minimum, maximum);
                let length = sum_of_three(mul_ps(extent, extent)).sqrt();
                let half = x87_store32(x87_mul(
                    x87_load32(length.to_bits()),
                    e.mem.f64(0x0101_1588),
                ));
                let margin = f32::from_bits(x87_store32(x87_mul(
                    x87_load32(half),
                    e.mem.f64(0x0101_6408),
                )));
                e.mem.set_u32(triangle + 0x40, count);
                count = count.wrapping_add(1);
                store_vec(e, bounds + 0x10, add_ps(maximum, [margin; 4]));
                store_vec(e, bounds, sub_ps(minimum, [margin; 4]));
                let slot = array_next_box_slot(e, boxes);
                if slot != 0 {
                    for word in 0..8u32 {
                        let value = e.mem.u32(bounds + 4 * word);
                        e.mem.set_u32(slot + 4 * word, value);
                    }
                }
                array_push_word(e, triangles, triangle);
            } else {
                e.mem.set_u32(triangle + 0x40, 0x7fff_ffff);
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        e.mem.set_u32(remap + 8, 0x8000_0000);
        let aabbs = e.mem.u32(boxes);
        let box_count = e.mem.u32(boxes + 4);
        let words = e.mem.u32(triangles);
        e.mem.set_u32(remap, 0);
        e.mem.set_u32(remap + 4, 0);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_d650, crate::havok::aabb_tree_ops::hkaabbtree_tree::hk_aabb_tree_aabb_uint_build(e,crate::word_as(t + 0x40),crate::word_as(aabbs),crate::word_as(words),crate::word_as(box_count),crate::word_as(remap)));
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            let number = e.mem.u32(triangle + 0x40);
            if number != 0x7fff_ffff {
                let table = e.mem.u32(remap);
                let mapped = e.mem.u32(table + 4 * number);
                e.mem.set_u32(triangle + 0x40, mapped);
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        let allocator = memory_allocator(e);
        e.mem.set_u32(remap + 4, 0);
        array_free_storage(e, allocator, remap, 4);
        e.mem.set_u32(remap, 0);
        e.mem.set_u32(remap + 8, 0x8000_0000);
        let allocator = memory_allocator(e);
        e.mem.set_u32(triangles + 4, 0);
        array_free_storage(e, allocator, triangles, 4);
        e.mem.set_u32(triangles, 0);
        e.mem.set_u32(triangles + 8, 0x8000_0000);
        let allocator = memory_allocator(e);
        e.mem.set_u32(boxes + 4, 0);
        array_free_storage(e, allocator, boxes, 32);
    });
}

// Typed from 00e16e50
pub fn center_on_surface(e: &mut Engine, this: Ptr, limit: f32, point: Ptr, count: i32) -> f32 {
    e.with_stack(0x240, |e, frame| {
        let s = frame.addr();
        let located = s + 0x20;
        let flag = s + 0x1b;
        let array = s + 0x30;
        e.mem.set_u8(flag, 0);
        e.mem.set_u32(array, s + 0x40);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0020);
        let allocator = memory_allocator(e);
        let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
        if capacity < count {
            let mut wanted = capacity.wrapping_add(capacity);
            if count >= wanted {
                wanted = count;
            }
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    crate::word_as(allocator),
                    crate::word_as(array),
                    crate::word_as(wanted),
                    crate::word_as(0x10u32)
                )
            );
        }
        let p = point.addr();
        let mut remaining = count;
        while remaining > 0 {
            let distance = located_signed_distance(e, this, p, located, flag);
            let step = x87_store32(x87_mul(
                x87_sub(x87_load32(limit.to_bits()), x87_m32(distance)),
                e.mem.f64(0x0101_1588),
            ));
            let moved = add_ps(
                mul_ps([f32::from_bits(step); 4], load_vec(e, located)),
                load_vec(e, p),
            );
            let slot = (e.mem.u32(array + 4) << 4).wrapping_add(e.mem.u32(array));
            store_vec(e, p, moved);
            store_vec(e, slot, moved);
            let size = e.mem.u32(array + 4);
            e.mem.set_u32(array + 4, size.wrapping_add(1));
            remaining -= 1;
        }
        let size = e.mem.i32(array + 4);
        super::ragdoll::copy_vec(e, ZERO_VECTOR, p);
        let mut entry = e.mem.u32(array);
        let mut left = size;
        while left > 0 {
            let sum = add_ps(load_vec(e, p), load_vec(e, entry));
            store_vec(e, p, sum);
            entry = entry.wrapping_add(0x10);
            left -= 1;
        }
        let inverse = x87_store32(x87_div(1.0, f64::from(size)));
        let mean = mul_ps([f32::from_bits(inverse); 4], load_vec(e, p));
        store_vec(e, p, mean);
        let distance = located_signed_distance(e, this, p, located, flag);
        let allocator = memory_allocator(e);
        e.mem.set_u32(array + 4, 0);
        array_free_storage(e, allocator, array, 16);
        x87_quiet(f32::from_bits(distance))
    })
}

// Typed from 00e191a0
pub fn split_edge_at_position(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    triangle: u32,
    edge: u32,
    position: Ptr,
    flag: u32,
) -> Ptr {
    let vertex = new_vertex_with_position(e, this, position);
    typed_call!(
        crate::havok::FAMILY,
        0x00e1_8ed0,
        crate::havok::mesh_geometry::mesh_split_edge(
            e,
            this,
            out,
            triangle,
            edge,
            vertex,
            crate::word_as(flag)
        ); words this, out, triangle, edge, vertex, flag
    );
    out
}

// Typed from 00e19200
pub fn split_triangle_at_vertex(
    e: &mut Engine,
    this: Ptr,
    triangle: u32,
    position: Ptr,
    _unused_3: u32,
) -> u32 {
    let vertex = new_vertex_with_position(e, this, position);
    let pool = Ptr::new(this.addr() + MESH_TRIANGLE_POOL);
    let first_copy = typed_call!(crate::havok::FAMILY, 0x00e2_41a0, crate::havok::mesh_pools::add_triangle_copy(e, pool, Ptr::new(triangle)); inline);
    let second_copy = typed_call!(crate::havok::FAMILY, 0x00e2_41a0, crate::havok::mesh_pools::add_triangle_copy(e, pool, Ptr::new(triangle)); inline);
    e.mem.set_u32(triangle + TRIANGLE_VERTEX_0, vertex);
    e.mem.set_u32(first_copy + TRIANGLE_VERTEX_1, vertex);
    e.mem.set_u32(second_copy + TRIANGLE_VERTEX_2, vertex);
    let link = e.mem.u32(triangle + 0x1c);
    let slot = link & 3;
    let neighbour = link & 0xffff_fffc;
    e.mem
        .set_u32(first_copy + 0x1c, neighbour.wrapping_add(slot));
    if neighbour != 0 {
        e.mem
            .set_u32(neighbour + 0x14 + 4 * slot, first_copy.wrapping_add(2));
    }
    let link = e.mem.u32(triangle + 0x14);
    let slot = link & 3;
    let neighbour = link & 0xffff_fffc;
    e.mem
        .set_u32(second_copy + 0x14, slot.wrapping_add(neighbour));
    if neighbour != 0 {
        e.mem.set_u32(neighbour + 0x14 + 4 * slot, second_copy);
    }
    e.mem.set_u32(triangle + 0x14, second_copy.wrapping_add(1));
    e.mem.set_u32(second_copy + 0x18, triangle);
    e.mem
        .set_u32(first_copy + 0x14, second_copy.wrapping_add(2));
    e.mem.set_u32(second_copy + 0x1c, first_copy);
    e.mem.set_u32(first_copy + 0x18, triangle.wrapping_add(2));
    e.mem.set_u32(triangle + 0x1c, first_copy.wrapping_add(1));
    second_copy
}

// Typed from 00e192c0
pub fn mesh_append(e: &mut Engine, this: Ptr, other: Ptr) {
    let t = this.addr();
    let o = other.addr();
    e.with_stack(0x20, |e, frame| {
        let vertex_map = frame.addr();
        let link_map = frame.addr() + 0x10;
        local_hk_map(e, vertex_map);
        local_hk_map(e, link_map);
        let mut vertex = e.mem.u32(o + MESH_VERTEX_HEAD);
        while vertex != 0 {
            let pool = t + MESH_VERTEX_POOL;
            let element = pool_take_element(e, pool, 0xa08, |e| typed_call!(crate::havok::FAMILY, 0x00e2_3530, crate::havok::mesh_pools::allocate_vertex_block(e, Ptr::new(pool)); inline));
            for word in 0..14u32 {
                let value = e.mem.u32(vertex + 0x10 + 4 * word);
                e.mem.set_u32(element + 0x10 + 4 * word, value);
            }
            pool_link_front(e, pool, element);
            let allocator = memory_allocator(e);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1870, crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(e,crate::word_as(vertex_map),crate::word_as(allocator),crate::word_as(vertex),crate::word_as(element)));
            vertex = e.mem.u32(vertex + ELEMENT_NEXT);
        }
        let mut source = e.mem.u32(o + MESH_TRIANGLE_HEAD);
        while source != 0 {
            let pool = t + MESH_TRIANGLE_POOL;
            let element = pool_take_element(e, pool, 0xa08, |e| typed_call!(crate::havok::FAMILY, 0x00e2_3530, crate::havok::mesh_pools::allocate_vertex_block(e, Ptr::new(pool)); inline));
            for word in 0..15u32 {
                let value = e.mem.u32(source + 8 + 4 * word);
                e.mem.set_u32(element + 8 + 4 * word, value);
            }
            pool_link_front(e, pool, element);
            for corner in 0..3u32 {
                let old = e.mem.u32(element + TRIANGLE_VERTEX_0 + 4 * corner);
                let new = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(vertex_map),crate::word_as(old),crate::word_as(0u32)); registers vertex_map, old, 0u32)
                    .u32();
                e.mem.set_u32(element + TRIANGLE_VERTEX_0 + 4 * corner, new);
            }
            let delta = element.wrapping_sub(source);
            let mut key = source;
            for slot in 0..3u32 {
                let link_slot = element + TRIANGLE_LINK_0 + 4 * slot;
                let link = e.mem.u32(link_slot);
                if link & 0xffff_fffc != 0 {
                    let old = (link & 3).wrapping_add(link & 0xffff_fffc);
                    let mapped = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(link_map),crate::word_as(old),crate::word_as(0u32)); registers link_map, old, 0u32)
                        .u32();
                    let mapped_edge = mapped & 3;
                    let mapped_triangle = mapped & 0xffff_fffc;
                    if mapped_triangle == 0 {
                        let allocator = memory_allocator(e);
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1870, crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(e,crate::word_as(link_map),crate::word_as(allocator),crate::word_as(key),crate::word_as(key.wrapping_add(delta))));
                    } else {
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1fb0, crate::havok::operations::hkmap_query_m_hash_mod(e, crate::word_as(link_map), crate::word_as(key)));
                        e.mem
                            .set_u32(link_slot, mapped_edge.wrapping_add(mapped_triangle));
                        e.mem.set_u32(
                            mapped_triangle + TRIANGLE_LINK_0 + 4 * mapped_edge,
                            delta.wrapping_add(key),
                        );
                    }
                }
                key = key.wrapping_add(1);
            }
            source = e.mem.u32(source + ELEMENT_NEXT);
        }
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e1_14c0, crate::havok::methods::hkgpmesh_destruct(e, crate::word_as(this)));
        finish_local_hk_map(e, link_map);
        finish_local_hk_map(e, vertex_map);
    });
}

// Typed from 00e1b750
pub fn hkgp_mesh_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    e.mem.set_u16(t + 6, 1);
    e.mem.set_u32(t + 8, 0);
    e.mem.set_u32(t + 0xc, 0);
    e.mem.set_u32(t + 0x14, 0);
    e.mem.set_u32(t + 0x18, 0);
    e.mem.set_u32(t + 0x10, 0x8000_0000);
    e.mem.set_u32(t + 0x20, 0);
    e.mem.set_u32(t + 0x24, 0);
    e.mem.set_u32(t + 0x28, 0x8000_0000);
    e.mem.set_u32(t + 0x2c, 0);
    e.mem.set_u32(t + 0x30, 0);
    e.mem.set_u32(t, 0x010e_b000);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d9_c110,
        crate::havok::aabb_tree_ops::hkaabbtree_movement::hk_aabb_tree_aabb_uint_construct(
            e,
            crate::word_as(t + 0x40)
        )
    );
    let tolerance = e.mem.u32(0x010d_51c4);
    for offset in [0xc0u32, 0xcc, 0xd8] {
        e.mem.set_u32(t + offset, 0);
        e.mem.set_u32(t + offset + 4, 0);
        e.mem.set_u32(t + offset + 8, 0x8000_0000);
    }
    e.mem
        .set_u32(t + MESH_EDGE_TOLERANCE, x87_quiet_bits(tolerance));
    let argument = e.mem.f64(0x0102_1928);
    e.mem.set_u32(t + 0x38, 0x011b_dee0);
    e.mem.set_u32(t + MESH_CONVEX_HULL, 0);
    let root = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_6040,
        crate::crt::math::ci_sqrt(e, argument)
    ))
    .st0;
    let root = x87_load32(x87_store32(root));
    let product = x87_mul(
        x87_mul(root, e.mem.f64(0x0102_90b0)),
        e.mem.f64(0x0109_cc78),
    );
    let doubled = x87_add(product, product);
    e.mem
        .set_u32(t + MESH_NORMAL_TOLERANCE, x87_store32(doubled));
    e.mem.set_u32(t + 0x10c, 0);
    {
        let parameters = args![this];
        e.inline_helper().call(0x00e1_57f0, &parameters);
    };
    this
}

// Typed from 00e1c5e0
pub fn mesh_clone(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    let allocator = memory_allocator(e);
    let block = e.vcall(allocator, 4, &args![0x110u32]).u32();
    e.mem.set_u16(block + 4, 0x110);
    let clone = typed_call!(crate::havok::FAMILY, 0x00e1_b750, crate::havok::mesh_pools::hkgp_mesh_constructor(e, Ptr::new(block)); inline).addr();
    e.with_stack(0x18, |e, frame| {
        let vertex_map = frame.addr();
        let link_map = frame.addr() + 0xc;
        local_hk_map(e, vertex_map);
        let count_word = e.mem.u32(t + 0x38);
        e.mem.set_u32(clone + 0x38, count_word);
        let mut vertex = e.mem.u32(t + MESH_VERTEX_HEAD);
        while vertex != 0 {
            let pool = clone + MESH_VERTEX_POOL;
            let element = pool_take_element(e, pool, 0xa08, |e| typed_call!(crate::havok::FAMILY, 0x00e2_3530, crate::havok::mesh_pools::allocate_vertex_block(e, Ptr::new(pool)); inline));
            for word in 0..14u32 {
                let value = e.mem.u32(vertex + 0x10 + 4 * word);
                e.mem.set_u32(element + 0x10 + 4 * word, value);
            }
            pool_link_front(e, pool, element);
            let allocator = memory_allocator(e);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1870, crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(e,crate::word_as(vertex_map),crate::word_as(allocator),crate::word_as(vertex),crate::word_as(element)));
            vertex = e.mem.u32(vertex + ELEMENT_NEXT);
        }
        local_hk_map(e, link_map);
        let mut source = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while source != 0 {
            let pool = clone + MESH_TRIANGLE_POOL;
            let element = pool_take_element(e, pool, 0xa08, |e| typed_call!(crate::havok::FAMILY, 0x00e2_3530, crate::havok::mesh_pools::allocate_vertex_block(e, Ptr::new(pool)); inline));
            for word in 0..15u32 {
                let value = e.mem.u32(source + 8 + 4 * word);
                e.mem.set_u32(element + 8 + 4 * word, value);
            }
            pool_link_front(e, pool, element);
            let delta = source.wrapping_sub(element);
            for corner in 0..3u32 {
                let old = e
                    .mem
                    .u32((element + TRIANGLE_VERTEX_0 + 4 * corner).wrapping_add(delta));
                let new = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(vertex_map),crate::word_as(old),crate::word_as(0u32)); registers vertex_map, old, 0u32)
                    .u32();
                e.mem.set_u32(element + TRIANGLE_VERTEX_0 + 4 * corner, new);
            }
            for slot in 0..3u32 {
                let link_slot = element + TRIANGLE_LINK_0 + 4 * slot;
                let link = e.mem.u32(link_slot.wrapping_add(delta));
                if link & 0xffff_fffc == 0 {
                    link_to_static_pair(e, element, slot);
                } else {
                    let old = (link & 3).wrapping_add(link & 0xffff_fffc);
                    let mapped = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(link_map),crate::word_as(old),crate::word_as(0u32)); registers link_map, old, 0u32)
                        .u32();
                    let mapped_edge = mapped & 3;
                    let mapped_triangle = mapped & 0xffff_fffc;
                    if mapped_triangle == 0 {
                        let allocator = memory_allocator(e);
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1870, crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(e,crate::word_as(link_map),crate::word_as(allocator),crate::word_as(element.wrapping_add(slot).wrapping_add(delta)),crate::word_as(element.wrapping_add(slot))));
                    } else {
                        e.mem
                            .set_u32(link_slot, mapped_edge.wrapping_add(mapped_triangle));
                        e.mem.set_u32(
                            mapped_triangle + TRIANGLE_LINK_0 + 4 * mapped_edge,
                            element.wrapping_add(slot),
                        );
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1fb0, crate::havok::operations::hkmap_query_m_hash_mod(e, crate::word_as(link_map), crate::word_as(element.wrapping_add(slot).wrapping_add(delta))));
                    }
                }
            }
            source = e.mem.u32(source + ELEMENT_NEXT);
        }
        finish_local_hk_map(e, link_map);
        finish_local_hk_map(e, vertex_map);
    });
    Ptr::new(clone)
}

// Typed from 00e1f360
pub fn cut_and_cap_parts(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    plane: Ptr,
    parts: Ptr,
    minimum_volume: f32,
    minimum_sphericity: f32,
) -> Ptr {
    let o = out.addr();
    let clone = typed_call!(crate::havok::FAMILY, 0x00e1_c5e0, crate::havok::mesh_pools::mesh_clone(e, this); inline);
    let clone_address = clone.addr();
    e.mem.set_u32(o, 10);
    e.with_stack(0x20, |e, frame| {
        let code_slot = frame.addr();
        let list = frame.addr() + 0x10;
        let code = engine_core::typed_call!(crate::havok::FAMILY, 0x00e1_de00, crate::havok::mesh_geometry::mesh_cut_and_cap(e, crate::word_as(clone), crate::word_as(Ptr::<()>::new(code_slot)), crate::word_as(plane)); inline);
        let code = e.mem.u32(code.addr());
        e.mem.set_u32(o, code);
        if code == 0 {
            e.mem.set_u32(list, 0);
            e.mem.set_u32(list + 4, 0);
            e.mem.set_u32(list + 8, 0x8000_0000);
            typed_call!(crate::havok::FAMILY, 0x00e1_2960, crate::havok::mesh_pools::mesh_flood_fill_detached_parts(e, clone); inline);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00e1_b820, crate::havok::mesh_geometry::mesh_explode_parts(e, crate::word_as(clone), crate::word_as(Ptr::<()>::new(list)), crate::word_as(1u8), crate::word_as(1u8)); inline);
            let mut index = 0i32;
            while index < e.mem.i32(list + 4) {
                let part = e
                    .mem
                    .u32(e.mem.u32(list).wrapping_add((index as u32).wrapping_mul(4)));
                let hull = engine_core::typed_call!(crate::havok::FAMILY, 0x00e1_14a0, crate::havok::fields::hkgpmesh_read_u32_at_e4(e, crate::word_as(Ptr::<()>::new(part))));
                if hull == 0 {
                    e.mem.set_u32(o, 2);
                } else {
                    let sphericity = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_5440, crate::havok::allocator_tables::hkgp_convex_hull_get_sphericity(e, crate::word_as(hull)))).st0;
                    let wanted = x87_load32(minimum_sphericity.to_bits());
                    let mut too_small = fcom_ah(wanted, sphericity) & 0x41 == 0;
                    if !too_small {
                        let volume = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_52e0, crate::havok::convex_hulls::get_volume(e, crate::word_as(hull)))).st0;
                        let wanted = x87_load32(minimum_volume.to_bits());
                        too_small = fcom_ah(wanted, volume) & 0x41 == 0;
                    }
                    if too_small {
                        e.mem.set_u32(o, 8);
                    }
                }
                index += 1;
            }
            let size = e.mem.i32(list + 4);
            if e.mem.u32(o) == 0 {
                for index in 0..size.max(0) as u32 {
                    let part = e
                        .mem
                        .u32(e.mem.u32(list).wrapping_add(index.wrapping_mul(4)));
                    array_push_word(e, parts.addr(), part);
                }
            } else {
                for index in 0..size.max(0) as u32 {
                    let part = e
                        .mem
                        .u32(e.mem.u32(list).wrapping_add(index.wrapping_mul(4)));
                    if part != 0 {
                        e.vcall(part, 0, &args![1u32]);
                    }
                }
            }
            let allocator = memory_allocator(e);
            e.mem.set_u32(list + 4, 0);
            array_free_storage(e, allocator, list, 4);
        }
    });
    if clone_address != 0 {
        e.vcall(clone_address, 0, &args![1u32]);
    }
    out
}

// Typed from 00e21ed0
pub fn hkgp_mesh_triangle_shape_get_supporting_vertex(
    e: &mut Engine,
    this: Ptr,
    direction: Ptr,
    out: Ptr,
) {
    let triangle = e.mem.u32(this.addr() + 4);
    let direction = load_vec(e, direction.addr());
    let v0 = e.mem.u32(triangle + 8);
    let p0 = load_vec(e, v0 + VERTEX_POSITION);
    let v1 = e.mem.u32(triangle + 0xc);
    let v2 = e.mem.u32(triangle + 0x10);
    let d0 = sum_of_three(mul_ps(p0, direction));
    let p1 = load_vec(e, v1 + VERTEX_POSITION);
    let d1 = sum_of_three(mul_ps(p1, direction));
    let p2 = load_vec(e, v2 + VERTEX_POSITION);
    let d2 = sum_of_three(mul_ps(p2, direction));
    let index = if !parity_even(fcom_ah(f64::from(d1), f64::from(d0)) & 0x05) {
        if !parity_even(fcom_ah(f64::from(d2), f64::from(d0)) & 0x05) {
            0
        } else {
            2
        }
    } else if !parity_even(fcom_ah(f64::from(d2), f64::from(d1)) & 0x05) {
        1
    } else {
        2
    };
    let vertex = e.mem.u32(triangle + 8 + 4 * index);
    super::ragdoll::copy_vec(e, vertex + VERTEX_POSITION, out.addr());
    e.mem.set_u32(out.addr() + 0xc, index | 0x3f00_0000);
}

// Typed from 00e22050
pub fn hkgp_mesh_collide_shape_triangle_add_leaf(e: &mut Engine, this: Ptr, node: Ptr) -> f32 {
    let t = this.addr();
    let leaf = e.mem.u32(node.addr() + 0x20);
    let sign_mask = load_vec(e, 0x010c_44d0);
    let negated_bits = x87_quiet_bits(e.mem.u32(t + 4)) ^ 0x8000_0000;
    let negated = f64::from(f32::from_bits(negated_bits));
    let plane = load_vec(e, leaf + TRIANGLE_PLANE);
    let rounded = f32::from_bits(x87_store32(negated));
    let mut value = f64::from(rounded);
    let condition = fcom_ah(value, e.mem.f64(0x0101_7cf8));
    if !parity_even(condition & 0x05) {
        value = f64::from(x87_quiet(e.mem.f32(0x0109_59f4)));
    }
    let value = f32::from_bits(x87_store32(value));
    let flipped: Vec4 = std::array::from_fn(|lane| {
        f32::from_bits(plane[lane].to_bits() ^ sign_mask[lane].to_bits())
    });
    let shape = e.mem.u32(t + 0xc);
    e.with_stack(0x80, |e, frame| {
        let f = frame.addr();
        let supporting = f + 0x20;
        let along = f + 0x40;
        let against = f + 0x50;
        store_vec(e, along, plane);
        store_vec(e, against, flipped);
        e.vcall(shape, 8, &args![along, supporting]);
        let vertex = load_vec(e, supporting);
        let plane_now = load_vec(e, leaf + TRIANGLE_PLANE);
        let products = mul_ps(plane_now, vertex);
        let distance = (products[2] + plane_now[3]) + (products[1] + products[0]);
        let condition = fcom_ah(f64::from(value), f64::from(distance));
        if condition & 0x41 == 0 {
            return 1.0;
        }
        e.vcall(shape, 8, &args![against, supporting]);
        let vertex = load_vec(e, supporting);
        let plane_now = load_vec(e, leaf + TRIANGLE_PLANE);
        let products = mul_ps(plane_now, vertex);
        let distance = (products[2] + plane_now[3]) + (products[1] + products[0]);
        let lower = e.mem.f32(ZERO_LANES) - value;
        let condition = fcom_ah(f64::from(lower), f64::from(distance));
        if !parity_even(condition & 0x05) {
            return 1.0;
        }
        let flag = u32::from(e.mem.u8(t + 0x11));
        let query = f + 0x18;
        e.mem.set_u32(query, 0x010e_adb4);
        e.mem.set_u32(query + 4, leaf);
        let other = e.mem.u32(t + 8);
        let answer = e.vcall(other, 4, &args![shape, query, flag]).f32();
        let limit = x87_quiet(e.mem.f32(t + 4));
        let condition = fcom_ah(f64::from(limit), f64::from(x87_quiet(answer)));
        if condition & 0x41 != 0 {
            return 1.0;
        }
        e.mem.set_u8(t + 0x10, 1);
        0.0
    })
}

// Typed from 00e22320
pub fn hkgp_mesh_internals_ray_caster_add_leaf(e: &mut Engine, this: Ptr, node: Ptr) -> f32 {
    let t = this.addr();
    let triangle = e.mem.u32(node.addr() + 0x20);
    let epsilon = x87_quiet(e.mem.f32(0x0104_da4c));
    let plane = load_vec(e, triangle + TRIANGLE_PLANE);
    let direction = load_vec(e, t + 0x20);
    let denominator = sum_of_three(mul_ps(plane, direction));
    let squared = denominator * denominator;
    let condition = fcom_ah(f64::from(epsilon), f64::from(squared));
    if !parity_even(condition & 0x05) {
        let start = load_vec(e, t + 0x10);
        let along = mul_ps(plane, start);
        let upper = along[2] + plane[3];
        let lower = along[1] + along[0];
        let numerator = e.mem.f32(ZERO_LANES) - (upper + lower);
        let fraction = numerator / denominator;
        let hit = add_ps(mul_ps([fraction; 4], direction), start);
        let condition = fcom_ah(0.0, f64::from(fraction));
        if !parity_even(condition & 0x05) {
            let best = x87_quiet(e.mem.f32(t + 0x34));
            let condition = fcom_ah(f64::from(best), f64::from(fraction));
            if condition & 0x41 == 0 {
                let v0 = e.mem.u32(triangle + TRIANGLE_VERTEX_0);
                let v1 = e.mem.u32(triangle + TRIANGLE_VERTEX_1);
                let v2 = e.mem.u32(triangle + TRIANGLE_VERTEX_2);
                let tolerance = x87_quiet_bits(e.mem.u32(0x010c_8440));
                let inside = e.with_stack(0x10, |e, point| {
                    store_vec(e, point.addr(), hit);
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00de_a6b0,
                        crate::havok::vector_geometry::point_in_triangle(
                            e,
                            crate::word_as(point),
                            crate::word_as(v0 + VERTEX_POSITION),
                            crate::word_as(v1 + VERTEX_POSITION),
                            crate::word_as(v2 + VERTEX_POSITION),
                            crate::word_as(tolerance)
                        )
                    )
                });
                if inside {
                    e.mem.set_f32(t + 0x34, x87_quiet(fraction));
                    e.mem.set_u32(t + 0x30, triangle);
                }
            }
        }
    }
    x87_quiet(e.mem.f32(t + 0x34))
}

// Typed from 00e22580
pub fn hkgp_mesh_prism_policy_add_hit(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) -> bool {
    let t = this.addr();
    let prism_a = e.mem.u32(first.addr() + 0x20);
    let prism_b = e.mem.u32(second.addr() + 0x20);
    let calls = e.mem.u32(t + 4);
    e.mem.set_u32(t + 4, calls.wrapping_add(1));
    for slot_a in 0..3u32 {
        for slot_b in 0..3u32 {
            let vertex_a = e.mem.u32(prism_a + 8 + 4 * slot_a);
            if vertex_a == e.mem.u32(prism_b + 8 + 4 * slot_b) {
                return true;
            }
        }
    }
    let pairs = e.mem.u32(t + 8);
    e.mem.set_u32(t + 8, pairs.wrapping_add(1));
    let checker = e.mem.u32(t + 0xc);
    let overlap = e.with_stack(0x10, |e, frame| {
        let shape_b = frame.addr();
        let shape_a = frame.addr() + 8;
        e.mem.set_u32(shape_b, 0x010e_aea4);
        e.mem.set_u32(shape_a, 0x010e_aea4);
        e.mem.set_u32(shape_a + 4, prism_a);
        e.mem.set_u32(shape_b + 4, prism_b);
        e.vcall(checker, 8, &args![shape_a, shape_b, 0.0f32]).bool()
    });
    if overlap {
        for prism in [prism_a, prism_b] {
            for slot in 0..3u32 {
                let vertex = e.mem.u32(prism + 8 + 4 * slot);
                e.mem.set_f32(vertex + 0x3c, 0.0);
            }
        }
    }
    false
}

// Typed from 00e226b0
pub fn hkgp_mesh_prism_shape_get_supporting_vertex(
    e: &mut Engine,
    this: Ptr,
    direction: Ptr,
    out: Ptr,
) {
    let prism = e.mem.u32(this.addr() + 4);
    let direction = load_vec(e, direction.addr());
    let first = e.mem.u32(prism + 8);
    let mut start = load_vec(e, first + VERTEX_POSITION);
    start[3] = f32::from_bits(0x3f00_0000);
    store_vec(e, out.addr(), start);
    let mut best = sum_of_three(mul_ps(direction, start));
    for index in 1..6u32 {
        let vertex = e.mem.u32(prism + 8 + 4 * (index >> 1));
        let mut candidate = load_vec(e, vertex + VERTEX_POSITION);
        if index & 1 != 0 {
            let spread = load_vec(e, vertex + 0x30);
            let step = load_vec(e, vertex + 0x20);
            let offset = mul_ps([spread[1]; 4], step);
            candidate = add_ps(offset, candidate);
        }
        let tag = index | 0x3f00_0000;
        candidate[3] = f32::from_bits(tag);
        let value = sum_of_three(mul_ps(direction, candidate));
        let condition = fcom_ah(f64::from(best), f64::from(value));
        if !parity_even(condition & 0x05) {
            store_vec(e, out.addr(), candidate);
            best = value;
            e.mem.set_u32(out.addr() + 0xc, tag);
        }
    }
}

// Typed from 00e227f0
pub fn hkgp_mesh_prism_shape_get_bounding_box(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let prism = e.mem.u32(this.addr() + 4);
    e.with_stack(0x60, |e, local| {
        for index in 0..6u32 {
            let vertex = e.mem.u32(prism + 8 + 4 * (index >> 1));
            let mut point = load_vec(e, vertex + VERTEX_POSITION);
            if index & 1 != 0 {
                let spread = load_vec(e, vertex + 0x30);
                let step = load_vec(e, vertex + 0x20);
                let offset = mul_ps([spread[1]; 4], step);
                point = add_ps(offset, point);
            }
            point[3] = f32::from_bits(index | 0x3f00_0000);
            store_vec(e, local.addr() + 0x10 * index, point);
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_eb70,
            crate::havok::animation_and_bounds::hkaabbutil_sweep::hk_aabb_util_calc_aabb_ov2(
                e,
                crate::word_as(local),
                crate::word_as(6u32),
                crate::word_as(out)
            )
        );
    });
    out
}

// Typed from 00e22a50
pub fn sort_triangles(e: &mut Engine, array: u32, low: i32, high: i32, fourth_word: u32) {
    let (mut low, high) = (low, high);
    let at = |index: i32| array.wrapping_add((index as u32).wrapping_mul(4));
    loop {
        let pivot = e.mem.u32(at(low.wrapping_add(high) >> 1));
        let mut left = low;
        let mut right = high;
        loop {
            let pivot_area = triangle_cross_length(e, pivot);
            loop {
                let element = e.mem.u32(at(left));
                let area = triangle_cross_length(e, element);
                let condition =
                    fcom_ah(x87_load32(pivot_area.to_bits()), x87_load32(area.to_bits()));
                if parity_even(condition & 0x05) {
                    break;
                }
                left += 1;
            }
            let pivot_area = triangle_cross_length(e, pivot);
            loop {
                let element = e.mem.u32(at(right));
                let area = triangle_cross_length(e, element);
                let condition =
                    fcom_ah(x87_load32(area.to_bits()), x87_load32(pivot_area.to_bits()));
                if parity_even(condition & 0x05) {
                    break;
                }
                right -= 1;
            }
            if right < left {
                break;
            }
            if right != left {
                let from_left = e.mem.u32(at(left));
                let from_right = e.mem.u32(at(right));
                e.mem.set_u32(at(right), from_left);
                e.mem.set_u32(at(left), from_right);
            }
            right -= 1;
            left += 1;
            if left > right {
                break;
            }
        }
        if low < right {
            typed_call!(crate::havok::FAMILY, 0x00e2_2a50, crate::havok::mesh_pools::sort_triangles(e, array, low, right, fourth_word); inline);
        }
        if left < high {
            low = left;
        } else {
            return;
        }
    }
}

// Typed from 00e22ca0
pub fn initialize_mesh_record(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    let large = e.mem.u32(0x0104_da48);
    for offset in [0u32, 0x10, 0x20] {
        for word in 0..4 {
            let value = e.mem.u32(ZERO_VECTOR + 4 * word);
            e.mem.set_u32(t + offset + 4 * word, value);
        }
    }
    e.mem.set_u32(t + 0x40, x87_quiet_bits(large));
    e.mem.set_u8(t + 0x44, 0);
    e.mem.set_u32(t + 0x48, 0);
    let (low, high) = static_zero_pair(e);
    e.mem.set_u32(t + 0x4c, low);
    e.mem.set_u32(t + 0x50, high);
    this
}

// Typed from 00e22de0
pub fn convex_overlap_impl_distance(
    e: &mut Engine,
    _this: u32,
    first: u32,
    second: u32,
    flag: u8,
) -> f32 {
    let count = e.mem.u32(OVERLAP_QUERY_COUNTER).wrapping_add(1);
    e.mem.set_u32(OVERLAP_QUERY_COUNTER, count);
    e.with_stack(0x1f0, |e, frame| {
        let s = frame.addr();
        e.mem.set_u32(s + 0xc, second);
        e.mem.set_u32(s, 0x010e_ae0c);
        e.mem.set_u32(s + 8, 0x010e_ae0c);
        super::ragdoll::copy_vec(e, 0x0126_8370, s + 0x10);
        e.mem.set_u32(s + 4, first);
        super::ragdoll::copy_vec(e, 0x0126_8380, s + 0x20);
        e.mem.set_u32(s + 0x50, s);
        super::ragdoll::copy_vec(e, 0x0126_8390, s + 0x30);
        e.mem.set_u32(s + 0x54, s + 8);
        super::ragdoll::copy_vec(e, 0x0126_83a0, s + 0x40);
        let largest = e.mem.u32(LARGEST_FLOAT);
        e.mem.set_u32(s + 0x60, largest);
        e.mem.set_u32(s + 0x64, 0);
        e.mem.set_u32(s + 0x68, 0);
        e.mem.set_u32(s + 0x6c, 0);
        e.mem.set_u32(s + 0xa8, u32::from(flag == 0));
        let found = engine_core::typed_call!(crate::havok::FAMILY, 0x00e4_c730, crate::havok::geometry_and_allocators::convex_pair_havok::closest(e,crate::word_as(s + 0x90),crate::word_as(s + 0x10),crate::word_as(0u32),crate::word_as(s + 0x70)); registers s + 0x90, s + 0x10, 0u32, s + 0x70)
            .u32();
        if found == 0 {
            x87_quiet(e.mem.f32(s + 0x7c))
        } else {
            x87_quiet(e.mem.f32(SMALLEST_FLOAT))
        }
    })
}

// Typed from 00e22f90
pub fn release_pool_element(e: &mut Engine, this: Ptr, element: u32) {
    pool_release(e, this.addr(), element, 0xa08, 0x50, 0x00e2_3012);
}

// Typed from 00e230f0
pub fn mesh_check_consistency(e: &mut Engine, this: Ptr, check_vertices: u8) -> u32 {
    let t = this.addr();
    e.with_stack(0x18, |e, frame| {
        let vertices = frame.addr();
        let neighbours = frame.addr() + 0xc;
        local_hk_map(e, vertices);
        local_hk_map(e, neighbours);
        let code = 'check: {
            let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
            while triangle != 0 {
                for corner in 0..3u32 {
                    let slot = triangle + TRIANGLE_VERTEX_0 + 4 * corner;
                    let link = e.mem.u32(slot + 0xc);
                    let edge = link & 3;
                    let neighbour = link & 0xffff_fffc;
                    let vertex = e.mem.u32(slot);
                    let seen = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_18f0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_find_key(e,crate::word_as(vertices),crate::word_as(vertex)); registers vertices, vertex).i32();
                    if seen > e.mem.i32(vertices + 8) {
                        let mut candidate = e.mem.u32(t + MESH_VERTEX_HEAD);
                        while candidate != 0 && candidate != vertex {
                            candidate = e.mem.u32(candidate + ELEMENT_NEXT);
                        }
                        if candidate == 0 {
                            break 'check 2;
                        }
                        let allocator = memory_allocator(e);
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1870, crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(e,crate::word_as(vertices),crate::word_as(allocator),crate::word_as(vertex),crate::word_as(vertex)));
                    }
                    let next_slot = triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(corner);
                    if e.mem.u32(slot) == e.mem.u32(next_slot) {
                        break 'check 7;
                    }
                    if neighbour == 0 {
                        continue;
                    }
                    if triangle == neighbour {
                        break 'check 6;
                    }
                    let seen = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_18f0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_find_key(e,crate::word_as(neighbours),crate::word_as(neighbour)); registers neighbours, neighbour).i32();
                    if seen > e.mem.i32(neighbours + 8) {
                        let mut candidate = e.mem.u32(t + MESH_TRIANGLE_HEAD);
                        while candidate != 0 && candidate != neighbour {
                            candidate = e.mem.u32(candidate + ELEMENT_NEXT);
                        }
                        if candidate == 0 {
                            break 'check 3;
                        }
                        let allocator = memory_allocator(e);
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1870, crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(e,crate::word_as(neighbours),crate::word_as(allocator),crate::word_as(neighbour),crate::word_as(neighbour)));
                    }
                    if e.mem.u32(slot)
                        != e.mem
                            .u32(neighbour + TRIANGLE_VERTEX_0 + 4 * next_corner(edge))
                        || e.mem.u32(neighbour + TRIANGLE_VERTEX_0 + 4 * edge)
                            != e.mem.u32(next_slot)
                    {
                        break 'check 5;
                    }
                    if e.mem
                        .u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous_corner(corner))
                        == e.mem
                            .u32(neighbour + TRIANGLE_VERTEX_0 + 4 * previous_corner(edge))
                    {
                        break 'check 4;
                    }
                }
                triangle = e.mem.u32(triangle + ELEMENT_NEXT);
            }
            if check_vertices != 0
                && e.mem.u32(vertices + 4) & 0x7fff_ffff != e.mem.u32(t + MESH_VERTEX_COUNT)
            {
                break 'check 1;
            }
            0
        };
        finish_local_hk_map(e, neighbours);
        finish_local_hk_map(e, vertices);
        code
    })
}

// Typed from 00e23530
pub fn allocate_vertex_block(e: &mut Engine, this: Ptr) -> u32 {
    pool_new_block(e, this.addr(), 0xa08, 0x50)
}

// Typed from 00e235d0
pub fn allocate_triangle_block(e: &mut Engine, this: Ptr) -> u32 {
    pool_new_block(e, this.addr(), 0x388, 0x1c)
}

// Typed from 00e23670
pub fn allocate_corner_block(e: &mut Engine, this: Ptr) -> u32 {
    pool_new_block(e, this.addr(), 0x288, 0x14)
}

// Typed from 00e23710
pub fn allocate_link_block(e: &mut Engine, this: Ptr) -> u32 {
    pool_new_block(e, this.addr(), 0x488, 0x24)
}

// Typed from 00e23900
pub fn lookup_edge(e: &mut Engine, this: Ptr, edge: Ptr) -> u32 {
    let triangle = e.mem.u32(edge.addr());
    if triangle == 0 {
        return 0;
    }
    let table = e.mem.u32(this.addr() + 0x24c);
    if table == 0 {
        return 0;
    }
    let index = e.mem.u32(edge.addr() + 4);
    let vertex_a = e.mem.u32(triangle + 8 + 4 * index);
    let next = (9i32 >> ((2 * index) & 31)) as u32 & 3;
    let vertex_b = e.mem.u32(triangle + 8 + 4 * next);
    let first = e
        .mem
        .u32(vertex_a + 0xc)
        .wrapping_mul(0x0034_42a5)
        .wrapping_add(e.mem.u32(vertex_a + 8).wrapping_mul(0x2152_8000));
    let second = e
        .mem
        .u32(vertex_b + 0xc)
        .wrapping_mul(0x0019_58e9)
        .wrapping_sub(e.mem.u32(vertex_b + 8).wrapping_mul(0x538b_8000));
    let bucket_count = e.mem.u32(table + 4);
    let bucket = (first ^ second) % bucket_count;
    let bucket_address = e.mem.u32(table).wrapping_add(bucket.wrapping_mul(12));
    let size = e.mem.i32(bucket_address + 4);
    if size <= 0 {
        return 0;
    }
    let entries = e.mem.u32(bucket_address);
    let mut entry = entries;
    let mut position = 0;
    while position < size {
        if e.mem.u32(entry) == vertex_a && e.mem.u32(entry + 4) == vertex_b {
            return e.mem.u32(entry + 8);
        }
        position += 1;
        entry = entry.wrapping_add(12);
    }
    0
}

// Typed from 00e23df0
pub fn corner_at_vertex(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    triangle: u32,
    corner: u32,
    vertex: u32,
) -> Ptr {
    let t = this.addr();
    let (result_triangle, result_corner) = if e.mem.u32(triangle + 8 + 4 * corner) == vertex {
        (triangle, corner)
    } else {
        let y = e.mem.i32(vertex + 0xc);
        let x = e.mem.i32(vertex + 8);
        match locate_walk(e, t, (triangle, corner), x, y) {
            Some(found) => match found.case {
                0 | 1 | 5 => (found.triangle, found.corner),
                2 | 3 => (found.triangle, found.next),
                4 | 6 => (found.triangle, found.previous),
                _ => {
                    let (low, high) = locate_zero_pair(e);
                    (low, high)
                }
            },
            None => {
                cycle_assertion(e, 0x00e2_4064);
                let (low, high) = locate_zero_pair(e);
                (low, high)
            }
        }
    };
    e.mem.set_u32(out.addr() + 4, result_corner);
    e.mem.set_u32(out.addr(), result_triangle);
    out
}

// Typed from 00e24140
pub fn add_vertex_copy(e: &mut Engine, this: Ptr, source: Ptr) -> u32 {
    let pool = this.addr();
    let element = pool_take_element(
        e,
        pool,
        0xa08,
        |e| typed_call!(crate::havok::FAMILY, 0x00e2_3530, crate::havok::mesh_pools::allocate_vertex_block(e, this); inline),
    );
    {
        let parameters = args![Ptr::<()>::new(element), source];
        e.inline_helper().call(0x00e2_2ec0, &parameters).ptr::<()>()
    };
    pool_link_front(e, pool, element);
    element
}

// Typed from 00e241a0
pub fn add_triangle_copy(e: &mut Engine, this: Ptr, source: Ptr) -> u32 {
    let pool = this.addr();
    let element = pool_take_element(
        e,
        pool,
        0xa08,
        |e| typed_call!(crate::havok::FAMILY, 0x00e2_3530, crate::havok::mesh_pools::allocate_vertex_block(e, this); inline),
    );
    {
        let parameters = args![Ptr::<()>::new(element), source];
        e.inline_helper().call(0x00e2_2f20, &parameters).ptr::<()>()
    };
    pool_link_front(e, pool, element);
    element
}

// Typed from 00e24200
pub fn locate_grid_point(e: &mut Engine, this: Ptr, out: Ptr, x: i32, y: i32) -> Ptr {
    let t = this.addr();
    let cell = (y >> 11).wrapping_shl(4).wrapping_add(x >> 11) as u32;
    let mut hint = e
        .mem
        .u32(t.wrapping_add(cell.wrapping_mul(4)).wrapping_add(0x25c));
    if hint == 0 {
        hint = e.mem.u32(t + 0x34);
    }
    match locate_walk(e, t, (hint, 0), x, y) {
        Some(found) => {
            let (kind, corner) = match found.case {
                0 => (0, found.corner),
                1 => (1, found.corner),
                2 => (1, found.next),
                3 => (2, found.next),
                4 => (1, found.previous),
                5 => (2, found.corner),
                6 => (2, found.previous),
                _ => {
                    let (low, high) = locate_zero_pair(e);
                    e.mem.set_u32(out.addr(), 3);
                    e.mem.set_u32(out.addr() + 4, low);
                    e.mem.set_u32(out.addr() + 8, high);
                    return out;
                }
            };
            e.mem.set_u32(out.addr(), kind);
            e.mem.set_u32(out.addr() + 4, found.triangle);
            e.mem.set_u32(out.addr() + 8, corner);
        }
        None => {
            cycle_assertion(e, 0x00e2_448b);
            let (low, high) = locate_zero_pair(e);
            e.mem.set_u32(out.addr(), 4);
            e.mem.set_u32(out.addr() + 4, low);
            e.mem.set_u32(out.addr() + 8, high);
        }
    }
    out
}

// Typed from 00e24650
pub fn edge_from_vertex(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    triangle: u32,
    corner: u32,
    first: u32,
    second: u32,
) {
    let (mut found_triangle, mut found_corner) = e.with_stack(8, |e, local| {
        typed_call!(crate::havok::FAMILY, 0x00e2_3df0, crate::havok::mesh_pools::corner_at_vertex(e, this, local, triangle, corner, first); inline);
        (e.mem.u32(local.addr()), e.mem.u32(local.addr() + 4))
    });
    let next_vertex =
        |e: &Engine, triangle: u32, corner: u32| e.mem.u32(triangle + 8 + 4 * next_corner(corner));
    if next_vertex(e, found_triangle, found_corner) != second {
        let vertex = e.mem.u32(found_triangle + 8 + 4 * found_corner);
        let x = e.mem.u32(vertex + 8);
        let on_border = x == 0 || x == 0x7fff || {
            let y = e.mem.u32(vertex + 0xc);
            y == 0 || y == 0x7fff
        };
        if on_border {
            while e
                .mem
                .u32(found_triangle + TRIANGLE_LINK_0 + 4 * found_corner)
                & 0xffff_fffc
                != 0
            {
                let link = e
                    .mem
                    .u32(found_triangle + TRIANGLE_LINK_0 + 4 * found_corner);
                found_triangle = link & 0xffff_fffc;
                found_corner = next_corner(link & 3);
            }
        }
        while next_vertex(e, found_triangle, found_corner) != second {
            let link = e
                .mem
                .u32(found_triangle + TRIANGLE_LINK_0 + 4 * previous_corner(found_corner));
            found_corner = link & 3;
            found_triangle = link & 0xffff_fffc;
        }
    }
    e.mem.set_u32(out.addr() + 4, found_corner);
    e.mem.set_u32(out.addr(), found_triangle);
}

// Typed from 00e247c0
pub fn add_corner_copy(e: &mut Engine, this: Ptr, source: Ptr) {
    let pool = this.addr();
    let element = pool_take_element(
        e,
        pool,
        0x288,
        |e| typed_call!(crate::havok::FAMILY, 0x00e2_3670, crate::havok::mesh_pools::allocate_corner_block(e, this); inline),
    );
    let s = source.addr();
    let first = e.mem.u32(s + 8);
    e.mem.set_u32(element + 8, first);
    let second = e.mem.u32(s + 0xc);
    e.mem.set_u32(element + 0xc, second);
    let destination = e.mem.u32(element + 0x10);
    let step_one = destination ^ ((destination ^ e.mem.u32(s + 0x10)) & 1);
    e.mem.set_u32(element + 0x10, step_one);
    let step_two = ((e.mem.u32(s + 0x10) ^ step_one) & 1) ^ e.mem.u32(s + 0x10);
    e.mem.set_u32(element + 0x10, step_two);
    pool_link_front(e, pool, element);
}

// Typed from 00e24850
pub fn add_link_copy(e: &mut Engine, this: Ptr, source: Ptr) -> u32 {
    let pool = this.addr();
    let element = pool_take_element(
        e,
        pool,
        0x488,
        |e| typed_call!(crate::havok::FAMILY, 0x00e2_3710, crate::havok::mesh_pools::allocate_link_block(e, this); inline),
    );
    {
        let parameters = args![Ptr::<()>::new(element), source];
        e.inline_helper().call(0x00e2_3080, &parameters).ptr::<()>()
    };
    pool_link_front(e, pool, element);
    element
}

// Typed from 00e248b0
pub fn mesh_internals_create_ring(e: &mut Engine, triangle: u32, index: u32) -> u32 {
    if e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * index) & 0xffff_fffc != 0 {
        return 0;
    }
    let allocator = memory_allocator(e);
    let ring = e.vcall(allocator, 4, &args![0xcu32]).u32();
    if ring != 0 {
        e.mem.set_u32(ring, 0);
        e.mem.set_u32(ring + 4, 0);
        e.mem.set_u32(ring + 8, 0x8000_0000);
    }
    let (mut current_triangle, mut current_index) = (triangle, index);
    loop {
        let allocator = memory_allocator(e);
        let capacity = e.mem.u32(ring + 8) & 0x3fff_ffff;
        if e.mem.u32(ring + 4) == capacity {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_0940,
                crate::havok::world::reserve_more(
                    e,
                    crate::word_as(allocator),
                    crate::word_as(ring),
                    crate::word_as(0x40u32)
                )
            );
        }
        let size = e.mem.u32(ring + 4);
        e.mem.set_u32(ring + 4, size.wrapping_add(1));
        let entry = (size << 6).wrapping_add(e.mem.u32(ring));
        e.mem.set_u32(entry, current_triangle);
        e.mem.set_u32(entry + 4, current_index);
        let next = next_corner(current_index);
        if e.mem.u32(current_triangle + TRIANGLE_VERTEX_0 + 4 * next)
            == e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * index)
        {
            break;
        }
        current_index = next;
        while e
            .mem
            .u32(current_triangle + TRIANGLE_LINK_0 + 4 * current_index)
            & 0xffff_fffc
            != 0
        {
            let link = e
                .mem
                .u32(current_triangle + TRIANGLE_LINK_0 + 4 * current_index);
            current_triangle = link & 0xffff_fffc;
            current_index = next_corner(link & 3);
        }
        if current_index.wrapping_add(current_triangle) == index.wrapping_add(triangle) {
            break;
        }
    }
    let entry = |e: &Engine, ring: u32, position: u32, word: u32| {
        e.mem
            .u32(e.mem.u32(ring).wrapping_add(position.wrapping_mul(0x40)) + 4 * word)
    };
    let vertex = |e: &Engine, triangle: u32, corner: u32| {
        e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner)
    };
    let size = e.mem.i32(ring + 4);
    if size > 0 {
        let last = (size - 1) as u32;
        let last_next = next_corner(entry(e, ring, last, 1));
        let first_start = vertex(e, entry(e, ring, 0, 0), entry(e, ring, 0, 1));
        let last_end = vertex(e, entry(e, ring, last, 0), last_next);
        if first_start != last_end {
            e.mem.set_u32(ring + 4, 0);
        }
    }
    let size = e.mem.i32(ring + 4);
    let valid = if size >= 3 {
        true
    } else if size != 2 {
        false
    } else {
        let second_triangle = entry(e, ring, 1, 0);
        if second_triangle == 0 {
            true
        } else {
            let second_index = entry(e, ring, 1, 1);
            let first_triangle = entry(e, ring, 0, 0);
            let first_index = entry(e, ring, 0, 1);
            vertex(e, first_triangle, first_index)
                == vertex(e, second_triangle, next_corner(second_index))
                && vertex(e, first_triangle, next_corner(first_index))
                    == vertex(e, second_triangle, second_index)
        }
    };
    if valid {
        return ring;
    }
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(ring + 8);
    e.mem.set_u32(ring + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(ring);
        let bytes = (capacity & 0x3fff_ffff) << 6;
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(ring, 0);
    e.mem.set_u32(ring + 8, 0x8000_0000);
    let allocator = memory_allocator(e);
    e.vcall(allocator, 8, &args![ring, 0xcu32]);
    0
}

// Typed from 00e24aa0
pub fn edge_between_grid_points(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
) -> Ptr {
    e.with_stack(0x18, |e, frame| {
        let first = frame.addr();
        let second = frame.addr() + 0xc;
        typed_call!(crate::havok::FAMILY, 0x00e2_4200, crate::havok::mesh_pools::locate_grid_point(e, this, Ptr::new(first), x1, y1); inline);
        typed_call!(crate::havok::FAMILY, 0x00e2_4200, crate::havok::mesh_pools::locate_grid_point(e, this, Ptr::new(second), x2, y2); inline);
        if e.mem.u32(first) == 2 && e.mem.u32(second) == 2 {
            let second_vertex = {
                let triangle = e.mem.u32(second + 4);
                let corner = e.mem.u32(second + 8);
                e.mem.u32(triangle + 8 + 4 * corner)
            };
            let triangle = e.mem.u32(first + 4);
            let corner = e.mem.u32(first + 8);
            let first_vertex = e.mem.u32(triangle + 8 + 4 * corner);
            typed_call!(crate::havok::FAMILY, 0x00e2_4650, crate::havok::mesh_pools::edge_from_vertex(e, this, out, triangle, corner, first_vertex, second_vertex); inline);
        } else {
            let (low, high) = locate_zero_pair(e);
            e.mem.set_u32(out.addr(), low);
            e.mem.set_u32(out.addr() + 4, high);
        }
    });
    out
}

// Typed from 00e24b70
pub fn label_regions(e: &mut Engine, this: Ptr) -> i32 {
    let t = this.addr();
    let mut triangle = e.mem.u32(t + 0x34);
    while triangle != 0 {
        let flags = e.mem.u16(triangle + 0x20);
        e.mem.set_u16(triangle + 0x20, flags | 0xfff0);
        triangle = e.mem.u32(triangle);
    }
    e.with_stack(0x230, |e, frame| {
        let out = frame.addr();
        let local_queue = frame.addr() + 0x10;
        let buffer = frame.addr() + 0x1c;
        e.mem.set_u32(local_queue, buffer);
        e.mem.set_u32(local_queue + 4, 0);
        e.mem.set_u32(local_queue + 8, 0x8000_0040);
        typed_call!(crate::havok::FAMILY, 0x00e2_4200, crate::havok::mesh_pools::locate_grid_point(e, this, Ptr::new(out), 0, 0); inline);
        let start_triangle = e.mem.u32(out + 4);
        let start_corner = e.mem.u32(out + 8);
        array_push_pair(e, local_queue, start_triangle, start_corner);
        let mut current = local_queue;
        let mut other = t + 0x40;
        let mut label = -1i32;
        loop {
            label += 1;
            e.mem.set_u32(other + 4, 0);
            loop {
                let size = e.mem.i32(current + 4);
                let data = e.mem.u32(current);
                let triangle = e.mem.u32(
                    data.wrapping_add((size as u32).wrapping_mul(8))
                        .wrapping_sub(8),
                );
                e.mem.set_i32(current + 4, size.wrapping_sub(1));
                let flags = e.mem.u16(triangle + 0x20);
                if flags & 0xfff0 == 0xfff0 {
                    let low_label = ((label as u32) & (0xffff >> 4)) as u16;
                    e.mem.set_u16(triangle + 0x20, (flags & 0xf) | (low_label << 4));
                    for slot in 0..3u32 {
                        let link = e.mem.u32(triangle + 0x14 + 4 * slot);
                        let edge = link & 3;
                        let neighbour = link & 0xffff_fffc;
                        if neighbour == 0 || e.mem.u16(neighbour + 0x20) & 0xfff0 != 0xfff0 {
                            continue;
                        }
                        let start = e.mem.u32(neighbour + 8 + 4 * edge);
                        let end = e.mem.u32(neighbour + 8 + 4 * next_corner(edge));
                        let (start_x, end_x) = (e.mem.i32(start + 8), e.mem.i32(end + 8));
                        let own_side = start_x < end_x
                            || (start_x == end_x && e.mem.i32(start + 0xc) <= e.mem.i32(end + 0xc));
                        let (mut chosen, mut chosen_edge) = (neighbour, edge);
                        if !own_side {
                            let back = e.mem.u32(neighbour + 0x14 + 4 * edge);
                            if back & 0xffff_fffc != 0 {
                                chosen = back & 0xffff_fffc;
                                chosen_edge = back & 3;
                            }
                        }
                        let marked = u32::from(e.mem.u16(chosen + 0x20))
                            & 7
                            & 1u32.wrapping_shl(chosen_edge);
                        if marked as u8 != 0 {
                            array_push_pair(e, other, neighbour, edge);
                        } else {
                            array_push_pair(e, current, neighbour, edge);
                        }
                    }
                }
                if e.mem.i32(current + 4) <= 0 {
                    break;
                }
            }
            if e.mem.i32(other + 4) <= 0 {
                break;
            }
            std::mem::swap(&mut current, &mut other);
        }
        let allocator = memory_allocator(e);
        e.mem.set_u32(local_queue + 4, 0);
        array_free_storage(e, allocator, local_queue, 8);
        label + 1
    })
}

// Typed from 00e24e40
pub fn release_triangle(e: &mut Engine, this: Ptr, element: u32) {
    if element == 0 {
        return;
    }
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(element + 8);
    e.mem.set_u32(element + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(element);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(element, 0);
    e.mem.set_u32(element + 8, 0x8000_0000);
    pool_release(e, this.addr(), element, 0x388, 0x1c, 0x00e2_4f01);
}

// Typed from 00e24fa0
pub fn flip_until_stable(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    loop {
        let mut changed = false;
        let mut triangle = e.mem.u32(t + 0x34);
        if triangle == 0 {
            return;
        }
        while triangle != 0 {
            for corner in 0..3u32 {
                if flip_edge_if_needed(e, triangle, corner) {
                    changed = true;
                }
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        if !changed {
            return;
        }
    }
}

// Typed from 00e25570
pub fn flip_queued_edges(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    loop {
        let size = e.mem.i32(t + 0x44);
        let data = e.mem.u32(t + 0x40);
        let pair = data
            .wrapping_add((size as u32).wrapping_mul(8))
            .wrapping_sub(8);
        let triangle = e.mem.u32(pair);
        let corner = e.mem.u32(pair + 4);
        e.mem.set_i32(t + 0x44, size.wrapping_sub(1));
        if flip_edge_if_needed(e, triangle, corner) {
            let previous = previous_corner(corner);
            array_push_pair(e, t + 0x40, triangle, next_corner(previous));
            let across = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * previous);
            array_push_pair(
                e,
                t + 0x40,
                across & 0xffff_fffc,
                previous_corner(across & 3),
            );
        }
        if e.mem.i32(t + 0x44) <= 0 {
            break;
        }
    }
}

// Typed from 00e25ba0
pub fn build_edge_table(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let allocator = memory_allocator(e);
    let table = e.vcall(allocator, 4, &args![0x10u32]).u32();
    if table == 0 {
        e.mem.set_u32(t + 0x24c, 0);
        return;
    }
    e.mem.set_u32(table, 0);
    e.mem.set_u32(table + 8, 0x8000_0000);
    e.mem.set_u32(table + 4, 0);
    e.mem.set_u32(table + 0xc, 0);
    let allocator = memory_allocator(e);
    let mut capacity = (e.mem.u32(table + 8) & 0x3fff_ffff) as i32;
    if capacity < 0x407 {
        capacity = capacity.wrapping_add(capacity);
        if capacity <= 0x407 {
            capacity = 0x407;
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(table),
                crate::word_as(capacity),
                crate::word_as(0xcu32)
            )
        );
    }
    let size = e.mem.i32(table + 4);
    let data = e.mem.u32(table);
    let surplus = size - 0x407;
    let mut buckets = data.wrapping_add(0x3054);
    if surplus > 0 {
        for _ in 0..surplus {
            let bucket_allocator = memory_allocator(e);
            let bucket_capacity = e.mem.u32(buckets + 8);
            e.mem.set_u32(buckets + 4, 0);
            array_free_storage_with_capacity(e, bucket_allocator, buckets, bucket_capacity, 12);
            e.mem.set_u32(buckets, 0);
            e.mem.set_u32(buckets + 8, 0x8000_0000);
            buckets = buckets.wrapping_add(12);
        }
    }
    let size = e.mem.i32(table + 4);
    let data = e.mem.u32(table);
    let mut slot = data.wrapping_add((size as u32).wrapping_mul(12));
    for _ in 0..(0x407 - size).max(0) {
        if slot != 0 {
            e.mem.set_u32(slot, 0);
            e.mem.set_u32(slot + 4, 0);
            e.mem.set_u32(slot + 8, 0x8000_0000);
        }
        slot = slot.wrapping_add(12);
    }
    e.mem.set_u32(table + 4, 0x407);
    let data = e.mem.u32(table);
    for bucket in 0..0x407u32 {
        e.mem.set_u32(data + bucket * 12 + 4, 0);
    }
    e.mem.set_u32(t + 0x24c, table);
}

// Typed from 00e25cd0
pub fn append_edge_words(e: &mut Engine, this: Ptr, edge: Ptr, list: Ptr) {
    let t = this.addr();
    let list = list.addr();
    if e.mem.u32(t + 0x24c) == 0 {
        typed_call!(crate::havok::FAMILY, 0x00e2_5ba0, crate::havok::mesh_pools::build_edge_table(e, this); inline);
    }
    let triangle = e.mem.u32(edge.addr());
    let index = e.mem.u32(edge.addr() + 4);
    let vertex_a = e.mem.u32(triangle + 8 + 4 * index);
    let next = (9i32 >> ((2 * index) & 31)) as u32 & 3;
    let vertex_b = e.mem.u32(triangle + 8 + 4 * next);
    let table = e.mem.u32(t + 0x24c);
    let hash = e
        .mem
        .u32(vertex_a + 8)
        .wrapping_mul(0x2152_8000)
        .wrapping_add(e.mem.u32(vertex_a + 0xc).wrapping_mul(0x0034_42a5))
        ^ e.mem
            .u32(vertex_b + 0xc)
            .wrapping_mul(0x0019_58e9)
            .wrapping_sub(e.mem.u32(vertex_b + 8).wrapping_mul(0x538b_8000));
    let bucket = edge_table_bucket(e, table, hash);
    let mut entry = match find_edge_entry(e, bucket, vertex_a, vertex_b) {
        Some(position) if position != -1 => e
            .mem
            .u32(bucket)
            .wrapping_add(12u32.wrapping_mul(position as u32)),
        _ => 0,
    };
    if entry == 0 {
        let hash = e
            .mem
            .u32(vertex_a + 8)
            .wrapping_shl(15)
            .wrapping_add(e.mem.u32(vertex_a + 0xc))
            .wrapping_mul(0x0034_42a5)
            ^ e.mem
                .u32(vertex_b + 8)
                .wrapping_shl(15)
                .wrapping_add(e.mem.u32(vertex_b + 0xc))
                .wrapping_mul(0x0019_58e9);
        let bucket_index = hash % e.mem.u32(table + 4);
        let count = e.mem.u32(table + 0xc).wrapping_add(1);
        e.mem.set_u32(table + 0xc, count);
        let bucket = e.mem.u32(table).wrapping_add(bucket_index.wrapping_mul(12));
        let allocator = memory_allocator(e);
        let capacity = e.mem.u32(bucket + 8) & 0x3fff_ffff;
        if e.mem.u32(bucket + 4) == capacity {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_0940,
                crate::havok::world::reserve_more(
                    e,
                    crate::word_as(allocator),
                    crate::word_as(bucket),
                    crate::word_as(0xcu32)
                )
            );
        }
        let slot = e
            .mem
            .u32(bucket)
            .wrapping_add(e.mem.u32(bucket + 4).wrapping_mul(12));
        if slot != 0 {
            e.mem.set_u32(slot + 4, 0);
            e.mem.set_u32(slot, 0);
            e.mem.set_u32(slot + 8, 0);
        }
        let size = e.mem.u32(bucket + 4);
        let slot = e.mem.u32(bucket).wrapping_add(size.wrapping_mul(12));
        e.mem.set_u32(bucket + 4, size.wrapping_add(1));
        e.mem.set_u32(slot, vertex_a);
        e.mem.set_u32(slot + 4, vertex_b);
        e.mem.set_u32(slot + 8, 0);
        entry = e
            .mem
            .u32(bucket)
            .wrapping_add(e.mem.u32(bucket + 4).wrapping_mul(12))
            .wrapping_sub(12);
        let pool = t + 0x250;
        let element = pool_take_element(
            e,
            pool,
            0x388,
            |e| typed_call!(crate::havok::FAMILY, 0x00e2_35d0, crate::havok::mesh_pools::allocate_triangle_block(e, Ptr::new(pool)); inline),
        );
        e.mem.set_u32(element, element + 0xc);
        e.mem.set_u32(element + 4, 0);
        e.mem.set_u32(element + 8, 0x8000_0004);
        e.mem.set_u32(entry + 8, element);
    }
    let words = e.mem.u32(entry + 8);
    let count = e.mem.i32(list + 4);
    for position in 0..count.max(0) as u32 {
        let value = e.mem.u32(e.mem.u32(list) + 4 * position);
        let size = e.mem.i32(words + 4);
        let data = e.mem.u32(words);
        let present = size > 0 && (0..size as u32).any(|slot| e.mem.u32(data + 4 * slot) == value);
        if present {
            continue;
        }
        let allocator = memory_allocator(e);
        let capacity = e.mem.u32(words + 8) & 0x3fff_ffff;
        if e.mem.u32(words + 4) == capacity {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_0940,
                crate::havok::world::reserve_more(
                    e,
                    crate::word_as(allocator),
                    crate::word_as(words),
                    crate::word_as(4u32)
                )
            );
        }
        let size = e.mem.u32(words + 4);
        let value = e.mem.u32(e.mem.u32(list) + 4 * position);
        e.mem.set_u32(e.mem.u32(words) + 4 * size, value);
        e.mem.set_u32(words + 4, size.wrapping_add(1));
    }
}

// Typed from 00e25f00
pub fn delete_edge_record_array(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    let t = this.addr();
    let allocator = memory_allocator(e);
    let size = e.mem.i32(t + 4);
    let data = e.mem.u32(t);
    if size > 0 {
        let mut entry = data;
        let mut remaining = size;
        while remaining != 0 {
            let entry_allocator = memory_allocator(e);
            let capacity = e.mem.u32(entry + 8);
            e.mem.set_u32(entry + 4, 0);
            if (capacity as i32) >= 0 {
                let storage = e.mem.u32(entry);
                let bytes = (capacity & 0x3fff_ffff).wrapping_mul(12);
                e.vcall(entry_allocator, 0x10, &args![storage, bytes]);
            }
            e.mem.set_u32(entry, 0);
            e.mem.set_u32(entry + 8, 0x8000_0000);
            entry += 12;
            remaining -= 1;
        }
    }
    let capacity = e.mem.u32(t + 8);
    e.mem.set_u32(t + 4, 0);
    if (capacity as i32) >= 0 {
        let storage = e.mem.u32(t);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(12);
        e.vcall(allocator, 0x10, &args![storage, bytes]);
    }
    e.mem.set_u32(t, 0);
    e.mem.set_u32(t + 8, 0x8000_0000);
    if flags & 1 != 0 {
        let allocator = memory_allocator(e);
        e.vcall(allocator, 8, &args![this, 0x10u32]);
    }
    this
}

// Typed from 00e25fb0
pub fn apply_edge_records(e: &mut Engine, this: Ptr, triangle: u32, index: u32, records: Ptr) {
    let mut record = records.addr();
    e.with_stack(8, |e, pair| {
        e.mem.set_u32(pair.addr(), triangle);
        e.mem.set_u32(pair.addr() + 4, index);
        for _ in 0..2 {
            if e.mem.u8(record) != 0 {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00e2_5cd0,
                    crate::havok::mesh_pools::append_edge_words(
                        e,
                        crate::word_as(this),
                        crate::word_as(pair),
                        crate::word_as(record + 4)
                    )
                );
            }
            let current = e.mem.u32(pair.addr());
            let slot = e.mem.u32(pair.addr() + 4);
            match follow_link(e, current, slot) {
                Some(next) => {
                    e.mem.set_u32(pair.addr(), next.0);
                    e.mem.set_u32(pair.addr() + 4, next.1);
                }
                None => return,
            }
            record += 0x20;
        }
    });
}

// Typed from 00e27450
pub fn erase_table_edge(e: &mut Engine, this: Ptr, edge: Ptr) {
    let t = this.addr();
    let table = e.mem.u32(t + 0x24c);
    if table == 0 {
        return;
    }
    let triangle = e.mem.u32(edge.addr());
    let index = e.mem.u32(edge.addr() + 4);
    let vertex_a = e.mem.u32(triangle + 8 + 4 * index);
    let next = (9i32 >> ((2 * index) & 31)) as u32 & 3;
    let vertex_b = e.mem.u32(triangle + 8 + 4 * next);
    let hash = e
        .mem
        .u32(vertex_a + 8)
        .wrapping_mul(0x2152_8000)
        .wrapping_add(e.mem.u32(vertex_a + 0xc).wrapping_mul(0x0034_42a5))
        ^ e.mem
            .u32(vertex_b + 0xc)
            .wrapping_mul(0x0019_58e9)
            .wrapping_sub(e.mem.u32(vertex_b + 8).wrapping_mul(0x538b_8000));
    let bucket = edge_table_bucket(e, table, hash);
    if let Some(position) = find_edge_entry(e, bucket, vertex_a, vertex_b) {
        let entries = e.mem.u32(bucket);
        let entry = entries.wrapping_add(12 * position as u32);
        if entry != 0 {
            let value = e.mem.u32(entry + 8);
            typed_call!(crate::havok::FAMILY, 0x00e2_4e40, crate::havok::mesh_pools::release_triangle(e, Ptr::new(t + 0x250), value); inline);
            let table = e.mem.u32(t + 0x24c);
            let hash = e
                .mem
                .u32(vertex_b + 8)
                .wrapping_shl(15)
                .wrapping_add(e.mem.u32(vertex_b + 0xc))
                .wrapping_mul(0x0019_58e9)
                ^ e.mem
                    .u32(vertex_a + 8)
                    .wrapping_shl(15)
                    .wrapping_add(e.mem.u32(vertex_a + 0xc))
                    .wrapping_mul(0x0034_42a5);
            let bucket_index = hash % e.mem.u32(table + 4);
            let count = e.mem.u32(table + 0xc).wrapping_sub(1);
            e.mem.set_u32(table + 0xc, count);
            let bucket = e.mem.u32(table).wrapping_add(bucket_index.wrapping_mul(12));
            let size = e.mem.i32(bucket + 4);
            if size > 0 {
                let entries = e.mem.u32(bucket);
                if find_edge_entry(e, bucket, vertex_a, vertex_b).is_some() {
                    let removed = find_edge_entry(e, bucket, vertex_a, vertex_b).unwrap_or(-1);
                    let last = size - 1;
                    e.mem.set_i32(bucket + 4, last);
                    if last != removed {
                        let source = entries.wrapping_add(12u32.wrapping_mul(last as u32));
                        let destination = entries.wrapping_add(12u32.wrapping_mul(removed as u32));
                        for word in 0..3u32 {
                            let value = e.mem.u32(source + 4 * word);
                            e.mem.set_u32(destination + 4 * word, value);
                        }
                    }
                }
            }
        }
    }
    let table = e.mem.u32(t + 0x24c);
    if e.mem.u32(table + 0xc) == 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e2_7400,
            crate::havok::components::hkgpmesh_destruct_2(e, crate::word_as(this))
        );
    }
}

// Typed from 00e275d0
pub fn triangulator_reset(e: &mut Engine, this: Ptr, with_frame: u8) {
    let t = this.addr();
    e.vcall(t + 8, 0x0c, &args![]);
    for word in 0..0x100u32 {
        e.mem.set_u32(t + 0x25c + 4 * word, 0);
    }
    if e.mem.u32(t + 0x24c) != 0 {
        let allocator = memory_allocator(e);
        let table = e.mem.u32(t + 0x24c);
        typed_call!(crate::havok::FAMILY, 0x00e2_5f00, crate::havok::mesh_pools::delete_edge_record_array(e, Ptr::new(table), 0); inline);
        let table = e.mem.u32(t + 0x24c);
        e.vcall(allocator, 8, &args![table, 0x10u32]);
        e.mem.set_u32(t + 0x24c, 0);
    }
    if e.mem.i32(t + 0x254) > 0 {
        let mut index = 0u32;
        loop {
            let block = e.mem.u32(e.mem.u32(t + 0x250) + 4 * index);
            let allocator = memory_allocator(e);
            e.vcall(allocator, 8, &args![block, 0x388u32]);
            index += 1;
            if index as i32 >= e.mem.i32(t + 0x254) {
                break;
            }
        }
    }
    e.mem.set_u32(t + 0x254, 0);
    if with_frame == 0 {
        return;
    }
    e.with_stack(0x24, |e, source| {
        let vertex_pool = t + 0x10;
        let triangle_pool = t + 0x28;
        let mut corners = [0u32; 4];
        for (slot, (x, y)) in [(0u32, 0u32), (0, 0x7fff), (0x7fff, 0), (0x7fff, 0x7fff)]
            .into_iter()
            .enumerate()
        {
            typed_call!(crate::havok::FAMILY, 0x00e2_47c0, crate::havok::mesh_pools::add_corner_copy(e, Ptr::new(vertex_pool), source); inline);

            let vertex = e.mem.u32(vertex_pool + POOL_HEAD);
            e.mem.set_u32(vertex + 8, x);
            e.mem.set_u32(vertex + 0xc, y);
            e.mem.set_u32(vertex + 0x10, 0xffff_fffe);
            corners[slot] = vertex;
        }
        let [vertex_a, vertex_b, vertex_c, vertex_d] = corners;
        let first = typed_call!(crate::havok::FAMILY, 0x00e2_4850, crate::havok::mesh_pools::add_link_copy(e, Ptr::new(triangle_pool), source); inline);
        e.mem.set_u16(first + 0x20, 0);
        e.mem.set_u32(first + TRIANGLE_VERTEX_1, vertex_c);
        e.mem.set_u32(first + TRIANGLE_VERTEX_0, vertex_a);
        e.mem.set_u32(first + TRIANGLE_VERTEX_2, vertex_d);
        e.mem.set_u16(first + 0x22, 0);
        let cell = triangle_hint_cell(e, first);
        e.mem.set_u32(t + 0x25c + 4 * cell, first);
        let flags = e.mem.u16(first + 0x20);
        e.mem.set_u16(first + 0x20, flags | 8);
        let second = typed_call!(crate::havok::FAMILY, 0x00e2_4850, crate::havok::mesh_pools::add_link_copy(e, Ptr::new(triangle_pool), source); inline);
        e.mem.set_u32(second + TRIANGLE_VERTEX_2, vertex_b);
        e.mem.set_u16(second + 0x22, 0);
        e.mem.set_u32(second + TRIANGLE_VERTEX_0, vertex_a);
        e.mem.set_u32(second + TRIANGLE_VERTEX_1, vertex_d);
        e.mem.set_u16(second + 0x20, 0);
        let cell = triangle_hint_cell(e, second);
        e.mem.set_u32(t + 0x25c + 4 * cell, second);
        let flags = e.mem.u16(second + 0x20);
        e.mem.set_u16(second + 0x20, flags | 8);
        e.mem.set_u32(first + TRIANGLE_LINK_0 + 4, 0);
        e.mem.set_u32(first + TRIANGLE_LINK_0, 0);
        e.mem.set_u32(second + TRIANGLE_LINK_0 + 8, 0);
        e.mem.set_u32(second + TRIANGLE_LINK_0 + 4, 0);
        e.mem.set_u32(first + TRIANGLE_LINK_0 + 8, second);
        e.mem
            .set_u32(second + TRIANGLE_LINK_0, first.wrapping_add(2));
    });
}

// Typed from 00e27ae0
pub fn read_edge_record(e: &mut Engine, this: Ptr, triangle: u32, index: u32, out: Ptr) {
    let mut records = out.addr();
    e.mem.set_u8(records, 0);
    e.mem.set_u8(records + 0x20, 0);

    e.with_stack(8, |e, pair| {
        e.mem.set_u32(pair.addr(), triangle);
        e.mem.set_u32(pair.addr() + 4, index);
        for _ in 0..2 {
            let value = typed_call!(crate::havok::FAMILY, 0x00e2_3900, crate::havok::mesh_pools::lookup_edge(e, this, pair); inline);
            if value != 0 {
                {let parameters=args![Ptr::<()>::new(records + 4), Ptr::<()>::new(value)]; e.inline_helper().call(0x00e2_3a60,&parameters).ptr::<()>()};
                e.mem.set_u8(records, 1);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00e2_7450, crate::havok::mesh_pools::erase_table_edge(e, crate::word_as(this), crate::word_as(pair)));
            }
            let current = e.mem.u32(pair.addr());
            let slot = e.mem.u32(pair.addr() + 4);
            match follow_link(e, current, slot) {
                Some(next) => {
                    e.mem.set_u32(pair.addr(), next.0);
                    e.mem.set_u32(pair.addr() + 4, next.1);
                }
                None => return,
            }
            records += 0x20;
        }
    });
}

// Typed from 00e27b50
pub fn build_projection(e: &mut Engine, this: Ptr, from: Ptr, to: Ptr, angle: f32, flag: u8) {
    let t = this.addr();
    let flag = u32::from(flag != 0);
    e.mem.set_u32(t + 0x65c, flag);
    let scale_bits = x87_store32(x87_sub(
        e.mem.f64(0x0102_9790),
        x87_add(f64::from(flag), f64::from(flag)),
    ));
    let sine_bits = {
        let st0 = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_a0a0,
            crate::crt::trig::ci_sin(e, x87_load32(angle.to_bits()))
        ))
        .st0;
        x87_store32(x87_load32(x87_store32(st0)))
    };
    let cosine_bits = {
        let st0 = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_9f70,
            crate::crt::trig::ci_cos(e, x87_load32(angle.to_bits()))
        ))
        .st0;
        x87_store32(x87_load32(x87_store32(st0)))
    };
    let (from, to) = (from.addr(), to.addr());
    let delta_x = x87_sub(x87_load32(e.mem.u32(to)), x87_m32(e.mem.u32(from)));
    let scale = x87_load32(scale_bits);
    let step_x_bits = x87_store32(x87_div(delta_x, scale));
    let delta_y = x87_sub(x87_load32(e.mem.u32(to + 4)), x87_m32(e.mem.u32(from + 4)));
    let step_y_bits = x87_store32(x87_div(delta_y, x87_load32(scale_bits)));
    let matrix = t + 0x660;
    super::ragdoll::copy_vec(e, 0x0126_a3e0, matrix);
    super::ragdoll::copy_vec(e, 0x0126_a3f0, matrix + 0x10);
    super::ragdoll::copy_vec(e, 0x0126_a400, matrix + 0x20);
    super::ragdoll::copy_vec(e, 0x0126_a410, matrix + 0x30);
    let step_x = x87_load32(step_x_bits);
    let step_y = x87_load32(step_y_bits);
    let cosine = x87_load32(cosine_bits);
    let sine = x87_load32(sine_bits);
    e.mem.set_u32(matrix, x87_store32(x87_mul(step_x, cosine)));
    e.mem
        .set_u32(matrix + 0x10, x87_store32(x87_mul(step_y, sine)));
    let origin_x = e.mem.u32(from);
    e.mem.set_u32(t + 0x690, x87_store32(x87_load32(origin_x)));
    e.mem
        .set_u32(matrix + 4, x87_store32(x87_mul(step_x, -sine)));
    e.mem
        .set_u32(t + 0x674, x87_store32(x87_mul(step_y, cosine)));
    let origin_y = e.mem.u32(from + 4);
    e.mem.set_u32(t + 0x694, x87_store32(x87_load32(origin_y)));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00de_8c50,
        crate::havok::geometry_vectors::hk_matrix4_update(
            e,
            crate::word_as(t + 0x6a0),
            crate::word_as(matrix),
            crate::word_as(0.0f32)
        )
    );
    typed_call!(crate::havok::FAMILY, 0x00e2_75d0, crate::havok::mesh_pools::triangulator_reset(e, this, 1); inline);
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e1_1530, vertex_bounds(Ptr, Ptr) -> Ptr),
        entry!(0x00e1_1570, extreme_vertex(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00e1_1670, vertex_center(Ptr, Ptr) -> Ptr),
        entry!(0x00e1_1710, mesh_set_plane(Ptr, Ptr, Ptr, Ptr, Ptr, u8) -> u8),
        entry!(0x00e1_1990, classify_vertices(Ptr, Ptr, u32) -> u32),
        entry!(0x00e1_1d80, set_vertex_channel(Ptr, u32, f32)),
        entry!(0x00e1_1e10, weighted_vertex_normals(Ptr)),
        entry!(0x00e1_22d0, triangle_edge_from_vertex(Ptr, Ptr, u32, u32)),
        entry!(0x00e1_2360, sort_by_decreasing_area(Ptr, f32)),
        entry!(0x00e1_24d0, join_free_edges(Ptr, Ptr)),
        entry!(0x00e1_26c0, mesh_append_to_geometry(Ptr, Ptr, u8)),
        entry!(0x00e1_2890, collect_triangles(Ptr, Ptr, u8)),
        entry!(0x00e1_2960, mesh_flood_fill_detached_parts(Ptr) -> i32),
        entry!(0x00e1_2bc0, substitute_vertex(Ptr, u32, u32)),
        entry!(0x00e1_2e10, remove_triangle_pair(Ptr, u32, u32, u32, u32) -> bool),
        entry!(0x00e1_3750, mesh_rebuild_convex_hull(Ptr) -> bool),
        entry!(0x00e1_3870, corner_determinant(Ptr, u32) -> f32),
        entry!(0x00e1_3f10, remove_triangle(Ptr, u32)),
        entry!(0x00e1_3fa0, mesh_normalize(Ptr, Ptr, Ptr, f32) -> f32),
        entry!(0x00e1_4160, sum_projected_distances(Ptr, Ptr, f32) -> f32),
        entry!(0x00e1_42d0, fit_plane(Ptr, Ptr) -> f32),
        entry!(0x00e1_44d0, move_toward_mesh(Ptr, f32, Ptr, Ptr, i32) -> f32),
        entry!(0x00e1_4a90, mesh_remove_orphan_vertices(Ptr) -> u32),
        entry!(0x00e1_50e0, flip_part_triangles(Ptr, u32)),
        entry!(
            0x00e1_5220,
            mesh_enumerate_triangle_overlaps(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00e1_53f0, get_loop_surface_area(Ptr) -> f32),
        entry!(0x00e1_55b0, validate_edges(Ptr, i32) -> u32),
        entry!(0x00e1_5ab0, collapse_edge(Ptr, u32, u32, u8)),
        entry!(0x00e1_5e50, mesh_rebuild_triangles_tree(Ptr)),
        entry!(0x00e1_6e50, center_on_surface(Ptr, f32, Ptr, i32) -> f32),
        entry!(0x00e1_91a0, split_edge_at_position(Ptr, Ptr, u32, u32, Ptr, u32) -> Ptr),
        entry!(0x00e1_9200, split_triangle_at_vertex(Ptr, u32, Ptr, u32) -> u32),
        entry!(0x00e1_92c0, mesh_append(Ptr, Ptr)),
        entry!(0x00e1_b750, hkgp_mesh_constructor(Ptr) -> Ptr),
        entry!(0x00e1_c5e0, mesh_clone(Ptr) -> Ptr),
        entry!(0x00e1_f360, cut_and_cap_parts(Ptr, Ptr, Ptr, Ptr, f32, f32) -> Ptr),
        entry!(
            0x00e2_1ed0,
            hkgp_mesh_triangle_shape_get_supporting_vertex(Ptr, Ptr, Ptr)
        ),
        entry!(0x00e2_2050, hkgp_mesh_collide_shape_triangle_add_leaf(Ptr, Ptr) -> f32),
        entry!(0x00e2_2320, hkgp_mesh_internals_ray_caster_add_leaf(Ptr, Ptr) -> f32),
        entry!(0x00e2_2580, hkgp_mesh_prism_policy_add_hit(Ptr, Ptr, Ptr) -> bool),
        entry!(
            0x00e2_26b0,
            hkgp_mesh_prism_shape_get_supporting_vertex(Ptr, Ptr, Ptr)
        ),
        entry!(0x00e2_27f0, hkgp_mesh_prism_shape_get_bounding_box(Ptr, Ptr) -> Ptr),
        entry!(0x00e2_2a50, sort_triangles(u32, i32, i32, u32)),
        entry!(0x00e2_2ca0, initialize_mesh_record(Ptr) -> Ptr),
        entry!(0x00e2_2de0, convex_overlap_impl_distance(u32, u32, u32, u8) -> f32),
        entry!(0x00e2_2f90, release_pool_element(Ptr, u32)),
        entry!(0x00e2_30f0, mesh_check_consistency(Ptr, u8) -> u32),
        entry!(0x00e2_3530, allocate_vertex_block(Ptr) -> u32),
        entry!(0x00e2_35d0, allocate_triangle_block(Ptr) -> u32),
        entry!(0x00e2_3670, allocate_corner_block(Ptr) -> u32),
        entry!(0x00e2_3710, allocate_link_block(Ptr) -> u32),
        entry!(0x00e2_3900, lookup_edge(Ptr, Ptr) -> u32),
        entry!(0x00e2_3df0, corner_at_vertex(Ptr, Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00e2_4140, add_vertex_copy(Ptr, Ptr) -> u32),
        entry!(0x00e2_41a0, add_triangle_copy(Ptr, Ptr) -> u32),
        entry!(0x00e2_4200, locate_grid_point(Ptr, Ptr, i32, i32) -> Ptr),
        entry!(0x00e2_4650, edge_from_vertex(Ptr, Ptr, u32, u32, u32, u32)),
        entry!(0x00e2_47c0, add_corner_copy(Ptr, Ptr)),
        entry!(0x00e2_4850, add_link_copy(Ptr, Ptr) -> u32),
        entry!(0x00e2_48b0, mesh_internals_create_ring(u32, u32) -> u32),
        entry!(0x00e2_4aa0, edge_between_grid_points(Ptr, Ptr, i32, i32, i32, i32) -> Ptr),
        entry!(0x00e2_4b70, label_regions(Ptr) -> i32),
        entry!(0x00e2_4e40, release_triangle(Ptr, u32)),
        entry!(0x00e2_4fa0, flip_until_stable(Ptr)),
        entry!(0x00e2_5570, flip_queued_edges(Ptr)),
        entry!(0x00e2_5ba0, build_edge_table(Ptr)),
        entry!(0x00e2_5cd0, append_edge_words(Ptr, Ptr, Ptr)),
        entry!(0x00e2_5f00, delete_edge_record_array(Ptr, u8) -> Ptr),
        entry!(0x00e2_5fb0, apply_edge_records(Ptr, u32, u32, Ptr)),
        entry!(0x00e2_7450, erase_table_edge(Ptr, Ptr)),
        entry!(0x00e2_75d0, triangulator_reset(Ptr, u8)),
        entry!(0x00e2_7ae0, read_edge_record(Ptr, u32, u32, Ptr)),
        entry!(0x00e2_7b50, build_projection(Ptr, Ptr, Ptr, f32, u8)),
    ]
}
