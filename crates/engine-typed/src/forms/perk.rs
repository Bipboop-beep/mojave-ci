//! `BGSPerk`'s unit (`005e9530` to `005ebac0`) but `005e9560`/`005e9590`, `BGSPerkEntry`'s scalar
//! deleting destructor and destructor (translated in `run_005e9560.rs`), and `005e9830`, the quest
//! entry's scalar deleting destructor (translated in `spellitem.rs`): the perk entries' classes
//! (`BGSPerkEntry` and the quest, ability and entry point entries: their maker, constructors,
//! destructors, `Copy`, `Compare`, `Duplicate`, save, `Load`, `InitItem`, `ApplyPerkEntry` and
//! `RemovePerkEntry`, the entry point entry's `CheckConditionFilters`, `ClearData` and its
//! conditions' deleting destructor), and the perk itself: its constructor, destructors and
//! defaults, `InitItem`, `Load`, save, copy and compare, the entry list (add, the two orders, the
//! entry of a rank), the entries applied and removed by rank, `IsPerkAttainable` and
//! `BuildDescriptionString`, with the condition item's function index and the player's teammate
//! list it reads.
//!
//! **Native.** The exe's order of reads, stores and calls stays, and so do its stack buffers.
//! Natives are called with `typed_call!`, the folded bodies the unit borrows from other classes
//! too: `00413f40` (+8: a condition item's data), `004f1540` (the byte at +4: an entry's rank),
//! `00483710` (the empty body the saves call as their block swap) and the leaves. The one-line
//! bodies `TESForm`'s functions do in place are done in place here too: the file's chunk size and
//! byte-swap byte (`00401660`, `00401680`), the record writer's big-endian byte (`00401500`), and
//! the list's node word and empty test (`006815c0`, `008256d0`).
//! Called by address: what has no native body and the overridable addresses (`005b5e40`,
//! `00474cb0`, `004f15a0`). Virtual calls stay virtual. The seam JIP LN NVSE's G12 fix holds in
//! [`apply_ranks`] (`0x5EB79B`) keeps its `e.site`.
//!
//! **Which thread.** The loaders' threads (`Load`, `InitItem`) and main (the rest). Floats: a
//! condition's comparison value becomes an integer through the C runtime's `_ftol2`
//! (`00ec62c0`), as the exe calls it; `IsPerkAttainable` compares the `double` its condition
//! function writes with 1.0 as the exe's `FLD1`/`FCOMP` does (exactly, false on a NaN).

use super::{entry_point_function, tesform, FAMILY};
use crate::{crt, dispatch, extra_data, game_update};
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine, Ptr};
/// The sizes the maker and the duplicates allocate.
const QUEST_ENTRY_SIZE: u32 = 0x10;
const ABILITY_ENTRY_SIZE: u32 = 0xc;
const ENTRY_POINT_ENTRY_SIZE: u32 = 0x14;
const FORM: u32 = 8;
const STAGE: u32 = 0xc;
const ENTRY_POINT: u32 = 8;
const FUNCTION: u32 = 9;
const CONDITION_COUNT: u32 = 0xa;
const FUNCTION_DATA: u32 = 0xc;
const CONDITIONS: u32 = 0x10;
const CONDITION_SIZE: u32 = 8;
/// The entries' slots: the copy (+0x20) a duplicate is handed; a function data's scalar deleting
/// destructor (+0), clone (+8), compare (+0xc), save (+0x10), `Load` (+0x14) and `InitItem`
/// (+0x18).
const SLOT_ENTRY_COPY: u32 = 0x20;
const SLOT_DATA_CLONE: u32 = 8;
const SLOT_DATA_LOAD: u32 = 0x14;
const SWAP_QUEST_DATA: u32 = 0x0050_3210;
/// A form's slots: its editor id (+0x130); whether it is a base form (+0xe4) or a reference
/// (+0xf0).
const SLOT_EDITOR_ID: u32 = 0x130;
const SLOT_IS_BASE_FORM: u32 = 0xe4;
const SLOT_IS_REFERENCE: u32 = 0xf0;
/// The stack reference `CheckConditionFilters` builds: its constructor, `SetObjectReference` and
/// destructor.
const REFERENCE_CONSTRUCT: u32 = 0x0055_a2f0;
const SET_OBJECT_REFERENCE: u32 = 0x0057_5690;
const REFERENCE_DESTRUCT: u32 = 0x0055_a430;
/// The condition's calls: `IsTrue` (`ECX` = the condition: the subject, 0, the out byte, 0),
/// `InitItem`, `Load`, `Save`, the copy (`RET 8`: the source, 0), the compare, the condition item
/// getter (`RET 4`: the index).
const CONDITION_IS_TRUE: u32 = 0x0068_0c60;
const CONDITION_LOAD: u32 = 0x0068_0960;
const CONDITIONS_COPY: u32 = 0x0068_0a70;
const CONDITIONS_DIFFER: u32 = 0x0068_0b70;
const GET_CONDITION_ITEM: u32 = 0x0068_0f70;
/// The condition's constructor and destructor, as the vector iterators are handed them.
const CONDITION_CONSTRUCT: u32 = 0x0068_0890;
const CONDITION_DESTRUCT: u32 = 0x0068_08b0;
/// `` `eh vector constructor iterator' `` (`stdcall`: the array, the element size, the count, the
/// constructor, the destructor).
const VECTOR_CONSTRUCTOR: u32 = 0x00ec_782f;
/// The perk's components: the full name (+0x18), the description (+0x24), the icon (+0x2c); its
/// five `DATA` bytes (+0x38: trait, +0x39: the rank count, +0x3a: the level, +0x3b: playable,
/// +0x3c: hidden); its conditions (+0x40) and its entry list (+0x48).
const FULL_NAME: u32 = 0x18;
const DESCRIPTION: u32 = 0x24;
const ICON: u32 = 0x2c;
const DATA: u32 = 0x38;
const DATA_SIZE: u32 = 5;
const RANKS: u32 = 0x39;
const LEVEL: u32 = 0x3a;
const PLAYABLE: u32 = 0x3b;
const HIDDEN: u32 = 0x3c;
const PERK_CONDITIONS: u32 = 0x40;
const ENTRIES: u32 = 0x48;
/// The perk's form type.
const PERK_FORM_TYPE: u32 = 0x56;
/// The components' `Load`s (cdecl: the component, null for a null perk, then the file) and
/// `Save`s (`ECX`; the icon's `RET 4`: the tag).
const FULL_NAME_LOAD: u32 = 0x0048_7050;
const DESCRIPTION_LOAD: u32 = 0x0048_2d50;
const ICON_LOAD: u32 = 0x0048_e3d0;
/// The perk's slots: the editor id's setter (+0x134), `OBND`'s load (+0xe0), the clear before a
/// copy (+0x18); an entry's delete (+0xc), `InitItem` (+0x18), duplicate (+0x1c), compare (+0x24),
/// save (+0x28), `Load` (+0x2c), remove (+0x30), apply (+0x34) and kind (+0x10); the description's
/// text (+0x10: 0 and the tag).
const SLOT_SET_EDITOR_ID: u32 = 0x134;
const SLOT_LOAD_BOUNDS: u32 = 0xe0;
const SLOT_ENTRY_COMPARE: u32 = 0x24;
const SLOT_ENTRY_LOAD: u32 = 0x2c;
const SLOT_ENTRY_REMOVE: u32 = 0x30;
const SLOT_ENTRY_APPLY: u32 = 0x34;
const SLOT_ENTRY_KIND: u32 = 0x10;
const SLOT_DESCRIPTION_TEXT: u32 = 0x10;
const LIST_COUNT: u32 = 0x005a_e380;
/// The player, the count `apply_ranks` and `apply_entries` need positive (`ECX` = the player) and
/// the condition item's test against the player (`ECX` = the item: the player, 0, the out byte).
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_COUNT: u32 = 0x005a_4910;
const CONDITION_ITEM_TEST: u32 = 0x0068_1600;
/// An entry's kind that goes to the player, not the teammate.
const PLAYER_KIND: u32 = 2;
/// The seam at JIP LN NVSE's G12 fix in `apply_ranks`.
const PLAYER_ENTRY_SEAM: u32 = 0x005e_b79b;
/// The condition functions the unit looks for: `GetIsSex`, `GetPermanentActorValue` and the
/// location test.
const FUNCTION_IS_SEX: u32 = 0x46;
const FUNCTION_ACTOR_VALUE: u32 = 0x1ef;
const FUNCTION_LOCATION: u32 = 0x1c1;

