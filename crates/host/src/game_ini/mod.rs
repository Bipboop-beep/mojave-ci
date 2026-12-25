//! nv-rs's own player options in the run's `Fallout.ini`: the four `[nv-rs ...]` sections
//! (the maintainer approved the design of measure/ini/DESIGN.md, 2026-11-09).
//!
//! The file is the one the game itself reads: `My Games\FalloutNV\Fallout.ini` in the Documents
//! folder of the run's adapter table ([`path`]). The original keys keep the original's meaning;
//! nothing here reads them. Our keys are looked up by name the way the game's
//! `GetPrivateProfileStringA` finds a key (`engine_platform::ini`): names compared without case,
//! spaces around names and values trimmed, one pair of quotes taken off, the first match wins. A
//! `;` line is a note (its key would start with `;`), and any key we don't ask for is never looked
//! at, as in the original. A value we can't use falls back to the default and is named in one log
//! line ([`Keys::bad`]); it never stops the start.
//!
//! Precedence, lowest to highest (`crate::fixes::Choice::read`): the built-in default, the
//! preset, these keys, then the `NV_*` environment variables. Only a launcher's play run that is
//! no test reads them (`crate::fixes::is_play_run`); every scripted, gated or measured run never
//! does.

use crate::fixes::{Preset, Renderer, FIXES};
use std::path::{Path, PathBuf};

/// The table of our keys: section, key, environment variable, the generated file's value (the
/// built-in default of a play run), and the comment line above it
/// (`scripts/game-ini-sections.sh` writes the file from it).
pub const TABLE: &str = include_str!("../../data/game_ini.tsv");

/// The section of the fix rows: each key turns one row of `crate::fixes::FIXES` on or off.
pub const FIXES_SECTION: &str = "nv-rs Fixes";

/// One row of [`TABLE`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub section: &'static str,
    pub key: &'static str,
    /// The environment variable that wins over the key (tests and scripts).
    pub switch: &'static str,
    /// The value the generated file writes (for a fix row: the line it writes commented out).
    pub default: &'static str,
    /// The one `;` line written above the key.
    pub comment: &'static str,
}

/// The keys this build reads: the rows of [`TABLE`], in order, then those of the plugins it has
/// ([`crate::extenders::INI_TABLES`]; none in the game as it is released).
pub fn rows() -> Vec<Row> {
    let mut rows = rows_of(TABLE);
    for table in crate::extenders::INI_TABLES {
        rows.extend(rows_of(table));
    }
    rows
}

/// The rows of a table, in order. `#` lines and empty lines are not rows.
pub fn rows_of(table: &'static str) -> Vec<Row> {
    table
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|line| {
            let f: Vec<&'static str> = line.split('\t').collect();
            assert_eq!(f.len(), 5, "game_ini.tsv: {line}");
            Row {
                section: f[0],
                key: f[1],
                switch: f[2],
                default: f[3],
                comment: f[4],
            }
        })
        .collect()
}

/// The value of `key` in `section` of the INI `text`, as the game's `GetPrivateProfileStringA`
/// finds it: the one reader of those rules, `engine_core::mod_files::ini_value` (measured on
/// scratch files: only the first section of a name, measure/ini/repeated-sections.md; names
/// compared without case; spaces around names and values trimmed; one pair of the same quotes,
/// double or single, taken off, `ini3-2026-11-16.txt`; a line ends at LF or a lone CR,
/// `ini4-2026-11-16.txt`). A `;` line never matches.
pub fn value(text: &str, section: &str, key: &str) -> Option<String> {
    engine_core::mod_files::ini_value(text.as_bytes(), section.as_bytes(), key.as_bytes())
        .map(|v| String::from_utf8_lossy(&v).into_owned())
}

