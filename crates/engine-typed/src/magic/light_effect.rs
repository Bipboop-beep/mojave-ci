//! `LightEffect` (the Xbox PDB unit `fallout/magic/lighteffect`, translated in `lighteffect.rs`),
//! native: the effect that gives its target's 3D a point light, with its constructor and
//! destructors, copy, copy data, start, update, finish, the light's attach and detach, the best
//! light walk, the point divide, the create and the load finishers and revert.
//!
//! **Native.** Calls into this family go through `typed_call!`; the `ActiveEffect` base methods,
//! the node and renderer calls, the settings and the player's node stay by address. The JIP LN
//! NVSE seams (`0x80ECA8` and `0x80EA39`) are kept where the translation has them.
//!
//! **Floats.** Every x87 step is computed at the running thread's precision (engine-core's x87
//! helpers), each stored as a float where the exe stores one.

use super::active_effect;
use super::bound_item_effect::cast as cast_to;
use super::invisibility_effect::target_actor;
use super::FAMILY;
use engine_core::extend::jip_patches;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `LightEffect`'s vtable (`0107a2cc`).
const LIGHT_EFFECT_VTABLE: u32 = 0x0107_a2cc;
const TYPE_ACTIVE_EFFECT: u32 = 0x011a_0d1c;
const TYPE_LIGHT_EFFECT: u32 = 0x011a_116c;
/// `TESObjectREFR::KillLight` (`00572a50`, `thiscall`, `RET 4`).
/// `TESObjectREFR::GetSpellEffectLight` (`00572750`, `thiscall`) and the setter
/// `00572770` (`thiscall`, `RET 4`).
/// The number of light effects with a light (`011dc304`).
const LIGHT_COUNT: u32 = 0x011d_c304;
/// The setting whose integer value is the most light effects allowed (`011d1d18`, read
/// through `0043d4d0`, which answers the address of its value).
const MAX_LIGHTS_SETTING: u32 = 0x011d_1d18;
/// The `float` settings `AttachLight` reads (their names are not in the exe's data).
const RADIUS_ADD_SETTING: u32 = 0x011d_1980;
const RADIUS_SCALE_SETTING: u32 = 0x011d_15e0;
const OFFSET_X_SETTING: u32 = 0x011d_1a30;
const OFFSET_Y_SETTING: u32 = 0x011d_1a84;
const OFFSET_Z_SETTING: u32 = 0x011d_15ec;
/// `005b5e40` (`cdecl`, one word): prints an editor warning.
const EDITOR_WARNING: u32 = 0x005b_5e40;
/// `"EDITOR: Light Effect has no Light object associated with it. ..."` (`0107a328`).
const TEXT_NO_LIGHT: u32 = 0x0107_a328;
/// `255.0` (`float`, `01023cd8`).
const COLOR_SCALE: u32 = 0x0102_3cd8;
const LIGHT_SET_TRANSLATE: u32 = 0x004b_c1f0;
/// The player (`011dea3c`) and the player's node getter `00950bb0` (`thiscall`, `RET 4`).
const PLAYER: u32 = 0x011d_ea3c;

fn light(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr().wrapping_add(0x48))
    )
}

/// The address of a `float` setting's value.
fn setting_value(e: &mut Engine, setting: u32) -> u32 {
    typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    )
}

/// `AttachLight`'s attach through the node's slot +0xDC (`0x80ECA8`). JIP LN NVSE's G66 (a
/// fix, the row `NV_JIP_GAME_PATCHES`; 26 bytes at `0x80ECA8`) tests the node first.
#[inline]
fn jip_skips_attach(e: &mut Engine, node: u32) -> bool {
    e.jip_patches() & jip_patches::FIXES != 0 && e.site(0x0080_eca8, &[node]).is_some()
}

/// The size `AttachLight` allocates the effect's point light at (the `PUSH 0xFC` at
/// `0x80EA38`): 0xFC, or JIP's H03 seam answer when JIP is installed.
fn point_light_size(e: &mut Engine) -> u32 {
    if e.jip_patches() & jip_patches::INSTALLED != 0 {
        e.site(0x0080_ea39, &[]).unwrap_or(0xfc)
    } else {
        0xfc
    }
}

