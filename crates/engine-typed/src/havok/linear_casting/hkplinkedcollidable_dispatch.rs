use super::HkpLinkedCollidable;
use crate::havok::box_contacts::HkArrayBase;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENTRY_COMPARISON: u32 = 0x00d0_81f0;

const MOTION_FIXED: u8 = 5;

const OWNER_MOTION_TYPE: u32 = 0xe8;

// Typed from 00d08210
pub fn hkp_linked_collidable_sort_entries(e: &mut Engine, this: Ptr<HkpLinkedCollidable>) {
    let entries = this.at(HkpLinkedCollidable::m_collisionEntries);
    let size = e.get(entries, HkArrayBase::m_size);
    if size > 1 {
        let data = e.get(entries, HkArrayBase::m_data);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_4200, crate::havok::multi_shape::hkpmultithreadedsimulation_scene::hk_algorithm_quick_sort_recursive_hkp_typed_broad_phase_handle_pair(e,crate::word_as(data),crate::word_as(0i32),crate::word_as(size - 1),crate::word_as(ENTRY_COMPARISON)));
    }
    let mut index = 0i32;
    while index < e.get(entries, HkArrayBase::m_size) {
        let data = e.get(entries, HkArrayBase::m_data);
        let entry = e
            .mem
            .u32(data.addr().wrapping_add((index as u32).wrapping_mul(8)));
        let second = e.mem.u32(entry + 0x14);
        let word = 4 + 2 * u32::from(this.addr() == second);
        e.mem.set_u16(
            entry + word,
            u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]]),
        );
        index += 1;
    }
}

// Typed from 00d08260
pub fn hkp_linked_collidable_get_collision_entries_sorted(
    e: &mut Engine,
    this: Ptr<HkpLinkedCollidable>,
    out: Ptr<HkArrayBase>,
) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let entries = this.at(HkpLinkedCollidable::m_collisionEntries);
    let count = e.get(entries, HkArrayBase::m_size);
    let mut existing = e.get(out, HkArrayBase::m_size);
    let allocator = e.mem.u32(router + 0x10);
    if count <= existing {
        existing = count;
    }
    let capacity = (e.get(out, HkArrayBase::m_capacityAndFlags) & 0x3fff_ffff) as i32;
    if capacity < count {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if count < doubled { doubled } else { count };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(e, Ptr::new(allocator), out.cast(), wanted, 8i32)
        );
    }
    let source = e.get(entries, HkArrayBase::m_data).addr();
    let destination = e.get(out, HkArrayBase::m_data).addr();
    // The entries already in `out` are overwritten, the rest are constructed in place.
    for index in 0..existing as u32 {
        let from = source.wrapping_add(index * 8);
        let to = destination.wrapping_add(index * 8);
        let first = e.mem.u32(from);
        e.mem.set_u32(to, first);
        let second = e.mem.u32(from + 4);
        e.mem.set_u32(to + 4, second);
    }
    for index in existing.max(0) as u32..count.max(0) as u32 {
        let from = source.wrapping_add(index * 8);
        let to = destination.wrapping_add(index * 8);
        if to != 0 {
            let first = e.mem.u32(from);
            e.mem.set_u32(to, first);
            let second = e.mem.u32(from + 4);
            e.mem.set_u32(to + 4, second);
        }
    }
    e.set(out, HkArrayBase::m_size, count);
    let owner_offset = e.get(this, HkpLinkedCollidable::m_ownerOffset);
    let owner = this.addr().wrapping_add(owner_offset as i32 as u32);
    if e.mem.u8(owner + OWNER_MOTION_TYPE) == MOTION_FIXED && count > 1 {
        let data = e.get(out, HkArrayBase::m_data);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_4200, crate::havok::multi_shape::hkpmultithreadedsimulation_scene::hk_algorithm_quick_sort_recursive_hkp_typed_broad_phase_handle_pair(e,crate::word_as(data),crate::word_as(0i32),crate::word_as(count - 1),crate::word_as(ENTRY_COMPARISON)));
    }
}
