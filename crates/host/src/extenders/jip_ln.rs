//! JIP LN NVSE built in (`crates/jip`, the feature `jip`): its rows, which set flags the crate
//! reads, and the start-up log's lines on its state.

use crate::fixes::Fix;
use engine::prelude::*;

/// JIP LN NVSE answers "installed" (step 3.10's switch; on in the fixes preset with [`super::ui_organizer::UIO`] and
/// [`super::xnvse::KEEP_COSAVE_PLUGINS`], off in vanilla): its identity, its place in xNVSE's list of
/// plugins, its built commands' names and handlers, its hooks and its own always-on patches;
/// the JIP rows ([`JIP_VANILLA_COMMANDS`], [`JIP_GAME_PATCHES`], [`JIP_COSAVE_FIXES`]) then follow
/// their own switches. The row sets a flag; `jip::install` (after xNVSE, in
/// [`super::install`]) reads it. Off, JIP answers "not installed", as on main before the
/// row: the same records, the same registrations.
pub const JIP_INSTALLED: Fix = Fix {
    name: "JIP LN NVSE built in",
    env: "NV_JIP_INSTALLED",
    addresses: &[],
    summary: "JIP LN NVSE answers \"installed\" to mods (MCM, oHUD and others that need it), with all its commands, its hooks and the game patches built so far (the README gives the counts)",
    install: install_jip_installed,
};

fn install_jip_installed(e: &mut Engine) {
    jip::set_answers_installed(e, true);
}

/// JohnnyGuitar NVSE's corrections of JIP LN NVSE's co-save (`SerializationFixes`), a flag
/// `crates/jip` reads: JIP's extra data written with the right sizes as version 2, JIP's own
/// version 1 not read, an unloaded owner's script variables skipped whole.
pub const JIP_COSAVE_FIXES: Fix = Fix {
    name: "JIP co-save fixes",
    env: "NV_JIP_COSAVE_FIX",
    addresses: &[],
    summary:
        "JIP LN NVSE's co-save as JohnnyGuitar NVSE corrects it: extra data with the right sizes (version 2), the damaged version 1 not read",
    install: install_jip_cosave_fixes,
};

fn install_jip_cosave_fixes(e: &mut Engine) {
    jip::cosave::set_johnny_guitar_fixes(e, true);
}

/// JIP LN NVSE's versions of seven of the game's own commands (`InitCmdPatches`: `MenuMode`,
/// `GetItemCount`, `GetContainer`, `IsInList`, `GetHitLocation`, `HasPerk`, `GetNVSEVersionFull` at
/// `0x127D`), a flag `crates/jip` reads: they change vanilla commands, so they are a row (ADR-0016
/// §5). They take effect only once JIP answers "installed" (the row [`JIP_INSTALLED`], on in
/// the fixes preset).
pub const JIP_VANILLA_COMMANDS: Fix = Fix {
    name: "JIP vanilla commands",
    env: "NV_JIP_VANILLA_CMDS",
    addresses: &[],
    summary:
        "JIP LN NVSE's versions of seven of the game's commands (MenuMode, GetItemCount, IsInList, HasPerk for followers, ...), once JIP is built in",
    install: install_jip_vanilla_commands,
};

fn install_jip_vanilla_commands(e: &mut Engine) {
    jip::overrides::set_vanilla_commands(e, true);
}

/// JIP LN NVSE's game patches (its changes to the game's own code: `InitGamePatches`, the
/// `[GamePatches]` switches of the player's `jip_nvse.ini`, step 3.9), a flag `crates/jip` reads:
/// they change the game for every player, so they are a row (ADR-0016 §5). They take effect only
/// once JIP answers "installed" (the row [`JIP_INSTALLED`], on in the fixes preset); JIP's own
/// wraps then go over the rows installed here (the dialogue topic index at `0061a310`).
pub const JIP_GAME_PATCHES: Fix = Fix {
    name: "JIP game patches",
    env: "NV_JIP_GAME_PATCHES",
    addresses: &[],
    summary:
        "JIP LN NVSE's changes to the game's own code, on with JIP; some change play for every player (JIP's hit damage, the V.A.T.S. damage multiplier on the player, vendors' repair up to 100%, 2-second corner messages, Ctrl/Shift quantity keys)",
    install: install_jip_game_patches,
};

fn install_jip_game_patches(e: &mut Engine) {
    jip::game_patches::set_row(e, true);
}

