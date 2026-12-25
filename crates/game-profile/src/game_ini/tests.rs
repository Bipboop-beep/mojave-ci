//! Tests for `game_ini`.

use super::*;

/// Made-up text in the shape of a game's INI file (not the game's own).
const MADE_UP: &str = "[General]\r\nsTestName=Abc\r\niTestCount=3\r\n\r\n[Display]\r\nfTestSize=1.5000\r\niPresentInterval=1\r\n";

/// The block in the line ends `eol`.
fn ours(eol: &str) -> String {
    SECTIONS
        .lines()
        .map(|line| format!("{line}{eol}"))
        .collect()
}

/// Every key of the block, in its order.
fn all_keys() -> Vec<&'static str> {
    rows().map(|row| row.1).collect()
}

#[test]
fn the_sections_go_on_top_once_and_the_rest_stays() {
    let seeded = with_sections(MADE_UP).unwrap();
    assert!(seeded.fresh);
    assert_eq!(seeded.added, all_keys());
    let out = seeded.text;
    assert_eq!(out, format!("{}\r\n{MADE_UP}", ours("\r\n")));
    // CRLF throughout, the sections' lines too.
    assert!(!out.replace("\r\n", "").contains('\n'));
    assert_eq!(out.matches("[nv-rs General]").count(), 1);
    // A second time changes nothing.
    let again = with_sections(&out).unwrap();
    assert_eq!(
        again,
        Seeded {
            text: out,
            fresh: false,
            added: Vec::new()
        }
    );
    // A file with LF ends gets LF lines.
    let lf = MADE_UP.replace("\r\n", "\n");
    let out = with_sections(&lf).unwrap().text;
    assert_eq!(out, format!("{}\n{lf}", ours("\n")));
    // A file that has every key (any case, set or commented out) is left as it is.
    let whole = ours("\r\n").to_ascii_uppercase();
    assert_eq!(with_sections(&whole).unwrap().text, whole);
    // Nothing to put them before.
    assert_eq!(with_sections("").unwrap().text, ours("\r\n"));
}

/// A file that starts with a UTF-8 byte order mark: the game does not take the heading glued
/// to the mark for a heading (Windows' reader measured 2026-11-09, measure/ini/DESIGN.md), so
/// the block goes at the end and the player's bytes, the mark and that first line with them,
/// stay where they were.
#[test]
fn a_file_with_a_byte_order_mark_gets_the_sections_at_its_end() {
    let marked = format!("{MARK}{MADE_UP}");
    let seeded = with_sections(&marked).unwrap();
    assert!(seeded.fresh);
    assert_eq!(seeded.text, format!("{marked}\r\n{}", ours("\r\n")));
    // The game's reader, and ours: the glued heading's keys are in no section, as before; the
    // next section's and our own are read.
    assert_eq!(ini_value(&seeded.text, "General", "sTestName"), None);
    assert_eq!(
        ini_value(&seeded.text, "Display", "fTestSize"),
        Some("1.5000")
    );
    assert_eq!(
        ini_value(&seeded.text, "nv-rs General", "sPreset"),
        Some("fixes")
    );
    assert_eq!(with_sections(&seeded.text).unwrap().text, seeded.text);
    // No line end at the end of the file, LF ends: one is added first.
    let open = format!("{MARK}[General]\nsTestName=Abc");
    assert_eq!(
        with_sections(&open).unwrap().text,
        format!("{open}\n\n{}", ours("\n"))
    );
    // Only the mark.
    assert_eq!(
        with_sections(MARK).unwrap().text,
        format!("{MARK}{}", ours("\r\n"))
    );
}

#[test]
fn a_utf16_file_is_left_alone() {
    let little: String = "\u{ff}\u{fe}[\0G\0e\0n\0e\0r\0a\0l\0]\0\r\0\n\0".into();
    assert!(is_utf16(&little));
    assert_eq!(with_sections(&little), None);
    assert_eq!(with_sections("\u{fe}\u{ff}\0[\0G"), None);
    assert!(!is_utf16(MADE_UP) && !is_utf16(MARK));
}

