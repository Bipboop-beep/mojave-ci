//! What a first start writes into `Fallout.ini` and `FalloutPrefs.ini`, and what it says in the log
//! ([`prepare`]): made from the files as they are, the game's defaults, the player's pending
//! choices, the desktop's and the monitor's size and the card's name ([`Inputs`]). It touches no
//! file. `first_profile` reads the inputs and writes the [`Outcome`] through the save guard.
// The pure part runs in the tests on every system; only Linux and macOS use it in a run.
#![cfg_attr(windows, allow(dead_code))]

use game_profile::game_ini;
use game_profile::settings::{self, Settings};

/// A file's bytes as text, one character per byte (as Play.exe reads them).
fn text_of(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| b as char).collect()
}

/// [`text_of`]'s text as the file's bytes again.
fn bytes_of(text: &str) -> Vec<u8> {
    text.chars().map(|c| c as u32 as u8).collect()
}

/// What a first start reads: the profile's two files as they are (`None`: missing), the game's
/// `Fallout_default.ini` and `high.ini`, the player's pending choices (`settings.ini`), the
/// desktop's size in the system's scaled pixels and the monitor's in its real pixels, and the
/// card's name (the machine table's: `first_profile::table_facts`).
pub struct Inputs<'a> {
    pub ini: Option<Vec<u8>>,
    pub prefs: Option<Vec<u8>>,
    pub default_ini: Option<Vec<u8>>,
    pub high_ini: Option<Vec<u8>>,
    pub pending: Option<&'a Settings>,
    pub desktop: Option<(u32, u32)>,
    /// The monitor's size in real pixels (`GetAdapterDisplayMode`): the borderless window's.
    pub screen: Option<(u32, u32)>,
    pub device: Option<&'a str>,
}

/// What to write (`None`: leave the file as it is) and the log's lines.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub ini: Option<Vec<u8>>,
    pub prefs: Option<Vec<u8>>,
    pub log: Vec<String>,
    /// `Fallout.ini` has MCI's sections, and with them the pending choices (Play.exe's
    /// `Prepared::seeded`: a `settings.ini` may then be moved aside).
    pub seeded: bool,
}

