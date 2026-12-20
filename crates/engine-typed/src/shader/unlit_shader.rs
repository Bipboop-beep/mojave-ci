//! The unlit shader chooses one of twelve vertex declarations and builds thirty passes.

use super::{
    bs_shader::{
        assign_pointer, clear_pass, clear_pointer, pass_render_state, release_reference,
        stage_release,
    },
    property::{add_constant_entry, make_constant_map},
    shader_inline::{compile_source, set_up_sources, ShaderBuffers, ShaderSource},
    FAMILY,
};
use crate::crt;
use engine_core::prelude::*;
const RENDERER: u32 = 0x011f_9508;

const DECLARATIONS: [(u32, &[[u32; 5]]); 12] = [
    (2, &[[0, 0, 0, 2, 0], [1, 7, 5, 1, 0]]),
    (2, &[[0, 0, 0, 2, 0], [1, 5, 4, 4, 0]]),
    (3, &[[0, 0, 0, 2, 0], [1, 5, 4, 4, 0], [2, 7, 5, 1, 0]]),
    (3, &[[0, 0, 0, 2, 0], [1, 1, 3, 2, 0], [2, 7, 5, 1, 0]]),
    (3, &[[0, 0, 0, 2, 0], [1, 1, 3, 2, 0], [2, 5, 4, 4, 0]]),
    (
        4,
        &[
            [0, 0, 0, 2, 0],
            [1, 1, 3, 2, 0],
            [2, 5, 4, 4, 0],
            [3, 7, 5, 1, 0],
        ],
    ),
    (
        4,
        &[
            [0, 0, 0, 2, 0],
            [1, 1, 1, 3, 0],
            [2, 2, 2, 4, 0],
            [3, 7, 5, 1, 0],
        ],
    ),
    (
        4,
        &[
            [0, 0, 0, 2, 0],
            [1, 1, 1, 3, 0],
            [2, 2, 2, 4, 0],
            [3, 5, 4, 4, 0],
        ],
    ),
    (
        5,
        &[
            [0, 0, 0, 2, 0],
            [1, 1, 1, 3, 0],
            [2, 2, 2, 4, 0],
            [3, 5, 4, 4, 0],
            [4, 7, 5, 1, 0],
        ],
    ),
    (
        5,
        &[
            [0, 0, 0, 2, 0],
            [1, 1, 1, 3, 0],
            [2, 2, 2, 4, 0],
            [3, 1, 3, 2, 0],
            [4, 7, 5, 1, 0],
        ],
    ),
    (
        5,
        &[
            [0, 0, 0, 2, 0],
            [1, 1, 1, 3, 0],
            [2, 2, 2, 4, 0],
            [3, 1, 3, 2, 0],
            [4, 5, 4, 4, 0],
        ],
    ),
    (
        6,
        &[
            [0, 0, 0, 2, 0],
            [1, 1, 1, 3, 0],
            [2, 2, 2, 4, 0],
            [3, 1, 3, 2, 0],
            [4, 5, 4, 4, 0],
            [5, 7, 5, 1, 0],
        ],
    ),
];

// Typed from 00bc93c0
pub fn create(e: &mut Engine) -> Ptr {
    let made = DECLARATIONS.map(|(count, _)| {
        let renderer = e.global::<u32>(RENDERER);
        typed_call!(
            FAMILY,
            0x00e7_6700,
            super::d3d_xenon_decl::xenon_shader_declaration_create(e, Ptr::new(renderer), count, 1)
        )
        .addr()
    });
    for (declaration, (_, entries)) in made.iter().zip(DECLARATIONS) {
        for entry in entries {
            e.vcall(*declaration, 0x8c, entry);
        }
        e.vcall(*declaration, 0xb4, &args![]);
    }
    let block = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, 0x1b4));
    let shader = if block != 0 {
        typed_call!(
            FAMILY,
            0x00bc_8f80,
            construct(
                e,
                Ptr::new(block),
                Ptr::new(made[0]),
                Ptr::new(made[1]),
                Ptr::new(made[2]),
                Ptr::new(made[3]),
                Ptr::new(made[4]),
                Ptr::new(made[5]),
                Ptr::new(made[6]),
                Ptr::new(made[7]),
                Ptr::new(made[8]),
                Ptr::new(made[9]),
                Ptr::new(made[10]),
                Ptr::new(made[11])
            )
        )
        .addr()
    } else {
        0
    };
    e.vcall(shader, 0x4c, &args![]);
    typed_call!(FAMILY, 0x00bc_5c40, load_shaders(e, Ptr::new(shader)));
    typed_call!(FAMILY, 0x00bc_77e0, load_passes(e, Ptr::new(shader)));
    e.vcall(shader, 0x11c, &args![]);
    e.vcall(shader, 0xc0, &args![made[0]]);
    Ptr::new(shader)
}

