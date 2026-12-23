//! BSShader: branch.
use super::FAMILY;
use engine_core::prelude::*;

const RENDERER: u32 = 0x011f_9508;

const VTABLE: u32 = 0x010b_c070;

const SPECULAR_VALUE: u32 = 0x011a_dbcc;

const BASE_PIXEL: u32 = 0x010a_f2d4;

const AMB_DIFF_DIR_TEXTURE_PIXEL: u32 = 0x010a_f21c;

const AMB_DIFF_DIR_AND_PT_PIXEL: u32 = 0x010a_f1ec;

const DIFFUSE_DIR_PIXEL: u32 = 0x010a_f294;

const DIFFUSE_PT_PIXEL: u32 = 0x010a_f2b4;

const SPECULAR_DIR_PIXEL: u32 = 0x010a_f244;

const SPECULAR_PT_PIXEL: u32 = 0x010a_f268;

const MACRO_VC: u32 = 0x010a_ed64;

const MACRO_TEX: u32 = 0x010a_ecac;

const MACRO_SPECMULT: u32 = 0x010a_f288;

const MACRO_FOG: u32 = 0x010a_ece0;

const EMPTY: u32 = 0x0101_1584;

const FORMAT_STB1_PIXEL: u32 = 0x010b_c060;

const PIXEL_FRAME_BYTES: u32 = 0x684;

const PIXEL_NUMBER: u32 = 0x318;

const PIXEL_PATH: u32 = 0x478;

const PIXEL_NAME: u32 = 0x57c;

const PIXEL_BLOCKS: u32 = 0x20;

const PASSES: u32 = 0x0120_2350;

const PASSES_END: u32 = 0x0120_23c8;

const AD_VERTEX: u32 = 0x010a_eb54;

const ADTS_VERTEX: u32 = 0x010a_ebf4;

const DIFFUSE_PT_VERTEX: u32 = 0x010a_eb34;

const SPECULAR_VERTEX: u32 = 0x010a_eb14;

const SIMPLE_SHADOW_VERTEX: u32 = 0x010a_e968;

const BASE_VERTEX: u32 = 0x010a_eda8;

const AMB_DIFFUSE_DIR_TEXTURE_VERTEX: u32 = 0x010a_ece4;

const AMB_DIFFUSE_DIR_AND_PT_VERTEX: u32 = 0x010a_ecb8;

const DIFFUSE_DIR_VERTEX: u32 = 0x010a_ed68;

const DIFFUSE_PT_1X_VERTEX: u32 = 0x010a_ed88;

const SPECULAR_DIR_VERTEX: u32 = 0x010a_ed10;

const SPECULAR_PT_VERTEX: u32 = 0x010a_ed34;

const MACRO_LIGHTS: u32 = 0x010a_eb98;

const MACRO_PROJ_SHADOW: u32 = 0x010a_eba0;

const MACRO_SPECULAR: u32 = 0x010a_eb8c;

const MACRO_POINT: u32 = 0x010a_eb0c;

const MACRO_NUM_PT_LIGHTS: u32 = 0x010a_eafc;

const MACRO_SHADOWMAP: u32 = 0x010a_e95c;

const MACRO_TREE: u32 = 0x0101_c544;

const VALUE_2: u32 = 0x0106_3f3c;

const VALUE_3: u32 = 0x0106_3f30;

const FORMAT_STB1_VERTEX: u32 = 0x010b_c050;

const FORMAT_STB2_VERTEX: u32 = 0x010b_c040;

const PROFILE_VS_1_1: u32 = 0x010a_93ec;

const PROFILE_VS_2_0: u32 = 0x010a_93e4;

const SHADER_MODEL: u32 = 0x011f_91c0;

const VERTEX_FRAME_BYTES: u32 = 0xb10;

const VERTEX_BUFFERS: ShaderBuffers = ShaderBuffers {
    name: 0x904,
    path: 0xa08,
};

