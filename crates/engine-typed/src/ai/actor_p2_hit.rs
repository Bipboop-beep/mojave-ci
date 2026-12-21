//! The hit effects of the `Actor` source unit's part 2 (batch ai-004): what the game shows and
//! plays when an actor is hit.
//!
//! - The impact sounds (`0088e1e0`): the sound set of the hit's explicit source, of a creature
//!   target (its sound 9 and its set) or the global default, the entry of the actor's material,
//!   its sounds played at the hit position when the listener is within their range, and the
//!   material-4 sounds after them while the actor's power armor flag is set.
//! - The hit effects (`0088e8d0`): the player's points for the damage, the test whether the hit is
//!   shown (the combat load, the distance, the visibility test), the blood's impact data (JIP LN
//!   NVSE's G120 seam, `0088ebaa`), the impact decal on the cell with the hit body parts, the
//!   blood sound and spurt, and the second decal where a short ray from the hit point meets
//!   something of the actor.
//!
//! **Native.** The AI family's own functions are typed calls (the power armor test, the current
//! weapon, the node's parent), as are the other families' (the leaves, the points, the extra
//! data's form and sound handle, the audio and setting readers, the cell's Havok world, the
//! settings' words, the parent cell, the scope timer, the reference of a 3D node, the collidable's
//! object, `_ftol2`). Every slot is called through the slot, and every other callee by address,
//! as the exe calls it; the sound set's entry (`0058e9d0`) and the sound's position (`00ad8b60`)
//! stay calls by address, as a fix can override them. The frames keep the exe's locals where the
//! translation keeps them.
//!
//! **Threads and floats.** These run on main and on the AI threads, so the family's row says both.
//! The computed floats are the exe's x87 steps at the running thread's precision
//! (`engine_core::x87`: the ray's lowered direction, the decal colour's quotients, the armor
//! hit's scale), stored as the exe stores them; a moved float the exe pushes through `FLD` is
//! quieted as `FLD` quiets it, and the comparisons are the exe's `FCOMP` and flag tests.

use super::actor_melee::collector_list;
use super::actor_melee::reference_for_3d;
use super::mobile_object::subtract;
use super::{
    actor_core_values, actor_dismember, actor_frame, actor_p6, actor_step, actor_update, FAMILY,
};
use crate::{
    ai_queries, crt, dispatch, draw, extra_data, game_update, havok, multibound, pathing, scene,
};
use engine_core::extend::jip_patches;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_div, x87_load32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// The player.
const PLAYER: u32 = 0x011d_ea3c;
/// `TES`.
const TES: u32 = 0x011d_ea10;
/// The vector the impact sounds start their direction from.
const SCALE_VECTOR: u32 = 0x011f_426c;
/// The global word used as the sound source when the impact names none and the target is no
/// creature.
const IMPACT_DEFAULT_SOURCE: u32 = 0x011c_a278;
/// The combat manager's pointer, the combatant limit's setting and the hit effects' range
/// setting.
const COMBAT_MANAGER_POINTER: u32 = 0x011f_1958;
const COMBATANT_LIMIT_OBJECT: u32 = 0x011d_f780;
const HIT_EFFECT_RANGE_OBJECT: u32 = 0x011c_e26c;
/// The second decal's distance limit setting.
const HIT_SECOND_RANGE_OBJECT: u32 = 0x011c_ef8c;
/// The source file name the scope timer gets (the actor source unit's path).
const ACTOR_SOURCE_FILE_NAME: u32 = 0x0108_4918;
/// The exe's doubles: 0.0, 0.5, the colour byte divisor 255.0 and the armor hit's factor 1.5.
const DOUBLE_ZERO: u32 = 0x0101_2060;
const DOUBLE_HALF: u32 = 0x0101_1588;
const COLOR_BYTE_DIVISOR: u32 = 0x0101_e568;
const ARMOR_HIT_SCALE_FACTOR: u32 = 0x0101_6ff0;
/// The exe's floats: the visibility test's last argument and the second decal's scale (both
/// 32.0, one constant), the random byte's maximum, the direction offset's bounds, the direction's
/// scale, the ray's reach and the second record's float.
const HIT_VISIBILITY_ARGUMENT: u32 = 0x0101_e340;
const HIT_SECOND_DECAL_SCALE: u32 = 0x0101_e340;
const HIT_RANDOM_MAX: u32 = 0x0101_e570;
const HIT_OFFSET_MIN: u32 = 0x0107_5a9c;
const HIT_OFFSET_MAX: u32 = 0x0103_0ff0;
const HIT_DIRECTION_SCALE: u32 = 0x0101_62c0;
const HIT_RAY_REACH: u32 = 0x0102_31a0;
const HIT_RECORD_FLOAT: u32 = 0x0101_e574;

const SOUND_SET_ENTRY: u32 = 0x0058_e9d0;
const AUDIO_GET_SOUND_HANDLE_BY_FILENAME: u32 = 0x00ad_7480;
const SOUND_HANDLE_SET_POSITION: u32 = 0x00ad_8b60;
/// Callees by address of the hit effects: the player's statistic, the combatant count, the
/// visibility test, the random numbers, the default sound set source, the decal's scale bounds,
/// construction, flag and caster, the collector's construction, collection and destruction, the
/// list's entry, the hit record's construction and the cell's hit, the collision record, the
/// object of a collidable, the spurt.
const RANDOM_ANGLE: u32 = 0x004a_4240;
const RANDOM_FLOAT: u32 = 0x0047_6b70;
const DECAL_SCALE_MIN: u32 = 0x004a_40a0;
const DECAL_SCALE_MAX: u32 = 0x004a_40c0;
const HIT_RECORD_CONSTRUCT: u32 = 0x004a_37b0;

const PICK_CONSTRUCT: u32 = 0x004a_3c20;
const PICK_SET_START: u32 = 0x004a_3da0;
const PICK_SET_END: u32 = 0x004a_3eb0;
const TES_CELL_AT_POINT: u32 = 0x0045_19d0;
const REFERENCE_FORM_TEST: u32 = 0x004a_1060;
const DECAL_FIELD_FLOAT_A: u32 = 0x004a_41c0;
const DECAL_FIELD_FLOAT_B: u32 = 0x004a_40e0;
const DECAL_FIELD_FLOAT_D: u32 = 0x0059_8040;

