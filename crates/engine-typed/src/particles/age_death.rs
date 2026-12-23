//! `NiPSysAgeDeathModifier` lifecycle, cloning, streaming and viewer strings.

use super::shared::{push_viewer_class_name, push_viewer_string, stream_read, stream_write};
use super::{modifier_base, NiPSysAgeDeathModifier, FAMILY};
use crate::nimain::helpers::{ni_new, ni_sized_delete, viewer_bool_raw, viewer_str};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `NiPSysAgeDeathModifier` vtable, size, RTTI record and viewer labels.
const VTABLE: u32 = 0x010c_0304;
const OBJECT_SIZE: u32 = 0x20;
const RTTI: u32 = 0x0120_2798;
const SPAWN_ON_DEATH_NAME: u32 = 0x010c_03b8;
const SPAWN_MODIFIER_NAME: u32 = 0x010c_03a8;
const NONE_TEXT: u32 = 0x0102_909c;

/// Vtable slots for `NiStream::SaveLinkID` (+0x30) and `NiObject::IsEqual` (+0x5c).
const SAVE_LINK_ID_SLOT: u32 = 0x30;
const IS_EQUAL_SLOT: u32 = 0x5c;
const MODIFIER_NAME_OFFSET: u32 = 0x08;

// Typed from 00c28b60
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x00c3_1670,
        modifier_base::register_streamables(e, Ptr::new(this.addr()), stream)
    )
}

// Typed from 00c2efe0
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c2ef60
pub fn link_object(e: &mut Engine, this: Ptr<NiPSysAgeDeathModifier>, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1650,
        modifier_base::link_object(e, Ptr::new(this.addr()), stream)
    );
    let spawner = typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3430,
        crate::nimain::stream::get_object_from_link_id(e, stream.cast())
    );
    e.set(this, NiPSysAgeDeathModifier::m_pkSpawnModifier, spawner);
}

// Typed from 00c2eff0
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiPSysAgeDeathModifier>,
    flags: u32,
) -> Ptr<NiPSysAgeDeathModifier> {
    typed_call!(
        FAMILY,
        0x00c3_1750,
        modifier_base::destruct(e, Ptr::new(this.addr()))
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), OBJECT_SIZE);
    }
    this
}

// Typed from 00c2f150
pub fn create_clone(
    e: &mut Engine,
    this: Ptr<NiPSysAgeDeathModifier>,
    process: Ptr,
) -> Ptr<NiPSysAgeDeathModifier> {
    let clone = Ptr::<NiPSysAgeDeathModifier>::new(ni_new(e, OBJECT_SIZE));
    if !clone.is_null() {
        typed_call!(
            FAMILY,
            0x00c3_1720,
            modifier_base::construct(e, Ptr::new(clone.addr()))
        );
        e.mem.set_u32(clone.addr(), VTABLE);
        e.set(clone, NiPSysAgeDeathModifier::m_bSpawnOnDeath, 0);
        e.set(clone, NiPSysAgeDeathModifier::m_pkSpawnModifier, 0);
    }
    typed_call!(
        FAMILY,
        0x00c3_1780,
        modifier_base::copy_members(e, Ptr::new(this.addr()), Ptr::new(clone.addr()), process)
    );
    let spawn = e.get(this, NiPSysAgeDeathModifier::m_bSpawnOnDeath);
    e.set(clone, NiPSysAgeDeathModifier::m_bSpawnOnDeath, spawn);
    clone
}

// Typed from 00c2f1a0
pub fn process_clone(e: &mut Engine, this: Ptr<NiPSysAgeDeathModifier>, process: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_17e0,
        modifier_base::process_clone(e, Ptr::new(this.addr()), process)
    );
    e.with_stack(4, |e, slot| {
        let map = e.mem.u32(process.addr());
        e.mem.set_u32(slot.addr(), 0);
        engine_core::typed_call!(crate::animation::FAMILY, 0x00a5_3c30, crate::animation::sequence_map::pointer_map_get_at(e, crate::word_as(map), crate::word_as(this), crate::word_as(slot)));
        let clone = Ptr::<NiPSysAgeDeathModifier>::new(e.mem.u32(slot.addr()));
        let spawner = e.get(this, NiPSysAgeDeathModifier::m_pkSpawnModifier);
        if spawner == 0 {
            return;
        }
        let map = e.mem.u32(process.addr());
        if engine_core::typed_call!(crate::animation::FAMILY, 0x00a5_3c30, crate::animation::sequence_map::pointer_map_get_at(e, crate::word_as(map), crate::word_as(spawner), crate::word_as(slot)); registers map, spawner, slot).bool() {
            let spawner_clone = e.mem.u32(slot.addr());
            e.set(
                clone,
                NiPSysAgeDeathModifier::m_pkSpawnModifier,
                spawner_clone,
            );
            return;
        }
        let spawner = e.get(this, NiPSysAgeDeathModifier::m_pkSpawnModifier);
        e.set(clone, NiPSysAgeDeathModifier::m_pkSpawnModifier, spawner);
    });
}

