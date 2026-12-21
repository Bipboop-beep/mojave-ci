//! The quest and small helper functions of `engine-fallout-script`'s `run_0060bef0.rs`
//! (`0060bef0` to `0060cad0`): `TESQuest`'s constructor, the quest data's constructor, its
//! enable/disable and stage setters, its editor ID getter and its destructors; the copy and fill
//! templates and the `NiTArray` resizes and stores around them; and the seven small thunks of the
//! class's secondary vtables. Typed as members of the scripts family.
//!
//! A body is `thiscall` or `cdecl` as the translation says. Every callee stays by address except
//! the family's own typed ones, which go through `typed_call!`.
//!
//! **Threads and floats.** The quest code runs where the script runs, on the main thread or an AI
//! thread (the family says `Threads::Both`). The only float maths is the quest data's delay time,
//! stored as a float; the fill template copies float bits through the x87's quieting.

use super::commands;
use super::FAMILY;
use crate::image;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::types::NiTArray;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

image! {
    /// `QUEST_DATA` (Xbox PDB), 8 bytes.
    pub struct QuestData / QuestDataImage: 0x08 {
        /// `ucFlags` (Xbox PDB): bit 0 is "enabled", bit 1 "running".
        0x00 ucFlags: u8,
        /// `ucPriority` (Xbox PDB).
        0x01 ucPriority: u8,
        0x02 unknown_02: [u8; 2],
        /// `fQuestDelayTime` (Xbox PDB).
        0x04 fQuestDelayTime: f32,
    }

    /// `TESQuest` (Xbox PDB), 0x6c bytes; the same offsets on PC.
    pub struct TESQuest / TESQuestImage: 0x6c {
        0x00 vtable: u32,
        0x04 form: [u8; 0x14],
        0x18 scriptable_form_vtable: u32,
        0x1c scriptable_form: [u8; 8],
        0x24 icon_vtable: u32,
        0x28 icon: [u8; 8],
        0x30 full_name_vtable: u32,
        0x34 full_name: [u8; 8],
        /// The `QUEST_DATA`.
        0x3c data: [u8; 8],
        0x44 stages: u32,
        0x48 stages_tail: u32,
        0x4c objectives: u32,
        0x50 objectives_tail: u32,
        0x54 conditions: u32,
        0x58 conditions_tail: u32,
        /// `pScriptLocals` (Xbox PDB): `ScriptLocals*`.
        0x5c pScriptLocals: u32,
        /// `cCurrentStage` (Xbox PDB).
        0x60 cCurrentStage: u8,
        0x61 unknown_61: [u8; 3],
        /// The `BSStringT<char>` editor ID.
        0x64 editor_id: [u8; 8],
    }
}

/// Offsets in a `TESQuest` (Xbox PDB names): `data` (a [`QuestData`]),
/// `m_listStages`, `m_listObjectives`, `objConditions` and `cFormEditorID`.
const DATA: u32 = 0x3c;
const LIST_STAGES: u32 = 0x44;
const LIST_OBJECTIVES: u32 = 0x4c;
const CONDITIONS: u32 = 0x54;
const EDITOR_ID: u32 = 0x64;

/// The low 16 bits of a word, what a 16-bit store keeps.
#[inline]
pub(super) fn low_u16(word: u32) -> u16 {
    #[allow(clippy::cast_possible_truncation)]
    {
        word as u16
    }
}

// ---- Callees (by exe address) -----------------------------------------------------------

/// `TESIcon` base constructor (`00402c20`).
/// `TESFullName` base constructor (`00402d00`).
/// The `BSStringT<char>` constructor (`004037b0`).
/// Writes `TESForm::cFormType` (`004f15a0`, one stack word).
const SET_FORM_TYPE: u32 = 0x004f_15a0;
/// `this + 0x3c`, the address of the quest data (`005a8080`).
const QUEST_DATA_ADDRESS: u32 = 0x005a_8080;

/// `TESQuest`'s vtable and those of its three other bases.
const TES_QUEST_VTABLE: u32 = 0x0104_ac44;
const SCRIPTABLE_FORM_VTABLE: u32 = 0x0104_ac2c;
const ICON_VTABLE: u32 = 0x0104_ac0c;
const FULL_NAME_VTABLE: u32 = 0x0104_abf8;
/// The form type of a quest (`QUST`).
const FORM_TYPE_QUEST: u8 = 0x47;
/// Byte offset of the vtable slot the enable setter calls to flag a change
/// (`AddChange` in the Xbox PDB's `TESForm` vtable).
const ADD_CHANGE_SLOT: u32 = 0x48;
/// The change flag the enable setter passes.
const CHANGE_QUEST_FLAGS: u32 = 2;

