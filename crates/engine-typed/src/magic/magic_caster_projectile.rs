//! `MagicCaster`'s projectile and light (the Xbox PDB unit `fallout/magic/magiccaster`,
//! translated in `magiccaster.rs`), native: `FireProjectile` (the launch position, angles and
//! speed of a projectile from an actor or a non-actor caster), the light's update and its fade
//! test.
//!
//! **Native.** Calls into this family go through `typed_call!`; the vtable slots, the node and
//! projectile functions stay by address.
//!
//! **Floats.** Every x87 step is computed at the running thread's precision (engine-core's x87
//! helpers), each stored as a float where the exe stores one.

use super::magic_caster::actor_of;
use super::magic_caster_explosion::put_point;
use super::magic_caster_explosion::setting_load;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The default listener position (`NiPoint3`, three words) passed by value.
const DEFAULT_POINT: u32 = 0x011f_426c;
/// The player reference pointer.
const PLAYER: u32 = 0x011d_ea3c;
/// `MagicLight`'s update (`0081c320`, `RET 4`).
const MAGIC_LIGHT_UPDATE: u32 = 0x0081_c320;

const ANGLE_TO_TARGET: u32 = 0x009a_86e0;
const ANGLE_TO_TARGET_OV2: u32 = 0x009a_87f0;
const PROJECTILE_LAUNCH: u32 = 0x0081_e040;
const SPEED_SETTING: u32 = 0x011d_16f8;
/// The costliest effect of an effect list (`004064d0`, three words).
const GET_COSTLIEST_EFFECT: u32 = 0x0040_64d0;

/// `0.5`, `0.7` and `0.0` (`double`).
const HALF: u32 = 0x0101_1588;
const SEVEN_TENTHS: u32 = 0x0104_ee98;
const ZERO: u32 = 0x0101_2060;

fn point_words(e: &mut Engine, point: u32) -> [u32; 3] {
    [
        e.mem.u32(point),
        e.mem.u32(point.wrapping_add(4)),
        e.mem.u32(point.wrapping_add(8)),
    ]
}