/// Play.exe's `prepare_profile` steps on [`Inputs`].
pub fn prepare(inputs: &Inputs) -> Outcome {
    let mut out = Outcome::default();
    // An empty file is no file: the game's defaults are taken, as at a first start.
    let start = match &inputs.ini {
        Some(bytes) if !bytes.is_empty() => bytes.clone(),
        _ => inputs
            .default_ini
            .clone()
            .filter(|b| !b.is_empty())
            .unwrap_or_default(),
    };
    let mut seeded = false;
    let mut text = text_of(&start);
    if start.is_empty() {
        out.log.push(
            "Fallout.ini: none to start from (no Fallout_default.ini in the game's folder): none made"
                .into(),
        );
    } else if let Some(s) = game_ini::with_sections(&text) {
        text = game_ini::apply_choices(&s.text, inputs.pending).0;
        seeded = true;
        if s.fresh {
            out.log.push("Fallout.ini: MCI's own sections added".into());
        } else if !s.added.is_empty() {
            out.log.push(format!(
                "Fallout.ini: MCI's own sections completed: {} added",
                s.added.join(", ")
            ));
        }
    } else {
        out.log
            .push("Fallout.ini is UTF-16 text: left as it is, without MCI's own sections".into());
    }
    let ini = bytes_of(&text);
    if !ini.is_empty() && inputs.ini.as_ref() != Some(&ini) {
        out.ini = Some(ini.clone());
    }

    let mut first_time = false;
    let old_prefs = match &inputs.prefs {
        Some(bytes) => bytes.clone(),
        None => {
            first_time = true;
            out.log
                .push("FalloutPrefs.ini: none yet: starting from the game's High preset".into());
            inputs.high_ini.clone().unwrap_or_default()
        }
    };
    let mut lines = inputs
        .pending
        .map(Settings::prefs_lines)
        .unwrap_or_default();
    let borderless = if seeded {
        game_ini::borderless(&settings::decode(&ini))
    } else {
        inputs
            .pending
            .and_then(Settings::borderless)
            .unwrap_or_else(|| game_ini::borderless(""))
    };
    if borderless {
        lines.push(("bFull Screen".into(), "0".into()));
    }
    if let Some(device) = inputs.device {
        // The game compares this name with the card's at every start (`004da570`, without case)
        // and, when they differ, shuts its renderer and asks for its launcher; it is written
        // again at every start, so a renamed card (a driver update can rename it) is said here.
        // Only a saved file's name is compared: a first start's text is the High preset's.
        let saved = if first_time {
            None
        } else {
            settings::ini_value(&text_of(&old_prefs), "Display", "sD3DDevice").map(str::to_string)
        };
        if let Some(before) = saved {
            let before = before.trim().trim_matches('"');
            if !before.eq_ignore_ascii_case(device) {
                out.log.push(format!(
                    "FalloutPrefs.ini: the graphics card's name changed from \"{before}\" to \
                     \"{device}\": the new name written"
                ));
            }
        }
        lines.push(("sD3DDevice".into(), format!("\"{device}\"")));
    }
    // The game's window starts at the desktop's size: borderless, the monitor's real pixels (the
    // window covers them: a back buffer in the system's scaled pixels would be stretched and soft
    // on a scaled desktop, the first Linux start's 2194x1234 on 2560x1440, 2026-11-17); framed, the
    // scaled size the window is made in. A FalloutPrefs.ini an earlier start made with the scaled
    // size of a borderless window (exactly that size, the scale not 1) is corrected once: the
    // file then carries [`SIZE_CHECKED`] (written by every start of this build, a fresh file's
    // at once), so a scaled size the player picks later is kept.
    let size = if borderless {
        inputs.screen.or(inputs.desktop)
    } else {
        inputs.desktop
    };
    let checked = size_checked(&text_of(&old_prefs));
    let earlier_scaled = !first_time
        && !checked
        && borderless
        && inputs.screen.is_some()
        && inputs.desktop.is_some()
        && inputs.desktop != inputs.screen
        && prefs_size(&text_of(&old_prefs)) == inputs.desktop;
    if let (Some((w, h)), true) = (size, first_time || earlier_scaled) {
        if !lines.iter().any(|(n, _)| n == "iSize W") {
            if earlier_scaled {
                let (sw, sh) = inputs.desktop.unwrap_or_default();
                out.log.push(format!(
                    "FalloutPrefs.ini: the window's size {sw}x{sh} (the desktop's scaled size an \
                     earlier start set) set to the monitor's {w}x{h}"
                ));
            }
            lines.push(("iSize W".into(), w.to_string()));
            lines.push(("iSize H".into(), h.to_string()));
        }
    }
    let mut new = if lines.is_empty() {
        old_prefs.clone()
    } else {
        bytes_of(&settings::apply_to_prefs(&text_of(&old_prefs), &lines))
    };
    if !checked {
        let (section, key) = SIZE_CHECKED;
        new = bytes_of(&game_ini::set_key(&text_of(&new), section, key, "1"));
    }
    if inputs.prefs.as_ref() != Some(&new) {
        out.prefs = Some(new);
    }
    out.seeded = seeded;
    out
}

/// The marker in `FalloutPrefs.ini` (MCI's own profile folder, never the game's folders) that
/// the window's first size has been looked at by a start that gives a borderless window the
/// monitor's real pixels: section `[mojave-ci]` (the game reads no such section), key
/// `bWindowSizeChecked=1`. With it, the one-time correction of a scaled size never runs again.
const SIZE_CHECKED: (&str, &str) = ("mojave-ci", "bWindowSizeChecked");

/// Whether a `FalloutPrefs.ini`'s text carries [`SIZE_CHECKED`].
fn size_checked(text: &str) -> bool {
    let (section, key) = SIZE_CHECKED;
    settings::ini_value(text, section, key).is_some_and(|v| v.trim() == "1")
}

