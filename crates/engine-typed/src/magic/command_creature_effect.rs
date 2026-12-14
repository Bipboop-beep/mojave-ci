//! `CommandCreatureEffect` (the Xbox PDB unit `fallout shared/magic/commandcreatureeffect`,
//! translated in `commandcreatureeffect.rs`), native: the effect that commands a creature,
//! with its copy and its target check against the level formula.
//!
//! **Native.** Calls into this family go through `typed_call!`; the target's methods stay by
//! address.
//!
//! **Floats.** The magnitude is stored as a float through `x87_store32`.

use engine_core::ptr::Ptr;
use engine_core::x87::x87_store32;
use engine_core::{args, entry, AbiFn, Engine};

/// `MagicFormulas::CheckTargetLevelMagnitude` (`006494d0`, cdecl: level, magnitude).
const CHECK_TARGET_LEVEL_MAGNITUDE: u32 = 0x0064_94d0;

// Typed from 0080b3a0
pub fn command_creature_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x48u32)
    )
    .addr();
    let copy = if block == 0 {
        0
    } else {
        let base = this.addr();
        let item = e.mem.u32(base + 0xc);
        let spell = e.mem.u32(base + 8);
        let caster = e.mem.u32(base + 0x28);
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0080_b370,
            crate::magic::effect_classes::command_creature_effect_construct(
                e,
                crate::word_as(block),
                crate::word_as(caster),
                crate::word_as(spell),
                crate::word_as(item)
            )
        )
        .addr()
    };
    e.vcall(this.addr(), 0x44, &args![copy]);
    copy
}

// Typed from 0080b450
pub fn command_creature_effect_check_target(e: &mut Engine, this: Ptr, target: u32) -> bool {
    let actor = if target == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0082_2b40,
            crate::magic::magic_target::target_as_actor(e, crate::word_as(target))
        )
    };
    let creature = if actor != 0 && e.vcall(actor, 0x21c, &[]).bool() {
        actor
    } else {
        0
    };
    if creature == 0 {
        return false;
    }
    let magnitude = x87_store32(f64::from(engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_5460,
        crate::animation::transform::scale_of(e, crate::word_as(this))
    )));
    let level = u32::from(
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0087_f9f0,
            crate::ai::actor_core_values::base_calculated_level(e, crate::word_as(creature))
        ))
        .u16(),
    );
    engine_core::typed_call!(crate::magic::FAMILY, 0x006494d0, crate::magic::effect_updates::magic_formulas_check_target_level_magnitude(e, crate::word_as(level), crate::word_as(magnitude)); registers level, magnitude)
        .bool()
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_b3a0, command_creature_effect_copy(Ptr) -> u32),
        entry!(
            0x0080_b450,
            command_creature_effect_check_target(Ptr, u32) -> bool
        ),
    ]
}
