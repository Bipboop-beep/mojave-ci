//! Overlay build state file serialization and parsing.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::fsops;

use super::{key_of, Source};

/// The record of what the folder holds, beside it: `target` with `.mojave-ci-state` added.
pub fn state_path(target: &Path) -> PathBuf {
    let mut name = target.file_name().unwrap_or_default().to_os_string();
    name.push(".mojave-ci-state");
    target.with_file_name(name)
}

pub(super) fn state_temporary(target: &Path) -> PathBuf {
    let mut name = state_path(target)
        .file_name()
        .unwrap_or_default()
        .to_os_string();
    name.push(".part");
    target.with_file_name(name)
}

const STATE_FIRST_LINE: &str = "mojave-ci modgame 2";

/// The record's text: a line a name, then `end` and the count. Every name in it is a valid one
/// ([`Wanted::put`](super::Wanted::put) takes no other), so no name can make another line.
pub(super) fn state_text(files: &BTreeMap<String, (String, Source)>) -> String {
    let mut out = String::from(STATE_FIRST_LINE);
    out.push('\n');
    for (spelled, s) in files.values() {
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\n",
            if s.game { "g" } else { "m" },
            s.size,
            s.modified,
            s.path.to_string_lossy(),
            spelled
        ));
    }
    out.push_str(&format!("end\t{}\n", files.len()));
    out
}

/// Whether a record's name is one the build makes: valid parts only, and either `Data/...` or one
/// top-level file name.
fn trusted_name(spelled: &str) -> bool {
    fsops::valid_relative(spelled)
        && (!spelled.contains('/') || spelled.starts_with("Data/"))
        && !spelled.eq_ignore_ascii_case("Data")
}

/// The record read back: (spelled name, source) by key; `None` when it is not a whole, valid
/// record (its first line, a valid name on every line, an `end` line with the right count last).
pub(super) fn parse_state(text: &str) -> Option<BTreeMap<String, (String, Source)>> {
    let mut lines = text.lines();
    if lines.next()? != STATE_FIRST_LINE {
        return None;
    }
    let mut out = BTreeMap::new();
    let mut ended = None;
    for line in lines {
        if ended.is_some() {
            return None;
        }
        let mut f = line.split('\t');
        let first = f.next()?;
        if first == "end" {
            ended = Some(f.next()?.parse::<usize>().ok()?);
            continue;
        }
        let game = match first {
            "g" => true,
            "m" => false,
            _ => return None,
        };
        let size = f.next()?.parse().ok()?;
        let modified = f.next()?.parse().ok()?;
        let path = PathBuf::from(f.next()?);
        let spelled = f.next()?.to_owned();
        if f.next().is_some() || !trusted_name(&spelled) {
            return None;
        }
        out.insert(
            key_of(&spelled),
            (
                spelled,
                Source {
                    path,
                    game,
                    size,
                    modified,
                },
            ),
        );
    }
    (ended? == out.len()).then_some(out)
}
