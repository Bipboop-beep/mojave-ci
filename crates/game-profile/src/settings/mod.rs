//! `userdata\settings.ini`: `Name=Value` lines older previews' Settings.cmd wrote before the
//! player's options moved into the game's `Fallout.ini`, and the launcher's Settings screen writes
//! until a profile is made ready. Play.exe moves
//! it into the profiles' files once (`game_ini.rs`) and renames it `settings.ini.migrated`.
//! `Preset`, `FrameLimit` and `MenuFrameLimit` are checked as the game would read them
//! ([`Settings::game_switches`]); names the launcher doesn't know are passed over.
use std::collections::BTreeMap;

/// Menus' frames a second at most with no `MenuFrameLimit=` line: the game's default.
const MENU_FRAME_LIMIT: u32 = 120;

/// The file's text as the game decodes it (host `fixes.rs`): a UTF-8 byte order mark dropped,
/// UTF-16 (what PowerShell 5.1's `>` writes) decoded, anything else read as UTF-8 with bad bytes
/// replaced. The launcher passes the preset on, so it must read the same lines the game would.
pub fn decode(bytes: &[u8]) -> String {
    let utf16 = |rest: &[u8], big: bool| {
        let units: Vec<u16> = rest
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&c| {
                if big {
                    u16::from_be_bytes(c)
                } else {
                    u16::from_le_bytes(c)
                }
            })
            .collect();
        String::from_utf16_lossy(&units)
    };
    match bytes {
        [0xff, 0xfe, rest @ ..] => utf16(rest, false),
        [0xfe, 0xff, rest @ ..] => utf16(rest, true),
        [0xef, 0xbb, 0xbf, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

/// The value of `key` in `section` of an INI text, found as the game finds it (the same rules as
/// the engine's one reader, `engine_core::mod_files::ini_value`, which this crate does not link):
/// only in the first section of that name (Windows reads no later one, measured), names compared
/// without case, ASCII spaces trimmed, one pair of the same quotes, double or single, taken off
/// (`ini3-2026-11-16.txt`: `'1'` reads 1, `"1'` stays), a line ending at LF or a lone CR
/// (`ini4-2026-11-16.txt`, `STRING cr only`), the first match wins; a `;` line never matches.
pub fn ini_value<'a>(text: &'a str, section: &str, key: &str) -> Option<&'a str> {
    let ascii_trim = |s: &'a str| s.trim_matches(|c: char| c.is_ascii_whitespace());
    let mut inside = false;
    for line in text.split(['\n', '\r']) {
        let line = ascii_trim(line);
        if let Some(rest) = line.strip_prefix('[') {
            // The first section of the name ends here.
            if inside {
                return None;
            }
            let name = rest.split(']').next().unwrap_or(rest);
            inside = ascii_trim(name)
                .eq_ignore_ascii_case(section.trim_matches(|c: char| c.is_ascii_whitespace()));
            continue;
        }
        let Some((name, value)) = line.split_once('=').filter(|_| inside) else {
            continue;
        };
        if ascii_trim(name)
            .eq_ignore_ascii_case(key.trim_matches(|c: char| c.is_ascii_whitespace()))
        {
            let value = ascii_trim(value);
            let quoted = value.len() >= 2
                && (value.starts_with('"') || value.starts_with('\''))
                && value.as_bytes()[0] == value.as_bytes()[value.len() - 1];
            return Some(if quoted {
                &value[1..value.len() - 1]
            } else {
                value
            });
        }
    }
    None
}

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

    /// A setting by its name compared without case, as the game reads `Preset` and `FrameLimit`.
    fn get_any_case(&self, name: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    /// The game's fixes preset and frame limits as its switches, `NV_PRESET` (`fixes` or `vanilla`),
    /// `NV_FRAME_LIMIT` and `NV_MENU_FRAME_LIMIT` (frames a second, 0 for no limit), from
    /// `Preset=`, `FrameLimit=` and `MenuFrameLimit=`: the fixes, no limit and menus at 120 (the
    /// game's own default, host `fixes.rs`) when a line is missing or empty. A value the game
    /// wouldn't take is an error the player reads, never a silent default.
    pub fn game_switches(&self) -> Result<[(&'static str, String); 3], String> {
        let preset = match self.get_any_case("Preset").map(str::trim) {
            None | Some("") => "fixes".to_string(),
            Some(v) if v.eq_ignore_ascii_case("fixes") => "fixes".to_string(),
            Some(v) if v.eq_ignore_ascii_case("vanilla") => "vanilla".to_string(),
            Some(v) => return Err(format!("Preset={v} (it can be fixes or vanilla)")),
        };
        let limit = match self.get_any_case("FrameLimit").map(str::trim) {
            None | Some("") => 0,
            Some(v) => v
                .parse::<u32>()
                .map_err(|_| format!("FrameLimit={v} (it can be a number, 0 for no limit)"))?,
        };
        let menu = match self.get_any_case("MenuFrameLimit").map(str::trim) {
            None | Some("") => MENU_FRAME_LIMIT,
            Some(v) => v
                .parse::<u32>()
                .map_err(|_| format!("MenuFrameLimit={v} (it can be a number, 0 for no limit)"))?,
        };
        Ok([
            ("NV_PRESET", preset),
            ("NV_FRAME_LIMIT", limit.to_string()),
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
mod tests;