// ---- the description ----
/// The format and append calls (cdecl: the buffer, its size, the format or text, ...) and the
/// text of a string (`ECX`).
const FORMAT: u32 = 0x0040_6d00;
const APPEND: u32 = 0x0040_6d50;
const STRING_TEXT: u32 = 0x0040_8da0;
/// The work buffer's size.
const WORK_SIZE: u32 = 0x80;
/// The stack block the work buffer starts: the exe's 0x84-byte frame and the 0x60 bytes the
/// translation keeps past it, so the buffer sits where the translation's does.
const WORK_FRAME: u32 = 0x84 + 0x60;
/// The settings: the perk's label, the ranks' label, the "or" joiner, the level's label.
const PERK_LABEL: u32 = 0x011d_4678;
const RANKS_LABEL: u32 = 0x011d_3b2c;
const OR_LABEL: u32 = 0x011d_324c;
const LEVEL_LABEL: u32 = 0x011d_40e4;
/// The texts: `"%s: %s %d"`, `"%s: "`, `", "`, `"%s %s%d %s "`, `"%s %s%d, "`, `"%s %s%d"`,
/// `"%s %d"`, `"%s"`, `"--"`, `"\n\n"`, `"%s: %d\n\n"`, and the two comparisons (`" "` and `" < "`).
const HEADING_RANKS: u32 = 0x0104_7040;
const HEADING: u32 = 0x0104_7038;
const SEPARATOR: u32 = 0x0101_2630;
const VALUE_JOINED: u32 = 0x0104_7028;
const VALUE_FOLLOWED: u32 = 0x0104_701c;
const VALUE_LAST: u32 = 0x0104_7014;
const LOCATION_NUMBERED: u32 = 0x0104_700c;
const LOCATION: u32 = 0x0101_9f08;
const NOTHING_LISTED: u32 = 0x0104_7008;
const PARAGRAPH: u32 = 0x0101_2648;
const LEVEL_LINE: u32 = 0x0104_6ffc;
const COMPARISON: u32 = 0x0102_0770;
const COMPARISON_LESS: u32 = 0x0104_7034;
/// The condition item's comparison operator (`005ec060`), its "or" flag (`005ec040`), its
/// comparison value (`00681490`, in `ST0`) and the actor value's abbreviation (`0066eb00`, cdecl).
const CONDITION_OPERATOR: u32 = 0x005e_c060;
const CONDITION_OR: u32 = 0x005e_c040;
const CONDITION_VALUE: u32 = 0x0068_1490;
const ACTOR_VALUE_ABBREVIATION: u32 = 0x0066_eb00;
/// The actor value the description leaves out.
const SKIPPED_ACTOR_VALUE: u32 = 0x17;
/// A location's name (+0x18).
const LOCATION_NAME: u32 = 0x18;

// ---- the saves and loads ----
const CHUNK_DATA: u32 = 0x4154_4144;
const CHUNK_PRKF: u32 = 0x464b_5250;
const CHUNK_PRKE: u32 = 0x454b_5250;
const CHUNK_PRKC: u32 = 0x434b_5250;
const CHUNK_CTDA: u32 = 0x4144_5443;
const CHUNK_EPFT: u32 = 0x5446_5045;
const CHUNK_EPFD: u32 = 0x4446_5045;
const CHUNK_EPF2: u32 = 0x3246_5045;
const CHUNK_SCDA: u32 = 0x4144_4353;
const CHUNK_SCRO: u32 = 0x4f52_4353;
const CHUNK_SCHR: u32 = 0x5248_4353;
const CHUNK_SCRV: u32 = 0x5652_4353;
const CHUNK_SCTX: u32 = 0x5854_4353;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_DESC: u32 = 0x4353_4544;
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_FULL: u32 = 0x4c4c_5546;
const CHUNK_ICON: u32 = 0x4e4f_4349;
/// The file: the record's type, the chunk's tag, the next chunk, chunk data of at most a size (0:
/// the whole chunk). Done in place: the chunk's size (`00401660`, +0x25c) and whether its data
/// needs swapping (`00401680`, the byte at +0x299).
const GET_RECORD_TYPE: u32 = 0x0047_2660;
const GET_TES_CHUNK: u32 = 0x0047_26b0;
const NEXT_CHUNK: u32 = 0x0047_26f0;
const GET_CHUNK_DATA: u32 = 0x0047_2890;
const FILE_CHUNK_SIZE_AT: u32 = 0x25c;
const FILE_SWAPPED_AT: u32 = 0x299;
/// The word swap (cdecl: the word's address, a byte the body never reads).
const SWAP_WORD: u32 = 0x0040_1080;
/// The editor id reads at most this many bytes.
const EDITOR_ID_MAX: u32 = 0x200;