/// The start-up log's lines on JIP's state, after it installed (`row_on`: its row asked for it;
/// `answers_installed`: it does): none when it is off as asked or on as asked. (With real threads
/// JIP's own data no longer makes a thread wait: its aux variables and item data have their own
/// locks, and xNVSE's string variables (which `AuxVarGetFltCond` reads its name from) theirs. A
/// mod's event script run from another thread (JIP's actor, world and UI event hooks) still takes
/// xNVSE's shared state and waits for the main thread a moment; docs/FIXES.md and the INI row say
/// so, the log does not.)
fn start_lines_from(row_on: bool, answers_installed: bool) -> Vec<String> {
    let mut lines = Vec::new();
    if row_on && !answers_installed {
        lines.push(
            "JIP LN NVSE: its row is on but JIP installed before reading it: it answers \"not installed\""
                .to_string(),
        );
    }
    lines
}

/// [`start_lines_from`] JIP's state in `engine`.
pub(crate) fn start_lines(engine: &mut Engine) -> Vec<String> {
    let jip = engine.ext::<jip::Jip>();
    start_lines_from(jip.row_on, jip.answers_installed)
}

#[cfg(test)]
mod tests {
    use super::super::ui_organizer::UIO;
    use super::super::xnvse::KEEP_COSAVE_PLUGINS;
    use super::*;
    use crate::fixes::tests::{env_of, no_env, with_ini};
    use crate::fixes::{install, Choice, Preset, OFF_IN_EVERY_PRESET, PLAY_THREADS};

    /// Step 3.10's switch (JIP LN NVSE answering "installed") follows the preset with UI Organizer
    /// and the co-save keep row: on in `fixes`, off in vanilla, however the preset is
    /// chosen: the default, the settings file, `NV_PRESET`, Fallout.ini's `sPreset`.
    #[test]
    fn jip_and_uio_follow_the_preset() {
        assert_eq!(JIP_INSTALLED.env, "NV_JIP_INSTALLED");
        for row in [&JIP_INSTALLED, &UIO, &KEEP_COSAVE_PLUGINS] {
            assert!(!OFF_IN_EVERY_PRESET.contains(&row.env), "{}", row.name);
        }
        let choices = [
            Choice::vanilla(),
            Choice::from_parts(None, no_env).unwrap(),
            Choice::from_parts(Some("Preset=fixes\n"), no_env).unwrap(),
            Choice::from_parts(Some("Preset=vanilla\n"), no_env).unwrap(),
            Choice::from_parts(None, env_of(&[("NV_PRESET", "fixes")])).unwrap(),
            Choice::from_parts(None, env_of(&[("NV_PRESET", "vanilla")])).unwrap(),
            with_ini(None, "[nv-rs General]\nsPreset=fixes\n", &[]),
            with_ini(None, "[nv-rs General]\nsPreset=vanilla\n", &[]),
        ];
        for choice in &choices {
            let fixes = choice.preset == Preset::Fixes;
            for row in [&JIP_INSTALLED, &UIO, &KEEP_COSAVE_PLUGINS] {
                assert_eq!(choice.is_on(row), fixes, "{} {choice:?}", row.name);
            }
        }
        assert_eq!(
            choices
                .iter()
                .map(|c| c.preset == Preset::Fixes)
                .collect::<Vec<_>>(),
            [false, true, true, false, true, false, true, false]
        );
        // The other JIP rows still follow the preset.
        assert!(choices[1].is_on(&JIP_GAME_PATCHES));
        assert!(!choices[0].is_on(&JIP_GAME_PATCHES));
    }

    /// The switch from its variable: `1` on, `0` off, anything else a stop. Alone it makes the run
    /// a test (vanilla, so the other JIP rows are off); with `NV_PRESET=fixes` the fixes preset's
    /// JIP rows are on with it, and the threads stepped, as a test's are.
    #[test]
    fn jip_installed_from_its_variable() {
        let alone = Choice::from_parts(None, env_of(&[("NV_JIP_INSTALLED", "1")])).unwrap();
        assert!(alone.is_on(&JIP_INSTALLED));
        assert_eq!(alone.preset, Preset::Vanilla);
        assert!(!alone.is_on(&JIP_GAME_PATCHES));
        let fixes = Choice::from_parts(
            None,
            env_of(&[("NV_JIP_INSTALLED", " 1 "), ("NV_PRESET", "fixes")]),
        )
        .unwrap();
        assert!(fixes.is_on(&JIP_INSTALLED));
        assert!(fixes.is_on(&JIP_GAME_PATCHES));
        assert!(fixes.is_on(&JIP_VANILLA_COMMANDS));
        assert!(fixes.is_on(&JIP_COSAVE_FIXES));
        assert!(fixes.is_on(&UIO), "UIO with the fixes preset");
        assert_eq!(fixes.threads, "stepped");
        assert!(fixes.describe().contains(JIP_INSTALLED.name));
        let off = Choice::from_parts(
            None,
            env_of(&[("NV_JIP_INSTALLED", "0"), ("NV_PRESET", "fixes")]),
        )
        .unwrap();
        assert!(!off.is_on(&JIP_INSTALLED));
        assert!(!off.describe().contains(JIP_INSTALLED.name));
        assert!(Choice::from_parts(None, env_of(&[("NV_JIP_INSTALLED", "yes")])).is_err());
    }

