//! `MagicCaster`'s explosions (the Xbox PDB unit `fallout/magic/magiccaster`, translated in
//! `magiccaster.rs`), native: `CheckWillKill`, `DoExplosion` with the phantom's body loop and the
//! actor explosion, the body impulse and the line-of-sight pick.
//!
//! **Native.** Calls into this family go through `typed_call!`; the Havok, node and setting
//! functions stay by address.
//!
//! **Floats.** Every x87 step is computed at the running thread's precision (engine-core's x87
//! helpers), each stored as a float where the exe stores one; comparisons keep the exe's order.

// The exe compares against the x87 stack with negated compares on purpose: `!(a > b)` is
// true for a NaN too, as `FCOMPP` sets the flags.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use super::magic_caster::{actor_of, hkp_rigid_body_apply_linear_impulse};
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `__RTDynamicCast` (cdecl: object, 0, source type, target type, 0).
/// RTTI type descriptors.
/// The default listener position (`NiPoint3`, three words) passed by value.
const DEFAULT_POINT: u32 = 0x011f_426c;
/// The player reference pointer.
const PLAYER: u32 = 0x011d_ea3c;

const AREA_FACTOR: u32 = 0x011d_15e0;
const ZERO: u32 = 0x0101_2060;
const HALF: u32 = 0x0101_1588;
const TWO: u32 = 0x0101_1590;
const THREE_QUARTERS: u32 = 0x0101_de30;
const FORCE_LIMIT_SETTING: u32 = 0x011d_1884;
const FORCE_SCALE_SETTING: u32 = 0x011d_1b8c;

const FILTER_INFO: u32 = 0x0062_2290;

/// `CheckWillKill`'s callees.
const EFFECT_LIST_IS_HOSTILE: u32 = 0x0040_5d80;
const FOUR: u32 = 0x0101_e570;
const ADJUST_HEALTH_MODIFIER: u32 = 0x0088_08a0;

const CLAMPED_ACTOR_VALUE: u32 = 0x0066_ef20;
const PUSH_THRESHOLD_SETTING: u32 = 0x011d_180c;
const ACTOR_NAME: u32 = 0x0055_d520;
const CONSOLE_PRINT: u32 = 0x0070_3c00;
const TEXT_EXPLOSION: u32 = 0x0107_ad0c;
const EXPLOSION_OFFSET: u32 = 0x011a_9478;

const PICK_CONSTRUCT: u32 = 0x004a_3c20;
const PICK_SET_FROM: u32 = 0x004a_3da0;
const PICK_SET_TO: u32 = 0x004a_3eb0;

fn ftol(e: &mut Engine, value: f64) -> u32 {
    engine_core::abi::RetVal::into_ret(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    ))
    .u32()
}

fn point_words(e: &mut Engine, point: u32) -> [u32; 3] {
    [
        e.mem.u32(point),
        e.mem.u32(point.wrapping_add(4)),
        e.mem.u32(point.wrapping_add(8)),
    ]
}

pub(super) fn put_point(e: &mut Engine, point: u32, words: [u32; 3]) {
    for (i, word) in words.iter().enumerate() {
        let at = u32::try_from(i).expect("three words");
        e.mem.set_u32(point.wrapping_add(4 * at), *word);
    }
}

/// The `float` value of a setting (its address from `00403e20`), loaded (`FLD`).
pub(super) fn setting_load(e: &mut Engine, setting: u32) -> f64 {
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    x87_load32(e.mem.u32(value))
}

