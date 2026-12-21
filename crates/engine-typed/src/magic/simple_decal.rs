use engine_core::prelude::*;
use engine_core::types::{BSSimpleArray, NiPlane, NiPoint3};
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `BSTempEffectSimpleDecal` (Xbox PDB), 0x144 bytes on PC and the Xbox;
    /// the offsets are the Xbox PDB's, checked against this unit's code.
    /// The `BSTempEffect` base (+0x00 to +0x17) belongs to another unit.
    pub struct BSTempEffectSimpleDecal: 0x144 {
        /// `bFinished` (Xbox PDB).
        0x18 bFinished: bool,
        /// `bFinalize` (Xbox PDB): the geometry is ready to be finalized.
        0x19 bFinalize: bool,
        /// `bOcclusionQuery` (Xbox PDB).
        0x1A bOcclusionQuery: bool,
        /// `pOcclusionQuery` (Xbox PDB).
        0x1C pOcclusionQuery: Ptr,
        /// `spQueryTexture` (Xbox PDB): a `NiPointer` slot.
        0x20 spQueryTexture: Ptr,
        /// `iCurrentOcclusionResult` (Xbox PDB).
        0x24 iCurrentOcclusionResult: u32,
        /// `sp3D` (Xbox PDB): a `NiPointer` slot.
        0x28 sp3D: Ptr,
        /// `bPermanent` (Xbox PDB).
        0x2C bPermanent: bool,
        /// `bValidDecal` (Xbox PDB).
        0x2D bValidDecal: bool,
        /// `bForceFade` (Xbox PDB).
        0x2E bForceFade: bool,
        /// `pTextureSet` (Xbox PDB).
        0x30 pTextureSet: Ptr,
        /// `pOrigin` (Xbox PDB): a `NiPoint3`.
        0x34 pOrigin: Inline<NiPoint3>,
        /// `pVector` (Xbox PDB): a `NiPoint3`.
        0x40 pVector: Inline<NiPoint3>,
        /// `pDecalCenter` (Xbox PDB): a `NiPoint3`.
        0x4C pDecalCenter: Inline<NiPoint3>,
        /// `pDecalNormal` (Xbox PDB): a `NiPoint3`.
        0x58 pDecalNormal: Inline<NiPoint3>,
        /// `pClippingPlanes` (Xbox PDB): six `NiPlane`s (left, right,
        /// bottom, top, front, back).
        0x64 pClippingPlanes: Inline<NiPlane>,
        /// `iDecalVertexCount` (Xbox PDB).
        0xC4 iDecalVertexCount: i32,
        /// `iDecalTriangleCount` (Xbox PDB).
        0xC8 iDecalTriangleCount: i32,
        /// `pTempVertexArray` (Xbox PDB).
        0xCC pTempVertexArray: Ptr,
        /// `pFinalVertexArray` (Xbox PDB).
        0xD0 pFinalVertexArray: Ptr,
        /// `pTempNormalArray` (Xbox PDB).
        0xD4 pTempNormalArray: Ptr,
        /// `pFinalNormalArray` (Xbox PDB).
        0xD8 pFinalNormalArray: Ptr,
        /// `pTempTexcoordArray` (Xbox PDB).
        0xDC pTempTexcoordArray: Ptr,
        /// `pFinalTexcoordArray` (Xbox PDB).
        0xE0 pFinalTexcoordArray: Ptr,
        /// `pTempColorArray` (Xbox PDB).
        0xE4 pTempColorArray: Ptr,
        /// `pFinalColorArray` (Xbox PDB).
        0xE8 pFinalColorArray: Ptr,
        /// `pTempIndexArray` (Xbox PDB).
        0xEC pTempIndexArray: Ptr,
        /// `pFinalIndexArray` (Xbox PDB).
        0xF0 pFinalIndexArray: Ptr,
        /// `pOldToNewIndexArray` (Xbox PDB): `i16` entries.
        0xF4 pOldToNewIndexArray: Ptr,
        /// `pNewIndexMap` (Xbox PDB): a `BSSimpleArray<DecalVertex *, 1024>`.
        0xF8 pNewIndexMap: Inline<BSSimpleArray>,
        /// `pParentNode` (Xbox PDB).
        0x108 pParentNode: Ptr,
        /// `spTargetNode` (Xbox PDB): a `NiPointer` slot.
        0x10C spTargetNode: Ptr,
        /// `fRotation` (Xbox PDB).
        0x114 fRotation: f32,
        /// `fWidth` (Xbox PDB).
        0x118 fWidth: f32,
        /// `fHeight` (Xbox PDB).
        0x11C fHeight: f32,
        /// `fDepth` (Xbox PDB).
        0x120 fDepth: f32,
        /// `cSubTexture` (Xbox PDB).
        0x124 cSubTexture: u8,
        /// `bUseParallaxOcclusion` (Xbox PDB).
        0x125 bUseParallaxOcclusion: bool,
        /// `fParallaxOcclusionScale` (Xbox PDB).
        0x128 fParallaxOcclusionScale: f32,
        /// `ucParallaxOcclusionMaxPasses` (Xbox PDB).
        0x12C ucParallaxOcclusionMaxPasses: u8,
        /// `bUseAlphaTesting` (Xbox PDB).
        0x12D bUseAlphaTesting: bool,
        /// `bUseAlphaBlending` (Xbox PDB).
        0x12E bUseAlphaBlending: bool,
        /// `fSpecular` (Xbox PDB).
        0x130 fSpecular: f32,
        /// `fVertexColor` (Xbox PDB): a `NiColor`, red first.
        0x134 fVertexColor: f32,
        /// Green of `fVertexColor`.
        0x138 fVertexColorGreen: f32,
        /// Blue of `fVertexColor`.
        0x13C fVertexColorBlue: f32,
        /// `bModelSpace` (Xbox PDB).
        0x140 bModelSpace: bool,
        /// `bTwoSided` (Xbox PDB).
        0x141 bTwoSided: bool,
    }
}

