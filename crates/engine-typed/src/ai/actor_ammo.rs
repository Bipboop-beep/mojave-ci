//! `Actor` (its Xbox PDB source unit), `008a78f0` to `008a8e50`: the fall-out behaviour test of
//! the running package, the clear of the attack and reload animation groups, `TriggerPain` and the
//! process's pain timer, the combat style's getter and setter, the type 0x1b package's start,
//! `SetHasBeenEaten`, `IsCloseToGround`, the reload with a weapon's ammunition and its helpers
//! (`QueueReload`, the reload anim actions, the clip's count and `GetCurrentAmmoClipPercent`), the
//! use of the clip's shots, the weapon's flag `ShouldUseAmmo` reads and `StopAttack`.
//!
//! - The package test (`008a78f0`) and the package of type 0x1b (`008a8060`); the combat style in
//!   the actor's extra data, else the package's, else the base form's (`008a7f80`), and its
//!   setter, which tells the combat controller (`008a8010`); the eaten flag of the dismemberment
//!   extra data (`008a80c0`).
//! - The animation groups 0, 1, 2, 3 and 7 cleared (`008a7a90`), the attack's groups 4 and 2
//!   (`008a8e50`), the slot 0x3e8 after `004938c0` (`008a83c0`), the reload actions (`008a8870`)
//!   and the group word +0x122 (`008a8820`).
//! - The pain (`008a7d50`) with the process's timer (`008a7f40`, `008a7f60`); the height above the
//!   ground (`008a8300`).
//! - The reload (`008a8420`), its queue (`008a8840`), the clip's count (`008a88b0`) and share
//!   (`008a88f0`), the shots used (`008a89a0`) and the weapon's flag `ShouldUseAmmo` reads
//!   (`008a8e30`).
//!
//! **Native.** Between these and the AI family's other functions the calls are typed calls, and
//! the other families' typed functions are typed calls too (the leaves, the package flags and the
//! package's creation, the extra data's combat style and dismemberment, the animation groups'
//! types, the settings, the player's animations, the C runtime's `_ftol2`). `ShouldUseAmmo`
//! (`008a8dd0`) is the wrapped family's and is called by address everywhere: a built-in extender
//! overrides it at its entry (JIP LN's RemoveAmmo, `overridable.tsv`), and a family holding it would
//! go by address while that runs. The reload keeps its caller's mark around that call
//! (`0x8A86B0`). Every slot is called through the slot, every other callee by address, as the exe
//! calls it.
//!
//! **Threads and floats.** These run on main and on the AI threads, so the family's row says both.
//! Every computed float is the exe's x87 step at the running thread's precision
//! (`engine_core::x87`: the pain timer's sum and its limit, the rumble's product before `_ftol2`,
//! the height's difference, the clip's share), stored as the exe stores it; a moved float is loaded
//! as `FLD` loads it (a signalling NaN quieted) and compared as the exe's `FCOMP` and flag tests
//! compare it.

use super::actor_frame::process_of;
use super::actor_steps::process;
use super::{
    actor_frame, actor_p2_equip, actor_p3, actor_packages, actor_steps, actor_update,
    mobile_object, movement, word_as, FAMILY,
};
use crate::{animation, crt, dispatch, draw, extra_data, forms, game_update, multibound};
use engine_core::extend::Hook;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// The player.
const PLAYER: u32 = 0x011d_ea3c;
/// The exe's 0.0 as a double (`01012060`).
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// The actor's float +0x114, which the pain timer is measured against.
const PAIN_CLOCK: u32 = 0x114;
/// The process's pain timer (+0x344).
const PAIN_TIMER: u32 = 0x344;
/// `Actor::ShouldUseAmmo`, called by address (JIP LN's RemoveAmmo answers it).
const SHOULD_USE_AMMO: u32 = 0x008a_8dd0;
/// `ItemChange::HasModEffectActive_ov2` (`004bda70`, overridable) and
/// `TESObjectWEAP::GetFormClipRounds` (`004fe160`).
const HAS_MOD: u32 = 0x004b_da70;
/// The `GameSetting`s: the pain timer's delay, the get-hit effect's strength, the rumble's
/// duration and its two motors' strength.
const SETTING_PAIN_DELAY: u32 = 0x011d_0694;
const SETTING_HIT_EFFECT: u32 = 0x011c_f834;
const SETTING_RUMBLE_DURATION: u32 = 0x011d_0508;
const SETTING_RUMBLE_STRENGTH: u32 = 0x011d_0f48;
/// The double the rumble's duration is scaled by (`01017b70`).
const DURATION_SCALE: u32 = 0x0101_7b70;
/// The globals `TriggerPain` reads: the image space's state (+8 asked), the input devices and
/// the dialogue manager.
const IMAGE_SPACE_STATE: u32 = 0x011f_2250;
const INPUT_DEVICES: u32 = 0x011d_ea0c;
const DIALOGUE: u32 = 0x011f_1708;
/// The name `"Bip01 NonAccum"` (`01064f70`).
const BONE_NON_ACCUM: u32 = 0x0106_4f70;

/// A double constant of the exe (a memory operand of an x87 instruction).
fn double_at(e: &Engine, at: u32) -> f64 {
    f64::from_bits(e.mem.u64(at))
}

/// The value's address of a float `GameSetting` (`00403e20`).
pub(super) fn setting_address(e: &mut Engine, setting: u32) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    )
}

/// The animation's value in `slot`.
fn current_sequence(e: &mut Engine, anim: u32, slot: u32) -> u32 {
    typed_call!(
        crate::animation::FAMILY,
        0x0049_1040,
        crate::animation::anim_object::current_sequence_of_group(
            e,
            crate::word_as(anim),
            crate::word_as(slot)
        )
    )
    .addr()
}

