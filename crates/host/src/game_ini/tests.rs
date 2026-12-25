//! Tests for `game_ini`.

use super::*;

/// One row per fix (in docs/FIXES.md's order), each with its own variable; the player
/// settings before them. Every key has a comment, and every key carries the original's type
/// prefix.
#[test]
fn the_table_has_every_fix_and_a_comment_per_key() {
    let rows = rows();
    let mut fixes: Vec<&str> = rows
        .iter()
        .filter(|r| r.section == FIXES_SECTION)
        .map(|r| r.switch)
        .collect();
    // The fix rows' and the crash and leak fixes' parts' (each part a key of its own).
    let mut envs: Vec<&str> = FIXES
        .iter()
        .map(|f| f.env)
        .chain(crate::crash_fixes::PARTS.iter().map(|p| p.env))
        .collect();
    fixes.sort_unstable();
    envs.sort_unstable();
    assert_eq!(fixes, envs);
    let mut seen = std::collections::BTreeSet::new();
    for row in &rows {
        assert!(row.section.starts_with("nv-rs "), "{row:?}");
        assert!(!row.section.contains(':'), "{row:?}");
        assert!(!row.comment.trim().is_empty(), "{row:?}");
        assert!(row.key.starts_with(['b', 'f', 'i', 's']), "{row:?}");
        assert!(seen.insert(row.key.to_ascii_lowercase()), "{row:?}");
        if row.key.starts_with('b') {
            assert!(flag(row.default).is_some(), "{row:?}");
        }
        if row.key.starts_with('f') {
            assert!(
                row.default.parse::<f32>().is_ok_and(f32::is_finite),
                "{row:?}"
            );
        }
    }
    assert_eq!(
        rows.iter()
            .filter(|r| r.section != FIXES_SECTION)
            .map(|r| r.key)
            .collect::<Vec<_>>(),
        [
            "sPreset",
            "bBorderless",
            "sRenderer",
            "iFrameLimit",
            "iMenuFrameLimit",
            "bShowFrameRate",
            "bAmbientOcclusion",
            "fAmbientOcclusionStrength",
            "bSunShadows",
            "bSunLightFromSky",
            "bSunShadowsCharacters",
            "sDrawItems",
            "bSteppedThreads",
            "bRenderThread",
            "bNotBackground"
        ]
    );
}

/// The table's values are the built-in defaults of a play run (the only run that reads the
/// file), so the generated file changes nothing.
#[test]
fn the_tables_values_are_the_built_in_defaults() {
    let keys = Keys::read(&generated());
    assert_eq!(keys.preset, Some(Preset::Fixes));
    assert_eq!(keys.borderless, Some(crate::fixes::PLAY_BORDERLESS));
    assert_eq!(keys.renderer, Some(crate::fixes::PLAY_RENDERER));
    assert_eq!(keys.frame_limit, Some(0));
    assert_eq!(
        keys.menu_frame_limit,
        Some(crate::fixes::DEFAULT_MENU_FRAME_LIMIT)
    );
    assert_eq!(
        keys.stepped_threads,
        Some(crate::fixes::PLAY_THREADS == "stepped")
    );
    assert_eq!(keys.render_thread, Some(crate::fixes::PLAY_RENDER_THREAD));
    assert_eq!(keys.not_background, Some(crate::fixes::PLAY_NOT_BACKGROUND));
    assert_eq!(
        keys.show_frame_rate,
        Some(crate::fixes::PLAY_SHOW_FRAME_RATE)
    );
    assert_eq!(
        keys.ambient_occlusion,
        Some(crate::fixes::PLAY_AMBIENT_OCCLUSION)
    );
    assert_eq!(
        keys.ambient_occlusion_strength,
        Some(crate::fixes::PLAY_AMBIENT_OCCLUSION_STRENGTH)
    );
    assert_eq!(keys.sun_shadows, Some(crate::fixes::PLAY_SUN_SHADOWS));
    assert_eq!(keys.draw_items, Some(crate::fixes::PLAY_DRAW_ITEMS));
    assert_eq!(
        keys.sun_light_from_sky,
        Some(crate::fixes::PLAY_SUN_LIGHT_FROM_SKY)
    );
    assert_eq!(
        keys.sun_shadow_characters,
        Some(crate::fixes::PLAY_SUN_SHADOW_CHARACTERS)
    );
    // The fix lines are commented out: the preset decides.
    assert!(keys.fixes.is_empty());
    assert!(keys.bad.is_empty(), "{:?}", keys.bad);
    for row in rows().iter().filter(|r| r.section == FIXES_SECTION) {
        // A fix row writes what the fixes preset gives it: on, or off for a row off in every preset.
        let off = crate::fixes::OFF_IN_EVERY_PRESET.contains(&row.switch);
        assert_eq!(row.default, if off { "0" } else { "1" }, "{row:?}");
    }
}

