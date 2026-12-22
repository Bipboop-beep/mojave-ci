//! The commands that toggle an actor's inverse kinematics (feet, grab and look), for every actor or
//! for the one the command runs on, and the console's quit command.

use engine_core::prelude::*;
use engine_core::{args, entry, typed_call, AbiFn};

use super::commands::{console_print, echo_enabled, on_off};
use super::script_args::ScriptArgs;

/// RTTI type descriptor of `TESObjectREFR`.
const RTTI_TES_OBJECT_REFR: u32 = 0x0118_41cc;
/// RTTI type descriptor of `Actor`.
const RTTI_ACTOR: u32 = 0x0118_46d4;
/// Pointer to the main object whose byte at `+1` ends the game loop.
const MAIN: u32 = 0x011d_ea0c;
/// `"Bye."`
const MSG_BYE: u32 = 0x0103_97a4;
/// Virtual slot of a reference with no arguments: the text of its name.
const REFR_NAME_SLOT: u32 = 0x130;
/// Offset in an `Actor` of the pointer to the object that holds the three flags.
const ACTOR_IK_DATA: u32 = 0xac;
/// `"FootIK on REF %s %s"`
const MSG_FOOT_IK_REF: u32 = 0x0103_9bd8;
/// `"FootIK %s"`
const MSG_FOOT_IK: u32 = 0x0103_9bec;
/// `"GrabIK on REF %s %s"`
const MSG_GRAB_IK_REF: u32 = 0x0103_9bf8;
/// `"GrabIK %s"`
const MSG_GRAB_IK: u32 = 0x0103_9c0c;
/// `"LookIK on REF %s %s"`
const MSG_LOOK_IK_REF: u32 = 0x0103_9c18;
/// `"LookIK %s"`
const MSG_LOOK_IK: u32 = 0x0103_9c2c;

// Typed from 005b6c90
/// Prints "Bye." and ends the game loop (`005b6cb0` on the main object).
pub fn quit_game(e: &mut Engine) -> bool {
    console_print(e, &args![MSG_BYE]);
    let main: Ptr = Ptr::new(e.global::<u32>(MAIN));
    typed_call!(
        crate::scripts::FAMILY,
        0x005b_6cb0,
        super::fields::tesscriptfunctions_write_u8_at_1(e, main)
    );
    // The seam here (`005b6ca6`, ADR-0016): the call above quits; the script extender learns that
    // the console's `qqq` closes the game (xNVSE's `ExitGameViaQQQHook`).
    e.site(0x005b_6ca6, &[]);
    true
}

/// One of the three flags: its getter and setter, for all actors and for one actor's object, and
/// the two texts.
struct Flag {
    global: fn(&mut Engine) -> u8,
    set_global: fn(&mut Engine, u8),
    of: fn(&mut Engine, Ptr) -> u8,
    set_of: fn(&mut Engine, Ptr, u8),
    text: u32,
    text_ref: u32,
}

/// The body the three toggles share. Without a reference the flag of every actor is inverted and
/// echoed. On an `Actor` with the object at `+0xac` that object's flag is inverted and echoed with
/// the reference's name.
fn toggle(e: &mut Engine, a: ScriptArgs, flag: &Flag) -> bool {
    if a.this_obj.is_null() {
        let value = (flag.global)(e);
        (flag.set_global)(e, value ^ 1);
        if echo_enabled(e) {
            let state = on_off((flag.global)(e) != 0);
            console_print(e, &args![flag.text, state]);
        }
        return true;
    }
    let actor: u32 = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(a.this_obj),
            0u32,
            crate::word_as(RTTI_TES_OBJECT_REFR),
            crate::word_as(RTTI_ACTOR),
            0u32
        )
    );
    if actor != 0 && e.mem.u32(actor + ACTOR_IK_DATA) != 0 {
        let data = Ptr::new(e.mem.u32(actor + ACTOR_IK_DATA));
        let value = (flag.of)(e, data);
        (flag.set_of)(e, data, value ^ 1);
        if echo_enabled(e) {
            let data = Ptr::new(e.mem.u32(actor + ACTOR_IK_DATA));
            let state = on_off((flag.of)(e, data) != 0);
            let name = e.vcall(a.this_obj.addr(), REFR_NAME_SLOT, &args![]).u32();
            console_print(e, &args![flag.text_ref, name, state]);
        }
    }
    true
}