// Typed from 00817970
pub fn magic_caster_check_will_kill(e: &mut Engine, this: Ptr, target: u32, spell: u32) -> bool {
    if target == 0 || spell == 0 {
        return false;
    }
    if e.vcall(target, 4, &[]).u32() == 0 {
        return false;
    }
    let reference = e.vcall(target, 4, &[]).u32();
    if !e.vcall(reference, 0x100, &[]).bool() {
        return false;
    }
    let reference = e.vcall(target, 4, &[]).u32();
    if e.vcall(reference, 0x1d0, &[]).u32() == 0 {
        return false;
    }
    if !e
        .call(EFFECT_LIST_IS_HOSTILE, &args![spell.wrapping_add(0xc)])
        .bool()
    {
        return false;
    }
    let caster_actor = actor_of(e, this);
    let actor = e.vcall(target, 4, &[]).u32();
    let health = x87_store32(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_8ad0, crate::cell_refs::reference_streams::tesobjectrefr_query_actor_field_108(e, crate::word_as(actor)); registers actor).f64());
    let mut node = e.vcall(target, 8, &[]).u32();
    let mut total = 0.0f32.to_bits();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let effect = e.mem.u32(item);
        if effect != 0
            && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, effect)) == spell
        {
            let setting = typed_call!(
                crate::interface::FAMILY,
                0x007d_f1d0,
                crate::interface::stats_menu::fn_007df1d0(e, crate::word_as(effect))
            );
            let value = if typed_call!(
                crate::magic::FAMILY,
                0x0040_3e80,
                crate::magic::methods::effectitem_test(e, crate::word_as(setting))
            ) {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0058_6150,
                    crate::cell_refs::records::get_tes_world_space_p_music_type(
                        e,
                        crate::word_as(setting)
                    )
                )
                .addr()
            } else {
                let effect_item =
                    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, effect));
                engine_core::abi::RetVal::into_ret(typed_call!(
                    crate::magic::FAMILY,
                    0x0040_3ea0,
                    crate::magic::operations::effectitem_query_i_actor_value(
                        e,
                        crate::word_as(effect_item)
                    )
                ))
                .u32()
            };
            if value == 0x10
                && typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_3e60,
                    crate::dispatch::forward::effectitem_forward(e, crate::word_as(setting), 4u32)
                )
                && !typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_3e60,
                    crate::dispatch::forward::effectitem_forward(e, crate::word_as(setting), 2u32)
                )
            {
                let mut damage = x87_store32(f64::from(typed_call!(
                    crate::animation::FAMILY,
                    0x0049_5460,
                    crate::animation::transform::scale_of(e, crate::word_as(effect))
                )));
                let duration = f64::from(typed_call!(
                    crate::process::FAMILY,
                    0x007d_f1f0,
                    crate::process::levels::hour_last_processed(e, crate::word_as(effect))
                ));
                // FCOMP / TEST AH,0x41 / JNZ: on when above.
                if duration > e.mem.f64(ZERO) {
                    let duration = x87_store32(f64::from(typed_call!(
                        crate::process::FAMILY,
                        0x007d_f1f0,
                        crate::process::levels::hour_last_processed(e, crate::word_as(effect))
                    )));
                    let part = x87_store32(f64::from(typed_call!(
                        crate::draw_f::FAMILY,
                        0x0040_4010,
                        crate::draw_f::helpers::float_max(e, 0.0f32, crate::word_as(duration))
                    )));
                    let four = x87_quiet_bits(e.mem.u32(FOUR));
                    let scale = x87_store32(f64::from(typed_call!(
                        crate::draw_f::FAMILY,
                        0x0040_ebd0,
                        crate::draw_f::helpers::float_min(
                            e,
                            crate::word_as(four),
                            crate::word_as(part)
                        )
                    )));
                    damage = x87_store32(x87_mul(x87_load32(damage), x87_m32(scale)));
                }
                total = x87_store32(x87_add(x87_load32(total), x87_m32(damage)));
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let negated = x87_store32(-x87_load32(total));
    let adjusted = e
        .call(ADJUST_HEALTH_MODIFIER, &args![actor, negated, caster_actor])
        .f64();
    let total = x87_store32(-adjusted);
    // FCOMPP (the health against the total) / TEST AH,0x41 / JP: true when below or equal.
    x87_load32(health) <= x87_load32(total)
}