/// The animation group in `slot` (`004301b0`).
fn slot_group(e: &mut Engine, anim: u32, slot: i32) -> u16 {
    typed_call!(
        extra_data::FAMILY,
        0x0043_01b0,
        extra_data::objects::sequence_word(e, anim, slot)
    )
}

/// An animation group's type (`005f2440`).
pub(super) fn group_type(e: &mut Engine, group: u16) -> u32 {
    typed_call!(
        animation::FAMILY,
        0x005f_2440,
        animation::anim_group::type_of(e, group)
    )
}

/// `Animation::ClearGroup(group, 0.0)`.
fn clear_group(e: &mut Engine, anim: u32, group: u32) {
    typed_call!(
        crate::animation::FAMILY,
        0x0049_6080,
        crate::animation::anim_object::clear_group(
            e,
            crate::word_as(anim),
            crate::word_as(group),
            0.0f32
        )
    );
}

/// `Actor::GetAnimGroup(first, 0, 0, 0)`.
fn anim_group(e: &mut Engine, actor: u32, first: u32) -> u16 {
    typed_call!(
        FAMILY,
        0x0089_7910,
        actor_p3::actor_get_anim_group(e, Ptr::new(actor), first, 0u32, 0u8, Ptr::NULL)
    )
}

/// The player's animation (`00950a60`): the first person's (1) or the third person's (0).
fn player_animation(e: &mut Engine, which: u8) -> u32 {
    let player = e.mem.u32(PLAYER);
    typed_call!(
        game_update::FAMILY,
        0x0095_0a60,
        game_update::player_steps::animation(e, player, which)
    )
}

// ---- The running package and the extra data ------------------------------------------------

// Typed from 008a78f0
/// `Actor::ShouldSkipFallOutBehavior` (`thiscall(actor, kind)`, `RET 4`, `AL`): with the process's
/// package (its slot 0x22c, asked without a test of the process) that has the flag 0x1000
/// (`0067a380`), the negation of its behaviour flag for `kind` (0, 1, 2, 4 to 8: the flags 1, 2,
/// 4, 0x10 to 0x100, `0067a850` to `0067ac50`); false for kind 3, above 8 (unsigned) and without
/// a package or the flag.
pub fn should_skip_fall_out_behavior(e: &mut Engine, this: Ptr, kind: u32) -> bool {
    let process = process_of(e, this.addr());
    let package = e.vcall(process, 0x22c, &[]).u32();
    if package == 0
        || !typed_call!(
            forms::FAMILY,
            0x0067_a380,
            forms::package_flags::pack_flag_1000(e, package)
        )
    {
        return false;
    }
    let flag = match kind {
        0 => typed_call!(
            forms::FAMILY,
            0x0067_a850,
            forms::package_flags::behavior_flag_1(e, package)
        ),
        1 => typed_call!(
            forms::FAMILY,
            0x0067_a8d0,
            forms::package_flags::behavior_flag_2(e, package)
        ),
        2 => typed_call!(
            forms::FAMILY,
            0x0067_a950,
            forms::package_flags::behavior_flag_4(e, package)
        ),
        4 => typed_call!(
            forms::FAMILY,
            0x0067_aa50,
            forms::package_flags::behavior_flag_10(e, package)
        ),
        5 => typed_call!(
            forms::FAMILY,
            0x0067_aad0,
            forms::package_flags::behavior_flag_20(e, package)
        ),
        6 => typed_call!(
            forms::FAMILY,
            0x0067_ab50,
            forms::package_flags::behavior_flag_40(e, package)
        ),
        7 => typed_call!(
            forms::FAMILY,
            0x0067_abd0,
            forms::package_flags::behavior_flag_80(e, package)
        ),
        8 => typed_call!(
            forms::FAMILY,
            0x0067_ac50,
            forms::package_flags::behavior_flag_100(e, package)
        ),
        _ => return false,
    };
    !flag
}

// Typed from 008a7f80
/// The actor's combat style (`thiscall`): its extra data's (`0042ea20`), else, with a process
/// whose package (its slot 0x22c, asked twice) is there, the package's (`006733e0`), else the
/// base form's (`004181e0`, its slot 0x188).
pub fn combat_style(e: &mut Engine, this: Ptr) -> u32 {
    let actor = this.addr();
    let list = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(actor))
    );
    let mut style = typed_call!(
        extra_data::FAMILY,
        0x0042_ea20,
        extra_data::more_setters::combat_style(e, list)
    );
    if style != 0 {
        return style;
    }
    if process_of(e, actor) != 0 {
        let process = process_of(e, actor);
        if e.vcall(process, 0x22c, &[]).u32() != 0 {
            let process = process_of(e, actor);
            let package = e.vcall(process, 0x22c, &[]).u32();
            style = typed_call!(
                multibound::FAMILY,
                0x0067_33e0,
                multibound::getters::word_at_48(e, Ptr::new(package))
            );
        }
    }
    if style != 0 {
        return style;
    }
    let base = typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, actor)
    );
    e.vcall(base, 0x188, &[]).u32()
}

// Typed from 008a8010
/// The actor's combat style set in its extra data (`0042ea50`; `thiscall`, `RET 4`); the combat
/// controller (the actor's slot 0x428), when there is one, is told (`0097f3f0`).
pub fn set_combat_style(e: &mut Engine, this: Ptr, style: u32) {
    let actor = this.addr();
    let list = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(actor))
    );
    typed_call!(
        extra_data::FAMILY,
        0x0042_ea50,
        extra_data::more_setters::set_combat_style(e, list, style)
    );
    let controller = e.vcall(actor, 0x428, &[]).u32();
    if controller != 0 {
        typed_call!(
            FAMILY,
            0x0097_f3f0,
            super::methods::combatcontroller_update_after_target_change(
                e,
                crate::word_as(controller)
            )
        );
    }
}