const VERTEX_SOURCES: [ShaderSource; 30] = [
    ShaderSource {
        offset: 0x60c,
        words: &[BASE_VERTEX, MACRO_TREE, EMPTY, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x658,
        words: &[
            AMB_DIFFUSE_DIR_TEXTURE_VERTEX,
            MACRO_TREE,
            EMPTY,
            MACRO_VC,
            EMPTY,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x6a4,
        words: &[
            AMB_DIFFUSE_DIR_TEXTURE_VERTEX,
            MACRO_TREE,
            EMPTY,
            MACRO_VC,
            EMPTY,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x6f0,
        words: &[AMB_DIFFUSE_DIR_AND_PT_VERTEX, MACRO_TREE, EMPTY, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x73c,
        words: &[DIFFUSE_DIR_VERTEX, MACRO_TREE, EMPTY, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x788,
        words: &[DIFFUSE_PT_1X_VERTEX, MACRO_TREE, EMPTY, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x7d4,
        words: &[BASE_VERTEX, MACRO_TREE, EMPTY, MACRO_VC, EMPTY, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x820,
        words: &[SPECULAR_DIR_VERTEX, MACRO_TREE, EMPTY, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x86c,
        words: &[SPECULAR_PT_VERTEX, MACRO_TREE, EMPTY, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x8b8,
        words: &[BASE_VERTEX, MACRO_TREE, EMPTY, MACRO_FOG, EMPTY, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x1c,
        words: &[AD_VERTEX, MACRO_LIGHTS, VALUE_2, MACRO_TREE, EMPTY, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x68,
        words: &[
            AD_VERTEX,
            MACRO_LIGHTS,
            VALUE_2,
            MACRO_PROJ_SHADOW,
            EMPTY,
            MACRO_TREE,
            EMPTY,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0xb4,
        words: &[AD_VERTEX, MACRO_LIGHTS, VALUE_3, MACRO_TREE, EMPTY, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x100,
        words: &[
            AD_VERTEX,
            MACRO_LIGHTS,
            VALUE_3,
            MACRO_PROJ_SHADOW,
            EMPTY,
            MACRO_TREE,
            EMPTY,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x14c,
        words: &[ADTS_VERTEX, MACRO_TREE, EMPTY, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x198,
        words: &[ADTS_VERTEX, MACRO_PROJ_SHADOW, EMPTY, MACRO_TREE, EMPTY, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x1e4,
        words: &[ADTS_VERTEX, MACRO_LIGHTS, VALUE_2, MACRO_TREE, EMPTY, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x230,
        words: &[
            ADTS_VERTEX,
            MACRO_LIGHTS,
            VALUE_2,
            MACRO_PROJ_SHADOW,
            EMPTY,
            MACRO_TREE,
            EMPTY,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x27c,
        words: &[ADTS_VERTEX, MACRO_SPECULAR, EMPTY, MACRO_TREE, EMPTY, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x2c8,
        words: &[
            ADTS_VERTEX,
            MACRO_SPECULAR,
            EMPTY,
            MACRO_PROJ_SHADOW,
            EMPTY,
            MACRO_TREE,
            EMPTY,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x314,
        words: &[
            ADTS_VERTEX,
            MACRO_SPECULAR,
            EMPTY,
            MACRO_LIGHTS,
            VALUE_2,
            MACRO_TREE,
            EMPTY,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x360,
        words: &[
            ADTS_VERTEX,
            MACRO_SPECULAR,
            EMPTY,
            MACRO_LIGHTS,
            VALUE_2,
            MACRO_PROJ_SHADOW,
            EMPTY,
            MACRO_TREE,
            EMPTY,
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
        offset: 0x3ac,
        words: &[
            DIFFUSE_PT_VERTEX,
            MACRO_LIGHTS,
            VALUE_2,
            MACRO_TREE,
            EMPTY,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x3f8,
        words: &[
            DIFFUSE_PT_VERTEX,
            MACRO_LIGHTS,
            VALUE_3,
            MACRO_TREE,
            EMPTY,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x444,
        words: &[SPECULAR_VERTEX, MACRO_TREE, EMPTY, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x490,
        words: &[
            SPECULAR_VERTEX,
            MACRO_PROJ_SHADOW,
            EMPTY,
            MACRO_TREE,
            EMPTY,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x4dc,
        words: &[SPECULAR_VERTEX, MACRO_POINT, EMPTY, MACRO_TREE, EMPTY, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x528,
        words: &[
            SPECULAR_VERTEX,
            MACRO_NUM_PT_LIGHTS,
            VALUE_2,
            MACRO_POINT,
            EMPTY,
            MACRO_TREE,
            EMPTY,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x574,
        words: &[
            SPECULAR_VERTEX,
            MACRO_NUM_PT_LIGHTS,
            VALUE_3,
            MACRO_POINT,
            EMPTY,
            MACRO_TREE,
            EMPTY,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x5c0,
        words: &[
            SIMPLE_SHADOW_VERTEX,
            MACRO_SHADOWMAP,
            EMPTY,
            MACRO_TREE,
            EMPTY,
            0,
        ],
        cleared: 0x34,
    },
];

const DESTRUCT: u32 = 0x00b6_6f20;

use super::bs_shader::clear_pass as pass_pointer_clear;

use super::render_targets::construct_pointer_array;

const COMPILE_PIXEL_SHADER: u32 = 0x00be_1750;

fn fill_block(e: &mut Engine, block: u32, words: &[u32], cleared: u32) {
    for (index, word) in words.iter().enumerate() {
        e.mem
            .set_u32(block + 4 * u32::try_from(index).unwrap(), *word);
    }
    let rest = block + 4 * u32::try_from(words.len()).unwrap();
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, crate::word_as(rest), 0, crate::word_as(cleared))
    );
}

fn clear_shader_pointers(e: &mut Engine, base: u32) {
    for index in 0..0x1eu32 {
        super::bs_shader::clear_pointer(e, base + 0x8c + 4 * index);
    }
    for index in 0..0xau32 {
        super::bs_shader::clear_pointer(e, base + 0x104 + 4 * index);
    }
    let mut slot = PASSES;
    while slot < PASSES_END {
        pass_pointer_clear(e, slot);
        slot += 4;
    }
}
// Typed from 00bd3270
pub fn setup_constants(e: &mut Engine, this: Ptr, word: u32) -> u32 {
    typed_call!(crate::draw::FAMILY, 0x00b7_b450, crate::draw::setups::setup_pass_constants(e, crate::word_as(this), crate::word_as(word)); registers this, word)
        .u32()
}

// Typed from 00bd3280
pub fn load_vertex(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    e.with_stack(VERTEX_FRAME_BYTES, |e, frame| {
        let frame = frame.addr();
        set_up_sources(e, frame, &VERTEX_SOURCES);
        for index in 0..10u32 {
            compile_indexed_or_clear(
                e,
                this,
                frame,
                &VERTEX_BUFFERS,
                0x60c + 0x4c * index,
                this + 0x8c + 4 * index,
                FORMAT_STB1_VERTEX,
                index,
                PROFILE_VS_1_1,
                false,
            );
        }
        if e.global::<i32>(SHADER_MODEL) < 2 {
            return;
        }
        for index in 0..20u32 {
            let shader = super::shader_inline::compile_source(
                e,
                this,
                frame,
                &VERTEX_BUFFERS,
                frame + 0x1c + 0x4c * index,
                FORMAT_STB2_VERTEX,
                Some(index),
                PROFILE_VS_2_0,
                false,
            );
            super::bs_shader::assign_pointer(e, this + 0xb4 + 4 * index, shader);
        }
    });
}

// Typed from 00bd3c60
pub fn load_pixel(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    e.with_stack(PIXEL_FRAME_BYTES, |e, frame| {
        let frame = frame.addr();
        let number = frame + PIXEL_NUMBER;
        let value = x87_load32(e.global::<u32>(SPECULAR_VALUE));
        typed_call!(crate::crt::FAMILY, 0x00ec_dd16, crate::crt::text::gcvt(e, value, crate::word_as(0xcu32), crate::word_as(number)));
        let empty = EMPTY;
        let blocks: [(&[u32], u32); 10] = [
            (&[BASE_PIXEL, 0], 0x44),
            (
                &[
                    AMB_DIFF_DIR_TEXTURE_PIXEL,
                    MACRO_VC,
                    empty,
                    0,
                ],
                0x3c,
            ),
            (
                &[
                    AMB_DIFF_DIR_TEXTURE_PIXEL,
                    MACRO_VC,
                    empty,
                    0,
                ],
                0x3c,
            ),
            (&[AMB_DIFF_DIR_AND_PT_PIXEL, 0], 0x44),
            (&[DIFFUSE_DIR_PIXEL, 0], 0x44),
            (&[DIFFUSE_PT_PIXEL, 0], 0x44),
            (
                &[
                    BASE_PIXEL,
                    MACRO_TEX,
                    empty,
                    MACRO_VC,
                    empty,
                    0,
                ],
                0x34,
            ),
            (
                &[
                    SPECULAR_DIR_PIXEL,
                    MACRO_SPECMULT,
                    number,
                    0,
                ],
                0x3c,
            ),
            (
                &[
                    SPECULAR_PT_PIXEL,
                    MACRO_SPECMULT,
                    number,
                    0,
                ],
                0x3c,
            ),
            (&[BASE_PIXEL, MACRO_FOG, empty, 0], 0x3c),
        ];
        for (index, (words, cleared)) in blocks.iter().enumerate() {
            let block = frame + PIXEL_BLOCKS + 0x4c * u32::try_from(index).unwrap();
            fill_block(e, block, words, *cleared);
        }
        let profile = typed_call!(FAMILY, 0x00b4_f380, crate::shader::manager::pixel_profile(e, crate::word_as(1u32)); words 1u32);
        for index in 0..10u32 {
            let block = frame + PIXEL_BLOCKS + 0x4c * index;
            let slot = this + 0x104 + 4 * index;
            let file = e.mem.u32(block);
            if file == 0 {
                super::bs_shader::clear_pointer(e, slot);
                continue;
            }
            engine_core::typed_call!(crate::shader::FAMILY, 0x00be_0c00, crate::shader::shader_base::make_path(e, crate::word_as(file), crate::word_as(frame + PIXEL_PATH)));
            typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![frame + PIXEL_NAME, 0x104u32, FORMAT_STB1_PIXEL, index]); words frame + PIXEL_NAME, 0x104u32, FORMAT_STB1_PIXEL, index);
            let shader = e
                .call(
                    COMPILE_PIXEL_SHADER,
                    &args![
                        this,
                        frame + PIXEL_PATH,
                        block + 4,
                        profile,
                        frame + PIXEL_NAME
                    ],
                )
                .u32();
            super::bs_shader::assign_pointer(e, slot, shader);
        }
    });
}

// Typed from 00bd3f80
pub fn load(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.vcall(base, 0x144, &args![]);
    e.vcall(base, 0x15c, &args![]);
    if e.global::<i32>(SHADER_MODEL) >= 2 {
        e.vcall(base, 0x160, &args![]);
    }
}

// Typed from 00bd3fc0
pub fn setup_geometry(e: &mut Engine, _this: Ptr, geometry: Ptr) -> bool {
    let geometry = geometry.addr();
    let property = typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(
            e,
            crate::word_as(geometry),
            crate::word_as(3u32)
        )
    );
    let property = if property != 0 && e.mem.u32(property + 0x1c) == 0xa {
        property
    } else {
        0
    };
    let vtable = e.mem.u32(property);
    let target = e.mem.u32(vtable + 0x9c);
    e.mem.set_u32(property + 0x58, 4);
    e.call(target, &args![property, geometry]);
    true
}

// Typed from 00bd4000
pub fn load_table(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let mut slot = PASSES;
    loop {
        let pass = e.mem.u32(slot);
        e.vcall(base, 0x128, &args![pass]);
        slot += 4;
        if slot >= PASSES_END {
            break;
        }
    }
}

// Typed from 00bd44c0
pub fn construct(e: &mut Engine, this: Ptr, declaration: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00b7_9b00,
        crate::shader::d3d_renderer_misc::bs_shader_derived_construct(
            e,
            crate::word_as(base),
            crate::word_as(declaration),
            Ptr::new(0),
            Ptr::new(0),
            Ptr::new(0)
        )
    );
    e.mem.set_u32(base, VTABLE);
    construct_pointer_array(e, base + 0x8c, 0x1e, DESTRUCT);
    construct_pointer_array(e, base + 0x104, 0xa, DESTRUCT);
    e.mem.set_u32(base + 0x68, 5);
    this
}

// Typed from 00bd4570
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    clear_shader_pointers(e, base);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base + 0x104),
            4,
            crate::word_as(0xau32),
            crate::word_as(DESTRUCT)
        )
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base + 0x8c),
            4,
            crate::word_as(0x1eu32),
            crate::word_as(DESTRUCT)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b7_9de0,
        crate::dispatch::unplaced_b_g4_a::fn_00b79de0(e, Ptr::new(base))
    );
}

// Typed from 00bd46a0
pub fn reset(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00be_0870,
        crate::dispatch::unplaced_b_g4_a::fn_00be0870(e, Ptr::new(base))
    );
    clear_shader_pointers(e, base);
    true
}

// Typed from 00bd4750
pub fn create(e: &mut Engine) -> Ptr {
    let renderer = e.global::<u32>(RENDERER);
    let declaration = typed_call!(
        FAMILY,
        0x00e7_6700,
        crate::shader::d3d_xenon_decl::xenon_shader_declaration_create(
            e,
            crate::word_as(renderer),
            6,
            1
        )
    )
    .addr();
    for entry in [
        [0u32, 0, 0, 2, 0],
        [1, 3, 3, 2, 0],
        [2, 7, 5, 1, 0],
        [3, 0xe, 0xd, 2, 0],
        [4, 0xf, 0xe, 2, 0],
    ] {
        e.vcall(declaration, 0x8c, &entry);
    }
    e.vcall(
        declaration,
        0x94,
        &args![0u32, 5u32, 0xau32, 0x8000_0000u32, 3u32, 2u32, 0u32, 0u32],
    );
    e.vcall(declaration, 0xb4, &args![]);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x12c)
    );
    let shader = if block != 0 {
        typed_call!(
            FAMILY,
            0x00bd_44c0,
            crate::shader::branch::construct(e, crate::word_as(block), crate::word_as(declaration))
        )
        .addr()
    } else {
        0
    };
    for slot in [0x4cu32, 0x144, 0x150, 0x11c] {
        e.vcall(shader, slot, &args![]);
    }
    e.vcall(shader, 0xc0, &args![declaration]);
    Ptr::new(shader)
}

use super::shader_inline::{compile_indexed_or_clear, set_up_sources, ShaderBuffers, ShaderSource};
