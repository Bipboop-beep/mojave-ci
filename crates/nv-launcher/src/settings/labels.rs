//! Choose labels and descriptions from table keys, notes and the available character count.

use super::{table, Key, Row, FIXES_SECTION};
use std::sync::OnceLock;

/// Each shown table row's plain name and what it changes in the game, for a player (the table's
/// notes are for readers of Fallout.ini): the key, the name ([`LABEL_MAX`] with any
/// [`EXPERIMENTAL`] mark), the text ([`ABOUT_MAX`]). No key names, values or engine words; a
/// row with none here gets [`plain_of`] its note.
const PLAIN: &[(&str, &str, &str)] = &[
    ("bAmbientOcclusion", "Ambient occlusion", "A soft shade in corners, creases and where things meet the ground. Costs a little speed."),
    ("fAmbientOcclusionStrength", "Ambient occlusion strength", "How strong the ambient occlusion's shade is, from 0.1 (faint) to 1.0 (all of it)."),
    ("bSunShadows", "Sun shadows", "Objects cast shadows on the ground and on each other from the sun, and faintly from the moon at night, out to about 140 m. Costs about 1 ms a frame."),
    ("bSunLightFromSky", "Shadows follow the sun and moon", "Shadows point away from the sun by day and the moon by night. Off: the original's sun light, low from the north."),
    ("bSunShadowsCharacters", "Characters' sun shadows", "You (in third person), people, creatures and bodies cast sun and moon shadows that move with them, in place of the game's own."),
    ("bNotBackground", "Full speed in the background", "Windows does not slow the game down while its window is not the active one. Off: Windows decides, saving power and heat."),
    ("bTopicIndex", "Faster loads with dialogue mods", "The game finds where a dialogue line belongs without searching every topic: the same dialogue, faster loads with dialogue mods."),
    ("bShaderWarm", "Shaders made ready in menus", "With Direct3D 9, the graphics driver makes the game's shaders ready in the menus, not at their first use in play, where a frame would wait."),
    ("bIOWait", "Shorter waits for loading", "The game's waits for loading (entering an area, a load, a save) end once the files are in, not up to 50 ms later."),
    ("bThreadHeap", "Faster memory handling", "The game gets memory for its objects and texts faster: the pause menu opens sooner with mods and fights stutter less."),
    ("bHalfLoadedMove", "Fast running crash fix", "Running fast across areas no longer crashes the game when a character there changes how the game runs it while it is still loading."),
    ("bTextureReadFirst", "Textures read ahead of drawing", "Texture files are read and unpacked first, so drawing does not wait for them."),
    ("bPartLockFaceGen", "Save loading hang fix", "Loading a save with people nearby no longer hangs on the loading screen while their faces are being made."),
    ("bCellEntryWait", "No pause entering new areas", "Entering a new outdoor area no longer pauses for the areas loaded ahead; they load in the background afterwards."),
    ("bScriptsAfterAITasks", "Script and physics freeze fix", "Scripts on objects and quests that move or turn objects no longer freeze or stop the game by running at the same moment as the physics."),
    ("bCellOffsets", "Faster area loads with mods", "Areas from mods (and from YUP or TTW) are found through a table made as the game loads, not by searching the file each time."),
];

/// The mark of a row still being tried, in its label.
pub const EXPERIMENTAL_MARK: &str = " (experimental)";

/// Rows still being tried outside the fix rows, marked in their labels: the sun shadows (the fix
/// rows' are the table's off in every preset, [`is_experimental`]). Ambient occlusion is being
/// tried too, but its name and the mark do not fit a row ([`LABEL_MAX`]): the list's note says it
/// ([`List::notes_on`]).
const EXPERIMENTAL: [&str; 1] = ["bSunShadows"];

/// Whether a table row is still being tried: one of [`EXPERIMENTAL`], or a fix row off in every
/// preset (the table's 0: the host's `OFF_IN_EVERY_PRESET`, which a host test holds to it).
fn is_experimental(k: &Key) -> bool {
    EXPERIMENTAL.contains(&k.key) || (k.section == FIXES_SECTION && k.default == "0")
}

/// The longest label a row of the table may have: its row, `"> "`, the label, `": "` and `Off`,
/// fits the highlight (695 wide) in the plain look, 18 a character (a test measures it).
pub const LABEL_MAX: usize = 31;

/// The longest text a row's choices screen shows under its first line: with that line it shows
/// whole in the plain look (a test checks every screen).
pub const ABOUT_MAX: usize = 160;