// ---- `InitItem` ----
/// The logger (cdecl: the format and its words; YUP and xNVSE may replace it).
const LOG_WARNING: u32 = 0x005b_5e40;
/// The RTTI type descriptors: `TESForm`, `TESQuest`, `SpellItem`, `BGSPerkEntry` and the three
/// entries, `BGSPerk`.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_PERK: u32 = 0x0118_61dc;
/// `CheckConditionFilters`' two warnings (the filter count, a bad filter) and `Load`'s (function
/// data chunk without function data).
const FILTER_COUNT_WARNING: u32 = 0x0104_6da0;
const BAD_FILTER_WARNING: u32 = 0x0104_6d48;
const NO_FUNCTION_DATA_WARNING: u32 = 0x0104_6e18;

/// `operator new`.
fn operator_new(e: &mut Engine, size: u32) -> u32 {
    typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, size)).addr()
}

/// `__RTDynamicCast(object, 0, source, target, 0)`.
fn cast(e: &mut Engine, object: u32, source: u32, target: u32) -> u32 {
    typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, object, 0u32, source, target, 0u32)
    )
}

/// The chunk's size (`00401660`).
fn chunk_size(e: &Engine, file: u32) -> u32 {
    e.mem.u32(file.wrapping_add(FILE_CHUNK_SIZE_AT))
}

/// Whether `file` must swap what it reads (`00401680`).
fn file_swaps(e: &Engine, file: u32) -> bool {
    e.mem.u8(file.wrapping_add(FILE_SWAPPED_AT)) != 0
}

/// The `__alloca_probe_16` buffer for `size` bytes: the size rounded up to 16.
fn alloca_size(size: u32) -> u32 {
    size.wrapping_add(15) & !15
}

/// A form's id (`0084e3a0`: +0xc).
fn form_id(e: &mut Engine, form: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
}

/// A list node's item: the word at the node (`006815c0` answers the node itself, done in place).
fn node_item(e: &mut Engine, node: u32) -> u32 {
    e.mem.u32(node)
}

/// A list node's next node (`00726070`: +4).
fn next_node(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

/// An entry's rank (`004f1540`: the byte at +4).
fn entry_rank(e: &mut Engine, entry: u32) -> u32 {
    u32::from(typed_call!(
        dispatch::FAMILY,
        0x004f_1540,
        dispatch::refs::extra_kind(e, Ptr::new(entry))
    ))
}

/// A condition item's data (`00413f40`: +8).
fn condition_data(e: &mut Engine, item: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0041_3f40,
        extra_data::records::plane_center(e, item)
    )
}

/// The `index`th condition item of the conditions at `conditions` (0 past the last).
fn condition_item(e: &mut Engine, conditions: u32, index: u32) -> u32 {
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0068_0f70,
        crate::scripts::condition::condition_get_condition_item(
            e,
            crate::word_as(conditions),
            crate::word_as(index)
        )
    )
}

// Typed from 005e96e0
/// Makes the perk entry of an entry type (cdecl): 0 a quest entry, 1 an ability entry, 2 an entry
/// point entry; 0 for any other type or when the allocation fails.
pub fn create_entry(e: &mut Engine, entry_type: u32) -> u32 {
    let size = match entry_type {
        0 => QUEST_ENTRY_SIZE,
        1 => ABILITY_ENTRY_SIZE,
        2 => ENTRY_POINT_ENTRY_SIZE,
        _ => return 0,
    };
    let block = operator_new(e, size);
    if block == 0 {
        return 0;
    }
    match entry_type {
        0 => typed_call!(
            crate::forms::FAMILY,
            0x005e_9800,
            crate::forms::operations::bgsperk_construct(e, Ptr::new(block))
        )
        .addr(),
        1 => typed_call!(
            crate::forms::FAMILY,
            0x005e_9bd0,
            crate::forms::operations::bgsperk_construct_2(e, Ptr::new(block))
        )
        .addr(),
        _ => typed_call!(
            crate::forms::FAMILY,
            0x005e_9f60,
            crate::forms::operations::bgsperk_construct_3(e, Ptr::new(block))
        )
        .addr(),
    }
}

// Typed from 005e9940
/// `BGSQuestPerkEntry::Duplicate` (Xbox PDB, `thiscall`): a new quest entry (null when the
/// allocation fails) given this one's quest and stage without a null test, then handed `this`
/// through its slot +0x20. Answers the copy.
pub fn quest_entry_duplicate(e: &mut Engine, this: u32) -> u32 {
    let block = operator_new(e, QUEST_ENTRY_SIZE);
    let copy = if block == 0 {
        0
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x005e_9800,
            crate::forms::operations::bgsperk_construct(e, Ptr::new(block))
        )
        .addr()
    };
    let quest = e.mem.u32(this.wrapping_add(FORM));
    e.mem.set_u32(copy.wrapping_add(FORM), quest);
    let stage = e.mem.u8(this.wrapping_add(STAGE));
    e.mem.set_u8(copy.wrapping_add(STAGE), stage);
    e.vcall(copy, SLOT_ENTRY_COPY, &args![this]);
    copy
}

// Typed from 005e9b00
/// `BGSQuestPerkEntry::Load` (Xbox PDB, `thiscall`, `RET 4`: the file): each chunk until the tag
/// is 0, `PRKF` comes or there is no next chunk (true). `DATA` must be 8 bytes (else false): read
/// whole into +8, swapped (`00503210`) when the file needs it.
pub fn quest_entry_load(e: &mut Engine, this: u32, file: u32) -> bool {
    loop {
        let chunk = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_26b0,
            crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
        );
        if chunk == 0 {
            return true;
        }
        if chunk == CHUNK_DATA {
            let size = chunk_size(e, file);
            if size != 8 {
                return false;
            }
            let at = this.wrapping_add(FORM);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_2890,
                crate::forms::plugin_loading::read_sized_chunk(
                    e,
                    crate::word_as(file),
                    crate::word_as(at),
                    crate::word_as(size)
                )
            );
            if file_swaps(e, file) {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0050_3210,
                    crate::forms::unplaced_a_004::ammo_swap_data(e, crate::word_as(at))
                );
            }
        } else if chunk == CHUNK_PRKF {
            return true;
        }
        if !engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_26f0,
            crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
        ) {
            return true;
        }
    }
}

// Typed from 005e9cc0
/// `BGSAbilityPerkEntry::Duplicate` (Xbox PDB, `thiscall`): a new ability entry (null when the
/// allocation fails) given this one's ability without a null test, then handed `this` through its
/// slot +0x20. Answers the copy.
pub fn ability_entry_duplicate(e: &mut Engine, this: u32) -> u32 {
    let block = operator_new(e, ABILITY_ENTRY_SIZE);
    let copy = if block == 0 {
        0
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x005e_9bd0,
            crate::forms::operations::bgsperk_construct_2(e, Ptr::new(block))
        )
        .addr()
    };
    let ability = e.mem.u32(this.wrapping_add(FORM));
    e.mem.set_u32(copy.wrapping_add(FORM), ability);
    e.vcall(copy, SLOT_ENTRY_COPY, &args![this]);
    copy
}

