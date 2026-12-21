use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `TESObjectLAND` (Xbox PDB), 0x2C bytes on the PC: `TESForm` (0x18),
    /// the `TESChildCell` vtable at +0x18, then the fields below.
    pub struct TESObjectLAND: 0x2c {
        /// `Data` (Xbox PDB, `OBJ_LAND`): the land's flags. Bit 0x01: height
        /// and normal data present; 0x02: vertex colours; 0x04: textures; 0x08: the
        /// vertex data is loaded;
        /// 0x10: set by the editor; 0x400: the data is read from the world
        /// space's land file; 0x800: the Havok MOPP code was built.
        0x1C Data: u32,
        /// `pParentCell` (Xbox PDB): the cell the land belongs to.
        0x20 pParentCell: Ptr,
        /// `spQueuedTextures` (Xbox PDB): `NiPointer<QueuedFile>` slot.
        0x24 spQueuedTextures: Ptr,
        /// `pLoadedData` (Xbox PDB): `LoadedLandData*`.
        0x28 pLoadedData: Ptr,
    }
}

layout! {
    /// What `GetCoordData` (`0053b550`) works out for a world position
    /// (0x4E bytes on the PC; the Xbox PDB has no name for it): the
    /// position relative to the land's cell corner, its quadrant (2048
    /// units), its 128-unit block, the triangle of the block that holds it
    /// and the vertex nearest to it. `QuadrantOffset*` and `BlockOffset*`
    /// are relative to the quadrant and block corners. The vector at +0x30
    /// is the position of the nearest vertex plus the cell origin.
    pub struct CoordData: 0x50 {
        /// The position minus the cell corner (x).
        0x00 CellOffsetX: f32,
        /// The position minus the cell corner (y).
        0x04 CellOffsetY: f32,
        /// The position minus the quadrant corner (x).
        0x08 QuadrantOffsetX: f32,
        /// The position minus the quadrant corner (y).
        0x0C QuadrantOffsetY: f32,
        /// `trunc(CellOffsetX / 2048)`, less one on an exact boundary.
        0x10 QuadrantColumn: i32,
        /// `trunc(CellOffsetY / 2048)`, less one on an exact boundary.
        0x14 QuadrantRow: i32,
        /// `QuadrantColumn + 2 * QuadrantRow`: the quadrant index.
        0x18 Quadrant: i32,
        /// The position minus the 128-unit block corner (x).
        0x1C BlockOffsetX: f32,
        /// The position minus the 128-unit block corner (y).
        0x20 BlockOffsetY: f32,
        /// The block column inside the quadrant.
        0x24 BlockColumn: i32,
        /// The block row inside the quadrant.
        0x28 BlockRow: i32,
        /// A copy of the quadrant index.
        0x2C QuadrantCopy: i32,
        /// The vector the nearest vertex gives (see the struct doc).
        0x30 VertexPositionX: f32,
        0x34 VertexPositionY: f32,
        0x38 VertexPositionZ: f32,
        /// The index of the nearest vertex of the quadrant.
        0x3C NearestVertex: i32,
        /// The three vertices of the triangle that holds the position.
        0x40 TriangleVertex2: i32,
        0x44 TriangleVertex0: i32,
        0x48 TriangleVertex1: i32,
        /// Set when the block's diagonal runs the other way (odd block).
        0x4C OddBlock: u8,
        /// Set for the second triangle of the block.
        0x4D SecondTriangle: u8,
    }
}