/// What the `[nv-rs ...]` sections set: `None` where a key is missing, empty or not usable.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Keys {
    pub preset: Option<Preset>,
    pub borderless: Option<bool>,
    pub renderer: Option<Renderer>,
    pub frame_limit: Option<u32>,
    pub menu_frame_limit: Option<u32>,
    /// `bShowFrameRate`: the frame-rate counter shown from the start (`d3d9_wgpu::frame_rate`).
    pub show_frame_rate: Option<bool>,
    /// `bAmbientOcclusion`: the new lighting (`d3d9_wgpu::scene_light`).
    pub ambient_occlusion: Option<bool>,
    /// `fAmbientOcclusionStrength`: how strong its shade is (a number; clamped where it is used).
    pub ambient_occlusion_strength: Option<f32>,
    /// `bSunShadows`: the sun shadows (`d3d9_wgpu::sun_shadow`).
    pub sun_shadows: Option<bool>,
    /// `bSunLightFromSky`: with the sun shadows, the sun light from the sky's discs.
    pub sun_light_from_sky: Option<bool>,
    /// `bSunShadowsCharacters`: with the sun shadows, characters cast (one shadow each).
    pub sun_shadow_characters: Option<bool>,
    /// `sDrawItems`: the world's still lit objects drawn from kept records (`engine_core::draw_items`).
    pub draw_items: Option<engine_core::draw_items::Mode>,
    pub stepped_threads: Option<bool>,
    pub render_thread: Option<bool>,
    /// `bNotBackground`: Windows told the game is not background work (`qos`).
    pub not_background: Option<bool>,
    /// The fix rows the file turns on or off, by `crate::fixes::Fix::env`.
    pub fixes: Vec<(&'static str, bool)>,
    /// The lines whose value can't be used (`key=value`): the default stands for each.
    pub bad: Vec<String>,
}

impl Keys {
    /// Our keys in `text` (a whole `Fallout.ini`).
    pub fn read(text: &str) -> Keys {
        let mut keys = Keys::default();
        for row in rows() {
            let Some(raw) = value(text, row.section, row.key) else {
                continue;
            };
            let raw = raw.as_str();
            // An empty value is the default, as the launcher reads an empty settings.ini line.
            if raw.is_empty() {
                continue;
            }
            let used = match row.key {
                "sPreset" => {
                    keys.preset = Preset::parse(raw);
                    keys.preset.is_some()
                }
                "bBorderless" => {
                    keys.borderless = flag(raw);
                    keys.borderless.is_some()
                }
                "sRenderer" => {
                    keys.renderer = Renderer::parse(raw);
                    keys.renderer.is_some()
                }
                "iFrameLimit" => {
                    keys.frame_limit = raw.parse().ok();
                    keys.frame_limit.is_some()
                }
                "iMenuFrameLimit" => {
                    keys.menu_frame_limit = raw.parse().ok();
                    keys.menu_frame_limit.is_some()
                }
                "sDrawItems" => {
                    keys.draw_items = items(raw);
                    keys.draw_items.is_some()
                }
                "bShowFrameRate" => {
                    keys.show_frame_rate = flag(raw);
                    keys.show_frame_rate.is_some()
                }
                "bAmbientOcclusion" => {
                    keys.ambient_occlusion = flag(raw);
                    keys.ambient_occlusion.is_some()
                }
                "fAmbientOcclusionStrength" => {
                    keys.ambient_occlusion_strength =
                        raw.parse::<f32>().ok().filter(|v| v.is_finite());
                    keys.ambient_occlusion_strength.is_some()
                }
                "bSunShadows" => {
                    keys.sun_shadows = flag(raw);
                    keys.sun_shadows.is_some()
                }
                "bSunLightFromSky" => {
                    keys.sun_light_from_sky = flag(raw);
                    keys.sun_light_from_sky.is_some()
                }
                "bSunShadowsCharacters" => {
                    keys.sun_shadow_characters = flag(raw);
                    keys.sun_shadow_characters.is_some()
                }
                "bSteppedThreads" => {
                    keys.stepped_threads = flag(raw);
                    keys.stepped_threads.is_some()
                }
                "bRenderThread" => {
                    keys.render_thread = flag(raw);
                    keys.render_thread.is_some()
                }
                "bNotBackground" => {
                    keys.not_background = flag(raw);
                    keys.not_background.is_some()
                }
                _ => {
                    // A fix row's key, or a part of the crash and leak fixes' own.
                    let fix = FIXES
                        .iter()
                        .map(|f| f.env)
                        .chain(crate::crash_fixes::PARTS.iter().map(|p| p.env))
                        .find(|env| *env == row.switch);
                    match (fix, flag(raw)) {
                        (Some(env), Some(on)) => {
                            keys.fixes.push((env, on));
                            true
                        }
                        _ => false,
                    }
                }
            };
            if !used {
                keys.bad.push(format!("{}={raw}", row.key));
            }
        }
        keys
    }

