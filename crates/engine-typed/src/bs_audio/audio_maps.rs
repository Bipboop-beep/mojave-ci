//! `BSAudio/run_00ae91f0` (Xbox PDB source unit), subsystem `BSAudio`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! A run of unoptimised helpers next to `BSGameSound`: a hash map's
//! remove-all, a smart-pointer release, and `BSGameSound`'s constructor and
//! destructor bodies.

use engine_core::prelude::*;
use engine_core::types::{NiRefObject, NiTPointerList, NiTPointerMap};

/// `InterlockedDecrement` (KERNEL32 import slot).
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// `BSGameSound`'s vtable.
const BS_GAME_SOUND_VTABLE: u32 = 0x010a_3964;
/// `BSGameSound::QueuedMessages` (Xbox PDB): an `NiTPointerList` at +0x18C.
const QUEUED_MESSAGES: u32 = 0x18c;

// Typed from 00ae91f0
/// Unlink all bucket chains and discard their entries.
pub fn fn_00ae91f0(e: &mut Engine, this: Ptr<NiTPointerMap>) {
    let mut bucket = 0u32;
    while bucket < e.get(this, NiTPointerMap::m_uiHashSize) {
        loop {
            let slot = e
                .get(this, NiTPointerMap::m_ppkHashTable)
                .wrapping_add(bucket.wrapping_mul(4));
            let item = e.mem.u32(slot);
            if item == 0 {
                break;
            }
            let next = e.mem.u32(item);
            let slot = e
                .get(this, NiTPointerMap::m_ppkHashTable)
                .wrapping_add(bucket.wrapping_mul(4));
            e.mem.set_u32(slot, next);
            e.vcall(this.addr(), 0x10, &args![item]);
            e.vcall(this.addr(), 0x18, &args![item]);
        }
        bucket = bucket.wrapping_add(1);
    }
    e.set(this, NiTPointerMap::m_uiCount, 0);
}

// Typed from 00ae9290
/// Drop the reference held in this pointer slot.
pub fn fn_00ae9290(e: &mut Engine, this: Ptr) {
    if e.mem.u32(this.addr()) != 0 {
        let object = Ptr::<NiRefObject>::new(e.mem.u32(this.addr()));
        let count = object.byte_add(NiRefObject::m_uiRefCount.off);
        let left = e.call(INTERLOCKED_DECREMENT, &args![count]).u32();
        if left == 0 {
            e.vcall(object.addr(), 0x4, &[]);
        }
    }
}

/// Both constructors initialize the queue before invoking the sound defaults.
fn initialize_sound(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), BS_GAME_SOUND_VTABLE);
    let list = Ptr::<NiTPointerList>::new(this.addr().wrapping_add(QUEUED_MESSAGES));
    e.set(list, NiTPointerList::m_uiCount, 0);
    e.set(list, NiTPointerList::m_pkHead, 0);
    e.set(list, NiTPointerList::m_pkTail, 0);
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ae_95e0,
        crate::bs_audio::bsgamesound::fn_00ae95e0(e, crate::word_as(this))
    );
    this
}

// Typed from 00ae9360
/// Install the sound defaults with an empty message queue.
// Translation incomplete: 00ae9360 - SEH exception frame (FS:[0]) for the member list's unwinding is not modelled.
pub fn fn_00ae9360(e: &mut Engine, this: Ptr) -> Ptr {
    initialize_sound(e, this)
}

// Typed from 00ae93f0
/// Drain pending messages during sound destruction.
// Translation incomplete: 00ae93f0 - SEH exception frame (FS:[0]) for the member list's unwinding is not modelled.
pub fn fn_00ae93f0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), BS_GAME_SOUND_VTABLE);
    let list = this.addr().wrapping_add(QUEUED_MESSAGES);
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ae_8370,
        crate::bs_audio::bsaudiomanager::fn_00ae8370(e, crate::word_as(list))
    );
}

// Translation incomplete: 00ae92d0 - SEH exception frame (FS:[0], with its /GS cookie word) for the member list's unwinding is not modelled.
// Typed from 00ae92d0
/// Initialize a sound without consulting the extra argument.
pub fn fn_00ae92d0(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    initialize_sound(e, this)
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ae_92d0, fn_00ae92d0(Ptr, u32)-> Ptr),
        entry!(0x00ae_91f0, fn_00ae91f0(Ptr<NiTPointerMap>)),
        entry!(0x00ae_9290, fn_00ae9290(Ptr)),
        entry!(0x00ae_9360, fn_00ae9360(Ptr)-> Ptr),
        entry!(0x00ae_93f0, fn_00ae93f0(Ptr)),
    ]
}