/// The `float` the constructor computes from the creation info's angle and
/// that `ClipMesh` and the vertex loop of `fn_0068cb60` compare against.
const CLIP_ANGLE_LIMIT: u32 = 0x0119_c29c;
/// Alignment word the scrap-heap arrays pass to `Allocate`.
const SCRAP_ALIGNMENT: u32 = 0x010a_2720;
/// Weld distance (`float`) for `DecalVertex` lookup in `fn_0068cb60`.
const WELD_DISTANCE: u32 = 0x0101_3ea4;
/// Thread scrap heap of the memory manager (`this` = manager).
const THREAD_SCRAP_HEAP: u32 = 0x00aa_42e0;
/// Scrap heap `Allocate(this = heap, size, alignment)`.
const SCRAP_ALLOCATE: u32 = 0x00aa_54a0;

type Decal = BSTempEffectSimpleDecal;

// ---- helpers -----------------------------------------------------------

/// The `NiPointer` slot at `slot`: the pointer it holds.
fn ni_pointer_get(e: &mut Engine, slot: u32) -> Ptr {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
        .into_ret()
        .ptr()
}

/// Copies `words` 32-bit words (the `MOVSD` and register copies of the code).
fn copy_words(e: &mut Engine, dest: u32, source: u32, words: u32) {
    for i in 0..words {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(dest + 4 * i, word);
    }
}
/// Constructor of a `DecalVertex` (0x10 bytes): only calls the empty
/// constructor of its point.
const DECAL_VERTEX_CONSTRUCT: u32 = 0x0062_40d0;

