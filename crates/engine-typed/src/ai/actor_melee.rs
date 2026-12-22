//! `Actor`'s melee swing and what sits beside it at the end of the actor's source unit
//! (the Xbox PDB's `Actor` unit in `fallout/ai`, part 4, `008aded0` to `008aff80`).
//!
//! - The pickup or putdown sound of an item (`008aded0`): the player's through the audio's handle
//!   by name, anyone else's through `MobileObject::PlaySoundByEditorName`.
//! - An explosion's push on its target's body (`008ae000`) and the two radii of the explosion's
//!   record it reads (`008ae480`, `008ae4a0`).
//! - The one-store setters of the template actor base (`008ae620`) and
//!   `Actor::SetForceUpdateQuest` (`008ae640`).
//! - The melee swing (`008ae660`): the ray from the eye, the damage of the swing, the push on the
//!   physics body that was hit with its collision sound, action flags, decals, spark and impact
//!   sounds, the damage to what was hit, or, without a body, the hit on an actor.
//! - What the swing asks: the hit caster's filter word (`008afef0`), the impact record's decal
//!   spread (`008aff10`), `bhkFilteredCdBodyCollector`'s constructor and deleting destructor
//!   (`008aff30`, `008aff50`) and `Actor::GetEyeVector` (`008aff80`).
//!
//! **Native.** Between these and the AI family's other functions the calls are typed calls; the
//! other families' typed functions are typed calls too (the leaves, the AI queries' parent cell,
//! the dispatch family's point maths and references, the pathing family's point maths, the
//! settings' and audio's readers, the extra data's sound handles, the C runtime's `_ftol2` and
//! `__RTDynamicCast`). Every slot is called through the slot, and every other callee by address,
//! as the exe calls it; `Script::SetActionFlag` (`005ac750`) and the sound's position
//! (`00ad8b60`) stay calls by address, as a fix or an extender can override them.
//!
//! **Threads and floats.** The swing and the explosion's push run on main and on the AI threads,
//! so the family's row says both. Every computed float is the exe's x87 step at the running
//! thread's precision (`engine_core::x87`: the explosion's distance and falloff, the eye's height,
//! the weight's sums, the speed's ratio, the decal's colour channels), stored as the exe stores
//! it; a moved float is loaded as `FLD` loads it (a signalling NaN quieted) and compared as the
//! exe's `FCOMP` and flag tests compare it; an integer becomes a float as `FILD` and `FSTP` make
//! it, and the decal's variant an integer through `_ftol2`.

use super::actor_ammo::setting_address;
use super::actor_core_packages::point_subtract as subtract;
use super::actor_steps::process;
use super::{
    actor_alert, actor_frame, actor_life_state, actor_p2_items, actor_p3, actor_p6b, actor_steps,
    mobile_object, movement, word_as, FAMILY,
};
use crate::{
    ai_queries, animation, crt, dispatch, draw, draw_f, extra_data, game_update, havok, multibound,
    pathing, scene,
};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// The player.
const PLAYER: u32 = 0x011d_ea3c;
/// The `TES` singleton.
const TES: u32 = 0x011d_ea10;
/// Three words of a zero point (`011f426c`).
const ZERO_POINT: u32 = 0x011f_426c;
/// The source of the player's eye (`011e07d0`).
const PLAYER_EYE_SOURCE: u32 = 0x011e_07d0;
/// The unarmed weapon (`011ca278`, a pointer).
const UNARMED_WEAPON: u32 = 0x011c_a278;
/// The exe's constants of the explosion's push: 2.5, 2.0, 0.1 and 0.9 (doubles), 0.1 (a float),
/// 0.0 (a double) and the two floats its direction is scaled by.
const IMPULSE_FACTOR: u32 = 0x0101_8c00;
const TWO: u32 = 0x0101_1590;
const IMPULSE_FLOOR_DOUBLE: u32 = 0x0101_ffa0;
const IMPULSE_SLOPE: u32 = 0x0106_b9e8;
const IMPULSE_FLOOR_FLOAT: u32 = 0x0101_e2bc;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const IMPULSE_SCALE_HIT: u32 = 0x0101_8bfc;
const IMPULSE_SCALE_BODY: u32 = 0x0102_36e0;
/// The swing's constants: 3.0 added to the weight and 255.0 a colour channel is divided by
/// (doubles), the variant's draw's upper bound and the camera shake's strength (floats).
const HIT_WEIGHT_BONUS: u32 = 0x0102_1928;
const COLOR_CHANNEL_MAX: u32 = 0x0101_e568;
const DECAL_VARIANT_RANGE: u32 = 0x0101_e570;
const HIT_SHAKE_STRENGTH: u32 = 0x0102_918c;
/// The `GameSetting`s the swing reads: the reach without a weapon form (an integer), the reach
/// of the weapon types 0 to 2 and the rest, the weight's upper limit, the push's factor, the body
/// mass below which the push shrinks, the boost for a biped's body and the byte that turns the
/// humanoid effect off.
const SETTING_RANGE_DEFAULT: u32 = 0x011d_10d4;
const SETTING_RANGE_KIND_0: u32 = 0x011d_0ec4;
const SETTING_RANGE_KIND_1: u32 = 0x011d_1128;
const SETTING_RANGE_KIND_2: u32 = 0x011d_0484;
const SETTING_RANGE_OTHER: u32 = 0x011d_1050;
const SETTING_WEIGHT_LIMIT: u32 = 0x011c_f77c;
const SETTING_IMPULSE_FACTOR: u32 = 0x011c_fb90;
const SETTING_FULL_PUSH_MASS: u32 = 0x011c_f66c;
const SETTING_BODY_BOOST: u32 = 0x011c_eb08;
const SETTING_NO_HUMANOID_EFFECT: u32 = 0x011d_f7f8;
/// The VATS object `00525430` is asked about.
const VATS_OBJECT: u32 = 0x011f_2250;
/// The type descriptors the base form is cast with (`TESForm` to `TESCreature`).
const TYPE_BASE_FORM: u32 = 0x0118_46e8;
const TYPE_CREATURE: u32 = 0x0118_3a00;
/// `bhkFilteredCdBodyCollector`'s vtable.
const COLLECTOR_VTABLE: u32 = 0x0108_4e54;
/// `Script::SetActionFlag` (`cdecl`; overridable, so called by address).
const SET_ACTION_FLAG: u32 = 0x005a_c750;
/// The impact record's two sound getters.
const IMPACT_SOUND_A: u32 = 0x0068_a810;
const IMPACT_SOUND_B: u32 = 0x0068_a830;

/// A double constant of the exe (a memory operand of an x87 instruction).
fn double_at(e: &Engine, at: u32) -> f64 {
    f64::from_bits(e.mem.u64(at))
}

/// The float at `at` as `FLD`/`FSTP` move it (a signalling NaN quieted), as its bits.
fn quiet_at(e: &Engine, at: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(at))
}

/// The three words at `at`.
fn point_at(e: &Engine, at: u32) -> [u32; 3] {
    [e.mem.u32(at), e.mem.u32(at + 4), e.mem.u32(at + 8)]
}

/// Three words stored at `at`.
fn set_point(e: &mut Engine, at: u32, point: [u32; 3]) {
    e.mem.set_u32(at, point[0]);
    e.mem.set_u32(at + 4, point[1]);
    e.mem.set_u32(at + 8, point[2]);
}

/// The three words at `from` copied to `to`.
fn copy_point(e: &mut Engine, to: u32, from: u32) {
    let point = point_at(e, from);
    set_point(e, to, point);
}

/// The float bits of a callee's `ST0` stored as a float (`FSTP dword`).
fn stored(value: f64) -> f32 {
    f32::from_bits(x87_store32(value))
}

/// `006815c0`: its `this` (a point's or matrix's default constructor).
fn same_word(e: &mut Engine, at: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, at))
}

/// `0044ddc0`: the word +8 (an item's form).
fn word_at_8(e: &mut Engine, at: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, at))
}

/// `007af430`: the word +0x20.
fn word_at_20(e: &mut Engine, at: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, at))
}

/// The parent cell (`008d6f30`).
fn parent_cell(e: &mut Engine, form: u32) -> u32 {
    typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, form)
    )
}

/// A cell's physics world (`004543c0`).
pub(super) fn havok_world(e: &mut Engine, cell: u32) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x0045_43c0,
        game_update::cell_frame::cell_havok_world(e, cell)
    )
}

/// The holder's value (`00460140`, `this + 0x10`).
fn at_10(e: &mut Engine, at: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0046_0140,
        dispatch::refs::at_10(e, Ptr::new(at))
    )
    .addr()
}

