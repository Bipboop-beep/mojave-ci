use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `MagicHitEffect` (Xbox PDB), 0x28 bytes on both builds (the scalar deleting
    /// destructor frees 0x28): a `BSTempEffect` (0x18) and the effect it shows.
    pub struct MagicHitEffect: 0x28 {
        /// `BSTempEffect::fLifetime` (Xbox PDB).
        0x08 fLifetime: u32,
        /// `BSTempEffect::pCell` (Xbox PDB): `TESObjectCELL*`.
        0x0C pCell: u32,
        /// `pEffect` (Xbox PDB): `ActiveEffect*`.
        0x18 pEffect: u32,
        /// `pTarget` (Xbox PDB): `TESObjectREFR*`.
        0x1C pTarget: u32,
        /// `fAge` (Xbox PDB).
        0x20 fAge: u32,
        /// `bFinished` (Xbox PDB).
        0x24 bFinished: u8,
    }
}

/// `0059bb30` (`thiscall`): the active effect's magic target (the engine map's name for
/// the folded body, `D3DTexture_LockRect`, does not fit).
const GET_MAGIC_TARGET_0059BB30: u32 = 0x0059_bb30;
/// `MagicTarget::GetTargetAsActor` (engine map, `00822b40`, `thiscall`).
const GET_TARGET_AS_ACTOR: u32 = 0x0082_2b40;
/// `004181e0` (`thiscall`): the reference's base object.
const BASE_OBJECT_004181E0: u32 = 0x0041_81e0;
/// `__RTDynamicCast` (`00ec43fb`, `cdecl`, five words).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The type descriptors of the two casts: from `011846e8` to `01183a00`, and from
/// `011846d4` to `011a0f14` (class names not read here).
const CAST_SOURCE_011846E8: u32 = 0x0118_46e8;
const CAST_TARGET_01183A00: u32 = 0x0118_3a00;
const CAST_SOURCE_011846D4: u32 = 0x0118_46d4;
const CAST_TARGET_011A0F14: u32 = 0x011a_0f14;
/// `TESCreature::IsHumanoidCreature` (engine map, `005fbf20`, `thiscall`).
const IS_HUMANOID_CREATURE: u32 = 0x005f_bf20;
/// `007df1d0` (`thiscall`): an object of the active effect `00403e60` is asked about.
const EFFECT_OBJECT_007DF1D0: u32 = 0x007d_f1d0;
/// `00403e60` (`thiscall`, one word: a flag mask).
const HAS_FLAGS_00403E60: u32 = 0x0040_3e60;
/// `00408d60` (`thiscall`) on the object at `011df7f8`: answers the address of a byte.
const BYTE_ADDRESS_00408D60: u32 = 0x0040_8d60;
const OBJECT_011DF7F8: u32 = 0x011d_f7f8;
/// `00804b80` (`thiscall`, one word).
const ACTIVE_EFFECT_TEST_00804B80: u32 = 0x0080_4b80;
/// `00525420` (no words): a byte.
const TEST_00525420: u32 = 0x0052_5420;
/// The allocators `00aa13e0` and `00401000` (`cdecl`, one word: the size).
const ALLOCATE_00AA13E0: u32 = 0x00aa_13e0;
const ALLOCATE_00401000: u32 = 0x0040_1000;
/// `MagicModelHitEffect::MagicModelHitEffect` (engine map, `0081c630`, `thiscall`, two
/// words: the target reference and the active effect).
const MODEL_HIT_EFFECT_CONSTRUCTOR: u32 = 0x0081_c630;
/// The 0x6c-byte hit effect constructor `0081f350` (`magicshaderhiteffect.cpp`,
/// `thiscall`, two words: the target reference and the active effect).
const SHADER_HIT_EFFECT_CONSTRUCTOR_0081F350: u32 = 0x0081_f350;
/// `ProcessLists::AddTempEffect` (engine map, `00973fd0`, `thiscall`, one word) on the
/// process lists at `011e0e80`.
const ADD_TEMP_EFFECT: u32 = 0x0097_3fd0;
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// `00470440` (`thiscall`, one word: the address of the item): makes a one-item list node.
const LIST_NODE_CONSTRUCTOR_00470440: u32 = 0x0047_0440;
/// `005ae3d0` (`thiscall`, one word: the address of the item): adds an item to a list.
const LIST_ADD_005AE3D0: u32 = 0x005a_e3d0;

