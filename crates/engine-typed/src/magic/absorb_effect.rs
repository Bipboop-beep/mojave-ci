//! `AbsorbEffect` (the Xbox PDB unit `fallout shared/magic/absorbeffect`, translated in
//! `absorbeffect.rs`), native: the effect that drains a target's attribute and gives it to its
//! caster, with its bolt drawn between the two actors' spines: the constructor and destructor,
//! copy, start, per-frame update and finish, the 3D bolt's start and update, and the small
//! setters the bolt's fields take.
//!
//! **Native.** Calls into this family go through `typed_call!`; the effect's pointer members and
//! the base classes' methods stay by address.
//!
//! **Floats.** Every x87 step is computed at the running thread's precision (engine-core's x87
//! helpers), each stored as a float where the exe stores one.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The `AbsorbEffect` vtable (`010792ac`, its first slot the scalar deleting destructor).
const ABSORB_EFFECT_VTABLE: u32 = 0x0107_92ac;

/// The `double` 0.0 (`01012060`) the magnitude (+0x20) is compared with.
const DOUBLE_ZERO: u32 = 0x0101_2060;
/// `TESObjectREFR::GetDistanceFromReference` (`005723b0`, `RET 0xC`) and the setting value
/// address `00403e20`.
const DISTANCE_FROM_REFERENCE: u32 = 0x0057_23b0;
/// The settings `Update` and `Update3D` read (`011d1aa8` the reach, `011d1c10` the bolt
/// length) and `Start3D` gives the bolt.
const SETTING_REACH: u32 = 0x011d_1aa8;
const SETTING_BOLT_LENGTH: u32 = 0x011d_1c10;
/// `Update3D`'s callees: the menu-mode byte `011db9f4`, the default point `011f426c`,
/// `0045bb80` (a node's world position), `00440460` (`RET 4`), `00439ef0` (`RET 8`),
/// `006815c0` (answers `this`) and `00457990` (a point's length, `ST0`), `atan2` (`004b5550`,
/// `cdecl`, two floats), `NiMatrix3::FromEulerAnglesZYX` (`00a59780`, `RET 0xC`) and
/// `0043fa80` (`RET 4`).
const MENU_MODE_BYTE: u32 = 0x011d_b9f4;
const DEFAULT_POINT: u32 = 0x011f_426c;
const BOLT_SET_821620: u32 = 0x0082_1620;
const BOLT_SET_507780: u32 = 0x0050_7780;
const BOLT_SET_5077A0: u32 = 0x0050_77a0;
const BOLT_SET_5F9B10: u32 = 0x005f_9b10;
const MAKE_COLOR: u32 = 0x0041_4430;
/// "Bip01 Spine1" (`01020584`).
const TEXT_SPINE: u32 = 0x0102_0584;

// Typed from 00802d90
/// `ValueModifierEffect::GetSaveSize` (engine map vtable name): forwards `this` and the `Actor`
/// pointer to the base body `00804f80` (`ActiveEffect::GetSaveSize`), whose 16-bit size is the
/// answer.
pub fn value_modifier_effect_get_save_size(e: &mut Engine, this: Ptr, actor: Ptr) -> u16 {
    typed_call!(
        crate::magic::FAMILY,
        0x0080_4f80,
        crate::magic::active_effect::active_effect_get_save_size(
            e,
            crate::word_as(this),
            crate::word_as(actor)
        )
    )
}