/// The hit caster's first hit (`00460140`, then `00807770` with 0).
fn first_hit(e: &mut Engine, caster: u32) -> u32 {
    let first = at_10(e, caster);
    typed_call!(
        crate::magic::FAMILY,
        0x0080_7770,
        crate::magic::telekinesis::element_at(e, crate::word_as(first), 0u32)
    )
}

/// The reference a 3D node belongs to (`0056f930`).
pub(super) fn reference_for_3d(e: &mut Engine, node: u32) -> u32 {
    typed_call!(
        scene::FAMILY,
        0x0056_f930,
        scene::helpers::reference_for_3d(e, node)
    )
}

/// `NiPoint3::Unitize` (`004a0c10`).
fn normalize(e: &mut Engine, at: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x004a_0c10,
        dispatch::math::normalize(e, Ptr::new(at))
    );
}

/// `point *= scale` (`00439180`).
fn scale_by(e: &mut Engine, at: u32, scale: f32) {
    typed_call!(
        pathing::FAMILY,
        0x0043_9180,
        pathing::point::scale_by(e, Ptr::new(at), scale)
    );
}

/// `point += other` (`0063c8a0`).
fn add_to(e: &mut Engine, at: u32, other: u32) {
    typed_call!(
        pathing::FAMILY,
        0x0063_c8a0,
        pathing::point::add_to(e, Ptr::new(at), Ptr::new(other))
    );
}

/// `out = -this` (`004a0bd0`), answered.
fn negated(e: &mut Engine, this: u32, out: u32) -> u32 {
    typed_call!(
        pathing::FAMILY,
        0x004a_0bd0,
        pathing::point::negated(e, Ptr::new(this), Ptr::new(out))
    )
    .addr()
}

/// `out = this * scale` (`0045bb20`), answered.
fn times(e: &mut Engine, this: u32, out: u32, scale: f32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0045_bb20,
        dispatch::math::times(e, Ptr::new(this), Ptr::new(out), scale)
    )
    .addr()
}

/// The point as a Havok vector (`004a3e00`, `cdecl`).
fn havok_vector(e: &mut Engine, out: u32, point: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x004a_3e00,
        dispatch::math::havok_vector(e, Ptr::new(out), Ptr::new(point))
    );
}

/// The object's world translation (`0045bb80`).
pub(super) fn world_translate(e: &mut Engine, object: u32) -> u32 {
    typed_call!(
        draw::FAMILY,
        0x0045_bb80,
        draw::packet::world_translate(e, object)
    )
}

/// The collision layer of a body (`0043b4f0` into `out`, then `0043b4d0`).
fn layer_of(e: &mut Engine, body: u32, out: u32) -> u32 {
    let filter = typed_call!(
        dispatch::FAMILY,
        0x0043_b4f0,
        dispatch::scene::loaded_3d(e, Ptr::new(body), Ptr::new(out))
    );
    typed_call!(
        havok::FAMILY,
        0x0043_b4d0,
        havok::filter::layer_of(e, filter)
    )
}

/// A sound handle's constructor (`0041a250`).
pub(super) fn sound_handle_init(e: &mut Engine, handle: u32) {
    typed_call!(
        extra_data::FAMILY,
        0x0041_a250,
        extra_data::access::sound_handle_init(e, handle)
    );
}

/// A sound handle's assignment from another (`00418900`).
fn sound_handle_copy(e: &mut Engine, handle: u32, source: u32) {
    typed_call!(
        extra_data::FAMILY,
        0x0041_8900,
        extra_data::access::sound_handle_copy(e, handle, source)
    );
}

/// A sound handle's destructor (`00483710`, which does nothing).
fn sound_handle_end(e: &mut Engine, handle: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, handle)
    );
}

/// `BSAudio`'s instance (`00453a70`).
pub(super) fn audio(e: &mut Engine) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x0045_3a70,
        game_update::readers::audio(e)
    )
}

// Typed from 008aded0
/// Plays the pickup (`up`) or putdown sound of `item` that `Actor::GetPickUpSoundName`
/// (`008adcf0`) names (`thiscall`, `RET 0xc`): for the player the audio's handle by that name
/// (`00ad7550`, flags 0x121), played unless it already plays; for anyone else
/// `MobileObject::PlaySoundByEditorName(name, 0, 0x102, 1)` (`00933270`). Nothing for a null
/// `item`.
pub fn play_pickup_sound(e: &mut Engine, this: Ptr, item: Ptr, up: u8, flag: u8) {
    if item.addr() == 0 {
        return;
    }
    e.with_stack(0x10, |e, handle| {
        let handle = handle.addr();
        sound_handle_init(e, handle);
        let name = typed_call!(
            FAMILY,
            0x008a_dcf0,
            actor_life_state::pick_up_sound_name(e, this, item, up, flag)
        );
        if this.addr() == e.mem.u32(PLAYER) {
            let audio = audio(e);
            e.with_stack(0x10, |e, found| {
                let found = found.addr();
                let result = e
                    .call(0x00ad_7550, &args![audio, found, name, 0x121u32])
                    .u32();
                sound_handle_copy(e, handle, result);
                sound_handle_end(e, found);
            });
            if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8930,
                crate::bs_audio::handle::is_playing(e, crate::word_as(handle))
            ))
            .bool()
            {
                engine_core::typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8830,
                    crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
                );
            }
        } else {
            e.with_stack(0x10, |e, played| {
                let played = played.addr();
                let result = typed_call!(
                    FAMILY,
                    0x0093_3270,
                    mobile_object::play_sound_by_editor_name(
                        e,
                        this,
                        Ptr::new(played),
                        Ptr::new(name),
                        0u8,
                        0x102u32,
                        1u32
                    )
                )
                .addr();
                sound_handle_copy(e, handle, result);
                sound_handle_end(e, played);
            });
        }
        sound_handle_end(e, handle);
    });
}