// Typed from 00817b90
#[allow(clippy::too_many_arguments)]
pub fn magic_caster_do_explosion(
    e: &mut Engine,
    this: Ptr,
    x: u32,
    y: u32,
    z: u32,
    cell: u32,
    spell: u32,
    effect: u32,
    list: u32,
    effectiveness: f32,
    scale: f32,
) {
    let setting = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(effect))
    );
    if !typed_call!(
        crate::dispatch::FAMILY,
        0x0040_3e60,
        crate::dispatch::forward::effectitem_forward(e, crate::word_as(setting), 0x2000_0000u32)
    ) {
        return;
    }
    let area = typed_call!(
        crate::magic::FAMILY,
        0x0040_4420,
        crate::magic::operations::effect_item_get_area(e, crate::word_as(effect))
    );
    let radius = x87_store32(x87_mul(
        x87_mul(setting_load(e, AREA_FACTOR), f64::from(area)),
        x87_m32(scale.to_bits()),
    ));
    // FCOMP / TEST AH,0x41 / JNZ: on when above.
    if !(x87_load32(radius) > e.mem.f64(ZERO)) {
        return;
    }
    let is_target =
        u32::from(typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, effect)) == 2);
    let magnitude = typed_call!(
        crate::magic::FAMILY,
        0x0040_4390,
        crate::magic::operations::effect_item_get_magnitude(e, crate::word_as(effect))
    );
    let magnitude = ftol(
        e,
        x87_mul(f64::from(magnitude), x87_m32(effectiveness.to_bits())),
    );
    let duration = typed_call!(
        crate::magic::FAMILY,
        0x0040_44d0,
        crate::magic::operations::effect_item_get_duration(e, crate::word_as(effect))
    );
    let duration = ftol(
        e,
        x87_mul(f64::from(duration), x87_m32(effectiveness.to_bits())),
    );
    let area_words = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::magic::FAMILY,
        0x0040_4420,
        crate::magic::operations::effect_item_get_area(e, crate::word_as(effect))
    ))
    .u32();
    let setting = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(effect))
    );
    let base_cost = x87_store32(f64::from(typed_call!(
        crate::sky::FAMILY,
        0x0063_9b20,
        crate::sky::precipitation::float_at_5c(e, crate::word_as(setting))
    )));
    let cost = x87_store32(engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0064_90b0,
        crate::magic::effect_processing::magic_formulas_get_magic_effect_cost(
            e,
            crate::word_as(base_cost),
            crate::word_as(area_words),
            crate::word_as(duration),
            crate::word_as(magnitude),
            crate::word_as(is_target)
        )
    ));
    let half = x87_store32(x87_mul(x87_load32(radius), e.mem.f64(HALF)));
    e.with_stack(0x100, |e, frame| {
        let at = |offset: u32| frame.addr().wrapping_add(0x100 - offset);
        let point = at(0xf0);
        put_point(e, point, [x, y, z]);
        let info = at(0x80);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_e4e0,
            crate::cell_refs::operations::tesobjectrefr_construct_3(e, crate::word_as(info))
        );
        let negative = x87_store32(-x87_load32(half));
        let corner = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, at(0x8c), negative, negative, negative)
        );
        let low = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(point),
                crate::word_as(at(0x98)),
                crate::word_as(corner)
            )
        )
        .addr();
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(e, crate::word_as(at(0x60)), crate::word_as(low))
        );
        let positive = x87_quiet_bits(half);
        let corner = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, at(0xa4), positive, positive, positive)
        );
        let high = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(point),
                crate::word_as(at(0xb0)),
                crate::word_as(corner)
            )
        )
        .addr();
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(e, crate::word_as(at(0x50)), crate::word_as(high))
        );
        let layer = typed_call!(
            crate::scripts::FAMILY,
            0x005d_be10,
            crate::scripts::methods::tesscriptfunctions_initialize_globals_counter(e)
        );
        let filter = e
            .call(FILTER_INFO, &args![at(0xb4), 0x29u32, layer, 0u32])
            .u32();
        let word = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, filter));
        e.mem.set_u32(info, word);
        let phantom = at(0xcc);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_e550,
            crate::cell_refs::components::bhk_aabb_phantom_new(
                e,
                crate::word_as(phantom),
                crate::word_as(info)
            )
        );
        let world = typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
        );
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_5810,
            crate::havok::world_object::add(e, crate::word_as(phantom), crate::word_as(world))
        );
        let bodies = typed_call!(FAMILY, 0x0081_8110, fn_00818110(e, Ptr::new(phantom)));
        let mut index = 0i32;
        while index < typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, bodies)) as i32 {
            let entry = typed_call!(
                crate::env::FAMILY,
                0x0062_9ab0,
                crate::env::loadedareabound::fn_00629ab0(
                    e,
                    crate::word_as(bodies),
                    crate::word_as(index as u32)
                )
            )
            .addr();
            let item = e.mem.u32(entry);
            let body = typed_call!(
                crate::forms::FAMILY,
                0x004b_59f0,
                crate::forms::operations::globalfunc_query_in_order(e, crate::word_as(item))
            );
            if body != 0 {
                typed_call!(
                    FAMILY,
                    0x0081_8150,
                    fn_00818150(e, this, body, x, y, z, effect, f32::from_bits(cost))
                );
            }
            index = index.wrapping_add(1);
        }
        typed_call!(
            crate::havok::FAMILY,
            0x00c9_f420,
            crate::havok::methods::bhk_phantom_remove(e, crate::word_as(phantom))
        );
        let caster_actor = actor_of(e, this);
        let mut node = list;
        while node != 0 {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(item) == 0 {
                break;
            }
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let reference = e.mem.u32(item);
            let actor = if e.vcall(reference, 0x100, &[]).bool() {
                reference
            } else {
                0
            };
            if actor != 0 && actor != caster_actor && e.vcall(actor, 0x1d0, &[]).u32() != 0 {
                explode_if_killed(e, this, actor, point, radius, spell, x, y, z, effect, cost);
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        let player = e.mem.u32(PLAYER);
        if player != 0 && player != caster_actor && e.vcall(player, 0x1d0, &[]).u32() != 0 {
            explode_if_killed(e, this, player, point, radius, spell, x, y, z, effect, cost);
        }
        typed_call!(
            crate::havok::FAMILY,
            0x00c9_f530,
            crate::havok::phantom::bhk_aabb_phantom_destructor(e, crate::word_as(phantom))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_d730,
            crate::cell_refs::operations::tesobjectrefr_invoke(e, crate::word_as(info))
        );
    });
}