/// Slots: the player's position (`0x1f4`), the impact target's creature test (`0x21c`), the base
/// form part's material (`0x58`), the actor value owner's value (`0x08`), the actor's 3D
/// (`0x1d0`), its test for the melee kinds (`0x218`) and the actor flag (`0x360`), the sound
/// member's name (`0x14`), the hit's second object's test (`0x224`), the base form's body part
/// data (`0x180`) and the cell object's ray cast (`0xc8`).
const VSLOT_POSITION: u32 = 0x1f4;
const VSLOT_TARGET_TEST: u32 = 0x21c;
const VSLOT_MATERIAL: u32 = 0x58;
const VSLOT_OWNER_VALUE: u32 = 0x08;
const VSLOT_GET_3D: u32 = 0x1d0;
const VSLOT_TEST_0X218: u32 = 0x218;
const VSLOT_ACTOR_FLAG: u32 = 0x360;
const VSLOT_SOUND_NAME: u32 = 0x14;
const VSLOT_HIT_OBJECT_TEST: u32 = 0x224;
const VSLOT_BODY_PART_DATA: u32 = 0x180;
const VSLOT_CAST_RAY: u32 = 0xc8;

/// The flags the impact sounds are played with, the creature sound's number, the secondary
/// material, the actor value the armor test asks, the second ray's filter layer, the cell hit's
/// kinds and the decal's ray kind.
const IMPACT_SOUND_FLAGS: u32 = 0x4102;
const CREATURE_IMPACT_SOUND: u32 = 9;
const SECONDARY_MATERIAL: u32 = 4;
const ARMOR_VALUE: u32 = 0x37;
const HIT_RAY_FILTER_LAYER: u32 = 0x27;
const FIRST_DECAL_HIT_KIND: u32 = 2;
const SECOND_DECAL_HIT_KIND: u32 = 1;
const RAY_KIND: u32 = 0xffff_ffff;

/// Reads the three words of a vector.
fn vector_words(e: &Engine, address: u32) -> [u32; 3] {
    [0, 4, 8].map(|offset| e.mem.u32(address.wrapping_add(offset)))
}

/// Writes three words.
fn set_vector_words(e: &mut Engine, address: u32, words: [u32; 3]) {
    for (offset, word) in [0u32, 4, 8].into_iter().zip(words) {
        e.mem.set_u32(address.wrapping_add(offset), word);
    }
}

/// The low byte of a word (`AL`).
fn low_byte(word: u32) -> u8 {
    word.to_le_bytes()[0]
}

/// The extra data's base form (`004181e0`).
fn base_form(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, this)
    )
}

/// The actor's material: its base form part's slot `0x58`.
fn material_of(e: &mut Engine, this: u32) -> u32 {
    let base = base_form(e, this);
    e.vcall(base.wrapping_add(0x30), VSLOT_MATERIAL, &args![])
        .u32()
}

/// The reference's parent cell (`008d6f30`).
fn parent_cell(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, this)
    )
}

/// The cell's Havok world (`004543c0`), 0 without a cell.
fn cell_object(e: &mut Engine, cell: u32) -> u32 {
    if cell == 0 {
        return 0;
    }
    typed_call!(
        game_update::FAMILY,
        0x0045_43c0,
        game_update::cell_frame::cell_havok_world(e, cell)
    )
}

/// The sound set source's entry for `material` and its sound (`006733e0`), zeros without a source.
fn entry_and_sound(e: &mut Engine, source: u32, material: u32) -> (u32, u32) {
    let entry = if source != 0 {
        e.call(SOUND_SET_ENTRY, &args![source, material]).u32()
    } else {
        0
    };
    (entry, entry_sound(e, entry))
}

/// The sound set entry's sound (`006733e0`), 0 without an entry.
fn entry_sound(e: &mut Engine, entry: u32) -> u32 {
    if entry == 0 {
        return 0;
    }
    typed_call!(
        multibound::FAMILY,
        0x0067_33e0,
        multibound::getters::word_at_48(e, Ptr::new(entry))
    )
}

/// The `float` result of a call in `ST0`, stored as the exe stores it.
fn call_float(e: &mut Engine, addr: u32, words: &[u32]) -> f32 {
    e.call(addr, words).f32()
}

/// A random number between two floats (`00476b70`).
fn random_float(e: &mut Engine, low: f32, high: f32) -> f32 {
    call_float(e, RANDOM_FLOAT, &args![low, high])
}

/// The decal definition's random scale between its bounds.
fn random_decal_scale(e: &mut Engine, entry: u32) -> f32 {
    let high = call_float(e, DECAL_SCALE_MAX, &args![entry]);
    let low = call_float(e, DECAL_SCALE_MIN, &args![entry]);
    random_float(e, low, high)
}

/// `a + b` into `out` (`00439e90`); answers `out`.
fn add(e: &mut Engine, a: u32, out: u32, b: u32) -> u32 {
    typed_call!(
        pathing::FAMILY,
        0x0043_9e90,
        pathing::point::add(e, Ptr::new(a), Ptr::new(out), Ptr::new(b))
    )
    .addr()
}

/// `factor * vector` into `out` (`004a3760`); answers `out`.
fn scaled(e: &mut Engine, out: u32, factor: f32, vector: u32) -> u32 {
    typed_call!(
        pathing::FAMILY,
        0x004a_3760,
        pathing::point::scaled(e, Ptr::new(out), factor, Ptr::new(vector))
    )
    .addr()
}

/// The vector's length (`00457990`).
fn length(e: &mut Engine, vector: u32) -> f32 {
    typed_call!(
        pathing::FAMILY,
        0x0045_7990,
        pathing::point::length(e, Ptr::new(vector))
    )
}

/// The vector normalized in place (`004a0c10`).
fn normalize(e: &mut Engine, vector: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x004a_0c10,
        dispatch::math::normalize(e, Ptr::new(vector))
    );
}

