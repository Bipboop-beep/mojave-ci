//! `--find` report formatting and escaping for `play.sh`.

use std::path::Path;

use crate::{
    never_written_from, own_folder, own_folder_notes, own_folder_refusal, scan, Home, System,
};

/// Bytes kept as they are by [`escape`]: ASCII letters and digits, space and `/._-+,:@=~()`.
fn safe(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b" /._-+,:@=~()".contains(&b)
}

/// A field of `--find`'s output: every byte of `bytes` outside the safe set ([`safe`]) written
/// `%XX` (two upper-case hex digits), so no field holds a tab, a line break or anything a shell
/// reads specially, and a name that is not UTF-8 keeps its bytes. `play.sh` decodes it.
pub fn escape(bytes: &[u8]) -> String {
    let mut out = String::new();
    for &b in bytes {
        if safe(b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// A path's own bytes (on Linux and macOS exactly; elsewhere, where this only runs in tests, its
/// text).
pub fn path_bytes(path: &Path) -> Vec<u8> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        path.as_os_str().as_bytes().to_vec()
    }
    #[cfg(not(unix))]
    {
        path.to_string_lossy().into_owned().into_bytes()
    }
}

/// What `nv-viewer --find` prints, one record a line, its fields split by a tab, each path
/// [`escape`]d: `own<TAB>FOLDER` (nv-rs's own folder), `warning<TAB>TEXT` for each thing the
/// player should know (the own folder inside one of their folders, a Steam library list that
/// could not be read), `refused<TAB>TEXT` when nv-rs's own folder may not be written at all
/// ([`own_folder_refusal`]: play.sh stops before its first write and shows TEXT), `game<TAB>STORE<TAB>FOLDER` for each game found, `saves<TAB>FROM<TAB>FOLDER`
/// for each saves folder found, `appdata<TAB>FOLDER` for each local AppData folder a mod manager
/// deployed the game's plugin list into ([`crate::Scan::appdata`]), and `bottle<TAB>FOLDER<TAB>APPDATA`
/// for each CrossOver bottle, with its physical path and its first plugin list's local AppData
/// folder (empty if it has no list). Read by `play.sh`.
pub fn report(home: &Home) -> String {
    let scan = scan(home);
    let never = never_written_from(home, &scan);
    let mut out = format!("own\t{}\n", escape(&path_bytes(&own_folder(home))));
    if let Some(why) = own_folder_refusal(home, &never) {
        out.push_str(&format!("refused\t{}\n", escape(why.as_bytes())));
    }
    for warning in own_folder_notes(home, &never)
        .into_iter()
        .chain(scan.problems.iter().cloned())
    {
        out.push_str(&format!("warning\t{}\n", escape(warning.as_bytes())));
    }
    for found in &scan.games {
        out.push_str(&format!(
            "game\t{}\t{}\n",
            found.store,
            escape(&path_bytes(&found.folder))
        ));
    }
    for saves in &scan.saves {
        out.push_str(&format!(
            "saves\t{}\t{}\n",
            escape(saves.from.as_bytes()),
            escape(&path_bytes(&saves.folder))
        ));
    }
    for local in &scan.appdata {
        out.push_str(&format!("appdata\t{}\n", escape(&path_bytes(local))));
    }
    if home.system == System::MacOs {
        for prefix in &scan.prefixes {
            let Ok(bottle) = prefix.canonicalize() else {
                continue;
            };
            let local = scan
                .appdata
                .iter()
                .find(|local| local.starts_with(prefix))
                .map_or_else(String::new, |local| escape(&path_bytes(local)));
            out.push_str(&format!(
                "bottle\t{}\t{local}\n",
                escape(&path_bytes(&bottle))
            ));
        }
    }
    out
}
