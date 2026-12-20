//! BSShader: frond.
use super::FAMILY;
use engine_core::prelude::*;

const TLS_CONTEXT: u32 = 0x2b4;

const CONTEXT_SHADER_5: u32 = 0x1f;

const RENDERER_011F9508: u32 = 0x011f_9508;

const VTABLE_010BBEB8: u32 = 0x010b_beb8;

const FROND_VERTEX_010BBE9C: u32 = 0x010b_be9c;

const FROND_PIXEL_010BBE84: u32 = 0x010b_be84;

const MACRO_FOG_010AECE0: u32 = 0x010a_ece0;

const MACRO_PT_010B9174: u32 = 0x010b_9174;

const FROND_EMPTY_01011584: u32 = 0x0101_1584;

const FORMAT_FROND_VERTEX_010BBE74: u32 = 0x010b_be74;

const FORMAT_FROND2_PIXEL_010BBE60: u32 = 0x010b_be60;

const FORMAT_FROND_PIXEL_010BBE50: u32 = 0x010b_be50;

const PROFILE_VS_1_1_010A93EC: u32 = 0x010a_93ec;

const SHADER_MODEL_011F91C0: u32 = 0x011f_91c0;

const FROND_FRAME_BYTES: u32 = 0x3f0;

const FROND_BUFFERS: ShaderBuffers = ShaderBuffers {
    name: 0x2e8,
    path: 0x1e4,
};

const FROND_SOURCES: [ShaderSource; 6] = [
    ShaderSource {
        offset: 0x1c,
        words: &[FROND_VERTEX_010BBE9C, 0, 0],
        cleared: 0x40,
    },
    ShaderSource {
        offset: 0x68,
        words: &[
            FROND_VERTEX_010BBE9C,
            MACRO_FOG_010AECE0,
            FROND_EMPTY_01011584,
            0,
            0,
        ],
        cleared: 0x38,
    },
    ShaderSource {
        offset: 0xb4,
        words: &[
            FROND_VERTEX_010BBE9C,
            MACRO_PT_010B9174,
            FROND_EMPTY_01011584,
            0,
            0,
        ],
        cleared: 0x38,
    },
    ShaderSource {
        offset: 0x100,
        words: &[
            FROND_VERTEX_010BBE9C,
            MACRO_PT_010B9174,
            FROND_EMPTY_01011584,
            MACRO_FOG_010AECE0,
            FROND_EMPTY_01011584,
            0,
            0,
        ],
        cleared: 0x30,
    },
    ShaderSource {
        offset: 0x14c,
        words: &[FROND_PIXEL_010BBE84, 0, 0],
        cleared: 0x40,
    },
    ShaderSource {
        offset: 0x198,
        words: &[
            FROND_PIXEL_010BBE84,
            MACRO_FOG_010AECE0,
            FROND_EMPTY_01011584,
            0,
            0,
        ],
        cleared: 0x38,
    },
];

const DESTRUCT_00B66F20: u32 = 0x00b6_6f20;

use super::bs_shader::stage_release;

use super::render_targets::construct_pointer_array;

// Typed from 00bd2730
pub fn load(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    e.with_stack(FROND_FRAME_BYTES, |e, frame| {
        let frame = frame.addr();
        set_up_sources(e, frame, &FROND_SOURCES);
        for index in 0..4u32 {
            compile_indexed_or_clear(
                e,
                this,
                frame,
                &FROND_BUFFERS,
                0x1c + 0x4c * index,
                this + 0x6c + 4 * index,
                FORMAT_FROND_VERTEX_010BBE74,
                index,
                PROFILE_VS_1_1_010A93EC,
                false,
            );
        }
        let profile = typed_call!(FAMILY, 0x00b4_f380, crate::shader::manager::pixel_profile(e, crate::word_as(1u32)); words 1u32);
        let format = if e.global::<i32>(SHADER_MODEL_011F91C0) >= 2 {
            FORMAT_FROND2_PIXEL_010BBE60
        } else {
            FORMAT_FROND_PIXEL_010BBE50
        };
        for index in 0..2u32 {
            compile_indexed_or_clear(
                e,
                this,
                frame,
                &FROND_BUFFERS,
                0x14c + 0x4c * index,
                this + 0x7c + 4 * index,
                format,
                index,
                profile,
                true,
            );
        }
    });
}

// Typed from 00bd2b60
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(FAMILY, 0x00be_2200, super::shader_base::construct(e, this));
    e.mem.set_u32(base, VTABLE_010BBEB8);
    construct_pointer_array(e, base + 0x6c, 4, DESTRUCT_00B66F20);
    construct_pointer_array(e, base + 0x7c, 2, DESTRUCT_00B66F20);
    e.mem.set_u32(base + 0x84, 0);
    for offset in (0x88u32..=0xa4).step_by(4) {
        e.mem.set_f32(base + offset, 0.0);
    }
    e.mem.set_u32(base + 0x68, 8);
    this
}