// Typed from 0080e610
pub fn fn_0080e610(e: &mut Engine, this: Ptr, caster: u32, spell: u32, effect: u32) -> Ptr {
    typed_call!(
        crate::magic::FAMILY,
        0x0080_3d30,
        crate::magic::active_effect_lifetime::construct(
            e,
            crate::word_as(this),
            crate::word_as(caster),
            crate::word_as(spell),
            crate::word_as(effect)
        )
    );
    e.mem.set_u32(this.addr(), LIGHT_EFFECT_VTABLE);
    let slot = this.addr().wrapping_add(0x48);
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(slot), engine_core::Ptr::new(0))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(slot), engine_core::Ptr::new(0))
    );
    this
}

// Typed from 0080e6a0
/// `LightEffect`'s scalar deleting destructor (`thiscall`, `RET 4`): the destructor
/// (`fn_0080e6d0`), then `operator delete` (`00401030`) when bit 0 of the flags is set.
/// Returns `this`.
pub fn light_effect_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0080_e6d0, fn_0080e6d0(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 0080e6d0
pub fn fn_0080e6d0(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.addr().wrapping_add(0x48)))
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0080_3ed0,
        crate::magic::active_effect_lifetime::destruct(e, crate::word_as(this))
    );
}

// Typed from 0080e730
pub fn light_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x4cu32)
    )
    .addr();
    let copy = if block != 0 {
        let caster = e.mem.u32(base + 0x28);
        let spell = e.mem.u32(base + 8);
        let effect = e.mem.u32(base + 0xc);
        typed_call!(
            FAMILY,
            0x0080_e610,
            fn_0080e610(e, Ptr::new(block), caster, spell, effect)
        )
        .addr()
    } else {
        0
    };
    e.vcall(base, 0x44, &args![copy]);
    copy
}

// Typed from 0080e7e0
pub fn light_effect_copy_data(e: &mut Engine, this: Ptr, target: u32) {
    typed_call!(
        FAMILY,
        0x0080_4090,
        active_effect::active_effect_copy_data(e, Ptr::new(this.addr()), Ptr::new(target))
    );
    let light_effect = cast_to(e, target, TYPE_ACTIVE_EFFECT, TYPE_LIGHT_EFFECT);
    if light_effect != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x006e_5cc0,
            crate::ai::movement::ni_pointer_assign(
                e,
                crate::word_as(light_effect.wrapping_add(0x48)),
                crate::word_as(this.addr().wrapping_add(0x48))
            )
        );
    }
}

// Typed from 0080e830
pub fn light_effect_start(e: &mut Engine, this: Ptr) {
    let actor = target_actor(e, this);
    if actor != 0 {
        // The exe tests the actor again for the base-class adjustment.
        let target = if actor != 0 {
            actor.wrapping_add(0x94)
        } else {
            0
        };
        typed_call!(
            FAMILY,
            0x0080_ee50,
            light_effect_attach_best_light_effect(e, target)
        );
    }
}

// Typed from 0080e8a0
pub fn light_effect_update(e: &mut Engine, this: Ptr, _unused_1: f32) {
    if light(e, this) == 0 {
        return;
    }
    let node = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 0u32)
    );
    if node == 0 {
        return;
    }
    let current = light(e, this);
    if typed_call!(
        crate::scene_node::FAMILY,
        0x00b5_b4a0,
        crate::scene_node::lists::get_light(e, crate::word_as(node), crate::word_as(current))
    ) == 0
    {
        let current = light(e, this);
        typed_call!(
            crate::scene_node::FAMILY,
            0x00b5_c940,
            crate::scene_node::lists::add_light(
                e,
                crate::word_as(node),
                crate::word_as(current),
                1u8
            )
        );
    }
}

// Typed from 0080e900
pub fn light_effect_finish(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0080_ed60, light_effect_detach_light(e, this));
    let actor = target_actor(e, this);
    if actor != 0 {
        let target = if actor != 0 {
            actor.wrapping_add(0x94)
        } else {
            0
        };
        typed_call!(
            FAMILY,
            0x0080_ee50,
            light_effect_attach_best_light_effect(e, target)
        );
    }
}

