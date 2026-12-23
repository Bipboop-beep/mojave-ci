//! Weapon form accessors, `TESObjectWEAP::Copy`, `TESObjectWEAP::Compare`, and two float field
//! setters (`00507780` to `00522c30`).
//!
//! **Floats.** The two float setters (`00507780`, `005077a0`) pass their value through the x87
//! stack (`FLD`/`FSTP`), quieting signaling NaNs; no float arithmetic is performed.

use super::super::{bgs_explosion, fields, methods, tesform, FAMILY};
use crate::{ai, crt, dispatch, magic, pathing};
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// RTTI type descriptors for `TESForm` and `TESObjectWEAP`.
const RTTI_TES_FORM: u32 = 0x0118_3028;
const RTTI_TES_OBJECT_WEAP: u32 = 0x0118_3998;

/// Non-native and overridable callees kept as `e.call`.
const WEAP_GET_MOD_MODEL: u32 = 0x004a_b500;
const WEAP_GET_MOD_EFFECT: u32 = 0x004b_d570;
const FORM_SET_TYPE: u32 = 0x004f_15a0;

/// Embedded components copied in two runs by `TESObjectWEAP::Copy` (vtable slot +8).
const COPY_COMPONENTS_FIRST: [u32; 2] = [0x200, 0x1e8];
const COPY_COMPONENTS_SECOND: [u32; 7] = [0x270, 0x290, 0x2b0, 0x2d0, 0x2f0, 0x310, 0x330];

/// Embedded components compared by `TESObjectWEAP::Compare` (vtable slot +0xc).
const COMPARE_COMPONENTS: [u32; 10] = [
    0x1d0, 0x200, 0x270, 0x290, 0x2b0, 0x2d0, 0x2f0, 0x310, 0x330, 0x1e8,
];

/// Inline byte blocks copied/compared in order.
const INLINE_BLOCKS: [(u32, u32); 3] = [(0xf4, 0xcc), (0x1c0, 0x10), (0x370, 0x14)];

// Typed from 00507780
/// Writes a `float` to `this + 0x134` through x87 (`FLD`/`FSTP`), quieting signaling NaNs.
pub fn set_float_134(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(0x134),
        x87_quiet_bits(value.to_bits()),
    );
}

// Typed from 005077a0
/// Writes a 32-bit `float` word to `this + 0x148` via x87 (`FLD`/`FSTP`), quieting signaling NaNs.
pub fn set_float_148(e: &mut Engine, this: Ptr, value: u32) {
    e.mem
        .set_u32(this.addr().wrapping_add(0x148), x87_quiet_bits(value));
}

// Typed from 0051f4d0
/// Reads the 32-bit word at `this + 0x1cc`.
pub fn word_at_1cc(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x1cc))
}

// Typed from 0051f570
/// Stores `value` at `this + 0x218`.
pub fn set_word_218(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr().wrapping_add(0x218), value);
}

// Typed from 0051f5f0
/// Reads the unsigned byte at `this + 0x11d` zero-extended to 32 bits.
pub fn byte_at_11d(e: &mut Engine, this: Ptr) -> u32 {
    u32::from(e.mem.u8(this.addr().wrapping_add(0x11d)))
}

// Typed from 0051f610
/// Reads the unsigned byte at `this + 0x101` zero-extended to 32 bits.
pub fn byte_at_101(e: &mut Engine, this: Ptr) -> u32 {
    u32::from(e.mem.u8(this.addr().wrapping_add(0x101)))
}

// Typed from 00521480
/// Writes `value` to `+0x350`, `+0x354`, or `+0x358` when `selector` is 1, 2, or 4 respectively.
pub fn set_mod_slot_word(e: &mut Engine, this: Ptr, selector: u32, value: u32) {
    let base = this.addr();
    let offset = match selector {
        1 => 0x350,
        2 => 0x354,
        4 => 0x358,
        _ => return,
    };
    e.mem.set_u32(base.wrapping_add(offset), value);
}

// Typed from 005214d0
/// Writes `value` to one of seven weapon-mod fields (`+0x254`..=`+0x26c`) selected by `mask & 7`.
pub fn set_mod_mask_word(e: &mut Engine, this: Ptr, mask: u8, value: u32) {
    let offset = match mask & 0x7 {
        0x1 => 0x254,
        0x2 => 0x258,
        0x4 => 0x25c,
        0x3 => 0x260,
        0x6 => 0x264,
        0x5 => 0x268,
        0x7 => 0x26c,
        _ => return,
    };
    e.mem.set_u32(this.addr().wrapping_add(offset), value);
}

