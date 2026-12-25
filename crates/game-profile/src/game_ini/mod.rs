//! nv-rs's own sections in a profile's `Fallout.ini` (host `game_ini.rs`; measure/ini/DESIGN.md).
//!
//! Play.exe puts the four `[nv-rs ...]` sections (`distribution/nv-rs-sections.ini`) into each
//! profile's `Fallout.ini` ([`with_sections`]): the whole block once, and in a file that has only
//! some of them the sections and keys it lacks. It moves a `settings.ini` into the files
//! ([`apply_choices`]); after that the launcher's Settings screen edits the files in place. In a test run, which
//! never reads the file, it passes the file's choices to the game as variables ([`switches`]).
//! The text is handled one character per byte, so every byte outside the lines written comes back
//! as it was, line ends included.
use crate::settings::{ini_value, Settings};

/// The four sections, with a note above each key and the fix lines commented out.
pub const SECTIONS: &str = include_str!("../../../../distribution/nv-rs-sections.ini");

/// The host's table of our keys: section, key, the variable it replaces, default, note.
const TABLE: &str = include_str!("../../../../crates/host/data/game_ini.tsv");

/// Our sections' names: a file with any of them already has keys of ours.
const SECTION_NAMES: [&str; 4] = [
    "nv-rs General",
    "nv-rs Display",
    "nv-rs Threads",
    "nv-rs Fixes",
];

/// The section of the fix rows: each key turns one fix on or off, and each row's variable makes
/// the game's run a test.
const FIXES_SECTION: &str = "nv-rs Fixes";

/// A UTF-8 byte order mark, one character per byte as the text is held.
const MARK: &str = "\u{ef}\u{bb}\u{bf}";

/// The variables that make the game's run a test (host `fixes.rs`, `TEST_VARIABLES`; a host test
/// keeps the two lists alike). Each fix's own variable does too (the table's fix rows).
pub const TEST_SWITCHES: &[&str] = &[
    "NV_TRACE_LIST",
    "NV_MOVE_KEYS",
    "NV_MOVE_MOUSE",
    "NV_MOVE_REAL_INPUT",
    "NV_MOVE_TRACE",
    "NV_MOVE_PROBE",
    "NV_MOVE_TSV",
    "NV_MOVE_WATCH",
    "NV_MOVE_CALL_PROFILE",
    "NV_MOVE_CALL_BUDGET",
    "NV_MOVE_BUDGET_FROM",
    "NV_SOUND_RECORD",
    "NV_REPEATABLE",
    "NV_SHOT",
    "NV_FRAME_LOG",
    "NV_LOCK_STATS",
    "NV_STAGE_TIME",
    "NV_REAL_DUMP",
    "NV_PHYS_BLEND_LOG",
    "NV_BENCH_CALLS",
    "NV_BENCH_CALL_COUNTS",
    "NV_PROFILE",
    "NV_WATCH",
    "NV_WORD_CHECK",
    "NV_SKIN_CHECK",
    "NV_QUEUE_CHECK",
    "NV_FACE_CHECK",
    "NV_SPEECH_CHECK",
    "NV_LIGHT_CHECK",
    "NV_HKMEM_CHECK",
    "NV_HEAD_CHECK",
    "NV_BLOCK_CHECK",
    "NV_CENSUS",
    "NV_TOUCH",
    "NV_PROFILE_THREAD_CALLS",
    "NV_AUDIO_CHECK",
    "NV_PASS_CHECK",
    "NV_TOPIC_INDEX_CHECK",
    "NV_NVSE_EVENT_LOG",
    "NV_NATIVE_DRAW_CHECK",
    "NV_NATIVE_DRAW_STATS",
    "NV_DRAW_THREAD_CHECK",
];

/// `(section, key, variable, default)` for each of our keys, in the table's order.
fn rows() -> impl Iterator<Item = (&'static str, &'static str, &'static str, &'static str)> {
    TABLE
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .filter_map(|l| {
            let mut f = l.split('\t');
            Some((f.next()?, f.next()?, f.next()?, f.next()?))
        })
}

