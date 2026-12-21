//! BSShader: lod maps.

use engine_core::prelude::*;

const WORLD_VIEW_PROJ_TRANSPOSE: u32 = 0x010a_1e50;

const DIFFUSE_LIGHT_DIRECTION: u32 = 0x010b_9c00;

const DIFFUSE_LIGHT_COLOR: u32 = 0x010b_9bec;

const AMBIENT_COLOR: u32 = 0x010b_8fe4;

const EYE_VECTOR: u32 = 0x010b_c3cc;

const EYE_RIGHT_VECTOR: u32 = 0x010b_c3b8;

const ALPHA_PARAM_PARAM: u32 = 0x010b_c3a4;

const FOG_PARAM: u32 = 0x010b_8c54;

const FOG_COLOR: u32 = 0x010b_8c48;

const INSTANCE_DATA: u32 = 0x010b_8c24;

const ALPHA_TEST_REF: u32 = 0x010b_8bec;

const ALPHA_PARAM: u32 = 0x011a_d860;

const CONSTANT_EMPTY_NAME: u32 = 0x0101_1584;

use super::property::make_constant_map;

use super::property::add_constant_entry;

use super::property::vector_entry;
// Typed from 00bd5a60
pub fn create_maps(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 0x34) == 0 {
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
            vector_entry(DIFFUSE_LIGHT_DIRECTION, 4, base + 0xb0),
            vector_entry(DIFFUSE_LIGHT_COLOR, 5, base + 0xc0),
            vector_entry(AMBIENT_COLOR, 0xd, base + 0xa0),
            vector_entry(EYE_VECTOR, 0xe, base + 0xe0),
            vector_entry(EYE_RIGHT_VECTOR, 9, base + 0xf0),
            vector_entry(ALPHA_PARAM_PARAM, 0xc, ALPHA_PARAM),
            vector_entry(FOG_PARAM, 0xb, 0x011f_a280u32),
            vector_entry(FOG_COLOR, 0xa, 0x011f_a290u32),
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
                INSTANCE_DATA,
                0x1000_0009,
                0,
                0x14,
                count,
                CONSTANT_EMPTY_NAME,
                count << 4,
                4,
                instances,
                0,
            ],
        );
        let map = e.mem.u32(base + 0x34);
        let entry = e.vcall(map, 0x70, &args![INSTANCE_DATA]).u32();
        e.mem.set_u32(base + 0x98, entry);
    }
    if e.mem.u32(base + 0x30) == 0 {
        make_constant_map(e, base, 0x30, 2);
        add_constant_entry(e, base, 0x30, vector_entry(ALPHA_TEST_REF, 3, base + 0xd0));
    }
}
