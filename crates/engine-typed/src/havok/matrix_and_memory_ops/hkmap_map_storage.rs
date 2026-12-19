use super::HkMapBase;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const EMPTY: u32 = 0xffff_ffff;

fn hash(key_low: u32) -> u32 {
    (key_low >> 4).wrapping_mul(HASH_MULTIPLIER)
}

const HASH_MULTIPLIER: u32 = 0x9e37_79b1;

const NOT_OWNED: u32 = 0x8000_0000;

const SLOT_SHIFT_32: u32 = 3;

// Typed from 00cb1870
pub fn hk_map_base_u32_insert(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    allocator: Ptr,
    key: u32,
    value: u32,
) {
    let count = (e.get(this, HkMapBase::m_numElems) & 0x7fff_ffff) as i32;
    let mask = e.get(this, HkMapBase::m_hashMod);
    if count.wrapping_add(count) > mask {
        let slots = mask.wrapping_add(mask).wrapping_add(2);
        typed_call!(
            FAMILY,
            0x00cb_1ac0,
            crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_resize_table(
                e,
                this.cast(),
                allocator,
                slots
            )
        );
    }
    let mask = e.get(this, HkMapBase::m_hashMod) as u32;
    let slots = e.get(this, HkMapBase::m_elem);
    let mut slot = hash(key) & mask;
    let mut added = 1u32;
    if e.mem.u32(slots.wrapping_add(slot.wrapping_mul(8))) != EMPTY {
        loop {
            if e.mem.u32(slots.wrapping_add(slot.wrapping_mul(8))) == key {
                added = 0;
                break;
            }
            slot = slot.wrapping_add(1) & mask;
            if e.mem.u32(slots.wrapping_add(slot.wrapping_mul(8))) == EMPTY {
                break;
            }
        }
    }
    let count_word = e.get(this, HkMapBase::m_numElems);
    e.set(this, HkMapBase::m_numElems, count_word.wrapping_add(added));
    e.mem.set_u32(slots.wrapping_add(slot.wrapping_mul(8)), key);
    let slots = e.get(this, HkMapBase::m_elem);
    e.mem
        .set_u32(slots.wrapping_add(slot.wrapping_mul(8)) + 4, value);
}

// Typed from 00cb1ac0
pub fn hk_map_base_u32_resize_table(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    allocator: Ptr,
    slots: i32,
) {
    let slots = if slots > 8 { slots } else { 8 };
    let was_not_owned = e.get(this, HkMapBase::m_numElems) & NOT_OWNED;
    let old_storage = e.get(this, HkMapBase::m_elem);
    let old_slots = e.get(this, HkMapBase::m_hashMod).wrapping_add(1);
    let storage = e
        .vcall(allocator.addr(), 4, &args![(slots as u32) << SLOT_SHIFT_32])
        .u32();
    e.set(this, HkMapBase::m_elem, storage);
    let mut slot = 0i32;
    if slots > 0 {
        loop {
            let storage = e.get(this, HkMapBase::m_elem);
            e.mem
                .set_u32(storage.wrapping_add((slot as u32).wrapping_mul(8)), EMPTY);
            slot += 1;
            if slot >= slots {
                break;
            }
        }
    }
    e.set(this, HkMapBase::m_hashMod, slots.wrapping_sub(1));
    e.set(this, HkMapBase::m_numElems, 0);
    let mut old = 0i32;
    if old_slots > 0 {
        loop {
            let address = old_storage.wrapping_add((old as u32).wrapping_mul(8));
            let key = e.mem.u32(address);
            if key != EMPTY {
                let value = e.mem.u32(address + 4);
                typed_call!(
                    FAMILY,
                    0x00cb_1870,
                    crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(
                        e,
                        this.cast(),
                        allocator,
                        key,
                        value
                    )
                );
            }
            old += 1;
            if old >= old_slots {
                break;
            }
        }
    }
    if was_not_owned == 0 {
        e.vcall(
            allocator.addr(),
            8,
            &args![old_storage, (old_slots as u32) << SLOT_SHIFT_32],
        );
    }
}
