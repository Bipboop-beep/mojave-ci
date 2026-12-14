//! `BGSSaveLoadHistory` (`fallout_misc/bgssaveloadhistory.rs`): the note list's construction and
//! destruction, adding a formatted note (with its variable-argument entry), saving and loading it,
//! rewinding it and merging another history.
//!
//! Each function keeps the translation's body and call structure. Integer and pointer work only:
//! every function is exact.

use super::misc_small;
use super::FAMILY;
use engine_core::abi::{AbiFn, Ret};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::types::BSSimpleArray;
use engine_core::{entry, typed_call, Engine};

/// The array's base constructor and destructor.
const ARRAY_BASE_CONSTRUCT: u32 = 0x0082_2600;
/// The setting `AddNoteVarArgs` consults.
const NOTES_ENABLED_SETTING: u32 = 0x011d_e0a4;
/// Size of the note buffer.
const NOTE_BUFFER_SIZE: u32 = 1024;

/// Size of the save buffer on the stack.
const SAVE_BUFFER_SIZE: u32 = 0x18;
/// Size of the load buffer on the stack.
const LOAD_BUFFER_SIZE: u32 = 0x10;

/// Copies the variable-argument words into game memory as the `va_list`, runs `body` with its
/// address and frees it.
fn with_va_list<R>(e: &mut Engine, words: &[u32], body: impl FnOnce(&mut Engine, u32) -> R) -> R {
    let list = e.mem.alloc(4 * crate::crt::small(words.len().max(1)));
    for (i, word) in words.iter().enumerate() {
        e.mem.set_u32(list + 4 * crate::crt::small(i), *word);
    }
    let result = body(e, list);
    e.mem.free(list);
    result
}

// Typed from 0084ded0
pub fn bgs_save_load_history_construct(
    e: &mut Engine,
    this: Ptr<BSSimpleArray>,
) -> Ptr<BSSimpleArray> {
    engine_core::typed_call!(crate::magic::FAMILY, 0x00822600, crate::magic::effect_updates::construct_shader_array(e, crate::word_as(this)); registers this);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0084_b5c0,
        crate::ai::process_tasks::bs_simple_array_set_reserved_size(
            e,
            crate::word_as(this),
            0x40u32
        )
    );
    this
}

// Typed from 0084df90
/// Frees every note string and empties the array with `SetSize(0, 0)`.
pub fn fn_0084df90(e: &mut Engine, this: Ptr<BSSimpleArray>) {
    let mut index = 0u32;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this)) {
        let slot = typed_call!(
            crate::pathing::FAMILY,
            0x006a_7ad0,
            crate::pathing::search::element(e, crate::word_as(this), crate::word_as(index))
        );
        let note = e.mem.u32(slot);
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(note))
        );
        index += 1;
    }
    engine_core::typed_call!(crate::ai::FAMILY, 0x006f_2290, crate::ai::process_tasks::bs_simple_array_tes_object_weap_set_size(e, crate::word_as(this), 0u32, 0u8); words this, 0u32, 0u32);
}

// Typed from 0084df30
/// `BGSSaveLoadHistory::~BGSSaveLoadHistory`: frees the notes, then runs the array's base
/// destructor.
pub fn bgs_save_load_history_destruct(e: &mut Engine, this: Ptr<BSSimpleArray>) {
    typed_call!(FAMILY, 0x0084_df90, fn_0084df90(e, this));
    typed_call!(
        crate::magic::FAMILY,
        0x0082_2630,
        crate::magic::lifecycle::magicshaderhiteffect_destruct(e, crate::word_as(this))
    );
}