/// The empty constructor of a point (`006815c0`).
fn new_point(e: &mut Engine, point: u32) {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
}

/// The empty destructor (`00483710`).
fn nothing(e: &mut Engine, this: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, this)
    );
}

/// The address `this + 0x10` (`00460140`).
fn at_10(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0046_0140,
        dispatch::refs::at_10(e, Ptr::new(this))
    )
    .addr()
}

/// The list's count (`00726070`), as the signed word the exe compares.
fn list_count(e: &mut Engine, list: u32) -> i32 {
    let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list));
    i32::from_le_bytes(count.to_le_bytes())
}

/// The collidable's 3D object (`00c7fa90`).
fn collidable_object(e: &mut Engine, collidable: u32) -> u32 {
    typed_call!(
        havok::FAMILY,
        0x00c7_fa90,
        havok::world::scene_object_of(e, Ptr::new(collidable))
    )
}

/// Plays `sound` through the handle at `handle` at `position` when the listener's `distance` is
/// below the sound's range (its record's byte +1, in hundreds of units).
#[allow(clippy::neg_cmp_op_on_partial_ord)]
fn play_impact_sound(
    e: &mut Engine,
    handle: u32,
    scratch: u32,
    sound: u32,
    distance: f32,
    position: [u32; 3],
) {
    let record = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_75d0,
        crate::cell_refs::reference_updates::copy_water_matrix(
            e,
            crate::word_as(sound),
            crate::word_as(scratch)
        )
    );
    let range = i32::from(e.mem.u8(record.wrapping_add(1))) * 100;
    if !(f64::from(distance) < f64::from(range)) {
        return;
    }
    let name = typed_call!(
        crate::dispatch::FAMILY,
        0x0051_1840,
        crate::dispatch::forward::forward_to_member_get_location_name(e, crate::word_as(sound))
    );
    let audio = typed_call!(
        game_update::FAMILY,
        0x0045_3a70,
        game_update::readers::audio(e)
    );
    let temporary = scratch + 0x30;
    let made = e
        .call(
            AUDIO_GET_SOUND_HANDLE_BY_FILENAME,
            &args![audio, temporary, name, IMPACT_SOUND_FLAGS, sound],
        )
        .u32();
    typed_call!(
        extra_data::FAMILY,
        0x0041_8900,
        extra_data::access::sound_handle_copy(e, handle, made)
    );
    nothing(e, temporary);
    let [x, y, z] = position.map(x87_quiet_bits);
    e.call(SOUND_HANDLE_SET_POSITION, &args![handle, x, y, z]);
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8830,
        crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
    );
}

// Typed from 0088e1e0
/// Plays the impact sounds of a hit described by `impact` (the target reference at +0, the
/// attacker at +4, an explicit sound source at +0x30, the position at +0x38). The sound set comes
/// from the explicit source, from the target when it is a creature (its sound 9 and its set), or
/// from the global default; without any the function ends. The entry's sounds play at the hit
/// position (the player's own position for the player's hits, at distance 0) when the listener is
/// within their range; with the actor's power armor flag the set's material-4 sounds follow.
pub fn impact_sounds(e: &mut Engine, this: Ptr, impact: Ptr) {
    let player = e.mem.u32(PLAYER);
    let hit = impact.addr();
    let secondary = typed_call!(FAMILY, 0x008b_a410, actor_step::power_armor_test(e, this)) != 0;
    e.with_stack(0x100, |e, frame| {
        let position = frame.addr();
        let direction = position + 0x10;
        let difference = position + 0x20;
        let handle = position + 0x30;
        let scratch = position + 0x40;
        set_vector_words(e, position, vector_words(e, hit.wrapping_add(0x38)));
        set_vector_words(e, direction, vector_words(e, SCALE_VECTOR));
        let mut distance = 0.0f32;
        if e.mem.u32(hit.wrapping_add(4)) != player {
            let listener = typed_call!(
                crate::forms::FAMILY,
                0x0052_4c90,
                crate::forms::methods::tesobjectweap_read_global(e)
            );
            let listener_position = typed_call!(
                draw::FAMILY,
                0x0045_bb80,
                draw::packet::world_translate(e, listener)
            );
            let result = subtract(e, position, difference, listener_position);
            set_vector_words(e, direction, vector_words(e, result));
            distance = length(e, direction);
        } else {
            let player_position = e.vcall(player, VSLOT_POSITION, &args![]).u32();
            set_vector_words(e, position, vector_words(e, player_position));
        }
        let material = material_of(e, this.addr());
        typed_call!(
            extra_data::FAMILY,
            0x0041_a250,
            extra_data::access::sound_handle_init(e, handle)
        );
        let explicit_source = e.mem.u32(hit.wrapping_add(0x30));
        let mut source = 0;
        let mut creature = false;
        let test_target = |e: &mut Engine, expected: bool| {
            let target = e.mem.u32(hit);
            target != 0 && e.vcall(target, VSLOT_TARGET_TEST, &args![]).bool() == expected
        };
        if explicit_source != 0 {
            source = explicit_source;
        } else if test_target(e, true) {
            creature = true;
        } else if test_target(e, false) {
            source = e.mem.u32(IMPACT_DEFAULT_SOURCE);
        } else {
            nothing(e, handle);
            return;
        }
        let mut set_entry = 0;
        let mut third = 0;
        let mut sound_set = 0;
        if creature {
            let target = e.mem.u32(hit);
            let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, target));
            if form != 0 {
                third = typed_call!(crate::forms::FAMILY, 0x005f_92d0, crate::forms::creature::pick_sound(e, crate::word_as(form), CREATURE_IMPACT_SOUND));
                sound_set = engine_core::typed_call!(crate::forms::FAMILY, 0x005f_9b30, crate::forms::unplaced_a_006::creature_word_14c(e, crate::word_as(form)); registers form).u32();
            }
            if sound_set != 0 {
                set_entry = e.call(SOUND_SET_ENTRY, &args![sound_set, material]).u32();
            }
        } else if source != 0 {
            sound_set = typed_call!(
                FAMILY,
                0x008d_8ac0,
                super::fields::middle_high_process_get_face_skinned_node(e, crate::word_as(source))
            )
            .addr();
            if sound_set != 0 {
                set_entry = e.call(SOUND_SET_ENTRY, &args![sound_set, material]).u32();
            }
        }
        let (mut first, mut second) = (0, 0);
        if set_entry != 0 {
            first = typed_call!(
                crate::magic::FAMILY,
                0x0068_a810,
                crate::magic::fields::bstempeffectparticle_read_u32_at_4c(
                    e,
                    crate::word_as(set_entry)
                )
            );
            second = typed_call!(
                crate::magic::FAMILY,
                0x0068_a830,
                crate::magic::fields::bstempeffectparticle_read_u32_at_50(
                    e,
                    crate::word_as(set_entry)
                )
            );
        }
        let at = vector_words(e, position);
        for sound in [first, second, third] {
            if sound != 0 {
                play_impact_sound(e, handle, scratch, sound, distance, at);
            }
        }
        if secondary {
            let set_entry = if sound_set != 0 {
                e.call(SOUND_SET_ENTRY, &args![sound_set, SECONDARY_MATERIAL])
                    .u32()
            } else {
                0
            };
            if set_entry != 0 {
                let first = typed_call!(
                    crate::magic::FAMILY,
                    0x0068_a810,
                    crate::magic::fields::bstempeffectparticle_read_u32_at_4c(
                        e,
                        crate::word_as(set_entry)
                    )
                );
                if first != 0 {
                    play_impact_sound(e, handle, scratch, first, distance, at);
                }
                let second = typed_call!(
                    crate::magic::FAMILY,
                    0x0068_a830,
                    crate::magic::fields::bstempeffectparticle_read_u32_at_50(
                        e,
                        crate::word_as(set_entry)
                    )
                );
                if second != 0 {
                    play_impact_sound(e, handle, scratch, second, distance, at);
                }
            }
        }
        nothing(e, handle);
    });
}

