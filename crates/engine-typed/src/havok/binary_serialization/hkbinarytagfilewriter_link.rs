use super::HkMapBase;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HASH_MULTIPLIER: u32 = 0x9e37_79b1;

const SLOT_SIZE: u32 = 12;

const NOT_OWNED: u32 = 0x8000_0000;

// Typed from 00dbe810
pub fn insert_grows_the_empty_table_and_replaces_equal_keys(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    allocator: Ptr,
    key_low: u32,
    key_high: u32,
    value: u32,
) {
    let count = (e.get(this, HkMapBase::m_numElems) & 0x7fff_ffff) as i32;
    let hash_mod = e.get(this, HkMapBase::m_hashMod);
    if count.wrapping_add(count) > hash_mod {
        let slots = hash_mod.wrapping_add(hash_mod).wrapping_add(2);
        typed_call!(FAMILY,0x00db_ec60, crate::havok::binary_serialization::hkbinarytagfilewriter_link::resize_moves_every_element_and_frees_the_old_table(e, this.cast(), allocator, slots));
    }
    let mask = e.get(this, HkMapBase::m_hashMod) as u32;
    let table = e.get(this, HkMapBase::m_elem);
    let mut slot = (key_low >> 4).wrapping_mul(HASH_MULTIPLIER) & mask;
    let mut added = 1u32;
    loop {
        let address = table.wrapping_add(slot.wrapping_mul(SLOT_SIZE));
        if e.mem.u32(address) == 0 {
            break;
        }
        if e.mem.u32(address) == key_low && e.mem.u32(address + 4) == key_high {
            added = 0;
            break;
        }
        slot = slot.wrapping_add(1) & mask;
    }
    let count_word = e.get(this, HkMapBase::m_numElems);
    e.set(this, HkMapBase::m_numElems, count_word.wrapping_add(added));
    let address = table.wrapping_add(slot.wrapping_mul(SLOT_SIZE));
    e.mem.set_u32(address, key_low);
    e.mem.set_u32(address + 4, key_high);
    e.mem.set_u32(address + 8, value);
}

// Typed from 00dbec60
pub fn resize_moves_every_element_and_frees_the_old_table(
    e: &mut Engine,
    this: Ptr<HkMapBase>,
    allocator: Ptr,
    slots: i32,
) {
    let slots = if slots > 8 { slots } else { 8 };
    let flags = e.get(this, HkMapBase::m_numElems) & NOT_OWNED;
    let old_table = e.get(this, HkMapBase::m_elem);
    let old_slots = e.get(this, HkMapBase::m_hashMod).wrapping_add(1);
    let bytes = (slots as u32).wrapping_mul(SLOT_SIZE);
    let table = e.vcall(allocator.addr(), 4, &args![bytes]).u32();
    e.set(this, HkMapBase::m_elem, table);
    for index in 0..slots as u32 {
        let table = e.get(this, HkMapBase::m_elem);
        e.mem
            .set_u32(table.wrapping_add(index.wrapping_mul(SLOT_SIZE)), 0);
    }
    e.set(this, HkMapBase::m_numElems, 0);
    e.set(this, HkMapBase::m_hashMod, slots.wrapping_sub(1));
    for index in 0..old_slots.max(0) as u32 {
        let slot = old_table.wrapping_add(index.wrapping_mul(SLOT_SIZE));
        if e.mem.u32(slot) != 0 {
            let (low, high, value) = (e.mem.u32(slot), e.mem.u32(slot + 4), e.mem.u32(slot + 8));
            typed_call!(FAMILY,0x00db_e810, crate::havok::binary_serialization::hkbinarytagfilewriter_link::insert_grows_the_empty_table_and_replaces_equal_keys(e, this.cast(), allocator, low, high, value));
        }
    }
    if flags == 0 {
        e.vcall(
            allocator.addr(),
            8,
            &args![old_table, (old_slots as u32).wrapping_mul(SLOT_SIZE)],
        );
    }
}