// Typed from 005e9e20
/// `BGSAbilityPerkEntry::Load` (Xbox PDB, `thiscall`, `RET 4`: the file): like the quest entry's,
/// with a `DATA` of 4 bytes (else false) read whole into a zeroed stack word, swapped (`00401080`)
/// when the file needs it, and stored at +8.
pub fn ability_entry_load(e: &mut Engine, this: u32, file: u32) -> bool {
    loop {
        let chunk = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_26b0,
            crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
        );
        if chunk == 0 {
            return true;
        }
        if chunk == CHUNK_DATA {
            if chunk_size(e, file) != 4 {
                return false;
            }
            let id = e.with_stack(4, |e, local| {
                let local = local.addr();
                e.mem.set_u32(local, 0);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2890,
                    crate::forms::plugin_loading::read_sized_chunk(
                        e,
                        crate::word_as(file),
                        crate::word_as(local),
                        crate::word_as(0u32)
                    )
                );
                if file_swaps(e, file) {
                    engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x0040_1080,
                        crate::crt::game_wrappers::swap_word_in_place(
                            e,
                            crate::word_as(local),
                            crate::word_as(0u32)
                        )
                    );
                }
                e.mem.u32(local)
            });
            e.mem.set_u32(this.wrapping_add(FORM), id);
        } else if chunk == CHUNK_PRKF {
            return true;
        }
        if !engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_26f0,
            crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
        ) {
            return true;
        }
    }
}

// Typed from 005ea060
/// `BGSEntryPointPerkEntry::CheckConditionFilters` (Xbox PDB, `thiscall`, `RET 8`: the count and
/// the filter forms): unless the count is the condition count (else a warning and false), each
/// filter in turn, with a reference built on the stack (0x6c bytes, then the condition's out
/// byte), made temporary: a base form (its slot +0xe4) is set as the reference's object and the
/// reference is the subject, a reference (slot +0xf0) is the subject itself; with a subject,
/// condition `i`'s `IsTrue` on it, false (after the reference's destructor) when it fails;
/// without one, the bad filter warning with the null subject's editor id and form id, which
/// faults in the exe as here. The reference is destroyed after each filter. True when all pass.
pub fn check_condition_filters(e: &mut Engine, this: u32, count: u32, filters: u32) -> bool {
    let conditions = u32::from(e.mem.u8(this.wrapping_add(CONDITION_COUNT)));
    if count != conditions {
        e.call(LOG_WARNING, &args![FILTER_COUNT_WARNING, count, conditions]);
        return false;
    }
    let mut index = 0u32;
    while index < count {
        let filter = e.mem.u32(filters.wrapping_add(index.wrapping_mul(4)));
        let failed = e.with_stack(0x70, |e, locals| {
            let reference = locals.addr();
            let out_byte = reference.wrapping_add(0x6c);
            let mut subject = 0u32;
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_a2f0,
                crate::cell_refs::operations::tes_object_refr_tes_object_refr(
                    e,
                    crate::word_as(reference)
                )
            );
            typed_call!(FAMILY, 0x0048_4490, tesform::set_temporary(e, reference));
            if e.vcall(filter, SLOT_IS_BASE_FORM, &args![]).bool() {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5690,
                    crate::cell_refs::operations::tes_object_refr_set_object_reference(
                        e,
                        crate::word_as(reference),
                        crate::word_as(filter)
                    )
                );
                subject = reference;
            } else if e.vcall(filter, SLOT_IS_REFERENCE, &args![]).bool() {
                subject = filter;
            }
            if subject != 0 {
                let condition = e
                    .mem
                    .u32(this.wrapping_add(CONDITIONS))
                    .wrapping_add(index.wrapping_mul(CONDITION_SIZE));
                let passed = e
                    .call(
                        CONDITION_IS_TRUE,
                        &args![condition, subject, 0u32, out_byte, 0u32],
                    )
                    .bool();
                if !passed {
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0055_a430,
                        crate::cell_refs::object_refr::fn_0055a430(e, crate::word_as(reference))
                    );
                    return true;
                }
            } else {
                let editor_id = e.vcall(subject, SLOT_EDITOR_ID, &args![]).u32();
                let id = form_id(e, subject);
                e.call(LOG_WARNING, &args![BAD_FILTER_WARNING, id, editor_id]);
            }
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_a430,
                crate::cell_refs::object_refr::fn_0055a430(e, crate::word_as(reference))
            );
            false
        });
        if failed {
            return false;
        }
        index = index.wrapping_add(1);
    }
    true
}

/// A new condition array of `count` conditions (the count in the word before them, each built by
/// the vector constructor iterator), or 0 when the allocation fails. A byte count never reaches
/// the exe's overflow test, so its size is `count * 8 + 4`.
fn new_conditions(e: &mut Engine, count: u32) -> u32 {
    let block = operator_new(e, count * CONDITION_SIZE + 4);
    if block == 0 {
        return 0;
    }
    e.mem.set_u32(block, count);
    let array = block.wrapping_add(4);
    e.call(
        VECTOR_CONSTRUCTOR,
        &args![
            array,
            CONDITION_SIZE,
            count,
            CONDITION_CONSTRUCT,
            CONDITION_DESTRUCT
        ],
    );
    array
}

// Typed from 005ea3a0
/// `BGSEntryPointPerkEntry::Duplicate` (Xbox PDB, `thiscall`): a new entry point entry (null when
/// the allocation fails) given this one's three `DATA` bytes without a null test; a clone of the
/// function data (its slot +8) when set; for a condition count, a new condition array into which
/// each condition is copied (the count re-read each turn); then handed `this` through its slot
/// +0x20. Answers the copy.
pub fn entry_point_entry_duplicate(e: &mut Engine, this: u32) -> u32 {
    let block = operator_new(e, ENTRY_POINT_ENTRY_SIZE);
    let copy = if block == 0 {
        0
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x005e_9f60,
            crate::forms::operations::bgsperk_construct_3(e, Ptr::new(block))
        )
        .addr()
    };
    for at in [ENTRY_POINT, FUNCTION, CONDITION_COUNT] {
        let byte = e.mem.u8(this.wrapping_add(at));
        e.mem.set_u8(copy.wrapping_add(at), byte);
    }
    let data = e.mem.u32(this.wrapping_add(FUNCTION_DATA));
    if data != 0 {
        let clone = e.vcall(data, SLOT_DATA_CLONE, &args![]).u32();
        e.mem.set_u32(copy.wrapping_add(FUNCTION_DATA), clone);
    }
    if e.mem.u8(this.wrapping_add(CONDITION_COUNT)) != 0 {
        let count = u32::from(e.mem.u8(this.wrapping_add(CONDITION_COUNT)));
        let conditions = new_conditions(e, count);
        e.mem.set_u32(copy.wrapping_add(CONDITIONS), conditions);
        let mut index = 0u32;
        while index < u32::from(e.mem.u8(this.wrapping_add(CONDITION_COUNT))) {
            let offset = index.wrapping_mul(CONDITION_SIZE);
            let theirs = e
                .mem
                .u32(this.wrapping_add(CONDITIONS))
                .wrapping_add(offset);
            let mine = e
                .mem
                .u32(copy.wrapping_add(CONDITIONS))
                .wrapping_add(offset);
            engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x0068_0a70,
                crate::scripts::condition::condition_list_copy(
                    e,
                    crate::word_as(mine),
                    crate::word_as(theirs),
                    crate::word_as(0u32)
                )
            );
            index = index.wrapping_add(1);
        }
    }
    e.vcall(copy, SLOT_ENTRY_COPY, &args![this]);
    copy
}