// Typed from 0088e8d0, read against fnv_decomp
/// The hit effects of an attack on the actor. `hit` is the hit record (the target reference at
/// +0, the second object at +8, the kind at +0x10, the points at +0x14, the position at +0x38,
/// the direction at +0x44). Inside the exe's scope timer: when the actor allows it (`0087f260`)
/// and `damage` is above zero, the player's points are counted and, when the hit is shown, the
/// impact decal is cast on the cell, the blood sound and spurt of the impact data play, and a
/// short ray from the hit point puts a second decal on what of the actor it meets. The exe's
/// unreachable tail after the second loop is left out.
pub fn hit_effects(e: &mut Engine, this: Ptr, damage: f32, hit: Ptr) {
    e.with_stack(0x890, |e, frame| {
        let frame_pointer = frame.addr() + 0x858;
        let timer = Ptr::new(frame_pointer - 0x1c);
        typed_call!(
            scene::FAMILY,
            0x0040_4eb0,
            scene::helpers::scope_enter(e, timer, 0x32, 1, ACTOR_SOURCE_FILE_NAME, 0x1f69)
        );
        run_hit_effects(e, frame_pointer, this, damage, hit.addr());
        typed_call!(
            scene::FAMILY,
            0x0040_4ee0,
            scene::helpers::scope_leave(e, timer)
        );
    });
}

/// The hit blood's impact data (`0x88EBAA` to `0x88EC51`: the aggressor's current weapon, its
/// impact data set, the set's data for the material, its texture set). JIP LN NVSE's G120
/// (`CreateHitBloodHook`, a fix) replaces that span: the seam is asked with the hit and the
/// material and its answer is the impact data (its `+0x48` the sound). With the word's `FIXES`
/// bit clear: one load, `None`, the exe's calls.
#[inline]
fn hit_blood_impact(e: &mut Engine, hit: u32, material: u32) -> Option<u32> {
    if e.jip_patches() & jip_patches::FIXES != 0 {
        return e.site(0x0088_ebaa, &[hit, material]);
    }
    None
}

/// What the stack frame of `0088e8d0` holds at its distances below the frame pointer.
struct Frame(u32);

impl Frame {
    fn at(&self, distance: u32) -> u32 {
        self.0 - distance
    }
}

