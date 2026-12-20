//! BSShader: water programs.
use super::FAMILY;
use engine_core::prelude::*;
struct WaterPixelBlock {
    lighting: bool,
    macros: &'static [u32],
    cleared: u32,
}

const TLS_CONTEXT: u32 = 0x2b4;

const CONTEXT_WATER: u32 = 0x1d;

const RENDERER_011F9508: u32 = 0x011f_9508;

const WATER_SHADER_VTABLE_010AF9E0: u32 = 0x010a_f9e0;

const SHADER_MODEL_011F91C0: u32 = 0x011f_91c0;

const WATER_SHADER_011FF370: u32 = 0x011f_f370;

const FLOATS_011FF458: u32 = 0x011f_f458;

const W_VERTEX_SOURCE_010AFC20: u32 = 0x010a_fc20;

const W_MACRO_VERTEX_COLORS_010AFC00: u32 = 0x010a_fc00;

const W_MACRO_LIGHTING_010AFBE4: u32 = 0x010a_fbe4;

const W_PROFILE_VS_1_1_010A93EC: u32 = 0x010a_93ec;

const W_PIXEL_SOURCE_2_AB_010AFBB8: u32 = 0x010a_fbb8;

const W_PIXEL_SOURCE_2_0_010AFB9C: u32 = 0x010a_fb9c;

const W_LIGHTING_SOURCE_010AFB78: u32 = 0x010a_fb78;

const W_PIXEL_NAME_FORMAT_010AFB1C: u32 = 0x010a_fb1c;

const W_EMPTY: u32 = 0x0101_1584;

const W_WATER: u32 = 0x0102_3014;

const W_REFLECTIONS: u32 = 0x010a_fb6c;

const W_REFRACTIONS: u32 = 0x010a_fb58;

const W_DEPTH: u32 = 0x010a_fb64;

const W_FOG: u32 = 0x010a_ece0;

const W_INTERIORWATER: u32 = 0x010a_fb48;

const W_UNDERWATER: u32 = 0x010a_fb3c;

const W_WADING: u32 = 0x010a_fb34;

const W_STENCIL: u32 = 0x010a_fb2c;

const W_LOD: u32 = 0x0103_9578;

const W_PROFILE_PS_3_0_010A93B4: u32 = 0x010a_93b4;

const W_PROFILE_PS_2_B_010A93BC: u32 = 0x010a_93bc;

const W_PROFILE_PS_2_A_010A93C4: u32 = 0x010a_93c4;

const W_PROFILE_PS_2_0_010A93CC: u32 = 0x010a_93cc;

const W_FRAME_BYTES: u32 = 0x1070;

const W_BUFFERS: ShaderBuffers = ShaderBuffers {
    name: 0xd58,
    path: 0xe5c,
};

const W_PIXEL_FILE_BUFFER: u32 = 0xc58;

const W_LIGHTING_FILE_BUFFER: u32 = 0xf60;

const W_VERTEX_STEPS: [(ShaderSource, u32, u32); 3] = [
    (
        ShaderSource {
            offset: 0xb74,
            words: &[W_VERTEX_SOURCE_010AFC20, 0, 0, 0, 0],
            cleared: 0x38,
        },
        0x010a_fc10,
        0x194,
    ),
    (
        ShaderSource {
            offset: 0xc0c,
            words: &[
                W_VERTEX_SOURCE_010AFC20,
                W_MACRO_VERTEX_COLORS_010AFC00,
                W_EMPTY,
                0,
            ],
            cleared: 0x3c,
        },
        0x010a_fbf0,
        0x198,
    ),
    (
        ShaderSource {
            offset: 0xbc0,
            words: &[
                W_VERTEX_SOURCE_010AFC20,
                W_MACRO_LIGHTING_010AFBE4,
                W_EMPTY,
                0,
            ],
            cleared: 0x3c,
        },
        0x010a_fbd4,
        0x19c,
    ),
];

