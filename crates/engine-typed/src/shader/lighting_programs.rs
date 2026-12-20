//! BSShader: lighting programs.
use super::FAMILY;
use engine_core::prelude::*;

const RENDERER_011F9508: u32 = 0x011f_9508;

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const FIVE_ENTRIES: [[u32; 5]; 5] = [
    [0, 0, 0, 2, 0],
    [1, 3, 3, 2, 0],
    [2, 7, 5, 1, 0],
    [3, 0xe, 0xd, 2, 0],
    [4, 0xf, 0xe, 2, 0],
];

const SEVEN_ENTRIES: [[u32; 5]; 7] = [
    [0, 0, 0, 2, 0],
    [1, 1, 1, 3, 0],
    [2, 2, 2, 4, 0],
    [3, 3, 3, 2, 0],
    [4, 7, 5, 1, 0],
    [5, 0xe, 0xd, 2, 0],
    [6, 0xf, 0xe, 2, 0],
];

const SIX_ENTRIES: [[u32; 5]; 6] = [
    [0, 0, 0, 2, 0],
    [1, 3, 3, 2, 0],
    [2, 5, 4, 3, 0],
    [3, 7, 5, 1, 0],
    [4, 0xe, 0xd, 2, 0],
    [5, 0xf, 0xe, 2, 0],
];

const EIGHT_ENTRIES: [[u32; 5]; 8] = [
    [0, 0, 0, 2, 0],
    [1, 1, 1, 3, 0],
    [2, 2, 2, 4, 0],
    [3, 3, 3, 2, 0],
    [4, 5, 4, 3, 0],
    [5, 7, 5, 1, 0],
    [6, 0xe, 0xd, 2, 0],
    [7, 0xf, 0xe, 2, 0],
];

const LIGHTING30_VTABLE_010BA0F8: u32 = 0x010b_a0f8;

const SHADER_MODEL_011F91C0: u32 = 0x011f_91c0;

const WORD_SETTING_011AE60C: u32 = 0x011a_e60c;

const AMBIENT_01201B30: u32 = 0x0120_1b30;

const FOG_COLOR_011A9BD0: u32 = 0x011a_9bd0;

const RENDER_STATE_0126F74C: u32 = 0x0126_f74c;

const CAMERA_011F91C8: u32 = 0x011f_91c8;

const SHADERS_01200DD8: u32 = 0x0120_0dd8;

const PAIRS_01200C48: u32 = 0x0120_0c48;

const PAIRS_01200D10: u32 = 0x0120_0d10;

const PASSES_01200EC0: u32 = 0x0120_0ec0;

const SHADERS_01201080: u32 = 0x0120_1080;

const FLAGS_012010C4: u32 = 0x0120_10c4;

const CONSTANTS_012010F0: u32 = 0x0120_10f0;

const SHADER_CALL_00BE0870: u32 = 0x00be_0870;

const MODE_011F91B8: u32 = 0x011f_91b8;

const ALWAYS_SCALE_011F941E: u32 = 0x011f_941e;

const LIGHT_COLOR_011FA0D0: u32 = 0x011f_a0d0;

const LIGHT_SCALE_011F9184: u32 = 0x011f_9184;

const FOG_LIGHTS_011F91A7: u32 = 0x011f_91a7;

const LIGHT_LIMIT_011AE60C: u32 = 0x011a_e60c;

const NO_FOURTH_011F9427: u32 = 0x011f_9427;

const HALF_01016248: u32 = 0x0101_6248;

const LIGHT_DATA_01201C70: u32 = 0x0120_1c70;

const LIGHT_ENTRIES_01201C90: u32 = 0x0120_1c90;

const LIGHT_DATA_ENABLE_012010E8: u32 = 0x0120_10e8;

const SHADER_MODEL_3_011F94A4: u32 = 0x011f_94a4;

const PROFILE_VS_3_0_010A93DC: u32 = 0x010a_93dc;

const VERTEX_NAME_FORMAT_010B9F78: u32 = 0x010b_9f78;

const VERTEX_SHADERS_01200DD8: u32 = 0x0120_0dd8;