// Typed from 008a8060
/// With the process's level (`0045cd60`, signed) below 2, a package of type 0x1b is created
/// (`00670b90`), set up (`00826b90(1)`, `006777b0(0)`) and given to the actor's slot 0x2f4 with
/// two ones (`thiscall`).
pub fn start_package_1b(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    let process = process(e, actor);
    if (typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) as i32) < 2 {
        let package = typed_call!(
            forms::FAMILY,
            0x0067_0b90,
            forms::package::create_package(e, 0x1b)
        );
        typed_call!(crate::magic::FAMILY, 0x0082_6b90, crate::magic::components::reanimateeffect_set_2(e, crate::word_as(package), true); words package, 1u32);
        typed_call!(
            forms::FAMILY,
            0x0067_77b0,
            forms::package_place::calculate_procedure_type(e, package, 0)
        );
        e.vcall(actor, 0x2f4, &args![package, 1u32, 1u32]);
    }
}

// Typed from 008a80c0
/// `Actor::SetHasBeenEaten` (`thiscall(actor, value)`, `RET 4`): when the actor's slot 0x22c(0)
/// holds, the extra data of type 0x5f (`00410220` on the extra list), added when missing
/// (`0042e820`, asked again, the actor's slot 0x48 given 0x20000), is given `value` (`008a8150`).
pub fn set_has_been_eaten(e: &mut Engine, this: Ptr, value: u8) {
    let actor = this.addr();
    if !e.vcall(actor, 0x22c, &args![0u32]).bool() {
        return;
    }
    let list = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(actor))
    );
    let mut extra = typed_call!(
        dispatch::FAMILY,
        0x0041_0220,
        dispatch::extra::get_extra_data(e, Ptr::new(list), 0x5f)
    )
    .addr();
    if extra == 0 {
        let list = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(actor)
            )
        );
        typed_call!(
            extra_data::FAMILY,
            0x0042_e820,
            extra_data::more_setters::add_dismemberment(e, list)
        );
        let list = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(actor)
            )
        );
        extra = typed_call!(
            dispatch::FAMILY,
            0x0041_0220,
            dispatch::extra::get_extra_data(e, Ptr::new(list), 0x5f)
        )
        .addr();
        e.vcall(actor, 0x48, &args![0x20000u32]);
    }
    if extra != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x008a_8150,
            crate::dispatch::lifecycle::set_field_1c(
                e,
                crate::word_as(extra),
                crate::word_as(u32::from(value))
            ); words extra, u32::from(value));
    }
}

// ---- The animation groups ----------------------------------------------------------------------

/// The clear of `008a7a90` on one animation: group 0 unless it holds the base group, groups 1, 2
/// (unless its group's type is 0xe6 to 0xeb, signed), 3 and 7, then the base group played when slot
/// 0 is left empty. Whether one of the slots cleared held `current` (each slot asked just before its
/// clear, only when `current` is not 0).
fn clear_groups(e: &mut Engine, actor: u32, anim: u32, current: u32) -> bool {
    let held =
        |e: &mut Engine, slot: u32| current != 0 && current_sequence(e, anim, slot) == current;
    let mut found = held(e, 0);
    if slot_group(e, anim, 0) != anim_group(e, actor, 0) {
        clear_group(e, anim, 0);
    }
    found |= held(e, 1);
    clear_group(e, anim, 1);
    let group = slot_group(e, anim, 2);
    if !(0xe6..=0xeb).contains(&(group_type(e, group) as i32)) {
        found |= held(e, 2);
        clear_group(e, anim, 2);
    }
    found |= held(e, 3);
    clear_group(e, anim, 3);
    found |= held(e, 7);
    clear_group(e, anim, 7);
    if current_sequence(e, anim, 0) == 0 {
        let group = anim_group(e, actor, 0);
        typed_call!(
            crate::animation::FAMILY,
            0x0049_4740,
            crate::animation::anim_object::play_group(
                e,
                crate::word_as(anim),
                crate::word_as(u32::from(group)),
                crate::word_as(0u32),
                crate::word_as(u32::MAX),
                crate::word_as(u32::MAX)
            )
        );
    }
    found
}

// Typed from 008a7a90
/// Unless the actor's slot 0x214 answers, the animation groups are cleared on the actor's
/// animation ([`actor_frame::actor_animation`]; `thiscall`) and, for the player, on its first
/// person's (`00950a60(1)`): group 0 unless it holds the base group (`00897910`), 1, 2 (unless its
/// type is 0xe6 to 0xeb), 3 and 7, and the base group played when slot 0 is left empty. When one
/// of the actor's slots cleared held the process's slot 0x3e8 answer (asked without a test of the
/// process), the anim action ends (`Actor::SetAnimAction(-1, 0)`).
pub fn reset_animation_groups(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    if e.vcall(actor, 0x214, &[]).u32() != 0 {
        return;
    }
    let process = process_of(e, actor);
    let current = e.vcall(process, 0x3e8, &[]).u32();
    let anim = typed_call!(FAMILY, 0x008b_70d0, actor_frame::actor_animation(e, this));
    let cleared_current = anim != 0 && clear_groups(e, actor, anim, current);
    if cleared_current {
        typed_call!(
            FAMILY,
            0x008a_73e0,
            actor_packages::set_anim_action(e, this, -1, 0)
        );
    }
    if actor == e.mem.u32(PLAYER) {
        let anim = player_animation(e, 1);
        if anim != 0 {
            clear_groups(e, actor, anim, 0);
        }
    }
}

