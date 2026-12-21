use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `BGSNote` (Xbox PDB) on PC (`TESForm` is 0x10 smaller there, so every
    /// field sits 0x10 lower; the PC code reads these offsets), 0x80 bytes.
    pub struct BGSNote: 0x80 {
        /// The union `pNoteSound` / `pNoteText` / `pNoteImage` / `pNoteTopic`
        /// (Xbox PDB), chosen by `cType`.
        0x6C pNoteData: u32,
        /// `pSpeaker` (Xbox PDB): `TESActorBase *`.
        0x70 pSpeaker: u32,
        /// `OwnerQuests` (Xbox PDB): a `BSSimpleList<TESQuest *>`.
        0x74 OwnerQuests: Inline<engine_core::types::BSSimpleList>,
        /// `cType` (Xbox PDB).
        0x7C cType: u8,
        /// `bHasBeenRead` (Xbox PDB).
        0x7D bHasBeenRead: u8,
    }
}

/// `00401000` / `00401030`: allocate / free (`cdecl`).
const ALLOCATE: u32 = 0x0040_1000;
const FREE: u32 = 0x0040_1030;
/// `004f29c0` (`thiscall`, `RET 4`): the deleting destructor of a type-2
/// note's data.
const NOTE_DATA_DELETE: u32 = 0x004f_29c0;
/// The constructors of a type-1 note's data (`00482c50`, 8 bytes) and a
/// type-2 note's (`0048e270`, 12 bytes).
const DESCRIPTION_CONSTRUCT: u32 = 0x0048_2c50;
const TEXTURE_CONSTRUCT: u32 = 0x0048_e270;
/// `004013e0` (`thiscall`): a `bool` that makes `InitItem` do nothing.
const FORM_SKIPS_INIT: u32 = 0x0040_13e0;
/// `00484ab0` (`thiscall`, `RET 4`).
const FORM_SET_FLAG: u32 = 0x0048_4ab0;
/// `TESForm::GetFile` (`00484e60`, `RET 4`).
const GET_FILE: u32 = 0x0048_4e60;
/// `TESForm::AddCompileIndex` (`00485d50`, `cdecl`: the id's address, the
/// file).
const ADD_COMPILE_INDEX: u32 = 0x0048_5d50;
/// `004839c0` (`cdecl`, one word): the form of a form id.
const LOOKUP_FORM: u32 = 0x0048_39c0;
/// `__RTDynamicCast` (`00ec43fb`, `cdecl`, five words), its source type
/// descriptor and the targets `InitItem` casts to (quest, sound, topic,
/// actor base by the warnings that follow each).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const CAST_SOURCE_TYPE: u32 = 0x0118_3028;
const CAST_QUEST_TYPE: u32 = 0x0118_6500;
const CAST_SOUND_TYPE: u32 = 0x0118_32fc;
const CAST_TOPIC_TYPE: u32 = 0x0118_4720;
const CAST_ACTOR_BASE_TYPE: u32 = 0x0118_46e8;
/// The form vtable slot (byte offset) whose answer the warnings print as
/// `%s`.
const NAME_SLOT: u32 = 0x130;
/// `005b5e40` (`cdecl`, variable): prints a warning; the four formats
/// "MASTERFILE: Unable to find owner quest / sound / topic / actor base
/// (%08X) for Note '%s' (%08X)." (`01046ac0`, `01046a7c`, `01046a3c`,
/// `010469f8`).
const PRINT_WARNING: u32 = 0x005b_5e40;
const MISSING_QUEST_FORMAT: u32 = 0x0104_6ac0;
const MISSING_SOUND_FORMAT: u32 = 0x0104_6a7c;
const MISSING_TOPIC_FORMAT: u32 = 0x0104_6a3c;
const MISSING_ACTOR_BASE_FORMAT: u32 = 0x0104_69f8;
const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
const NODE_SET_ITEM: u32 = 0x0072_6c60;
const LIST_REMOVE_AFTER: u32 = 0x0090_5330;
/// `005e9130` (`RET 4`): sets a type-0 note's sound.
const NOTE_SET_SOUND: u32 = 0x005e_9130;
/// `BGSPickupPutdownSounds::InitItem` (`0047b6a0`, `RET 4`).
const SOUNDS_INIT_ITEM: u32 = 0x0047_b6a0;