const VERTEX_SOURCES: [&[u32]; 57] = [
    &[0x010b_9ff4, 0],
    &[0x010b_9ff4, 0],
    &[0x010b_9ff4, 0x010a_ec10, 0x0101_1584, 0],
    &[0x010b_9ff4, 0x010a_ed64, 0x0101_1584, 0],
    &[0x010b_9ff4, 0x010a_ed64, 0x0101_1584, 0],
    &[
        0x010b_9ff4,
        0x010a_ec10,
        0x0101_1584,
        0x010a_ed64,
        0x0101_1584,
        0,
    ],
    &[0x010b_9ff4, 0x010b_9fe8, 0x0101_1584, 0],
    &[0x010b_9ff4, 0x010b_9fe8, 0x0101_1584, 0],
    &[
        0x010b_9ff4,
        0x010a_ec10,
        0x0101_1584,
        0x010b_9fe8,
        0x0101_1584,
        0,
    ],
    &[
        0x010b_9ff4,
        0x010a_ed64,
        0x0101_1584,
        0x010b_9fe8,
        0x0101_1584,
        0,
    ],
    &[
        0x010b_9ff4,
        0x010a_ed64,
        0x0101_1584,
        0x010b_9fe8,
        0x0101_1584,
        0,
    ],
    &[
        0x010b_9ff4,
        0x010a_ec10,
        0x0101_1584,
        0x010a_ed64,
        0x0101_1584,
        0x010b_9fe8,
        0x0101_1584,
        0,
    ],
    &[0x010a_eae0, 0x010b_9fe4, 0x0101_1584, 0x010a_ead8, 0, 0],
    &[
        0x010a_eae0,
        0x010b_9fe4,
        0x0101_1584,
        0x010a_ead8,
        0,
        0x010a_ed64,
        0x0101_1584,
        0,
    ],
    &[
        0x010a_eae0,
        0x010b_9fe4,
        0x0101_1584,
        0x010a_ead8,
        0,
        0x010a_ec10,
        0x0101_1584,
        0,
    ],
    &[
        0x010a_eae0,
        0x010b_9fe4,
        0x0101_1584,
        0x010a_ead8,
        0,
        0x010a_ec10,
        0x0101_1584,
        0x010a_ed64,
        0x0101_1584,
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
    &[
        0x010a_eae0,
        0x010b_9fe4,
        0x0101_1584,
        0x010a_ead8,
        0,
        0x010a_ead4,
        0,
        0,
    ],
    &[0x010a_e93c, 0x010b_9fe4, 0x0101_1584, 0],
    &[
        0x010a_e93c,
        0x010b_9fe4,
        0x0101_1584,
        0x010a_ec10,
        0x0101_1584,
        0,
    ],
    &[
        0x010a_e93c,
        0x010b_9fe4,
        0x0101_1584,
        0x010a_e930,
        0x0101_1584,
        0,
    ],
    &[
        0x010a_e93c,
        0x010b_9fe4,
        0x0101_1584,
        0x010a_ec10,
        0x0101_1584,
        0x010a_e930,
        0x0101_1584,
        0,
    ],
    &[
        0x010a_e93c,
        0x010b_9fe4,
        0x0101_1584,
        0x010a_ed64,
        0x0101_1584,
        0,
    ],
    &[
        0x010a_e93c,
        0x010b_9fe4,
        0x0101_1584,
        0x010a_ec10,
        0x0101_1584,
        0x010a_ed64,
        0x0101_1584,
        0,
    ],
    &[
        0x010a_e93c,
        0x010b_9fe4,
        0x0101_1584,
        0x010a_e930,
        0x0101_1584,
        0x010a_ed64,
        0x0101_1584,
        0,
    ],
    &[
        0x010a_e93c,
        0x010b_9fe4,
        0x0101_1584,
        0x010a_ec10,
        0x0101_1584,
        0x010a_e930,
        0x0101_1584,
        0x010a_ed64,
        0x0101_1584,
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
    &[0x010b_9fc0, 0],
    &[0x010b_9fc0, 0x010a_ed64, 0, 0],
    &[0x010b_9fc0, 0x010a_ec10, 0x0101_1584, 0],
    &[0x010b_9fc0, 0x010a_ec10, 0x0101_1584, 0x010a_ed64, 0, 0],
    &[0x010b_9fa0, 0],
    &[0x010b_9fa0, 0x010a_ed64, 0x0101_1584, 0],
    &[0x010b_9fa0, 0x010a_ec10, 0x0101_1584, 0],
    &[
        0x010b_9fa0,
        0x010a_ed64,
        0x0101_1584,
        0x010a_ec10,
        0x0101_1584,
        0,
    ],
    &[0x010a_ea2c, 0x010b_9fe4, 0, 0],
    &[0x010a_ea2c, 0x010b_9fe4, 0, 0x010a_ec10, 0x0101_1584, 0],
    &[0x010a_ea2c, 0x010b_9fe4, 0, 0x010a_ea24, 0x0101_1584, 0],
    &[0x010a_ea2c, 0x010b_9fe4, 0, 0x010a_ea1c, 0x0101_1584, 0],
    &[
        0x010a_ea2c,
        0x010b_9fe4,
        0,
        0x010a_ea1c,
        0x0101_1584,
        0x010a_ec10,
        0x0101_1584,
        0,
    ],
    &[0x010a_e9f8, 0x010b_9fe4, 0, 0],
    &[0x010a_e9f8, 0x010b_9fe4, 0, 0x010a_ed64, 0, 0],
    &[0x010a_e9f8, 0x010b_9fe4, 0, 0x010a_ec10, 0x0101_1584, 0],
    &[
        0x010a_e9f8,
        0x010b_9fe4,
        0,
        0x010a_ec10,
        0x0101_1584,
        0x010a_ed64,
        0,
        0,
    ],
    &[0x010a_e9d4, 0x010b_9fe4, 0, 0],
    &[0x010a_e9d4, 0x010b_9fe4, 0, 0x010a_ec10, 0x0101_1584, 0],
    &[0x010a_e9ac, 0x010b_9fe4, 0, 0],
    &[0x010a_e9ac, 0x010b_9fe4, 0, 0x010a_ec10, 0x0101_1584, 0],
    &[0x010a_e9ac, 0x010b_9fe4, 0, 0x010a_ea1c, 0x0101_1584, 0],
    &[0x010a_e98c, 0],
    &[0x010a_e98c, 0x010a_ec10, 0x0101_1584, 0],
    &[0x010b_9f84, 0],
    &[0x010b_9f84, 0x010a_ec10, 0x0101_1584, 0],
    &[0x010b_9f84, 0x010a_ed64, 0x0101_1584, 0],
    &[
        0x010b_9f84,
        0x010a_ed64,
        0x0101_1584,
        0x010a_ec10,
        0x0101_1584,
        0,
    ],
    &[0x010b_9f84, 0],
    &[0x010b_9f84, 0x010a_ec10, 0x0101_1584, 0],
    &[0x010b_9f84, 0],
    &[0x010b_9f84, 0x010a_ec10, 0x0101_1584, 0],
];

const PIXEL_SOURCES: [&[u32]; 50] = [
    &[0x010b_a0d4, 0x010b_a0c8, 0x0106_3ee8, 0],
    &[0x010b_a0d4, 0x010b_a0c8, 0x0106_3ef4, 0x010a_eb8c, 0, 0],
    &[
        0x010b_a0d4,
        0x010b_a0c8,
        0x0106_3ef4,
        0x0101_c61c,
        0x0106_3f48,
        0,
    ],
    &[
        0x010b_a0d4,
        0x010b_a0c8,
        0x0106_3f00,
        0x0101_c61c,
        0x0106_3f48,
        0x010a_eb8c,
        0,
        0,
    ],
    &[
        0x010b_a0d4,
        0x010b_a0c8,
        0x0106_3ef4,
        0x010b_a0bc,
        0x0101_1584,
        0,
    ],
    &[
        0x010b_a0d4,
        0x010b_a0c8,
        0x0106_3ef4,
        0x010b_a0b0,
        0x010b_a0ac,
        0,
    ],
    &[
        0x010b_a0d4,
        0x010b_a0c8,
        0x0106_3ef4,
        0x010b_a0bc,
        0x0101_1584,
        0x010a_eb8c,
        0,
        0,
    ],
    &[
        0x010b_a0d4,
        0x010b_a0c8,
        0x0106_3ef4,
        0x010b_a0b0,
        0x010b_a0ac,
        0x010a_eb8c,
        0,
        0,
    ],
    &[
        0x010b_a0d4,
        0x010b_a0c8,
        0x0106_3ef4,
        0x010a_ed54,
        0x0101_1584,
        0,
    ],
    &[
        0x010b_a0d4,
        0x010b_a0c8,
        0x0106_3ef4,
        0x010a_ed54,
        0x0101_1584,
        0x010a_eb8c,
        0,
        0,
    ],
    &[
        0x010b_a0d4,
        0x010b_a0c8,
        0x0106_3ef4,
        0x010b_a0a4,
        0x0101_1584,
        0,
    ],
    &[
        0x010b_a0d4,
        0x010b_a0c8,
        0x0106_3ef4,
        0x010b_a0a4,
        0x0101_1584,
        0x010a_eb8c,
        0,
        0,
    ],
    &[
        0x010b_a0d4,
        0x010b_a0c8,
        0x0106_3ef4,
        0x010b_9fe8,
        0x0101_1584,
        0,
    ],
    &[
        0x010b_a0d4,
        0x010b_a0c8,
        0x0106_3ef4,
        0x010a_eb8c,
        0,
        0x010b_9fe8,
        0x0101_1584,
        0,
    ],
    &[
        0x010b_a0d4,
        0x010b_a0c8,
        0x0106_3ef4,
        0x0101_c61c,
        0x0106_3f48,
        0x010b_9fe8,
        0x0101_1584,
        0,
    ],
    &[
        0x010b_a0d4,
        0x010b_a0c8,
        0x0106_3f00,
        0x0101_c61c,
        0x0106_3f48,
        0x010a_eb8c,
        0,
        0x010b_9fe8,
        0x0101_1584,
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
    &[
        0x010b_a0d4,
        0x010b_a0c8,
        0x0106_3ef4,
        0x010b_a0bc,
        0x0101_1584,
        0x010b_9fe8,
        0x0101_1584,
        0,
    ],
    &[
        0x010b_a0d4,
        0x010b_a0c8,
        0x0106_3ef4,
        0x010b_a0b0,
        0x010b_a0ac,
        0x010b_9fe8,
        0x0101_1584,
        0,
    ],
    &[
        0x010b_a0d4,
        0x010b_a0c8,
        0x0106_3ef4,
        0x010b_a0bc,
        0x0101_1584,
        0x010a_eb8c,
        0,
        0x010b_9fe8,
        0x0101_1584,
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
    &[
        0x010b_a0d4,
        0x010b_a0c8,
        0x0106_3ef4,
        0x010b_a0b0,
        0x010b_a0ac,
        0x010a_eb8c,
        0,
        0x010b_9fe8,
        0x0101_1584,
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
    &[
        0x010b_a0d4,
        0x010b_a0c8,
        0x0106_3ef4,
        0x010a_ed54,
        0x0101_1584,
        0x010b_9fe8,
        0x0101_1584,
        0,
    ],
    &[
        0x010b_a0d4,
        0x010b_a0c8,
        0x0106_3ef4,
        0x010a_ed54,
        0x0101_1584,
        0x010a_eb8c,
        0,
        0x010b_9fe8,
        0x0101_1584,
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
    &[
        0x010b_a0d4,
        0x010b_a0c8,
        0x0106_3ef4,
        0x010b_a0a4,
        0x0101_1584,
        0x010b_9fe8,
        0x0101_1584,
        0,
    ],
    &[
        0x010b_a0d4,
        0x010b_a0c8,
        0x0106_3ef4,
        0x010b_a0a4,
        0x0101_1584,
        0x010a_eb8c,
        0,
        0x010b_9fe8,
        0x0101_1584,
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
    &[0x010a_f054, 0x010b_9fe4, 0x0101_1584, 0],
    &[0x010a_f054, 0x010b_9fe4, 0x0101_1584, 0x010a_f04c, 0, 0],
    &[0x010a_f054, 0x010b_9fe4, 0x0101_1584, 0x010a_ead4, 0, 0],
    &[0x010a_ef10, 0x010b_9fe4, 0x0101_1584, 0],
    &[
        0x010a_ef10,
        0x010b_9fe4,
        0x0101_1584,
        0x010a_ef00,
        0x0101_1584,
        0,
    ],
    &[
        0x010b_a080,
        0x010b_a074,
        0x0106_3f24,
        0x010a_ee24,
        0x010b_a070,
        0x010a_efe0,
        0x0106_3f30,
        0,
    ],
    &[0x010b_a050, 0x010a_efe0, 0x0106_3f30, 0],
    &[0x010b_a050, 0x010a_efe0, 0x0106_3f30, 0],
    &[0x010a_efbc, 0x010b_9fe4, 0, 0],
    &[0x010a_efbc, 0x010b_9fe4, 0, 0],
    &[0x010a_efbc, 0x010b_9fe4, 0, 0x010a_ea24, 0x0101_1584, 0],
    &[0x010a_efbc, 0x010b_9fe4, 0, 0x010a_ea1c, 0x0101_1584, 0],
    &[0x010a_efbc, 0x010b_9fe4, 0, 0x010a_ea1c, 0x0101_1584, 0],
    &[
        0x010b_a0d4,
        0x010b_a0c8,
        0x0106_3f48,
        0x010a_eea4,
        0x0101_1584,
        0,
    ],
    &[0x010a_ef98, 0x010b_9fe4, 0, 0],
    &[0x010a_ef74, 0x010b_9fe4, 0, 0],
    &[0x010a_ef54, 0x010b_9fe4, 0, 0],
    &[0x010a_ef54, 0x010b_9fe4, 0, 0x010a_ea1c, 0, 0],
    &[0x010a_ef34, 0x010a_ef30, 0x0101_1584, 0],
    &[0x010a_ef34, 0x010a_ef30, 0x0101_1584, 0],
    &[0x010b_a034, 0],
    &[0x010b_a034, 0],
    &[0x010b_a034, 0],
    &[0x010b_a034, 0],
    &[0x010b_a034, 0x010a_f130, 0x0101_1584, 0],
    &[0x010b_a034, 0x010a_f130, 0x0101_1584, 0],
];

const FORMAT_INT_01020774: u32 = 0x0102_0774;

const SHADOW_SIZE_011F91B0: u32 = 0x011f_91b0;

const TWENTY_010BA030: u32 = 0x010b_a030;

const PROFILE_PS_3_0_010A93B4: u32 = 0x010a_93b4;

const PIXEL_NAME_FORMAT_010BA024: u32 = 0x010b_a024;

const LOW_LIGHT_NAME_FORMAT_010BA014: u32 = 0x010b_a014;

const PIXEL_SHADERS_01200C48: u32 = 0x0120_0c48;

const LOW_LIGHT_SHADERS_01200D10: u32 = 0x0120_0d10;

const VERTEX_MAP_MADE_01201F28: u32 = 0x0120_1f28;

const VERTEX_PREDEFINED: [([u32; 8], u32); 4] = [
    (
        [0x010a_1e50, 0x2000_0009, 0, 0x0101_1584, 0, 0, 0, 0],
        0x0120_1080,
    ),
    (
        [0x010a_1d20, 0x2000_0009, 0x14, 0x0101_1584, 0, 0, 0, 0],
        0x0120_1084,
    ),
    (
        [0x010a_1ee0, 0x2000_0009, 4, 0x0101_1584, 0, 0, 0, 0],
        0x0120_1088,
    ),
    (
        [0x010a_1db8, 0x2000_0009, 0x18, 0x0101_1584, 0, 0, 0, 0],
        0x0120_108c,
    ),
];

const VERTEX_ENTRIES: [([u32; 10], u32); 13] = [
    (
        [
            0x010a_1cac,
            0x2000_0009,
            0x12_0000,
            0x34,
            0x36,
            0,
            0,
            0,
            0,
            0,
        ],
        0x0120_1090,
    ),
    (
        [
            0x010a_f580,
            0x1000_0009,
            0,
            0x6c,
            0x36,
            0x0101_1584,
            0x360,
            4,
            0x011f_a580,
            0,
        ],
        0x0120_1094,
    ),
    (
        [
            0x010b_a32c,
            0x1000_0009,
            0,
            8,
            4,
            0x0101_1584,
            0x40,
            4,
            0x0120_1170,
            0,
        ],
        0x0120_1098,
    ),
    (
        [
            0x010a_18a4,
            0x1000_0007,
            0,
            0x28,
            1,
            0x0101_1584,
            0x10,
            4,
            0x0120_1370,
            0,
        ],
        0x0120_10a4,
    ),
    (
        [
            0x010b_a320,
            0x1000_0007,
            0,
            0x2e,
            1,
            0x0101_1584,
            0x10,
            4,
            0x0120_13d0,
            0,
        ],
        0x0120_10c0,
    ),
    (
        [
            0x0101_3cf4,
            0x1000_000c,
            0,
            0x2c,
            2,
            0x0101_1584,
            0x20,
            4,
            0x0120_13b0,
            0,
        ],
        0x0120_10bc,
    ),
    (
        [
            0x010a_f5b0,
            0x1000_0007,
            0,
            0x29,
            1,
            0x0101_1584,
            0x10,
            4,
            0x0120_1380,
            0,
        ],
        0x0120_10a8,
    ),
    (
        [
            0x0103_1334,
            0x1000_0007,
            0,
            0x26,
            1,
            0x0101_1584,
            0x10,
            4,
            0x0120_1350,
            0,
        ],
        0x0120_10ac,
    ),
    (
        [
            0x010b_a30c,
            0x1000_0007,
            0,
            0x27,
            1,
            0x0101_1584,
            0x10,
            4,
            0x0120_1360,
            0,
        ],
        0x0120_10b0,
    ),
    (
        [
            0x010b_a2f4,
            0x1000_0009,
            0,
            0x20,
            6,
            0x0101_1584,
            0x60,
            4,
            0x0120_12f0,
            0,
        ],
        0x0120_10b4,
    ),
    (
        [
            0x010a_f5a0,
            0x1000_0009,
            0,
            0xc,
            4,
            0x0101_1584,
            0x40,
            4,
            0x011f_ed08,
            0,
        ],
        0x0120_109c,
    ),
    (
        [
            0x010a_f590,
            0x1000_0009,
            0,
            0x10,
            4,
            0x0101_1584,
            0x40,
            4,
            0x011f_ed48,
            0,
        ],
        0x0120_10a0,
    ),
    (
        [
            0x010b_a2e4,
            0x1000_0009,
            0,
            0x1c,
            4,
            0x0101_1584,
            0x40,
            4,
            0x0120_12b0,
            0,
        ],
        0x0120_10b8,
    ),
];

const PIXEL_ENTRIES: [([u32; 10], u32); 10] = [
    (
        [
            0x010b_a2d4,
            0x1000_0007,
            0,
            0,
            1,
            0x0101_1584,
            0x10,
            4,
            0x0120_1b30,
            0,
        ],
        0x0120_10c4,
    ),
    (
        [
            0x010a_ff58,
            0x1000_0007,
            0,
            1,
            1,
            0x0101_1584,
            0x10,
            4,
            0x0120_1b40,
            0,
        ],
        0x0120_10c8,
    ),
    (
        [
            0x010b_a2c8,
            0x1000_0007,
            0,
            2,
            1,
            0x0101_1584,
            0x10,
            4,
            0x0120_1b50,
            0,
        ],
        0x0120_10cc,
    ),
    (
        [
            0x010b_a2bc,
            0x1000_0007,
            0,
            3,
            1,
            0x0101_1584,
            0x10,
            4,
            0x0120_1b60,
            0,
        ],
        0x0120_10d0,
    ),
    (
        [
            0x010b_a2b4,
            0x1000_0007,
            0,
            4,
            1,
            0x0101_1584,
            0x10,
            4,
            0x0120_1b70,
            0,
        ],
        0x0120_10d4,
    ),
    (
        [
            0x010b_a2a4,
            0x1000_0007,
            0,
            6,
            1,
            0x0101_1584,
            0x10,
            4,
            0x0120_1b90,
            0,
        ],
        0x0120_10d8,
    ),
    (
        [
            0x010b_a294,
            0x1000_0007,
            0,
            7,
            1,
            0x0101_1584,
            0x10,
            4,
            0x0120_1ba0,
            0,
        ],
        0x0120_10dc,
    ),
    (
        [
            0x010b_a288,
            0x1000_000c,
            0,
            9,
            2,
            0x0101_1584,
            0x20,
            4,
            0x0120_1bc0,
            0,
        ],
        0x0120_10e4,
    ),
    (
        [
            0x010b_a278,
            0x1000_0007,
            0,
            0xb,
            1,
            0x0101_1584,
            0x10,
            4,
            0x0120_1be0,
            0,
        ],
        0x0120_10e0,
    ),
    (
        [
            0x010b_a26c,
            0x1000_0009,
            0,
            0x14,
            0x29,
            0x0101_1584,
            0x290,
            4,
            0x0120_1c70,
            0,
        ],
        0x0120_10e8,
    ),
];

const SECOND_VERTEX_PREDEFINED: [[u32; 8]; 2] = [
    [0x010a_1e50, 0x2000_0009, 0, 0x0101_1584, 0, 0, 0, 0],
    [0x010a_1d20, 0x2000_0009, 4, 0x0101_1584, 0, 0, 0, 0],
];

const SECOND_VERTEX_ENTRIES: [[u32; 10]; 7] = [
    [
        0x010a_1cac,
        0x2000_0009,
        0x12_0000,
        0xe,
        0x36,
        0,
        0,
        0,
        0,
        0,
    ],
    [
        0x010a_f5d8,
        0x1000_0007,
        0,
        8,
        1,
        0x0101_1584,
        0x10,
        4,
        0x0120_1370,
        0,
    ],
    [
        0x010a_f498,
        0x1000_0004,
        0,
        9,
        1,
        0x0101_1584,
        4,
        4,
        0x0120_0be8,
        0,
    ],
    [
        0x010a_f48c,
        0x1000_0004,
        0,
        0xa,
        1,
        0x0101_1584,
        4,
        4,
        0x0120_0bec,
        0,
    ],
    [
        0x010b_a258,
        0x1000_0004,
        0,
        0xb,
        1,
        0x0101_1584,
        4,
        4,
        0x0120_0bf0,
        0,
    ],
    [
        0x010a_f474,
        0x1000_0007,
        0,
        0xc,
        1,
        0x0101_1584,
        0x10,
        4,
        0x0120_0c38,
        0,
    ],
    [
        0x010a_16ec,
        0x1000_0007,
        0,
        0xd,
        1,
        0x0101_1584,
        0x10,
        4,
        0x0120_0c28,
        0,
    ],
];

const SECOND_PIXEL_ENTRIES: [[u32; 10]; 3] = [
    [
        0x010a_f468,
        0x1000_0007,
        0,
        0,
        1,
        0x0101_1584,
        0x10,
        4,
        0x0120_0bf8,
        0,
    ],
    [
        0x010a_f45c,
        0x1000_0007,
        0,
        1,
        1,
        0x0101_1584,
        0x10,
        4,
        0x0120_0c08,
        0,
    ],
    [
        0x010b_a250,
        0x1000_0007,
        0,
        2,
        1,
        0x0101_1584,
        0x10,
        4,
        0x0120_0c18,
        0,
    ],
];

const PICK_PASS_00C0BD40: u32 = 0x00c0_bd40;

const MASKS_01200A28: u32 = 0x0120_0a28;

const MASKS_01200868: u32 = 0x0120_0868;

const FLAGS_01200854: u32 = 0x0120_0854;

const FLAGS_01200848: u32 = 0x0120_0848;

const SETTING_011F941C: u32 = 0x011f_941c;

const TEXTURE_011F9510: u32 = 0x011f_9510;

const TEXTURE_011F9518: u32 = 0x011f_9518;

const TEXTURE_011F952C: u32 = 0x011f_952c;

const LIGHT_01200BE8: u32 = 0x0120_0be8;

const LIGHT_01200BF8: u32 = 0x0120_0bf8;

const LIGHT_01200C18: u32 = 0x0120_0c18;

const FOG_01200C28: u32 = 0x0120_0c28;

const FOG_KIND_011F91C4: u32 = 0x011f_91c4;

use super::bs_shader::clear_pass as pass_pointer_clear;

const COMPILE_VERTEX_SHADER: u32 = 0x00be_0fe0;

const COMPILE_PIXEL_SHADER: u32 = 0x00be_1750;

use super::bs_shader::pass_render_state;

use super::property::make_constant_map;

fn assign_member(e: &mut Engine, member: u32, object: u32) {
    let old = e.mem.u32(member);
    if old == object {
        return;
    }
    if old != 0 {
        let left = e
            .call(IMPORT_INTERLOCKED_DECREMENT, &args![old.wrapping_add(4)])
            .u32();
        if left == 0 {
            e.vcall(old, 4, &args![]);
        }
    }
    e.mem.set_u32(member, object);
    e.call(IMPORT_INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
}

fn copy_words(e: &mut Engine, destination: u32, source: u32, count: u32) {
    for index in 0..count {
        let word = e.mem.u32(source + 4 * index);
        e.mem.set_u32(destination + 4 * index, word);
    }
}

fn release_shared(e: &mut Engine) {
    for index in 0..57u32 {
        super::bs_shader::clear_pointer(e, SHADERS_01200DD8 + 4 * index);
    }
    for index in 0..50u32 {
        super::bs_shader::clear_pointer(e, PAIRS_01200C48 + 4 * index);
        super::bs_shader::clear_pointer(e, PAIRS_01200D10 + 4 * index);
    }
    for index in 0..0x70u32 {
        pass_pointer_clear(e, PASSES_01200EC0 + 4 * index);
    }
    for index in 0..17u32 {
        super::bs_shader::clear_pointer(e, SHADERS_01201080 + 4 * index);
    }
    for index in 0..10u32 {
        super::bs_shader::clear_pointer(e, FLAGS_012010C4 + 4 * index);
    }
    let color = [0u32, 4, 8, 0xc].map(|offset| e.global::<u32>(FOG_COLOR_011A9BD0 + offset));
    for (index, word) in color.iter().enumerate() {
        e.set_global::<u32>(
            CONSTANTS_012010F0 + 4 * u32::try_from(index).unwrap(),
            *word,
        );
    }
    copy_words(e, CONSTANTS_012010F0 + 0x10, CONSTANTS_012010F0, 0x28c);
    for (index, word) in color.iter().enumerate() {
        e.set_global::<u32>(AMBIENT_01201B30 + 4 * u32::try_from(index).unwrap(), *word);
    }
    copy_words(e, AMBIENT_01201B30 + 0x10, AMBIENT_01201B30, 0xf8);
}

fn write_sources(e: &mut Engine, first: u32, sources: &[&[u32]]) {
    for (index, words) in sources.iter().enumerate() {
        let block = first + 0x4c * u32::try_from(index).unwrap();
        for (slot, word) in words.iter().enumerate() {
            e.mem
                .set_u32(block + 4 * u32::try_from(slot).unwrap(), *word);
        }
        let used = 4 * u32::try_from(words.len()).unwrap();
        if used < 0x4c {
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_61c0,
                crate::crt::mem::memset(
                    e,
                    crate::word_as(block + used),
                    0,
                    crate::word_as(0x4c - used)
                )
            );
        }
    }
}

fn shader_model_3_block(index: u32) -> bool {
    matches!(index, 5 | 7 | 0x11 | 0x13)
}

fn lookup_entry(e: &mut Engine, slot: u32, name: u32) -> u32 {
    let map = e.mem.u32(slot);
    e.vcall(map, 0x70, &args![name]).u32()
}

fn make_map_through_assign(e: &mut Engine, slot: u32, renderer_word: u32, program: u32) {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x44)
    );
    let map = if block != 0 {
        let renderer = e.mem.u32(renderer_word);
        typed_call!(
            FAMILY,
            0x00b7_e330,
            crate::shader::d3d_fragment_shader::constant_map_construct(
                e,
                crate::word_as(block),
                crate::word_as(renderer),
                crate::word_as(program)
            )
        )
        .addr()
    } else {
        0
    };
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a5_f860,
        crate::dispatch::methods::interlocked_decrement_initialize(
            e,
            crate::word_as(slot),
            crate::word_as(map)
        )
    );
}

fn copy_shader_pointer(e: &mut Engine, object: u32, to: u32, from: u32) {
    let old = e.mem.u32(object + to);
    if old == e.mem.u32(object + from) {
        return;
    }
    if old != 0 {
        let left = e.call(IMPORT_INTERLOCKED_DECREMENT, &args![old + 4]).u32();
        if left == 0 {
            e.vcall(old, 4, &args![]);
        }
    }
    let new = e.mem.u32(object + from);
    e.mem.set_u32(object + to, new);
    if new != 0 {
        e.call(IMPORT_INTERLOCKED_INCREMENT, &args![new + 4]);
    }
}
// Typed from 00bb96f0
pub fn load_vertex(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(0x1318, |e, frame| {
        let frame = frame.addr();
        e.mem.set_u32(frame + 0x18, base);
        write_sources(e, frame + 0x20, &VERTEX_SOURCES);
        let profile = typed_call!(FAMILY, 0x00b4_f3e0, crate::shader::manager::vertex_profile(e));
        e.mem.set_u32(frame + 0x1c, profile);
        let path = frame + 0x110c;
        let name = frame + 0x1210;
        for index in 0..57u32 {
            let block = frame + 0x20 + 0x4c * index;
            let file = e.mem.u32(block);
            typed_call!(FAMILY, 0x00be_0c00, crate::shader::shader_base::make_path(e, crate::word_as(file), crate::word_as(path)));
            typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![name, 0x104u32, VERTEX_NAME_FORMAT_010B9F78, index]); words name, 0x104u32, VERTEX_NAME_FORMAT_010B9F78, index);
            let slot = VERTEX_SHADERS_01200DD8 + 4 * index;
            if matches!(index, 1 | 4 | 7 | 10) {
                let profile = if e.global::<u8>(SHADER_MODEL_3_011F94A4) != 0 {
                    PROFILE_VS_3_0_010A93DC
                } else {
                    e.mem.u32(frame + 0x1c)
                };
                let shader = e
                    .call(
                        COMPILE_VERTEX_SHADER,
                        &args![base, path, block + 4, profile, name],
                    )
                    .u32();
                super::bs_shader::assign_pointer(e, slot, shader);
            } else {
                let profile = e.mem.u32(frame + 0x1c);
                let shader = e
                    .call(
                        COMPILE_VERTEX_SHADER,
                        &args![base, path, block + 4, profile, name],
                    )
                    .u32();
                typed_call!(crate::dispatch::FAMILY, 0x00a5_f860, crate::dispatch::methods::interlocked_decrement_initialize(e, crate::word_as(slot), crate::word_as(shader)));
            }
        }
    });
}

// Typed from 00bba5d0
pub fn load_pixel(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(0x1110, |e, frame| {
        let frame = frame.addr();
        e.mem.set_u32(frame + 0x14, base);
        write_sources(e, frame + 0x2c, &PIXEL_SOURCES);
        let profile = typed_call!(FAMILY, 0x00b4_f380, crate::shader::manager::pixel_profile(e, crate::word_as(0u32)); words 0u32);
        let twenty_chars = e.global::<u16>(TWENTY_010BA030);
        e.mem.set_u16(frame + 0x24, 0x34);
        let size = e.global::<u32>(SHADOW_SIZE_011F91B0);
        e.mem.set_u16(frame + 0x1c, twenty_chars);
        e.mem.set_u16(frame + 0x20, 0x32);
        let end = e.global::<u8>(TWENTY_010BA030 + 2);
        e.mem.set_u32(frame + 0x28, profile);
        e.mem.set_u8(frame + 0x22, 0);
        e.mem.set_u8(frame + 0x26, 0);
        e.mem.set_u8(frame + 0x1e, end);
        typed_call!(crate::crt::FAMILY, 0x00ec_623a, crate::crt::printf::sprintf_entry(e,&args![frame + 0x18, FORMAT_INT_01020774, size]); words frame + 0x18, FORMAT_INT_01020774, size);
        for offset in [0x8e0u32, 0x91c, 0x968] {
            e.mem.set_u32(frame + offset, frame + 0x18);
        }
        let path = frame + 0x1008;
        let name = frame + 0xf04;
        let twenty = frame + 0x1c;
        let two = frame + 0x20;
        let four = frame + 0x24;
        for index in 0..0x32u32 {
            let macros = frame + 0x30 + 0x4c * index;
            let profile = e.mem.u32(frame + 0x28);
            let file = e.mem.u32(macros - 4);
            typed_call!(FAMILY, 0x00be_0c00, crate::shader::shader_base::make_path(e, crate::word_as(file), crate::word_as(path)));
            typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![name, 0x104u32, PIXEL_NAME_FORMAT_010BA024, index]); words name, 0x104u32, PIXEL_NAME_FORMAT_010BA024, index);
            let mode = u32::from_ne_bytes(typed_call!(crate::cell_refs::FAMILY, 0x004d_c060, crate::cell_refs::methods::renderer_get_value_when_set(e, crate::word_as(0u32)); words 0u32).to_ne_bytes());
            let slot = PIXEL_SHADERS_01200C48 + 4 * index;
            let flagged = e.global::<u8>(SHADER_MODEL_3_011F94A4) != 0;
            let (chosen, inline) = if mode == 7 {
                if index < 0x18 {
                    e.mem.set_u32(macros + 4, four);
                }
                if matches!(index, 2 | 3 | 0xe | 0xf) {
                    e.mem.set_u32(macros + 0xc, two);
                }
                (profile, true)
            } else if mode == 5 || mode == 6 {
                if index < 0x18 {
                    e.mem.set_u32(macros + 4, four);
                }
                if shader_model_3_block(index) {
                    if flagged {
                        (PROFILE_PS_3_0_010A93B4, true)
                    } else {
                        e.mem.set_u32(macros + 0xc, twenty);
                        (profile, true)
                    }
                } else {
                    (profile, false)
                }
            } else if shader_model_3_block(index) {
                if flagged {
                    (PROFILE_PS_3_0_010A93B4, false)
                } else {
                    e.mem.set_u32(macros + 0xc, twenty);
                    (profile, false)
                }
            } else {
                (profile, false)
            };
            let shader = e
                .call(
                    COMPILE_PIXEL_SHADER,
                    &args![base, path, macros, chosen, name],
                )
                .u32();
            if inline {
                super::bs_shader::assign_pointer(e, slot, shader);
            } else {
                typed_call!(crate::dispatch::FAMILY, 0x00a5_f860, crate::dispatch::methods::interlocked_decrement_initialize(e, crate::word_as(slot), crate::word_as(shader)));
            }
            if index < 0x18 {
                typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![name, 0x104u32, LOW_LIGHT_NAME_FORMAT_010BA014, index]); words name, 0x104u32, LOW_LIGHT_NAME_FORMAT_010BA014, index);
                e.mem.set_u32(macros + 4, two);
                let slot = LOW_LIGHT_SHADERS_01200D10 + 4 * index;
                let profile = e.mem.u32(frame + 0x28);
                if shader_model_3_block(index) {
                    let chosen = if e.global::<u8>(SHADER_MODEL_3_011F94A4) != 0 {
                        PROFILE_PS_3_0_010A93B4
                    } else {
                        e.mem.set_u32(macros + 0xc, twenty);
                        profile
                    };
                    let shader = e
                        .call(
                            COMPILE_PIXEL_SHADER,
                            &args![base, path, macros, chosen, name],
                        )
                        .u32();
                    super::bs_shader::assign_pointer(e, slot, shader);
                } else {
                    let shader = e
                        .call(
                            COMPILE_PIXEL_SHADER,
                            &args![base, path, macros, profile, name],
                        )
                        .u32();
                    typed_call!(crate::dispatch::FAMILY, 0x00a5_f860, crate::dispatch::methods::interlocked_decrement_initialize(e, crate::word_as(slot), crate::word_as(shader)));
                }
            }
        }
    });
}

