//! JohnnyGuitar NVSE built in (`crates/johnnyguitar`, the feature `johnnyguitar`): its rows, which
//! set flags the crate reads.

use crate::fixes::Fix;
use engine::prelude::*;

/// JohnnyGuitar NVSE's editor-id restoration built in (`crates/johnnyguitar`), a flag the crate
/// reads at its install: every loaded form keeps the editor id its record gives it, so text
/// compiled while the game runs (the console, script runner files, `CompileScript`, lambdas from
/// text) finds `PlayerRef` or `Caps001` by name, as with JohnnyGuitar installed (VNV installs it).
/// Off (vanilla): the game's own few names, as without JohnnyGuitar.
pub const JG_EDITOR_IDS: Fix = Fix {
    name: "JohnnyGuitar's editor ids",
    env: "NV_JG_EDITOR_IDS",
    addresses: &[],
    summary: "JohnnyGuitar NVSE's editor ids built in: every form keeps its editor id, so the console, script runner files and scripts compiled from text find forms such as PlayerRef by name, as on a VNV setup",
    install: install_jg_editor_ids,
};

fn install_jg_editor_ids(e: &mut Engine) {
    johnnyguitar::set_on(e, true);
}

/// JohnnyGuitar NVSE answers "installed" (off in every preset, [`crate::fixes::OFF_IN_EVERY_PRESET`], until mods that need
/// it are proven in the game): in xNVSE's list of plugins (version 5.28), its 375 command slots in the table
/// with the built commands named and answering, its version line at the start, the camera copy
/// `WorldToScreen` uses. Its editor ids come with it, as with the real plugin. The row sets a flag
/// `johnnyguitar::install` reads.
pub const JG_INSTALLED: Fix = Fix {
    name: "JohnnyGuitar NVSE built in (for testing)",
    env: "NV_JG_INSTALLED",
    addresses: &[],
    summary: "for testing, off in every preset: JohnnyGuitar NVSE answers \"installed\" to mods (ISControl and others that need it), with the commands built so far and its editor ids",
    install: install_jg_installed,
};

fn install_jg_installed(e: &mut Engine) {
    johnnyguitar::set_answers_installed(e, true);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixes::tests::{env_of, no_env, with_ini};
    use crate::fixes::{install, Choice, OFF_IN_EVERY_PRESET};

    /// JohnnyGuitar's editor ids: on in the fixes preset, off in vanilla, its own key or variable over
    /// both; installed, the built-in is on exactly when the row is.
    #[test]
    fn jg_editor_ids_follow_the_preset() {
        assert!(!Choice::vanilla().is_on(&JG_EDITOR_IDS));
        assert!(Choice::from_parts(None, no_env)
            .unwrap()
            .is_on(&JG_EDITOR_IDS));
        let off = with_ini(
            None,
            "[nv-rs Fixes]
bJGEditorIDs=0
",
            &[],
        );
        assert!(!off.is_on(&JG_EDITOR_IDS));
        let on = Choice::from_parts(
            None,
            env_of(&[("NV_JG_EDITOR_IDS", "1"), ("NV_PRESET", "vanilla")]),
        )
        .unwrap();
        assert!(on.is_on(&JG_EDITOR_IDS));
        for choice in [
            Choice::from_parts(None, no_env).unwrap(),
            off,
            Choice::vanilla(),
        ] {
            let mut e = Engine::new();
            install(&mut e, &choice);
            johnnyguitar::install(&mut e);
            assert_eq!(johnnyguitar::on(&e), choice.is_on(&JG_EDITOR_IDS));
        }
    }

    /// JohnnyGuitar answering "installed": off in every preset, on only by its own variable (or
    /// `Fallout.ini` line), and then its editor ids are on too.
    #[test]
    fn jg_installed_is_off_in_every_preset() {
        assert!(OFF_IN_EVERY_PRESET.contains(&JG_INSTALLED.env));
        assert!(!Choice::vanilla().is_on(&JG_INSTALLED));
        let fixes = Choice::from_parts(None, env_of(&[("NV_PRESET", "fixes")])).unwrap();
        assert!(!fixes.is_on(&JG_INSTALLED));
        let on = Choice::from_parts(None, env_of(&[("NV_JG_INSTALLED", "1")])).unwrap();
        assert!(on.is_on(&JG_INSTALLED));
    }
}
