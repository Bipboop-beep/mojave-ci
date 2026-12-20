//! BSShader: shadow programs.
use super::FAMILY;
use engine_core::prelude::*;

pub(crate) const PIXEL_ENTRIES_011FEC30: u32 = 0x011f_ec30;

const ROWS_011FA0C0: u32 = 0x011f_a0c0;

const ONE_01012070: u32 = 0x0101_2070;

const CURRENT_PASS_0126F74C: u32 = 0x0126_f74c;

const RENDERING_PASS_011F91E0: u32 = 0x011f_91e0;

const HDR_011F941E: u32 = 0x011f_941e;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_FREE: u32 = 0x00aa_4060;

const POINTER_DESTRUCT_0045CEC0: u32 = 0x0045_cec0;

const CAMERA_OBJECT_011F91C8: u32 = 0x011f_91c8;

const LIGHT_VECTORS_011FD9A8: u32 = 0x011f_d9a8;

const NINE_01050C98: u32 = 0x0105_0c98;

const NINETY_NINE_010AF450: u32 = 0x010a_f450;

const THIRTY_01018F5C: u32 = 0x0101_8f5c;

const FAR_PLANE_011FA0E0: u32 = 0x011f_a0e0;

const DEFAULT_TEXTURE_011F952C: u32 = 0x011f_952c;

const MAP_STEPS_1: &[MapStep] = &[
    MapStep::Call(0x68, &[0x10a1e50, 0x20000009, 0, 0x1011584, 0, 0, 0, 0]),
    MapStep::Call(0x68, &[0x10a1d20, 0x20000009, 0x1, 0x1011584, 0, 0, 0, 0]),
    MapStep::Call(
        0x8,
        &[
            0x10af66c, 0x10000009, 0, 0x12, 0x4, 0x1011584, 0x40, 0x4, 0x11fd968, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10a1728, 0x10000009, 0, 0x9, 0x4, 0x1011584, 0x40, 0x4, 0x11fec88, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10a1f08, 0x10000009, 0, 0x8, 0x4, 0x1011584, 0x40, 0x4, 0x11fecc8, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af65c, 0x10000007, 0, 0x16, 0x1, 0x1011584, 0x10, 0x4, 0x11fd874, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af648, 0x10000007, 0, 0x17, 0x1, 0x1011584, 0x10, 0x4, 0x11fd884, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af638, 0x10000007, 0, 0xc, 0x1, 0x1011584, 0x10, 0x4, 0x11fa2e0, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af62c, 0x10000009, 0, 0x19, 0xa, 0x1011584, 0xa0, 0x4, 0x11fd9a8, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af60c, 0x10000007, 0, 0xe, 0x1, 0x1011584, 0x10, 0x4, 0x11fa280, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af5e4, 0x10000007, 0, 0xf, 0x1, 0x1011584, 0x10, 0x4, 0x11fa290, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af5d8, 0x10000007, 0, 0x10, 0x1, 0x1011584, 0x10, 0x4, 0x11fd894, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af5cc, 0x10000007, 0, 0x18, 0x1, 0x1011584, 0x10, 0x4, 0x11fd8b4, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af5bc, 0x10000007, 0, 0x13, 0x1, 0x1011584, 0x10, 0x4, 0x11fa0b0, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af5b0, 0x10000007, 0, 0x11, 0x1, 0x1011584, 0x10, 0x4, 0x11fd954, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af5a0, 0x10000009, 0, 0x23, 0x4, 0x1011584, 0x40, 0x4, 0x11fed08, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af590, 0x10000009, 0, 0x27, 0x4, 0x1011584, 0x40, 0x4, 0x11fed48, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[0x10a1cac, 0x20000009, 0x120000, 0x2c, 0x36, 0, 0, 0, 0, 0],
    ),
    MapStep::Call(0x68, &[0x10a1ee0, 0x20000009, 0x4, 0x1011584, 0, 0, 0, 0]),
    MapStep::Call(0x68, &[0x10a1db8, 0x20000009, 0x5, 0x1011584, 0, 0, 0, 0]),
    MapStep::Call(
        0x8,
        &[
            0x1097e74, 0x10000004, 0, 0xd, 0x1, 0x1011584, 0x4, 0x4, 0x11fd868, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af580, 0x10000009, 0, 0x62, 0x36, 0x1011584, 0x360, 0x4, 0x11fa580, 0,
        ],
    ),
    MapStep::Entry(0x10a1e50, 0x11febd8),
    MapStep::Entry(0x10a1f08, 0x11febdc),
    MapStep::Entry(0x10a1728, 0x11fec08),
    MapStep::Entry(0x10a1d20, 0x11febe0),
    MapStep::Entry(0x10af66c, 0x11febe4),
    MapStep::Entry(0x10af65c, 0x11febe8),
    MapStep::Entry(0x10af648, 0x11febec),
    MapStep::Entry(0x10af638, 0x11fec18),
    MapStep::Entry(0x10af62c, 0x11febf0),
    MapStep::Entry(0x10af60c, 0x11febf4),
    MapStep::Entry(0x10af5e4, 0x11febf8),
    MapStep::Entry(0x10af5d8, 0x11febfc),
    MapStep::Entry(0x10a1cac, 0x11fec00),
    MapStep::Entry(0x10a1ee0, 0x11fec0c),
    MapStep::Entry(0x10a1db8, 0x11fec10),
    MapStep::Entry(0x1097e74, 0x11fec14),
    MapStep::Entry(0x10af5cc, 0x11fec1c),
    MapStep::Entry(0x10af5bc, 0x11fec2c),
    MapStep::Entry(0x10af5b0, 0x11fec20),
    MapStep::Entry(0x10af5a0, 0x11fec24),
    MapStep::Entry(0x10af590, 0x11fec28),
    MapStep::Entry(0x10af580, 0x11fec04),
];

const MAP_STEPS_2: &[MapStep] = &[
    MapStep::Call(
        0x8,
        &[
            0x10af578, 0x10000007, 0, 0, 0x1, 0x1011584, 0x10, 0x4, 0x11fd8a4, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af568, 0x10000007, 0, 0x1, 0x1, 0x1011584, 0x10, 0x4, 0x11fa0c0, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af55c, 0x10000009, 0, 0x3, 0xa, 0x1011584, 0xa0, 0x4, 0x11fa0d0, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af54c, 0x10000007, 0, 0x12, 0x1, 0x1011584, 0x10, 0x4, 0x11fd9a8, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af53c, 0x10000007, 0, 0x13, 0x1, 0x1011584, 0x10, 0x4, 0x11fd9b8, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af52c, 0x10000007, 0, 0x14, 0x1, 0x1011584, 0x10, 0x4, 0x11fd9c8, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af51c, 0x10000007, 0, 0x15, 0x1, 0x1011584, 0x10, 0x4, 0x11fd9d8, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af50c, 0x10000007, 0, 0x16, 0x1, 0x1011584, 0x10, 0x4, 0x11fd9e8, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af4fc, 0x10000007, 0, 0x2, 0x1, 0x1011584, 0x10, 0x4, 0x11fa270, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af5d8, 0x10000007, 0, 0x11, 0x1, 0x1011584, 0x10, 0x4, 0x11fd894, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af4f4, 0x10000007, 0, 0x1b, 0x1, 0x1011584, 0x10, 0x4, 0x11fa2d0, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x1043608, 0x10000007, 0, 0x1c, 0x1, 0x1011584, 0x10, 0x4, 0x11fa090, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af4e0, 0x10000007, 0, 0x1e, 0x1, 0x1011584, 0x10, 0x4, 0x11fa2f0, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af4d0, 0x10000007, 0, 0x1f, 0x1, 0x1011584, 0x10, 0x4, 0x11fa300, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af4bc, 0x10000004, 0, 0x1d, 0x1, 0x1011584, 0x4, 0x4, 0x11fd944, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af4b0, 0x10000004, 0, 0xe, 0x1, 0x1011584, 0x4, 0x4, 0x11fd8c4, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10a16ec, 0x10000004, 0, 0xf, 0x1, 0x1011584, 0x4, 0x4, 0x11fd8d4, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af4a4, 0x10000004, 0, 0x10, 0x1, 0x1011584, 0x4, 0x4, 0x11fd8e4, 0,
        ],
    ),
    MapStep::Entry(0x1043608, 0x11fec6c),
    MapStep::Entry(0x10af578, 0x11fec30),
    MapStep::Entry(0x10af568, 0x11fec34),
    MapStep::Entry(0x10af55c, 0x11fec38),
    MapStep::Entry(0x10af54c, 0x11fec48),
    MapStep::Entry(0x10af53c, 0x11fec4c),
    MapStep::Entry(0x10af52c, 0x11fec50),
    MapStep::Entry(0x10af51c, 0x11fec54),
    MapStep::Entry(0x10af50c, 0x11fec58),
    MapStep::Entry(0x10af4fc, 0x11fec3c),
    MapStep::Entry(0x10af5d8, 0x11fec44),
    MapStep::Entry(0x10af4f4, 0x11fec40),
    MapStep::Entry(0x10af4bc, 0x11fec70),
    MapStep::Entry(0x10af4b0, 0x11fec74),
    MapStep::Entry(0x10a16ec, 0x11fec78),
    MapStep::Entry(0x10af4a4, 0x11fec7c),
    MapStep::Entry(0x10af4d0, 0x11fec80),
    MapStep::Entry(0x10af4e0, 0x11fec84),
];

const MAP_STEPS_3: &[MapStep] = &[
    MapStep::Call(0x68, &[0x10a1e50, 0x20000009, 0, 0x1011584, 0, 0, 0, 0]),
    MapStep::Call(0x68, &[0x10a1d20, 0x20000009, 0x4, 0x1011584, 0, 0, 0, 0]),
    MapStep::Call(
        0x8,
        &[0x10a1cac, 0x20000009, 0x120000, 0xe, 0x36, 0, 0, 0, 0, 0],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af5d8, 0x10000007, 0, 0x8, 0x1, 0x1011584, 0x10, 0x4, 0x11fd894, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af498, 0x10000004, 0, 0x9, 0x1, 0x1011584, 0x4, 0x4, 0x11fd85c, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af48c, 0x10000004, 0, 0xa, 0x1, 0x1011584, 0x4, 0x4, 0x11fd860, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af480, 0x10000004, 0, 0xb, 0x1, 0x1011584, 0x4, 0x4, 0x11fd864, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af474, 0x10000007, 0, 0xc, 0x1, 0x1011584, 0x10, 0x4, 0x11fd934, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10a16ec, 0x10000007, 0, 0xd, 0x1, 0x1011584, 0x10, 0x4, 0x11fd924, 0,
        ],
    ),
];