// Typed from 005e8f90
/// Unnamed in the engine map: sets the note's type (`RET 4`). Nothing when it
/// equals `cType` (sign-extended). Otherwise the old data is released (type
/// 1 freed, type 2 deleted with `004f29c0` when there is one; both cleared),
/// the type byte is stored, and a type-1 note gets a new 8-byte description
/// (`00482c50`), a type-2 note a new 12-byte texture (`0048e270`), null
/// when the allocation failed.
pub fn fn_005e8f90(e: &mut Engine, this: Ptr<BGSNote>, note_type: u32) {
    if note_type == i32::from(e.get(this, BGSNote::cType) as i8) as u32 {
        return;
    }
    match e.get(this, BGSNote::cType) {
        1 => {
            let data = e.get(this, BGSNote::pNoteData);
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(data))
            );
            e.set(this, BGSNote::pNoteData, 0);
        }
        2 => {
            let data = e.get(this, BGSNote::pNoteData);
            if data != 0 {
                typed_call!(
                    crate::forms::FAMILY,
                    0x004f_29c0,
                    crate::forms::region::delete_texture(
                        e,
                        crate::word_as(data),
                        crate::word_as(1u32)
                    )
                );
            }
            e.set(this, BGSNote::pNoteData, 0);
        }
        _ => {}
    }
    e.set(this, BGSNote::cType, note_type as u8);
    let (size, construct) = match e.get(this, BGSNote::cType) {
        1 => (8u32, DESCRIPTION_CONSTRUCT),
        2 => (0xc, TEXTURE_CONSTRUCT),
        _ => return,
    };
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .into_ret()
    .u32();
    let data = if block != 0 {
        e.call(construct, &args![block]).u32()
    } else {
        0
    };
    e.set(this, BGSNote::pNoteData, data);
}

/// Resolves a form id with the note's file's compile index (`00484e60` with
/// -1, `00485d50` on a stack copy), looks it up (`004839c0`) and casts it to
/// `target` (`00ec43fb`). Answers the cast and the id as adjusted.
fn resolve(e: &mut Engine, this: Ptr<BGSNote>, id: u32, target: u32) -> (u32, u32) {
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), id);
        let file = typed_call!(
            crate::forms::FAMILY,
            0x0048_4e60,
            crate::forms::tesform::get_file(
                e,
                crate::word_as(this),
                crate::word_as(0xffff_ffffu32)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5d50,
            crate::forms::tesform::add_compile_index(
                e,
                crate::word_as(local),
                crate::word_as(file)
            )
        );
        let id = e.mem.u32(local.addr());
        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        )
        .into_ret()
        .u32();
        let cast = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                crate::word_as(0u32),
                crate::word_as(CAST_SOURCE_TYPE),
                crate::word_as(target),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        (cast, id)
    })
}

/// The warning for an id that did not resolve: the format, the id, the
/// note's name (vtable `+0x130`) and its form id (`0084e3a0`, called first).
fn warn_missing(e: &mut Engine, this: Ptr<BGSNote>, format: u32, id: u32) {
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let name = e.vcall(this.addr(), NAME_SLOT, &args![]).u32();
    e.call(PRINT_WARNING, &args![format, id, name, form_id]);
}

