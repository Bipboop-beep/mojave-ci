use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// The object whose fields `004bc450`, `004bc480` and `004bc4a0`
    /// change (its class is not identified; callers include the
    /// navmesh and obstacle drawing and `InitSceneGraph`). Only the touched
    /// fields are declared; the size is not known.
    pub struct SceneObject: 0x88 {
        /// Three dwords (a 3-float vector) at `+0x28`.
        0x28 vector: u32,
        /// A counter bumped by `004bc480`.
        0x44 counter: u32,
        /// A byte set by `004bc4a0`.
        0x84 flag: u8,
    }
}

/// The `uGridsToLoad:General` setting (`Setting` object).
const SETTING_GRIDS_TO_LOAD: u32 = 0x011c_63cc;
/// Returns a pointer to the unsigned value of a `Setting` in `ECX`.
const SETTING_VALUE_UINT: u32 = 0x0043_d4d0;
/// Sets the unsigned value of a `Setting` in `ECX` (one argument).
const SETTING_SET_UINT: u32 = 0x0045_ce80;

// Typed from 004bc450
/// Copies the three dwords at `source` to `this + 0x28` and bumps the
/// counter (`fn_004bc480`).
pub fn fn_004bc450(e: &mut Engine, this: Ptr<SceneObject>, source: Ptr) {
    let words = [
        e.mem.u32(source.addr()),
        e.mem.u32(source.addr() + 4),
        e.mem.u32(source.addr() + 8),
    ];
    let target = this.addr() + 0x28;
    for (index, word) in words.into_iter().enumerate() {
        e.mem.set_u32(target + 4 * index as u32, word);
    }
    typed_call!(
        crate::forms::FAMILY,
        0x004b_c480,
        crate::forms::lifecycle::set_counter(e, crate::word_as(this), crate::word_as(1u32))
    );
}

/// The `uGridsToLoad` value, through the pointer the setting hands out.
fn grids_to_load(e: &mut Engine) -> u32 {
    let value = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(SETTING_GRIDS_TO_LOAD))
    )
    .into_ret()
    .ptr::<()>();
    e.mem.u32(value.addr())
}

fn set_grids_to_load(e: &mut Engine, value: u32) {
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_ce80,
        crate::game_update::tes_settings::set_word_4_through(
            e,
            crate::word_as(SETTING_GRIDS_TO_LOAD),
            crate::word_as(value)
        )
    );
}

// Typed from 004bc4c0
/// Forces the `uGridsToLoad` setting to a valid value: at least 5, and odd
/// (an even value is raised by one).
///
/// The code keeps a local flag that is always 0, so the branch for a set flag
/// (a minimum of 3 instead of 5) never runs; it is kept because the
/// build does not fold it. Each test reads the setting again.
pub fn fn_004bc4c0(e: &mut Engine) {
    let flag = false;
    if flag && grids_to_load(e) < 3 {
        set_grids_to_load(e, 3);
        return;
    }
    let least = 5;
    if !flag && grids_to_load(e) < least {
        set_grids_to_load(e, least);
        return;
    }
    let value = grids_to_load(e);
    if value & 1 == 0 {
        let value = grids_to_load(e);
        set_grids_to_load(e, value.wrapping_add(1));
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004b_c450, fn_004bc450(Ptr<SceneObject>, Ptr)),
        entry!(0x004b_c4c0, fn_004bc4c0()),
    ]
}
