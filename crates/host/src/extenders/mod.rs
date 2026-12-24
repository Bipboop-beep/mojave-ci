//! The four plugins that can be built into the game program: xNVSE, JIP LN NVSE, JohnnyGuitar
//! NVSE and UI Organizer (`crates/nvse`, `crates/jip`, `crates/johnnyguitar`, `crates/uio`).
//!
//! The game as it is released has none of them. Each is a cargo feature of this crate, off unless
//! a build asks for it (`nvse`, `jip`, `johnnyguitar`, `uio`; a feature turns on the ones its
//! plugin needs), and everything of the game program that touches one of them is in this module:
//! its rows of [`crate::fixes::FIXES`], its `Fallout.ini` keys, its place in the start-up and
//! what it tells a mod's installer. Outside it only the lists of rows in `fixes.rs` name them,
//! each line behind its feature, and one line without a feature: `NV_NVSE_EVENT_LOG` in
//! `TEST_VARIABLES` of `fixes.rs` (game-profile keeps the same list), a test's variable that
//! only xNVSE reads. One thing of theirs stays outside and is in every build: the folder for
//! mods' own files (`crate::mod_files`), which only JIP LN's commands write to (on Windows the
//! game pads' database reads the player's lines from it). Taking the plugins out of the game
//! program is removing this module, those lines, `data/extenders` and the features. The check
//! of the packed program (`scripts/package-playtest.sh`, which `scripts/test-package-playtest.sh`
//! tests, and `scripts/package-playtest.ps1`) takes its names from
//! `scripts/package-program-needles.txt`, and from `data/extenders` only while it is there.

use engine::prelude::*;

#[cfg(feature = "jip")]
pub mod jip_ln;
#[cfg(feature = "johnnyguitar")]
pub mod johnny_guitar;
#[cfg(feature = "uio")]
pub mod ui_organizer;
#[cfg(feature = "nvse")]
pub mod xnvse;

/// The `Fallout.ini` keys of the plugins this build has: tables of rows as `data/game_ini.tsv`
/// holds them, which [`crate::game_ini::rows`] reads after that table's own. The generated
/// sections and Play.exe have the game's table only.
pub const INI_TABLES: &[&str] = &[
    #[cfg(feature = "nvse")]
    include_str!("../../data/extenders/xnvse.tsv"),
    #[cfg(feature = "jip")]
    include_str!("../../data/extenders/jip_ln.tsv"),
    #[cfg(feature = "johnnyguitar")]
    include_str!("../../data/extenders/johnny_guitar.tsv"),
    #[cfg(feature = "uio")]
    include_str!("../../data/extenders/ui_organizer.tsv"),
];

/// Installs the plugins this build has, after the rows (`crate::install_rows_and_extenders`) and
/// in the order xNVSE loads them (a test here pins it). Nothing in the game as it is released.
#[cfg_attr(not(feature = "nvse"), allow(unused_variables))]
pub(crate) fn install(engine: &mut Engine) {
    // xNVSE, in every preset (ADR-0016): after the rows, so its wraps wrap what is registered.
    // Vanilla content calls no extender opcode, and every change it makes to vanilla commands
    // is a row.
    #[cfg(feature = "nvse")]
    nvse::install(engine);
    // JIP LN NVSE, xNVSE's plugin, right after it: its command slots, answering "not
    // installed" unless the row `NV_JIP_INSTALLED` (on in the fixes preset, set by
    // `fixes::install` before) switched it on (`crates/jip`).
    #[cfg(feature = "jip")]
    jip::install(engine);
    // JohnnyGuitar NVSE's editor ids, when their row is on (the fixes preset): xNVSE loads
    // johnnyguitarnvse.dll after jip_nvse.dll (`crates/johnnyguitar`); after JIP, so its light
    // slots stay JIP's.
    #[cfg(feature = "johnnyguitar")]
    johnnyguitar::install(engine);
    // UI Organizer, when its row is on: after JIP, as xNVSE loads ui_organizer.dll after
    // jip_nvse.dll (`crates/uio`).
    #[cfg(feature = "uio")]
    uio::install(engine);
}

/// The start-up log's lines on the plugins' state, after they installed: JIP's
/// ([`jip_ln::start_lines`]).
#[cfg(feature = "jip")]
pub(crate) fn start_lines(engine: &mut Engine) -> Vec<String> {
    jip_ln::start_lines(engine)
}

/// The start-up log's lines on the plugins' state: none without JIP.
#[cfg(not(feature = "jip"))]
pub(crate) fn start_lines(_: &mut Engine) -> Vec<String> {
    Vec::new()
}

/// The script extenders this build provides to a mod's installer, by name and version
/// (`mod_chooser::Places::extenders`): xNVSE.
#[cfg(feature = "nvse")]
pub fn provided() -> Vec<(String, String)> {
    vec![xnvse::provided()]
}

/// The script extenders this build provides to a mod's installer: none.
#[cfg(not(feature = "nvse"))]
pub fn provided() -> Vec<(String, String)> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    /// xNVSE before JIP, JIP before JohnnyGuitar, JohnnyGuitar before UI Organizer: JIP is
    /// xNVSE's plugin, and xNVSE loads the other two after it. A textual check of
    /// [`super::install`] (running it needs FalloutNV.exe's tables), as statements of their own (a
    /// commented-out call is no call); the build with all four is the one it speaks of.
    #[test]
    fn the_plugins_go_in_in_xnvses_order() {
        let text = include_str!("mod.rs");
        let body = text
            .split("pub(crate) fn install(")
            .nth(1)
            .and_then(|rest| rest.split("\n}\n").next())
            .expect("install in extenders/mod.rs");
        let at = |call: &str| {
            body.find(call)
                .unwrap_or_else(|| panic!("{call} in extenders::install"))
        };
        let order = [
            at("\n    nvse::install(engine);"),
            at("\n    jip::install(engine);"),
            at("\n    johnnyguitar::install(engine);"),
            at("\n    uio::install(engine);"),
        ];
        assert!(order.windows(2).all(|w| w[0] < w[1]), "{order:?}");
    }

    /// The build without a plugin has none of their keys and tells an installer of no extender;
    /// the build with xNVSE names it.
    #[test]
    fn a_build_tells_what_it_has() {
        let features = [
            cfg!(feature = "nvse"),
            cfg!(feature = "jip"),
            cfg!(feature = "johnnyguitar"),
            cfg!(feature = "uio"),
        ];
        assert_eq!(
            super::INI_TABLES.len(),
            features.iter().filter(|on| **on).count()
        );
        let provided = super::provided();
        assert_eq!(provided.len(), usize::from(cfg!(feature = "nvse")));
        assert!(provided.iter().all(|(name, _)| name == "nvse"));
        // A plugin's feature turns on the ones it needs (Cargo.toml).
        assert!(!cfg!(feature = "jip") || cfg!(feature = "nvse") && cfg!(feature = "uio"));
        assert!(
            !cfg!(feature = "johnnyguitar") && !cfg!(feature = "uio") || cfg!(feature = "nvse")
        );
    }
}