// Typed from 005215a0
/// Returns the word at `+0x240` when `alt` is nonzero, otherwise `+0x21c`.
pub fn word_21c_or_240(e: &mut Engine, this: Ptr, alt: u8) -> u32 {
    let offset = if alt != 0 { 0x240 } else { 0x21c };
    e.mem.u32(this.addr().wrapping_add(offset))
}

// Typed from 005215d0
/// Stores `value` at `this + 0x21c`.
pub fn set_word_21c(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr().wrapping_add(0x21c), value);
}

// Typed from 005215f0
/// Stores `value` at `this + 0x220`.
pub fn set_word_220(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr().wrapping_add(0x220), value);
}

// Typed from 00521610
/// Stores `value` at `this + 0x240`.
pub fn set_word_240(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr().wrapping_add(0x240), value);
}

// Typed from 00522440
/// Returns the word at `+0x244` when `alt` is nonzero, otherwise `+0x220`.
pub fn word_220_or_244(e: &mut Engine, this: Ptr, alt: u8) -> u32 {
    let offset = if alt != 0 { 0x244 } else { 0x220 };
    e.mem.u32(this.addr().wrapping_add(offset))
}

// Typed from 00522470
/// Returns the word at `+0x248` when `alt` is nonzero, otherwise `+0x224`.
pub fn word_224_or_248(e: &mut Engine, this: Ptr, alt: u8) -> u32 {
    let offset = if alt != 0 { 0x248 } else { 0x224 };
    e.mem.u32(this.addr().wrapping_add(offset))
}

// Typed from 005224c0
/// Reads the 32-bit word at `this + 0x22c`.
pub fn word_at_22c(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x22c))
}

// Typed from 005224e0
/// Reads the 32-bit word at `this + 0x230`.
pub fn word_at_230(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x230))
}

// Typed from 00522500
/// Reads the 32-bit word at `this + 0x234`.
pub fn word_at_234(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x234))
}

// Typed from 00522520
/// Reads the 32-bit word at `this + 0x238`.
pub fn word_at_238(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x238))
}

// Typed from 00522540
/// Reads the 32-bit word at `this + 0x23c`.
pub fn word_at_23c(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x23c))
}

// Typed from 00522560
/// Returns `2` when `use_default` is nonzero, otherwise reads `this + 0x364`.
pub fn word_364_or_two(e: &mut Engine, this: Ptr, use_default: u8) -> u32 {
    if use_default != 0 {
        2
    } else {
        e.mem.u32(this.addr().wrapping_add(0x364))
    }
}

// Typed from 00522ba0
/// Queries the impact data set at `this + 0x24c` for `material` (`004fb7a0`), or 0 if unset.
pub fn weapon_impact_for_material(e: &mut Engine, this: Ptr, material: u32) -> u32 {
    let impact_set = e.mem.u32(this.addr().wrapping_add(0x24c));
    if impact_set == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x004f_b7a0,
        bgs_explosion::impact_entry(e, Ptr::new(impact_set), material)
    )
}

// Typed from 00522be0
/// Reads the first word of the holder embedded at `this + 0x368` via `00559450`.
pub fn holder_at_368(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr().wrapping_add(0x368))
    )
}

// Typed from 00522c00
/// Returns the word held at `this + 0x35c` when bit 5 at `+0x100` (`0046e8c0`) is set, else 0.
pub fn holder_at_35c_if_flagged(e: &mut Engine, this: Ptr) -> u32 {
    if !typed_call!(
        FAMILY,
        0x0046_e8c0,
        fields::tesdatahandler_test_bit_5_at_100(e, this)
    ) {
        return 0;
    }
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr().wrapping_add(0x35c))
    )
}