const W_PIXEL_BLOCKS: [WaterPixelBlock; 38] = [
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER,
            W_EMPTY,
            W_REFLECTIONS,
            W_EMPTY,
            W_REFRACTIONS,
            W_EMPTY,
            W_DEPTH,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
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
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER,
            W_EMPTY,
            W_REFRACTIONS,
            W_EMPTY,
            W_DEPTH,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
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
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER,
            W_EMPTY,
            W_REFLECTIONS,
            W_EMPTY,
            W_DEPTH,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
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
    WaterPixelBlock {
        lighting: false,
        macros: &[W_WATER, W_EMPTY, W_DEPTH, W_EMPTY, W_FOG, W_EMPTY, 0],
        cleared: 0x2c,
    },
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER,
            W_EMPTY,
            W_REFLECTIONS,
            W_EMPTY,
            W_REFRACTIONS,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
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
    WaterPixelBlock {
        lighting: false,
        macros: &[W_WATER, W_EMPTY, W_REFRACTIONS, W_EMPTY, W_FOG, W_EMPTY, 0],
        cleared: 0x2c,
    },
    WaterPixelBlock {
        lighting: false,
        macros: &[W_WATER, W_EMPTY, W_REFLECTIONS, W_EMPTY, W_FOG, W_EMPTY, 0],
        cleared: 0x2c,
    },
    WaterPixelBlock {
        lighting: false,
        macros: &[W_WATER, W_EMPTY, W_FOG, W_EMPTY, 0],
        cleared: 0x34,
    },
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER,
            W_EMPTY,
            W_INTERIORWATER,
            W_EMPTY,
            W_REFLECTIONS,
            W_EMPTY,
            W_REFRACTIONS,
            W_EMPTY,
            W_DEPTH,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
            0,
            0,
            0,
            0,
            0,
            0,
        ],
        cleared: 0x0,
    },
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER,
            W_EMPTY,
            W_INTERIORWATER,
            W_EMPTY,
            W_REFRACTIONS,
            W_EMPTY,
            W_DEPTH,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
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
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER,
            W_EMPTY,
            W_INTERIORWATER,
            W_EMPTY,
            W_REFLECTIONS,
            W_EMPTY,
            W_DEPTH,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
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
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER,
            W_EMPTY,
            W_INTERIORWATER,
            W_EMPTY,
            W_DEPTH,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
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
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER,
            W_EMPTY,
            W_INTERIORWATER,
            W_EMPTY,
            W_REFLECTIONS,
            W_EMPTY,
            W_REFRACTIONS,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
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
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER,
            W_EMPTY,
            W_INTERIORWATER,
            W_EMPTY,
            W_REFRACTIONS,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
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
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER,
            W_EMPTY,
            W_INTERIORWATER,
            W_EMPTY,
            W_REFLECTIONS,
            W_EMPTY,
            W_DEPTH,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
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
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER,
            W_EMPTY,
            W_INTERIORWATER,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
            0,
        ],
        cleared: 0x2c,
    },
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_UNDERWATER,
            W_EMPTY,
            W_REFRACTIONS,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
            0,
        ],
        cleared: 0x2c,
    },
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER,
            W_EMPTY,
            W_REFLECTIONS,
            W_EMPTY,
            W_REFRACTIONS,
            W_EMPTY,
            W_WADING,
            W_EMPTY,
            W_DEPTH,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
            0,
            0,
            0,
            0,
            0,
            0,
        ],
        cleared: 0x0,
    },
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER,
            W_EMPTY,
            W_REFRACTIONS,
            W_EMPTY,
            W_WADING,
            W_EMPTY,
            W_DEPTH,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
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
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER,
            W_EMPTY,
            W_REFLECTIONS,
            W_EMPTY,
            W_WADING,
            W_EMPTY,
            W_DEPTH,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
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
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER, W_EMPTY, W_WADING, W_EMPTY, W_DEPTH, W_EMPTY, W_FOG, W_EMPTY, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0,
        ],
        cleared: 0x0,
    },
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER,
            W_EMPTY,
            W_REFLECTIONS,
            W_EMPTY,
            W_REFRACTIONS,
            W_EMPTY,
            W_WADING,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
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
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER,
            W_EMPTY,
            W_REFRACTIONS,
            W_EMPTY,
            W_WADING,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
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
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER,
            W_EMPTY,
            W_REFLECTIONS,
            W_EMPTY,
            W_WADING,
            W_EMPTY,
            W_DEPTH,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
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
    WaterPixelBlock {
        lighting: false,
        macros: &[W_WATER, W_EMPTY, W_WADING, W_EMPTY, W_FOG, W_EMPTY, 0],
        cleared: 0x2c,
    },
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER,
            W_EMPTY,
            W_INTERIORWATER,
            W_EMPTY,
            W_REFLECTIONS,
            W_EMPTY,
            W_REFRACTIONS,
            W_EMPTY,
            W_WADING,
            W_EMPTY,
            W_DEPTH,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
            0,
            0,
            0,
            0,
        ],
        cleared: 0x0,
    },
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER,
            W_EMPTY,
            W_INTERIORWATER,
            W_EMPTY,
            W_REFRACTIONS,
            W_EMPTY,
            W_WADING,
            W_EMPTY,
            W_DEPTH,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
            0,
            0,
            0,
            0,
            0,
            0,
        ],
        cleared: 0x0,
    },
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER,
            W_EMPTY,
            W_INTERIORWATER,
            W_EMPTY,
            W_REFLECTIONS,
            W_EMPTY,
            W_WADING,
            W_EMPTY,
            W_DEPTH,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
            0,
            0,
            0,
            0,
            0,
            0,
        ],
        cleared: 0x0,
    },
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER,
            W_EMPTY,
            W_INTERIORWATER,
            W_EMPTY,
            W_WADING,
            W_EMPTY,
            W_DEPTH,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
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
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER,
            W_EMPTY,
            W_INTERIORWATER,
            W_EMPTY,
            W_REFLECTIONS,
            W_EMPTY,
            W_REFRACTIONS,
            W_EMPTY,
            W_WADING,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
            0,
            0,
            0,
            0,
            0,
            0,
        ],
        cleared: 0x0,
    },
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER,
            W_EMPTY,
            W_INTERIORWATER,
            W_EMPTY,
            W_REFRACTIONS,
            W_EMPTY,
            W_WADING,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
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
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER,
            W_EMPTY,
            W_INTERIORWATER,
            W_EMPTY,
            W_REFLECTIONS,
            W_EMPTY,
            W_WADING,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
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
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER,
            W_EMPTY,
            W_INTERIORWATER,
            W_EMPTY,
            W_WADING,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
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
    WaterPixelBlock {
        lighting: false,
        macros: &[
            W_WATER,
            W_EMPTY,
            W_REFLECTIONS,
            W_EMPTY,
            W_LOD,
            W_EMPTY,
            W_FOG,
            W_EMPTY,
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
    WaterPixelBlock {
        lighting: false,
        macros: &[W_WATER, W_EMPTY, W_LOD, W_EMPTY, W_FOG, W_EMPTY, 0],
        cleared: 0x2c,
    },
    WaterPixelBlock {
        lighting: false,
        macros: &[W_STENCIL, W_EMPTY, 0],
        cleared: 0x3c,
    },
    WaterPixelBlock {
        lighting: true,
        macros: &[0],
        cleared: 0x44,
    },
    WaterPixelBlock {
        lighting: true,
        macros: &[W_WADING, W_EMPTY, 0],
        cleared: 0x3c,
    },
];

const WATER_ASSIGNMENTS: [(u32, u32, u32, u32, u32, WaterAssign); 74] = [
    (0x6c, 0x194, 0x1a0, 0x011f_f120, 0x3e, WaterAssign::Inline),
    (0x70, 0x194, 0x1a4, 0x011f_f124, 0x3e, WaterAssign::Inline),
    (0x74, 0x194, 0x1a8, 0x011f_f128, 0x3e, WaterAssign::Inline),
    (0x78, 0x194, 0x1ac, 0x011f_f12c, 0x3e, WaterAssign::Inline),
    (0x7c, 0x194, 0x1b0, 0x011f_f130, 0x2e, WaterAssign::Inline),
    (0x80, 0x194, 0x1b4, 0x011f_f134, 0x2e, WaterAssign::Inline),
    (0x84, 0x194, 0x1b8, 0x011f_f138, 0x2e, WaterAssign::Inline),
    (0x88, 0x194, 0x1bc, 0x011f_f13c, 0x2e, WaterAssign::Inline),
    (0x8c, 0x194, 0x1c0, 0x011f_f140, 0x1e, WaterAssign::Inline),
    (0x90, 0x194, 0x1c4, 0x011f_f144, 0x1e, WaterAssign::Inline),
    (0x94, 0x194, 0x1c8, 0x011f_f148, 0x1e, WaterAssign::Inline),
    (0x98, 0x194, 0x1cc, 0x011f_f14c, 0x1e, WaterAssign::Inline),
    (0x9c, 0x194, 0x1d0, 0x011f_f150, 0xe, WaterAssign::Inline),
    (0xa0, 0x194, 0x1d4, 0x011f_f154, 0xe, WaterAssign::Inline),
    (0xa4, 0x194, 0x1d8, 0x011f_f158, 0xe, WaterAssign::Inline),
    (0xa8, 0x194, 0x1dc, 0x011f_f15c, 0xe, WaterAssign::Inline),
    (0xac, 0x194, 0x1e0, 0x011f_f160, 0xe, WaterAssign::Inline),
    (0xb0, 0x194, 0x1e4, 0x011f_f164, 0x3e, WaterAssign::Inline),
    (0xb4, 0x194, 0x1e8, 0x011f_f168, 0x3e, WaterAssign::Inline),
    (0xb8, 0x194, 0x1ec, 0x011f_f16c, 0x3e, WaterAssign::Inline),
    (0xbc, 0x194, 0x1f0, 0x011f_f170, 0x3e, WaterAssign::Inline),
    (0xc0, 0x194, 0x1f4, 0x011f_f174, 0x2e, WaterAssign::Inline),
    (0xc4, 0x194, 0x1f8, 0x011f_f178, 0x2e, WaterAssign::Inline),
    (0xc8, 0x194, 0x1fc, 0x011f_f17c, 0x2e, WaterAssign::Inline),
    (0xcc, 0x194, 0x200, 0x011f_f180, 0x2e, WaterAssign::Inline),
    (0xd0, 0x194, 0x204, 0x011f_f184, 0x1e, WaterAssign::Inline),
    (0xd4, 0x194, 0x208, 0x011f_f188, 0x1e, WaterAssign::Inline),
    (0xd8, 0x194, 0x20c, 0x011f_f18c, 0x1e, WaterAssign::Inline),
    (0xdc, 0x194, 0x210, 0x011f_f190, 0x1e, WaterAssign::Inline),
    (0xe0, 0x194, 0x214, 0x011f_f190, 0xe, WaterAssign::Inline),
    (0xe4, 0x194, 0x218, 0x011f_f198, 0xe, WaterAssign::Inline),
    (0xe8, 0x194, 0x21c, 0x011f_f19c, 0xe, WaterAssign::Inline),
    (0xec, 0x194, 0x220, 0x011f_f1a0, 0xe, WaterAssign::Inline),
    (0xf0, 0x194, 0x224, 0x011f_f1a4, 0x2e, WaterAssign::Inline),
    (0xf4, 0x194, 0x228, 0x011f_f1a8, 0x2e, WaterAssign::Inline),
    (0xf8, 0x194, 0x22c, 0x011f_f1ac, 0x0, WaterAssign::Inline),
    (0xfc, 0x19c, 0x230, 0x011f_f1b0, 0x4e, WaterAssign::Inline),
    (0x100, 0x19c, 0x234, 0x011f_f1b4, 0x4e, WaterAssign::Inline),
    (0x104, 0x198, 0x1a0, 0x011f_f1b8, 0x3e, WaterAssign::Inline),
    (0x108, 0x198, 0x1a4, 0x011f_f1bc, 0x3e, WaterAssign::Inline),
    (0x10c, 0x198, 0x1a8, 0x011f_f1c0, 0x3e, WaterAssign::Inline),
    (0x110, 0x198, 0x1ac, 0x011f_f1c4, 0x3e, WaterAssign::Inline),
    (0x114, 0x198, 0x1b0, 0x011f_f1c8, 0x2e, WaterAssign::Inline),
    (0x118, 0x198, 0x1b4, 0x011f_f1cc, 0x2e, WaterAssign::Inline),
    (0x11c, 0x198, 0x1b8, 0x011f_f1d0, 0x2e, WaterAssign::Inline),
    (0x120, 0x198, 0x1bc, 0x011f_f1d4, 0x2e, WaterAssign::Inline),
    (0x124, 0x198, 0x1c0, 0x011f_f1d8, 0x1e, WaterAssign::Inline),
    (0x128, 0x198, 0x1c4, 0x011f_f1dc, 0x1e, WaterAssign::Inline),
    (0x12c, 0x198, 0x1c8, 0x011f_f1e0, 0x1e, WaterAssign::Inline),
    (0x130, 0x198, 0x1cc, 0x011f_f1e4, 0x1e, WaterAssign::Inline),
    (
        0x134,
        0x198,
        0x1d0,
        0x011f_f1e8,
        0xe,
        WaterAssign::InlineVertex,
    ),
    (0x138, 0x198, 0x1d4, 0x011f_f1ec, 0xe, WaterAssign::Helpers),
    (0x13c, 0x198, 0x1d8, 0x011f_f1f0, 0xe, WaterAssign::Helpers),
    (0x140, 0x198, 0x1dc, 0x011f_f1f4, 0xe, WaterAssign::Helpers),
    (0x144, 0x198, 0x1e0, 0x011f_f1f8, 0xe, WaterAssign::Helpers),
    (0x148, 0x198, 0x1e4, 0x011f_f1fc, 0x3e, WaterAssign::Helpers),
    (0x14c, 0x198, 0x1e8, 0x011f_f200, 0x3e, WaterAssign::Helpers),
    (0x150, 0x198, 0x1ec, 0x011f_f204, 0x3e, WaterAssign::Helpers),
    (0x154, 0x198, 0x1f0, 0x011f_f208, 0x3e, WaterAssign::Helpers),
    (0x158, 0x198, 0x1f4, 0x011f_f20c, 0x2e, WaterAssign::Helpers),
    (0x15c, 0x198, 0x1f8, 0x011f_f210, 0x2e, WaterAssign::Helpers),
    (0x160, 0x198, 0x1fc, 0x011f_f214, 0x2e, WaterAssign::Helpers),
    (0x164, 0x198, 0x200, 0x011f_f218, 0x2e, WaterAssign::Helpers),
    (0x168, 0x194, 0x204, 0x011f_f21c, 0x1e, WaterAssign::Helpers),
    (0x16c, 0x194, 0x208, 0x011f_f220, 0x1e, WaterAssign::Helpers),
    (0x170, 0x194, 0x20c, 0x011f_f224, 0x1e, WaterAssign::Helpers),
    (0x174, 0x194, 0x210, 0x011f_f228, 0x1e, WaterAssign::Helpers),
    (0x178, 0x194, 0x214, 0x011f_f228, 0xe, WaterAssign::Helpers),
    (0x17c, 0x194, 0x218, 0x011f_f230, 0xe, WaterAssign::Helpers),
    (0x180, 0x194, 0x21c, 0x011f_f234, 0xe, WaterAssign::Helpers),
    (0x184, 0x194, 0x220, 0x011f_f238, 0xe, WaterAssign::Helpers),
    (0x188, 0x198, 0x22c, 0x011f_f23c, 0x0, WaterAssign::Helpers),
    (0x18c, 0x19c, 0x230, 0x011f_f240, 0x4e, WaterAssign::Helpers),
    (0x190, 0x19c, 0x234, 0x011f_f244, 0x4e, WaterAssign::Helpers),
];

const CALL_00BE0870: u32 = 0x00be_0870;

const DEFAULT_WORDS_011A9BD0: u32 = 0x011a_9bd0;

const BLOCK_011FF4C8: u32 = 0x011f_f4c8;

const BLOCK_011FF578: u32 = 0x011f_f578;

const ENTRIES_011FF4A0: u32 = 0x011f_f4a0;

const ENTRIES_011FF4AC: u32 = 0x011f_f4ac;

const ENTRIES_END_011FF4C4: u32 = 0x011f_f4c4;

const COMMON_011FF588: u32 = 0x011f_f588;

const COMMON_011FF548: u32 = 0x011f_f548;

const LIGHT_COUNT_011FF658: u32 = 0x011f_f658;

const WORLD_VIEW_PROJ_TRANSPOSE_010A1E50: u32 = 0x010a_1e50;

const WORLD_TRANSPOSE_010A1F08: u32 = 0x010a_1f08;

const COMMON_DATA_010AFC60: u32 = 0x010a_fc60;

const VAR_AMOUNTS_010AFC54: u32 = 0x010a_fc54;

const FOG_DATA_010AFC4C: u32 = 0x010a_fc4c;

const DEPTH_DATA_010AF5B0: u32 = 0x010a_f5b0;

const SUN_LIGHT_DATA_010AFC3C: u32 = 0x010a_fc3c;

const LIGHT_DATA_010AF62C: u32 = 0x010a_f62c;

const DESTRUCT_00B79930: u32 = 0x00b7_9930;

const DESTRUCT_00B66F20: u32 = 0x00b6_6f20;

use super::bs_shader::clear_pass as pass_pointer_clear;

use super::bs_shader::stage_release;

use super::render_targets::construct_pointer_array;

const COMPILE_VERTEX_SHADER: u32 = 0x00be_0fe0;

const COMPILE_PIXEL_SHADER: u32 = 0x00be_1750;

use super::shader_inline::ShaderCompile;

fn compile_shader(
    e: &mut Engine,
    this: u32,
    frame: u32,
    buffers: &ShaderBuffers,
    step: &ShaderCompile,
) -> u32 {
    let block = frame + step.source;
    let file = e.mem.u32(block);
    let path = frame + buffers.path;
    let name = frame + buffers.name;
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_0c00,
        crate::shader::shader_base::make_path(e, crate::word_as(file), crate::word_as(path))
    );
    typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![name, 0x104u32, step.output]); words name, 0x104u32, step.output);
    let compile = if step.pixel {
        COMPILE_PIXEL_SHADER
    } else {
        COMPILE_VERTEX_SHADER
    };
    e.call(compile, &args![this, path, block + 4, step.profile, name])
        .u32()
}