// Typed from 00bbb7f0
pub fn release_passes(e: &mut Engine, this: Ptr) {
    let mut at = PASSES_01200EC0;
    while (at as i32) < 0x0120_1080 {
        let pass = e.global::<u32>(at);
        e.vcall(this.addr(), 0x128, &args![pass]);
        at += 4;
    }
}

// Typed from 00bbb820
pub fn choose_pass(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ret {
    let pass = e
        .call(PICK_PASS_00C0BD40, &args![this, first, second])
        .u32();
    e.set_global(RENDER_STATE_0126F74C, pass);
    let states = e.mem.u32(pass + 0x30);
    typed_call!(
        FAMILY,
        0x00e7_eed0,
        crate::shader::d3d_render_state_group::render_state_group_apply(e, crate::word_as(states))
    )
    .into_ret()
}

// Typed from 00bbc0a4
pub fn setup_lights(
    e: &mut Engine,
    property: Ptr,
    scale: u32,
    context: Ptr,
    pass: u32,
    material: Ptr,
    matrix: u32,
    flag: u32,
    transform: Ptr,
) {
    let context = context.addr();
    let kind = e.mem.u16(context + 4);
    let count = u32::from(e.mem.u8(context + 9));
    if (0x1c8..=0x1cb).contains(&kind) || (0x1c4..=0x1c7).contains(&kind) {
        let lights = e.mem.u32(context + 0xc);
        let light = e.mem.u32(lights);
        typed_call!(
            crate::draw::FAMILY,
            0x00b7_1130,
            crate::draw::group_c::other_light(e, 0, crate::word_as(light), crate::word_as(scale))
        );
    } else {
        if (count as i32) > 0 {
            let lights = e.mem.u32(context + 0xc);
            let light = e.mem.u32(lights);
            typed_call!(
                crate::draw::FAMILY,
                0x00b7_0de0,
                crate::draw::group_c::direction_light(
                    e,
                    0,
                    crate::word_as(light),
                    crate::word_as(scale)
                )
            );
        }
        let mut index = 1u32;
        while (index as i32) < (count as i32) {
            let lights = e.mem.u32(context + 0xc);
            let light = e.mem.u32(lights + 4 * index);
            typed_call!(
                crate::draw::FAMILY,
                0x00b7_1130,
                crate::draw::group_c::other_light(
                    e,
                    crate::word_as(index),
                    crate::word_as(light),
                    crate::word_as(scale)
                )
            );
            index += 1;
        }
    }
    if e.global::<u8>(ALWAYS_SCALE_011F941E) != 0 && e.mem.u32(property.addr() + 0x20) & 0x400 != 0
    {
        let color = [0u32, 4, 8, 0xc].map(|offset| e.global::<u32>(LIGHT_COLOR_011FA0D0 + offset));
        let factor = x87_load32(e.global::<u32>(LIGHT_SCALE_011F9184));
        let first = x87_store32(x87_mul(x87_load32(color[0]), factor));
        e.set_global::<u32>(LIGHT_COLOR_011FA0D0, first);
        let second = x87_store32(x87_mul(x87_load32(color[1]), factor));
        e.set_global::<u32>(LIGHT_COLOR_011FA0D0 + 4, second);
        let third = x87_store32(x87_mul(x87_load32(color[2]), factor));
        e.set_global::<u32>(LIGHT_COLOR_011FA0D0 + 8, third);
        let fourth = x87_store32(x87_mul(factor, x87_m32(color[3])));
        e.set_global::<u32>(LIGHT_COLOR_011FA0D0 + 0xc, fourth);
    }
    if e.global::<u8>(FOG_LIGHTS_011F91A7) != 0 {
        for index in 0..4u32 {
            let word = e.global::<u32>(FOG_COLOR_011A9BD0 + 4 * index);
            e.set_global::<u32>(LIGHT_COLOR_011FA0D0 + 4 * index, word);
        }
    }
    let data_enable = e.global::<u32>(LIGHT_DATA_ENABLE_012010E8);
    if pass < 0x1bd {
        let limited = if count != 0 {
            let limit = e.global::<i32>(LIGHT_LIMIT_011AE60C);
            let mut value = count as i32;
            if limit < value {
                value = limit;
            }
            (value.wrapping_sub(1) as u32) & 0xffff
        } else {
            0
        };
        e.set_global::<u32>(LIGHT_DATA_01201C70, 1.0f32.to_bits());
        let as_float = x87_store32(f64::from(limited as i32));
        e.set_global::<u32>(LIGHT_DATA_01201C70 + 4, as_float);
        let extra = x87_quiet_bits(e.mem.u32(material.addr() + 0x38));
        e.set_global::<u32>(LIGHT_DATA_01201C70 + 8, extra);
        let fourth = if e.global::<u8>(NO_FOURTH_011F9427) != 0 {
            0.0f32
        } else {
            1.0
        };
        e.set_global::<u32>(LIGHT_DATA_01201C70 + 0xc, fourth.to_bits());
        e.mem
            .set_u32(data_enable + 0x20, limited.wrapping_mul(2).wrapping_add(3));
    } else if pass == 0x1c3 {
        let active = typed_call!(
            crate::draw::FAMILY,
            0x00b7_0790,
            crate::draw::lights::active_light_count(e, crate::word_as(property))
        ) as u16;
        if active == 0 {
            if e.global::<u32>(MODE_011F91B8) == 0xa {
                let half = x87_quiet_bits(e.global::<u32>(HALF_01016248));
                for index in 0..3u32 {
                    e.set_global::<u32>(LIGHT_DATA_01201C70 + 0x10 + 4 * index, half);
                }
                e.set_global::<u32>(LIGHT_DATA_01201C70 + 0x1c, 1.0f32.to_bits());
            } else {
                for index in 0..4u32 {
                    let word = e.global::<u32>(AMBIENT_01201B30 + 4 * index);
                    e.set_global::<u32>(LIGHT_DATA_01201C70 + 0x10 + 4 * index, word);
                }
            }
        }
        let data_enable = e.global::<u32>(LIGHT_DATA_ENABLE_012010E8);
        e.mem.set_u32(data_enable + 0x20, 2);
    } else {
        e.mem.set_u32(data_enable + 0x20, 3);
        e.set_global::<u32>(LIGHT_DATA_01201C70, 0);
        let second = if pass.wrapping_sub(0x1c4) <= 3 {
            1.0f32
        } else {
            0.0
        };
        e.set_global::<u32>(LIGHT_DATA_01201C70 + 4, second.to_bits());
    }
    let directional = typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, x87_load32(e.global::<u32>(LIGHT_DATA_01201C70))); registers x87_load32(e.global::<u32>(LIGHT_DATA_01201C70)))
        .u32();
    let points = typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, x87_load32(e.global::<u32>(LIGHT_DATA_01201C70 + 4))); registers x87_load32(e.global::<u32>(LIGHT_DATA_01201C70 + 4)))
        .u32();
    let mut done = 0u32;
    e.with_stack(0x54, |e, frame| {
        let frame = frame.addr();
        let input = frame;
        let output = frame + 0x24;
        let unit = frame + 0xc;
        if !(0x1c4..=0x1c7).contains(&pass) && (directional as i32) > 0 {
            done = directional;
            for index in 0..directional {
                let entry = LIGHT_ENTRIES_01201C90 + 0x20 * index;
                for component in 0..3u32 {
                    let value = x87_load32(e.mem.u32(entry + 4 * component));
                    e.mem.set_u32(input + 4 * component, x87_store32(-value));
                }
                typed_call!(
                    crate::draw::FAMILY,
                    0x00ee_6df2,
                    crate::draw::thunks::vec3_transform_normal(
                        e,
                        crate::word_as(output),
                        crate::word_as(input),
                        crate::word_as(matrix)
                    )
                );
                typed_call!(
                    crate::draw::FAMILY,
                    0x00ee_6dec,
                    crate::draw::thunks::vec3_normalize(
                        e,
                        crate::word_as(input),
                        crate::word_as(output)
                    )
                );
                for component in 0..3u32 {
                    let word = x87_quiet_bits(e.mem.u32(input + 4 * component));
                    e.mem.set_u32(unit + 4 * component, word);
                }
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x004a_0c10,
                    crate::dispatch::math::normalize(e, crate::word_as(unit))
                );
                for component in 0..3u32 {
                    let word = x87_quiet_bits(e.mem.u32(unit + 4 * component));
                    e.mem.set_u32(entry + 4 * component, word);
                }
            }
        }
        if (points as i32) > 0 {
            let camera = e.global::<u32>(CAMERA_011F91C8);
            for index in 0..points {
                let entry = LIGHT_ENTRIES_01201C90 + 0x20 * (done + index);
                let words = [0u32, 4, 8, 0xc].map(|offset| e.mem.u32(entry + offset));
                let position = [0x1e4u32, 0x1e8, 0x1ec].map(|offset| e.mem.u32(camera + offset));
                let sums = [
                    x87_store32(x87_add(x87_load32(words[0]), x87_load32(position[0]))),
                    x87_store32(x87_add(x87_load32(words[1]), x87_m32(position[1]))),
                    x87_store32(x87_add(x87_load32(words[2]), x87_m32(position[2]))),
                ];
                for (component, word) in sums.iter().enumerate() {
                    e.mem
                        .set_u32(unit + 4 * u32::try_from(component).unwrap(), *word);
                }
                typed_call!(
                    crate::draw::FAMILY,
                    0x00ee_6df8,
                    crate::draw::thunks::vec3_transform_coord(
                        e,
                        crate::word_as(output),
                        crate::word_as(unit),
                        crate::word_as(matrix)
                    )
                );
                let mut out = [0u32, 4, 8].map(|offset| x87_load32(e.mem.u32(output + offset)));
                let mut fourth = x87_load32(words[3]);
                if flag == 0 {
                    let radius_bits = e.mem.u32(transform.addr() + 0x30);
                    if pass == 0x1c4 || pass == 0x1c5 {
                        let radius = x87_load32(x87_quiet_bits(radius_bits));
                        out = [
                            x87_load32(x87_store32(x87_mul(out[0], radius))),
                            x87_load32(x87_store32(x87_mul(out[1], radius))),
                            x87_load32(x87_store32(x87_mul(radius, out[2]))),
                        ];
                    } else {
                        fourth = x87_load32(x87_store32(x87_div(fourth, x87_m32(radius_bits))));
                    }
                }
                for (component, value) in out.iter().enumerate() {
                    e.mem.set_u32(
                        entry + 4 * u32::try_from(component).unwrap(),
                        x87_store32(*value),
                    );
                }
                e.mem.set_u32(entry + 0xc, x87_store32(fourth));
            }
        }
    });
}