/// Makes one hit effect: `size` bytes from `00aa13e0`, constructed by `constructor` with
/// the target reference (the magic target's slot +4) and `effect`; null when the
/// allocation fails.
fn new_hit_effect(e: &mut Engine, effect: u32, size: u32, constructor: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(size))
    )
    .into_ret()
    .u32();
    if block == 0 {
        return 0;
    }
    let target = typed_call!(
        crate::forms::FAMILY,
        0x0059_bb30,
        crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(e, crate::word_as(effect))
    )
    .into_ret()
    .u32();
    let reference = e.vcall(target, 4, &args![]).u32();
    e.call(constructor, &args![block, reference, effect]).u32()
}

/// A one-item list node (8 bytes from `00401000`, `00470440` with the item's address);
/// null when the allocation fails.
fn new_list(e: &mut Engine, item: Ptr) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(8u32))
    )
    .into_ret()
    .u32();
    if block == 0 {
        return 0;
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0440,
        crate::scene::containers::node_new(e, crate::word_as(block), crate::word_as(item))
    )
    .addr()
}

// Typed from 0081b8e0
/// `MagicHitEffect::InstantiateHitEffects` (engine map; `cdecl`, one word: the active
/// effect). Makes the effect's hit effects and returns the list holding them (null when
/// none was made):
///
/// - When the effect's target (`0059bb30`, `MagicTarget::GetTargetAsActor`) is an actor:
///   its base object (`004181e0`) is cast (`__RTDynamicCast` from `011846e8` to
///   `01183a00`) and the actor itself (from `011846d4` to `011a0f14`); when the first cast
///   fails or `TESCreature::IsHumanoidCreature` answers false, a successful second cast
///   gets its slot +0x218.
/// - When the effect's object (`007df1d0`) has flag 0x1000 (`00403e60`) and the byte the
///   object at `011df7f8` points to (`00408d60`) is non-zero, nothing is made.
/// - Otherwise, unless `00804b80(effect, 4)` or `00525420` answers true, a
///   `MagicModelHitEffect` (0x3c bytes) is made; then, unless `00804b80(effect, 2)`
///   answers true, the 0x6c-byte hit effect of `0081f350`. Each new effect whose slot
///   +0xc4 answers true is added to the process lists (`ProcessLists::AddTempEffect`) and
///   to the list (a new node from `00470440` for the first, `005ae3d0` after); one that
///   answers false is deleted (slot 0 with 1).
///
/// The new effect is kept in a stack word whose address the list functions get.
/// The exception frame (`FS:[0]`) is not translated.
pub fn magic_hit_effect_instantiate_hit_effects(e: &mut Engine, effect: u32) -> u32 {
    let target = typed_call!(
        crate::forms::FAMILY,
        0x0059_bb30,
        crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(e, crate::word_as(effect))
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::magic::FAMILY,
        0x0082_2b40,
        crate::magic::magic_target::target_as_actor(e, crate::word_as(target))
    )
    .into_ret()
    .u32()
        != 0
    {
        let target = typed_call!(
            crate::forms::FAMILY,
            0x0059_bb30,
            crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                e,
                crate::word_as(effect)
            )
        )
        .into_ret()
        .u32();
        let actor = typed_call!(
            crate::magic::FAMILY,
            0x0082_2b40,
            crate::magic::magic_target::target_as_actor(e, crate::word_as(target))
        )
        .into_ret()
        .u32();
        let base = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        let creature = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(base),
                crate::word_as(0u32),
                crate::word_as(CAST_SOURCE_011846E8),
                crate::word_as(CAST_TARGET_01183A00),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        let target = typed_call!(
            crate::forms::FAMILY,
            0x0059_bb30,
            crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                e,
                crate::word_as(effect)
            )
        )
        .into_ret()
        .u32();
        let actor = typed_call!(
            crate::magic::FAMILY,
            0x0082_2b40,
            crate::magic::magic_target::target_as_actor(e, crate::word_as(target))
        )
        .into_ret()
        .u32();
        let cast = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(actor),
                crate::word_as(0u32),
                crate::word_as(CAST_SOURCE_011846D4),
                crate::word_as(CAST_TARGET_011A0F14),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        let humanoid = creature != 0
            && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_bf20,
                crate::forms::creature::is_humanoid(e, crate::word_as(creature))
            ))
            .u8()
                != 0;
        if !humanoid && cast != 0 {
            e.vcall(cast, 0x218, &args![]);
        }
    }

    e.with_stack(4, |e, item| {
        let mut list = 0u32;
        let object = typed_call!(
            crate::interface::FAMILY,
            0x007d_f1d0,
            crate::interface::stats_menu::fn_007df1d0(e, crate::word_as(effect))
        )
        .into_ret()
        .u32();
        let skip = typed_call!(
            crate::dispatch::FAMILY,
            0x0040_3e60,
            crate::dispatch::forward::effectitem_forward(
                e,
                crate::word_as(object),
                crate::word_as(0x1000u32)
            )
        )
        .into_ret()
        .u8()
            != 0
            && {
                let byte = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_8d60,
                    crate::game_update::readers::setting_byte(e, crate::word_as(OBJECT_011DF7F8))
                )
                .into_ret()
                .u32();
                e.mem.u8(byte) != 0
            };
        if skip {
            return list;
        }
        if typed_call!(
            crate::magic::FAMILY,
            0x0080_4b80,
            crate::magic::active_effect::fn_00804b80(
                e,
                crate::word_as(effect),
                crate::word_as(4u32)
            )
        )
        .into_ret()
        .u8()
            == 0
            && typed_call!(
                crate::forms::FAMILY,
                0x0052_5420,
                crate::forms::fields::tesobjectweap_read_global_u8(e)
            )
            .into_ret()
            .u8()
                == 0
        {
            let made = new_hit_effect(e, effect, 0x3c, MODEL_HIT_EFFECT_CONSTRUCTOR);
            e.mem.set_u32(item.addr(), made);
            if e.vcall(made, 0xc4, &args![]).u8() != 0 {
                let made = e.mem.u32(item.addr());
                typed_call!(
                    crate::ai::FAMILY,
                    0x0097_3fd0,
                    crate::ai::process_lists::add_temp_effect(
                        e,
                        crate::word_as(PROCESS_LISTS),
                        crate::word_as(made)
                    )
                );
                list = new_list(e, item);
            } else {
                let made = e.mem.u32(item.addr());
                if made != 0 {
                    e.vcall(made, 0, &args![1u32]);
                }
            }
        }
        if typed_call!(
            crate::magic::FAMILY,
            0x0080_4b80,
            crate::magic::active_effect::fn_00804b80(
                e,
                crate::word_as(effect),
                crate::word_as(2u32)
            )
        )
        .into_ret()
        .u8()
            == 0
        {
            let made = new_hit_effect(e, effect, 0x6c, SHADER_HIT_EFFECT_CONSTRUCTOR_0081F350);
            e.mem.set_u32(item.addr(), made);
            if e.vcall(made, 0xc4, &args![]).u8() != 0 {
                let made = e.mem.u32(item.addr());
                typed_call!(
                    crate::ai::FAMILY,
                    0x0097_3fd0,
                    crate::ai::process_lists::add_temp_effect(
                        e,
                        crate::word_as(PROCESS_LISTS),
                        crate::word_as(made)
                    )
                );
                if list != 0 {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x005a_e3d0,
                        crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                            e,
                            crate::word_as(list),
                            crate::word_as(item)
                        )
                    );
                } else {
                    list = new_list(e, item);
                }
            } else {
                let made = e.mem.u32(item.addr());
                if made != 0 {
                    e.vcall(made, 0, &args![1u32]);
                }
            }
        }
        list
    })
}