const SCRIPT_LOCALS_DELETE: u32 = 0x0041_af70;

/// `""` in `.rdata` (`01011584`).
const EMPTY_TEXT: u32 = 0x0101_1584;

const SHOW_QUEST_NAME: u32 = 0x0077_a480;

/// The function-static null `NiPointer` `0060c120` compares with
/// (`011cb7dc`), its guard word (`011cb7e0`, bit 0) and its `atexit`
/// destructor (`00fcb330`); CRT `_atexit` (`00ec658f`).
const STATIC_NULL_POINTER: u32 = 0x011c_b7dc;
const STATIC_GUARD: u32 = 0x011c_b7e0;
const STATIC_NULL_DESTRUCT: u32 = 0x00fc_b330;

/// `00631820`: `NiPointer` "not equal" (`thiscall`, `RET 4`, the other
/// `NiPointer`'s address); answers a `bool` in `AL`.
/// `005e0ba0`: allocates an array of `n` `NiPointer`s (`cdecl`, one word;
/// the engine map names it `NiTNewInterface<NiPointer<NiAVObject>>::Allocate`).
const NI_POINTER_ARRAY_ALLOCATE: u32 = 0x005e_0ba0;

/// Runs `body` with a stack `NiPointer` temporary built from null
/// (`00633c90` with 0), passing the address `00633c90` answered, then
/// destroys the temporary (`0045cec0`), as the exe does for each of its three
/// temporaries.
fn with_null_ni_pointer<R>(e: &mut Engine, body: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(4, |e, temporary| {
        let null = typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(temporary),
                engine_core::Ptr::new(0)
            )
        )
        .addr();
        let result = body(e, null);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(temporary))
        );
        result
    })
}

// Typed from 0060c4b0
pub fn fn_0060c4b0(e: &mut Engine, this: Ptr<TESQuest>) -> Ptr<TESQuest> {
    let base = this.addr();
    typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_cc50,
        crate::forms::component_parts::scriptable_form_construct(e, crate::word_as(base + 0x18))
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0040_2c20,
        crate::magic::lifecycle::tes_icon_construct(e, crate::word_as(base + 0x24))
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(base + 0x30))
    );
    e.mem.set_u32(base, TES_QUEST_VTABLE);
    e.mem.set_u32(base + 0x18, SCRIPTABLE_FORM_VTABLE);
    e.mem.set_u32(base + 0x24, ICON_VTABLE);
    e.mem.set_u32(base + 0x30, FULL_NAME_VTABLE);
    typed_call!(FAMILY, 0x0060_c5c0, fn_0060c5c0(e, Ptr::new(base + DATA)));
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + LIST_STAGES))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + LIST_OBJECTIVES))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0068_0890,
        crate::forms::conditions::construct(e, crate::word_as(base + CONDITIONS))
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(base + EDITOR_ID))
    );
    e.call(SET_FORM_TYPE, &args![this, u32::from(FORM_TYPE_QUEST)]);
    e.set(this, TESQuest::pScriptLocals, 0u32);
    typed_call!(FAMILY, 0x0060_c740, fn_0060c740(e, this));
    this
}

// Typed from 0060c5c0
/// The constructor of `QUEST_DATA`: flags 0, priority 0, delay time 0.0.
pub fn fn_0060c5c0(e: &mut Engine, this: Ptr<QuestData>) -> Ptr<QuestData> {
    e.set(this, QuestData::ucFlags, 0u8);
    e.set(this, QuestData::ucPriority, 0u8);
    e.set(this, QuestData::fQuestDelayTime, 0.0f32);
    this
}

// Typed from 0060c740
pub fn fn_0060c740(e: &mut Engine, this: Ptr<TESQuest>) {
    typed_call!(FAMILY, 0x0060_c9c0, fn_0060c9c0(e, this, 1));
    e.set(this, TESQuest::cCurrentStage, 0u8);
}