// Typed from 008a8e50
/// `Actor::StopAttack` (`thiscall`): with a process whose slot 0x3e4 answers 2 or 4, the groups 4
/// and 2 are cleared on the player's two animations (`00950a60(1)` and `(0)`, 4 on each, then 2 on
/// each) or on the process's slot 0x1b8 answer, and the process's slot 0x3ec is given (-1, 0).
pub fn stop_attack(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    if process_of(e, actor) == 0 {
        return;
    }
    let process = process_of(e, actor);
    let state = e.vcall(process, 0x3e4, &[]).i32();
    if state != 2 && state != 4 {
        return;
    }
    if actor == e.mem.u32(PLAYER) {
        let first = player_animation(e, 1);
        let second = player_animation(e, 0);
        clear_group(e, first, 4);
        clear_group(e, second, 4);
        clear_group(e, first, 2);
        clear_group(e, second, 2);
    } else {
        let process = process_of(e, actor);
        let anim = e.vcall(process, 0x1b8, &[]).u32();
        clear_group(e, anim, 4);
        clear_group(e, anim, 2);
    }
    let process = process_of(e, actor);
    e.vcall(process, 0x3ec, &args![u32::MAX, 0u32]);
}

// Typed from 008a83c0
/// `004938c0` asked of `first`, then, whatever it answers, the actor's slot 0x3e8 given `first`,
/// `second` and the byte `third` (`thiscall`, `RET 0x10`: the fourth word is not read); its `AL`.
pub fn slot_3e8_after_test(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u8,
    _unused: u32,
) -> bool {
    typed_call!(
        crate::forms::FAMILY,
        0x0049_38c0,
        crate::forms::fields::run_read_u8_at_384(e, crate::word_as(first))
    );
    e.vcall(this.addr(), 0x3e8, &args![first, second, u32::from(third)])
        .bool()
}

// Typed from 008a8870
/// Whether the anim action ([`actor_steps::anim_action`]) is 9 or 15 to 17 (signed; `AL`).
pub fn is_reload_action(e: &mut Engine, this: Ptr) -> bool {
    let action = typed_call!(FAMILY, 0x008a_7570, actor_steps::anim_action(e, this));
    action == 9 || (0xf..=0x11).contains(&action)
}

// Typed from 008a8820
/// The word +0x122 set (`thiscall`, `RET 4`; the animation's queued group).
pub fn set_word_122(e: &mut Engine, this: Ptr, value: u16) {
    e.mem.set_u16(this.addr().wrapping_add(0x122), value);
}

// ---- The pain and the ground -------------------------------------------------------------------

// Typed from 008a7f40
/// The process's pain timer (+0x344) set (`thiscall`, `RET 4`; `FLD`/`FSTP`, a signalling NaN
/// quieted).
pub fn set_pain_timer(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(PAIN_TIMER),
        x87_quiet_bits(value.to_bits()),
    );
}

// Typed from 008a7f60
/// The process's pain timer (+0x344; `FLD`, a signalling NaN quieted).
pub fn pain_timer(e: &mut Engine, this: Ptr) -> f32 {
    f32::from_bits(x87_quiet_bits(
        e.mem.u32(this.addr().wrapping_add(PAIN_TIMER)),
    ))
}

// Typed from 008a7d50
/// `Actor::TriggerPain` (`thiscall(actor, start_dialogue, show_effect)`, `RET 8`). Nothing when the
/// actor's slot 0x22c(0) or 0x230 answers, `00608d80` holds, it has no process (`008d8520`) or the
/// process's level (`0045cd60`) is not 0. On a thread that is treated specially
/// ([`actor_update::thread_is_special`]) the pain is queued (`0087b7c0` on
/// [`actor_update::current_object`]). Otherwise only when the actor's float +0x114 is not below
/// the pain timer ([`pain_timer`]; `FCOMPP`, `TEST AH, 5`, `JP`), or not above the timer less the
/// delay setting (`FSUBR`, `FCOMPP`, `TEST AH, 0x41`, `JNE`): the timer is set to +0x114 plus the
/// delay (`FADD`, stored as a float), and for the player the get-hit image space modifier is
/// triggered (`005299a0`, with `show_effect` and the image space's state 0) and, outside the menu
/// mode (`00702360`), the controller rumbles (`00a255b0`, its duration the setting times the
/// exe's double, truncated by `_ftol2`); `start_dialogue` starts the combat dialogue (`009839b0`).
pub fn trigger_pain(e: &mut Engine, this: Ptr, start_dialogue: u8, show_effect: u8) {
    let actor = this.addr();
    if e.vcall(actor, 0x22c, &args![0u32]).bool()
        || e.vcall(actor, 0x230, &[]).bool()
        || typed_call!(
            crate::forms::FAMILY,
            0x0060_8d80,
            crate::forms::methods::tesnpc_test_limit(e, crate::word_as(actor))
        )
        || process(e, actor) == 0
    {
        return;
    }
    let level_owner = process(e, actor);
    if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, level_owner)) != 0 {
        return;
    }
    if typed_call!(FAMILY, 0x008c_7aa0, actor_update::thread_is_special(e)) {
        let object = typed_call!(FAMILY, 0x0045_37b0, actor_update::current_object(e));
        typed_call!(
            crate::task_queue::FAMILY,
            0x0087_b7c0,
            crate::task_queue::interface::task_queue_interface_queue_actor_trigger_pain(
                e,
                crate::word_as(object),
                crate::word_as(actor),
                crate::word_as(u32::from(start_dialogue)),
                crate::word_as(u32::from(show_effect))
            )
        );
        return;
    }
    let owner = Ptr::new(process(e, actor));
    let timer = typed_call!(FAMILY, 0x008a_7f60, pain_timer(e, owner));
    let clock = x87_load32(e.mem.u32(actor.wrapping_add(PAIN_CLOCK)));
    if clock < f64::from(timer) {
        let timer = typed_call!(FAMILY, 0x008a_7f60, pain_timer(e, owner));
        let delay = setting_address(e, SETTING_PAIN_DELAY);
        let limit = x87_sub(f64::from(timer), x87_load32(e.mem.u32(delay)));
        let clock = x87_load32(e.mem.u32(actor.wrapping_add(PAIN_CLOCK)));
        if clock > limit {
            return;
        }
    }
    let delay = setting_address(e, SETTING_PAIN_DELAY);
    let clock = x87_load32(e.mem.u32(actor.wrapping_add(PAIN_CLOCK)));
    let next = x87_store32(x87_add(clock, x87_m32(e.mem.u32(delay))));
    let next = f32::from_bits(x87_quiet_bits(next));
    typed_call!(FAMILY, 0x008a_7f40, set_pain_timer(e, owner, next));
    if actor == e.mem.u32(PLAYER) {
        if show_effect != 0
            && typed_call!(
                leaf::FAMILY,
                0x0044_ddc0,
                leaf::word_at_8(e, IMAGE_SPACE_STATE)
            ) == 0
        {
            let strength = setting_address(e, SETTING_HIT_EFFECT);
            let strength = x87_quiet_bits(e.mem.u32(strength));
            let modifier = e.call(0x005d_2860, &[]).u32();
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0052_99a0,
                crate::cell_refs::scene_effects::form_trigger(
                    e,
                    crate::word_as(modifier),
                    crate::word_as(strength),
                    crate::word_as(0u32)
                )
            ));
        }
        if !typed_call!(
            crate::interface::FAMILY,
            0x0070_2360,
            crate::interface::interface_cpp::interface_is_in_menu_mode(e)
        ) {
            let devices = e.mem.u32(INPUT_DEVICES);
            let controls = typed_call!(
                game_update::FAMILY,
                0x0087_7720,
                game_update::readers::controls(e, devices)
            );
            let scale = setting_address(e, SETTING_RUMBLE_DURATION);
            let product = x87_mul(x87_load32(e.mem.u32(scale)), double_at(e, DURATION_SCALE));
            let duration = crt::low_word(typed_call!(
                crt::FAMILY,
                0x00ec_62c0,
                crt::math::ftol2_sse(e, product)
            ));
            let high = setting_address(e, SETTING_RUMBLE_STRENGTH);
            let high = x87_quiet_bits(e.mem.u32(high));
            let low = setting_address(e, SETTING_RUMBLE_STRENGTH);
            let low = x87_quiet_bits(e.mem.u32(low));
            engine_core::typed_call!(
                crate::bs_core::FAMILY,
                0x00a2_55b0,
                crate::bs_core::xcontrols::controls_rumble(
                    e,
                    crate::word_as(controls),
                    crate::word_as(low),
                    crate::word_as(high),
                    crate::word_as(duration),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
        }
    }
    if start_dialogue != 0 {
        let dialogue = e.mem.u32(DIALOGUE);
        engine_core::typed_call!(super::FAMILY,0x0098_39b0,super::dialogue::start_line(e,crate::word_as(dialogue),crate::word_as(actor),crate::word_as(0u32),crate::word_as(2u32),crate::word_as(2u32),crate::word_as(0u32),crate::word_as(0u32)); words dialogue, actor, 0u32, 2u32, 2u32, 0u32, 0u32);
    }
}

