//! Tests for `settings`.

use super::*;

/// The game's reader's rules measured on scratch files (2026-11-16), as the engine's
/// `engine_core::mod_files::ini_value` holds them: one pair of the same quotes, double or
/// single, taken off (`ini3-2026-11-16.txt`: `'1'` reads 1, `"1'` and a lone `"` stay, `""`
/// reads nothing); a line ends at LF or at a lone CR (`ini4-2026-11-16.txt`, `STRING cr
/// only`: `[A]\rx=1\ry=2\r` reads y as 2).
#[test]
fn values_read_with_the_measured_quote_and_line_rules() {
    let text = "[A]\r\na='1'\r\nb=\"1'\r\nc=\"\r\nd=\"\"\r\ne=\"x\"\r\n";
    assert_eq!(ini_value(text, "A", "a"), Some("1"));
    assert_eq!(ini_value(text, "A", "b"), Some("\"1'"));
    assert_eq!(ini_value(text, "A", "c"), Some("\""));
    assert_eq!(ini_value(text, "A", "d"), Some(""));
    assert_eq!(ini_value(text, "A", "e"), Some("x"));
    assert_eq!(ini_value("[A]\rx=1\ry=2\r", "A", "y"), Some("2"));
    assert_eq!(ini_value("[A]\rx=1\r[B]\ry=2\r", "A", "y"), None);
}

fn lines(s: &[(&str, &str)]) -> Vec<(String, String)> {
    s.iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect()
}

#[test]
fn a_key_is_found_as_the_game_finds_it() {
    let ini =
        " [ NV-RS display ]\n ;iFrameLimit=9\n IFRAMELIMIT = \"5\" \n[Other]\niFrameLimit=7\n";
    assert_eq!(ini_value(ini, "nv-rs Display", "iFrameLimit"), Some("5"));
    assert_eq!(ini_value(ini, "Other", "iFrameLimit"), Some("7"));
    assert_eq!(ini_value(ini, "nv-rs Display", "bBorderless"), None);
    // A repeated section name: only the first section counts, as Windows reads it
    // (measure/ini/repeated-sections.md); an empty first one hides the later one too.
    let ini = "[A]\r\nx=1\r\n[B]\r\nz=3\r\n[a]\r\ny=2\r\nx=9\r\n[ A ]\r\nw=6\r\n";
    assert_eq!(ini_value(ini, "A", "x"), Some("1"));
    assert_eq!(ini_value(ini, "A", "y"), None);
    assert_eq!(ini_value(ini, "A", "w"), None);
    assert_eq!(ini_value(ini, " A ", "x"), Some("1"));
    assert_eq!(ini_value("[A]\r\n[A]\r\nx=1\r\n", "A", "x"), None);
    assert_eq!(ini_value("[A]\r\nx=\r\n[A]\r\nx=1\r\n", "A", "x"), Some(""));
}

/// Three more of Windows' answers (measure/ini/repeated-sections.md, scratch files): a key
/// repeated in one section gives its first line, whatever the case and spaces; a heading is
/// the text up to its first `]` (text after it, or no `]` at all, changes nothing, and
/// `[A]x=9` is a heading, not a key); a key before any heading is in no section, and `[]` is a
/// section named "".
#[test]
fn repeated_keys_headings_and_keys_before_any_section_read_as_windows_does() {
    assert_eq!(ini_value("[A]\r\nx=1\r\nx=2\r\n", "A", "x"), Some("1"));
    assert_eq!(ini_value("[A]\r\nx=1\r\n X =2\r\n", "A", "x"), Some("1"));
    assert_eq!(ini_value("[A]\r\nX=1\r\nx=2\r\n", "A", "x"), Some("1"));
    for text in [
        "[A] trailing\r\nx=1\r\n",
        "[A]; note\r\nx=1\r\n",
        "[A]]\r\nx=1\r\n",
        "[A\r\nx=1\r\n",
        "[A]x=9\r\nx=1\r\n",
        " [A] \r\nx=1\r\n",
    ] {
        assert_eq!(ini_value(text, "A", "x"), Some("1"), "{text:?}");
    }
    assert_eq!(ini_value("[A]]\r\nx=1\r\n", "A]", "x"), None);
    assert_eq!(ini_value("x=1\r\n[A]\r\ny=2\r\n", "", "x"), None);
    assert_eq!(ini_value("x=1\r\n[A]\r\ny=2\r\n", "A", "x"), None);
    assert_eq!(ini_value("x=1\r\n[]\r\nz=3\r\n", "", "z"), Some("3"));
    assert_eq!(ini_value("x=1\r\n[]\r\nz=3\r\n", "", "x"), None);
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

fn pair(preset: &str, limit: &str) -> Vec<(&'static str, String)> {
    with_menu(preset, limit, "120")
}

fn with_menu(preset: &str, limit: &str, menu: &str) -> Vec<(&'static str, String)> {
    vec![
        ("NV_PRESET", preset.to_string()),
        ("NV_FRAME_LIMIT", limit.to_string()),
        ("NV_MENU_FRAME_LIMIT", menu.to_string()),
    ]
}

#[test]
fn the_menu_frame_limit_becomes_the_games_switch() {
    assert_eq!(
        switches("MenuFrameLimit=\n"),
        Ok(with_menu("fixes", "0", "120"))
    );
    assert_eq!(
        switches("FrameLimit=144\nMenuFrameLimit=60\n"),
        Ok(with_menu("fixes", "144", "60"))
    );
    assert_eq!(
        switches("menuframelimit = 0\n"),
        Ok(with_menu("fixes", "0", "0"))
    );
    let e = switches("MenuFrameLimit=fast\n").unwrap_err();
    assert!(e.contains("MenuFrameLimit=fast"), "{e}");
}

#[test]
fn preset_and_frame_limit_become_the_games_switches() {
    // Nothing chosen, or an empty line: the fixes and no limit.
    assert_eq!(switches(""), Ok(pair("fixes", "0")));
    assert_eq!(switches("Preset=\nFrameLimit=\n"), Ok(pair("fixes", "0")));
    // What the Settings screen writes.
    assert_eq!(
        switches("Preset=vanilla\nFrameLimit=144\n"),
        Ok(pair("vanilla", "144"))
    );
    assert_eq!(
        switches("Preset=fixes\nFrameLimit=0\n"),
        Ok(pair("fixes", "0"))
    );
    // Written by hand: case and spaces as the game takes them.
    assert_eq!(
        switches("preset = Vanilla \nframelimit= 60\n"),
        Ok(pair("vanilla", "60"))
    );
    // A value the game would refuse stops here, with the line named.
    let e = switches("Preset=vanila\n").unwrap_err();
    assert!(e.contains("Preset=vanila"), "{e}");
    let e = switches("FrameLimit=60fps\n").unwrap_err();
    assert!(e.contains("FrameLimit=60fps"), "{e}");
    assert!(switches("FrameLimit=-1\n").is_err());
    // A stale NV_FIXES line chooses nothing: the preset stays the fixes.
    assert_eq!(switches("NV_FIXES=vanilla\n"), Ok(pair("fixes", "0")));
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
    let s = Settings::parse("preset=vanila\nPreset=fixes\nFrameLimit=60\nframelimit=0\n");
    let sw = s.game_switches().unwrap();
    assert_eq!((sw[0].1.as_str(), sw[1].1.as_str()), ("fixes", "0"));
}
