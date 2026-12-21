//! `MagicCaster` (the Xbox PDB unit `fallout/magic/magiccaster`, translated in `magiccaster.rs`),
//! native: the casting side of actors and non-actor casters. Its destructor body, the caster's
//! actor, the cast entries (ability, spell, addiction, radiation, immediate, disease, worn
//! enchantment), the release and interrupt of a cast, the target-self and active-effect
//! creations, the form id and numeric-id lookups, the cast check, and the small helpers they
//! share (the state setter, the magic-target apply, the rigid body's impulse).
//!
//! **Native.** Calls into this family go through `typed_call!`; the caster's vtable slots and the
//! other units' functions stay by address.
//!
//! **Floats.** The cast entries and the release pass `f32`s through, each step computed at the
//! running thread's precision with engine-core's x87 helpers and stored as a float where the exe
//! stores one.

use super::bound_item_effect::cast as rtti_cast;
use super::magic_caster_targets;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `MagicCaster`'s vtable (RTTI `.?AVMagicCaster@@`).
const MAGIC_CASTER_VTABLE: u32 = 0x0107_ac5c;
/// RTTI type descriptors.
const TYPE_MAGIC_CASTER: u32 = 0x011a_1224;
const TYPE_MAGIC_TARGET: u32 = 0x011a_0ef8;
const TYPE_NON_ACTOR_MAGIC_CASTER: u32 = 0x0118_4638;
const TYPE_MAGIC_ITEM: u32 = 0x0118_3140;
const TYPE_INGREDIENT_ITEM: u32 = 0x0118_39dc;
const TYPE_SPELL_ITEM: u32 = 0x0118_3060;
/// The default listener position (`NiPoint3`, three words) passed by value.
const DEFAULT_POINT: u32 = 0x011f_426c;

/// `ModelLoader::ReleaseModel` (`ECX` = the loader; model, 0, 1).
/// The `ModelLoader*` global.
const MODEL_LOADER: u32 = 0x011c_3b3c;
/// `"Cannot Cast"` (the state's unused second word).
const TEXT_CANNOT_CAST: u32 = 0x0107_acf0;
/// `"CAST: Spell is disabled"`, `"CAST: Already Casting Spell"`, `"Release Cast"` (state
/// descriptions, unread by the setter).
const TEXT_SPELL_DISABLED: u32 = 0x0107_acc8;
const TEXT_ALREADY_CASTING: u32 = 0x0107_acac;
const TEXT_RELEASE_CAST: u32 = 0x0107_ace0;
/// `007052f0` (`cdecl`, six words): shows a message (the text, 0, 0, 0, a `float`, 0) and the
/// `float` (`2.0`, `010162c0`).
const SHOW_MESSAGE: u32 = 0x0070_52f0;
const MESSAGE_TIME: u32 = 0x0101_62c0;
const RELEASE_FADE: u32 = 0x0101_6264;

// Typed from 00815380
/// `MagicCaster::StartCast` (Xbox PDB): [`magic_caster_release_cast`] with 0.
pub fn magic_caster_start_cast(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0081_5870, magic_caster_release_cast(e, this, 0));
}

// Typed from 008153a0
/// Unnamed in the engine map (`thiscall`, `RET 8`, both words unread): `1.0` in `ST0`.
pub fn fn_008153a0(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> f64 {
    1.0
}

// Typed from 008153b0
pub fn fn_008153b0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), MAGIC_CASTER_VTABLE);
    let light = e.mem.u32(this.addr().wrapping_add(4));
    // The exe tests the word, then its copy.
    let object = light;
    if light != 0 && object != 0 {
        typed_call!(
            crate::magic::FAMILY,
            0x0080_fcc0,
            crate::magic::magic_ball_projectile::fn_0080fcc0(e, crate::word_as(object), 1u32)
        );
    }
    e.mem.set_u32(this.addr().wrapping_add(4), 0);
}

