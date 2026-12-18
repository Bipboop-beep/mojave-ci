use super::HkCachedHashMap;
use engine_core::prelude::*;
const EMPTY: u32 = 0xffff_ffff;

pub(in crate::havok) fn word_address(e: &Engine, this: Ptr<HkCachedHashMap>, index: u32) -> u32 {
    e.get(this, HkCachedHashMap::m_elem)
        .wrapping_add(index.wrapping_mul(4))
}

// Typed from 00d87410
pub fn hk_cached_hash_map_get_iterator(e: &mut Engine, this: Ptr<HkCachedHashMap>) -> i32 {
    let hash_mod = e.get(this, HkCachedHashMap::m_hashMod);
    let mut index = 0i32;
    if hash_mod < 0 {
        return index;
    }
    loop {
        if e.mem.u32(word_address(e, this, index as u32)) != EMPTY {
            return index;
        }
        index += 1;
        if index > hash_mod {
            return index;
        }
    }
}

// Typed from 00d87480
pub fn hk_cached_hash_map_get_next(e: &mut Engine, this: Ptr<HkCachedHashMap>, index: i32) -> i32 {
    let hash_mod = e.get(this, HkCachedHashMap::m_hashMod);
    let mut next = index.wrapping_add(1);
    if next > hash_mod {
        return next;
    }
    loop {
        if e.mem.u32(word_address(e, this, next as u32)) != EMPTY {
            return next;
        }
        next = next.wrapping_add(1);
        if next > hash_mod {
            return next;
        }
    }
}