// Typed from 008a8300
/// `Actor::IsCloseToGround` (`thiscall(actor, limit)`, `RET 4`, `AL`): true without a character
/// controller ([`mobile_object::char_controller`]), a 3D model (`0043fcd0`) or its
/// `"Bip01 NonAccum"` node (`004aae30`); otherwise whether `limit` is at least the node's z
/// (`0045bb80`) less the controller's (`00812b00` into a local), the difference stored as a float
/// (`FCOMPP`, `TEST AH, 1`: a NaN answers false).
pub fn is_close_to_ground(e: &mut Engine, this: Ptr, limit: f32) -> bool {
    let controller = typed_call!(FAMILY, 0x0093_06d0, mobile_object::char_controller(e, this));
    if controller == 0 {
        return true;
    }
    let model = typed_call!(
        dispatch::FAMILY,
        0x0043_fcd0,
        dispatch::scene::reference_3d(e, this)
    )
    .addr();
    if model == 0 {
        return true;
    }
    let node = typed_call!(
        crate::dispatch::FAMILY,
        0x004a_ae30,
        crate::dispatch::forward::bipedanim_forward_find_object_by_name(
            e,
            crate::word_as(model),
            crate::word_as(BONE_NON_ACCUM)
        )
    )
    .addr();
    if node == 0 {
        return true;
    }
    let vector = typed_call!(
        draw::FAMILY,
        0x0045_bb80,
        draw::packet::world_translate(e, node)
    );
    let node_z = e.mem.u32(vector.wrapping_add(8));
    e.with_stack(0x10, |e, position| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
        typed_call!(
            crate::magic::FAMILY,
            0x0081_2b00,
            crate::magic::magic_bolt_projectile::bhk_character_controller_get_position(
                e,
                crate::word_as(controller),
                crate::word_as(position)
            )
        );
        let ground_z = e.mem.u32(position.addr().wrapping_add(8));
        let height = x87_store32(x87_sub(x87_load32(node_z), x87_m32(ground_z)));
        x87_load32(limit.to_bits()) >= x87_load32(height)
    })
}

// ---- The ammunition ----------------------------------------------------------------------------