#[allow(clippy::neg_cmp_op_on_partial_ord, clippy::too_many_lines)]
fn run_hit_effects(e: &mut Engine, frame_pointer: u32, this: Ptr, damage: f32, hit: u32) {
    let f = Frame(frame_pointer);
    let actor = this.addr();
    let melee_kind = hit != 0 && matches!(e.mem.u32(hit.wrapping_add(0x10)), 1 | 2);
    let material_flag = if melee_kind {
        typed_call!(FAMILY, 0x008b_a470, actor_p6::process_slot_6f0(e, this))
    } else {
        typed_call!(FAMILY, 0x008b_a410, actor_step::power_armor_test(e, this))
    } != 0;
    let position = f.at(0x30);
    set_vector_words(e, position, vector_words(e, hit.wrapping_add(0x38)));
    let target = e.mem.u32(hit);
    let hit_kind = e.mem.u32(hit.wrapping_add(0x10));
    if !typed_call!(
        FAMILY,
        0x0087_f260,
        actor_core_values::may_play_random_idle(e, this)
    ) {
        return;
    }
    if !(f64::from(damage) > e.global::<f64>(DOUBLE_ZERO)) {
        return;
    }
    if actor == e.mem.u32(PLAYER) {
        let points = x87_quiet(e.mem.f32(hit.wrapping_add(0x14)));
        let points = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_7ae0,
            crate::forms::entry_conditions::query_random_float(e, crate::word_as(points))
        );
        if points > 0 {
            engine_core::typed_call!(crate::scene::FAMILY, 0x004e_0330, crate::scene::unplaced_a_004::splatter_add(e, crate::word_as(points), crate::word_as(0.0f32)); words points, 0.0f32; unused 0u32);
        }
    }
    let armor_hit = target != 0
        && e.vcall(
            target.wrapping_add(0xa4),
            VSLOT_OWNER_VALUE,
            &args![ARMOR_VALUE],
        )
        .i32()
            > 0;
    let listener = typed_call!(
        crate::forms::FAMILY,
        0x0052_4c90,
        crate::forms::methods::tesobjectweap_read_global(e)
    );
    let listener_position = typed_call!(
        draw::FAMILY,
        0x0045_bb80,
        draw::packet::world_translate(e, listener)
    );
    let difference = f.at(0x4c);
    subtract(e, position, difference, listener_position);
    if !hit_is_visible(e, actor, target, position, difference) {
        return;
    }
    let angle = call_float(e, RANDOM_ANGLE, &args![]);
    let random_max: f32 = e.global(HIT_RANDOM_MAX);
    let random = random_float(e, 0.0, random_max);
    let source_value = super::decal_random_floor(e, random);
    let whole = typed_call!(
        crt::FAMILY,
        0x00ec_62c0,
        crt::math::ftol2_sse(e, source_value)
    );
    let random_byte = low_byte(crt::low_word(whole));
    let material = if material_flag {
        SECONDARY_MATERIAL
    } else {
        material_of(e, actor)
    };
    let (mut entry, mut hit_sound) = match hit_blood_impact(e, hit, material) {
        Some(entry) => (
            entry,
            if entry != 0 {
                e.mem.u32(entry.wrapping_add(0x48))
            } else {
                0
            },
        ),
        None => {
            let weapon = if target != 0 {
                typed_call!(
                    FAMILY,
                    0x008a_1710,
                    actor_update::current_weapon(e, Ptr::new(target))
                )
            } else {
                0
            };
            let source = if weapon != 0 {
                typed_call!(
                    FAMILY,
                    0x008d_8ac0,
                    super::fields::middle_high_process_get_face_skinned_node(
                        e,
                        crate::word_as(weapon)
                    )
                )
                .addr()
            } else {
                0
            };
            entry_and_sound(e, source, material)
        }
    };
    let root = e.vcall(actor, VSLOT_GET_3D, &args![]).u32();
    let direction_a = f.at(0xa4);
    let direction_b = f.at(0xb0);
    let point = f.at(0xbc);
    new_point(e, direction_a);
    new_point(e, direction_b);
    new_point(e, point);
    let offset_min: f32 = e.global(HIT_OFFSET_MIN);
    let offset_max: f32 = e.global(HIT_OFFSET_MAX);
    for component in 0..3 {
        let value = random_float(e, offset_min, offset_max);
        e.mem.set_f32(direction_b + 4 * component, value);
    }
    let direction_scale: f32 = e.global(HIT_DIRECTION_SCALE);
    let scaled_direction = scaled(e, f.at(0xc8), direction_scale, hit.wrapping_add(0x44));
    let sum = add(e, direction_b, f.at(0xd4), scaled_direction);
    set_vector_words(e, direction_a, vector_words(e, sum));
    normalize(e, direction_a);
    set_vector_words(e, point, vector_words(e, position));
    if entry == 0 && hit_sound == 0 {
        let default_source = typed_call!(
            crate::scripts::FAMILY,
            0x005c_02f0,
            crate::scripts::fields::tesscriptfunctions_read_global_u32(e)
        );
        entry = e
            .call(SOUND_SET_ENTRY, &args![default_source, material])
            .u32();
        hit_sound = entry_sound(e, entry);
    }
    let mut decal_made = false;
    if root != 0
        && hit_sound != 0
        && !((hit_kind == 1 || hit_kind == 2) && e.vcall(actor, VSLOT_TEST_0X218, &args![]).bool())
    {
        decal_made = true;
        let scale = random_decal_scale(e, entry);
        let decal = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_2a70,
            crate::havok::decal_caster::cached_caster(e, scale, 1u8)
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_33c0,
            crate::havok::decal_caster::choose_layers(e, crate::word_as(decal), 1)
        );
        let cell = parent_cell(e, actor);
        let cell_object = cell_object(e, cell);
        if cell_object != 0 {
            typed_call!(
                crate::havok::FAMILY,
                0x0062_31a0,
                crate::havok::decal_caster::decal_caster_add(
                    e,
                    crate::word_as(decal),
                    crate::word_as(cell_object)
                )
            );
            let collector = f.at(0x208);
            engine_core::typed_call!(
                crate::env::FAMILY,
                0x0062_d350,
                crate::env::trap::construct_all_pairs(e, crate::word_as(collector))
            );
            typed_call!(
                crate::havok::FAMILY,
                0x0062_3090,
                crate::havok::decal_caster::pair_records(
                    e,
                    crate::word_as(decal),
                    crate::word_as(point),
                    crate::word_as(collector)
                )
            );
            let list = collector_list(e, collector);
            let count = list_count(e, list);
            if count != 0 {
                let record = f.at(0x290);
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_37b0,
                    crate::cell_refs::bgsdecalmanager::fn_004a37b0(e, crate::word_as(record))
                );
                set_vector_words(e, record, vector_words(e, point));
                set_vector_words(e, record + 0xc, vector_words(e, direction_a));
                e.mem.set_f32(record + 0x38, scale);
                e.mem.set_f32(record + 0x3c, scale);
                e.mem.set_u32(record + 0x28, root);
                e.mem.set_u32(record + 0x34, RAY_KIND);
                e.mem.set_f32(record + 0x44, angle);
                e.mem.set_u8(record + 0x70, random_byte);
                e.mem.set_u32(record + 0x30, hit_sound);
                for index in 0..count {
                    let list = collector_list(e, collector);
                    let list_entry = engine_core::typed_call!(
                        crate::env::FAMILY,
                        0x0062_e150,
                        crate::env::trap::element_address(
                            e,
                            crate::word_as(list),
                            crate::word_as(index)
                        )
                    );
                    let collidable = e.mem.u32(list_entry.wrapping_add(8));
                    if collidable == 0 {
                        continue;
                    }
                    let object = collidable_object(e, collidable);
                    let reference = reference_for_3d(e, object);
                    if reference != 0 && reference == actor {
                        let part = (typed_call!(
                            FAMILY,
                            0x008b_3ef0,
                            actor_dismember::hit_location_for_node(e, this, object)
                        ) as u32);
                        let flags = e.mem.u32(record + 0x6c);
                        e.mem
                            .set_u32(record + 0x6c, (1u32 << (part.wrapping_add(1) & 31)) | flags);
                    }
                }
                let flags = e.mem.u32(record + 0x6c);
                e.mem.set_u32(record + 0x6c, flags & !1);
                let creature = target != 0 && e.vcall(target, VSLOT_ACTOR_FLAG, &args![]).bool();
                let cell = parent_cell(e, actor);
                typed_call!(crate::cell_refs::FAMILY, 0x004a_3fe0, crate::cell_refs::methods::bgs_decal_emitter_update_decal_manager_instance(e, crate::word_as(cell), crate::word_as(record), crate::word_as(FIRST_DECAL_HIT_KIND), crate::word_as(u32::from(creature))); words cell, record, FIRST_DECAL_HIT_KIND, u32::from(creature));
            }
            engine_core::typed_call!(
                crate::env::FAMILY,
                0x0062_d4b0,
                crate::env::trap::destroy_all_pairs(e, crate::word_as(collector))
            );
        }
    }
    let spurt = entry != 0 && blood_spurt(e, &f, this, hit, entry, direction_a, point);
    if !spurt && !decal_made {
        return;
    }
    second_hit_decal(
        e,
        &f,
        this,
        hit,
        material,
        material_flag,
        armor_hit,
        angle,
        random_byte,
    );
}

