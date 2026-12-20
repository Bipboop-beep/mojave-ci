//! BSShader: sky programs.
use super::FAMILY;
use engine_core::prelude::*;
type SkyPass = (u32, u32, &'static [(u32, u32, bool)], u32, u32);
struct SkyStep {
    gcvt: u32,
    block: ShaderSource,
    number_word: Option<u32>,
    file_offset: u32,
    file_value: bool,
    output: u32,
    pixel: bool,
    macros: u32,
    slot: u32,
}

const RENDERER_011F9508: u32 = 0x011f_9508;

const SKY_SHADER_VTABLE_010AFE18: u32 = 0x010a_fe18;

const COLOR_011A9BD0: u32 = 0x011a_9bd0;

const COLOR_BLOCKS: [u32; 7] = [
    0x011f_f910,
    0x011f_f920,
    0x011f_f930,
    0x011f_f8e0,
    0x011f_f8f0,
    0x011f_f900,
    0x011f_f8c8,
];

const SKY_VERTEX_SOURCE_010AFE04: u32 = 0x010a_fe04;

const SKY_QUAD_VERTEX_SOURCE_010AFCBC: u32 = 0x010a_fcbc;

const SKY_PIXEL_SOURCE_010AFD50: u32 = 0x010a_fd50;

const SKY_MACRO_TEX_010AECAC: u32 = 0x010a_ecac;

const MACRO_DEPTH_VALUE_010AFDE4: u32 = 0x010a_fde4;

const DEPTH_0_99995F_010AFDD8: u32 = 0x010a_fdd8;

const DEPTH_1_0F_010AFDC4: u32 = 0x010a_fdc4;

const DEPTH_0_999999_010AFCFC: u32 = 0x010a_fcfc;

const MACRO_HORIZFADE_010AFDB8: u32 = 0x010a_fdb8;

const MACRO_OCCLUSION_010AFD9C: u32 = 0x010a_fd9c;

const MACRO_CLOUDS_010AFD88: u32 = 0x010a_fd88;

const MACRO_SI_010AEC48: u32 = 0x010a_ec48;

const MACRO_SI_CLOUDS_010AFCE4: u32 = 0x010a_fce4;

const MACRO_SI_SUN_010AFC98: u32 = 0x010a_fc98;

const SKY_EMPTY_STRING_01011584: u32 = 0x0101_1584;

const SUN_VALUE_011FF8AC: u32 = 0x011f_f8ac;

const SI_VALUE_011FF8B0: u32 = 0x011f_f8b0;

const SKY_FRAME_BYTES: u32 = 0x8d4;

const SKY_BUFFERS: ShaderBuffers = ShaderBuffers {
    name: 0x568,
    path: 0x66c,
};

const SKY_NUMBER_BUFFER: u32 = 0x770;

const SKY_STEPS: [SkyStep; 18] = [
    SkyStep {
        gcvt: 0,
        block: ShaderSource {
            offset: 0x4d0,
            words: &[SKY_VERTEX_SOURCE_010AFE04, 0, 0],
            cleared: 0x40,
        },
        number_word: None,
        file_offset: 0x4d0,
        file_value: false,
        output: 0x010a_fdfc,
        pixel: false,
        macros: 0x4d4,
        slot: 0x98,
    },
    SkyStep {
        gcvt: 0,
        block: ShaderSource {
            offset: 0x308,
            words: &[SKY_VERTEX_SOURCE_010AFE04, SKY_MACRO_TEX_010AECAC, 0, 0, 0],
            cleared: 0x38,
        },
        number_word: None,
        file_offset: 0x308,
        file_value: false,
        output: 0x010a_fdf0,
        pixel: false,
        macros: 0x30c,
        slot: 0x9c,
    },
    SkyStep {
        gcvt: 0,
        block: ShaderSource {
            offset: 0x224,
            words: &[
                SKY_VERTEX_SOURCE_010AFE04,
                MACRO_DEPTH_VALUE_010AFDE4,
                DEPTH_0_99995F_010AFDD8,
                SKY_MACRO_TEX_010AECAC,
                0,
                0,
                0,
            ],
            cleared: 0x30,
        },
        number_word: None,
        file_offset: 0x224,
        file_value: false,
        output: 0x010a_fdcc,
        pixel: false,
        macros: 0x228,
        slot: 0xa0,
    },
    SkyStep {
        gcvt: 0,
        block: ShaderSource {
            offset: 0xf4,
            words: &[
                SKY_VERTEX_SOURCE_010AFE04,
                MACRO_DEPTH_VALUE_010AFDE4,
                DEPTH_1_0F_010AFDC4,
                MACRO_HORIZFADE_010AFDB8,
                0,
                0,
                0,
            ],
            cleared: 0x30,
        },
        number_word: None,
        file_offset: 0xf4,
        file_value: false,
        output: 0x010a_fda8,
        pixel: false,
        macros: 0xf8,
        slot: 0xa8,
    },
    SkyStep {
        gcvt: 0,
        block: ShaderSource {
            offset: 0x484,
            words: &[
                SKY_VERTEX_SOURCE_010AFE04,
                MACRO_OCCLUSION_010AFD9C,
                0,
                0,
                0,
            ],
            cleared: 0x38,
        },
        number_word: None,
        file_offset: 0x484,
        file_value: false,
        output: 0x010a_fd90,
        pixel: false,
        macros: 0x488,
        slot: 0xac,
    },
    SkyStep {
        gcvt: 0,
        block: ShaderSource {
            offset: 0xa8,
            words: &[
                SKY_VERTEX_SOURCE_010AFE04,
                SKY_MACRO_TEX_010AECAC,
                0,
                MACRO_CLOUDS_010AFD88,
                0,
                0,
                0,
            ],
            cleared: 0x30,
        },
        number_word: None,
        file_offset: 0xa8,
        file_value: false,
        output: 0x010a_fd78,
        pixel: false,
        macros: 0xac,
        slot: 0xb0,
    },
    SkyStep {
        gcvt: 0,
        block: ShaderSource {
            offset: 0x5c,
            words: &[
                SKY_VERTEX_SOURCE_010AFE04,
                MACRO_HORIZFADE_010AFDB8,
                0,
                SKY_MACRO_TEX_010AECAC,
                0,
                MACRO_CLOUDS_010AFD88,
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
                0,
                0,
                0,
            ],
            cleared: 0,
        },
        number_word: None,
        file_offset: 0xa8,
        file_value: false,
        output: 0x010a_fd64,
        pixel: false,
        macros: 0x60,
        slot: 0xb4,
    },
    SkyStep {
        gcvt: 0,
        block: ShaderSource {
            offset: 0x51c,
            words: &[SKY_PIXEL_SOURCE_010AFD50, 0, 0],
            cleared: 0x40,
        },
        number_word: None,
        file_offset: 0x51c,
        file_value: false,
        output: 0x010a_fd48,
        pixel: true,
        macros: 0x520,
        slot: 0xc4,
    },
    SkyStep {
        gcvt: 0,
        block: ShaderSource {
            offset: 0x270,
            words: &[SKY_PIXEL_SOURCE_010AFD50, SKY_MACRO_TEX_010AECAC, 0, 0, 0],
            cleared: 0x38,
        },
        number_word: None,
        file_offset: 0x270,
        file_value: false,
        output: 0x010a_fd3c,
        pixel: true,
        macros: 0x274,
        slot: 0xc8,
    },
    SkyStep {
        gcvt: 0,
        block: ShaderSource {
            offset: 0x2bc,
            words: &[
                SKY_PIXEL_SOURCE_010AFD50,
                MACRO_HORIZFADE_010AFDB8,
                0,
                SKY_MACRO_TEX_010AECAC,
                0,
                0,
                0,
            ],
            cleared: 0x30,
        },
        number_word: None,
        file_offset: 0x270,
        file_value: false,
        output: 0x010a_fd2c,
        pixel: true,
        macros: 0x2c0,
        slot: 0xcc,
    },
    SkyStep {
        gcvt: SUN_VALUE_011FF8AC,
        block: ShaderSource {
            offset: 0x438,
            words: &[SKY_PIXEL_SOURCE_010AFD50, MACRO_OCCLUSION_010AFD9C, 0, 0, 0],
            cleared: 0x38,
        },
        number_word: None,
        file_offset: 0x438,
        file_value: false,
        output: 0x010a_fd1c,
        pixel: true,
        macros: 0x43c,
        slot: 0xd0,
    },
    SkyStep {
        gcvt: 0,
        block: ShaderSource {
            offset: 0x3a0,
            words: &[SKY_PIXEL_SOURCE_010AFD50, MACRO_HORIZFADE_010AFDB8, 0, 0, 0],
            cleared: 0x38,
        },
        number_word: None,
        file_offset: 0x3a0,
        file_value: false,
        output: 0x010a_fd08,
        pixel: true,
        macros: 0x3a4,
        slot: 0xd4,
    },
    SkyStep {
        gcvt: 0,
        block: ShaderSource {
            offset: 0x1d8,
            words: &[
                SKY_VERTEX_SOURCE_010AFE04,
                MACRO_DEPTH_VALUE_010AFDE4,
                DEPTH_0_999999_010AFCFC,
                MACRO_SI_010AEC48,
                0,
                0,
                0,
            ],
            cleared: 0x30,
        },
        number_word: None,
        file_offset: 0x1d8,
        file_value: false,
        output: 0x010a_fcf0,
        pixel: false,
        macros: 0x1dc,
        slot: 0xb8,
    },
    SkyStep {
        gcvt: 0,
        block: ShaderSource {
            offset: 0x10,
            words: &[
                SKY_VERTEX_SOURCE_010AFE04,
                MACRO_DEPTH_VALUE_010AFDE4,
                DEPTH_0_999999_010AFCFC,
                MACRO_SI_010AEC48,
                0,
                MACRO_SI_CLOUDS_010AFCE4,
                SKY_EMPTY_STRING_01011584,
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
                0,
                0,
            ],
            cleared: 0,
        },
        number_word: None,
        file_offset: SKY_VERTEX_SOURCE_010AFE04,
        file_value: true,
        output: 0x010a_fcd4,
        pixel: false,
        macros: 0x14,
        slot: 0xbc,
    },
    SkyStep {
        gcvt: 0,
        block: ShaderSource {
            offset: 0x3ec,
            words: &[SKY_QUAD_VERTEX_SOURCE_010AFCBC, MACRO_SI_010AEC48, 0, 0, 0],
            cleared: 0x38,
        },
        number_word: None,
        file_offset: 0x3ec,
        file_value: false,
        output: 0x010a_fcac,
        pixel: false,
        macros: 0x3f0,
        slot: 0xc0,
    },
    SkyStep {
        gcvt: SI_VALUE_011FF8B0,
        block: ShaderSource {
            offset: 0x354,
            words: &[SKY_PIXEL_SOURCE_010AFD50, MACRO_SI_010AEC48, 0, 0, 0],
            cleared: 0x38,
        },
        number_word: Some(2),
        file_offset: 0x354,
        file_value: false,
        output: 0x010a_fca0,
        pixel: true,
        macros: 0x358,
        slot: 0xe0,
    },
    SkyStep {
        gcvt: SUN_VALUE_011FF8AC,
        block: ShaderSource {
            offset: 0x140,
            words: &[
                SKY_PIXEL_SOURCE_010AFD50,
                MACRO_SI_010AEC48,
                0,
                MACRO_SI_SUN_010AFC98,
                0,
                0,
                0,
            ],
            cleared: 0x30,
        },
        number_word: Some(2),
        file_offset: 0x140,
        file_value: false,
        output: 0x010a_fc88,
        pixel: true,
        macros: 0x144,
        slot: 0xd8,
    },
    SkyStep {
        gcvt: 0,
        block: ShaderSource {
            offset: 0x18c,
            words: &[
                SKY_PIXEL_SOURCE_010AFD50,
                MACRO_SI_010AEC48,
                0,
                MACRO_SI_CLOUDS_010AFCE4,
                0,
                0,
                0,
            ],
            cleared: 0x30,
        },
        number_word: None,
        file_offset: 0x18c,
        file_value: false,
        output: 0x010a_fc78,
        pixel: true,
        macros: 0x190,
        slot: 0xdc,
    },
];

const SKY_PASSES: [SkyPass; 11] = [
    (
        0x6c,
        1,
        &[
            (0x1b, 1, false),
            (0x13, 2, false),
            (0x14, 2, true),
            (0xe, 0, false),
            (0xa8, 0, false),
        ],
        0xac,
        0xd0,
    ),
    (
        0x8c,
        1,
        &[
            (0xf, 0, false),
            (0x1b, 0, false),
            (7, 1, false),
            (0xe, 0, false),
            (0x17, 4, false),
            (0xa8, 8, false),
        ],
        0xc0,
        0xe0,
    ),
    (
        0x90,
        1,
        &[
            (0x1b, 1, false),
            (0x13, 2, false),
            (0x14, 2, true),
            (0xf, 0, false),
            (7, 1, false),
            (0xe, 0, false),
            (0x17, 4, false),
            (0xa8, 8, false),
        ],
        0xb8,
        0xd8,
    ),
    (
        0x94,
        2,
        &[
            (0xf, 0, false),
            (0x1b, 1, false),
            (0x13, 1, false),
            (0x14, 6, true),
            (7, 1, false),
            (0xe, 0, false),
            (0x17, 4, false),
            (0xa8, 8, false),
        ],
        0xbc,
        0xdc,
    ),
    (
        0x70,
        2,
        &[
            (7, 0, false),
            (0xe, 0, false),
            (0x1b, 1, false),
            (0x13, 5, false),
            (0x14, 2, true),
            (0x34, 0, false),
            (0xf, 0, false),
            (0xa8, 7, false),
        ],
        0x9c,
        0xc8,
    ),
    (
        0x78,
        1,
        &[
            (0xe, 0, false),
            (0x1b, 1, false),
            (0x13, 5, false),
            (0x14, 2, true),
            (0xa8, 7, false),
        ],
        0xa8,
        0xd4,
    ),
    (
        0x7c,
        2,
        &[
            (0xe, 0, false),
            (0x1b, 1, false),
            (0x13, 5, false),
            (0x14, 6, true),
            (0xa8, 7, false),
        ],
        0xb0,
        0xc8,
    ),
    (
        0x80,
        2,
        &[
            (0xe, 0, false),
            (0x1b, 1, false),
            (0x13, 5, false),
            (0x14, 6, true),
            (0xa8, 7, false),
        ],
        0xb4,
        0xcc,
    ),
    (
        0x84,
        2,
        &[
            (0xe, 0, false),
            (0x1b, 1, false),
            (0x13, 5, false),
            (0x14, 6, true),
            (0xa8, 7, false),
        ],
        0x9c,
        0xc8,
    ),
    (
        0x74,
        2,
        &[
            (0xf, 1, false),
            (0x18, 0, false),
            (0x19, 5, false),
            (0x1b, 1, false),
            (0x13, 1, false),
            (0x14, 2, true),
        ],
        0xa0,
        0xc8,
    ),
    (
        0x88,
        0,
        &[
            (0xe, 0, false),
            (0x1b, 1, false),
            (0x13, 5, false),
            (0x14, 6, true),
            (0xa8, 7, false),
        ],
        0x98,
        0xc4,
    ),
];

const CALL_00BE0870: u32 = 0x00be_0870;

const MINUS_ONE_01012054: u32 = 0x0101_2054;

const NEAR_ONE_010AFF54: u32 = 0x010a_ff54;

const RADIUS_01013974: u32 = 0x0101_3974;

const COLOR_CONSTRUCT_004A7800: u32 = 0x004a_7800;

const SHADER_DATA_BYTES: u32 = 0xb8;
const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const DESTRUCT_00B79930: u32 = 0x00b7_9930;

const DESTRUCT_00B66F20: u32 = 0x00b6_6f20;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

use super::bs_shader::clear_pass as pass_pointer_clear;

use super::bs_shader::stage_release;

use super::render_targets::construct_pointer_array;

const COMPILE_VERTEX_SHADER: u32 = 0x00be_0fe0;

const COMPILE_PIXEL_SHADER: u32 = 0x00be_1750;

use super::bs_shader::pass_render_state;
// Typed from 00b874f0
pub fn load(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(SKY_FRAME_BYTES, |e, frame| {
        let frame = frame.addr();
        let numbers = frame + SKY_NUMBER_BUFFER;
        let path = frame + SKY_BUFFERS.path;
        let name = frame + SKY_BUFFERS.name;
        for step in &SKY_STEPS {
            if step.gcvt != 0 {
                let value = x87_load32(e.global::<u32>(step.gcvt));
                typed_call!(crate::crt::FAMILY, 0x00ec_dd16, crate::crt::text::gcvt(e, value, crate::word_as(0xcu32), crate::word_as(numbers)));
            }
            set_up_sources(e, frame, core::slice::from_ref(&step.block));
            if let Some(index) = step.number_word {
                e.mem
                    .set_u32(frame + step.block.offset + 4 * index, numbers);
            }
            let file = if step.file_value {
                step.file_offset
            } else {
                e.mem.u32(frame + step.file_offset)
            };
            engine_core::typed_call!(crate::shader::FAMILY, 0x00be_0c00, crate::shader::shader_base::make_path(e, crate::word_as(file), crate::word_as(path)));
            typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![name, 0x104u32, step.output]); words name, 0x104u32, step.output);
            let (compile, profile) = if step.pixel {
                let profile = typed_call!(FAMILY, 0x00b4_f380, crate::shader::manager::pixel_profile(e, crate::word_as(0u32)); words 0u32);
                (COMPILE_PIXEL_SHADER, profile)
            } else {
                let profile = typed_call!(FAMILY, 0x00b4_f3e0, crate::shader::manager::vertex_profile(e));
                (COMPILE_VERTEX_SHADER, profile)
            };
            let shader = e
                .call(
                    compile,
                    &args![base, path, frame + step.macros, profile, name],
                )
                .u32();
            super::bs_shader::assign_pointer(e, base + step.slot, shader);
        }
    });
}