// Typed from 0060c9c0
/// Sets (`enable` non-zero) or clears bit 0 of the quest data's flags
/// (found through `005a8080`), then calls the vtable slot at `0x48` with 2
/// (the Xbox PDB's `TESForm::AddChange` with the quest-flags change). `RET 4`:
/// one byte-sized argument.
pub fn fn_0060c9c0(e: &mut Engine, this: Ptr<TESQuest>, enable: u8) {
    let data: Ptr<QuestData> = e.call_as(QUEST_DATA_ADDRESS, &args![this]);
    let flags = e.get(data, QuestData::ucFlags);
    let flags = if enable != 0 { flags | 1 } else { flags & 0xfe };
    e.set(data, QuestData::ucFlags, flags);
    e.vcall(this.addr(), ADD_CHANGE_SLOT, &args![CHANGE_QUEST_FLAGS]);
}

// Typed from 0060c440
/// Thunk: moves `this` back by 0xdc and jumps to `00601370`, which answers a word in `EAX`. The
/// stack word is passed on unchanged.
pub fn fn_0060c440(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    engine_core::typed_call!(crate::forms::FAMILY, 0x0060_1370, crate::forms::unplaced_a_006::tesnpc_deleting_destruct(e, crate::word_as(this.addr().wrapping_sub(0xdc)), crate::word_as(flags)); registers this.addr().wrapping_sub(0xdc), flags)
        .u32()
}

// Typed from 0060c450
/// Thunk: moves `this` back by 0x7c and jumps to `00608da0`, which answers a 16-bit value in
/// `AX`. The stack word is passed on unchanged.
pub fn fn_0060c450(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    typed_call!(
        crate::forms::FAMILY,
        0x0060_8da0,
        crate::forms::components::npc_data_query_mask(
            e,
            crate::word_as(this.addr().wrapping_sub(0x7c)),
            crate::word_as(argument)
        )
    )
}

