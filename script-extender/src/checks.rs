//! What a start in script extender mode needs, looked up before the game starts: each thing
//! missing is one line that says what to do.

use crate::bridge::{is_pe32, listing::Lister};
use std::path::{Path, PathBuf};

/// The hash of `.text` in GOG's FalloutNV.exe 1.4.0.525 (`GOG_TEXT_HASH` in
/// `crates/engine-core/src/exe_hashes.rs`). Steam's copy holds the same code encrypted.
const GOG_TEXT_HASH: u64 = 0xca78_cfed_09a4_90f7;

/// Names another folder with the 32-bit C runtime.
const RUNTIME_VARIABLE: &str = "MOJAVE_CI_SE_RUNTIME";
/// Where the systems' Wine packages put Wine's 32-bit DLLs.
const RUNTIME_FOLDERS: [&str; 7] = [
    "/usr/lib/wine/i386-windows",
    "/usr/lib32/wine/i386-windows",
    "/usr/lib/i386-linux-gnu/wine/i386-windows",
    "/usr/lib64/wine/i386-windows",
    "/opt/wine-stable/lib/wine/i386-windows",
    "/opt/wine-staging/lib/wine/i386-windows",
    "/opt/wine-devel/lib/wine/i386-windows",
];
/// What xNVSE and most plugins are linked with.
const RUNTIME_FILES: [&str; 3] = ["ucrtbase.dll", "vcruntime140.dll", "msvcp140.dll"];

/// Everything a start needs.
pub struct Found {
    /// FalloutNV.exe's bytes.
    pub exe: Vec<u8>,
    pub nvse: PathBuf,
    pub runtime: PathBuf,
    pub lister: Lister,
}

impl Found {
    /// Looks for all of it for the game whose Data folder is `data`.
    pub fn look(data: &Path) -> Result<Found, String> {
        refuse_more_threads(|name| std::env::var(name).ok())?;
        let exe_file = host::game_exe(data);
        let exe = std::fs::read(&exe_file).map_err(|w| format!("{}: {w}", exe_file.display()))?;
        if !is_gog(&exe) {
            return Err(format!(
                "the experimental script extender mode needs the GOG version's FalloutNV.exe \
                 (1.4.0.525, English); this one is another version, or Steam's, whose code is \
                 encrypted: {}",
                exe_file.display()
            ));
        }
        let game = exe_file.parent().unwrap_or(data);
        let nvse = file_in(game, "nvse_1_4.dll").ok_or_else(|| {
            format!(
                "the experimental script extender mode needs xNVSE: nvse_1_4.dll is not in the \
                 game's folder. Put the files of xNVSE's download there: {}",
                game.display()
            )
        })?;
        let runtime = runtime(std::env::var_os(RUNTIME_VARIABLE).map(PathBuf::from))?;
        let own = own_folder()?;
        let lister = Lister::find(&own, &[game, &own])?;
        Ok(Found {
            exe,
            nvse,
            runtime,
            lister,
        })
    }

    /// For `--check`.
    pub fn describe(&self) -> [String; 3] {
        [
            format!("script extender: {}", self.nvse.display()),
            format!("script extender: C runtime in {}", self.runtime.display()),
            format!("script extender: {}", self.lister.objdump.display()),
        ]
    }
}

/// Mods change the game's functions for the threads the game has. What would call them on others
/// is refused, not ignored. So is a request for real threads this mode does not know: it would run
/// one at a time and not say so.
fn refuse_more_threads(env: impl Fn(&str) -> Option<String>) -> Result<(), String> {
    if let Some(v) = env("NV_THREADS").filter(|v| v.to_lowercase().contains("real") && v != "real")
    {
        return Err(format!(
            "the experimental script extender mode knows NV_THREADS=real only, not NV_THREADS={v}"
        ));
    }
    for name in ["NV_PAR_RENDER", "NV_PAR_TASKS", "NV_PAR_BONES"] {
        if env(name).is_some_and(|v| !matches!(v.trim(), "" | "0" | "off")) {
            return Err(format!(
                "the experimental script extender mode runs the game on its own threads only: start it without {name}"
            ));
        }
    }
    Ok(())
}