// Typed from 0080e970
/// `LightEffect::AttachLight` (Xbox PDB). Only when the effect has no light yet, its target
/// actor has no spell-effect light (`00572750`) and the light count (`011dc304`) is not
/// above the setting at `011d1d18`: makes the setting's light form's `NiPointLight` and
/// places it (colour, radius, float, translation), adds it to the shadow scene node,
/// attaches it under the actor's node through the node's slot +0xDC (with the JIP seams at
/// `0x80ECA8` and `0x80EA39`), records it on the actor (`00572770`) and counts it.
pub fn light_effect_attach_light(e: &mut Engine, this: Ptr) {
    let actor = target_actor(e, this);
    if light(e, this) != 0 || actor == 0 {
        return;
    }
    if typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_2750,
        crate::refr_3d::queries::tes_object_refr_get_spell_effect_light(e, crate::word_as(actor))
    ) != 0
    {
        return;
    }
    let max_lights = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(MAX_LIGHTS_SETTING))
    );
    if e.mem.i32(LIGHT_COUNT) > e.mem.i32(max_lights) {
        return;
    }
    let setting = typed_call!(
        crate::interface::FAMILY,
        0x007d_f1d0,
        crate::interface::stats_menu::fn_007df1d0(e, crate::word_as(this))
    );
    let light_form = typed_call!(
        crate::cell_refs::FAMILY,
        0x004f_d380,
        crate::cell_refs::records::tes_world_space_get_parent_world_simple(
            e,
            crate::word_as(setting)
        )
    )
    .addr();
    if light_form == 0 {
        e.call(EDITOR_WARNING, &args![TEXT_NO_LIGHT]);
        return;
    }
    let size = point_light_size(e);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(size))
    );
    let new_light = if block != 0 {
        typed_call!(
            crate::geometry::FAMILY,
            0x00a7_d670,
            crate::geometry::nimain_objects::point_light_construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    let slot = this.addr().wrapping_add(0x48);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(slot), crate::word_as(new_light))
    );
    let color = typed_call!(
        crate::forms::FAMILY,
        0x005e_3fc0,
        crate::forms::run_005e::impact_set_id(e, crate::word_as(light_form))
    );
    let red = x87_store32(f64::from(color & 0xff));
    let green = x87_store32(f64::from((color & 0xffff) >> 8 & 0xff));
    let blue = x87_store32(f64::from(color >> 16 & 0xff));
    e.with_stack(0x0c, |e, diffuse| {
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, diffuse, red, green, blue)
        );
        let scale = x87_quiet_bits(e.mem.u32(COLOR_SCALE));
        typed_call!(
            FAMILY,
            0x0080_ed20,
            fn_0080ed20(e, diffuse, f32::from_bits(scale))
        );
        let current = light(e, this);
        typed_call!(
            crate::game_update::FAMILY,
            0x004b_c2e0,
            crate::game_update::cell_frame::light_set_color(
                e,
                crate::word_as(current),
                crate::word_as(diffuse)
            )
        );
    });
    let add = setting_value(e, RADIUS_ADD_SETTING);
    let magnitude = f64::from(typed_call!(
        crate::animation::FAMILY,
        0x0049_5460,
        crate::animation::transform::scale_of(e, crate::word_as(this))
    ));
    let sum = x87_add(magnitude, x87_m32(e.mem.u32(add)));
    let scale_value = setting_value(e, RADIUS_SCALE_SETTING);
    let radius = x87_store32(x87_mul(x87_load32(e.mem.u32(scale_value)), sum));
    e.with_stack(0x0c, |e, point| {
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, point, radius, 0.0f32, 0.0f32)
        );
        let current = light(e, this);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_dd50,
            crate::forms::file_records::update_after_change(
                e,
                crate::word_as(current),
                crate::word_as(point)
            )
        );
    });
    let value = x87_store32(f64::from(typed_call!(
        crate::pathing::FAMILY,
        0x006d_2c40,
        crate::pathing::pathfind_accessors::max_distance(e, crate::word_as(light_form))
    )));
    let current = light(e, this);
    typed_call!(
        crate::forms::FAMILY,
        0x0050_dd20,
        crate::forms::methods::update_after_change(
            e,
            crate::word_as(current),
            crate::word_as(value)
        )
    );
    let node = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 0u32)
    );
    if node != 0 {
        let current = light(e, this);
        typed_call!(
            crate::scene_node::FAMILY,
            0x00b5_c940,
            crate::scene_node::lists::add_light(
                e,
                crate::word_as(node),
                crate::word_as(current),
                1u8
            )
        );
    }
    let x_value = setting_value(e, OFFSET_X_SETTING);
    let scale = f64::from(typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7400,
        crate::cell_refs::refr_ownership::scale(e, crate::word_as(actor))
    ));
    let x = x87_store32(x87_mul(scale, x87_m32(e.mem.u32(x_value))));
    let y = e.with_stack(0x0c, |e, out| {
        let point = e.vcall(actor, 0x1dc, &args![out]).u32();
        let y_value = setting_value(e, OFFSET_Y_SETTING);
        let sum = x87_add(
            x87_load32(e.mem.u32(point.wrapping_add(4))),
            x87_m32(e.mem.u32(y_value)),
        );
        let scale = f64::from(typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7400,
            crate::cell_refs::refr_ownership::scale(e, crate::word_as(actor))
        ));
        x87_store32(x87_mul(scale, sum))
    });
    let height = f64::from(typed_call!(
        crate::ai::FAMILY,
        0x0088_53a0,
        crate::ai::actor_update::height(e, crate::word_as(actor))
    ));
    let z_value = setting_value(e, OFFSET_Z_SETTING);
    let scale = f64::from(typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7400,
        crate::cell_refs::refr_ownership::scale(e, crate::word_as(actor))
    ));
    let z = x87_store32(x87_add(x87_mul(scale, x87_m32(e.mem.u32(z_value))), height));
    let current = light(e, this);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_c1f0,
        crate::forms::run_004baf10::fn_004bc1f0(
            e,
            crate::word_as(current),
            crate::word_as(x),
            crate::word_as(y),
            crate::word_as(z)
        )
    );
    let parent = if actor == e.mem.u32(PLAYER) {
        let player = e.mem.u32(PLAYER);
        typed_call!(
            crate::ai::FAMILY,
            0x0095_0bb0,
            crate::ai::actor_update::player_3d(e, crate::word_as(player), 0u8)
        )
    } else {
        e.vcall(actor, 0x1d0, &[]).u32()
    };
    e.with_stack(4, |e, holder| {
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(holder),
                crate::word_as(parent)
            )
        );
        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        if !jip_skips_attach(e, node) {
            let current = light(e, this);
            e.vcall(node, 0xdc, &args![current, 1u32]);
        }
        let current = light(e, this);
        typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_2770,
            crate::refr_3d::queries::fn_00572770(e, crate::word_as(actor), crate::word_as(current))
        );
        let count = e.mem.u32(LIGHT_COUNT).wrapping_add(1);
        e.mem.set_u32(LIGHT_COUNT, count);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(holder))
        );
    });
}

