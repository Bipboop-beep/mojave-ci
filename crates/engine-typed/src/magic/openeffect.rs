use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `__RTDynamicCast` (`00ec43fb`, `cdecl`, five words) and the type
/// descriptors the casts use: `011a0ef8` (`MagicTarget`), `0118444c`
/// (`NonActorMagicTarget`), `01183108` (`TESBoundObject`), `01186530`
/// (`TESObjectDOOR`) and `0118a674` (`TESObjectCONT`).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_MAGIC_TARGET: u32 = 0x011a_0ef8;
const TYPE_NON_ACTOR_MAGIC_TARGET: u32 = 0x0118_444c;
/// The non-actor magic target's +0xC, whose slot +4 answers its reference.
const TARGET_REFERENCE_BASE: u32 = 0xc;
/// `0059bb30` (`thiscall`): the effect's magic target.
const EFFECT_TARGET_0059BB30: u32 = 0x0059_bb30;
/// `TESObjectREFR::GetLock` (engine map, `00569160`),
/// `TESObjectREFR::GetLockLevel` (`005691b0`) and `TESObjectREFR::UnLock`
/// (`005692a0`), all `thiscall` on the reference.
const GET_LOCK: u32 = 0x0056_9160;
const GET_LOCK_LEVEL: u32 = 0x0056_91b0;
const UNLOCK: u32 = 0x0056_92a0;
/// `00495460` (`thiscall`: the float at +0x1C, the effect's magnitude, in
/// `ST0`), `_ftol2` (`00ec62c0`) and `REFR_LOCK::NumericValueToEnum`
/// (engine map, `00430b40`, `cdecl`, one word).
const MAGNITUDE_00495460: u32 = 0x0049_5460;
const FTOL: u32 = 0x00ec_62c0;
const LOCK_LEVEL_FROM_VALUE: u32 = 0x0043_0b40;

/// The reference of a non-actor magic target (its +0xC's slot +4).
fn target_reference(e: &mut Engine, target: u32) -> u32 {
    e.vcall(target.wrapping_add(TARGET_REFERENCE_BASE), 4, &[])
        .u32()
}

// Typed from 00826190
/// `OpenEffect::Start` (engine map; `thiscall`): when the effect's magic
/// target is a `NonActorMagicTarget` with a reference that is locked
/// (`GetLock`), and the lock level of the effect's magnitude (`_ftol2`,
/// `REFR_LOCK::NumericValueToEnum`) is at least the reference's lock
/// level, unlocks the reference.
pub fn open_effect_start(e: &mut Engine, this: Ptr) {
    let target = typed_call!(
        crate::forms::FAMILY,
        0x0059_bb30,
        crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let target = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(target),
            crate::word_as(0u32),
            crate::word_as(TYPE_MAGIC_TARGET),
            crate::word_as(TYPE_NON_ACTOR_MAGIC_TARGET),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    if target == 0 || target_reference(e, target) == 0 {
        return;
    }
    let reference = target_reference(e, target);
    let lock = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_9160,
        crate::cell_refs::components::tes_object_refr_get_lock(e, crate::word_as(reference))
    )
    .into_ret()
    .u32();
    let magnitude = typed_call!(
        crate::animation::FAMILY,
        0x0049_5460,
        crate::animation::transform::scale_of(e, crate::word_as(this))
    )
    .into_ret()
    .st0;
    let magnitude = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, magnitude)
    )
    .into_ret()
    .u32();
    let strength = typed_call!(
        crate::extra_data::FAMILY,
        0x0043_0b40,
        crate::extra_data::objects::lock_bracket(e, crate::word_as(magnitude))
    )
    .into_ret()
    .i32();
    let reference = target_reference(e, target);
    let level = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_91b0,
        crate::cell_refs::operations::tes_object_refr_get_lock_level(e, crate::word_as(reference))
    )
    .into_ret()
    .u32();
    let level = typed_call!(
        crate::extra_data::FAMILY,
        0x0043_0b40,
        crate::extra_data::objects::lock_bracket(e, crate::word_as(level))
    )
    .into_ret()
    .i32();
    if lock != 0 && strength >= level {
        let reference = target_reference(e, target);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_92a0,
            crate::cell_refs::operations::tes_object_refr_un_lock(e, crate::word_as(reference))
        );
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0082_6190, open_effect_start(Ptr))]
}
