//! The dead-light fix runs before a lighting property reuses its cached passes.
//! The render family handles the standard and decal properties. When the fix is
//! enabled, install the guarded decal entry even if the Bethesda core family is off.
//! The remaining property gets a wrapper that performs the same sweep.

use engine_core::{entry, Engine, Ptr};
use engine_typed::lights::dead;
use engine_typed::render::decal;
use engine_typed::wrapped::run_00c048b0::lighting_render_passes;

/// Enable the guard and install the two entries that need it.
pub fn install(e: &mut Engine) {
    dead::set_guard(e, true);
    let (at, f) =
        entry!(0x00bb_4740, decal::decal_passes(Ptr, u32, u32, u32, u32, u32, u32) -> u32);
    e.register(at, f);
    let (at, f) = entry!(0x00c0_58f0, passes_00c058f0(Ptr, u32, u32, u32, u32, u32, u32) -> u32);
    e.register(at, f);
}

/// `00c058f0` with the sweep first (its first word is the geometry).
#[allow(clippy::too_many_arguments)]
fn passes_00c058f0(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    render_mode: u32,
    unused_3: u32,
    kind: u32,
    accumulator: u32,
    unused_6: u32,
) -> u32 {
    dead::sweep(e, this.addr(), geometry);
    lighting_render_passes(
        e,
        this,
        geometry,
        render_mode,
        unused_3,
        kind,
        accumulator,
        unused_6,
    )
}