/// Whether a word names a key or a value (`bIOWait`, `iMenuFrameLimit`, `NV_IO_WAIT`, `x=1`): never
/// in a text a player reads.
fn is_jargon(word: &str) -> bool {
    let w = word.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '=');
    let mut c = w.chars();
    let key = matches!(c.next(), Some('b' | 'f' | 'i' | 's'))
        && c.next().is_some_and(|c| c.is_ascii_uppercase())
        && w.chars().any(|c| c.is_ascii_lowercase());
    key || w.contains('=') || w.contains('_')
}

/// A short plain text from a table note, for a row with none of its own in [`PLAIN`]: what the
/// row does (after its name, or after `1 = `, up to `0 = `), its first sentence, without the parts
/// in brackets or a word that names a key or a value; at most [`ABOUT_MAX`] long, whole words.
fn plain_of(note: &str) -> String {
    let body = match note.strip_prefix("1 = ") {
        Some(on) => on.split("; 0 =").next().unwrap_or(on),
        None if name_in(note).is_some() => note.split_once(':').map_or(note, |(_, b)| b),
        None => note,
    };
    let mut text = String::new();
    let mut depth = 0usize;
    for c in body.chars() {
        match c {
            '(' => depth += 1,
            ')' if depth > 0 => depth -= 1,
            _ if depth == 0 => text.push(c),
            _ => {}
        }
    }
    let first = text.split(". ").next().unwrap_or(&text);
    let first = first.split("; ").next().unwrap_or(first);
    let mut out = String::new();
    for word in first.split_whitespace().filter(|w| !is_jargon(w)) {
        let next = if out.is_empty() {
            word.to_string()
        } else if word.starts_with([',', '.', ';', ':']) {
            format!("{out}{word}")
        } else {
            format!("{out} {word}")
        };
        if next.chars().count() > ABOUT_MAX - 1 {
            break;
        }
        out = next;
    }
    let out = out.trim_end_matches([',', '.', ';', ':', ' ']);
    let mut chars = out.chars();
    match chars.next() {
        Some(c) => format!("{}{}.", c.to_ascii_uppercase(), chars.as_str()),
        None => String::new(),
    }
}

/// The name a note starts with (`Thread heap: ...`), without a part in brackets (`Loads in
/// steps (off in every preset until checked): ...`); none for a note that says what a value
/// does (`1 = ...`) or has no name.
fn name_in(note: &str) -> Option<&str> {
    let (name, _) = note.split_once(':')?;
    let name = name.split(" (").next().unwrap_or(name).trim();
    (!name.is_empty() && !name.contains('=')).then_some(name)
}

/// A key's own words (`bCellEntryWait`: "Cell entry wait"), its type letter left out, at most
/// `max` long (whole words).
fn words_of(key: &str, max: usize) -> String {
    let chars: Vec<char> = key.chars().skip(1).collect();
    let mut words: Vec<String> = Vec::new();
    for (i, &c) in chars.iter().enumerate() {
        let after_lower = i > 0 && chars[i - 1].is_ascii_lowercase();
        let before_lower = i > 0 && chars.get(i + 1).is_some_and(char::is_ascii_lowercase);
        if words.is_empty() || (c.is_ascii_uppercase() && (after_lower || before_lower)) {
            words.push(String::new());
        }
        if let Some(w) = words.last_mut() {
            w.push(c);
        }
    }
    let mut out = String::new();
    for (i, w) in words.iter().enumerate() {
        // A word in capitals (LOD, AI) stays as it is; the others in small letters after the first.
        let caps = w.chars().filter(char::is_ascii_uppercase).count() > 1;
        let w = if i == 0 || caps {
            w.clone()
        } else {
            w.to_ascii_lowercase()
        };
        let next = if out.is_empty() {
            w
        } else {
            format!("{out} {w}")
        };
        if next.chars().count() > max {
            break;
        }
        out = next;
    }
    out
}

/// Each table key's label: [`PLAIN`]'s name, else its note's name when it fits and no other key's
/// note has the same name, else its own words; with [`EXPERIMENTAL_MARK`] for a row still being
/// tried, all of it at most [`LABEL_MAX`] long.
fn labels_of(keys: &[Key]) -> Vec<String> {
    keys.iter()
        .map(|k| {
            let mark = if is_experimental(k) {
                EXPERIMENTAL_MARK
            } else {
                ""
            };
            let room = LABEL_MAX - mark.len();
            let name = match PLAIN.iter().find(|(key, _, _)| *key == k.key) {
                Some((_, label, _)) => label.to_string(),
                None => match name_in(k.note) {
                    Some(name)
                        if name.chars().count() <= room
                            && keys
                                .iter()
                                .filter(|o| name_in(o.note) == Some(name))
                                .count()
                                == 1 =>
                    {
                        name.to_string()
                    }
                    _ => words_of(k.key, room),
                },
            };
            format!("{name}{mark}")
        })
        .collect()
}

