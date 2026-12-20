//! BSShader: beam.
use super::FAMILY;
use engine_core::prelude::*;

const RENDERER_011F9508: u32 = 0x011f_9508;

const SHADER_VTABLE_010BAD98: u32 = 0x010b_ad98;

const GLOBAL_POINTER_01201FC4: u32 = 0x0120_1fc4;

const BEAM_VERTEX_010BAD80: u32 = 0x010b_ad80;

const BEAM_VSO_010BAD74: u32 = 0x010b_ad74;

const BEAM_PIXEL_010BAD60: u32 = 0x010b_ad60;

const BEAM_PSO_010BAD54: u32 = 0x010b_ad54;

const PROFILE_VS_1_1_010A93EC: u32 = 0x010a_93ec;

const BEAM_FRAME_BYTES: u32 = 0x2b4;

const BEAM_BUFFERS: ShaderBuffers = ShaderBuffers {
    name: 0xa8,
    path: 0x1ac,
};

const BEAM_RENDER_STATES: [(u32, u32); 10] = [
    (0x16, 1),
    (0xa8, 0xf),
    (0x1b, 1),
    (0x13, 5),
    (0x14, 6),
    (0xf, 0),
    (0x34, 0),
    (7, 1),
    (0x17, 4),
    (0xe, 0),
];

const WORLD_VIEW_PROJ_TRANSPOSE_010A1E50: u32 = 0x010a_1e50;

const FVARS_010AF454: u32 = 0x010a_f454;

const FOG_VERTEX_010BAF00: u32 = 0x010b_af00;

const FOG_PIXEL_010BAF40: u32 = 0x010b_af40;

const MACRO_SINGLE_PASS_010BAF34: u32 = 0x010b_af34;

const FORMAT_FOG_VERTEX_010BAEE8: u32 = 0x010b_aee8;

const FORMAT_FOG_PIXEL_010BAF1C: u32 = 0x010b_af1c;

const PROFILE_VS_2_0_010A93E4: u32 = 0x010a_93e4;

const PROFILE_VS_3_0_010A93DC: u32 = 0x010a_93dc;

const PROFILE_PS_2_A_010A93C4: u32 = 0x010a_93c4;

const PROFILE_PS_3_0_010A93B4: u32 = 0x010a_93b4;

const SECOND_SHADERS_011AD80E: u32 = 0x011a_d80e;

const FOG_EMPTY_01011584: u32 = 0x0101_1584;

const FOG_FRAME_BYTES: u32 = 0x2bc;

const FOG_BUFFERS: ShaderBuffers = ShaderBuffers {
    name: 0xb0,
    path: 0x1b4,
};

const PROPERTY_CONSTRUCT_00BC3BB0: u32 = 0x00bc_3bb0;

const RTTI_01201FB8: u32 = 0x0120_1fb8;

const LABEL_010BAD48: u32 = 0x010b_ad48;

const FLAG_LABELS: [(u32, u32); 3] = [
    (0x80, 0x010b_ad30),
    (0x100, 0x010b_ad20),
    (0x200, 0x010b_ad14),
];

const USE_PROPERTY_00654640: u32 = 0x0065_4640;

use super::shader_inline::{compile_source, set_up_sources, ShaderBuffers, ShaderSource};

use super::shader_inline::ShaderCompile;

const CONSTANT_EMPTY_NAME_01011584: u32 = 0x0101_1584;

const TLS_ALLOCATION_CONTEXT: u32 = 0x2b4;

pub(super) fn with_allocation_context<R>(
    e: &mut Engine,
    context: u32,
    f: impl FnOnce(&mut Engine) -> R,
) -> R {
    let tls = e.tls();
    let saved = e.mem.u32(tls.wrapping_add(TLS_ALLOCATION_CONTEXT));
    e.mem
        .set_u32(tls.wrapping_add(TLS_ALLOCATION_CONTEXT), context);
    let result = f(e);
    e.mem
        .set_u32(tls.wrapping_add(TLS_ALLOCATION_CONTEXT), saved);
    result
}