// Typed from 00802db0
/// `ValueModifierEffect::SaveGame` (engine map vtable name): forwards `this` and one pointer to
/// the base body `008050d0` (`ActiveEffect::SaveGame`). Returns nothing.
pub fn value_modifier_effect_save_game(e: &mut Engine, this: Ptr, argument: Ptr) {
    typed_call!(
        crate::magic::FAMILY,
        0x0080_50d0,
        crate::magic::active_effect::active_effect_save_game(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
}

// Typed from 00802dd0
/// `ValueModifierEffect::LoadGame` (engine map vtable name): forwards `this` and one pointer to
/// the base body `00805330` (`ActiveEffect::LoadGame`). Returns nothing.
pub fn value_modifier_effect_load_game(e: &mut Engine, this: Ptr, argument: Ptr) {
    typed_call!(
        crate::magic::FAMILY,
        0x0080_5330,
        crate::magic::active_effect::active_effect_load_game(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
}

/// The node member (`this + offset`) read through `00559450`.
fn member(e: &mut Engine, this: Ptr, offset: u32) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr().wrapping_add(offset))
    )
}

/// Whether the effect's setting is detrimental (`00403e60` with 2 on `00825c00` of the item at
/// +0xC).
fn is_detrimental(e: &mut Engine, this: Ptr) -> bool {
    let item = e.mem.u32(this.addr().wrapping_add(0xc));
    let setting = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(item))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_3e60,
        crate::dispatch::forward::effectitem_forward(e, crate::word_as(setting), 2u32)
    )
}

/// The caster as an actor (0 without a caster).
fn caster_actor(e: &mut Engine, this: Ptr) -> u32 {
    if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this)) == 0 {
        return 0;
    }
    let caster = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this));
    typed_call!(
        crate::magic::FAMILY,
        0x0081_5410,
        crate::magic::magic_caster::magic_caster_get_caster_as_actor(e, crate::word_as(caster))
    )
    .addr()
}

/// Stops the bolt (`BoltShader::Stop` with the node and the shader): the common tail of the
/// destructor and `Finish`.
fn stop_bolt(e: &mut Engine, this: Ptr) {
    let shader = member(e, this, 0x58);
    let node = member(e, this, 0x4c);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bc_1470,
        crate::shader::bolt::stop(e, crate::word_as(node), crate::word_as(shader))
    );
}

/// Gives the node back to its owner (`009611e0`, slot 0xE8) and clears it.
fn release_node(e: &mut Engine, this: Ptr) {
    if member(e, this, 0x4c) == 0 {
        return;
    }
    let node = member(e, this, 0x4c);
    let owner = typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(node))
    );
    if owner != 0 {
        let node = member(e, this, 0x4c);
        e.vcall(owner, 0xe8, &args![node]);
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.addr().wrapping_add(0x4c)),
            engine_core::Ptr::new(0)
        )
    );
}

// Typed from 00802cb0
pub fn fn_00802cb0(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32) -> Ptr {
    let base = this.addr();
    typed_call!(
        crate::magic::FAMILY,
        0x0082_ba60,
        crate::magic::value_modifier_effect::value_modifier_effect_construct(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(third)
        )
    );
    e.mem.set_u32(base, ABSORB_EFFECT_VTABLE);
    for offset in [0x4cu32, 0x50, 0x54, 0x58] {
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(base.wrapping_add(offset)),
                engine_core::Ptr::new(0)
            )
        );
    }
    for offset in [0x58u32, 0x4c, 0x54, 0x50] {
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(base.wrapping_add(offset)),
                engine_core::Ptr::new(0)
            )
        );
    }
    this
}

// Typed from 00802df0
pub fn absorb_effect_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0080_2e20, absorb_effect_destructor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00802e20
pub fn absorb_effect_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, ABSORB_EFFECT_VTABLE);
    stop_bolt(e, this);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base.wrapping_add(0x58)),
            engine_core::Ptr::new(0)
        )
    );
    release_node(e, this);
    for offset in [0x58u32, 0x54, 0x50, 0x4c] {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(base.wrapping_add(offset)))
        );
    }
    typed_call!(
        crate::magic::FAMILY,
        0x0080_d930,
        crate::magic::effect_classes::active_effect_destruct_forward(e, crate::word_as(this))
    );
}

// Typed from 00802f40
pub fn absorb_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x5cu32)
    )
    .addr();
    let copy = if block != 0 {
        let first = e.mem.u32(base.wrapping_add(0x28));
        let second = e.mem.u32(base.wrapping_add(8));
        let third = e.mem.u32(base.wrapping_add(0xc));
        typed_call!(
            FAMILY,
            0x0080_2cb0,
            fn_00802cb0(e, Ptr::new(block), first, second, third)
        )
        .addr()
    } else {
        0
    };
    e.vcall(base, 0x44, &args![copy]);
    copy
}