/// Whether the game starts in its borderless window with this `Fallout.ini`, as the host decides
/// it in a play run (`fixes.rs`, `Choice::borderless`): `[nv-rs Display] bBorderless` 1 or 0,
/// and for a missing, empty or unusable value the default. That default is the host's table's
/// (`fixes::PLAY_BORDERLESS` is held to it): Play.exe has none of its own.
pub fn borderless(fallout_ini: &str) -> bool {
    match ini_value(fallout_ini, "nv-rs Display", "bBorderless") {
        Some("1") => true,
        Some("0") => false,
        _ => rows().any(|(_, key, _, default)| key == "bBorderless" && default == "1"),
    }
}

/// The section a line opens, if it is a `[...]` line.
fn section_of(line: &str) -> Option<&str> {
    let rest = line.trim().strip_prefix('[')?;
    Some(rest.split(']').next().unwrap_or(rest).trim())
}

/// The lines of `text`, each with its end, as the game's reader ends them
/// ([`crate::settings::ini_value`], measured): at LF, or at a CR not followed by LF (a lone CR).
fn file_lines(text: &str) -> impl Iterator<Item = &str> {
    let bytes = text.as_bytes();
    let mut lines = Vec::new();
    let mut start = 0;
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'\n' || (b == b'\r' && bytes.get(i + 1) != Some(&b'\n')) {
            lines.push(&text[start..=i]);
            start = i + 1;
        }
    }
    if start < text.len() {
        lines.push(&text[start..]);
    }
    lines.into_iter()
}

/// Whether `text` ends with a line end ([`file_lines`]: LF, or a lone CR).
fn ends_line(text: &str) -> bool {
    text.ends_with('\n') || text.ends_with('\r')
}

/// The line end a text uses: `\r\n` unless it has only bare `\n` ends.
fn line_end(text: &str) -> &'static str {
    if !text.contains("\r\n") && text.contains('\n') {
        "\n"
    } else {
        "\r\n"
    }
}

/// Whether `name` is one of our sections' names.
fn is_ours(name: &str) -> bool {
    SECTION_NAMES
        .iter()
        .any(|ours| ours.eq_ignore_ascii_case(name))
}

/// Whether `text` already has one of our sections.
pub fn has_sections(text: &str) -> bool {
    file_lines(text).filter_map(section_of).any(is_ours)
}

/// Whether the text is UTF-16: it starts with that mark, in either byte order.
pub fn is_utf16(text: &str) -> bool {
    text.starts_with("\u{ff}\u{fe}") || text.starts_with("\u{fe}\u{ff}")
}

/// One section of the block: its name and the lines under its heading (notes and keys).
struct BlockSection {
    name: &'static str,
    lines: Vec<&'static str>,
}

/// The block's sections, in order. The two note lines above the first heading belong to none.
fn block() -> Vec<BlockSection> {
    let mut sections: Vec<BlockSection> = Vec::new();
    for line in SECTIONS.lines() {
        if let Some(name) = section_of(line) {
            sections.push(BlockSection {
                name,
                lines: Vec::new(),
            });
        } else if let Some(section) = sections.last_mut().filter(|_| !line.trim().is_empty()) {
            section.lines.push(line);
        }
    }
    sections
}

/// The key a line of the block holds: `key=value`, or `;key=value` for a fix line. A note line
/// (`; ...`) holds none.
fn block_key(line: &str) -> Option<&str> {
    if line.starts_with("; ") {
        return None;
    }
    line.trim_start_matches(';')
        .split_once('=')
        .map(|(key, _)| key)
}

/// Whether `text` has `key` in a section named `section`, set or commented out (`;key=`): names
/// compared without case, only the first section of that name looked in, as the game (and
/// Windows) finds a key: one in a later section of the name is not read, so it counts as missing
/// and is added to the first.
fn has_key(text: &str, section: &str, key: &str) -> bool {
    let mut inside = false;
    for line in file_lines(text) {
        if let Some(name) = section_of(line) {
            if inside {
                return false;
            }
            inside = name.eq_ignore_ascii_case(section);
            continue;
        }
        let found = inside
            && line.split_once('=').is_some_and(|(name, _)| {
                let name = name.trim();
                name.strip_prefix(';')
                    .map_or(name, str::trim)
                    .eq_ignore_ascii_case(key)
            });
        if found {
            return true;
        }
    }
    false
}