// Typed from 00b884b0
pub fn setup(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for index in 0..0xb {
        let pass = e.mem.u32(base + 0x6c + 4 * index);
        e.vcall(base, 0x128, &args![pass]);
    }
}

// Typed from 00b88670
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, SKY_SHADER_VTABLE_010AFE18);
    for index in 0..0xbu32 {
        pass_pointer_clear(e, base + 0x6c + 4 * index);
    }
    for index in 0..0xbu32 {
        super::bs_shader::clear_pointer(e, base + 0x98 + 4 * index);
    }
    for index in 0..8u32 {
        super::bs_shader::clear_pointer(e, base + 0xc4 + 4 * index);
    }
    for (offset, count, destructor) in [
        (0xc4u32, 8u32, DESTRUCT_00B66F20),
        (0x98, 0xb, DESTRUCT_00B66F20),
        (0x6c, 0xb, DESTRUCT_00B79930),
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

// Typed from 00b887c0
pub fn load_passes(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    e.with_stack(4, |e, local| {
        let local = local.addr();
        for (pass_offset, stages, states, vertex, pixel) in SKY_PASSES {
            let slot = base + pass_offset;
            if e.mem.u32(slot) == 0 {
                engine_core::typed_call!(crate::shader::FAMILY, 0x00e8_04d0, crate::shader::decal_passes::new_pass(e, crate::word_as(slot)));
                for index in 0..stages {
                    typed_call!(
                        FAMILY,
                        0x00e7_edf0,
                        crate::shader::d3d_shader_declaration::create_new_stage(
                            e,
                            crate::word_as(local)
                        )
                    );
                    let stage = e.mem.u32(local);
                    engine_core::typed_call!(crate::shader::FAMILY, 0x00be_0cf0, crate::shader::shader_base::setup_stage(e, crate::word_as(stage), crate::word_as(index), 3, 2, crate::word_as(1u32)); words stage, index, 3u32, 2u32, 1u32);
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
                }
                let mut pass = e.mem.u32(slot);
                for &(state, value, reuse) in states {
                    if !reuse {
                        pass = e.mem.u32(slot);
                    }
                    pass_render_state(e, pass, state, value);
                }
            }
            let pass = e.mem.u32(slot);
            let shader = e.mem.u32(base + vertex);
            super::bs_shader::assign_pointer(e, pass + 0x5c, shader);
            let pass = e.mem.u32(slot);
            let shader = e.mem.u32(base + pixel);
            super::bs_shader::assign_pointer(e, pass + 0x44, shader);
        }
        let stage = e.mem.u32(local);
        stage_release(e, stage);
    });
    true
}

// Typed from 00b89960
pub fn reload(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(FAMILY, 0x00b8_74f0, load(e, this));
    typed_call!(FAMILY, 0x00b8_87c0, load_passes(e, this))
}

// Typed from 00b89970
pub fn bind(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    let result = e.call(CALL_00BE0870, &args![base]).bool();
    pass_pointer_clear(e, base + 0x6c);
    result
}

// Typed from 00b899a0
pub fn create_maps(e: &mut Engine, slot: u32) {
    let corners = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x30u32])
        .u32();
    let minus = x87_quiet_bits(e.global::<u32>(MINUS_ONE_01012054));
    let near = x87_quiet_bits(e.global::<u32>(NEAR_ONE_010AFF54));
    let one = 1.0f32.to_bits();
    for (index, word) in [
        minus, minus, near, one, minus, near, one, one, near, minus, one, near,
    ]
    .iter()
    .enumerate()
    {
        e.mem
            .set_u32(corners + 4 * u32::try_from(index).unwrap(), *word);
    }
    let indices = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0xcu32])
        .u32();
    for (index, value) in [0u16, 1, 2, 3, 0, 2].iter().enumerate() {
        e.mem
            .set_u16(indices + 2 * u32::try_from(index).unwrap(), *value);
    }
    let colours = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x40u32])
        .u32();
    if colours != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                crate::word_as(colours),
                0x10,
                crate::word_as(4u32),
                crate::word_as(COLOR_CONSTRUCT_004A7800)
            )
        );
    }
    for colour in 0..4 {
        for word in 0..4 {
            let value = e.global::<u32>(COLOR_011A9BD0 + 4 * word);
            e.mem.set_u32(colours + 0x10 * colour + 4 * word, value);
        }
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xc4)
    );
    let shape = if block != 0 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a7_4410,
            crate::nimain::tri_shape::construct_from_arrays(
                e,
                crate::word_as(block),
                4,
                crate::word_as(corners),
                0,
                crate::word_as(colours),
                0,
                0,
                0,
                2,
                crate::word_as(indices)
            )
        )
        .addr()
    } else {
        0
    };
    if shape != 0 {
        e.call(IMPORT_INTERLOCKED_INCREMENT, &args![shape + 4]);
    }
    let bound = e.mem.u32(shape.wrapping_add(0xb8));
    for offset in [0x10u32, 0x14, 0x18] {
        e.mem.set_f32(bound + offset, 0.0);
    }
    let radius = x87_quiet_bits(e.global::<u32>(RADIUS_01013974));
    e.mem.set_u32(bound + 0x1c, radius);
    e.with_stack(SHADER_DATA_BYTES, |e, data| {
        let data = data.addr();
        typed_call!(FAMILY, 0x00ba_f3c0, crate::shader::shader_data::construct(e, crate::word_as(data)));
        e.mem.set_u32(data, 6);
        e.mem.set_u32(data + 0x90, 4);
        typed_call!(FAMILY, 0x00bb_0180, crate::shader::shader_data::convert_geometry(e, crate::word_as(data), crate::word_as(shape), crate::word_as(1u32)); words data, shape, 1u32);
    });
    super::bs_shader::assign_pointer(e, slot, shape);
    super::bs_shader::release_reference(e, shape);
}