layout! {
    /// `TESObjectLAND::LoadedLandData` (Xbox PDB), 0xA4 bytes on both builds.
    pub struct LoadedLandData: 0xa4 {
        /// `ppMesh` (Xbox PDB): four `NiNode*`.
        0x00 ppMesh: Ptr,
        /// `ppVertices` (Xbox PDB): four arrays of 0x121 `NiPoint3`.
        0x04 ppVertices: Ptr,
        /// `ppNormals` (Xbox PDB): four arrays of 0x121 `NiPoint3`.
        0x08 ppNormals: Ptr,
        /// `ppColorsA` (Xbox PDB): four arrays of 0x121 `NiColorA`.
        0x0C ppColorsA: Ptr,
        /// `ppNormalsSet` (Xbox PDB).
        0x10 ppNormalsSet: Ptr,
        /// `spBorder` (Xbox PDB): `NiPointer<NiLines>` slot.
        0x14 spBorder: Ptr,
        /// `HeightExtents.x` (Xbox PDB `NiPoint2`): the lowest vertex height.
        0x18 HeightExtentsMin: f32,
        /// `HeightExtents.y` (Xbox PDB): the highest vertex height.
        0x1C HeightExtentsMax: f32,
        /// `pDefQuadTexture` (Xbox PDB): four `TESLandTexture*`.
        0x20 pDefQuadTexture: Ptr,
        /// `pQuadTextureArray` (Xbox PDB): four arrays of layer textures.
        0x30 pQuadTextureArray: Ptr,
        /// `ppPercentArrays` (Xbox PDB): four arrays of 0x121-entry opacity
        /// blocks, one per layer.
        0x40 ppPercentArrays: Ptr,
        /// `pMoppCode` (Xbox PDB): `hkpMoppCode*`.
        0x50 pMoppCode: Ptr,
        /// `pmGrassMap` (Xbox PDB): four `NiTPointerMap`s (0x10 bytes each).
        0x54 pmGrassMap: Ptr,
        /// `spLandRB` (Xbox PDB): `NiPointer<bhkRigidBody>` slot.
        0x94 spLandRB: Ptr,
        /// `iCellX` (Xbox PDB).
        0x98 iCellX: i32,
        /// `iCellY` (Xbox PDB).
        0x9C iCellY: i32,
        /// `fBaseHeight` (Xbox PDB): the mid height of the land; vertex
        /// heights are stored relative to it.
        0xA0 fBaseHeight: f32,
    }
}

const F64_2048: u32 = 0x0101_6968;

/// Constructors of the vector types: `NiPoint3(x, y, z)`, `NiPoint2(x, y)`,
/// `NiColorA(r, g, b, a)`, each returning its `this`, and the default
/// constructors the vector constructor iterator calls.
const NI_POINT3_CONSTRUCT: u32 = 0x0041_6870;

// ---- Helpers ---------------------------------------------------------------

/// `this->pLoadedData`.
pub(crate) fn loaded_data(e: &Engine, this: Ptr<TESObjectLAND>) -> Ptr<LoadedLandData> {
    e.get(this, TESObjectLAND::pLoadedData).cast()
}

/// Element `index` of an array of pointers.
pub(crate) fn element(e: &Engine, array: Ptr, index: u32) -> u32 {
    e.mem.u32(array.addr().wrapping_add(index.wrapping_mul(4)))
}

/// Reads `count` words at `at`.
fn read_words(e: &Engine, at: u32, count: u32) -> Vec<u32> {
    (0..count)
        .map(|i| e.mem.u32(at.wrapping_add(4 * i)))
        .collect()
}

/// Writes `words` at `at`.
fn write_words(e: &mut Engine, at: u32, words: &[u32]) {
    for (i, word) in words.iter().enumerate() {
        e.mem.set_u32(at.wrapping_add(4 * i as u32), *word);
    }
}

/// Copies `count` words from `from` to `to`.
fn copy_words(e: &mut Engine, from: u32, to: u32, count: u32) {
    let words = read_words(e, from, count);
    write_words(e, to, &words);
}

/// Runs a constructor of a vector type on a temporary of `size` bytes and
/// returns the words of the value it returns a pointer to.
fn construct_words(e: &mut Engine, construct: u32, size: u32, arguments: &[u32]) -> Vec<u32> {
    e.with_stack(size, |e, temporary| {
        let mut words = vec![temporary.addr()];
        words.extend_from_slice(arguments);
        let result = e.call(construct, &words).u32();
        read_words(e, result, size / 4)
    })
}

fn ni_point3(e: &mut Engine, x: f32, y: f32, z: f32) -> Vec<u32> {
    construct_words(e, NI_POINT3_CONSTRUCT, 12, &args![x, y, z])
}

// ---- Vertex, normal and colour readers --------------------------------------

/// The default `NiPoint3` of a reader written to `out`.
fn write_point3(e: &mut Engine, out: Ptr, x: f32, y: f32, z: f32) {
    let point = ni_point3(e, x, y, z);
    write_words(e, out.addr(), &point);
}
const F64_128: u32 = 0x0102_e430;

