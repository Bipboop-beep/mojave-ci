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

use engine_core::abi::OneWord;
use engine_core::{AbiFn, Engine};

pub fn funcs() -> Vec<(u32, AbiFn)> {
    let mut all = Vec::with_capacity(95);
    all.extend(weapons::funcs());
    all.extend(lighting_zone::funcs());
    all.extend(inventory::funcs());
    all.extend(recipes_ragdoll::funcs());
    all.extend(creature_notes_misc::funcs());
    all
}

/// Insert the item addressed by the caller, preserving its slot across allocation.
#[inline]
pub(crate) fn prepend(e: &mut Engine, list: impl OneWord, item: impl OneWord) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005a_e3d0,
        creature_notes_misc::simple_list_prepend(e, crate::word_as(list), crate::word_as(item))
    )
}

/// Dispatch the shared word accessor without imposing a layout on the receiver.
#[inline]
pub(crate) fn read_word_24(e: &mut Engine, object: impl OneWord) -> u32 {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_bb30,
        creature_notes_misc::word_at_24(e, crate::word_as(object))
    )
}

/// Read the reference flag byte without narrowing it to a boolean.
#[inline]
pub(crate) fn read_byte_81(e: &mut Engine, reference: impl OneWord) -> u8 {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0057_4900,
        inventory::ref_byte_at_81(e, crate::word_as(reference))
    )
}

/// Return the address of the indexed two-byte element.
#[inline]
pub(crate) fn short_element(e: &mut Engine, array: impl OneWord, index: impl OneWord) -> u32 {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_eda0,
        recipes_ragdoll::simple_array_elem_2(e, crate::word_as(array), crate::word_as(index))
    )
}