/// A file with one section of ours made by hand, or one that lost lines: every section and
/// key of the block it lacks is added, with its note; what is there stays byte for byte.
#[test]
fn a_file_with_some_of_the_sections_gets_the_rest() {
    // One hand-made section at the end of the file, one key in it.
    let hand = format!("{MADE_UP}\r\n[nv-rs Display]\r\niFrameLimit=60\r\n");
    let seeded = with_sections(&hand).unwrap();
    assert!(!seeded.fresh);
    let out = &seeded.text;
    assert!(out.starts_with(&hand), "what was there stays first");
    let block = ours("\r\n");
    let rest = &out[hand.len()..];
    // A key's two lines in the block: its note and the key.
    let with_note = |key: &str| {
        let at = block.find(&format!("\r\n{key}=")).unwrap() + 2;
        let note = block[..at - 2].rfind("\r\n").unwrap() + 2;
        let end = at + block[at..].find("\r\n").unwrap() + 2;
        block[note..end].to_string()
    };
    // The section's own missing keys under it, each with its note, then the other sections
    // as the block has them, an empty line before each.
    let display_rest = format!(
        "{}{}{}{}{}{}{}{}{}{}",
        with_note("bBorderless"),
        with_note("sRenderer"),
        with_note("iMenuFrameLimit"),
        with_note("bShowFrameRate"),
        with_note("bAmbientOcclusion"),
        with_note("fAmbientOcclusionStrength"),
        with_note("bSunShadows"),
        with_note("bSunLightFromSky"),
        with_note("bSunShadowsCharacters"),
        with_note("sDrawItems")
    );
    assert!(
        display_rest.starts_with("; 1 = the game's window")
            && display_rest.contains("\r\n; Most frames a second in menus")
    );
    let general =
        &block[block.find("[nv-rs General]").unwrap()..block.find("[nv-rs Display]").unwrap()];
    let threads_on = &block[block.find("[nv-rs Threads]").unwrap()..];
    assert_eq!(rest, format!("{display_rest}\r\n{general}{threads_on}"));
    let mut keys = seeded.added.clone();
    keys.push("iFrameLimit");
    keys.sort_unstable();
    let mut all = all_keys();
    all.sort_unstable();
    assert_eq!(keys, all, "each key of the block once");
    assert_eq!(ini_value(out, "nv-rs Display", "iFrameLimit"), Some("60"));
    for (section, key, _, default) in rows().filter(|r| r.0 != FIXES_SECTION) {
        let want = if key == "iFrameLimit" { "60" } else { default };
        assert_eq!(ini_value(out, section, key), Some(want), "{key}");
    }
    assert_eq!(ini_value(out, "nv-rs Fixes", "bUncap"), None, "commented");
    assert!(out.contains("\r\n;bUncap=1\r\n") && out.contains("; Each fix follows sPreset."));
    assert_eq!(
        with_sections(out).unwrap().text,
        *out,
        "nothing more to add"
    );

    // A section in the middle of the file, LF ends, a key commented out by the player and
    // the last line without its end: the key stays commented, the rest comes in.
    let middle =
        "[nv-rs Threads]\n;bSteppedThreads=1\n\n[General]\nx=1\n[NV-RS GENERAL]\nspreset=vanilla";
    let seeded = with_sections(middle).unwrap();
    let out = &seeded.text;
    assert!(out.starts_with("[nv-rs Threads]\n;bSteppedThreads=1\n; 1 = the Direct3D 9 calls go to a drawing thread of their own; 0 = on the game's threads, as the original makes them.\nbRenderThread=1\n; 1 = Windows does not slow the game down or move it to the slower cores when its window is not the active one (the default); 0 = let Windows decide: saves power and heat with the game in the background.\nbNotBackground=1\n\n[General]\nx=1\n[NV-RS GENERAL]\nspreset=vanilla\n\n[nv-rs Display]\n"), "{out}");
    assert!(!out.contains('\r'));
    assert!(!seeded.added.contains(&"bSteppedThreads") && !seeded.added.contains(&"sPreset"));
    assert_eq!(ini_value(out, "nv-rs General", "sPreset"), Some("vanilla"));
    assert_eq!(ini_value(out, "nv-rs Threads", "bSteppedThreads"), None);
    // The block's last line, whichever key that is (a new key at its end must not break this).
    let last = SECTIONS.trim_end().lines().last().unwrap();
    assert!(
        last.starts_with(';') && out.ends_with(&format!("{last}\n")),
        "{last}"
    );
    assert_eq!(with_sections(out).unwrap().text, *out);
}