// Typed from 0080ed20
pub fn fn_0080ed20(e: &mut Engine, this: Ptr, divisor: f32) -> Ptr {
    for offset in [0u32, 4, 8] {
        let address = this.addr().wrapping_add(offset);
        let value = x87_div(x87_load32(e.mem.u32(address)), x87_m32(divisor.to_bits()));
        e.mem.set_u32(address, x87_store32(value));
    }
    this
}

// Typed from 0080ed60
pub fn light_effect_detach_light(e: &mut Engine, this: Ptr) {
    let actor = target_actor(e, this);
    if light(e, this) == 0 {
        return;
    }
    let node = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 0u32)
    );
    if node != 0 {
        let current = light(e, this);
        typed_call!(
            crate::scene_node::FAMILY,
            0x00b5_eed0,
            crate::scene_node::lists::remove_light(
                e,
                crate::word_as(node),
                crate::word_as(current)
            )
        );
    }
    let current = light(e, this);
    let parent = typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(current))
    );
    if parent != 0 {
        let current = light(e, this);
        e.vcall(parent, 0xe8, &args![current]);
    }
    if actor != 0 {
        typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_2a50,
            crate::refr_3d::queries::tes_object_refr_kill_light(e, crate::word_as(actor), 1u8)
        );
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.addr().wrapping_add(0x48)),
            engine_core::Ptr::new(0)
        )
    );
    let count = e.mem.i32(LIGHT_COUNT).wrapping_sub(1);
    e.mem.set_u32(LIGHT_COUNT, count as u32);
    if count < 0 {
        e.mem.set_u32(LIGHT_COUNT, 0);
    }
}

