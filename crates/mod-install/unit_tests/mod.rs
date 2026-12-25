//! Tests on folders the tests make in a scratch folder, removed afterwards.

use crate::installs::*;
use crate::overlay::*;
use crate::RECORD;
use std::path::{Path, PathBuf};

mod guard;
mod installs;
mod limits;
mod links;
mod overlay;
mod plugins;
mod state;

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("nv-mod-install-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn write(path: &Path, bytes: &[u8]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, bytes).unwrap();
}

fn plugin(names: &[&str]) -> Vec<u8> {
    let mut fields = Vec::new();
    fields.extend_from_slice(b"HEDR\x0c\0");
    fields.extend_from_slice(&[0; 12]);
    for name in names {
        fields.extend_from_slice(b"MAST");
        fields.extend_from_slice(&(name.len() as u16 + 1).to_le_bytes());
        fields.extend_from_slice(name.as_bytes());
        fields.push(0);
        fields.extend_from_slice(b"DATA\x08\0");
        fields.extend_from_slice(&[0; 8]);
    }
    let mut file = b"TES4".to_vec();
    file.extend_from_slice(&(fields.len() as u32).to_le_bytes());
    file.extend_from_slice(&[0; 16]);
    file.extend_from_slice(&fields);
    file
}

/// A made-up game folder: the exe, the master and one texture.
fn game(dir: &Path) -> PathBuf {
    let game = dir.join("game");
    write(&game.join("FalloutNV.exe"), b"exe");
    write(&game.join("Data").join("FalloutNV.esm"), b"esm");
    write(&game.join("Data").join("Textures").join("a.dds"), b"game's");
    game
}

// ------------------------------------------------------------------------------------------------
// Review of #725

/// A folder link to `to` at `link`: a symbolic link on Linux and macOS, a junction on Windows
/// (made without rights a player lacks).
fn folder_link(to: &Path, link: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(to, link).unwrap();
    #[cfg(windows)]
    {
        let made = std::process::Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .arg(link)
            .arg(to)
            .output()
            .unwrap();
        assert!(made.status.success(), "{made:?}");
    }
}
