//! BSShader: sky constants.
use super::property::{add_constant_entry, make_constant_map};
use engine_core::prelude::*;

const PARAMS: u32 = 0x010a_ff78;

const WORLD_VIEW_PROJ_TRANSPOSE: u32 = 0x010a_1e50;

const WORLD_TRANSPOSE: u32 = 0x010a_1f08;

const COLOR0: u32 = 0x010a_ff70;

const COLOR1: u32 = 0x010a_ff68;

const COLOR2: u32 = 0x010a_ff60;

const EYEPOS: u32 = 0x010a_ff58;

const CONSTANT_EMPTY_NAME: u32 = 0x0101_1584;

use super::property::vector_entry;
// Typed from 00b8a480
pub fn set_constants(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let empty = CONSTANT_EMPTY_NAME;
    if e.mem.u32(base + 0x30) == 0 {
        make_constant_map(e, base, 0x30, 2);
        add_constant_entry(
            e,
            base,
            0x30,
            [PARAMS, 0x1000_0005, 0, 4, 1, empty, 8, 4, base + 0xe8, 0],
        );
    }
    if e.mem.u32(base + 0x34) != 0 {
        return;
    }
    make_constant_map(e, base, 0x34, 0);
    let entries = [
        [
            WORLD_VIEW_PROJ_TRANSPOSE,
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
        [WORLD_TRANSPOSE, 0x2000_0009, 0, 8, 4, 0, 0, 0, 0, 0],
        vector_entry(COLOR0, 4, 0x011f_f910u32),
        vector_entry(COLOR1, 5, 0x011f_f920u32),
        vector_entry(COLOR2, 6, 0x011f_f930u32),
        vector_entry(EYEPOS, 7, 0x011f_f8c8u32),
        [PARAMS, 0x1000_0004, 0, 0xc, 1, empty, 4, 4, base + 0xe4, 0],
    ];
    for words in entries {
        add_constant_entry(e, base, 0x34, words);
    }
}