const MAP_STEPS_4: &[MapStep] = &[
    MapStep::Call(
        0x8,
        &[
            0x10af468, 0x10000007, 0, 0, 0x1, 0x1011584, 0x10, 0x4, 0x11fd8f4, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af45c, 0x10000007, 0, 0x1, 0x1, 0x1011584, 0x10, 0x4, 0x11fd904, 0,
        ],
    ),
    MapStep::Call(
        0x8,
        &[
            0x10af454, 0x10000007, 0, 0x2, 0x1, 0x1011584, 0x10, 0x4, 0x11fd914, 0,
        ],
    ),
];

const SHADER_MODEL_011F91C0: u32 = 0x011f_91c0;

const VERTEX_SOURCES: &[ShaderSource] = &[
    ShaderSource {
        offset: 0x2534,
        words: &[0x10aeda8, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x2580,
        words: &[0, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x25cc,
        words: &[0, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x2618,
        words: &[0x10aed88, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x2664,
        words: &[0x10aed68, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x26b0,
        words: &[0x10aeda8, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x26fc,
        words: &[0x10aeda8, 0x10aed64, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x2748,
        words: &[0x10aeda8, 0x10aed54, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x2794,
        words: &[0x10aed34, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x27e0,
        words: &[0x10aed10, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x282c,
        words: &[0x10aece4, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x2878,
        words: &[0x10aece4, 0x10aece0, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x28c4,
        words: &[0x10aece4, 0x10aed64, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x2910,
        words: &[0x10aece4, 0x10aece0, 0x1011584, 0x10aed64, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x295c,
        words: &[0x10aece4, 0x10aed54, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x29a8,
        words: &[0x10aece4, 0x10aed54, 0x1011584, 0x10aece0, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x29f4,
        words: &[0x10aecb8, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x2a40,
        words: &[0x10aeda8, 0x10aece0, 0x1011584, 0x10aecb0, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x2a8c,
        words: &[0x10aeda8, 0x10aece0, 0x1011584, 0x10aecac, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x2ad8,
        words: &[0x10aec90, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x2b24,
        words: &[0x10aec70, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x2b70,
        words: &[0x10aec70, 0x10aed64, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x2bbc,
        words: &[0x10aec4c, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x2c08,
        words: &[0x10aec4c, 0x10aed64, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x2c54,
        words: &[0x10aeda8, 0x10aec48, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x2ca0,
        words: &[0x10aec2c, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x2cec,
        words: &[0x10aec2c, 0x10aec20, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x2d38,
        words: &[0x10aec2c, 0x10aec20, 0x1011584, 0x10aec48, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x2d84,
        words: &[0x10aec2c, 0x10aec18, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x2dd0,
        words: &[0x10aec2c, 0x10aec20, 0x1011584, 0x10aec18, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x2e1c,
        words: &[0, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x1eac,
        words: &[0x10aeda8, 0x10aec10, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x1ef8,
        words: &[
            0x10aeda8, 0x10aec10, 0x1011584, 0x10aece0, 0x1011584, 0x10aecb0, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x1f44,
        words: &[
            0x10aeda8, 0x10aec10, 0x1011584, 0x10aece0, 0x1011584, 0x10aecac, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x1f90,
        words: &[0x10aed88, 0x10aec10, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x1fdc,
        words: &[0x10aed68, 0x10aec10, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x2028,
        words: &[0x10aeda8, 0x10aec10, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x2074,
        words: &[0x10aeda8, 0x10aec10, 0x1011584, 0x10aed64, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x20c0,
        words: &[0x10aeda8, 0x10aec10, 0x1011584, 0x10aed54, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x210c,
        words: &[0x10aed34, 0x10aec10, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x2158,
        words: &[0x10aed10, 0x10aec10, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x21a4,
        words: &[0x10aece4, 0x10aec10, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x21f0,
        words: &[0x10aece4, 0x10aec10, 0x1011584, 0x10aed64, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x223c,
        words: &[0x10aece4, 0x10aec10, 0x1011584, 0x10aece0, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x2288,
        words: &[
            0x10aece4, 0x10aec10, 0x1011584, 0x10aece0, 0x1011584, 0x10aed64, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x22d4,
        words: &[0x10aece4, 0x10aec10, 0x1011584, 0x10aed54, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x2320,
        words: &[
            0x10aece4, 0x10aec10, 0x1011584, 0x10aed54, 0x1011584, 0x10aece0, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x236c,
        words: &[0x10aecb8, 0x10aec10, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x23b8,
        words: &[0x10aec90, 0x10aec10, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x2404,
        words: &[0, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x2450,
        words: &[0, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x249c,
        words: &[0x10aeda8, 0x10aec10, 0x1011584, 0x10aec48, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x24e8,
        words: &[0, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x18,
        words: &[0x10aebf4, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x64,
        words: &[0x10aebf4, 0x1039578, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0xb0,
        words: &[
            0x10aebd4, 0x10aebc4, 0x1011584, 0x10aebb8, 0x1011584, 0x10aebac, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0xfc,
        words: &[0x10aebf4, 0x10aec10, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x148,
        words: &[0x10aebf4, 0x10aeba0, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x194,
        words: &[
            0x10aebd4, 0x10aebc4, 0x1011584, 0x10aeba0, 0x1011584, 0x10aebb8, 0x1011584, 0x10aebac,
            0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10aebf4, 0x10aec10, 0x1011584, 0x10aeba0,
            0x1011584, 0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x22c,
        words: &[0x10aebf4, 0x102bf34, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x278,
        words: &[0x10aebf4, 0x10aeb98, 0x1063f3c, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x2c4,
        words: &[0x10aebf4, 0x10aeb98, 0x1063f3c, 0x10aec10, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x310,
        words: &[0x10aebf4, 0x10aeb98, 0x1063f3c, 0x10aeba0, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x35c,
        words: &[
            0x10aebf4, 0x10aeb98, 0x1063f3c, 0x10aec10, 0x1011584, 0x10aeba0, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x3a8,
        words: &[0x10aebf4, 0x10aeb8c, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x3f4,
        words: &[0x10aebf4, 0x10aeb8c, 0x1011584, 0x10aec10, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x440,
        words: &[0x10aebf4, 0x10aeb8c, 0x1011584, 0x10aeba0, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x48c,
        words: &[
            0x10aebf4, 0x10aeb8c, 0x1011584, 0x10aec10, 0x1011584, 0x10aeba0, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x4d8,
        words: &[0x10aebf4, 0x10aeb8c, 0x1011584, 0x10aeb98, 0x1063f3c, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x524,
        words: &[
            0x10aebf4, 0x10aeb8c, 0x1011584, 0x10aeb98, 0x1063f3c, 0x10aec10, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x570,
        words: &[
            0x10aebf4, 0x10aeb8c, 0x1011584, 0x10aeb98, 0x1063f3c, 0x10aeba0, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x5bc,
        words: &[
            0x10aebf4, 0x10aeb8c, 0x1011584, 0x10aeb98, 0x1063f3c, 0x10aec10, 0x1011584, 0x10aeba0,
            0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10aeb70, 0x10aeb98, 0x1063ee8, 0,
        ],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x654,
        words: &[0x10aeb70, 0x10aeb98, 0x1063ee8, 0x10aec10, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x6a0,
        words: &[0x10aeb70, 0x10aeb98, 0x1063f24, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x6ec,
        words: &[0x10aeb70, 0x10aeb6c, 0x1011584, 0x10aeb98, 0x1063f24, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x738,
        words: &[0x10aeb70, 0x10aeb98, 0x1063f24, 0x10aec10, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x784,
        words: &[0x10aeb70, 0x10aeb8c, 0x1011584, 0x10aeb98, 0x1063f24, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x7d0,
        words: &[
            0x10aeb70, 0x10aeb6c, 0x1011584, 0x10aeb8c, 0x1011584, 0x10aeb98, 0x1063f24, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x81c,
        words: &[
            0x10aeb70, 0x10aeb8c, 0x1011584, 0x10aeb98, 0x1063f24, 0x10aec10, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x868,
        words: &[0x10aeb54, 0x10aeb98, 0x1063f3c, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x8b4,
        words: &[0x10aeb54, 0x10aeb98, 0x1063f3c, 0x10aec10, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x900,
        words: &[0x10aeb54, 0x10aeb98, 0x1063f3c, 0x10aeba0, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x94c,
        words: &[
            0x10aeb54, 0x10aeb98, 0x1063f3c, 0x10aec10, 0x1011584, 0x10aeba0, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x998,
        words: &[0x10aeb54, 0x10aeb98, 0x1063f30, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x9e4,
        words: &[0x10aeb54, 0x10aeb98, 0x1063f30, 0x10aec10, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0xa30,
        words: &[0x10aeb54, 0x10aeb98, 0x1063f30, 0x10aeba0, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0xa7c,
        words: &[
            0x10aeb54, 0x10aeb98, 0x1063f30, 0x10aec10, 0x1011584, 0x10aeba0, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0xac8,
        words: &[0x10aeb34, 0x10aeb98, 0x1063f3c, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0xb14,
        words: &[0x10aeb34, 0x10aeb98, 0x1063f3c, 0x10aec10, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0xb60,
        words: &[0x10aeb34, 0x10aeb98, 0x1063f30, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0xbac,
        words: &[0x10aeb34, 0x10aeb98, 0x1063f30, 0x10aec10, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0xbf8,
        words: &[0x10aeb14, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0xc44,
        words: &[0x10aeb14, 0x10aec10, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0xc90,
        words: &[0x10aeb14, 0x10aeba0, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0xcdc,
        words: &[0x10aeb14, 0x10aec10, 0x1011584, 0x10aeba0, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0xd28,
        words: &[0x10aeb14, 0x10aeb0c, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0xd74,
        words: &[0x10aeb14, 0x10aec10, 0x1011584, 0x10aeb0c, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0xdc0,
        words: &[0x10aeb14, 0x10aeafc, 0x1063f3c, 0x10aeb0c, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0xe0c,
        words: &[
            0x10aeb14, 0x10aeafc, 0x1063f3c, 0x10aec10, 0x1011584, 0x10aeb0c, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0xe58,
        words: &[0x10aeb14, 0x10aeafc, 0x1063f30, 0x10aeb0c, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0xea4,
        words: &[
            0x10aeb14, 0x10aeafc, 0x1063f30, 0x10aec10, 0x1011584, 0x10aeb0c, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0xef0,
        words: &[0x10aeae0, 0x10aead8, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0xf3c,
        words: &[0x10aeae0, 0x10aec10, 0x1011584, 0x10aead8, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0xf88,
        words: &[0x10aeae0, 0x10aead8, 0x1011584, 0x10aead4, 0, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0xfd4,
        words: &[0x10aeab8, 0x10aeba0, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x1020,
        words: &[0x10aeab8, 0x10aec20, 0x1011584, 0x10aeba0, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x106c,
        words: &[0x10aea94, 0x1098a04, 0x1011584, 0x10aec18, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x10b8,
        words: &[0x10aea94, 0x10aeb8c, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x1104,
        words: &[0],
        cleared: 0x48,
    },
    ShaderSource {
        offset: 0x1150,
        words: &[
            0x10aea94, 0x10aec20, 0x1011584, 0x1098a04, 0x1011584, 0x10aec18, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x119c,
        words: &[0x10aea94, 0x10aec20, 0x1011584, 0x10aeb8c, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x11e8,
        words: &[0],
        cleared: 0x48,
    },
    ShaderSource {
        offset: 0x1234,
        words: &[0x10aea94, 0x10aeb8c, 0x1011584, 0x10aeba0, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x1280,
        words: &[
            0x10aea94, 0x10aec20, 0x1011584, 0x10aeb8c, 0x1011584, 0x10aeba0, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x12cc,
        words: &[0x10aea74, 0x10aea68, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x1318,
        words: &[0x10aea74, 0x10aea68, 0x1011584, 0x10aea5c, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x1364,
        words: &[0x10aea74, 0x10aea68, 0x1011584, 0x10aec10, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x13b0,
        words: &[
            0x10aea74, 0x10aea68, 0x1011584, 0x10aec10, 0x1011584, 0x10aea5c, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x13fc,
        words: &[0x10aea74, 0x10aea68, 0x1011584, 0x10aea50, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x1448,
        words: &[0x10aea2c, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x1494,
        words: &[0x10aea2c, 0x10aec10, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x14e0,
        words: &[0x10aea2c, 0x10aea24, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x152c,
        words: &[0x10aea2c, 0x10aea1c, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x1578,
        words: &[0x10aea2c, 0x10aea1c, 0x1011584, 0x10aec10, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x15c4,
        words: &[0x10ae9f8, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x1610,
        words: &[0x10ae9f8, 0x10aec10, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x165c,
        words: &[0x10ae9f8, 0x10aebc4, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x16a8,
        words: &[0x10ae9d4, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x16f4,
        words: &[0x10ae9d4, 0x10aec10, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x1740,
        words: &[0x10aeab8, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x178c,
        words: &[0x10aeab8, 0x10aec20, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x17d8,
        words: &[0x10aeab8, 0x10ae9cc, 0x1011584, 0x10aece0, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x1824,
        words: &[0x10aeab8, 0x10aec20, 0x1011584, 0x10aec48, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x1870,
        words: &[0x10aeab8, 0x10aec18, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x18bc,
        words: &[0x10aeab8, 0x10aec20, 0x1011584, 0x10aec18, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x1908,
        words: &[0x10ae9ac, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x1954,
        words: &[0x10ae9ac, 0x10aec10, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x19a0,
        words: &[0x10ae9ac, 0x10aea1c, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x19ec,
        words: &[0x10ae98c, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x1a38,
        words: &[0x10ae98c, 0x10aec10, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x1a84,
        words: &[0x10ae968, 0x10ae95c, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x1ad0,
        words: &[0x10ae968, 0x10ae95c, 0x1011584, 0x10aec10, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x1b1c,
        words: &[
            0x10ae968, 0x10ae95c, 0x1011584, 0x101c45c, 0x1011584, 0x10aed64, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x1b68,
        words: &[0x10ae93c, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x1bb4,
        words: &[0x10ae93c, 0x10aec10, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x1c00,
        words: &[0x10ae93c, 0x10ae930, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x1c4c,
        words: &[0x10ae93c, 0x10aec10, 0x1011584, 0x10ae930, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x1c98,
        words: &[0x10ae93c, 0x10aed64, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x1ce4,
        words: &[0x10ae93c, 0x10aed64, 0x1011584, 0x10aec10, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x1d30,
        words: &[0x10ae93c, 0x10aed64, 0x1011584, 0x10ae930, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x1d7c,
        words: &[
            0x10ae93c, 0x10aed64, 0x1011584, 0x10aec10, 0x1011584, 0x10ae930, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x1dc8,
        words: &[0x10ae914, 0x10aece0, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x1e14,
        words: &[0x10ae914, 0x10aece0, 0x1011584, 0x10aeba0, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x1e60,
        words: &[0x10ae8f8, 0x10aeb98, 0x1020760, 0],
        cleared: 0x3c,
    },
];

const VERTEX_LOOPS: [CompileLoop; 3] = [
    CompileLoop {
        first: 0x2534,
        count: 0x1f,
        format: 0x010a_e8e8,
        shaders: 0x011f_dd88,
        clear_empty: false,
    },
    CompileLoop {
        first: 0x1eac,
        count: 0x16,
        format: 0x010a_e8d8,
        shaders: 0x011f_de04,
        clear_empty: false,
    },
    CompileLoop {
        first: 0x18,
        count: 0x67,
        format: 0x010a_e8c8,
        shaders: 0x011f_de5c,
        clear_empty: true,
    },
];

const VERTEX_LAYOUT: LoaderFrame = LoaderFrame {
    path: 0x2e68,
    name: 0x2f6c,
    profile: 0x010a_93e4,
    pixel: false,
};

const PIXEL_SOURCES: &[ShaderSource] = &[
    ShaderSource {
        offset: 0x2fa0,
        words: &[0x10af2d4, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x2fec,
        words: &[0x10af2b4, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x3038,
        words: &[0x10af294, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x3084,
        words: &[0x10af2d4, 0x10aecac, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x30d0,
        words: &[0x10af2d4, 0x10aecac, 0x1011584, 0x10aed64, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x311c,
        words: &[0x10af2d4, 0x10aecac, 0x1011584, 0x10aed54, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x3168,
        words: &[0x10af2d4, 0x10aecac, 0x1011584, 0x101c61c, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x31b4,
        words: &[0x10af268, 0x10af288, 0, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x3200,
        words: &[0x10af244, 0x10af288, 0, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x324c,
        words: &[0x10af21c, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x3298,
        words: &[0x10af21c, 0x10aece0, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x32e4,
        words: &[0x10af21c, 0x10af214, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x3330,
        words: &[0x10af21c, 0x10af214, 0x1011584, 0x10aece0, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x337c,
        words: &[0x10af21c, 0x10aed64, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x33c8,
        words: &[0x10af21c, 0x10aed64, 0x1011584, 0x10aece0, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x3414,
        words: &[0x10af21c, 0x10aed64, 0x1011584, 0x10af214, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x3460,
        words: &[
            0x10af21c, 0x10aed64, 0x1011584, 0x10af214, 0x1011584, 0x10aece0, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x34ac,
        words: &[0x10af21c, 0x10aed54, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x34f8,
        words: &[0x10af21c, 0x10aed54, 0x1011584, 0x10aece0, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x3544,
        words: &[0x10af21c, 0x10aed54, 0x1011584, 0x10af214, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x3590,
        words: &[
            0x10af21c, 0x10aed54, 0x1011584, 0x10aece0, 0x1011584, 0x10af214, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x35dc,
        words: &[0x10af21c, 0x10aec48, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x3628,
        words: &[0x10af21c, 0x10aec48, 0x1011584, 0x10aece0, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x3674,
        words: &[0x10af21c, 0x10aec48, 0x1011584, 0x10af214, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x36c0,
        words: &[
            0x10af21c, 0x10aec48, 0x1011584, 0x10af214, 0x1011584, 0x10aece0, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x370c,
        words: &[0x10af21c, 0x10aec48, 0x1011584, 0x10aed64, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x3758,
        words: &[
            0x10af21c, 0x10aec48, 0x1011584, 0x10aed64, 0x1011584, 0x10aece0, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x37a4,
        words: &[
            0x10af21c, 0x10aec48, 0x1011584, 0x10aed64, 0x1011584, 0x10af214, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x37f0,
        words: &[
            0x10af21c, 0x10aec48, 0x1011584, 0x10aed64, 0x1011584, 0x10af214, 0x1011584, 0x10aece0,
            0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10af1ec, 0,
        ],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x3888,
        words: &[0x10af2d4, 0x10aece0, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x38d4,
        words: &[0x10af2d4, 0x10aece0, 0x1011584, 0x10aecac, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x3920,
        words: &[0x10af1d0, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x396c,
        words: &[0x10af1d0, 0x10aed64, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x39b8,
        words: &[0x10af1b0, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x3a04,
        words: &[0x10af18c, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x3a50,
        words: &[0x10af174, 0x10af16c, 0x1011584, 0x10af160, 0, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x3a9c,
        words: &[0x10af174, 0x10af160, 0, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x3ae8,
        words: &[0x10af174, 0x10af158, 0, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x3b34,
        words: &[0x10af2d4, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x3b80,
        words: &[0x10af13c, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x3bcc,
        words: &[0x10af13c, 0x10aec20, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x3c18,
        words: &[0x10af13c, 0x10aec48, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x3c64,
        words: &[0x10af13c, 0x10aec20, 0x1011584, 0x10aec48, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x3cb0,
        words: &[0x10af13c, 0x10aec18, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x3cfc,
        words: &[0x10af13c, 0x10aec20, 0x1011584, 0x10aec18, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x3d48,
        words: &[0],
        cleared: 0x48,
    },
    ShaderSource {
        offset: 0x3d94,
        words: &[0x10af2d4, 0x10af130, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x20,
        words: &[0x10af114, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x6c,
        words: &[0x10af114, 0x10aeb6c, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0xb8,
        words: &[0x10af114, 0x10aeb6c, 0x1011584, 0x1039578, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x104,
        words: &[
            0x10af0f4, 0x10aebc4, 0x1011584, 0x10aebb8, 0x1011584, 0x10af0e4, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x150,
        words: &[0x10af114, 0x10aec48, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x19c,
        words: &[0x10af114, 0x10aeba0, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x1e8,
        words: &[
            0x10af0f4, 0x10aebc4, 0x1011584, 0x10aeba0, 0x1011584, 0x10aebb8, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x234,
        words: &[0x10af114, 0x10aec48, 0x1011584, 0x10aeba0, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x280,
        words: &[0x10af114, 0x102bf34, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x2cc,
        words: &[0x10af114, 0x101c61c, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x318,
        words: &[0x10af114, 0x101c61c, 0x1011584, 0x10aeba0, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x364,
        words: &[0x10af114, 0x10aeb98, 0x1063f3c, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x3b0,
        words: &[0x10af114, 0x10aeb98, 0x1063f3c, 0x10aec48, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x3fc,
        words: &[0x10af114, 0x10aeb98, 0x1063f3c, 0x101c61c, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x448,
        words: &[0x10af114, 0x10aeb98, 0x1063f3c, 0x10aeba0, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x494,
        words: &[
            0x10af114, 0x10aeb98, 0x1063f3c, 0x10aec48, 0x1011584, 0x10aeba0, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x4e0,
        words: &[
            0x10af114, 0x10aeb98, 0x1063f3c, 0x101c61c, 0x1011584, 0x10aeba0, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x52c,
        words: &[0x10af114, 0x10aeb8c, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x578,
        words: &[0x10af114, 0x10aeb8c, 0x1011584, 0x10aec48, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x5c4,
        words: &[0x10af114, 0x10aeb8c, 0x1011584, 0x101c61c, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x610,
        words: &[0x10af114, 0x10aeb8c, 0x1011584, 0x10aeba0, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x65c,
        words: &[
            0x10af114, 0x10aeb8c, 0x1011584, 0x10aec48, 0x1011584, 0x10aeba0, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x6a8,
        words: &[
            0x10af114, 0x10aeb8c, 0x1011584, 0x101c61c, 0x1011584, 0x10aeba0, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x6f4,
        words: &[0x10af114, 0x10aeb8c, 0x1011584, 0x10aeb98, 0x1063f3c, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x740,
        words: &[
            0x10af114, 0x10aeb8c, 0x1011584, 0x10aeb98, 0x1063f3c, 0x10aec48, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x78c,
        words: &[0],
        cleared: 0x48,
    },
    ShaderSource {
        offset: 0x7d8,
        words: &[
            0x10af114, 0x10aeb8c, 0x1011584, 0x10aeb98, 0x1063f3c, 0x10aeba0, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x824,
        words: &[
            0x10af114, 0x10aeb8c, 0x1011584, 0x10aeb98, 0x1063f3c, 0x10aec48, 0x1011584, 0x10aeba0,
            0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ],
        cleared: 0x48,
    },
    ShaderSource {
        offset: 0x8bc,
        words: &[0x10af0c8, 0x10aeb98, 0x1063ee8, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x908,
        words: &[0x10af0c8, 0x10aeb98, 0x1063ee8, 0x10aec48, 0, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x954,
        words: &[0x10af0c8, 0x10aeb98, 0x1063f24, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x9a0,
        words: &[0x10af0c8, 0x10aeb6c, 0x1011584, 0x10aeb98, 0x1063f24, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x9ec,
        words: &[0x10af0c8, 0x10aeb98, 0x1063f24, 0x10aec48, 0, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0xa38,
        words: &[0x10af0c8, 0x10aeb8c, 0x1011584, 0x10aeb98, 0x1063f24, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0xa84,
        words: &[
            0x10af0c8, 0x10aeb6c, 0x1011584, 0x10aeb8c, 0x1011584, 0x10aeb98, 0x1063f24, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0xad0,
        words: &[
            0x10af0c8, 0x10aeb8c, 0x1011584, 0x10aeb98, 0x1063f24, 0x10aec48, 0, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0xb1c,
        words: &[0x10af0b0, 0x10aeb98, 0x1063f3c, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0xb68,
        words: &[0x10af0b0, 0x10aeb98, 0x1063f3c, 0x10aec48, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0xbb4,
        words: &[0x10af0b0, 0x10aeb98, 0x1063f3c, 0x10aeba0, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0xc00,
        words: &[
            0x10af0b0, 0x10aeb98, 0x1063f3c, 0x10aec48, 0x1011584, 0x10aeba0, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0xc4c,
        words: &[0x10af0b0, 0x10aeb98, 0x1063f30, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0xc98,
        words: &[0x10af0b0, 0x10aeb98, 0x1063f30, 0x10aec48, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0xce4,
        words: &[0x10af0b0, 0x10aeb98, 0x1063f30, 0x10aeba0, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0xd30,
        words: &[
            0x10af0b0, 0x10aeb98, 0x1063f30, 0x10aec48, 0x1011584, 0x10aeba0, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0xd7c,
        words: &[0x10af090, 0x10aeb98, 0x1063f3c, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0xdc8,
        words: &[0x10af090, 0x10aeb98, 0x1063f30, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0xe14,
        words: &[0x10af070, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0xe60,
        words: &[0x10af070, 0x101c61c, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0xeac,
        words: &[0x10af070, 0x10aeba0, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0xef8,
        words: &[0x10af070, 0x10aeba0, 0x1011584, 0x101c61c, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0xf44,
        words: &[0x10af070, 0x10aeb0c, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0xf90,
        words: &[0x10af070, 0x10aeb0c, 0x1011584, 0x101c61c, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0xfdc,
        words: &[0x10af070, 0x10aeafc, 0x1063f3c, 0x10aeb0c, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x1028,
        words: &[
            0x10af070, 0x10aeafc, 0x1063f3c, 0x10aeb0c, 0x1011584, 0x101c61c, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x1074,
        words: &[0x10af070, 0x10aeafc, 0x1063f30, 0x10aeb0c, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x10c0,
        words: &[
            0x10af070, 0x10aeafc, 0x1063f30, 0x10aeb0c, 0x1011584, 0x101c61c, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x110c,
        words: &[0x10af054, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x1158,
        words: &[0x10af054, 0x10af04c, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x11a4,
        words: &[0x10af054, 0x10aead4, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x11f0,
        words: &[0x10af030, 0x10aeba0, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x123c,
        words: &[0x10af030, 0x10aeba0, 0x1011584, 0x10aec20, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x1288,
        words: &[0x10af00c, 0x1098a04, 0x1011584, 0x10aec18, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x12d4,
        words: &[0x10af00c, 0x10aeb8c, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x1320,
        words: &[0],
        cleared: 0x48,
    },
    ShaderSource {
        offset: 0x136c,
        words: &[
            0x10af00c, 0x10aec20, 0x1011584, 0x1098a04, 0x1011584, 0x10aec18, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x13b8,
        words: &[0x10af00c, 0x10aec20, 0x1011584, 0x10aeb8c, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x1404,
        words: &[0],
        cleared: 0x48,
    },
    ShaderSource {
        offset: 0x1450,
        words: &[0x10af00c, 0x10aeb8c, 0x1011584, 0x10aeba0, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x149c,
        words: &[
            0x10af00c, 0x10aec20, 0x1011584, 0x10aeb8c, 0x1011584, 0x10aeba0, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x14e8,
        words: &[0x10aefec, 0x10aea68, 0x1011584, 0x10aefe0, 0x1063f30, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x1534,
        words: &[
            0x10aefec, 0x10aea68, 0x1011584, 0x10aefe0, 0x1063f30, 0x10aea5c, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x1580,
        words: &[
            0x10aefec, 0x10aea68, 0x1011584, 0x10aefe0, 0x1063f30, 0x10aec10, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x15cc,
        words: &[
            0x10aefec, 0x10aea68, 0x1011584, 0x10aefe0, 0x1063f30, 0x10aec10, 0x1011584, 0x10aea5c,
            0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10aefec, 0x10aea68, 0x1011584, 0x10aea50,
            0x1011584, 0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x1664,
        words: &[0x10aefbc, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x16b0,
        words: &[0x10aefbc, 0x10aea24, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x16fc,
        words: &[0x10aefbc, 0x10aea1c, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x1748,
        words: &[0x10aef98, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x1794,
        words: &[0x10aef74, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x17e0,
        words: &[0x10af030, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x182c,
        words: &[0x10af030, 0x10aec20, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x1878,
        words: &[0x10af030, 0x10ae9cc, 0x1011584, 0x10aece0, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x18c4,
        words: &[0x10af030, 0x10aec48, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x1910,
        words: &[0x10af030, 0x10aec20, 0x1011584, 0x10aec48, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x195c,
        words: &[0x10af030, 0x10aec18, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x19a8,
        words: &[0x10af030, 0x10aec20, 0x1011584, 0x10aec18, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x19f4,
        words: &[0x10aef54, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x1a40,
        words: &[0x10aef54, 0x10aea1c, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x1a8c,
        words: &[0x10aef34, 0x10aef30, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x1ad8,
        words: &[0x10aef10, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x1b24,
        words: &[0x10aef10, 0x10aef00, 0x1011584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x1b70,
        words: &[
            0x10aeed8, 0x10aeecc, 0x1063f48, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x1bbc,
        words: &[
            0x10aeed8, 0x10aeecc, 0x1063f48, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeba0,
            0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc, 0x1063f48, 0x10aece0,
            0x1011584, 0x10aeef4, 0x1011584, 0x10aeebc, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0x10aeed8, 0x10aeecc, 0x1063f48, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeebc,
            0x1011584, 0x10aeba0, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc,
            0x1063f48, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeeb0, 0x1011584, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc, 0x1063f48, 0x10aece0, 0x1011584, 0x10aeef4,
            0x1011584, 0x10aeeb0, 0x1011584, 0x10aeba0, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0,
            0x10aeed8, 0x10aeecc, 0x1063f48, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeeb0,
            0x1011584, 0x10aeebc, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc,
            0x1063f48, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeeb0, 0x1011584, 0x10aeebc,
            0x1011584, 0x10aeba0, 0x1011584, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc, 0x1063f3c,
            0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x1e1c,
        words: &[
            0x10aeed8, 0x10aeecc, 0x1063f3c, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeba0,
            0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc, 0x1063f3c, 0x10aece0,
            0x1011584, 0x10aeef4, 0x1011584, 0x10aeebc, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0x10aeed8, 0x10aeecc, 0x1063f3c, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeebc,
            0x1011584, 0x10aeba0, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc,
            0x1063f3c, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeeb0, 0x1011584, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc, 0x1063f3c, 0x10aece0, 0x1011584, 0x10aeef4,
            0x1011584, 0x10aeeb0, 0x1011584, 0x10aeba0, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0,
            0x10aeed8, 0x10aeecc, 0x1063f3c, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeeb0,
            0x1011584, 0x10aeebc, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc,
            0x1063f3c, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeeb0, 0x1011584, 0x10aeebc,
            0x1011584, 0x10aeba0, 0x1011584, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc, 0x1063f30,
            0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x207c,
        words: &[
            0x10aeed8, 0x10aeecc, 0x1063f30, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeba0,
            0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc, 0x1063f30, 0x10aece0,
            0x1011584, 0x10aeef4, 0x1011584, 0x10aeebc, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0x10aeed8, 0x10aeecc, 0x1063f30, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeebc,
            0x1011584, 0x10aeba0, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc,
            0x1063f30, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeeb0, 0x1011584, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc, 0x1063f30, 0x10aece0, 0x1011584, 0x10aeef4,
            0x1011584, 0x10aeeb0, 0x1011584, 0x10aeba0, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0,
            0x10aeed8, 0x10aeecc, 0x1063f30, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeeb0,
            0x1011584, 0x10aeebc, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc,
            0x1063f30, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeeb0, 0x1011584, 0x10aeebc,
            0x1011584, 0x10aeba0, 0x1011584, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc, 0x1063f24,
            0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x22dc,
        words: &[
            0x10aeed8, 0x10aeecc, 0x1063f24, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeba0,
            0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc, 0x1063f24, 0x10aece0,
            0x1011584, 0x10aeef4, 0x1011584, 0x10aeebc, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0x10aeed8, 0x10aeecc, 0x1063f24, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeebc,
            0x1011584, 0x10aeba0, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc,
            0x1063f24, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeeb0, 0x1011584, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc, 0x1063f24, 0x10aece0, 0x1011584, 0x10aeef4,
            0x1011584, 0x10aeeb0, 0x1011584, 0x10aeba0, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0,
            0x10aeed8, 0x10aeecc, 0x1063f24, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeeb0,
            0x1011584, 0x10aeebc, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc,
            0x1063f24, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeeb0, 0x1011584, 0x10aeebc,
            0x1011584, 0x10aeba0, 0x1011584, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc, 0x1063f18,
            0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x253c,
        words: &[
            0x10aeed8, 0x10aeecc, 0x1063f18, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeba0,
            0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc, 0x1063f18, 0x10aece0,
            0x1011584, 0x10aeef4, 0x1011584, 0x10aeebc, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0x10aeed8, 0x10aeecc, 0x1063f18, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeebc,
            0x1011584, 0x10aeba0, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc,
            0x1063f18, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeeb0, 0x1011584, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc, 0x1063f18, 0x10aece0, 0x1011584, 0x10aeef4,
            0x1011584, 0x10aeeb0, 0x1011584, 0x10aeba0, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0,
            0x10aeed8, 0x10aeecc, 0x1063f18, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeeb0,
            0x1011584, 0x10aeebc, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc,
            0x1063f18, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeeb0, 0x1011584, 0x10aeebc,
            0x1011584, 0x10aeba0, 0x1011584, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc, 0x1063f0c,
            0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x279c,
        words: &[
            0x10aeed8, 0x10aeecc, 0x1063f0c, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeba0,
            0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc, 0x1063f0c, 0x10aece0,
            0x1011584, 0x10aeef4, 0x1011584, 0x10aeebc, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0x10aeed8, 0x10aeecc, 0x1063f0c, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeebc,
            0x1011584, 0x10aeba0, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc,
            0x1063f0c, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeeb0, 0x1011584, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc, 0x1063f0c, 0x10aece0, 0x1011584, 0x10aeef4,
            0x1011584, 0x10aeeb0, 0x1011584, 0x10aeba0, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0,
            0x10aeed8, 0x10aeecc, 0x1063f0c, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeeb0,
            0x1011584, 0x10aeebc, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc,
            0x1063f0c, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeeb0, 0x1011584, 0x10aeebc,
            0x1011584, 0x10aeba0, 0x1011584, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc, 0x1063f00,
            0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x29fc,
        words: &[
            0x10aeed8, 0x10aeecc, 0x1063f00, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeba0,
            0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc, 0x1063f00, 0x10aece0,
            0x1011584, 0x10aeef4, 0x1011584, 0x10aeebc, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0x10aeed8, 0x10aeecc, 0x1063f00, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeebc,
            0x1011584, 0x10aeba0, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc,
            0x1063f00, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeeb0, 0x1011584, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc, 0x1063f00, 0x10aece0, 0x1011584, 0x10aeef4,
            0x1011584, 0x10aeeb0, 0x1011584, 0x10aeba0, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0,
            0x10aeed8, 0x10aeecc, 0x1063f00, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeeb0,
            0x1011584, 0x10aeebc, 0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0x10aeed8, 0x10aeecc,
            0x1063f00, 0x10aece0, 0x1011584, 0x10aeef4, 0x1011584, 0x10aeeb0, 0x1011584, 0x10aeebc,
            0x1011584, 0x10aeba0, 0x1011584, 0, 0, 0, 0, 0, 0, 0x10aee88, 0x10aece0, 0x1011584,
            0x10aeea4, 0x1011584,
        ],
        cleared: 0x38,
    },
    ShaderSource {
        offset: 0x2c5c,
        words: &[
            0x10af0f4, 0x10aebc4, 0x1011584, 0x10aebb8, 0x1011584, 0x10af0e4, 0x1011584, 0x10aeea4,
            0x1011584, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10af2d4, 0x10aece0, 0x1011584, 0x10aee78,
            0x1011584, 0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x2cf4,
        words: &[0x10aee5c, 0x10aeb98, 0x1020760, 0x10aeea4, 0x1011584, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x2d40,
        words: &[
            0x10aee30, 0x10ae95c, 0x1011584, 0x10aee24, 0x10aee1c, 0x10aee54, 0x1063f48, 0x10aee14,
            0x1063f48, 0x10aefe0, 0x1063f30, 0, 0, 0, 0, 0, 0, 0, 0, 0x10aee30, 0x10ae95c,
            0x1011584, 0x10aee24, 0x10aee1c, 0x10aee54, 0x1063f48, 0x10aee14, 0x1063f48, 0x10aea5c,
            0x1011584, 0x10aefe0, 0x1063f30, 0, 0, 0, 0, 0, 0, 0x10aee30, 0x10ae95c, 0x1011584,
            0x10aee24, 0x10aee1c, 0x10aee54, 0x1063f24, 0x10aee14, 0x1063f48, 0x10aefe0, 0x1063f30,
            0, 0, 0, 0, 0, 0, 0, 0, 0x10aee30, 0x10ae95c, 0x1011584, 0x10aee24, 0x10aee1c,
            0x10aee54, 0x1063f24, 0x10aee14, 0x1063f48, 0x10aea5c, 0x1011584, 0x10aefe0, 0x1063f30,
            0, 0, 0, 0, 0, 0, 0x10aee30, 0x10ae95c, 0x1011584, 0x10aee24, 0x10aee1c, 0x10aee54,
            0x1063f24, 0x10aee14, 0x1063f3c, 0x10aefe0, 0x1063f30, 0, 0, 0, 0, 0, 0, 0, 0,
            0x10aee30, 0x10ae95c, 0x1011584, 0x10aee24, 0x10aee1c, 0x10aee54, 0x1063f24, 0x10aee14,
            0x1063f3c, 0x10aea5c, 0x1011584, 0x10aefe0, 0x1063f30, 0, 0, 0, 0, 0, 0, 0x10aef10,
            0x10aee0c, 0x1011584, 0,
        ],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x2f54,
        words: &[0x10aef10, 0x10aee00, 0x1011584, 0],
        cleared: 0x3c,
    },
];

const PIXEL_FRAME_WORDS: [(u32, u32); 4] = [
    (0x31bc, 0x4150),
    (0x3208, 0x4150),
    (0x3a60, 0x3ff0),
    (0x3aa4, 0x3ff0),
];

const PIXEL_VALUE_011ADBCC: u32 = 0x011a_dbcc;

const PIXEL_VALUE_011ADBD0: u32 = 0x011a_dbd0;

const SETTING_011F91BC: u32 = 0x011f_91bc;

const NUMBER_011F91B0: u32 = 0x011f_91b0;

const NUMBER_FORMAT_01020774: u32 = 0x0102_0774;

const STRING_010AEDE8: u32 = 0x010a_ede8;

const PIXEL_FORMAT_010AEDD8: u32 = 0x010a_edd8;

const PIXEL_FORMAT_010AEDC4: u32 = 0x010a_edc4;

const PIXEL_SHADERS_011FDB08: u32 = 0x011f_db08;

const PIXEL_FIRST_LOOP: CompileLoop = CompileLoop {
    first: 0x2fa0,
    count: 0x30,
    format: 0x010a_edf0,
    shaders: 0x011f_da48,
    clear_empty: false,
};

const PIXEL_LAYOUT: LoaderFrame = LoaderFrame {
    path: 0x3eec,
    name: 0x3de8,
    profile: 0x010a_93cc,
    pixel: true,
};

const PASS_TABLE_011FDFF8: u32 = 0x011f_dff8;

const PASS_TABLE_END_011FEBD4: u32 = 0x011f_ebd4;

const DIVISOR_012023E0: u32 = 0x0120_23e0;

const RECIPROCAL_011FD954: u32 = 0x011f_d954;

const ZERO_011FD958: u32 = 0x011f_d958;

const COMPILE_VERTEX_SHADER: u32 = 0x00be_0fe0;

const COMPILE_PIXEL_SHADER: u32 = 0x00be_1750;

fn copy_float(e: &Engine, addr: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(addr))
}

fn set_vertex_constants(e: &mut Engine, register: u32, data: u32, count: u32) {
    let pass = e.global::<u32>(CURRENT_PASS_0126F74C);
    let shader = e.mem.u32(pass + 0x5c);
    let device = e.mem.u32(shader + 0x20);
    e.vcall(device, 0x178, &args![register, data, count]);
}

fn light_colour(e: &Engine, light: u32, values: u32) -> [u32; 3] {
    let strength_bits = copy_float(e, values + 0xc4);
    let mut strength = x87_load32(strength_bits);
    if e.global::<u8>(HDR_011F941E) == 0 && strength > e.global::<f64>(ONE_01012070) {
        strength = x87_load32(1.0f32.to_bits());
    }
    let scale_bits = copy_float(e, light + 0xd0);
    let red = e.mem.u32(values + 0xd4);
    let green = e.mem.u32(values + 0xd8);
    let blue = e.mem.u32(values + 0xdc);
    let red_strength = x87_store32(x87_mul(x87_load32(red), strength));
    let green_strength = x87_store32(x87_mul(x87_load32(green), strength));
    let blue_strength = x87_store32(x87_mul(strength, x87_m32(blue)));
    let scale = x87_load32(scale_bits);
    [
        x87_store32(x87_mul(x87_load32(red_strength), scale)),
        x87_store32(x87_mul(scale, x87_m32(green_strength))),
        x87_store32(x87_mul(scale, x87_m32(blue_strength))),
    ]
}

fn light_row(e: &mut Engine, rendering: u32, index: u32, matrix: u32, scale: u32, fourth: u32) {
    let lights = e.mem.u32(rendering + 0xc);
    let light = e.mem.u32(lights.wrapping_add(index * 4));
    let values = e.mem.u32(light + 0xf8);
    let camera = e.global::<u32>(CAMERA_OBJECT_011F91C8);
    e.with_stack(0x18, |e, frame| {
        let frame = frame.addr();
        let position = frame;
        let transformed = frame + 0xc;
        for axis in 0..3u32 {
            let coordinate = x87_load32(e.mem.u32(values + 0x8c + 4 * axis));
            let offset = x87_m32(e.mem.u32(camera + 0x1e4 + 4 * axis));
            let value = x87_store32(x87_add(coordinate, offset));
            e.mem.set_u32(position + 4 * axis, value);
        }
        typed_call!(
            crate::draw::FAMILY,
            0x00ee_6df8,
            crate::draw::thunks::vec3_transform_coord(
                e,
                crate::word_as(transformed),
                crate::word_as(position),
                crate::word_as(matrix)
            )
        );
        let radius = x87_load32(e.mem.u32(values + 0xe0));
        let range = x87_store32(x87_div(radius, x87_m32(scale)));
        let row = LIGHT_VECTORS_011FD9A8 + index * 0x10;
        for axis in 0..3u32 {
            let value = copy_float(e, transformed + 4 * axis);
            e.mem.set_u32(row + 4 * axis, value);
        }
        e.mem.set_u32(row + 0xc, x87_quiet_bits(range));
        set_vertex_constants(e, index + 0x19, row, 1);
    });
    let colour = light_colour(e, light, values);
    let row = ROWS_011FA0C0 + index * 0x10;
    for (axis, value) in colour.iter().enumerate() {
        e.mem.set_u32(
            row + 4 * u32::try_from(axis).unwrap(),
            x87_quiet_bits(*value),
        );
    }
    e.mem.set_u32(row + 0xc, fourth);
}

fn light_count_less_one(e: &Engine, rendering: u32) -> u32 {
    let count = f64::from(e.mem.u8(rendering + 9));
    x87_store32(x87_sub(count, e.global::<f64>(ONE_01012070)))
}

enum MapStep {
    Call(u32, &'static [u32]),
    Entry(u32, u32),
}

fn new_constant_map(e: &mut Engine, base: u32, offset: u32, program_type: u32) {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x44)
    );
    let map = if block != 0 {
        let renderer = e.mem.u32(base + 0x18);
        typed_call!(
            FAMILY,
            0x00b7_e330,
            crate::shader::d3d_fragment_shader::constant_map_construct(
                e,
                crate::word_as(block),
                crate::word_as(renderer),
                crate::word_as(program_type)
            )
        )
        .addr()
    } else {
        0
    };
    super::bs_shader::assign_pointer(e, base + offset, map);
}

fn run_map_steps(e: &mut Engine, base: u32, offset: u32, steps: &[MapStep]) {
    for step in steps {
        let map = e.mem.u32(base + offset);
        match *step {
            MapStep::Call(slot, words) => {
                e.vcall(map, slot, words);
            }
            MapStep::Entry(name, global) => {
                let entry = e.vcall(map, 0x70, &args![name]).u32();
                super::bs_shader::assign_pointer(e, global, entry);
            }
        }
    }
}

struct CompileLoop {
    first: u32,
    count: u32,
    format: u32,
    shaders: u32,
    clear_empty: bool,
}

struct LoaderFrame {
    path: u32,
    name: u32,
    profile: u32,
    pixel: bool,
}

fn compile_block(
    e: &mut Engine,
    base: u32,
    frame: u32,
    layout: &LoaderFrame,
    block: u32,
    format: u32,
    index: u32,
    shader: u32,
) {
    let file = e.mem.u32(block);
    let path = frame + layout.path;
    let name = frame + layout.name;
    typed_call!(
        FAMILY,
        0x00be_0c00,
        crate::shader::shader_base::make_path(e, crate::word_as(file), crate::word_as(path))
    );
    typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![name, 0x104u32, format, index]); words name, 0x104u32, format, index);
    let compile = if layout.pixel {
        COMPILE_PIXEL_SHADER
    } else {
        COMPILE_VERTEX_SHADER
    };
    let compiled = e
        .call(compile, &args![base, path, block + 4, layout.profile, name])
        .u32();
    super::bs_shader::assign_pointer(e, shader, compiled);
}

fn run_compile_loop(
    e: &mut Engine,
    base: u32,
    frame: u32,
    layout: &LoaderFrame,
    step: &CompileLoop,
) {
    for index in 0..step.count {
        let block = frame + step.first + 0x4c * index;
        let shader = step.shaders + 4 * index;
        if e.mem.u32(block) == 0 {
            if step.clear_empty {
                super::bs_shader::clear_pointer(e, shader);
            }
            continue;
        }
        compile_block(e, base, frame, layout, block, step.format, index, shader);
    }
}

fn pass_for(e: &Engine, rendering: u32) -> u32 {
    let kind = u32::from(e.mem.u16(rendering + 4));
    e.mem.u32(PASS_TABLE_011FDFF8 + 4 * kind)
}

fn pass_object(e: &mut Engine) -> u32 {
    let current = e.global::<u32>(CURRENT_PASS_0126F74C);
    typed_call!(
        FAMILY,
        0x00e7_f7c0,
        crate::shader::d3d_render_state_group::pass_get_render_state(e, crate::word_as(current))
    )
}
// Typed from 00b71bf0
pub fn load_vertex(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(0x3074, |e, frame| {
        let frame = frame.addr();
        e.mem.set_u32(frame + 0x14, base);
        set_up_sources(e, frame, VERTEX_SOURCES);
        let base = e.mem.u32(frame + 0x14);
        run_compile_loop(e, base, frame, &VERTEX_LAYOUT, &VERTEX_LOOPS[0]);
        run_compile_loop(e, base, frame, &VERTEX_LAYOUT, &VERTEX_LOOPS[1]);
        if e.global::<i32>(SHADER_MODEL_011F91C0) >= 2 {
            run_compile_loop(e, base, frame, &VERTEX_LAYOUT, &VERTEX_LOOPS[2]);
        }
    });
}

// Typed from 00b74210
pub fn load_pixel(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(0x42b4, |e, frame| {
        let frame = frame.addr();
        e.mem.set_u32(frame + 0x14, base);
        let first = x87_load32(e.global::<u32>(PIXEL_VALUE_011ADBCC));
        typed_call!(crate::crt::FAMILY, 0x00ec_dd16, crate::crt::text::gcvt(e, first, crate::word_as(0xcu32), crate::word_as(frame + 0x4150)));
        let second = x87_load32(e.global::<u32>(PIXEL_VALUE_011ADBD0));
        typed_call!(crate::crt::FAMILY, 0x00ec_dd16, crate::crt::text::gcvt(e, second, crate::word_as(0xcu32), crate::word_as(frame + 0x3ff0)));
        set_up_sources(e, frame, PIXEL_SOURCES);
        for (word, target) in PIXEL_FRAME_WORDS {
            e.mem.set_u32(frame + word, frame + target);
        }
        let base = e.mem.u32(frame + 0x14);
        run_compile_loop(e, base, frame, &PIXEL_LAYOUT, &PIXEL_FIRST_LOOP);
        let model = e.global::<i32>(SHADER_MODEL_011F91C0);
        e.mem.set_u32(frame + 0x1c, model.cast_unsigned());
        if model < 2 {
            return;
        }
        let setting = e.global::<u32>(SETTING_011F91BC);
        let text = e.global::<u32>(STRING_010AEDE8);
        let last = e.global::<u8>(STRING_010AEDE8 + 4);
        e.mem.set_u32(frame + 0x3de0, text);
        e.mem.set_u8(frame + 0x3de4, last);
        if setting == 6 || setting == 4 {
            for offset in [0x2d50u32, 0x2d9c, 0x2de8, 0x2e34, 0x2e80, 0x2ecc] {
                e.mem.set_u32(frame + offset, frame + 0x3de0);
            }
        }
        let number = e.global::<u32>(NUMBER_011F91B0);
        typed_call!(crate::crt::FAMILY, 0x00ec_623a, crate::crt::printf::sprintf_entry(e,&args![frame + 0x10, NUMBER_FORMAT_01020774, number]); words frame + 0x10, NUMBER_FORMAT_01020774, number);
        for offset in [0x2d68u32, 0x2dbc, 0x14f8, 0x1544, 0x1590, 0x15dc] {
            e.mem.set_u32(frame + offset, frame + 0x10);
        }
        e.mem.set_u32(frame + 0x18, frame + 0x20);
        for index in 0..0xa0u32 {
            let block = frame + 0x20 + 0x4c * index;
            let shader = PIXEL_SHADERS_011FDB08 + 4 * index;
            let file = e.mem.u32(block);
            if file == 0 {
                super::bs_shader::clear_pointer(e, shader);
                continue;
            }
            let model = e.mem.i32(frame + 0x1c);
            if index > 0x99 && model < 5 {
                continue;
            }
            let path = frame + PIXEL_LAYOUT.path;
            let name = frame + PIXEL_LAYOUT.name;
            typed_call!(FAMILY, 0x00be_0c00, crate::shader::shader_base::make_path(e, crate::word_as(file), crate::word_as(path)));
            typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![name, 0x104u32, PIXEL_FORMAT_010AEDD8, index]); words name, 0x104u32, PIXEL_FORMAT_010AEDD8, index);
            if index == 0x98 || (0x46..=0x49).contains(&index) {
                let number = e.global::<u32>(NUMBER_011F91B0);
                typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![name, 0x104u32, PIXEL_FORMAT_010AEDC4, index, number]); words name, 0x104u32, PIXEL_FORMAT_010AEDC4, index, number);
            }
            let base = e.mem.u32(frame + 0x14);
            let compiled = e
                .call(
                    COMPILE_PIXEL_SHADER,
                    &args![base, path, block + 4, PIXEL_LAYOUT.profile, name],
                )
                .u32();
            super::bs_shader::assign_pointer(e, shader, compiled);
        }
    });
}

// Typed from 00b78980
pub fn load(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.vcall(base, 0x144, &args![]);
    typed_call!(FAMILY, 0x00be_b070, super::static_pass::setup_beb070(e));
    typed_call!(FAMILY, 0x00be_22b0, super::static_pass::setup_be22b0(e));
    typed_call!(FAMILY, 0x00be_39e0, super::static_pass::setup_be39e0(e));
    typed_call!(FAMILY, 0x00be_7420, super::static_pass::setup_be7420(e));
    typed_call!(FAMILY, 0x00be_78e0, super::static_pass::setup_be78e0(e));
    typed_call!(FAMILY, 0x00be_7f40, super::static_pass::setup_be7f40(e));
    typed_call!(FAMILY, 0x00be_8960, super::static_pass::setup_be8960(e));
    typed_call!(FAMILY, 0x00be_8fb0, super::static_pass::setup_be8fb0(e));
    typed_call!(FAMILY, 0x00be_9920, super::static_pass::setup_be9920(e));
    typed_call!(FAMILY, 0x00be_ac70, super::static_pass::setup_beac70(e));
    if e.global::<i32>(SHADER_MODEL_011F91C0) < 2 {
        typed_call!(
            FAMILY,
            0x00be_a040,
            crate::shader::static_pass::setup_bea040(e)
        );
        return;
    }
    typed_call!(FAMILY, 0x00bf_66c0, super::static_pass::setup_bf66c0(e));
    typed_call!(FAMILY, 0x00be_bd20, super::static_pass::setup_bebd20(e));
    typed_call!(FAMILY, 0x00bf_0720, super::static_pass::setup_bf0720(e));
    typed_call!(FAMILY, 0x00bf_8f70, super::static_pass::setup_bf8f70(e));
    typed_call!(FAMILY, 0x00bf_96b0, super::static_pass::setup_bf96b0(e));
    typed_call!(FAMILY, 0x00bf_bf60, super::static_pass::setup_bfbf60(e));
    typed_call!(FAMILY, 0x00bf_c860, super::static_pass::setup_bfc860(e));
    typed_call!(FAMILY, 0x00c0_1020, super::static_pass::setup_c01020(e));
    typed_call!(FAMILY, 0x00c0_17c0, super::static_pass::setup_c017c0(e));
    typed_call!(FAMILY, 0x00c0_1c20, super::static_pass::setup_c01c20(e));
    typed_call!(FAMILY, 0x00c0_1f60, super::static_pass::setup_c01f60(e));
    typed_call!(FAMILY, 0x00c0_0be0, super::static_pass::setup_c00be0(e));
    typed_call!(FAMILY, 0x00c0_2340, super::static_pass::setup_c02340(e));
}

// Typed from 00b78a40
pub fn reload(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let mut slot = PASS_TABLE_011FDFF8;
    loop {
        let pass = e.mem.u32(slot);
        e.vcall(base, 0x128, &args![pass]);
        slot += 4;
        if slot >= PASS_TABLE_END_011FEBD4 {
            break;
        }
    }
}

// Typed from 00b78a70
pub fn reset(e: &mut Engine) {
    let divisor = x87_load32(e.global::<u32>(DIVISOR_012023E0));
    let value = x87_div(1.0, divisor);
    e.set_global(RECIPROCAL_011FD954, x87_store32(value));
    e.set_global(ZERO_011FD958, 0.0f32);
}

// Typed from 00b7ad00
pub fn setup_geometry(e: &mut Engine, this: Ptr, _unused_0: u32, property: u32, rendering: u32) {
    if rendering == 0 {
        return;
    }
    let block = e.mem.u32(property + 0xdc);
    let pass = pass_for(e, rendering);
    if block == 0 {
        return;
    }
    let mut texture = e.mem.u32(block + 0x6c);
    let stages = e.mem.u32(pass + 0x24);
    let stage = e.mem.u32(stages);
    if texture == 0 {
        texture = e.global::<u32>(DEFAULT_TEXTURE_011F952C);
    }
    e.mem.set_u32(stage + 8, texture);
    let mode = e.vcall(property, 0xe0, &args![]).u32();
    typed_call!(
        FAMILY,
        0x00e7_de90,
        crate::shader::state::set_address_modes(e, crate::word_as(stage), crate::word_as(mode))
    );
    typed_call!(FAMILY, 0x00b9_7ed0, crate::shader::state::set_alpha_test_enable(e, crate::word_as(1u32), 0); words 1u32, 0u32);
    let value = e.mem.u32(block + 0x70);
    typed_call!(
        FAMILY,
        0x00b9_7f20,
        crate::shader::state::set_alpha_function(e, 4, crate::word_as(value), 0)
    );
    e.vcall(this.addr(), 0x108, &args![]);
    e.set_global(CURRENT_PASS_0126F74C, pass);
}

// Typed from 00b7c850
pub fn set_constants(e: &mut Engine, matrix: u32, scale: u32) {
    let rendering = e.global::<u32>(RENDERING_PASS_011F91E0);
    let less_one = light_count_less_one(e, rendering);
    e.with_stack(0x10, |e, constant| {
        let constant = constant.addr();
        let nine = copy_float(e, NINE_01050C98);
        for index in 0..3u32 {
            e.mem.set_u32(constant + 4 * index, nine);
        }
        e.mem.set_u32(constant + 0xc, x87_quiet_bits(less_one));
        set_vertex_constants(e, 0x19, constant, 1);
    });
    let count = u32::from(e.mem.u8(rendering + 9)).wrapping_sub(1);
    let entry = e.global::<u32>(PIXEL_ENTRIES_011FEC30 + 4 * 2);
    e.mem.set_u32(entry + 0x20, count);
    let entry = e.global::<u32>(PIXEL_ENTRIES_011FEC30 + 4 * 7);
    if e.mem.u8(entry + 8) != 0 {
        let count = u32::from(e.mem.u8(rendering + 9)).wrapping_sub(1);
        e.mem.set_u32(entry + 0x20, count);
    }
    let less_one = light_count_less_one(e, rendering);
    let fourth = x87_quiet_bits(less_one);
    let mut index: u8 = 1;
    if e.mem.u8(rendering + 9) > 1 {
        loop {
            light_row(e, rendering, u32::from(index), matrix, scale, fourth);
            index = index.wrapping_add(1);
            if index >= e.mem.u8(rendering + 9) {
                break;
            }
        }
    }
}

// Typed from 00b7cb00
pub fn set_light_constants(e: &mut Engine, matrix: u32, scale: u32, object: u32) {
    let rendering = e.global::<u32>(RENDERING_PASS_011F91E0);
    let holder = e.mem.u32(rendering);
    let source = e.mem.u32(holder + 0xa8);
    let value = e.vcall(source, 0x10c, &args![]).f64();
    let value = x87_store32(value);
    e.with_stack(0x10, |e, constant| {
        let constant = constant.addr();
        let ninety_nine = copy_float(e, NINETY_NINE_010AF450);
        for index in 0..3u32 {
            e.mem.set_u32(constant + 4 * index, ninety_nine);
        }
        e.mem.set_u32(constant + 0xc, x87_quiet_bits(value));
        set_vertex_constants(e, 0x19, constant, 1);
    });
    let mut count = u32::from(e.mem.u8(rendering + 9)).wrapping_sub(1);
    if count.cast_signed() < 2 {
        count = 2;
    }
    let entry = e.global::<u32>(PIXEL_ENTRIES_011FEC30 + 4 * 2);
    e.mem.set_u32(entry + 0x20, count);
    let entry = e.global::<u32>(PIXEL_ENTRIES_011FEC30 + 4 * 7);
    if e.mem.u8(entry + 8) != 0 {
        let count = u32::from(e.mem.u8(rendering + 9)).wrapping_sub(1);
        e.mem.set_u32(entry + 0x20, count);
    }
    let far = if object != 0 {
        copy_float(e, object + 0x38)
    } else {
        copy_float(e, THIRTY_01018F5C)
    };
    let mut fourth = light_count_less_one(e, rendering);
    let mut index: u8 = 1;
    if e.mem.u8(rendering + 9) > 1 {
        loop {
            let word = x87_quiet_bits(fourth);
            light_row(e, rendering, u32::from(index), matrix, scale, word);
            fourth = x87_quiet_bits(far);
            index = index.wrapping_add(1);
            if index >= e.mem.u8(rendering + 9) {
                break;
            }
        }
    }
    if e.mem.u8(rendering + 9) == 2 {
        for offset in [0u32, 4, 8] {
            e.set_global(FAR_PLANE_011FA0E0 + offset, 0u32);
        }
        e.set_global(FAR_PLANE_011FA0E0 + 0xc, x87_quiet_bits(far));
    }
}

// Typed from 00b7ce30
pub fn delete_pointers(e: &mut Engine, elements: u32) {
    if elements == 0 {
        return;
    }
    let count = e.mem.u32(elements.wrapping_sub(4));
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(elements),
            4,
            crate::word_as(count),
            crate::word_as(POINTER_DESTRUCT_0045CEC0)
        )
    );
    e.call(
        MEMORY_FREE,
        &args![MEMORY_MANAGER, elements.wrapping_sub(4)],
    );
}

// Typed from 00b7ce90
pub fn bind(e: &mut Engine, this: Ptr, word: u32, property: u32, rendering: u32) {
    if rendering == 0 {
        return;
    }
    let pass = pass_for(e, rendering);
    let block = e.mem.u32(property + 0xdc);
    if block == 0 {
        return;
    }
    let stages = e.mem.u32(pass + 0x24);
    let first = e.mem.u32(stages);
    let texture = typed_call!(
        FAMILY,
        0x00c0_3230,
        crate::shader::accumulator::texture_by_index(e, crate::word_as(property), 0)
    );
    e.mem.set_u32(first + 8, texture);
    let mode = e.vcall(property, 0xe0, &args![]).u32();
    typed_call!(
        FAMILY,
        0x00e7_de90,
        crate::shader::state::set_address_modes(e, crate::word_as(first), crate::word_as(mode))
    );
    let stages = e.mem.u32(pass + 0x24);
    let texture = e.mem.u32(block + 8);
    let second = e.mem.u32(stages + 4);
    let texture = if texture == 0 {
        e.global::<u32>(DEFAULT_TEXTURE_011F952C)
    } else {
        texture
    };
    e.mem.set_u32(second + 8, texture);
    let mode = e.vcall(property, 0xe0, &args![]).u32();
    typed_call!(
        FAMILY,
        0x00e7_de90,
        crate::shader::state::set_address_modes(e, crate::word_as(second), crate::word_as(mode))
    );
    let object = pass_object(e);
    let first_value = e.mem.u32(block + 0x5c);
    let second_value = e.mem.u32(block + 0x60);
    e.vcall(object, 0x5c, &args![first_value, second_value, 0u32, 0u32]);
    let object = pass_object(e);
    let value = e.mem.u32(block + 0x64);
    e.vcall(object, 0x68, &args![0xabu32, value, 0u32, 0u32]);
    let object = pass_object(e);
    let value = e.mem.u32(block + 0x68);
    e.vcall(object, 0x68, &args![0x17u32, value, 0u32, 0u32]);
    typed_call!(crate::draw::FAMILY,0x00b7_ad80,crate::draw::setups::land_values(e,this,word,property); inline);
    e.vcall(this.addr(), 0x108, &args![]);
    e.set_global(CURRENT_PASS_0126F74C, pass);
}

// Typed from 00b7e430
pub fn create_maps(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 0x34) == 0 {
        new_constant_map(e, base, 0x34, 0);
        run_map_steps(e, base, 0x34, MAP_STEPS_1);
        let map = e.mem.u32(base + 0x34);
        super::bs_shader::assign_pointer(e, base + 0x88, map);
    }
    if e.mem.u32(base + 0x30) == 0 {
        new_constant_map(e, base, 0x30, 2);
        run_map_steps(e, base, 0x30, MAP_STEPS_2);
        let map = e.mem.u32(base + 0x30);
        super::bs_shader::assign_pointer(e, base + 0x84, map);
    }
    if e.mem.u32(base + 0x80) == 0 {
        new_constant_map(e, base, 0x80, 0);
        run_map_steps(e, base, 0x80, MAP_STEPS_3);
    }
    if e.mem.u32(base + 0x7c) == 0 {
        new_constant_map(e, base, 0x7c, 2);
        run_map_steps(e, base, 0x7c, MAP_STEPS_4);
    }
}

use super::shader_inline::{set_up_sources, ShaderSource};
