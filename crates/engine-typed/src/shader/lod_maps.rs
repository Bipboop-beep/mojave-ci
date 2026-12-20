//! BSShader: lod maps.

use engine_core::prelude::*;

const WORLD_VIEW_PROJ_TRANSPOSE_010A1E50: u32 = 0x010a_1e50;

const DIFFUSE_LIGHT_DIRECTION_010B9C00: u32 = 0x010b_9c00;

const DIFFUSE_LIGHT_COLOR_010B9BEC: u32 = 0x010b_9bec;

const AMBIENT_COLOR_010B8FE4: u32 = 0x010b_8fe4;

const EYE_VECTOR_010BC3CC: u32 = 0x010b_c3cc;

const EYE_RIGHT_VECTOR_010BC3B8: u32 = 0x010b_c3b8;

const ALPHA_PARAM_PARAM_010BC3A4: u32 = 0x010b_c3a4;

const FOG_PARAM_010B8C54: u32 = 0x010b_8c54;

const FOG_COLOR_010B8C48: u32 = 0x010b_8c48;

const INSTANCE_DATA_010B8C24: u32 = 0x010b_8c24;

const ALPHA_TEST_REF_010B8BEC: u32 = 0x010b_8bec;

const ALPHA_PARAM_011AD860: u32 = 0x011a_d860;

const FOG_PARAM_011FA280: u32 = 0x011f_a280;

const FOG_COLOR_011FA290: u32 = 0x011f_a290;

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
// Typed from 00bd5a60
pub fn create_maps(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 0x34) == 0 {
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
            vector_entry(DIFFUSE_LIGHT_DIRECTION_010B9C00, 4, base + 0xb0),
            vector_entry(DIFFUSE_LIGHT_COLOR_010B9BEC, 5, base + 0xc0),
            vector_entry(AMBIENT_COLOR_010B8FE4, 0xd, base + 0xa0),
            vector_entry(EYE_VECTOR_010BC3CC, 0xe, base + 0xe0),
            vector_entry(EYE_RIGHT_VECTOR_010BC3B8, 9, base + 0xf0),
            vector_entry(ALPHA_PARAM_PARAM_010BC3A4, 0xc, ALPHA_PARAM_011AD860),
            vector_entry(FOG_PARAM_010B8C54, 0xb, FOG_PARAM_011FA280),
            vector_entry(FOG_COLOR_010B8C48, 0xa, FOG_COLOR_011FA290),
        ];
        for words in entries {
            add_constant_entry(e, base, 0x34, words);
        }
        let count = u32::from(e.mem.u16(base + 0x9c));
        let instances = e.mem.u32(base + 0x94);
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
                CONSTANT_EMPTY_NAME_01011584,
                count << 4,
                4,
                instances,
                0,
            ],
        );
        let map = e.mem.u32(base + 0x34);
        let entry = e.vcall(map, 0x70, &args![INSTANCE_DATA_010B8C24]).u32();
        e.mem.set_u32(base + 0x98, entry);
    }
    if e.mem.u32(base + 0x30) == 0 {
        make_constant_map(e, base, 0x30, 2);
        add_constant_entry(
            e,
            base,
            0x30,
            vector_entry(ALPHA_TEST_REF_010B8BEC, 3, base + 0xd0),
        );
    }
}
