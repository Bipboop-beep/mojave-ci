//! The environment family: `engine-fallout-env`'s shared engine glue (distant terrain, regions,
//! sky, SpeedTree and Havok), converted batch by batch.
//!
//! - [`havokstream`]: the Havok start-up, the Havok error handler, the file system object Havok
//!   opens streams through and the file stream reader and writer
//!   (`fallout_shared_havok/havokstream.rs`).
//! - [`loadedareabound`]: the loaded-area bound's destruction and warp helpers, and the
//!   `NiTMap`/`hkArray`/`BSSimpleArray` template bodies its hit map is made of
//!   (`fallout_shared_havok/loadedareabound.rs`).
//!
//! - [`trap`]: trigger contacts, queued events, phantom listeners and body-pair collectors.
//!
//! The functions run on the main thread (Havok start-up and the streams) and on the Havok and AI
//! threads (the error handler's reports during the physics step), so the row says
//! [`Threads::Both`]. They are integer, pointer and memory work: no float is computed here.

use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::AbiFn;

pub mod arrows;
pub mod balance;
pub mod blend;
pub mod cast;
pub mod collision;
pub mod havokstream;
pub mod impact;
pub mod loadedareabound;
pub mod material;
pub mod picker;
pub mod shape;
pub mod trap;
pub mod vector;
pub mod velocity;
pub mod view;
pub mod water;
pub mod water_listener;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(57);

/// `NV_TYPED=env:off` turns it off. On by default, proved by its differential tests and review.
pub static ENV: Family = Family {
    name: "env",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// The family's functions, by exe address: each file's list.
fn funcs() -> Vec<(u32, AbiFn)> {
    havokstream::funcs()
        .into_iter()
        .chain(arrows::funcs())
        .chain(balance::funcs())
        .chain(blend::funcs())
        .chain(cast::funcs())
        .chain(collision::funcs())
        .chain(impact::funcs())
        .chain(loadedareabound::funcs())
        .chain(material::funcs())
        .chain(picker::funcs())
        .chain(shape::funcs())
        .chain(trap::funcs())
        .chain(vector::funcs())
        .chain(velocity::funcs())
        .chain(view::funcs())
        .chain(water::funcs())
        .chain(water_listener::funcs())
        .collect()
}
