//! `NiTriShape`: constructors, RTTI, deleting destructor, triangle vertex lookup,
//! immediate render, cloning and viewer strings (`00a74410`..`00a74690`; `OnlyRenderImmediate`
//! `00a74600` lives in `draw::shapes`).

use super::helpers::{append_viewer_class_name, ni_new, ni_sized_delete};
use super::{particle_meshes, tri_based_geom};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiTriShape` vtable, RTTI, sizes and field offsets.
const TRI_SHAPE_VTABLE: u32 = 0x0109_d454;
const TRI_SHAPE_RTTI: u32 = 0x011f_4a40;
const TRI_SHAPE_SIZE: u32 = 0xc4;
const TRI_SHAPE_DATA_SIZE: u32 = 0x58;
const FIELD_MODEL_DATA: u32 = 0xb8;
const DATA_FIELD_VERTICES: u32 = 0x20;
const VERTEX_STRIDE: u32 = 12;

/// `NiRenderer` mode/flag offsets and render-shape virtual slot.
const RENDERER_MODE: u32 = 0x200;
const RENDERER_FLAG: u32 = 0x208;
const SLOT_RENDER_SHAPE: u32 = 0x1ac;

/// Unconverted `NiTriShapeData::NiTriShapeData` (`thiscall`, 9 args).
const TRI_SHAPE_DATA_CONSTRUCT: u32 = 0x00a7_b630;

// Typed from 00a74410
/// `NiTriShape::NiTriShape`: allocates and builds `NiTriShapeData`, constructs `NiTriBasedGeom` and installs vtable.
#[allow(clippy::too_many_arguments)]
pub fn construct_from_arrays(
    e: &mut Engine,
    this: Ptr,
    vertex_count: u32,
    vertices: u32,
    normals: u32,
    colors: u32,
    textures: u32,
    texture_sets: u32,
    data_flags: u32,
    triangle_count: u32,
    triangles: u32,
) -> Ptr {
    let block = ni_new(e, TRI_SHAPE_DATA_SIZE);
    let data = if block != 0 {
        e.call(
            TRI_SHAPE_DATA_CONSTRUCT,
            &args![
                block,
                vertex_count,
                vertices,
                normals,
                colors,
                textures,
                texture_sets,
                data_flags,
                triangle_count,
                triangles
            ],
        )
        .u32()
    } else {
        0
    };
    typed_call!(
        super::FAMILY,
        0x00a8_9720,
        tri_based_geom::construct(e, this, Ptr::new(data))
    );
    e.mem.set_u32(this.addr(), TRI_SHAPE_VTABLE);
    this
}

// Typed from 00a74480
/// `NiTriShape::NiTriShape_ov2`: constructs `NiTriBasedGeom` with `data` and installs the `NiTriShape` vtable.
pub fn construct_with_data(e: &mut Engine, this: Ptr, data: Ptr) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00a8_9720,
        tri_based_geom::construct(e, this, data)
    );
    e.mem.set_u32(this.addr(), TRI_SHAPE_VTABLE);
    this
}

// Typed from 00a74520
/// `NiTriShape::GetRTTI`.
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(TRI_SHAPE_RTTI)
}

// Typed from 00a74530
/// `NiTriShape` scalar deleting destructor: runs `NiTriBasedGeom` destructor and frees 0xc4 bytes if bit 0 is set.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::geometry::FAMILY,
        0x00a8_9760,
        crate::geometry::nimain_objects::tri_based_geom_destruct(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), TRI_SHAPE_SIZE);
    }
    this
}

// Typed from 00a74560
/// `NiTriShape::GetModelTriangle`: writes the three vertex pointers for `triangle` (wrapping index position in 16 bits).
pub fn get_model_triangle(
    e: &mut Engine,
    this: Ptr,
    triangle: u32,
    first: u32,
    second: u32,
    third: u32,
) {
    let data = e.mem.u32(this.addr().wrapping_add(FIELD_MODEL_DATA));
    let vertices = e.mem.u32(data.wrapping_add(DATA_FIELD_VERTICES));
    let list = typed_call!(
        crate::scene::FAMILY,
        0x00a7_b850,
        crate::scene::helpers::tri_list(e, Ptr::new(data))
    );
    let low = triangle.wrapping_mul(3).to_le_bytes();
    let start = u16::from_le_bytes([low[0], low[1]]);
    for (step, out) in [(0u16, first), (1, second), (2, third)] {
        let position = u32::from(start.wrapping_add(step));
        let index = u32::from(e.mem.u16(list.wrapping_add(position.wrapping_mul(2))));
        e.mem.set_u32(
            out,
            vertices.wrapping_add(index.wrapping_mul(VERTEX_STRIDE)),
        );
    }
}

// Typed from 00a745c0
/// `NiTriShape::RenderImmediate`: calls `NiGeometry::RenderImmediate` then dispatches renderer slot `+0x1ac` in modes 1/2 when flag byte is 1.
pub fn render_immediate(e: &mut Engine, this: Ptr, renderer: Ptr) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a8_0610,
        crate::dispatch::scene::geometry_render_immediate(e, this, renderer)
    );
    let mode = e.mem.u32(renderer.addr().wrapping_add(RENDERER_MODE));
    if (mode == 1 || mode == 2) && e.mem.u8(renderer.addr().wrapping_add(RENDERER_FLAG)) == 1 {
        e.vcall(renderer.addr(), SLOT_RENDER_SHAPE, &args![this]);
    }
}

// Typed from 00a74640
/// `NiTriShape::CreateClone`: allocates 0xc4 bytes, constructs base + vtable if non-null, then copies members.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let block = ni_new(e, TRI_SHAPE_SIZE);
    if block != 0 {
        typed_call!(
            crate::geometry::FAMILY,
            0x00a8_9740,
            crate::geometry::nimain_objects::tri_based_geom_construct(e, Ptr::new(block))
        );
        e.mem.set_u32(block, TRI_SHAPE_VTABLE);
    }
    typed_call!(
        super::FAMILY,
        0x00a9_b140,
        particle_meshes::copy_members(e, this.cast(), Ptr::new(block), cloning)
    );
    Ptr::new(block)
}

// Typed from 00a74690
/// `NiTriShape::GetViewerStrings`: appends `NiTriBasedGeom` viewer strings and the class name.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a8_97c0,
        tri_based_geom::get_viewer_strings(e, this, strings)
    );
    append_viewer_class_name(e, TRI_SHAPE_RTTI, strings);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00a7_4410,
            construct_from_arrays(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> Ptr
        ),
        entry!(0x00a7_4480, construct_with_data(Ptr, Ptr) -> Ptr),
        entry!(0x00a7_4520, get_rtti() -> Ptr),
        entry!(0x00a7_4530, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a7_4560, get_model_triangle(Ptr, u32, u32, u32, u32)),
        entry!(0x00a7_45c0, render_immediate(Ptr, Ptr)),
        entry!(0x00a7_4640, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a7_4690, get_viewer_strings(Ptr, Ptr)),
    ]
}
