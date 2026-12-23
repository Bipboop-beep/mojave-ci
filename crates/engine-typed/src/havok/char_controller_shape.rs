//! `bhkCharControllerShape` (`bhkcharcontrollershape.obj`): the shape's `GetAabb`, its RTTI,
//! the Havok-shape size, `Init` and the constructor from a Cinfo.
//!
//! `bhkCharControllerShape` (0x14 bytes) is a `bhkConvexVerticesShape`: the Havok shape at
//! `+8`, the Cinfo at `+0xC`. The Cinfo (`hkConvexVerticesShapeCinfo`, 0x20 bytes) keeps the
//! radius at `+4`, the vertices pointer and count at `+8`/`+0xC` and the plane equations at
//! `+0x14`.
//!
//! **Threads.** Shapes are built and queried on the main thread and the Havok threads:
//! [`Threads::Both`] as the family. **Floats.** `GetAabb` is SSE (`f32` lane by lane, the
//! destination's NaN winning, [`engine_core::sse`]); the radius moved through the x87 stack is
//! quieted with [`x87_quiet_bits`].

use super::blend_controller::enter_scope;
use super::blend_controller::leave_scope;
use engine_core::ptr::Ptr;
use engine_core::sse::{add, sub};
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, layout, typed_call, Engine};

use super::FAMILY;

/// The base constructor of the 0x10-byte serializable part (`00c87c30`).
/// Constructor of the Havok convex vertices shape (`00d59bd0`, thiscall on the new block, three
/// stack words: the strided vertices record, the plane equations array, the radius).
/// Reference count decrement of a Havok object (`00c905b0`).
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
/// Vtables of the chain of base classes the constructor steps through and the object counters
/// it raises; the vtable of the shape and the vtable of its Havok shape.
const BASE_VTABLE_A: u32 = 0x0103_0bf4;
const BASE_VTABLE_B: u32 = 0x0103_0b0c;
const BASE_VTABLE_C: u32 = 0x0103_0a24;
const CONVEX_VERTICES_VTABLE: u32 = 0x010c_a924;
const CHAR_CONTROLLER_SHAPE_VTABLE: u32 = 0x010c_b4ac;
const CHAR_CONTROLLER_HAVOK_VTABLE: u32 = 0x010c_b45c;
const BASE_COUNT_A: u32 = 0x0126_80f8;
const BASE_COUNT_B: u32 = 0x0126_8274;
const BASE_COUNT_C: u32 = 0x0126_8250;
const CONVEX_VERTICES_COUNT: u32 = 0x0126_869c;
/// The shape's RTTI constant (`GetRTTI`).
const CHAR_CONTROLLER_SHAPE_RTTI: u32 = 0x0126_86e8;
/// The size of the Havok shape `Init` allocates.
const HAVOK_SHAPE_SIZE: u32 = 0x70;
layout! {
    /// `bhkCharControllerShape` (a `bhkConvexVerticesShape`, Xbox PDB, 0x14 bytes).
    pub struct BhkCharControllerShape: 0x14 {
        /// `phkObject` (Xbox PDB): the Havok shape.
        0x08 phkObject: Ptr,
        /// `pInfo` (Xbox PDB).
        0x0C pInfo: Ptr,
    }
}

layout! {
    /// `hkConvexVerticesShapeCinfo` (Xbox PDB, 0x20 bytes).
    pub struct HkConvexVerticesShapeCinfo: 0x20 {
        /// `m_userData` (Xbox PDB).
        0x00 m_userData: i32,
        /// `m_radius` (Xbox PDB).
        0x04 m_radius: f32,
        /// `m_vertices.m_data` (Xbox PDB).
        0x08 m_vertices: Ptr,
        /// `m_vertices.m_size` (Xbox PDB).
        0x0C m_numVertices: i32,
        /// `m_planeEquations.m_data` (Xbox PDB).
        0x14 m_planeEquations: Ptr,
    }
}

// Typed from 00cd7d10
pub fn fn_00cd7d10(_e: &mut Engine, _this: Ptr, _unused_0: u32, _unused_1: u32) -> u32 {
    HAVOK_SHAPE_SIZE
}