// Typed from 00818610
pub fn magic_caster_fire_projectile(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.vcall(base, 0x34, &[]).u32() == 0 {
        return;
    }
    let reference = e.vcall(base, 0x2c, &[]).u32();
    let actor = actor_of(e, this);
    let target = if e.vcall(base, 0x44, &[]).u32() != 0 {
        let desired = e.vcall(base, 0x44, &[]).u32();
        e.vcall(desired, 4, &[]).u32()
    } else {
        0
    };
    let spell = e.vcall(base, 0x34, &[]).u32();
    let effect = e
        .call(
            GET_COSTLIEST_EFFECT,
            &args![spell.wrapping_add(0xc), 2u32, 0u32],
        )
        .u32();
    let spell = e.vcall(base, 0x34, &[]).u32();
    let setting = engine_core::typed_call!(crate::magic::FAMILY, 0x0040a300, crate::magic::effect_updates::magic_item_get_av_effect(e, crate::word_as(spell), crate::word_as(0u32)); registers spell, 0u32).u32();
    if effect == 0 || reference == 0 {
        return;
    }
    let launch = true;
    let effect_present = effect != 0;
    e.with_stack(0xd0, |e, frame| {
        let at = |offset: u32| frame.addr().wrapping_add(0xd0 - offset);
        let position = at(0x40);
        let offset = at(0x34);
        let angles = at(0x28);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
        let words = point_words(e, DEFAULT_POINT);
        put_point(e, offset, words);
        put_point(e, angles, words);
        if actor != 0 {
            let z = x87_store32(e.vcall(actor, 0x2bc, &args![0u32]).f64());
            e.mem.set_u32(angles.wrapping_add(8), z);
            let x = x87_store32(typed_call!(
                crate::ai::FAMILY,
                0x0093_1d70,
                crate::ai::movement::looking(e, crate::word_as(actor))
            ));
            e.mem.set_u32(angles, x);
            let source = e.vcall(reference, 0x1f4, &[]).u32();
            let words = point_words(e, source);
            put_point(e, position, words);
            let top = e.vcall(reference, 0x1dc, &args![at(0x64)]).u32();
            let bottom = e.vcall(reference, 0x1d8, &args![at(0x70)]).u32();
            let height = x87_store32(x87_sub(
                x87_load32(e.mem.u32(top.wrapping_add(8))),
                x87_m32(e.mem.u32(bottom.wrapping_add(8))),
            ));
            let lift = x87_store32(x87_mul(x87_load32(height), e.mem.f64(SEVEN_TENTHS)));
            e.mem.set_u32(offset.wrapping_add(8), lift);
            typed_call!(
                crate::pathing::FAMILY,
                0x0063_c8a0,
                crate::pathing::point::add_to(e, crate::word_as(position), crate::word_as(offset))
            );
        } else {
            let speed = f64::from(typed_call!(
                crate::ai::FAMILY,
                0x009b_0bd0,
                crate::ai::fields::explosion_read_f32_at_74(e, crate::word_as(setting))
            ));
            let speed = x87_store32(x87_mul(setting_load(e, SPEED_SETTING), speed));
            let aim = e
                .call(
                    ANGLE_TO_TARGET,
                    &args![at(0x7c), reference, target, speed, 0.0f32, 2u32],
                )
                .u32();
            let own = typed_call!(
                crate::extra_data::FAMILY,
                0x0043_0830,
                crate::extra_data::objects::angles_of(e, crate::word_as(reference))
            );
            let summed = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9e90,
                crate::pathing::point::add(
                    e,
                    crate::word_as(own),
                    crate::word_as(at(0x88)),
                    crate::word_as(aim)
                )
            )
            .addr();
            let words = point_words(e, summed);
            put_point(e, angles, words);
            let source = e.vcall(reference, 0x1f4, &[]).u32();
            let words = point_words(e, source);
            put_point(e, position, words);
            let top = e.vcall(reference, 0x1dc, &args![at(0x94)]).u32();
            let bottom = e.vcall(reference, 0x1d8, &args![at(0xa0)]).u32();
            let raised = x87_store32(x87_add(
                x87_mul(
                    x87_sub(
                        x87_load32(e.mem.u32(top.wrapping_add(8))),
                        x87_m32(e.mem.u32(bottom.wrapping_add(8))),
                    ),
                    e.mem.f64(HALF),
                ),
                x87_m32(e.mem.u32(position.wrapping_add(8))),
            ));
            e.mem.set_u32(position.wrapping_add(8), raised);
        }
        let node = e.vcall(base, 0x30, &[]).u32();
        if node != 0 {
            let source = typed_call!(
                crate::draw::FAMILY,
                0x0045_bb80,
                crate::draw::packet::world_translate(e, crate::word_as(node))
            );
            let words = point_words(e, source);
            put_point(e, position, words);
        }
        let player = e.mem.u32(PLAYER);
        let player_caster = if player != 0 {
            player.wrapping_add(0x88)
        } else {
            0
        };
        if base != player_caster && actor != 0 && target != 0 {
            let speed = if setting != 0 {
                x87_store32(f64::from(typed_call!(
                    crate::ai::FAMILY,
                    0x009b_0bd0,
                    crate::ai::fields::explosion_read_f32_at_74(e, crate::word_as(setting))
                )))
            } else {
                1.0f32.to_bits()
            };
            let speed = x87_store32(x87_mul(setting_load(e, SPEED_SETTING), x87_m32(speed)));
            let combat = e.vcall(actor, 0x428, &[]).u32();
            let segment = if combat != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0098_1920,
                    crate::ai::lifecycle::combat_controller_get_target_segment_in_view(
                        e,
                        crate::word_as(combat)
                    )
                )
            } else {
                1
            };
            let [px, py, pz] = point_words(e, position);
            let aim = e
                .call(
                    ANGLE_TO_TARGET_OV2,
                    &args![at(0xac), px, py, pz, target, speed, 0.0f32, segment],
                )
                .u32();
            let words = point_words(e, aim);
            put_point(e, angles, words);
        }
        if effect_present && launch {
            let [ax, ay, az] = point_words(e, angles);
            let [px, py, pz] = point_words(e, position);
            let spell = e.vcall(base, 0x34, &[]).u32();
            let light = e.mem.u32(base.wrapping_add(4));
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0081_e040,
                crate::magic::magicprojectile::magic_projectile_launch(
                    e,
                    crate::word_as(base),
                    crate::word_as(0u32),
                    crate::word_as(light),
                    crate::word_as(spell),
                    crate::word_as(effect),
                    crate::word_as(setting),
                    crate::word_as(px),
                    crate::word_as(py),
                    crate::word_as(pz),
                    crate::word_as(ax),
                    crate::word_as(ay),
                    crate::word_as(az)
                )
            );
            e.mem.set_u32(base.wrapping_add(4), 0);
        }
    });
    let light = e.mem.u32(base.wrapping_add(4));
    if light != 0 {
        let object = e.mem.u32(base.wrapping_add(4));
        if object != 0 {
            typed_call!(
                crate::magic::FAMILY,
                0x0080_fcc0,
                crate::magic::magic_ball_projectile::fn_0080fcc0(e, crate::word_as(object), 1u32)
            );
        }
        e.mem.set_u32(base.wrapping_add(4), 0);
    }
}

// Typed from 00818b10
pub fn fn_00818b10(e: &mut Engine, this: Ptr, time: f32) {
    let base = this.addr();
    let light = e.mem.u32(base.wrapping_add(4));
    if light == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_c320,
        crate::magic::magiclight::fn_0081c320(
            e,
            crate::word_as(light),
            crate::word_as(x87_quiet_bits(time.to_bits()))
        )
    );
    if e.vcall(base, 0x34, &[]).u32() != 0 {
        return;
    }
    let light = e.mem.u32(base.wrapping_add(4));
    if typed_call!(FAMILY, 0x0081_8ba0, fn_00818ba0(e, Ptr::new(light))) {
        return;
    }
    let light = e.mem.u32(base.wrapping_add(4));
    let object = light;
    if object != 0 {
        typed_call!(
            crate::magic::FAMILY,
            0x0080_fcc0,
            crate::magic::magic_ball_projectile::fn_0080fcc0(e, crate::word_as(object), 1u32)
        );
    }
    e.mem.set_u32(base.wrapping_add(4), 0);
}

// Typed from 00818ba0
pub fn fn_00818ba0(e: &mut Engine, this: Ptr) -> bool {
    x87_load32(e.mem.u32(this.addr().wrapping_add(0x14))) > e.mem.f64(ZERO)
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0081_8610, magic_caster_fire_projectile(Ptr)),
        entry!(0x0081_8b10, fn_00818b10(Ptr, f32)),
        entry!(0x0081_8ba0, fn_00818ba0(Ptr) -> bool),
    ]
}