/// A float stored the way an `FSTP float` does after a sum computed in
/// extended precision.
fn sum_f32(a: f32, b: f32) -> f32 {
    (a as f64 + b as f64) as f32
}

/// The vector `(corner x + 2048, corner y + 2048, 0)` the coordinate code
/// adds to a vertex: `fn_00534080` (y) first, then `fn_00534050` (x), then
/// the `NiPoint3` constructor.
fn cell_centre_vector(e: &mut Engine, this: Ptr<TESObjectLAND>) -> Vec<u32> {
    let two_thousand = e.global::<f64>(F64_2048);
    let y = (typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_4080,
        crate::cell_refs::tesland::fn_00534080(e, crate::word_as(this))
    )
    .into_ret()
    .f64()
        + two_thousand) as f32;
    let x = (typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_4050,
        crate::cell_refs::tesland::fn_00534050(e, crate::word_as(this))
    )
    .into_ret()
    .f64()
        + two_thousand) as f32;
    ni_point3(e, x, y, 0.0)
}
const HK_ARRAY_CAPACITY: u32 = 0x0062_a100;

/// What `fn_0053e290` accumulates for one vertex: the position the
/// neighbours are asked about, the normal a neighbour gave, the running sum
/// of those normals (starting as the vertex's own) and their count.
struct NormalBlend {
    position: Ptr,
    candidate: Ptr,
    sum: Ptr,
    scale: f32,
}

/// Marks the normal of vertex `vertex` of quadrant `quadrant` as set.
fn mark_normal_set(e: &mut Engine, this: Ptr<TESObjectLAND>, quadrant: i32, vertex: i32) {
    let data = loaded_data(e, this);
    let set = e.get(data, LoadedLandData::ppNormalsSet);
    let block = element(e, set, quadrant as u32);
    e.mem.set_u8(block.wrapping_add(vertex as u32), 1);
}

/// One neighbouring land of `fn_0053e290`: asks `land` for the position and
/// normal at the vertex ([`fn_0053d2e0`]; the default normal (0, 0, 1) when
/// it has no land or does not know the position); when the land's own
/// normal there is set ([`fn_0053e210`]) it is the result and the function
/// is done (true), else the normal is added to the sum.
fn blend_land(
    e: &mut Engine,
    this: Ptr<TESObjectLAND>,
    land: u32,
    blend: &mut NormalBlend,
    quadrant: i32,
    vertex: i32,
    out: Ptr,
) -> bool {
    e.with_stack(12, |e, normal| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, normal));
        let known = land != 0
            && e.inline_helper()
                .call(
                    0x0053_d2e0,
                    &engine_core::args![
                        Ptr::<()>::new(land),
                        blend.position,
                        blend.candidate,
                        normal
                    ],
                )
                .bool();
        if !known {
            write_point3(e, blend.candidate, 0.0, 0.0, 1.0);
        }
    });
    if land != 0
        && e.inline_helper()
            .call(
                0x0053_e210,
                &engine_core::args![Ptr::<()>::new(land), blend.position],
            )
            .u8()
            != 0
    {
        copy_words(e, blend.candidate.addr(), out.addr(), 3);
        mark_normal_set(e, this, quadrant, vertex);
        return true;
    }
    typed_call!(
        crate::pathing::FAMILY,
        0x0063_c8a0,
        crate::pathing::point::add_to(
            e,
            crate::word_as(blend.sum),
            crate::word_as(blend.candidate)
        )
    );
    blend.scale = sum_f32(blend.scale, 1.0);
    false
}