fn is_gog(exe: &[u8]) -> bool {
    engine_core::exe::sections(exe).is_ok_and(|sections| {
        sections
            .iter()
            .any(|s| s.name == ".text" && engine_core::exe::fnv1a64(&s.raw) == GOG_TEXT_HASH)
    })
}

/// The file of this name in `folder`, in any case.
fn file_in(folder: &Path, name: &str) -> Option<PathBuf> {
    let exact = folder.join(name);
    if exact.is_file() {
        return Some(exact);
    }
    std::fs::read_dir(folder)
        .ok()?
        .flatten()
        .find(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .eq_ignore_ascii_case(name)
        })
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
}

/// The folder with the 32-bit C runtime: `named`, else the first of [`RUNTIME_FOLDERS`] that has
/// it.
fn runtime(named: Option<PathBuf>) -> Result<PathBuf, String> {
    let missing = |folder: &Path| {
        RUNTIME_FILES
            .into_iter()
            .find(|name| !std::fs::read(folder.join(name)).is_ok_and(|bytes| is_pe32(&bytes)))
    };
    if let Some(folder) = named.filter(|folder| !folder.as_os_str().is_empty()) {
        return match missing(&folder) {
            None => Ok(folder),
            Some(name) => Err(format!(
                "{RUNTIME_VARIABLE} names {}, which has no 32-bit {name}",
                folder.display()
            )),
        };
    }
    RUNTIME_FOLDERS
        .iter()
        .map(PathBuf::from)
        .find(|folder| missing(folder).is_none())
        .ok_or_else(|| {
            format!(
                "the experimental script extender mode needs Wine's 32-bit Windows files \
                 (ucrtbase.dll, vcruntime140.dll, msvcp140.dll): install Wine with its 32-bit \
                 part, or name the folder that has them in {RUNTIME_VARIABLE}"
            )
        })
}

/// This mode's own folder: `machine/script-extender` in MCI's own folder (play.sh names that one's
/// `machine/wgpu-cache`). Made if missing; a link in its place is refused.
fn own_folder() -> Result<PathBuf, String> {
    let machine = match std::env::var_os("NV_WGPU_CACHE").map(PathBuf::from) {
        Some(cache) if cache.is_absolute() && cache.ends_with("machine/wgpu-cache") => {
            cache.parent().map(Path::to_path_buf)
        }
        _ => game_folders::Home::from_process()
            .map(|home| game_folders::own_folder(&home).join("machine")),
    };
    let folder = machine
        .ok_or("HOME is not set to a full path, so MCI's own folder is unknown")?
        .join("script-extender");
    let failed = |why: String| format!("MCI's folder {}: {why}", folder.display());
    std::fs::create_dir_all(&folder).map_err(|w| failed(w.to_string()))?;
    let real = std::fs::symlink_metadata(&folder).map_err(|w| failed(w.to_string()))?;
    if !real.is_dir() {
        return Err(failed("is a link, not a folder; remove it".to_owned()));
    }
    Ok(folder)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threads_the_game_does_not_have_are_refused() {
        let with = |name: &'static str, value: &'static str| {
            refuse_more_threads(move |n| (n == name).then(|| value.to_owned()))
        };
        assert!(with("NV_PAR_RENDER", "1").is_err());
        assert!(with("NV_PAR_BONES", "on").is_err());
        assert!(with("NV_PAR_BONES", "check").is_err());
        assert!(with("NV_THREADS", "real").is_ok());
        assert!(with("NV_THREADS", "stepped").is_ok());
        assert!(with("NV_THREADS", "real,notimeout").is_err());
        assert!(with("NV_THREADS", " real").is_err());
        assert!(with("NV_THREADS", "REAL").is_err());
        assert!(with("NV_PAR_TASKS", "0").is_ok());
        assert!(with("NV_PAR_RENDER", "off").is_ok());
        assert!(refuse_more_threads(|_| None).is_ok());
    }

    #[test]
    fn another_program_is_not_gogs() {
        assert!(!is_gog(b"not a program"));
        assert!(!is_pe32(b"MZ"));
        assert!(!is_pe32(&[0xff; 0x40]));
    }

    #[test]
    fn a_named_runtime_folder_without_the_files_is_refused() {
        let error = runtime(Some(PathBuf::from("/nonexistent"))).unwrap_err();
        assert!(error.contains(RUNTIME_VARIABLE) && error.contains("ucrtbase.dll"));
    }
}
