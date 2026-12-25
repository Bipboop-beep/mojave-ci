//! Tests for `save_out`.

use super::*;

thread_local! {
    /// Set by a test on its own thread: [`on_disk`] answers with an error there.
    pub(super) static SYNC_FAILS: std::cell::Cell<bool> =
        const { std::cell::Cell::new(false) };
}

/// A save whose bytes the system could not put on the disk does not get the save's name: the
/// save already there stays as it was, and the failure is said. Once the disk takes the
/// bytes, the same job replaces it.
#[test]
fn a_save_not_on_the_disk_does_not_replace_the_one_there() {
    let dir = std::env::temp_dir().join(format!("nv-save-sync-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("quick.fos"), b"the save before").unwrap();
    let job = Job::Write {
        key: b"quick.fos".to_vec(),
        dir: Some(dir.clone()),
        target: dir.join("quick.fos"),
        temporary: dir.join("quick.fos.part"),
        bytes: b"the new save".to_vec(),
        copied: Some("quick.fos".into()),
    };
    SYNC_FAILS.set(true);
    let refused = run_checked(&job, &|_| None);
    SYNC_FAILS.set(false);
    let line = refused.unwrap_err();
    assert!(line.contains("quick.fos not copied"), "{line}");
    assert_eq!(
        std::fs::read(dir.join("quick.fos")).unwrap(),
        b"the save before"
    );
    assert_eq!(
        run_checked(&job, &|_| None),
        Ok(Some("NV_SAVE_OUT: copied quick.fos".into()))
    );
    assert_eq!(
        std::fs::read(dir.join("quick.fos")).unwrap(),
        b"the new save"
    );
    assert!(!dir.join("quick.fos.part").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// A save that cannot be written is said to the player, not only to the log, and its key is
/// kept so the next look makes the copy again.
#[cfg(not(windows))]
#[test]
fn a_save_that_cannot_be_written_is_said_to_the_player_and_made_again() {
    let dir = std::env::temp_dir().join(format!("nv-save-said-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let job = Job::Write {
        key: b"said.fos".to_vec(),
        dir: Some(dir.clone()),
        target: dir.join("said.fos"),
        temporary: dir.join("said.fos.part"),
        bytes: b"a save".to_vec(),
        copied: Some("said.fos".into()),
    };
    SYNC_FAILS.set(true);
    do_job(&job);
    SYNC_FAILS.set(false);
    assert!(!dir.join("said.fos").exists());
    let said = WARNED.lock().unwrap_or_else(|p| p.into_inner()).clone();
    assert!(said.iter().any(|plain| plain == NOT_WRITTEN), "{said:?}");
    let failed = FAILED.lock().unwrap_or_else(|p| p.into_inner()).clone();
    assert!(failed.contains(&b"said.fos".to_vec()), "{failed:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A save the game deleted whose copy could not be removed is said (it was silent), and the
/// removal is made again at the next look once it is marked as failed; one that worked is
/// made once only.
#[cfg(unix)]
#[test]
fn a_removal_that_fails_is_said_and_made_again() {
    use std::os::unix::fs::PermissionsExt;
    let dir = std::env::temp_dir().join(format!("nv-save-undeleted-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("gone.fos"), b"x").unwrap();
    let mut e = Engine::new();
    let key = br"c:\scratch\saves\gone.fos".to_vec();
    {
        let disk = &mut engine_platform::state_mut(&mut e.kernel.platform).disk;
        disk.deleted.insert(key.clone());
        disk.gone(&key);
    }
    let mut watch = Watch::default();
    let first = jobs(&e, &mut watch, Some(&dir), None);
    assert!(
        matches!(&first[..], [Job::Remove { key: k, .. }] if *k == key),
        "{first:?}"
    );
    // The folder takes no change: the removal fails (unless the tests run as root, which
    // may change it anyway: nothing to see then).
    let allow = |mode| std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(mode));
    allow(0o555).unwrap();
    let answer = run_checked(&first[0], &|_| None);
    allow(0o755).unwrap();
    if dir.join("gone.fos").exists() {
        let line = answer.unwrap_err();
        assert!(line.contains("gone.fos not deleted"), "{line}");
    }
    // Not made again by itself; made again once it is marked as failed.
    assert!(jobs(&e, &mut watch, Some(&dir), None).is_empty());
    watch.failed(&key);
    let again = jobs(&e, &mut watch, Some(&dir), None);
    assert_eq!(again, first);
    let there = dir.join("gone.fos").exists();
    assert_eq!(
        run_checked(&again[0], &|_| None),
        Ok(there.then(|| "NV_SAVE_OUT: copied gone.fos (deleted)".to_string()))
    );
    assert!(!dir.join("gone.fos").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_players_folders_are_refused_and_scratch_folders_taken() {
    let profile = Path::new(r"C:\Users\<name>");
    for dir in [
        r"C:\Users\<name>\Documents\My Games\FalloutNV\Saves",
        r"c:/users/<name>/onedrive/documents/x",
        r"C:\Users\<name>\AppData\Local\FalloutNV",
        r"C:\Users\<name>\Documents",
        "relative\\saves",
        r"C:\Users\<name>\nv-re\..\Documents\My Games",
    ] {
        assert!(
            refused(Path::new(dir), Some(profile), &[]).is_some(),
            "{dir}"
        );
    }
    assert!(refused(Path::new(r"D:\scratch"), None, &[]).is_some());
    for dir in [
        r"C:\Users\<name>\nv-re\work\build43-scratch\docs-port\My Games\FalloutNV\Saves",
        r"C:\Users\<name>\DocumentsScratch",
        r"C:\Users\<name>\OneDrive\Desktop\nv-rs\userdata\Documents\My Games\FalloutNV\Saves",
        r"D:\scratch",
    ] {
        assert_eq!(refused(Path::new(dir), Some(profile), &[]), None, "{dir}");
    }
}

/// The warning's dialog gets the text as one argument of its own, quotes and all, never inside
/// a script's or a shell's text.
#[test]
fn the_warning_dialog_gets_the_text_as_one_argument() {
    let text = "a \"quoted\" line; $(not run) `x`\n\nsecond";
    let commands = dialog_commands(text);
    assert!(!commands.is_empty());
    for command in &commands {
        let args: Vec<_> = command.get_args().collect();
        assert_eq!(args.last().copied(), Some(std::ffi::OsStr::new(text)));
        assert_eq!(args.iter().filter(|a| **a == text).count(), 1);
    }
}

/// Documents moved away from the profile (OneDrive, another drive) is still the player's
/// Documents, and so is a junction that leads into it.
#[test]
fn a_redirected_documents_and_a_junction_into_it_are_refused() {
    let profile = Path::new(r"C:\Users\<name>");
    let moved = vec![PathBuf::from(r"D:\Moved\Documents")];
    let saves = Path::new(r"D:\Moved\Documents\My Games\FalloutNV\Saves");
    assert!(refused(saves, Some(profile), &moved).is_some());
    assert!(refused(Path::new("d:/moved/documents"), Some(profile), &moved).is_some());
    for fine in [r"D:\Moved\DocumentsScratch", r"D:\Moved\Other"] {
        assert_eq!(
            refused(Path::new(fine), Some(profile), &moved),
            None,
            "{fine}"
        );
    }
    #[cfg(windows)]
    {
        let base = std::env::temp_dir().join(format!("nv-save-junction-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let documents = base.join("Moved Documents");
        std::fs::create_dir_all(&documents).unwrap();
        let link = base.join("innocent");
        let made = std::process::Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .arg(&link)
            .arg(&documents)
            .output()
            .unwrap();
        assert!(made.status.success(), "{made:?}");
        let known = vec![documents.clone()];
        assert!(refused(&link.join("Saves"), Some(profile), &known).is_some());
        assert!(refused(&documents.join("Saves"), Some(profile), &known).is_some());
        assert_eq!(
            refused(&base.join("elsewhere"), Some(profile), &known),
            None
        );
        let _ = std::fs::remove_dir_all(&base);
    }
}

/// The jobs of one look, done at once (as the copy-out's thread does them, in order): the log
/// lines.
fn look(e: &Engine, watch: &mut Watch, dir: Option<&Path>, prefs: Option<&Path>) -> Vec<String> {
    jobs(e, watch, dir, prefs)
        .iter()
        .filter_map(|job| run(job).unwrap())
        .collect()
}

/// `key` with `bytes` among the run's files, stamped as a write of the game's stamps it.
fn put(e: &mut Engine, key: &[u8], bytes: &[u8]) {
    let disk = &mut engine_platform::state_mut(&mut e.kernel.platform).disk;
    disk.files.insert(key.to_vec(), bytes.to_vec());
    disk.changed(key);
}

#[test]
fn new_and_changed_saves_are_copied_once_each() {
    let dir = std::env::temp_dir().join(format!("nv-save-out-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut e = Engine::new();
    let saves = br"c:\scratch\my games\falloutnv\saves\";
    let key = |name: &str| [saves.as_slice(), name.as_bytes()].concat();
    put(&mut e, &key("quicksave.fos"), b"FO3SAVEGAME one");
    put(&mut e, &key("falloutprefs.ini"), b"x");
    let mut watch = Watch::default();
    assert_eq!(
        look(&e, &mut watch, Some(&dir), None),
        vec!["NV_SAVE_OUT: copied quicksave.fos".to_string()]
    );
    assert_eq!(
        std::fs::read(dir.join("quicksave.fos")).unwrap(),
        b"FO3SAVEGAME one"
    );
    assert!(!dir.join("falloutprefs.ini").exists());
    assert!(!dir.join("quicksave.fos.part").exists());
    assert!(look(&e, &mut watch, Some(&dir), None).is_empty());
    put(&mut e, &key("quicksave.fos"), b"FO3SAVEGAME two");
    assert_eq!(
        look(&e, &mut watch, Some(&dir), None),
        vec!["NV_SAVE_OUT: copied quicksave.fos".to_string()]
    );
    assert_eq!(
        std::fs::read(dir.join("quicksave.fos")).unwrap(),
        b"FO3SAVEGAME two"
    );
    // The script extender's co-save goes with it (ADR-0016 §10).
    put(&mut e, &key("quicksave.nvse"), b"NVSE");
    assert_eq!(
        look(&e, &mut watch, Some(&dir), None),
        vec!["NV_SAVE_OUT: copied quicksave.nvse".to_string()]
    );
    assert_eq!(std::fs::read(dir.join("quicksave.nvse")).unwrap(), b"NVSE");
    // A change to a file that is not a save hands on nothing.
    put(&mut e, &key("note.txt"), b"x");
    assert!(look(&e, &mut watch, Some(&dir), None).is_empty());
    // A failed copy is made again once said so.
    watch.failed(&key("quicksave.fos"));
    assert_eq!(
        look(&e, &mut watch, Some(&dir), None),
        vec!["NV_SAVE_OUT: copied quicksave.fos".to_string()]
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// The bytes a job carries are the run's bytes when the look was made: the game writing the
/// file again before the copy-out's thread gets to it changes neither the copy nor the next
/// look's job, which carries the new bytes.
/// Linux and macOS: a save the copy-out writes, and one it removes, are seen by the game's
/// next look in that folder even when the folder's time does not show the change (it is put
/// back here, as a file system whose clock does not move would leave it).
#[cfg(not(windows))]
#[test]
fn the_copy_outs_writes_are_seen_by_the_games_next_look() {
    use engine_platform::host_paths::folder_matches;
    let dir = std::env::temp_dir().join(format!("nv-rs-copy-out-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("Old.fos"), b"old").unwrap();
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    let set_time = || {
        std::fs::File::open(&dir)
            .unwrap()
            .set_modified(old)
            .unwrap()
    };
    set_time();
    let folder = dir.to_string_lossy().into_owned();
    assert_eq!(folder_matches(&folder, "NEW.FOS"), Some(vec![]));
    let write = Job::Write {
        key: b"new.fos".to_vec(),
        dir: Some(dir.clone()),
        target: dir.join("New.fos"),
        temporary: dir.join("New.fos.part"),
        bytes: b"new".to_vec(),
        copied: Some("New.fos".to_string()),
    };
    run(&write).unwrap();
    set_time();
    assert_eq!(
        folder_matches(&folder, "new.fos"),
        Some(vec!["New.fos".to_string()])
    );
    let remove = Job::Remove {
        key: b"old.fos".to_vec(),
        target: dir.join("Old.fos"),
        name: "Old.fos".to_string(),
    };
    run(&remove).unwrap();
    set_time();
    assert_eq!(folder_matches(&folder, "OLD.FOS"), Some(vec![]));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_job_keeps_the_bytes_of_its_look() {
    let mut e = Engine::new();
    let key = br"c:\scratch\saves\quicksave.fos".to_vec();
    put(&mut e, &key, b"first");
    let dir = PathBuf::from(r"c:\nowhere");
    let mut watch = Watch::default();
    let first = jobs(&e, &mut watch, Some(&dir), None);
    put(&mut e, &key, b"second");
    let second = jobs(&e, &mut watch, Some(&dir), None);
    let bytes = |jobs: &[Job]| match jobs {
        [Job::Write { bytes, .. }] => bytes.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(bytes(&first), b"first");
    assert_eq!(bytes(&second), b"second");
}

#[test]
fn a_save_the_game_deleted_goes_and_its_settings_are_copied() {
    let dir = std::env::temp_dir().join(format!("nv-save-del-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut e = Engine::new();
    let saves = br"c:\scratch\my games\falloutnv\";
    let key = |name: &str| [saves.as_slice(), name.as_bytes()].concat();
    {
        let disk = &mut engine_platform::state_mut(&mut e.kernel.platform).disk;
        for name in [r"saves\old.fos", r"saves\made again.fos", r"saves\note.txt"] {
            disk.deleted.insert(key(name));
            disk.gone(&key(name));
        }
    }
    put(&mut e, &key(r"saves\made again.fos"), &[1]);
    put(&mut e, &key("falloutprefs.ini"), b"one");
    let saves_dir = dir.join("saves");
    std::fs::create_dir_all(&saves_dir).unwrap();
    for name in ["old.fos", "made again.fos", "kept.fos"] {
        std::fs::write(saves_dir.join(name), b"x").unwrap();
    }
    let prefs = dir.join("FalloutPrefs.ini");
    let mut watch = Watch::default();
    let mut lines = look(&e, &mut watch, Some(&saves_dir), Some(&prefs));
    lines.sort();
    assert_eq!(
        lines,
        vec![
            "NV_SAVE_OUT: copied made again.fos".to_string(),
            "NV_SAVE_OUT: copied old.fos (deleted)".to_string()
        ]
    );
    assert!(!saves_dir.join("old.fos").exists());
    assert_eq!(
        std::fs::read(saves_dir.join("made again.fos")).unwrap(),
        [1]
    );
    assert!(saves_dir.join("kept.fos").exists());
    assert_eq!(std::fs::read(&prefs).unwrap(), b"one");
    std::fs::remove_file(&prefs).unwrap();
    // The same bytes are not copied again, and a removal is made once.
    std::fs::write(saves_dir.join("old.fos"), b"x").unwrap();
    put(&mut e, &key(r"saves\note.txt"), b"y");
    assert!(look(&e, &mut watch, Some(&saves_dir), Some(&prefs)).is_empty());
    assert!(!prefs.exists(), "the same bytes are not copied again");
    assert!(saves_dir.join("old.fos").exists(), "removed once only");
    // Settings alone, without a save folder.
    put(&mut e, &key("falloutprefs.ini"), b"two");
    assert!(look(&e, &mut watch, None, Some(&prefs)).is_empty());
    assert_eq!(std::fs::read(&prefs).unwrap(), b"two");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The thread: jobs sent are done by the time [`flush`] answers, in the order sent (a save
/// written and then removed is gone). What a run that ends right after a save relies on.
#[test]
fn a_flush_waits_for_every_job_sent() {
    let dir = std::env::temp_dir().join(format!("nv-save-flush-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let big = vec![7u8; 8 << 20];
    let write = |name: &str, bytes: Vec<u8>| Job::Write {
        key: name.as_bytes().to_vec(),
        dir: Some(dir.clone()),
        target: dir.join(name),
        temporary: dir.join(format!("{name}.part")),
        bytes,
        copied: Some(name.to_string()),
    };
    STARTED.store(true, std::sync::atomic::Ordering::SeqCst);
    for job in [
        write("a.fos", big.clone()),
        write("b.fos", b"b".to_vec()),
        Job::Remove {
            key: b"b.fos".to_vec(),
            target: dir.join("b.fos"),
            name: "b.fos".into(),
        },
    ] {
        writer().send(Message::Job(job)).unwrap();
    }
    flush();
    assert_eq!(std::fs::read(dir.join("a.fos")).unwrap(), big);
    assert!(!dir.join("b.fos").exists());
    assert!(!dir.join("a.fos.part").exists());
    let _ = std::fs::remove_dir_all(&dir);
}
/// A save handed to the copy-out's thread just before the platform layer ends the process
/// (the game's window closed) is on disk once the exit hooks have run: the thread's start
/// registered the flush (`engine_platform::on_exit`).
#[test]
fn the_platforms_exit_hook_finishes_the_copies_handed_on() {
    let dir = std::env::temp_dir().join(format!("nv-save-exit-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let bytes = vec![5u8; 6 << 20];
    let job = Job::Write {
        key: b"exit.fos".to_vec(),
        dir: Some(dir.clone()),
        target: dir.join("exit.fos"),
        temporary: dir.join("exit.fos.part"),
        bytes: bytes.clone(),
        copied: Some("exit.fos".into()),
    };
    STARTED.store(true, std::sync::atomic::Ordering::SeqCst);
    hand(writer(), job);
    engine_platform::run_exit_hooks();
    assert_eq!(std::fs::read(dir.join("exit.fos")).unwrap(), bytes);
    assert!(!dir.join("exit.fos.part").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// With the copy-out's thread gone (its receiver dropped), a job is done on the caller's
/// thread at once: no copy is dropped.
#[test]
fn with_the_thread_gone_a_copy_is_made_on_the_callers_thread() {
    let dir = std::env::temp_dir().join(format!("nv-save-gone-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (send, receive) = std::sync::mpsc::channel::<Message>();
    drop(receive);
    hand(
        &send,
        Job::Write {
            key: b"gone.fos".to_vec(),
            dir: Some(dir.clone()),
            target: dir.join("gone.fos"),
            temporary: dir.join("gone.fos.part"),
            bytes: b"kept".to_vec(),
            copied: Some("gone.fos".into()),
        },
    );
    assert_eq!(std::fs::read(dir.join("gone.fos")).unwrap(), b"kept");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Issue #37: the report `save NAME 1` writes beside the save is copied out with it and stays
/// when the game deletes the save, as the original leaves it in the Saves folder; the save is
/// copied and deleted as before.
#[test]
fn a_saves_report_is_copied_and_outlives_the_save() {
    let dir = std::env::temp_dir().join(format!("nv-save-report-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut e = Engine::new();
    let saves = br"c:\scratch\my games\falloutnv\saves\";
    let key = |name: &str| [saves.as_slice(), name.as_bytes()].concat();
    put(&mut e, &key("two-words.fos"), b"FO3SAVEGAME");
    put(&mut e, &key("two-words.fos.txt"), b"MISC\n");
    let mut watch = Watch::default();
    let mut lines = look(&e, &mut watch, Some(&dir), None);
    lines.sort();
    assert_eq!(
        lines,
        [
            "NV_SAVE_OUT: copied two-words.fos",
            "NV_SAVE_OUT: copied two-words.fos.txt"
        ]
    );
    assert_eq!(
        std::fs::read(dir.join("two-words.fos")).unwrap(),
        b"FO3SAVEGAME"
    );
    assert_eq!(
        std::fs::read(dir.join("two-words.fos.txt")).unwrap(),
        b"MISC\n"
    );
    {
        let disk = &mut engine_platform::state_mut(&mut e.kernel.platform).disk;
        disk.files.remove(&key("two-words.fos"));
        disk.deleted.insert(key("two-words.fos"));
        disk.gone(&key("two-words.fos"));
    }
    assert_eq!(
        look(&e, &mut watch, Some(&dir), None),
        ["NV_SAVE_OUT: copied two-words.fos (deleted)"]
    );
    assert!(!dir.join("two-words.fos").exists());
    assert!(dir.join("two-words.fos.txt").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// A copy an earlier run's kill cut short leaves `<save>.part`: removed at the next start,
/// the saves and other files left.
#[test]
fn copies_cut_short_by_an_earlier_kill_are_removed() {
    let dir = std::env::temp_dir().join(format!("nv-save-part-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for name in [
        "a.fos",
        "a.fos.part",
        "b.NVSE.part",
        "notes.part",
        "c.fos",
        "c.fos.txt.part",
    ] {
        std::fs::write(dir.join(name), b"x").unwrap();
    }
    let mut removed = clean_parts(&dir);
    removed.sort();
    assert_eq!(removed, ["a.fos.part", "b.NVSE.part", "c.fos.txt.part"]);
    for kept in ["a.fos", "notes.part", "c.fos"] {
        assert!(dir.join(kept).exists(), "{kept}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Review of #630 (round 2): the guard off Windows at write and delete time. Made-up folders
/// in the temporary folder: `home/Documents/My Games/FalloutNV/Saves` stands for the player's
/// own saves (a guarded folder), `own/Saves` for nv-rs's own save folder.
#[cfg(unix)]
mod guard_at_write_time {
    use super::super::*;
    use game_folders::Guarded;

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Scratch {
            let dir =
                std::env::temp_dir().join(format!("nv-save-guard-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            // The real path, so the guard's look (links resolved) and the text agree.
            Scratch(std::fs::canonicalize(&dir).unwrap())
        }

        /// The player's saves folder (guarded), with `x.fos` in it, and nv-rs's own saves.
        fn folders(&self) -> (PathBuf, PathBuf, Vec<Guarded>) {
            let players = self.0.join("home/Documents/My Games/FalloutNV/Saves");
            std::fs::create_dir_all(&players).unwrap();
            std::fs::write(players.join("x.fos"), b"the player's own save").unwrap();
            let own = self.0.join("own/Saves");
            std::fs::create_dir_all(&own).unwrap();
            let never = vec![Guarded {
                root: self.0.join("home/Documents"),
                except: Some(self.0.join("own")),
                system: game_folders::System::this(),
            }];
            (players, own, never)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn write(dir: &Path, name: &str, bytes: &[u8]) -> Job {
        Job::Write {
            key: name.as_bytes().to_vec(),
            dir: Some(dir.to_path_buf()),
            target: dir.join(name),
            temporary: dir.join(format!("{name}.part")),
            bytes: bytes.to_vec(),
            copied: Some(name.to_string()),
        }
    }

    /// The save folder swapped for a link into the player's saves after the start: the write
    /// is refused and the player's save is untouched; before the swap it went through.
    #[test]
    fn a_write_through_a_folder_link_made_after_the_start_is_refused() {
        let s = Scratch::new("write");
        let (players, own, never) = s.folders();
        let check = |p: &Path| game_folders::refused(p, &never);
        let job = write(&own, "x.fos", b"nv-rs's copy");
        assert_eq!(
            run_checked(&job, &check),
            Ok(Some("NV_SAVE_OUT: copied x.fos".to_string()))
        );
        std::fs::remove_dir_all(&own).unwrap();
        std::os::unix::fs::symlink(&players, &own).unwrap();
        let refused = run_checked(&job, &check).unwrap_err();
        assert!(refused.contains("refused"), "{refused}");
        assert_eq!(
            std::fs::read(players.join("x.fos")).unwrap(),
            b"the player's own save"
        );
        assert!(!players.join("x.fos.part").exists());
    }

    /// A link planted at the temporary name is not written through: it is replaced by a new
    /// file, and the file it led to keeps its bytes.
    #[test]
    fn a_link_planted_at_the_temporary_name_is_not_written_through() {
        let s = Scratch::new("part");
        let (_, own, never) = s.folders();
        let victim = s.0.join("victim.txt");
        std::fs::write(&victim, b"not nv-rs's").unwrap();
        std::os::unix::fs::symlink(&victim, own.join("y.fos.part")).unwrap();
        let check = |p: &Path| game_folders::refused(p, &never);
        assert_eq!(
            run_checked(&write(&own, "y.fos", b"the copy"), &check),
            Ok(Some("NV_SAVE_OUT: copied y.fos".to_string()))
        );
        assert_eq!(std::fs::read(&victim).unwrap(), b"not nv-rs's");
        assert_eq!(std::fs::read(own.join("y.fos")).unwrap(), b"the copy");
        assert!(std::fs::symlink_metadata(own.join("y.fos.part")).is_err());
    }

    /// A link planted at the save's own name is not written through either: the guard lets
    /// the write go (`game_folders`' own-name exception), and the final rename replaces the
    /// link with the new file, so the file it led to keeps its bytes.
    #[test]
    fn a_link_planted_at_the_saves_own_name_is_replaced_not_written_through() {
        let s = Scratch::new("own-name");
        let (_, own, never) = s.folders();
        let victim = s.0.join("victim.txt");
        std::fs::write(&victim, b"not nv-rs's").unwrap();
        std::os::unix::fs::symlink(&victim, own.join("y.fos")).unwrap();
        let check = |p: &Path| game_folders::refused(p, &never);
        assert_eq!(
            run_checked(&write(&own, "y.fos", b"the copy"), &check),
            Ok(Some("NV_SAVE_OUT: copied y.fos".to_string()))
        );
        assert_eq!(std::fs::read(&victim).unwrap(), b"not nv-rs's");
        let meta = std::fs::symlink_metadata(own.join("y.fos")).unwrap();
        assert!(meta.file_type().is_file(), "{meta:?}");
        assert_eq!(std::fs::read(own.join("y.fos")).unwrap(), b"the copy");
    }

    /// A deletion through a folder link made after the start is refused: the player's save
    /// the link leads to is still there. A link at the save's own name is not deleted, and
    /// neither is the file it leads to; a plain file is.
    #[test]
    fn a_delete_through_a_folder_link_made_after_the_start_is_refused() {
        let s = Scratch::new("delete");
        let (players, own, never) = s.folders();
        let check = |p: &Path| game_folders::refused(p, &never);
        let remove = |name: &str| Job::Remove {
            key: name.as_bytes().to_vec(),
            target: own.join(name),
            name: name.to_string(),
        };
        std::fs::write(own.join("plain.fos"), b"x").unwrap();
        assert_eq!(
            run_checked(&remove("plain.fos"), &check),
            Ok(Some("NV_SAVE_OUT: copied plain.fos (deleted)".to_string()))
        );
        assert!(!own.join("plain.fos").exists());
        let elsewhere = s.0.join("elsewhere.fos");
        std::fs::write(&elsewhere, b"kept").unwrap();
        std::os::unix::fs::symlink(&elsewhere, own.join("linked.fos")).unwrap();
        assert_eq!(run_checked(&remove("linked.fos"), &check), Ok(None));
        assert!(std::fs::symlink_metadata(own.join("linked.fos")).is_ok());
        assert_eq!(std::fs::read(&elsewhere).unwrap(), b"kept");
        std::fs::remove_dir_all(&own).unwrap();
        std::os::unix::fs::symlink(&players, &own).unwrap();
        let refused = run_checked(&remove("x.fos"), &check).unwrap_err();
        assert!(refused.contains("not deleted: refused"), "{refused}");
        assert_eq!(
            std::fs::read(players.join("x.fos")).unwrap(),
            b"the player's own save"
        );
    }

    /// A look at the player's folders that never answers refuses after the wait, saying it was
    /// a disk that did not answer (not a wrong save folder); one whose thread stopped says
    /// that; an answer is taken.
    #[test]
    fn a_look_that_never_answers_refuses_and_says_so() {
        let (send, receive) = std::sync::mpsc::channel();
        let wait = std::time::Duration::from_millis(50);
        assert_eq!(wait_for_look(Some(receive), wait), Err(LOOK_TOO_SLOW));
        drop(send);
        let words = plain_words(LOOK_TOO_SLOW, "usual".into());
        assert!(words.contains("a disk did not answer"), "{words}");
        assert!(!words.contains("must not write to"), "{words}");
        let (send, receive) = std::sync::mpsc::channel::<Option<Vec<Guarded>>>();
        drop(send);
        assert_eq!(wait_for_look(Some(receive), wait), Err(LOOK_STOPPED));
        assert!(wait_for_look(None, wait).is_err());
        let (send, receive) = std::sync::mpsc::channel();
        send.send(Some(vec![])).unwrap();
        assert_eq!(wait_for_look(Some(receive), wait), Ok(vec![]));
        assert_eq!(plain_words("a `..` in the path", "usual".into()), "usual");
    }

    /// Review of #630 (round 5): a look at the player's folders that did not answer refuses
    /// both the save folder and the settings file (play.sh always gives both), and the player
    /// is told once, not in two dialogs.
    #[test]
    fn a_look_without_an_answer_is_said_once_for_saves_and_settings() {
        let s = Scratch::new("said-once");
        let slow = |p: &Path| refused_by(Err(LOOK_TOO_SLOW), p);
        assert_eq!(save_dir_checked(s.0.join("own/Saves"), &slow), None);
        assert_eq!(
            prefs_file_checked(s.0.join("own/FalloutPrefs.ini"), &slow),
            None
        );
        let said: Vec<String> = WARNED
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .iter()
            .filter(|w| w.contains("NOT being kept this run"))
            .cloned()
            .collect();
        assert_eq!(said.len(), 1, "{said:?}");
        // A path the check allows is kept, and nothing more is said.
        let none = |_: &Path| None;
        assert_eq!(
            save_dir_checked(s.0.join("own/Saves"), &none),
            Some(s.0.join("own/Saves"))
        );
    }

    /// Review of #630 (round 3): the production path, as the game's copy-out runs it ([`run`]
    /// with the process's own look at the player's folders): a write into nv-rs's own folder
    /// goes through; once that folder is swapped for a link into a Proton prefix's saves, a
    /// write and a delete are refused and the player's save is untouched.
    #[test]
    fn the_production_check_refuses_a_write_and_a_delete_through_a_swapped_folder() {
        let s = Scratch::new("production");
        let players = s.0.join(
            "lib/steamapps/compatdata/22380/pfx/drive_c/users/steamuser/Documents/My Games/FalloutNV/Saves",
        );
        std::fs::create_dir_all(&players).unwrap();
        std::fs::write(players.join("x.fos"), b"the player's own save").unwrap();
        let own = s.0.join("own/Saves");
        std::fs::create_dir_all(&own).unwrap();
        assert_eq!(
            run(&write(&own, "first.fos", b"kept")),
            Ok(Some("NV_SAVE_OUT: copied first.fos".to_string()))
        );
        assert_eq!(std::fs::read(own.join("first.fos")).unwrap(), b"kept");
        std::fs::remove_dir_all(&own).unwrap();
        std::os::unix::fs::symlink(&players, &own).unwrap();
        let refused = run(&write(&own, "x.fos", b"nv-rs's copy")).unwrap_err();
        assert!(refused.contains("refused"), "{refused}");
        let refused = run(&Job::Remove {
            key: b"x.fos".to_vec(),
            target: own.join("x.fos"),
            name: "x.fos".into(),
        })
        .unwrap_err();
        assert!(refused.contains("not deleted: refused"), "{refused}");
        assert_eq!(
            std::fs::read(players.join("x.fos")).unwrap(),
            b"the player's own save"
        );
        assert!(!players.join("x.fos.part").exists());
        // Review of #630 (round 4): the refusals mid-run were said to the player, once.
        let warned: Vec<String> = WARNED
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .iter()
            .filter(|w| w.contains("NOT being kept from now on"))
            .cloned()
            .collect();
        assert_eq!(warned.len(), 1, "{warned:?}");
        // Review of #630 (round 4): the guard's LIST (from HOME, as prepare reads it) is in
        // use: the player's Documents saves have no Steam or Wine shape, so only the list can
        // refuse them; a scratch folder is allowed. Nothing is written.
        let home = game_folders::Home::from_process().expect("HOME is a full path");
        let documents = home.home.join("Documents/My Games/FalloutNV/Saves/x.fos");
        assert!(refused_here(&documents).is_some(), "{documents:?}");
        // (nv-rs's own folder is the link into the prefix by now: a folder beside it.)
        assert_eq!(refused_here(&s.0.join("beside/Saves/y.fos")), None);
    }

    /// Review of #630 (round 4): the game folder the port was started with is guarded, though
    /// the look at the player's folders did not find it (a copy given by hand): its `Data` and
    /// the folder holding it; a folder beside it is not.
    #[test]
    fn the_game_folder_started_with_is_guarded_unfound() {
        let s = Scratch::new("started");
        let data = s.0.join("game/Data");
        std::fs::create_dir_all(&data).unwrap();
        let in_game = s.0.join("game/Saves/x.fos");
        let in_data = data.join("x.fos");
        let beside = s.0.join("own/Saves/x.fos");
        assert_eq!(refused_here(&in_game), None);
        assert_eq!(refused_here(&in_data), None);
        prepare(&data);
        assert!(refused_here(&in_game).is_some());
        assert!(refused_here(&in_data).is_some());
        assert_eq!(refused_here(&beside), None);
    }

    /// Review of #630 (round 3): a look with no answer refuses every path; an answer is
    /// used; the first write waits a few seconds for it, not none and not forever.
    #[test]
    fn a_look_without_an_answer_refuses_every_path() {
        let s = Scratch::new("no-answer");
        let plain = s.0.join("own/Saves/x.fos");
        assert_eq!(refused_by(Err(LOOK_TOO_SLOW), &plain), Some(LOOK_TOO_SLOW));
        assert_eq!(refused_by(Err(LOOK_STOPPED), &plain), Some(LOOK_STOPPED));
        assert_eq!(refused_by(Ok(&[]), &plain), None);
        let never = [Guarded {
            root: s.0.join("own"),
            except: None,
            system: game_folders::System::this(),
        }];
        assert!(refused_by(Ok(&never), &plain).is_some());
        assert!(
            LOOK_WAIT >= std::time::Duration::from_secs(5),
            "{LOOK_WAIT:?}"
        );
        assert!(
            LOOK_WAIT <= std::time::Duration::from_secs(30),
            "{LOOK_WAIT:?}"
        );
    }

    /// Review of #630 (round 3): on Linux a save the game deletes is deleted from nv-rs's
    /// folder under the name its copy was written with (the game's key is lower case, the
    /// copy keeps the game's case, Linux compares names exactly), and not a file that differs
    /// from it only in case.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_deleted_save_goes_under_the_name_it_was_written_with() {
        let s = Scratch::new("case-delete");
        let dir = s.0.join("Saves");
        let mut e = Engine::new();
        let key = br"c:\scratch\my games\falloutnv\saves\save 3 x.fos".to_vec();
        super::put(&mut e, &key, b"FO3SAVEGAME");
        engine_platform::state_mut(&mut e.kernel.platform)
            .disk
            .entries
            .insert(
                key.clone(),
                engine_platform::files::Entry {
                    name: "Save 3 X.fos".into(),
                    short: None,
                    attributes: 0x20,
                    size: 11,
                    created: 0,
                    accessed: 0,
                    written: 0,
                },
            );
        let mut watch = Watch::default();
        assert_eq!(
            super::look(&e, &mut watch, Some(&dir), None),
            ["NV_SAVE_OUT: copied Save 3 X.fos".to_string()]
        );
        // Another file differing only in case (not the one written): left alone.
        std::fs::write(dir.join("SAVE 3 X.FOS"), b"another").unwrap();
        {
            let disk = &mut engine_platform::state_mut(&mut e.kernel.platform).disk;
            disk.files.remove(&key);
            disk.entries.remove(&key);
            disk.deleted.insert(key.clone());
            disk.gone(&key);
        }
        assert_eq!(
            super::look(&e, &mut watch, Some(&dir), None),
            ["NV_SAVE_OUT: copied Save 3 X.fos (deleted)".to_string()]
        );
        assert!(std::fs::symlink_metadata(dir.join("Save 3 X.fos")).is_err());
        assert_eq!(std::fs::read(dir.join("SAVE 3 X.FOS")).unwrap(), b"another");
    }

    /// Review of #630 (round 3): a copy an earlier run wrote (its name in the game's case) is
    /// found by the delete without case, when it is the only such plain file.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_copy_from_an_earlier_run_is_deleted_whatever_its_case() {
        let s = Scratch::new("case-earlier");
        let dir = s.0.join("Saves");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("Save 4 Y.fos"), b"x").unwrap();
        let never: Vec<Guarded> = vec![];
        let check = |p: &Path| game_folders::refused(p, &never);
        assert_eq!(
            run_checked(
                &Job::Remove {
                    key: b"save 4 y.fos".to_vec(),
                    target: dir.join("save 4 y.fos"),
                    name: "save 4 y.fos".into(),
                },
                &check
            ),
            Ok(Some(
                "NV_SAVE_OUT: copied Save 4 Y.fos (deleted)".to_string()
            ))
        );
        assert!(std::fs::symlink_metadata(dir.join("Save 4 Y.fos")).is_err());
    }
}
