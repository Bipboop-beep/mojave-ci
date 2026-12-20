//! BSShader: lod passes.
use super::FAMILY;
use engine_core::prelude::*;

const RENDERER_011F9508: u32 = 0x011f_9508;

const VTABLE_010BC260: u32 = 0x010b_c260;

const COLOR_011A9BD0: u32 = 0x011a_9bd0;

const SHADER_MODEL_011F91C0: u32 = 0x011f_91c0;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const DISTANT_LOD_VERTEX_010BC23C: u32 = 0x010b_c23c;

const HIGH_DETAIL_PIXEL_010B8B7C: u32 = 0x010b_8b7c;

const MACRO_BILLBOARD_010B8BA0: u32 = 0x010b_8ba0;

const MACRO_VS_2_0_010B8BC4: u32 = 0x010b_8bc4;

const MACRO_PS_2_0_010B8B74: u32 = 0x010b_8b74;

const FORMAT_LOD1_VERTEX_010BC228: u32 = 0x010b_c228;

const FORMAT_LOD1_PIXEL_010BC214: u32 = 0x010b_c214;

const FORMAT_LOD2_VERTEX_010BC200: u32 = 0x010b_c200;

const FORMAT_LOD2_PIXEL_010BC1EC: u32 = 0x010b_c1ec;

const PROFILE_VS_1_1_010A93EC: u32 = 0x010a_93ec;

const PROFILE_VS_2_0_010A93E4: u32 = 0x010a_93e4;

const LOD_FRAME_BYTES: u32 = 0x3f0;

const LOD_PATH: u32 = 0x1e4;

const LOD_NAME: u32 = 0x2e8;

const LOD_SOURCES: [ShaderSource; 6] = [
    ShaderSource {
        offset: 0xb4,
        words: &[DISTANT_LOD_VERTEX_010BC23C, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x100,
        words: &[DISTANT_LOD_VERTEX_010BC23C, MACRO_BILLBOARD_010B8BA0, 0, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x14c,
        words: &[DISTANT_LOD_VERTEX_010BC23C, MACRO_VS_2_0_010B8BC4, 0, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x198,
        words: &[
            DISTANT_LOD_VERTEX_010BC23C,
            MACRO_VS_2_0_010B8BC4,
            0,
            MACRO_BILLBOARD_010B8BA0,
            0,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x1c,
        words: &[HIGH_DETAIL_PIXEL_010B8B7C, 0, 0],
        cleared: 0x40,
    },
    ShaderSource {
        offset: 0x68,
        words: &[HIGH_DETAIL_PIXEL_010B8B7C, MACRO_PS_2_0_010B8B74, 0, 0, 0],
        cleared: 0x38,
    },
];
const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const DESTRUCT_00B79930: u32 = 0x00b7_9930;

const DESTRUCT_00B66F20: u32 = 0x00b6_6f20;

const MEMORY_MANAGER: u32 = 0x011f_6238;

use super::bs_shader::stage_release;

use super::render_targets::construct_pointer_array;

const COMPILE_VERTEX_SHADER: u32 = 0x00be_0fe0;

const COMPILE_PIXEL_SHADER: u32 = 0x00be_1750;

use super::bs_shader::pass_render_state;

use super::effect_passes::allocate_array;

use super::property::make_constant_map;

fn copy_pointer(e: &mut Engine, target: u32, source: u32) {
    let old = e.mem.u32(target);
    if old == e.mem.u32(source) {
        return;
    }
    if old != 0 {
        super::bs_shader::release_reference(e, old);
    }
    let object = e.mem.u32(source);
    e.mem.set_u32(target, object);
    if object != 0 {
        e.call(IMPORT_INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
    }
}

fn lod_compile(
    e: &mut Engine,
    this: u32,
    frame: u32,
    block: u32,
    format: u32,
    index: u32,
    profile: u32,
    pixel: bool,
) -> u32 {
    let file = e.mem.u32(frame + block);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_0c00,
        crate::shader::shader_base::make_path(
            e,
            crate::word_as(file),
            crate::word_as(frame + LOD_PATH)
        )
    );
    typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![frame + LOD_NAME, 0x104u32, format, index]); words frame + LOD_NAME, 0x104u32, format, index);
    let compile = if pixel {
        COMPILE_PIXEL_SHADER
    } else {
        COMPILE_VERTEX_SHADER
    };
    e.call(
        compile,
        &args![
            this,
            frame + LOD_PATH,
            frame + block + 4,
            profile,
            frame + LOD_NAME
        ],
    )
    .u32()
}
// Typed from 00bd4d30
pub fn create_branch_maps(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 0x34) == 0 {
        make_constant_map(e, base, 0x34, 0);
    }
    if e.mem.u32(base + 0x30) == 0 {
        make_constant_map(e, base, 0x30, 2);
    }
    copy_pointer(e, base + 0x84, base + 0x30);
    copy_pointer(e, base + 0x88, base + 0x34);
    let map = e.mem.u32(base + 0x34);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bb_2f50,
        crate::shader::tree_constants::set(e, crate::word_as(map), 0x2a)
    );
}

