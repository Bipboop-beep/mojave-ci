use super::HkCachedHashMap;
use crate::havok::strings_and_transforms::hkstringmap_dispatch::word_address;
use engine_core::prelude::*;
const EMPTY: u32 = 0xffff_ffff;

// Typed from 00d87760
pub fn hk_cached_hash_map_clear(e: &mut Engine, this: Ptr<HkCachedHashMap>) {
    let mut index = 0i32;
    let mut limit = e.get(this, HkCachedHashMap::m_hashMod).wrapping_add(1);
    if limit > 0 {
        loop {
            let address = word_address(e, this, index as u32);
            e.mem.set_u32(address, EMPTY);
            limit = e.get(this, HkCachedHashMap::m_hashMod).wrapping_add(1);
            index = index.wrapping_add(1);
            if index >= limit {
                break;
            }
        }
    }
    e.set(this, HkCachedHashMap::m_numElems, 0);
}