/// A `Fallout.ini` with all of our sections and keys in it ([`with_sections`]).
#[derive(Debug, PartialEq)]
pub struct Seeded {
    pub text: String,
    /// The file had none of our sections: the whole block went in.
    pub fresh: bool,
    /// Our keys added just now, by name: all of them when `fresh`.
    pub added: Vec<&'static str>,
}

/// `text` with our sections in it, in the file's own line ends, every byte already there as it
/// was. `None` for a UTF-16 file, which is left alone (an ASCII block in it helps nobody).
///
/// A file with none of our sections gets the whole block: at the top with an empty line after
/// it, or at the end when the file starts with a UTF-8 byte order mark. The game (and Windows'
/// `GetPrivateProfileStringA`, measured 2026-11-09) does not take a heading glued to that mark
/// for a heading, so the keys under the player's first heading are not read; a block after the
/// mark would free that heading and make them count. At the end, every key of the player's reads
/// as it did.
///
/// A file that has some of our sections gets what it lacks ([`complete`]); one that has
/// everything comes back unchanged.
pub fn with_sections(text: &str) -> Option<Seeded> {
    if is_utf16(text) {
        return None;
    }
    let eol = line_end(text);
    if has_sections(text) {
        let (text, added) = complete(text, eol);
        return Some(Seeded {
            text,
            fresh: false,
            added,
        });
    }
    let mut ours = String::with_capacity(SECTIONS.len() + 64);
    for line in SECTIONS.lines() {
        ours.push_str(line);
        ours.push_str(eol);
    }
    let text = if text.starts_with(MARK) {
        let mut out = String::with_capacity(text.len() + ours.len() + 4);
        out.push_str(text);
        if text.len() > MARK.len() {
            if !text.ends_with('\n') {
                out.push_str(eol);
            }
            out.push_str(eol);
        }
        out.push_str(&ours);
        out
    } else if text.is_empty() {
        ours
    } else {
        format!("{ours}{eol}{text}")
    };
    let added = block()
        .iter()
        .flat_map(|section| section.lines.iter().copied().filter_map(block_key))
        .collect();
    Some(Seeded {
        text,
        fresh: true,
        added,
    })
}

/// `text`, which has some of our sections, with the sections and keys of the block it lacks, so
/// no file stays half made. A missing key goes at the end of its section (the first of that
/// name), its note above it, as the block has it; a missing section goes after the last of our
/// sections in the file, an empty line before it. Also the keys added.
fn complete(text: &str, eol: &str) -> (String, Vec<&'static str>) {
    let lines: Vec<&str> = file_lines(text).collect();
    let headings: Vec<(usize, &str)> = lines
        .iter()
        .enumerate()
        .filter_map(|(at, line)| section_of(line).map(|name| (at, name)))
        .collect();
    // The line after the last line of the section whose heading is line `at`: its empty lines
    // before the next heading stay behind what is added.
    let end_of = |at: usize| {
        let next = headings
            .iter()
            .map(|&(line, _)| line)
            .find(|&line| line > at)
            .unwrap_or(lines.len());
        (at + 1..=next)
            .rev()
            .find(|&line| !lines[line - 1].trim().is_empty())
            .unwrap_or(at + 1)
    };
    let mut inserts: Vec<(usize, String)> = Vec::new();
    let mut added = Vec::new();
    let mut missing = Vec::new();
    for section in block() {
        let heading = headings
            .iter()
            .find(|(_, name)| name.eq_ignore_ascii_case(section.name));
        let Some(&(at, _)) = heading else {
            missing.push(section);
            continue;
        };
        let mut new = String::new();
        for (index, line) in section.lines.iter().copied().enumerate() {
            let Some(key) = block_key(line).filter(|key| !has_key(text, section.name, key)) else {
                continue;
            };
            if let Some(note) = index.checked_sub(1).map(|above| section.lines[above]) {
                if block_key(note).is_none() {
                    new.push_str(note);
                    new.push_str(eol);
                }
            }
            new.push_str(line);
            new.push_str(eol);
            added.push(key);
        }
        if !new.is_empty() {
            inserts.push((end_of(at), new));
        }
    }
    let after_ours = headings
        .iter()
        .filter(|(_, name)| is_ours(name))
        .map(|&(at, _)| end_of(at))
        .max()
        .unwrap_or(lines.len());
    for section in missing {
        let mut new = format!("{eol}[{}]{eol}", section.name);
        for &line in &section.lines {
            new.push_str(line);
            new.push_str(eol);
            added.extend(block_key(line));
        }
        inserts.push((after_ours, new));
    }
    if inserts.is_empty() {
        return (text.to_string(), added);
    }
    let mut out = String::with_capacity(text.len() + SECTIONS.len());
    for at in 0..=lines.len() {
        for (_, new) in inserts.iter().filter(|(line, _)| *line == at) {
            // Only the file's last line can lack its end.
            if !out.is_empty() && !ends_line(&out) {
                out.push_str(eol);
            }
            out.push_str(new);
        }
        if let Some(line) = lines.get(at) {
            out.push_str(line);
        }
    }
    (out, added)
}