// Typed from 00bd4ed0
pub fn bind(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 0x28) != 0 {
        for index in 0..4 {
            let object = e.mem.u32(base + 0x7c + 4 * index);
            if object != 0 {
                e.vcall(object, 0xa0, &args![]);
            }
        }
    }
    for index in 0..2 {
        let object = e.mem.u32(base + 0x8c + 4 * index);
        if object != 0 {
            e.vcall(object, 0x88, &args![]);
        }
    }
    typed_call!(
        FAMILY,
        0x00e8_14b0,
        crate::shader::d3d_render_state_group::d3d_shader_recreate_renderer_data(
            e,
            crate::word_as(base)
        )
    );
}

// Typed from 00bd4f30
pub fn load(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    e.with_stack(LOD_FRAME_BYTES, |e, frame| {
        let frame = frame.addr();
        set_up_sources(e, frame, &LOD_SOURCES);
        let profile = typed_call!(FAMILY, 0x00b4_f380, crate::shader::manager::pixel_profile(e, crate::word_as(1u32)); words 1u32);
        if e.global::<i32>(SHADER_MODEL_011F91C0) == 1 {
            for (index, block) in [0xb4u32, 0x100].iter().enumerate() {
                let index = u32::try_from(index).unwrap();
                let shader = lod_compile(
                    e,
                    this,
                    frame,
                    *block,
                    FORMAT_LOD1_VERTEX_010BC228,
                    index,
                    PROFILE_VS_1_1_010A93EC,
                    false,
                );
                super::bs_shader::assign_pointer(e, this + 0x7c + 4 * index, shader);
            }
            let shader = lod_compile(
                e,
                this,
                frame,
                0x1c,
                FORMAT_LOD1_PIXEL_010BC214,
                0,
                profile,
                true,
            );
            super::bs_shader::assign_pointer(e, this + 0x8c, shader);
        } else {
            for (index, block) in [(2u32, 0x14cu32), (3, 0x198)] {
                let shader = lod_compile(
                    e,
                    this,
                    frame,
                    block,
                    FORMAT_LOD2_VERTEX_010BC200,
                    index,
                    PROFILE_VS_2_0_010A93E4,
                    false,
                );
                super::bs_shader::assign_pointer(e, this + 0x84 + 4 * (index - 2), shader);
            }
            let shader = lod_compile(
                e,
                this,
                frame,
                0x68,
                FORMAT_LOD2_PIXEL_010BC1EC,
                1,
                profile,
                true,
            );
            super::bs_shader::assign_pointer(e, this + 0x90, shader);
        }
    });
}

// Typed from 00bd5330
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_010BC260);
    for index in 0..4u32 {
        super::bs_shader::clear_pointer(e, base + 0x7c + 4 * index);
    }
    for index in 0..2u32 {
        super::bs_shader::clear_pointer(e, base + 0x8c + 4 * index);
    }
    let instances = e.mem.u32(base + 0x94);
    e.mem.set_u32(base + 0x98, 0);
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, instances]);
    for (offset, count, destructor) in [
        (0x8cu32, 2u32, DESTRUCT_00B66F20),
        (0x7c, 4, DESTRUCT_00B66F20),
        (0x6c, 1, DESTRUCT_00B79930),
    ] {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_5fce,
            crate::crt::runtime::eh_vector_destructor_iterator(
                e,
                crate::word_as(base + offset),
                4,
                crate::word_as(count),
                crate::word_as(destructor)
            )
        );
    }
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_0f10,
        crate::shader::shader_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00bd5490