// Typed from 008ae000
/// Pushes the body of the explosion's target (`thiscall`, `RET 4`). `data` is the explosion's
/// record: its target (+4), source (+8, a hit when its slot 0x224 says so), strength (+0x14),
/// radii record (+0x30, [`radius_1a8`] and [`radius_1b8`]) and points (+0x38, +0x44). A target
/// whose slot 0x21c says so and slot 0x38c does not, or without a body (`0043fcd0`), is left
/// alone. The direction comes from the points (and the actor's 3D and weapon position), unitized
/// and scaled; the strength is `006466e0`'s, or with a radii record 2.5 times the first radius, and
/// for a hit beyond the second radius with the distance squared within twice it the falloff
/// `((2r^2 - d^2) / r^2) * 0.9 + 0.1` (at least 0.1, `00404010`), beyond that 0.1. The body's
/// forces go (`00cb9650`), its motion is set (`00c6a350`, `00a59c60`) and the impulse applied
/// (`0062b660`).
pub fn explosion_push(e: &mut Engine, this: Ptr, data: Ptr) {
    let actor = this.addr();
    let record = data.addr();
    let target = e.mem.u32(record + 4);
    let base_strength = quiet_at(e, record + 0x14);
    let source = e.mem.u32(record + 8);
    let from_hit = source != 0 && e.vcall(source, 0x224, &[]).bool();
    let node = e.vcall(actor, 0x1d0, &[]).u32();
    e.with_stack(0x140, |e, frame| {
        let base = frame.addr();
        let point_a = base;
        let point_b = base + 0x10;
        let direction = base + 0x20;
        copy_point(e, point_a, ZERO_POINT);
        copy_point(e, point_b, ZERO_POINT);
        if node != 0 {
            let process = process(e, actor);
            let part = e.vcall(process, 0x460, &[]).u32();
            let transform = typed_call!(
                crate::forms::FAMILY,
                0x0046_1130,
                crate::forms::unplaced_members::member_68(e, crate::word_as(node))
            );
            let found = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0052_4c40,
                crate::forms::file_records::tesobjectweap_query_matrix_multiply_vector(
                    e,
                    crate::word_as(transform),
                    crate::word_as(base + 0x30),
                    crate::word_as(part)
                )
            )
            .addr();
            copy_point(e, point_a, found);
        }
        if target == 0 {
            return;
        }
        if e.vcall(target, 0x21c, &[]).bool() && !e.vcall(target, 0x38c, &[]).bool() {
            return;
        }
        let body = typed_call!(
            dispatch::FAMILY,
            0x0043_fcd0,
            dispatch::scene::reference_3d(e, Ptr::new(target))
        )
        .addr();
        if body == 0 {
            return;
        }
        copy_point(e, direction, ZERO_POINT);
        if from_hit {
            let hit_point = negated(e, record + 0x44, base + 0x40);
            copy_point(e, direction, hit_point);
            normalize(e, direction);
            let scale = f32::from_bits(quiet_at(e, IMPULSE_SCALE_HIT));
            scale_by(e, direction, scale);
            add_to(e, direction, record + 0x38);
        } else {
            if node != 0 {
                let weapon = typed_call!(
                    FAMILY,
                    0x008a_5340,
                    actor_alert::weapon_position(e, this, Ptr::new(base + 0x50), 0)
                )
                .addr();
                let transform = typed_call!(
                    crate::forms::FAMILY,
                    0x0046_1130,
                    crate::forms::unplaced_members::member_68(e, crate::word_as(node))
                );
                let found = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0052_4c40,
                    crate::forms::file_records::tesobjectweap_query_matrix_multiply_vector(
                        e,
                        crate::word_as(transform),
                        crate::word_as(base + 0x80),
                        crate::word_as(weapon)
                    )
                )
                .addr();
                copy_point(e, point_b, found);
            }
            let difference = subtract(e, point_a, base + 0x90, point_b);
            copy_point(e, direction, difference);
            normalize(e, direction);
            let hit_point = negated(e, record + 0x44, base + 0xc0);
            add_to(e, direction, hit_point);
            let scale = f32::from_bits(quiet_at(e, IMPULSE_SCALE_BODY));
            scale_by(e, direction, scale);
            add_to(e, direction, point_a);
        }
        let mut strength = x87_store32(f64::from(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_66e0,
            crate::forms::entry_conditions::combatformulas_query_float_function(
                e,
                crate::word_as(f32::from_bits(base_strength)),
                crate::word_as(u32::from(from_hit))
            )
        )));
        let radii = e.mem.u32(record + 0x30);
        if radii != 0 {
            let radius = typed_call!(FAMILY, 0x008a_e480, radius_1a8(e, Ptr::new(radii)));
            strength = x87_store32(x87_mul(f64::from(radius), double_at(e, IMPULSE_FACTOR)));
            if from_hit
                && f64::from(typed_call!(
                    FAMILY,
                    0x008a_e4a0,
                    radius_1b8(e, Ptr::new(radii))
                )) > double_at(e, ZERO_DOUBLE)
            {
                let from_body = base + 0xa0;
                let offset = base + 0xb0;
                let body_point = world_translate(e, body);
                copy_point(e, from_body, body_point);
                subtract(e, from_body, offset, point_a);
                let inner = typed_call!(FAMILY, 0x008a_e4a0, radius_1b8(e, Ptr::new(radii)));
                let inner = x87_store32(f64::from(inner));
                let inner_squared = x87_store32(x87_mul(x87_load32(inner), x87_m32(inner)));
                let x = e.mem.u32(offset);
                let y = e.mem.u32(offset + 4);
                let distance_squared = x87_store32(x87_add(
                    x87_mul(x87_load32(x), x87_m32(x)),
                    x87_mul(x87_load32(y), x87_m32(y)),
                ));
                if x87_load32(inner_squared) < x87_load32(distance_squared) {
                    let doubled = x87_mul(
                        f64::from(typed_call!(
                            FAMILY,
                            0x008a_e4a0,
                            radius_1b8(e, Ptr::new(radii))
                        )),
                        double_at(e, TWO),
                    );
                    if x87_load32(distance_squared) > doubled {
                        strength = x87_store32(x87_mul(
                            x87_load32(strength),
                            double_at(e, IMPULSE_FLOOR_DOUBLE),
                        ));
                    } else {
                        let falloff = x87_mul(x87_load32(inner_squared), double_at(e, TWO));
                        let falloff = x87_sub(falloff, x87_m32(distance_squared));
                        let falloff = x87_div(falloff, x87_m32(inner_squared));
                        let falloff = x87_mul(falloff, double_at(e, IMPULSE_SLOPE));
                        let falloff = x87_add(falloff, double_at(e, IMPULSE_FLOOR_DOUBLE));
                        let falloff = x87_store32(falloff);
                        let least = quiet_at(e, IMPULSE_FLOOR_FLOAT);
                        let falloff = typed_call!(
                            draw_f::FAMILY,
                            0x0040_4010,
                            draw_f::helpers::float_max(
                                e,
                                f32::from_bits(falloff),
                                f32::from_bits(least)
                            )
                        );
                        let falloff = x87_store32(f64::from(falloff));
                        strength = x87_store32(x87_mul(x87_load32(strength), x87_m32(falloff)));
                    }
                }
            }
        }
        let forces = base + 0xe0;
        let impulse = base + 0x100;
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_9650, crate::havok::constraints_and_entities::bhkforcecontroller_link::bhk_force_controller_remove_force(e, crate::word_as(body)); words body);
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_a350,
            crate::havok::display_streams::bhk_world_set_motion(
                e,
                crate::word_as(body),
                crate::word_as(1u32),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        );
        typed_call!(
            game_update::FAMILY,
            0x0043_d410,
            game_update::frame::update_data_new(e, forces, 0.0, 0, 0)
        );
        typed_call!(
            scene::FAMILY,
            0x00a5_9c60,
            scene::walk::update(e, Ptr::new(body), forces)
        );
        same_word(e, impulse);
        havok_vector(e, impulse, direction);
        engine_core::typed_call!(crate::env::FAMILY,0x0062_b660,crate::env::collision::explosion(e,crate::word_as(body),crate::word_as(impulse),f32::from_bits(strength),crate::word_as(data)));
    });
}

// Typed from 008ae480
/// The float +0x1a8 of the explosion's radii record (`FLD`, a signalling NaN quieted).
pub fn radius_1a8(e: &mut Engine, this: Ptr) -> f32 {
    f32::from_bits(quiet_at(e, this.addr().wrapping_add(0x1a8)))
}

// Typed from 008ae4a0
/// The float +0x1b8 of the explosion's radii record (`FLD`, a signalling NaN quieted).
pub fn radius_1b8(e: &mut Engine, this: Ptr) -> f32 {
    f32::from_bits(quiet_at(e, this.addr().wrapping_add(0x1b8)))
}

// Typed from 008ae620
/// The actor's template actor base (+0x148) set (`thiscall`, `RET 4`).
pub fn set_template_base(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr().wrapping_add(0x148), value);
}

// Typed from 008ae640
/// `Actor::SetForceUpdateQuest` (Xbox PDB): the byte +0x126 set (`thiscall`, `RET 4`).
pub fn set_force_update_quest(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x126), value);
}

/// Plays the impact record's sound `getter` names (`00ad7480`, flags 0x4102) through `handle` at
/// the contact point (each coordinate through `FLD`/`FSTP`), with `scratch` the returned handle's
/// temporary.
fn play_impact_sound(
    e: &mut Engine,
    impact: u32,
    getter: u32,
    handle: u32,
    scratch: u32,
    contact: u32,
) {
    let flags_source = e.call(getter, &args![impact]).u32();
    let name_object = e.call(getter, &args![impact]).u32();
    let file = typed_call!(
        crate::dispatch::FAMILY,
        0x0051_1840,
        crate::dispatch::forward::forward_to_member_get_location_name(
            e,
            crate::word_as(name_object)
        )
    );
    let audio = audio(e);
    let found = e
        .call(
            0x00ad_7480,
            &args![audio, scratch, file, 0x4102u32, flags_source],
        )
        .u32();
    sound_handle_copy(e, handle, found);
    sound_handle_end(e, scratch);
    let z = quiet_at(e, contact + 8);
    let y = quiet_at(e, contact + 4);
    let x = quiet_at(e, contact);
    e.call(0x00ad_8b60, &args![handle, x, y, z]);
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8830,
        crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
    );
}