fn compile_shaders(
    e: &mut Engine,
    this: u32,
    frame: u32,
    buffers: &ShaderBuffers,
    steps: &[ShaderCompile],
) {
    for step in steps {
        let shader = compile_shader(e, this, frame, buffers, step);
        super::bs_shader::assign_pointer(e, this + step.slot, shader);
    }
}

use super::bs_shader::pass_render_state;

const CONSTANT_EMPTY_NAME_01011584: u32 = 0x0101_1584;

use super::property::make_constant_map;

use super::property::add_constant_entry;

use super::beam::with_allocation_context;

#[derive(Clone, Copy)]
enum WaterAssign {
    Inline,
    InlineVertex,
    Helpers,
}

fn water_state(e: &mut Engine, slot: u32, state: u32, value: u32) {
    let pass = e.mem.u32(slot);
    pass_render_state(e, pass, state, value);
}

pub(super) fn move_words_up(e: &mut Engine, destination: u32, source: u32, count: u32) {
    for index in 0..count {
        let word = e.mem.u32(source + 4 * index);
        e.mem.set_u32(destination + 4 * index, word);
    }
}

fn keep_water_entry(e: &mut Engine, this: u32, slot: u32, name: u32, global: u32) {
    let map = e.mem.u32(this + slot);
    let entry = e.vcall(map, 0x70, &args![name]).u32();
    super::bs_shader::assign_pointer(e, global, entry);
}
// Typed from 00b824b0
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, WATER_SHADER_VTABLE_010AF9E0);
    for offset in [0x194u32, 0x198, 0x19c] {
        super::bs_shader::clear_pointer(e, base + offset);
    }
    for index in 0..0x4au32 {
        pass_pointer_clear(e, base + 0x6c + 4 * index);
    }
    for index in 0..0x26u32 {
        super::bs_shader::clear_pointer(e, base + 0x1a0 + 4 * index);
    }
    let words = [0u32, 4, 8, 0xc].map(|offset| e.global::<u32>(DEFAULT_WORDS_011A9BD0 + offset));
    e.set_global::<u32>(BLOCK_011FF4C8 + 0xc, words[3]);
    e.set_global::<u32>(BLOCK_011FF4C8 + 4, words[1]);
    e.set_global::<u32>(BLOCK_011FF578 + 4, words[1]);
    let last = e.global::<u32>(DEFAULT_WORDS_011A9BD0 + 0xc);
    e.set_global::<u32>(BLOCK_011FF4C8, words[0]);
    e.set_global::<u32>(BLOCK_011FF4C8 + 8, words[2]);
    move_words_up(e, BLOCK_011FF4C8 + 0x10, BLOCK_011FF4C8, 0x28);
    e.set_global::<u32>(BLOCK_011FF578, words[0]);
    e.set_global::<u32>(BLOCK_011FF578 + 8, words[2]);
    e.set_global::<u32>(BLOCK_011FF578 + 0xc, last);
    move_words_up(e, BLOCK_011FF578 + 0x10, BLOCK_011FF578, 0x78);
    for offset in [0x24cu32, 0x248, 0x244, 0x240, 0x23c, 0x238] {
        let held = e.mem.u32(base + offset);
        if held != 0 {
            super::bs_shader::release_reference(e, held);
        }
    }
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base + 0x1a0),
            4,
            crate::word_as(0x26u32),
            crate::word_as(DESTRUCT_00B66F20)
        )
    );
    for offset in [0x19cu32, 0x198, 0x194] {
        let held = e.mem.u32(base + offset);
        if held != 0 {
            super::bs_shader::release_reference(e, held);
        }
    }
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base + 0x6c),
            4,
            crate::word_as(0x4au32),
            crate::word_as(DESTRUCT_00B79930)
        )
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_0f10,
        crate::shader::shader_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00b827c0
