//! `NiTriShapeData::CalculateNormals` (`00a8ed40`) and `NiTriStripsData::CalculateNormals`
//! (`00a8ab40`): per-thread x87 triangle cross products, normalization (`00525340`) and vertex
//! normal accumulation in the exe's exact operand order.

use super::helpers::low_u16;
use super::layout::NiPoint3;
use super::point3_xenon;
use crate::native::{directed_rounding, float_precision, Main24, Real};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// Geometry-data field offsets shared by `NiTriShapeData` and `NiTriStripsData`.
const VERTEX_COUNT_OFFSET: u32 = 0x08;
const VERTICES_OFFSET: u32 = 0x20;
const NORMALS_OFFSET: u32 = 0x24;
const VERTEX_STRIDE: u32 = 12;

/// `NiTriShapeData` triangle-list and shared-normal fields, plus active-count vtable slots.
const TRI_LIST_OFFSET: u32 = 0x48;
const SHARED_NORMALS_OFFSET: u32 = 0x4c;
const SHARED_NORMALS_SIZE_OFFSET: u32 = 0x50;
const SHARED_NORMAL_ENTRY_SIZE: u32 = 8;
const SLOT_ACTIVE_VERTICES: u32 = 0x90;
const SLOT_ACTIVE_TRIANGLES: u32 = 0xa8;

/// `NiTriStripsData` strip fields.
const STRIPS_OFFSET: u32 = 0x44;
const STRIP_LENGTHS_OFFSET: u32 = 0x48;
const STRIP_LISTS_OFFSET: u32 = 0x4c;

/// Dirty flag bit passed to `NiGeometryData::MarkAsChanged` for normals.
const NORMAL_MASK: u32 = 2;

/// Operand order of one x87 normal accumulation: stored float first (`FLD` + `FADD`/`FADDP`)
/// or triangle-normal component first (`FLD STi` + `FADD dword`).
#[derive(Clone, Copy)]
enum AddOrder {
    StoredFirst,
    ComponentFirst,
}

fn edge_diff<R: Real>(minuend: u32, subtrahend: u32) -> u32 {
    (R::load(minuend) - R::load(subtrahend)).store()
}

fn compute_triangle_normal<R: Real>(
    e: &mut Engine,
    base: u32,
    first: u16,
    second: u16,
    third: u16,
) -> [R; 3] {
    let vertices = e.mem.u32(base + VERTICES_OFFSET);
    let v = |e: &Engine, index: u16, axis: u32| {
        e.mem
            .u32(vertices.wrapping_add(u32::from(index) * VERTEX_STRIDE + axis * 4))
    };
    let a = [0u32, 1, 2].map(|axis| edge_diff::<R>(v(e, second, axis), v(e, first, axis)));
    let b = [0u32, 1, 2].map(|axis| edge_diff::<R>(v(e, third, axis), v(e, second, axis)));
    let (ax, ay, az) = (R::load(a[0]), R::load(a[1]), R::load(a[2]));
    let (bx, by, bz) = (R::load(b[0]), R::load(b[1]), R::load(b[2]));
    e.with_stack(VERTEX_STRIDE, |e, local| {
        let n = local.addr();
        e.mem.set_u32(n, (bz * ay - by * az).store());
        e.mem.set_u32(n + 4, (az * bx - bz * ax).store());
        e.mem.set_u32(n + 8, (ax * by - bx * ay).store());
        typed_call!(
            crate::forms::FAMILY,
            0x0052_5340,
            crate::forms::impact_records::normalize_direction(e, local)
        );
        [0u32, 4, 8].map(|offset| R::load(e.mem.u32(n + offset)))
    })
}

fn add_normal<R: Real>(e: &mut Engine, at: u32, normal: [R; 3], order: [AddOrder; 3]) {
    for (axis, (value, form)) in normal.into_iter().zip(order).enumerate() {
        let slot = at.wrapping_add(u32::try_from(axis).unwrap_or(0) * 4);
        let stored = R::load(e.mem.u32(slot));
        let sum = match form {
            AddOrder::StoredFirst => stored + value,
            AddOrder::ComponentFirst => value + stored,
        };
        e.mem.set_u32(slot, sum.store());
    }
}

fn add_to_shared<R: Real>(
    e: &mut Engine,
    base: u32,
    vertex: u32,
    normal: [R; 3],
    order: [AddOrder; 3],
) {
    let entry = e
        .mem
        .u32(base + SHARED_NORMALS_OFFSET)
        .wrapping_add(vertex * SHARED_NORMAL_ENTRY_SIZE);
    let mut count = e.mem.u16(entry);
    let mut at = e.mem.u32(entry + 4);
    if count == 0 {
        return;
    }
    at = at.wrapping_add(u32::from(count) * 2);
    loop {
        let index = u32::from(e.mem.u16(at.wrapping_sub(2)));
        let normals = e.mem.u32(base + NORMALS_OFFSET);
        at = at.wrapping_sub(2);
        count = count.wrapping_sub(1);
        add_normal(
            e,
            normals.wrapping_add(index * VERTEX_STRIDE),
            normal,
            order,
        );
        if count == 0 {
            break;
        }
    }
}

fn finish_normals(e: &mut Engine, this: Ptr, count: u16) {
    let normals = e.mem.u32(this.addr() + NORMALS_OFFSET);
    typed_call!(
        super::FAMILY,
        0x00a7_e960,
        point3_xenon::unitize_vectors(
            e,
            Ptr::<NiPoint3>::new(normals),
            i32::from(count),
            VERTEX_STRIDE
        )
    );
    typed_call!(
        crate::particles::FAMILY,
        0x00a6_7090,
        crate::particles::data::mark_as_changed(e, this, NORMAL_MASK)
    );
}

