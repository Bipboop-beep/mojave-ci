//! `bhkTelekinesisListener` (the Xbox PDB unit `fallout shared/magic/bhktelekinesislistener`,
//! translated in `bhktelekinesislistener.rs`), native: the listener's finish (restoring the body's
//! filter and the fade node's LOD mult type), the walk that finishes every listener in an array,
//! and the array's lazy creation.
//!
//! **Native.** Calls into this family go through `typed_call!`; the reference's vtable, the body,
//! the RTTI cast, the array and the allocator stay by address.
//!
//! **Floats.** None.

use super::FAMILY;
use crate::image;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

image! {
    /// `bhkTelekinesisListener` (Xbox PDB), 0x1c bytes: three listener bases (vtables at
    /// +0, +4, +8), then the fields below.
    pub struct BhkTelekinesisListener / BhkTelekinesisListenerImage: 0x1c {
        0x00 padding_00: [u8; 0xc],
        0x0c pRef: u32,
        0x10 pBody: u32,
        0x14 DefaultFilter: u32,
        0x18 bCanFinish: u8,
        0x19 padding_19: [u8; 3],
    }
}

/// `__RTDynamicCast` (`00ec43fb`, cdecl: object, vfDelta, source type, target type, isReference).
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// `NiAVObject`'s RTTI type descriptor (`.?AVNiAVObject@@`).
const NI_AV_OBJECT_TYPE: u32 = 0x0118_6044;
/// `BSFadeNode`'s RTTI type descriptor (`.?AVBSFadeNode@@`).
const BS_FADE_NODE_TYPE: u32 = 0x0119_ba28;
/// `hkpEntityActivationListener`'s RTTI type descriptor (`.?AVhkpEntityActivationListener@@`).
const HKP_ENTITY_ACTIVATION_LISTENER_TYPE: u32 = 0x0119_d900;
/// `bhkTelekinesisListener`'s RTTI type descriptor (`.?AVbhkTelekinesisListener@@`).
const BHK_TELEKINESIS_LISTENER_TYPE: u32 = 0x011a_0eac;
/// `00626cb0` (thiscall on the body: the filter word; unnamed).

// Typed from 00807a10
pub fn bhk_telekinesis_listener_finish(
    e: &mut Engine,
    this: Ptr<BhkTelekinesisListener>,
    argument: u32,
) {
    let reference = e.get(this, BhkTelekinesisListener::pRef);
    if reference != 0 {
        let reference = e.get(this, BhkTelekinesisListener::pRef);
        let object = e.vcall(reference, 0x1d0, &[]).u32();
        let node = e
            .call(
                RT_DYNAMIC_CAST,
                &args![object, 0u32, NI_AV_OBJECT_TYPE, BS_FADE_NODE_TYPE, 0u32],
            )
            .u32();
        if node != 0 {
            engine_core::typed_call!(
                crate::culling::FAMILY,
                0x00b4_dec0,
                crate::culling::fade::set_lod_type(e, crate::word_as(node), 2u32)
            );
        }
    }
    let filter = e.get(this, BhkTelekinesisListener::DefaultFilter);
    let body = e.get(this, BhkTelekinesisListener::pBody);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_6cb0,
        crate::havok::melee_casters::apply_filter(e, crate::word_as(body), crate::word_as(filter))
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0080_7cb0,
        crate::magic::telekinesis::entity_steps(e, crate::word_as(this), crate::word_as(argument))
    );
    if this.addr() != 0 {
        e.vcall(this.addr(), 0xc, &args![1u32]);
    }
}

// Typed from 00807ac0
/// `bhkTelekinesisListener::RemoveTelekinesisListeners` (Xbox PDB, cdecl: one word): walks
/// the listener array of the object `004ae750` gives for `argument` (`00807b50`; its
/// count `0096a350` read again each step). Each element that is a `bhkTelekinesisListener`
/// (`__RTDynamicCast` from `hkpEntityActivationListener`) is finished (`Finish` with that
/// object); the index then goes back to 0 and the step makes it 1.
pub fn bhk_telekinesis_listener_remove_telekinesis_listeners(e: &mut Engine, argument: u32) {
    let owner = typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(argument))
    );
    let mut index = 0i32;
    loop {
        let array = typed_call!(FAMILY, 0x0080_7b50, fn_00807b50(e, owner));
        if index
            >= engine_core::abi::RetVal::into_ret(typed_call!(
                crate::ai::FAMILY,
                0x0096_a350,
                crate::ai::playercharacter_p4::fn_0096a350(e, crate::word_as(array))
            ))
            .i32()
        {
            break;
        }
        let array = typed_call!(FAMILY, 0x0080_7b50, fn_00807b50(e, owner));
        let slot = typed_call!(
            crate::env::FAMILY,
            0x0062_9ab0,
            crate::env::loadedareabound::fn_00629ab0(
                e,
                crate::word_as(array),
                crate::word_as(index)
            )
        )
        .addr();
        let element = e.mem.u32(slot);
        let listener = e
            .call(
                RT_DYNAMIC_CAST,
                &args![
                    element,
                    0u32,
                    HKP_ENTITY_ACTIVATION_LISTENER_TYPE,
                    BHK_TELEKINESIS_LISTENER_TYPE,
                    0u32
                ],
            )
            .u32();
        if listener != 0 {
            typed_call!(
                FAMILY,
                0x0080_7a10,
                bhk_telekinesis_listener_finish(e, Ptr::new(listener), owner)
            );
            index = 0;
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 00807b50
/// Unnamed (`bhktelekinesislistener`): the object at +0x214 of `this`, made on first
/// use (`00807bf0` with 0x10, then `00807c50`; null when the allocation fails).
pub fn fn_00807b50(e: &mut Engine, this: u32) -> u32 {
    if e.mem.u32(this + 0x214) == 0 {
        let block = typed_call!(
            crate::magic::FAMILY,
            0x0080_7bf0,
            crate::magic::telekinesis::havok_allocate(e, 0x10u32)
        );
        let object = if block == 0 {
            0
        } else {
            typed_call!(
                crate::magic::FAMILY,
                0x0080_7c50,
                crate::magic::telekinesis::two_array_headers_init(e, crate::word_as(block))
            )
            .addr()
        };
        e.mem.set_u32(this + 0x214, object);
    }
    e.mem.u32(this + 0x214)
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0080_7a10,
            bhk_telekinesis_listener_finish(Ptr<BhkTelekinesisListener>, u32)
        ),
        entry!(
            0x0080_7ac0,
            bhk_telekinesis_listener_remove_telekinesis_listeners(u32)
        ),
        entry!(0x0080_7b50, fn_00807b50(u32) -> u32),
    ]
}
