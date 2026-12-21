//! Differential tests for batch `unplaced-a-005` (`engine_typed::forms::unplaced_a_005`, 95
//! functions) against their translations.

use engine as _;
use engine_core::Engine;

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

fn alloc_filled(e: &mut Engine, size: u32) -> u32 {
    let p = e.mem.alloc(size);
    e.mem.write(p, &vec![0x6b; size as usize]);
    p
}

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