// Typed from 00802ff0
pub fn fn_00802ff0(e: &mut Engine, first: u32, second: u32, third: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x5cu32)
    )
    .addr();
    if block == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x0080_2cb0,
        fn_00802cb0(e, Ptr::new(block), first, second, third)
    )
    .addr()
}

/// Whether the magnitude (+0x20) equals the `double` 0.0 (`FCOMP`; unordered is unequal).
fn magnitude_is_zero(e: &mut Engine, this: Ptr) -> bool {
    let magnitude = x87_load32(e.mem.u32(this.addr().wrapping_add(0x20)));
    magnitude == e.global::<f64>(DOUBLE_ZERO)
}

// Typed from 00803070
pub fn absorb_effect_start(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082c000, crate::magic::effect_updates::value_modifier_effect_start(e, crate::word_as(this)); registers this);
    if is_detrimental(e, this) || magnitude_is_zero(e, this) {
        let caster = caster_actor(e, this);
        let magnitude = f64::from(typed_call!(
            crate::animation::FAMILY,
            0x0049_5460,
            crate::animation::transform::scale_of(e, crate::word_as(this))
        ));
        let value = x87_store32(-magnitude);
        e.vcall(this.addr(), 0x64, &args![caster, value, 0xffff_ffffu32]);
    }
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0082_be10,
        crate::magic::effect_processing::value_modifier_effect_show_attribute_reduction_message(
            e,
            crate::word_as(this)
        )
    );
    typed_call!(FAMILY, 0x0080_34c0, absorb_effect_start3_d(e, this));
}

// Typed from 00803120
pub fn absorb_effect_update(e: &mut Engine, this: Ptr, elapsed: f32) {
    let base = this.addr();
    let elapsed_bits = elapsed.to_bits();
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082c660, crate::magic::effect_updates::value_modifier_effect_update(e, crate::word_as(this), crate::word_as(x87_quiet_bits(elapsed_bits))); registers this, x87_quiet_bits(elapsed_bits));
    let caster = caster_actor(e, this);
    let target = if crate::forms::unplaced_a_005::read_word_24(e, this) != 0 {
        let target = crate::forms::unplaced_a_005::read_word_24(e, this);
        typed_call!(
            crate::magic::FAMILY,
            0x0082_2b40,
            crate::magic::magic_target::target_as_actor(e, crate::word_as(target))
        )
    } else {
        0
    };
    let magnitude = x87_load32(e.mem.u32(base.wrapping_add(0x20)));
    if !is_detrimental(e, this) && magnitude > e.global::<f64>(DOUBLE_ZERO) {
        e.vcall(base, 0x60, &[]);
        if target != 0 {
            let value_kind = e.vcall(base, 0x60, &[]).u32();
            let value = e
                .vcall(target.wrapping_add(0xa4), 8, &args![value_kind])
                .i32();
            if f64::from(value) <= e.global::<f64>(DOUBLE_ZERO) {
                typed_call!(
                    crate::magic::FAMILY,
                    0x0080_4210,
                    crate::magic::active_effect::active_effect_dispel(
                        e,
                        crate::word_as(this),
                        false
                    )
                );
            }
        }
        if !(typed_call!(
            crate::interface::FAMILY,
            0x0070_5cf0,
            crate::interface::interface_cpp_p2::fn_00705cf0(e, crate::word_as(this))
        ) != 0)
        {
            let magnitude = f64::from(typed_call!(
                crate::animation::FAMILY,
                0x0049_5460,
                crate::animation::transform::scale_of(e, crate::word_as(this))
            ));
            let drained = x87_mul(-magnitude, x87_m32(elapsed_bits));
            let drained = x87_quiet_bits(x87_store32(drained));
            e.vcall(base, 0x64, &args![caster, drained, 0xffff_ffffu32]);
        }
    }
    let alive = |e: &mut Engine, actor: u32| {
        actor != 0
            && e.vcall(actor, 0x1d0, &[]).u32() != 0
            && !e.vcall(actor, 0x22c, &args![0u32]).bool()
    };
    if !(typed_call!(
        crate::interface::FAMILY,
        0x0070_5cf0,
        crate::interface::interface_cpp_p2::fn_00705cf0(e, crate::word_as(this))
    ) != 0)
        && alive(e, target)
        && alive(e, caster)
    {
        let distance = e
            .call(DISTANCE_FROM_REFERENCE, &args![caster, target, 0u32, 0u32])
            .f64();
        let distance = x87_store32(distance);
        let reach_at = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(SETTING_REACH))
        );
        let reach_setting = x87_quiet_bits(e.mem.u32(reach_at));
        let reach = f64::from(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_63e0,
            crate::forms::entry_conditions::combat_formulas_calc_weapon_reach(
                e,
                crate::word_as(reach_setting)
            )
        ));
        if x87_load32(distance) > reach {
            typed_call!(
                crate::magic::FAMILY,
                0x0080_4210,
                crate::magic::active_effect::active_effect_dispel(e, crate::word_as(this), false)
            );
        } else if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, caster)) != 0 {
            let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, caster));
            let found = e.vcall(acquire, 0x504, &args![target, 0u32]).u32();
            if found != 0 && e.mem.u8(found.wrapping_add(0x1e)) == 0 {
                typed_call!(
                    crate::magic::FAMILY,
                    0x0080_4210,
                    crate::magic::active_effect::active_effect_dispel(
                        e,
                        crate::word_as(this),
                        false
                    )
                );
            }
        }
    } else {
        typed_call!(
            crate::magic::FAMILY,
            0x0080_4210,
            crate::magic::active_effect::active_effect_dispel(e, crate::word_as(this), false)
        );
    }
    if !(typed_call!(
        crate::interface::FAMILY,
        0x0070_5cf0,
        crate::interface::interface_cpp_p2::fn_00705cf0(e, crate::word_as(this))
    ) != 0)
    {
        typed_call!(
            FAMILY,
            0x0080_3b70,
            absorb_effect_update3_d(e, this, f32::from_bits(x87_quiet_bits(elapsed_bits)))
        );
    }
}