    /// The switch from Fallout.ini (a launcher's play run): `[nv-rs Fixes] bJIPInstalled=0` off;
    /// `1`, commented out or misspelt on (the fixes preset decides); the run stays a play run (fixes
    /// preset, its threads); the variable makes a test run instead.
    #[test]
    fn jip_installed_from_fallout_ini() {
        let on = with_ini(None, "[nv-rs Fixes]\nbJIPInstalled=1\n", &[]);
        assert!(on.is_on(&JIP_INSTALLED));
        assert_eq!(on.preset, Preset::Fixes, "a player's line is not a test");
        assert!(on.is_on(&JIP_GAME_PATCHES));
        let off = with_ini(None, "[nv-rs Fixes]\nbJIPInstalled=0\n", &[]);
        assert!(!off.is_on(&JIP_INSTALLED));
        assert_eq!(off.preset, Preset::Fixes);
        assert!(off.is_on(&UIO), "its own switch");
        // UI Organizer turns off by its own key; JIP and the preset stay.
        let c = with_ini(None, "[nv-rs Fixes]\nbUIO=0\n", &[]);
        assert!(!c.is_on(&UIO));
        assert!(c.is_on(&JIP_INSTALLED));
        assert_eq!(c.preset, Preset::Fixes);
        for text in [
            "[nv-rs Fixes]\n;bJIPInstalled=0\n",
            "[nv-rs Fixes]\nbJIPInstall=1\n",
            "[nv-rs Fixes]\nbJIP=1\n",
            "[nv-rs Display]\nbJIPInstalled=1\n",
        ] {
            assert!(with_ini(None, text, &[]).is_on(&JIP_INSTALLED), "{text}");
        }
        // A play run keeps its threads: real unless the file asks for stepped ones.
        assert_eq!(on.threads, PLAY_THREADS);
        let stepped = with_ini(
            None,
            "[nv-rs Fixes]\nbJIPInstalled=1\n[nv-rs Threads]\nbSteppedThreads=1\n",
            &[],
        );
        assert!(stepped.is_on(&JIP_INSTALLED));
        assert_eq!(stepped.threads, "stepped");
        // The variable in a launcher's run makes it a test, which never reads the file: on, in
        // vanilla, with stepped threads, whatever the file says.
        let variable = with_ini(
            None,
            "[nv-rs Fixes]\nbJIPInstalled=0\n",
            &[("NV_JIP_INSTALLED", "1")],
        );
        assert!(variable.is_on(&JIP_INSTALLED));
        assert_eq!(variable.preset, Preset::Vanilla);
        assert_eq!(variable.threads, "stepped");
        assert!(!variable.is_on(&KEEP_COSAVE_PLUGINS));
        let row = crate::game_ini::rows()
            .into_iter()
            .find(|r| r.switch == JIP_INSTALLED.env)
            .expect("the row's Fallout.ini key");
        assert_eq!((row.key, row.default), ("bJIPInstalled", "1"));
    }

    /// The row reaches JIP before it installs: off in vanilla, on in the fixes preset and with its
    /// variable.
    #[test]
    fn the_row_switches_jip_before_it_installs() {
        let row_on = |choice: &Choice| {
            let mut e = Engine::new();
            install(&mut e, choice);
            e.ext::<jip::Jip>().row_on
        };
        assert!(!row_on(&Choice::vanilla()));
        assert!(row_on(&Choice::from_parts(None, no_env).unwrap()));
        assert!(!row_on(
            &Choice::from_parts(None, env_of(&[("NV_JIP_INSTALLED", "0")])).unwrap()
        ));
        assert!(row_on(
            &Choice::from_parts(
                None,
                env_of(&[("NV_JIP_INSTALLED", "1"), ("NV_PRESET", "fixes")])
            )
            .unwrap()
        ));
        assert!(row_on(
            &Choice::from_parts(None, env_of(&[("NV_JIP_INSTALLED", "1")])).unwrap()
        ));
    }

    /// The log says when JIP's row was on but JIP did not read it; nothing when JIP is off as asked
    /// or on as asked (with real threads too: JIP's own data no longer makes a thread wait; a mod's
    /// event script run from another thread still waits for the main thread a moment, which
    /// docs/FIXES.md and the INI row say, not the log).
    #[test]
    fn jip_start_lines_say_what_jip_is() {
        assert!(start_lines_from(false, false).is_empty());
        assert!(start_lines_from(true, true).is_empty());
        let unread = start_lines_from(true, false);
        assert_eq!(unread.len(), 1);
        assert!(unread[0].contains("not installed"), "{unread:?}");
    }
}
