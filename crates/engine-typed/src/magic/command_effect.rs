//! `CommandEffect` (the Xbox PDB unit `fallout shared/magic/commandeffect`, translated in
//! `commandeffect.rs`), native: the effect that puts its target under its caster's command,
//! with its copy, start, per-frame update, finish, the commanded actor's init and cleanup, the
//! command's upkeep and a forwarding vtable body.
//!
//! **Native.** Calls into this family go through `typed_call!`; the actor's vtable slots and
//! the package helpers stay by address.
//!
//! **Floats.** The two disposition constants are read as words and quieted; no arithmetic.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `00401290` (named `DetailedActorPathHandler::IsDetailedPathHandler` in the engine map):
/// the base body the wrapper forwards to; `thiscall`, `this` plus one stack word (`RET 4`).
const ALWAYS_TRUE_TARGET: u32 = 0x0040_1290;
/// `0059bb30` (thiscall): the effect's target (+0x24).
const EFFECT_TARGET: u32 = 0x0059_bb30;
/// The player pointer (`011dea3c`).
const PLAYER_POINTER: u32 = 0x011d_ea3c;
/// `100.0` (`float`, `01016410`).
const PLUS_HUNDRED: u32 = 0x0101_6410;
/// `-100.0` (`float`, `01024100`).
const MINUS_HUNDRED: u32 = 0x0102_4100;

/// The effect's target as an actor (`00822b40` of `0059bb30`) and its caster as an actor
/// (`00815410` of `0045cd60`), null when missing.
fn actor_and_commander(e: &mut Engine, this: u32) -> (u32, u32) {
    let actor = if e.call(EFFECT_TARGET, &args![this]).u32() == 0 {
        0
    } else {
        let target = e.call(EFFECT_TARGET, &args![this]).u32();
        typed_call!(
            crate::magic::FAMILY,
            0x0082_2b40,
            crate::magic::magic_target::target_as_actor(e, crate::word_as(target))
        )
    };
    let commander = if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this)) == 0 {
        0
    } else {
        let caster = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this));
        typed_call!(
            crate::magic::FAMILY,
            0x0081_5410,
            crate::magic::magic_caster::magic_caster_get_caster_as_actor(e, crate::word_as(caster))
        )
        .addr()
    };
    (actor, commander)
}

// Typed from 0080b640
/// Unnamed in the engine map (vtable word 01079ae8, just before `CommandEffect::Start`):
/// forwards `this` and one word to `00401290`, a body shared by many slots that ignores both
/// and returns `MOV AL,1`. The wrapper returns that byte.
pub fn fn_0080b640(e: &mut Engine, this: Ptr, argument: u32) -> bool {
    e.call(ALWAYS_TRUE_TARGET, &args![this, argument]).bool()
}

// Typed from 0080b590
pub fn command_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    let block = typed_call!(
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
        typed_call!(
            crate::magic::FAMILY,
            0x0080_b560,
            crate::magic::effect_classes::command_effect_construct(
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

// Typed from 0080b660
pub fn command_effect_start(e: &mut Engine, this: Ptr) {
    let (actor, commander) = actor_and_commander(e, this.addr());
    if actor != 0 && commander != 0 {
        typed_call!(
            FAMILY,
            0x0080_b850,
            command_effect_init_commanded_actor(e, actor, commander)
        );
    }
}

// Typed from 0080b6f0
/// `CommandEffect::Update` (Xbox PDB; the `float` argument is not read): with a target
/// actor and a caster actor, the effect is dispelled when the actor's slot +0x22c (with 0)
/// or +0x2e8 is true, otherwise the command is kept up (`0080b8f0`).
pub fn command_effect_update(e: &mut Engine, this: Ptr, _unused_1: u32) {
    let (actor, commander) = actor_and_commander(e, this.addr());
    if actor == 0 || commander == 0 {
        return;
    }
    if e.vcall(actor, 0x22c, &args![0u32]).bool() || e.vcall(actor, 0x2e8, &[]).bool() {
        typed_call!(
            crate::magic::FAMILY,
            0x0080_4210,
            crate::magic::active_effect::active_effect_dispel(e, crate::word_as(this), false)
        );
    } else {
        typed_call!(FAMILY, 0x0080_b8f0, fn_0080b8f0(e, actor, commander));
    }
}

// Typed from 0080b7c0
pub fn command_effect_finish(e: &mut Engine, this: Ptr) {
    let (actor, commander) = actor_and_commander(e, this.addr());
    if actor != 0 && commander != 0 {
        typed_call!(
            FAMILY,
            0x0080_b9e0,
            command_effect_cleanup_commanded_actor(e, actor, commander, 1)
        );
    }
}

// Typed from 0080b850
pub fn command_effect_init_commanded_actor(e: &mut Engine, actor: u32, commander: u32) {
    let disposition = x87_quiet_bits(e.global::<u32>(PLUS_HUNDRED));
    e.vcall(actor, 0x460, &args![commander, disposition]);
    let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    e.vcall(object, 0x528, &args![commander]);
    e.vcall(actor, 0x3a0, &args![1u32, 0x64u32, 0u32]);
    let mut package = 0;
    if commander != e.global::<u32>(PLAYER_POINTER) {
        let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, commander));
        package = e.vcall(object, 0x27c, &[]).u32();
    }
    if package != 0 {
        typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(package))
        );
    }
}

