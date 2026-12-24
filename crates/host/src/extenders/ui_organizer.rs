//! UI Organizer built in (`crates/uio`, the feature `uio`): its row, which sets a flag the crate
//! reads.

use crate::fixes::Fix;
use engine::prelude::*;

/// UI Organizer built in (`crates/uio`, parts 1 and 2): its lists (`Data\uio\supported.txt` and
/// `Data\uio\public\*.txt`) put UI mods' additions into the menus, in memory, and every menu file
/// is read through UIO's reader and parsed by its own XML parser. It changes how every menu file
/// is read, so it is a row; on in `fixes` (with JIP, which UI mods need), off in vanilla. The row
/// sets a flag; `uio::install` (after JIP, in [`super::install`]) puts its seams in.
pub const UIO: Fix = Fix {
    name: "UI Organizer built in",
    env: "NV_UIO",
    addresses: &[],
    summary: "UI Organizer built in: UI mods' HUD and menu additions (their Data\\uio lists) are put into the menus, as with the UIO plugin",
    install: install_uio,
};

fn install_uio(e: &mut Engine) {
    uio::set_on(e, true);
}
