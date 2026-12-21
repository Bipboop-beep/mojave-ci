//! `SummonCreatureEffect` (the Xbox PDB unit `summoncreatureeffect`, translated in
//! `summoncreatureeffect.rs`): the constructor, destructor and deleting destructor, `Copy`,
//! the factory, `CheckTarget`, `Start`, `Finish`, `Update`, `DoSummon`, the spot search and
//! its scoring, the fit test, the limit on the player's summons, and the save size, save,
//! load and init load.
//!
//! **Native.** The base `AssociatedItemEffect` methods and the Havok, particle and process
//! helpers are calls by address; the leaf family's word and point helpers are typed calls. The
//! x87 steps are the engine's helpers, each float stored where the exe stores one.

use super::shield_effect::target_actor;
use super::FAMILY;
use engine_core::prelude::*;

/// `SummonCreatureEffect`'s vtable (`0107c2ac`, RTTI `.?AVSummonCreatureEffect@@`).
const SUMMON_CREATURE_EFFECT_VTABLE: u32 = 0x0107_c2ac;
/// `ActiveEffect` fields (Xbox PDB).
const ELAPSED_SECONDS: u32 = 0x4;
const SPELL: u32 = 0x8;
const EFFECT: u32 = 0xc;
const CASTER: u32 = 0x28;
/// `SummonCreatureEffect` fields (Xbox PDB).
const SUMMONED_CREATURE: u32 = 0x4c;
const TARGET_SET: u32 = 0x50;
const APPEAR_TIME: u32 = 0x54;
const APPEAR_LOCATION: u32 = 0x58;
const APPEAR_ROTATION: u32 = 0x64;
const PLACEMENT: u32 = 0x70;
const CACHED: u32 = 0x71;

/// Three words at `011f426c` (a point).
const DEFAULT_POINT: u32 = 0x011f_426c;

/// The reference's vtable slot +0x1F4 (no stack words): the address of its position.
const SLOT_POSITION: u32 = 0x1f4;
/// `"SpecialIdle_SummonEffect"` (`0107c308`) and `"Hit"` (`0103275c`).
const SPECIAL_IDLE_SUMMON_EFFECT: u32 = 0x0107_c308;
const HIT: u32 = 0x0103_275c;
/// The float the direction is scaled by (`0101e6ec`; also the smallest bound size).
const SMALLEST_BOUND_SCALE: u32 = 0x0101_e6ec;

const PARTICLE_SET_NAME: u32 = 0x0068_9920;
/// The creature's vtable slots: +0x22C (one word, here 0: a byte), +0xC4 (one word, here 1),
/// +0x100 (no stack words: whether it is an actor), +0x1FC (one word, here 0), +0x260 (no
/// stack words).
const SLOT_22C: u32 = 0x22c;
const SLOT_C4: u32 = 0xc4;
const SLOT_IS_ACTOR: u32 = 0x100;
const SLOT_1FC: u32 = 0x1fc;
const SLOT_260: u32 = 0x260;
/// The process's vtable slot +0x694 (one word, here 1).
const PROCESS_SLOT_694: u32 = 0x694;
/// The player (`PlayerCharacter*` global at `011dea3c`); its `MagicTarget` base is at +0x94.
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_MAGIC_TARGET: u32 = 0x94;
/// The reference `00828b20` measures from (`011dcc58`, set by `00828cb0` before sorting).
const SORT_REFERENCE: u32 = 0x011d_cc58;
/// The floats `00828dc0` starts from (`0101b2d0`, `01013d84`).
const NEAR_DISTANCE: u32 = 0x0101_b2d0;
const FAR_DISTANCE: u32 = 0x0101_3d84;
/// Nine words at `011a9448` (a 3x3 matrix) that `00828dc0` copies.
const REFERENCE_MATRIX: u32 = 0x011a_9448;
/// `004a0c90` (thiscall on a matrix, one float), `NiMatrix3::Inverse` (engine map,
/// `004b45b0`; one word: the out matrix), `004b3ae0` (cdecl, three words: out point, point,
/// matrix), `004a0c10` (thiscall on a point).
const MATRIX_FROM_ANGLE: u32 = 0x004a_0c90;
/// The `double` constant `00828dc0` and `00828f00` scale by (`01011588`).
const SCALE_FACTOR: u32 = 0x0101_1588;
/// `__RTDynamicCast` (engine map, `00ec43fb`; cdecl, five words) and the type descriptors used
/// with it (`01183028` the source type, `01183108` and `011846d4` the targets).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_BOUND_OBJECT: u32 = 0x0118_3108;
const TYPE_ACTOR: u32 = 0x0118_46d4;
/// The `double`s `00828f00` uses (`010240c0`, `01020758`).
const MINIMUM_BOUND: u32 = 0x0102_40c0;
const QUERY_LIFT: u32 = 0x0102_0758;
const COLLECTOR_RESULT: u32 = 0x0062_1210;
/// The pick helpers (thiscall): constructor (`004a3c20`), `008c71b0` (one word),
/// `004a39f0` (one word), `004a3f70` (one word), the two ends (`004a3da0`, `004a3eb0`, one
/// word each), `TES::Pick` (engine map, `00458420`, one word, on the object at `011dea10`),
/// `005c53f0` (one word).
const PICK_CONSTRUCT: u32 = 0x004a_3c20;
const PICK_FROM: u32 = 0x004a_3da0;
const PICK_TO: u32 = 0x004a_3eb0;
const TES: u32 = 0x011d_ea10;
const PICK_RESULT: u32 = 0x005c_53f0;
/// The data handler (`011c3f2c`) and `004698a0` (thiscall, eight words):
/// places a new reference.
const DATA_HANDLER: u32 = 0x011c_3f2c;
const SET_LOCATION_ON_REFERENCE: u32 = 0x0057_5830;
const REFERENCE_NAME: u32 = 0x0055_d520;
const PRINT: u32 = 0x005b_5e40;
/// The save game object (`011de45c`), `TESSaveLoadGame::SaveNumericID` and `::LoadNumericID`
/// (engine map, `00857a10`, `00857aa0`), its raw write (`008579b0`) and read (`008579e0`).
const SAVE_GAME: u32 = 0x011d_e45c;
/// The magic target's vtable slot +8 (no stack words): its effect list.
const SLOT_ACTIVE_EFFECT_LIST: u32 = 0x8;
/// The float the oldest search starts from (`01015f5c`).
const START_ELAPSED: u32 = 0x0101_5f5c;
/// `0043d4d0` (thiscall): the address of a setting's value (+4); the setting at `011d171c`
/// is the limit on summoned creatures.
const SETTING_INT_VALUE: u32 = 0x0043_d4d0;
const SUMMON_LIMIT_SETTING: u32 = 0x011d_171c;

