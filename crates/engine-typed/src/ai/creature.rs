use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `004181e0` (`thiscall`): the reference's base object.
const GET_BASE_OBJECT: u32 = 0x0041_81e0;
/// `00403e20` (`thiscall` on a setting): the address of its value.
const SETTING_VALUE: u32 = 0x0040_3e20;
/// `004a8b00` (`cdecl`, a form; no Xbox PDB name).
const FORM_TEST_004A8B00: u32 = 0x004a_8b00;
/// The recursion depth counter of [`fn_008d4ab0`].
const DEPTH_011DFFE4: u32 = 0x011d_ffe4;
/// `0045bc00` (`thiscall`, one word; no Xbox PDB name).
const NEXT_FORM_0045BC00: u32 = 0x0045_bc00;
/// `__RTDynamicCast` (`00ec43fb`, `cdecl`, five words).
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// RTTI type descriptor `.?AVTESActorBase@@`.
const TYPE_TES_ACTOR_BASE: u32 = 0x0118_46e8;
/// RTTI type descriptor `.?AVTESCreature@@`.
const TYPE_TES_CREATURE: u32 = 0x0118_3a00;
/// `00496940` (`thiscall`; no Xbox PDB name).
const HOLDER_00496940: u32 = 0x0049_6940;
/// `00537bd0` (`thiscall`; no Xbox PDB name).
const NODE_00537BD0: u32 = 0x0053_7bd0;
/// The three name getters [`creature_check_missing_limbs`] uses: the words
/// at `011c6250`, `011c6258` and `011c61ac`.
const NAME_008D4CA0: u32 = 0x008d_4ca0;
const NAME_008D4CB0: u32 = 0x008d_4cb0;
const NAME_008A30F0: u32 = 0x008a_30f0;
/// `TESHavokUtilities::RemoveHavokFromSceneGraph` (`0062bc10`, engine map;
/// `cdecl`).
const REMOVE_HAVOK_FROM_SCENE_GRAPH: u32 = 0x0062_bc10;

// Typed from 008d4ab0
/// Whether a form or one it leads to passes `004a8b00` (`thiscall`, one
/// word; no Xbox PDB name): false without a form; with the depth counter
/// at `011dffe4` raised for the call, true when `004a8b00` answers non-zero,
/// else, while the depth is below 4, the answer for `0045bc00(0)` of the
/// form's vtable +0x0C object (when there is one).
pub fn fn_008d4ab0(e: &mut Engine, this: Ptr, form: u32) -> bool {
    let mut result = false;
    if form == 0 {
        return false;
    }
    let found = typed_call!(
        crate::forms::FAMILY,
        0x004a_8b00,
        crate::forms::methods::query_pointer_getter(e, crate::word_as(form))
    )
    .into_ret()
    .u32();
    let depth: u32 = e.global(DEPTH_011DFFE4);
    e.set_global(DEPTH_011DFFE4, depth.wrapping_add(1));
    if found != 0 {
        result = true;
    } else if (e.global::<u32>(DEPTH_011DFFE4) as i32) < 4 {
        let object = if form != 0 {
            e.vcall(form, 0xc, &args![]).u32()
        } else {
            0
        };
        if object != 0 {
            let next = typed_call!(
                crate::multibound::FAMILY,
                0x0045_bc00,
                crate::multibound::getters::node_child(
                    e,
                    crate::word_as(object),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            result = typed_call!(
                crate::ai::FAMILY,
                0x008d_4ab0,
                crate::ai::creature::fn_008d4ab0(e, crate::word_as(this), crate::word_as(next))
            )
            .into_ret()
            .bool();
        }
    }
    let depth: u32 = e.global(DEPTH_011DFFE4);
    e.set_global(DEPTH_011DFFE4, depth.wrapping_sub(1));
    result
}

/// Runs `0062bc10` on the vtable +0x8C object of `node` for the name a
/// getter returns.
fn remove_named(e: &mut Engine, node: u32, getter: u32) {
    let name = e.call(getter, &args![]).u32();
    let object = e.vcall(node, 0x8c, &args![name]).u32();
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_bc10,
        crate::env::collision::remove_havok(e, crate::word_as(object))
    );
}

// Typed from 008d4b60
/// `Creature::CheckMissingLimbs` (Xbox PDB, matched by the engine map;
/// `thiscall`): for a `TESCreature` base object and a vtable +0x1E4 object
/// whose `00496940` holder exists, takes the node `00537bd0` gives and, for
/// each of the base object's +0x30 component vtable slots +0x38, +0x3C and
/// +0x40 that answers true, runs `TESHavokUtilities::RemoveHavokFromSceneGraph`
/// on the node's vtable +0x8C object named by `008d4ca0`, `008d4cb0` and
/// `008a30f0` respectively.
pub fn creature_check_missing_limbs(e: &mut Engine, this: Ptr) {
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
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
            crate::word_as(TYPE_TES_ACTOR_BASE),
            crate::word_as(TYPE_TES_CREATURE),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    if creature == 0 {
        return;
    }
    let holder_owner = e.vcall(this.addr(), 0x1e4, &args![]).u32();
    if holder_owner == 0 {
        return;
    }
    if typed_call!(
        crate::animation::FAMILY,
        0x0049_6940,
        crate::animation::helpers::manager_of(e, crate::word_as(holder_owner))
    )
    .into_ret()
    .u32()
        == 0
    {
        return;
    }
    let holder = typed_call!(
        crate::animation::FAMILY,
        0x0049_6940,
        crate::animation::helpers::manager_of(e, crate::word_as(holder_owner))
    )
    .into_ret()
    .u32();
    let node = typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_7bd0,
        crate::cell_refs::tesland::fn_00537bd0(e, crate::word_as(holder))
    )
    .into_ret()
    .u32();
    let component = creature + 0x30;
    for (slot, getter) in [
        (0x38, NAME_008D4CA0),
        (0x3c, NAME_008D4CB0),
        (0x40, NAME_008A30F0),
    ] {
        if e.vcall(component, slot, &args![]).bool() {
            remove_named(e, node, getter);
        }
    }
}

