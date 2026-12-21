use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `TESPackage::InitLoadGame` (`00679a90`, engine map): `thiscall`, one word (`RET 4`).
const PACKAGE_INIT_LOAD_GAME: u32 = 0x0067_9a90;
/// `004839c0` (unnamed, `tesform.cpp`): `cdecl`, one word (a form id); the form.
const FORM_FOR_ID: u32 = 0x0048_39c0;
/// `__RTDynamicCast` (`00ec43fb`, engine map): `cdecl` (object, 0, source type, target
/// type, 0); the RTTI type descriptors of `TESForm` (`0x01183028`) and `TESObjectREFR`
/// (`0x011841cc`).
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
const NODE_SET_ITEM: u32 = 0x0072_6c60;
const REMOVE_AFTER: u32 = 0x0090_5330;
const REMOVE_FIRST: u32 = 0x0063_f7b0;

/// A saved form id replaced by its `TESObjectREFR` (`004839c0`, `__RTDynamicCast` from
/// `TESForm`); 0 stays 0.
fn resolve_reference(e: &mut Engine, id: u32) -> u32 {
    if id != 0 {
        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                crate::word_as(0u32),
                crate::word_as(TYPE_TES_FORM),
                crate::word_as(TYPE_TES_OBJECT_REFR),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32()
    } else {
        0
    }
}

// Typed from 009f25f0
/// Unnamed in the engine map (`thiscall`, `RET 4`; a package's load fix-up):
/// `TESPackage::InitLoadGame` with `buffer`, the saved ids at `+0xa0` and `+0xa4` resolved
/// to references, and each id of the list at `+0x98` too; an item that is 0 or does not
/// resolve is removed (after the previous node with `00905330`, or as the first node with
/// `0063f7b0`, which leaves the walk on the same node).
pub fn fn_009f25f0(e: &mut Engine, this: Ptr, buffer: u32) {
    let p = this.addr();
    typed_call!(
        crate::forms::FAMILY,
        0x0067_9a90,
        crate::forms::package_save::init_load_game(e, crate::word_as(this), crate::word_as(buffer))
    );
    for offset in [0xa0u32, 0xa4] {
        let id = e.mem.u32(p + offset);
        let reference = resolve_reference(e, id);
        e.mem.set_u32(p + offset, reference);
    }
    let mut node = p + 0x98;
    let mut previous = 0u32;
    while node != 0
        && typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
            .into_ret()
            .u8()
            == 0
    {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let id = e.mem.u32(slot);
        let mut remove = false;
        if id != 0 {
            let reference = resolve_reference(e, id);
            if reference != 0 {
                e.with_stack(4, |e, local| {
                    e.mem.set_u32(local.addr(), reference);
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0072_6c60,
                        crate::interface::small_units::fn_00726c60(
                            e,
                            crate::word_as(node),
                            crate::word_as(local)
                        )
                    );
                });
            } else {
                remove = true;
            }
        } else {
            remove = true;
        }
        if remove {
            if previous != 0 {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5330,
                    crate::ai::combat_behavior::remove_list_item_by_pointer(
                        e,
                        crate::word_as(previous),
                        crate::word_as(slot)
                    )
                );
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, previous));
            } else {
                typed_call!(
                    crate::sky::FAMILY,
                    0x0063_f7b0,
                    crate::sky::runs::pop_first_node(e, crate::word_as(node))
                );
            }
        } else {
            previous = node;
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x009f_25f0, fn_009f25f0(Ptr, u32))]
}