/// Copies three words.
fn copy_point(e: &mut Engine, to: u32, from: u32) {
    for i in 0..3 {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

/// The save game object.
fn save_game(e: &Engine) -> u32 {
    e.global(SAVE_GAME)
}

// Typed from 0080d4b0
pub fn summon_check_target(e: &mut Engine, _this: Ptr, target: u32) -> bool {
    let actor = if target == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0082_2b40,
            crate::magic::magic_target::target_as_actor(e, crate::word_as(target))
        )
    };
    actor != 0
}

// Typed from 00828470
pub fn summon_construct(e: &mut Engine, this: Ptr, caster: u32, spell: u32, effect: u32) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_6c20,
        crate::magic::effect_classes::associated_item_effect_construct(
            e,
            crate::word_as(this),
            crate::word_as(caster),
            crate::word_as(spell),
            crate::word_as(effect)
        )
    );
    e.mem.set_u32(base, SUMMON_CREATURE_EFFECT_VTABLE);
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, base + APPEAR_LOCATION)
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, base + APPEAR_ROTATION)
    );
    e.mem.set_u32(base + SUMMONED_CREATURE, 0);
    e.mem.set_u8(base + TARGET_SET, 0);
    e.mem.set_f32(base + APPEAR_TIME, 0.0);
    copy_point(e, base + APPEAR_LOCATION, DEFAULT_POINT);
    copy_point(e, base + APPEAR_ROTATION, DEFAULT_POINT);
    e.mem.set_u8(base + PLACEMENT, 0);
    e.mem.set_u8(base + CACHED, 0);
    this
}

// Typed from 00828590
pub fn summon_destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, SUMMON_CREATURE_EFFECT_VTABLE);
    if e.mem.u8(base + CACHED) != 0
        && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this)) != 0
    {
        let spell = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040b800, crate::magic::effect_updates::magic_item_unload(e, crate::word_as(spell), crate::word_as(1u32)); registers spell, 1u32);
    }
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_d930,
        crate::magic::effect_classes::active_effect_destruct_forward(e, crate::word_as(this))
    );
}

// Typed from 00828560
pub fn summon_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0082_8590, summon_destroy(e, this));
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00828610
/// `SummonCreatureEffect::Copy` (Xbox PDB): allocates a `SummonCreatureEffect` (0x74 bytes),
/// constructs it with this effect's `pCaster`, `pSpell` and `pEffect` (0 when the allocation
/// failed), copies the `AssociatedItemEffect` data (`00806d50`), then `pSummonedCreature`,
/// `bTargetSet`, `fAppearTime` (`FLD`/`FSTP`), both points and `bPlacement`; when this effect
/// is cached and the summon_copy is not, and there is a spell, the spell is preloaded (`0040a420`
/// with 0); last `bcached`. Returns the summon_copy (the stores go to address 0 when the allocation
/// failed, as in the exe).
pub fn summon_copy(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x74u32)
    )
    .addr();
    let summon_copy = if block == 0 {
        0
    } else {
        let caster = e.mem.u32(base + CASTER);
        let spell = e.mem.u32(base + SPELL);
        let effect = e.mem.u32(base + EFFECT);
        typed_call!(
            FAMILY,
            0x0082_8470,
            summon_construct(e, Ptr::new(block), caster, spell, effect)
        )
        .addr()
    };
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_6d50,
        crate::magic::associated_item_effect::associated_item_effect_copy_data(
            e,
            crate::word_as(this),
            crate::word_as(summon_copy)
        )
    );
    let creature = e.mem.u32(base + SUMMONED_CREATURE);
    e.mem.set_u32(summon_copy + SUMMONED_CREATURE, creature);
    let target_set = e.mem.u8(base + TARGET_SET);
    e.mem.set_u8(summon_copy + TARGET_SET, target_set);
    let appear_time = x87_quiet_bits(e.mem.u32(base + APPEAR_TIME));
    e.mem.set_u32(summon_copy + APPEAR_TIME, appear_time);
    copy_point(e, summon_copy + APPEAR_LOCATION, base + APPEAR_LOCATION);
    copy_point(e, summon_copy + APPEAR_ROTATION, base + APPEAR_ROTATION);
    let placement = e.mem.u8(base + PLACEMENT);
    e.mem.set_u8(summon_copy + PLACEMENT, placement);
    if e.mem.u8(base + CACHED) != 0
        && e.mem.u8(summon_copy + CACHED) == 0
        && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this)) != 0
    {
        let spell = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040a420, crate::magic::effect_updates::magic_item_preload(e, crate::word_as(spell), crate::word_as(0u32)); registers spell, 0u32);
    }
    let cached = e.mem.u8(base + CACHED);
    e.mem.set_u8(summon_copy + CACHED, cached);
    summon_copy
}

