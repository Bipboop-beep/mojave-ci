//! Choose the newest log by name and show the tail of a scrubbed example report.

use super::{build, system, Ending, Known, Report, Run, Scrubber, Shell, LOG_LINES};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// The example stop line of [`sample`]: said to be an example, with made-up addresses.
const EXAMPLE_STOP: &str =
    "Game's main stopped in frame 1234: (an example: what the game's code was doing) (in 00a1b2c3 < 00400000)";

/// How many of the log's last lines [`sample`] shows.
const SAMPLE_LOG_LINES: usize = 20;

/// The newest game log in `logs` (`game-<time>.log`: the names sort by time).
fn newest_log(logs: &Path) -> Option<PathBuf> {
    let mut names: Vec<String> = std::fs::read_dir(logs)
        .ok()?
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with("game-") && n.ends_with(".log"))
        .collect();
    names.sort();
    names.pop().map(|n| logs.join(n))
}

/// What a crash report holds, for the player to read before answering whether reports may be
/// sent: one made now from this PC around an example stop line, as a real one is made and
/// scrubbed: its system, the played profile's settings and mods (`mods`: the mods profile, when
/// mods are installed), the card the machine table names (`card`), the newest game log's end, and
/// the newest F12 report's note and place when there is one. Nothing is written.
pub fn sample(
    own: &Path,
    program: &Path,
    game: Option<&Path>,
    mods: bool,
    card: Option<String>,
) -> String {
    let log = newest_log(&own.join("logs")).unwrap_or_default();
    let run = Run {
        status: Some(3),
        shell: if cfg!(windows) {
            Shell::Windows
        } else {
            Shell::Unix
        },
        log: &log,
        // Any F12 report counts here: the example shows what one adds.
        started: SystemTime::UNIX_EPOCH,
        profile: if mods { "mods" } else { "game" },
        own,
        program,
        games: game.into_iter().map(Path::to_path_buf).collect(),
        table_card: card,
    };
    let games: Vec<&Path> = game.into_iter().collect();
    let scrubber = Scrubber::new(&Known::from_system(&games, program, own));
    let report = build(
        &run,
        &Ending::Stop(EXAMPLE_STOP.into()),
        &system::facts(),
        &scrubber,
        SystemTime::now(),
    );
    sample_text(&report)
}

/// [`sample`]'s text: the report as `report.txt` has it, then the end of its log (a report keeps
/// its last [`LOG_LINES`]; the last [`SAMPLE_LOG_LINES`] show here).
fn sample_text(report: &Report) -> String {
    // Any F12 report is the example's: said so (a real report holds only that run's).
    let mut text = report.body().replace(
        "F12 report made during this run:",
        "Your newest F12 report, as an example (a report holds only one made in its run):",
    );
    let shown = report.log.len().min(SAMPLE_LOG_LINES);
    if shown == 0 {
        text.push_str(&format!(
            "\nThe game's log: a report keeps its last {LOG_LINES} lines (there is no game log here yet).\n"
        ));
    } else {
        text.push_str(&format!(
            "\nThe game's log: a report keeps its last {} lines; the last {shown} of your newest log, as a report holds them:\n",
            report.log.len()
        ));
        for line in &report.log[report.log.len() - shown..] {
            text.push_str(line);
            text.push('\n');
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::{newest_log, sample, sample_text, Ending, Report, SystemTime};

    /// The example is made from this PC and says it is an example; it writes nothing, shows the
    /// newest log's end scrubbed (and how much of it a report keeps), says so when there is no
    /// log yet, and shows mods, the machine table's card and an F12 report's note when there are
    /// some.
    #[test]
    fn the_example_report_is_made_from_this_pc_and_writes_nothing() {
        let own = std::env::temp_dir().join(format!("nv-launcher-sample-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&own);
        std::fs::create_dir_all(&own).unwrap();
        let text = sample(&own, &own, None, false, None);
        assert!(
            text.contains("(an example: what the game's code was doing)"),
            "{text}"
        );
        assert!(text.contains("System:"));
        assert!(text.contains("Mods: played without mods"));
        assert!(text.contains("there is no game log here yet"), "{text}");
        assert!(!text.contains("log.txt"), "{text}");
        let logs = own.join("logs");
        std::fs::create_dir_all(&logs).unwrap();
        std::fs::write(logs.join("game-1.log"), "an older run's line\n").unwrap();
        let home = std::env::var("USERPROFILE")
            .or_else(|_| std::env::var("HOME"))
            .unwrap();
        std::fs::write(
            logs.join("game-2.log"),
            format!("first\nat {home}/a/x.ini\n"),
        )
        .unwrap();
        let plugins = own
            .join("mods")
            .join("AppData")
            .join("Local")
            .join("FalloutNV");
        std::fs::create_dir_all(&plugins).unwrap();
        std::fs::write(plugins.join("plugins.txt"), "FalloutNV.esm\nSome Mod.esp\n").unwrap();
        let f12 = own.join("reports").join("001");
        std::fs::create_dir_all(&f12).unwrap();
        std::fs::write(f12.join("note.txt"), "the door would not open\n").unwrap();
        std::fs::write(f12.join("place.txt"), "Goodsprings 1 2 3\r\n").unwrap();
        let text = sample(&own, &own, None, true, Some("Table Card".into()));
        assert!(
            text.contains("a report keeps its last 2 lines; the last 2 of your newest log"),
            "{text}"
        );
        assert!(text.contains("at <home>/.../x.ini"), "{text}");
        assert!(!text.contains("an older run's line"));
        assert!(text.contains("  Some Mod.esp"), "{text}");
        assert!(text.contains("Graphics card: Table Card"), "{text}");
        assert!(text.contains("    the door would not open"), "{text}");
        assert!(
            text.contains("Your newest F12 report, as an example"),
            "{text}"
        );
        assert!(!text.contains("made during this run"), "{text}");
        assert!(!text.contains("log.txt"), "{text}");
        let made: Vec<_> = std::fs::read_dir(own.join("reports")).unwrap().collect();
        assert_eq!(made.len(), 1, "only the F12 report: nothing written");
        let _ = std::fs::remove_dir_all(&own);
    }

    #[test]
    fn a_preview_shows_only_the_last_twenty_lines_of_the_lexically_last_log() {
        let dir = std::env::temp_dir().join(format!("mci-preview-order-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for file in ["game-9.log", "game-10.log", "game-99.log.bak"] {
            std::fs::write(dir.join(file), "").unwrap();
        }
        assert_eq!(newest_log(&dir), Some(dir.join("game-9.log")));
        std::fs::remove_dir_all(dir).unwrap();
        let lines: Vec<_> = (1..=21).map(|i| format!("{i:02}")).collect();
        let report = Report {
            ending: Ending::Exit(3),
            status: Some(3),
            when: SystemTime::UNIX_EPOCH,
            fingerprint: vec![],
            build: vec![],
            system: vec![],
            profile: "game",
            settings: vec![],
            mods: vec![],
            f12: None,
            log: lines.clone(),
        };
        let text = sample_text(&report);
        assert!(text.ends_with("The game's log: a report keeps its last 21 lines; the last 20 of your newest log, as a report holds them:\n02\n03\n04\n05\n06\n07\n08\n09\n10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n"));
        assert_eq!(report.log, lines);
    }
}
