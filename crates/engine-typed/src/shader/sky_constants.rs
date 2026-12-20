//! BSShader: sky constants.
use super::property::{add_constant_entry, make_constant_map};
use engine_core::prelude::*;

const PARAMS_010AFF78: u32 = 0x010a_ff78;

const WORLD_VIEW_PROJ_TRANSPOSE_010A1E50: u32 = 0x010a_1e50;

const WORLD_TRANSPOSE_010A1F08: u32 = 0x010a_1f08;

const COLOR0_010AFF70: u32 = 0x010a_ff70;

const COLOR1_010AFF68: u32 = 0x010a_ff68;

const COLOR2_010AFF60: u32 = 0x010a_ff60;

const EYEPOS_010AFF58: u32 = 0x010a_ff58;

const COLOR0_011FF910: u32 = 0x011f_f910;

const COLOR1_011FF920: u32 = 0x011f_f920;

const COLOR2_011FF930: u32 = 0x011f_f930;

const EYEPOS_011FF8C8: u32 = 0x011f_f8c8;

const CONSTANT_EMPTY_NAME_01011584: u32 = 0x0101_1584;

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
// Typed from 00b8a480
pub fn set_constants(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let empty = CONSTANT_EMPTY_NAME_01011584;
    if e.mem.u32(base + 0x30) == 0 {
        make_constant_map(e, base, 0x30, 2);
        add_constant_entry(
            e,
            base,
            0x30,
            [
                PARAMS_010AFF78,
                0x1000_0005,
                0,
                4,
                1,
                empty,
                8,
                4,
                base + 0xe8,
                0,
            ],
        );
    }
    if e.mem.u32(base + 0x34) != 0 {
        return;
    }
    make_constant_map(e, base, 0x34, 0);
    let entries = [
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
        [
            WORLD_TRANSPOSE_010A1F08,
            0x2000_0009,
            0,
            8,
            4,
            0,
            0,
            0,
            0,
            0,
        ],
        vector_entry(COLOR0_010AFF70, 4, COLOR0_011FF910),
        vector_entry(COLOR1_010AFF68, 5, COLOR1_011FF920),
        vector_entry(COLOR2_010AFF60, 6, COLOR2_011FF930),
        vector_entry(EYEPOS_010AFF58, 7, EYEPOS_011FF8C8),
        [
            PARAMS_010AFF78,
            0x1000_0004,
            0,
            0xc,
            1,
            empty,
            4,
            4,
            base + 0xe4,
            0,
        ],
    ];
    for words in entries {
        add_constant_entry(e, base, 0x34, words);
    }
}