// Typed from 00828760
pub fn summon_make(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x74u32)
    )
    .addr();
    if block == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x0082_8470,
        summon_construct(e, Ptr::new(block), caster, spell, effect)
    )
    .addr()
}

// Typed from 008287e0
pub fn summon_start(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let actor = target_actor(e, this);
    if actor == 0 {
        return;
    }
    let rotation = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0043_0830,
        crate::extra_data::objects::angles_of(e, crate::word_as(actor))
    );
    copy_point(e, base + APPEAR_ROTATION, rotation);
    let position = e.vcall(actor, SLOT_POSITION, &args![]).u32();
    copy_point(e, base + APPEAR_LOCATION, position);
    e.with_stack(0x30, |e, frame| {
        let spot = frame.addr();
        let direction = frame.addr() + 0x10;
        let scaled = frame.addr() + 0x20;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, spot));
        let creature = e.mem.u32(base + SUMMONED_CREATURE);
        if typed_call!(
            FAMILY,
            0x0082_8cb0,
            summon_find_spot(e, this, actor, creature, spot)
        ) {
            copy_point(e, base + APPEAR_LOCATION, spot);
        }
        let angle = -x87_load32(e.mem.u32(base + APPEAR_ROTATION + 8));
        let first = f64::from(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x005b_9e80,
            crate::dispatch::forward::tesscriptfunctions_forward(
                e,
                crate::word_as(x87_store32(angle))
            )
        ));
        let first = x87_store32(first);
        let angle = -x87_load32(e.mem.u32(base + APPEAR_ROTATION + 8));
        let second = f64::from(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x005c_53d0,
            crate::dispatch::forward::tesscriptfunctions_forward_ring_y(
                e,
                crate::word_as(x87_store32(angle))
            )
        ));
        let second = x87_store32(-second);
        let point = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, direction, second, first, 0.0f32)
        );
        let scale = x87_quiet_bits(e.global::<u32>(SMALLEST_BOUND_SCALE));
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x004a_3760,
            crate::pathing::point::scaled(
                e,
                crate::word_as(scaled),
                crate::word_as(scale),
                crate::word_as(point)
            )
        );
        let effect_item = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
        let setting = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(effect_item))
        );
        let object = setting.wrapping_add(0x18);
        // The exe pushes the two points (copied onto its stack) before the two calls that give
        // the first words.
        let mut points = vec![];
        for i in 0..3 {
            points.push(e.mem.u32(scaled + 4 * i));
        }
        for i in 0..3 {
            points.push(e.mem.u32(base + APPEAR_LOCATION + 4 * i));
        }
        let model = e.vcall(object, 0x14, &args![]).u32();
        let cell = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
        );
        let mut words = vec![cell, 1.0f32.to_bits(), model];
        words.extend(points);
        words.extend([1.0f32.to_bits(), 7, 0]);
        let particle = typed_call!(
            FAMILY,
            0x0068_90b0,
            super::effect_updates::create_particle(
                e, words[0], crate::word_as(words[1]), words[2], words[3], words[4],
                words[5], words[6], words[7], words[8], crate::word_as(words[9]),
                words[10], words[11]
            ); registers words[0], words[1], words[2], words[3], words[4], words[5],
                words[6], words[7], words[8], words[9], words[10], words[11]
        )
        .u32();
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_9920,
            crate::magic::temp_effects::bs_temp_effect_particle_play_sequence(
                e,
                crate::word_as(particle),
                crate::word_as(SPECIAL_IDLE_SUMMON_EFFECT)
            )
        );
        let animation = engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_0e40,
            crate::animation::anim_object::idle_sequence(e, crate::word_as(particle))
        )
        .addr();
        let time = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_6220,
            crate::scene::unplaced_a_004::lookup_text_key_time(
                e,
                animation,
                SPECIAL_IDLE_SUMMON_EFFECT,
                HIT
            )
        );
        e.mem.set_u32(base + APPEAR_TIME, x87_store32(time));
    });
    if e.mem.u8(base + CACHED) == 0
        && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this)) != 0
    {
        let spell = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040a420, crate::magic::effect_updates::magic_item_preload(e, crate::word_as(spell), crate::word_as(0u32)); registers spell, 0u32);
        e.mem.set_u8(base + CACHED, 1);
    }
}

// Typed from 008289e0
pub fn summon_finish(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let actor = target_actor(e, this);
    if e.mem.u32(base + SUMMONED_CREATURE) != 0 && actor != 0 {
        let creature = e.mem.u32(base + SUMMONED_CREATURE);
        let has_free_process =
            typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, creature)) != 0 && {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, creature));
                typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0
            };
        if has_free_process {
            if !e.vcall(creature, SLOT_22C, &args![0u32]).bool() {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0089_d900,
                    crate::ai::actor_p3::actor_kill(
                        e,
                        crate::word_as(creature),
                        engine_core::Ptr::new(0),
                        0.0f32
                    )
                );
            }
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, creature));
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008f_eab0,
                crate::ai::process_actions::high_process_fade_and_delete(
                    e,
                    crate::word_as(process),
                    crate::word_as(creature)
                )
            );
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0080_b9e0,
                crate::magic::command_effect::command_effect_cleanup_commanded_actor(
                    e,
                    crate::word_as(creature),
                    crate::word_as(actor),
                    1u8
                )
            );
        } else {
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0080_b9e0,
                crate::magic::command_effect::command_effect_cleanup_commanded_actor(
                    e,
                    crate::word_as(creature),
                    crate::word_as(actor),
                    1u8
                )
            );
            e.vcall(creature, SLOT_C4, &args![1u32]);
        }
        e.mem.set_u32(base + SUMMONED_CREATURE, 0);
    }
    if e.mem.u8(base + CACHED) != 0
        && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this)) != 0
    {
        let spell = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040b800, crate::magic::effect_updates::magic_item_unload(e, crate::word_as(spell), crate::word_as(0u32)); registers spell, 0u32);
        e.mem.set_u8(base + CACHED, 0);
    }
}