// Typed from 008033b0
pub fn absorb_effect_finish(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082c810, crate::magic::effect_updates::value_modifier_effect_finish(e, crate::word_as(this)); registers this);
    if is_detrimental(e, this) {
        let caster = caster_actor(e, this);
        let magnitude = f64::from(typed_call!(
            crate::animation::FAMILY,
            0x0049_5460,
            crate::animation::transform::scale_of(e, crate::word_as(this))
        ));
        let adjusted = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0082_ce70,
            crate::magic::effect_updates::value_modifier_effect_check_adjust_no_negative_magnitude(
                e,
                crate::word_as(this),
                crate::word_as(x87_store32(magnitude))
            )
        ))
        .f64();
        let adjusted = x87_quiet_bits(x87_store32(adjusted));
        e.vcall(this.addr(), 0x64, &args![caster, adjusted, 0xffff_ffffu32]);
    }
    stop_bolt(e, this);
    release_node(e, this);
}

/// `Start3D`'s spine step for one actor: its 3D root's (`00496940`, `00537bd0`) node named
/// "Bip01 Spine1" (slot 0x8C with a fixed string, destroyed after) into the member at
/// `offset`; when `00822510` refuses it, the other actor's slot 0x1D0 instead.
fn take_spine(e: &mut Engine, this: Ptr, actor: u32, other: u32, offset: u32, string: u32) {
    let root = e.vcall(actor, 0x1e4, &[]).u32();
    if root == 0 {
        return;
    }
    let data = typed_call!(
        crate::animation::FAMILY,
        0x0049_6940,
        crate::animation::helpers::manager_of(e, crate::word_as(root))
    );
    let node = typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_7bd0,
        crate::cell_refs::tesland::fn_00537bd0(e, crate::word_as(data))
    );
    let name = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_8170,
        crate::cell_refs::methods::fixed_string_construct(
            e,
            crate::word_as(string),
            crate::word_as(TEXT_SPINE)
        )
    )
    .addr();
    let spine = e.vcall(node, 0x8c, &args![name]).u32();
    let target = this.addr().wrapping_add(offset);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(target), crate::word_as(spine))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_81b0,
        crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(string))
    );
    if engine_core::abi::RetVal::into_ret(typed_call!(
        crate::scene::FAMILY,
        0x0082_2510,
        crate::scene::frame::word_equals(e, crate::word_as(target), 0u32)
    ))
    .bool()
    {
        let fallback = e.vcall(other, 0x1d0, &[]).u32();
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(target),
                crate::word_as(fallback)
            )
        );
    }
}

