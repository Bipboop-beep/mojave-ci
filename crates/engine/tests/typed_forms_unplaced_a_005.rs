//! Differential tests for batch `unplaced-a-005` (`engine_typed::forms::unplaced_a_005`, 95
//! functions) against their translations.

use engine as _;

#[path = "typed_forms_unplaced_a_005/creature_notes_misc.rs"]
mod creature_notes_misc;
#[path = "typed_forms_unplaced_a_005/inventory.rs"]
mod inventory;
#[path = "typed_forms_unplaced_a_005/lighting_zone.rs"]
mod lighting_zone;
#[path = "typed_forms_unplaced_a_005/recipes_ragdoll.rs"]
mod recipes_ragdoll;
#[path = "typed_forms_unplaced_a_005/weapons.rs"]
mod weapons;