// Typed from 00828b20
pub fn summon_compare_spots(e: &mut Engine, first: u32, second: u32) -> i32 {
    let reference: u32 = e.global(SORT_REFERENCE);
    let first_score =
        typed_call!(FAMILY, 0x0082_8dc0, summon_score_spot(e, reference, first)).to_bits();
    let reference: u32 = e.global(SORT_REFERENCE);
    let second_score =
        typed_call!(FAMILY, 0x0082_8dc0, summon_score_spot(e, reference, second)).to_bits();
    let first_score = x87_load32(first_score);
    let second_score = x87_load32(second_score);
    if second_score == first_score {
        return 0;
    }
    // FLD first; FLD second; FCOMPP; TEST AH,0x41; JNZ: -1 unless the second is greater.
    if second_score > first_score {
        1
    } else {
        -1
    }
}

// Typed from 00828ba0
pub fn summon_update(e: &mut Engine, this: Ptr, _unused: u32) {
    let base = this.addr();
    let actor = target_actor(e, this);
    let dispel = actor == 0
        || (e.mem.u8(base + PLACEMENT) != 0
            && (e.mem.u32(base + SUMMONED_CREATURE) == 0 || {
                let creature = e.mem.u32(base + SUMMONED_CREATURE);
                e.vcall(creature, SLOT_22C, &args![0u32]).bool()
            }));
    if dispel {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0080_4210,
            crate::magic::active_effect::active_effect_dispel(e, crate::word_as(this), false)
        );
        return;
    }
    let elapsed = x87_load32(e.mem.u32(base + ELAPSED_SECONDS));
    let appear = x87_load32(e.mem.u32(base + APPEAR_TIME));
    // FLD elapsed; FLD appear; FCOMPP; TEST AH,0x41; JP: on when below or equal.
    if appear <= elapsed && e.mem.u8(base + PLACEMENT) == 0 {
        typed_call!(FAMILY, 0x0082_94e0, summon_do_summon(e, this, actor));
        let player: u32 = e.global(PLAYER);
        if actor == player {
            typed_call!(FAMILY, 0x0082_9970, summon_limit_player_creatures(e, this));
        }
        e.mem.set_u8(base + PLACEMENT, 1);
    }
    if e.mem.u32(base + SUMMONED_CREATURE) != 0 {
        let creature = e.mem.u32(base + SUMMONED_CREATURE);
        if !e.vcall(creature, SLOT_22C, &args![0u32]).bool() {
            let creature = e.mem.u32(base + SUMMONED_CREATURE);
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0080_b8f0,
                crate::magic::command_effect::fn_0080b8f0(
                    e,
                    crate::word_as(creature),
                    crate::word_as(actor)
                )
            );
        }
    }
}

// Typed from 00828cb0
pub fn summon_find_spot(e: &mut Engine, this: Ptr, actor: u32, creature: u32, out: u32) -> bool {
    e.with_stack(4, |e, spots| {
        e.mem.set_u32(spots.addr(), 0);
        let count = typed_call!(
            FAMILY,
            0x0082_8da0,
            summon_candidate_spots(e, this, spots.addr(), actor, creature)
        );
        let block = e.mem.u32(spots.addr());
        if count <= 0 || block == 0 {
            return false;
        }
        e.set_global::<u32>(SORT_REFERENCE, actor);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_6f20,
            crate::crt::sort::qsort(
                e,
                crate::word_as(block),
                crate::word_as(count),
                0xcu32,
                0x0082_8b20u32
            )
        );
        let mut index = 0;
        while index < count {
            let spot = block.wrapping_add((index as u32).wrapping_mul(0xc));
            if typed_call!(FAMILY, 0x0082_8f00, summon_fits(e, this, creature, spot)) {
                break;
            }
            index += 1;
        }
        if index < count {
            let spot = block.wrapping_add((index as u32).wrapping_mul(0xc));
            copy_point(e, out, spot);
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(block))
            );
            return true;
        }
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(block))
        );
        false
    })
}

// Typed from 00828da0
pub fn summon_candidate_spots(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) -> i32 {
    0
}