pub fn load(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let tls = e.tls();
    let saved_context = e.mem.u32(tls.wrapping_add(TLS_CONTEXT));
    e.mem.set_u32(tls.wrapping_add(TLS_CONTEXT), CONTEXT_WATER);
    e.with_stack(W_FRAME_BYTES, |e, frame| {
        let frame = frame.addr();
        let path = frame + W_BUFFERS.path;
        let name = frame + W_BUFFERS.name;
        for (block, output, slot) in W_VERTEX_STEPS {
            set_up_sources(e, frame, core::slice::from_ref(&block));
            let step = ShaderCompile {
                source: block.offset,
                output,
                profile: W_PROFILE_VS_1_1_010A93EC,
                pixel: false,
                slot,
            };
            compile_shaders(e, base, frame, &W_BUFFERS, &[step]);
        }
        let model = e.global::<i32>(SHADER_MODEL_011F91C0);
        let profile = if model >= 7 {
            W_PROFILE_PS_3_0_010A93B4
        } else if model >= 6 {
            W_PROFILE_PS_2_B_010A93BC
        } else if model >= 5 {
            W_PROFILE_PS_2_A_010A93C4
        } else {
            W_PROFILE_PS_2_0_010A93CC
        };
        let pixel_file = frame + W_PIXEL_FILE_BUFFER;
        let lighting_file = frame + W_LIGHTING_FILE_BUFFER;
        let water_source = if model > 4 {
            W_PIXEL_SOURCE_2_AB_010AFBB8
        } else {
            W_PIXEL_SOURCE_2_0_010AFB9C
        };
        typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![pixel_file, 0x100u32, water_source]); words pixel_file, 0x100u32, water_source);
        typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![lighting_file, 0x100u32, W_LIGHTING_SOURCE_010AFB78]); words lighting_file, 0x100u32, W_LIGHTING_SOURCE_010AFB78);
        for (index, block) in W_PIXEL_BLOCKS.iter().enumerate() {
            let at = frame + 0x2c + 0x4c * u32::try_from(index).unwrap();
            let file = if block.lighting {
                lighting_file
            } else {
                pixel_file
            };
            e.mem.set_u32(at, file);
            for (word, value) in block.macros.iter().enumerate() {
                e.mem.set_u32(at + 4 + 4 * u32::try_from(word).unwrap(), *value);
            }
            if block.cleared != 0 {
                let rest = at + 4 + 4 * u32::try_from(block.macros.len()).unwrap();
                typed_call!(crate::crt::FAMILY, 0x00ec_61c0, crate::crt::mem::memset(e, crate::word_as(rest), 0, crate::word_as(block.cleared)));
            }
        }
        for index in 0..0x26u32 {
            let source = frame + 0x2c + 0x4c * index;
            let file = e.mem.u32(source);
            if file == 0 {
                continue;
            }
            engine_core::typed_call!(crate::shader::FAMILY, 0x00be_0c00, crate::shader::shader_base::make_path(e, crate::word_as(file), crate::word_as(path)));
            typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![name, 0x104u32, W_PIXEL_NAME_FORMAT_010AFB1C, index]); words name, 0x104u32, W_PIXEL_NAME_FORMAT_010AFB1C, index);
            let shader = e
                .call(
                    COMPILE_PIXEL_SHADER,
                    &args![base, path, source + 4, profile, name],
                )
                .u32();
            super::bs_shader::assign_pointer(e, base + 0x1a0 + 4 * index, shader);
        }
    });
    e.mem.set_u32(tls.wrapping_add(TLS_CONTEXT), saved_context);
}