// Typed from 0060c460
/// Thunk: moves `this` back by 0x90 and jumps to `00608e80` (`RET 8`, two stack words, no
/// deliberate result). The stack words are passed on unchanged.
pub fn fn_0060c460(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x0060_8e80,
        crate::forms::methods::tesnpc_invoke_mask_2(
            e,
            crate::word_as(this.addr().wrapping_sub(0x90)),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// Typed from 0060c470
/// Thunk: moves `this` back by 0x90 and jumps to `00608e00` (`RET 4`, one stack word, no
/// deliberate result). The stack word is passed on unchanged.
pub fn fn_0060c470(e: &mut Engine, this: Ptr, argument: u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x0060_8e00,
        crate::forms::methods::tesnpc_invoke_mask(
            e,
            crate::word_as(this.addr().wrapping_sub(0x90)),
            crate::word_as(argument)
        )
    );
}

// Typed from 0060c480
/// Thunk: moves `this` back by 0x7c and jumps to `00608e80` (`RET 8`, two stack words, no
/// deliberate result). The stack words are passed on unchanged.
pub fn fn_0060c480(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x0060_8e80,
        crate::forms::methods::tesnpc_invoke_mask_2(
            e,
            crate::word_as(this.addr().wrapping_sub(0x7c)),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// Typed from 0060c490
/// Thunk: moves `this` back by 0x90 and jumps to `00608da0`, which answers a 16-bit value in
/// `AX`. The stack word is passed on unchanged.
pub fn fn_0060c490(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    typed_call!(
        crate::forms::FAMILY,
        0x0060_8da0,
        crate::forms::components::npc_data_query_mask(
            e,
            crate::word_as(this.addr().wrapping_sub(0x90)),
            crate::word_as(argument)
        )
    )
}

// Typed from 0060c4a0
/// Thunk: moves `this` back by 0x7c and jumps to `00608e00` (`RET 4`, one stack word, no
/// deliberate result). The stack word is passed on unchanged.
pub fn fn_0060c4a0(e: &mut Engine, this: Ptr, argument: u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x0060_8e00,
        crate::forms::methods::tesnpc_invoke_mask(
            e,
            crate::word_as(this.addr().wrapping_sub(0x7c)),
            crate::word_as(argument)
        )
    );
}

// Typed from 0060c3c0
/// The word-copy step of a copy template (`cdecl`, six words: first, last, destination and three
/// tag words, not read). Moves `(last - first) >> 2` words (arithmetic shift) with `memmove_s`
/// when there are any, and answers the destination past them.
#[allow(clippy::too_many_arguments)] // the caller's six stack words
pub fn fn_0060c3c0(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let count = ((last.wrapping_sub(first) as i32) >> 2) as u32;
    let end = destination.wrapping_add(count.wrapping_mul(4));
    if count != 0 {
        let bytes = count.wrapping_shl(2);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_7ce3,
            crate::crt::unplaced_b_g5::checked_move(
                e,
                crate::word_as(destination),
                crate::word_as(bytes),
                crate::word_as(first),
                crate::word_as(bytes)
            )
        );
    }
    end
}

// Typed from 0060c320
/// A copy template (`cdecl`, four words: first, last, destination, a fourth word). Asks the
/// category of the first and destination iterators (`0065e750` with their addresses), unwraps last
/// and first (`0065fe40` with their addresses, last first) and copies through
/// `0060c3c0(first, last, destination, fourth, category, 0)`, answering its value.
pub fn fn_0060c320(e: &mut Engine, first: u32, last: u32, destination: u32, fourth: u32) -> u32 {
    e.with_stack(0x10, |e, frame| {
        // The argument slots the exe passes by address: first (+0), last
        // (+4), destination (+8).
        let slots = frame.addr();
        e.mem.set_u32(slots, first);
        e.mem.set_u32(slots + 4, last);
        e.mem.set_u32(slots + 8, destination);
        let category = typed_call!(
            crate::facegen::FAMILY,
            0x0065_e750,
            crate::facegen::unplaced_a_008::iterator_tag_entry(e, &args![slots + 8, slots, slots + 8]);
            words slots + 8, slots, slots + 8
        )
        .u8();
        let destination = e.mem.u32(slots + 8);
        let last_base = typed_call!(
            crate::facegen::FAMILY,
            0x0065_fe40,
            crate::facegen::vectors::unwrap(e, crate::word_as(slots + 4))
        );
        let first_base = typed_call!(
            crate::facegen::FAMILY,
            0x0065_fe40,
            crate::facegen::vectors::unwrap(e, crate::word_as(slots))
        );
        typed_call!(
            FAMILY,
            0x0060_c3c0,
            fn_0060c3c0(
                e,
                first_base,
                last_base,
                destination,
                fourth,
                u32::from(category),
                0
            )
        )
    })
}

// Typed from 0060c270
/// Forwards its first four words to `0060c320` (`cdecl`; its callers push six words, the last two
/// not read) and answers its value.
#[allow(clippy::too_many_arguments)] // the callers' six stack words
pub fn fn_0060c270(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    fourth: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x0060_c320,
        fn_0060c320(e, first, last, destination, fourth)
    )
}

// Typed from 0060c410
/// A float fill (`cdecl`, four words: the destination, the count, the address of the float, a tag
/// word not read): `count` floats copied through `FLD`/`FSTP` (a signalling NaN is quieted).
pub fn fn_0060c410(e: &mut Engine, destination: u32, count: u32, value: u32, _unused_3: u32) {
    let mut at = destination;
    let mut left = count;
    while left != 0 {
        let bits = x87_quiet_bits(e.mem.u32(value));
        e.mem.set_u32(at, bits);
        left -= 1;
        at = at.wrapping_add(4);
    }
}

// Typed from 0060c380
/// A fill template (`cdecl`, five words: the destination, the count, the value's address and two
/// tag words not read): unwraps the destination (`0065fe40` with its address) and fills through
/// `0060c410(destination, count, value, 0)`.
pub fn fn_0060c380(
    e: &mut Engine,
    destination: u32,
    count: u32,
    value: u32,
    _unused_3: u32,
    _unused_4: u32,
) {
    let base = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), destination);
        typed_call!(
            crate::facegen::FAMILY,
            0x0065_fe40,
            crate::facegen::vectors::unwrap(e, crate::word_as(slot))
        )
    });
    typed_call!(FAMILY, 0x0060_c410, fn_0060c410(e, base, count, value, 0));
}

