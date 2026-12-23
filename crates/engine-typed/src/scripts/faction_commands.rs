//! The commands that change factions: how two of them see each other, and three flags of one.

use engine_core::prelude::*;
use engine_core::{entry, typed_call, AbiFn};

use super::commands::{parse_into, parse_params};
use super::conditions::set_result;
use super::script_args::ScriptArgs;
use crate::forms::actor_data_factions;

// Typed from 005c8120
/// Two factions and a flag for each: the result is 0.0, and each faction given is told its relation
/// to the other (`005fd430`), 3 when its flag is set and 2 when it is not. False when the
/// parameters do not parse; the result is then left alone.
pub fn set_ally_or_friend(e: &mut Engine, a: ScriptArgs) -> bool {
    set_relations(e, a, 2, 3)
}

// Typed from 005c81f0
/// [`set_ally_or_friend`] with relation 0 for a set flag and 1 for a clear one.
pub fn set_enemy_or_neutral(e: &mut Engine, a: ScriptArgs) -> bool {
    set_relations(e, a, 1, 0)
}

/// The body of both: the relation for a flag that is 0 and for one that is not.
fn set_relations(e: &mut Engine, a: ScriptArgs, if_clear: u32, if_set: u32) -> bool {
    let Some([first, second, first_flag, second_flag]) = parse_into(e, a, [0; 4]) else {
        return false;
    };
    set_result(e, a.result, 0.0);
    if second != 0 && first != 0 {
        for (faction, other, flag) in [(first, second, first_flag), (second, first, second_flag)] {
            let relation = if flag == 0 { if_clear } else { if_set };
            typed_call!(
                crate::forms::FAMILY,
                0x005f_d430,
                crate::forms::methods::tesfaction_invoke_offset(
                    e,
                    crate::word_as(faction),
                    other,
                    relation
                )
            );
        }
    }
    true
}

/// Parses a faction and a flag. The setter gets a pushed 1 or 0.
fn faction_and_flag(e: &mut Engine, a: ScriptArgs) -> Option<(u32, u32)> {
    let [faction, flag] = parse_params(e, a, [0, 0])?;
    Some((faction, u32::from(flag != 0)))
}

// Typed from 005ce0c0
/// Sets or clears flag `0x40` of the parsed faction (`0047ebb0`).
pub fn set_faction_flag_40(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some((faction, on)) = faction_and_flag(e, a) else {
        return false;
    };
    typed_call!(
        crate::forms::FAMILY,
        0x0047_ebb0,
        actor_data_factions::set_flag_40(e, faction, crate::word_as(on)); words faction, on
    );
    true
}

// Typed from 005ce190
/// Sets or clears flag `0x10` of the parsed faction (`0047eb90`).
pub fn set_faction_flag_10(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some((faction, on)) = faction_and_flag(e, a) else {
        return false;
    };
    typed_call!(
        crate::forms::FAMILY,
        0x0047_eb90,
        actor_data_factions::set_flag_10(e, faction, crate::word_as(on)); words faction, on
    );
    true
}

// Typed from 005ce260
/// Sets or clears flag `0x20` of the parsed faction (`0047ebd0`).
pub fn set_faction_flag_20(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some((faction, on)) = faction_and_flag(e, a) else {
        return false;
    };
    typed_call!(
        crate::forms::FAMILY,
        0x0047_ebd0,
        actor_data_factions::set_flag_20(e, faction, crate::word_as(on)); words faction, on
    );
    true
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005c_8120, set_ally_or_friend(ScriptArgs) -> bool),
        entry!(0x005c_81f0, set_enemy_or_neutral(ScriptArgs) -> bool),
        entry!(0x005c_e0c0, set_faction_flag_40(ScriptArgs) -> bool),
        entry!(0x005c_e190, set_faction_flag_10(ScriptArgs) -> bool),
        entry!(0x005c_e260, set_faction_flag_20(ScriptArgs) -> bool),
    ]
}