// Typed from 00b8a1f0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_2200,
        crate::shader::shader_base::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, SKY_SHADER_VTABLE_010AFE18);
    construct_pointer_array(e, base + 0x6c, 0xb, DESTRUCT_00B79930);
    construct_pointer_array(e, base + 0x98, 0xb, DESTRUCT_00B66F20);
    construct_pointer_array(e, base + 0xc4, 8, DESTRUCT_00B66F20);
    e.mem.set_u32(base + 0x68, 0xb);
    let color = [0u32, 4, 8, 0xc].map(|offset| e.global::<u32>(COLOR_011A9BD0 + offset));
    for block in COLOR_BLOCKS {
        e.set_global::<u32>(block, color[0]);
    }
    for block in COLOR_BLOCKS {
        for word in 1..4u32 {
            e.set_global::<u32>(block + 4 * word, color[usize::try_from(word).unwrap()]);
        }
    }
    e.mem.set_u8(base + 0x24, 1);
    this
}

// Typed from 00b8a390
pub fn create(e: &mut Engine) -> Ptr {
    let renderer = e.global::<u32>(RENDERER_011F9508);
    let declaration = typed_call!(
        FAMILY,
        0x00e7_6700,
        crate::shader::d3d_xenon_decl::xenon_shader_declaration_create(
            e,
            crate::word_as(renderer),
            3,
            1
        )
    )
    .addr();
    for entry in [[0u32, 0, 0, 2, 0], [1, 5, 4, 3, 0], [2, 7, 5, 1, 0]] {
        e.vcall(declaration, 0x8c, &entry);
    }
    e.vcall(declaration, 0xb4, &args![]);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xf0)
    );
    let shader = if block != 0 {
        typed_call!(
            FAMILY,
            0x00b8_a1f0,
            crate::shader::sky_programs::construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    e.vcall(shader, 0x4c, &args![]);
    typed_call!(
        FAMILY,
        0x00b8_74f0,
        crate::shader::sky_programs::load(e, crate::word_as(shader))
    );
    typed_call!(
        FAMILY,
        0x00b8_87c0,
        crate::shader::sky_programs::load_passes(e, crate::word_as(shader))
    );
    e.vcall(shader, 0x11c, &args![]);
    e.vcall(shader, 0xc0, &args![declaration]);
    Ptr::new(shader)
}

use super::shader_inline::{set_up_sources, ShaderBuffers, ShaderSource};