/// [`magic_caster_do_explosion`]'s test and explosion of one actor.
#[allow(clippy::too_many_arguments)]
fn explode_if_killed(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    point: u32,
    radius: u32,
    spell: u32,
    x: u32,
    y: u32,
    z: u32,
    effect: u32,
    cost: u32,
) {
    let distance = x87_store32(f64::from(typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_2380,
        crate::refr_3d::queries::fn_00572380(e, crate::word_as(actor), crate::word_as(point))
    )));
    // FCOMPP (the radius against the distance) / TEST AH,1 / JNZ: on when not below.
    if !(x87_load32(radius) >= x87_load32(distance)) {
        return;
    }
    if e.vcall(actor, 0x22c, &args![0u32]).bool() {
        return;
    }
    if (typed_call!(
        crate::ai::FAMILY,
        0x008a_ce90,
        crate::ai::actor_life_state::is_ghost(e, crate::word_as(actor))
    ) != 0)
    {
        return;
    }
    let target = if actor != 0 {
        actor.wrapping_add(0x94)
    } else {
        0
    };
    if typed_call!(
        FAMILY,
        0x0081_7970,
        magic_caster_check_will_kill(e, this, target, spell)
    ) {
        typed_call!(
            FAMILY,
            0x0081_8310,
            magic_caster_explode_actor(e, this, actor, x, y, z, effect, f32::from_bits(cost))
        );
    }
}

// Typed from 00818110
pub fn fn_00818110(e: &mut Engine, this: Ptr) -> u32 {
    let proxy = typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(this))
    );
    if proxy != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_c650,
            crate::cell_refs::tes_p2::fn_0045c650(e, crate::word_as(proxy))
        )
        .addr()
    } else {
        0
    }
}

/// The force of an explosion (`00649300` with the cost and the area truncated) on
/// something at `distance`, the three other words given; lowered to the setting at
/// `011d1884`.
fn explosion_force(e: &mut Engine, effect: u32, cost: f32, distance: u32, rest: [u32; 3]) -> u32 {
    let area = typed_call!(
        crate::magic::FAMILY,
        0x0040_4420,
        crate::magic::operations::effect_item_get_area(e, crate::word_as(effect))
    );
    let factor = setting_load(e, AREA_FACTOR);
    let area = ftol(e, x87_mul(factor, f64::from(area)));
    let cost = ftol(e, x87_load32(cost.to_bits()));
    x87_store32(
        // 00649300 reads only the first four of the six pushed words ([EBP+8] to [EBP+0x14]).
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0064_9300,
            crate::magic::effect_processing::magicformulas_query_setting(
                e,
                crate::word_as(cost),
                crate::word_as(area),
                crate::word_as(distance),
                crate::word_as(rest[0])
            );
            words cost, area, distance, rest[0];
            unused rest[1], rest[2]
        ),
    )
}