/// The float value of a setting (`00403e20`; `FLD`/`FSTP` keep its bits, quieted).
fn setting_bits(e: &mut Engine, setting: u32) -> u32 {
    let at = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    x87_quiet_bits(e.mem.u32(at))
}

/// A colour made from three float settings and 1.0 (`00414430` into `local`), its four words.
fn color_from(e: &mut Engine, local: u32, settings: [u32; 3]) -> [u32; 4] {
    let alpha = x87_store32(1.0);
    let third = setting_bits(e, settings[0]);
    let second = setting_bits(e, settings[1]);
    let first = setting_bits(e, settings[2]);
    let color = e
        .call(MAKE_COLOR, &args![local, first, second, third, alpha])
        .u32();
    [0, 4, 8, 12].map(|i| e.mem.u32(color.wrapping_add(i)))
}

// Typed from 008034c0
pub fn absorb_effect_start3_d(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xacu32)
    );
    let node = if block != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_ecb0,
            crate::scene::node::node_new(e, crate::word_as(block), 0u32)
        )
        .addr()
    } else {
        0
    };
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base.wrapping_add(0x4c)),
            crate::word_as(node)
        )
    );
    let name = typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_8a80,
        crate::cell_refs::fields::modelloader_read_addon_node_name(e)
    );
    let node = member(e, this, 0x4c);
    let mut flags = typed_call!(
        crate::scene::FAMILY,
        0x00a5_bdd0,
        crate::scene::extra::get_extra_data(e, crate::word_as(node), crate::word_as(name))
    )
    .addr();
    if flags == 0 {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x10u32)
        );
        flags = if block != 0 {
            engine_core::typed_call!(
                crate::nimain::FAMILY,
                0x00c4_2f70,
                crate::nimain::flags::construct(e, engine_core::Ptr::new(block))
            )
            .addr()
        } else {
            0
        };
        let name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_8a80,
            crate::cell_refs::fields::modelloader_read_addon_node_name(e)
        );
        let node = member(e, this, 0x4c);
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_bc40, crate::nimain::object_net::add_extra_data(e, crate::word_as(node), crate::word_as(name), crate::word_as(flags)); registers node, name, flags);
    }
    typed_call!(crate::forms::FAMILY, 0x0051_9230, crate::forms::operations::clear_2(e, crate::word_as(flags), 1u32, 1u8); words flags, 1u32, 1u32);
    let target = if crate::forms::unplaced_a_005::read_word_24(e, this) != 0 {
        let target = crate::forms::unplaced_a_005::read_word_24(e, this);
        e.vcall(target, 4, &[]).u32()
    } else {
        0
    };
    let caster = if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this)) != 0 {
        let caster = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this));
        e.vcall(caster, 0x2c, &[]).u32()
    } else {
        0
    };
    if target == 0 || caster == 0 {
        return;
    }
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(target))
    );
    let cell_node = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_97a0,
        crate::cell_refs::components::tesobjectcell_query_argument(e, crate::word_as(cell))
    )
    .addr();
    let node = member(e, this, 0x4c);
    e.vcall(cell_node, 0xdc, &args![node, 1u32]);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base.wrapping_add(0x58)),
            engine_core::Ptr::new(0)
        )
    );
    let node = member(e, this, 0x4c);
    let shader = engine_core::typed_call!(crate::shader::FAMILY, 0x00bc_18d0, crate::shader::bolt::start(e,crate::word_as(node)); words node; unused 1u32);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base.wrapping_add(0x58)),
            crate::word_as(shader)
        )
    );
    e.with_stack(8, |e, strings| {
        take_spine(e, this, caster, target, 0x50, strings.addr());
        take_spine(e, this, target, caster, 0x54, strings.addr() + 4);
    });
    if member(e, this, 0x58) == 0 {
        return;
    }
    // Each setting's float is read before the bolt; the setters at 00803b30, 00803b50 and
    // 00803a90 are this unit's own.
    let steps = [
        (0x011d_1710u32, BOLT_SET_821620),
        (0x011d_1c88, BOLT_SET_507780),
        (0x011d_1af0, 0x0080_3b30),
        (0x011d_1d3c, BOLT_SET_5077A0),
        (0x011d_1ac0, 0x0080_3b50),
        (0x011d_1ab4, BOLT_SET_5F9B10),
        (0x011d_1680, 0x0080_3a90),
    ];
    for (setting, setter) in steps {
        let value = setting_bits(e, setting);
        let bolt = member(e, this, 0x58);
        set_shader_value(e, setter, bolt, value);
    }
    let at = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, engine_core::Ptr::new(0x011d_1c64))
    );
    let word = e.mem.u32(at);
    let bolt = member(e, this, 0x58);
    typed_call!(FAMILY, 0x0080_3a70, fn_00803a70(e, Ptr::new(bolt), word));
    e.with_stack(0x20, |e, colors| {
        let [a, b, c, d] = color_from(
            e,
            colors.addr() + 0x10,
            [0x011d_18b4, 0x011d_1570, 0x011d_1c94],
        );
        let bolt = member(e, this, 0x58);
        typed_call!(
            FAMILY,
            0x0080_3ab0,
            fn_00803ab0(e, Ptr::new(bolt), a, b, c, d)
        );
        let [a, b, c, d] = color_from(e, colors.addr(), [0x011d_1818, 0x011d_1830, 0x011d_16a4]);
        let bolt = member(e, this, 0x58);
        typed_call!(
            FAMILY,
            0x0080_3ae0,
            fn_00803ae0(e, Ptr::new(bolt), a, b, c, d)
        );
    });
    let bolt = member(e, this, 0x58);
    typed_call!(FAMILY, 0x0080_3b10, fn_00803b10(e, Ptr::new(bolt), 0));
    let bolt = member(e, this, 0x58);
    typed_call!(FAMILY, 0x0080_3a50, fn_00803a50(e, Ptr::new(bolt), 1));
    let bolt = member(e, this, 0x58);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bc_2360,
        crate::shader::bolt_property::reset(e, crate::word_as(bolt))
    );
}

