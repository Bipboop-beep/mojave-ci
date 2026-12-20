//! BSShader: volume fog.
use super::FAMILY;
use engine_core::prelude::*;

const RENDERER_011F9508: u32 = 0x011f_9508;

const VOLUMETRIC_FOG_VTABLE_010BAF60: u32 = 0x010b_af60;

const DESTRUCT_00B79930: u32 = 0x00b7_9930;

const DESTRUCT_00B66F20: u32 = 0x00b6_6f20;

// Typed from 00bc5320
pub fn reset(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VOLUMETRIC_FOG_VTABLE_010BAF60);
    for offset in [0x78u32, 0x7c, 0x80, 0x84] {
        super::bs_shader::clear_pointer(e, base + offset);
    }
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base + 0x80),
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
            crate::word_as(base + 0x78),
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
            crate::word_as(3u32),
            crate::word_as(DESTRUCT_00B79930)
        )
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_0f10,
        crate::shader::shader_base::destroy(e, crate::word_as(this))
    );
}

// Typed from 00bc58a0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_2200,
        crate::shader::shader_base::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, VOLUMETRIC_FOG_VTABLE_010BAF60);
    super::render_targets::construct_pointer_array(e, base + 0x6c, 3, DESTRUCT_00B79930);
    super::render_targets::construct_pointer_array(e, base + 0x78, 2, DESTRUCT_00B66F20);
    super::render_targets::construct_pointer_array(e, base + 0x80, 2, DESTRUCT_00B66F20);
    for offset in (0x88u32..=0xa4).step_by(4) {
        e.mem.set_f32(base + offset, 0.0);
    }
    e.mem.set_u32(base + 0x68, 0x13);
    this
}

// Typed from 00bc59b0
pub fn create(e: &mut Engine) -> Ptr {
    let renderer = e.global::<u32>(RENDERER_011F9508);
    let declaration = typed_call!(
        FAMILY,
        0x00e7_6700,
        crate::shader::d3d_xenon_decl::xenon_shader_declaration_create(
            e,
            crate::word_as(renderer),
            2,
            1
        )
    )
    .addr();
    e.vcall(declaration, 0x8c, &args![0u32, 0u32, 0u32, 2u32, 0u32]);
    e.vcall(declaration, 0xb4, &args![]);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xa8)
    );
    let shader = if block != 0 {
        typed_call!(
            FAMILY,
            0x00bc_58a0,
            crate::shader::volume_fog::construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    for slot in [0x4cu32, 0x13c, 0x148, 0x11c] {
        e.vcall(shader, slot, &args![]);
    }
    e.vcall(shader, 0xc0, &args![declaration]);
    Ptr::new(shader)
}
