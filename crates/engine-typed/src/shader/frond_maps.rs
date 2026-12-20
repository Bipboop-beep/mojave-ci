//! BSShader: frond maps.

use engine_core::prelude::*;

const WORLD_VIEW_PROJ_TRANSPOSE_010A1E50: u32 = 0x010a_1e50;

const AMBIENT_COLOR_010AF568: u32 = 0x010a_f568;

const DIFF_COLOR_0_010B92F8: u32 = 0x010b_92f8;

const DIFF_COLOR_1_010B92E8: u32 = 0x010b_92e8;

const DIRECTRONAL_LIGHT_DIR_010BC014: u32 = 0x010b_c014;

const POINT_LIGHT_POS_010BC004: u32 = 0x010b_c004;

const LIGHT_RADIUS_010BBFF8: u32 = 0x010b_bff8;

const FOG_PARAM_010AF60C: u32 = 0x010a_f60c;

const FOG_COLOR_010AF5E4: u32 = 0x010a_f5e4;

const TREE_DIMMER_010B92DC: u32 = 0x010b_92dc;

const AMBIENT_011FA0C0: u32 = 0x011f_a0c0;

const DIFFUSE_0_011FA0D0: u32 = 0x011f_a0d0;

const DIFFUSE_1_011FA0E0: u32 = 0x011f_a0e0;

const LIGHT_RADIUS_011FA1F0: u32 = 0x011f_a1f0;

const FOG_PARAM_011FA280: u32 = 0x011f_a280;

const FOG_COLOR_011FA290: u32 = 0x011f_a290;

const TREE_DIMMER_011F918C: u32 = 0x011f_918c;

const DIMMER_SWITCH_011F941E: u32 = 0x011f_941e;

const CONSTANT_EMPTY_NAME_01011584: u32 = 0x0101_1584;

use super::property::make_constant_map;

use super::property::add_constant_entry;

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
// Typed from 00bd3000
pub fn create_maps(e: &mut Engine, this: Ptr) {
    let base = this.addr();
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
        vector_entry(AMBIENT_COLOR_010AF568, 5, AMBIENT_011FA0C0),
        vector_entry(DIFF_COLOR_0_010B92F8, 6, DIFFUSE_0_011FA0D0),
        vector_entry(DIFF_COLOR_1_010B92E8, 7, DIFFUSE_1_011FA0E0),
        vector_entry(DIRECTRONAL_LIGHT_DIR_010BC014, 8, base + 0x98),
        vector_entry(POINT_LIGHT_POS_010BC004, 9, base + 0x88),
        vector_entry(LIGHT_RADIUS_010BBFF8, 0xa, LIGHT_RADIUS_011FA1F0),
        vector_entry(FOG_PARAM_010AF60C, 0xe, FOG_PARAM_011FA280),
        vector_entry(FOG_COLOR_010AF5E4, 0xf, FOG_COLOR_011FA290),
    ];
    for words in entries {
        add_constant_entry(e, base, 0x34, words);
    }
    if e.global::<u8>(DIMMER_SWITCH_011F941E) != 0 {
        add_constant_entry(
            e,
            base,
            0x34,
            [
                TREE_DIMMER_010B92DC,
                0x1000_0004,
                0,
                0x10,
                1,
                CONSTANT_EMPTY_NAME_01011584,
                4,
                4,
                TREE_DIMMER_011F918C,
                0,
            ],
        );
    }
    let map = e.mem.u32(base + 0x34);
    typed_call!(
        super::FAMILY,
        0x00bb_2f50,
        super::tree_constants::set(e, Ptr::new(map), 0x11)
    );
}
