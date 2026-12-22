//! The differential test of every typed function of the magic family (`engine_typed::magic`)
//! against its translation, one file per group of the family's units under `typed_magic/`. The
//! family's row is `Threads::Both`, so each comparison runs under both control words.

#[allow(dead_code)]
#[path = "speedtree/crt_fixture.rs"]
mod crt_fixture;
use engine as _;
use engine_core::typed::diff::Diff;
use engine_core::{Engine, Ret};
use engine_typed::magic;

trait SavedEffect {
    fn with_save_version(self) -> Self;
}

impl SavedEffect for Diff {
    fn with_save_version(self) -> Self {
        self.family_with_doubles(&magic::MAGIC)
            .goes_by_address(&[SAVE_VERSION])
    }
}

const ROUNDING_BY_THREAD: [u16; 5] = [0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

fn item_setting(e: &mut Engine, item: u32, actor_value: u32) -> u32 {
    const FLAGS_BY_ARCHETYPE: u32 = 0x0118_3328;
    const USES_ACTOR_VALUE: u32 = 2;
    const ACTOR_VALUE: u32 = 0x10;
    const EFFECT_SETTING: u32 = 0x14;
    if !e.mem.is_mapped(FLAGS_BY_ARCHETYPE) {
        e.map(FLAGS_BY_ARCHETYPE, 4);
    }
    e.mem.set_u32(FLAGS_BY_ARCHETYPE, USES_ACTOR_VALUE);
    let setting = effect_lists::setting(e, 0, actor_value, 1, 0);
    e.mem.set_u32(item + ACTOR_VALUE, actor_value);
    e.mem.set_u32(item + EFFECT_SETTING, setting);
    setting
}

fn reference_counter(e: &mut Engine) {
    const REF_OBJECT_COUNT: u32 = 0x011f_4400;
    const INCREMENT: u32 = 0x00fd_f1c0;
    e.map(REF_OBJECT_COUNT, 4);
    e.register(INCREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
}

fn effect_with_magnitude(e: &mut Engine, size: u32, magnitude: f32) -> u32 {
    const MAGNITUDE: u32 = 0x1c;
    let effect = e.mem.alloc(size);
    e.mem.set_f32(effect + MAGNITUDE, magnitude);
    effect
}

/// What a stand-in that answers in `EAX` returns.
fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// What a stand-in that answers in `ST0` returns.
fn st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

/// A block that starts with `words`, the rest zero.
fn block(e: &mut Engine, size: u32, words: &[u32]) -> u32 {
    let at = e.mem.alloc(size);
    for k in 0..size / 4 {
        let word = words.get(k as usize).copied().unwrap_or(0);
        e.mem.set_u32(at + 4 * k, word);
    }
    at
}

/// What `MagicProjectile::~MagicProjectile` (`0081de70`, native) calls on a projectile without
/// a process or a model (its `+0x68` and `+0xa0` zero): whether the game is clearing its data, the
/// other mobile objects' clean-up and the `MobileObject` destructor.
const PROJECTILE_DESTRUCTOR_CALLS: [u32; 3] = [0x0042_26e0, 0x0092_ed60, 0x0092_ec40];

/// Lets `MagicProjectile::~MagicProjectile` run: the game's pointer mapped and each of
/// [`PROJECTILE_DESTRUCTOR_CALLS`] answering 0.
fn projectile_destructor_calls(e: &mut Engine) {
    const GAME: u32 = 0x011c_3f2c;
    if !e.mem.is_mapped(GAME) {
        e.map(GAME, 4);
    }
    for addr in PROJECTILE_DESTRUCTOR_CALLS {
        e.register_double(addr, |_, _| ret(0));
    }
}

/// The archetypes' flag rows that `00403c80` (native) tests a mask against: one word every 16
/// bytes from `01183328`.
const ARCHETYPE_FLAGS: u32 = 0x0118_3328;
const ARCHETYPE_ROW: u32 = 16;

/// Sets each `(archetype, flags)` row of [`ARCHETYPE_FLAGS`].
fn archetype_flags(e: &mut Engine, rows: impl IntoIterator<Item = (u32, u32)>) {
    for (archetype, flags) in rows {
        let row = ARCHETYPE_FLAGS + ARCHETYPE_ROW * archetype;
        if !e.mem.is_mapped(row) {
            e.map(row, 4);
        }
        e.mem.set_u32(row, flags);
    }
}

/// What `EffectItem::GetRawCost` (`00403f00`, native) calls by address to compute a raw cost
/// below 0.0 again: the setting's base cost, a game setting's value and the larger float; and the
/// float conversion `EffectItem::GetCost` (`00403f80`, native) floors through. An effect with a
/// duration also asks `powf` (`004dd130`, the dispatch family's).
const ITEM_COST_CALLS: [u32; 4] = [0x0063_9b20, 0x0040_3e20, 0x0040_4010, 0x00ec_62c0];

/// The raw cost's stand-ins: every base cost -1.0, every game setting 1.0. The larger float
/// (`00404010`) runs translated.
fn item_cost_calls(e: &mut Engine) {
    let setting_value = e.mem.alloc(4);
    e.mem.set_f32(setting_value, 1.0);
    e.register_double(ITEM_COST_CALLS[0], |_, _| st0(-1.0));
    e.register_double(ITEM_COST_CALLS[1], move |_, _| ret(setting_value));
}

const SETTING_FLAG: u32 = 0x0040_3e60;
const SETTING_ACTOR_VALUE: u32 = 0x0058_6150;
const CHUNK_SIZE: u32 = 0x0040_1660;
const SAVE_VERSION: u32 = 0x008d_f040;
const DELETE_ITEM: u32 = 0x0044_59e0;
const ACTOR_TARGET: u32 = 0x94;
const TARGET_IS_ACTOR: u32 = 0xc;

fn actor_caster(e: &mut Engine, actor: u32, is_actor: bool) -> u32 {
    const CASTER: u32 = 0x88;
    const STATS_SLOT: u32 = 0x2c;
    const CHECK_SLOT: u32 = 0x100;
    let stats_table = e.mem.alloc(CHECK_SLOT + 4);
    let stats = block(e, 4, &[stats_table]);
    let check = stats_table + CHECK_SLOT;
    e.mem.set_u32(check, check);
    e.register_double(check, move |_, _| ret(u32::from(is_actor)));
    let table = e.mem.alloc(STATS_SLOT + 4);
    let getter = table + STATS_SLOT;
    e.mem.set_u32(getter, getter);
    e.register_double(getter, move |_, _| ret(stats));
    e.mem.set_u32(actor + CASTER, table);
    actor + CASTER
}

fn effect_shader(e: &mut Engine, shader: u32) {
    const SHADER: u32 = 0x78;
    let setting = e.mem.alloc(SHADER + 4);
    e.mem.set_u32(setting + SHADER, shader);
    e.register_double(0x007d_f1d0, move |_, _| ret(setting));
}

fn actor_target(e: &mut Engine, actor: u32) -> u32 {
    if actor == 0 {
        return 0;
    }
    let vtable = block(e, 0x20, &[]);
    let target = actor + ACTOR_TARGET;
    e.mem.set_u32(target, vtable);
    let is_actor = vtable + TARGET_IS_ACTOR;
    e.mem.set_u32(is_actor, is_actor);
    e.register(is_actor, |_, _| ret(1));
    target
}

fn target_of_effect(e: &mut Engine, actor: u32) {
    let target = actor_target(e, actor);
    e.register_double(0x0059_bb30, move |_, _| ret(target));
}

/// Links `items` into the list that starts at `node`, with an empty node after them when `tail`.
fn link(e: &mut Engine, mut node: u32, items: &[u32], tail: bool) {
    for (k, &item) in items.iter().enumerate() {
        e.mem.set_u32(node, item);
        if tail || k + 1 < items.len() {
            let next = block(e, 8, &[]);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
}

// The ActiveEffect base constructor's inputs, in a page of their own: a spell whose vtable
// answers its type slot, an effect item with a list, and the sound handle.
const BASE_SPELL: u32 = 0x0c00_0000;
const BASE_SPELL_VTABLE: u32 = 0x0c00_0100;
const BASE_SPELL_TYPE_FN: u32 = 0x0c00_0200;
const BASE_EFFECT: u32 = 0x0c00_0300;
const BASE_EFFECT_LIST: u32 = 0x0c00_0400;

/// Sets up the base constructor's world; a suite that needs other answers for its callees
/// registers them after this (a later registration wins).
fn base_effect(e: &mut Engine) {
    e.map(0x0c00_0000, 0x1000);
    e.mem.set_u32(BASE_SPELL, BASE_SPELL_VTABLE);
    e.mem.set_u32(BASE_SPELL_VTABLE + 0x18, BASE_SPELL_TYPE_FN);
    e.register_double(BASE_SPELL_TYPE_FN, |_, _| ret(6));
    e.mem.set_u32(BASE_EFFECT + 0x1c, BASE_EFFECT_LIST);
    const DURATION: u32 = 8;
    e.mem.set_u32(BASE_EFFECT, 25);
    e.mem.set_i32(BASE_EFFECT + DURATION, -3);
    item_setting(e, BASE_EFFECT, 0);
    e.register_double(0x0041_a250, |_, _| Ret::default());
}

// The RTTI records the crt family's `__RTDynamicCast` reads.
#[path = "rtti/records.rs"]
mod rtti_records;

// The active effects.
#[path = "typed_magic/active_effect.rs"]
mod active_effect;
// The absorb effects.
#[path = "typed_magic/absorb_effect.rs"]
mod absorb_effect;
// The associated-item effects.
#[path = "typed_magic/associated_item_effect.rs"]
mod associated_item_effect;
// The character listener spell.
#[path = "typed_magic/bhk_character_listener_spell.rs"]
mod bhk_character_listener_spell;
// The telekinesis listeners.
#[path = "typed_magic/bhk_telekinesis_listener.rs"]
mod bhk_telekinesis_listener;
// The bound item effects.
#[path = "typed_magic/bound_item_effect.rs"]
mod bound_item_effect;
// The small effect subclasses: calm, cure, command creature and command humanoid.
#[path = "typed_magic/effect_classes.rs"]
mod effect_classes;
// The chameleon effects.
#[path = "typed_magic/chameleon_effect.rs"]
mod chameleon_effect;
// The command effects.
#[path = "typed_magic/command_effect.rs"]
mod command_effect;
// The concussion effects.
#[path = "typed_magic/concussion_effect.rs"]
mod concussion_effect;
// The darkness effects.
#[path = "typed_magic/darkness_effect.rs"]
mod darkness_effect;
// The demoralize effects.
#[path = "typed_magic/demoralize_effect.rs"]
mod demoralize_effect;
// The detect life effects.
#[path = "typed_magic/detect_life_effect.rs"]
mod detect_life_effect;
// The disintegrate armor effects.
#[path = "typed_magic/disintegrate_armor_effect.rs"]
mod disintegrate_armor_effect;
// The disintegrate weapon effects.
#[path = "typed_magic/disintegrate_weapon_effect.rs"]
mod disintegrate_weapon_effect;
// The dispel effects.
#[path = "typed_magic/dispel_effect.rs"]
mod dispel_effect;
// The lock effects.
#[path = "typed_magic/lock_effect.rs"]
mod lock_effect;
// The frenzy effects.
#[path = "typed_magic/frenzy_effect.rs"]
mod frenzy_effect;
// The invisibility effects.
#[path = "typed_magic/invisibility_effect.rs"]
mod invisibility_effect;
// The limb condition effects.
#[path = "typed_magic/limb_condition_effect.rs"]
mod limb_condition_effect;
// The light effects.
#[path = "typed_magic/light_effect.rs"]
mod light_effect;
// The alchemy and ingredient items and the effect archetypes.
#[path = "typed_magic/items.rs"]
mod items;
// The ball projectile.
#[path = "typed_magic/magic_ball_projectile.rs"]
mod magic_ball_projectile;
// The bolt projectile.
#[path = "typed_magic/magic_bolt_projectile.rs"]
mod magic_bolt_projectile;
// The fog projectile.
#[path = "typed_magic/magic_fog_projectile.rs"]
mod magic_fog_projectile;
// The magic caster's basics.
#[path = "typed_magic/magic_caster.rs"]
mod magic_caster;
// The magic caster's target search.
#[path = "typed_magic/magic_caster_targets.rs"]
mod magic_caster_targets;
// The magic caster's explosions.
#[path = "typed_magic/magic_caster_explosion.rs"]
mod magic_caster_explosion;
// The magic caster's projectile and light.
#[path = "typed_magic/magic_caster_projectile.rs"]
mod magic_caster_projectile;
// The effect item lists.
#[path = "typed_magic/effect_lists.rs"]
mod effect_lists;
// The effect settings and their collection.
#[path = "typed_magic/settings.rs"]
mod settings;
// The enchantment items.
// `SpellItem`'s slots of its parts.
#[path = "typed_magic/enchantments.rs"]
mod enchantments;
#[path = "typed_magic/spell_items.rs"]
mod spell_items;
// The magic targets' active effects.
#[path = "typed_magic/magic_target.rs"]
mod magic_target;
// Batch unplaced-a-002: the magic functions translated in engine-fallout-unplaced-a.
#[path = "typed_magic/unplaced.rs"]
mod unplaced;
// The active effects' constructor, destructor and flags.
#[path = "typed_magic/active_effect_lifetime.rs"]
mod active_effect_lifetime;
// The effect classes' constructors, factories and destructors.
#[path = "typed_magic/effect_units.rs"]
mod effect_units;
// The effect classes' constructors and destructors.
#[path = "typed_magic/effects.rs"]
mod effects;
// The magic target's base.
#[path = "typed_magic/magic_target_base.rs"]
mod magic_target_base;
// The arrays of 4-byte elements.
#[path = "typed_magic/arrays.rs"]
mod arrays;
// The projectiles.
#[path = "typed_magic/projectiles.rs"]
mod projectiles;
// The magic fog projectile.
#[path = "typed_magic/fog_projectile.rs"]
mod fog_projectile;
// The magic hit effects.
#[path = "typed_magic/hit_effects.rs"]
mod hit_effects;
// The turn undead effect.
#[path = "typed_magic/turn_undead.rs"]
mod turn_undead;
// The shield effect.
#[path = "typed_magic/shield_effect.rs"]
mod shield_effect;
// The script effect.
#[path = "typed_magic/script_effect.rs"]
mod script_effect;
// The sun damage effect.
#[path = "typed_magic/sun_damage.rs"]
mod sun_damage;
// The telekinesis listener, the Havok array headers and the telekinesis effect.
#[path = "typed_magic/telekinesis.rs"]
mod telekinesis;
// The summon creature effect.
#[path = "typed_magic/summon_creature.rs"]
mod summon_creature;

#[path = "typed_magic/effect_processing.rs"]
mod effect_processing;
#[path = "typed_magic/effect_updates.rs"]
mod effect_updates;

#[path = "typed_magic/item_owner.rs"]
mod item_owner;

#[path = "typed_magic/temp_effects.rs"]
mod temp_effects;
