//! Stage a batch of profile files and replace them in order, cleaning up unused parts.

use super::naming;
use std::path::{Path, PathBuf};

/// `bytes` written whole beside `path` (`NAME.part`), not yet in its place.
fn write_part(path: &Path, bytes: &[u8]) -> std::io::Result<PathBuf> {
    let mut part = path.as_os_str().to_owned();
    part.push(".part");
    let part = PathBuf::from(part);
    let _ = std::fs::remove_file(&part);
    if let Err(e) = std::fs::write(&part, bytes) {
        let _ = std::fs::remove_file(&part);
        return Err(naming(path, e));
    }
    Ok(part)
}

/// Every file of `files` (a path and its new bytes) written whole beside itself first, and only
/// when all of them are, each put in its place: a full disk or a refused file leaves every file
/// as it was. A file that cannot take its place (held open by another program) stops there,
/// named; the ones before it are in place and the rest are as they were, their `.part` files gone.
pub(super) fn write_all(files: &[(PathBuf, Vec<u8>)]) -> std::io::Result<()> {
    let mut parts = Vec::new();
    for (path, bytes) in files {
        match write_part(path, bytes) {
            Ok(part) => parts.push(part),
            Err(e) => {
                for part in &parts {
                    let _ = std::fs::remove_file(part);
                }
                return Err(e);
            }
        }
    }
    for (i, ((path, _), part)) in files.iter().zip(&parts).enumerate() {
        if let Err(e) = put_in_place(path, part) {
            for part in &parts[i + 1..] {
                let _ = std::fs::remove_file(part);
            }
            return Err(e);
        }
    }
    Ok(())
}

/// `part` (from [`write_part`]) put in place of `path` in one step; a read-only mark is lifted
/// for that step and put back. A failure names the file and leaves no `.part` behind.
fn put_in_place(path: &Path, part: &Path) -> std::io::Result<()> {
    replace_with(path, part).map_err(|e| {
        let _ = std::fs::remove_file(part);
        naming(path, e)
    })
}

// `set_readonly(false)` clears the read-only attribute (Windows) or gives the owner write (Unix).
#[allow(clippy::permissions_set_readonly_false)]
fn replace_with(path: &Path, part: &Path) -> std::io::Result<()> {
    let read_only = std::fs::metadata(path).is_ok_and(|m| m.permissions().readonly());
    // Windows refuses to replace a read-only file; elsewhere the folder decides, and the new file
    // gets the mark below.
    if read_only && cfg!(windows) {
        let mut p = std::fs::metadata(path)?.permissions();
        p.set_readonly(false);
        std::fs::set_permissions(path, p)?;
    }
    let renamed = std::fs::rename(part, path);
    if read_only {
        if let Ok(m) = std::fs::metadata(path) {
            let mut p = m.permissions();
            p.set_readonly(true);
            let _ = std::fs::set_permissions(path, p);
        }
    }
    renamed
}

#[cfg(test)]
mod tests {
    use super::write_all;

    #[test]
    fn the_second_rename_fails_after_staging_all_three_files() {
        let dir = std::env::temp_dir().join(format!("mci-replace-{}", std::process::id()));
        let [a, b, c] = ["A", "B", "C"].map(|name| dir.join(name));
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(&a, b"old A").unwrap();
        std::fs::write(b.join("sentinel"), b"keep").unwrap();
        std::fs::write(&c, b"old C").unwrap();
        let error = write_all(&[
            (a.clone(), b"new A".to_vec()),
            (b.clone(), b"new B".to_vec()),
            (c.clone(), b"new C".to_vec()),
        ])
        .unwrap_err();
        assert!(error.to_string().starts_with(&format!("{}: ", b.display())));
        assert_eq!(std::fs::read(a).unwrap(), b"new A");
        assert_eq!(std::fs::read(b.join("sentinel")).unwrap(), b"keep");
        assert_eq!(std::fs::read(c).unwrap(), b"old C");
        for name in ["A.part", "B.part", "C.part"] {
            assert!(!dir.join(name).exists());
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