// Typed from 0080b8f0
/// Unnamed (`commandeffect`; cdecl: actor, commander): keeps the command up. Without
/// the actor's `008d8520` object nothing happens; its slot +0x528 gets the commander when
/// slot +0x52c is another. Unless `00493bb0` is true for the actor: when the commander
/// (not the player) has no slot +0x27c object or one whose `0041ca90` kind is 0x12, and
/// the actor has none or is not running a run-once package (`Actor::IsRunningRunOnce`),
/// `004534f0` runs on the actor with the commander.
pub fn fn_0080b8f0(e: &mut Engine, actor: u32, commander: u32) {
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) == 0 {
        return;
    }
    let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    if e.vcall(object, 0x52c, &[]).u32() != commander {
        let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        e.vcall(object, 0x528, &args![commander]);
    }
    if (typed_call!(
        crate::ai_queries::FAMILY,
        0x0049_3bb0,
        crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
    ) != 0)
    {
        return;
    }
    let mut commander_package = 0;
    if commander != e.global::<u32>(PLAYER_POINTER) {
        let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, commander));
        commander_package = e.vcall(object, 0x27c, &[]).u32();
    }
    let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    let actor_package = e.vcall(object, 0x27c, &[]).u32();
    if commander_package != 0
        && engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(commander_package))
        ))
        .u32()
            != 0x12
    {
        return;
    }
    if actor_package != 0
        && (typed_call!(
            crate::ai_queries::FAMILY,
            0x0088_1570,
            crate::ai_queries::queries::is_running_run_once(e, crate::word_as(actor))
        ) != 0)
    {
        return;
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(actor), crate::word_as(commander))
    );
}

// Typed from 0080b9e0
pub fn command_effect_cleanup_commanded_actor(
    e: &mut Engine,
    actor: u32,
    commander: u32,
    release: u8,
) {
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 && release != 0 {
        let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        e.vcall(object, 0x528, &args![0u32]);
    }
    let disposition = x87_quiet_bits(e.global::<u32>(MINUS_HUNDRED));
    e.vcall(actor, 0x460, &args![commander, disposition]);
    e.vcall(actor, 0x3a0, &args![1u32, 0xffff_ff9cu32, 0u32]);
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_b640, fn_0080b640(Ptr, u32) -> bool),
        entry!(0x0080_b590, command_effect_copy(Ptr) -> u32),
        entry!(0x0080_b660, command_effect_start(Ptr)),
        entry!(0x0080_b6f0, command_effect_update(Ptr, u32)),
        entry!(0x0080_b7c0, command_effect_finish(Ptr)),
        entry!(0x0080_b850, command_effect_init_commanded_actor(u32, u32)),
        entry!(0x0080_b8f0, fn_0080b8f0(u32, u32)),
        entry!(
            0x0080_b9e0,
            command_effect_cleanup_commanded_actor(u32, u32, u8)
        ),
    ]
}