// Typed from 00828dc0
pub fn summon_score_spot(e: &mut Engine, reference: u32, spot: u32) -> f32 {
    let near = x87_quiet_bits(e.global::<u32>(NEAR_DISTANCE));
    let far = x87_quiet_bits(e.global::<u32>(FAR_DISTANCE));
    e.with_stack(0x90, |e, frame| {
        // Locals at their offsets below the exe's EBP.
        let top = frame.addr() + 0x90;
        let local = |offset: u32| top - offset;
        let position = e.vcall(reference, SLOT_POSITION, &args![]).u32();
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(spot),
                crate::word_as(local(0x38)),
                crate::word_as(position)
            )
        );
        let distance = f64::from(engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(local(0x38)))
        ));
        let distance = x87_store32(distance);
        // The exe stores 1.0 first; every path below overwrites it.
        let factor = if x87_load32(near) > x87_load32(distance) {
            x87_store32(x87_div(x87_load32(distance), x87_m32(near)))
        } else if x87_load32(far) > x87_load32(distance) {
            let above = x87_sub(x87_load32(far), x87_m32(distance));
            let span = x87_sub(x87_load32(far), x87_m32(near));
            x87_store32(x87_div(above, span))
        } else {
            x87_store32(0.0)
        };
        let rotation = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0043_0830,
            crate::extra_data::objects::angles_of(e, crate::word_as(reference))
        );
        copy_point(e, local(0x24), rotation);
        for i in 0..9 {
            let word = e.global::<u32>(REFERENCE_MATRIX + 4 * i);
            e.mem.set_u32(local(0x60) + 4 * i, word);
        }
        let z_rotation = x87_quiet_bits(e.mem.u32(local(0x1c)));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0c90,
            crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                e,
                crate::word_as(local(0x60)),
                crate::word_as(z_rotation)
            )
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_45b0,
            crate::scene::maths::inverse(
                e,
                crate::word_as(local(0x60)),
                crate::word_as(local(0x84))
            )
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_3ae0,
            crate::scene::maths::row_times(
                e,
                crate::word_as(local(0x18)),
                crate::word_as(local(0x38)),
                crate::word_as(local(0x60))
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, crate::word_as(local(0x18)))
        );
        let x = x87_quiet_bits(e.mem.u32(local(0x18)));
        let r = f64::from(engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0040_8820,
            crate::animation::bone::abs_of(e, crate::word_as(x))
        ));
        let side = x87_store32(x87_sub(1.0, r));
        let side = x87_store32(x87_mul(x87_load32(side), x87_m32(side)));
        let y = x87_load32(e.mem.u32(local(0x14)));
        let ahead = x87_mul(x87_add(y, 1.0), e.global::<f64>(SCALE_FACTOR));
        let ahead = x87_store32(ahead);
        let score = x87_mul(x87_load32(factor), x87_m32(side));
        let score = x87_store32(x87_mul(score, x87_m32(ahead)));
        f32::from_bits(x87_quiet_bits(score))
    })
}