/// The `iSize W` and `iSize H` of a `FalloutPrefs.ini`'s text (keys without case), when both are
/// there.
fn prefs_size(text: &str) -> Option<(u32, u32)> {
    let value = |key: &str| {
        text.lines().find_map(|line| {
            let (k, v) = line.split_once('=')?;
            k.trim()
                .eq_ignore_ascii_case(key)
                .then(|| v.trim().parse::<u32>().ok())
                .flatten()
        })
    };
    value("iSize W").zip(value("iSize H"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::first_profile::table_facts;

    const DEFAULT_INI: &[u8] = b"[General]\r\nsLanguage=ENGLISH\r\n[Display]\r\nbDoTallGrass=1\r\n";
    const HIGH_INI: &[u8] = b"[Display]\r\niSize W=1280\r\niSize H=720\r\nbFull Screen=1\r\n";

    fn first(ini: Option<&[u8]>, prefs: Option<&[u8]>) -> Outcome {
        prepare(&Inputs {
            ini: ini.map(<[u8]>::to_vec),
            prefs: prefs.map(<[u8]>::to_vec),
            default_ini: Some(DEFAULT_INI.to_vec()),
            high_ini: Some(HIGH_INI.to_vec()),
            pending: None,
            desktop: Some((2560, 1440)),
            screen: Some((2560, 1440)),
            device: Some("AMD Radeon RX 7800 XT (RADV NAVI32)"),
        })
    }

    /// A first start makes both files: the game's defaults with MCI's sections, and the High
    /// preset at the desktop's size, borderless, naming the card.
    #[test]
    fn a_first_start_makes_both_files() {
        let out = first(None, None);
        let ini = text_of(out.ini.as_deref().unwrap());
        assert!(ini.contains("[General]\r\nsLanguage=ENGLISH\r\n"), "{ini}");
        assert!(game_ini::has_sections(&ini), "{ini}");
        let prefs = text_of(out.prefs.as_deref().unwrap());
        for line in [
            "iSize W=2560",
            "iSize H=1440",
            "bFull Screen=0",
            "sD3DDevice=\"AMD Radeon RX 7800 XT (RADV NAVI32)\"",
        ] {
            assert!(prefs.contains(line), "{line}: {prefs}");
        }
        assert!(!prefs.contains("iSize W=1280"), "{prefs}");
    }

    /// All of a first start's `FalloutPrefs.ini` and its log.
    #[test]
    fn a_first_start_writes_these_prefs_and_says_so() {
        let out = first(None, None);
        assert_eq!(
            text_of(out.prefs.as_deref().unwrap()),
            "[Display]\r\nsD3DDevice=\"AMD Radeon RX 7800 XT (RADV NAVI32)\"\r\niSize W=2560\r\niSize H=1440\r\nbFull Screen=0\r\n[mojave-ci]\r\nbWindowSizeChecked=1\r\n"
        );
        assert_eq!(
            out.log,
            [
                "Fallout.ini: MCI's own sections added",
                "FalloutPrefs.ini: none yet: starting from the game's High preset",
            ]
        );
        assert!(out.seeded);
    }

    /// Bytes above 127 (a code page's letters) stay the bytes they are; an empty file counts as
    /// none; UTF-16 text is left alone and said.
    #[test]
    fn foreign_letters_empty_files_and_utf_16_are_kept_safe() {
        let name = b"\r\nsName=Jos\xe9\xff\r\n";
        let file = [b"[General]".as_slice(), name].concat();
        let out = first(Some(&file), Some(&file));
        for bytes in [out.ini.unwrap(), out.prefs.unwrap()] {
            assert!(bytes.windows(name.len()).any(|part| part == name));
        }

        assert_eq!(first(Some(b""), None).ini, first(None, None).ini);

        let utf16 = b"\xff\xfe[\0G\0]\0\r\0\n\0";
        let out = first(Some(utf16), None);
        assert_eq!((out.ini, out.seeded), (None, false));
        assert_eq!(
            out.log[0],
            "Fallout.ini is UTF-16 text: left as it is, without MCI's own sections"
        );
    }

    /// A card whose name changed since the last start (a driver update can rename it) is said in
    /// the log and the new name written; the same name in another case (the game compares without
    /// case) is not.
    #[test]
    fn a_renamed_card_is_said_and_written() {
        let renamed = |before: &str| {
            let prefs = format!(
                "[Display]\r\nsD3DDevice=\"{before}\"\r\n[mojave-ci]\r\nbWindowSizeChecked=1\r\n"
            );
            first(None, Some(prefs.as_bytes()))
        };
        let out = renamed("AMD Radeon RX 7800 XT (RADV GFX1101)");
        assert!(
            out.log.iter().any(|l| l.contains(
                "changed from \"AMD Radeon RX 7800 XT (RADV GFX1101)\" to \"AMD Radeon RX 7800 XT (RADV NAVI32)\""
            )),
            "{:?}",
            out.log
        );
        let prefs = text_of(out.prefs.as_deref().unwrap());
        assert!(
            prefs.contains("sD3DDevice=\"AMD Radeon RX 7800 XT (RADV NAVI32)\""),
            "{prefs}"
        );
        let out = renamed("amd radeon rx 7800 xt (radv navi32)");
        assert!(
            !out.log.iter().any(|l| l.contains("changed from")),
            "{:?}",
            out.log
        );
    }

    /// A first start (no FalloutPrefs.ini yet) compares no name, even when the High preset it
    /// starts from names another card.
    #[test]
    fn a_first_start_says_no_renamed_card() {
        let out = prepare(&Inputs {
            ini: None,
            prefs: None,
            default_ini: Some(DEFAULT_INI.to_vec()),
            high_ini: Some(b"[Display]\r\nsD3DDevice=\"Some Older Card\"\r\n".to_vec()),
            pending: None,
            desktop: Some((2560, 1440)),
            screen: Some((2560, 1440)),
            device: Some("AMD Radeon RX 7800 XT (RADV NAVI32)"),
        });
        assert!(
            !out.log.iter().any(|l| l.contains("changed from")),
            "{:?}",
            out.log
        );
        let prefs = text_of(out.prefs.as_deref().unwrap());
        assert!(
            prefs.contains("sD3DDevice=\"AMD Radeon RX 7800 XT (RADV NAVI32)\""),
            "{prefs}"
        );
    }

    /// A file the player edited is not replaced: Fallout.ini already with the sections is left
    /// as it is; FalloutPrefs.ini keeps its own size, only the play lines are set.
    #[test]
    fn an_existing_players_file_is_not_overwritten() {
        let made = first(None, None);
        let ini = made.ini.unwrap();
        let mut edited = ini.clone();
        edited.extend_from_slice(b"[Player]\r\nmine=1\r\n");
        let prefs = b"[Display]\r\niSize W=1920\r\niSize H=1080\r\nbFull Screen=0\r\nsD3DDevice=\"AMD Radeon RX 7800 XT (RADV NAVI32)\"\r\nfGamma=1.2\r\n[mojave-ci]\r\nbWindowSizeChecked=1\r\n";
        let again = first(Some(&edited), Some(prefs));
        assert_eq!(again.ini, None, "the edited Fallout.ini stays as it is");
        assert_eq!(
            again.prefs, None,
            "the edited FalloutPrefs.ini stays as it is"
        );
        // A FalloutPrefs.ini with only the size the player chose: the size stays, the play
        // lines come in.
        let partial = b"[Display]\r\niSize W=1920\r\niSize H=1080\r\n";
        let out = first(Some(&edited), Some(partial));
        let text = text_of(out.prefs.as_deref().unwrap());
        assert!(
            text.contains("iSize W=1920") && !text.contains("2560"),
            "{text}"
        );
        assert!(text.contains("bFull Screen=0"), "{text}");
    }

    /// No game defaults: no Fallout.ini is made (as Play.exe), the High preset still is.
    #[test]
    fn without_the_games_defaults_no_fallout_ini_is_made() {
        let out = prepare(&Inputs {
            ini: None,
            prefs: None,
            default_ini: None,
            high_ini: None,
            pending: None,
            desktop: None,
            screen: None,
            device: None,
        });
        assert_eq!(out.ini, None);
        assert!(out.log[0].contains("none made"));
    }

    /// The scaled size of an earlier start is corrected only when both numbers are exactly it,
    /// whatever the case of their names, and the log says from what to what.
    #[test]
    fn only_the_exact_scaled_size_is_corrected_and_said() {
        let start = |prefs: &str| {
            prepare(&Inputs {
                ini: None,
                prefs: Some(prefs.as_bytes().to_vec()),
                default_ini: Some(DEFAULT_INI.to_vec()),
                high_ini: None,
                pending: None,
                desktop: Some((2194, 1234)),
                screen: Some((2560, 1440)),
                device: None,
            })
        };
        let out = start("[Display]\r\nISIZE w = 2194\r\niSize H=1234\r\n");
        assert_eq!(
            out.log.last().unwrap(),
            "FalloutPrefs.ini: the window's size 2194x1234 (the desktop's scaled size an earlier start set) set to \
             the monitor's 2560x1440"
        );
        let prefs = text_of(out.prefs.as_deref().unwrap());
        assert_eq!(prefs_size(&prefs), Some((2560, 1440)), "{prefs}");
        for other in [
            "iSize W=2193\r\niSize H=1234",
            "iSize W=2194\r\niSize H=1235",
            "iSize W=2194",
        ] {
            let out = start(&format!("[Display]\r\n{other}\r\n"));
            assert_eq!(out.log.len(), 1, "{:?}", out.log);
            assert!(!text_of(&out.prefs.unwrap()).contains("2560"));
        }
    }

    /// A desktop scaled by a non-whole factor (the first Linux start's: 2560x1440 at about 1.17,
    /// read by the game as 2194x1234): borderless, the window's size is the monitor's real pixels;
    /// framed, the scaled size the window is made in; a FalloutPrefs.ini an earlier start made at
    /// the scaled size is corrected once, one the player set to another size is not.
    #[test]
    fn a_scaled_desktop_gives_the_borderless_window_its_real_pixels() {
        use engine_platform::machine_table::display::display_lines;
        use engine_platform::machine_table::Monitor;
        let monitor = Monitor {
            size: (2560, 1440),
            scale: 2560.0 / 2194.0,
            refresh_millihertz: Some(165_000),
            modes: Vec::new(),
            primary: true,
        };
        let facts = table_facts(&display_lines(&[monitor], "card").unwrap());
        assert_eq!(facts.desktop, Some((2194, 1234)));
        assert_eq!(facts.screen, Some((2560, 1440)));
        let inputs = |prefs: Option<&[u8]>, pending: Option<&Settings>| -> Outcome {
            prepare(&Inputs {
                ini: None,
                prefs: prefs.map(<[u8]>::to_vec),
                default_ini: Some(DEFAULT_INI.to_vec()),
                high_ini: Some(HIGH_INI.to_vec()),
                pending,
                desktop: facts.desktop,
                screen: facts.screen,
                device: Some("card"),
            })
        };
        let prefs = text_of(inputs(None, None).prefs.as_deref().unwrap());
        assert!(
            prefs.contains("iSize W=2560") && prefs.contains("iSize H=1440"),
            "{prefs}"
        );
        assert!(prefs.contains("bFull Screen=0"), "{prefs}");
        // A fresh file is marked at once: nothing to correct later.
        assert!(size_checked(&prefs), "{prefs}");
        let framed = Settings::parse("Borderless=0\n");
        let prefs = text_of(inputs(None, Some(&framed)).prefs.as_deref().unwrap());
        assert!(
            prefs.contains("iSize W=2194") && prefs.contains("iSize H=1234"),
            "{prefs}"
        );
        // The volunteer's file from the first start: corrected, with a line.
        let earlier = b"[Display]\r\niSize W=2194\r\niSize H=1234\r\nbFull Screen=0\r\n";
        let out = inputs(Some(earlier), None);
        let prefs = text_of(out.prefs.as_deref().unwrap());
        assert!(
            prefs.contains("iSize W=2560") && prefs.contains("iSize H=1440"),
            "{prefs}"
        );
        assert!(out
            .log
            .iter()
            .any(|l| l.contains("set to the monitor's 2560x1440")));
        assert!(size_checked(&prefs), "{prefs}");
        // Once marked, the scaled size is the player's choice (picked later in the game or by
        // hand): kept on every later start, the file unchanged.
        let chosen = b"[Display]\r\niSize W=2194\r\niSize H=1234\r\nbFull Screen=0\r\nsD3DDevice=\"card\"\r\n[mojave-ci]\r\nbWindowSizeChecked=1\r\n";
        let out = inputs(Some(chosen), None);
        assert_eq!(out.prefs, None, "{:?}", out.prefs.as_deref().map(text_of));
        assert!(!out.log.iter().any(|l| l.contains("set to the monitor's")));
        // A size of the player's own: kept.
        let own = b"[Display]\r\niSize W=1920\r\niSize H=1080\r\nbFull Screen=0\r\n";
        let out = inputs(Some(own), None);
        let prefs = out.prefs.as_deref().map_or_else(|| text_of(own), text_of);
        assert!(prefs.contains("iSize W=1920"), "{prefs}");
        assert!(!prefs.contains("2560"), "{prefs}");
    }

    /// The player's pending choices: their resolution beats the desktop's size, and with the
    /// window as the game makes it (Borderless=0) no `bFull Screen=0` is set.
    #[test]
    fn pending_choices_go_in() {
        let pending = Settings::parse("Resolution=1920x1080\nBorderless=0\n");
        let out = prepare(&Inputs {
            ini: None,
            prefs: None,
            default_ini: Some(DEFAULT_INI.to_vec()),
            high_ini: Some(HIGH_INI.to_vec()),
            pending: Some(&pending),
            desktop: Some((2560, 1440)),
            screen: Some((2560, 1440)),
            device: Some("card"),
        });
        assert!(out.seeded);
        let ini = text_of(out.ini.as_deref().unwrap());
        assert!(!game_ini::borderless(&ini), "{ini}");
        let prefs = text_of(out.prefs.as_deref().unwrap());
        assert!(
            prefs.contains("iSize W=1920") && prefs.contains("iSize H=1080"),
            "{prefs}"
        );
        assert!(!prefs.contains("2560"), "{prefs}");
        assert!(
            prefs.contains("bFull Screen=1") && !prefs.contains("bFull Screen=0"),
            "{prefs}"
        );
    }
}
