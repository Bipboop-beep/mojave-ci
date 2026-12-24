//! The start-up's order of the rows and the plugins a build has.

/// The rows go in before the plugins a build has (`extenders::install`, which has their own
/// order): a row may set a flag a plugin reads as it installs, and the plugins' wraps go over
/// the rows; the full-screen and launcher entries (every preset) are among the rows. A textual
/// check of `crate::install_rows_and_extenders` (running it needs FalloutNV.exe's tables), and
/// `Host::start_with` calls it.
#[test]
fn the_rows_go_in_before_the_extenders() {
    let text = include_str!("lib.rs");
    let body = text
        .split("pub(crate) fn install_rows_and_extenders(")
        .nth(1)
        .and_then(|rest| rest.split("\n}\n").next())
        .expect("install_rows_and_extenders in lib.rs");
    let at = |call: &str| {
        body.find(call)
            .unwrap_or_else(|| panic!("{call} in install_rows_and_extenders"))
    };
    let order = [
        at("fixes::install(engine, choice)"),
        // In every preset, as statements of their own (a commented-out call is no call): full
        // screen taken as the borderless window, and the launcher check that names the card
        // (without it New Game hangs after the intro on another card, issue #935).
        at("\n    full_screen::install(engine);\n"),
        at("\n    launcher::install(engine);\n"),
        // (The last statement: the body is cut before the line break after it.)
        at("\n    extenders::install(engine);"),
    ];
    assert!(order.windows(2).all(|w| w[0] < w[1]), "{order:?}");
    let start_with = text
        .split("pub fn start_with(")
        .nth(1)
        .expect("Host::start_with");
    assert!(start_with.contains("install_rows_and_extenders(&mut engine, choice);"));
    for call in ["fixes::install(", "extenders::install("] {
        assert!(
            !start_with
                .split("install_rows_and_extenders(&mut engine, choice);")
                .next()
                .unwrap()
                .contains(call),
            "{call} before the ordered start-up"
        );
    }
}
