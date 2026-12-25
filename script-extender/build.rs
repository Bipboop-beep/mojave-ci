//! Builds the small 32-bit helper DLL (`nt/nt.c`) that the program carries, and names this build
//! for the file in which the program keeps what it has worked out (`src/bridge/x86.rs`).

use std::env;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::process::Command;

fn main() {
    for path in ["build.rs", "nt", "src"] {
        println!("cargo:rerun-if-changed={path}");
    }
    let is = |name: &str, value: &str| env::var(name).as_deref() == Ok(value);
    if !(is("CARGO_CFG_TARGET_OS", "linux") && is("CARGO_CFG_TARGET_ARCH", "x86_64")) {
        return;
    }
    let out = env::var("OUT_DIR").expect("OUT_DIR");
    let library = format!("{out}/libhost.a");
    run(
        "i686-w64-mingw32-dlltool",
        &["-d", "nt/host.def", "-l", &library],
    );
    // No C library and no SSE: the engine's threads call this code with their own registers in use.
    // The entry's name keeps its `@12` inside the file only (`--kill-at`).
    run(
        "i686-w64-mingw32-gcc",
        &[
            "-shared",
            // No symbols: they hold the build folder's path.
            "-s",
            "-O1",
            "-fno-builtin",
            "-fno-stack-protector",
            "-mno-sse",
            "-fno-asynchronous-unwind-tables",
            "-fno-omit-frame-pointer",
            "-nostdlib",
            "-w",
            "-o",
            &format!("{out}/nt.dll"),
            "nt/nt.c",
            &library,
            "-Wl,-e,_entry@12",
            "-Wl,--kill-at",
            // The same file from the same source every time.
            "-Wl,--no-insert-timestamp",
        ],
    );
    // The tables without their comment lines: a program holds the numbers only.
    for entry in fs::read_dir("src/tables").expect("src/tables") {
        let file = entry.expect("a table").path();
        let text = fs::read_to_string(&file).expect("a table");
        let rows: String = text
            .split_inclusive('\n')
            .filter(|line| !line.starts_with('#'))
            .collect();
        let name = file.file_name().expect("a table's name");
        fs::write(Path::new(&out).join(name), rows).expect("a table in OUT_DIR");
    }
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    let mut files: Vec<_> = ["src/tables", "src/bridge"]
        .iter()
        .flat_map(|folder| fs::read_dir(folder).expect("the crate's own folder"))
        .map(|entry| entry.expect("a file of the crate").path())
        .collect();
    files.sort();
    for file in files {
        fs::read(&file)
            .expect("a file of the crate")
            .hash(&mut hash);
    }
    println!(
        "cargo:rustc-env=SCRIPT_EXTENDER_BUILD={:016x}",
        hash.finish()
    );
}

fn run(tool: &str, args: &[&str]) {
    match Command::new(tool).args(args).status() {
        Ok(status) if status.success() => {}
        Ok(status) => panic!(
            "{tool} failed on {} ({status})",
            Path::new("nt/nt.c").display()
        ),
        Err(error) => panic!(
            "{tool} could not be started ({error}). It builds the 32-bit helper of the script \
             extender mode: install mingw-w64-gcc (Arch), gcc-mingw-w64-i686 (Debian, Ubuntu) or \
             mingw32-gcc (Fedora)."
        ),
    }
}
