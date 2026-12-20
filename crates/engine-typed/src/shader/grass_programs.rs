//! BSShader: grass programs.
use super::FAMILY;
use engine_core::prelude::*;

const TLS_CONTEXT: u32 = 0x2b4;

const CONTEXT_TALL_GRASS: u32 = 0x1c;

const RENDERER_011F9508: u32 = 0x011f_9508;

const TALL_GRASS_VTABLE_010B8980: u32 = 0x010b_8980;

const WORDS_011A9BD0: u32 = 0x011a_9bd0;

const WORDS_01200570: u32 = 0x0120_0570;

const SHADER_MODEL_011F91C0: u32 = 0x011f_91c0;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const LIGHT_DIRECTION_01200510: u32 = 0x0120_0510;

const FOG_SWITCH_011F941E: u32 = 0x011f_941e;

const WORLD_VIEW_PROJ_TRANSPOSE_010A1E50: u32 = 0x010a_1e50;

const SHADOW_PROJ_TRANSFORM_010AF648: u32 = 0x010a_f648;

const FOG_PARAM_010B8C54: u32 = 0x010b_8c54;

const FOG_COLOR_010B8C48: u32 = 0x010b_8c48;

const GROUPED_CONSTANTS_010B8C34: u32 = 0x010b_8c34;

const INSTANCE_DATA_010B8C24: u32 = 0x010b_8c24;

const POINT_LIGHT_COLOR_010B8C10: u32 = 0x010b_8c10;

const POINT_LIGHT_DATA_010B8BFC: u32 = 0x010b_8bfc;

const ALPHA_TEST_REF_010B8BEC: u32 = 0x010b_8bec;

const SHADOW_PROJECTION_011FD884: u32 = 0x011f_d884;

const FOG_PARAM_011FA280: u32 = 0x011f_a280;

const FOG_COLOR_011FA290: u32 = 0x011f_a290;

const TRANSPARENCY_MULTISAMPLING_011F9421: u32 = 0x011f_9421;

const TEXTURE_011F9534: u32 = 0x011f_9534;

const SHADOW_FILTER_RESULT_011F948C: u32 = 0x011f_948c;

const STATE_VALUE_01200458: u32 = 0x0120_0458;

const LOW_DETAIL_VERTEX_010B8BCC: u32 = 0x010b_8bcc;

const HIGH_DETAIL_PIXEL_010B8B7C: u32 = 0x010b_8b7c;

const HIGH_DETAIL_1PT_PIXEL_010B8B4C: u32 = 0x010b_8b4c;

const GRASS_MACRO_VS_2_0_010B8BC4: u32 = 0x010b_8bc4;

const GRASS_MACRO_PS_2_0_010B8B74: u32 = 0x010b_8b74;

const GRASS_MACRO_VERTLIT_010B8BBC: u32 = 0x010b_8bbc;

const GRASS_MACRO_FIT_TO_SLOPE_010B8BAC: u32 = 0x010b_8bac;

const GRASS_MACRO_PTLIGHT_010AEC18: u32 = 0x010a_ec18;

const GRASS_MACRO_PROJ_SHADOW_010AEBA0: u32 = 0x010a_eba0;

const GRASS_MACRO_BILLBOARD_010B8BA0: u32 = 0x010b_8ba0;

const GRASS_MACRO_SHADOWMAP_010AE95C: u32 = 0x010a_e95c;

const GRASS_MACRO_DEPTHBIAS_010AEE24: u32 = 0x010a_ee24;

const GRASS_MACRO_SAMPLE_010AEE54: u32 = 0x010a_ee54;

const GRASS_MACRO_PASSES_010AEE14: u32 = 0x010a_ee14;

const GRASS_MACRO_TRANSPARENCYMS_010B8AFC: u32 = 0x010b_8afc;

const GRASS_VALUE_DEPTH_BIAS_010B8B44: u32 = 0x010b_8b44;

const GRASS_VALUE_1_01063F48: u32 = 0x0106_3f48;

const GRASS_VALUE_2_01063F3C: u32 = 0x0106_3f3c;

const GRASS_VALUE_4_01063F24: u32 = 0x0106_3f24;

const GRASS_EMPTY_01011584: u32 = 0x0101_1584;

const FORMAT_GRASS2_VERTEX_010B8B34: u32 = 0x010b_8b34;

const FORMAT_GRASS23X_VERTEX_010B8B20: u32 = 0x010b_8b20;

const FORMAT_GRASS2_PIXEL_010B8AEC: u32 = 0x010b_8aec;

const FORMAT_GRASS2_TMS_PIXEL_010B8B0C: u32 = 0x010b_8b0c;