fn compile_fog_pair(e: &mut Engine, this: u32, frame: u32, format: u32, slot: u32, pixel: bool) {
    for index in 0..2u32 {
        if index == 1 && e.global::<u8>(SECOND_SHADERS_011AD80E) == 0 {
            continue;
        }
        let profile = e.mem.u32(frame + 0x10 + 4 * index);
        let shader = compile_source(
            e,
            this,
            frame,
            &FOG_BUFFERS,
            frame + 0x18 + 0x4c * index,
            format,
            Some(index),
            profile,
            pixel,
        );
        super::bs_shader::assign_pointer(e, this + slot + 4 * index, shader);
    }
}
// Typed from 00bc4340
pub fn create_property(e: &mut Engine) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x180)
    );
    if block == 0 {
        return 0;
    }
    e.call(PROPERTY_CONSTRUCT_00BC3BB0, &args![block]).u32()
}

// Typed from 00bc43b0
pub fn clone_property(e: &mut Engine, this: Ptr, word: u32) -> u32 {
    with_allocation_context(e, 0x28, |e| {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x180)
        );
        let made = if block != 0 {
            e.call(PROPERTY_CONSTRUCT_00BC3BB0, &args![block]).u32()
        } else {
            0
        };
        typed_call!(
            crate::dispatch::FAMILY,
            0x00bc_3db0,
            crate::dispatch::runtime_objects::hair_shader_property_update_pp_lighting_copy_members(
                e,
                crate::word_as(this),
                crate::word_as(made),
                crate::word_as(word)
            )
        );
        made
    })
}

// Typed from 00bc4460
pub fn viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00b6_90d0,
        crate::shader::lighting_textures::viewer_strings(
            e,
            crate::word_as(base),
            crate::word_as(strings)
        )
    );
    let rtti = e.global::<u32>(RTTI_01201FB8);
    let mut slot = typed_call!(
        crate::nimain::FAMILY,
        0x00a7_d330,
        crate::nimain::viewer_strings::class_name(e, crate::word_as(rtti))
    )
    .addr();
    super::property::add_viewer_string(e, strings, slot);
    let value = e.mem.u32(base + 0x17c);
    slot = typed_call!(
        crate::nimain::FAMILY,
        0x00a7_d5a0,
        crate::nimain::viewer_strings::ptr_value(
            e,
            crate::word_as(LABEL_010BAD48),
            crate::word_as(value)
        )
    )
    .addr();
    super::property::add_viewer_string(e, strings, slot);
    for (bit, label) in FLAG_LABELS {
        let set = e.mem.u32(base + 0x24) & bit != 0;
        let word = (slot & 0xffff_ff00) | u32::from(set);
        slot = typed_call!(crate::nimain::FAMILY, 0x00a7_d370, crate::nimain::viewer_strings::bool_value(e, crate::word_as(label), crate::word_as(word)); words label, word).addr();
        super::property::add_viewer_string(e, strings, slot);
    }
}

// Typed from 00bc45d0
pub fn setup_geometry(e: &mut Engine, this: Ptr, geometry: u32) -> bool {
    let result = typed_call!(
        FAMILY,
        0x00b6_7a40,
        crate::shader::lighting_textures::setup_geometry(
            e,
            crate::word_as(this),
            crate::word_as(geometry)
        )
    );
    let property = typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(
            e,
            crate::word_as(geometry),
            crate::word_as(10u32)
        )
    );
    if property != 0 {
        e.call(USE_PROPERTY_00654640, &args![geometry, property]);
    }
    result
}

// Typed from 00bc4610
pub fn clear_global(e: &mut Engine) {
    super::bs_shader::clear_pointer(e, GLOBAL_POINTER_01201FC4);
}

