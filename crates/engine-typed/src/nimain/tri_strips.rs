//! `NiTriStrips`: constructors, RTTI, immediate rendering, cloning, model triangle lookup and
//! viewer strings.

use super::helpers::{append_viewer_class_name, ni_new};
use super::layout::NiParticleMeshes;
use super::{particle_meshes, tri_based_geom};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiTriStrips` vtable, RTTI record and sizes.
const TRI_STRIPS_VTABLE: u32 = 0x0109_cd44;
const TRI_STRIPS_RTTI: u32 = 0x011f_4a20;
const TRI_STRIPS_SIZE: u32 = 0xc4;
const TRI_STRIPS_DATA_SIZE: u32 = 0x50;

/// Renderer immediate-mode fields and draw slot.
const RENDERER_FRAME_STATE_OFFSET: u32 = 0x200;
const RENDERER_TARGET_ACTIVE_OFFSET: u32 = 0x208;
const RENDERER_RENDER_TRI_STRIPS_SLOT: u32 = 0x1b0;

/// Geometry / geometry-data offsets and triangle-index slot for `GetModelTriangle`.
const MODEL_DATA_OFFSET: u32 = 0xb8;
const DATA_VERTICES_OFFSET: u32 = 0x20;
const DATA_TRIANGLE_INDICES_SLOT: u32 = 0xac;
const VERTEX_STRIDE: u32 = 12;

// Typed from 00a71c40
#[allow(clippy::too_many_arguments)]
pub fn construct_with_arrays(
    e: &mut Engine,
    this: Ptr,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
    word_6: u32,
    word_7: u32,
    word_8: u32,
    word_9: u32,
    word_10: u32,
    word_11: u32,
) -> Ptr {
    let block = ni_new(e, TRI_STRIPS_DATA_SIZE);
    let data = if block != 0 {
        typed_call!(
            crate::geometry::FAMILY,
            0x00a7_5dc0,
            crate::geometry::nimain_objects::tri_strips_data_construct(
                e,
                Ptr::new(block),
                word_1,
                word_2,
                word_3,
                word_4,
                word_5,
                word_6,
                word_7,
                word_8,
                word_9,
                word_10,
                word_11
            )
        )
    } else {
        Ptr::NULL
    };
    typed_call!(
        super::FAMILY,
        0x00a8_9720,
        tri_based_geom::construct(e, this, data)
    );
    e.mem.set_u32(this.addr(), TRI_STRIPS_VTABLE);
    this
}

// Typed from 00a71cc0
pub fn construct_with_data(e: &mut Engine, this: Ptr, data: Ptr) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00a8_9720,
        tri_based_geom::construct(e, this, data)
    );
    e.mem.set_u32(this.addr(), TRI_STRIPS_VTABLE);
    this
}

// Typed from 00a71d20
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(TRI_STRIPS_RTTI)
}

// Typed from 00a71d30
pub fn render_immediate(e: &mut Engine, this: Ptr, renderer: Ptr) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a8_0610,
        crate::dispatch::scene::geometry_render_immediate(e, this, renderer)
    );
    let mode = e
        .mem
        .u32(renderer.addr().wrapping_add(RENDERER_FRAME_STATE_OFFSET));
    if (mode == 1 || mode == 2)
        && e.mem
            .u8(renderer.addr().wrapping_add(RENDERER_TARGET_ACTIVE_OFFSET))
            == 1
    {
        e.vcall(
            renderer.addr(),
            RENDERER_RENDER_TRI_STRIPS_SLOT,
            &args![this],
        );
    }
}

// Typed from 00a71db0
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let clone = ni_new(e, TRI_STRIPS_SIZE);
    if clone != 0 {
        typed_call!(
            crate::geometry::FAMILY,
            0x00a8_9740,
            crate::geometry::nimain_objects::tri_based_geom_construct(e, Ptr::new(clone))
        );
        e.mem.set_u32(clone, TRI_STRIPS_VTABLE);
    }
    typed_call!(
        super::FAMILY,
        0x00a9_b140,
        particle_meshes::copy_members(
            e,
            Ptr::<NiParticleMeshes>::new(this.addr()),
            Ptr::new(clone),
            cloning
        )
    );
    Ptr::new(clone)
}

// Typed from 00a71e00
pub fn get_model_triangle(
    e: &mut Engine,
    this: Ptr,
    triangle: u32,
    first: u32,
    second: u32,
    third: u32,
) {
    let data = e.mem.u32(this.addr() + MODEL_DATA_OFFSET);
    let vertices = e.mem.u32(data + DATA_VERTICES_OFFSET);
    e.with_stack(12, |e, frame| {
        let slot = frame.addr();
        e.mem.set_u32(slot, triangle);
        e.vcall(
            data,
            DATA_TRIANGLE_INDICES_SLOT,
            &args![triangle, slot, slot + 4, slot + 8],
        );
        for (index_slot, out) in [(slot, first), (slot + 4, second), (slot + 8, third)] {
            let index = u32::from(e.mem.u16(index_slot));
            e.mem
                .set_u32(out, vertices.wrapping_add(index * VERTEX_STRIDE));
        }
    });
}

// Typed from 00a71e70
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a8_97c0,
        tri_based_geom::get_viewer_strings(e, this, strings)
    );
    append_viewer_class_name(e, TRI_STRIPS_RTTI, strings);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00a7_1c40,
            construct_with_arrays(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32)
                -> Ptr
        ),
        entry!(0x00a7_1cc0, construct_with_data(Ptr, Ptr) -> Ptr),
        entry!(0x00a7_1d20, get_rtti() -> Ptr),
        entry!(0x00a7_1d30, render_immediate(Ptr, Ptr)),
        entry!(0x00a7_1db0, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a7_1e00, get_model_triangle(Ptr, u32, u32, u32, u32)),
        entry!(0x00a7_1e70, get_viewer_strings(Ptr, Ptr)),
    ]
}
