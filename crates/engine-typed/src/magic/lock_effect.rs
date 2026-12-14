//! `LockEffect` (the Xbox PDB unit `fallout/magic/lockeffect`, translated in `lockeffect.rs`),
//! native: the effect that locks its target reference, with its copy and its start.
//!
//! **Native.** Calls into this family go through `typed_call!`; the effect's target lookup, the
//! reference's lock methods and the magnitude stay by address. The lock level is the magnitude
//! truncated by the CRT's `_ftol2`.
//!
//! **Floats.** The magnitude is an `f64` from `ST0`, truncated by `_ftol2` as the exe does.

use super::active_effect;
use super::FAMILY;
use crate::crt;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `0059bb30` (`thiscall`): the effect's magic target.
const GET_MAGIC_TARGET: u32 = 0x0059_bb30;
/// `__RTDynamicCast` and the RTTI type descriptors `.?AVMagicTarget@@` and
/// `.?AVNonActorMagicTarget@@`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_MAGIC_TARGET: u32 = 0x011a_0ef8;
const TYPE_NON_ACTOR_MAGIC_TARGET: u32 = 0x0118_444c;

/// The reference of a `NonActorMagicTarget`: its `MagicTarget` part (+0xC) slot +4
/// (`GetTargetStatsObject`).
fn target_reference(e: &mut Engine, target: u32) -> u32 {
    e.vcall(target.wrapping_add(0xc), 4, &[]).u32()
}

// Typed from 0080f3c0
pub fn lock_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x48u32)
    )
    .addr();
    let copy = if block != 0 {
        let caster = e.mem.u32(base + 0x28);
        let spell = e.mem.u32(base + 8);
        let effect = e.mem.u32(base + 0xc);
        typed_call!(
            crate::magic::FAMILY,
            0x0080_f390,
            crate::magic::effect_classes::lock_effect_construct(
                e,
                crate::word_as(block),
                crate::word_as(caster),
                crate::word_as(spell),
                crate::word_as(effect)
            )
        )
        .addr()
    } else {
        0
    };
    e.vcall(base, 0x44, &args![copy]);
    copy
}

// Typed from 0080f470
pub fn lock_effect_start(e: &mut Engine, this: Ptr) {
    let magic_target = e.call(GET_MAGIC_TARGET, &args![this]).u32();
    let target = e
        .call(
            RT_DYNAMIC_CAST,
            &args![
                magic_target,
                0u32,
                TYPE_MAGIC_TARGET,
                TYPE_NON_ACTOR_MAGIC_TARGET,
                0u32
            ],
        )
        .u32();
    if target == 0 || target_reference(e, target) == 0 {
        return;
    }
    let reference = target_reference(e, target);
    let lock = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_9160,
        crate::cell_refs::components::tes_object_refr_get_lock(e, crate::word_as(reference))
    );
    if lock != 0 {
        let flags = e.mem.u8(lock.wrapping_add(8));
        if flags & 2 == 0 || flags & 1 != 0 {
            typed_call!(
                FAMILY,
                0x0080_4210,
                active_effect::active_effect_dispel(e, Ptr::new(this.addr()), false)
            );
            return;
        }
    }
    let reference = target_reference(e, target);
    let lock = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_90a0,
        crate::cell_refs::reference_streams::tes_object_refr_add_lock(e, crate::word_as(reference))
    );
    let magnitude = f64::from(typed_call!(
        crate::animation::FAMILY,
        0x0049_5460,
        crate::animation::transform::scale_of(e, crate::word_as(this))
    ));
    let level = crt::low_word(typed_call!(
        crt::FAMILY,
        0x00ec_62c0,
        crt::math::ftol2_sse(e, magnitude)
    ));
    e.mem.set_u8(lock, level.to_le_bytes()[0]);
    e.mem.set_u32(lock.wrapping_add(4), 0);
    e.mem.set_u8(lock.wrapping_add(8), 2);
    let reference = target_reference(e, target);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_89b0,
        crate::cell_refs::operations::tes_object_refr_add_lock_change(e, crate::word_as(reference))
    );
    let reference = target_reference(e, target);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_9250,
        crate::cell_refs::operations::tes_object_refr_lock(e, crate::word_as(reference))
    );
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_f3c0, lock_effect_copy(Ptr) -> u32),
        entry!(0x0080_f470, lock_effect_start(Ptr)),
    ]
}