const FORMAT_GRASS23X_PIXEL_010B8AC4: u32 = 0x010b_8ac4;

const FORMAT_GRASS23X_TMS_PIXEL_010B8AD8: u32 = 0x010b_8ad8;

const GRASS_PROFILE_VS_2_0_010A93E4: u32 = 0x010a_93e4;

const GRASS_PROFILE_VS_3_0_010A93DC: u32 = 0x010a_93dc;

const GRASS_PROFILE_PS_3_0_010A93B4: u32 = 0x010a_93b4;

const SWITCH_011F948B: u32 = 0x011f_948b;

const SHADER_30_SUPPORT_011F94A4: u32 = 0x011f_94a4;

const GRASS_VS_30_011F948A: u32 = 0x011f_948a;

const GRASS_FRAME_BYTES: u32 = 0xb74;

const GRASS_NAME: u32 = 0x968;

const GRASS_PATH: u32 = 0xa6c;

const GRASS_SOURCES: [ShaderSource; 31] = [
    ShaderSource {
        offset: 0x248,
        words: &[
            LOW_DETAIL_VERTEX_010B8BCC,
            GRASS_MACRO_VS_2_0_010B8BC4,
            0,
            0,
        ],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x294,
        words: &[
            LOW_DETAIL_VERTEX_010B8BCC,
            GRASS_MACRO_VS_2_0_010B8BC4,
            0,
            GRASS_MACRO_VERTLIT_010B8BBC,
            GRASS_EMPTY_01011584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x2e0,
        words: &[
            LOW_DETAIL_VERTEX_010B8BCC,
            GRASS_MACRO_VS_2_0_010B8BC4,
            0,
            GRASS_MACRO_FIT_TO_SLOPE_010B8BAC,
            GRASS_EMPTY_01011584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x32c,
        words: &[
            LOW_DETAIL_VERTEX_010B8BCC,
            GRASS_MACRO_VS_2_0_010B8BC4,
            0,
            GRASS_MACRO_VERTLIT_010B8BBC,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_FIT_TO_SLOPE_010B8BAC,
            GRASS_EMPTY_01011584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x378,
        words: &[
            LOW_DETAIL_VERTEX_010B8BCC,
            GRASS_MACRO_VS_2_0_010B8BC4,
            0,
            GRASS_MACRO_PTLIGHT_010AEC18,
            GRASS_EMPTY_01011584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x3c4,
        words: &[
            LOW_DETAIL_VERTEX_010B8BCC,
            GRASS_MACRO_VS_2_0_010B8BC4,
            0,
            GRASS_MACRO_PTLIGHT_010AEC18,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_VERTLIT_010B8BBC,
            GRASS_EMPTY_01011584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x410,
        words: &[
            LOW_DETAIL_VERTEX_010B8BCC,
            GRASS_MACRO_VS_2_0_010B8BC4,
            0,
            GRASS_MACRO_PTLIGHT_010AEC18,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_FIT_TO_SLOPE_010B8BAC,
            GRASS_EMPTY_01011584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x45c,
        words: &[
            LOW_DETAIL_VERTEX_010B8BCC,
            GRASS_MACRO_VS_2_0_010B8BC4,
            0,
            GRASS_MACRO_PTLIGHT_010AEC18,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_VERTLIT_010B8BBC,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_FIT_TO_SLOPE_010B8BAC,
            GRASS_EMPTY_01011584,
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
        offset: 0x4a8,
        words: &[
            LOW_DETAIL_VERTEX_010B8BCC,
            GRASS_MACRO_VS_2_0_010B8BC4,
            0,
            GRASS_MACRO_PROJ_SHADOW_010AEBA0,
            GRASS_EMPTY_01011584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x4f4,
        words: &[
            LOW_DETAIL_VERTEX_010B8BCC,
            GRASS_MACRO_VS_2_0_010B8BC4,
            0,
            GRASS_MACRO_VERTLIT_010B8BBC,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_PROJ_SHADOW_010AEBA0,
            GRASS_EMPTY_01011584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x540,
        words: &[
            LOW_DETAIL_VERTEX_010B8BCC,
            GRASS_MACRO_VS_2_0_010B8BC4,
            0,
            GRASS_MACRO_FIT_TO_SLOPE_010B8BAC,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_PROJ_SHADOW_010AEBA0,
            GRASS_EMPTY_01011584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x58c,
        words: &[
            LOW_DETAIL_VERTEX_010B8BCC,
            GRASS_MACRO_VS_2_0_010B8BC4,
            0,
            GRASS_MACRO_VERTLIT_010B8BBC,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_FIT_TO_SLOPE_010B8BAC,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_PROJ_SHADOW_010AEBA0,
            GRASS_EMPTY_01011584,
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
        offset: 0x5d8,
        words: &[
            LOW_DETAIL_VERTEX_010B8BCC,
            GRASS_MACRO_VS_2_0_010B8BC4,
            0,
            GRASS_MACRO_PTLIGHT_010AEC18,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_PROJ_SHADOW_010AEBA0,
            GRASS_EMPTY_01011584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x624,
        words: &[
            LOW_DETAIL_VERTEX_010B8BCC,
            GRASS_MACRO_VS_2_0_010B8BC4,
            0,
            GRASS_MACRO_PTLIGHT_010AEC18,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_VERTLIT_010B8BBC,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_PROJ_SHADOW_010AEBA0,
            GRASS_EMPTY_01011584,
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
        offset: 0x670,
        words: &[
            LOW_DETAIL_VERTEX_010B8BCC,
            GRASS_MACRO_VS_2_0_010B8BC4,
            0,
            GRASS_MACRO_PTLIGHT_010AEC18,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_FIT_TO_SLOPE_010B8BAC,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_PROJ_SHADOW_010AEBA0,
            GRASS_EMPTY_01011584,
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
        offset: 0x6bc,
        words: &[
            LOW_DETAIL_VERTEX_010B8BCC,
            GRASS_MACRO_VS_2_0_010B8BC4,
            0,
            GRASS_MACRO_PTLIGHT_010AEC18,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_VERTLIT_010B8BBC,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_FIT_TO_SLOPE_010B8BAC,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_PROJ_SHADOW_010AEBA0,
            GRASS_EMPTY_01011584,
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
        offset: 0x708,
        words: &[
            LOW_DETAIL_VERTEX_010B8BCC,
            GRASS_MACRO_VS_2_0_010B8BC4,
            0,
            GRASS_MACRO_BILLBOARD_010B8BA0,
            GRASS_EMPTY_01011584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x754,
        words: &[
            LOW_DETAIL_VERTEX_010B8BCC,
            GRASS_MACRO_VS_2_0_010B8BC4,
            0,
            GRASS_MACRO_BILLBOARD_010B8BA0,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_FIT_TO_SLOPE_010B8BAC,
            GRASS_EMPTY_01011584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x7a0,
        words: &[
            LOW_DETAIL_VERTEX_010B8BCC,
            GRASS_MACRO_VS_2_0_010B8BC4,
            0,
            GRASS_MACRO_BILLBOARD_010B8BA0,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_PTLIGHT_010AEC18,
            GRASS_EMPTY_01011584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x7ec,
        words: &[
            LOW_DETAIL_VERTEX_010B8BCC,
            GRASS_MACRO_VS_2_0_010B8BC4,
            0,
            GRASS_MACRO_BILLBOARD_010B8BA0,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_PTLIGHT_010AEC18,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_FIT_TO_SLOPE_010B8BAC,
            GRASS_EMPTY_01011584,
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
        offset: 0x838,
        words: &[
            LOW_DETAIL_VERTEX_010B8BCC,
            GRASS_MACRO_VS_2_0_010B8BC4,
            0,
            GRASS_MACRO_SHADOWMAP_010AE95C,
            GRASS_EMPTY_01011584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x884,
        words: &[
            LOW_DETAIL_VERTEX_010B8BCC,
            GRASS_MACRO_VS_2_0_010B8BC4,
            0,
            GRASS_MACRO_SHADOWMAP_010AE95C,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_FIT_TO_SLOPE_010B8BAC,
            GRASS_EMPTY_01011584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x8d0,
        words: &[
            LOW_DETAIL_VERTEX_010B8BCC,
            GRASS_MACRO_VS_2_0_010B8BC4,
            0,
            GRASS_MACRO_SHADOWMAP_010AE95C,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_BILLBOARD_010B8BA0,
            GRASS_EMPTY_01011584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x91c,
        words: &[
            LOW_DETAIL_VERTEX_010B8BCC,
            GRASS_MACRO_VS_2_0_010B8BC4,
            0,
            GRASS_MACRO_SHADOWMAP_010AE95C,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_BILLBOARD_010B8BA0,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_FIT_TO_SLOPE_010B8BAC,
            GRASS_EMPTY_01011584,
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
        offset: 0x34,
        words: &[
            HIGH_DETAIL_PIXEL_010B8B7C,
            GRASS_MACRO_PS_2_0_010B8B74,
            0,
            0,
        ],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x80,
        words: &[
            HIGH_DETAIL_1PT_PIXEL_010B8B4C,
            GRASS_MACRO_PS_2_0_010B8B74,
            0,
            0,
        ],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0xcc,
        words: &[
            HIGH_DETAIL_PIXEL_010B8B7C,
            GRASS_MACRO_PS_2_0_010B8B74,
            0,
            GRASS_MACRO_PROJ_SHADOW_010AEBA0,
            GRASS_EMPTY_01011584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x118,
        words: &[
            HIGH_DETAIL_1PT_PIXEL_010B8B4C,
            GRASS_MACRO_PS_2_0_010B8B74,
            0,
            GRASS_MACRO_PROJ_SHADOW_010AEBA0,
            GRASS_EMPTY_01011584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x164,
        words: &[
            HIGH_DETAIL_PIXEL_010B8B7C,
            GRASS_MACRO_PS_2_0_010B8B74,
            0,
            GRASS_MACRO_SHADOWMAP_010AE95C,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_DEPTHBIAS_010AEE24,
            GRASS_VALUE_DEPTH_BIAS_010B8B44,
            GRASS_MACRO_SAMPLE_010AEE54,
            GRASS_VALUE_1_01063F48,
            GRASS_MACRO_PASSES_010AEE14,
            GRASS_VALUE_1_01063F48,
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
        offset: 0x1b0,
        words: &[
            HIGH_DETAIL_PIXEL_010B8B7C,
            GRASS_MACRO_PS_2_0_010B8B74,
            0,
            GRASS_MACRO_SHADOWMAP_010AE95C,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_DEPTHBIAS_010AEE24,
            GRASS_VALUE_DEPTH_BIAS_010B8B44,
            GRASS_MACRO_SAMPLE_010AEE54,
            GRASS_VALUE_4_01063F24,
            GRASS_MACRO_PASSES_010AEE14,
            GRASS_VALUE_1_01063F48,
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
        offset: 0x1fc,
        words: &[
            HIGH_DETAIL_PIXEL_010B8B7C,
            GRASS_MACRO_PS_2_0_010B8B74,
            0,
            GRASS_MACRO_SHADOWMAP_010AE95C,
            GRASS_EMPTY_01011584,
            GRASS_MACRO_DEPTHBIAS_010AEE24,
            GRASS_VALUE_DEPTH_BIAS_010B8B44,
            GRASS_MACRO_SAMPLE_010AEE54,
            GRASS_VALUE_4_01063F24,
            GRASS_MACRO_PASSES_010AEE14,
            GRASS_VALUE_2_01063F3C,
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
];

const DESTRUCT_00B79930: u32 = 0x00b7_9930;

const DESTRUCT_00B66F20: u32 = 0x00b6_6f20;

const MEMORY_MANAGER: u32 = 0x011f_6238;

use super::bs_shader::stage_release;

use super::render_targets::construct_pointer_array;

const COMPILE_VERTEX_SHADER: u32 = 0x00be_0fe0;

const COMPILE_PIXEL_SHADER: u32 = 0x00be_1750;

use super::bs_shader::pass_render_state;

use super::effect_passes::allocate_array;

const CONSTANT_EMPTY_NAME_01011584: u32 = 0x0101_1584;

const TLS_ALLOCATION_CONTEXT: u32 = 0x2b4;

use super::property::make_constant_map;

use super::property::add_constant_entry;

fn with_allocation_context<R>(e: &mut Engine, context: u32, f: impl FnOnce(&mut Engine) -> R) -> R {
    let tls = e.tls();
    let saved = e.mem.u32(tls.wrapping_add(TLS_ALLOCATION_CONTEXT));
    e.mem
        .set_u32(tls.wrapping_add(TLS_ALLOCATION_CONTEXT), context);
    let result = f(e);
    e.mem
        .set_u32(tls.wrapping_add(TLS_ALLOCATION_CONTEXT), saved);
    result
}

fn vector_entry(name: u32, register: u32, data: u32) -> [u32; 10] {
    [
        name,
        0x1000_0007,
        0,
        register,
        1,
        CONSTANT_EMPTY_NAME_01011584,
        0x10,
        4,
        data,
        0,
    ]
}

fn new_default_stage(e: &mut Engine, holder: u32, index: u32, setup: [u32; 3]) -> u32 {
    typed_call!(
        FAMILY,
        0x00e7_edf0,
        crate::shader::d3d_shader_declaration::create_new_stage(e, crate::word_as(holder))
    );
    let stage = e.mem.u32(holder);
    engine_core::typed_call!(crate::shader::FAMILY, 0x00be_0cf0, crate::shader::shader_base::setup_stage(e, crate::word_as(stage), crate::word_as(index), crate::word_as(setup[0]), crate::word_as(setup[1]), crate::word_as(setup[2])); words stage, index, setup[0], setup[1], setup[2]);
    stage
}

fn set_pass_stage(e: &mut Engine, pass: u32, stage: u32) {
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

fn fog_states(e: &mut Engine, pass: u32) {
    if e.global::<u8>(FOG_SWITCH_011F941E) == 0
        || e.global::<u8>(TRANSPARENCY_MULTISAMPLING_011F9421) != 0
    {
        return;
    }
    pass_render_state(e, pass, 0x1b, 1);
    pass_render_state(e, pass, 0x13, 5);
    pass_render_state(e, pass, 0x14, 6);
}

fn pass_shaders(e: &mut Engine, pass: u32, vertex: u32, pixel: u32) {
    super::bs_shader::assign_pointer(e, pass + 0x5c, vertex);
    super::bs_shader::assign_pointer(e, pass + 0x44, pixel);
}

fn grass_shader_30(e: &Engine) -> bool {
    e.global::<u8>(SHADER_30_SUPPORT_011F94A4) != 0 && e.global::<u8>(GRASS_VS_30_011F948A) != 0
}

fn flip_grass_shader_30(e: &mut Engine) {
    let flipped = u8::from(e.global::<u8>(GRASS_VS_30_011F948A) == 0);
    e.set_global(GRASS_VS_30_011F948A, flipped);
}

fn append_transparency_macro(e: &mut Engine, macros: u32) {
    let mut pair = macros;
    while e.mem.u32(pair) != 0 {
        pair += 8;
    }
    e.mem.set_u32(pair, GRASS_MACRO_TRANSPARENCYMS_010B8AFC);
    e.mem.set_u32(pair + 4, GRASS_EMPTY_01011584);
}

fn grass_vertex_shaders(e: &mut Engine, this: u32, frame: u32) {
    let name = frame + GRASS_NAME;
    let path = frame + GRASS_PATH;
    for index in 0..0x18u32 {
        let block = frame + 0x248 + 0x4c * index;
        let file = e.mem.u32(block);
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00be_0c00,
            crate::shader::shader_base::make_path(e, crate::word_as(file), crate::word_as(path))
        );
        typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![name, 0x104u32, FORMAT_GRASS2_VERTEX_010B8B34, index]); words name, 0x104u32, FORMAT_GRASS2_VERTEX_010B8B34, index);
        let mut profile = GRASS_PROFILE_VS_2_0_010A93E4;
        if grass_shader_30(e) {
            typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![name, 0x104u32, FORMAT_GRASS23X_VERTEX_010B8B20, index]); words name, 0x104u32, FORMAT_GRASS23X_VERTEX_010B8B20, index);
            profile = GRASS_PROFILE_VS_3_0_010A93DC;
        }
        let shader = e
            .call(
                COMPILE_VERTEX_SHADER,
                &args![this, path, block + 4, profile, name],
            )
            .u32();
        super::bs_shader::assign_pointer(e, this + 0x128 + 4 * index, shader);
    }
}

fn grass_pixel_compile(e: &mut Engine, this: u32, frame: u32, block: u32, slot: u32, profile: u32) {
    let shader = e
        .call(
            COMPILE_PIXEL_SHADER,
            &args![
                this,
                frame + GRASS_PATH,
                block + 4,
                profile,
                frame + GRASS_NAME
            ],
        )
        .u32();
    super::bs_shader::assign_pointer(e, slot, shader);
}
// Typed from 00baa570
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, TALL_GRASS_VTABLE_010B8980);
    let instances = e.mem.u32(base + 0x1a4);
    e.mem.set_u32(base + 0x1a8, 0);
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, instances]);
    for (offset, count, destructor) in [
        (0x188u32, 7u32, DESTRUCT_00B66F20),
        (0x128, 0x18, DESTRUCT_00B66F20),
        (0x6c, 0x2c, DESTRUCT_00B79930),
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

// Typed from 00baafc0
pub fn load(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    with_allocation_context(e, CONTEXT_TALL_GRASS, |e| {
        e.with_stack(GRASS_FRAME_BYTES, |e, frame| {
            let frame = frame.addr();
            set_up_sources(e, frame, &GRASS_SOURCES);
            let mut profile = typed_call!(FAMILY, 0x00b4_f380, crate::shader::manager::pixel_profile(e, crate::word_as(1u32)); words 1u32);
            if e.global::<u32>(SHADER_MODEL_011F91C0) == 1 {
                return;
            }
            if e.global::<u8>(SWITCH_011F948B) != 0
                && e.global::<u8>(SHADER_30_SUPPORT_011F94A4) != 0
            {
                for _ in 0..2 {
                    flip_grass_shader_30(e);
                    grass_vertex_shaders(e, this, frame);
                }
            } else {
                grass_vertex_shaders(e, this, frame);
            }
            let name = frame + GRASS_NAME;
            let path = frame + GRASS_PATH;
            for index in 0..7u32 {
                if index >= 4 && (typed_call!(crate::cell_refs::FAMILY, 0x004d_c060, crate::cell_refs::methods::renderer_get_value_when_set(e, crate::word_as(0u32)); words 0u32)) < 5 {
                    continue;
                }
                let block = frame + 0x34 + 0x4c * index;
                let slot = this + 0x188 + 4 * index;
                if e.global::<u8>(SWITCH_011F948B) == 0 {
                    let format = if e.global::<u8>(TRANSPARENCY_MULTISAMPLING_011F9421) != 0 {
                        append_transparency_macro(e, block + 4);
                        if grass_shader_30(e) {
                            FORMAT_GRASS23X_TMS_PIXEL_010B8AD8
                        } else {
                            FORMAT_GRASS2_TMS_PIXEL_010B8B0C
                        }
                    } else if grass_shader_30(e) {
                        FORMAT_GRASS23X_PIXEL_010B8AC4
                    } else {
                        FORMAT_GRASS2_PIXEL_010B8AEC
                    };
                    typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![name, 0x104u32, format, index]); words name, 0x104u32, format, index);
                    if grass_shader_30(e) {
                        profile = GRASS_PROFILE_PS_3_0_010A93B4;
                    }
                    let file = e.mem.u32(block);
                    engine_core::typed_call!(crate::shader::FAMILY, 0x00be_0c00, crate::shader::shader_base::make_path(e, crate::word_as(file), crate::word_as(path)));
                    grass_pixel_compile(e, this, frame, block, slot, profile);
                    continue;
                }
                let mut multisampling = 1u8;
                e.set_global(TRANSPARENCY_MULTISAMPLING_011F9421, multisampling);
                for round in 0..4u32 {
                    if round > 0 {
                        multisampling = e.global::<u8>(TRANSPARENCY_MULTISAMPLING_011F9421);
                    }
                    if round % 2 == 0 {
                        multisampling = u8::from(multisampling == 0);
                        e.set_global(TRANSPARENCY_MULTISAMPLING_011F9421, multisampling);
                    }
                    flip_grass_shader_30(e);
                    let format = if multisampling != 0 {
                        append_transparency_macro(e, block + 4);
                        FORMAT_GRASS2_TMS_PIXEL_010B8B0C
                    } else {
                        FORMAT_GRASS2_PIXEL_010B8AEC
                    };
                    typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![name, 0x104u32, format, index]); words name, 0x104u32, format, index);
                    let file = e.mem.u32(block);
                    engine_core::typed_call!(crate::shader::FAMILY, 0x00be_0c00, crate::shader::shader_base::make_path(e, crate::word_as(file), crate::word_as(path)));
                    if grass_shader_30(e) {
                        let format = if e.global::<u8>(TRANSPARENCY_MULTISAMPLING_011F9421) != 0 {
                            FORMAT_GRASS23X_TMS_PIXEL_010B8AD8
                        } else {
                            FORMAT_GRASS23X_PIXEL_010B8AC4
                        };
                        typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![name, 0x104u32, format, index]); words name, 0x104u32, format, index);
                        profile = GRASS_PROFILE_PS_3_0_010A93B4;
                    } else {
                        profile = typed_call!(FAMILY, 0x00b4_f380, crate::shader::manager::pixel_profile(e, crate::word_as(1u32)); words 1u32);
                    }
                    grass_pixel_compile(e, this, frame, block, slot, profile);
                }
            }
        });
    });
}

// Typed from 00bac160
pub fn setup_pass(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    with_allocation_context(e, CONTEXT_TALL_GRASS, |e| {
        e.with_stack(4, |e, holder| {
            let holder = holder.addr();
            e.mem.set_u32(holder, 0);
            for index in 0..0x14u32 {
                let pass = e.mem.u32(base + 0x6c + 4 * index);
                if e.mem.u32(pass + 0x18) < 1 {
                    let stage = new_default_stage(e, holder, 0, [3, 2, 0]);
                    set_pass_stage(e, pass, stage);
                }
                let pixel = if (8..=0xf).contains(&index) {
                    if e.mem.u32(pass + 0x18) < 3 {
                        let stage = new_default_stage(e, holder, 1, [1, 2, 0]);
                        set_pass_stage(e, pass, stage);
                        let stage = new_default_stage(e, holder, 2, [1, 2, 0]);
                        set_pass_stage(e, pass, stage);
                    }
                    2
                } else {
                    0
                };
                pass_render_state(e, pass, 0x1b, 0);
                if typed_call!(crate::cell_refs::FAMILY, 0x004d_c060, crate::cell_refs::methods::renderer_get_value_when_set(e, crate::word_as(0u32)); words 0u32) >= 2 {
                    pass_render_state(e, pass, 0xf, 1);
                    pass_render_state(e, pass, 0x19, 5);
                    pass_render_state(e, pass, 0x18, 0xa);
                    fog_states(e, pass);
                }
                let vertex = e.mem.u32(base + 0x128 + 4 * index);
                let pixel = e.mem.u32(base + 0x188 + 4 * pixel);
                pass_shaders(e, pass, vertex, pixel);
            }
            for index in 0x14..0x28u32 {
                let pass = e.mem.u32(base + 0x6c + 4 * index);
                if e.mem.u32(pass + 0x18) < 2 {
                    let stage = new_default_stage(e, holder, 0, [3, 2, 0]);
                    set_pass_stage(e, pass, stage);
                    let stage = new_default_stage(e, holder, 1, [3, 2, 0]);
                    let texture = e.global::<u32>(TEXTURE_011F9534);
                    e.mem.set_u32(stage + 8, texture);
                    e.mem.set_u32(stage + 0xc, 1);
                    set_pass_stage(e, pass, stage);
                }
                let pixel = if (0x1c..=0x23).contains(&index) {
                    if e.mem.u32(pass + 0x18) < 4 {
                        let stage = new_default_stage(e, holder, 2, [1, 2, 0]);
                        set_pass_stage(e, pass, stage);
                        let stage = new_default_stage(e, holder, 3, [1, 2, 0]);
                        set_pass_stage(e, pass, stage);
                    }
                    3
                } else {
                    1
                };
                if (typed_call!(crate::cell_refs::FAMILY, 0x004d_c060, crate::cell_refs::methods::renderer_get_value_when_set(e, crate::word_as(0u32)); words 0u32)) < 2 {
                    pass_render_state(e, pass, 0xf, 0);
                } else {
                    pass_render_state(e, pass, 0xf, 1);
                    pass_render_state(e, pass, 0x19, 5);
                    pass_render_state(e, pass, 0x18, 0xa);
                    fog_states(e, pass);
                }
                let vertex = e.mem.u32(base + 0x128 + 4 * (index - 0x14));
                let pixel = e.mem.u32(base + 0x188 + 4 * pixel);
                pass_shaders(e, pass, vertex, pixel);
            }
            for index in 0..4u32 {
                let pass = e.mem.u32(base + 0x10c + 4 * index);
                if e.mem.u32(pass + 0x18) < 2 {
                    let stage = new_default_stage(e, holder, 0, [3, 2, 0]);
                    set_pass_stage(e, pass, stage);
                    let stage = new_default_stage(e, holder, 1, [3, 2, 0]);
                    set_pass_stage(e, pass, stage);
                }
                pass_render_state(e, pass, 0x1b, 1);
                pass_render_state(e, pass, 0x13, 9);
                pass_render_state(e, pass, 0x14, 1);
                pass_render_state(e, pass, 0xe, 0);
                let value = x87_quiet_bits(e.global::<u32>(STATE_VALUE_01200458));
                pass_render_state(e, pass, 0xc3, value);
                pass_render_state(e, pass, 0x98, 0x3f);
                let vertex = e.mem.u32(base + 0x178 + 4 * index);
                let filter = e.global::<u32>(SHADOW_FILTER_RESULT_011F948C);
                let pixel = e.mem.u32(
                    base.wrapping_add(0x198)
                        .wrapping_add(filter.wrapping_mul(4)),
                );
                pass_shaders(e, pass, vertex, pixel);
            }
            let stage = e.mem.u32(holder);
            stage_release(e, stage);
        });
    });
}

// Typed from 00bac8b0
pub fn reload(e: &mut Engine, this: Ptr) {
    e.vcall(this.addr(), 0x13c, &args![]);
    typed_call!(FAMILY, 0x00ba_c160, setup_pass(e, this));
}

// Typed from 00bacd00
pub fn construct(e: &mut Engine, this: Ptr, declaration: Ptr) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_2200,
        crate::shader::shader_base::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, TALL_GRASS_VTABLE_010B8980);
    construct_pointer_array(e, base + 0x6c, 0x2c, DESTRUCT_00B79930);
    construct_pointer_array(e, base + 0x128, 0x18, DESTRUCT_00B66F20);
    construct_pointer_array(e, base + 0x188, 7, DESTRUCT_00B66F20);
    for offset in (0x1b0u32..=0x1dc).step_by(4) {
        e.mem.set_f32(base + offset, 0.0);
    }
    e.mem.set_u32(base + 0x68, 6);
    super::bs_shader::assign_pointer(e, base + 0x28, declaration.addr());
    e.mem.set_f32(base + 0x11c, 0.0);
    for index in 0..4u32 {
        let word = e.global::<u32>(WORDS_011A9BD0 + 4 * index);
        e.set_global::<u32>(WORDS_01200570 + 4 * index, word);
    }
    let count: u16 = if e.global::<i32>(SHADER_MODEL_011F91C0) < 2 {
        0x50
    } else {
        0xe4
    };
    e.mem.set_u16(base + 0x1ac, count);
    let count = e.mem.u16(base + 0x1ac);
    let elements = allocate_array(e, u32::from(count), 0x10);
    e.mem.set_u32(base + 0x1a4, elements);
    e.mem.set_u32(base + 0x1a8, 0);
    this
}

// Typed from 00bacf00
pub fn create(e: &mut Engine) -> Ptr {
    let tls = e.tls();
    let saved_context = e.mem.u32(tls.wrapping_add(TLS_CONTEXT));
    e.mem
        .set_u32(tls.wrapping_add(TLS_CONTEXT), CONTEXT_TALL_GRASS);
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
        &args![0u32, 4u32, 6u32, 0x8000_0000u32, 0u32, 5u32, 1u32, 0u32],
    );
    e.vcall(declaration, 0xb4, &args![]);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x1e0)
    );
    let shader = if block != 0 {
        typed_call!(
            FAMILY,
            0x00ba_cd00,
            crate::shader::grass_programs::construct(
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
    e.mem.set_u32(tls.wrapping_add(TLS_CONTEXT), saved_context);
    Ptr::new(shader)
}

// Typed from 00bad060
pub fn load_passes(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    with_allocation_context(e, CONTEXT_TALL_GRASS, |e| {
        for index in 0..0x2cu32 {
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00e8_04d0,
                crate::shader::decal_passes::new_pass(e, crate::word_as(base + 0x6c + 4 * index))
            );
        }
        typed_call!(
            FAMILY,
            0x00ba_c160,
            crate::shader::grass_programs::setup_pass(e, crate::word_as(base))
        );
    });
    true
}

// Typed from 00bad100
pub fn create_maps(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let empty = CONSTANT_EMPTY_NAME_01011584;
    with_allocation_context(e, CONTEXT_TALL_GRASS, |e| {
        if e.mem.u32(base + 0x34) == 0 {
            make_constant_map(e, base, 0x34, 0);
            let entries = [
                [
                    WORLD_VIEW_PROJ_TRANSPOSE_010A1E50,
                    0x2000_0009,
                    0,
                    9,
                    4,
                    0,
                    0,
                    0,
                    0,
                    0,
                ],
                vector_entry(
                    SHADOW_PROJ_TRANSFORM_010AF648,
                    0xd,
                    SHADOW_PROJECTION_011FD884,
                ),
                vector_entry(FOG_PARAM_010B8C54, 0xf, FOG_PARAM_011FA280),
                vector_entry(FOG_COLOR_010B8C48, 0xe, FOG_COLOR_011FA290),
                [
                    GROUPED_CONSTANTS_010B8C34,
                    0x1000_0009,
                    0,
                    0,
                    9,
                    empty,
                    0x90,
                    4,
                    LIGHT_DIRECTION_01200510,
                    0,
                ],
            ];
            for words in entries {
                add_constant_entry(e, base, 0x34, words);
            }
            let count = u32::from(e.mem.u16(base + 0x1ac));
            let instances = e.mem.u32(base + 0x1a4);
            add_constant_entry(
                e,
                base,
                0x34,
                [
                    INSTANCE_DATA_010B8C24,
                    0x1000_0009,
                    0,
                    0x14,
                    count,
                    empty,
                    count << 4,
                    4,
                    instances,
                    0,
                ],
            );
            let map = e.mem.u32(base + 0x34);
            let entry = e.vcall(map, 0x70, &args![INSTANCE_DATA_010B8C24]).u32();
            e.mem.set_u32(base + 0x1a8, entry);
        }
        if e.mem.u32(base + 0x30) == 0 {
            make_constant_map(e, base, 0x30, 2);
            for (name, register, offset) in [
                (POINT_LIGHT_COLOR_010B8C10, 2u32, 0x1b0u32),
                (POINT_LIGHT_DATA_010B8BFC, 4, 0x1c0),
                (ALPHA_TEST_REF_010B8BEC, 3, 0x1d0),
            ] {
                add_constant_entry(e, base, 0x30, vector_entry(name, register, base + offset));
            }
        }
    });
}

use super::shader_inline::{set_up_sources, ShaderSource};
