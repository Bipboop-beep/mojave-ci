use crate::havok::object_patches::HkMapBase;
use engine_core::prelude::*;
const SMALL_SLOT_SIZE: u32 = 12;

// Typed from 00dc35e0
pub fn the_first_used_slot_is_found_from_the_start(e: &mut Engine, this: Ptr<HkMapBase>) -> i32 {
    let last = e.get(this, HkMapBase::m_hashMod);
    let mut index = 0i32;
    if last >= 0 {
        let table = e.get(this, HkMapBase::m_elem);
        loop {
            let slot = table.wrapping_add((index as u32).wrapping_mul(SMALL_SLOT_SIZE));
            if e.mem.u32(slot) != 0xffff_ffff {
                break;
            }
            index += 1;
            if index > last {
                break;
            }
        }
    }
    index
}
