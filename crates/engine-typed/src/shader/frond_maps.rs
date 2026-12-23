//! BSShader: frond maps.

use engine_core::prelude::*;

const WORLD_VIEW_PROJ_TRANSPOSE: u32 = 0x010a_1e50;

const AMBIENT_COLOR: u32 = 0x010a_f568;

const DIFF_COLOR_0: u32 = 0x010b_92f8;

const DIFF_COLOR_1: u32 = 0x010b_92e8;

const DIRECTRONAL_LIGHT_DIR: u32 = 0x010b_c014;

const POINT_LIGHT_POS: u32 = 0x010b_c004;

const LIGHT_RADIUS: u32 = 0x010b_bff8;

const FOG_PARAM: u32 = 0x010a_f60c;

const FOG_COLOR: u32 = 0x010a_f5e4;

const TREE_DIMMER: u32 = 0x010b_92dc;

const AMBIENT: u32 = 0x011f_a0c0;

const DIFFUSE_0: u32 = 0x011f_a0d0;

const DIFFUSE_1: u32 = 0x011f_a0e0;

const DIMMER_SWITCH: u32 = 0x011f_941e;

const CONSTANT_EMPTY_NAME: u32 = 0x0101_1584;

use super::property::make_constant_map;

use super::property::add_constant_entry;

use super::property::vector_entry;
// Typed from 00bd3000
pub fn create_maps(e: &mut Engine, this: Ptr) {
    let base = this.addr();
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
        vector_entry(AMBIENT_COLOR, 5, AMBIENT),
        vector_entry(DIFF_COLOR_0, 6, DIFFUSE_0),
        vector_entry(DIFF_COLOR_1, 7, DIFFUSE_1),
        vector_entry(DIRECTRONAL_LIGHT_DIR, 8, base + 0x98),
        vector_entry(POINT_LIGHT_POS, 9, base + 0x88),
        vector_entry(LIGHT_RADIUS, 0xa, 0x011f_a1f0u32),
        vector_entry(FOG_PARAM, 0xe, 0x011f_a280u32),
        vector_entry(FOG_COLOR, 0xf, 0x011f_a290u32),
    ];
    for words in entries {
        add_constant_entry(e, base, 0x34, words);
    }
    if e.global::<u8>(DIMMER_SWITCH) != 0 {
        add_constant_entry(
            e,
            base,
            0x34,
            [
                TREE_DIMMER,
                0x1000_0004,
                0,
                0x10,
                1,
                CONSTANT_EMPTY_NAME,
                4,
                4,
                0x011f_918cu32,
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