/// A file whose lines end at a lone CR and that already has our sections: its sections and
/// keys are found (the game's reader ends lines there too, measured), nothing of ours is
/// added twice, a key is set where it stands, and the game's reader reads what was written.
#[test]
fn a_lone_cr_file_with_our_sections() {
    let cr = "[General]\rx=1\r[nv-rs Display]\riFrameLimit=60\r";
    assert!(has_sections(cr));
    assert!(has_key(cr, "nv-rs Display", "iFrameLimit"));
    let seeded = with_sections(cr).unwrap();
    assert!(!seeded.fresh);
    assert!(!seeded.added.contains(&"iFrameLimit"), "not added twice");
    let out = &seeded.text;
    assert!(out.starts_with(cr), "what was there stays first");
    assert_eq!(out.matches("iFrameLimit=").count(), 1);
    assert_eq!(ini_value(out, "nv-rs Display", "iFrameLimit"), Some("60"));
    assert_eq!(
        with_sections(out).unwrap().text,
        *out,
        "nothing more to add"
    );
    let set = set_key(cr, "nv-rs Display", "iFrameLimit", "144");
    assert_eq!(set, "[General]\rx=1\r[nv-rs Display]\riFrameLimit=144\r");
    let added = set_key(cr, "nv-rs Display", "bBorderless", "0");
    assert_eq!(
        added,
        "[General]\rx=1\r[nv-rs Display]\rbBorderless=0\r\niFrameLimit=60\r"
    );
    assert_eq!(ini_value(&added, "nv-rs Display", "bBorderless"), Some("0"));
    assert_eq!(ini_value(&added, "General", "x"), Some("1"));
}

#[test]
fn a_key_is_set_where_it_stands() {
    let ini =
        "[A]\r\nx=1\r\n[nv-rs Display]\r\n; note\r\n  bBorderless = 0 \r\n[B]\r\nbBorderless=7\r\n";
    assert_eq!(
        set_key(ini, "NV-RS DISPLAY", "bborderless", "1"),
        "[A]\r\nx=1\r\n[nv-rs Display]\r\n; note\r\n  bBorderless =1\r\n[B]\r\nbBorderless=7\r\n"
    );
    // A commented line of that section becomes the key.
    let ini = "[nv-rs Fixes]\n; Uncapped.\n;bUncap=1\n";
    assert_eq!(
        set_key(ini, "nv-rs Fixes", "bUncap", "0"),
        "[nv-rs Fixes]\n; Uncapped.\nbUncap=0\n"
    );
    // Missing key: under the heading; missing section: at the end, in the file's line ends.
    assert_eq!(
        set_key("[Display]\r\nfX=1\r\n", "Display", "iPresentInterval", "0"),
        "[Display]\r\niPresentInterval=0\r\nfX=1\r\n"
    );
    assert_eq!(
        set_key("[Display]", "Display", "iPresentInterval", "0"),
        "[Display]\r\niPresentInterval=0\r\n"
    );
    assert_eq!(
        set_key("[General]\nx=1", "Display", "iPresentInterval", "1"),
        "[General]\nx=1\n[Display]\niPresentInterval=1\n"
    );
}

/// A fix line handed back to the preset: every line of the key in the first section of the
/// name becomes the note the generated sections write, its line end kept; a later section of
/// the name, a key of another name and every other byte stay, and the game then reads no value.
#[test]
fn a_key_unset_is_the_generated_note_again() {
    let ini = "[nv-rs Fixes]\r\n; Uncapped.\r\n  BUNCAP = 0 \r\nbGrabPush=0\r\nbUncap=1\r\n[A]\r\nbUncap=0\r\n[nv-rs fixes]\r\nbUncap=0";
    let out = unset_key(ini, "NV-RS FIXES", "bUncap", "1");
    assert_eq!(
        out,
        "[nv-rs Fixes]\r\n; Uncapped.\r\n;bUncap=1\r\nbGrabPush=0\r\n;bUncap=1\r\n[A]\r\nbUncap=0\r\n[nv-rs fixes]\r\nbUncap=0"
    );
    assert_eq!(ini_value(&out, "nv-rs Fixes", "bUncap"), None);
    assert_eq!(ini_value(&out, "nv-rs Fixes", "bGrabPush"), Some("0"));
    // Set again, the note becomes the key once more.
    let again = set_key(&out, "nv-rs Fixes", "bUncap", "0");
    assert_eq!(ini_value(&again, "nv-rs Fixes", "bUncap"), Some("0"));
    // Nothing to unset: the text as it was (a note, another section, no section, a lone CR).
    for text in [
        "[nv-rs Fixes]\n;bUncap=1\n",
        "[A]\nbUncap=0\n",
        "",
        "[nv-rs Fixes]\rbGrabPush=0\r",
    ] {
        assert_eq!(unset_key(text, "nv-rs Fixes", "bUncap", "1"), text);
    }
    assert_eq!(
        unset_key("[nv-rs Fixes]\rbUncap=0\rx=1", "nv-rs Fixes", "bUncap", "1"),
        "[nv-rs Fixes]\r;bUncap=1\rx=1"
    );
}