// Typed from 00bc4640
pub fn reset(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 0x28) != 0 {
        let object = e.mem.u32(base + 0xb8);
        e.vcall(object, 0xa0, &args![]);
        let object = e.mem.u32(base + 0xbc);
        e.vcall(object, 0x88, &args![]);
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

// Typed from 00bc4680
pub fn compile(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    e.with_stack(BEAM_FRAME_BYTES, |e, frame| {
        let frame = frame.addr();
        set_up_sources(
            e,
            frame,
            &[ShaderSource {
                offset: 0x5c,
                words: &[BEAM_VERTEX_010BAD80, 0, 0],
                cleared: 0x40,
            }],
        );
        let vertex = ShaderCompile {
            source: 0x5c,
            output: BEAM_VSO_010BAD74,
            profile: PROFILE_VS_1_1_010A93EC,
            pixel: false,
            slot: 0xb8,
        };
        let shader = compile_source(e,this,frame,&BEAM_BUFFERS,frame+vertex.source,vertex.output,None,vertex.profile,vertex.pixel);
        super::bs_shader::assign_pointer(e, this + vertex.slot, shader);
        let profile = typed_call!(FAMILY, 0x00b4_f380, crate::shader::manager::pixel_profile(e, crate::word_as(1u32)); words 1u32);
        set_up_sources(
            e,
            frame,
            &[ShaderSource {
                offset: 0x10,
                words: &[BEAM_PIXEL_010BAD60, 0, 0],
                cleared: 0x40,
            }],
        );
        let pixel = ShaderCompile {
            source: 0x10,
            output: BEAM_PSO_010BAD54,
            profile,
            pixel: true,
            slot: 0xbc,
        };
        let shader = compile_source(e,this,frame,&BEAM_BUFFERS,frame+pixel.source,pixel.output,None,pixel.profile,pixel.pixel);
        super::bs_shader::assign_pointer(e, this + pixel.slot, shader);
    });
}

// Typed from 00bc4830
pub fn construct(e: &mut Engine, this: Ptr, declaration: Ptr) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_2200,
        crate::shader::shader_base::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, SHADER_VTABLE_010BAD98);
    e.mem.set_u32(base + 0xb4, 0);
    e.mem.set_u32(base + 0xb8, 0);
    e.mem.set_u32(base + 0xbc, 0);
    e.mem.set_u32(base + 0x68, 0x10);
    e.mem.set_u8(base + 0x24, 1);
    e.mem.set_u32(base + 0x6c, 0x243);
    super::bs_shader::clear_pass(e, base + 0xb4);
    super::bs_shader::assign_pointer(e, base + 0x28, declaration.addr());
    super::bs_shader::clear_pointer(e, base + 0xb8);
    super::bs_shader::clear_pointer(e, base + 0xbc);
    e.mem.set_f32(base + 0x70, 0.0);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, crate::word_as(base + 0x74), 0, 0x40)
    );
    this
}

// Typed from 00bc49a0
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, SHADER_VTABLE_010BAD98);
    super::bs_shader::clear_pointer(e, GLOBAL_POINTER_01201FC4);
    super::bs_shader::clear_pass(e, base + 0xb4);
    super::bs_shader::clear_pointer(e, base + 0xb8);
    super::bs_shader::clear_pointer(e, base + 0xbc);
    for offset in [0xbcu32, 0xb8] {
        let held = e.mem.u32(base + offset);
        if held != 0 {
            super::bs_shader::release_reference(e, held);
        }
    }
    let pass = e.mem.u32(base + 0xb4);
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
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_0f10,
        crate::shader::shader_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00bc4af0
pub fn create(e: &mut Engine) -> Ptr {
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
    e.vcall(declaration, 0xb4, &args![]);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xc0)
    );
    let shader = if block != 0 {
        typed_call!(
            FAMILY,
            0x00bc_4830,
            crate::shader::beam::construct(e, crate::word_as(block), crate::word_as(declaration))
        )
        .addr()
    } else {
        0
    };
    for slot in [0x4cu32, 0x13c, 0x140, 0x11c] {
        e.vcall(shader, slot, &args![]);
    }
    e.vcall(shader, 0xc0, &args![declaration]);
    Ptr::new(shader)
}

// Typed from 00bc4c00
pub fn create_pass(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(4, |e, local| {
        let local = local.addr();
        e.mem.set_u32(local, 0);
        let pass = e.mem.u32(base + 0xb4);
        if pass != 0 {
            let count = e.mem.u32(pass + 0x64).wrapping_add(1);
            e.mem.set_u32(pass + 0x64, count);
        }
        if e.mem.u32(pass + 0x18) < 1 {
            typed_call!(
                FAMILY,
                0x00e7_edf0,
                crate::shader::d3d_shader_declaration::create_new_stage(e, crate::word_as(local))
            );
            let stage = e.mem.u32(local);
            engine_core::typed_call!(crate::shader::FAMILY, 0x00be_0cf0, crate::shader::shader_base::setup_stage(e, crate::word_as(stage), 0, 1, 2, crate::word_as(1u32)); words stage, 0u32, 1u32, 2u32, 1u32);
            let stage = e.mem.u32(local);
            let target = e.mem.u32(stage + 0x10);
            typed_call!(
                leaf::FAMILY,
                0x00e8_90c0,
                leaf::set_state_slot(e, target, 7u32, 0u32, 0u32, 0u32)
            );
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
        }
        let vertex = e.mem.u32(base + 0xb8);
        super::bs_shader::assign_pointer(e, pass + 0x5c, vertex);
        let pixel = e.mem.u32(base + 0xbc);
        super::bs_shader::assign_pointer(e, pass + 0x44, pixel);
        for (state, value) in BEAM_RENDER_STATES {
            super::bs_shader::pass_render_state(e, pass, state, value);
        }
        let stage = e.mem.u32(local);
        super::bs_shader::stage_release(e, stage);
        let left = e.mem.u32(pass + 0x64).wrapping_sub(1);
        e.mem.set_u32(pass + 0x64, left);
        if left == 0 {
            typed_call!(
                FAMILY,
                0x00e8_0190,
                crate::shader::d3d_pass::delete_or_recycle(e, crate::word_as(pass))
            );
        }
    });
}