/// The blood sound and spurt of the impact data `entry` when its sound member names a sound;
/// whether it played.
fn blood_spurt(
    e: &mut Engine,
    f: &Frame,
    this: Ptr,
    hit: u32,
    entry: u32,
    direction_a: u32,
    point: u32,
) -> bool {
    let member = entry.wrapping_add(0x18);
    if e.vcall(member, VSLOT_SOUND_NAME, &args![]).u32() == 0 {
        return false;
    }
    let name_pointer = e.vcall(member, VSLOT_SOUND_NAME, &args![]).u32();
    if e.mem.u8(name_pointer) == 0 {
        return false;
    }
    let mut collidable_3d = 0;
    let second = e.mem.u32(hit.wrapping_add(8));
    if second != 0 && e.vcall(second, VSLOT_HIT_OBJECT_TEST, &args![]).bool() {
        let record = typed_call!(
            FAMILY,
            0x009c_3ee0,
            super::projectile::fn_009c3ee0(e, crate::word_as(second), crate::word_as(this))
        );
        if record != 0 && e.mem.u32(record.wrapping_add(0x1c)) != 0 {
            let inner = e.mem.u32(record.wrapping_add(0x1c));
            let word = at_10(e, inner);
            collidable_3d = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_5820,
                crate::forms::file_records::get_av_object_for_collidable(e, crate::word_as(word))
            );
        }
    }
    let negated = typed_call!(
        pathing::FAMILY,
        0x004a_0bd0,
        pathing::point::negated(e, Ptr::new(direction_a), Ptr::new(f.at(0x2c0)))
    )
    .addr();
    let [nx, ny, nz] = vector_words(e, negated);
    let [px, py, pz] = vector_words(e, point);
    let name = e.vcall(member, VSLOT_SOUND_NAME, &args![]).u32();
    let cell = parent_cell(e, this.addr());
    engine_core::typed_call!(crate::magic::FAMILY, 0x006890b0, crate::magic::effect_updates::create_particle(e, crate::word_as(cell), crate::word_as(1.0f32), crate::word_as(name), crate::word_as(nx), crate::word_as(ny), crate::word_as(nz), crate::word_as(px), crate::word_as(py), crate::word_as(pz), crate::word_as(1.0f32), crate::word_as(7u32), crate::word_as(collidable_3d)); registers cell, 1.0f32, name, nx, ny, nz, px, py, pz, 1.0f32, 7u32, collidable_3d);
    true
}

/// Whether the hit is shown: always when `00525420` says so; otherwise when the combat is above
/// its combatant limit and neither party answers its actor flag, when the hit is within the range
/// setting, or when the visibility test does not hide it.
fn hit_is_visible(e: &mut Engine, actor: u32, target: u32, position: u32, difference: u32) -> bool {
    if (typed_call!(
        crate::forms::FAMILY,
        0x0052_5420,
        crate::forms::fields::tesobjectweap_read_global_u8(e)
    ) != 0)
    {
        return true;
    }
    let manager = e.mem.u32(COMBAT_MANAGER_POINTER);
    let combatants = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_31c0,
        crate::ai::combat_decisions::combat_manager_get_combatant_count(
            e,
            crate::word_as(manager),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    ))
    .u32();
    let limit = typed_call!(
        multibound::FAMILY,
        0x0043_d4d0,
        multibound::getters::setting_value(e, Ptr::new(COMBATANT_LIMIT_OBJECT))
    );
    if e.mem.u32(limit) < combatants
        && !e.vcall(actor, VSLOT_ACTOR_FLAG, &args![]).bool()
        && target != 0
        && !e.vcall(target, VSLOT_ACTOR_FLAG, &args![]).bool()
    {
        return true;
    }
    let distance = f64::from(length(e, difference));
    let range = setting_float(e, HIT_EFFECT_RANGE_OBJECT);
    if f64::from(range) >= distance {
        return true;
    }
    let argument: f32 = e.global(HIT_VISIBILITY_ARGUMENT);
    let listener = typed_call!(
        crate::forms::FAMILY,
        0x0052_4c90,
        crate::forms::methods::tesobjectweap_read_global(e)
    );
    let [x, y, z] = vector_words(e, position);
    !(engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_61d0,
        crate::scene::unplaced_a_004::test_point_in_frustum(
            e,
            crate::word_as(x),
            crate::word_as(y),
            crate::word_as(z),
            crate::word_as(listener),
            crate::word_as(argument)
        )
    ) != 0)
}

/// A float setting's value (`00403e20`: the address of its value, loaded).
pub(super) fn setting_float(e: &mut Engine, setting: u32) -> f32 {
    let at = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    );
    e.mem.f32(at)
}

