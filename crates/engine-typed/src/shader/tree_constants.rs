//! BSShader: tree constants.
use engine_core::prelude::*;

const TREE_DATA_010B932C: u32 = 0x010b_932c;

const WIND_MATRICES_010B931C: u32 = 0x010b_931c;

const EMPTY_01011584: u32 = 0x0101_1584;

const TREE_DATA_01200678: u32 = 0x0120_0678;

const WIND_MATRICES_01200688: u32 = 0x0120_0688;

// Typed from 00bb2f50
pub fn set(e: &mut Engine, map: Ptr, register: u32) {
    let map = map.addr();
    e.vcall(
        map,
        8,
        &args![
            TREE_DATA_010B932C,
            0x1000_0007u32,
            0u32,
            register,
            1u32,
            EMPTY_01011584,
            0x10u32,
            4u32,
            TREE_DATA_01200678,
            0u32
        ],
    );
    e.vcall(
        map,
        8,
        &args![
            WIND_MATRICES_010B931C,
            0x1000_0009u32,
            0u32,
            register.wrapping_add(1),
            0x10u32,
            EMPTY_01011584,
            0x100u32,
            4u32,
            WIND_MATRICES_01200688,
            0u32
        ],
    );
}