// Typed from 0084e020
/// `BGSSaveLoadHistory::AddNoteVarArgs` (Xbox PDB): when the notes setting is on, formats
/// `format` with the argument list `list` and appends a heap copy of the text.
pub fn bgs_save_load_history_add_note_var_args(
    e: &mut Engine,
    this: Ptr<BSSimpleArray>,
    format: u32,
    list: u32,
) {
    let enabled = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(NOTES_ENABLED_SETTING))
    );
    if e.mem.u8(enabled) == 0 {
        return;
    }
    e.with_stack(NOTE_BUFFER_SIZE, |e, buffer| {
        let length = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::dispatch::FAMILY,
            0x0040_7000,
            crate::dispatch::forward::forward_vsprintf(
                e,
                crate::word_as(buffer),
                crate::word_as(format),
                crate::word_as(list)
            )
        ))
        .i32();
        if length > 0 {
            let size = (length + 1) as u32;
            let note = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(size))
            )
            .addr();
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(note),
                    crate::word_as(size),
                    crate::word_as(buffer)
                )
            );
            e.with_stack(4, |e, local| {
                e.mem.set_u32(local.addr(), note);
                typed_call!(
                    crate::ai::FAMILY,
                    0x007c_b2e0,
                    crate::ai::components::hitdata_update_array_reserve_slot(
                        e,
                        crate::word_as(this),
                        crate::word_as(local)
                    )
                );
            });
        }
    });
}

// Typed from 0084dff0
/// `BGSSaveLoadHistory::AddNote` (Xbox PDB): hands `format` and the argument words' address to
/// the variable-argument note adder. Registered as `this`, the format, then any number of
/// argument words.
pub fn bgs_save_load_history_add_note(e: &mut Engine, words: &[u32]) -> Ret {
    assert!(
        words.len() >= 2,
        "AddNote needs this and the format, got {} words",
        words.len()
    );
    let this = Ptr::new(words[0]);
    let format = words[1];
    with_va_list(e, &words[2..], |e, list| {
        typed_call!(
            FAMILY,
            0x0084_e020,
            bgs_save_load_history_add_note_var_args(e, this, format, list)
        )
    });
    Ret::default()
}

// Typed from 0084e0d0
/// `BGSSaveLoadHistory::Save` (Xbox PDB): writes the note count and each note string through a
/// save buffer local, then saves the buffer into `file`.
pub fn bgs_save_load_history_save(e: &mut Engine, this: Ptr<BSSimpleArray>, file: Ptr) {
    e.with_stack(SAVE_BUFFER_SIZE, |e, buffer| {
        typed_call!(
            crate::save::FAMILY,
            0x0086_5bd0,
            crate::save::savegame_buffer::construct(e, crate::word_as(buffer))
        );
        e.with_stack(4, |e, count| {
            let size = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
            e.mem.set_u32(count.addr(), size);
            typed_call!(
                crate::save::FAMILY,
                0x0086_5e50,
                crate::save::savegame_buffer::save_bytes(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(count),
                    4u32,
                    0u32
                )
            );
            let mut index = 0u32;
            while index < e.mem.u32(count.addr()) {
                let slot = typed_call!(
                    crate::pathing::FAMILY,
                    0x006a_7ad0,
                    crate::pathing::search::element(e, crate::word_as(this), crate::word_as(index))
                );
                let note = e.mem.u32(slot);
                typed_call!(
                    crate::save::FAMILY,
                    0x0086_5e70,
                    crate::save::savegame_buffer::save_string(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(note),
                        0u32
                    )
                );
                index += 1;
            }
        });
        typed_call!(
            crate::save::FAMILY,
            0x0086_5c40,
            crate::save::savegame_buffer::save(e, crate::word_as(buffer), crate::word_as(file))
        );
        typed_call!(
            crate::save::FAMILY,
            0x0086_5c10,
            crate::save::savegame_buffer::destruct(e, crate::word_as(buffer))
        );
    });
}

// Typed from 0084e190
/// `BGSSaveLoadHistory::Load` (Xbox PDB): loads `file` into a load buffer local, reads the note
/// count and appends each loaded string to the notes.
pub fn bgs_save_load_history_load(e: &mut Engine, this: Ptr<BSSimpleArray>, file: Ptr) {
    e.with_stack(LOAD_BUFFER_SIZE, |e, buffer| {
        typed_call!(
            crate::save::FAMILY,
            0x0086_46b0,
            crate::save::load_game_buffer::construct(e, crate::word_as(buffer))
        );
        typed_call!(
            crate::save::FAMILY,
            0x0086_4740,
            crate::save::load_game_buffer::bgs_load_game_buffer_load(
                e,
                crate::word_as(buffer),
                crate::word_as(file)
            )
        );
        e.with_stack(4, |e, count| {
            typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(count),
                    4u32
                )
            );
            let mut index = 0u32;
            while index < e.mem.u32(count.addr()) {
                let note = typed_call!(
                    crate::save::FAMILY,
                    0x0086_49a0,
                    crate::save::load_game_buffer::bgs_load_game_buffer_load_string(
                        e,
                        crate::word_as(buffer),
                        0u32
                    )
                );
                e.with_stack(4, |e, local| {
                    e.mem.set_u32(local.addr(), note);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x007c_b2e0,
                        crate::ai::components::hitdata_update_array_reserve_slot(
                            e,
                            crate::word_as(this),
                            crate::word_as(local)
                        )
                    );
                });
                index += 1;
            }
        });
        typed_call!(
            crate::save::FAMILY,
            0x0086_46f0,
            crate::save::load_game_buffer::fn_008646f0(e, crate::word_as(buffer))
        );
    });
}