// Typed from 00bbc610
pub fn clear_textures(e: &mut Engine, _this: Ptr, pass: Ptr, first: u32) {
    let pass = pass.addr();
    let mut index = first;
    while index < e.mem.u32(pass + 0x18) {
        let stage = e.mem.u32(e.mem.u32(pass + 0x24).wrapping_add(4 * index));
        if stage != 0 {
            e.mem.set_u32(stage + 8, 0);
        }
        index += 1;
    }
}

// Typed from 00bbc640
pub fn construct(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    fourth: Ptr,
) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00be_2200,
        crate::shader::shader_base::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, LIGHTING30_VTABLE_010BA0F8);
    for offset in (0x6cu32..=0x98).step_by(4) {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u32(base + 0x68, 0x11);
    for (declaration, slots) in [
        (first, &[0x28u32, 0x7c, 0x80][..]),
        (second, &[0x8c, 0x90][..]),
        (third, &[0x84, 0x88][..]),
        (fourth, &[0x94, 0x98][..]),
    ] {
        for slot in slots {
            super::bs_shader::assign_pointer(e, base + slot, declaration.addr());
        }
    }
    for offset in [0x6cu32, 0x70, 0x74, 0x78] {
        super::bs_shader::clear_pointer(e, base + offset);
    }
    for word in [0x0120_0854u32, 0x0120_0858, 0x0120_085c, 0x0120_0860] {
        e.set_global::<u32>(word, 0);
    }
    e.set_global::<u8>(0x0120_0864, 0);
    e.set_global::<u32>(0x0120_0848, 0);
    e.set_global::<u32>(0x0120_084c, 0);
    e.set_global::<u16>(0x0120_0850, 0);
    if e.global::<i32>(SHADER_MODEL_011F91C0) < 7 {
        e.set_global::<u32>(WORD_SETTING_011AE60C, 5);
    }
    e.mem.set_u32(base + 0x9c, 0);
    e.mem.set_u32(base + 0xa0, 1);
    this
}

