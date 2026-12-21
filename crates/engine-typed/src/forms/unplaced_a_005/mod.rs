//! Native conversions for batch `unplaced-a-005` (`00507780` to `005f8c70`, 95 functions).
//!
//! Organized into five cohesive submodules:
//! - [`weapons`]: weapon accessors, `TESObjectWEAP::Copy`/`Compare`, and float setters (26 functions)
//! - [`lighting_zone`]: `BGSEncounterZone` save/load/revert and `BGSLightingTemplate` (14 functions)
//! - [`inventory`]: `TESObjectREFR` inventory and container helpers (13 functions)
//! - [`recipes_ragdoll`]: `TESRecipe`, `BGSRagdoll`, and `BSSimpleArray` helpers (16 functions)
//! - [`creature_notes_misc`]: `NiTMapBase`, Havok shapes, TLS/list/script helpers, animation notes,
//!   actor-value thunks, and `TESCreature` helpers (26 functions)

pub mod creature_notes_misc;
pub mod inventory;
pub mod lighting_zone;
pub mod recipes_ragdoll;
pub mod weapons;

use engine_core::AbiFn;

pub fn funcs() -> Vec<(u32, AbiFn)> {
    let mut all = Vec::with_capacity(95);
    all.extend(weapons::funcs());
    all.extend(lighting_zone::funcs());
    all.extend(inventory::funcs());
    all.extend(recipes_ragdoll::funcs());
    all.extend(creature_notes_misc::funcs());
    all
}