/// Windows' writes measured for three more shapes (measure/ini/repeated-sections.md): a key
/// repeated in one section has its first line changed, the spaces around its name kept; a
/// heading with text after its `]` is that section; a key before any heading belongs to no
/// section and stays as it is, and the key goes into the section asked for, made at the end
/// when missing (`[]` for the section named "").
#[test]
fn repeated_keys_headings_and_keys_before_any_section_are_written_as_windows_does() {
    assert_eq!(
        set_key("[A]\r\n X =1\r\nx=2\r\n", "A", "x", "5"),
        "[A]\r\n X =5\r\nx=2\r\n"
    );
    assert_eq!(
        set_key("[A] trailing\r\nx=1\r\n", "A", "x", "5"),
        "[A] trailing\r\nx=5\r\n"
    );
    let added = set_key("[A] trailing\r\nx=1\r\n", "A", "n", "8");
    assert!(added.starts_with("[A] trailing\r\n") && added.contains("\r\nn=8\r\n"));
    assert_eq!(
        set_key("x=1\r\n[A]\r\ny=2\r\n", "A", "x", "5"),
        "x=1\r\n[A]\r\nx=5\r\ny=2\r\n"
    );
    assert_eq!(
        set_key("x=1\r\n[A]\r\ny=2\r\n", "", "x", "5"),
        "x=1\r\n[A]\r\ny=2\r\n[]\r\nx=5\r\n"
    );
}

/// A repeated section name: Windows reads and writes only the first section of it
/// (measure/ini/repeated-sections.md), so `set_key` changes or adds the key there and leaves a
/// later section of the name as it is, and the completion counts a key that only a later
/// section has as missing.
#[test]
fn only_the_first_section_of_a_name_is_written() {
    let ini = "[A]\r\nx=1\r\n[B]\r\nz=3\r\n[a]\r\ny=2\r\nx=9\r\n";
    assert_eq!(
        set_key(ini, "A", "x", "5"),
        "[A]\r\nx=5\r\n[B]\r\nz=3\r\n[a]\r\ny=2\r\nx=9\r\n"
    );
    assert_eq!(
        set_key(ini, "A", "y", "7"),
        "[A]\r\ny=7\r\nx=1\r\n[B]\r\nz=3\r\n[a]\r\ny=2\r\nx=9\r\n"
    );
    assert_eq!(
        set_key(ini, "a", "n", "8"),
        "[A]\r\nn=8\r\nx=1\r\n[B]\r\nz=3\r\n[a]\r\ny=2\r\nx=9\r\n"
    );
    // An empty first section takes the key; a later one's commented line is not turned on.
    assert_eq!(
        set_key("[A]\r\n[A]\r\n;x=1\r\n", "A", "x", "5"),
        "[A]\r\nx=5\r\n[A]\r\n;x=1\r\n"
    );
    // Completion: our key only in a later section of the name is added to the first.
    let block = ours("\r\n");
    let line = block
        .lines()
        .find(|l| l.starts_with("bBorderless="))
        .unwrap();
    let text = format!("{}[nv-rs Display]\r\nbBorderless=7\r\n", block).replacen(
        &format!("{line}\r\n"),
        "",
        1,
    );
    let first = text.find("[nv-rs Display]").unwrap();
    assert!(!text[first..text.find("[nv-rs Threads]").unwrap()].contains("bBorderless="));
    let seeded = with_sections(&text).unwrap();
    assert_eq!(seeded.added, ["bBorderless"]);
    assert!(seeded
        .text
        .ends_with("[nv-rs Display]\r\nbBorderless=7\r\n"));
    assert_eq!(
        ini_value(&seeded.text, "nv-rs Display", "bBorderless"),
        ini_value(SECTIONS, "nv-rs Display", "bBorderless"),
        "the first section's, the block's value: the later 7 is not read"
    );
}

