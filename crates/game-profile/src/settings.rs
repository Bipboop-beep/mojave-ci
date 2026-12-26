//! `userdata\settings.ini`: `Name=Value` lines older previews' Settings.cmd wrote before the
//! player's options moved into the game's `Fallout.ini`, and the launcher's Settings screen writes
//! until a profile is made ready. Play.exe moves
//! it into the profiles' files once (`game_ini.rs`) and renames it `settings.ini.migrated`.
//! `Preset` and `MenuFrameLimit` are checked as the game would read them
//! ([`Settings::game_switches`]); names the launcher doesn't know are passed over.
use std::collections::BTreeMap;

/// The launcher's own screens' frames a second with no `MenuFrameLimit=` line.
const MENU_FRAME_LIMIT: u32 = 120;

mod ini_read;
pub use ini_read::{decode, ini_value};

/// The file's settings.
#[derive(Debug, Default, PartialEq)]
pub struct Settings(pub BTreeMap<String, String>);

impl Settings {
    pub fn parse(text: &str) -> Settings {
        let mut map = BTreeMap::new();
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            if let Some((name, value)) = line.split_once('=') {
                // The last line of a name wins, its case aside, as the game and the Settings screen read it.
                let name = name.trim();
                map.retain(|k: &String, _| !k.eq_ignore_ascii_case(name));
                map.insert(name.to_string(), value.trim().to_string());
            }
        }
        Settings(map)
    }

    fn get(&self, name: &str) -> &str {
        self.0.get(name).map_or("", String::as_str)
    }

    /// The `Borderless=` line's choice: `0` is the window as the game makes it, anything else the
    /// borderless window. `None` with no line or an empty one: nothing was chosen here.
    pub fn borderless(&self) -> Option<bool> {
        match self.get_any_case("Borderless").map(str::trim) {
            None | Some("") => None,
            Some("0") => Some(false),
            Some(_) => Some(true),
        }
    }

    /// A setting by its name compared without case, as the game reads `Preset`.
    fn get_any_case(&self, name: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    /// The game's fixes preset and the launcher screens' frame limit as switches, `NV_PRESET`
    /// (`fixes` or `vanilla`) and `NV_MENU_FRAME_LIMIT` (frames a second, 0 for the default), from
    /// `Preset=` and `MenuFrameLimit=`: the fixes and 120 (the default, host `fixes.rs`) when a
    /// line is missing or empty. A value the game wouldn't take is an error the player reads,
    /// never a silent default. An old `FrameLimit=` line sets nothing.
    pub fn game_switches(&self) -> Result<[(&'static str, String); 2], String> {
        let preset = match self.get_any_case("Preset").map(str::trim) {
            None | Some("") => "fixes".to_string(),
            Some(v) if v.eq_ignore_ascii_case("fixes") => "fixes".to_string(),
            Some(v) if v.eq_ignore_ascii_case("vanilla") => "vanilla".to_string(),
            Some(v) => return Err(format!("Preset={v} (it can be fixes or vanilla)")),
        };
        let menu = match self.get_any_case("MenuFrameLimit").map(str::trim) {
            None | Some("") => MENU_FRAME_LIMIT,
            Some(v) => v.parse::<u32>().map_err(|_| {
                format!("MenuFrameLimit={v} (it can be a number, 0 for the default)")
            })?,
        };
        Ok([
            ("NV_PRESET", preset),
            ("NV_MENU_FRAME_LIMIT", menu.to_string()),
        ])
    }

    /// The `FalloutPrefs.ini` lines these settings set, by the game's own names: resolution,
    /// anti-aliasing and anisotropic filtering. The borderless window's `bFull Screen=0` is not
    /// among them: Play.exe sets it at every start from what the profile's `Fallout.ini` says
    /// once these settings are in it (`prepare_profile`), so the two can't disagree.
    pub fn prefs_lines(&self) -> Vec<(String, String)> {
        let mut set = Vec::new();
        let times = |v: &str| match v {
            "Off" => Some(0u32),
            v => v.strip_suffix('x').and_then(|n| n.parse().ok()),
        };
        if let Some((w, h)) = self.get("Resolution").split_once('x') {
            if w.parse::<u32>().is_ok() && h.parse::<u32>().is_ok() {
                set.push(("iSize W".into(), w.into()));
                set.push(("iSize H".into(), h.into()));
            }
        }
        if let Some(n) = times(self.get("AntiAliasing")) {
            set.push(("iMultiSample".into(), n.to_string()));
        }
        if let Some(n) = times(self.get("Anisotropy")) {
            set.push(("iMaxAnisotropy".into(), n.to_string()));
        }
        set
    }
}

/// `prefs` (a `FalloutPrefs.ini`) with these lines set in its `[Display]` section, where the game
/// reads them, one at a time by [`crate::game_ini::set_key`]: the same rule as every other writer
/// of Play.exe and the Settings screen, and as Windows' own (measured, measure/ini/repeated-sections.md):
/// only the first `[Display]` of the file, names compared without case, so a later `[Display]`
/// the game never reads is left as it is. A missing key goes under the first `[Display]`; a
/// missing section is added at the end. Every other byte stays, line ends included.
pub fn apply_to_prefs(prefs: &str, lines: &[(String, String)]) -> String {
    lines.iter().fold(prefs.to_string(), |text, (name, value)| {
        crate::game_ini::set_key(&text, "Display", name, value)
    })
}

/// The name a moved `settings.ini` gets: `settings.ini.migrated`, or with the first free number
/// after it (`settings.ini.migrated.2`, ...) when an earlier one is there. An earlier one is
/// never replaced.
pub fn migrated_name(settings: &std::path::Path) -> std::path::PathBuf {
    let mut base = settings.as_os_str().to_owned();
    base.push(".migrated");
    let mut name = std::path::PathBuf::from(&base);
    let mut number = 1u32;
    while name.symlink_metadata().is_ok() {
        number += 1;
        let mut numbered = base.clone();
        numbered.push(format!(".{number}"));
        name = std::path::PathBuf::from(numbered);
    }
    name
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(s: &[(&str, &str)]) -> Vec<(String, String)> {
        s.iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect()
    }

    #[test]
    fn the_file_is_read_and_unknown_names_do_no_harm() {
        // V-sync is not a FalloutPrefs.ini line: the game reads iPresentInterval from Fallout.ini.
        let s = Settings::parse(
            "# a comment\nBorderless=1\nResolution=2560x1440\nAntiAliasing=8x\nAnisotropy=Off\nVSync=On\nSomethingNew=7\nNV_FIXES=vnv\n",
        );
        assert_eq!(s.borderless(), Some(true));
        // The borderless window's bFull Screen=0 is not set from here: Play.exe sets it from the
        // profile's Fallout.ini.
        assert_eq!(
            s.prefs_lines(),
            lines(&[
                ("iSize W", "2560"),
                ("iSize H", "1440"),
                ("iMultiSample", "8"),
                ("iMaxAnisotropy", "0"),
            ])
        );
        // No Borderless line, or an empty one, chooses nothing.
        assert_eq!(Settings::parse("").borderless(), None);
        assert_eq!(Settings::parse("Borderless=\n").borderless(), None);
        assert_eq!(Settings::parse("borderless = 0").borderless(), Some(false));
        assert_eq!(Settings::parse("Borderless=yes").borderless(), Some(true));
        assert!(Settings::parse("Borderless=1\nResolution=Game launcher's")
            .prefs_lines()
            .is_empty());
    }

    fn switches(text: &str) -> Result<Vec<(&'static str, String)>, String> {
        Settings::parse(text).game_switches().map(Vec::from)
    }

    fn pair(preset: &str, menu: &str) -> Vec<(&'static str, String)> {
        vec![
            ("NV_PRESET", preset.to_string()),
            ("NV_MENU_FRAME_LIMIT", menu.to_string()),
        ]
    }

    #[test]
    fn the_menu_frame_limit_becomes_the_games_switch() {
        assert_eq!(switches("MenuFrameLimit=\n"), Ok(pair("fixes", "120")));
        assert_eq!(switches("MenuFrameLimit=60\n"), Ok(pair("fixes", "60")));
        assert_eq!(switches("menuframelimit = 0\n"), Ok(pair("fixes", "0")));
        let e = switches("MenuFrameLimit=fast\n").unwrap_err();
        assert!(e.contains("MenuFrameLimit=fast"), "{e}");
    }

    #[test]
    fn preset_and_frame_limit_become_the_games_switches() {
        // Nothing chosen, or an empty line: the fixes and the default.
        assert_eq!(switches(""), Ok(pair("fixes", "120")));
        assert_eq!(
            switches("Preset=\nMenuFrameLimit=\n"),
            Ok(pair("fixes", "120"))
        );
        // The frame limit in play is gone: its old line sets nothing and stops nothing.
        assert_eq!(
            switches("FrameLimit=144\nFrameLimit=fast\n"),
            Ok(pair("fixes", "120"))
        );
        // What the Settings screen writes.
        assert_eq!(
            switches("Preset=vanilla\nMenuFrameLimit=144\n"),
            Ok(pair("vanilla", "144"))
        );
        assert_eq!(
            switches("Preset=fixes\nMenuFrameLimit=0\n"),
            Ok(pair("fixes", "0"))
        );
        // Written by hand: case and spaces as the game takes them.
        assert_eq!(
            switches("preset = Vanilla \nmenuframelimit= 60\n"),
            Ok(pair("vanilla", "60"))
        );
        // A value the game would refuse stops here, with the line named.
        let e = switches("Preset=vanila\n").unwrap_err();
        assert!(e.contains("Preset=vanila"), "{e}");
        let e = switches("MenuFrameLimit=60fps\n").unwrap_err();
        assert!(e.contains("MenuFrameLimit=60fps"), "{e}");
        assert!(switches("MenuFrameLimit=-1\n").is_err());
        // A stale NV_FIXES line chooses nothing: the preset stays the fixes.
        assert_eq!(switches("NV_FIXES=vanilla\n"), Ok(pair("fixes", "120")));
    }

    #[test]
    fn the_file_is_decoded_as_the_game_decodes_it() {
        let text = "Preset=vanilla\r\n";
        let mut utf16 = vec![0xff, 0xfe];
        utf16.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
        let mut big = vec![0xfe, 0xff];
        big.extend(text.encode_utf16().flat_map(u16::to_be_bytes));
        let mut marked = vec![0xef, 0xbb, 0xbf];
        marked.extend(text.bytes());
        for bytes in [utf16, big, marked, text.as_bytes().to_vec()] {
            assert_eq!(
                Settings::parse(&decode(&bytes)).game_switches().unwrap()[0].1,
                "vanilla"
            );
        }
    }

    #[test]
    fn prefs_keep_everything_else() {
        let prefs = "[Display]\r\niSize W=800\r\nbFull Screen=1\r\n[Audio]\r\nfVolume=1\r\n";
        let out = apply_to_prefs(prefs, &lines(&[("iSize W", "1920"), ("bFull Screen", "0")]));
        assert_eq!(
            out,
            "[Display]\r\niSize W=1920\r\nbFull Screen=0\r\n[Audio]\r\nfVolume=1\r\n"
        );
    }

    #[test]
    fn what_prefs_lack_goes_into_display() {
        let out = apply_to_prefs(
            "[Audio]\r\nfVolume=1\r\n[Display]\r\niSize W=800\r\n",
            &lines(&[("iSize H", "600")]),
        );
        assert_eq!(
            out,
            "[Audio]\r\nfVolume=1\r\n[Display]\r\niSize H=600\r\niSize W=800\r\n"
        );
        let out = apply_to_prefs("", &lines(&[("iSize H", "600")]));
        assert_eq!(out, "[Display]\r\niSize H=600\r\n");
        // A missing section in the file's own line ends.
        let out = apply_to_prefs("[Audio]\nfVolume=1", &lines(&[("iSize H", "600")]));
        assert_eq!(out, "[Audio]\nfVolume=1\n[Display]\niSize H=600\n");
    }

    /// A FalloutPrefs.ini with a repeated `[Display]`: the game reads only the first (Windows,
    /// measured), so Play.exe's resolution, anti-aliasing, `bFull Screen` and `sD3DDevice` go
    /// there, and the later section, which the game never reads, stays byte for byte. A key of
    /// another section with the same name is not touched; names match without case.
    #[test]
    fn prefs_lines_go_into_the_first_display_section() {
        let prefs = "[Display]\r\nisize w=800\r\n[Audio]\r\niSize W=5\r\n[Display]\r\niSize W=640\r\niMultiSample=8\r\nbFull Screen=1\r\n";
        let out = apply_to_prefs(
            prefs,
            &lines(&[
                ("iSize W", "1920"),
                ("iMultiSample", "4"),
                ("bFull Screen", "0"),
                ("sD3DDevice", "\"Test Card\""),
            ]),
        );
        let later = "[Display]\r\niSize W=640\r\niMultiSample=8\r\nbFull Screen=1\r\n";
        assert!(
            out.ends_with(&format!("[Audio]\r\niSize W=5\r\n{later}")),
            "{out}"
        );
        let first = &out[..out.find("[Audio]").unwrap()];
        assert!(first.starts_with("[Display]\r\n") && first.contains("isize w=1920\r\n"));
        for line in [
            "iMultiSample=4\r\n",
            "bFull Screen=0\r\n",
            "sD3DDevice=\"Test Card\"\r\n",
        ] {
            assert!(first.contains(line), "{line} in {first}");
        }
        assert_eq!(ini_value(&out, "Display", "iMultiSample"), Some("4"));
        assert_eq!(ini_value(&out, "Display", "bFull Screen"), Some("0"));
    }

    #[test]
    fn the_last_line_of_a_name_wins_whatever_its_case() {
        let s = Settings::parse("Preset=fixes\npreset=vanilla\n");
        assert_eq!(s.game_switches().unwrap()[0].1, "vanilla");
        let s =
            Settings::parse("preset=vanila\nPreset=fixes\nMenuFrameLimit=60\nmenuframelimit=0\n");
        let sw = s.game_switches().unwrap();
        assert_eq!((sw[0].1.as_str(), sw[1].1.as_str()), ("fixes", "0"));
    }
}