// Typed from 005ea790
/// `BGSEntryPointPerkEntry::Load` (Xbox PDB, `thiscall`, `RET 4`: the file), with two stack bytes
/// (the condition index, 0 to start, and the function type): each chunk until the tag is 0,
/// `PRKF` comes or there is no next chunk (true). `DATA` must be 3 bytes (else false): read whole
/// into +8, then a new condition array of the count at +0x10. `PRKC`: 1 byte into the condition
/// index. `CTDA`: that condition's `Load`, false without an array. `EPFT`: the function type 0,
/// then 1 byte (else false) read whole into it, its function data made (`005e6280`) into +0xc,
/// false when none is made. `EPFD`, `EPF2`, `SCDA`, `SCRO`, `SCHR`, `SCRV`, `SCTX`: the function
/// data's `Load` (slot +0x14), or the warning and false without function data.
pub fn entry_point_entry_load(e: &mut Engine, this: u32, file: u32) -> bool {
    e.with_stack(4, |e, locals| {
        let condition_index = locals.addr();
        let function_type = condition_index.wrapping_add(1);
        e.mem.set_u8(condition_index, 0);
        loop {
            let chunk = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_26b0,
                crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
            );
            if chunk == 0 {
                return true;
            }
            match chunk {
                CHUNK_PRKF => return true,
                CHUNK_DATA => {
                    let size = chunk_size(e, file);
                    if size != 3 {
                        return false;
                    }
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2890,
                        crate::forms::plugin_loading::read_sized_chunk(
                            e,
                            crate::word_as(file),
                            crate::word_as(this.wrapping_add(ENTRY_POINT)),
                            crate::word_as(size)
                        )
                    );
                    let count = u32::from(e.mem.u8(this.wrapping_add(CONDITION_COUNT)));
                    let conditions = new_conditions(e, count);
                    e.mem.set_u32(this.wrapping_add(CONDITIONS), conditions);
                }
                CHUNK_PRKC => {
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2890,
                        crate::forms::plugin_loading::read_sized_chunk(
                            e,
                            crate::word_as(file),
                            crate::word_as(condition_index),
                            crate::word_as(1u32)
                        )
                    );
                }
                CHUNK_CTDA => {
                    if e.mem.u32(this.wrapping_add(CONDITIONS)) == 0 {
                        return false;
                    }
                    let index = u32::from(e.mem.u8(condition_index));
                    let condition = e
                        .mem
                        .u32(this.wrapping_add(CONDITIONS))
                        .wrapping_add(index.wrapping_mul(CONDITION_SIZE));
                    engine_core::typed_call!(
                        crate::scripts::FAMILY,
                        0x0068_0960,
                        crate::scripts::condition::condition_load(
                            e,
                            crate::word_as(condition),
                            crate::word_as(file)
                        )
                    );
                }
                CHUNK_EPFT => {
                    e.mem.set_u8(function_type, 0);
                    if chunk_size(e, file) != 1 {
                        return false;
                    }
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2890,
                        crate::forms::plugin_loading::read_sized_chunk(
                            e,
                            crate::word_as(file),
                            crate::word_as(function_type),
                            crate::word_as(0u32)
                        )
                    );
                    let kind = u32::from(e.mem.u8(function_type));
                    let data = typed_call!(
                        FAMILY,
                        0x005e_6280,
                        entry_point_function::create_data(e, kind)
                    );
                    e.mem.set_u32(this.wrapping_add(FUNCTION_DATA), data);
                    if e.mem.u32(this.wrapping_add(FUNCTION_DATA)) == 0 {
                        return false;
                    }
                }
                CHUNK_EPFD | CHUNK_EPF2 | CHUNK_SCDA | CHUNK_SCRO | CHUNK_SCHR | CHUNK_SCRV
                | CHUNK_SCTX => {
                    if e.mem.u32(this.wrapping_add(FUNCTION_DATA)) == 0 {
                        e.call(LOG_WARNING, &args![NO_FUNCTION_DATA_WARNING]);
                        return false;
                    }
                    let data = e.mem.u32(this.wrapping_add(FUNCTION_DATA));
                    e.vcall(data, SLOT_DATA_LOAD, &args![file]);
                }
                _ => {}
            }
            if !engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_26f0,
                crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
            ) {
                return true;
            }
        }
    })
}

/// The component at `offset` of the perk, null for a null perk.
fn component(this: u32, offset: u32) -> u32 {
    if this == 0 {
        0
    } else {
        this.wrapping_add(offset)
    }
}