// Typed from 008ae660
/// The melee swing of the actor (`thiscall`, `RET 4`, `AL`): true when it hit something.
/// `power_attack` asks for the power attack's multiplier.
///
/// The ray from the eye ([`eye_vector`]) through the physics world of the actor's cell
/// (`004543c0`) with a hit caster (`00626dd0`), as far as the weapon type's reach setting. The
/// swing's damage: the held item's (`004bdf00`, with `00644520`'s multiplier for a power attack
/// unless slot 0x21c or `004997b0` say otherwise), a creature's (slot 0x444) or the hands'
/// (`00646310`), plus the weapon form's `00645c20` when slot 0x360 and `00525430` hold. With a
/// physics body hit: its push (from the 3D point to the weapon position, the weapon's or the worn
/// armour's weight, less for a light body, boosted for a biped), the collision sound (`008acff0`),
/// the action flags 0x80 and 0x100, the decals of the material's impact record (one for each
/// collider of the decal caster whose material matches), the effect's spark and the record's two
/// sounds, and the damage to a reference that answers slot 0x224 (or is a weapon, 0x28). Without
/// one, an actor that is hit (layer 0x1e) takes the damage through `00837520` (not for the
/// player). For the player, hitting its activation target sets the flag 0x10000000.
pub fn melee_swing(e: &mut Engine, this: Ptr, power_attack: u8) -> bool {
    let actor = this.addr();
    let mut hit_anything = false;
    let cell = parent_cell(e, actor);
    let physics_cell = if cell == 0 { 0 } else { havok_world(e, cell) };
    let hit_caster = typed_call!(
        crate::havok::FAMILY,
        0x0062_6dd0,
        crate::havok::melee_casters::lookup(e, 0, 1)
    );
    let held = if process(e, actor) == 0 {
        0
    } else {
        let process = process(e, actor);
        e.vcall(process, 0x148, &[]).u32()
    };
    let weapon_form = if held == 0 {
        e.mem.u32(UNARMED_WEAPON)
    } else {
        word_at_8(e, held)
    };
    let range_value = typed_call!(
        multibound::FAMILY,
        0x0043_d4d0,
        multibound::getters::setting_value(e, Ptr::new(SETTING_RANGE_DEFAULT))
    );
    let mut range = x87_store32(f64::from(e.mem.i32(range_value)));
    if weapon_form != 0 {
        let setting = match engine_core::abi::RetVal::into_ret(typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_6390,
            crate::cell_refs::methods::modelloader_get_current_weapon(
                e,
                crate::word_as(weapon_form)
            )
        ))
        .u32()
        {
            0 => SETTING_RANGE_KIND_0,
            1 => SETTING_RANGE_KIND_1,
            2 => SETTING_RANGE_KIND_2,
            _ => SETTING_RANGE_OTHER,
        };
        let value = setting_address(e, setting);
        range = quiet_at(e, value);
    }
    if physics_cell == 0 || hit_caster == 0 {
        return false;
    }
    e.with_stack(0x600, |e, frame| {
        let base = frame.addr();
        let eye_position = base;
        let eye_direction = base + 0x10;
        let scratch = base + 0x20;
        let point_a = base + 0x30;
        let point_b = base + 0x40;
        let direction = base + 0x50;
        let contact = base + 0x60;
        let out_a = base + 0x70;
        let out_weapon = base + 0x80;
        let out_b = base + 0x90;
        let push = base + 0xa0;
        let push_unit = base + 0xb0;
        let class_scratch_a = base + 0xc0;
        let class_scratch_b = base + 0xd0;
        let impulse = base + 0xe0;
        let normal = base + 0x100;
        let decal_direction = base + 0x110;
        let decal_origin = base + 0x120;
        let color = base + 0x130;
        let sink = base + 0x140;
        let reflected = base + 0x150;
        let reflected_out = base + 0x160;
        let sound_a = base + 0x170;
        let sound_b = base + 0x180;
        let handle = base + 0x1a0;
        let damage_slot = base + 0x1f0;
        let damage_scratch = base + 0x1fc;
        let collector = base + 0x200;
        let decal_info = base + 0x340;
        same_word(e, eye_position);
        same_word(e, eye_direction);
        typed_call!(
            FAMILY,
            0x008a_ff80,
            eye_vector(e, this, Ptr::new(eye_position), Ptr::new(eye_direction), 0)
        );
        typed_call!(
            crate::havok::FAMILY,
            0x0062_6d20,
            crate::havok::hit_caster::hit_caster_add(
                e,
                crate::word_as(hit_caster),
                crate::word_as(physics_cell)
            )
        );
        let controller = typed_call!(
            FAMILY,
            0x0093_1ed0,
            movement::controller_word(e, this, scratch)
        );
        let wanted = typed_call!(crate::cell_refs::FAMILY, 0x004a_3a20, crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(controller)));
        if typed_call!(FAMILY, 0x008a_fef0, word_3a8(e, Ptr::new(hit_caster))) != wanted {
            typed_call!(crate::havok::FAMILY,0x0062_6c50,crate::havok::melee_casters::update_filter(e,Ptr::new(hit_caster),wanted));
        }
        if !typed_call!(crate::havok::FAMILY,0x0062_6b30,crate::havok::melee_casters::cast(e,Ptr::new(hit_caster),eye_position,eye_direction,f32::from_bits(range)))
        {
            return;
        }
        let caster = same_word(e, hit_caster);
        let hit = first_hit(e, caster);
        let collidable = e.mem.u32(hit + 0x48);
        let hit_node = engine_core::typed_call!(crate::forms::FAMILY, 0x004b_5820, crate::forms::file_records::get_av_object_for_collidable(e, crate::word_as(collidable)));
        let hit_ref = if hit_node == 0 {
            0
        } else {
            reference_for_3d(e, hit_node)
        };
        let hit = first_hit(e, caster);
        let collidable = e.mem.u32(hit + 0x48);
        let body_object = typed_call!(crate::forms::FAMILY, 0x004b_59f0, crate::forms::operations::globalfunc_query_in_order(e, crate::word_as(collidable)));
        let hit_actor = if hit_ref != 0 && e.vcall(hit_ref, 0x100, &[]).bool() {
            hit_ref
        } else {
            0
        };
        let hit_id = if weapon_form == 0 {
            0xffff_ffff
        } else {
            engine_core::abi::RetVal::into_ret(typed_call!(crate::cell_refs::FAMILY, 0x0044_6390, crate::cell_refs::methods::modelloader_get_current_weapon(e, crate::word_as(weapon_form)))).u32()
        };
        // The damage of the swing, as the float the exe keeps.
        let owner = if actor == 0 { 0 } else { actor + 0xa4 };
        let mut damage: u32;
        if held != 0 {
            let animation = e.vcall(actor, 0x1e4, &[]).u32();
            let group = typed_call!(
                extra_data::FAMILY,
                0x0043_01b0,
                extra_data::objects::sequence_word(e, animation, 4)
            );
            let group_type = typed_call!(
                animation::FAMILY,
                0x005f_2440,
                animation::anim_group::type_of(e, group)
            );
            let mut multiplier = 1.0f32;
            if !e.vcall(actor, 0x21c, &[]).bool()
                && !typed_call!(
                    game_update::FAMILY,
                    0x0049_97b0,
                    game_update::readers::is_walking(e, actor)
                )
                && power_attack != 0
            {
                let bound = typed_call!(
                    FAMILY,
                    0x008d_85e0,
                    actor_steps::word_15c(e, Ptr::new(weapon_form))
                );
                let value = engine_core::abi::RetVal::into_ret(typed_call!(
                    crate::forms::FAMILY,
                    0x0066_ef20,
                    crate::forms::actorvalue::actor_value_owner_get_clamped_actor_value(
                        e,
                        crate::word_as(actor + 0xa4),
                        crate::word_as(bound)
                    )
                ))
                .u32();
                multiplier = stored(typed_call!(crate::forms::FAMILY, 0x0064_4520, crate::forms::components::combat_formulas_get_power_attack_damage_multiplier(e, crate::word_as(value), crate::word_as(group_type)); registers value, group_type).f64());
            }
            damage = x87_store32(
                f64::from(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_df00, crate::forms::inventory_updates::item_change_get_modified_attack_damage(e, crate::word_as(held), crate::word_as(owner), crate::word_as(multiplier), crate::word_as(0u32)))),
            );
        } else if e.vcall(actor, 0x21c, &[]).bool() {
            damage = x87_store32(f64::from(e.vcall(actor, 0x444, &[]).i32()));
        } else {
            e.mem.set_u32(damage_slot, 0);
            engine_core::typed_call!(crate::forms::FAMILY, 0x0064_6310, crate::forms::entry_conditions::combat_formulas_calc_hand_to_hand_damage(e, crate::word_as(owner), crate::word_as(0u32), crate::word_as(damage_slot), crate::word_as(damage_scratch)));
            damage = e.mem.u32(damage_slot);
        }
        if e.vcall(actor, 0x360, &[]).bool()
            && typed_call!(
                game_update::FAMILY,
                0x0052_5430,
                game_update::readers::word_8_set(e, VATS_OBJECT)
            )
        {
            let mut extra = 0.0f64;
            if weapon_form != 0 {
                extra = f64::from(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0064_5c20,
                    crate::forms::unplaced_a_009::weapon_critical_damage(e, crate::word_as(weapon_form))
                ));
            } else {
                let unarmed = e.mem.u32(UNARMED_WEAPON);
                if unarmed != 0 {
                    extra = f64::from(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0064_5c20,
                        crate::forms::unplaced_a_009::weapon_critical_damage(e, crate::word_as(unarmed))
                    ));
                }
            }
            damage = x87_store32(x87_add(x87_load32(damage), extra));
        }
        let damage = f32::from_bits(x87_quiet_bits(damage));
        if body_object != 0 {
            let body_ref = typed_call!(crate::forms::FAMILY, 0x004b_5a80, crate::forms::operations::globalfunc_query_3(e, crate::word_as(body_object)));
            let mut humanoid_effect = true;
            same_word(e, point_a);
            same_word(e, point_b);
            let node = e.vcall(actor, 0x1d0, &[]).u32();
            if node != 0 {
                let process = e.mem.u32(actor + 0x68);
                let part = e.vcall(process, 0x460, &[]).u32();
                let transform = typed_call!(
                    crate::forms::FAMILY,
                    0x0046_1130,
                    crate::forms::unplaced_members::member_68(e, crate::word_as(node))
                );
                let at = engine_core::typed_call!(crate::forms::FAMILY, 0x0052_4c40, crate::forms::file_records::tesobjectweap_query_matrix_multiply_vector(e, crate::word_as(transform), crate::word_as(out_a), crate::word_as(part))).addr();
                copy_point(e, point_a, at);
                let weapon = typed_call!(
                    FAMILY,
                    0x008a_5340,
                    actor_alert::weapon_position(e, this, Ptr::new(out_weapon), 0)
                )
                .addr();
                let transform = typed_call!(
                    crate::forms::FAMILY,
                    0x0046_1130,
                    crate::forms::unplaced_members::member_68(e, crate::word_as(node))
                );
                let at = engine_core::typed_call!(crate::forms::FAMILY, 0x0052_4c40, crate::forms::file_records::tesobjectweap_query_matrix_multiply_vector(e, crate::word_as(transform), crate::word_as(out_b), crate::word_as(weapon))).addr();
                copy_point(e, point_b, at);
            }
            subtract(e, point_b, direction, point_a);
            normalize(e, direction);
            same_word(e, contact);
            let hit = first_hit(e, caster);
            let hit = same_word(e, hit);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_8620,
                crate::cell_refs::tes_p2::fn_00458620(
                    e,
                    crate::word_as(contact),
                    crate::word_as(hit)
                )
            );
            let mut weight;
            if weapon_form != 0 {
                weight = x87_store32(f64::from(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_e380, crate::forms::inventory_updates::tes_object_weap_get_form_weight(e, crate::word_as(weapon_form), crate::word_as(0u32)))));
            } else {
                let left_hand = typed_call!(
                    FAMILY,
                    0x0089_1b90,
                    actor_p2_items::armor_being_worn(e, this, 3u32)
                );
                let right_hand = typed_call!(
                    FAMILY,
                    0x0089_1b90,
                    actor_p2_items::armor_being_worn(e, this, 4u32)
                );
                if left_hand != 0 || right_hand != 0 {
                    weight = 0;
                    for item in [left_hand, right_hand] {
                        if item != 0 {
                            let form = word_at_8(e, item);
                            let part = typed_call!(
                                pathing::FAMILY,
                                0x006b_9130,
                                pathing::search::second_float(e, Ptr::new(form + 0x60))
                            );
                            weight = x87_store32(x87_add(part, x87_m32(weight)));
                        }
                    }
                } else {
                    weight = 0;
                    humanoid_effect = false;
                }
                for item in [left_hand, right_hand] {
                    if item != 0 {
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0044_59e0,
                            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                                e,
                                crate::word_as(item),
                                1u32
                            )
                        );
                    }
                }
            }
            weight = x87_store32(x87_add(x87_load32(weight), double_at(e, HIT_WEIGHT_BONUS)));
            let hit = first_hit(e, caster);
            let slot = e.mem.u32(hit + 0x4c);
            let mut material = 0u32;
            if layer_of(e, body_ref, class_scratch_a) == 0x11 {
                let tes = e.mem.u32(TES);
                material = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_7880,
                    crate::cell_refs::tes::fn_00457880(
                        e,
                        crate::word_as(tes),
                        crate::word_as(contact)
                    )
                );
            } else {
                let shape = typed_call!(
                    crate::scene::FAMILY,
                    0x004a_e6a0,
                    crate::scene::containers::proxy_list_count(e, crate::word_as(body_ref))
                );
                if shape != 0 {
                    material = engine_core::typed_call!(crate::havok::FAMILY,0x0062_05a0,crate::havok::zone_target::material_index(e,crate::word_as(shape)));
                    if slot != 0xffff_ffff {
                        let sub = e.vcall(shape, 0xcc, &[]).u32();
                        if sub != 0 {
                            material = e.vcall(sub, 0xe0, &args![slot]).u32();
                        }
                    }
                }
            }
            let weight_limit = setting_address(e, SETTING_WEIGHT_LIMIT);
            let weight_limit = f32::from_bits(quiet_at(e, weight_limit));
            let weight = typed_call!(
                draw_f::FAMILY,
                0x0040_ebd0,
                draw_f::helpers::float_min(e, f32::from_bits(weight), weight_limit)
            );
            let weight = stored(f64::from(weight));
            let factor = setting_address(e, SETTING_IMPULSE_FACTOR);
            let factor = f32::from_bits(quiet_at(e, factor));
            let scaled = times(e, direction, push_unit, factor);
            times(e, scaled, push, weight);
            let mass = x87_store32(engine_core::typed_call!(crate::scene::FAMILY, 0x004b_4ea0, crate::scene::unplaced_a_004::motion_get_mass(e, crate::word_as(body_object))).f64());
            let limit = setting_address(e, SETTING_FULL_PUSH_MASS);
            if x87_load32(e.mem.u32(limit)) > x87_load32(mass) {
                let limit = setting_address(e, SETTING_FULL_PUSH_MASS);
                let ratio = x87_store32(x87_div(x87_load32(mass), x87_m32(e.mem.u32(limit))));
                scale_by(e, push, f32::from_bits(ratio));
            }
            let filter = typed_call!(
                dispatch::FAMILY,
                0x0043_b4f0,
                dispatch::scene::loaded_3d(e, Ptr::new(body_ref), Ptr::new(class_scratch_b))
            );
            if typed_call!(
                havok::FAMILY,
                0x0062_4070,
                havok::filter::biped_layer(e, filter)
            ) {
                let boost = setting_address(e, SETTING_BODY_BOOST);
                let boost = f32::from_bits(quiet_at(e, boost));
                scale_by(e, push, boost);
            }
            same_word(e, impulse);
            havok_vector(e, impulse, push);
            typed_call!(crate::cell_refs::FAMILY, 0x0055_33c0, crate::cell_refs::methods::tesobjectcell_invoke_holder_get_world(e, crate::word_as(physics_cell)));
            let hit = first_hit(e, caster);
            let hit = same_word(e, hit);
            typed_call!(
                crate::magic::FAMILY,
                0x0081_f1e0,
                crate::magic::projectiles::activate_and_slot(
                    e,
                    crate::word_as(body_object),
                    crate::word_as(impulse),
                    crate::word_as(hit)
                )
            );
            typed_call!(crate::cell_refs::FAMILY, 0x0055_33c0, crate::cell_refs::methods::tesobjectcell_invoke_holder_get_world(e, crate::word_as(physics_cell)));
            let at = point_at(e, contact);
            typed_call!(
                FAMILY,
                0x008a_cff0,
                actor_life_state::play_collision_sound(
                    e,
                    this,
                    at[0],
                    at[1],
                    at[2],
                    Ptr::new(hit_ref),
                    body_ref,
                    material
                )
            );
            if hit_ref != 0 {
                if hit_actor != 0 {
                    typed_call!(
                        FAMILY,
                        0x008a_5300,
                        actor_alert::process_slot_778(e, Ptr::new(hit_actor))
                    );
                }
                let list = typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_43c0,
                    crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                        e,
                        crate::word_as(hit_ref)
                    )
                );
                e.call(SET_ACTION_FLAG, &args![this, list, 0x80u32]);
                let list = typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_43c0,
                    crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                        e,
                        crate::word_as(hit_ref)
                    )
                );
                let owner = if weapon_form != 0 {
                    weapon_form
                } else {
                    e.mem.u32(UNARMED_WEAPON)
                };
                e.call(SET_ACTION_FLAG, &args![owner, list, 0x100u32]);
            }
            let impact_owner = if weapon_form != 0 {
                weapon_form
            } else {
                e.mem.u32(UNARMED_WEAPON)
            };
            let impact = engine_core::typed_call!(crate::forms::FAMILY, 0x0052_2ba0, crate::forms::unplaced_a_005::weapons::weapon_impact_for_material(e, crate::word_as(impact_owner), crate::word_as(material)));
            let effect = if impact == 0 {
                0
            } else {
                typed_call!(
                    multibound::FAMILY,
                    0x0067_33e0,
                    multibound::getters::word_at_48(e, Ptr::new(impact))
                )
            };
            if effect != 0 {
                same_word(e, normal);
                let hit = first_hit(e, caster);
                let inner = at_10(e, hit);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_8620,
                    crate::cell_refs::tes_p2::fn_00458620(
                        e,
                        crate::word_as(normal),
                        crate::word_as(inner)
                    )
                );
                copy_point(e, decal_direction, normal);
                normalize(e, decal_direction);
                copy_point(e, decal_origin, contact);
                let high = stored(typed_call!(crate::cell_refs::FAMILY, 0x004a_40c0, crate::cell_refs::operations::query_offset_2(e, crate::word_as(impact)); registers impact).f64());
                let low = stored(typed_call!(crate::cell_refs::FAMILY, 0x004a_40a0, crate::cell_refs::operations::query_offset(e, crate::word_as(impact)); registers impact).f64());
                let size = stored(typed_call!(crate::forms::FAMILY, 0x0047_6b70, crate::forms::operations::random_float(e, crate::word_as(low), crate::word_as(high)); registers low, high).f64());
                let decal = engine_core::typed_call!(crate::havok::FAMILY,0x0062_2a70,crate::havok::decal_caster::cached_caster(e,size,1u8));
                engine_core::typed_call!(crate::havok::FAMILY,0x0062_33c0,crate::havok::decal_caster::choose_layers(e,crate::word_as(decal),0));
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x004a_1a10,
                    crate::dispatch::forward::bgsdecalmanager_forward_collision_call(
                        e,
                        crate::word_as(decal),
                        8u32,
                        0u8
                    )
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x004a_1a10,
                    crate::dispatch::forward::bgsdecalmanager_forward_collision_call(
                        e,
                        crate::word_as(decal),
                        0x1du32,
                        0u8
                    )
                );
                let decal_cell = parent_cell(e, actor);
                let decal_world = if decal_cell == 0 {
                    0
                } else {
                    havok_world(e, decal_cell)
                };
                if decal_world != 0 {
                    typed_call!(
                        crate::havok::FAMILY,
                        0x0062_31a0,
                        crate::havok::decal_caster::decal_caster_add(
                            e,
                            crate::word_as(decal),
                            crate::word_as(decal_world)
                        )
                    );
                    typed_call!(FAMILY, 0x008a_ff30, collector_new(e, Ptr::new(collector)));
                    typed_call!(
                        crate::havok::FAMILY,
                        0x0062_3090,
                        crate::havok::decal_caster::pair_records(
                            e,
                            crate::word_as(decal),
                            crate::word_as(contact),
                            crate::word_as(collector)
                        )
                    );
                    let count = collected(e, collector);
                    let count = if count & 0x8000_0000 == 0 { count } else { 0 };
                    let random_angle = stored(typed_call!(crate::cell_refs::FAMILY, 0x004a_4240, crate::cell_refs::operations::query_elapsed_time_owner(e); registers ).f64());
                    let range_end = f32::from_bits(quiet_at(e, DECAL_VARIANT_RANGE));
                    let drawn = stored(typed_call!(crate::forms::FAMILY, 0x0047_6b70, crate::forms::operations::random_float(e, 0.0f32, crate::word_as(range_end)); registers 0.0f32, range_end).f64());
                    let drawn = super::decal_random_floor(e, drawn);
                    let whole =
                        typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, drawn));
                    let variant = crt::low_word(whole).to_le_bytes()[0];
                    for index in 0..count {
                        let list = collector_list(e, collector);
                        let item = engine_core::typed_call!(crate::env::FAMILY, 0x0062_e150, crate::env::trap::element_address(e, crate::word_as(list), crate::word_as(index)));
                        let object = e.mem.u32(item + 8);
                        if object == 0 {
                            continue;
                        }
                        let mut found_material = 0x24u32;
                        let list = collector_list(e, collector);
                        let item = engine_core::typed_call!(crate::env::FAMILY, 0x0062_e150, crate::env::trap::element_address(e, crate::word_as(list), crate::word_as(index)));
                        let item_slot = e.mem.u32(item + 0xc);
                        let node =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, object));
                        let part = typed_call!(crate::cell_refs::FAMILY, 0x004a_3a40, crate::cell_refs::methods::bgsdecalmanager_get(e, crate::word_as(node)));
                        if part == 0 {
                            continue;
                        }
                        if item_slot == 0xffff_ffff {
                            found_material = engine_core::typed_call!(crate::havok::FAMILY,0x0062_05a0,crate::havok::zone_target::material_index(e,crate::word_as(part)));
                        } else {
                            let sub = e.vcall(part, 0xcc, &[]).u32();
                            if sub != 0 {
                                found_material = e.vcall(sub, 0xe0, &args![item_slot]).u32();
                            }
                        }
                        if found_material != material {
                            continue;
                        }
                        let key = typed_call!(
                            dispatch::FAMILY,
                            0x0043_b540,
                            dispatch::scene::handle_3d(e, Ptr::new(object))
                        );
                        let kept = typed_call!(
                            dispatch::FAMILY,
                            0x008c_71b0,
                            dispatch::refs::store_word(e, Ptr::new(sink), key)
                        )
                        .addr();
                        let is_landscape = typed_call!(crate::cell_refs::FAMILY, 0x004a_3a20, crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(kept))) == 1;
                        let target = if is_landscape {
                            let tes = e.mem.u32(TES);
                            let mut found = typed_call!(
                                crate::cell_refs::FAMILY,
                                0x0045_7620,
                                crate::cell_refs::tes::fn_00457620(
                                    e,
                                    crate::word_as(tes),
                                    crate::word_as(contact)
                                )
                            );
                            if found != 0
                                && typed_call!(
                                    FAMILY,
                                    0x0096_11e0,
                                    actor_frame::word_at_18(e, Ptr::new(found))
                                ) != 0
                            {
                                found = typed_call!(
                                    FAMILY,
                                    0x0096_11e0,
                                    actor_frame::word_at_18(e, Ptr::new(found))
                                );
                            }
                            found
                        } else {
                            typed_call!(
                                havok::FAMILY,
                                0x00c7_fa90,
                                havok::world::scene_object_of(e, Ptr::new(object))
                            )
                        };
                        let target_ref = reference_for_3d(e, target);
                        if !is_landscape
                            && (target_ref == 0
                                || !engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_1060, crate::cell_refs::bgsdecalmanager::fn_004a1060(e, crate::word_as(target_ref), crate::word_as(1u32))))
                        {
                            continue;
                        }
                        let tes = e.mem.u32(TES);
                        let at = point_at(e, contact);
                        let spot = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_19d0, crate::cell_refs::tes_rest::fn_004519d0(e, crate::word_as(tes), crate::word_as(at[0]), crate::word_as(at[1]), crate::word_as(at[2])));
                        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_37b0, crate::cell_refs::bgsdecalmanager::fn_004a37b0(e, crate::word_as(decal_info)));
                        copy_point(e, decal_info, decal_origin);
                        copy_point(e, decal_info + 0xc, decal_direction);
                        e.mem.set_u32(decal_info + 0x38, size.to_bits());
                        e.mem.set_u32(decal_info + 0x3c, size.to_bits());
                        let spread =
                            typed_call!(FAMILY, 0x008a_ff10, impact_value_54(e, Ptr::new(impact)));
                        e.mem.set_u32(decal_info + 0x40, x87_store32(spread));
                        e.mem.set_u32(decal_info + 0x28, target);
                        e.mem.set_u32(decal_info + 0x30, effect);
                        e.mem.set_u32(decal_info + 0x44, random_angle.to_bits());
                        e.mem.set_u8(decal_info + 0x70, variant);
                        let byte = typed_call!(crate::cell_refs::FAMILY, 0x004a_4140, crate::cell_refs::operations::test_offset_2(e, crate::word_as(impact)); registers impact).u8();
                        e.mem.set_u8(decal_info + 0x75, byte);
                        let byte = typed_call!(crate::cell_refs::FAMILY, 0x004a_4180, crate::cell_refs::operations::test_offset_3(e, crate::word_as(impact)); registers impact).u8();
                        e.mem.set_u8(decal_info + 0x74, byte);
                        let byte = typed_call!(crate::cell_refs::FAMILY, 0x004a_4100, crate::cell_refs::operations::test_offset(e, crate::word_as(impact)); registers impact).u8();
                        e.mem.set_u8(decal_info + 0x73, byte);
                        let value = typed_call!(crate::cell_refs::FAMILY, 0x004a_41c0, crate::cell_refs::operations::virtual_actor_path_handler_query_offset(e, crate::word_as(impact)); registers impact).f64();
                        e.mem.set_u32(decal_info + 0x4c, x87_store32(value));
                        let byte = typed_call!(crate::cell_refs::FAMILY, 0x004a_41e0, crate::cell_refs::operations::query_offset_3(e, crate::word_as(impact)); registers impact).u8();
                        e.mem.set_u8(decal_info + 0x76, byte);
                        let value = typed_call!(crate::cell_refs::FAMILY, 0x004a_40e0, crate::cell_refs::operations::tes_actor_base_data_query_offset(e, crate::word_as(impact)); registers impact).f64();
                        e.mem.set_u32(decal_info + 0x54, x87_store32(value));
                        let value = f64::from(super::decal_float_at_38(e, impact));
                        e.mem.set_u32(decal_info + 0x58, x87_store32(value));
                        let divisor = double_at(e, COLOR_CHANNEL_MAX);
                        let packed = typed_call!(crate::cell_refs::FAMILY, 0x004a_4220, crate::cell_refs::operations::bgs_save_form_buffer_get_form(e, crate::word_as(impact)));
                        let red = stored(x87_div(f64::from((packed >> 16) & 0xff), divisor));
                        let packed = typed_call!(crate::cell_refs::FAMILY, 0x004a_4220, crate::cell_refs::operations::bgs_save_form_buffer_get_form(e, crate::word_as(impact)));
                        let green = stored(x87_div(f64::from((packed >> 8) & 0xff), divisor));
                        let packed = typed_call!(crate::cell_refs::FAMILY, 0x004a_4220, crate::cell_refs::operations::bgs_save_form_buffer_get_form(e, crate::word_as(impact)));
                        let blue = stored(x87_div(f64::from(packed & 0xff), divisor));
                        let tint = typed_call!(
                            leaf::FAMILY,
                            0x0041_6870,
                            leaf::point3_new(e, color, blue, green, red)
                        );
                        copy_point(e, decal_info + 0x60, tint);
                        typed_call!(crate::cell_refs::FAMILY, 0x004a_3fe0, crate::cell_refs::methods::bgs_decal_emitter_update_decal_manager_instance(e, crate::word_as(spot), crate::word_as(decal_info), 1u32, 0u8); words spot, decal_info, 1u32, 0u32);
                    }
                    typed_call!(
                        crate::havok::FAMILY,
                        0x00cb_9900,
                        crate::havok::lifecycle::destruct_3(e, crate::word_as(collector))
                    );
                }
            }
            if humanoid_effect && hit_ref != 0 && e.vcall(hit_ref, 0x100, &[]).bool() {
                let base_form = typed_call!(
                    extra_data::FAMILY,
                    0x0041_81e0,
                    extra_data::access::save_form(e, actor)
                );
                let creature = typed_call!(
                    crt::FAMILY,
                    0x00ec_43fb,
                    crt::rtti::rt_dyn_cast(e, base_form, 0, TYPE_BASE_FORM, TYPE_CREATURE, 0)
                );
                if (creature != 0 && engine_core::typed_call!(crate::forms::FAMILY,0x005f_bf20,crate::forms::creature::is_humanoid(e,crate::word_as(creature))))
                    || e.vcall(actor, 0x218, &[]).bool()
                {
                    let setting = typed_call!(
                        game_update::FAMILY,
                        0x0040_8d60,
                        game_update::readers::setting_byte(e, SETTING_NO_HUMANOID_EFFECT)
                    );
                    humanoid_effect = e.mem.u8(setting) == 0;
                }
            }
            // The effect's name of the impact record, as a spark reflected off the contact.
            if humanoid_effect && impact != 0 {
                let name_object = impact + 0x18;
                if e.vcall(name_object, 0x14, &[]).u32() != 0 {
                    let name = e.vcall(name_object, 0x14, &[]).u32();
                    if e.mem.u8(name) != 0 {
                        copy_point(e, reflected, direction);
                        let dot = typed_call!(
                            leaf::FAMILY,
                            0x004b_6190,
                            leaf::point3_dot(e, reflected, eye_direction)
                        );
                        let spread = typed_call!(
                            pathing::FAMILY,
                            0x004a_3760,
                            pathing::point::scaled(
                                e,
                                Ptr::new(reflected_out),
                                dot,
                                Ptr::new(eye_direction)
                            )
                        )
                        .addr();
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0045_78c0,
                            crate::cell_refs::tes::fn_004578c0(
                                e,
                                crate::word_as(reflected),
                                crate::word_as(spread)
                            )
                        );
                        normalize(e, reflected);
                        let at = point_at(e, contact);
                        let off = point_at(e, reflected);
                        let name = e.vcall(name_object, 0x14, &[]).u32();
                        let radius = stored(f64::from(typed_call!(
                            crate::forms::FAMILY,
                            0x0050_8100,
                            crate::forms::fields::read_f32_at_30(e, crate::word_as(impact))
                        )));
                        let cell = parent_cell(e, actor);
                        engine_core::typed_call!(crate::magic::FAMILY, 0x006890b0, crate::magic::effect_updates::create_particle(e, crate::word_as(cell), crate::word_as(radius), crate::word_as(name), crate::word_as(off[0]), crate::word_as(off[1]), crate::word_as(off[2]), crate::word_as(at[0]), crate::word_as(at[1]), crate::word_as(at[2]), crate::word_as(1.0f32), crate::word_as(7u32), crate::word_as(0u32)); registers cell, radius, name, off[0], off[1], off[2], at[0], at[1], at[2], 1.0f32, 7u32, 0u32);
                    }
                }
            }
            sound_handle_init(e, handle);
            if impact != 0
                && typed_call!(
                    crate::magic::FAMILY,
                    0x0068_a810,
                    crate::magic::fields::bstempeffectparticle_read_u32_at_4c(
                        e,
                        crate::word_as(impact)
                    )
                ) != 0
            {
                play_impact_sound(e, impact, IMPACT_SOUND_A, handle, sound_a, contact);
            }
            if impact != 0
                && typed_call!(
                    crate::magic::FAMILY,
                    0x0068_a830,
                    crate::magic::fields::bstempeffectparticle_read_u32_at_50(
                        e,
                        crate::word_as(impact)
                    )
                ) != 0
            {
                play_impact_sound(e, impact, IMPACT_SOUND_B, handle, sound_b, contact);
            }
            if hit_ref != 0 {
                let mut applies = e.vcall(hit_ref, 0x224, &[]).bool();
                if !applies {
                    let form = word_at_20(e, hit_ref);
                    applies = u32::from(typed_call!(
                        crate::dispatch::FAMILY,
                        0x0040_1170,
                        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
                    )) == 0x28;
                }
                if applies {
                    if engine_core::abi::RetVal::into_ret(typed_call!(crate::forms::FAMILY, 0x0051_7670, crate::forms::operations::query_plus_e0(e, crate::word_as(body_object)))).i32() < 4 {
                        let attacker = e.vcall(actor, 0x168, &[]).u32();
                        e.vcall(hit_ref, 0x164, &args![attacker]);
                    }
                    e.vcall(hit_ref, 0x144, &args![damage, 0u32]);
                    if typed_call!(
                        crate::forms::FAMILY,
                        0x0047_7ba0,
                        crate::forms::fields::test_bit_23_at_8(e, crate::word_as(hit_ref))
                    ) && actor == e.mem.u32(PLAYER)
                    {
                        let strength = f32::from_bits(quiet_at(e, HIT_SHAKE_STRENGTH));
                        let player = e.mem.u32(PLAYER);
                        typed_call!(
                            FAMILY,
                            0x0096_3eb0,
                            super::playercharacter_p3::fn_00963eb0(
                                e,
                                crate::word_as(player),
                                10u32,
                                crate::word_as(strength),
                                0u32
                            )
                        );
                    }
                }
            }
            hit_anything = true;
            sound_handle_end(e, handle);
        } else if actor != e.mem.u32(PLAYER) {
            // No physics body: an actor that was hit takes the damage directly.
            let hit = first_hit(e, caster);
            let collidable = e.mem.u32(hit + 0x48);
            let owner_body = typed_call!(crate::forms::FAMILY, 0x004b_5950, crate::forms::operations::globalfunc_query_limit(e, crate::word_as(collidable)));
            let other = if owner_body == 0 {
                0
            } else {
                typed_call!(crate::forms::FAMILY, 0x004b_5a80, crate::forms::operations::globalfunc_query_3(e, crate::word_as(owner_body)))
            };
            if hit_actor != 0
                && !e.vcall(hit_ref, 0x22c, &args![0u32]).bool()
                && other != 0
                && layer_of(e, other, sink) == 0x1e
            {
                if e.vcall(hit_actor, 0x21c, &[]).bool() {
                    engine_core::typed_call!(crate::main_unit::FAMILY, 0x0083_7520, crate::main_unit::resource_management::enter_and_leave_table_scope(e, crate::word_as(this), crate::word_as(damage), crate::word_as(0.0f32), crate::word_as(hit_actor), crate::word_as(hit_id), crate::word_as(0xffff_ffffu32), crate::word_as(0xffff_ffffu32), crate::word_as(0u32), crate::word_as(0u32)));
                } else {
                    let armor = typed_call!(
                        FAMILY,
                        0x0089_d8b0,
                        actor_p3::actor_get_random_worn_armor(e, word_as(hit_actor), 0u8)
                    );
                    if armor != 0 {
                        let form = word_at_8(e, armor);
                        let flag = engine_core::typed_call!(crate::forms::FAMILY, 0x0051_4410, crate::forms::file_records::query_in_order(e, crate::word_as(form)));
                        engine_core::typed_call!(crate::main_unit::FAMILY, 0x0083_7520, crate::main_unit::resource_management::enter_and_leave_table_scope(e, crate::word_as(this), crate::word_as(damage), crate::word_as(damage), crate::word_as(hit_actor), crate::word_as(hit_id), crate::word_as(u32::from(flag)), crate::word_as(0xffff_ffffu32), crate::word_as(1u32), crate::word_as(0u32)));
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0044_59e0,
                            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                                e,
                                crate::word_as(armor),
                                1u32
                            )
                        );
                    } else {
                        engine_core::typed_call!(crate::main_unit::FAMILY, 0x0083_7520, crate::main_unit::resource_management::enter_and_leave_table_scope(e, crate::word_as(this), crate::word_as(damage), crate::word_as(0.0f32), crate::word_as(hit_actor), crate::word_as(hit_id), crate::word_as(0xffff_ffffu32), crate::word_as(0xffff_ffffu32), crate::word_as(1u32), crate::word_as(0u32)));
                    }
                }
                hit_anything = true;
            }
        }
        if actor == e.mem.u32(PLAYER) {
            let hit_cell = if hit_ref != 0 {
                parent_cell(e, hit_ref)
            } else {
                0
            };
            let hit_world = if hit_cell != 0 {
                havok_world(e, hit_cell)
            } else {
                0
            };
            let hit_form = if hit_world != 0 {
                let form = word_at_20(e, hit_world);
                if form == 0 {
                    0
                } else {
                    form.wrapping_sub(8)
                }
            } else {
                0
            };
            if hit_form != 0
                && hit_ref
                    == typed_call!(
                        crate::interface::FAMILY,
                        0x0070_3350,
                        crate::interface::interface_cpp::fn_00703350(e)
                    )
                && engine_core::typed_call!(crate::env::FAMILY, 0x0062_dee0, crate::env::trap::has_trigger(e, crate::word_as(hit_form), crate::word_as(hit_ref)))
            {
                let list = typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_43c0,
                    crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                        e,
                        crate::word_as(hit_ref)
                    )
                );
                if list != 0 {
                    e.call(SET_ACTION_FLAG, &args![hit_ref, list, 0x1000_0000u32]);
                    hit_anything = true;
                }
            }
        }
    });
    hit_anything
}