// Typed from 0068cb60
/// Adds one clipped polygon to the decal (no name in the engine map; called
/// by `ClipMesh`). `indices` holds `count` 32-bit entries, `-1` for a vertex
/// the clipping created and an index of the target's vertex otherwise;
/// `vertices` and `normals` are the polygon's points. Returns false when the
/// decal would reach 0x200 vertices.
///
/// The first time it allocates the five scrap-heap arrays (0x1800, 0x1800,
/// 0x1000, 0x2000 and 0x1800 bytes) and the old-to-new index array (`i16`,
/// three per triangle of the target, filled with -1). Each entry is mapped to
/// a decal vertex: an existing mapping is reused; a new clipping vertex is
/// first looked up among the created `DecalVertex`es by position (within
/// the weld distance), then appended with a new `DecalVertex`; either way a
/// new vertex gets position, normal and a colour whose alpha is
/// `max(0, (dot(decal normal, normal) / |normal| - limit) / (1 - limit))`.
/// Finally the polygon is added as a triangle fan.
pub fn fn_0068cb60(
    e: &mut Engine,
    this: Ptr<Decal>,
    count: i32,
    indices: Ptr,
    vertices: Ptr,
    normals: Ptr,
) -> bool {
    let t = this.addr();
    let mut next = e.get(this, Decal::iDecalVertexCount);
    if next + count >= 0x200 {
        return false;
    }
    if e.get(this, Decal::pTempVertexArray).is_null() {
        let manager = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1020,
            crate::draw_f::memory::memory_manager(e)
        )
        .addr();
        let heap = e.call(THREAD_SCRAP_HEAP, &args![manager]).u32();
        let alignment = e.global::<u32>(SCRAP_ALIGNMENT);
        let array = e
            .call(SCRAP_ALLOCATE, &args![heap, 0x1800u32, alignment])
            .ptr();
        e.set(this, Decal::pTempVertexArray, array);
        let array = e
            .call(SCRAP_ALLOCATE, &args![heap, 0x1800u32, alignment])
            .ptr();
        e.set(this, Decal::pTempNormalArray, array);
        let array = e
            .call(SCRAP_ALLOCATE, &args![heap, 0x1000u32, alignment])
            .ptr();
        e.set(this, Decal::pTempTexcoordArray, array);
        let array = e
            .call(SCRAP_ALLOCATE, &args![heap, 0x2000u32, alignment])
            .ptr();
        e.set(this, Decal::pTempColorArray, array);
        let array = e
            .call(SCRAP_ALLOCATE, &args![heap, 0x1800u32, alignment])
            .ptr();
        e.set(this, Decal::pTempIndexArray, array);
        let target = ni_pointer_get(e, t + Decal::spTargetNode.off);
        let triangles = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_1ff0,
            crate::cell_refs::methods::bgsdecalmanager_query_object_of_node(
                e,
                crate::word_as(target)
            )
        )
        .into_ret()
        .u16() as u32;
        let map = typed_call!(
            crate::dispatch::FAMILY,
            0x00aa_1070,
            crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(triangles * 3 * 2))
        )
        .into_ret()
        .ptr();
        e.set(this, Decal::pOldToNewIndexArray, map);
        typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(map),
                crate::word_as(0xffff_ffffu32),
                crate::word_as(triangles * 3 * 2)
            )
        );
    }
    let limit = e.global::<f32>(CLIP_ANGLE_LIMIT);
    let reciprocal = (x87_step(1.0f64) / (x87_step(1.0f64) - limit as f64)).single();

    let mut j = 0i32;
    while j < count {
        let entry = e.mem.i32(indices.addr() + 4 * j as u32);
        let source_vertex = vertices.addr() + 12 * j as u32;
        let source_normal = normals.addr() + 12 * j as u32;
        if entry == -1 {
            // Look for a vertex created before at the same position.
            let map = t + Decal::pNewIndexMap.off;
            let mut found = -1i32;
            let mut k = 0u32;
            while k < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, map)) {
                let weld = e.global::<f32>(WELD_DISTANCE);
                let slot = typed_call!(leaf::FAMILY, 0x0087_7a30, leaf::array_element(e, map, k));
                let existing = e.mem.u32(slot);
                if typed_call!(
                    crate::dispatch::FAMILY,
                    0x0049_e2f0,
                    crate::dispatch::math::points_close(
                        e,
                        crate::word_as(source_vertex),
                        crate::word_as(existing),
                        crate::word_as(weld)
                    )
                )
                .into_ret()
                .bool()
                {
                    let slot =
                        typed_call!(leaf::FAMILY, 0x0087_7a30, leaf::array_element(e, map, k));
                    let existing = e.mem.u32(slot);
                    found = e.mem.i16(existing + 0xc) as i32;
                    break;
                }
                k += 1;
            }
            if found != -1 {
                e.mem.set_i32(indices.addr() + 4 * j as u32, found);
            } else {
                let temp_vertices = e.get(this, Decal::pTempVertexArray).addr();
                copy_words(e, temp_vertices + 12 * next as u32, source_vertex, 3);
                // Through the runtime's `operator new`, which leaves the block
                // as it is: `00aa13e0` (the other objects here) reaches the same
                // heap but also clears it (0068cf8d; freed by 007b3fa0 with
                // `00401030`).
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, crate::word_as(0x10u32))
                )
                .into_ret()
                .u32();
                let created = if block == 0 {
                    0
                } else {
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x0062_40d0,
                        crate::havok::collision_listener::construct_record(
                            e,
                            crate::word_as(block)
                        )
                    )
                    .addr()
                };
                let temp_vertices = e.get(this, Decal::pTempVertexArray).addr();
                copy_words(e, created, temp_vertices + 12 * next as u32, 3);
                e.mem.set_i16(created + 0xc, next as i16);
                e.with_stack(4, |e, holder| {
                    e.mem.set_u32(holder.addr(), created);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x007c_b2e0,
                        crate::ai::components::hitdata_update_array_reserve_slot(
                            e,
                            crate::word_as(map),
                            crate::word_as(holder)
                        )
                    );
                });
                add_vertex_data(e, this, next, source_normal, limit, reciprocal);
                e.mem.set_i32(indices.addr() + 4 * j as u32, next);
                next += 1;
            }
        } else {
            let map = e.get(this, Decal::pOldToNewIndexArray).addr();
            let mapped = e.mem.i16(map + 2 * entry as u32);
            if mapped == -1 {
                let temp_vertices = e.get(this, Decal::pTempVertexArray).addr();
                copy_words(e, temp_vertices + 12 * next as u32, source_vertex, 3);
                e.mem.set_i16(map + 2 * entry as u32, next as i16);
                add_vertex_data(e, this, next, source_normal, limit, reciprocal);
                e.mem.set_i32(indices.addr() + 4 * j as u32, next);
                next += 1;
            } else {
                e.mem.set_i32(indices.addr() + 4 * j as u32, mapped as i32);
            }
        }
        j += 1;
    }

    let triangle_count = e.get(this, Decal::iDecalTriangleCount);
    let out = e.get(this, Decal::pTempIndexArray).addr() + 6 * triangle_count as u32;
    e.set(this, Decal::iDecalTriangleCount, count - 2 + triangle_count);
    let mut written = 0u32;
    let mut k = 2i32;
    while k < count {
        let first = e.mem.u16(indices.addr());
        e.mem.set_u16(out + 2 * written, first);
        written += 1;
        let previous = e.mem.u16(indices.addr() + 4 * (k as u32 - 1));
        e.mem.set_u16(out + 2 * written, previous);
        written += 1;
        let current = e.mem.u16(indices.addr() + 4 * k as u32);
        e.mem.set_u16(out + 2 * written, current);
        written += 1;
        k += 1;
    }
    e.set(this, Decal::iDecalVertexCount, next);
    true
}

