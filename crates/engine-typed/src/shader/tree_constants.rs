//! BSShader: tree constants.
use engine_core::prelude::*;

const TREE_DATA: u32 = 0x010b_932c;

const WIND_MATRICES: u32 = 0x010b_931c;

const EMPTY: u32 = 0x0101_1584;

// Typed from 00bb2f50
pub fn set(e: &mut Engine, map: Ptr, register: u32) {
    let map = map.addr();
    e.vcall(
        map,
        8,
        &args![
            TREE_DATA,
            0x1000_0007u32,
            0u32,
            register,
            1u32,
            EMPTY,
            0x10u32,
            4u32,
            0x0120_0678u32,
            0u32
        ],
    );
    e.vcall(
        map,
        8,
        &args![
            WIND_MATRICES,
            0x1000_0009u32,
            0u32,
            register.wrapping_add(1),
            0x10u32,
            EMPTY,
            0x100u32,
            4u32,
            0x0120_0688u32,
            0u32
        ],
    );
}