// Typed from 005eada0
/// `BGSPerk::Load` (Xbox PDB, `thiscall`, `RET 4`: the file): false unless the record type is
/// 0x56; else `TESForm::LoadForm`, flag 8 cleared, then each chunk until the tag is 0 or there is
/// no next chunk (true). `EDID`: at most 0x200 bytes into a stack buffer of the chunk's size
/// rounded up to 16, handed to slot +0x134. `OBND`: slot +0xe0. `FULL`, `DESC`, `ICON`: the
/// component's `Load` (null for a null perk). `CTDA`: the conditions' `Load`. `PRKE`: 3 bytes
/// (else false) read whole into a stack word, the entry of its first byte's type made (false when
/// none), given the rank and priority, its `Load` (slot +0x2c, false when it fails), then added.
/// `DATA`: 5 bytes read whole into +0x38; 3 or 4 bytes read over a stack word holding 0, 0, 1, 1
/// and that many of its bytes copied to +0x38; any other size false.
pub fn load(e: &mut Engine, this: u32, file: u32) -> bool {
    if u32::from(
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_2660,
            crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
        ))
        .u8(),
    ) != PERK_FORM_TYPE
    {
        return false;
    }
    typed_call!(FAMILY, 0x0048_5110, tesform::load_form(e, this, file));
    typed_call!(FAMILY, 0x0048_4ab0, tesform::set_flag_8(e, this, false));
    loop {
        let chunk = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_26b0,
            crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
        );
        if chunk == 0 {
            return true;
        }
        match chunk {
            CHUNK_EDID => {
                let size = chunk_size(e, file);
                e.with_stack(alloca_size(size), |e, buffer| {
                    let buffer = buffer.addr();
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2890,
                        crate::forms::plugin_loading::read_sized_chunk(
                            e,
                            crate::word_as(file),
                            crate::word_as(buffer),
                            crate::word_as(EDITOR_ID_MAX)
                        )
                    );
                    e.vcall(this, SLOT_SET_EDITOR_ID, &args![buffer]);
                });
            }
            CHUNK_OBND => {
                e.vcall(this, SLOT_LOAD_BOUNDS, &args![file]);
            }
            CHUNK_FULL => {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_7050,
                    crate::forms::form_components::load_full_name(
                        e,
                        crate::word_as(component(this, FULL_NAME)),
                        crate::word_as(file)
                    )
                );
            }
            CHUNK_DESC => {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_2d50,
                    crate::forms::methods::tes_description_load_description_data(
                        e,
                        crate::word_as(component(this, DESCRIPTION)),
                        crate::word_as(file)
                    )
                );
            }
            CHUNK_ICON => {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_e3d0,
                    crate::forms::record_loaders::load_texture(
                        e,
                        crate::word_as(component(this, ICON)),
                        crate::word_as(file)
                    )
                );
            }
            CHUNK_CTDA => {
                engine_core::typed_call!(
                    crate::scripts::FAMILY,
                    0x0068_0960,
                    crate::scripts::condition::condition_load(
                        e,
                        crate::word_as(this.wrapping_add(PERK_CONDITIONS)),
                        crate::word_as(file)
                    )
                );
            }
            CHUNK_PRKE => {
                let size = chunk_size(e, file);
                if size != 3 {
                    return false;
                }
                let added = e.with_stack(4, |e, header| {
                    let header = header.addr();
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2890,
                        crate::forms::plugin_loading::read_sized_chunk(
                            e,
                            crate::word_as(file),
                            crate::word_as(header),
                            crate::word_as(size)
                        )
                    );
                    let kind = u32::from(e.mem.u8(header));
                    let entry = typed_call!(FAMILY, 0x005e_96e0, create_entry(e, kind));
                    if entry == 0 {
                        return false;
                    }
                    typed_call!(
                        crate::forms::FAMILY,
                        0x005e_96b0,
                        crate::forms::lifecycle::bgsperk_initialize_field_1(
                            e,
                            Ptr::new(entry),
                            Ptr::new(header)
                        )
                    );
                    if !e.vcall(entry, SLOT_ENTRY_LOAD, &args![file]).bool() {
                        return false;
                    }
                    typed_call!(
                        crate::forms::FAMILY,
                        0x005e_b410,
                        crate::forms::actor_forms::bgsperk_test_offset(
                            e,
                            Ptr::new(this),
                            Ptr::new(entry)
                        )
                    );
                    true
                });
                if !added {
                    return false;
                }
            }
            CHUNK_DATA => match chunk_size(e, file) {
                5 => {
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2890,
                        crate::forms::plugin_loading::read_sized_chunk(
                            e,
                            crate::word_as(file),
                            crate::word_as(this.wrapping_add(DATA)),
                            crate::word_as(DATA_SIZE)
                        )
                    );
                }
                size @ (3 | 4) => {
                    let bytes = e.with_stack(4, |e, local| {
                        let local = local.addr();
                        e.mem.write(local, &[0, 0, 1, 1]);
                        engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0047_2890,
                            crate::forms::plugin_loading::read_sized_chunk(
                                e,
                                crate::word_as(file),
                                crate::word_as(local),
                                crate::word_as(size)
                            )
                        );
                        e.mem.bytes(local, size)
                    });
                    e.mem.write(this.wrapping_add(DATA), &bytes);
                }
                _ => return false,
            },
            _ => {}
        }
        if !engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_26f0,
            crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
        ) {
            return true;
        }
    }
}

// Typed from 005eb280
/// The perk's compare (`thiscall`, `RET 4`): true (they differ) when `other` is not a `BGSPerk`,
/// one of the `DATA` bytes (+0x3b, +0x38, +0x39, +0x3a, +0x3c) differs,
/// `TESForm::CompareAllComponents` or the conditions say so, the entry counts differ, or, walking
/// both lists together while this one's node is set, only one side has an entry or the entry's
/// compare (slot +0x24) says so; false otherwise.
pub fn compare(e: &mut Engine, this: u32, other: u32) -> bool {
    let theirs = cast(e, other, TYPE_TES_FORM, TYPE_PERK);
    if theirs == 0 {
        return true;
    }
    for at in [PLAYABLE, DATA, RANKS, LEVEL, HIDDEN] {
        if e.mem.u8(this.wrapping_add(at)) != e.mem.u8(theirs.wrapping_add(at)) {
            return true;
        }
    }
    if typed_call!(
        FAMILY,
        0x0048_5270,
        tesform::compare_all_components(e, this, theirs)
    ) != 0
    {
        return true;
    }
    if engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0068_0b70,
        crate::scripts::condition::condition_lists_differ(
            e,
            crate::word_as(this.wrapping_add(PERK_CONDITIONS)),
            crate::word_as(theirs.wrapping_add(PERK_CONDITIONS))
        )
    ) {
        return true;
    }
    let mine = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(this.wrapping_add(ENTRIES)))
    ))
    .u32();
    if mine
        != engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(theirs.wrapping_add(ENTRIES)))
        ))
        .u32()
    {
        return true;
    }
    let mut my_node = this.wrapping_add(ENTRIES);
    let mut their_node = theirs.wrapping_add(ENTRIES);
    while my_node != 0 {
        let my_entry = node_item(e, my_node);
        let their_entry = node_item(e, their_node);
        if (my_entry != 0) != (their_entry != 0) {
            return true;
        }
        if my_entry != 0
            && their_entry != 0
            && e.vcall(my_entry, SLOT_ENTRY_COMPARE, &args![their_entry])
                .bool()
        {
            return true;
        }
        my_node = next_node(e, my_node);
        their_node = next_node(e, their_node);
    }
    false
}

