//! A listing of 32-bit code, made by objdump (binutils): `x86.rs` reads from it how many words a
//! function takes that no table knows.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

/// The objdump to use and the folder for its input files.
#[derive(Clone, Debug)]
pub struct Lister {
    pub objdump: PathBuf,
    pub folder: PathBuf,
}

/// Removes the files that a run left behind which was ended while objdump read them.
fn remove_left_over(folder: &Path) {
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let name = entry.file_name();
        let process = name
            .to_str()
            .and_then(|n| n.strip_prefix("listing-")?.strip_suffix(".bin"))
            .and_then(|n| n.split_once('-')?.0.parse::<u32>().ok());
        if process.is_some_and(|id| !Path::new("/proc").join(id.to_string()).exists()) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

impl Lister {
    /// `/usr/bin/objdump`, else the first in `PATH` that lies in none of `not_in` (the game's
    /// folder and MCI's own). Its answer for a few known instructions must be the one that the
    /// reader of the listing knows.
    pub fn find(folder: &Path, not_in: &[&Path]) -> Result<Lister, String> {
        const WHAT_TO_DO: &str = "the experimental script extender mode needs objdump: install \
                                  your system's package \"binutils\"";
        let path = std::env::var_os("PATH").unwrap_or_default();
        let objdump = std::iter::once(PathBuf::from("/usr/bin"))
            .chain(std::env::split_paths(&path))
            .filter(|dir| dir.is_absolute() && !not_in.iter().any(|bad| dir.starts_with(bad)))
            .map(|dir| dir.join("objdump"))
            .find(|file| file.is_file())
            .ok_or_else(|| format!("{WHAT_TO_DO} (none was found)"))?;
        remove_left_over(folder);
        let lister = Lister {
            objdump,
            folder: folder.to_path_buf(),
        };
        let code = [
            0x51, 0x8b, 0x45, 0x08, 0xff, 0x25, 0x78, 0x56, 0x34, 0x12, 0xc2, 0x08, 0x00,
        ];
        let known = [
            "push ecx",
            "mov eax,DWORD PTR [ebp+0x8]",
            "jmp DWORD PTR ds:0x12345678",
            "ret 0x8",
        ];
        let lines = lister.list(&code, 0x0040_1000)?;
        if lines != known {
            return Err(format!(
                "{WHAT_TO_DO} ({} does not list 32-bit x86 code as GNU binutils does)",
                lister.objdump.display()
            ));
        }
        Ok(lister)
    }

    /// The instructions of `code`, which lies at `from`, one a line; never an empty list.
    pub fn list(&self, code: &[u8], from: u32) -> Result<Vec<String>, String> {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let number = COUNT.fetch_add(1, Ordering::Relaxed);
        let file = self
            .folder
            .join(format!("listing-{}-{number}.bin", std::process::id()));
        let failed = |why: std::io::Error| format!("{}: {why}", file.display());
        // One left by a run that ended early; a new file only, so a link there is never followed.
        let _ = std::fs::remove_file(&file);
        let written = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&file)
            .and_then(|mut f| f.write_all(code));
        let output = written.map_err(failed).and_then(|()| {
            Command::new(&self.objdump)
                .env("LC_ALL", "C")
                .args(["-D", "-b", "binary", "-m", "i386", "-M", "intel"])
                .args([
                    "--no-show-raw-insn",
                    &format!("--adjust-vma={from:#x}"),
                    "--",
                ])
                .arg(&file)
                .stdin(Stdio::null())
                .output()
                .map_err(|why| format!("{}: {why}", self.objdump.display()))
        });
        let _ = std::fs::remove_file(&file);
        let lines: Vec<String> = String::from_utf8_lossy(&output?.stdout)
            .lines()
            .filter_map(|line| {
                let (address, instruction) = line.trim().split_once(":\t")?;
                u32::from_str_radix(address, 16).ok()?;
                Some(instruction.split_whitespace().collect::<Vec<_>>().join(" "))
            })
            .collect();
        if lines.is_empty() {
            return Err(format!(
                "{} listed nothing for the code at {from:08x}",
                self.objdump.display()
            ));
        }
        Ok(lines)
    }
}