// Typed from 00815410
pub fn magic_caster_get_caster_as_actor(e: &mut Engine, this: Ptr) -> Ptr {
    let stats = e.vcall(this.addr(), 0x2c, &[]).u32();
    if stats != 0 && e.vcall(stats, 0x100, &[]).bool() {
        if this.is_null() {
            Ptr::NULL
        } else {
            Ptr::new(this.addr().wrapping_sub(0x88))
        }
    } else {
        Ptr::NULL
    }
}

/// [`magic_caster_get_caster_as_actor`]'s address as a word: the actor a caster is part of.
pub(super) fn actor_of(e: &mut Engine, this: Ptr) -> u32 {
    let actor = typed_call!(
        FAMILY,
        0x0081_5410,
        magic_caster_get_caster_as_actor(e, this)
    );
    actor.addr()
}

// Typed from 00815480
pub fn magic_caster_cast_spell(
    e: &mut Engine,
    this: Ptr,
    spell: u32,
    target: u32,
    flag: u8,
) -> bool {
    let base = this.addr();
    if typed_call!(
        crate::magic::FAMILY,
        0x0040_62a0,
        crate::magic::effect_item_list::has_left_out_effect(
            e,
            crate::word_as(spell.wrapping_add(0xc))
        )
    ) {
        typed_call!(
            FAMILY,
            0x0081_8af0,
            fn_00818af0(e, this, 5, TEXT_SPELL_DISABLED)
        );
        return false;
    }
    match e.vcall(spell, 0x18, &[]).u32() {
        1 => {
            let cast = rtti_cast(e, spell, TYPE_MAGIC_ITEM, TYPE_SPELL_ITEM);
            e.vcall(base, 0x10, &args![cast, target, flag]);
            true
        }
        4 => {
            let cast = rtti_cast(e, spell, TYPE_MAGIC_ITEM, TYPE_SPELL_ITEM);
            e.vcall(base, 0, &args![cast, flag]);
            true
        }
        0xa => {
            let cast = rtti_cast(e, spell, TYPE_MAGIC_ITEM, TYPE_SPELL_ITEM);
            e.vcall(base, 4, &args![cast, flag]);
            true
        }
        _ => {
            if e.vcall(base, 0x34, &[]).u32() != 0 {
                typed_call!(
                    FAMILY,
                    0x0081_8af0,
                    fn_00818af0(e, this, 6, TEXT_ALREADY_CASTING)
                );
                return false;
            }
            e.vcall(base, 0x40, &args![spell]);
            e.vcall(base, 0x48, &args![target]);
            if typed_call!(
                crate::magic::FAMILY,
                0x0040_5f30,
                crate::magic::effect_item_list::has_target_effect(
                    e,
                    crate::word_as(spell.wrapping_add(0xc))
                )
            ) && target != 0
            {
                e.vcall(base, 0x1c, &[]);
            } else {
                e.vcall(base, 0x20, &[]);
            }
            true
        }
    }
}

// Typed from 00815600
pub fn magic_caster_cast_ability(e: &mut Engine, this: Ptr, spell: u32, flag: u8) {
    if e.vcall(spell.wrapping_add(0x18), 0x18, &[]).u32() == 4 {
        let item = if spell == 0 {
            0
        } else {
            spell.wrapping_add(0x18)
        };
        e.vcall(this.addr(), 0x40, &args![item]);
        typed_call!(
            FAMILY,
            0x0081_5d00,
            magic_caster_targets::magic_caster_find_targets(e, this, 0.0, 0, flag, 1.0, 0)
        );
    }
}

// Typed from 00815670
pub fn magic_caster_cast_addiction(e: &mut Engine, this: Ptr, spell: u32, flag: u8) {
    if e.vcall(spell.wrapping_add(0x18), 0x18, &[]).u32() == 0xa {
        let item = if spell != 0 {
            spell.wrapping_add(0x18)
        } else {
            0
        };
        e.vcall(this.addr(), 0x40, &args![item]);
        typed_call!(
            FAMILY,
            0x0081_5d00,
            magic_caster_targets::magic_caster_find_targets(e, this, 0.0, 0, flag, 1.0, 0)
        );
    }
}

