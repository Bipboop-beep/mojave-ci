use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};


/// `__RTDynamicCast` (`00ec43fb`, `cdecl`, five words) from `.?AVTESForm@@`
/// (`01183028`) to `.?AVTESObjectARMO@@` (`01183a34`).
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_OBJECT_ARMO: u32 = 0x0118_3a34;
/// `TESForm::CopyAllComponents` and `CompareAllComponents` (`004851b0`,
/// `00485270`, engine map; `thiscall`, one word).
const COPY_ALL_COMPONENTS: u32 = 0x0048_51b0;
const COMPARE_ALL_COMPONENTS: u32 = 0x0048_5270;
/// `memcmp` (`00ec4835`, `cdecl`).
const MEMCMP: u32 = 0x00ec_4835;
/// `00470470` (`thiscall` on the list), the list's deleting destructor
/// `004702f0` (`thiscall`, one word), the list constructor `0096a2d0`
/// (`thiscall`) and the list's add `005ae3d0` (`thiscall`, one word: the
/// address of the item).
const LIST_00470470: u32 = 0x0047_0470;
const LIST_DELETE: u32 = 0x0047_02f0;
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const LIST_ADD: u32 = 0x005a_e3d0;
/// The allocator (`00401000`, `cdecl`: size), its free (`00401030`,
/// `cdecl`) and the 0xC-byte entry constructor `00513d60`
/// (`tesobjectarmo.rs`).
const ALLOCATE: u32 = 0x0040_1000;
const FREE: u32 = 0x0040_1030;
const ENTRY_CONSTRUCT: u32 = 0x0051_3d60;

/// `form` cast to `TESObjectARMO`, or 0.
fn cast_to_armo(e: &mut Engine, form: u32) -> u32 {
    typed_call!(crate::crt::FAMILY, 0x00ec_43fb, crate::crt::rtti::rt_dyn_cast(e, crate::word_as(form), crate::word_as(0u32), crate::word_as(TYPE_TES_FORM), crate::word_as(TYPE_TES_OBJECT_ARMO), crate::word_as(0u32))).into_ret().u32()
}

/// The word at the item address `006815c0` answers for `node`.
fn node_item(e: &mut Engine, node: u32) -> u32 {
    let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(item)
}

// Typed from 00513fa0
/// Unnamed in the engine map (`thiscall`, one word, `RET 4`; the form's
/// copy): when `source` casts to `TESObjectARMO`,
/// `TESForm::CopyAllComponents(source)`, the three words at +0x178 copied,
/// and the list at +0x188 replaced. When the byte at +0x18C says the form
/// owns its list (non-zero) and the list is set, every item is freed
/// (`00401030`, walking to the first node without an item), `00470470` runs
/// on the list and its deleting destructor (`004702f0(1)`). The byte is then
/// copied; without it the list pointer is copied as is, with it a new list
/// (`0096a2d0` on 8 allocated bytes, null when the allocation fails) gets a
/// new 0xC-byte copy (`00513d60`, then the three words) of every non-null
/// entry with a non-zero first word of the source's list (`005ae3d0`).
pub fn fn_00513fa0(e: &mut Engine, this: Ptr, source: u32) {
    let other = cast_to_armo(e, source);
    if other == 0 {
        return;
    }
    let at = this.addr();
    typed_call!(crate::forms::FAMILY, 0x0048_51b0, crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(source)));
    for offset in [0x178, 0x17c, 0x180] {
        let word = e.mem.u32(other.wrapping_add(offset));
        e.mem.set_u32(at + offset, word);
    }
    if e.mem.u8(at + 0x18c) != 0 && e.mem.u32(at + 0x188) != 0 {
        let mut node = e.mem.u32(at + 0x188);
        while node != 0 && node_item(e, node) != 0 {
            let item = node_item(e, node);
            typed_call!(crate::draw_f::FAMILY, 0x0040_1030, crate::draw_f::memory::operator_delete(e, crate::word_as(item)));
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        let list = e.mem.u32(at + 0x188);
        typed_call!(crate::scene::FAMILY, 0x0047_0470, crate::scene::containers::list_clear(e, crate::word_as(list)));
        let list = e.mem.u32(at + 0x188);
        if list != 0 {
            typed_call!(crate::scene::FAMILY, 0x0047_02f0, crate::scene::containers::list_delete(e, crate::word_as(list), crate::word_as(1u32)));
        }
    }
    let owns = e.mem.u8(other.wrapping_add(0x18c));
    e.mem.set_u8(at + 0x18c, owns);
    if e.mem.u8(at + 0x18c) == 0 {
        let list = e.mem.u32(other.wrapping_add(0x188));
        e.mem.set_u32(at + 0x188, list);
        return;
    }
    let block = typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(8u32))).into_ret().u32();
    let list = if block == 0 {
        0
    } else {
        typed_call!(crate::ai::FAMILY, 0x0096_a2d0, crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(block))).addr()
    };
    e.mem.set_u32(at + 0x188, list);
    if e.mem.u32(other.wrapping_add(0x188)) == 0 {
        return;
    }
    let mut node = e.mem.u32(other.wrapping_add(0x188));
    while node != 0 && node_item(e, node) != 0 {
        let entry = node_item(e, node);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        if entry == 0 || e.mem.u32(entry) == 0 {
            continue;
        }
        let block = typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(0xcu32))).into_ret().u32();
        let copy = if block == 0 {
            0
        } else {
            typed_call!(crate::forms::FAMILY, 0x0051_3d60, crate::forms::lifecycle::tesobjectarmo_clear_field_4(e, crate::word_as(block))).addr()
        };
        for offset in [0, 4, 8] {
            let word = e.mem.u32(entry + offset);
            e.mem.set_u32(copy.wrapping_add(offset), word);
        }
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), copy);
            let list = e.mem.u32(at + 0x188);
            typed_call!(crate::forms::FAMILY, 0x005a_e3d0, crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(e, crate::word_as(list), crate::word_as(slot)));
        });
    }
}

