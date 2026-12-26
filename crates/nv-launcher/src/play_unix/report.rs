//! Build a Unix crash report from script arguments, remembered game and run log.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// The crash report of a game run that ended with `code` (play.sh's status, the program's), and
/// the line that says where it is; none for a good end.
pub(super) fn crash_report(
    script: &Path,
    game: &Path,
    log: &Path,
    started: SystemTime,
    code: i32,
    args: &[std::ffi::OsString],
) -> Option<String> {
    // play.sh's log is `<own>/logs/game-<time>.log`.
    let own = log.parent()?.parent()?;
    let program = script.parent()?;
    // The game as found (with mods the start line names MCI's install of it), from the file
    // play.sh remembers it in.
    let mut games = vec![game.to_path_buf()];
    if let Ok(found) = std::fs::read(own.join("game-folder.txt")) {
        let found = String::from_utf8_lossy(&found)
            .trim_end_matches('\n')
            .to_string();
        if !found.is_empty() {
            games.push(PathBuf::from(found));
        }
    }
    let outcome = crate::crash::after_run(&crate::crash::Run {
        status: Some(code),
        shell: crate::crash::Shell::Unix,
        log,
        started,
        profile: if args.iter().any(|a| a == "--mod-manager") {
            "manager"
        } else if args.iter().any(|a| a == "--mods") {
            "mods"
        } else {
            "game"
        },
        own,
        program,
        games,
        table_card: None,
    })?;
    let mut line = match outcome.kept {
        Ok(folder) => format!(
            "\nMCI kept a crash report of this, with your user name and folder names taken out:\n{}\nAttach its report.txt and log.txt when you report it.\n",
            folder.display()
        ),
        Err(why) => format!("\nMCI could not keep a crash report: {why}\n"),
    };
    // Sent, not sent, or why not (the player's answer decides; none: nothing was to be sent).
    if let Some(sent) = outcome.sent {
        line.push_str(&sent);
        line.push('\n');
    }
    Some(line)
}

#[cfg(test)]
mod tests {
    use super::{crash_report, Path, SystemTime};

    /// A game run play.sh started that ended on a signal leaves a crash report in MCI's own
    /// folder (the log's grandparent); a good end leaves none.
    #[test]
    fn a_crashed_run_leaves_a_report_beside_its_log() {
        let own =
            std::env::temp_dir().join(format!("nv-launcher-unix-crash-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&own);
        std::fs::create_dir_all(own.join("logs")).unwrap();
        let log = own.join("logs").join("game-1.log");
        std::fs::write(&log, "a line of the game's\n").unwrap();
        let script = own.join("play.sh");
        let game = own.join("game");
        let now = SystemTime::now();
        assert_eq!(crash_report(&script, &game, &log, now, 0, &[]), None);
        for (profile, limit) in [("game", 60), ("manager", 90)] {
            let dir = crate::profiles::profile_dir(&own, profile);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(
                dir.join("Fallout.ini"),
                format!("[mojave-ci Display]\niFrameLimit={limit}\n"),
            )
            .unwrap();
        }
        let args = ["--mod-manager".into()];
        let line = crash_report(&script, &game, &log, now, 139, &args).unwrap();
        assert!(line.contains("kept a crash report"), "{line}");
        let reports: Vec<_> = std::fs::read_dir(own.join("reports"))
            .unwrap()
            .flatten()
            .collect();
        assert_eq!(reports.len(), 1);
        let body = std::fs::read_to_string(reports[0].path().join("report.txt")).unwrap();
        assert!(body.contains("signal 11"), "{body}");
        assert!(body.contains("manager profile's Fallout.ini"));
        assert!(body.contains("iFrameLimit=90"));
        assert!(body.contains("played with a mod manager"));
        assert!(!body.contains("played without mods"));
        let _ = std::fs::remove_dir_all(&own);
    }

    #[test]
    fn manager_precedes_mods_and_both_game_paths_are_scrubbed() {
        let now = SystemTime::now();
        assert_eq!(
            crash_report(
                Path::new("x"),
                Path::new("y"),
                Path::new("game.log"),
                now,
                139,
                &[]
            ),
            None
        );
        for (i, (flags, profile, limit)) in [
            ("--mods", "mods", 51),
            ("--mods --mod-manager", "manager", 73),
            ("--mod-manager --mods", "manager", 73),
        ]
        .into_iter()
        .enumerate()
        {
            let own =
                std::env::temp_dir().join(format!("mci-run-profile-{}-{i}", std::process::id()));
            std::fs::create_dir_all(own.join("logs")).unwrap();
            for (name, value) in [("mods", 51), ("manager", 73)] {
                let dir = crate::profiles::profile_dir(&own, name);
                std::fs::create_dir_all(&dir).unwrap();
                std::fs::write(
                    dir.join("Fallout.ini"),
                    format!("[mojave-ci Display]\niFrameLimit={value}\n"),
                )
                .unwrap();
            }
            let installed = own.join("installed");
            let remembered = own.join("remembered");
            std::fs::write(
                own.join("game-folder.txt"),
                format!("{}\n", remembered.display()),
            )
            .unwrap();
            let log = own.join("logs/game-1.log");
            std::fs::write(
                &log,
                format!(
                    "{}/one\n{}/two\n",
                    installed.display(),
                    remembered.display()
                ),
            )
            .unwrap();
            let args = flags.split_whitespace().map(Into::into).collect::<Vec<_>>();
            let result =
                crash_report(&own.join("play.sh"), &installed, &log, now, 139, &args).unwrap();
            assert!(result.contains("kept a crash report"));
            let folder = std::fs::read_dir(own.join("reports"))
                .unwrap()
                .next()
                .unwrap()
                .unwrap()
                .path();
            let body = std::fs::read_to_string(folder.join("report.txt")).unwrap();
            assert!(body.contains("signal 11"));
            assert!(body.contains(&format!("{profile} profile's Fallout.ini")));
            assert!(body.contains(&format!("iFrameLimit={limit}")));
            let saved = std::fs::read_to_string(folder.join("log.txt")).unwrap();
            assert_eq!(
                saved.lines().collect::<Vec<_>>(),
                ["<game>/one", "<game>/two"]
            );
            std::fs::remove_dir_all(own).unwrap();
        }
    }
}