// Typed from 0060c2e0
/// A fill entry (`cdecl`, three words: the destination, the count and the value's address). Gets a
/// tag byte (`0065fd70` with a stack byte and the destination's address) and fills through
/// `0060c380(destination, count, value, tag, 0)`.
pub fn fn_0060c2e0(e: &mut Engine, destination: u32, count: u32, value: u32) {
    let (tag, destination) = e.with_stack(8, |e, frame| {
        let slot = frame.addr();
        e.mem.set_u32(slot, destination);
        // Three words go to 0065fd70: the tag byte's address, the destination's, and the
        // zero byte pushed first (0060c2ed; it stays on the stack for 0060c380 as its fifth).
        let at = typed_call!(
            crate::facegen::FAMILY,
            0x0065_fd70,
            crate::facegen::vectors::first_word(
                e,
                crate::word_as(slot + 4),
                crate::word_as(slot),
                0u32
            )
        );
        (e.mem.u8(at), e.mem.u32(slot))
    });
    typed_call!(
        FAMILY,
        0x0060_c380,
        fn_0060c380(e, destination, count, value, u32::from(tag), 0)
    );
}

// Typed from 0060c840
/// A scalar deleting destructor (`thiscall`, `RET 4`: the flags): the body `0060f260`, then the
/// free `00401030` with bit 0. Answers `this`.
pub fn fn_0060c840(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::scripts::FAMILY,
        0x0060_f260,
        crate::scripts::quest_records::stage_cleanup(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 0060c7d0
/// `thiscall` on a quest: empties the list from `005d43c0` when there is one: each head item
/// (when not null) is deleted through `0060c840` with 1 and the head removed (`0063f7b0`), until
/// the list is empty (`008256d0`).
pub fn fn_0060c7d0(e: &mut Engine, this: Ptr) {
    let list = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(this))
    );
    if list != 0 {
        while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
            let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
            let item = e.mem.u32(at);
            if item != 0 {
                typed_call!(FAMILY, 0x0060_c840, fn_0060c840(e, Ptr::new(item), 1));
            }
            typed_call!(
                crate::sky::FAMILY,
                0x0063_f7b0,
                crate::sky::runs::pop_first_node(e, crate::word_as(list))
            );
        }
    }
}

// Typed from 0060c870
/// `thiscall` on a quest: empties the list from `005d43e0` when there is one: each head item
/// (when not null) is deleted through its vtable slot 0 with 1 and the head removed, until the
/// list is empty.
pub fn fn_0060c870(e: &mut Engine, this: Ptr) {
    let list = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43e0,
        crate::scripts::commands::fn_005d43e0(e, crate::word_as(this))
    );
    if list != 0 {
        while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
            let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
            let item = e.mem.u32(at);
            if item != 0 {
                e.vcall(item, 0, &args![1u32]);
            }
            typed_call!(
                crate::sky::FAMILY,
                0x0063_f7b0,
                crate::sky::runs::pop_first_node(e, crate::word_as(list))
            );
        }
    }
}

// Typed from 0060c8e0
/// `thiscall` on a quest, `RET 4`: a key. Walks the list from `005d43e0` (stopping at a null node
/// or an empty list) and answers the first item whose `00726070` word equals the key; the next node
/// is the node's `00726070` word. 0 when none.
pub fn fn_0060c8e0(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    let mut node = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43e0,
        crate::scripts::commands::fn_005d43e0(e, crate::word_as(this))
    );
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(at);
        if item != 0 && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item)) == key {
            return item;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    0
}

// Typed from 0060c760
/// `thiscall` on a quest: empties the quest's conditions (`005f5760`, `00680fe0`), its two lists
/// (`0060c7d0`, `0060c870`) and deletes its script locals (`pScriptLocals` +0x5c, through
/// `0041af70` with 1), clearing the pointer.
pub fn fn_0060c760(e: &mut Engine, this: Ptr) {
    let conditions = typed_call!(
        crate::forms::FAMILY,
        0x005f_5760,
        crate::forms::fields::member_address_at_54(e, crate::word_as(this))
    )
    .addr();
    typed_call!(
        crate::forms::FAMILY,
        0x0068_0fe0,
        crate::forms::conditions::clear(e, crate::word_as(conditions))
    );
    typed_call!(FAMILY, 0x0060_c7d0, fn_0060c7d0(e, this));
    typed_call!(FAMILY, 0x0060_c870, fn_0060c870(e, this));
    let locals = e.mem.u32(this.addr() + 0x5c);
    if locals != 0 {
        e.call(SCRIPT_LOCALS_DELETE, &args![locals, 1u32]);
        e.mem.set_u32(this.addr() + 0x5c, 0);
    }
}

