//! Source checks run on every contribution, with Python as for scripts/check.
//! Keep the small cases beside the readers so contributors can run them without Cargo.
use std::{path::Path, process::Command};

fn check(script: &str) {
    let output = Command::new(if cfg!(windows) { "python" } else { "python3" })
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .args(["-B", script])
        .output()
        .expect("run the mod support check with Python 3");
    assert!(
        output.status.success(),
        "{script}\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn the_checks_reject_broken_examples() {
    check("crates/nvinspect/tests/mod_support/examples.py");
}

#[test]
fn families_collect_the_marked_addresses() {
    check("crates/nvinspect/tests/mod_support/registration.py");
}

#[test]
fn game_calls_reach_replacements() {
    check("crates/nvinspect/tests/mod_support/calls.py");
}

#[test]
fn ignored_calls_do_not_grow() {
    check("research/mod-support/permissions.py");
}