// Typed from 00b83dd0
pub fn load_passes(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    e.with_stack(4, |e, local| {
        let local = local.addr();
        for index in 0..0x4au32 {
            let slot = base + 0x6c + 4 * index;
            if e.mem.u32(slot) != 0 {
                continue;
            }
            engine_core::typed_call!(crate::shader::FAMILY, 0x00e8_04d0, crate::shader::decal_passes::new_pass(e, crate::word_as(slot)));
            e.mem.set_u32(local, 0);
            for (stage_index, setup) in [
                (0u32, [3u32, 2, 1]),
                (1, [3, 2, 1]),
                (2, [1, 2, 1]),
                (3, [1, 2, 1]),
                (4, [3, 2, 1]),
            ] {
                typed_call!(
                    FAMILY,
                    0x00e7_edf0,
                    crate::shader::d3d_shader_declaration::create_new_stage(
                        e,
                        crate::word_as(local)
                    )
                );
                let stage = e.mem.u32(local);
                engine_core::typed_call!(crate::shader::FAMILY, 0x00be_0cf0, crate::shader::shader_base::setup_stage(e, crate::word_as(stage), crate::word_as(stage_index), crate::word_as(setup[0]), crate::word_as(setup[1]), crate::word_as(setup[2])); words stage, stage_index, setup[0], setup[1], setup[2]);
                let stage = e.mem.u32(local);
                typed_call!(
                    FAMILY,
                    0x00e7_def0,
                    crate::shader::state::set_filter_mode(e, crate::word_as(stage), 1)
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
            }
            water_state(e, slot, 0xf, 1);
            water_state(e, slot, 0x18, 0);
            water_state(e, slot, 0x19, 5);
            if index != 0x21 {
                if matches!(index, 0x24 | 0x48 | 0x25 | 0x49) {
                    water_state(e, slot, 0x1b, 1);
                    let pass = e.mem.u32(slot);
                    pass_render_state(e, pass, 0x13, 5);
                    pass_render_state(e, pass, 0x14, 2);
                } else {
                    water_state(e, slot, 0x1b, 1);
                    let pass = e.mem.u32(slot);
                    typed_call!(
                        FAMILY,
                        0x00b8_0040,
                        crate::shader::package::set_blend(e, crate::word_as(pass), 5, 6, 0)
                    );
                }
            }
            if (0x11..=0x1c).contains(&index) || index.wrapping_sub(0x37) <= 0xb {
                water_state(e, slot, 0x34, 1);
            } else if (0..=0x1c).contains(&index)
                || (0x26..=0x42).contains(&index)
                || index == 0x24
                || index == 0x48
            {
                water_state(e, slot, 0x34, 1);
                water_state(e, slot, 0x38, 6);
                water_state(e, slot, 0x39, 1);
                water_state(e, slot, 0x3a, 1);
                water_state(e, slot, 0x37, 1);
            }
            if index == 0x23 || index == 0x47 {
                for (state, value) in [
                    (0xa8u32, 0u32),
                    (0xe, 0),
                    (0x34, 1),
                    (0x38, 3),
                    (0x39, 0xff),
                    (0x37, 3),
                    (0x3a, 0),
                ] {
                    water_state(e, slot, state, value);
                }
            }
            let stage = e.mem.u32(local);
            stage_release(e, stage);
        }
    });
    for (pass_offset, vertex, pixel, word, value, assign) in WATER_ASSIGNMENTS {
        let slot = base + pass_offset;
        match assign {
            WaterAssign::Inline => {
                let pass = e.mem.u32(slot);
                let shader = e.mem.u32(base + vertex);
                super::bs_shader::assign_pointer(e, pass + 0x5c, shader);
                let pass = e.mem.u32(slot);
                let shader = e.mem.u32(base + pixel);
                super::bs_shader::assign_pointer(e, pass + 0x44, shader);
            }
            WaterAssign::InlineVertex => {
                let pass = e.mem.u32(slot);
                let shader = e.mem.u32(base + vertex);
                super::bs_shader::assign_pointer(e, pass + 0x5c, shader);
                let shader = e.mem.u32(base + pixel);
                let pass = e.mem.u32(slot);
                typed_call!(
                    FAMILY,
                    0x00b8_0600,
                    crate::shader::splatter::set_pixel_shader(
                        e,
                        crate::word_as(pass),
                        crate::word_as(shader)
                    )
                );
            }
            WaterAssign::Helpers => {
                let shader = e.mem.u32(base + vertex);
                let pass = e.mem.u32(slot);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00b7_9950,
                    crate::dispatch::methods::ni_pointer_update_import_interlocked_decrement(
                        e,
                        crate::word_as(pass),
                        crate::word_as(shader)
                    )
                );
                let shader = e.mem.u32(base + pixel);
                let pass = e.mem.u32(slot);
                typed_call!(
                    FAMILY,
                    0x00b8_0600,
                    crate::shader::splatter::set_pixel_shader(
                        e,
                        crate::word_as(pass),
                        crate::word_as(shader)
                    )
                );
            }
        }
        e.set_global::<u32>(word, value);
    }
    true
}