/// The collector's list of hits (`00413f40`, +8).
pub(super) fn collector_list(e: &mut Engine, collector: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0041_3f40,
        extra_data::records::plane_center(e, collector)
    )
}

/// How many hits the collector's list holds (its word +4, `00726070`).
fn collected(e: &mut Engine, collector: u32) -> u32 {
    let list = collector_list(e, collector);
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list))
}

// Typed from 008afef0
/// The hit caster's word +0x3a8 (the swing compares it with the word of the actor's controller).
pub fn word_3a8(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x3a8))
}

// Typed from 008aff10
/// `00621b00` of the impact record's member at +0x54, its `ST0` as it is (the swing stores it as
/// the decal's float +0x40).
pub fn impact_value_54(e: &mut Engine, this: Ptr) -> f64 {
    f64::from(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_1b00,
        crate::havok::decal_caster::float_at_10(e, crate::word_as(this.addr().wrapping_add(0x54)))
    ))
}

// Typed from 008aff30
/// `bhkFilteredCdBodyCollector`'s constructor: the base's (`0062d350`), then its vtable
/// (`01084e54`). Answers `this`.
pub fn collector_new(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_d350,
        crate::env::trap::construct_all_pairs(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), COLLECTOR_VTABLE);
    this
}

// Typed from 008aff50
/// `bhkFilteredCdBodyCollector`'s scalar deleting destructor (`RET 4`): the body (`00cb9900`),
/// then the free (`0062d470`, `cdecl`) when bit 0 of `flags` is set. Answers `this`.
pub fn collector_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00cb_9900,
        crate::havok::lifecycle::destruct_3(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_d470,
            crate::env::trap::free_all_pairs(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 008aff80
/// `Actor::GetEyeVector` (Xbox PDB; `thiscall`, `RET 0xc`): the eye's position into `position`
/// (the player's eye source's world translation when there is one, else the actor's position with
/// `Actor::GetEyeLevel` added to its z, `FADD` at the thread's precision), for the player with the
/// controller's offset (`0070c410`) added when `offset` is set and `00524d10` holds; and
/// `direction` turned by the z rotation of the heading (slot 0x2bc), for the player times the x
/// rotation of `MobileObject::GetLooking`, then unitized.
pub fn eye_vector(e: &mut Engine, this: Ptr, position: Ptr, direction: Ptr, offset: u8) {
    let actor = this.addr();
    let at = position.addr();
    let source = e.mem.u32(PLAYER_EYE_SOURCE);
    if actor == e.mem.u32(PLAYER) && source != 0 {
        let from = world_translate(e, source);
        copy_point(e, at, from);
    } else {
        let from = typed_call!(
            dispatch::FAMILY,
            0x0043_6aa0,
            dispatch::refs::position(e, this)
        )
        .addr();
        copy_point(e, at, from);
        let eye = f64::from(typed_call!(
            FAMILY,
            0x008b_e940,
            actor_p6b::eye_level(e, this)
        ));
        let z = x87_add(eye, x87_m32(e.mem.u32(at + 8)));
        e.mem.set_u32(at + 8, x87_store32(z));
    }
    if offset != 0 && actor == e.mem.u32(PLAYER) {
        let player = e.mem.u32(PLAYER);
        if (typed_call!(
            crate::forms::FAMILY,
            0x0052_4d10,
            crate::forms::fields::tesobjectweap_read_u8_at_64b(e, crate::word_as(player))
        ) != 0)
        {
            e.with_stack(0x10, |e, scratch| {
                let player = e.mem.u32(PLAYER);
                let shift = engine_core::typed_call!(
                    crate::main_unit::FAMILY,
                    0x0070_c410,
                    crate::main_unit::activate_pick::fn_0070c410(
                        e,
                        crate::word_as(player),
                        crate::word_as(scratch)
                    )
                )
                .addr();
                add_to(e, at, shift);
            });
        }
    }
    e.with_stack(0xc0, |e, frame| {
        let matrix = frame.addr();
        let x_rotation = frame.addr() + 0x30;
        let product = frame.addr() + 0x60;
        same_word(e, matrix);
        let heading = stored(e.vcall(actor, 0x2bc, &args![0u32]).f64());
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_0c90, crate::cell_refs::bgsdecalmanager::fn_004a0c90(e, crate::word_as(matrix), crate::word_as(heading)));
        if actor == e.mem.u32(PLAYER) {
            same_word(e, x_rotation);
            let looking = typed_call!(FAMILY, 0x0093_1d70, movement::looking(e, this));
            { let arg0 = x_rotation; let arg1 = stored(looking); engine_core::typed_call!(crate::forms::FAMILY, 0x0052_4ac0, crate::forms::impact_records::nimatrix3_make_x_rotation(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1) };
            let result = typed_call!(
                dispatch::FAMILY,
                0x0043_f8d0,
                dispatch::math::multiply(
                    e,
                    Ptr::new(matrix),
                    Ptr::new(product),
                    Ptr::new(x_rotation)
                )
            )
            .addr();
            for i in 0..9 {
                let word = e.mem.u32(result + 4 * i);
                e.mem.set_u32(matrix + 4 * i, word);
            }
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9f50,
            crate::cell_refs::reference_updates::multibound_matrix_get_axis(
                e,
                crate::word_as(matrix),
                1u32,
                crate::word_as(direction)
            )
        );
        normalize(e, direction.addr());
    });
}
