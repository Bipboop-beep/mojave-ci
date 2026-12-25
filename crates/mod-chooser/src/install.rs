//! Archive inspection, confirmation summary, and guarded installation flow.

use std::io::BufRead;
use std::path::Path;
use std::time::Instant;

use fomod::config::{parse_config, parse_info};
use fomod::install::Session;
use fomod::layout::{layout, Layout, Listing};
use mod_archive::{Entry, Limits, Problem};
use mod_install::installs::{self, Record};

use crate::disk::{full_path, no_room, room_limits, spare_for};
use crate::facts::facts;
use crate::steps::ask_steps;
#[cfg(test)]
use crate::tests;
use crate::ui::{ask, say, size_text, Out};
use crate::{is_yes, Places, PROGRESS_EVERY};

/// What an install puts where: (path in the archive, path in the mod's folder).
pub(crate) type Wanted = Vec<(String, String)>;

/// Installs `archive`: the right flow for what it holds.
pub(crate) fn install_flow(
    input: &mut dyn BufRead,
    out: Out,
    places: &Places,
    archive: &Path,
) -> std::io::Result<()> {
    let file_name = archive
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    say(out, &format!("\n{file_name}"))?;
    let entries = match mod_archive::list(archive) {
        Ok(e) => e,
        Err(e) => return say(out, &e.player_text()),
    };
    let listing: Vec<String> = entries.iter().map(|e| e.path.clone()).collect();
    let found = match layout(&listing) {
        Ok(l) => l,
        Err(e) => return say(out, &format!("This mod can't be installed: {e}.")),
    };
    let stem = Path::new(&file_name)
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let read_info = |info: &Option<String>| {
        info.as_deref()
            .and_then(|path| mod_archive::read(archive, path).ok().flatten())
            .map(|bytes| parse_info(&bytes))
            .unwrap_or_default()
    };
    match found {
        Layout::Installer {
            prefix,
            config,
            info,
        } => {
            let info = read_info(&info);
            let bytes = match mod_archive::read(archive, &config) {
                Ok(Some(b)) => b,
                Ok(None) => return say(out, "The installer file could not be found in it."),
                Err(e) => return say(out, &e.player_text()),
            };
            let config = match parse_config(&bytes) {
                Ok(c) => c,
                Err(e) => return say(out, &format!("This mod's installer can't be read: {e}.")),
            };
            let name = first_of(&[&info.name, &config.name, &stem]);
            let facts = match facts(places) {
                Ok(f) => f,
                // No full stop: the reason ends with a path on a line of its own.
                Err(why) => return say(out, &format!("This mod can't be installed: {why}")),
            };
            let mut session = match Session::new(&config, &facts) {
                Ok(s) => s,
                Err(why) => return say(out, &format!("This mod can't be installed: {why}.")),
            };
            say(out, &format!("{name} {}", info.version))?;
            if !info.author.is_empty() {
                say(out, &format!("by {}", info.author))?;
            }
            let Some((wanted, choices, limits)) = ask_steps(
                input,
                out,
                places,
                &mut session,
                &entries,
                &listing,
                &prefix,
            )?
            else {
                return Ok(());
            };
            let record = Record {
                name: name.clone(),
                version: info.version.clone(),
                author: info.author.clone(),
                choices,
                ..Record::default()
            };
            install(out, places, archive, &name, wanted, record, limits)
        }
        Layout::Script { data, .. } => {
            say(
                out,
                "This mod's installer is a small program (script.cs). nv-rs does not run programs that come with a download.",
            )?;
            match data {
                Some(data) => plain_flow(input, out, places, archive, &entries, &data, &stem),
                None => say(
                    out,
                    "It has no files laid out as in the game's Data folder either. Install it with a mod manager and copy the result into the mods folder instead.",
                ),
            }
        }
        Layout::Plain { data, info } => {
            let info = read_info(&info);
            let name = first_of(&[&info.name, &stem]);
            plain_flow(input, out, places, archive, &entries, &data, &name)
        }
        Layout::Unknown => say(
            out,
            "nv-rs can't tell how to install this: it has no installer and no files laid out as in the game's Data folder (.esp, .esm, .bsa, Meshes, Textures...).",
        ),
    }
}

fn first_of(names: &[&str]) -> String {
    names
        .iter()
        .find(|n| !n.trim().is_empty())
        .map_or_else(|| "Mod".to_owned(), |n| n.trim().to_owned())
}