// Typed from 0060c660
/// `TESQuest`'s destructor body (`thiscall`, no stack words): the four vtables, `0060c760`, then
/// the members and bases from the last: the editor ID (+0x64), the conditions (+0x54), the
/// objective and stage lists (+0x4c, +0x44), `TESFullName` (+0x30), `TESIcon` (+0x24) and
/// `TESForm`.
pub fn fn_0060c660(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, TES_QUEST_VTABLE);
    e.mem.set_u32(t + 0x18, SCRIPTABLE_FORM_VTABLE);
    e.mem.set_u32(t + 0x24, ICON_VTABLE);
    e.mem.set_u32(t + 0x30, FULL_NAME_VTABLE);
    typed_call!(FAMILY, 0x0060_c760, fn_0060c760(e, this));
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(t + EDITOR_ID))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0068_08b0,
        crate::forms::conditions::destruct(e, crate::word_as(t + CONDITIONS))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(t + LIST_OBJECTIVES))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(t + LIST_STAGES))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0059_1300,
        crate::forms::fallout_shared::destruct_music_component(e, crate::word_as(t + 0x30))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_2c40,
        crate::dispatch::forward::forward_texture_destruct(e, crate::word_as(t + 0x24))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 0060c630
/// `TESQuest`'s scalar deleting destructor (`thiscall`, `RET 4`: the flags): `0060c660`, then the
/// free `00401030` with bit 0. Answers `this`.
pub fn fn_0060c630(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0060_c660, fn_0060c660(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 0060c5f0
/// `thiscall` on a quest: the editor ID's text (+0x64, asked twice), or `""` when it has none.
pub fn fn_0060c5f0(e: &mut Engine, this: Ptr) -> u32 {
    let id = this.addr() + EDITOR_ID;
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, id)) != 0 {
        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, id))
    } else {
        EMPTY_TEXT
    }
}

// Typed from 0060ca30
/// `thiscall` on a quest, `RET 4`: a byte. A set byte on a quest without bit 1 of the flags (+0x3c)
/// sets it, flags the change (vtable slot `+0x48` with 2), counts statistic 0 and shows the quest's
/// name; a clear byte on a quest with it clears it, flags the change and runs `0060cad0(0)`.
pub fn fn_0060ca30(e: &mut Engine, this: Ptr, on: u8) {
    let at = this.addr() + DATA;
    if on != 0 && e.mem.u8(at) & 2 == 0 {
        let flags = e.mem.u8(at) | 2;
        e.mem.set_u8(at, flags);
        e.vcall(this.addr(), ADD_CHANGE_SLOT, &args![CHANGE_QUEST_FLAGS]);
        typed_call!(
            crate::forms::FAMILY,
            0x004d_5c60,
            crate::forms::operations::misc_stat_manager_increment(e, crate::word_as(0u32))
        );
        e.call(SHOW_QUEST_NAME, &args![this]);
    } else if on == 0 && e.mem.u8(at) & 2 != 0 {
        let flags = e.mem.u8(at) & 0xfd;
        e.mem.set_u8(at, flags);
        e.vcall(this.addr(), ADD_CHANGE_SLOT, &args![CHANGE_QUEST_FLAGS]);
        typed_call!(FAMILY, 0x0060_cad0, fn_0060cad0(e, 0));
    }
}

// Typed from 0060cad0
/// Lowers a miscellaneous stat by one (`cdecl`: the stat): `MiscStatManager::ModVal(stat, -1)`
/// (`004d5e10`, `cdecl`).
pub fn fn_0060cad0(e: &mut Engine, stat: u32) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_5e10,
        crate::forms::record_values::misc_stat_manager_mod_val(
            e,
            crate::word_as(stat),
            crate::word_as(0xffff_ffffu32)
        )
    );
}