// Typed from 00bbc9c0
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, LIGHTING30_VTABLE_010BA0F8);
    release_shared(e);
    super::bs_shader::clear_pointer(e, base + 0x28);
    for offset in (0x7cu32..=0x98).step_by(4) {
        super::bs_shader::clear_pointer(e, base + offset);
    }
    e.mem.set_u32(base + 0x9c, 0);
    for offset in (0x6cu32..=0x98).rev().step_by(4) {
        let object = e.mem.u32(base + offset);
        reference_release(e, object);
    }
    typed_call!(
        FAMILY,
        0x00be_0f10,
        crate::shader::shader_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00bbce70
pub fn load_passes(e: &mut Engine, this: Ptr) -> bool {
    e.call(SHADER_CALL_00BE0870, &args![this]);
    release_shared(e);
    true
}

// Typed from 00bbd0d0
pub fn create(e: &mut Engine) -> Ptr {
    let make = |e: &mut Engine, entries: u32| {
        let renderer = e.global::<u32>(RENDERER_011F9508);
        typed_call!(
            FAMILY,
            0x00e7_6700,
            crate::shader::d3d_xenon_decl::xenon_shader_declaration_create(
                e,
                crate::word_as(renderer),
                crate::word_as(entries),
                1
            )
        )
        .addr()
    };
    let a1 = make(e, 6);
    let a2 = make(e, 6);
    let b1 = make(e, 8);
    let b2 = make(e, 8);
    let c1 = make(e, 6);
    let c2 = make(e, 6);
    let d1 = make(e, 8);
    let d2 = make(e, 8);
    let fill = |e: &mut Engine, first: u32, second: u32, entries: &[[u32; 5]]| {
        for declaration in [first, second] {
            for entry in entries {
                e.vcall(declaration, 0x8c, entry);
            }
        }
        e.vcall(first, 0xb4, &args![]);
        e.vcall(second, 0xb4, &args![]);
    };
    fill(e, a1, a2, &FIVE_ENTRIES);
    fill(e, c1, c2, &SIX_ENTRIES);
    fill(e, b1, b2, &SEVEN_ENTRIES);
    fill(e, d1, d2, &EIGHT_ENTRIES);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xa4)
    );
    let shader = if block != 0 {
        typed_call!(
            FAMILY,
            0x00bb_c640,
            crate::shader::lighting_programs::construct(
                e,
                crate::word_as(block),
                crate::word_as(a1),
                crate::word_as(b1),
                crate::word_as(c1),
                crate::word_as(d1)
            )
        )
        .addr()
    } else {
        0
    };
    e.vcall(shader, 0x4c, &args![]);
    assign_member(e, shader.wrapping_add(0x80), a2);
    assign_member(e, shader.wrapping_add(0x88), c2);
    assign_member(e, shader.wrapping_add(0x90), b2);
    assign_member(e, shader.wrapping_add(0x98), d2);
    for slot in [0x148u32, 0x11c, 0x154] {
        e.vcall(shader, slot, &args![]);
    }
    e.vcall(shader, 0xc0, &args![a1]);
    Ptr::new(shader)
}

