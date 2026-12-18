use engine_core::prelude::*;

const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;

const ADD_REFERENCE_LOCK_UNCHECKED: u32 = 0x00c9_03a0;

fn build_map(e: &mut Engine, map: u32, sources: u32) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7790, crate::havok::components::hk_cached_hash_map_hk_cached_hash_map(e, crate::word_as(map), crate::word_as(0u32)); words map, 0u32);
    let mut node = sources;
    while node != 0 {
        let name = e.mem.u32(node);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_74d0, crate::havok::strings_and_transforms::hkstringmap_native_data::hk_cached_hash_map_insert(e, crate::word_as(map), crate::word_as(name), crate::word_as(node)); words map, name, node);
        node = e.mem.u32(node + 8);
    }
}

const REMOVE_REFERENCE_LOCK_UNCHECKED: u32 = 0x00c9_03b0;

// Typed from 00cf6a00
pub fn hk_singleton_init_node_populate(e: &mut Engine, targets: u32, sources: u32) {
    // The exe's frame (`SUB ESP,0x14`, one push): 0x18 bytes, the map at +0x8 (00cf6a0e).
    e.with_stack(0x18, |e, frame| {
        let map = frame.addr() + 8;
        build_map(e, map, sources);
        let mut node = targets;
        while node != 0 {
            let name = e.mem.u32(node);
            let found = e
                .call(STRING_MAP_GET_WITH_DEFAULT, &args![map, name, 0u32])
                .u32();
            if found != 0 {
                let source_variable = e.mem.u32(found + 0xc);
                let singleton = e.mem.u32(source_variable);
                let target_variable = e.mem.u32(node + 0xc);
                e.mem.set_u32(target_variable, singleton);
                let target_variable = e.mem.u32(node + 0xc);
                if e.mem.u32(target_variable) != 0 {
                    let singleton = e.mem.u32(target_variable);
                    e.call(ADD_REFERENCE_LOCK_UNCHECKED, &args![singleton]);
                }
            }
            node = e.mem.u32(node + 8);
        }
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_77d0, crate::havok::components::hk_cached_hash_map_dtor(e, crate::word_as(map)); words map);
    });
}

// Typed from 00cf6a90
pub fn hk_singleton_init_node_depopulate(e: &mut Engine, targets: u32, sources: u32) {
    // The exe's frame (`SUB ESP,0x14`, one push): 0x18 bytes, the map at +0x8 (00cf6a9e).
    e.with_stack(0x18, |e, frame| {
        let map = frame.addr() + 8;
        build_map(e, map, sources);
        let mut node = targets;
        while node != 0 {
            let name = e.mem.u32(node);
            let found = e
                .call(STRING_MAP_GET_WITH_DEFAULT, &args![map, name, 0u32])
                .u32();
            if found != 0 {
                let variable = e.mem.u32(node + 0xc);
                if e.mem.u32(variable) != 0 {
                    let singleton = e.mem.u32(variable);
                    e.call(REMOVE_REFERENCE_LOCK_UNCHECKED, &args![singleton]);
                }
                let variable = e.mem.u32(node + 0xc);
                e.mem.set_u32(variable, 0);
            }
            node = e.mem.u32(node + 8);
        }
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_77d0, crate::havok::components::hk_cached_hash_map_dtor(e, crate::word_as(map)); words map);
    });
}
