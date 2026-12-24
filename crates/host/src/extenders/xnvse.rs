//! xNVSE built in (`crates/nvse`, the feature `nvse`): its rows, which set flags the crate reads,
//! and what the mod installer is told of it.

use crate::fixes::Fix;
use engine::prelude::*;

/// xNVSE by name and version, as a mod's installer asks for it (`mod_chooser::Places::extenders`).
pub(crate) fn provided() -> (String, String) {
    let (major, minor, beta) = nvse::VERSION;
    ("nvse".to_owned(), format!("{major}.{minor}.{beta}"))
}

/// The built-in script extender's rows (docs/FIXES.md, "The script extender"): each sets a flag
/// `crates/nvse` reads, at no exe address of its own.
pub const KEEP_COSAVE_PLUGINS: Fix = Fix {
    name: "co-save keeps other plugins",
    env: "NV_COSAVE_KEEP",
    addresses: &[],
    summary:
        "a co-save's sections of plugins not built in (JohnnyGuitar NVSE's, ShowOff's, ...) are written back while the same files are loaded",
    install: install_keep_cosave_plugins,
};

fn install_keep_cosave_plugins(e: &mut Engine) {
    nvse::saveload::set_keep_other_plugins(e, true);
}

pub const SCRIPT_ERROR_GUARD: Fix = Fix {
    name: "script error loop guard",
    env: "NV_NVSE_ERROR_GUARD",
    addresses: &[],
    summary: "an error inside a RuntimeScriptError handler is not sent to the handlers again; a JIP batch script or snippet running itself stops 64 deep",
    install: install_script_error_guard,
};

fn install_script_error_guard(e: &mut Engine) {
    nvse::events::set_error_guard(e, true);
}

pub const IMOD_EVENT_FORM_CHECK: Fix = Fix {
    name: "image-space event form check",
    env: "NV_NVSE_IMOD_CHECK",
    addresses: &[],
    summary:
        "OnRemoveIMOD only for a modifier form's instance that ran out (not depth of field or blur)",
    install: install_imod_event_form_check,
};

fn install_imod_event_form_check(e: &mut Engine) {
    nvse::call_sites::set_imod_form_check(e, true);
}

pub const INVENTORY_REFERENCE_CHECKS: Fix = Fix {
    name: "script reference checks",
    env: "NV_NVSE_INVREF_CHECK",
    addresses: &[],
    summary: "a reference handed to a script with parts missing no longer stops the game: an inventory reference with no base form or cell, or a door whose teleport or lock data or linked door is missing, answers 0 in the door, key and cell owner commands (GetLinkedDoor, GetDoorTeleportX..Rot, SetDoorTeleport, SetOpenKey, GetParentCellOwner, GetParentCellOwningFactionRequiredRank); and the inventory references' own slips: a removed stack leaves the container's entry before its data is freed, a sale ends with its event, a container entry without a form is passed over; HasOwnership and IsOwned on a reference with no cell or base form answer 0, the cell scans pass over a reference with no base form, and GetNextRef on a scan that ended in the console or was never built answers as its first call did (the error, 0); GetDoorSound on a door without that sound answers 0 (and on no form prints nothing in the console), GetLevCreatureRefs and GetLevCharacterRefs pass over a leveled entry without a form, GenericCheckForm passes over an empty node of the list, and IsRefInList finds nothing in a reference's missing base form",
    install: install_inventory_reference_checks,
};

fn install_inventory_reference_checks(e: &mut Engine) {
    nvse::invref::set_checks(e, true);
}

pub const SCRIPT_SIZE_CAPS: Fix = Fix {
    name: "script array and string size caps",
    env: "NV_NVSE_SIZE_CAPS",
    addresses: &[],
    summary:
        "arrays the script commands make or grow stop at 8,388,608 elements; an empty text replaced a given number of times stops at 64 MiB; a format string the C runtime refuses or has no memory for is made safely instead of ending the game",
    install: install_script_size_caps,
};

fn install_script_size_caps(e: &mut Engine) {
    nvse::commands::array::set_fix(e, nvse::commands::array::SIZE_CAPS, true);
}