// Typed from 00cd7d20
/// `hkCharControllerShape::getAabb`: with the transform column `+0x30` of `other` and of `this`
/// summed into the centre and `radius` added to the half extents at `this + 0x20`, writes
/// `centre - extents` to `out[0..4]` and `extents + centre` to `out[4..8]`. SSE, lane by lane,
/// each operation keeping its destination's NaN.
pub fn hk_char_controller_shape_get_aabb(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
    radius: f32,
    out: Ptr,
) {
    for lane in 0..4u32 {
        let centre = add(
            e.mem.f32(other.addr() + 0x30 + 4 * lane),
            e.mem.f32(this.addr() + 0x30 + 4 * lane),
        );
        let extent = add(radius, e.mem.f32(this.addr() + 0x20 + 4 * lane));
        e.mem.set_f32(out.addr() + 4 * lane, sub(centre, extent));
        e.mem
            .set_f32(out.addr() + 0x10 + 4 * lane, add(extent, centre));
    }
}

// Typed from 00cd7f20
/// `bhkCharControllerShape::GetRTTI`: takes no arguments and returns the constant `012686e8`.
pub fn bhk_char_controller_shape_get_r_t_t_i(_e: &mut Engine) -> u32 {
    CHAR_CONTROLLER_SHAPE_RTTI
}

// Typed from 00cd7d60
/// `bhkCharControllerShape::Init`, `(cinfo)`: inside the `TLS + 0x2b4 = 0x10` scope, allocates
/// the 0x70-byte Havok shape from the memory router's allocator (virtual slot 4) with its
/// 16-bit size stored at `+4` and constructs it (`00d59bd0`) on a local strided-vertices record
/// (the Cinfo's vertices data and count, stride 0x10), the Cinfo's plane equations (`+0x14`)
/// and the radius (`+4`). The shape gets the vtable `010cb45c`, goes to `SethkObject` (virtual
/// `+0x8c`), loses the construction's reference (`00c905b0`), and `PostInit` (virtual `+0xbc`)
/// runs with the Cinfo.
pub fn bhk_char_controller_shape_init(
    e: &mut Engine,
    this: Ptr<BhkCharControllerShape>,
    cinfo: Ptr<HkConvexVerticesShapeCinfo>,
) {
    let scope = enter_scope(e);
    let vertices = e.get(cinfo, HkConvexVerticesShapeCinfo::m_vertices).addr();
    let vertex_count = e.get(cinfo, HkConvexVerticesShapeCinfo::m_numVertices);
    let router = typed_call!(FAMILY, 0x00c8_5750, super::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![HAVOK_SHAPE_SIZE]).u32();
    e.mem
        .set_u16(block + 4, crate::crt::low_half(HAVOK_SHAPE_SIZE));
    let radius = x87_quiet_bits(e.mem.u32(cinfo.addr() + 4));
    e.with_stack(0xc, |e, strided| {
        e.mem.set_u32(strided.addr(), vertices);
        e.mem.set_u32(strided.addr() + 4, vertex_count as u32);
        e.mem.set_u32(strided.addr() + 8, 0x10);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d5_9bd0, crate::havok::convex_geometry::hkpconvexverticesshape_service::hkp_convex_vertices_shape_ctor(e,crate::word_as(block),crate::word_as(strided),crate::word_as(cinfo.addr() + 0x14),crate::word_as(radius)));
    });
    e.mem.set_u32(block, CHAR_CONTROLLER_HAVOK_VTABLE);
    e.vcall(this.addr(), 0x8c, &args![block]);
    e.call(REMOVE_REFERENCE, &args![block]);
    e.vcall(this.addr(), 0xbc, &args![cinfo]);
    leave_scope(e, scope);
}

// Typed from 00cd7e80
pub fn fn_00cd7e80(
    e: &mut Engine,
    this: Ptr<BhkCharControllerShape>,
    cinfo: Ptr<HkConvexVerticesShapeCinfo>,
) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr() + 0xc, 0);
    e.mem.set_u32(this.addr() + 0x10, 0);
    for (vtable, counter) in [
        (BASE_VTABLE_A, BASE_COUNT_A),
        (BASE_VTABLE_B, BASE_COUNT_B),
        (BASE_VTABLE_C, BASE_COUNT_C),
        (CONVEX_VERTICES_VTABLE, CONVEX_VERTICES_COUNT),
    ] {
        e.mem.set_u32(this.addr(), vtable);
        let count = e.mem.u32(counter);
        e.mem.set_u32(counter, count.wrapping_add(1));
    }
    e.mem.set_u32(this.addr(), CHAR_CONTROLLER_SHAPE_VTABLE);
    typed_call!(
        FAMILY,
        0x00cd_7d60,
        bhk_char_controller_shape_init(e, this, cinfo)
    );
    let count = e.mem.u32(CONVEX_VERTICES_COUNT);
    e.mem.set_u32(CONVEX_VERTICES_COUNT, count.wrapping_add(1));
    this.cast()
}