// Typed from 005b9fe0
/// `Script::ToggleFootIK` (Xbox PDB): see [`toggle`].
pub fn toggle_foot_ik(e: &mut Engine, a: ScriptArgs) -> bool {
    let flag = Flag {
        global: |e| {
            typed_call!(
                crate::animation::FAMILY,
                0x0049_5580,
                crate::animation::anim_object::setting_byte(e)
            )
        },
        set_global: |e, value| {
            typed_call!(
                crate::scripts::FAMILY,
                0x005b_a110,
                super::methods::tesscriptfunctions_update_global_value_address(e, value)
            );
        },
        of: |e, data| {
            typed_call!(
                crate::scripts::FAMILY,
                0x005b_a180,
                super::fields::tesscriptfunctions_read_u8_at_220(e, data)
            )
        },
        set_of: |e, data, value| {
            typed_call!(
                crate::scripts::FAMILY,
                0x005b_a130,
                super::methods::tesscriptfunctions_set_offset_2(e, data, value)
            );
        },
        text: MSG_FOOT_IK,
        text_ref: MSG_FOOT_IK_REF,
    };
    toggle(e, a, &flag)
}

// Typed from 005ba1a0
/// `Script::ToggleGrabIK` (Xbox PDB): see [`toggle`].
pub fn toggle_grab_ik(e: &mut Engine, a: ScriptArgs) -> bool {
    let flag = Flag {
        global: |e| {
            typed_call!(
                crate::scripts::FAMILY,
                0x005b_a2d0,
                super::methods::tesscriptfunctions_query_global_value_address(e)
            )
        },
        set_global: |e, value| {
            typed_call!(
                crate::scripts::FAMILY,
                0x005b_a2f0,
                super::methods::tesscriptfunctions_update_global_value_address_2(e, value)
            );
        },
        of: |e, data| {
            typed_call!(
                crate::scripts::FAMILY,
                0x005b_a360,
                super::fields::tesscriptfunctions_read_u8_at_21d(e, data)
            )
        },
        set_of: |e, data, value| {
            typed_call!(
                crate::scripts::FAMILY,
                0x005b_a310,
                super::methods::tesscriptfunctions_set_offset_3(e, data, value)
            );
        },
        text: MSG_GRAB_IK,
        text_ref: MSG_GRAB_IK_REF,
    };
    toggle(e, a, &flag)
}

// Typed from 005ba380
/// `Script::ToggleLookIK` (Xbox PDB): see [`toggle`].
pub fn toggle_look_ik(e: &mut Engine, a: ScriptArgs) -> bool {
    let flag = Flag {
        global: |e| {
            typed_call!(
                crate::scripts::FAMILY,
                0x005b_a4b0,
                super::methods::tesscriptfunctions_query_global_value_address_2(e)
            )
        },
        set_global: |e, value| {
            typed_call!(
                crate::scripts::FAMILY,
                0x005b_a4d0,
                super::methods::tesscriptfunctions_update_global_value_address_3(e, value)
            );
        },
        of: |e, data| {
            typed_call!(
                crate::scripts::FAMILY,
                0x005b_a540,
                super::fields::tesscriptfunctions_read_u8_at_b1(e, data)
            )
        },
        set_of: |e, data, value| {
            typed_call!(
                crate::scripts::FAMILY,
                0x005b_a4f0,
                super::methods::tesscriptfunctions_set_offset_4(e, data, value)
            );
        },
        text: MSG_LOOK_IK,
        text_ref: MSG_LOOK_IK_REF,
    };
    toggle(e, a, &flag)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005b_6c90, quit_game() -> bool),
        entry!(0x005b_9fe0, toggle_foot_ik(ScriptArgs) -> bool),
        entry!(0x005b_a1a0, toggle_grab_ik(ScriptArgs) -> bool),
        entry!(0x005b_a380, toggle_look_ik(ScriptArgs) -> bool),
    ]
}
