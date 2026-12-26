//! Choose environment changes from the profile, pending settings and inherited names.

use super::{
    apply_choices, has_sections, ini_value, rows, with_sections, Settings, FIXES_SECTION,
    TEST_SWITCHES,
};

/// What Play.exe does with the game's variables for the player's options at one start.
#[derive(Debug, Default, PartialEq)]
pub struct Switches {
    /// The variable set before Play.exe started that makes the game's run a test, if one does.
    pub test: Option<&'static str>,
    /// The played profile's `Fallout.ini` has none of our sections (UTF-16, or there was nothing
    /// to make it from), so the game can't read the player's options there: they are passed.
    pub no_sections: bool,
    /// Taken out of the game's environment: in play the file decides, so nothing may beat it.
    pub removed: Vec<&'static str>,
    /// Passed on with the file's choices: a test never reads the file.
    pub passed: Vec<(&'static str, String)>,
    /// Set before Play.exe started and left as they are, in a test.
    pub kept: Vec<&'static str>,
}

/// The game's variables for the player's options (host `fixes.rs` reads them over the file).
/// `inherited` says whether a variable is set in Play.exe's own environment.
///
/// In play, all fourteen are taken out, so the profile's `Fallout.ini` decides. When a variable that
/// was set before makes the run a test ([`TEST_SWITCHES`], or a fix's own), the game ignores the
/// file and would run the original's behaviour with a test's defaults. So that a diagnostic run
/// plays like the player's game, the file's choices are passed on then: its value for each of
/// the fourteen, or the value a play run has when the file does not say, and each fix line that is
/// not commented out. A variable set before the start stays as it was set: nothing is taken out.
///
/// When the played profile's file has none of our sections (Play.exe leaves a UTF-16 file
/// alone, and makes none when there is nothing to make it from), the game can't find the
/// player's options in it, and a `settings.ini` stays: the choices then come from `settings`
/// (that file, when there is one) over the play defaults, as they would be in the file once
/// moved in. In play the fourteen are passed from there, each one set (over an inherited one too);
/// the fix lines are not, since a fix's own variable would make the run a test.
pub fn switches(
    fallout_ini: &str,
    settings: Option<&Settings>,
    inherited: impl Fn(&str) -> bool,
) -> Switches {
    let test = TEST_SWITCHES
        .iter()
        .copied()
        .chain(rows().filter(|r| r.0 == FIXES_SECTION).map(|r| r.2))
        .find(|name| inherited(name));
    let no_sections = !has_sections(fallout_ini);
    let mut out = Switches {
        test,
        no_sections,
        ..Switches::default()
    };
    if test.is_none() && !no_sections {
        out.removed = rows()
            .filter(|r| r.0 != FIXES_SECTION)
            .map(|r| r.2)
            .collect();
        return out;
    }
    // The choices as the file would hold them: the file's own, or settings.ini's moved into the
    // block as generated (the host table's defaults for what it does not say).
    let moved;
    let fallout_ini = if no_sections {
        moved = with_sections("").map_or_else(String::new, |seeded| {
            apply_choices(&seeded.text, settings).0
        });
        moved.as_str()
    } else {
        fallout_ini
    };
    let play = test.is_none();
    for (section, key, variable, default) in rows() {
        if play && section == FIXES_SECTION {
            continue;
        }
        if inherited(variable) && !play {
            if section != FIXES_SECTION {
                out.kept.push(variable);
            }
            continue;
        }
        let value = ini_value(fallout_ini, section, key).filter(|v| !v.is_empty());
        let flag = value.filter(|v| matches!(*v, "0" | "1"));
        let passed = match key {
            "sPreset" => Some(
                value
                    .filter(|v| {
                        v.eq_ignore_ascii_case("fixes") || v.eq_ignore_ascii_case("vanilla")
                    })
                    .map_or(default.to_string(), str::to_ascii_lowercase),
            ),
            "iMenuFrameLimit" => Some(
                value
                    .filter(|v| v.parse::<u32>().is_ok())
                    .unwrap_or(default)
                    .to_string(),
            ),
            "bBorderless" => Some(flag.unwrap_or(default).to_string()),
            // Who draws, in `NV_D3D9`'s words: the real Direct3D 9 for d3d9, wgpu (on Vulkan) for
            // vulkan; a value the game can't use is its default.
            "sRenderer" => {
                let word = value
                    .filter(|v| v.eq_ignore_ascii_case("vulkan") || v.eq_ignore_ascii_case("d3d9"))
                    .unwrap_or(default);
                Some(
                    if word.eq_ignore_ascii_case("d3d9") {
                        "real"
                    } else {
                        "wgpu"
                    }
                    .to_string(),
                )
            }
            "bSteppedThreads" => Some(
                if flag.unwrap_or(default) == "1" {
                    "stepped"
                } else {
                    "real"
                }
                .to_string(),
            ),
            "bRenderThread" => Some(flag.unwrap_or(default).to_string()),
            "bShowFrameRate" => Some(flag.unwrap_or(default).to_string()),
            "bAmbientOcclusion" => Some(flag.unwrap_or(default).to_string()),
            // A number, or its default (the game clamps it).
            "fAmbientOcclusionStrength" => Some(
                value
                    .filter(|v| v.parse::<f32>().is_ok_and(f32::is_finite))
                    .unwrap_or(default)
                    .to_string(),
            ),
            "bNotBackground" => Some(flag.unwrap_or(default).to_string()),
            "bSunShadows" => Some(flag.unwrap_or(default).to_string()),
            "bSunLightFromSky" => Some(flag.unwrap_or(default).to_string()),
            "bSunShadowsCharacters" => Some(flag.unwrap_or(default).to_string()),
            // How the world's still lit objects are drawn, in `NV_DRAW_ITEMS`' words; another word is the default.
            "sDrawItems" => Some(
                value
                    .filter(|v| matches!(*v, "0" | "1" | "check"))
                    .unwrap_or(default)
                    .to_string(),
            ),
            // A fix line: only one that is there and not commented out.
            _ => flag.map(str::to_string),
        };
        if let Some(value) = passed {
            out.passed.push((variable, value));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{rows, switches, Settings, Switches, FIXES_SECTION, TEST_SWITCHES};

    /// The played profile's file has none of our sections (UTF-16, or none could be made): in
    /// play the fourteen are passed from settings.ini over the play defaults, each one set, no fix
    /// line; in a test the same choices, what was set before kept.
    #[test]
    fn a_file_without_the_sections_gets_the_choices_as_variables() {
        let pairs = |list: &[(&'static str, &str)]| -> Vec<(&'static str, String)> {
            list.iter().map(|(n, v)| (*n, v.to_string())).collect()
        };
        let wide = "\u{ff}\u{fe}[\0G\0e\0n\0e\0r\0a\0l\0]\0";
        let settings = Settings::parse(
            "Borderless=0\nPreset=vanilla\nMenuFrameLimit=60\nNV_THREADS=stepped\nNV_HALF_LOADED_MOVE=0\n",
        );
        for text in [wide, "", "[General]\r\nx=1\r\n"] {
            let play = switches(text, Some(&settings), |name| name == "NV_PRESET");
            assert!(play.no_sections && play.test.is_none());
            assert!(play.removed.is_empty() && play.kept.is_empty());
            assert_eq!(
                play.passed,
                pairs(&[
                    ("NV_PRESET", "vanilla"),
                    ("NV_BORDERLESS", "0"),
                    ("NV_D3D9", "wgpu"),
                    ("NV_MENU_FRAME_LIMIT", "60"),
                    ("NV_SHOW_FPS", "0"),
                    ("NV_AO", "0"),
                    ("NV_AO_STRENGTH", "0.7"),
                    ("NV_SUN_SHADOWS", "0"),
                    ("NV_SUN_LIGHT_FROM_SKY", "1"),
                    ("NV_SUN_SHADOWS_CHARACTERS", "1"),
                    ("NV_DRAW_ITEMS", "0"),
                    ("NV_THREADS", "stepped"),
                    ("NV_RENDER_THREAD", "1"),
                    ("NV_NOT_BACKGROUND", "1"),
                ]),
                "{text:?}"
            );
        }
        // No settings.ini: the play defaults, borderless among them.
        let plain = switches(wide, None, |_| false);
        assert_eq!(
            plain.passed,
            pairs(&[
                ("NV_PRESET", "fixes"),
                ("NV_BORDERLESS", "1"),
                ("NV_D3D9", "wgpu"),
                ("NV_MENU_FRAME_LIMIT", "120"),
                ("NV_SHOW_FPS", "0"),
                ("NV_AO", "0"),
                ("NV_AO_STRENGTH", "0.7"),
                ("NV_SUN_SHADOWS", "0"),
                ("NV_SUN_LIGHT_FROM_SKY", "1"),
                ("NV_SUN_SHADOWS_CHARACTERS", "1"),
                ("NV_DRAW_ITEMS", "0"),
                ("NV_THREADS", "real"),
                ("NV_RENDER_THREAD", "1"),
                ("NV_NOT_BACKGROUND", "1"),
            ])
        );
        // A test: settings.ini's fix line too, the inherited one kept.
        let test = switches(wide, Some(&settings), |name| {
            name == "NV_SHOT" || name == "NV_THREADS"
        });
        assert_eq!(test.test, Some("NV_SHOT"));
        assert_eq!(test.kept, ["NV_THREADS"]);
        assert!(test
            .passed
            .contains(&("NV_HALF_LOADED_MOVE", "0".to_string())));
        assert!(!test.passed.iter().any(|(n, _)| *n == "NV_THREADS"));
    }

    /// The new lighting's strength in a test: the file's number as it is written (the game clamps
    /// it), the default for one that is no number.
    #[test]
    fn a_test_gets_the_files_lighting_strength_when_it_is_a_number() {
        let strength = |line: &str| {
            let ini = format!("[mojave-ci Display]\n{line}\n");
            switches(&ini, None, |name| name == "NV_SHOT")
                .passed
                .into_iter()
                .find(|(name, _)| *name == "NV_AO_STRENGTH")
                .map(|(_, value)| value)
        };
        assert_eq!(
            strength("fAmbientOcclusionStrength=0.85").as_deref(),
            Some("0.85")
        );
        assert_eq!(
            strength("fAmbientOcclusionStrength=3").as_deref(),
            Some("3")
        );
        assert_eq!(
            strength("fAmbientOcclusionStrength=strong").as_deref(),
            Some("0.7")
        );
        assert_eq!(
            strength("fAmbientOcclusionStrength=inf").as_deref(),
            Some("0.7")
        );
    }

    /// In play Play.exe takes the fourteen variables out; in a test, which never reads the file, it
    /// passes the file's choices on and leaves what was set before as it is.
    #[test]
    fn the_games_variables_follow_the_file_only_in_a_test() {
        let ini = "[mojave-ci General]\nsPreset=vanilla\n[mojave-ci Display]\nbBorderless=0\niFrameLimit=30\niMenuFrameLimit=90\nbShowFrameRate=bad\nfAmbientOcclusionStrength=0.9\n[mojave-ci Threads]\nbSteppedThreads=1\n[mojave-ci Fixes]\n;bHalfLoadedMove=1\nbScriptsAfterAITasks=0\nbTopicIndex=2\n";
        let fourteen = [
            "NV_PRESET",
            "NV_BORDERLESS",
            "NV_D3D9",
            "NV_MENU_FRAME_LIMIT",
            "NV_SHOW_FPS",
            "NV_AO",
            "NV_AO_STRENGTH",
            "NV_SUN_SHADOWS",
            "NV_SUN_LIGHT_FROM_SKY",
            "NV_SUN_SHADOWS_CHARACTERS",
            "NV_DRAW_ITEMS",
            "NV_THREADS",
            "NV_RENDER_THREAD",
            "NV_NOT_BACKGROUND",
        ];
        // Play: nothing passed, all fourteen out, whatever else is set.
        let sets: [&[&str]; 3] = [
            &[],
            &["NV_PRESET", "NV_THREADS"],
            &["NV_SAVE_OUT", "NV_D3D9"],
        ];
        for set in sets {
            let play = switches(ini, None, |name| set.contains(&name));
            assert_eq!(
                play,
                Switches {
                    removed: fourteen.to_vec(),
                    ..Switches::default()
                },
                "{set:?}"
            );
        }
        // A test by a starred variable: the file's values, the play defaults where it has none
        // or one that can't be used, its uncommented fix line; nothing taken out.
        let pairs = |list: &[(&'static str, &str)]| -> Vec<(&'static str, String)> {
            list.iter().map(|(n, v)| (*n, v.to_string())).collect()
        };
        let test = switches(ini, None, |name| name == "NV_FRAME_LOG");
        assert_eq!(test.test, Some("NV_FRAME_LOG"));
        assert!(test.removed.is_empty() && test.kept.is_empty());
        assert_eq!(
            test.passed,
            pairs(&[
                ("NV_PRESET", "vanilla"),
                ("NV_BORDERLESS", "0"),
                ("NV_D3D9", "wgpu"),
                ("NV_MENU_FRAME_LIMIT", "90"),
                ("NV_SHOW_FPS", "0"),
                ("NV_AO", "0"),
                ("NV_AO_STRENGTH", "0.9"),
                ("NV_SUN_SHADOWS", "0"),
                ("NV_SUN_LIGHT_FROM_SKY", "1"),
                ("NV_SUN_SHADOWS_CHARACTERS", "1"),
                ("NV_DRAW_ITEMS", "0"),
                ("NV_THREADS", "stepped"),
                ("NV_RENDER_THREAD", "1"),
                ("NV_NOT_BACKGROUND", "1"),
                ("NV_SCRIPTS_AFTER_AI_TASKS", "0"),
            ])
        );
        // A file that says nothing usable: a play run's values, so the test plays like the
        // player's game.
        let nothing = "[General]\nx=1\n[mojave-ci Display]\niMenuFrameLimit=bad\n";
        let plain = switches(nothing, None, |name| name == "NV_SHOT");
        assert_eq!(
            plain.passed,
            pairs(&[
                ("NV_PRESET", "fixes"),
                ("NV_BORDERLESS", "1"),
                ("NV_D3D9", "wgpu"),
                ("NV_MENU_FRAME_LIMIT", "120"),
                ("NV_SHOW_FPS", "0"),
                ("NV_AO", "0"),
                ("NV_AO_STRENGTH", "0.7"),
                ("NV_SUN_SHADOWS", "0"),
                ("NV_SUN_LIGHT_FROM_SKY", "1"),
                ("NV_SUN_SHADOWS_CHARACTERS", "1"),
                ("NV_DRAW_ITEMS", "0"),
                ("NV_THREADS", "real"),
                ("NV_RENDER_THREAD", "1"),
                ("NV_NOT_BACKGROUND", "1"),
            ])
        );
        // A fix's own variable makes a test too; what was set before the start is kept, not
        // passed and not taken out.
        let set = [
            "NV_HALF_LOADED_MOVE",
            "NV_PRESET",
            "NV_THREADS",
            "NV_SCRIPTS_AFTER_AI_TASKS",
        ];
        let pinned = switches(ini, None, |name| set.contains(&name));
        assert_eq!(pinned.test, Some("NV_HALF_LOADED_MOVE"));
        assert_eq!(pinned.kept, ["NV_PRESET", "NV_THREADS"]);
        assert!(pinned.removed.is_empty());
        assert_eq!(
            pinned.passed,
            pairs(&[
                ("NV_BORDERLESS", "0"),
                ("NV_D3D9", "wgpu"),
                ("NV_MENU_FRAME_LIMIT", "90"),
                ("NV_SHOW_FPS", "0"),
                ("NV_AO", "0"),
                ("NV_AO_STRENGTH", "0.9"),
                ("NV_SUN_SHADOWS", "0"),
                ("NV_SUN_LIGHT_FROM_SKY", "1"),
                ("NV_SUN_SHADOWS_CHARACTERS", "1"),
                ("NV_DRAW_ITEMS", "0"),
                ("NV_RENDER_THREAD", "1"),
                ("NV_NOT_BACKGROUND", "1"),
            ])
        );
        // Every starred name and every fix's variable is one.
        for name in TEST_SWITCHES
            .iter()
            .copied()
            .chain(rows().filter(|r| r.0 == FIXES_SECTION).map(|r| r.2))
        {
            assert_eq!(switches(ini, None, |n| n == name).test, Some(name));
        }
    }

    #[test]
    fn the_first_test_wins_and_draw_items_is_case_sensitive() {
        for (word, expected) in [("check", "check"), ("CHECK", "0")] {
            let ini = format!(
                "[mojave-ci Display]\nsDrawItems={word}\n[mojave-ci Fixes]\nbHalfLoadedMove=0\n"
            );
            let choices = switches(&ini, None, |name| {
                matches!(name, "NV_SHOT" | "NV_TRACE_LIST" | "NV_HALF_LOADED_MOVE")
            });
            assert_eq!(choices.test, Some("NV_TRACE_LIST"));
            assert!(!choices.kept.contains(&"NV_HALF_LOADED_MOVE"));
            assert!(!choices
                .passed
                .iter()
                .any(|(name, _)| *name == "NV_HALF_LOADED_MOVE"));
            assert!(choices
                .passed
                .contains(&("NV_DRAW_ITEMS", expected.to_string())));
        }
    }
}