// Typed from 005eb5e0
/// Whether the player passes the perk's sex conditions (`thiscall`): the playable byte (+0x3b);
/// while it is set, the condition list's nodes up to the first empty one, each item whose
/// function is `GetIsSex` replacing it with its test against the player (`00681600`: the player,
/// 0, a stack out byte). Answers the last value.
pub fn player_sex_matches(e: &mut Engine, this: u32) -> u8 {
    let mut result = e.mem.u8(this.wrapping_add(PLAYABLE));
    if result == 0 {
        return result;
    }
    let mut node = this.wrapping_add(PERK_CONDITIONS);
    e.with_stack(4, |e, out_byte| {
        while result != 0 && node != 0 {
            if e.mem.u32(node) == 0 && e.mem.u32(node.wrapping_add(4)) == 0 {
                break;
            }
            let item = node_item(e, node);
            if item != 0
                && typed_call!(
                    crate::forms::FAMILY,
                    0x005e_b680,
                    crate::forms::methods::bgsperk_get_offset(e, Ptr::new(item))
                ) == FUNCTION_IS_SEX
            {
                let player = e.mem.u32(PLAYER);
                result = e
                    .call(CONDITION_ITEM_TEST, &args![item, player, 0u32, out_byte])
                    .u8();
            }
            node = next_node(e, node);
        }
    });
    result
}

/// The jump at `0x5EB79A` in [`apply_ranks`] after an entry of the player's kind went to slot
/// +0x30 with the player: the exe goes on with the player's next teammate (`jmp 0x5EB7B2`), so
/// the entry is removed from the player once per teammate. JIP LN NVSE's G12 (a fix, the row
/// `NV_JIP_GAME_PATCHES`) writes the jump's byte `0x23` at `0x5EB79B` (`jmp 0x5EB7BF`: the perk's
/// next entry): the seam at `0x5EB79B` answers whether to (any answer). With the word's `FIXES`
/// bit clear: one load, then no.
#[inline]
fn player_entry_once(e: &mut Engine) -> bool {
    e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
        && e.site(PLAYER_ENTRY_SEAM, &[]).is_some()
}

// Typed from 005eb6a0
/// The perk's entries applied or removed between two ranks (`thiscall`, `RET 0x10`: the actor,
/// two ranks and a flag, their low bytes). Without the flag, an entry whose rank + 1 is the first
/// rank goes to its apply slot (+0x34), else one whose rank + 1 is the second to its remove slot
/// (+0x30), with the actor and the flag. With the flag, while the player's count (`005a4910`) is
/// positive, each entry goes to its remove slot once per teammate of the player: with the player
/// when its kind (slot +0x10) is 2, else with the teammate.
pub fn apply_ranks(
    e: &mut Engine,
    this: u32,
    actor: u32,
    rank_apply: u32,
    rank_remove: u32,
    flag: u32,
) {
    let rank_apply = u32::from(crt::low_byte(rank_apply));
    let rank_remove = u32::from(crt::low_byte(rank_remove));
    let flag = u32::from(crt::low_byte(flag));
    let mut node = this.wrapping_add(ENTRIES);
    while node != 0 {
        let entry = node_item(e, node);
        if entry != 0 {
            if flag == 0 {
                if entry_rank(e, entry) + 1 == rank_apply {
                    e.vcall(entry, SLOT_ENTRY_APPLY, &args![actor, flag]);
                } else if entry_rank(e, entry) + 1 == rank_remove {
                    e.vcall(entry, SLOT_ENTRY_REMOVE, &args![actor, flag]);
                }
            } else {
                let player = e.mem.u32(PLAYER);
                if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::scripts::FAMILY,
                    0x005a_4910,
                    crate::scripts::conditions_p2b::fn_005a4910(e, crate::word_as(player))
                ))
                .i32()
                    > 0
                {
                    let player = e.mem.u32(PLAYER);
                    let mut teammate_node = typed_call!(
                        crate::forms::FAMILY,
                        0x005e_b7e0,
                        crate::forms::fields::bgsperk_member_address_at_5fc(e, Ptr::new(player))
                    );
                    while teammate_node != 0 {
                        let teammate = node_item(e, teammate_node);
                        if e.vcall(entry, SLOT_ENTRY_KIND, &args![]).u32() == PLAYER_KIND {
                            let player = e.mem.u32(PLAYER);
                            e.vcall(entry, SLOT_ENTRY_REMOVE, &args![player, flag]);
                            if player_entry_once(e) {
                                break;
                            }
                        } else {
                            e.vcall(entry, SLOT_ENTRY_REMOVE, &args![teammate, flag]);
                        }
                        teammate_node = next_node(e, teammate_node);
                    }
                }
            }
        }
        node = next_node(e, node);
    }
}

/// A condition item's comparison value as an integer: `00681490`'s `ST0` through `_ftol2`.
fn condition_value(e: &mut Engine, item: u32) -> u32 {
    let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0068_1490,
        crate::scripts::condition::condition_value(e, crate::word_as(item))
    ))
    .f64();
    let whole = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, value));
    crt::low_word(whole)
}

/// A string setting's text (`00403df0`).
fn setting(e: &mut Engine, setting: u32) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x0040_3df0,
        game_update::readers::setting_string(e, setting)
    )
}