// Typed from 008a8420
/// The reload of the actor's weapon with `weapon`'s ammunition
/// (`thiscall(actor, weapon, mode, flag)`, `RET 0xc`, `AL`): true at once without a weapon; the
/// ammunition is the weapon's current one (`00525980`), or the form itself for the weapon types 10,
/// 11 and 13 (its byte +0xf4, `00446390`: thrown and placed weapons), false without one. The
/// actor's inventory item of it (`004bf220`, `004d0650`) gives the count; without the process's
/// ammunition item change (its slot 0x14c) and with the item, one is made (`operator new(0xc)`,
/// `004bc550` with the item's form and the count) and given to the process's slot 0x168. `mode` 2
/// plays the reload group when the clip is neither full nor at the count; `mode` above 0 tells the
/// combat controller (`0097f7a0`). With a count, the item and the item change, the clip count is
/// set (`006ecd40`): the count, or the clip's rounds when the actor does not use ammunition
/// (`ShouldUseAmmo`, by address, marked at `0x8A86B0` for JIP LN's RemoveAmmo, then `004c0bf0`) or
/// the rounds are fewer; `mode` 1 then starts the group (or keeps it, [`set_word_122`]), and the
/// answer is true. The item is released (`004459e0`) either way.
pub fn reload(e: &mut Engine, this: Ptr, weapon: u32, mode: i32, flag: u8) -> bool {
    let actor = this.addr();
    if weapon == 0 {
        return true;
    }
    let mut ammo = e.call(0x0052_5980, &args![weapon, actor]).u32();
    if ammo == 0 {
        let is_kind = |e: &mut Engine, kind: u32| {
            engine_core::abi::RetVal::into_ret(typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_6390,
                crate::cell_refs::methods::modelloader_get_current_weapon(
                    e,
                    crate::word_as(weapon)
                )
            ))
            .u32()
                == kind
        };
        if is_kind(e, 10) || is_kind(e, 0xb) || is_kind(e, 0xd) {
            ammo = weapon;
        }
    }
    if ammo == 0 {
        return false;
    }
    let anim = e.vcall(actor, 0x1e4, &[]).u32();
    let changes = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_f220,
        crate::forms::component_queries::inventory_changes_get_inventory_changes(
            e,
            crate::word_as(actor)
        )
    );
    let item = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_0650,
        crate::forms::inventory_stacks::inventory_changes_get_inventory_item(
            e,
            crate::word_as(changes),
            crate::word_as(ammo),
            0u32
        )
    );
    let count = if item != 0 {
        typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item))
    } else {
        0
    };
    let process = process_of(e, actor);
    let mut ammo_change = e.vcall(process, 0x14c, &[]).u32();
    let process = process_of(e, actor);
    let weapon_change = e.vcall(process, 0x148, &[]).u32();
    if ammo_change == 0 && item != 0 {
        let block = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 0xc)).addr();
        ammo_change = if block != 0 {
            let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_c550,
                crate::forms::component_queries::item_change_item_change(
                    e,
                    crate::word_as(block),
                    crate::word_as(form),
                    crate::word_as(count)
                )
            )
            .addr()
        } else {
            0
        };
        let process = process_of(e, actor);
        e.vcall(process, 0x168, &args![ammo_change]);
    }
    if mode == 2 && ammo_change != 0 {
        let modifier = if weapon_change != 0 {
            e.call(HAS_MOD, &args![weapon_change, 2u32]).u8()
        } else {
            0
        };
        let rounds = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_e160,
            crate::forms::bgsprojectile::tes_object_weap_get_form_clip_rounds(
                e,
                crate::word_as(weapon),
                crate::word_as(u32::from(modifier))
            )
        ))
        .u32();
        if rounds != typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, ammo_change))
            && count != typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, ammo_change))
        {
            let group_id = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::forms::FAMILY,
                0x0051_e2a0,
                crate::forms::fallout_shared::weapon_byte_plus_b1(
                    e,
                    crate::word_as(weapon),
                    crate::word_as(u32::from(flag))
                )
            ))
            .u32();
            let group = anim_group(e, actor, group_id);
            if group_type(e, group) == group_id {
                typed_call!(
                    crate::animation::FAMILY,
                    0x0049_4740,
                    crate::animation::anim_object::play_group(
                        e,
                        crate::word_as(anim),
                        crate::word_as(u32::from(group)),
                        crate::word_as(1u32),
                        crate::word_as(u32::MAX),
                        crate::word_as(u32::MAX)
                    )
                );
                let sequence = current_sequence(e, anim, 4);
                typed_call!(
                    FAMILY,
                    0x008a_73e0,
                    actor_packages::set_anim_action(e, Ptr::new(actor), 9, sequence)
                );
            }
        }
    }
    if mode > 0 {
        let controller = e.vcall(actor, 0x428, &[]).u32();
        if controller != 0 {
            typed_call!(
                FAMILY,
                0x0097_f7a0,
                super::lifecycle::combatcontroller_invoke_p_combat_state(
                    e,
                    crate::word_as(controller),
                    crate::word_as(weapon),
                    crate::word_as(u32::from(mode == 2))
                ); words controller, weapon, u32::from(mode == 2));
        }
    }
    let reloaded = count != 0 && item != 0 && ammo_change != 0;
    if reloaded {
        let mark = e.mark_caller(Hook::RemoveAmmo, 0x008a_86b0);
        let should = e.call(SHOULD_USE_AMMO, &args![actor, weapon]).bool();
        drop(mark);
        let uses_ammo = should
            || typed_call!(
                crate::forms::FAMILY,
                0x004c_0bf0,
                crate::forms::operations::inventorychanges_test_in_order(e, crate::word_as(weapon))
            );
        let take_rounds = !uses_ammo
            || (engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004f_e160,
                crate::forms::bgsprojectile::tes_object_weap_get_form_clip_rounds(
                    e,
                    crate::word_as(weapon),
                    crate::word_as(u32::from(flag))
                )
            )) < count as i32;
        let count = if take_rounds {
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004f_e160,
                crate::forms::bgsprojectile::tes_object_weap_get_form_clip_rounds(
                    e,
                    crate::word_as(weapon),
                    crate::word_as(u32::from(flag))
                )
            ))
            .u32()
        } else {
            count
        };
        typed_call!(
            FAMILY,
            0x006e_cd40,
            super::fields::combatprocedureattackmelee_write_u32_at_4(
                e,
                crate::word_as(ammo_change),
                crate::word_as(count)
            )
        );
        if mode == 1 {
            let mut group_id = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::forms::FAMILY,
                0x0051_e2a0,
                crate::forms::fallout_shared::weapon_byte_plus_b1(
                    e,
                    crate::word_as(weapon),
                    crate::word_as(u32::from(flag))
                )
            ))
            .u32();
            if (typed_call!(
                crate::forms::FAMILY,
                0x0049_38c0,
                crate::forms::fields::run_read_u8_at_384(e, crate::word_as(weapon))
            ) != 0)
            {
                group_id = group_id.wrapping_sub(0x17);
            }
            let group = anim_group(e, actor, group_id);
            if group_type(e, group) == group_id {
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0052_4b40,
                    crate::forms::operations::tesobjectweap_address_of_data(
                        e,
                        crate::word_as(weapon)
                    )
                ) {
                    typed_call!(
                        crate::animation::FAMILY,
                        0x0049_94f0,
                        crate::animation::clear::blend_out(
                            e,
                            crate::word_as(anim),
                            crate::word_as(5u32),
                            0u8
                        )
                    );
                    typed_call!(
                        crate::animation::FAMILY,
                        0x0049_94f0,
                        crate::animation::clear::blend_out(
                            e,
                            crate::word_as(anim),
                            crate::word_as(6u32),
                            0u8
                        )
                    );
                    typed_call!(
                        crate::animation::FAMILY,
                        0x0049_4740,
                        crate::animation::anim_object::play_group(
                            e,
                            crate::word_as(anim),
                            crate::word_as(u32::from(group)),
                            crate::word_as(1u32),
                            crate::word_as(u32::MAX),
                            crate::word_as(u32::MAX)
                        )
                    );
                    let sequence = current_sequence(e, anim, 4);
                    typed_call!(
                        FAMILY,
                        0x008a_73e0,
                        actor_packages::set_anim_action(e, Ptr::new(actor), 9, sequence)
                    );
                } else {
                    typed_call!(FAMILY, 0x008a_8820, set_word_122(e, Ptr::new(anim), group));
                }
            }
        }
    }
    if item != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_59e0,
            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                e,
                crate::word_as(item),
                1u32
            )
        );
    }
    reloaded
}