// Typed from 0060c120
/// An `NiTArray<NiPointer<..>>` store at an index (`thiscall`, `RET 8`: the index and the address
/// of the `NiPointer` to store). On first use it makes the static null pointer (`011cb7dc`, guard
/// bit 0 of `011cb7e0`, `00633c90` with 0, its destructor given to `_atexit`). Past the used size
/// (+0xa) the size becomes `index + 1` and a non-null new pointer counts one more (+0xc); within it
/// a non-null new pointer over a null old one counts one more, a null new one over a non-null old
/// one one less. Then the slot (`+4` block) is assigned (`006e5cc0`).
pub fn fn_0060c120(e: &mut Engine, this: Ptr, index: u32, pointer: u32) {
    let t = this.addr();
    let guard = e.global::<u32>(STATIC_GUARD);
    if guard & 1 == 0 {
        e.set_global::<u32>(STATIC_GUARD, guard | 1);
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(STATIC_NULL_POINTER),
                engine_core::Ptr::new(0)
            )
        );
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_658f,
            crate::crt::runtime::atexit(e, crate::word_as(STATIC_NULL_DESTRUCT))
        );
    }
    let slot = |e: &Engine| e.mem.u32(t + 4).wrapping_add(index.wrapping_mul(4));
    if index >= u32::from(e.mem.u16(t + 0xa)) {
        e.mem.set_u16(t + 0xa, low_u16(index.wrapping_add(1)));
        if engine_core::typed_call!(
            crate::env::FAMILY,
            0x0063_1820,
            crate::env::water_listener::first_words_differ(
                e,
                Ptr::new(pointer),
                Ptr::new(STATIC_NULL_POINTER)
            )
        ) & 0xff
            != 0
        {
            let count = e.mem.u16(t + 0xc).wrapping_add(1);
            e.mem.set_u16(t + 0xc, count);
        }
    } else if engine_core::typed_call!(
        crate::env::FAMILY,
        0x0063_1820,
        crate::env::water_listener::first_words_differ(
            e,
            Ptr::new(pointer),
            Ptr::new(STATIC_NULL_POINTER)
        )
    ) & 0xff
        != 0
    {
        let at = slot(e);
        if typed_call!(
            crate::scene::FAMILY,
            0x004b_0460,
            crate::scene::containers::pointer_equals(
                e,
                crate::word_as(at),
                crate::word_as(STATIC_NULL_POINTER)
            )
        ) {
            let count = e.mem.u16(t + 0xc).wrapping_add(1);
            e.mem.set_u16(t + 0xc, count);
        }
    } else {
        let at = slot(e);
        if engine_core::typed_call!(
            crate::env::FAMILY,
            0x0063_1820,
            crate::env::water_listener::first_words_differ(
                e,
                Ptr::new(at),
                Ptr::new(STATIC_NULL_POINTER)
            )
        ) & 0xff
            != 0
        {
            let count = e.mem.u16(t + 0xc).wrapping_sub(1);
            e.mem.set_u16(t + 0xc, count);
        }
    }
    let at = slot(e);
    typed_call!(
        crate::ai::FAMILY,
        0x006e_5cc0,
        crate::ai::movement::ni_pointer_assign(e, crate::word_as(at), crate::word_as(pointer))
    );
}

// Typed from 0060c290
/// Copies the pointers `[first, last)` so that they end at `destination` (`cdecl`): the count is
/// `(last - first) >> 2` (signed), the start `destination - 4 * count`; when the count is above 0
/// the words move with `memmove_s(start, 4 * count, first, 4 * count)`. Answers the start.
pub fn fn_0060c290(e: &mut Engine, first: u32, last: u32, destination: u32) -> u32 {
    let count = (last.wrapping_sub(first) as i32) >> 2;
    let bytes = (count as u32).wrapping_shl(2);
    let start = destination.wrapping_sub(bytes);
    if count > 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_7ce3,
            crate::crt::unplaced_b_g5::checked_move(
                e,
                crate::word_as(start),
                crate::word_as(bytes),
                crate::word_as(first),
                crate::word_as(bytes)
            )
        );
    }
    start
}

