//! The script extender that can be built into the game program: xNVSE (`crates/nvse`).
//!
//! The game as it is released does not have it. It is a cargo feature of this crate (`nvse`), off
//! unless a build asks for it, and everything of the game program that touches it is in this
//! module: its rows of [`crate::fixes::FIXES`], its `Fallout.ini` keys, its place in the start-up
//! and what it tells a mod's installer. Outside it only the lists of rows in `fixes.rs` name it,
//! each line behind the feature, and one line without a feature: `NV_NVSE_EVENT_LOG` in
//! `TEST_VARIABLES` of `fixes.rs` (game-profile keeps the same list), a test's variable that
//! only xNVSE reads. One thing stays outside and is in every build: the port's own folder beside
//! the saves (`crate::mod_files`), which nothing writes to (on Windows the game pads' database reads
//! the player's lines from it). Taking xNVSE out of the game program is removing this module, those
//! lines, `data/extenders` and the feature. The check of the packed program
//! (`scripts/package-playtest.sh`, which `scripts/test-package-playtest.sh` tests, and
//! `scripts/package-playtest.ps1`) takes its names from `scripts/package-program-needles.txt`,
//! and from `data/extenders` only while it is there.

use engine::prelude::*;

#[cfg(feature = "nvse")]
pub mod xnvse;

/// The `Fallout.ini` keys of the extender this build may have: tables of rows as `data/game_ini.tsv`
/// holds them, which [`crate::game_ini::rows`] reads after that table's own. The generated
/// sections and Play.exe have the game's table only.
pub const INI_TABLES: &[&str] = &[
    #[cfg(feature = "nvse")]
    include_str!("../../data/extenders/xnvse.tsv"),
];

/// Installs the extender in a build that has it, after the rows
/// (`crate::install_rows_and_extenders`). Nothing in the game as it is released.
#[cfg_attr(not(feature = "nvse"), allow(unused_variables))]
pub(crate) fn install(engine: &mut Engine) {
    // xNVSE, in every preset (ADR-0016): after the rows, so its wraps wrap what is registered.
    // Vanilla content calls no extender opcode, and every change it makes to vanilla commands
    // is a row.
    #[cfg(feature = "nvse")]
    nvse::install(engine);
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
    /// The build without xNVSE has none of its keys and tells an installer of no extender; the
    /// build with it names it.
    #[test]
    fn a_build_tells_what_it_has() {
        assert_eq!(super::INI_TABLES.len(), usize::from(cfg!(feature = "nvse")));
        let provided = super::provided();
        assert_eq!(provided.len(), usize::from(cfg!(feature = "nvse")));
        assert!(provided.iter().all(|(name, _)| name == "nvse"));
    }
}