// Typed from 00828f00
/// Unnamed in the engine map (thiscall, `RET 8`: the creature and a spot; the frame is
/// 16-byte aligned): whether the creature summon_fits at the spot. Its bound size (`0050ebf0` of
/// `pAssociatedItem` cast through `__RTDynamicCast`; below the `double` at `010240c0` it is the
/// float at `0101e6ec`) makes a sphere shape (`0056e950` with `size * double at 01011588`
/// and 1) in a phantom (`0056e2d0`) added to the target actor's cell's world when there is a
/// cell;
/// a Havok query between two points `size * double at 01011588 + double at 01020758` above the
/// spot (`00439e90`, `004a3e00`, `00c9eba0`) decides: a hit (`00621210`, `005609f0`) means
/// false. Otherwise false also when the spot is below the target actor's water height
/// (`0057b0a0` against its position's z) or when a pick (`00458420` on `011dea10`) from the
/// actor's position to the spot, both raised by the `double` at `010240c0`, hits something
/// (`005c53f0`, `005609f0`); else true. The phantom is removed and the shape deleted (slot 0
/// with 1) on every path past the query, and the collectors, the phantom and its info are
/// destroyed before returning.
pub fn summon_fits(e: &mut Engine, this: Ptr, _unused: u32, spot: u32) -> bool {
    let actor = target_actor(e, this);
    let item = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0067_33e0,
        crate::multibound::getters::word_at_48(e, crate::word_as(this))
    );
    let bound = e
        .call(
            DYNAMIC_CAST,
            &args![item, 0u32, TYPE_TES_FORM, TYPE_BOUND_OBJECT, 0u32],
        )
        .u32();
    let mut size = x87_store32(f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_ebf0,
        crate::forms::object::bound_size(e, crate::word_as(bound))
    )));
    // TEST AH,0x05; JP: replaced only when below (ordered).
    if x87_load32(size) < e.global::<f64>(MINIMUM_BOUND) {
        size = x87_quiet_bits(e.global::<u32>(SMALLEST_BOUND_SCALE));
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x14u32)
    );
    let shape = if block == 0 {
        0
    } else {
        let radius = x87_mul(x87_load32(size), e.global::<f64>(SCALE_FACTOR));
        let radius = x87_quiet_bits(x87_store32(radius));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_e950, crate::cell_refs::components::bhk_sphere_shape_bhk_sphere_shape(e, crate::word_as(block), crate::word_as(radius), 1u8); words block, radius, 1u32).addr()
    };
    e.with_stack(0x9a0, |e, frame| {
        // The exe's EBP is 16-byte aligned; locals sit below it.
        let top = (frame.addr() + 0x990) & !0xf;
        let local = |offset: u32| top - offset;
        let phantom = local(0xb8);
        let info = local(0xa0);
        let first_collector = local(0x470);
        let second_collector = local(0x810);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_2290,
            crate::havok::cell_mopp::pack3(e, crate::word_as(local(0x40)), 0x26u32, 0u32, 0u32)
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_e090,
            crate::cell_refs::lifecycle::tesobjectrefr_query_2(e, crate::word_as(info))
        );
        let filter = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, local(0x40)));
        e.mem.set_u32(info, filter);
        let havok_shape = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_e750,
            crate::dispatch::scene::character_proxy(e, crate::word_as(shape))
        );
        e.mem.set_u32(local(0x9c), havok_shape);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_e120,
            crate::cell_refs::operations::tesobjectrefr_invoke_offset_2(
                e,
                crate::word_as(local(0x80))
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_e2d0,
            crate::cell_refs::components::bhk_simple_shape_phantom_bhk_simple_shape_phantom(
                e,
                crate::word_as(phantom),
                crate::word_as(info)
            )
        );
        if engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
        ) != 0
        {
            let cell = engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
            );
            let world = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_43c0,
                crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
            );
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_5810,
                crate::havok::world_object::add(e, crate::word_as(phantom), crate::word_as(world))
            );
        }
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, local(0xd0)));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_0ff0,
            crate::havok::camera_caster::all_cd_point_collector_construct(
                e,
                crate::word_as(first_collector)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_0ff0,
            crate::havok::camera_caster::all_cd_point_collector_construct(
                e,
                crate::word_as(second_collector)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_1290,
            crate::havok::camera_caster::linear_cast_input_init(e, crate::word_as(local(0x830)))
        );
        for (vector, point, combined, height) in [
            (local(0xd0), local(0x840), local(0x84c), local(0x834)),
            (local(0x830), local(0x85c), local(0x868), local(0x850)),
        ] {
            let lift = x87_add(
                x87_mul(x87_load32(size), e.global::<f64>(SCALE_FACTOR)),
                e.global::<f64>(QUERY_LIFT),
            );
            e.mem.set_u32(height, x87_store32(lift));
            let lift = x87_quiet_bits(e.mem.u32(height));
            let offset = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, point, 0.0f32, 0.0f32, lift)
            );
            let raised = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0043_9e90,
                crate::pathing::point::add(
                    e,
                    crate::word_as(spot),
                    crate::word_as(combined),
                    crate::word_as(offset)
                )
            )
            .addr();
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x004a_3e00,
                crate::dispatch::math::havok_vector(
                    e,
                    crate::word_as(vector),
                    crate::word_as(raised)
                )
            );
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_eba0,
            crate::havok::camera_caster::world_linear_cast(
                e,
                crate::word_as(phantom),
                crate::word_as(local(0xd0)),
                crate::word_as(local(0x830)),
                crate::word_as(second_collector),
                crate::word_as(first_collector)
            )
        );
        let result = e
            .call(COLLECTOR_RESULT, &args![first_collector, local(0x869)])
            .u32();
        let summon_fits = if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_09f0,
            crate::cell_refs::fields::tesobjectrefr_read_i8(e, crate::word_as(result))
        ) {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_f420,
                crate::havok::methods::bhk_phantom_remove(e, crate::word_as(phantom))
            );
            if shape != 0 {
                e.vcall(shape, 0, &args![1u32]);
            }
            false
        } else {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_f420,
                crate::havok::methods::bhk_phantom_remove(e, crate::word_as(phantom))
            );
            if shape != 0 {
                e.vcall(shape, 0, &args![1u32]);
            }
            let water = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_b0a0, crate::cell_refs::reference_streams::tes_object_refr_get_relevant_water_height(e, crate::word_as(actor)); registers actor).f64();
            let position = e.vcall(actor, SLOT_POSITION, &args![]).u32();
            let z = x87_load32(e.mem.u32(position + 8));
            // FCOMP; TEST AH,0x05; JP: fails only when below (ordered).
            if z < water {
                false
            } else {
                let pick = local(0x950);
                let pick_word = local(0x954);
                let from = local(0x960);
                let to = local(0x96c);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_3c20, crate::cell_refs::decal_picks::fn_004a3c20(e, crate::word_as(pick)));
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x008c_71b0,
                    crate::dispatch::refs::store_word(e, crate::word_as(pick_word), 0u32)
                );
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_39f0,
                    crate::cell_refs::methods::bgsdecalmanager_set_mask(
                        e,
                        crate::word_as(pick_word),
                        0x26u32
                    )
                );
                let word = e.mem.u32(pick_word);
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_3f70,
                    crate::cell_refs::reference_lifecycle::initialize_frame_bytes(
                        e,
                        crate::word_as(pick),
                        crate::word_as(word)
                    )
                );
                let position = e.vcall(actor, SLOT_POSITION, &args![]).u32();
                copy_point(e, from, position);
                let raised = x87_add(
                    x87_load32(e.mem.u32(from + 8)),
                    e.global::<f64>(MINIMUM_BOUND),
                );
                e.mem.set_u32(from + 8, x87_store32(raised));
                copy_point(e, to, spot);
                let raised = x87_add(
                    x87_load32(e.mem.u32(to + 8)),
                    e.global::<f64>(MINIMUM_BOUND),
                );
                e.mem.set_u32(to + 8, x87_store32(raised));
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_3da0, crate::cell_refs::decal_picks::fn_004a3da0(e, crate::word_as(pick), crate::word_as(from)));
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_3eb0, crate::cell_refs::decal_picks::fn_004a3eb0(e, crate::word_as(pick), crate::word_as(to)));
                let tes: u32 = e.global(TES);
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_8420,
                    crate::cell_refs::tes_p2::tes_pick(
                        e,
                        crate::word_as(tes),
                        crate::word_as(pick)
                    )
                );
                let result = e
                    .call(PICK_RESULT, &args![local(0x920), local(0x96d)])
                    .u32();
                !engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_09f0,
                    crate::cell_refs::fields::tesobjectrefr_read_i8(e, crate::word_as(result))
                )
            }
        };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_11b0,
            crate::havok::camera_caster::all_cd_point_collector_destructor(
                e,
                crate::word_as(second_collector)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_11b0,
            crate::havok::camera_caster::all_cd_point_collector_destructor(
                e,
                crate::word_as(first_collector)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_eec0,
            crate::havok::lifecycle::bhk_simple_shape_phantom_destructor(
                e,
                crate::word_as(phantom)
            )
        );
        engine_core::typed_call!(
            crate::refr_3d::FAMILY,
            0x0056_ea90,
            crate::refr_3d::collision::fn_0056ea90(e, crate::word_as(info))
        );
        summon_fits
    })
}

