//! The main family (`NV_TYPED=main`): the game's entry point and the start-up and shut-down around
//! it, from the game's main unit (`fallout/misc` in the Xbox PDB). `main` (`WinMain`, `0086a850`) opens the logs, makes
//! the window and the `Main` object, initialises the renderer, the shaders and the world, runs the
//! message loop and shuts everything down in reverse; the family also has the pieces it drives:
//! the `MessageBox` wrapper and the warning menu callback, the renderer's callback arrays and
//! off-screen frame guards, the shader timer and shader set-up, the small global setters and
//! getters, the `Main` object's constructor with the task queues it builds, the `TES` and scene
//! graph start-up, and the per-frame idle update (`0086e650`) with its rendering half
//! (`0086ff70`).
//!
//! Stage 1: the objects stay in guest memory where the game made them. Each function stays
//! registered at its exe address; a call inside the family is a `typed_call!`, and the
//! overridable functions of the unit (`0086ba60`, `0086bae0`, `0086c600`, `0086e650`,
//! `0086ff70`) are called with `e.call`.
//!
//! **Threads and floats.** The unit runs on the main thread, and the message-box wrapper and the
//! shader timer can be reached from the game's other threads too, so the family says
//! [`Threads::Both`]. The only float maths (the shader timer's products and quotient, and the
//! idle update's accumulated seconds) is done in `f64` locals and rounded once where the exe
//! stores a float ([`crate::native::to_float`]); every other float is moved, never computed.

use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::AbiFn;

pub mod activate_pick;
pub mod app_memory;
pub mod components;
pub mod debug_text_texture;
pub mod destroy;
pub mod fields;
pub mod lifecycle;
pub mod main_p2;
pub mod messages;
pub mod methods;
pub mod misc_018;
pub mod operations;
pub mod reconstruct_maps;
pub mod records;
pub mod resource_management;
pub mod script_profiler;
pub mod script_task;
pub mod task_pump;
pub mod unit;
pub mod unplaced_a_012;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(56);

/// `NV_TYPED=main:off` turns it off. On by default, proved by its differential tests and review.
pub static MAIN: Family = Family {
    name: "main",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// The family's functions, by exe address.
fn funcs() -> Vec<(u32, AbiFn)> {
    let mut funcs = unit::funcs();
    funcs.extend(main_p2::funcs());
    funcs.extend(messages::funcs());
    funcs.extend(misc_018::funcs());
    funcs.extend(destroy::funcs());
    funcs.extend(fields::funcs());
    funcs.extend(lifecycle::funcs());
    funcs.extend(methods::funcs());
    funcs.extend(operations::funcs());
    funcs.extend(components::funcs());
    funcs.extend(records::funcs());
    funcs.extend(resource_management::funcs());
    funcs.extend(unplaced_a_012::funcs());
    funcs.extend(activate_pick::funcs());
    funcs.extend(app_memory::funcs());
    funcs.extend(debug_text_texture::funcs());
    funcs.extend(reconstruct_maps::funcs());
    funcs.extend(script_profiler::funcs());
    funcs.extend(script_task::funcs());
    funcs.extend(task_pump::funcs());
    funcs
}