/// Lowers the force to the setting at `011d1884` when that is below it.
fn limit_force(e: &mut Engine, force: u32) -> u32 {
    let limit = setting_load(e, FORCE_LIMIT_SETTING);
    // FCOMPP (the limit against the force) / TEST AH,5 / JP: lowered when the limit is below.
    if limit < x87_load32(force) {
        let value = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(FORCE_LIMIT_SETTING))
        );
        x87_quiet_bits(e.mem.u32(value))
    } else {
        force
    }
}

// Typed from 00818150
#[allow(clippy::too_many_arguments)]
pub fn fn_00818150(
    e: &mut Engine,
    _this: Ptr,
    body: u32,
    x: u32,
    y: u32,
    z: u32,
    effect: u32,
    cost: f32,
) {
    e.with_stack(0x80, |e, frame| {
        let at = |offset: u32| frame.addr().wrapping_add(0x80 - offset);
        let point = at(0x7c);
        put_point(e, point, [x, y, z]);
        let position = at(0x14);
        let direction = at(0x20);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
        let source = typed_call!(
            crate::env::FAMILY,
            0x0063_10c0,
            crate::env::water::body_position(e, body)
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8620,
            crate::cell_refs::tes_p2::fn_00458620(
                e,
                crate::word_as(position),
                crate::word_as(source)
            )
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(position),
                crate::word_as(direction),
                crate::word_as(point)
            )
        );
        let distance = x87_store32(f64::from(typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_7910,
            crate::cell_refs::tes::ni_point3_unitize_get_length(e, crate::word_as(direction))
        )));
        let mut force = explosion_force(e, effect, cost, x87_quiet_bits(distance), [0, 0, 0]);
        // FCOMP / TEST AH,0x41 / JNZ: on when above.
        if !(x87_load32(force) > e.mem.f64(ZERO)) {
            return;
        }
        force = limit_force(e, force);
        let scale_value = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(FORCE_SCALE_SETTING))
        );
        force = x87_store32(x87_mul(x87_load32(force), x87_m32(e.mem.u32(scale_value))));
        let component = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_51b0,
            crate::cell_refs::methods::bgsprimitive_get_stride(e, crate::word_as(direction), 2u32)
        );
        let lifted = x87_store32(x87_add(x87_load32(e.mem.u32(component)), e.mem.f64(HALF)));
        e.mem.set_u32(component, lifted);
        let scaled = at(0x44);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(direction),
                crate::word_as(scaled),
                crate::word_as(x87_quiet_bits(force))
            )
        );
        let impulse = at(0x60);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, impulse));
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(e, crate::word_as(impulse), crate::word_as(scaled))
        );
        let mass = x87_store32(
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x004b_4ea0,
                crate::scene::unplaced_a_004::motion_get_mass(e, crate::word_as(body))
            )
            .f64(),
        );
        let factor = at(0x70);
        typed_call!(
            crate::scripts::FAMILY,
            0x005d_bf20,
            crate::scripts::command_queries::axis_vector(
                e,
                crate::word_as(factor),
                crate::word_as(mass)
            )
        );
        typed_call!(
            crate::havok::FAMILY,
            0x0062_7920,
            crate::havok::area_bound::scale_by(e, crate::word_as(impulse), crate::word_as(factor))
        );
        typed_call!(
            crate::havok::FAMILY,
            0x00c9_c1d0,
            crate::havok::bodies::activate(e, crate::word_as(body))
        );
        typed_call!(
            FAMILY,
            0x0081_82d0,
            hkp_rigid_body_apply_linear_impulse(e, Ptr::new(body), impulse)
        );
    });
}

