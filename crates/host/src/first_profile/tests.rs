//! Tests for `first_profile`.

use super::*;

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

#[test]
fn first_start_documents_follow_the_last_table_entry() {
    let hex = |s: &str| s.bytes().map(|b| format!("{b:02x}")).collect::<String>();
    let table = format!(
        "SHGetFolderPathA\t5 0\t0\t{}\nSHGetFolderPathA\t5 0\t0\t{}\n",
        hex(r"D:\normal\Documents"),
        hex(r"D:\isolated\Documents"),
    );
    assert_eq!(
        documents_from_table(&table).unwrap(),
        Some(std::path::PathBuf::from(r"D:\isolated\Documents")),
    );
    assert_eq!(documents_from_table(""), Ok(None));
    assert!(documents_from_table("SHGetFolderPathA\t5 0\t0\tff\n").is_err());
}

#[cfg(not(windows))]
#[test]
fn first_start_documents_on_drive_z_use_the_native_profile() {
    let hex: String = r"Z:\isolated\mods\Documents"
        .bytes()
        .map(|b| format!("{b:02x}"))
        .collect();
    let table = format!("SHGetFolderPathA\t5 0\t0\t{hex}\n");
    assert_eq!(
        documents_from_table(&table).unwrap(),
        Some(std::path::PathBuf::from("/isolated/mods/Documents")),
    );
}

/// A first start makes both files: the game's defaults with nv-rs's sections, and the High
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