pub const SCRIPT_NULL_GUARD: Fix = Fix {
    name: "script missing array guard",
    env: "NV_NVSE_NULL_GUARD",
    addresses: &[],
    summary:
        "ar_Count and ar_GetNth on a missing array answer 0, and a format string's string outside the game's memory ends the text, instead of stopping the game",
    install: install_script_null_guard,
};

fn install_script_null_guard(e: &mut Engine) {
    nvse::commands::array::set_fix(e, nvse::commands::array::NULL_GUARD, true);
}

pub const SCRIPT_CYCLE_GUARD: Fix = Fix {
    name: "script array cycle guard",
    env: "NV_NVSE_CYCLE_GUARD",
    addresses: &[],
    summary:
        "a deep copy, deep compare or dump of an array that holds itself ends where it meets itself again, instead of running out of stack",
    install: install_script_cycle_guard,
};

fn install_script_cycle_guard(e: &mut Engine) {
    nvse::commands::array::set_fix(e, nvse::commands::array::CYCLE_GUARD, true);
}

pub const SCRIPT_LIST_GUARD: Fix = Fix {
    name: "script list and scan guard",
    env: "NV_NVSE_LIST_GUARD",
    addresses: &[],
    summary:
        "an inventory list or a form list the script commands walk that runs back into itself, GetPaired asking for the same stack again, or a cell scan (GetFirstRef, GetNumRefs, GetRefs and the rest) whose depth takes it past the cell grid's 8-bit positions ends the walk; a name xNVSE copies into a 256- or 512-byte buffer (GetAgeClass's race name, AddAnimation's and DelAnimation's name, the setting and file names GetNumericGameSetting, IsModLoaded and the rest take) is read whole when it is longer; the list SetHotkeyItem gives a stack gets the game's vtable; the token commands (GetTokenValue, SetTokenValue and the rest) answer for an item only in the base container (the Pip-Boy, for one); OutputLocalMapPicturesOverride draws the whole grid square; none of these stops or hangs the game",
    install: install_script_list_guard,
};

fn install_script_list_guard(e: &mut Engine) {
    nvse::commands::array::set_fix(e, nvse::commands::array::LIST_GUARD, true);
}

/// xNVSE's argument reader for the game's own commands where they carry an inline expression
/// (ADR-0016 §5's `xnvse.extract_args`; `nvse::args::set_game_inline`): a line of a game command
/// with `0xFFFF` (the new script language's arguments, a parenthesised argument compiled at run
/// time or by xNVSE's GECK) is read by xNVSE's reader, as xNVSE's entry jump reads every line;
/// a line without one is the exe's read. Off, the exe reads such a line as the game without
/// xNVSE does: a string argument's length read as -1, a copy of 4 GB, the game's own crash.
pub const XNVSE_EXTRACT_ARGS: Fix = Fix {
    name: "game commands read xNVSE's argument expressions",
    env: "NV_NVSE_EXTRACT_ARGS",
    addresses: &[],
    summary: "a game command's argument written as an xNVSE expression (in parentheses, or any argument in the new script language, and in mods compiled with xNVSE's GECK) is compiled and read as xNVSE reads it, inside set and if too; other lines are read by the game's own reader as before; off, such an argument is read by the game's reader, which can crash the game on a string, as without xNVSE",
    install: install_xnvse_extract_args,
};

fn install_xnvse_extract_args(e: &mut Engine) {
    nvse::args::set_game_inline(e, true);
}

pub const SCRIPT_UI_SORT_PATHS: Fix = Fix {
    name: "script UI list sort by nested paths",
    env: "NV_NVSE_UI_SORT_PATHS",
    addresses: &[],
    summary:
        "SortUIListBox with a key, destination or increment path through a child tile finds it on every item; xNVSE finds it only on the first and the list does not sort",
    install: install_script_ui_sort_paths,
};

fn install_script_ui_sort_paths(e: &mut Engine) {
    nvse::commands::array::set_fix(e, nvse::commands::array::UI_SORT_PATHS, true);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The row `xnvse.extract_args` sets the flag `crates/nvse` reads (off until it runs).
    #[test]
    fn the_extract_args_row_turns_on_xnvses_reader_for_game_lines() {
        let mut e = Engine::new();
        assert!(!nvse::args::game_inline(&mut e));
        (XNVSE_EXTRACT_ARGS.install)(&mut e);
        assert!(nvse::args::game_inline(&mut e));
    }
}