/// `text` with `key=value` in `section`: the first such key's value replaced where it stands
/// (names compared without case, as the game finds them); else a `;key=` line of that section
/// turned into the key; else the line added under the section's first heading; else the section
/// added at the end. Every other byte stays. Only the first section of the name is looked in:
/// Windows reads and writes that one alone (measured), so a key in a later section of the same
/// name is left as it is and the key goes into the first.
pub fn set_key(text: &str, section: &str, key: &str, value: &str) -> String {
    let mut inside = false;
    let mut under_heading = None;
    let mut commented = None;
    let mut at = 0;
    for line in file_lines(text) {
        let start = at;
        at += line.len();
        let body = line.trim_end_matches(['\r', '\n']);
        if let Some(name) = section_of(body) {
            if inside {
                break;
            }
            inside = name.eq_ignore_ascii_case(section.trim());
            if inside && under_heading.is_none() {
                under_heading = Some(at);
            }
            continue;
        }
        let Some((name, _)) = body.split_once('=').filter(|_| inside) else {
            continue;
        };
        let name = name.trim();
        if name.eq_ignore_ascii_case(key) {
            let equals = start + body.find('=').unwrap_or(0);
            return format!(
                "{}{value}{}",
                &text[..equals + 1],
                &text[start + body.len()..]
            );
        }
        let off = name.strip_prefix(';').map(str::trim);
        if commented.is_none() && off.is_some_and(|n| n.eq_ignore_ascii_case(key)) {
            commented = Some((start, start + body.len()));
        }
    }
    let eol = line_end(text);
    if let Some((from, to)) = commented {
        return format!("{}{key}={value}{}", &text[..from], &text[to..]);
    }
    if let Some(at) = under_heading {
        let gap = if ends_line(&text[..at]) { "" } else { eol };
        return format!("{}{gap}{key}={value}{eol}{}", &text[..at], &text[at..]);
    }
    let gap = if text.is_empty() || ends_line(text) {
        ""
    } else {
        eol
    };
    format!("{text}{gap}[{section}]{eol}{key}={value}{eol}")
}

/// `text` with every `key=` line of the first `section` of that name (the one [`set_key`] writes
/// and the game reads) turned back into the note `;key=value`, as the generated sections write a
/// fix line that follows `sPreset` (`value`: the host table's default): the game then finds no
/// value for the key. Names compared without case; every other byte stays, and the text is as it
/// was when that section has no such line.
pub fn unset_key(text: &str, section: &str, key: &str, value: &str) -> String {
    // 0: before the first section of the name, 1: inside it, 2: past it.
    let mut state = 0;
    let mut out = String::with_capacity(text.len());
    for line in file_lines(text) {
        let body = line.trim_end_matches(['\r', '\n']);
        if let Some(name) = section_of(body) {
            state = match state {
                0 if name.eq_ignore_ascii_case(section.trim()) => 1,
                1 => 2,
                s => s,
            };
            out.push_str(line);
            continue;
        }
        let ours = state == 1
            && body
                .split_once('=')
                .is_some_and(|(name, _)| name.trim().eq_ignore_ascii_case(key));
        if ours {
            out.push_str(&format!(";{key}={value}"));
            out.push_str(&line[body.len()..]);
        } else {
            out.push_str(line);
        }
    }
    out
}