// Typed from 00522c30
/// Returns `-1` unless `0046e8c0(this)` holds, in which case returns `(u8[+0x11f] + 0x19).min(0x1f)`.
pub fn weapon_reload_anim_index(e: &mut Engine, this: Ptr) -> u32 {
    let mut result = u32::MAX;
    if typed_call!(
        FAMILY,
        0x0046_e8c0,
        fields::tesdatahandler_test_bit_5_at_100(e, this)
    ) {
        let sum = u32::from(e.mem.u8(this.addr().wrapping_add(0x11f))) + 0x19;
        result = if sum as i32 >= 0x20 { 0x1f } else { sum };
    }
    result
}

// Typed from 00522020
/// `TESObjectWEAP::Copy` (vtable slot `+0x108`): casts `source` from `TESForm` to `TESObjectWEAP`
/// and copies base components, embedded components, strings, mod tables, inline structs, sound
/// pointers, condition word, and form type in executable order.
pub fn weapon_copy(e: &mut Engine, this: Ptr, source: Ptr) {
    let weapon = typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, source.addr(), 0, RTTI_TES_FORM, RTTI_TES_OBJECT_WEAP, 0)
    );
    if weapon == 0 {
        return;
    }
    let base = this.addr();
    let src_weap = Ptr::new(weapon);
    typed_call!(
        FAMILY,
        0x0048_51b0,
        tesform::copy_all_components(e, base, source.addr())
    );
    e.vcall(
        base.wrapping_add(0x1d0),
        8,
        &args![weapon.wrapping_add(0x1d0)],
    );
    for offset in [0x35cu32, 0x368] {
        let text = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, weapon.wrapping_add(offset))
        );
        typed_call!(
            magic::FAMILY,
            0x0040_37f0,
            magic::effect_processing::bs_string_set(
                e,
                Ptr::new(base.wrapping_add(offset)),
                Ptr::new(text),
                0
            )
        );
    }
    for offset in COPY_COMPONENTS_FIRST {
        e.vcall(
            base.wrapping_add(offset),
            8,
            &args![weapon.wrapping_add(offset)],
        );
    }

    let v = typed_call!(
        ai::FAMILY,
        0x0051_f550,
        ai::fields::middle_high_process_get_head_node(e, src_weap)
    );
    typed_call!(FAMILY, 0x0051_f570, set_word_218(e, this, v.addr()));

    let v = typed_call!(
        ai::FAMILY,
        0x008d_8ac0,
        ai::fields::middle_high_process_get_face_skinned_node(e, src_weap)
    );
    typed_call!(
        ai::FAMILY,
        0x008d_8ae0,
        ai::fields::middle_high_process_set_face_skinned_node(e, this, v)
    );

    let v = typed_call!(
        ai::FAMILY,
        0x008d_8b00,
        ai::fields::middle_high_process_get_head_anims(e, src_weap)
    );
    typed_call!(
        ai::FAMILY,
        0x0052_1710,
        ai::fields::middle_high_process_set_head_anims(e, this, v)
    );

    for index in 1u8..=7 {
        let value = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_b500,
            crate::cell_refs::biped_anim::fn_004ab500(
                e,
                crate::word_as(weapon),
                crate::word_as(u32::from(index))
            )
        );
        typed_call!(
            FAMILY,
            0x0052_14d0,
            set_mod_mask_word(e, this, index, value)
        );
    }
    for index in [1u32, 2, 4] {
        let value = e.call(WEAP_GET_MOD_EFFECT, &args![weapon, index]).u32();
        typed_call!(
            FAMILY,
            0x0052_1480,
            set_mod_slot_word(e, this, index, value)
        );
    }
    for offset in COPY_COMPONENTS_SECOND {
        e.vcall(
            base.wrapping_add(offset),
            8,
            &args![weapon.wrapping_add(offset)],
        );
    }
    for (offset, size) in INLINE_BLOCKS {
        typed_call!(
            crt::FAMILY,
            0x0040_1460,
            crt::mem::memcpy_wrapper(
                e,
                Ptr::new(base.wrapping_add(offset)),
                Ptr::new(weapon.wrapping_add(offset)),
                size
            )
        );
    }

    let v = typed_call!(FAMILY, 0x0052_15a0, word_21c_or_240(e, src_weap, 0));
    typed_call!(FAMILY, 0x0052_15d0, set_word_21c(e, this, v));

    let v = typed_call!(FAMILY, 0x0052_2440, word_220_or_244(e, src_weap, 0));
    typed_call!(FAMILY, 0x0052_15f0, set_word_220(e, this, v));

    let v = typed_call!(FAMILY, 0x0052_2470, word_224_or_248(e, src_weap, 0));
    typed_call!(
        ai::FAMILY,
        0x005c_8a30,
        ai::fields::middle_high_process_set_bs_bound(e, this, Ptr::new(v))
    );

    let v = typed_call!(
        ai::FAMILY,
        0x008b_ffa0,
        ai::actor_steps::word_228(e, src_weap)
    );
    typed_call!(
        ai::FAMILY,
        0x0052_1650,
        ai::fields::highprocess_write_u32_at_228(e, this, v)
    );

    let v = typed_call!(FAMILY, 0x0052_24e0, word_at_230(e, src_weap));
    typed_call!(
        ai::FAMILY,
        0x0052_1690,
        ai::fields::highprocess_write_u32_at_230(e, this, Ptr::new(v))
    );

    let v = typed_call!(FAMILY, 0x0052_24c0, word_at_22c(e, src_weap));
    typed_call!(
        ai::FAMILY,
        0x0052_1670,
        ai::fields::highprocess_write_u32_at_22c(e, this, v)
    );

    let v = typed_call!(FAMILY, 0x0052_2500, word_at_234(e, src_weap));
    typed_call!(
        ai::FAMILY,
        0x0052_16b0,
        ai::fields::highprocess_write_u32_at_234(e, this, v)
    );

    let v = typed_call!(FAMILY, 0x0052_2520, word_at_238(e, src_weap));
    typed_call!(
        ai::FAMILY,
        0x0052_16d0,
        ai::fields::highprocess_write_u32_at_238(e, this, v)
    );

    let v = typed_call!(FAMILY, 0x0052_2540, word_at_23c(e, src_weap));
    typed_call!(
        ai::FAMILY,
        0x0052_16f0,
        ai::fields::highprocess_write_u32_at_23c(e, this, v)
    );

    let v = typed_call!(
        ai::FAMILY,
        0x0052_1630,
        ai::fields::middle_high_process_get_last_hit_data(e, src_weap)
    );
    typed_call!(FAMILY, 0x0052_1610, set_word_240(e, this, v.addr()));

    let v = typed_call!(
        ai::FAMILY,
        0x008d_8a60,
        ai::methods::middle_high_process_get_weapon_condition_stage(e, src_weap)
    );
    typed_call!(
        ai::FAMILY,
        0x008d_8a80,
        ai::lifecycle::middle_high_process_set_weapon_condition_stage(e, this, v)
    );

    let v = typed_call!(
        ai::FAMILY,
        0x0052_24a0,
        ai::fields::middle_high_process_get_face_node(e, src_weap)
    );
    typed_call!(
        ai::FAMILY,
        0x008d_8aa0,
        ai::fields::middle_high_process_set_face_node(e, this, v)
    );

    let cond = typed_call!(FAMILY, 0x0052_2560, word_364_or_two(e, src_weap, 0));
    e.mem.set_u32(base.wrapping_add(0x364), cond);

    let form_type = typed_call!(
        dispatch::FAMILY,
        0x0040_1170,
        dispatch::form_words::byte_at_4(e, src_weap)
    );
    e.call(FORM_SET_TYPE, &args![this, u32::from(form_type)]);
}

