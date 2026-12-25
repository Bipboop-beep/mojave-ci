//! The start-up's order of the rows.

/// The choice's rows go in first, then the full-screen and launcher entries (every preset). A
/// textual check of `crate::install_rows` (running it needs FalloutNV.exe's tables), and
/// `Host::start_with` calls it.
#[test]
fn the_rows_go_in_before_what_every_preset_has() {
    let text = include_str!("lib.rs");
    let body = text
        .split("pub(crate) fn install_rows(")
        .nth(1)
        .and_then(|rest| rest.split("\n}\n").next())
        .expect("install_rows in lib.rs");
    let at = |call: &str| {
        body.find(call)
            .unwrap_or_else(|| panic!("{call} in install_rows"))
    };
    let order = [
        at("fixes::install(engine, choice)"),
        // In every preset, as statements of their own (a commented-out call is no call): full
        // screen taken as the borderless window, and the launcher check that names the card
        // (without it New Game hangs after the intro on another card, issue #935).
        at("\n    full_screen::install(engine);\n"),
        // (The last statement: the body is cut before the line break after it.)
        at("\n    launcher::install(engine);"),
    ];
    assert!(order.windows(2).all(|w| w[0] < w[1]), "{order:?}");
    let start_with = text
        .split("pub fn start_with(")
        .nth(1)
        .expect("Host::start_with");
    let (before, _) = start_with
        .split_once("install_rows(&mut engine, choice);")
        .expect("install_rows in Host::start_with");
    assert!(
        !before.contains("fixes::install("),
        "fixes::install before the ordered start-up"
    );
}