// Typed from 00514220
/// Unnamed in the engine map (`thiscall`, one word, `RET 4`): whether the
/// form differs from `form`. True when it does not cast to
/// `TESObjectARMO`, when `TESForm::CompareAllComponents` answers true,
/// when `memcmp` finds the 0xC bytes at +0x178 different, or when the bytes
/// at +0x18C differ. Without that byte the list pointers at +0x188 decide.
/// With it, both lists must be set and have the same first item, and every
/// entry of this form's list (up to the first node without an item) must
/// match one of the other's by its first word, its byte at +4 and its word
/// at +8; anything else differs.
pub fn fn_00514220(e: &mut Engine, this: Ptr, form: u32) -> bool {
    let other = cast_to_armo(e, form);
    if other == 0 {
        return true;
    }
    if typed_call!(crate::forms::FAMILY, 0x0048_5270, crate::forms::tesform::compare_all_components(e, crate::word_as(this), crate::word_as(other))).into_ret().bool() {
        return true;
    }
    let at = this.addr();
    let order = typed_call!(crate::crt::FAMILY, 0x00ec_4835, crate::crt::mem::memcmp(e, crate::word_as(at + 0x178), crate::word_as(other.wrapping_add(0x178)), crate::word_as(0xcu32))).into_ret().u32();
    if order != 0 {
        return true;
    }
    if e.mem.u8(at + 0x18c) != e.mem.u8(other.wrapping_add(0x18c)) {
        return true;
    }
    if e.mem.u8(at + 0x18c) == 0 {
        return e.mem.u32(at + 0x188) != e.mem.u32(other.wrapping_add(0x188));
    }
    let theirs = e.mem.u32(other.wrapping_add(0x188));
    if theirs == 0 || e.mem.u32(at + 0x188) == 0 {
        return true;
    }
    let first_theirs = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, theirs));
    let mine = e.mem.u32(at + 0x188);
    let first_mine = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, mine));
    if e.mem.u32(first_theirs) != e.mem.u32(first_mine) {
        return true;
    }
    let mut node = e.mem.u32(at + 0x188);
    while node != 0 && node_item(e, node) != 0 {
        let mut found = false;
        let mut candidate = e.mem.u32(other.wrapping_add(0x188));
        while candidate != 0 && node_item(e, candidate) != 0 {
            let entry = node_item(e, node);
            let match_entry = node_item(e, candidate);
            if e.mem.u32(entry) == e.mem.u32(match_entry) {
                let entry = node_item(e, node);
                let flag = e.mem.u8(entry + 4);
                let match_entry = node_item(e, candidate);
                if flag == e.mem.u8(match_entry + 4) {
                    let entry = node_item(e, node);
                    let match_entry = node_item(e, candidate);
                    if e.mem.u32(entry + 8) == e.mem.u32(match_entry + 8) {
                        found = true;
                        break;
                    }
                }
            }
            candidate = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, candidate));
        }
        if !found {
            return true;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    false
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0051_3fa0, fn_00513fa0(Ptr, u32)),
        entry!(0x0051_4220, fn_00514220(Ptr, u32) -> bool),
    ]
}