// Typed from 00bc4ea0
pub fn setup(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    if e.mem.u32(base + 0xb4) == 0 {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e8_04d0,
            crate::shader::decal_passes::new_pass(e, crate::word_as(base + 0xb4))
        );
    }
    typed_call!(FAMILY, 0x00bc_4c00, create_pass(e, this));
    true
}

// Typed from 00bc4ed0
pub fn create_maps(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 0x34) == 0 {
        super::property::make_constant_map(e, base, 0x34, 0);
        super::property::add_constant_entry(
            e,
            base,
            0x34,
            [
                WORLD_VIEW_PROJ_TRANSPOSE_010A1E50,
                0x2000_0009,
                0,
                0,
                4,
                0,
                0,
                0,
                0,
                0,
            ],
        );
        super::property::add_constant_entry(
            e,
            base,
            0x34,
            [
                FVARS_010AF454,
                0x1000_0009,
                0,
                4,
                4,
                CONSTANT_EMPTY_NAME_01011584,
                0x40,
                4,
                base + 0x74,
                0,
            ],
        );
    }
    if e.mem.u32(base + 0x30) == 0 {
        super::property::make_constant_map(e, base, 0x30, 2);
    }
}

// Typed from 00bc5070
pub fn load_fog_vertex(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    e.with_stack(FOG_FRAME_BYTES, |e, frame| {
        let frame = frame.addr();
        e.mem.set_u32(frame + 0x10, PROFILE_VS_2_0_010A93E4);
        e.mem.set_u32(frame + 0x14, PROFILE_VS_3_0_010A93DC);
        set_up_sources(
            e,
            frame,
            &[
                ShaderSource {
                    offset: 0x18,
                    words: &[FOG_VERTEX_010BAF00, 0],
                    cleared: 0x44,
                },
                ShaderSource {
                    offset: 0x64,
                    words: &[FOG_VERTEX_010BAF00, 0],
                    cleared: 0x44,
                },
            ],
        );
        compile_fog_pair(e, this, frame, FORMAT_FOG_VERTEX_010BAEE8, 0x78, false);
    });
}

// Typed from 00bc51a0
pub fn load_fog_pixel(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    e.with_stack(FOG_FRAME_BYTES, |e, frame| {
        let frame = frame.addr();
        e.mem.set_u32(frame + 0x10, PROFILE_PS_2_A_010A93C4);
        e.mem.set_u32(frame + 0x14, PROFILE_PS_3_0_010A93B4);
        set_up_sources(
            e,
            frame,
            &[
                ShaderSource {
                    offset: 0x18,
                    words: &[FOG_PIXEL_010BAF40, 0],
                    cleared: 0x44,
                },
                ShaderSource {
                    offset: 0x64,
                    words: &[
                        FOG_PIXEL_010BAF40,
                        MACRO_SINGLE_PASS_010BAF34,
                        FOG_EMPTY_01011584,
                        0,
                    ],
                    cleared: 0x3c,
                },
            ],
        );
        compile_fog_pair(e, this, frame, FORMAT_FOG_PIXEL_010BAF1C, 0x80, true);
    });
}

// Typed from 00bc52f0
pub fn bind_fog_passes(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for index in 0..3 {
        let pass = e.mem.u32(base + 0x6c + 4 * index);
        e.vcall(base, 0x128, &args![pass]);
    }
}