/// The generated sections (`distribution/nv-rs-sections.ini`, written by
/// `scripts/game-ini-sections.sh`) hold exactly the table: each key once, with its comment
/// on the line above it, the fix rows commented out, nothing else. The table alone: the keys
/// of a plugin a build has are not in the file.
#[test]
fn the_generated_sections_are_the_table() {
    let text = generated();
    let lines: Vec<&str> = text.lines().collect();
    let mut keys = Vec::new();
    let mut section = "";
    for (i, line) in lines.iter().enumerate() {
        // Notes start with "; "; a fix row's line with ";" and its key.
        if line.is_empty() || line.starts_with("; ") {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = name;
            continue;
        }
        let Some((key, value)) = line.trim_start_matches(';').split_once('=') else {
            continue;
        };
        let row = rows_of(TABLE)
            .into_iter()
            .find(|r| r.key == key)
            .unwrap_or_else(|| panic!("line {}: {line} is not in the table", i + 1));
        assert_eq!(section, row.section, "{line}");
        assert_eq!(value, row.default, "{line}");
        assert_eq!(
            line.starts_with(';'),
            row.section == FIXES_SECTION,
            "{line}"
        );
        assert_eq!(
            lines[i - 1],
            format!("; {}", row.comment),
            "the comment above {key}"
        );
        keys.push(key);
    }
    assert_eq!(
        keys,
        rows_of(TABLE).iter().map(|r| r.key).collect::<Vec<_>>()
    );
}

