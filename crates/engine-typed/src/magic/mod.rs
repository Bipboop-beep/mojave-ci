//! The magic family: the game's magic items and effects (`fallout shared/magic` in the Xbox PDB's
//! units, `crates/engine-fallout-magic`), native: the alchemy, enchantment and ingredient items,
//! their effect item lists, the effect settings and their collection, the effect archetypes'
//! activation, and the magic targets' active effects (`fallout/magic`).
//!
//! **Threads.** Effect settings and the items' effect lists are read by the main thread (the
//! forms' load, the menus, the player's consumption) and by the AI threads (the actors' choice of
//! a potion or an aid item, their active effects): [`Threads::Both`]. **Floats.** Each x87 step
//! is computed at the running thread's precision, 24 bits on main and 53 bits on the others, and
//! stored as a float where the exe stores one: through engine-core's x87 helpers or
//! `crate::native::Real`.
//!
//! - [`alchemy_item`]: the Xbox PDB unit `fallout shared/magic/alchemyitem` (`alchemyitem.rs`).
//! - [`effect_archetype`]: the unit `effectarchetype` (`effectarchetype.rs`).
//! - [`effect_item_list`]: the unit `effectitemlist` (`effectitemlist.rs`).
//! - [`effect_setting`]: the unit `effectsetting` (`effectsetting.rs`).
//! - [`effect_setting_collection`]: the unit `effectsettingcollection`
//!   (`effectsettingcollection.rs`).
//! - [`enchantment_item`]: the unit `enchantmentitem` (`enchantmentitem.rs`).
//! - [`ingredient_item`]: the unit `ingredientitem` (`ingredientitem.rs`).
//! - [`magic_target`]: the unit `fallout/magic/magictarget` (`magictarget.rs`).
//! - [`magic_target_adding`]: the same unit's functions that add an effect.

use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::AbiFn;

pub mod absorb_effect;
pub mod active_effect;
pub mod active_effect_lifetime;
pub mod alchemy_item;
pub mod arrays;
pub mod associated_item_effect;
pub mod bhk_character_listener_spell;
pub mod bhk_telekinesis_listener;
pub mod bound_item_effect;
pub mod calm_effect;
pub mod chameleon_effect;
pub mod command_creature_effect;
pub mod command_effect;
pub mod command_humanoid_effect;
pub mod components;
pub mod concussion_effect;
pub mod cure_effect;
pub mod darkness_effect;
pub mod demoralize_effect;
pub mod destroy;
pub mod detect_life_effect;
pub mod disintegrate_armor_effect;
pub mod disintegrate_weapon_effect;
pub mod dispel_effect;
pub mod effect_archetype;
pub mod effect_classes;
pub mod effect_item;
pub mod effect_item_list;
pub mod effect_processing;
pub mod effect_setting;
pub mod effect_setting_collection;
pub mod effect_updates;
pub mod effect_words;
pub mod enchantment_item;
pub mod fields;
pub mod fog_projectile;
pub mod frenzy_effect;
pub mod geometry_decal;
pub mod geometry_decal_projection;
pub mod hit_effects;
pub mod ingredient_item;
pub mod invisibility_effect;
pub mod lifecycle;
pub mod light_effect;
pub mod limb_condition_effect;
pub mod lock_effect;
pub mod magic_ball_projectile;
pub mod magic_bolt_projectile;
pub mod magic_caster;
pub mod magic_caster_explosion;
pub mod magic_caster_projectile;
pub mod magic_caster_targets;
pub mod magic_fog_projectile;
pub mod magic_target;
pub mod magic_target_adding;
pub mod magic_target_base;
pub mod magichiteffect;
pub mod magiclight;
pub mod magicmodelhiteffect;
pub mod magicprojectile;
pub mod magicsprayprojectile;
pub mod methods;
pub mod non_actor_magic;
pub mod open_effect;
pub mod openeffect;
pub mod operations;
pub mod paralysiseffect;
pub mod projectiles;
pub mod reanimateeffect;
pub mod records;
pub mod script_effect;
pub mod shader_hit_effect;
pub mod shield_effect;
pub mod simple_decal;
pub mod spell_item;
pub mod summon_creature_effect;
pub mod sun_damage_effect;
pub mod telekinesis;
pub mod telekinesis_effect;
pub mod temp_effects;
pub mod turn_undead_effect;
pub mod value_modifier_effect;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(51);