/// What the player said to the summary before installing.
pub(crate) enum Confirm {
    Yes(Limits),
    Back,
    Stop,
    /// Refused (no room on the drive): already said.
    Refused,
}

/// The summary before installing (the files, their unpacked size, the room on the drive) and the
/// question: yes installs; with `can_go_back`, Enter alone (or anything else) goes back to the
/// choices and q stops, else anything but yes leaves it.
pub(crate) fn confirm(
    input: &mut dyn BufRead,
    out: Out,
    places: &Places,
    entries: &[Entry],
    wanted: &Wanted,
    can_go_back: bool,
) -> std::io::Result<Confirm> {
    let (files, bytes) = mod_archive::wanted_size(entries, wanted);
    let free = (places.room)(&places.installs);
    let room = match free {
        Some(f) => format!("Free on the drive: {}.", size_text(f)),
        None => "How much room is free on the drive could not be read.".to_owned(),
    };
    say(
        out,
        &format!(
            "\n{files} files will be installed: {} unpacked. {room}",
            size_text(bytes)
        ),
    )?;
    let limits = match room_limits(bytes, files, free) {
        Ok(l) => l,
        Err(why) => {
            say(
                out,
                &format!(
                    "{why}\nNothing was installed. Free some space on the drive, then try again."
                ),
            )?;
            return Ok(Confirm::Refused);
        }
    };
    let question = if can_go_back {
        "Type yes and press Enter to install it.\nPress Enter alone to go back to the choices, or type q to stop."
    } else {
        "Type yes and press Enter to install it, or just press Enter to leave it."
    };
    Ok(match ask(input, out, question)? {
        None => Confirm::Stop,
        Some(a) if is_yes(&a) => Confirm::Yes(limits),
        Some(a) if !can_go_back || a.eq_ignore_ascii_case("q") => Confirm::Stop,
        Some(a) if a.is_empty() => Confirm::Back,
        Some(a) => {
            say(
                out,
                &format!("\"{a}\" is not yes or q: back to the choices."),
            )?;
            Confirm::Back
        }
    })
}

/// An archive without an installer: its files from `data` down, as they are, after a yes.
fn plain_flow(
    input: &mut dyn BufRead,
    out: Out,
    places: &Places,
    archive: &Path,
    entries: &[Entry],
    data: &str,
    name: &str,
) -> std::io::Result<()> {
    let listing: Vec<String> = entries.iter().map(|e| e.path.clone()).collect();
    let index = match Listing::new(&listing) {
        Ok(l) => l,
        Err(e) => return say(out, &format!("This mod can't be installed: {e}.")),
    };
    let wanted: Wanted = index
        .under(data)
        .into_iter()
        .map(|(rest, given)| (given.to_owned(), rest))
        .collect();
    say(
        out,
        &format!("{name} has no installer: its files are installed as they are laid out."),
    )?;
    match confirm(input, out, places, entries, &wanted, false)? {
        Confirm::Yes(limits) => {
            let record = Record {
                name: name.to_owned(),
                ..Record::default()
            };
            install(out, places, archive, name, wanted, record, limits)
        }
        Confirm::Refused => Ok(()),
        Confirm::Back | Confirm::Stop => say(out, "Left as it is: nothing was installed."),
    }
}