// Typed from 00803a50
/// Unnamed in the map (`RET 4`: a byte): stores it at +0x177.
pub fn fn_00803a50(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x177), value);
}

// Typed from 00803a70
/// Unnamed in the map (`RET 4`: a word): stores it at +0x128.
pub fn fn_00803a70(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr().wrapping_add(0x128), value);
}

// Typed from 00803a90
/// Unnamed (`RET 4`): stores `value` in the `float` at `this + 0x13c` (`FLD`/`FSTP`: a
/// signalling NaN arrives quiet).
pub fn fn_00803a90(e: &mut Engine, this: Ptr, value: f32) {
    e.mem
        .set_u32(this.addr() + 0x13c, x87_quiet_bits(value.to_bits()));
}

// Typed from 00803ab0
pub fn fn_00803ab0(e: &mut Engine, this: Ptr, a: u32, b: u32, c: u32, d: u32) {
    let at = this.addr().wrapping_add(0x154);
    for (i, word) in [a, b, c, d].iter().enumerate() {
        e.mem
            .set_u32(at.wrapping_add(4 * crate::crt::small(i)), *word);
    }
}

// Typed from 00803ae0
pub fn fn_00803ae0(e: &mut Engine, this: Ptr, a: u32, b: u32, c: u32, d: u32) {
    let at = this.addr().wrapping_add(0x164);
    for (i, word) in [a, b, c, d].iter().enumerate() {
        e.mem
            .set_u32(at.wrapping_add(4 * crate::crt::small(i)), *word);
    }
}