/// The record `index` of the pick data's results.
fn pick_result(e: &mut Engine, pick: u32, index: i32) -> u32 {
    let holder = typed_call!(
        FAMILY,
        0x008c_dd90,
        super::run_008caa70::word_at_a8(e, crate::word_as(pick))
    );
    let list = at_10(e, holder);
    typed_call!(
        crate::forms::FAMILY,
        0x004a_46b0,
        crate::forms::methods::get_stride(e, crate::word_as(list), crate::word_as(index))
    )
}

/// The second half of `0088e8d0`: the impact data of the hit body part, and, unless the material
/// flag is set, within the distance setting and with a cell object, a short ray along the
/// lowered hit direction from the hit point whose first result of the actor gets the second
/// decal.
#[allow(
    clippy::neg_cmp_op_on_partial_ord,
    clippy::too_many_arguments,
    clippy::too_many_lines
)]
fn second_hit_decal(
    e: &mut Engine,
    f: &Frame,
    this: Ptr,
    hit: u32,
    material: u32,
    material_flag: bool,
    armor_hit: bool,
    angle: f32,
    random_byte: u8,
) {
    let actor = this.addr();
    let point = f.at(0xbc);
    let direction_a = f.at(0xa4);
    let base = base_form(e, actor);
    let body_data = e.vcall(base, VSLOT_BODY_PART_DATA, &args![]).u32();
    let part = if body_data != 0 {
        let kind = e.mem.u32(hit.wrapping_add(0x10));
        typed_call!(
            crate::forms::FAMILY,
            0x005e_50f0,
            crate::forms::bgsbodypartdata::bgs_body_part_data_get_body_part(
                e,
                crate::word_as(body_data),
                crate::word_as(kind)
            )
        )
    } else {
        0
    };
    let source = if part != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x004f_d400,
            crate::forms::fields::read_u32_at_a0(e, crate::word_as(part))
        )
    } else {
        0
    };
    let (entry, hit_sound) = entry_and_sound(e, source, material);
    if material_flag || entry == 0 {
        return;
    }
    let distance = typed_call!(
        crate::scripts::FAMILY,
        0x005c_5420,
        crate::scripts::lifecycle::tesscriptfunctions_query_random_object(e); registers )
    .f64();
    let limit = setting_float(e, HIT_SECOND_RANGE_OBJECT);
    if !(f64::from(limit) > distance) {
        return;
    }
    let decal_scale: f32 = e.global(HIT_SECOND_DECAL_SCALE);
    let second_decal = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_2a70,
        crate::havok::decal_caster::cached_caster(e, decal_scale, 1u8)
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_33c0,
        crate::havok::decal_caster::choose_layers(e, crate::word_as(second_decal), 0)
    );
    let cell = parent_cell(e, actor);
    let cell_object = cell_object(e, cell);
    if cell_object == 0 {
        return;
    }
    let ray_direction = f.at(0x300);
    set_vector_words(e, ray_direction, vector_words(e, direction_a));
    let half: f64 = e.global(DOUBLE_HALF);
    let z = x87_load32(e.mem.u32(ray_direction + 8));
    e.mem
        .set_u32(ray_direction + 8, x87_store32(x87_sub(z, half)));
    normalize(e, ray_direction);
    let reach: f32 = e.global(HIT_RAY_REACH);
    let ray_vector = typed_call!(
        dispatch::FAMILY,
        0x0045_bb20,
        dispatch::math::times(e, Ptr::new(ray_direction), Ptr::new(f.at(0x30c)), reach)
    )
    .addr();
    let ray_end = f.at(0x318);
    add(e, point, ray_end, ray_vector);
    let pick = f.at(0x3d0);
    let filter = f.at(0x3d4);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3c20,
        crate::cell_refs::decal_picks::fn_004a3c20(e, crate::word_as(pick))
    );
    typed_call!(
        dispatch::FAMILY,
        0x008c_71b0,
        dispatch::refs::store_word(e, Ptr::new(filter), 0)
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_39f0,
        crate::cell_refs::methods::bgsdecalmanager_set_mask(
            e,
            crate::word_as(filter),
            crate::word_as(HIT_RAY_FILTER_LAYER)
        )
    );
    let filter_word = e.mem.u32(filter);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3f70,
        crate::cell_refs::reference_lifecycle::initialize_frame_bytes(
            e,
            crate::word_as(pick),
            crate::word_as(filter_word)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3da0,
        crate::cell_refs::decal_picks::fn_004a3da0(e, crate::word_as(pick), crate::word_as(point))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3eb0,
        crate::cell_refs::decal_picks::fn_004a3eb0(
            e,
            crate::word_as(pick),
            crate::word_as(ray_end)
        )
    );
    let collector = f.at(0x700);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3a70,
        crate::cell_refs::operations::bgsdecalmanager_construct(e, crate::word_as(collector))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3fb0,
        crate::cell_refs::lifecycle::clear_p_all_collector(
            e,
            crate::word_as(pick),
            crate::word_as(collector)
        )
    );
    e.vcall(cell_object, VSLOT_CAST_RAY, &args![pick]);
    let holder = typed_call!(
        FAMILY,
        0x008c_dd90,
        super::run_008caa70::word_at_a8(e, crate::word_as(pick))
    );
    let results = at_10(e, holder);
    let count = list_count(e, results);
    let mut index = 0;
    while index < count {
        let result = pick_result(e, pick, index);
        let node = e.mem.u32(result.wrapping_add(0x50));
        if node != 0 {
            let to_hit = subtract(e, ray_end, f.at(0x720), point);
            let result = pick_result(e, pick, index);
            let fraction = x87_quiet(e.mem.f32(result.wrapping_add(0x10)));
            let step = scaled(e, f.at(0x72c), fraction, to_hit);
            let hit_point = f.at(0x738);
            add(e, point, hit_point, step);
            let normal = f.at(0x744);
            new_point(e, normal);
            let record = pick_result(e, pick, index);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_3970,
                crate::cell_refs::reference_lifecycle::bgsdecalmanager_initialize(
                    e,
                    crate::word_as(normal),
                    crate::word_as(record)
                )
            );
            let node_word = typed_call!(
                dispatch::FAMILY,
                0x0043_b540,
                dispatch::scene::handle_3d(e, Ptr::new(node))
            );
            let stored = typed_call!(
                dispatch::FAMILY,
                0x008c_71b0,
                dispatch::refs::store_word(e, Ptr::new(f.at(0x748)), node_word)
            );
            let actor_node = typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_3a20,
                crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(stored))
            ) == 1;
            let found = if actor_node {
                let tes = e.mem.u32(TES);
                let found = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_7620,
                    crate::cell_refs::tes::fn_00457620(
                        e,
                        crate::word_as(tes),
                        crate::word_as(hit_point)
                    )
                );
                if found != 0 && node_parent(e, found) != 0 {
                    node_parent(e, found)
                } else {
                    found
                }
            } else {
                collidable_object(e, node)
            };
            let reference = reference_for_3d(e, found);
            if actor_node
                || (reference != 0
                    && engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_1060,
                        crate::cell_refs::bgsdecalmanager::fn_004a1060(
                            e,
                            crate::word_as(reference),
                            crate::word_as(1u32)
                        )
                    ))
            {
                put_second_decal(e, f, entry, hit_sound, found, armor_hit, angle, random_byte);
                break;
            }
        }
        index += 1;
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3bc0,
        crate::cell_refs::operations::bgsdecalmanager_destruct_2(e, crate::word_as(collector))
    );
}