    /// The one log line for values that can't be used, if any.
    pub fn bad_line(&self) -> Option<String> {
        (!self.bad.is_empty()).then(|| {
            format!(
                "Fallout.ini's nv-rs settings: not used, the default instead: {}",
                self.bad.join(", ")
            )
        })
    }
}

/// `sDrawItems`'s words: `0`, `1` and `check` (anything else can't be used).
fn items(raw: &str) -> Option<engine_core::draw_items::Mode> {
    matches!(raw, "0" | "1" | "check").then(|| engine_core::draw_items::parse(Some(raw)))
}

/// `1` or `0`.
fn flag(raw: &str) -> Option<bool> {
    match raw {
        "1" => Some(true),
        "0" => Some(false),
        _ => None,
    }
}

/// The run's `Fallout.ini`: `My Games\FalloutNV\Fallout.ini` in the Documents folder the run's
/// adapter table gives the game (`crate::adapter_table_text`), where the game reads it.
/// A folder whose bytes can't be read is named once in the log ([`path_from_table`]).
pub fn path() -> Option<PathBuf> {
    // Linux and macOS: the Documents folder is nv-rs's own (`engine_platform::machine_table::
    // game_folders`), found without making the machine table, which this settings' reading
    // (before the run's renderer choice) must not fix. A test's table (`NV_D3D9_ADAPTER`) names
    // its own.
    #[cfg(not(windows))]
    if std::env::var_os("NV_D3D9_ADAPTER").is_none() {
        let own = crate::own_folder()
            .map_err(|why| eprintln!("Fallout.ini's nv-rs settings not read: {why}"))
            .ok()?;
        let [documents, _, _] = engine_platform::machine_table::game_folders(&own);
        return Some(
            documents
                .join("My Games")
                .join("FalloutNV")
                .join("Fallout.ini"),
        );
    }
    let table = crate::adapter_table_text()?;
    path_from_table(&table).unwrap_or_else(|why| {
        eprintln!("{why}");
        None
    })
}

/// `CSIDL_PERSONAL` (5), the Documents folder, the game's `SHGetFolderPathA` asks for.
const DOCUMENTS: u32 = 5;

/// [`path`] from the adapter table's text: its last `SHGetFolderPathA` line for the Documents
/// folder (`engine_platform::d3d9`'s reader keeps the last). The folder's bytes are read as the
/// game's file layer turns its paths back to Windows, as UTF-8 (`engine_platform` files.rs; the
/// launcher writes plain, 8.3 or UTF-8 names for that reason). Bytes that aren't UTF-8 are a
/// folder the game can't open either: an error naming it, for the log.
pub fn path_from_table(table: &str) -> Result<Option<PathBuf>, String> {
    let Some(path) = documents_bytes(table) else {
        return Ok(None);
    };
    let documents = String::from_utf8(path).map_err(|e| {
        format!(
            "Fallout.ini's nv-rs settings not read: the adapter table's Documents folder is not \
             UTF-8 text, as the game's file layer reads its paths ({})",
            String::from_utf8_lossy(e.as_bytes())
        )
    })?;
    // Linux and macOS: the table names the folder as the game sees it, on drive Z:
    // (`engine_platform::machine_table`); this system's name of it. (#633's
    // `engine_platform::files::host_path` takes this place when it is merged.)
    #[cfg(not(windows))]
    let documents = match documents.strip_prefix("Z:") {
        Some(rest) => rest.replace('\\', "/"),
        None => documents,
    };
    Ok(Some(
        Path::new(&documents)
            .join("My Games")
            .join("FalloutNV")
            .join("Fallout.ini"),
    ))
}

/// The Documents folder's bytes from the adapter table, up to the first zero.
fn documents_bytes(table: &str) -> Option<Vec<u8>> {
    let folder = table
        .lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            if f.len() < 4 || f[0] != "SHGetFolderPathA" {
                return None;
            }
            let csidl = f[1].split([' ', ',']).find(|w| !w.is_empty())?;
            (u32::from_str_radix(csidl, 16).ok()? == DOCUMENTS).then_some(f[3].trim())
        })
        .next_back()?;
    let bytes: Vec<u8> = (0..folder.len() / 2)
        .map(|i| u8::from_str_radix(folder.get(2 * i..2 * i + 2)?, 16).ok())
        .collect::<Option<_>>()?;
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    (end != 0).then(|| bytes[..end].to_vec())
}

#[cfg(test)]
mod tests;
