use crate::havok::object_patches::HkMapBase;
use engine_core::prelude::*;
const SMALL_SLOT_SIZE: u32 = 12;

const NOT_OWNED: u32 = 0x8000_0000;

// Typed from 00dc38f0
pub fn the_small_map_inserts_looks_up_clears_and_resizes(e: &mut Engine, this: Ptr<HkMapBase>) {
    let slots = e.get(this, HkMapBase::m_hashMod).wrapping_add(1);
    let mut offset = 0u32;
    for _ in 0..slots.max(0) {
        let table = e.get(this, HkMapBase::m_elem);
        e.mem.set_u32(table.wrapping_add(offset), 0xffff_ffff);
        offset = offset.wrapping_add(SMALL_SLOT_SIZE);
    }
    let count_word = e.get(this, HkMapBase::m_numElems);
    e.set(this, HkMapBase::m_numElems, count_word & NOT_OWNED);
}