#[test]
fn settings_ini_choices_move_into_the_keys() {
    let seeded = with_sections(MADE_UP).unwrap();
    let fresh = seeded.text;
    let settings = Settings::parse(
        "Borderless=1\nPreset=vanilla\nFrameLimit=90\nMenuFrameLimit=\nVSync=Off\nNV_THREADS=stepped\nNV_RENDER_THREAD=0\nNV_UNCAP=0\nNV_TRACE_LIST=x\nNV_FIXES=vnv\nResolution=1920x1080\n",
    );
    let (out, unused) = apply_choices(&fresh, Some(&settings));
    let get = |s: &str, k: &str| ini_value(&out, s, k);
    assert_eq!(get("nv-rs General", "sPreset"), Some("vanilla"));
    assert_eq!(get("nv-rs Display", "bBorderless"), Some("1"));
    assert_eq!(get("nv-rs Display", "iFrameLimit"), Some("90"));
    assert_eq!(get("nv-rs Display", "iMenuFrameLimit"), Some("120"));
    assert_eq!(get("nv-rs Threads", "bSteppedThreads"), Some("1"));
    assert_eq!(get("nv-rs Threads", "bRenderThread"), Some("0"));
    assert_eq!(get("nv-rs Fixes", "bUncap"), Some("0"));
    assert_eq!(
        get("nv-rs Fixes", "bMenuCap"),
        None,
        "other fixes stay commented"
    );
    assert_eq!(get("Display", "iPresentInterval"), Some("0"));
    assert_eq!(unused, ["NV_FIXES", "NV_TRACE_LIST"]);
    // Only values changed: the same lines, the original part byte for byte.
    assert_eq!(out.lines().count(), fresh.lines().count());
    assert!(out.ends_with("[Display]\r\nfTestSize=1.5000\r\niPresentInterval=0\r\n"));
    // Nothing chosen: the sections as generated, the game's defaults (Play.exe has none of its
    // own, the borderless window included); a settings.ini without a Borderless line the same
    // for that key. Window chosen: the key says so.
    let (out, unused) = apply_choices(&fresh, None);
    assert_eq!(out, fresh);
    assert!(unused.is_empty());
    assert_eq!(ini_value(&fresh, "nv-rs Display", "bBorderless"), Some("1"));
    let (out, _) = apply_choices(&fresh, Some(&Settings::parse("FrameLimit=90\n")));
    assert_eq!(out, fresh.replace("iFrameLimit=0", "iFrameLimit=90"));
    let (out, _) = apply_choices(&fresh, Some(&Settings::parse("Borderless=0\n")));
    assert_eq!(out, fresh.replace("bBorderless=1", "bBorderless=0"));
    assert_ne!(out, fresh);
    // What the Settings screen writes for the threads side by side and the drawing thread on.
    let side = Settings::parse("NV_THREADS=real\nNV_RENDER_THREAD=1\n");
    let stepped = "[nv-rs Threads]\r\nbSteppedThreads=1\r\nbRenderThread=0\r\n";
    let (out, unused) = apply_choices(stepped, Some(&side));
    assert!(out.starts_with("[nv-rs Threads]\r\nbSteppedThreads=0\r\nbRenderThread=1\r\n"));
    assert!(unused.is_empty());
    // Another word chooses nothing and is named.
    let (out, unused) = apply_choices(stepped, Some(&Settings::parse("NV_THREADS=slice\n")));
    assert!(out.starts_with(stepped));
    assert_eq!(unused, ["NV_THREADS"]);
    // A number key takes a number (the Settings screen's lighting strength), nothing else.
    let strength = |line: &str| {
        let (out, unused) = apply_choices(&fresh, Some(&Settings::parse(line)));
        let value = ini_value(&out, "nv-rs Display", "fAmbientOcclusionStrength");
        (value.map(str::to_string), unused)
    };
    assert_eq!(
        strength("NV_AO_STRENGTH=0.4\n"),
        (Some("0.4".to_string()), vec![])
    );
    for word in ["strong", "inf", "NaN", "1"] {
        let (value, unused) = strength(&format!("NV_AO_STRENGTH={word}\n"));
        if word == "1" {
            assert_eq!(value.as_deref(), Some("1"));
            continue;
        }
        assert_eq!(value.as_deref(), Some("0.7"), "{word}: the file's own");
        assert_eq!(unused, ["NV_AO_STRENGTH"]);
    }
    // A fix line handed back to the preset: the key the file holds becomes the generated
    // note again (any case of the word); another fix's key stays, and a key outside the fixes
    // takes no such word.
    let held = set_key(
        &set_key(&fresh, FIXES_SECTION, "bUncap", "0"),
        FIXES_SECTION,
        "bGrabPush",
        "0",
    );
    let back = "NV_UNCAP=Preset\nNV_AO=preset\n";
    let (out, unused) = apply_choices(&held, Some(&Settings::parse(back)));
    assert_eq!(out, set_key(&fresh, FIXES_SECTION, "bGrabPush", "0"));
    assert_eq!(ini_value(&out, FIXES_SECTION, "bUncap"), None);
    assert_eq!(unused, ["NV_AO"]);
    let (same, _) = apply_choices(&fresh, Some(&Settings::parse("NV_UNCAP=preset\n")));
    assert_eq!(
        same, fresh,
        "a key that follows the preset already: nothing changes"
    );
}