fn generated() -> String {
    let bytes = include_bytes!("../../../../distribution/nv-rs-sections.ini");
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[test]
fn values_are_found_as_the_games_reader_finds_them() {
    let text = "[nv-rs Display]\n;iFrameLimit=30\n  IFRAMELIMIT = \"60\" \niFrameLimit=90\n\
                [General]\niFrameLimit=10\n[ NV-RS display ]\nbBorderless=1\n";
    assert_eq!(
        value(text, "nv-rs Display", "iFrameLimit").as_deref(),
        Some("60")
    );
    // Only the first section of a name counts (Windows, measured 2026-11-09): the key in the
    // later `[ NV-RS display ]` is not read.
    assert_eq!(value(text, "nv-rs Display", "bBorderless").as_deref(), None);
    assert_eq!(value(text, "General", "iFrameLimit").as_deref(), Some("10"));
    assert_eq!(
        value(text, "nv-rs Display", ";iFrameLimit").as_deref(),
        Some("30")
    );
    assert_eq!(value(text, "nv-rs Threads", "iFrameLimit").as_deref(), None);
}

/// Three more of Windows' answers (measure/ini/repeated-sections.md, scratch files): a key
/// repeated in one section gives its first line; a heading is the text up to its first `]`
/// (text after it or no `]` changes nothing; `[A]x=9` is a heading); a key before any heading
/// is in no section, and `[]` is a section named "".
#[test]
fn repeated_keys_headings_and_keys_before_any_section_read_as_windows_does() {
    assert_eq!(
        value("[A]\r\nx=1\r\nx=2\r\n", "A", "x").as_deref(),
        Some("1")
    );
    assert_eq!(
        value("[A]\r\nX=1\r\n x =2\r\n", "A", "x").as_deref(),
        Some("1")
    );
    for text in [
        "[A] trailing\r\nx=1\r\n",
        "[A]; note\r\nx=1\r\n",
        "[A]]\r\nx=1\r\n",
        "[A\r\nx=1\r\n",
        "[A]x=9\r\nx=1\r\n",
    ] {
        assert_eq!(value(text, "A", "x").as_deref(), Some("1"), "{text:?}");
    }
    assert_eq!(value("[A]]\r\nx=1\r\n", "A]", "x").as_deref(), None);
    assert_eq!(value("x=1\r\n[A]\r\ny=2\r\n", "", "x").as_deref(), None);
    assert_eq!(value("x=1\r\n[A]\r\ny=2\r\n", "A", "x").as_deref(), None);
    assert_eq!(value("x=1\r\n[]\r\nz=3\r\n", "", "z").as_deref(), Some("3"));
}

/// The game's reader's rules measured on 2026-11-16, read here through the core's one reader:
/// one pair of single quotes taken off as double ones are (`ini3-2026-11-16.txt`: `'1'` reads
/// 1, `"1'` stays), and a line ending at a lone CR (`ini4-2026-11-16.txt`, `STRING cr only`:
/// `[A]\rx=1\ry=2\r` reads y as 2).
#[test]
fn single_quotes_and_a_lone_cr_read_as_the_game_reads_them() {
    let text = "[nv-rs Display]\r\nsRenderer='vulkan'\r\niFrameLimit=\"144'\r\n";
    assert_eq!(
        value(text, "nv-rs Display", "sRenderer").as_deref(),
        Some("vulkan")
    );
    assert_eq!(
        value(text, "nv-rs Display", "iFrameLimit").as_deref(),
        Some("\"144'")
    );
    assert_eq!(value("[A]\rx=1\ry=2\r", "A", "y").as_deref(), Some("2"));
    let keys = Keys::read("[nv-rs Display]\riFrameLimit='60'\r");
    assert_eq!(keys.frame_limit, Some(60));
}

/// Windows' answers on a file with a repeated section name (measure/ini/repeated-sections.md,
/// scratch files, 2026-11-09): the first section of the name only, case and the spaces in the
/// brackets aside; an empty first section hides a later one too.
#[test]
fn only_the_first_section_of_a_name_is_read() {
    let text = "[A]\r\nx=1\r\n[B]\r\nz=3\r\n[a]\r\ny=2\r\nx=9\r\n[ A ]\r\nw=6\r\n";
    assert_eq!(value(text, "A", "x").as_deref(), Some("1"));
    assert_eq!(value(text, "A", "y").as_deref(), None);
    assert_eq!(value(text, "A", "w").as_deref(), None);
    assert_eq!(value(text, "B", "z").as_deref(), Some("3"));
    assert_eq!(value(text, " A ", "x").as_deref(), Some("1"));
    let text = "[a]\r\nx=1\r\n[A]\r\ny=2\r\n[C]\r\nq=1\r\n[C]\r\nq=2\r\nr=3\r\n";
    assert_eq!(value(text, "A", "x").as_deref(), Some("1"));
    assert_eq!(value(text, "A", "y").as_deref(), None);
    assert_eq!(value(text, "C", "q").as_deref(), Some("1"));
    assert_eq!(value(text, "C", "r").as_deref(), None);
    assert_eq!(value("[A]\r\n[A]\r\nx=1\r\n", "A", "x").as_deref(), None);
}

/// Unknown keys, original keys and notes are passed over; a value we can't use leaves the
/// default and is named once.
#[test]
fn unknown_keys_pass_and_bad_values_fall_back() {
    let text = "[nv-rs General]\nsPreset=Vanilla\nsSomethingNew=1\n\
                [nv-rs Display]\niFrameLimit=fast\nbBorderless=yes\niMenuFrameLimit=\n\
                [nv-rs Fixes]\n;bUncap=0\nbGrabPush=0\nbTopicIndex=2\n\
                [General]\nbUseThreadedAI=1\n";
    let keys = Keys::read(text);
    assert_eq!(keys.preset, Some(Preset::Vanilla));
    assert_eq!(keys.frame_limit, None);
    assert_eq!(keys.borderless, None);
    assert_eq!(keys.menu_frame_limit, None);
    assert_eq!(keys.fixes, [("NV_GRAB_PUSH", false)]);
    assert_eq!(
        keys.bad_line().unwrap(),
        "Fallout.ini's nv-rs settings: not used, the default instead: \
         bBorderless=yes, iFrameLimit=fast, bTopicIndex=2"
    );
    assert_eq!(
        Keys::read("[General]\nsLanguage=ENGLISH\n"),
        Keys::default()
    );
    assert_eq!(Keys::default().bad_line(), None);
}

/// `sRenderer`: vulkan or d3d9, any case; anything else leaves the default and is named once.
#[test]
fn the_renderer_is_vulkan_or_d3d9() {
    let read = |v: &str| Keys::read(&format!("[nv-rs Display]\nsRenderer={v}\n"));
    assert_eq!(read("vulkan").renderer, Some(Renderer::Vulkan));
    assert_eq!(read(" D3D9 ").renderer, Some(Renderer::D3d9));
    assert_eq!(read("\"Vulkan\"").renderer, Some(Renderer::Vulkan));
    let bad = read("dx12");
    assert_eq!(bad.renderer, None);
    assert_eq!(bad.bad, ["sRenderer=dx12"]);
    assert_eq!(read("").renderer, None);
    assert!(read("").bad.is_empty());
}

#[test]
fn the_documents_folder_comes_from_the_adapter_table() {
    let hex = |s: &str| s.bytes().map(|b| format!("{b:02x}")).collect::<String>();
    let table = format!(
        "GetACP\t\t4e4\t\nSHGetFolderPathA\t1c 0\t0\t{}\nSHGetFolderPathA\t5 0\t0\t{}\n\
         SHGetFolderPathA\t5 0\t0\t{}0000\n",
        hex(r"C:\Local"),
        hex(r"C:\Old"),
        hex(r"D:\Play\docs"),
    );
    assert_eq!(
        path_from_table(&table).unwrap().unwrap(),
        Path::new(r"D:\Play\docs")
            .join("My Games")
            .join("FalloutNV")
            .join("Fallout.ini")
    );
    assert_eq!(path_from_table("GetACP\t\t4e4\t\n"), Ok(None));
    // A UTF-8 name (what the launcher writes) is read; a one-byte code page's isn't, and the
    // miss is said rather than passed over.
    let utf8 = format!("SHGetFolderPathA\t5 0\t0\t{}\n", hex("D:\\Play\\Jos\u{e9}"));
    let path = path_from_table(&utf8).unwrap().unwrap();
    assert!(path.starts_with("D:\\Play\\Jos\u{e9}"), "{path:?}");
    // "D:\Play\Jos" and the one byte e9 a Western code page has for the accented e.
    let ansi = "SHGetFolderPathA\t5 0\t0\t443a5c506c61795c4a6f73e9\n";
    let why = path_from_table(ansi).unwrap_err();
    assert!(why.contains("not read"), "{why}");
}

/// Linux and macOS: the table's Documents on drive Z: is this system's folder.
#[cfg(not(windows))]
#[test]
fn a_documents_folder_on_drive_z_is_this_systems() {
    let hex = |s: &str| s.bytes().map(|b| format!("{b:02x}")).collect::<String>();
    let table = format!(
        "SHGetFolderPathA\t5 0\t0\t{}\n",
        hex(r"Z:\home\me\.local\share\nv-rs\game\Documents")
    );
    assert_eq!(
        path_from_table(&table).unwrap().unwrap(),
        Path::new("/home/me/.local/share/nv-rs/game/Documents/My Games/FalloutNV/Fallout.ini")
    );
}
