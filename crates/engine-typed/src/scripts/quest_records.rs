//! The quest records' small members: a stage's two-byte data and item list, a stage item's
//! clean-up and deleting destructor, and a quest target's constructor and destructor.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The item list of a stage (`00717e50`, `this + 4`).
const STAGE_ITEM_LIST: u32 = 0x0071_7e50;
/// The quest stage item's destructor fields: the log date (+0x68), the result script (+0xc) and
/// the conditions (+4).
const LOG_DATE: u32 = 0x68;
const RESULT_SCRIPT: u32 = 0xc;
const CONDITIONS: u32 = 4;
/// A global word cleared first (`011cb86c`) and a global string emptied next
/// (`011cb8a0`, through `004037f0`).
const CLEARED_WORD: u32 = 0x011c_b86c;
const EMPTIED_STRING: u32 = 0x011c_b8a0;
/// The embedded `Script`'s destructor (`005aa1a0`) and the condition list's (`006808b0`).
const SCRIPT_DESTRUCT: u32 = 0x005a_a1a0;

// Typed from 0060f240
/// Zeroes the two bytes at `this` and `this + 1` and returns `this`.
pub fn stage_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u8(this.addr(), 0);
    e.mem.set_u8(this.addr() + 1, 0);
    this
}

// Typed from 0060f260
/// Destructor-shaped clean-up: the stage's item list ([`stage_clear_item_list`]) on `this`, then
/// `0046ffb0` on the member at `this + 4`.
pub fn stage_cleanup(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0060_f3a0, stage_clear_item_list(e, this));
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this.addr() + 4))
    );
}

// Typed from 0060f2c0
pub fn stage_find_item(e: &mut Engine, this: Ptr, value: u8) -> u32 {
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(this))
    );
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        if item != 0
            && u32::from(typed_call!(
                crate::scripts::FAMILY,
                0x005d_c980,
                crate::scripts::fields::tesscriptfunctions_read_u8_at_64(e, crate::word_as(item))
            )) & 0xff
                == u32::from(value)
        {
            return item;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    0
}

// Typed from 0060f3a0
/// Empties the item list of `this` (a quest stage; the list is fetched once through
/// `00717e50`): while the list is non-null and not empty (`008256d0`), deletes its first item
/// when there is one ([`stage_item_deleting_destructor`] with 1) and removes the first node
/// (`0063f7b0`).
pub fn stage_clear_item_list(e: &mut Engine, this: Ptr) {
    let list = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(this))
    );
    if list == 0 {
        return;
    }
    while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        let item = e.mem.u32(slot);
        if item != 0 {
            typed_call!(
                FAMILY,
                0x0060_f410,
                stage_item_deleting_destructor(e, Ptr::new(item), 1)
            );
        }
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
    }
}

// Typed from 0060f410
/// The quest stage item's scalar deleting destructor: runs the destructor body
/// ([`stage_item_destructor`]) and frees the item (`operator delete`) when bit 0 of `flags` is
/// set. Returns `this`.
pub fn stage_item_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0060_f5f0, stage_item_destructor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 0060f5f0
/// The destructor body of a quest stage item: clears the global word at `011cb86c`, empties the
/// global string at `011cb8a0` (`004037f0` with a null text and 0), deletes the log date (+0x68)
/// when there is one (`007b3fa0` with 1), then destroys the embedded script (+0xc) and the
/// condition list (+4).
pub fn stage_item_destructor(e: &mut Engine, this: Ptr) {
    e.set_global::<u32>(CLEARED_WORD, 0);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(EMPTIED_STRING),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    let log_date = e.mem.u32(this.addr() + LOG_DATE);
    if log_date != 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x007b_3fa0,
            crate::interface::methods::racesexmenu_destruct_2(e, crate::word_as(log_date), 1u32)
        );
    }
    e.call(SCRIPT_DESTRUCT, &args![this.addr() + RESULT_SCRIPT]);
    typed_call!(
        crate::forms::FAMILY,
        0x0068_08b0,
        crate::forms::conditions::destruct(e, crate::word_as(this.addr() + CONDITIONS))
    );
}

// Typed from 0060ff70
/// Constructor of a `TESQuestTarget` (0x48 bytes): constructs the conditions (+4) and the target
/// path (+0x10), clears the target reference (+0xc) and the flags byte (+0). Returns `this`.
pub fn quest_target_construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::forms::FAMILY,
        0x0068_0890,
        crate::forms::conditions::construct(e, crate::word_as(this.addr() + 4))
    );
    typed_call!(
        crate::pathing::FAMILY,
        0x006f_48b0,
        crate::pathing::teleport::teleport_path_new(e, crate::word_as(this.addr() + 0x10))
    );
    e.mem.set_u32(this.addr() + 0xc, 0);
    e.mem.set_u8(this.addr(), 0);
    this
}

// Typed from 0060ffe0
/// Destructor of a `TESQuestTarget`: destroys the target path (+0x10, `006f4930`) and then the
/// conditions (+4, `006808b0`).
pub fn quest_target_destructor(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::pathing::FAMILY,
        0x006f_4930,
        crate::pathing::teleport::teleport_path_dtor(e, crate::word_as(this.addr() + 0x10))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0068_08b0,
        crate::forms::conditions::destruct(e, crate::word_as(this.addr() + 4))
    );
}