// Typed from 00bbd820
pub fn setup_geometry(e: &mut Engine, this: Ptr, geometry: Ptr, property: Ptr) -> u32 {
    let base = this.addr();
    let holder = e.mem.u32(geometry.addr() + 0xb8);
    let mut skinned = e.mem.u32(holder + 0x28) != 0;
    skinned |= e.mem.u8(property.addr() + 0x24) & 0x20 != 0;
    let offset = if e.mem.u8(property.addr() + 0x20) & 2 != 0 {
        if skinned {
            0x94
        } else {
            0x8c
        }
    } else if skinned {
        0x84
    } else {
        0x7c
    };
    e.mem.u32(base + offset)
}

// Typed from 00bbd880
pub fn select_pass(e: &mut Engine, kind: u32) {
    let shader = typed_call!(
        FAMILY,
        0x00b5_5560,
        crate::shader::manager::get_shader(e, 0x1d)
    )
    .addr();
    if shader != 0 && (kind == 0x1e0 || kind == 0x1e1) {
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_63d0,
            crate::havok::bodies::ref_assign(
                e,
                crate::word_as(shader + 0x30),
                crate::word_as(shader + 0x6c)
            )
        );
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_63d0,
            crate::havok::bodies::ref_assign(
                e,
                crate::word_as(shader + 0x34),
                crate::word_as(shader + 0x70)
            )
        );
        return;
    }
    copy_shader_pointer(e, shader, 0x30, 0x74);
    copy_shader_pointer(e, shader, 0x34, 0x78);
    let index = match kind {
        10 => 1,
        11 => 2,
        12 => 3,
        13 => 4,
        14 => 5,
        15 => 6,
        0x2da => 0x68,
        0x2db => 0x69,
        0x2e0 => 0x6a,
        0x2e1 => 0x6b,
        0x2e6 => 0x6c,
        0x2e7 => 0x6d,
        0x2ec => 0x6e,
        0x2ed => 0x6f,
        _ => kind.wrapping_sub(0x178),
    };
    let mut bit = 1u32;
    for i in 0..0x11u32 {
        let object = e.global::<u32>(SHADERS_01201080 + 4 * i);
        if object != 0 {
            let mask = e.global::<u32>(MASKS_01200A28.wrapping_add(index.wrapping_mul(4)));
            e.mem
                .set_u8(object + 8, u8::from(mask & bit.rotate_left(1) != 0));
        }
        bit = bit.rotate_left(1);
        let mask = e.global::<u32>(MASKS_01200A28.wrapping_add(index.wrapping_mul(4)));
        e.set_global(FLAGS_01200854 + i, u8::from(mask & bit != 0));
    }
    for j in 1..=10u32 {
        let object = e.global::<u32>(FLAGS_012010C4 + 4 * (j - 1));
        if object != 0 {
            let mask = e.global::<u32>(MASKS_01200868.wrapping_add(index.wrapping_mul(4)));
            e.mem.set_u8(object + 8, (mask >> j) as u8 & 1);
        }
        let mask = e.global::<u32>(MASKS_01200868.wrapping_add(index.wrapping_mul(4)));
        e.set_global(FLAGS_01200848 + (j - 1), (mask >> j) as u8 & 1);
    }
    let value = if !(10..=15).contains(&kind) && e.global::<u8>(SETTING_011F941C) & 1 == 0 {
        if kind.wrapping_sub(0x1d3) <= 3 {
            3
        } else if kind.wrapping_sub(0x1cc) <= 0x13 {
            0xf
        } else if kind.wrapping_sub(0x179) <= 0x68 {
            7
        } else {
            0
        }
    } else {
        0
    };
    let pass = e.global::<u32>(PASSES_01200EC0.wrapping_add(index.wrapping_mul(4)));
    pass_render_state(e, pass, 0xa8, value);
}