/// A fix row's settings.ini value that hands the key back to `sPreset`: [`apply_choices`] turns
/// the key into the generated note again ([`unset_key`]), so the preset decides it. The launcher
/// writes it when a fix chosen in a profile's own file is chosen back to the preset's value while
/// that profile is not ready (a 0 or 1 there would pin it).
pub const FOLLOWS_PRESET: &str = "preset";

/// `fallout_ini` (with our sections: [`with_sections`]) with the player's choices in our keys.
///
/// `settings` is a `settings.ini` being moved in, when there is one. Each line it has wins over
/// what the file says, the same rule the launcher's Settings screen follows while that file exists; a key no line
/// names keeps the file's value; a fix row's line [`FOLLOWS_PRESET`] makes its key the generated
/// note again. V-sync goes to `[Display] iPresentInterval`, where the original reads it.
///
/// Play.exe has no values of its own: a key nothing chose keeps what the file says, the
/// generated sections' value (the host table's default) for a key added just now. A key the
/// player commented out (`;bBorderless=...`) stays as it is: they meant the default.
///
/// Also the names of settings.ini's lines that are not used any more. `settings` must have
/// passed [`Settings::game_switches`].
pub fn apply_choices(fallout_ini: &str, settings: Option<&Settings>) -> (String, Vec<String>) {
    let none = Settings::default();
    let settings = settings.unwrap_or(&none);
    let line = |name: &str| {
        settings
            .0
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.trim())
            .filter(|v| !v.is_empty())
    };
    let switches = settings.game_switches().unwrap_or_default();
    let switch = |name: &str| {
        switches
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v.clone())
    };
    let flag = |v: &str| match v {
        "1" => Some("1".to_string()),
        "0" => Some("0".to_string()),
        _ => None,
    };
    let mut text = fallout_ini.to_string();
    let mut used: Vec<&str> = Vec::new();
    for (section, key, variable, default) in rows() {
        if section == FIXES_SECTION
            && line(variable).is_some_and(|v| v.eq_ignore_ascii_case(FOLLOWS_PRESET))
        {
            used.push(variable);
            text = unset_key(&text, section, key, default);
            continue;
        }
        let value = match variable {
            "NV_PRESET" => line("Preset").and(switch(variable)),
            "NV_FRAME_LIMIT" => line("FrameLimit").and(switch(variable)),
            "NV_MENU_FRAME_LIMIT" => line("MenuFrameLimit").and(switch(variable)),
            "NV_BORDERLESS" => settings
                .borderless()
                .map(|on| if on { "1" } else { "0" }.to_string()),
            // The Settings screen writes `vulkan` or `d3d9`; any other word chooses nothing here.
            "NV_D3D9" => line("Renderer").and_then(|v| {
                ["vulkan", "d3d9"]
                    .into_iter()
                    .find(|w| w.eq_ignore_ascii_case(v))
                    .map(str::to_string)
            }),
            // The Settings screen writes `stepped` or `real`; any other word chooses nothing here.
            "NV_THREADS" => line(variable).and_then(|v| {
                if v.eq_ignore_ascii_case("stepped") {
                    Some("1".to_string())
                } else if v.eq_ignore_ascii_case("real") {
                    Some("0".to_string())
                } else {
                    None
                }
            }),
            // A number key (`fAmbientOcclusionStrength`): a finite number, as the host reads it
            // (it clamps it); any other word chooses nothing here.
            _ if key.starts_with('f') => line(variable)
                .filter(|v| v.parse::<f32>().is_ok_and(f32::is_finite))
                .map(str::to_string),
            _ => line(variable).and_then(flag),
        };
        if variable != "NV_BORDERLESS" && value.is_some() {
            used.push(variable);
        }
        if let Some(value) = value {
            text = set_key(&text, section, key, &value);
        }
    }
    match line("VSync") {
        Some("On") => text = set_key(&text, "Display", "iPresentInterval", "1"),
        Some("Off") => text = set_key(&text, "Display", "iPresentInterval", "0"),
        _ => {}
    }
    let unused = settings
        .0
        .keys()
        .filter(|k| k.starts_with("NV_") && !used.iter().any(|u| u.eq_ignore_ascii_case(k)))
        .cloned()
        .collect();
    (text, unused)
}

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
            "iFrameLimit" | "iMenuFrameLimit" => Some(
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
mod tests;