/// The target's fields: the flags byte (+0), the target reference (+0xc) and the conditions (+4).
const TARGET_FLAGS: u32 = 0;
const TARGET_REFERENCE: u32 = 0xc;
/// The `QSTA` chunk tag, as the little-endian word the file reader returns.
const CHUNK_QSTA: u32 = 0x4154_5351;
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The RTTI type descriptors of `TESForm` and `TESObjectREFR`.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
/// The editor ID slot of a form's vtable, the warning printer and its formats.
const SLOT_EDITOR_ID: u32 = 0x130;
const WARNING: u32 = 0x005b_5e40;
const MSG_REFERENCE_NOT_FOUND: u32 = 0x0104_aff0;
const MSG_NO_REFERENCE: u32 = 0x0104_afb4;
/// `00717e50`: the target's condition list; `00680a20`: `TESCondition::InitItem`.
const CONDITIONS_OF: u32 = 0x0071_7e50;

// Typed from 00610040
pub fn quest_target_init_item(e: &mut Engine, this: Ptr, quest: Ptr) {
    let reference = e.mem.u32(this.addr() + TARGET_REFERENCE);
    if reference == 0 {
        let editor_id = e.vcall(quest.addr(), SLOT_EDITOR_ID, &args![]).u32();
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, quest));
        e.call(WARNING, &args![MSG_NO_REFERENCE, form_id, editor_id]);
    } else {
        e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), reference);
            let file = typed_call!(
                crate::forms::FAMILY,
                0x0048_4e60,
                crate::forms::tesform::get_file(
                    e,
                    crate::word_as(quest),
                    crate::word_as(0xffff_ffffu32)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0048_5d50,
                crate::forms::tesform::add_compile_index(
                    e,
                    crate::word_as(cell),
                    crate::word_as(file)
                )
            );
            let form_id = e.mem.u32(cell.addr());
            let form = typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
            );
            let found = e
                .call(
                    DYNAMIC_CAST,
                    &args![form, 0u32, TYPE_TES_FORM, TYPE_TES_OBJECT_REFR, 0u32],
                )
                .u32();
            e.mem.set_u32(this.addr() + TARGET_REFERENCE, found);
            if e.mem.u32(this.addr() + TARGET_REFERENCE) == 0 {
                let editor_id = e.vcall(quest.addr(), SLOT_EDITOR_ID, &args![]).u32();
                let quest_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, quest));
                let form_id = e.mem.u32(cell.addr());
                e.call(
                    WARNING,
                    &args![MSG_REFERENCE_NOT_FOUND, form_id, quest_id, editor_id],
                );
            }
        });
    }
    if engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(this))
    ) != 0
    {
        let conditions = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, crate::word_as(this))
        );
        typed_call!(
            crate::scripts::FAMILY,
            0x0068_0a20,
            crate::scripts::condition::condition_init_item(
                e,
                crate::word_as(conditions),
                crate::word_as(quest)
            )
        );
    }
}

// Typed from 00610120
/// The target's chunk loader: with a file whose current chunk is `QSTA`, reads it into a zeroed
/// 8-byte buffer (swapped by `00503210` when the reader swaps) and takes the target
/// reference's form ID from its first word and the flags from its fifth byte. Anything else is
/// ignored.
pub fn quest_target_load(e: &mut Engine, this: Ptr, file: Ptr) {
    if file.is_null()
        || typed_call!(
            crate::forms::FAMILY,
            0x0047_26b0,
            crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
        ) != CHUNK_QSTA
    {
        return;
    }
    e.with_stack(8, |e, buffer| {
        typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(e, crate::word_as(buffer), crate::word_as(0u32), 8u32)
        );
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(buffer), crate::word_as(0u32)); registers file, buffer, 0u32);
        if (typed_call!(
            crate::forms::FAMILY,
            0x0040_1680,
            crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(file))
        ) != 0)
        {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0050_3210, crate::forms::unplaced_a_004::ammo_swap_data(e, crate::word_as(buffer)));
        }
        let reference = e.mem.u32(buffer.addr());
        e.mem.set_u32(this.addr() + TARGET_REFERENCE, reference);
        let flags = e.mem.u8(buffer.addr() + 4);
        e.mem.set_u8(this.addr() + TARGET_FLAGS, flags);
    });
}

// Typed from 00610190
/// Bit 0 of the target's flags byte.
pub fn quest_target_flag_bit_0(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr() + TARGET_FLAGS) & 1 != 0
}

// Typed from 006101b0
pub fn quest_target_get_reference(e: &mut Engine, this: Ptr, follow: u8) -> Ptr {
    let mut reference = e.mem.u32(this.addr() + TARGET_REFERENCE);
    if reference != 0
        && typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, reference))
        && follow != 0
    {
        let extra = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(reference)
            )
        );
        let pointed = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_c8d0,
            crate::extra_data::cell_data::reference_pointer(e, crate::word_as(extra))
        );
        if pointed != 0 {
            reference = pointed;
        }
    }
    Ptr::new(reference)
}