fn tri_shape_calculate_normals_in<R: Real>(e: &mut Engine, this: Ptr) {
    use AddOrder::{ComponentFirst, StoredFirst};
    let base = this.addr();
    typed_call!(
        crate::geometry::FAMILY,
        0x00a6_69f0,
        crate::geometry::lifecycle::create_normals(e, this, 1)
    );
    let triangles = low_u16(e.vcall(base, SLOT_ACTIVE_TRIANGLES, &args![]).u32());
    let mut cursor = e.mem.u32(base + TRI_LIST_OFFSET);
    let mut remaining = u32::from(triangles);
    while remaining != 0 {
        let first = e.mem.u16(cursor);
        let second = e.mem.u16(cursor.wrapping_add(2));
        let third = e.mem.u16(cursor.wrapping_add(4));
        cursor = cursor.wrapping_add(6);
        let normal = compute_triangle_normal::<R>(e, base, first, second, third);
        let entry = |e: &Engine, index: u16| {
            e.mem
                .u32(base + NORMALS_OFFSET)
                .wrapping_add(u32::from(index) * VERTEX_STRIDE)
        };
        let at = entry(e, first);
        add_normal(e, at, normal, [StoredFirst, ComponentFirst, StoredFirst]);
        let at = entry(e, second);
        add_normal(e, at, normal, [StoredFirst, ComponentFirst, StoredFirst]);
        let at = entry(e, third);
        add_normal(e, at, normal, [StoredFirst, StoredFirst, ComponentFirst]);
        if e.mem.u32(base + SHARED_NORMALS_OFFSET) != 0
            && e.mem.u16(base + SHARED_NORMALS_SIZE_OFFSET) == e.mem.u16(base + VERTEX_COUNT_OFFSET)
        {
            add_to_shared(
                e,
                base,
                u32::from(first),
                normal,
                [StoredFirst, StoredFirst, StoredFirst],
            );
            add_to_shared(
                e,
                base,
                u32::from(second),
                normal,
                [ComponentFirst, StoredFirst, ComponentFirst],
            );
            add_to_shared(
                e,
                base,
                u32::from(third),
                normal,
                [StoredFirst, ComponentFirst, StoredFirst],
            );
        }
        remaining -= 1;
    }
    let count = low_u16(e.vcall(base, SLOT_ACTIVE_VERTICES, &args![]).u32());
    finish_normals(e, this, count);
}

fn tri_strips_calculate_normals_in<R: Real>(e: &mut Engine, this: Ptr) {
    use AddOrder::{ComponentFirst, StoredFirst};
    let base = this.addr();
    typed_call!(
        crate::geometry::FAMILY,
        0x00a6_69f0,
        crate::geometry::lifecycle::create_normals(e, this, 1)
    );
    let mut cursor = e.mem.u32(base + STRIP_LISTS_OFFSET);
    let mut strip = 0u32;
    while low_u16(strip) < e.mem.u16(base + STRIPS_OFFSET) {
        let length_at = u32::from(low_u16(strip)) * 2;
        let mut j = 2u32;
        while low_u16(j)
            < e.mem.u16(
                e.mem
                    .u32(base + STRIP_LENGTHS_OFFSET)
                    .wrapping_add(length_at),
            )
        {
            let index = |e: &Engine, back: u32| {
                let at = cursor
                    .wrapping_add(u32::from(low_u16(j)) * 2)
                    .wrapping_sub(back * 2);
                e.mem.u16(at)
            };
            let first = index(e, 2);
            let (second, third) = if j & 1 == 0 {
                (index(e, 1), index(e, 0))
            } else {
                (index(e, 0), index(e, 1))
            };
            if first != second && second != third && third != first {
                let normal = compute_triangle_normal::<R>(e, base, first, second, third);
                let normals = e.mem.u32(base + NORMALS_OFFSET);
                let entry = |idx: u16| normals.wrapping_add(u32::from(idx) * VERTEX_STRIDE);
                add_normal(e, entry(first), normal, [StoredFirst; 3]);
                add_normal(e, entry(second), normal, [StoredFirst; 3]);
                add_normal(e, entry(third), normal, [ComponentFirst; 3]);
            }
            j = j.wrapping_add(1);
        }
        let length = u32::from(
            e.mem.u16(
                e.mem
                    .u32(base + STRIP_LENGTHS_OFFSET)
                    .wrapping_add(length_at),
            ),
        );
        strip = strip.wrapping_add(1);
        cursor = cursor.wrapping_add(length * 2);
    }
    let count = e.mem.u16(base + VERTEX_COUNT_OFFSET);
    finish_normals(e, this, count);
}

// Typed from 00a8ab40
pub fn tri_strips_calculate_normals(e: &mut Engine, this: Ptr) {
    if float_precision() || directed_rounding() {
        tri_strips_calculate_normals_in::<Main24>(e, this);
    } else {
        tri_strips_calculate_normals_in::<f64>(e, this);
    }
}

// Typed from 00a8ed40
pub fn tri_shape_calculate_normals(e: &mut Engine, this: Ptr) {
    if float_precision() || directed_rounding() {
        tri_shape_calculate_normals_in::<Main24>(e, this);
    } else {
        tri_shape_calculate_normals_in::<f64>(e, this);
    }
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a8_ab40, tri_strips_calculate_normals(Ptr)),
        entry!(0x00a8_ed40, tri_shape_calculate_normals(Ptr)),
    ]
}