// Typed from 008156e0
pub fn magic_caster_cast_radiation(e: &mut Engine, this: Ptr, spell: u32, flag: u8) {
    let item = if spell != 0 {
        spell.wrapping_add(0x18)
    } else {
        0
    };
    e.vcall(this.addr(), 0x40, &args![item]);
    typed_call!(
        FAMILY,
        0x0081_5d00,
        magic_caster_targets::magic_caster_find_targets(e, this, 0.0, 0, flag, 1.0, 0)
    );
}

// Typed from 00815740
pub fn magic_caster_cast_spell_immediate(
    e: &mut Engine,
    this: Ptr,
    spell: u32,
    flag: u8,
    target: u32,
    effectiveness: f32,
    hostile_only: u8,
) {
    if target != 0 {
        e.vcall(this.addr(), 0x48, &args![target]);
    }
    e.vcall(this.addr(), 0x40, &args![spell]);
    let effectiveness = f32::from_bits(x87_quiet_bits(effectiveness.to_bits()));
    typed_call!(
        FAMILY,
        0x0081_5d00,
        magic_caster_targets::magic_caster_find_targets(
            e,
            this,
            0.0,
            0,
            flag,
            effectiveness,
            hostile_only
        )
    );
}

// Typed from 008157a0
pub fn magic_caster_transfer_disease(e: &mut Engine, this: Ptr, spell: u32, target: u32, flag: u8) {
    if e.vcall(spell.wrapping_add(0x18), 0x18, &[]).u32() == 1 && target != 0 {
        let item = if spell == 0 {
            0
        } else {
            spell.wrapping_add(0x18)
        };
        e.vcall(this.addr(), 0x40, &args![item]);
        typed_call!(
            FAMILY,
            0x0081_5d00,
            magic_caster_targets::magic_caster_find_targets(e, this, 0.0, 0, flag, 1.0, 0)
        );
    }
}

// Typed from 00815820
pub fn magic_caster_cast_worn_enchantment(
    e: &mut Engine,
    this: Ptr,
    enchantment: u32,
    source: u32,
    flag: u8,
) {
    if enchantment == 0 {
        return;
    }
    e.vcall(this.addr(), 0x40, &args![enchantment]);
    typed_call!(
        FAMILY,
        0x0081_5d00,
        magic_caster_targets::magic_caster_find_targets(e, this, 0.0, source, flag, 1.0, 0)
    );
}