// Typed from 00b861c0
pub fn reload(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(FAMILY, 0x00b8_27c0, load(e, this));
    typed_call!(FAMILY, 0x00b8_3dd0, load_passes(e, this))
}

// Typed from 00b861d0
pub fn setup(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    let result = e.call(CALL_00BE0870, &args![base]).bool();
    for offset in [0x194u32, 0x198, 0x19c] {
        super::bs_shader::clear_pointer(e, base + offset);
    }
    for index in 0..0x4au32 {
        pass_pointer_clear(e, base + 0x6c + 4 * index);
    }
    for index in 0..0x26u32 {
        super::bs_shader::clear_pointer(e, base + 0x1a0 + 4 * index);
    }
    let mut slot = ENTRIES_011FF4A0;
    while slot < ENTRIES_011FF4AC {
        super::bs_shader::clear_pointer(e, slot);
        slot += 4;
    }
    let mut slot = ENTRIES_011FF4AC;
    while slot < ENTRIES_END_011FF4C4 {
        super::bs_shader::clear_pointer(e, slot);
        slot += 4;
    }
    let words = [0u32, 4, 8, 0xc].map(|offset| e.global::<u32>(DEFAULT_WORDS_011A9BD0 + offset));
    e.set_global::<u32>(BLOCK_011FF4C8, words[0]);
    e.set_global::<u32>(BLOCK_011FF4C8 + 8, words[2]);
    e.set_global::<u32>(BLOCK_011FF4C8 + 0xc, words[3]);
    e.set_global::<u32>(BLOCK_011FF4C8 + 4, words[1]);
    move_words_up(e, BLOCK_011FF4C8 + 0x10, BLOCK_011FF4C8, 0x28);
    e.set_global::<u32>(BLOCK_011FF578, words[0]);
    e.set_global::<u32>(BLOCK_011FF578 + 8, words[2]);
    e.set_global::<u32>(BLOCK_011FF578 + 0xc, words[3]);
    e.set_global::<u32>(BLOCK_011FF578 + 4, words[1]);
    move_words_up(e, BLOCK_011FF578 + 0x10, BLOCK_011FF578, 0x78);
    result
}