// Typed from 008a8840
/// `Actor::QueueReload` (`thiscall`): with a process, its slot 0x614 given 2.
pub fn queue_reload(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    if process_of(e, actor) != 0 {
        let process = process_of(e, actor);
        e.vcall(process, 0x614, &args![2u32]);
    }
}

// Typed from 008a88b0
/// The count (`00726070`) of the process's ammunition item change (its slot 0x14c, asked without a
/// test of the process), -1 without one.
pub fn clip_count(e: &mut Engine, this: Ptr) -> u32 {
    let process = process_of(e, this.addr());
    let change = e.vcall(process, 0x14c, &[]).u32();
    if change == 0 {
        u32::MAX
    } else {
        typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, change))
    }
}

// Typed from 008a88f0
/// `Actor::GetCurrentAmmoClipPercent` (`thiscall`, `ST0`): the count of the process's ammunition
/// item change (slot 0x14c, asked without a test of the process) over the clip's rounds of the
/// weapon item change's form (slot 0x148, `004fe160` with its mod effect 2), each an integer
/// stored as a float (`FILD`, `FSTP`), the quotient stored as a float; 1.0 without the item changes
/// or with no rounds (`FCOMP` with 0.0, `TEST AH, 0x44`, `JP`).
pub fn ammo_clip_percent(e: &mut Engine, this: Ptr) -> f32 {
    let actor = this.addr();
    let process = process_of(e, actor);
    let ammo_change = e.vcall(process, 0x14c, &[]).u32();
    if ammo_change == 0 {
        return 1.0;
    }
    let process = process_of(e, actor);
    let weapon_change = e.vcall(process, 0x148, &[]).u32();
    if weapon_change == 0 {
        return 1.0;
    }
    let weapon = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, weapon_change));
    let modifier = e.call(HAS_MOD, &args![weapon_change, 2u32]).u8();
    let rounds = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_e160,
        crate::forms::bgsprojectile::tes_object_weap_get_form_clip_rounds(
            e,
            crate::word_as(weapon),
            crate::word_as(u32::from(modifier))
        )
    );
    let clip = x87_store32(f64::from(rounds));
    let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, ammo_change)) as i32;
    let count = x87_store32(f64::from(count));
    if x87_load32(clip) == double_at(e, ZERO_DOUBLE) {
        return 1.0;
    }
    f32::from_bits(x87_store32(x87_div(x87_load32(count), x87_m32(clip))))
}