const NO_LIGHTING_VTABLE: u32 = 0x010b_b230;
const DEFAULT_COLOUR: u32 = 0x011a_9be0;
const MATERIAL_COLOUR: u32 = 0x0120_2010;

// Typed from 00bc8f80
#[allow(clippy::too_many_arguments)]
pub fn construct(
    e: &mut Engine,
    this: Ptr,
    declaration_0: Ptr,
    declaration_1: Ptr,
    declaration_2: Ptr,
    declaration_3: Ptr,
    declaration_4: Ptr,
    declaration_5: Ptr,
    declaration_6: Ptr,
    declaration_7: Ptr,
    declaration_8: Ptr,
    declaration_9: Ptr,
    declaration_10: Ptr,
    declaration_11: Ptr,
) -> Ptr {
    let declarations = [
        declaration_0,
        declaration_1,
        declaration_2,
        declaration_3,
        declaration_4,
        declaration_5,
        declaration_6,
        declaration_7,
        declaration_8,
        declaration_9,
        declaration_10,
        declaration_11,
    ];
    let base = this.addr();
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_2200,
        crate::shader::shader_base::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, NO_LIGHTING_VTABLE);
    for (offset, count, destructor) in [
        (0x6c, 30u32, 0x00b7_9930u32),
        (0xe4, 28, 0x00b6_6f20),
        (0x154, 7, 0x00b6_6f20),
    ] {
        e.call(
            0x00ec_782f,
            &args![base + offset, 4u32, count, 0x00b5_4620u32, destructor],
        );
    }
    for index in 0..12u32 {
        e.mem.set_u32(base + 0x184 + 4 * index, 0);
    }
    e.mem.set_u32(base + 0x68, 0x16);
    for (index, declaration) in (0..12u32).zip(declarations) {
        assign_pointer(e, base + 0x184 + 4 * index, declaration.addr());
    }
    for word in [0u32, 8, 4, 0xc] {
        let value = e.global::<u32>(DEFAULT_COLOUR + word);
        e.set_global::<u32>(MATERIAL_COLOUR + word, value);
    }
    e.mem.set_u32(base + 0x170, 0);
    this
}