/// While a settings.ini exists it wins, line by line, over a file that already has the
/// sections: the rule the Settings screen follows too. What it does not name stays the file's.
#[test]
fn settings_ini_wins_over_a_file_that_has_the_sections() {
    let had = "[nv-rs General]\r\nsPreset=fixes\r\n[nv-rs Display]\r\nbBorderless=0\r\niFrameLimit=30\r\niMenuFrameLimit=45\r\n[nv-rs Threads]\r\nbSteppedThreads=1\r\n";
    let settings =
        Settings::parse("Borderless=1\nPreset=vanilla\nFrameLimit=90\nNV_RENDER_THREAD=0\n");
    let (out, _) = apply_choices(had, Some(&settings));
    assert_eq!(
        out,
        "[nv-rs General]\r\nsPreset=vanilla\r\n[nv-rs Display]\r\nbBorderless=1\r\niFrameLimit=90\r\niMenuFrameLimit=45\r\n[nv-rs Threads]\r\nbRenderThread=0\r\nbSteppedThreads=1\r\n"
    );
    // No Borderless line: the player's 0 stays; with no settings.ini at all nothing changes,
    // an empty key included (the game reads it as its default).
    let (out, _) = apply_choices(had, Some(&Settings::parse("FrameLimit=90\n")));
    assert_eq!(out, had.replace("iFrameLimit=30", "iFrameLimit=90"));
    assert_eq!(apply_choices(had, None).0, had);
    let empty = "[nv-rs Display]\r\nbBorderless=\r\n";
    assert_eq!(apply_choices(empty, None).0, empty);
}

/// The borderless window as the game decides it in a play run: the file's line, else the
/// default, which is the host's table's and what the generated sections say.
#[test]
fn borderless_is_the_files_line_or_the_tables_default() {
    assert!(borderless("[nv-rs Display]\r\nbBorderless=1\r\n"));
    assert!(!borderless("[nv-rs Display]\r\nbBorderless=0\r\n"));
    assert!(!borderless("[ NV-RS display ]\n  bborderless = \"0\" \n"));
    let default = rows().find(|row| row.1 == "bBorderless").unwrap().3 == "1";
    for no_choice in [
        "",
        "[General]\r\nx=1\r\n",
        "[nv-rs Display]\r\niFrameLimit=60\r\n",
        "[nv-rs Display]\r\n;bBorderless=0\r\n",
        "[nv-rs Display]\r\nbBorderless=\r\n",
        "[nv-rs Display]\r\nbBorderless=yes\r\n",
        "[Display]\r\nbBorderless=0\r\n",
    ] {
        assert_eq!(borderless(no_choice), default, "{no_choice:?}");
    }
    assert_eq!(borderless(SECTIONS), default, "the generated sections");
    assert!(
        default,
        "borderless is the default (the maintainer, 2026-11-09)"
    );
    // A key the player commented out is theirs: left as it is, every byte.
    let off = "[nv-rs Display]\r\n;bBorderless=0\r\niFrameLimit=60\r\n";
    assert_eq!(apply_choices(off, None).0, off);
    let seeded = with_sections(off).unwrap();
    assert!(!seeded.added.contains(&"bBorderless"));
    assert!(apply_choices(&seeded.text, None).0.starts_with(off));
}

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
        "Borderless=0\nPreset=vanilla\nFrameLimit=60\nNV_THREADS=stepped\nNV_UNCAP=0\n",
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
                ("NV_FRAME_LIMIT", "60"),
                ("NV_MENU_FRAME_LIMIT", "120"),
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
            ("NV_FRAME_LIMIT", "0"),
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
    assert!(test.passed.contains(&("NV_UNCAP", "0".to_string())));
    assert!(!test.passed.iter().any(|(n, _)| *n == "NV_THREADS"));
}

