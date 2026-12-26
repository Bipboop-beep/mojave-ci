//! Strip paired quotes and decode percent escapes only for file links.

use std::path::PathBuf;

/// A folder as typed, pasted or dropped: spaces around it and quotes around it taken off, a
/// `file://` link read (its `%XX` undone), as play.sh's `typed_folder` reads one.
pub fn typed_folder(text: &str) -> PathBuf {
    let t = text.trim();
    let t = t
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .or_else(|| t.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
        .unwrap_or(t);
    if let Some(rest) = t.strip_prefix("file://") {
        let rest = rest.strip_prefix("localhost").unwrap_or(rest);
        let b = rest.as_bytes();
        let mut out = Vec::with_capacity(b.len());
        let mut i = 0;
        while i < b.len() {
            let hex = |c: u8| (c as char).to_digit(16);
            if b[i] == b'%' {
                if let (Some(h), Some(l)) = (
                    b.get(i + 1).copied().and_then(hex),
                    b.get(i + 2).copied().and_then(hex),
                ) {
                    out.push((h * 16 + l) as u8);
                    i += 3;
                    continue;
                }
            }
            out.push(b[i]);
            i += 1;
        }
        return PathBuf::from(String::from_utf8_lossy(&out).into_owned());
    }
    PathBuf::from(t)
}

#[cfg(test)]
mod tests {
    use super::{typed_folder, PathBuf};

    /// A folder pasted with quotes, or dropped as a link, is read as the folder.
    #[test]
    fn typed_folders_lose_quotes_and_links() {
        assert_eq!(
            typed_folder("  \"C:\\Games\\Fallout New Vegas\" "),
            PathBuf::from("C:\\Games\\Fallout New Vegas")
        );
        assert_eq!(typed_folder("'/a b/c'"), PathBuf::from("/a b/c"));
        assert_eq!(
            typed_folder("file:///home/me/Fallout%20New%20Vegas"),
            PathBuf::from("/home/me/Fallout New Vegas")
        );
        assert_eq!(typed_folder("file://localhost/x%2"), PathBuf::from("/x%2"));
        assert_eq!(typed_folder("plain"), PathBuf::from("plain"));
    }

    #[test]
    fn localhost_does_not_need_a_separator_and_broken_escapes_stay() {
        assert_eq!(
            typed_folder("\"file://localhostA%20B%2G%FF\""),
            PathBuf::from("A B%2G\u{fffd}")
        );
        assert_eq!(typed_folder("A%20B"), PathBuf::from("A%20B"));
        assert_eq!(typed_folder("\"A%20B"), PathBuf::from("\"A%20B"));
    }
}