const NL_VERTEX_SOURCE: u32 = 0x010b_b20c;
const PARTICLE_VERTEX_SOURCE: u32 = 0x010b_b1e0;
const WATERFOG_VERTEX_SOURCE: u32 = 0x010b_b1a8;
const NL_PIXEL_SOURCE: u32 = 0x010b_b178;
const WATERFOG_PIXEL_SOURCE: u32 = 0x010b_b148;
const MACRO_TEX: u32 = 0x010a_ecac;
const MACRO_VC: u32 = 0x010a_ed64;
const MACRO_FALLOFF: u32 = 0x010b_b204;
const MACRO_SKIN: u32 = 0x010a_ec10;
const MACRO_PSYS_SUBTEX: u32 = 0x010b_b1d4;
const MACRO_PSYS_STRIP: u32 = 0x010b_b1c8;
const MACRO_TEXCOORD: u32 = 0x010a_e930;
const MACRO_PREMULT_ALPHA: u32 = 0x010b_b168;
const MACRO_ALPHATESTING: u32 = 0x010a_ef00;
const NL_EMPTY_STRING: u32 = 0x0101_1584;
const VERTEX_NAME_FORMAT: u32 = 0x010b_b198;
const PROFILE_VS_2_0: u32 = 0x010a_93e4;
const NL_PROFILE_PS_2_A: u32 = 0x010a_93c4;
const PIXEL_OUTPUTS: [u32; 7] = [
    0x010b_b138,
    0x010b_b124,
    0x010b_b110,
    0x010b_b0fc,
    0x010b_b0ec,
    0x010b_b0dc,
    0x010b_b0cc,
];
const NL_FRAME_BYTES: u32 = 0xc90;
const NL_BUFFERS: ShaderBuffers = ShaderBuffers {
    name: 0xb88,
    path: 0xa84,
};
const NL_VERTEX_BLOCKS: [ShaderSource; 28] = [
    ShaderSource {
        offset: 0x19c,
        words: &[NL_VERTEX_SOURCE, MACRO_TEX, NL_EMPTY_STRING, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x1e8,
        words: &[NL_VERTEX_SOURCE, MACRO_VC, NL_EMPTY_STRING, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x234,
        words: &[
            NL_VERTEX_SOURCE,
            MACRO_TEX,
            NL_EMPTY_STRING,
            MACRO_VC,
            NL_EMPTY_STRING,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x280,
        words: &[NL_VERTEX_SOURCE, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x2cc,
        words: &[
            NL_VERTEX_SOURCE,
            MACRO_TEX,
            NL_EMPTY_STRING,
            MACRO_FALLOFF,
            NL_EMPTY_STRING,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x318,
        words: &[
            NL_VERTEX_SOURCE,
            MACRO_VC,
            NL_EMPTY_STRING,
            MACRO_FALLOFF,
            NL_EMPTY_STRING,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x364,
        words: &[
            NL_VERTEX_SOURCE,
            MACRO_TEX,
            NL_EMPTY_STRING,
            MACRO_VC,
            NL_EMPTY_STRING,
            MACRO_FALLOFF,
            NL_EMPTY_STRING,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x3b0,
        words: &[NL_VERTEX_SOURCE, MACRO_FALLOFF, NL_EMPTY_STRING, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x3fc,
        words: &[
            NL_VERTEX_SOURCE,
            MACRO_TEX,
            NL_EMPTY_STRING,
            MACRO_SKIN,
            NL_EMPTY_STRING,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x448,
        words: &[
            NL_VERTEX_SOURCE,
            MACRO_VC,
            NL_EMPTY_STRING,
            MACRO_SKIN,
            NL_EMPTY_STRING,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x494,
        words: &[
            NL_VERTEX_SOURCE,
            MACRO_TEX,
            NL_EMPTY_STRING,
            MACRO_VC,
            NL_EMPTY_STRING,
            MACRO_SKIN,
            NL_EMPTY_STRING,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x4e0,
        words: &[NL_VERTEX_SOURCE, MACRO_SKIN, NL_EMPTY_STRING, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x52c,
        words: &[
            NL_VERTEX_SOURCE,
            MACRO_TEX,
            NL_EMPTY_STRING,
            MACRO_FALLOFF,
            NL_EMPTY_STRING,
            MACRO_SKIN,
            NL_EMPTY_STRING,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x578,
        words: &[
            NL_VERTEX_SOURCE,
            MACRO_VC,
            NL_EMPTY_STRING,
            MACRO_FALLOFF,
            NL_EMPTY_STRING,
            MACRO_SKIN,
            NL_EMPTY_STRING,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x5c4,
        words: &[
            NL_VERTEX_SOURCE,
            MACRO_TEX,
            NL_EMPTY_STRING,
            MACRO_VC,
            NL_EMPTY_STRING,
            MACRO_FALLOFF,
            NL_EMPTY_STRING,
            MACRO_SKIN,
            NL_EMPTY_STRING,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ],
        cleared: 0x0,
    },
    ShaderSource {
        offset: 0x610,
        words: &[
            NL_VERTEX_SOURCE,
            MACRO_FALLOFF,
            NL_EMPTY_STRING,
            MACRO_SKIN,
            NL_EMPTY_STRING,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x65c,
        words: &[PARTICLE_VERTEX_SOURCE, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x6a8,
        words: &[
            PARTICLE_VERTEX_SOURCE,
            MACRO_PSYS_SUBTEX,
            NL_EMPTY_STRING,
            0,
        ],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x6f4,
        words: &[PARTICLE_VERTEX_SOURCE, MACRO_PSYS_STRIP, NL_EMPTY_STRING, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x740,
        words: &[
            PARTICLE_VERTEX_SOURCE,
            MACRO_PSYS_STRIP,
            NL_EMPTY_STRING,
            MACRO_PSYS_SUBTEX,
            NL_EMPTY_STRING,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x78c,
        words: &[WATERFOG_VERTEX_SOURCE, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x7d8,
        words: &[WATERFOG_VERTEX_SOURCE, MACRO_TEXCOORD, NL_EMPTY_STRING, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x824,
        words: &[WATERFOG_VERTEX_SOURCE, MACRO_VC, NL_EMPTY_STRING, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x870,
        words: &[
            WATERFOG_VERTEX_SOURCE,
            MACRO_VC,
            NL_EMPTY_STRING,
            MACRO_TEXCOORD,
            NL_EMPTY_STRING,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x8bc,
        words: &[WATERFOG_VERTEX_SOURCE, MACRO_SKIN, NL_EMPTY_STRING, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x908,
        words: &[
            WATERFOG_VERTEX_SOURCE,
            MACRO_TEXCOORD,
            NL_EMPTY_STRING,
            MACRO_SKIN,
            NL_EMPTY_STRING,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x954,
        words: &[
            WATERFOG_VERTEX_SOURCE,
            MACRO_VC,
            NL_EMPTY_STRING,
            MACRO_SKIN,
            NL_EMPTY_STRING,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x9a0,
        words: &[
            WATERFOG_VERTEX_SOURCE,
            MACRO_VC,
            NL_EMPTY_STRING,
            MACRO_TEXCOORD,
            NL_EMPTY_STRING,
            MACRO_SKIN,
            NL_EMPTY_STRING,
            0,
        ],
        cleared: 0x2c,
    },
];
const NL_PIXEL_BLOCKS: [ShaderSource; 7] = [
    ShaderSource {
        offset: 0xb8,
        words: &[NL_PIXEL_SOURCE, MACRO_TEX, NL_EMPTY_STRING, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x150,
        words: &[NL_PIXEL_SOURCE, MACRO_VC, NL_EMPTY_STRING, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x6c,
        words: &[
            NL_PIXEL_SOURCE,
            MACRO_TEX,
            NL_EMPTY_STRING,
            MACRO_VC,
            NL_EMPTY_STRING,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x20,
        words: &[
            NL_PIXEL_SOURCE,
            MACRO_PREMULT_ALPHA,
            NL_EMPTY_STRING,
            MACRO_TEX,
            NL_EMPTY_STRING,
            MACRO_VC,
            NL_EMPTY_STRING,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0xa38,
        words: &[NL_PIXEL_SOURCE, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x9ec,
        words: &[WATERFOG_PIXEL_SOURCE, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x104,
        words: &[
            WATERFOG_PIXEL_SOURCE,
            MACRO_ALPHATESTING,
            NL_EMPTY_STRING,
            0,
        ],
        cleared: 0x3c,
    },
];

// Typed from 00bc5c40
pub fn load_shaders(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(NL_FRAME_BYTES, |e, frame| {
        let frame = frame.addr();
        set_up_sources(e, frame, &NL_VERTEX_BLOCKS);
        for (index, block) in (0u32..).zip(NL_VERTEX_BLOCKS) {
            let source = frame + block.offset;
            if e.mem.u32(source) == 0 {
                continue;
            }
            let shader = compile_source(
                e,
                base,
                frame,
                &NL_BUFFERS,
                source,
                VERTEX_NAME_FORMAT,
                Some(index),
                PROFILE_VS_2_0,
                false,
            );
            assign_pointer(e, base + 0xe4 + 4 * index, shader);
        }
        set_up_sources(e, frame, &NL_PIXEL_BLOCKS);
        for (index, (block, output)) in (0u32..).zip(NL_PIXEL_BLOCKS.into_iter().zip(PIXEL_OUTPUTS))
        {
            let shader = compile_source(
                e,
                base,
                frame,
                &NL_BUFFERS,
                frame + block.offset,
                output,
                None,
                NL_PROFILE_PS_2_A,
                true,
            );
            assign_pointer(e, base + 0x154 + 4 * index, shader);
        }
    });
}

const NO_LIGHTING_PASSES: [(u32, bool, u32, u32, bool); 30] = [
    (0x6c, true, 0xe4, 0x154, false),
    (0x70, true, 0xec, 0x15c, false),
    (0x74, false, 0xe8, 0x158, false),
    (0x78, false, 0xf0, 0x164, false),
    (0x7c, true, 0xf4, 0x154, false),
    (0x80, true, 0xfc, 0x15c, false),
    (0x84, false, 0xf8, 0x158, false),
    (0x88, false, 0x100, 0x164, false),
    (0x8c, true, 0x104, 0x154, false),
    (0x90, true, 0x10c, 0x15c, false),
    (0x94, false, 0x108, 0x158, false),
    (0x98, false, 0x110, 0x164, false),
    (0x9c, true, 0x114, 0x154, false),
    (0xa0, true, 0x11c, 0x15c, false),
    (0xa4, false, 0x118, 0x158, false),
    (0xa8, false, 0x120, 0x164, false),
    (0xac, true, 0x124, 0x15c, false),
    (0xb0, true, 0x128, 0x15c, false),
    (0xb4, true, 0x124, 0x160, false),
    (0xb8, true, 0x128, 0x160, false),
    (0xbc, true, 0x12c, 0x15c, false),
    (0xc0, true, 0x130, 0x15c, false),
    (0xc4, false, 0x134, 0x168, true),
    (0xc8, true, 0x138, 0x16c, true),
    (0xcc, false, 0x13c, 0x168, true),
    (0xd0, true, 0x140, 0x16c, true),
    (0xd4, false, 0x144, 0x168, true),
    (0xd8, true, 0x148, 0x16c, true),
    (0xdc, false, 0x14c, 0x168, true),
    (0xe0, true, 0x150, 0x16c, true),
];

// Typed from 00bc77e0
pub fn load_passes(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    e.with_stack(4, |e, local| {
        let local = local.addr();
        for (pass_offset, stage, vertex, pixel, alpha_state) in NO_LIGHTING_PASSES {
            let slot = base + pass_offset;
            engine_core::typed_call!(crate::shader::FAMILY, 0x00e8_04d0, crate::shader::decal_passes::new_pass(e, crate::word_as(slot)));
            if stage {
                typed_call!(
                    FAMILY,
                    0x00e7_edf0,
                    super::d3d_shader_declaration::create_new_stage(e, Ptr::new(local))
                );
                let stage = e.mem.u32(local);
                engine_core::typed_call!(crate::shader::FAMILY, 0x00be_0cf0, crate::shader::shader_base::setup_stage(e, crate::word_as(stage), 0, 3, 2, crate::word_as(1u32)); words stage, 0u32, 3u32, 2u32, 1u32);
                let pass = e.mem.u32(slot);
                let stage = e.mem.u32(local);
                let position = e.mem.u32(pass + 0x14);
                typed_call!(
                    FAMILY,
                    0x00e8_02b0,
                    super::d3d_pass::set_stage(e, Ptr::new(pass), position, Ptr::new(stage))
                );
            }
            let pass = e.mem.u32(slot);
            let shader = e.mem.u32(base + vertex);
            assign_pointer(e, pass + 0x5c, shader);
            let pass = e.mem.u32(slot);
            let shader = e.mem.u32(base + pixel);
            assign_pointer(e, pass + 0x44, shader);
            if alpha_state {
                let pass = e.mem.u32(slot);
                pass_render_state(e, pass, 0xa8, 3);
            }
        }
        let stage = e.mem.u32(local);
        stage_release(e, stage);
    });
    true
}

const FOG: u32 = 0x0120_2148;
const SUBTEX: u32 = 0x0120_2048;

// Typed from 00bc7220
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, NO_LIGHTING_VTABLE);
    for index in 0..0x1eu32 {
        clear_pass(e, base + 0x6c + 4 * index);
    }
    for index in 0..0x1cu32 {
        clear_pointer(e, base + 0xe4 + 4 * index);
    }
    for index in 0..7u32 {
        clear_pointer(e, base + 0x154 + 4 * index);
    }
    for index in 0..12u32 {
        clear_pointer(e, base + 0x184 + 4 * index);
    }
    e.mem.set_u32(base + 0x170, 0);
    for index in (0..12u32).rev() {
        let object = e.mem.u32(base + 0x184 + 4 * index);
        if object != 0 {
            release_reference(e, object);
        }
    }
    for (array, count, destructor) in [
        (0x154u32, 7i32, 0x00b6_6f20u32),
        (0xe4, 0x1c, 0x00b6_6f20u32),
        (0x6c, 0x1e, 0x00b7_9930u32),
    ] {
        typed_call!(
            crt::FAMILY,
            0x00ec_5fce,
            crt::runtime::eh_vector_destructor_iterator(
                e,
                Ptr::new(base + array),
                4,
                count,
                destructor
            )
        );
    }
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_0f10,
        crate::shader::shader_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00bc7710
pub fn unlit_record(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_2040
}

// Typed from 00bc7720
pub fn declaration(e: &mut Engine, this: Ptr, _unused_1: u32, property: Ptr) -> u32 {
    let base = this.addr();
    let property = property.addr();
    let flags = e.mem.u32(property + 0x20);
    let half = if flags & 2 != 0 { 0x18 } else { 0 };
    let colour = if flags & 0x40 != 0 { 0xc } else { 0 };
    let texture = if e.mem.u8(property + 0x24) & 0x20 == 0 {
        0
    } else if e.mem.u32(property + 0x60) == 0 {
        4
    } else {
        8
    };
    let offset = 0x184 + half + colour + texture;
    e.mem.u32(base + offset)
}
const TEXTURE_MATRIX: u32 = 0x0120_1fe0;
// Typed from 00bc9390
pub fn delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00bc_7220, destroy(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crt::FAMILY,
            0x00aa_1460,
            crt::ni_file::free_sized(e, this.addr(), 0x1b4)
        );
    }
    this
}
const FALLOFF_CONSTANT: u32 = 0x0120_2030;
const ALPHA_FLAGS: u32 = 0x0120_2020;
const NAME_MATCOLOR: u32 = 0x010b_b390;
const NAME_MATALPHA: u32 = 0x010b_a2bc;
const NAME_FOGCOLOR: u32 = 0x010b_8c48;
const NAME_WATERFOG: u32 = 0x010b_a288;
const NAME_WORLD_VIEW_PROJ_TRANSPOSE: u32 = 0x010a_1e50;
const NAME_WORLD_VIEW_TRANSPOSE: u32 = 0x010a_1ee0;
const NAME_WORLD_TRANSPOSE: u32 = 0x010a_1f08;
const NAME_EYE_DIR: u32 = 0x010a_189c;
const NAME_TEXTURE_TRANSFORM: u32 = 0x010b_b37c;
const NAME_FOG: u32 = 0x0103_bfc8;
const NAME_FALLOFF_STRING: u32 = 0x010b_b374;
const NAME_SUBTEX: u32 = 0x010b_b36c;
const NAME_BONE_MATRIX3: u32 = 0x010a_1cac;
const WATERFOG: u32 = 0x0120_2168;

fn data_entry(e: &mut Engine, slot: u32, name: u32, kind: u32, layout: [u32; 3], data: u32) {
    let [register, registers, bytes] = layout;
    add_constant_entry(
        e,
        slot,
        0,
        [
            name,
            kind,
            0,
            register,
            registers,
            NL_EMPTY_STRING,
            bytes,
            4,
            data,
            0,
        ],
    );
}

fn matrix_entry(e: &mut Engine, slot: u32, name: u32, words: [u32; 3], field: Option<u32>) {
    let [extra, register, registers] = words;
    add_constant_entry(
        e,
        slot,
        0,
        [name, 0x2000_0009, extra, register, registers, 0, 0, 0, 0, 0],
    );
    if let Some(target) = field {
        let map = e.mem.u32(slot);
        let entry = e.vcall(map, 0x70, &args![name]).u32();
        e.mem.set_u32(target, entry);
    }
}

// Typed from 00bc9cc0
pub fn create_constant_maps(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let pixel_map = base + 0x30;
    if e.mem.u32(pixel_map) == 0 {
        make_constant_map(e, base, 0x30, 2);
        for (name, register, data) in [
            (NAME_MATCOLOR, 0u32, MATERIAL_COLOUR),
            (NAME_MATALPHA, 1, ALPHA_FLAGS),
            (NAME_FOGCOLOR, 2, FOG + 0x10),
        ] {
            data_entry(e, pixel_map, name, 0x1000_0007, [register, 1, 0x10], data);
        }
        data_entry(
            e,
            pixel_map,
            NAME_WATERFOG,
            0x1000_0009,
            [5, 2, 0x20],
            WATERFOG,
        );
    }
    let vertex_map = base + 0x34;
    if e.mem.u32(vertex_map) == 0 {
        make_constant_map(e, base, 0x34, 0);
        matrix_entry(
            e,
            vertex_map,
            NAME_WORLD_VIEW_PROJ_TRANSPOSE,
            [0, 0, 4],
            None,
        );
        matrix_entry(
            e,
            vertex_map,
            NAME_WORLD_VIEW_TRANSPOSE,
            [0, 0x24, 4],
            Some(base + 0x178),
        );
        matrix_entry(
            e,
            vertex_map,
            NAME_WORLD_TRANSPOSE,
            [0, 8, 4],
            Some(base + 0x174),
        );
        matrix_entry(
            e,
            vertex_map,
            NAME_EYE_DIR,
            [0, 0x29, 4],
            Some(base + 0x17c),
        );
        data_entry(
            e,
            vertex_map,
            NAME_TEXTURE_TRANSFORM,
            0x1000_0008,
            [4, 3, 0x30],
            TEXTURE_MATRIX,
        );
        data_entry(e, vertex_map, NAME_FOG, 0x1000_0009, [0xd, 2, 0x20], FOG);
        data_entry(
            e,
            vertex_map,
            NAME_FALLOFF_STRING,
            0x1000_0007,
            [0x28, 1, 0x10],
            FALLOFF_CONSTANT,
        );
        data_entry(
            e,
            vertex_map,
            NAME_SUBTEX,
            0x1000_0009,
            [0xf, 0x10, 0x100],
            SUBTEX,
        );
        let map = e.mem.u32(vertex_map);
        let entry = e.vcall(map, 0x70, &args![NAME_SUBTEX]).u32();
        e.mem.set_u32(base + 0x170, entry);
        matrix_entry(
            e,
            vertex_map,
            NAME_BONE_MATRIX3,
            [0x12_0000, 0x40, 0x36],
            Some(base + 0x180),
        );
    }
}

// Typed from 00bc6940
pub fn publish(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for index in 0..0x1eu32 {
        let pass = e.mem.u32(base + 0x6c + 4 * index);
        e.vcall(base, 0x128, &args![pass]);
    }
}

// Typed from 00bc8d30
pub fn reload(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(FAMILY, 0x00bc_5c40, load_shaders(e, this));
    typed_call!(FAMILY, 0x00bc_77e0, load_passes(e, this))
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00bc_6940, publish(Ptr)),
        entry!(0x00bc_8d30,reload(Ptr) -> bool),
        entry!(0x00bc_77e0,load_passes(Ptr) -> bool),
        entry!(0x00bc_5c40, load_shaders(Ptr)),
        entry!(0x00bc_8f80,construct(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00bc_93c0,create() -> Ptr),
        entry!(0x00bc_7220, destroy(Ptr)),
        entry!(0x00bc_7710,unlit_record(Ptr) -> u32),
        entry!(0x00bc_7720,declaration(Ptr, u32, Ptr) -> u32),
        entry!(0x00bc_9390,delete(Ptr, u32) -> Ptr),
        entry!(0x00bc_9cc0, create_constant_maps(Ptr)),
    ]
}