/// The node's parent (`009611e0`).
fn node_parent(e: &mut Engine, node: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x0096_11e0,
        actor_frame::word_at_18(e, Ptr::new(node))
    )
}

/// The second decal's hit record, made at the ray's hit point and added to the cell there.
#[allow(clippy::too_many_arguments)]
fn put_second_decal(
    e: &mut Engine,
    f: &Frame,
    entry: u32,
    hit_sound: u32,
    found: u32,
    armor_hit: bool,
    angle: f32,
    random_byte: u8,
) {
    let hit_point = f.at(0x738);
    let normal = f.at(0x744);
    let [x, y, z] = vector_words(e, hit_point);
    let tes = e.mem.u32(TES);
    let decal_cell = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_19d0,
        crate::cell_refs::tes_rest::fn_004519d0(
            e,
            crate::word_as(tes),
            crate::word_as(x),
            crate::word_as(y),
            crate::word_as(z)
        )
    );
    let scale = random_decal_scale(e, entry);
    let record = f.at(0x7e0);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_37b0,
        crate::cell_refs::bgsdecalmanager::fn_004a37b0(e, crate::word_as(record))
    );
    set_vector_words(e, record, vector_words(e, hit_point));
    set_vector_words(e, record + 0xc, vector_words(e, normal));
    e.mem.set_f32(record + 0x38, scale);
    e.mem.set_f32(record + 0x3c, scale);
    let extra_float: f32 = e.global(HIT_RECORD_FLOAT);
    e.mem.set_f32(record + 0x40, extra_float);
    e.mem.set_f32(record + 0x44, angle);
    e.mem.set_u8(record + 0x70, random_byte);
    e.mem.set_u32(record + 0x28, found);
    e.mem.set_u32(record + 0x30, hit_sound);
    let byte = typed_call!(crate::cell_refs::FAMILY, 0x004a_4100, crate::cell_refs::operations::test_offset(e, crate::word_as(entry)); registers entry).u8();
    e.mem.set_u8(record + 0x73, byte);
    let value = call_float(e, DECAL_FIELD_FLOAT_A, &args![entry]);
    e.mem.set_f32(record + 0x4c, value);
    let byte = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_41e0,
        crate::cell_refs::operations::query_offset_3(e, crate::word_as(entry)); registers entry)
    .u8();
    e.mem.set_u8(record + 0x76, byte);
    let byte = typed_call!(crate::cell_refs::FAMILY, 0x004a_4180, crate::cell_refs::operations::test_offset_3(e, crate::word_as(entry)); registers entry).u8();
    e.mem.set_u8(record + 0x74, byte);
    let byte = typed_call!(crate::cell_refs::FAMILY, 0x004a_4140, crate::cell_refs::operations::test_offset_2(e, crate::word_as(entry)); registers entry).u8();
    e.mem.set_u8(record + 0x75, byte);
    let value = call_float(e, DECAL_FIELD_FLOAT_B, &args![entry]);
    e.mem.set_f32(record + 0x54, value);
    let value = super::decal_float_at_38(e, entry);
    e.mem.set_f32(record + 0x58, value);
    let value = call_float(e, DECAL_FIELD_FLOAT_D, &args![entry]);
    e.mem.set_f32(record + 0x5c, value);
    let divisor: f64 = e.global(COLOR_BYTE_DIVISOR);
    let colour = |e: &mut Engine, shift: u32| {
        let word = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_4220,
            crate::cell_refs::operations::bgs_save_form_buffer_get_form(e, crate::word_as(entry))
        );
        x87_store32(x87_div(f64::from((word >> shift) & 0xff), divisor))
    };
    let red = colour(e, 16);
    let green = colour(e, 8);
    let blue = colour(e, 0);
    let made = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, f.at(0x804), blue, green, red)
    );
    set_vector_words(e, record + 0x60, vector_words(e, made));
    if armor_hit {
        let factor: f64 = e.global(ARMOR_HIT_SCALE_FACTOR);
        for offset in [0x38u32, 0x3c] {
            let value = x87_load32(e.mem.u32(record + offset));
            e.mem
                .set_u32(record + offset, x87_store32(x87_mul(value, factor)));
        }
    }
    typed_call!(crate::cell_refs::FAMILY, 0x004a_3fe0, crate::cell_refs::methods::bgs_decal_emitter_update_decal_manager_instance(e, crate::word_as(decal_cell), crate::word_as(record), crate::word_as(SECOND_DECAL_HIT_KIND), 0u8); words decal_cell, record, SECOND_DECAL_HIT_KIND, 0u32);
}