// Typed from 00b86bd0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_2200,
        crate::shader::shader_base::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, WATER_SHADER_VTABLE_010AF9E0);
    construct_pointer_array(e, base + 0x6c, 0x4a, DESTRUCT_00B79930);
    for offset in [0x194u32, 0x198, 0x19c] {
        e.mem.set_u32(base + offset, 0);
    }
    construct_pointer_array(e, base + 0x1a0, 0x26, DESTRUCT_00B66F20);
    for offset in (0x238u32..=0x24c).step_by(4) {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u32(base + 0x68, 0xd);
    e.mem.set_u8(base + 0x24, 1);
    for offset in [0x23cu32, 0x244, 0x238, 0x248] {
        super::bs_shader::clear_pointer(e, base + offset);
    }
    let above_model_2 = e.global::<i32>(SHADER_MODEL_011F91C0) > 2;
    e.set_global::<u32>(WATER_SHADER_011FF370, base);
    for index in 0..4u32 {
        e.set_global::<f32>(FLOATS_011FF458 + 4 * index, 0.0);
    }
    for flag in [0x011f_f104u32, 0x011f_f103, 0x011f_f102] {
        e.set_global::<u8>(flag, 0);
    }
    if !above_model_2 {
        e.set_global::<u8>(0x011f_f100, 0);
    }
    e.set_global::<u16>(0x011f_f118, 0);
    e.set_global::<u8>(0x011f_f11a, 0);
    e.set_global::<u32>(0x011f_f110, 0);
    e.set_global::<u16>(0x011f_f114, 0);
    this
}