/// One neighbouring quadrant of the same land: the normal of vertex
/// `neighbour_vertex` of quadrant `neighbour_quadrant`; when its "normal
/// set" flag is set it is the result (true), else it is added to the sum.
#[allow(clippy::too_many_arguments)]
fn blend_quadrant(
    e: &mut Engine,
    this: Ptr<TESObjectLAND>,
    blend: &mut NormalBlend,
    quadrant: i32,
    vertex: i32,
    out: Ptr,
    neighbour_quadrant: i32,
    neighbour_vertex: i32,
) -> bool {
    let data = loaded_data(e, this);
    let normals = e.get(data, LoadedLandData::ppNormals);
    let block = element(e, normals, neighbour_quadrant as u32);
    let at = block.wrapping_add((neighbour_vertex as u32).wrapping_mul(12));
    copy_words(e, at, blend.candidate.addr(), 3);
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_e260,
        crate::cell_refs::components::tesland_get_p_loaded_data(
            e,
            crate::word_as(this),
            crate::word_as(neighbour_quadrant),
            crate::word_as(neighbour_vertex)
        )
    )
    .into_ret()
    .u8()
        != 0
    {
        copy_words(e, blend.candidate.addr(), out.addr(), 3);
        mark_normal_set(e, this, quadrant, vertex);
        return true;
    }
    typed_call!(
        crate::pathing::FAMILY,
        0x0063_c8a0,
        crate::pathing::point::add_to(
            e,
            crate::word_as(blend.sum),
            crate::word_as(blend.candidate)
        )
    );
    blend.scale = sum_f32(blend.scale, 1.0);
    false
}

// Typed from 0053e290
/// Computes the normal of vertex `vertex` of quadrant `quadrant` on the
/// border of the land, into `out`, unless its "normal set" flag is already
/// set or `lands` (the eight neighbours of [`fn_0053d330`]) is null. The
/// normal starts as the vertex's own; every neighbour that shares the
/// vertex adds its normal: the neighbouring land across a quadrant edge
/// that lies on the land's border (`lands[6]` above quadrants 0 and 1,
/// `lands[1]` below quadrants 2 and 3, `lands[3]` left of the left column,
/// `lands[4]` right of the right column, the diagonal lands at the
/// corners), the neighbouring quadrant of the same land otherwise, and the
/// diagonal quadrant at the quadrant corners. A neighbour whose own normal
/// there is already set ends the search with that normal; if none does,
/// the sum is divided by the count (`fn_0053d280`). The flag is set at the
/// end.
pub fn fn_0053e290(
    e: &mut Engine,
    this: Ptr<TESObjectLAND>,
    quadrant: i32,
    vertex: i32,
    out: Ptr,
    lands: Ptr,
) {
    let data = loaded_data(e, this);
    let set = e.get(data, LoadedLandData::ppNormalsSet);
    let already = e
        .mem
        .u8(element(e, set, quadrant as u32).wrapping_add(vertex as u32));
    if already != 0 || lands.is_null() {
        return;
    }
    e.with_stack(12 * 5, |e, scratch| {
        let slot = |index: u32| scratch.addr() + 12 * index;
        let centre = slot(0);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, centre));
        let words = cell_centre_vector(e, this);
        write_words(e, centre, &words);
        let vertices = e.get(data, LoadedLandData::ppVertices);
        let own_vertex = element(e, vertices, quadrant as u32) + (vertex as u32).wrapping_mul(12);
        let mut blend = NormalBlend {
            position: Ptr::new(slot(1)),
            candidate: Ptr::new(slot(2)),
            sum: Ptr::new(slot(3)),
            scale: 1.0,
        };
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(own_vertex),
                crate::word_as(blend.position),
                crate::word_as(centre)
            )
        );
        typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, blend.candidate)
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, blend.sum));
        let normals = e.get(data, LoadedLandData::ppNormals);
        let own_normal = element(e, normals, quadrant as u32) + (vertex as u32).wrapping_mul(12);
        copy_words(e, own_normal, blend.sum.addr(), 3);
        let land = |e: &Engine, index: u32| e.mem.u32(lands.addr() + 4 * index);
        let (mut top, mut bottom, mut left, mut right) = (false, false, false, false);
        if quadrant < 2 && vertex < 0x11 {
            top = true;
            let neighbour = land(e, 6);
            if blend_land(e, this, neighbour, &mut blend, quadrant, vertex, out) {
                return;
            }
        } else if quadrant >= 2 && vertex >= 0x110 {
            bottom = true;
            let neighbour = land(e, 1);
            if blend_land(e, this, neighbour, &mut blend, quadrant, vertex, out) {
                return;
            }
        }
        if quadrant % 2 == 0 && vertex % 0x11 == 0 {
            left = true;
            let neighbour = land(e, 3);
            if blend_land(e, this, neighbour, &mut blend, quadrant, vertex, out) {
                return;
            }
        } else if (quadrant + 1) % 2 == 0 && (vertex + 1) % 0x11 == 0 {
            right = true;
            let neighbour = land(e, 4);
            if blend_land(e, this, neighbour, &mut blend, quadrant, vertex, out) {
                return;
            }
        }
        let corner = if left && top {
            Some(5)
        } else if right && top {
            Some(7)
        } else if left && bottom {
            Some(0)
        } else if right && bottom {
            Some(2)
        } else {
            None
        };
        if let Some(index) = corner {
            let neighbour = land(e, index);
            if blend_land(e, this, neighbour, &mut blend, quadrant, vertex, out) {
                return;
            }
        }
        let (mut up, mut down, mut left_quadrant, mut right_quadrant) =
            (false, false, false, false);
        if vertex < 0x11 && !top {
            up = true;
            if blend_quadrant(
                e,
                this,
                &mut blend,
                quadrant,
                vertex,
                out,
                quadrant - 2,
                vertex + 0x110,
            ) {
                return;
            }
        } else if vertex >= 0x110 && !bottom {
            down = true;
            if blend_quadrant(
                e,
                this,
                &mut blend,
                quadrant,
                vertex,
                out,
                quadrant + 2,
                vertex - 0x110,
            ) {
                return;
            }
        }
        if vertex % 0x11 == 0 && !left {
            left_quadrant = true;
            if blend_quadrant(
                e,
                this,
                &mut blend,
                quadrant,
                vertex,
                out,
                quadrant - 1,
                vertex + 0x10,
            ) {
                return;
            }
        } else if (vertex + 1) % 0x11 == 0 && !right {
            right_quadrant = true;
            if blend_quadrant(
                e,
                this,
                &mut blend,
                quadrant,
                vertex,
                out,
                quadrant + 1,
                vertex - 0x10,
            ) {
                return;
            }
        }
        let diagonal = if left_quadrant && up {
            Some((quadrant - 3, 0x120))
        } else if left_quadrant && down {
            Some((quadrant + 1, 0x10))
        } else if right_quadrant && up {
            Some((quadrant - 1, 0x110))
        } else if right_quadrant && down {
            Some((quadrant + 3, 0))
        } else {
            None
        };
        if let Some((neighbour_quadrant, neighbour_vertex)) = diagonal {
            if blend_quadrant(
                e,
                this,
                &mut blend,
                quadrant,
                vertex,
                out,
                neighbour_quadrant,
                neighbour_vertex,
            ) {
                return;
            }
        }
        let averaged: Ptr = Ptr::new(slot(4));
        typed_call!(
            crate::dispatch::FAMILY,
            0x0053_d280,
            crate::dispatch::math::divided(
                e,
                crate::word_as(blend.sum),
                crate::word_as(averaged),
                crate::word_as(blend.scale)
            )
        );
        copy_words(e, averaged.addr(), out.addr(), 3);
        mark_normal_set(e, this, quadrant, vertex);
    });
}