// Typed from 00bbdcd0
pub fn bind_diffuse(e: &mut Engine, this: Ptr, geometry: Ptr, pass: Ptr) {
    let geometry = geometry.addr();
    let object = e.mem.u32(geometry + 0xdc);
    if object == 0 {
        return;
    }
    let pass = pass.addr();
    let stage = e.mem.u32(e.mem.u32(pass + 0x24));
    let mut texture = e.mem.u32(e.mem.u32(geometry + 0xb0));
    if texture == 0 {
        texture = if e.mem.u32(geometry + 0x20) & 0x80 != 0 {
            e.global::<u32>(TEXTURE_011F9518)
        } else {
            e.global::<u32>(TEXTURE_011F9510)
        };
    }
    e.mem.set_u32(stage + 8, texture);
    typed_call!(
        FAMILY,
        0x00e7_de90,
        crate::shader::state::set_address_modes(e, crate::word_as(stage), 3)
    );
    let own = e.mem.u32(object + 8);
    let stage = e.mem.u32(e.mem.u32(pass + 0x24) + 4);
    let texture = if own != 0 {
        own
    } else {
        e.global::<u32>(TEXTURE_011F952C)
    };
    e.mem.set_u32(stage + 8, texture);
    typed_call!(
        FAMILY,
        0x00e7_de90,
        crate::shader::state::set_address_modes(e, crate::word_as(stage), 3)
    );
    typed_call!(
        FAMILY,
        0x00bb_c610,
        clear_textures(e, Ptr::NULL, Ptr::new(pass), 2)
    );
    let second = e.mem.u32(object + 0x60);
    let second = typed_call!(
        FAMILY,
        0x00ba_5060,
        crate::shader::effect_passes::map_index(e, crate::word_as(second))
    );
    let first = e.mem.u32(object + 0x5c);
    let first = typed_call!(
        FAMILY,
        0x00ba_5060,
        crate::shader::effect_passes::map_index(e, crate::word_as(first))
    );
    typed_call!(
        FAMILY,
        0x00b9_7ff0,
        crate::shader::state::set_blend(e, crate::word_as(first), crate::word_as(second), 0)
    );
    e.vcall(this.addr(), 0x108, &args![]);
}