// Typed from 00815870
pub fn magic_caster_release_cast(e: &mut Engine, this: Ptr, source: u32) -> bool {
    let base = this.addr();
    if e.vcall(base, 0x34, &[]).u32() == 0 {
        return false;
    }
    e.with_stack(0x30, |e, locals| {
        let value = locals.addr();
        let word = value.wrapping_add(4);
        let name = value.wrapping_add(8);
        let handle = value.wrapping_add(0x10);
        e.mem.set_u32(value, 0.0f32.to_bits());
        let spell = e.vcall(base, 0x34, &[]).u32();
        let ingredient = rtti_cast(e, spell, TYPE_MAGIC_ITEM, TYPE_INGREDIENT_ITEM);
        e.mem.set_u32(word, 0);
        let spell = e.vcall(base, 0x34, &[]).u32();
        if e.vcall(base, 0x28, &args![spell, value, word, 0u32]).bool() {
            typed_call!(
                FAMILY,
                0x0081_8af0,
                fn_00818af0(e, this, 3, TEXT_RELEASE_CAST)
            );
            let spell = e.vcall(base, 0x34, &[]).u32();
            let amount = f32::from_bits(x87_quiet_bits(e.mem.u32(value)));
            typed_call!(
                FAMILY,
                0x0081_5d00,
                magic_caster_targets::magic_caster_find_targets(e, this, amount, source, 0, 1.0, 0)
            );
            e.vcall(base, 0x24, &args![spell, 1u32]);
            let light = e.mem.u32(base.wrapping_add(4));
            if light != 0 {
                let fade = x87_quiet_bits(e.mem.u32(RELEASE_FADE));
                typed_call!(crate::magic::FAMILY, 0x0081_c470, crate::magic::methods::magic_light_fade(e, crate::word_as(light), 0u8, crate::word_as(fade)); words light, 0u32, fade);
            }
            return true;
        }
        let actor = actor_of(e, this);
        let spell = e.vcall(base, 0x34, &[]).u32();
        let effect = engine_core::typed_call!(crate::magic::FAMILY, 0x0040a300, crate::magic::effect_updates::magic_item_get_av_effect(e, crate::word_as(spell), crate::word_as(0u32)); registers spell, 0u32).u32();
        if actor != 0 && effect != 0 {
            let object = 0u32;
            if object != 0
                && typed_call!(crate::cell_refs::FAMILY, 0x0040_8da0, crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(object.wrapping_add(0x30))))
                    != 0
                && ingredient == 0
            {
                let sound = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0051_1840,
                    crate::dispatch::forward::forward_to_member_get_location_name(
                        e,
                        crate::word_as(object)
                    )
                );
                typed_call!(
                    crate::ai::FAMILY,
                    0x0093_3010,
                    crate::ai::mobile_object::play_sound_file(
                        e,
                        crate::word_as(actor),
                        crate::word_as(handle),
                        crate::word_as(sound),
                        0u8,
                        0x4000_0102u32
                    )
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0048_3710,
                    crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
                );
            }
        }
        let count = e.mem.u32(word);
        let spell = e.vcall(base, 0x34, &[]).u32();
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_bef0, crate::magic::effect_processing::magicitem_query_setting_value(e, crate::word_as(spell), crate::word_as(name), crate::word_as(count)));
        if actor != 0
            && e.vcall(actor, 0x360, &[]).bool()
            && (ingredient == 0 || e.vcall(ingredient.wrapping_add(0x3c), 4, &[]).bool())
        {
            let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, name));
            let time = x87_quiet_bits(e.mem.u32(MESSAGE_TIME));
            e.call(SHOW_MESSAGE, &args![text, 0u32, 0u32, 0u32, time, 0u32]);
        }
        let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, name));
        typed_call!(FAMILY, 0x0081_8af0, fn_00818af0(e, this, 7, text));
        let spell = e.vcall(base, 0x34, &[]).u32();
        e.vcall(base, 0x24, &args![spell, 0u32]);
        e.vcall(base, 0x40, &args![0u32]);
        e.vcall(base, 0x48, &args![0u32]);
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(name))
        );
        false
    })
}