/// Unpacks into a staging folder beside the installed ones (cleared on a failure), with a progress
/// line about once a second; writes the record and gives the folder its place; keeps the archive
/// in `installed archives`. Every change through `mod-install`'s guarded functions.
fn install(
    out: Out,
    places: &Places,
    archive: &Path,
    name: &str,
    wanted: Wanted,
    mut record: Record,
    limits: Limits,
) -> std::io::Result<()> {
    let folder = match installs::next_folder(&places.installs, name) {
        Ok(f) => f,
        Err(e) => {
            return say(
                out,
                &format!("Nothing was installed: the mod installs folder could not be read: {e}"),
            )
        }
    };
    let staging = match installs::make_staging(&places.installs, &folder, &places.game) {
        Ok(s) => s,
        Err(e) => {
            return say(
                out,
                &format!("Nothing was installed: a folder for it could not be made: {e}"),
            )
        }
    };
    let discard = |out: Out| -> std::io::Result<()> {
        if let Err(e) = installs::discard_staging(&places.installs, &staging, &places.game) {
            say(
                out,
                &format!(
                    "(Its unpacked files could not all be cleared: {e}. They are cleared the next time this starts.)"
                ),
            )?;
        }
        Ok(())
    };
    let file_name = archive
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    say(
        out,
        &format!(
            "\nInstalling {name}. A large mod can take several minutes: please don't close this window until it says it is done."
        ),
    )?;
    out.flush()?;
    let mut last: Option<Instant> = None;
    let mut all_written = false;
    // When making sure of the files on the disk began, and whether that was said.
    let mut saving: Option<(Instant, bool)> = None;
    let mut report = |p: mod_archive::Progress| {
        #[cfg(test)]
        tests::on_progress(&staging, p);
        let due = last.map_or(true, |t| t.elapsed() >= PROGRESS_EVERY);
        if p.saving > 0 {
            // Said only when it lasts over a second, then about once a second.
            let (since, said) = saving.get_or_insert((Instant::now(), false));
            if since.elapsed() >= PROGRESS_EVERY && (!*said || due) {
                if !*said {
                    let _ = writeln!(out, "Making sure the files are saved on the disk...");
                    *said = true;
                }
                last = Some(Instant::now());
                let _ = writeln!(out, "  {} of {} files saved", p.saved, p.saving);
                let _ = out.flush();
            }
            return;
        }
        let last_file = p.files == p.files_total && !all_written;
        if due || last_file {
            all_written |= p.files == p.files_total;
            last = Some(Instant::now());
            // A solid 7z decodes the options not chosen on its way to the chosen ones.
            let past = if p.read > 0 {
                format!(" (and {} of other files read through)", size_text(p.read))
            } else {
                String::new()
            };
            let _ = writeln!(
                out,
                "  {} of {} files, {} of {}{past}",
                p.files,
                p.files_total,
                size_text(p.bytes),
                size_text(p.bytes_total)
            );
            let _ = out.flush();
        }
    };
    let extracted = mod_archive::extract_with(archive, &wanted, &staging, limits, &mut report);
    let done = match extracted {
        Ok(done) => done,
        Err(e) => {
            discard(out)?;
            // "No room" only for the drive really filling up while writing: the written total
            // was checked against the room before the yes, and decoding writes nothing.
            if e.problem == Problem::NoRoom {
                let (files, bytes) = {
                    let listed = mod_archive::list(archive).unwrap_or_default();
                    mod_archive::wanted_size(&listed, &wanted)
                };
                let free = (places.room)(&places.installs).unwrap_or(0);
                return say(
                    out,
                    &format!(
                        "Nothing was installed.\n{}\nFree some space on the drive, then try again.",
                        no_room(bytes, spare_for(files), free)
                    ),
                );
            }
            return say(out, &format!("Nothing was installed.\n{}", e.player_text()));
        }
    };
    // Every file it wrote still there (another program could have removed one): the record lists
    // only what the folder really holds.
    if let Some(gone) = done
        .written
        .iter()
        .find(|p| !std::fs::symlink_metadata(p).is_ok_and(|m| m.is_file()))
    {
        discard(out)?;
        return say(
            out,
            &format!(
                "Nothing was installed: a file it had unpacked is gone (did another program remove it?):\n{}",
                full_path(gone).display()
            ),
        );
    }
    record.archive = file_name;
    record.archive_size = std::fs::metadata(archive).map_or(0, |m| m.len());
    record.files = wanted.iter().map(|(_, d)| d.replace('\\', "/")).collect();
    if let Err(e) = installs::finish(&places.installs, &staging, &folder, &record, &places.game) {
        discard(out)?;
        return say(out, &format!("Nothing was installed: {e}"));
    }
    say(
        out,
        &format!(
            "Installed {name} ({} files). It is used the next time you {}.",
            done.written.len(),
            places.play_with_mods
        ),
    )?;
    match installs::keep_archive(&places.loose, archive, &places.game) {
        Ok(kept) => {
            say(out, "The archive was moved to:")?;
            writeln!(out, "{}", kept.display())?;
        }
        Err(e) => say(
            out,
            &format!(
                "(The archive could not be moved to \"{}\" in the mods folder: {e}. You can move or delete it yourself.)",
                installs::KEPT
            ),
        )?,
    }
    Ok(())
}