// Typed from 00522590
/// `TESObjectWEAP::Compare` (vtable slot `+0x10c`): returns `true` on the first mismatch against
/// `other` after casting from `TESForm` to `TESObjectWEAP`, checking base components, embedded
/// components, mod tables, holders, inline byte blocks, sound pointers, and `+0x364` in exe order.
pub fn weapon_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let weapon = typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, other.addr(), 0, RTTI_TES_FORM, RTTI_TES_OBJECT_WEAP, 0)
    );
    if weapon == 0 {
        return true;
    }
    let base = this.addr();
    let other_weap = Ptr::new(weapon);
    if typed_call!(
        FAMILY,
        0x0048_5270,
        tesform::compare_all_components(e, base, weapon)
    ) != 0
    {
        return true;
    }
    for offset in COMPARE_COMPONENTS {
        if e.vcall(
            base.wrapping_add(offset),
            0xc,
            &args![weapon.wrapping_add(offset)],
        )
        .u8()
            != 0
        {
            return true;
        }
    }

    let a = typed_call!(
        ai::FAMILY,
        0x0051_f550,
        ai::fields::middle_high_process_get_head_node(e, this)
    );
    let b = typed_call!(
        ai::FAMILY,
        0x0051_f550,
        ai::fields::middle_high_process_get_head_node(e, other_weap)
    );
    if a != b {
        return true;
    }

    let a = typed_call!(
        ai::FAMILY,
        0x008d_8ac0,
        ai::fields::middle_high_process_get_face_skinned_node(e, this)
    );
    let b = typed_call!(
        ai::FAMILY,
        0x008d_8ac0,
        ai::fields::middle_high_process_get_face_skinned_node(e, other_weap)
    );
    if a != b {
        return true;
    }

    let a = typed_call!(
        ai::FAMILY,
        0x008d_8b00,
        ai::fields::middle_high_process_get_head_anims(e, this)
    );
    let b = typed_call!(
        ai::FAMILY,
        0x008d_8b00,
        ai::fields::middle_high_process_get_head_anims(e, other_weap)
    );
    if a != b {
        return true;
    }

    for (getter, indices) in [
        (WEAP_GET_MOD_MODEL, &[1u32, 2, 3, 4, 5, 6, 7][..]),
        (WEAP_GET_MOD_EFFECT, &[1, 2, 4][..]),
    ] {
        for &index in indices {
            let mine = crate::call_one_of!(e, getter, (base, index); (crate::cell_refs::FAMILY, 0x004a_b500, crate::cell_refs::biped_anim::fn_004ab500)).u32();
            if mine != crate::call_one_of!(e, getter, (weapon, index); (crate::cell_refs::FAMILY, 0x004a_b500, crate::cell_refs::biped_anim::fn_004ab500)).u32() {
                return true;
            }
        }
    }

    for offset in [0x35cu32, 0x368] {
        if typed_call!(
            FAMILY,
            0x0050_1c90,
            methods::query(
                e,
                Ptr::new(base.wrapping_add(offset)),
                weapon.wrapping_add(offset),
                1
            )
        ) != 0
        {
            return true;
        }
    }

    let other_data = typed_call!(
        pathing::FAMILY,
        0x006e_4fb0,
        pathing::covered_move::target_array_4fb0(e, crate::word_as(other_weap))
    );
    if typed_call!(
        crt::FAMILY,
        0x00ec_4835,
        crt::mem::memcmp(e, base.wrapping_add(0xf4), other_data.addr(), 0xcc)
    ) != 0
    {
        return true;
    }
    for (offset, size) in [(0x1c0u32, 0x10u32), (0x370, 0x14)] {
        if typed_call!(
            crt::FAMILY,
            0x00ec_4835,
            crt::mem::memcmp(
                e,
                base.wrapping_add(offset),
                weapon.wrapping_add(offset),
                size
            )
        ) != 0
        {
            return true;
        }
    }

    let a = typed_call!(FAMILY, 0x0052_15a0, word_21c_or_240(e, this, 0));
    let b = typed_call!(FAMILY, 0x0052_15a0, word_21c_or_240(e, other_weap, 0));
    if a != b {
        return true;
    }

    let a = typed_call!(FAMILY, 0x0052_2440, word_220_or_244(e, this, 0));
    let b = typed_call!(FAMILY, 0x0052_2440, word_220_or_244(e, other_weap, 0));
    if a != b {
        return true;
    }

    let a = typed_call!(FAMILY, 0x0052_2470, word_224_or_248(e, this, 0));
    let b = typed_call!(FAMILY, 0x0052_2470, word_224_or_248(e, other_weap, 0));
    if a != b {
        return true;
    }

    let a = typed_call!(ai::FAMILY, 0x008b_ffa0, ai::actor_steps::word_228(e, this));
    let b = typed_call!(
        ai::FAMILY,
        0x008b_ffa0,
        ai::actor_steps::word_228(e, other_weap)
    );
    if a != b {
        return true;
    }

    let a = typed_call!(FAMILY, 0x0052_24c0, word_at_22c(e, this));
    let b = typed_call!(FAMILY, 0x0052_24c0, word_at_22c(e, other_weap));
    if a != b {
        return true;
    }

    let a = typed_call!(FAMILY, 0x0052_24e0, word_at_230(e, this));
    let b = typed_call!(FAMILY, 0x0052_24e0, word_at_230(e, other_weap));
    if a != b {
        return true;
    }

    let a = typed_call!(FAMILY, 0x0052_2500, word_at_234(e, this));
    let b = typed_call!(FAMILY, 0x0052_2500, word_at_234(e, other_weap));
    if a != b {
        return true;
    }

    let a = typed_call!(FAMILY, 0x0052_2520, word_at_238(e, this));
    let b = typed_call!(FAMILY, 0x0052_2520, word_at_238(e, other_weap));
    if a != b {
        return true;
    }

    let a = typed_call!(FAMILY, 0x0052_2540, word_at_23c(e, this));
    let b = typed_call!(FAMILY, 0x0052_2540, word_at_23c(e, other_weap));
    if a != b {
        return true;
    }

    let a = typed_call!(
        ai::FAMILY,
        0x0052_1630,
        ai::fields::middle_high_process_get_last_hit_data(e, this)
    );
    let b = typed_call!(
        ai::FAMILY,
        0x0052_1630,
        ai::fields::middle_high_process_get_last_hit_data(e, other_weap)
    );
    if a != b {
        return true;
    }

    let a = typed_call!(
        ai::FAMILY,
        0x008d_8a60,
        ai::methods::middle_high_process_get_weapon_condition_stage(e, this)
    );
    let b = typed_call!(
        ai::FAMILY,
        0x008d_8a60,
        ai::methods::middle_high_process_get_weapon_condition_stage(e, other_weap)
    );
    if a != b {
        return true;
    }

    let a = typed_call!(
        ai::FAMILY,
        0x0052_24a0,
        ai::fields::middle_high_process_get_face_node(e, this)
    );
    let b = typed_call!(
        ai::FAMILY,
        0x0052_24a0,
        ai::fields::middle_high_process_get_face_node(e, other_weap)
    );
    if a != b {
        return true;
    }

    let other_cond = typed_call!(FAMILY, 0x0052_2560, word_364_or_two(e, other_weap, 0));
    e.mem.u32(base.wrapping_add(0x364)) != other_cond
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0050_7780, set_float_134(Ptr, f32)),
        entry!(0x0050_77a0, set_float_148(Ptr, u32)),
        entry!(0x0051_f4d0, word_at_1cc(Ptr) -> u32),
        entry!(0x0051_f570, set_word_218(Ptr, u32)),
        entry!(0x0051_f5f0, byte_at_11d(Ptr) -> u32),
        entry!(0x0051_f610, byte_at_101(Ptr) -> u32),
        entry!(0x0052_1480, set_mod_slot_word(Ptr, u32, u32)),
        entry!(0x0052_14d0, set_mod_mask_word(Ptr, u8, u32)),
        entry!(0x0052_15a0, word_21c_or_240(Ptr, u8) -> u32),
        entry!(0x0052_15d0, set_word_21c(Ptr, u32)),
        entry!(0x0052_15f0, set_word_220(Ptr, u32)),
        entry!(0x0052_1610, set_word_240(Ptr, u32)),
        entry!(0x0052_2020, weapon_copy(Ptr, Ptr)),
        entry!(0x0052_2440, word_220_or_244(Ptr, u8) -> u32),
        entry!(0x0052_2470, word_224_or_248(Ptr, u8) -> u32),
        entry!(0x0052_24c0, word_at_22c(Ptr) -> u32),
        entry!(0x0052_24e0, word_at_230(Ptr) -> u32),
        entry!(0x0052_2500, word_at_234(Ptr) -> u32),
        entry!(0x0052_2520, word_at_238(Ptr) -> u32),
        entry!(0x0052_2540, word_at_23c(Ptr) -> u32),
        entry!(0x0052_2560, word_364_or_two(Ptr, u8) -> u32),
        entry!(0x0052_2590, weapon_compare(Ptr, Ptr) -> bool),
        entry!(0x0052_2ba0, weapon_impact_for_material(Ptr, u32) -> u32),
        entry!(0x0052_2be0, holder_at_368(Ptr) -> u32),
        entry!(0x0052_2c00, holder_at_35c_if_flagged(Ptr) -> u32),
        entry!(0x0052_2c30, weapon_reload_anim_index(Ptr) -> u32),
    ]
}