// Typed from 00818310
#[allow(clippy::too_many_arguments)]
pub fn magic_caster_explode_actor(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    x: u32,
    y: u32,
    z: u32,
    effect: u32,
    cost: f32,
) {
    e.with_stack(0xc0, |e, frame| {
        let at = |offset: u32| frame.addr().wrapping_add(0xc0 - offset);
        let point = at(0xb8);
        put_point(e, point, [x, y, z]);
        let top = e.vcall(actor, 0x1dc, &args![at(0x84)]).u32();
        let bottom = e.vcall(actor, 0x1d8, &args![at(0x90)]).u32();
        let height = x87_store32(x87_sub(
            x87_load32(e.mem.u32(top.wrapping_add(8))),
            x87_m32(e.mem.u32(bottom.wrapping_add(8))),
        ));
        let position = at(0x24);
        let source = e.vcall(actor, 0x1f4, &[]).u32();
        let words = point_words(e, source);
        put_point(e, position, words);
        let raised = x87_store32(x87_add(
            x87_mul(x87_load32(height), e.mem.f64(THREE_QUARTERS)),
            x87_m32(e.mem.u32(position.wrapping_add(8))),
        ));
        e.mem.set_u32(position.wrapping_add(8), raised);
        let difference = at(0x0c);
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(position),
                crate::word_as(difference),
                crate::word_as(point)
            )
        );
        let distance = x87_store32(f64::from(typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(difference))
        )));
        let fatigue = x87_store32(f64::from(typed_call!(
            crate::ai::FAMILY,
            0x0089_3530,
            crate::ai::actor_p3::actor_get_fatigue_percentage(e, crate::word_as(actor))
        )));
        let value_b = e
            .call(
                CLAMPED_ACTOR_VALUE,
                &args![actor.wrapping_add(0xa4), 0xbu32],
            )
            .u32();
        let value_a = e
            .call(
                CLAMPED_ACTOR_VALUE,
                &args![actor.wrapping_add(0xa4), 0xau32],
            )
            .u32();
        let mut force = explosion_force(
            e,
            effect,
            cost,
            x87_quiet_bits(distance),
            [value_a, value_b, fatigue],
        );
        force = limit_force(e, force);
        let threshold = setting_load(e, PUSH_THRESHOLD_SETTING);
        // FCOMPP (the threshold against the force) / TEST AH,5 / JP: pushed when the
        // threshold is below.
        if threshold < x87_load32(force) {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            e.vcall(
                process,
                0x418,
                &args![actor, x, y, z, x87_quiet_bits(force)],
            );
        } else if x87_load32(force) > e.mem.f64(ZERO) {
            let caster_actor = actor_of(e, this);
            if caster_actor != 0 {
                let offset = at(0x40);
                let origin = at(0x34);
                let words = point_words(e, EXPLOSION_OFFSET);
                put_point(e, offset, words);
                let words = point_words(e, DEFAULT_POINT);
                put_point(e, origin, words);
                let node = e.vcall(caster_actor, 0x1d0, &[]).u32();
                if node != 0 {
                    let transform = at(0x78);
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0047_6a80,
                        crate::dispatch::math::transform_new(e, crate::word_as(transform))
                    );
                    let own = typed_call!(
                        crate::forms::FAMILY,
                        0x0046_1130,
                        crate::forms::unplaced_members::member_68(e, crate::word_as(node))
                    );
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x004b_4880,
                        crate::dispatch::math::invert_non_uniform(
                            e,
                            crate::word_as(own),
                            crate::word_as(transform)
                        )
                    );
                    let moved = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0052_4c40,
                        crate::forms::file_records::tesobjectweap_query_matrix_multiply_vector(
                            e,
                            crate::word_as(transform),
                            crate::word_as(at(0x9c)),
                            crate::word_as(point)
                        )
                    )
                    .addr();
                    let words = point_words(e, moved);
                    put_point(e, offset, words);
                    let moved = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0052_4c40,
                        crate::forms::file_records::tesobjectweap_query_matrix_multiply_vector(
                            e,
                            crate::word_as(transform),
                            crate::word_as(at(0xa8)),
                            crate::word_as(position)
                        )
                    )
                    .addr();
                    let words = point_words(e, moved);
                    put_point(e, origin, words);
                }
                let push = x87_store32(x87_mul(x87_load32(force), e.mem.f64(TWO)));
                e.vcall(
                    actor,
                    0x478,
                    &args![caster_actor, push, 0.0f32, origin, offset],
                );
            }
        }
        if x87_load32(force) > e.mem.f64(ZERO)
            && (typed_call!(
                crate::scripts::FAMILY,
                0x005b_6f70,
                crate::scripts::fields::tesscriptfunctions_read_verbose_messages(e)
            ) != 0)
        {
            let name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
            );
            let value = x87_load32(force);
            e.call(CONSOLE_PRINT, &args![TEXT_EXPLOSION, value, name]);
        }
    });
}