// Typed from 005e8900
/// `BGSNote::InitItem` (engine map name): unless `004013e0` answers true,
/// resolves the form ids read by the load. Each owner quest in
/// `OwnerQuests` is cast to a quest; a found one replaces the id in its node
/// (`00726c60`), a missing one is warned about and removed (after the
/// previous node, `00905330`, or as the head, `0063f7b0`). A type-0 note's
/// sound (`005e9130`), a type-3 note's topic (`005e9270`) and speaker
/// (`005e92d0`) are set to their resolved forms (null when missing, with a
/// warning). Then the pickup/putdown sounds' `InitItem` (`0047b6a0`) and
/// `00484ab0` with 1.
pub fn bgs_note_init_item(e: &mut Engine, this: Ptr<BGSNote>) {
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
    {
        return;
    }
    let mut node = this.addr().wrapping_add(0x74);
    let mut previous = 0;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item_address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let id = e.mem.u32(item_address);
        let (quest, id) = resolve(e, this, id, CAST_QUEST_TYPE);
        if quest != 0 {
            e.with_stack(4, |e, local| {
                e.mem.set_u32(local.addr(), quest);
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
            previous = node;
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        } else {
            warn_missing(e, this, MISSING_QUEST_FORMAT, id);
            if previous != 0 {
                let item_address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5330,
                    crate::ai::combat_behavior::remove_list_item_by_pointer(
                        e,
                        crate::word_as(previous),
                        crate::word_as(item_address)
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
        }
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x005e_9100,
        crate::forms::components::bgsnote_query(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        != 0
    {
        let id = typed_call!(
            crate::forms::FAMILY,
            0x005e_9100,
            crate::forms::components::bgsnote_query(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let (sound, id) = resolve(e, this, id, CAST_SOUND_TYPE);
        typed_call!(
            crate::forms::FAMILY,
            0x005e_9130,
            crate::forms::operations::bgsnote_update_p_note_data(
                e,
                crate::word_as(this),
                crate::word_as(sound)
            )
        );
        if sound == 0 {
            warn_missing(e, this, MISSING_SOUND_FORMAT, id);
        }
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x005e_9240,
        crate::forms::components::bgsnote_query_argument_2(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        != 0
    {
        let id = typed_call!(
            crate::forms::FAMILY,
            0x005e_9240,
            crate::forms::components::bgsnote_query_argument_2(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let (topic, id) = resolve(e, this, id, CAST_TOPIC_TYPE);
        typed_call!(
            crate::forms::FAMILY,
            0x005e_9270,
            crate::forms::operations::bgsnote_update_limit(
                e,
                crate::word_as(this),
                crate::word_as(topic)
            )
        );
        if topic == 0 {
            warn_missing(e, this, MISSING_TOPIC_FORMAT, id);
        }
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x005e_92a0,
        crate::forms::operations::bgs_note_get_note_speaker(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        != 0
    {
        let id = typed_call!(
            crate::forms::FAMILY,
            0x005e_92a0,
            crate::forms::operations::bgs_note_get_note_speaker(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let (speaker, id) = resolve(e, this, id, CAST_ACTOR_BASE_TYPE);
        typed_call!(
            crate::forms::FAMILY,
            0x005e_92d0,
            crate::forms::operations::bgsnote_update_limit_2(
                e,
                crate::word_as(this),
                crate::word_as(speaker)
            )
        );
        if speaker == 0 {
            warn_missing(e, this, MISSING_ACTOR_BASE_FORMAT, id);
        }
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0047_b6a0,
        crate::forms::bgspickupputdownsounds::bgs_pickup_putdown_sounds_init_item(
            e,
            crate::word_as(this.addr().wrapping_add(0x60)),
            crate::word_as(this)
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), crate::word_as(1u32))
    );
}

/// `BGSNote`'s RTTI type descriptor (`.?AVBGSNote@@`), the target of the
/// `CopyFrom`/`Compare` casts (source: `TESForm`, [`CAST_SOURCE_TYPE`]).
const TYPE_NOTE: u32 = 0x0118_640c;
/// `004fadc0`: the address of a note's owner-quest list (`ECX` = the note).
const OWNER_QUESTS_OF: u32 = 0x004f_adc0;
/// The player (`PlayerCharacter *`, `011dea3c`).
const PLAYER: u32 = 0x011d_ea3c;

// Typed from 005e8d60
/// Unnamed in the engine map (`RET 4`), whether `other` differs: true
/// when it is not a note, its components differ (`00485270`), its type
/// differs, its data differs by this note's type (0: the sound; 1 and 2:
/// only one has data, or this one's slot 3 (+0xC) with the other's is
/// true; 3: the topic, then the speaker), its owner-quest count differs
/// (`005ae380` of `004fadc0`, this note's first) or one of this note's
/// owner quests is not in its list (`005f65d0` with a stack copy).
pub fn fn_005e8d60(e: &mut Engine, this: Ptr<BGSNote>, other: u32) -> bool {
    let cast = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            crate::word_as(0u32),
            crate::word_as(CAST_SOURCE_TYPE),
            crate::word_as(TYPE_NOTE),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    if cast == 0 {
        return true;
    }
    let theirs: Ptr<BGSNote> = Ptr::new(cast);
    if typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(cast)
        )
    )
    .into_ret()
    .bool()
    {
        return true;
    }
    let their_type = i32::from(e.get(theirs, BGSNote::cType) as i8);
    let my_type = i32::from(e.get(this, BGSNote::cType) as i8);
    if their_type != my_type {
        return true;
    }
    match my_type {
        0 => {
            if typed_call!(
                crate::forms::FAMILY,
                0x005e_9100,
                crate::forms::components::bgsnote_query(e, crate::word_as(this))
            )
            .into_ret()
            .u32()
                != typed_call!(
                    crate::forms::FAMILY,
                    0x005e_9100,
                    crate::forms::components::bgsnote_query(e, crate::word_as(theirs))
                )
                .into_ret()
                .u32()
            {
                return true;
            }
        }
        1 | 2 => {
            let getter: fn(&mut Engine, Ptr<BGSNote>) -> u32 = if my_type == 1 {
                |e, note| crate::forms::components::bgsnote_query_2(e, note.cast())
            } else {
                |e, note| crate::forms::components::bgsnote_query_argument(e, note.cast())
            };
            let mine = getter(e, this);
            let other_data = getter(e, theirs);
            if mine != 0 && other_data != 0 {
                if e.vcall(mine, 0xc, &args![other_data]).bool() {
                    return true;
                }
            } else if mine != 0 || other_data != 0 {
                return true;
            }
        }
        3 => {
            if typed_call!(
                crate::forms::FAMILY,
                0x005e_9240,
                crate::forms::components::bgsnote_query_argument_2(e, crate::word_as(this))
            )
            .into_ret()
            .u32()
                != typed_call!(
                    crate::forms::FAMILY,
                    0x005e_9240,
                    crate::forms::components::bgsnote_query_argument_2(e, crate::word_as(theirs))
                )
                .into_ret()
                .u32()
            {
                return true;
            }
            if typed_call!(
                crate::forms::FAMILY,
                0x005e_92a0,
                crate::forms::operations::bgs_note_get_note_speaker(e, crate::word_as(this))
            )
            .into_ret()
            .u32()
                != typed_call!(
                    crate::forms::FAMILY,
                    0x005e_92a0,
                    crate::forms::operations::bgs_note_get_note_speaker(e, crate::word_as(theirs))
                )
                .into_ret()
                .u32()
            {
                return true;
            }
        }
        _ => {}
    }
    let list = typed_call!(
        crate::forms::FAMILY,
        0x004f_adc0,
        crate::forms::bgs_explosion::data_block(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let my_count = typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(list))
    )
    .into_ret()
    .u32();
    let list = typed_call!(
        crate::forms::FAMILY,
        0x004f_adc0,
        crate::forms::bgs_explosion::data_block(e, crate::word_as(theirs))
    )
    .into_ret()
    .u32();
    if my_count
        != typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(list))
        )
        .into_ret()
        .u32()
    {
        return true;
    }
    let mut node = typed_call!(
        crate::forms::FAMILY,
        0x004f_adc0,
        crate::forms::bgs_explosion::data_block(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let quest = e.mem.u32(item);
        let found = e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), quest);
            let list = typed_call!(
                crate::forms::FAMILY,
                0x004f_adc0,
                crate::forms::bgs_explosion::data_block(e, crate::word_as(theirs))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::forms::FAMILY,
                0x005f_65d0,
                crate::forms::record_values::get_offset(
                    e,
                    crate::word_as(list),
                    crate::word_as(local)
                )
            )
            .into_ret()
            .bool()
        });
        if !found {
            return true;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    false
}

// Typed from 005e9300
/// Unnamed in the engine map (`RET 4`), sets `bHasBeenRead`: nothing when
/// it already equals `read`; otherwise stores it and calls the form's slot
/// 18 (+0x48) when set or slot 19 (+0x4C) when cleared, with `0x80000000`.
pub fn fn_005e9300(e: &mut Engine, this: Ptr<BGSNote>, read: u8) {
    if e.get(this, BGSNote::bHasBeenRead) == read {
        return;
    }
    e.set(this, BGSNote::bHasBeenRead, read);
    let slot = if e.get(this, BGSNote::bHasBeenRead) != 0 {
        0x48
    } else {
        0x4c
    };
    e.vcall(this.addr(), slot, &args![0x8000_0000u32]);
}

// Typed from 005e9360
/// `BGSNote::Activate` (engine map), `RET 0x14`: false unless `activator`
/// is the player (`011dea3c`); it is first cast from `TESObjectREFR` to
/// `Actor` (`__RTDynamicCast`, result unused). When the reference has an
/// owner (`00567790`) the player is not one of (`005785e0` with 1), the
/// player gets the karma of the setting at `011cde20` (`00403e20`, the
/// float truncated by `_ftol2`, `0094fd30`) when the owner is of the kind
/// `00401170` answers 8 for and `0047d7c0` is false, or otherwise when the
/// alignment (`0047e040`) of its slot 3 (+0xC) value 0x17 of the object at
/// +0x100 is neither 2 nor 4. Then the player adds the note (`00966a70`,
/// with 1), the reference is disabled (`00574400`) and it answers true.
/// The last three words are not read.
#[allow(clippy::too_many_arguments)]
pub fn bgs_note_activate(
    e: &mut Engine,
    this: Ptr<BGSNote>,
    reference: u32,
    activator: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> bool {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(activator),
            crate::word_as(0u32),
            crate::word_as(0x0118_41ccu32),
            crate::word_as(0x0118_46d4u32),
            crate::word_as(0u32)
        )
    );
    let mut rewards = false;
    if activator != e.mem.u32(PLAYER) {
        return false;
    }
    let owner = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7790,
        crate::cell_refs::refr_ownership::owner(e, crate::word_as(reference))
    )
    .into_ret()
    .u32();
    if owner != 0 {
        let player = e.mem.u32(PLAYER);
        if !typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_85e0,
            crate::cell_refs::scene_effects::tes_object_refr_is_an_owner(
                e,
                crate::word_as(reference),
                crate::word_as(player),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .bool()
        {
            if typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(owner))
            )
            .into_ret()
            .u32()
                == 8
            {
                if !typed_call!(
                    crate::forms::FAMILY,
                    0x0047_d7c0,
                    crate::forms::actor_base_data::faction_flag_2(e, crate::word_as(owner))
                )
                .into_ret()
                .bool()
                {
                    rewards = true;
                }
            } else if owner != 0 {
                let value = e
                    .vcall(owner.wrapping_add(0x100), 0xc, &args![0x17u32])
                    .f64();
                let alignment = typed_call!(
                    crate::forms::FAMILY,
                    0x0047_e040,
                    crate::forms::actor_base_data::alignment_for_karma(
                        e,
                        crate::word_as(x87_store32(value))
                    )
                )
                .into_ret()
                .u32();
                if alignment != 2 && alignment != 4 {
                    rewards = true;
                }
            }
        }
    }
    if rewards {
        let setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(0x011c_de20u32))
        )
        .into_ret()
        .u32();
        let karma = x87_load32(e.mem.u32(setting));
        let whole = typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, karma)
        )
        .into_ret()
        .u32();
        let player = e.mem.u32(PLAYER);
        typed_call!(
            crate::ai::FAMILY,
            0x0094_fd30,
            crate::ai::player_character_p2::player_character_reward_karma(
                e,
                crate::word_as(player),
                crate::word_as(whole)
            )
        );
    }
    let player = e.mem.u32(PLAYER);
    e.call(0x0096_6a70, &args![player, this, 1u32]);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_4400,
        crate::cell_refs::object_refr_p4::tes_object_refr_disable(e, crate::word_as(reference))
    );
    true
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005e_8900, bgs_note_init_item(Ptr<BGSNote>)),
        entry!(0x005e_8d60, fn_005e8d60(Ptr<BGSNote>, u32) -> bool),
        entry!(0x005e_8f90, fn_005e8f90(Ptr<BGSNote>, u32)),
        entry!(0x005e_9300, fn_005e9300(Ptr<BGSNote>, u8)),
        entry!(
            0x005e_9360,
            bgs_note_activate(Ptr<BGSNote>, u32, u32, u32, u32, u32) -> bool
        ),
    ]
}