// Typed from 0080ee50
pub fn light_effect_attach_best_light_effect(e: &mut Engine, target: u32) {
    if target == 0 {
        return;
    }
    let mut best = 0u32;
    let mut node = e.vcall(target, 8, &[]).u32();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let effect = e.mem.u32(item);
        if effect != 0 {
            let setting = typed_call!(
                crate::interface::FAMILY,
                0x007d_f1d0,
                crate::interface::stats_menu::fn_007df1d0(e, crate::word_as(effect))
            );
            if typed_call!(
                crate::magic::FAMILY,
                0x0081_0fd0,
                crate::magic::magic_ball_projectile::fn_00810fd0(e, crate::word_as(setting))
            ) == 0xd
                && !(typed_call!(
                    crate::interface::FAMILY,
                    0x0070_5cf0,
                    crate::interface::interface_cpp_p2::fn_00705cf0(e, crate::word_as(effect))
                ) != 0)
            {
                let candidate = cast_to(e, effect, TYPE_ACTIVE_EFFECT, TYPE_LIGHT_EFFECT);
                let replaces = if best == 0 {
                    true
                } else {
                    let best_magnitude = f64::from(typed_call!(
                        crate::animation::FAMILY,
                        0x0049_5460,
                        crate::animation::transform::scale_of(e, crate::word_as(best))
                    ));
                    let candidate_magnitude = f64::from(typed_call!(
                        crate::animation::FAMILY,
                        0x0049_5460,
                        crate::animation::transform::scale_of(e, crate::word_as(candidate))
                    ));
                    // FCOMP / TEST AH,0x41 / JNZ: replaced only when greater.
                    candidate_magnitude > best_magnitude
                };
                if replaces {
                    if best != 0 {
                        typed_call!(
                            FAMILY,
                            0x0080_ed60,
                            light_effect_detach_light(e, Ptr::new(best))
                        );
                    }
                    best = candidate;
                } else {
                    typed_call!(
                        FAMILY,
                        0x0080_ed60,
                        light_effect_detach_light(e, Ptr::new(candidate))
                    );
                }
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    if best != 0 {
        typed_call!(
            FAMILY,
            0x0080_e970,
            light_effect_attach_light(e, Ptr::new(best))
        );
    }
}

// Typed from 0080ef50
pub fn fn_0080ef50(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x4cu32)
    )
    .addr();
    if block != 0 {
        typed_call!(
            FAMILY,
            0x0080_e610,
            fn_0080e610(e, Ptr::new(block), caster, spell, effect)
        )
        .addr()
    } else {
        0
    }
}

// Typed from 0080efd0
pub fn light_effect_finish_init_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    typed_call!(
        FAMILY,
        0x0080_5760,
        active_effect::active_effect_finish_init_load_game(e, Ptr::new(this.addr()), buffer)
    );
    e.vcall(this.addr(), 0x50, &[]);
}

// Typed from 0080f000
pub fn light_effect_finish_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    typed_call!(
        FAMILY,
        0x0080_67b0,
        active_effect::active_effect_finish_load_game(e, Ptr::new(this.addr()), buffer)
    );
    e.vcall(this.addr(), 0x50, &[]);
}

// Typed from 0080f030
pub fn light_effect_revert(e: &mut Engine, this: Ptr, actor: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(actor))
    );
    typed_call!(FAMILY, 0x0080_ed60, light_effect_detach_light(e, this));
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_e610, fn_0080e610(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0080_e6a0, light_effect_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0080_e6d0, fn_0080e6d0(Ptr)),
        entry!(0x0080_e730, light_effect_copy(Ptr) -> u32),
        entry!(0x0080_e7e0, light_effect_copy_data(Ptr, u32)),
        entry!(0x0080_e830, light_effect_start(Ptr)),
        entry!(0x0080_e8a0, light_effect_update(Ptr, f32)),
        entry!(0x0080_e900, light_effect_finish(Ptr)),
        entry!(0x0080_e970, light_effect_attach_light(Ptr)),
        entry!(0x0080_ed20, fn_0080ed20(Ptr, f32) -> Ptr),
        entry!(0x0080_ed60, light_effect_detach_light(Ptr)),
        entry!(0x0080_ee50, light_effect_attach_best_light_effect(u32)),
        entry!(0x0080_ef50, fn_0080ef50(u32, u32, u32) -> u32),
        entry!(0x0080_efd0, light_effect_finish_init_load_game(Ptr, u32)),
        entry!(0x0080_f000, light_effect_finish_load_game(Ptr, u32)),
        entry!(0x0080_f030, light_effect_revert(Ptr, u32)),
    ]
}