pub fn setup_pass(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(4, |e, local| {
        let local = local.addr();
        e.mem.set_u32(local, 0);
        typed_call!(
            FAMILY,
            0x00e7_edf0,
            crate::shader::d3d_shader_declaration::create_new_stage(e, crate::word_as(local))
        );
        let stage = e.mem.u32(local);
        engine_core::typed_call!(crate::shader::FAMILY, 0x00be_0cf0, crate::shader::shader_base::setup_stage(e, crate::word_as(stage), 0, 3, 2, crate::word_as(1u32)); words stage, 0u32, 3u32, 2u32, 1u32);
        let pass = e.mem.u32(base + 0x6c);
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
        let pass = e.mem.u32(base + 0x6c);
        let texture = e.mem.u32(base + 0x7c);
        super::bs_shader::assign_pointer(e, pass + 0x5c, texture);
        let pass = e.mem.u32(base + 0x6c);
        let texture = e.mem.u32(base + 0x8c);
        super::bs_shader::assign_pointer(e, pass + 0x44, texture);
        if e.global::<i32>(SHADER_MODEL_011F91C0) >= 2 {
            let pass = e.mem.u32(base + 0x6c);
            pass_render_state(e, pass, 0x18, 10);
        }
        for (state, value) in [(0xa8u32, 7u32), (0x1b, 0), (7, 1), (0x17, 4), (0xe, 1)] {
            let pass = e.mem.u32(base + 0x6c);
            pass_render_state(e, pass, state, value);
        }
        let stage = e.mem.u32(local);
        stage_release(e, stage);
    });
}

// Typed from 00bd5670
pub fn construct(e: &mut Engine, this: Ptr, declaration: Ptr) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_2200,
        crate::shader::shader_base::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, VTABLE_010BC260);
    construct_pointer_array(e, base + 0x6c, 1, DESTRUCT_00B79930);
    construct_pointer_array(e, base + 0x7c, 4, DESTRUCT_00B66F20);
    construct_pointer_array(e, base + 0x8c, 2, DESTRUCT_00B66F20);
    for offset in (0xa0u32..=0xfc).step_by(4) {
        e.mem.set_f32(base + offset, 0.0);
    }
    e.mem.set_u32(base + 0x68, 7);
    for index in 0..4u32 {
        super::bs_shader::clear_pointer(e, base + 0x7c + 4 * index);
    }
    for index in 0..2u32 {
        super::bs_shader::clear_pointer(e, base + 0x8c + 4 * index);
    }
    super::bs_shader::assign_pointer(e, base + 0x28, declaration.addr());
    e.mem.set_f32(base + 0x70, 0.0);
    for index in 0..4u32 {
        let word = e.global::<u32>(COLOR_011A9BD0 + 4 * index);
        e.mem.set_u32(base + 0xa0 + 4 * index, word);
    }
    let count: u16 = if e.global::<i32>(SHADER_MODEL_011F91C0) < 2 {
        0x50
    } else {
        0xe4
    };
    e.mem.set_u16(base + 0x9c, count);
    let count = e.mem.u16(base + 0x9c);
    let elements = allocate_array(e, u32::from(count), 0x10);
    e.mem.set_u32(base + 0x94, elements);
    e.mem.set_u32(base + 0x98, 0);
    this
}

// Typed from 00bd5920
pub fn create(e: &mut Engine) -> Ptr {
    let renderer = e.global::<u32>(RENDERER_011F9508);
    let declaration = typed_call!(
        FAMILY,
        0x00e7_6700,
        crate::shader::d3d_xenon_decl::xenon_shader_declaration_create(
            e,
            crate::word_as(renderer),
            4,
            1
        )
    )
    .addr();
    for entry in [[0u32, 0, 0, 2, 0], [1, 5, 4, 3, 0], [2, 7, 5, 1, 0]] {
        e.vcall(declaration, 0x8c, &entry);
    }
    e.vcall(
        declaration,
        0x94,
        &args![0u32, 3u32, 6u32, 0x8000_0000u32, 0u32, 5u32, 1u32, 0u32],
    );
    e.vcall(declaration, 0xb4, &args![]);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x100)
    );
    let shader = if block != 0 {
        typed_call!(
            FAMILY,
            0x00bd_5670,
            crate::shader::lod_passes::construct(
                e,
                crate::word_as(block),
                crate::word_as(declaration)
            )
        )
        .addr()
    } else {
        0
    };
    for slot in [0x4cu32, 0x13c, 0x11c, 0x140] {
        e.vcall(shader, slot, &args![]);
    }
    e.vcall(shader, 0xc0, &args![declaration]);
    Ptr::new(shader)
}

// Typed from 00bd5a40
pub fn load_pass(e: &mut Engine, this: Ptr) -> bool {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e8_04d0,
        crate::shader::decal_passes::new_pass(e, crate::word_as(this.addr() + 0x6c))
    );
    typed_call!(FAMILY, 0x00bd_5490, setup_pass(e, this));
    true
}

use super::shader_inline::{set_up_sources, ShaderSource};