// Typed from 0084e250
/// `BGSSaveLoadHistory::Rewind` (Xbox PDB): when `index` is below the note count, frees the
/// notes from `index` on and removes them from the array.
pub fn bgs_save_load_history_rewind(e: &mut Engine, this: Ptr<BSSimpleArray>, index: u32) {
    let count = typed_call!(
        crate::dispatch::FAMILY,
        0x0062_0b80,
        crate::dispatch::scene::word_8(e, crate::word_as(this))
    );
    if index >= count {
        return;
    }
    for note_index in index..count {
        let slot = typed_call!(
            crate::pathing::FAMILY,
            0x006a_7ad0,
            crate::pathing::search::element(e, crate::word_as(this), crate::word_as(note_index))
        );
        let note = e.mem.u32(slot);
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(note))
        );
    }
    typed_call!(
        crate::ai::FAMILY,
        0x009a_4320,
        crate::ai::methods::bs_simple_array_body_part_move_items(
            e,
            crate::word_as(this),
            crate::word_as(index),
            crate::word_as(count - index)
        )
    );
}

// Typed from 0084e2c0
/// `BGSSaveLoadHistory::AddHistory` (Xbox PDB): adds each note of `other` to this history
/// through `AddNote` as the format string with no arguments.
pub fn bgs_save_load_history_add_history(
    e: &mut Engine,
    this: Ptr<BSSimpleArray>,
    other: Ptr<BSSimpleArray>,
) {
    let count = typed_call!(
        crate::dispatch::FAMILY,
        0x0062_0b80,
        crate::dispatch::scene::word_8(e, crate::word_as(other))
    );
    for index in 0..count {
        let note = typed_call!(
            FAMILY,
            0x0084_e320,
            misc_small::fn_0084e320(e, Ptr::new(other.addr()), index)
        );
        // As the translation's `AddNote` helper: an empty argument list, then the
        // variable-argument adder by address.
        with_va_list(e, &[], |e, list| {
            typed_call!(
                FAMILY,
                0x0084_e020,
                bgs_save_load_history_add_note_var_args(e, this, note, list)
            )
        });
    }
}

/// This module's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0084_ded0,
            bgs_save_load_history_construct(Ptr<BSSimpleArray>) -> Ptr<BSSimpleArray>
        ),
        entry!(
            0x0084_df30,
            bgs_save_load_history_destruct(Ptr<BSSimpleArray>)
        ),
        entry!(0x0084_df90, fn_0084df90(Ptr<BSSimpleArray>)),
        (0x0084_dff0, bgs_save_load_history_add_note as AbiFn),
        entry!(
            0x0084_e020,
            bgs_save_load_history_add_note_var_args(Ptr<BSSimpleArray>, u32, u32)
        ),
        entry!(
            0x0084_e0d0,
            bgs_save_load_history_save(Ptr<BSSimpleArray>, Ptr)
        ),
        entry!(
            0x0084_e190,
            bgs_save_load_history_load(Ptr<BSSimpleArray>, Ptr)
        ),
        entry!(
            0x0084_e250,
            bgs_save_load_history_rewind(Ptr<BSSimpleArray>, u32)
        ),
        entry!(
            0x0084_e2c0,
            bgs_save_load_history_add_history(Ptr<BSSimpleArray>, Ptr<BSSimpleArray>)
        ),
    ]
}