// Typed from 0053f1e0
/// The height inside the triangle `info` names: the heights of its three
/// vertices (`TriangleVertex2`, `TriangleVertex0`, `TriangleVertex1`, read
/// with [`fn_00534240`]) are `a`, `b` and `c`, `x` and `y` are the offsets
/// in the 128-unit block, and the plane through the three is evaluated:
/// for an even block, `(a - b) / 128 * x + b + (c - a) / 128 * y` (x and y
/// swapped for the second triangle); for an odd block, `(b - a) / 128 * x +
/// a + (c - a) / 128 * y` for the first triangle and `a - ((128 - x) * (a -
/// c) / 128 + (128 - y) * (a - b) / 128)` for the second. Always returns
/// true.
pub fn fn_0053f1e0(
    e: &mut Engine,
    this: Ptr<TESObjectLAND>,
    info: Ptr<CoordData>,
    out: Ptr,
) -> bool {
    // Three `NiPoint3` locals: `a` at +0, `b` at +0x0c, `c` at +0x18 (the
    // code constructs them in the order of the stack: a, b, c).
    e.with_stack(0x24, |e, frame| {
        let first = frame;
        let second = frame.byte_add(0x0c);
        let third = frame.byte_add(0x18);
        for vector in [first, second, third] {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, vector));
        }
        let quadrant = e.get(info, CoordData::Quadrant) as u32;
        let vertex_a = e.get(info, CoordData::TriangleVertex2);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_4240,
            crate::cell_refs::tesland::fn_00534240(
                e,
                crate::word_as(this),
                crate::word_as(quadrant),
                crate::word_as(vertex_a),
                crate::word_as(first)
            )
        );
        let vertex_b = e.get(info, CoordData::TriangleVertex0);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_4240,
            crate::cell_refs::tesland::fn_00534240(
                e,
                crate::word_as(this),
                crate::word_as(quadrant),
                crate::word_as(vertex_b),
                crate::word_as(second)
            )
        );
        let vertex_c = e.get(info, CoordData::TriangleVertex1);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_4240,
            crate::cell_refs::tesland::fn_00534240(
                e,
                crate::word_as(this),
                crate::word_as(quadrant),
                crate::word_as(vertex_c),
                crate::word_as(third)
            )
        );
        // 0053f24f: the heights are copied through the x87 stack (`FLD dword;
        // FSTP dword`); every step below runs on the stack in exe order,
        // rounded to the control word's precision, and only the slopes and
        // the result are stored as floats.
        let a = f64::from(x87_quiet(e.mem.f32(first.addr() + 8)));
        let b = f64::from(x87_quiet(e.mem.f32(second.addr() + 8)));
        let c = f64::from(x87_quiet(e.mem.f32(third.addr() + 8)));
        let block = e.global::<f64>(F64_128);
        let x_bits = e.get(info, CoordData::BlockOffsetX).to_bits();
        let y_bits = e.get(info, CoordData::BlockOffsetY).to_bits();
        // The offsets as `FMUL dword` operands.
        let (x, y) = (x87_m32(x_bits), x87_m32(y_bits));
        let odd = e.get(info, CoordData::OddBlock) != 0;
        let second_triangle = e.get(info, CoordData::SecondTriangle) != 0;
        // `FLD to; FSUB from; FDIV qword 128; FSTP dword`, loaded again.
        let slope = |from: f64, to: f64| {
            f64::from(f32::from_bits(x87_store32(x87_div(
                x87_sub(to, from),
                block,
            ))))
        };
        let height = if !odd {
            let s = slope(b, a);
            let t = slope(a, c);
            if !second_triangle {
                x87_add(x87_add(x87_mul(s, x), b), x87_mul(t, y))
            } else {
                x87_add(x87_add(x87_mul(s, y), b), x87_mul(t, x))
            }
        } else if !second_triangle {
            let s = slope(a, b);
            let t = slope(a, c);
            x87_add(x87_add(x87_mul(s, x), a), x87_mul(t, y))
        } else {
            let s = slope(c, a);
            let t = slope(b, a);
            // 0053f31e: `FLD dword x; FSUBR qword 128; FMUL dword s`, the
            // same for y and t, `FADDP; FSUBR dword a`.
            let across_x = x87_mul(x87_sub(block, x87_load32(x_bits)), s);
            let across_y = x87_mul(x87_sub(block, x87_load32(y_bits)), t);
            x87_sub(a, x87_add(across_x, across_y))
        };
        e.mem.set_u32(out.addr(), x87_store32(height));
        true
    })
}

// Typed from 00540bc0
/// Makes room for `size` elements in the Havok byte array `this`: when its
/// capacity (`0062a100`) is smaller, reserves (`hkArrayUtil::_reserve`) the
/// larger of twice the capacity and `size`, with element size 1.
pub fn fn_00540bc0(e: &mut Engine, this: Ptr, allocator: u32, size: i32) {
    let capacity = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_a100,
        crate::havok::arrays::word_capacity(e, crate::word_as(this))
    ))
    .i32();
    if capacity < size {
        let doubled = capacity.wrapping_shl(1);
        let wanted = if size < doubled { doubled } else { size };
        typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(this),
                crate::word_as(wanted),
                crate::word_as(1u32)
            )
        );
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0053_e290,
            fn_0053e290(Ptr<TESObjectLAND>, i32, i32, Ptr, Ptr)
        ),
        entry!(
            0x0053_f1e0,
            fn_0053f1e0(Ptr<TESObjectLAND>, Ptr<CoordData>, Ptr) -> bool
        ),
        entry!(0x0054_0bc0, fn_00540bc0(Ptr, u32, i32)),
    ]
}