/// A card whose name changed since the last start (a driver update can rename it) is said in
/// the log and the new name written; the same name in another case (the game compares without
/// case) is not.
#[test]
fn a_renamed_card_is_said_and_written() {
    let renamed = |before: &str| {
        let prefs =
            format!("[Display]\r\nsD3DDevice=\"{before}\"\r\n[nv-rs]\r\nbWindowSizeChecked=1\r\n");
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
    let prefs = b"[Display]\r\niSize W=1920\r\niSize H=1080\r\nbFull Screen=0\r\nsD3DDevice=\"AMD Radeon RX 7800 XT (RADV NAVI32)\"\r\nfGamma=1.2\r\n[nv-rs]\r\nbWindowSizeChecked=1\r\n";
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

#[test]
fn the_tables_facts_are_read() {
    let mut id = vec![0u8; 1100];
    id[512..516].copy_from_slice(b"Card");
    let hex: String = id.iter().map(|b| format!("{b:02x}")).collect();
    let table = format!(
        "GetSystemMetrics\t0\t800\nGetSystemMetrics\t1\t480\nGetAdapterIdentifier\t0 0\t0\t{hex}\n"
    );
    assert_eq!(
        table_facts(&table),
        Facts {
            desktop: Some((2048, 1152)),
            screen: None,
            device: Some("Card".into())
        }
    );
    assert_eq!(table_facts(""), Facts::default());
}

/// The facts from the lines the machine table really writes (a 2x monitor, a card).
#[test]
fn the_facts_come_from_the_real_table_lines() {
    use engine_platform::machine_table::display::{card_lines, display_lines};
    use engine_platform::machine_table::{Card, Monitor};
    let monitor = Monitor {
        size: (3840, 2160),
        scale: 2.0,
        refresh_millihertz: Some(60_000),
        modes: Vec::new(),
        primary: true,
    };
    let card = Card {
        name: "Intel(R) Arc(tm) A770 Graphics (DG2)".into(),
        vendor: 0x8086,
        device: 0x56a0,
        driver: "Intel open-source Mesa driver".into(),
        driver_info: "Mesa 25.0.7".into(),
        sample_counts: vec![1, 2, 4, 8],
        bc: true,
        float32_blendable: true,
    };
    let table = card_lines(&card) + &display_lines(&[monitor], &card.name).unwrap();
    assert_eq!(
        table_facts(&table),
        Facts {
            desktop: Some((1920, 1080)),
            screen: Some((3840, 2160)),
            device: Some(card.name.clone())
        }
    );
}

/// A desktop scaled by a non-whole factor (the first Linux start's: 2560x1440 at about 1.17,
/// read by the game as 2194x1234): borderless, the window's size is the monitor's real pixels;
/// framed, the scaled size the window is made in; a FalloutPrefs.ini an earlier start made at the
/// scaled size is corrected once, one the player set to another size is not.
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
    let chosen = b"[Display]\r\niSize W=2194\r\niSize H=1234\r\nbFull Screen=0\r\nsD3DDevice=\"card\"\r\n[nv-rs]\r\nbWindowSizeChecked=1\r\n";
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

/// A scratch profile and game folder for [`first_start_with`].
fn scratch(tag: &str) -> (std::path::PathBuf, std::path::PathBuf, std::path::PathBuf) {
    let root = std::env::temp_dir().join(format!("nv-first-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let profile = root.join("profile");
    let game = root.join("game");
    std::fs::create_dir_all(&profile).unwrap();
    std::fs::create_dir_all(&game).unwrap();
    std::fs::write(game.join("Fallout_default.ini"), DEFAULT_INI).unwrap();
    std::fs::write(game.join("high.ini"), HIGH_INI).unwrap();
    (root, profile, game)
}

fn plain_write(path: &std::path::Path, bytes: Vec<u8>) -> Result<(), String> {
    std::fs::write(path, bytes).map_err(|e| e.to_string())
}

fn plain_rename(from: &std::path::Path, to: &std::path::Path) -> Result<(), String> {
    std::fs::rename(from, to).map_err(|e| e.to_string())
}

/// A refused write of a file that is missing at a first start stops the start, naming it; of
/// a file already there, it is said and the start goes on.
#[test]
fn a_refused_first_write_stops_the_start() {
    let (root, profile, game) = scratch("refused");
    let refuse_prefs = |path: &std::path::Path, bytes: Vec<u8>| {
        if path.ends_with("FalloutPrefs.ini") {
            Err("refused (a link out of nv-rs's folder)".to_string())
        } else {
            plain_write(path, bytes)
        }
    };
    let err =
        first_start_with(&profile, &game, None, "", &refuse_prefs, &plain_rename).unwrap_err();
    assert!(
        err.contains("FalloutPrefs.ini") && err.contains("refused"),
        "{err}"
    );
    // Once it is there, a refused update only goes into the log.
    std::fs::write(profile.join("FalloutPrefs.ini"), b"[Display]\r\n").unwrap();
    let log = first_start_with(&profile, &game, None, "", &refuse_prefs, &plain_rename).unwrap();
    assert!(log.iter().any(|l| l.contains("not updated")), "{log:?}");
    let _ = std::fs::remove_dir_all(&root);
}

/// A file that cannot be read (here a folder by its name) is never replaced.
#[test]
fn an_unreadable_file_is_left_as_it_is() {
    let (root, profile, game) = scratch("unreadable");
    std::fs::create_dir_all(profile.join("Fallout.ini")).unwrap();
    let log = first_start_with(&profile, &game, None, "", &plain_write, &plain_rename).unwrap();
    assert!(
        log.iter().any(|l| l.contains("could not be read")),
        "{log:?}"
    );
    assert!(profile.join("Fallout.ini").is_dir());
    assert!(profile.join("FalloutPrefs.ini").is_file());
    let _ = std::fs::remove_dir_all(&root);
}

/// settings.ini is moved aside once both files hold its choices: applied once.
#[test]
fn settings_ini_is_applied_once() {
    let (root, profile, game) = scratch("settings");
    let settings_file = root.join("settings.ini");
    std::fs::write(&settings_file, b"Resolution=1600x900\n").unwrap();
    let log = first_start_with(
        &profile,
        &game,
        Some(&settings_file),
        "",
        &plain_write,
        &plain_rename,
    )
    .unwrap();
    assert!(!settings_file.exists(), "{log:?}");
    assert!(root.join("settings.ini.migrated").is_file());
    let prefs = std::fs::read(profile.join("FalloutPrefs.ini")).unwrap();
    assert!(text_of(&prefs).contains("iSize W=1600"));
    // The player changes the size later; the next start does not apply settings.ini again.
    let changed = text_of(&prefs).replace("iSize W=1600", "iSize W=1280");
    std::fs::write(profile.join("FalloutPrefs.ini"), bytes_of(&changed)).unwrap();
    first_start_with(
        &profile,
        &game,
        Some(&settings_file),
        "",
        &plain_write,
        &plain_rename,
    )
    .unwrap();
    let again = text_of(&std::fs::read(profile.join("FalloutPrefs.ini")).unwrap());
    assert!(again.contains("iSize W=1280"), "{again}");
    let _ = std::fs::remove_dir_all(&root);
}