// Typed from 00803b10
/// Unnamed in the map (`RET 4`: a byte): stores it at +0x175.
pub fn fn_00803b10(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x175), value);
}

// Typed from 00803b30
pub fn fn_00803b30(e: &mut Engine, this: Ptr, value: f32) {
    e.mem
        .set_u32(this.addr() + 0x144, x87_quiet_bits(value.to_bits()));
}

// Typed from 00803b50
/// Unnamed in the map (`RET 4`: a float): stores it at +0x150 (`FLD`/`FSTP`).
pub fn fn_00803b50(e: &mut Engine, this: Ptr, value: f32) {
    e.mem
        .set_u32(this.addr() + 0x150, x87_quiet_bits(value.to_bits()));
}

// Typed from 00803b70
pub fn absorb_effect_update3_d(e: &mut Engine, this: Ptr, elapsed: f32) {
    for offset in [0x50u32, 0x54, 0x4c, 0x58] {
        if member(e, this, offset) == 0 {
            return;
        }
    }
    if e.global::<u8>(MENU_MODE_BYTE) != 0 {
        return;
    }
    // Locals: +0 the point (3 words), +0xC the difference (3 words), +0x18 the matrix (0x24).
    e.with_stack(0x3c, |e, frame| {
        let point = frame.addr();
        let difference = point + 0xc;
        let matrix = point + 0x18;
        for i in 0..3 {
            let word = e.global::<u32>(DEFAULT_POINT + 4 * i);
            e.mem.set_u32(point + 4 * i, word);
        }
        let caster_spine = member(e, this, 0x50);
        let position = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(caster_spine))
        );
        for i in 0..3 {
            let word = e.mem.u32(position + 4 * i);
            e.mem.set_u32(point + 4 * i, word);
        }
        let node = member(e, this, 0x4c);
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(e, crate::word_as(node), crate::word_as(point))
        );
        let target_spine = member(e, this, 0x54);
        let target_position = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(target_spine))
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(target_position),
                crate::word_as(difference),
                crate::word_as(point)
            )
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
        let height = x87_quiet_bits(e.mem.u32(difference + 8));
        e.mem.set_u32(difference + 8, x87_store32(0.0));
        let flat = f64::from(typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(difference))
        ));
        let flat = x87_quiet_bits(x87_store32(flat));
        let pitch = f64::from(typed_call!(
            crate::crt::FAMILY,
            0x004b_5550,
            crate::crt::misc4::atan2_float(e, crate::word_as(height), crate::word_as(flat))
        ));
        let pitch = x87_store32(-pitch);
        let x = x87_quiet_bits(e.mem.u32(difference));
        let y = x87_quiet_bits(e.mem.u32(difference + 4));
        let heading = f64::from(typed_call!(
            crate::crt::FAMILY,
            0x004b_5550,
            crate::crt::misc4::atan2_float(e, crate::word_as(x), crate::word_as(y))
        ));
        let heading = x87_store32(heading);
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_9780, crate::nimain::matrix3::from_euler_angles_zyx(e, crate::word_as(matrix), crate::word_as(heading), crate::word_as(x87_store32(0.0)), crate::word_as(pitch)); registers matrix, heading, x87_store32(0.0), pitch);
        let node = member(e, this, 0x4c);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fa80,
            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                crate::word_as(node),
                crate::word_as(matrix)
            )
        );
        let setting = setting_bits(e, SETTING_BOLT_LENGTH);
        let length = f64::from(typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(difference))
        ));
        let length = x87_quiet_bits(x87_store32(length));
        let time = x87_quiet_bits(elapsed.to_bits());
        let bolt = member(e, this, 0x58);
        engine_core::typed_call!(crate::shader::FAMILY, 0x00bc_2740, crate::shader::bolt_property::update(e, crate::word_as(bolt), crate::word_as(time), crate::word_as(length), crate::word_as(setting), 0));
    });
}