// Typed from 008190d0
#[allow(clippy::too_many_arguments)]
pub fn magic_caster_run_explosion_los_pick(
    e: &mut Engine,
    _this: Ptr,
    x: u32,
    y: u32,
    z: u32,
    actor: u32,
) -> bool {
    if actor == 0 {
        return false;
    }
    let world = if typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
    ) != 0
    {
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
        );
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
        )
    } else {
        0
    };
    if world == 0 {
        return false;
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_2870,
        crate::havok::collision_filter::bhk_collision_filter_set_multi_layer_collision(
            e,
            0x27u32,
            0x0002_6206u32,
            0u32
        )
    );
    e.with_stack(0x100, |e, frame| {
        let at = |offset: u32| frame.addr().wrapping_add(0x100 - offset);
        let point = at(0xe0);
        put_point(e, point, [x, y, z]);
        let target = at(0x20);
        let source = e.vcall(actor, 0x1f4, &[]).u32();
        let words = point_words(e, source);
        put_point(e, target, words);
        let height = f64::from(typed_call!(
            crate::ai::FAMILY,
            0x0088_53a0,
            crate::ai::actor_update::height(e, crate::word_as(actor))
        ));
        let raised = x87_store32(x87_add(
            x87_mul(height, e.mem.f64(HALF)),
            x87_m32(e.mem.u32(target.wrapping_add(8))),
        ));
        e.mem.set_u32(target.wrapping_add(8), raised);
        let pick = at(0xd0);
        let filter = at(0xd4);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3c20,
            crate::cell_refs::decal_picks::fn_004a3c20(e, crate::word_as(pick))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x008c_71b0,
            crate::dispatch::refs::store_word(e, crate::word_as(filter), 0u32)
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_39f0,
            crate::cell_refs::methods::bgsdecalmanager_set_mask(e, crate::word_as(filter), 0x27u32)
        );
        let group = if typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(actor))
        ) != 0
        {
            let controller = typed_call!(
                crate::ai::FAMILY,
                0x0093_06d0,
                crate::ai::mobile_object::char_controller(e, crate::word_as(actor))
            );
            typed_call!(
                crate::magic::FAMILY,
                0x0081_9250,
                crate::magic::projectiles::member_high_half(e, crate::word_as(controller))
            )
        } else {
            typed_call!(
                crate::scripts::FAMILY,
                0x005d_be10,
                crate::scripts::methods::tesscriptfunctions_initialize_globals_counter(e)
            )
        };
        typed_call!(
            crate::scripts::FAMILY,
            0x0059_ce80,
            crate::scripts::conditions::fn_0059ce80(
                e,
                crate::word_as(filter),
                crate::word_as(group)
            )
        );
        let word = e.mem.u32(filter);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3f70,
            crate::cell_refs::reference_lifecycle::initialize_frame_bytes(
                e,
                crate::word_as(pick),
                crate::word_as(word)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3da0,
            crate::cell_refs::decal_picks::fn_004a3da0(
                e,
                crate::word_as(pick),
                crate::word_as(point)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3eb0,
            crate::cell_refs::decal_picks::fn_004a3eb0(
                e,
                crate::word_as(pick),
                crate::word_as(target)
            )
        );
        !e.vcall(world, 0xc8, &args![pick]).bool()
    })
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0081_7970, magic_caster_check_will_kill(Ptr, u32, u32) -> bool),
        entry!(
            0x0081_7b90,
            magic_caster_do_explosion(Ptr, u32, u32, u32, u32, u32, u32, u32, f32, f32)
        ),
        entry!(0x0081_8110, fn_00818110(Ptr) -> u32),
        entry!(0x0081_8150, fn_00818150(Ptr, u32, u32, u32, u32, u32, f32)),
        entry!(
            0x0081_8310,
            magic_caster_explode_actor(Ptr, u32, u32, u32, u32, u32, f32)
        ),
        entry!(
            0x0081_90d0,
            magic_caster_run_explosion_los_pick(Ptr, u32, u32, u32, u32) -> bool
        ),
    ]
}