// Typed from 00c2f200
pub fn load_binary(e: &mut Engine, this: Ptr<NiPSysAgeDeathModifier>, stream: Ptr) {
    let stream_addr = stream.addr();
    typed_call!(
        FAMILY,
        0x00c3_18b0,
        modifier_base::load_binary(e, Ptr::new(this.addr()), stream)
    );
    e.with_stack(8, |e, frame| {
        let size_local = frame.addr();
        let argument_slot = frame.addr() + 4;
        e.mem.set_u32(argument_slot, stream_addr);
        stream_read(e, stream_addr, argument_slot, 1, 1, size_local);
        let spawn = u8::from(e.mem.u8(argument_slot) != 0);
        e.set(this, NiPSysAgeDeathModifier::m_bSpawnOnDeath, spawn);
    });
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_45b0,
        crate::nimain::stream::read_link_id(e, Ptr::new(stream_addr))
    );
}

// Typed from 00c2ef80
pub fn is_equal(
    e: &mut Engine,
    this: Ptr<NiPSysAgeDeathModifier>,
    other: Ptr<NiPSysAgeDeathModifier>,
) -> bool {
    if !typed_call!(
        FAMILY,
        0x00c3_1830,
        modifier_base::is_equal(e, Ptr::new(this.addr()), Ptr::new(other.addr()))
    ) {
        return false;
    }
    if e.get(other, NiPSysAgeDeathModifier::m_bSpawnOnDeath)
        != e.get(this, NiPSysAgeDeathModifier::m_bSpawnOnDeath)
    {
        return false;
    }
    let theirs = e.get(other, NiPSysAgeDeathModifier::m_pkSpawnModifier);
    let mine_set = e.get(this, NiPSysAgeDeathModifier::m_pkSpawnModifier) != 0;
    if (theirs != 0) != mine_set {
        return false;
    }
    if theirs == 0 {
        return true;
    }
    let mine = e.get(this, NiPSysAgeDeathModifier::m_pkSpawnModifier);
    if mine == 0 {
        return true;
    }
    e.vcall(theirs, IS_EQUAL_SLOT, &args![mine]).bool()
}

// Typed from 00c2f260
pub fn save_binary(e: &mut Engine, this: Ptr<NiPSysAgeDeathModifier>, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1950,
        modifier_base::save_binary(e, Ptr::new(this.addr()), stream)
    );
    e.with_stack(8, |e, frame| {
        let (size_slot, argument_slot) = (frame.addr(), frame.addr() + 4);
        let flag = e.get(this, NiPSysAgeDeathModifier::m_bSpawnOnDeath);
        e.mem.set_u32(argument_slot, stream.addr());
        e.mem.set_u8(argument_slot, flag);
        stream_write(e, stream.addr(), argument_slot, 1, size_slot);
    });
    let spawn = e.get(this, NiPSysAgeDeathModifier::m_pkSpawnModifier);
    e.vcall(stream.addr(), SAVE_LINK_ID_SLOT, &args![spawn]);
}

// Typed from 00c2f2c0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr<NiPSysAgeDeathModifier>, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_19e0,
        modifier_base::get_viewer_strings(e, Ptr::new(this.addr()), strings)
    );
    push_viewer_class_name(e, strings, RTTI);
    let flag = e.get(this, NiPSysAgeDeathModifier::m_bSpawnOnDeath);
    let text = viewer_bool_raw(e, SPAWN_ON_DEATH_NAME, flag);
    push_viewer_string(e, strings, text);
    let spawn = e.get(this, NiPSysAgeDeathModifier::m_pkSpawnModifier);
    let spawn_name = if spawn != 0 {
        e.mem.u32(spawn.wrapping_add(MODIFIER_NAME_OFFSET))
    } else {
        NONE_TEXT
    };
    let text = viewer_str(e, SPAWN_MODIFIER_NAME, Ptr::new(spawn_name));
    push_viewer_string(e, strings, text);
}