// Typed from 00815b00
pub fn magic_caster_interrupt_cast(e: &mut Engine, this: Ptr) {
    let actor = actor_of(e, this);
    let mut stopped = false;
    if actor != 0 {
        let caster = actor.wrapping_add(0x88);
        let node = e.vcall(caster, 0x30, &[]).u32();
        if node != 0
            && typed_call!(
                crate::dispatch::FAMILY,
                0x0045_3470,
                crate::dispatch::scene::esize_of_children(e, crate::word_as(node))
            ) != 0
        {
            stopped = true;
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x004d_ef90,
                crate::scene::unplaced_a_004::node_clear_temp_effects(e, crate::word_as(node))
            );
        }
        let light = e.mem.u32(this.addr().wrapping_add(4));
        let object = light;
        if light != 0 && object != 0 {
            typed_call!(
                crate::magic::FAMILY,
                0x0080_fcc0,
                crate::magic::magic_ball_projectile::fn_0080fcc0(e, crate::word_as(object), 1u32)
            );
        }
        e.mem.set_u32(this.addr().wrapping_add(4), 0);
    }
    if e.vcall(this.addr(), 0x34, &[]).u32() == 0 {
        return;
    }
    typed_call!(
        FAMILY,
        0x0081_8af0,
        fn_00818af0(e, this, 7, TEXT_CANNOT_CAST)
    );
    let spell = e.vcall(this.addr(), 0x34, &[]).u32();
    e.vcall(this.addr(), 0x24, &args![spell, 0u32]);
    if stopped {
        let spell = e.vcall(this.addr(), 0x34, &[]).u32();
        let setting = engine_core::typed_call!(crate::magic::FAMILY, 0x0040a300, crate::magic::effect_updates::magic_item_get_av_effect(e, crate::word_as(spell), crate::word_as(0u32)); registers spell, 0u32).u32();
        if setting != 0
            && typed_call!(
                crate::forms::FAMILY,
                0x0048_cee0,
                crate::forms::component_parts::string_part_length(
                    e,
                    crate::word_as(setting.wrapping_add(0x18))
                )
            ) != 0
        {
            let model = e.vcall(setting.wrapping_add(0x18), 0x14, &[]).u32();
            let loader = e.global::<u32>(MODEL_LOADER);
            typed_call!(crate::cell_refs::FAMILY, 0x0044_5300, crate::cell_refs::reference_updates::model_loader_release_model(e, crate::word_as(loader), crate::word_as(model), 0u8, crate::word_as(1u32)); words loader, model, 0u32, 1u32);
        }
    }
    e.vcall(this.addr(), 0x40, &args![0u32]);
    e.vcall(this.addr(), 0x48, &args![0u32]);
}

// Typed from 00815c50
pub fn magic_caster_target_self(e: &mut Engine, this: Ptr, effect: u32) -> bool {
    let target = rtti_cast(e, this.addr(), TYPE_MAGIC_CASTER, TYPE_MAGIC_TARGET);
    if target == 0 {
        return false;
    }
    let spell = e.vcall(this.addr(), 0x34, &[]).u32();
    let x = e.global::<u32>(DEFAULT_POINT);
    let y = e.global::<u32>(DEFAULT_POINT + 4);
    let z = e.global::<u32>(DEFAULT_POINT + 8);
    (typed_call!(
        FAMILY,
        0x0081_7940,
        fn_00817940(e, this, target, x, y, z, spell, effect, 0)
    ) & 0xff)
        != 0
}

// Typed from 00815cd0
pub fn magic_caster_create_active_effect(
    e: &mut Engine,
    this: Ptr,
    item: u32,
    effect: u32,
    source: u32,
) -> u32 {
    typed_call!(
        crate::magic::FAMILY,
        0x0040_3ab0,
        crate::magic::effect_archetype::activate(
            e,
            crate::word_as(this),
            crate::word_as(item),
            crate::word_as(effect),
            crate::word_as(source)
        )
    )
}

// Typed from 00817940
#[allow(clippy::too_many_arguments)]
pub fn fn_00817940(
    e: &mut Engine,
    this: Ptr,
    target: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    spell: u32,
    effect: u32,
    flag: u8,
) -> u32 {
    e.vcall(target, 0x0, &args![this, spell, effect, u32::from(flag)])
        .u32()
}

// Typed from 008182d0
pub fn hkp_rigid_body_apply_linear_impulse(e: &mut Engine, this: Ptr, impulse: u32) {
    typed_call!(
        crate::havok::FAMILY,
        0x00c9_c1d0,
        crate::havok::bodies::activate(e, crate::word_as(this))
    );
    let motion = typed_call!(
        crate::dispatch::FAMILY,
        0x009d_9f40,
        crate::dispatch::scene::part_e0(e, crate::word_as(this))
    )
    .addr();
    e.vcall(motion, 0x4c, &args![impulse]);
}

