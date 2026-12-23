//! nv-trace's portable parts: the record format both recorders write ([`format`]), the
//! function lists ([`list`]), the trace diff ([`diff`]), the path checks of the player-folder
//! guard ([`guard`]), the key script ([`keys`]), one run's answers for the other ([`replay`])
//! and the comparison by context ([`context`]). No external crates, no platform code, so all of
//! it is unit-tested on any host.

pub mod context;
pub mod d3d;
pub mod diff;
pub mod dump;
pub mod exceptions;
pub mod format;
pub mod genlist;
pub mod guard;
pub mod keys;
pub mod list;
pub mod replay;