// Typed from 008294e0
pub fn summon_do_summon(e: &mut Engine, this: Ptr, _unused: u32) {
    let base = this.addr();
    let actor = target_actor(e, this);
    if actor == 0 {
        return;
    }
    let item = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0067_33e0,
        crate::multibound::getters::word_at_48(e, crate::word_as(this))
    );
    let form = e
        .call(
            DYNAMIC_CAST,
            &args![item, 0u32, TYPE_TES_FORM, TYPE_BOUND_OBJECT, 0u32],
        )
        .u32();
    if form == 0 {
        print_setting_name(e, this, NO_ASSOCIATED_CREATURE);
        return;
    }
    let world_space = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(actor)
        )
    );
    let cell = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
    );
    let handler: u32 = e.global(DATA_HANDLER);
    let reference = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_98a0,
        crate::forms::plugin_loading::place_reference_in_world(
            e,
            crate::word_as(handler),
            crate::word_as(form),
            crate::word_as(base + APPEAR_LOCATION),
            crate::word_as(base + APPEAR_ROTATION),
            crate::word_as(cell),
            crate::word_as(world_space),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    ))
    .u32();
    if reference != 0 {
        if e.vcall(reference, SLOT_IS_ACTOR, &args![]).bool() {
            e.mem.set_u32(base + SUMMONED_CREATURE, reference);
            let creature = e.mem.u32(base + SUMMONED_CREATURE);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5830,
                crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                    e,
                    crate::word_as(creature),
                    crate::word_as(base + APPEAR_LOCATION)
                )
            );
            let creature = e.mem.u32(base + SUMMONED_CREATURE);
            e.vcall(creature, SLOT_1FC, &args![0u32]);
            let creature = e.mem.u32(base + SUMMONED_CREATURE);
            e.vcall(creature, SLOT_260, &args![]);
            let creature = e.mem.u32(base + SUMMONED_CREATURE);
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0080_b850,
                crate::magic::command_effect::command_effect_init_commanded_actor(
                    e,
                    crate::word_as(creature),
                    crate::word_as(actor)
                )
            );
            let creature = e.mem.u32(base + SUMMONED_CREATURE);
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, creature));
            e.vcall(process, PROCESS_SLOT_694, &args![1u32]);
        } else {
            let name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
            );
            e.call(PRINT, &args![SUMMONED_A_NON_ACTOR, name]);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_4930,
                crate::cell_refs::refr_lifecycle::set_delete(e, crate::word_as(reference), 1u8)
            );
        }
    } else if form == 0 {
        // Unreachable: a null form returned above.
        print_setting_name(e, this, UNABLE_TO_CREATE_REFERENCE);
    }
}

/// `"GAME EFFECTS: %s effect has no associated creature"` (`0107c37c`),
/// `"GAME EFFECTS: %s summoned a non-actor."` (`0107c354`) and
/// `"DEFAULT: %s effect unable to create reference."` (`0107c324`).
const NO_ASSOCIATED_CREATURE: u32 = 0x0107_c37c;
const SUMMONED_A_NON_ACTOR: u32 = 0x0107_c354;
const UNABLE_TO_CREATE_REFERENCE: u32 = 0x0107_c324;

/// Prints the effect setting's name (`007df1d0`, `004046b0` into a stack string, `00559450`)
/// with `format` (`005b5e40`) and destroys the string (`004037d0`).
fn print_setting_name(e: &mut Engine, this: Ptr, format: u32) {
    e.with_stack(8, |e, text| {
        let setting = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_f1d0,
            crate::interface::stats_menu::fn_007df1d0(e, crate::word_as(this))
        );
        let string = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_46b0,
            crate::magic::operations::effectitem_query_offset(
                e,
                crate::word_as(setting),
                crate::word_as(text)
            )
        )
        .addr();
        let name = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, string));
        e.call(PRINT, &args![format, name]);
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(text))
        );
    });
}

// Typed from 00829720
pub fn summon_get_save_size(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    let mut size = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_6da0,
        crate::magic::methods::value_and_conditions_effect_get_save_size(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
    size = size.wrapping_add(4);
    size = size.wrapping_add(1);
    if e.mem.u32(this.addr() + SUMMONED_CREATURE) == 0 {
        size = size.wrapping_add(4);
        size = size.wrapping_add(0xc);
        size = size.wrapping_add(0xc);
    }
    size
}

// Typed from 008297a0
pub fn summon_save_game(e: &mut Engine, this: Ptr, argument: u32) {
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_6de0,
        crate::magic::associated_item_effect::associated_item_effect_save_game(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
    e.with_stack(4, |e, id| {
        e.mem.set_u32(id.addr(), 0);
        if e.mem.u32(base + SUMMONED_CREATURE) != 0 {
            let creature = e.mem.u32(base + SUMMONED_CREATURE);
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, creature));
            e.mem.set_u32(id.addr(), form_id);
        }
        let save = save_game(e);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_7a10,
            crate::forms::record_streams::tes_save_load_game_save_numeric_id(
                e,
                crate::word_as(save),
                crate::word_as(id),
                crate::word_as(4u32)
            )
        );
    });
    let save = save_game(e);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79b0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy(
            e,
            crate::word_as(save),
            crate::word_as(base + TARGET_SET),
            1u32
        )
    );
    if e.mem.u32(base + SUMMONED_CREATURE) == 0 {
        let save = save_game(e);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79b0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy(
                e,
                crate::word_as(save),
                crate::word_as(base + APPEAR_TIME),
                4u32
            )
        );
        let save = save_game(e);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79b0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy(
                e,
                crate::word_as(save),
                crate::word_as(base + APPEAR_LOCATION),
                0xcu32
            )
        );
        let save = save_game(e);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79b0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy(
                e,
                crate::word_as(save),
                crate::word_as(base + APPEAR_ROTATION),
                0xcu32
            )
        );
    }
}