// Typed from 00803d00
pub fn absorb_effect_finish_init_load_game(e: &mut Engine, this: Ptr, argument: u32) {
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082cd10, crate::magic::effect_updates::value_modifier_effect_finish_init_load_game(e, crate::word_as(this), crate::word_as(argument)); registers this, argument);
    typed_call!(FAMILY, 0x0080_34c0, absorb_effect_start3_d(e, this));
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_2cb0, fn_00802cb0(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0080_2d90, value_modifier_effect_get_save_size(Ptr, Ptr) -> u16),
        entry!(0x0080_2db0, value_modifier_effect_save_game(Ptr, Ptr)),
        entry!(0x0080_2dd0, value_modifier_effect_load_game(Ptr, Ptr)),
        entry!(0x0080_2df0, absorb_effect_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0080_2e20, absorb_effect_destructor(Ptr)),
        entry!(0x0080_2f40, absorb_effect_copy(Ptr) -> u32),
        entry!(0x0080_2ff0, fn_00802ff0(u32, u32, u32) -> u32),
        entry!(0x0080_3070, absorb_effect_start(Ptr)),
        entry!(0x0080_3120, absorb_effect_update(Ptr, f32)),
        entry!(0x0080_33b0, absorb_effect_finish(Ptr)),
        entry!(0x0080_34c0, absorb_effect_start3_d(Ptr)),
        entry!(0x0080_3a50, fn_00803a50(Ptr, u8)),
        entry!(0x0080_3a70, fn_00803a70(Ptr, u32)),
        entry!(0x0080_3a90, fn_00803a90(Ptr, f32)),
        entry!(0x0080_3ab0, fn_00803ab0(Ptr, u32, u32, u32, u32)),
        entry!(0x0080_3ae0, fn_00803ae0(Ptr, u32, u32, u32, u32)),
        entry!(0x0080_3b10, fn_00803b10(Ptr, u8)),
        entry!(0x0080_3b30, fn_00803b30(Ptr, f32)),
        entry!(0x0080_3b50, fn_00803b50(Ptr, f32)),
        entry!(0x0080_3b70, absorb_effect_update3_d(Ptr, f32)),
        entry!(0x0080_3d00, absorb_effect_finish_init_load_game(Ptr, u32)),
    ]
}

pub(super) fn set_shader_value(e: &mut Engine, setter: u32, bolt: u32, value: u32) {
    match setter {
        BOLT_SET_507780 => typed_call!(
            crate::forms::FAMILY,
            0x0050_7780,
            crate::forms::unplaced_a_005::weapons::set_float_134(
                e,
                Ptr::new(bolt),
                f32::from_bits(value)
            )
        ),
        BOLT_SET_5077A0 => typed_call!(
            crate::forms::FAMILY,
            0x0050_77a0,
            crate::forms::unplaced_a_005::weapons::set_float_148(e, Ptr::new(bolt), value)
        ),
        0x0080_3b30 => typed_call!(
            FAMILY,
            0x0080_3b30,
            fn_00803b30(e, Ptr::new(bolt), f32::from_bits(value))
        ),
        0x0080_3b50 => typed_call!(
            FAMILY,
            0x0080_3b50,
            fn_00803b50(e, Ptr::new(bolt), f32::from_bits(value))
        ),
        0x0080_3a90 => typed_call!(
            FAMILY,
            0x0080_3a90,
            fn_00803a90(e, Ptr::new(bolt), f32::from_bits(value))
        ),
        0x005f_9b10 => typed_call!(
            crate::forms::FAMILY,
            0x005f_9b10,
            crate::forms::unplaced_a_006::creature_set_float_138(
                e,
                Ptr::new(bolt),
                f32::from_bits(value)
            )
        ),
        _ => {
            e.call(setter, &args![bolt, value]);
        }
    }
}