/// [`labels_of`] the host's table, in its order.
fn labels() -> &'static [String] {
    static LABELS_NOW: OnceLock<Vec<String>> = OnceLock::new();
    LABELS_NOW.get_or_init(|| labels_of(table()))
}

impl Row {
    /// What a table row changes in the game, for a player: [`PLAIN`]'s text, else a plain short
    /// form of the table's note ([`plain_of`]).
    pub fn about(self) -> Option<String> {
        let Row::Key(k) = self else {
            return None;
        };
        Some(match PLAIN.iter().find(|(key, _, _)| *key == k.key) {
            Some((_, _, text)) => text.to_string(),
            None => plain_of(k.note),
        })
    }

    /// Its name on the screen (Settings.ps1's labels).
    pub fn label(self) -> &'static str {
        match self {
            Row::Renderer => "Renderer",
            Row::DisplayMode => "Display mode",
            Row::Resolution => "Resolution",
            Row::AntiAliasing => "Anti-aliasing",
            Row::Anisotropy => "Anisotropic filtering",
            Row::VSync => "V-sync",
            Row::GameFixes => "Game fixes",
            Row::MenuFrameLimit => "Launcher text frame rate",
            Row::FrameRateCounter => "Frame rate counter",
            Row::GameThreads => "Game threads",
            Row::DrawingThread => "Drawing thread",
            // A table row's label ([`labels_of`]); the key itself for one not in the table.
            Row::Key(k) => table()
                .iter()
                .position(|t| std::ptr::eq(t, k))
                .and_then(|i| labels().get(i))
                .map_or(k.key, String::as_str),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{parse, row, List, HIDDEN, NEEDS, NUMBERS, ROWS, TABLE, WINDOWS_ONLY};
    use super::{
        is_experimental, is_jargon, labels_of, name_in, plain_of, table, words_of, Key, Row,
        ABOUT_MAX, EXPERIMENTAL, EXPERIMENTAL_MARK, FIXES_SECTION, LABEL_MAX, PLAIN,
    };

    /// Every line of the host's table is one row, in one list: one of the eleven reads it, or
    /// it is a fix row (Fixes one by one), or it is in New lighting and more, in the table's
    /// order; only a key that does nothing in play is left out, and off Windows a key that
    /// changes nothing there. The launcher's own lists name only keys the table has.
    #[test]
    fn every_line_of_the_table_is_one_row() {
        let keys: Vec<&str> = TABLE
            .lines()
            .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
            .map(|l| l.split('\t').nth(1).unwrap())
            .collect();
        assert_eq!(keys.len(), table().len());
        assert!(keys.len() > 20, "{}", keys.len());
        for windows in [true, false] {
            let more = List::More.rows_on(windows);
            let fixes = List::Fixes.rows_on(windows);
            let mut seen: Vec<&str> = ROWS.iter().filter_map(|r| r.table_key()).collect();
            for r in more.iter().chain(&fixes) {
                let Row::Key(k) = r else {
                    panic!("{r:?} is not a table row");
                };
                seen.push(k.key);
            }
            let mut left: Vec<&str> = keys.clone();
            left.retain(|k| !HIDDEN.contains(k));
            if !windows {
                left.retain(|k| !WINDOWS_ONLY.contains(k));
            }
            let mut sorted = seen.clone();
            sorted.sort_unstable();
            left.sort_unstable();
            assert_eq!(sorted, left, "windows {windows}");
            // In the table's order, fix rows only in their own list.
            let order = |rows: &[Row]| -> Vec<usize> {
                rows.iter()
                    .map(|r| match r {
                        Row::Key(k) => keys.iter().position(|x| x == &k.key).unwrap(),
                        _ => unreachable!(),
                    })
                    .collect()
            };
            assert!(order(&more).is_sorted() && order(&fixes).is_sorted());
            assert!(fixes
                .iter()
                .all(|r| matches!(r, Row::Key(k) if k.section == FIXES_SECTION)));
            assert!(more
                .iter()
                .all(|r| matches!(r, Row::Key(k) if k.section != FIXES_SECTION)));
        }
        let fix_lines = TABLE
            .lines()
            .filter(|l| l.starts_with("mojave-ci Fixes\t"))
            .filter(|l| !HIDDEN.iter().any(|k| l.contains(&format!("\t{k}\t"))))
            .filter(|l| {
                cfg!(windows) || !WINDOWS_ONLY.iter().any(|k| l.contains(&format!("\t{k}\t")))
            })
            .count();
        assert_eq!(List::Fixes.rows().len(), fix_lines);
        assert_eq!(
            List::More.rows().len(),
            List::More.rows_on(cfg!(windows)).len()
        );
        assert_eq!(List::Main.rows(), ROWS);
        // The still objects drawn from kept records are the engineers': in no list on any system.
        for windows in [true, false] {
            assert!(!List::More.rows_on(windows).contains(&row("sDrawItems")));
        }
        assert!(!List::Fixes.rows_on(false).contains(&row("bShaderWarm")));
        assert!(List::Fixes.rows_on(true).contains(&row("bShaderWarm")));
        for key in PLAIN
            .iter()
            .map(|(k, _, _)| *k)
            .chain(NUMBERS.iter().map(|(k, _, _)| *k))
            .chain(WINDOWS_ONLY)
            .chain(HIDDEN)
            .chain(EXPERIMENTAL)
            .chain(NEEDS.iter().flat_map(|(k, p, _)| [*k, *p]))
        {
            assert!(keys.contains(&key), "{key} is not in the host's table");
        }
        // The new lighting's switches and the background row are there (the last on Windows only).
        let more_keys: Vec<&str> = List::More
            .rows_on(true)
            .iter()
            .filter_map(|r| match r {
                Row::Key(k) => Some(k.key),
                _ => None,
            })
            .collect();
        for key in [
            "bAmbientOcclusion",
            "fAmbientOcclusionStrength",
            "bSunShadows",
            "bSunLightFromSky",
            "bSunShadowsCharacters",
            "bNotBackground",
        ] {
            assert!(more_keys.contains(&key), "{key}: {more_keys:?}");
        }
        assert!(!List::More.rows_on(false).contains(&row("bNotBackground")));
    }

    /// A shown row's label and text are the player's: [`PLAIN`]'s, no key names, values or
    /// engine words, each label unique in its list and fitting its row, a row still being tried
    /// marked; a row with none of its own takes its note's name when that fits and is no other
    /// row's, else its key's words, and a plain short form of its note.
    #[test]
    fn labels_and_texts_are_plain() {
        assert_eq!(
            name_in("Thread heap: the game's small blocks"),
            Some("Thread heap")
        );
        assert_eq!(
            name_in("Loads in steps (off in every preset until checked): at"),
            Some("Loads in steps")
        );
        assert_eq!(name_in("1 = new lighting: ambient occlusion"), None);
        assert_eq!(
            name_in("How strong the shade is; 0.7 is the default."),
            None
        );
        assert_eq!(words_of("bCellEntryWait", LABEL_MAX), "Cell entry wait");
        assert_eq!(
            words_of("bPartLockFaceGen", LABEL_MAX),
            "Part lock face gen"
        );
        assert_eq!(
            words_of("bTheVeryLongKeyNameThatGoesOnAndOnPastTheRow", LABEL_MAX),
            "The very long key name that"
        );
        // Two notes with one name, a name too long, a row off in every preset: each takes its
        // key's words (the last with the mark, in the room left); and a plain text of its note.
        let made_up = parse(concat!(
            "mojave-ci Fixes\tbCrashFixTextureEntries\tNV_A\t1\tCrash fix: a click does nothing.\n",
            "mojave-ci Fixes\tbCrashFixTextureLookups\tNV_B\t1\tCrash fix: a drop drops nothing (bQuantity=1).\n",
            "mojave-ci Fixes\tbShort\tNV_C\t1\tA short name: yes; with bHalfLoadedMove only.\n",
            "mojave-ci Fixes\tbLongOneOfManyKeys\tNV_D\t0\tA name far too long to fit in its row at all: no.\n",
            "mojave-ci Display\tbNew\tNV_E\t0\t1 = new: a shade (Vulkan only); 0 = none.\n",
        ));
        assert_eq!(
            labels_of(&made_up),
            [
                "Crash fix texture entries",
                "Crash fix texture lookups",
                "A short name",
                "Long one of many (experimental)",
                "New",
            ]
        );
        let texts: Vec<String> = made_up.iter().map(|k| plain_of(k.note)).collect();
        assert_eq!(
            texts,
            [
                "A click does nothing.",
                "A drop drops nothing.",
                "Yes.",
                "No.",
                "New: a shade.",
            ]
        );
        assert!(
            is_jargon("bHalfLoadedMove")
                && is_jargon("iMenuFrameLimit,")
                && is_jargon("NV_HALF_LOADED_MOVE")
        );
        assert!(is_jargon("x=1") && !is_jargon("bodies") && !is_jargon("VNV's"));
        assert_eq!(row("bHalfLoadedMove").label(), "Fast running crash fix");
        assert_eq!(
            row("bScriptsAfterAITasks").label(),
            "Script and physics freeze fix"
        );
        // Ambient occlusion by the name players know; with the mark it would not fit its row, so
        // the list's note says the new lighting is still being tried.
        assert_eq!(row("bAmbientOcclusion").label(), "Ambient occlusion");
        assert!(format!("Ambient occlusion{EXPERIMENTAL_MARK}").len() > LABEL_MAX);
        assert_eq!(
            row("fAmbientOcclusionStrength").label(),
            "Ambient occlusion strength"
        );
        assert_eq!(row("bSunShadows").label(), "Sun shadows (experimental)");
        for windows in [true, false] {
            let notes = List::More.notes_on(windows);
            assert_eq!(notes[0], "The new lighting is still being tried.");
            assert_eq!(notes.len(), if windows { 2 } else { 1 });
            assert!(notes
                .iter()
                .all(|n| !n.contains("Vulkan") && !n.contains("Metal")));
        }
        assert_eq!(List::More.notes_on(true)[1], "Direct3D 9 does not draw it.");
        assert!(row("bCellEntryWait")
            .about()
            .is_some_and(|t| t.contains("no longer pauses for the areas")));
        assert_eq!(Row::MenuFrameLimit.about(), None);
        for &(key, label, text) in PLAIN {
            for word in label.split_whitespace().chain(text.split_whitespace()) {
                assert!(!is_jargon(word), "{key}: {word}");
            }
            assert!(text.chars().count() <= ABOUT_MAX, "{key}: {}", text.len());
            assert!(text.ends_with('.'), "{key}");
            assert!(!text.contains(" = ") && !text.contains("Vulkan"), "{key}");
        }
        for list in [List::More, List::Fixes] {
            let rows = list.rows_on(true);
            let labels: Vec<&str> = rows.iter().map(|r| r.label()).collect();
            for (i, l) in labels.iter().enumerate() {
                assert!(!l.is_empty() && l.chars().count() <= LABEL_MAX, "{l:?}");
                assert!(!labels[..i].contains(l), "{l:?} twice in {list:?}");
                assert!(!ROWS.iter().any(|r| r.label() == *l), "{l:?}");
            }
            for r in rows {
                let Row::Key(k) = r else { unreachable!() };
                assert_eq!(
                    r.label().ends_with(EXPERIMENTAL_MARK),
                    is_experimental(k),
                    "{}",
                    k.key
                );
                // The text a row without its own would get is plain too.
                let fallback = plain_of(k.note);
                assert!(
                    !fallback.is_empty() && fallback.chars().count() <= ABOUT_MAX,
                    "{}",
                    k.key
                );
                assert!(
                    fallback.split_whitespace().all(|w| !is_jargon(w)),
                    "{}: {fallback}",
                    k.key
                );
            }
        }
    }

    #[test]
    fn labels_use_key_identity_and_count_the_mark_and_final_period() {
        static COPY: Key = Key {
            section:"mojave-ci Fixes", key:"bHalfLoadedMove", variable:"NV_HALF_LOADED_MOVE", default:"1",
            note:"Half-loaded actor's level change: an actor moved to another AI level while its saved data loads (running fast across cells) no longer crashes the game.",
        };
        let canonical = row("bHalfLoadedMove");
        assert_eq!(canonical, Row::Key(&COPY));
        assert_eq!(Row::Key(&COPY).label(), "bHalfLoadedMove");
        assert_eq!(canonical.label(), "Fast running crash fix");
        assert_eq!(canonical.about(), Row::Key(&COPY).about());
        let label = |note| {
            labels_of(&[Key {
                section: "mojave-ci Fixes",
                key: "bShort",
                variable: "NV_TEST",
                default: "0",
                note,
            }])
        };
        assert_eq!(
            label("Abcdefghijklmnop: note"),
            ["Abcdefghijklmnop (experimental)"]
        );
        assert_eq!(label("Abcdefghijklmnopq: note"), ["Short (experimental)"]);
        assert_eq!(plain_of(&"a".repeat(159)), format!("A{}.", "a".repeat(158)));
        assert_eq!(plain_of(&"a".repeat(160)), "");
    }
}