/// `0088b850` (`thiscall` on the actor; a `float` in ST0; no Xbox PDB name).
const ACTOR_NUMBER_0088B850: u32 = 0x0088_b850;
/// `005f9ad0` (`thiscall` on the `TESCreature`; a byte; no Xbox PDB name).
const CREATURE_NUMBER_005F9AD0: u32 = 0x005f_9ad0;
/// `0059f3a0` (`thiscall` on the `TESCreature`; a byte compared as signed
/// with 7; no Xbox PDB name).
const CREATURE_KIND_0059F3A0: u32 = 0x0059_f3a0;
/// The setting whose `float` value multiplies [`fn_008d4750`]'s result for
/// a creature whose `0059f3a0` byte is 7.
const SETTING_011CE484: u32 = 0x011c_e484;

/// The base object as a `TESCreature` (`__RTDynamicCast(base, 0,
/// TESActorBase, TESCreature, 0)`), or 0.
fn base_creature(e: &mut Engine, this: Ptr) -> u32 {
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(base),
            crate::word_as(0u32),
            crate::word_as(TYPE_TES_ACTOR_BASE),
            crate::word_as(TYPE_TES_CREATURE),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32()
}

// Typed from 008d46f0
/// An integer actor value of a creature as ST0 (`thiscall`, no stack words;
/// no Xbox PDB name): 0 unless the base object is a `TESCreature`, else the
/// actor value owner's (+0xA4) virtual +8 for actor value 0x2D; the integer
/// loaded with `FILD` (exact in an `f64`).
pub fn fn_008d46f0(e: &mut Engine, this: Ptr) -> f64 {
    let value = if base_creature(e, this) != 0 {
        let owner = this.addr().wrapping_add(0xa4);
        e.vcall(owner, 8, &args![0x2du32]).i32()
    } else {
        0
    };
    f64::from(value)
}

// Typed from 008d4750
/// A `float` of the creature (`thiscall`, result in ST0; no Xbox PDB name):
/// without a `TESCreature` base object, `0088b850` (stored as a `float`);
/// with one, its `005f9ad0` byte as a `float`, multiplied by the value of
/// the setting at `011ce484` when its `0059f3a0` byte is 7.
pub fn fn_008d4750(e: &mut Engine, this: Ptr) -> f32 {
    // The `FLDZ`/`FSTP` of 0.0 into the local is overwritten on both paths.
    let creature = base_creature(e, this);
    let value = if creature == 0 {
        let result = typed_call!(
            crate::ai::FAMILY,
            0x0088_b850,
            crate::ai::actor_p2_sight::weapon_reach(e, crate::word_as(this))
        )
        .into_ret()
        .f64();
        x87_store32(result)
    } else {
        let byte = typed_call!(
            crate::forms::FAMILY,
            0x005f_9ad0,
            crate::forms::unplaced_a_006::creature_byte_130(e, crate::word_as(creature))
        )
        .into_ret()
        .u8();
        let value = x87_store32(f64::from(byte));
        if typed_call!(
            crate::scripts::FAMILY,
            0x0059_f3a0,
            crate::scripts::conditions::fn_0059f3a0(e, crate::word_as(creature))
        )
        .into_ret()
        .u8() as i8
            == 7
        {
            let setting = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, crate::word_as(SETTING_011CE484))
            )
            .into_ret()
            .u32();
            let factor = e.mem.u32(setting);
            x87_store32(x87_mul(x87_load32(value), x87_m32(factor)))
        } else {
            value
        }
    };
    f32::from_bits(x87_quiet_bits(value))
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x008d_46f0, fn_008d46f0(Ptr) -> f64),
        entry!(0x008d_4750, fn_008d4750(Ptr) -> f32),
        entry!(0x008d_4ab0, fn_008d4ab0(Ptr, u32) -> bool),
        entry!(0x008d_4b60, creature_check_missing_limbs(Ptr)),
    ]
}