// Typed from 00829850
pub fn summon_load_game(e: &mut Engine, this: Ptr, argument: u32) {
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_6e30,
        crate::magic::associated_item_effect::associated_item_effect_load_game(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
    e.with_stack(4, |e, id| {
        let save = save_game(e);
        let answer = u8::from(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_7aa0,
            crate::forms::actor_forms::tes_save_load_game_load_numeric_id(
                e,
                crate::word_as(save),
                crate::word_as(id),
                crate::word_as(4u32)
            )
        ));
        let creature = e.mem.u32(id.addr());
        e.mem.set_u32(base + SUMMONED_CREATURE, creature);
        let save = save_game(e);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79e0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                e,
                crate::word_as(save),
                crate::word_as(base + TARGET_SET),
                1u32
            )
        );
        if creature == 0 && answer == 0 {
            let save = save_game(e);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(save),
                    crate::word_as(base + APPEAR_TIME),
                    4u32
                )
            );
            let save = save_game(e);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(save),
                    crate::word_as(base + APPEAR_LOCATION),
                    0xcu32
                )
            );
            let save = save_game(e);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(save),
                    crate::word_as(base + APPEAR_ROTATION),
                    0xcu32
                )
            );
            e.mem.set_u8(base + PLACEMENT, 0);
        } else {
            e.mem.set_u8(base + PLACEMENT, 1);
        }
    });
}

// Typed from 00829900
pub fn summon_init_load_game(e: &mut Engine, this: Ptr, argument: u32) {
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_6e70,
        crate::magic::associated_item_effect::associated_item_effect_init_load_game(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
    let id = e.mem.u32(base + SUMMONED_CREATURE);
    if id == 0 {
        return;
    }
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    let creature = e
        .call(
            DYNAMIC_CAST,
            &args![form, 0u32, TYPE_TES_FORM, TYPE_ACTOR, 0u32],
        )
        .u32();
    e.mem.set_u32(base + SUMMONED_CREATURE, creature);
    if e.mem.u32(base + SUMMONED_CREATURE) == 0 {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0080_4210,
            crate::magic::active_effect::active_effect_dispel(e, crate::word_as(this), true)
        );
    }
}

// Typed from 00829970
pub fn summon_limit_player_creatures(e: &mut Engine, _this: Ptr) {
    let player: u32 = e.global(PLAYER);
    let target = player.wrapping_add(PLAYER_MAGIC_TARGET);
    let mut node = e.vcall(target, SLOT_ACTIVE_EFFECT_LIST, &args![]).u32();
    let mut oldest = 0u32;
    let mut best = x87_quiet_bits(e.global::<u32>(START_ELAPSED));
    let mut count = 0i32;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let effect = e.mem.u32(slot);
        let setting = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_f1d0,
            crate::interface::stats_menu::fn_007df1d0(e, crate::word_as(effect))
        );
        if engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_64b0,
            crate::magic::effect_item_list::archetype_flagged(e, crate::word_as(setting))
        ) && engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_3e60,
            crate::dispatch::forward::effectitem_forward(e, crate::word_as(setting), 0x40000u32)
        ) {
            count = count.wrapping_add(1);
            let elapsed = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006b_9130,
                crate::pathing::search::second_float(e, crate::word_as(effect))
            );
            // FLD best; FCOMPP; TEST AH,0x05; JP: on only when best is below (ordered).
            if x87_load32(best) < elapsed {
                oldest = effect;
                best = x87_store32(engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x006b_9130,
                    crate::pathing::search::second_float(e, crate::word_as(effect))
                ));
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    if oldest != 0 {
        let limit = e
            .call(SETTING_INT_VALUE, &args![SUMMON_LIMIT_SETTING])
            .u32();
        if count > e.mem.u32(limit) as i32 {
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0080_4210,
                crate::magic::active_effect::active_effect_dispel(e, crate::word_as(oldest), false)
            );
        }
    }
}

/// This module's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_d4b0, summon_check_target(Ptr, u32) -> bool),
        entry!(0x0082_8470, summon_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0082_8560, summon_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0082_8590, summon_destroy(Ptr)),
        entry!(0x0082_8610, summon_copy(Ptr) -> u32),
        entry!(0x0082_8760, summon_make(u32, u32, u32) -> u32),
        entry!(0x0082_87e0, summon_start(Ptr)),
        entry!(0x0082_89e0, summon_finish(Ptr)),
        entry!(0x0082_8b20, summon_compare_spots(u32, u32) -> i32),
        entry!(0x0082_8ba0, summon_update(Ptr, u32)),
        entry!(0x0082_8cb0, summon_find_spot(Ptr, u32, u32, u32) -> bool),
        entry!(0x0082_8da0, summon_candidate_spots(Ptr, u32, u32, u32) -> i32),
        entry!(0x0082_8dc0, summon_score_spot(u32, u32) -> f32),
        entry!(0x0082_8f00, summon_fits(Ptr, u32, u32) -> bool),
        entry!(0x0082_94e0, summon_do_summon(Ptr, u32)),
        entry!(0x0082_9720, summon_get_save_size(Ptr, u32) -> u16),
        entry!(0x0082_97a0, summon_save_game(Ptr, u32)),
        entry!(0x0082_9850, summon_load_game(Ptr, u32)),
        entry!(0x0082_9900, summon_init_load_game(Ptr, u32)),
        entry!(0x0082_9970, summon_limit_player_creatures(Ptr)),
    ]
}