// Typed from 00bd2c40
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_010BBEB8);
    for index in 0..4u32 {
        super::bs_shader::clear_pointer(e, base + 0x6c + 4 * index);
    }
    for index in 0..2u32 {
        super::bs_shader::clear_pointer(e, base + 0x7c + 4 * index);
    }
    let pass = e.mem.u32(base + 0x84);
    if pass != 0 {
        let left = e.mem.u32(pass + 0x64).wrapping_sub(1);
        e.mem.set_u32(pass + 0x64, left);
        if left == 0 {
            typed_call!(
                FAMILY,
                0x00e8_0190,
                crate::shader::d3d_pass::delete_or_recycle(e, crate::word_as(pass))
            );
        }
    }
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base + 0x7c),
            4,
            crate::word_as(2u32),
            crate::word_as(DESTRUCT_00B66F20)
        )
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base + 0x6c),
            4,
            crate::word_as(4u32),
            crate::word_as(DESTRUCT_00B66F20)
        )
    );
    typed_call!(FAMILY, 0x00be_0f10, super::shader_base::destroy(e, this));
}

// Typed from 00bd2d50
pub fn load_pass(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let slot = base + 0x84;
    typed_call!(
        FAMILY,
        0x00e8_04d0,
        super::decal_passes::new_pass(e, Ptr::new(slot))
    );
    e.with_stack(4, |e, local| {
        let local = local.addr();
        typed_call!(
            FAMILY,
            0x00e7_edf0,
            crate::shader::d3d_shader_declaration::create_new_stage(e, crate::word_as(local))
        );
        let stage = e.mem.u32(local);
        typed_call!(
            FAMILY,
            0x00be_0cf0,
            super::shader_base::setup_stage(e, Ptr::new(stage), 0, 3, 2, true)
        );
        let pass = e.mem.u32(slot);
        let stage = e.mem.u32(local);
        let position = e.mem.u32(pass + 0x14);
        typed_call!(
            FAMILY,
            0x00e8_02b0,
            crate::shader::d3d_pass::set_stage(
                e,
                crate::word_as(pass),
                crate::word_as(position),
                crate::word_as(stage)
            )
        );
        let pass = e.mem.u32(slot);
        let vertex = e.mem.u32(base + 0x6c);
        super::bs_shader::assign_pointer(e, pass + 0x5c, vertex);
        let pass = e.mem.u32(slot);
        let pixel = e.mem.u32(base + 0x7c);
        super::bs_shader::assign_pointer(e, pass + 0x44, pixel);
        let stage = e.mem.u32(local);
        stage_release(e, stage);
    });
}

// Typed from 00bd2e70
pub fn create(e: &mut Engine) -> Ptr {
    let tls = e.tls();
    let saved_context = e.mem.u32(tls.wrapping_add(TLS_CONTEXT));
    e.mem
        .set_u32(tls.wrapping_add(TLS_CONTEXT), CONTEXT_SHADER_5);
    let renderer = e.global::<u32>(RENDERER_011F9508);
    let declaration = typed_call!(
        FAMILY,
        0x00e7_6700,
        crate::shader::d3d_xenon_decl::xenon_shader_declaration_create(
            e,
            crate::word_as(renderer),
            5,
            1
        )
    )
    .addr();
    for entry in [
        [0u32, 0, 0, 2, 0],
        [1, 3, 3, 2, 0],
        [2, 5, 4, 3, 0],
        [3, 7, 5, 1, 0],
    ] {
        e.vcall(declaration, 0x8c, &entry);
    }
    e.vcall(
        declaration,
        0x94,
        &args![0u32, 4u32, 8u32, 0x8000_0000u32, 3u32, 2u32, 0u32, 0u32],
    );
    e.vcall(declaration, 0xb4, &args![]);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xa8)
    );
    let shader = if block != 0 {
        typed_call!(
            FAMILY,
            0x00bd_2b60,
            crate::shader::frond::construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    e.vcall(shader, 0x4c, &args![]);
    e.vcall(shader, 0x13c, &args![]);
    typed_call!(
        FAMILY,
        0x00bd_2d50,
        crate::shader::frond::load_pass(e, crate::word_as(shader))
    );
    e.vcall(shader, 0x11c, &args![]);
    e.vcall(shader, 0xc0, &args![declaration]);
    e.mem.set_u32(tls.wrapping_add(TLS_CONTEXT), saved_context);
    Ptr::new(shader)
}

use super::shader_inline::{compile_indexed_or_clear, set_up_sources, ShaderBuffers, ShaderSource};