// Typed from 0081b860
/// `MagicHitEffect::Update` (Xbox PDB; `thiscall`, `RET 4`: the elapsed time): ages the
/// effect (`fAge` plus the time); false when the target is gone (no target, no 3D, or
/// `00440d80` true); otherwise sets `bFinished` once the lifetime is below the age, and
/// answers true.
pub fn magic_hit_effect_update(e: &mut Engine, this: Ptr<MagicHitEffect>, time: f32) -> bool {
    let age = x87_store32(x87_add(
        x87_load32(e.get(this, MagicHitEffect::fAge)),
        x87_m32(time.to_bits()),
    ));
    e.set(this, MagicHitEffect::fAge, age);
    let target = e.get(this, MagicHitEffect::pTarget);
    if target == 0 || e.vcall(target, 0x1d0, &[]).u32() == 0 {
        return false;
    }
    let target = e.get(this, MagicHitEffect::pTarget);
    if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, target)) {
        return false;
    }
    let age = x87_load32(e.get(this, MagicHitEffect::fAge));
    let lifetime = x87_load32(e.get(this, MagicHitEffect::fLifetime));
    // FCOMPP (the lifetime against the age) / TEST AH,5 / JP: finished when the lifetime
    // is below.
    if lifetime < age {
        e.set(this, MagicHitEffect::bFinished, 1);
    }
    true
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0081_b860,
            magic_hit_effect_update(Ptr<MagicHitEffect>, f32) -> bool
        ),
        entry!(0x0081_b8e0, magic_hit_effect_instantiate_hit_effects(u32) -> u32),
    ]
}
