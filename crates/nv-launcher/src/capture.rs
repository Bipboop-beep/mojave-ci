//! Read off-screen capture options and their defaults without starting a window.

use crate::screen;
use std::path::PathBuf;

/// The options for pictures and tests; every other argument is the action's (Play.exe's or
/// play.sh's).
pub struct Capture {
    pub file: PathBuf,
    pub game: Option<PathBuf>,
    pub profile: Option<PathBuf>,
    pub size: (u32, u32),
    pub plain: bool,
    pub intro_at: Option<u64>,
    /// A program's output to show (the file's text), scrolled up `scroll` lines from its end.
    pub output: Option<PathBuf>,
    pub scroll: usize,
}

pub(super) fn capture_options(raw: &[String]) -> Result<Option<Capture>, String> {
    if !raw.iter().any(|a| a == "--capture") {
        return Ok(None);
    }
    let mut c = Capture {
        file: PathBuf::new(),
        game: std::env::var_os("MOJAVE_CI_GAME").map(PathBuf::from),
        profile: None,
        size: (screen::WIDTH, screen::HEIGHT),
        plain: false,
        intro_at: None,
        output: None,
        scroll: 0,
    };
    let mut args = raw.iter();
    while let Some(a) = args.next() {
        let mut value = |what: &str| args.next().cloned().ok_or(format!("{a} needs {what}"));
        match a.as_str() {
            "--capture" => c.file = value("a file")?.into(),
            "--game" => c.game = Some(value("a folder")?.into()),
            "--profile" => c.profile = Some(value("a Fallout.ini")?.into()),
            "--size" => {
                let s = value("WIDTHxHEIGHT")?;
                let (w, h) = s.split_once('x').ok_or("--size needs WIDTHxHEIGHT")?;
                c.size = (
                    w.parse().map_err(|_| "--size: not a number")?,
                    h.parse().map_err(|_| "--size: not a number")?,
                );
            }
            "--intro-at" => {
                c.intro_at = Some(
                    value("milliseconds")?
                        .parse()
                        .map_err(|_| "--intro-at: not a number")?,
                )
            }
            "--output" => c.output = Some(value("a file")?.into()),
            "--scroll" => {
                c.scroll = value("a number of lines")?
                    .parse()
                    .map_err(|_| "--scroll: not a number")?
            }
            "--plain" => c.plain = true,
            other => return Err(format!("unknown argument {other}")),
        }
    }
    Ok(Some(c))
}

#[cfg(test)]
mod tests {
    use super::{capture_options, PathBuf};

    #[test]
    fn capture_options_only_apply_to_capture_and_the_last_file_wins() {
        if std::env::var_os("MCI_CAPTURE_ARGUMENT_TEST").is_none() {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", std::thread::current().name().unwrap()])
                .env("MCI_CAPTURE_ARGUMENT_TEST", "1")
                .env("MOJAVE_CI_GAME", "from-env")
                .output()
                .unwrap();
            assert!(output.status.success(), "{output:?}");
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert!(stdout.contains("test result: ok. 1 passed;"), "{stdout}");
            return;
        }
        let parse = |args: &[&str]| {
            capture_options(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>())
        };
        assert!(parse(&["--unknown"]).unwrap().is_none());
        assert_eq!(
            parse(&["--capture"]).err().as_deref(),
            Some("--capture needs a file")
        );
        for (flag, value, why) in [
            ("--size", "1X2", "--size needs WIDTHxHEIGHT"),
            ("--size", "3xy", "--size: not a number"),
            ("--scroll", "-1", "--scroll: not a number"),
        ] {
            assert_eq!(
                parse(&["--capture", "a", flag, value]).err().as_deref(),
                Some(why)
            );
        }
        let default = parse(&["--capture", "a"]).unwrap().unwrap();
        assert_eq!(default.size, (960, 720));
        assert_eq!(default.game, Some(PathBuf::from("from-env")));
        let last = parse(&[
            "--capture",
            "a",
            "--capture",
            "b",
            "--size",
            "0x0",
            "--game",
            "explicit",
        ])
        .unwrap()
        .unwrap();
        assert_eq!(last.file, PathBuf::from("b"));
        assert_eq!(last.game, Some(PathBuf::from("explicit")));
        assert_eq!(last.size, (0, 0));
    }
}
