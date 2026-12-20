//! BSShader: tile maps.

use engine_core::prelude::*;

const EMPTY_STRING: u32 = 0x0101_1584;

const NAME_TINT_COLOR: u32 = 0x010b_b56c;

const NAME_WORLD_VIEW_PROJ_TRANSPOSE: u32 = 0x010a_1e50;

const NAME_TEX_SCROLL: u32 = 0x010b_b560;

const TINT_COLOR: u32 = 0x0120_2188;

const TEX_SCROLL: u32 = 0x0120_2198;

use super::property::make_constant_map;
// Typed from 00bcaff0
pub fn create_maps(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let pixel_map = base + 0x30;
    if e.mem.u32(pixel_map) == 0 {
        make_constant_map(e, base, 0x30, 2);
        super::property::add_constant_entry(
            e,
            base,
            0x30,
            [
                NAME_TINT_COLOR,
                0x1000_0007,
                0,
                0,
                1,
                EMPTY_STRING,
                0x10,
                4,
                TINT_COLOR,
                0,
            ],
        );
    }
    let vertex_map = base + 0x34;
    if e.mem.u32(vertex_map) == 0 {
        make_constant_map(e, base, 0x34, 0);
        super::property::add_constant_entry(
            e,
            base,
            0x34,
            [
                NAME_WORLD_VIEW_PROJ_TRANSPOSE,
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
        );
        super::property::add_constant_entry(
            e,
            base,
            0x34,
            [
                NAME_TEX_SCROLL,
                0x1000_0007,
                0,
                4,
                1,
                EMPTY_STRING,
                0x10,
                4,
                TEX_SCROLL,
                0,
            ],
        );
    }
}