/// The renderer: the file's `sRenderer` in `NV_D3D9`'s words when a test passes it on (d3d9 is
/// `real`; vulkan, and a value the game can't use, `wgpu`); settings.ini's `Renderer=` line moved
/// into the key, a word the game doesn't know choosing nothing.
#[test]
fn the_renderer_is_passed_in_nv_d3d9s_words() {
    let passed = |ini: &str| {
        switches(ini, None, |name| name == "NV_SHOT")
            .passed
            .into_iter()
            .find(|(n, _)| *n == "NV_D3D9")
            .map(|(_, v)| v)
    };
    for (ini, want) in [
        ("[nv-rs Display]\nsRenderer=d3d9\n", "real"),
        ("[nv-rs Display]\nsRenderer=D3D9\n", "real"),
        ("[nv-rs Display]\nsRenderer=vulkan\n", "wgpu"),
        ("[nv-rs Display]\nsRenderer=opengl\n", "wgpu"),
        ("[nv-rs Display]\nbBorderless=1\n", "wgpu"),
    ] {
        assert_eq!(passed(ini).as_deref(), Some(want), "{ini:?}");
    }
    let seeded = with_sections(MADE_UP).unwrap().text;
    let moved = |line: &str| {
        let (text, _) = apply_choices(&seeded, Some(&Settings::parse(line)));
        ini_value(&text, "nv-rs Display", "sRenderer").map(str::to_string)
    };
    assert_eq!(moved("Renderer=d3d9\n").as_deref(), Some("d3d9"));
    assert_eq!(moved("Renderer=Vulkan\n").as_deref(), Some("vulkan"));
    assert_eq!(moved("Renderer=opengl\n").as_deref(), Some("vulkan"));
}

/// The new lighting's strength in a test: the file's number as it is written (the game clamps
/// it), the default for one that is no number.
#[test]
fn a_test_gets_the_files_lighting_strength_when_it_is_a_number() {
    let strength = |line: &str| {
        let ini = format!("[nv-rs Display]\n{line}\n");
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
    let ini = "[nv-rs General]\nsPreset=vanilla\n[nv-rs Display]\nbBorderless=0\niFrameLimit=90\niMenuFrameLimit=bad\nfAmbientOcclusionStrength=0.9\n[nv-rs Threads]\nbSteppedThreads=1\n[nv-rs Fixes]\n;bUncap=1\nbGrabPush=0\nbTopicIndex=2\n";
    let fourteen = [
        "NV_PRESET",
        "NV_BORDERLESS",
        "NV_D3D9",
        "NV_FRAME_LIMIT",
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
            ("NV_FRAME_LIMIT", "90"),
            ("NV_MENU_FRAME_LIMIT", "120"),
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
            ("NV_GRAB_PUSH", "0"),
        ])
    );
    // A file that says nothing: a play run's values, so the test plays like the player's game.
    let plain = switches("[General]\nx=1\n", None, |name| name == "NV_SHOT");
    assert_eq!(
        plain.passed,
        pairs(&[
            ("NV_PRESET", "fixes"),
            ("NV_BORDERLESS", "1"),
            ("NV_D3D9", "wgpu"),
            ("NV_FRAME_LIMIT", "0"),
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
    let set = ["NV_UNCAP", "NV_PRESET", "NV_THREADS", "NV_GRAB_PUSH"];
    let pinned = switches(ini, None, |name| set.contains(&name));
    assert_eq!(pinned.test, Some("NV_UNCAP"));
    assert_eq!(pinned.kept, ["NV_PRESET", "NV_THREADS"]);
    assert!(pinned.removed.is_empty());
    assert_eq!(
        pinned.passed,
        pairs(&[
            ("NV_BORDERLESS", "0"),
            ("NV_D3D9", "wgpu"),
            ("NV_FRAME_LIMIT", "90"),
            ("NV_MENU_FRAME_LIMIT", "120"),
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