// Typed from 00b86de0
pub fn create(e: &mut Engine) -> Ptr {
    let tls = e.tls();
    let saved_context = e.mem.u32(tls.wrapping_add(TLS_CONTEXT));
    e.mem.set_u32(tls.wrapping_add(TLS_CONTEXT), CONTEXT_WATER);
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
    for entry in [
        [0u32, 0, 0, 2, 0],
        [1, 3, 3, 2, 0],
        [2, 5, 4, 4, 0],
        [3, 7, 5, 1, 0],
    ] {
        e.vcall(declaration, 0x8c, &entry);
    }
    e.vcall(declaration, 0xb4, &args![]);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x250)
    );
    let shader = if block != 0 {
        typed_call!(
            FAMILY,
            0x00b8_6bd0,
            crate::shader::water_programs::construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    e.vcall(shader, 0x4c, &args![]);
    typed_call!(
        FAMILY,
        0x00b8_27c0,
        crate::shader::water_programs::load(e, crate::word_as(shader))
    );
    typed_call!(
        FAMILY,
        0x00b8_3dd0,
        crate::shader::water_programs::load_passes(e, crate::word_as(shader))
    );
    e.vcall(shader, 0x11c, &args![]);
    e.vcall(shader, 0xc0, &args![declaration]);
    e.mem.set_u32(tls.wrapping_add(TLS_CONTEXT), saved_context);
    Ptr::new(shader)
}

// Typed from 00b86f20
pub fn create_maps(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let empty = CONSTANT_EMPTY_NAME_01011584;
    with_allocation_context(e, CONTEXT_WATER, |e| {
        if e.mem.u32(base + 0x34) == 0 {
            make_constant_map(e, base, 0x34, 0);
            for (name, register, global) in [
                (WORLD_VIEW_PROJ_TRANSPOSE_010A1E50, 0u32, ENTRIES_011FF4A0),
                (WORLD_TRANSPOSE_010A1F08, 4, ENTRIES_011FF4A0 + 4),
            ] {
                let map = e.mem.u32(base + 0x34);
                e.vcall(
                    map,
                    0x68,
                    &args![
                        name,
                        0x2000_0009u32,
                        register,
                        empty,
                        0u32,
                        0u32,
                        0u32,
                        0u32
                    ],
                );
                keep_water_entry(e, base, 0x34, name, global);
            }
            add_constant_entry(
                e,
                base,
                0x34,
                [
                    COMMON_DATA_010AFC60,
                    0x1000_0009,
                    0,
                    8,
                    3,
                    empty,
                    0x30,
                    4,
                    COMMON_011FF548,
                    0,
                ],
            );
            keep_water_entry(e, base, 0x34, COMMON_DATA_010AFC60, ENTRIES_011FF4A0 + 8);
        }
        if e.mem.u32(base + 0x30) != 0 {
            return;
        }
        make_constant_map(e, base, 0x30, 2);
        let entries = [
            (
                COMMON_DATA_010AFC60,
                0x1000_0009u32,
                1u32,
                7u32,
                0x70u32,
                COMMON_011FF588,
            ),
            (
                VAR_AMOUNTS_010AFC54,
                0x1000_0007,
                8,
                1,
                0x10,
                COMMON_011FF588 + 0x70,
            ),
            (
                FOG_DATA_010AFC4C,
                0x1000_000c,
                9,
                2,
                0x20,
                COMMON_011FF588 + 0x80,
            ),
            (
                DEPTH_DATA_010AF5B0,
                0x1000_0007,
                0xb,
                1,
                0x10,
                COMMON_011FF588 + 0xa0,
            ),
            (
                SUN_LIGHT_DATA_010AFC3C,
                0x1000_000c,
                0xc,
                2,
                0x20,
                COMMON_011FF588 + 0xb0,
            ),
            (
                LIGHT_DATA_010AF62C,
                0x1000_0009,
                0xe,
                0x11,
                0x110,
                LIGHT_COUNT_011FF658,
            ),
        ];
        for (index, (name, kind, register, count, size, data)) in entries.iter().enumerate() {
            add_constant_entry(
                e,
                base,
                0x30,
                [
                    *name, *kind, 0, *register, *count, empty, *size, 4, *data, 0,
                ],
            );
            keep_water_entry(
                e,
                base,
                0x30,
                *name,
                ENTRIES_011FF4AC + 4 * u32::try_from(index).unwrap(),
            );
        }
    });
}

use super::shader_inline::{set_up_sources, ShaderBuffers, ShaderSource};