// Typed from 00818af0
pub fn fn_00818af0(e: &mut Engine, this: Ptr, state: u32, _unused_2: u32) {
    e.mem.set_u32(this.addr().wrapping_add(8), state);
}

// Typed from 00818be0
pub fn magic_caster_get_magic_caster_form_id(e: &mut Engine, this: Ptr) -> u32 {
    let actor = actor_of(e, this);
    let non_actor = rtti_cast(
        e,
        this.addr(),
        TYPE_MAGIC_CASTER,
        TYPE_NON_ACTOR_MAGIC_CASTER,
    );
    if actor != 0 {
        return typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, actor));
    }
    if non_actor != 0 && e.vcall(non_actor.wrapping_add(0xc), 0x2c, &[]).u32() != 0 {
        let reference = e.vcall(non_actor.wrapping_add(0xc), 0x2c, &[]).u32();
        return typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
    }
    0
}

// Typed from 00818c60
pub fn magic_caster_get_magic_caster_by_numeric_id(e: &mut Engine, id: u32) -> u32 {
    let form = typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    if form != 0 && e.vcall(form, 0xf0, &[]).bool() {
        e.vcall(form, 0x198, &[]).u32()
    } else {
        0
    }
}

// Typed from 00818cb0
pub fn magic_caster_check_cast(
    e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    value: u32,
    word: u32,
    _unused_4: u32,
) -> bool {
    if value != 0 {
        e.mem.set_u32(value, 1.0f32.to_bits());
    }
    if word != 0 {
        e.mem.set_u32(word, 0);
    }
    true
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0081_5380, magic_caster_start_cast(Ptr)),
        entry!(0x0081_53a0, fn_008153a0(Ptr, u32, u32) -> f64),
        entry!(0x0081_53b0, fn_008153b0(Ptr)),
        entry!(0x0081_5410, magic_caster_get_caster_as_actor(Ptr) -> Ptr),
        entry!(0x0081_5480, magic_caster_cast_spell(Ptr, u32, u32, u8) -> bool),
        entry!(0x0081_5600, magic_caster_cast_ability(Ptr, u32, u8)),
        entry!(0x0081_5670, magic_caster_cast_addiction(Ptr, u32, u8)),
        entry!(0x0081_56e0, magic_caster_cast_radiation(Ptr, u32, u8)),
        entry!(
            0x0081_5740,
            magic_caster_cast_spell_immediate(Ptr, u32, u8, u32, f32, u8)
        ),
        entry!(
            0x0081_57a0,
            magic_caster_transfer_disease(Ptr, u32, u32, u8)
        ),
        entry!(
            0x0081_5820,
            magic_caster_cast_worn_enchantment(Ptr, u32, u32, u8)
        ),
        entry!(0x0081_5870, magic_caster_release_cast(Ptr, u32) -> bool),
        entry!(0x0081_5b00, magic_caster_interrupt_cast(Ptr)),
        entry!(0x0081_5c50, magic_caster_target_self(Ptr, u32) -> bool),
        entry!(
            0x0081_5cd0,
            magic_caster_create_active_effect(Ptr, u32, u32, u32) -> u32
        ),
        entry!(
            0x0081_7940,
            fn_00817940(Ptr, u32, u32, u32, u32, u32, u32, u8) -> u32
        ),
        entry!(0x0081_82d0, hkp_rigid_body_apply_linear_impulse(Ptr, u32)),
        entry!(0x0081_8af0, fn_00818af0(Ptr, u32, u32)),
        entry!(0x0081_8be0, magic_caster_get_magic_caster_form_id(Ptr) -> u32),
        entry!(
            0x0081_8c60,
            magic_caster_get_magic_caster_by_numeric_id(u32) -> u32
        ),
        entry!(
            0x0081_8cb0,
            magic_caster_check_cast(Ptr, u32, u32, u32, u32) -> bool
        ),
    ]
}