// Typed from 00bbdda0
pub fn bind_normal(e: &mut Engine, this: Ptr, geometry: Ptr, pass: Ptr) {
    let object = e.mem.u32(geometry.addr() + 0xdc);
    if object == 0 {
        return;
    }
    let pass = pass.addr();
    let own = e.mem.u32(object + 0x6c);
    let stage = e.mem.u32(e.mem.u32(pass + 0x24));
    let texture = if own != 0 {
        own
    } else {
        e.global::<u32>(TEXTURE_011F952C)
    };
    e.mem.set_u32(stage + 8, texture);
    typed_call!(
        FAMILY,
        0x00e7_de90,
        crate::shader::state::set_address_modes(e, crate::word_as(stage), 3)
    );
    typed_call!(
        FAMILY,
        0x00bb_c610,
        clear_textures(e, Ptr::NULL, Ptr::new(pass), 1)
    );
    e.vcall(this.addr(), 0x108, &args![]);
    let value = e.mem.u32(object + 0x70);
    typed_call!(
        FAMILY,
        0x00b9_7f20,
        crate::shader::state::set_alpha_function(e, 4, crate::word_as(value), 0)
    );
}

// Typed from 00bbde20
pub fn bind(e: &mut Engine, _this: Ptr, flag: u32, geometry: Ptr, _unused_2: u32) {
    if geometry.is_null() {
        return;
    }
    let object = e.mem.u32(geometry.addr() + 0xdc);
    if object != 0 {
        for index in 0..8u32 {
            let word = e.mem.u32(object + 0xc + 4 * index);
            e.set_global(LIGHT_01200BF8 + 4 * index, word);
        }
        for (offset, target) in [
            (0x4cu32, LIGHT_01200BE8),
            (0x50, LIGHT_01200BE8 + 4),
            (0x54, LIGHT_01200C18),
        ] {
            let word = x87_quiet_bits(e.mem.u32(object + offset));
            e.set_global(target, word);
        }
        e.set_global(LIGHT_01200C18 + 4, x87_store32(1.0));
    }
    for index in 0..8u32 {
        e.set_global(FOG_01200C28 + 4 * index, x87_store32(0.0));
    }
    if flag == 0 {
        return;
    }
    let kind = u32::from(e.global::<u8>(FOG_KIND_011F91C4));
    let fog = typed_call!(
        crate::draw::FAMILY,
        0x00b5_5520,
        crate::draw::passes::fog_property(e, crate::word_as(kind))
    );
    if fog == 0 {
        return;
    }
    let start = x87_load32(e.mem.u32(fog + 0x2c));
    let end = x87_load32(e.mem.u32(fog + 0x30));
    let power = x87_quiet_bits(e.mem.u32(fog + 0x60));
    if end == 0.0 && start == 0.0 {
        return;
    }
    let colour = [0x20u32, 0x24, 0x28].map(|offset| e.mem.u32(fog + offset));
    let words = [
        x87_store32(end),
        x87_store32(x87_sub(end, start)),
        power,
        x87_store32(0.0),
    ];
    for (index, word) in words.iter().enumerate() {
        e.set_global(
            FOG_01200C28 + 0x10 + 4 * u32::try_from(index).unwrap(),
            *word,
        );
    }
    for (index, word) in colour.iter().enumerate() {
        e.set_global(
            FOG_01200C28 + 4 * u32::try_from(index).unwrap(),
            x87_quiet_bits(*word),
        );
    }
    e.set_global(FOG_01200C28 + 0xc, x87_store32(0.0));
}

// Typed from 00bbf5a0
pub fn create_maps(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let renderer_word = base + 0x18;
    let vertex_slot = base + 0x34;
    if e.mem.u32(vertex_slot) == 0 && e.global::<u8>(VERTEX_MAP_MADE_01201F28) == 0 {
        e.set_global::<u8>(VERTEX_MAP_MADE_01201F28, 1);
        make_map_through_assign(e, vertex_slot, renderer_word, 0);
        for (words, handle) in VERTEX_PREDEFINED {
            add_predefined_entry(e, vertex_slot, &words);
            let entry = lookup_entry(e, vertex_slot, words[0]);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a5_f860,
                crate::dispatch::methods::interlocked_decrement_initialize(
                    e,
                    crate::word_as(handle),
                    crate::word_as(entry)
                )
            );
        }
        for (words, handle) in VERTEX_ENTRIES {
            add_entry(e, vertex_slot, &words);
            let entry = lookup_entry(e, vertex_slot, words[0]);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a5_f860,
                crate::dispatch::methods::interlocked_decrement_initialize(
                    e,
                    crate::word_as(handle),
                    crate::word_as(entry)
                )
            );
        }
        make_map_through_assign(e, vertex_slot, renderer_word, 0);
    }
    let pixel_slot = base + 0x30;
    if e.mem.u32(pixel_slot) == 0 {
        make_constant_map(e, pixel_slot, renderer_word, 2);
        for (words, handle) in PIXEL_ENTRIES {
            add_entry(e, pixel_slot, &words);
            let entry = lookup_entry(e, pixel_slot, words[0]);
            super::bs_shader::assign_pointer(e, handle, entry);
        }
        make_constant_map(e, pixel_slot, renderer_word, 2);
    }
    let vertex = e.mem.u32(vertex_slot);
    super::bs_shader::assign_pointer(e, base + 0x78, vertex);
    let pixel = e.mem.u32(pixel_slot);
    super::bs_shader::assign_pointer(e, base + 0x74, pixel);
    let second_vertex = base + 0x70;
    if e.mem.u32(second_vertex) == 0 {
        make_constant_map(e, second_vertex, renderer_word, 0);
        for words in SECOND_VERTEX_PREDEFINED {
            add_predefined_entry(e, second_vertex, &words);
        }
        for words in SECOND_VERTEX_ENTRIES {
            add_entry(e, second_vertex, &words);
        }
    }
    let second_pixel = base + 0x6c;
    if e.mem.u32(second_pixel) == 0 {
        make_constant_map(e, second_pixel, renderer_word, 2);
        for words in SECOND_PIXEL_ENTRIES {
            add_entry(e, second_pixel, &words);
        }
    }
}