/// The normal and colour of decal vertex `next` (the common tail of the
/// three vertex-creating paths of [`fn_0068cb60`]): the normal is copied,
/// the colour is the decal's `fVertexColor` with alpha
/// `max(0, (dot(decal normal, normal) / length - limit) * reciprocal)`.
fn add_vertex_data(
    e: &mut Engine,
    this: Ptr<Decal>,
    next: i32,
    source_normal: u32,
    limit: f32,
    reciprocal: f32,
) {
    let t = this.addr();
    let normals = e.get(this, Decal::pTempNormalArray).addr();
    let stored = normals + 12 * next as u32;
    copy_words(e, stored, source_normal, 3);
    let local = e.mem.alloc(12);
    copy_words(e, local, stored, 3);
    let dot = typed_call!(
        leaf::FAMILY,
        0x004b_6190,
        leaf::point3_dot(e, t + Decal::pDecalNormal.off, local)
    )
    .into_ret()
    .f64();
    let length = typed_call!(
        crate::pathing::FAMILY,
        0x0045_7990,
        crate::pathing::point::length(e, crate::word_as(local))
    )
    .into_ret()
    .f64();
    let alpha = (((x87_step(dot) / length) - limit as f64) * reciprocal as f64).single();
    e.mem.free(local);
    let alpha = if alpha > 0.0 { alpha } else { 0.0 };
    let (red, green, blue) = (
        e.get(this, Decal::fVertexColor),
        e.get(this, Decal::fVertexColorGreen),
        e.get(this, Decal::fVertexColorBlue),
    );
    let color = e.mem.alloc(16);
    let result = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_4430,
        crate::extra_data::records::color_new(
            e,
            crate::word_as(color),
            crate::word_as(red),
            crate::word_as(green),
            crate::word_as(blue),
            crate::word_as(alpha)
        )
    )
    .into_ret()
    .u32();
    let colors = e.get(this, Decal::pTempColorArray).addr();
    copy_words(e, colors + 16 * next as u32, result, 4);
    e.mem.free(color);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x0068_cb60,
        fn_0068cb60(Ptr<Decal>, i32, Ptr, Ptr, Ptr) -> bool
    )]
}