// Typed from 0060c950
/// Hands each objective of the quest a state (`RET 4`: a word it never reads): for each item of the
/// list `005d43e0` gives, up to an empty slot, `005ec5d0` on the item with 3 when `005a5e70`
/// answers true for it and 2 otherwise.
pub fn fn_0060c950(e: &mut Engine, this: Ptr<TESQuest>, _unused_1: u32) {
    let mut node = typed_call!(FAMILY, 0x005d_43e0, commands::fn_005d43e0(e, this.addr()));
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let objective = e.mem.u32(slot);
        let state = if e.call(0x005a_5e70, &args![objective]).bool() {
            3u32
        } else {
            2
        };
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let objective = e.mem.u32(slot);
        typed_call!(
            crate::forms::FAMILY,
            0x005e_c5d0,
            crate::forms::operations::player_character_update_quest_test(
                e,
                crate::word_as(objective),
                crate::word_as(state)
            )
        );
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 0060bef0
/// An `NiTArray` of `NiPointer`s resized to `max_size` (`thiscall`, `RET 4`): nothing when it is
/// already `m_usMaxSize`. When the new capacity is below `m_usSize`, each slot from `max_size` up
/// to `m_usSize` that is not null (compared with a null `NiPointer` temporary, `00631820`) is
/// cleared (assigned a null temporary, `006e5cc0`) and `m_usESize` drops by 1; then `m_usSize =
/// max_size`. `m_usMaxSize` takes the new capacity; for 0 the element pointer becomes null,
/// otherwise a new array of that many is allocated (`005e0ba0`), the old slots `0..m_usSize` are
/// assigned into it (`006e5cc0`) and the slots `m_usSize..m_usMaxSize` are assigned a null
/// temporary. The old array is freed (`004b0220`).
pub fn fn_0060bef0(e: &mut Engine, this: Ptr<NiTArray>, max_size: u32) {
    if max_size == u32::from(e.get(this, NiTArray::m_usMaxSize)) {
        return;
    }
    let slot = |e: &Engine, index: u16| {
        e.get(this, NiTArray::m_pBase)
            .wrapping_add(u32::from(index).wrapping_mul(4))
    };
    if max_size < u32::from(e.get(this, NiTArray::m_usSize)) {
        let mut index = low_u16(max_size);
        while index < e.get(this, NiTArray::m_usSize) {
            let occupied = with_null_ni_pointer(e, |e, null| {
                let at = slot(e, index);
                engine_core::typed_call!(
                    crate::env::FAMILY,
                    0x0063_1820,
                    crate::env::water_listener::first_words_differ(e, Ptr::new(at), Ptr::new(null))
                ) & 0xff
                    != 0
            });
            if occupied {
                with_null_ni_pointer(e, |e, null| {
                    let at = slot(e, index);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x006e_5cc0,
                        crate::ai::movement::ni_pointer_assign(
                            e,
                            crate::word_as(at),
                            crate::word_as(null)
                        )
                    );
                });
                let filled = e.get(this, NiTArray::m_usESize);
                e.set(this, NiTArray::m_usESize, filled.wrapping_sub(1));
            }
            index = index.wrapping_add(1);
        }
        e.set(this, NiTArray::m_usSize, low_u16(max_size));
    }
    let old = e.get(this, NiTArray::m_pBase);
    e.set(this, NiTArray::m_usMaxSize, low_u16(max_size));
    if max_size == 0 {
        e.set(this, NiTArray::m_pBase, 0);
    } else {
        let count = u32::from(e.get(this, NiTArray::m_usMaxSize));
        let new = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x005e_0ba0,
            crate::cell_refs::biped_anim::fn_005e0ba0(e, crate::word_as(count))
        )
        .addr();
        e.set(this, NiTArray::m_pBase, new);
        let mut index: u16 = 0;
        while index < e.get(this, NiTArray::m_usSize) {
            let from = old.wrapping_add(u32::from(index).wrapping_mul(4));
            let at = slot(e, index);
            typed_call!(
                crate::ai::FAMILY,
                0x006e_5cc0,
                crate::ai::movement::ni_pointer_assign(e, crate::word_as(at), crate::word_as(from))
            );
            index = index.wrapping_add(1);
        }
        let mut index = e.get(this, NiTArray::m_usSize);
        while index < e.get(this, NiTArray::m_usMaxSize) {
            with_null_ni_pointer(e, |e, null| {
                let at = slot(e, index);
                typed_call!(
                    crate::ai::FAMILY,
                    0x006e_5cc0,
                    crate::ai::movement::ni_pointer_assign(
                        e,
                        crate::word_as(at),
                        crate::word_as(null)
                    )
                );
            });
            index = index.wrapping_add(1);
        }
    }
    typed_call!(
        crate::garbage::FAMILY,
        0x004b_0220,
        crate::garbage::collector::fn_004b0220(e, crate::word_as(old))
    );
}