/// `NV_TYPED=magic:off` turns it off. On by default, proved by its differential tests (each
/// planted mutant caught) and review.
pub static MAGIC: Family = Family {
    name: "magic",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// The family's functions, by exe address: each file's list.
fn funcs() -> Vec<(u32, AbiFn)> {
    let mut all = alchemy_item::funcs();
    all.extend(effect_archetype::funcs());
    all.extend(effect_item_list::funcs());
    all.extend(effect_processing::funcs());
    all.extend(effect_setting::funcs());
    all.extend(effect_setting_collection::funcs());
    all.extend(effect_updates::funcs());
    all.extend(enchantment_item::funcs());
    all.extend(ingredient_item::funcs());
    all.extend(magic_target::funcs());
    all.extend(magic_target_adding::funcs());
    all.extend(absorb_effect::funcs());
    all.extend(active_effect::funcs());
    all.extend(associated_item_effect::funcs());
    all.extend(bhk_character_listener_spell::funcs());
    all.extend(bhk_telekinesis_listener::funcs());
    all.extend(bound_item_effect::funcs());
    all.extend(calm_effect::funcs());
    all.extend(chameleon_effect::funcs());
    all.extend(command_creature_effect::funcs());
    all.extend(command_effect::funcs());
    all.extend(command_humanoid_effect::funcs());
    all.extend(concussion_effect::funcs());
    all.extend(cure_effect::funcs());
    all.extend(darkness_effect::funcs());
    all.extend(demoralize_effect::funcs());
    all.extend(detect_life_effect::funcs());
    all.extend(disintegrate_armor_effect::funcs());
    all.extend(disintegrate_weapon_effect::funcs());
    all.extend(dispel_effect::funcs());
    all.extend(frenzy_effect::funcs());
    all.extend(invisibility_effect::funcs());
    all.extend(light_effect::funcs());
    all.extend(limb_condition_effect::funcs());
    all.extend(lock_effect::funcs());
    all.extend(magic_ball_projectile::funcs());
    all.extend(magic_bolt_projectile::funcs());
    all.extend(magic_caster::funcs());
    all.extend(magic_caster_explosion::funcs());
    all.extend(magic_caster_projectile::funcs());
    all.extend(magic_caster_targets::funcs());
    all.extend(magic_fog_projectile::funcs());
    all.extend(active_effect_lifetime::funcs());
    all.extend(arrays::funcs());
    all.extend(effect_classes::funcs());
    all.extend(fog_projectile::funcs());
    all.extend(hit_effects::funcs());
    all.extend(magic_target_base::funcs());
    all.extend(non_actor_magic::funcs());
    all.extend(open_effect::funcs());
    all.extend(projectiles::funcs());
    all.extend(script_effect::funcs());
    all.extend(shield_effect::funcs());
    all.extend(summon_creature_effect::funcs());
    all.extend(sun_damage_effect::funcs());
    all.extend(temp_effects::funcs());
    all.extend(telekinesis::funcs());
    all.extend(telekinesis_effect::funcs());
    all.extend(turn_undead_effect::funcs());
    all.extend(value_modifier_effect::funcs());
    all.extend(destroy::funcs());
    all.extend(fields::funcs());
    all.extend(lifecycle::funcs());
    all.extend(methods::funcs());
    all.extend(operations::funcs());
    all.extend(components::funcs());
    all.extend(records::funcs());
    all.extend(effect_item::funcs());
    all.extend(effect_words::funcs());
    all.extend(geometry_decal::funcs());
    all.extend(shader_hit_effect::funcs());
    all.extend(simple_decal::funcs());
    all.extend(spell_item::funcs());
    all.extend(magichiteffect::funcs());
    all.extend(magiclight::funcs());
    all.extend(magicmodelhiteffect::funcs());
    all.extend(magicprojectile::funcs());
    all.extend(magicsprayprojectile::funcs());
    all.extend(openeffect::funcs());
    all.extend(paralysiseffect::funcs());
    all.extend(reanimateeffect::funcs());
    all
}