// Typed from 008a89a0
/// The shots used of the clip (`thiscall(actor, amount)`, `RET 4`; 0 without a process or its
/// item changes, slots 0x148 and 0x14c): `amount` (-1: the process's slot 0x440, a byte) times the
/// weapon's ammunition per shot (`00524b60`, without a weapon form `amount` as it is), at most the
/// count, is taken off it (`006ecd40`). When the actor uses ammunition (`ShouldUseAmmo`, by
/// address) the actor's slot 0x17c removes the shots of the ammunition. With nothing left the
/// process's slot 0x6b8 answer, when there is one, is given 0.0 (`00560cf0`); a weapon whose
/// regeneration (`00709430` with its mod effect 6) is at most 0.0 and for which the actor's slot
/// 0x3ec answers takes the item change's count again; otherwise, when both item changes are of one
/// form, its biped models are released (`004ab5b0`: the player's two, `00950b00`, or the actor's
/// slot 0x1e8) and the process drops the weapon (slot 0x160, the weapon-out state set to 0). Still
/// with nothing left the ammunition is unequipped (`0088c790`), the combat controller told
/// (`0097f6d0`) and, for a teammate of the player (its byte +0x18d, `00566950`), the follower barks
/// (`008d5cb0`, 7).
/// Returns the count left.
pub fn use_ammo(e: &mut Engine, this: Ptr, amount: u32) -> u32 {
    let actor = this.addr();
    let slot = |e: &mut Engine, slot: u32| {
        let process = process_of(e, actor);
        e.vcall(process, slot, &[]).u32()
    };
    let form_of = |e: &mut Engine, change: u32| {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, change))
    };
    if process_of(e, actor) == 0 || slot(e, 0x148) == 0 || slot(e, 0x14c) == 0 {
        return 0;
    }
    let ammo_change = slot(e, 0x14c);
    let mut left = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, ammo_change));
    let weapon_change = slot(e, 0x148);
    let weapon = form_of(e, weapon_change);
    let ammo_change = slot(e, 0x14c);
    let ammo = form_of(e, ammo_change);
    let mut used = if amount == u32::MAX {
        let process = process_of(e, actor);
        u32::from(e.vcall(process, 0x440, &[]).u8())
    } else {
        amount
    };
    if weapon != 0 {
        let per_shot = typed_call!(
            game_update::FAMILY,
            0x0052_4b60,
            game_update::readers::ammo_per_shot(e, weapon)
        );
        used = u32::from(per_shot).wrapping_mul(used);
    }
    used = used.min(left);
    left -= used;
    let ammo_change = slot(e, 0x14c);
    typed_call!(
        FAMILY,
        0x006e_cd40,
        super::fields::combatprocedureattackmelee_write_u32_at_4(
            e,
            crate::word_as(ammo_change),
            crate::word_as(left)
        )
    );
    if e.call(SHOULD_USE_AMMO, &args![actor, weapon]).bool() {
        let ammo_change = slot(e, 0x14c);
        let form = form_of(e, ammo_change);
        e.vcall(
            actor,
            0x17c,
            &args![form, 0u32, used, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
        );
    }
    if left == 0 {
        let drain = slot(e, 0x6b8);
        if drain != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_0cf0,
                crate::cell_refs::fields::tesobjectrefr_write_f32_at_8(
                    e,
                    crate::word_as(drain),
                    0.0f32
                )
            );
        }
        let mut refilled = false;
        if slot(e, 0x148) != 0 {
            let weapon_change = slot(e, 0x148);
            let modifier = e.call(HAS_MOD, &args![weapon_change, 6u32]).u8();
            let weapon_change = slot(e, 0x148);
            let form = form_of(e, weapon_change);
            let rate = typed_call!(crate::interface::FAMILY, 0x0070_9430, crate::interface::control::tes_object_weap_get_ammo_regen_rate(e, crate::word_as(form), crate::word_as(u32::from(modifier))); words form, u32::from(modifier));
            if rate <= double_at(e, ZERO_DOUBLE) {
                let weapon_change = slot(e, 0x148);
                let modifier = e.call(HAS_MOD, &args![weapon_change, 2u32]).u8();
                let drawn = typed_call!(
                    FAMILY,
                    0x008a_16d0,
                    actor_p3::actor_is_weapon_drawn(e, Ptr::new(actor))
                );
                let weapon_change = slot(e, 0x148);
                let form = form_of(e, weapon_change);
                if e.vcall(
                    actor,
                    0x3ec,
                    &args![form, u32::from(drawn), u32::from(modifier), 0u32],
                )
                .bool()
                {
                    let ammo_change = slot(e, 0x14c);
                    left = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, ammo_change));
                    refilled = true;
                }
            }
        }
        if !refilled && slot(e, 0x148) != 0 && slot(e, 0x14c) != 0 {
            let weapon_change = slot(e, 0x148);
            let weapon_form = form_of(e, weapon_change);
            let ammo_change = slot(e, 0x14c);
            if weapon_form == form_of(e, ammo_change) {
                if actor == e.mem.u32(PLAYER) {
                    for which in [1u32, 0] {
                        let player = e.mem.u32(PLAYER);
                        let biped = typed_call!(FAMILY, 0x0095_0b00, super::methods::player_character_get_biped(e, crate::word_as(player), crate::word_as(which)); words player, which);
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x004a_b5b0,
                            crate::cell_refs::reference_queries::biped_anim_remove_biped_weapon(
                                e,
                                crate::word_as(biped)
                            )
                        );
                    }
                } else if e.vcall(actor, 0x1e8, &[]).u32() != 0 {
                    let biped = e.vcall(actor, 0x1e8, &[]).u32();
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_b5b0,
                        crate::cell_refs::reference_queries::biped_anim_remove_biped_weapon(
                            e,
                            crate::word_as(biped)
                        )
                    );
                }
                let process = process_of(e, actor);
                e.vcall(process, 0x160, &args![0u32, 0u32, 0u32]);
                typed_call!(
                    FAMILY,
                    0x008a_6840,
                    actor_packages::set_weapon_out(e, Ptr::new(actor), 0)
                );
            }
        }
    }
    if left == 0 {
        typed_call!(
            FAMILY,
            0x0088_c790,
            actor_p2_equip::queue_un_equip_object(
                e,
                Ptr::new(actor),
                word_as(ammo),
                1i32,
                Ptr::NULL,
                0u8,
                0u8,
                1u8
            )
        );
        let controller = e.vcall(actor, 0x428, &[]).u32();
        if controller != 0 {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0097_f6d0,
                crate::ai::combat_decisions::reset_attack_deltas(
                    e,
                    crate::word_as(controller),
                    crate::word_as(0u32)
                )
            );
        }
        if typed_call!(FAMILY, 0x0056_6950, movement::force_next_update(e, this)) != 0 {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008d_5cb0,
                crate::ai::followerbarks::follower_barks_trigger_follower_bark(
                    e,
                    crate::word_as(actor),
                    crate::word_as(7u32)
                )
            );
        }
    }
    left
}

// Typed from 008a8e30
/// Whether the weapon's flags word (+0x12c) has bit 1 (`AL`).
pub fn weapon_flag_2(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(0x12c)) & 2 != 0
}