// Typed from 005ebac0
/// `BGSPerk::BuildDescriptionString` (Xbox PDB, `thiscall`, `RET 8`: the buffer and its size),
/// with a 0x80-byte stack work buffer:
/// - the heading: `"%s: %s %d"` with the perk's and the ranks' labels and the rank count when it is
///   above 1, else `"%s: "` with the perk's label (a short heading);
/// - the requirements, over the condition items at index 0, then index `i + 1` while `i` steps by
///   2 (the exe's loop adds 1 to its index twice per item): an actor value test (function 0x1ef)
///   whose value (the item's first parameter) is not 0x17 and has an abbreviation gives the
///   abbreviation, the comparison (`" "`, `" < "` for operators 4 and 5) and the comparison value
///   plus an adjustment (-1 for operator 2, +1 for 5), skipped when that sum is 0, followed by
///   `" %s "` with the "or" label when the item's or flag is set and an item follows, `", "` when an
///   item follows; a location test (0x1c1) gives the location's name with `" %d"` of its second
///   parameter when that is above 0, and nothing new in the work buffer without a location (its
///   last contents are appended again); any other item lists nothing but counts as listed (no
///   `"--"`), with the `", "` after a long heading at index 0; the first item listed after a long
///   heading is preceded by `", "`;
/// - `"--"` when nothing was listed, `"\n\n"`, `"%s: %d\n\n"` with the level's label and the level,
///   then the description's text (its slot +0x10 with 0 and `DESC`).
pub fn build_description(e: &mut Engine, this: u32, buffer: u32, size: u32) {
    let conditions = this.wrapping_add(PERK_CONDITIONS);
    e.with_stack(WORK_FRAME, |e, work| {
        let work = work.addr();
        let mut short_heading = false;
        let mut item = condition_item(e, conditions, 0);
        let ranks = u32::from(e.mem.u8(this.wrapping_add(RANKS)));
        if ranks > 1 {
            let ranks_label = setting(e, RANKS_LABEL);
            let perk_label = setting(e, PERK_LABEL);
            e.call(
                FORMAT,
                &args![buffer, size, HEADING_RANKS, perk_label, ranks_label, ranks],
            );
        } else {
            let perk_label = setting(e, PERK_LABEL);
            e.call(FORMAT, &args![buffer, size, HEADING, perk_label]);
            short_heading = true;
        }
        let separate = |e: &mut Engine, index: u32| {
            if index == 0 && !short_heading {
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d50,
                    crate::crt::game_wrappers::strcat_s(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(size),
                        crate::word_as(SEPARATOR)
                    )
                );
            }
        };
        let mut listed = false;
        let mut index = 0u32;
        while item != 0 {
            if typed_call!(
                crate::forms::FAMILY,
                0x005e_b680,
                crate::forms::methods::bgsperk_get_offset(e, Ptr::new(item))
            ) == FUNCTION_ACTOR_VALUE
            {
                let data = condition_data(e, item);
                let actor_value = e.mem.u32(data.wrapping_add(4));
                let mut comparison = COMPARISON;
                let mut adjustment = 0u32;
                match e.call(CONDITION_OPERATOR, &args![item]).u32() {
                    2 => adjustment = u32::MAX,
                    4 => comparison = COMPARISON_LESS,
                    5 => {
                        comparison = COMPARISON_LESS;
                        adjustment = 1;
                    }
                    _ => {}
                }
                if actor_value != SKIPPED_ACTOR_VALUE
                    && engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0066_eb00,
                        crate::forms::actorvalue::actor_value_get_actor_value_abbreviation(
                            e,
                            crate::word_as(actor_value)
                        )
                    ) != 0
                {
                    if condition_value(e, item).wrapping_add(adjustment) == 0 {
                        index = index.wrapping_add(1);
                        item = condition_item(e, conditions, index);
                        index = index.wrapping_add(1);
                        continue;
                    }
                    listed = true;
                    separate(e, index);
                    let next = index.wrapping_add(1);
                    if e.call(CONDITION_OR, &args![item]).bool()
                        && condition_item(e, conditions, next) != 0
                    {
                        let joiner = setting(e, OR_LABEL);
                        let value = condition_value(e, item).wrapping_add(adjustment);
                        let abbreviation = engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0066_eb00,
                            crate::forms::actorvalue::actor_value_get_actor_value_abbreviation(
                                e,
                                crate::word_as(actor_value)
                            )
                        );
                        e.call(
                            FORMAT,
                            &args![
                                work,
                                WORK_SIZE,
                                VALUE_JOINED,
                                abbreviation,
                                comparison,
                                value,
                                joiner
                            ],
                        );
                    } else {
                        let format = if condition_item(e, conditions, next) != 0 {
                            VALUE_FOLLOWED
                        } else {
                            VALUE_LAST
                        };
                        let value = condition_value(e, item).wrapping_add(adjustment);
                        let abbreviation = engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0066_eb00,
                            crate::forms::actorvalue::actor_value_get_actor_value_abbreviation(
                                e,
                                crate::word_as(actor_value)
                            )
                        );
                        e.call(
                            FORMAT,
                            &args![work, WORK_SIZE, format, abbreviation, comparison, value],
                        );
                    }
                    engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d50,
                        crate::crt::game_wrappers::strcat_s(
                            e,
                            crate::word_as(buffer),
                            crate::word_as(size),
                            crate::word_as(work)
                        )
                    );
                }
            } else if typed_call!(
                crate::forms::FAMILY,
                0x005e_b680,
                crate::forms::methods::bgsperk_get_offset(e, Ptr::new(item))
            ) == FUNCTION_LOCATION
            {
                listed = true;
                separate(e, index);
                let data = condition_data(e, item);
                let location = e.mem.u32(data.wrapping_add(4));
                let number = e.mem.u32(data.wrapping_add(8));
                if location != 0 && number > 0 {
                    let name = e
                        .call(STRING_TEXT, &args![location.wrapping_add(LOCATION_NAME)])
                        .u32();
                    e.call(
                        FORMAT,
                        &args![work, WORK_SIZE, LOCATION_NUMBERED, name, number],
                    );
                } else if location != 0 {
                    let name = e
                        .call(STRING_TEXT, &args![location.wrapping_add(LOCATION_NAME)])
                        .u32();
                    e.call(FORMAT, &args![work, WORK_SIZE, LOCATION, name]);
                }
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d50,
                    crate::crt::game_wrappers::strcat_s(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(size),
                        crate::word_as(work)
                    )
                );
            } else {
                listed = true;
                separate(e, index);
            }
            index = index.wrapping_add(1);
            item = condition_item(e, conditions, index);
            index = index.wrapping_add(1);
        }
        if !listed {
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_6d50,
                crate::crt::game_wrappers::strcat_s(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(size),
                    crate::word_as(NOTHING_LISTED)
                )
            );
        }
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(buffer),
                crate::word_as(size),
                crate::word_as(PARAGRAPH)
            )
        );
        let level = u32::from(e.mem.u8(this.wrapping_add(LEVEL)));
        let level_label = setting(e, LEVEL_LABEL);
        e.call(
            FORMAT,
            &args![work, WORK_SIZE, LEVEL_LINE, level_label, level],
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(buffer),
                crate::word_as(size),
                crate::word_as(work)
            )
        );
        let text = e
            .vcall(
                this.wrapping_add(DESCRIPTION),
                SLOT_DESCRIPTION_TEXT,
                &args![0u32, CHUNK_DESC],
            )
            .u32();
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(buffer),
                crate::word_as(size),
                crate::word_as(text)
            )
        );
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, engine_core::AbiFn)> {
    use engine_core::entry;
    vec![
        entry!(0x005e_96e0, create_entry(u32) -> u32),
        entry!(0x005e_9940, quest_entry_duplicate(u32) -> u32),
        entry!(0x005e_9b00, quest_entry_load(u32, u32) -> bool),
        entry!(0x005e_9cc0, ability_entry_duplicate(u32) -> u32),
        entry!(0x005e_9e20, ability_entry_load(u32, u32) -> bool),
        entry!(0x005e_a060, check_condition_filters(u32, u32, u32) -> bool),
        entry!(0x005e_a3a0, entry_point_entry_duplicate(u32) -> u32),
        entry!(0x005e_a790, entry_point_entry_load(u32, u32) -> bool),
        entry!(0x005e_ada0, load(u32, u32) -> bool),
        entry!(0x005e_b280, compare(u32, u32) -> bool),
        entry!(0x005e_b5e0, player_sex_matches(u32) -> u8),
        entry!(0x005e_b6a0, apply_ranks(u32, u32, u32, u32, u32)),
        entry!(0x005e_bac0, build_description(u32, u32, u32)),
    ]
}
