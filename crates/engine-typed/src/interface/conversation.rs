//! The `Conversation` unit (the translation is engine-fallout-interface's
//! `units/fallout_dialogue/conversation.rs`, which these functions replace at the same addresses):
//! the dialogue conversation's life (constructor, destructor, item walk), its list queries, and
//! the older and newer save formats' size, writer and reader of it.
//!
//! Native as the rest of the family is: the embedded `BSSimpleList`'s node helpers (the item,
//! the next node, emptiness), the list constructor and the plain fields of the save/load code
//! are read and written in place, the family's own functions are called with `typed_call!`,
//! and every other call the exe makes stays a call by address, in the exe's order. The
//! exception frames (`FS:[0]`) are not translated, as in the translation.

use super::menu_manager::empty_list as list_construct;
use engine_core::prelude::*;
use engine_core::typed_call;

layout! {
    /// `Conversation` (Xbox PDB), 0xc bytes: `lDialogueItems` (`BSSimpleList<DialogueItem *>`,
    /// inline at +0) and `pCurrentItem` (the node of the current item).
    pub struct Conversation: 0xc {
        /// `pCurrentItem` (Xbox PDB).
        0x08 pCurrentItem: u32,
    }
}

/// `pCurrentItem` (Xbox PDB).
const CURRENT_ITEM: u32 = 0x8;

/// `TESTopic::CreateConversation` (engine map), cdecl (four words).
const TOPIC_CREATE_CONVERSATION: u32 = 0x0061_b440;
/// cdecl (text): prints a message.
const PRINT_MESSAGE: u32 = 0x005b_5e40;
/// The message `GetDialogueItemIndex` prints when the item is not in the list.
const ITEM_NOT_FOUND_MESSAGE: u32 = 0x0107_da30;
/// The message `GetDialogueItemByIndex` prints when the index is past the list.
const INDEX_TOO_LARGE_MESSAGE: u32 = 0x0107_daa0;
/// The save/load game object (`011de45c`) and its calls (thiscall): whether
/// block headers are written (`00862110`, a byte), the buffer position
/// (`00825c00`), writing (`008579b0`) and reading (`008579e0`) bytes (two
/// words: the data's address, the size), the form being saved (`004fd3e0`)
/// or loaded (`004fd3c0`), and a byte for the load messages (`008df040`).
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
/// The setting (`011de4e8`) whose byte (`00408d60` answers its address)
/// turns on the save size traces.
const TRACE_SETTING: u32 = 0x011d_e4e8;
/// The block header word `"KOLB"` (`0x424c4f4b`).
const BLOCK_HEADER: u32 = 0x424c_4f4b;
/// This file's name (`0107db20`) and the trace and load messages.
const SOURCE_FILE: u32 = 0x0107_db20;
const TEXT_SAVE_SIZE_FORM: u32 = 0x0101_2cb0;
const TEXT_SAVE_SIZE: u32 = 0x0101_2c78;
const TEXT_SAVE_GAME_FORM: u32 = 0x0101_53a0;
const TEXT_SAVE_GAME: u32 = 0x0101_536c;
const TEXT_BLOCK_TOO_LARGE: u32 = 0x0101_5318;
const TEXT_BAD_HEADER_FORM: u32 = 0x0101_5718;
const TEXT_BAD_HEADER: u32 = 0x0101_56a8;
const TEXT_OVERRUN_FORM: u32 = 0x0101_5588;
const TEXT_UNDERRUN_FORM: u32 = 0x0101_5500;
const TEXT_OVERRUN: u32 = 0x0101_54a0;
const TEXT_UNDERRUN: u32 = 0x0101_5440;

/// The scratch word a null setting object uses (`01202800`).
const SCRATCH_SETTING: u32 = 0x0120_2800;

/// The low 16 bits of a word, as a 16-bit store or add keeps them.
#[allow(clippy::cast_possible_truncation)]
fn low_u16(value: u32) -> u16 {
    value as u16
}

/// The item of a list node (`006815c0`: the node itself).
fn node_item(e: &mut Engine, node: u32) -> u32 {
    e.mem.u32(node)
}

/// The next node (`00726070`: the word at +4).
pub(super) fn node_next(e: &mut Engine, node: u32) -> u32 {
    e.mem.u32(node.wrapping_add(4))
}

/// Whether a list node is empty (`008256d0`: both words zero, +4 read first).
pub(super) fn node_is_empty(e: &mut Engine, node: u32) -> bool {
    e.mem.u32(node.wrapping_add(4)) == 0 && e.mem.u32(node) == 0
}

/// A setting's byte address (`00408d60`): its +4, or the zeroed scratch byte.
pub(super) fn setting_byte_address(e: &mut Engine, at: u32) -> u32 {
    if at == 0 {
        e.mem.set_u8(SCRATCH_SETTING, 0);
        SCRATCH_SETTING
    } else {
        at.wrapping_add(4)
    }
}

/// The save/load singleton.
fn save_load(e: &Engine) -> u32 {
    e.global::<u32>(SAVE_LOAD_GAME)
}

/// Whether the save/load game object writes block headers (`00862110`).
fn has_block_headers(e: &mut Engine) -> bool {
    let game = save_load(e);
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_2110,
        crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
            e,
            crate::word_as(game)
        )
    ))
    .u32()
        & 0xff
        != 0
}

/// The save/load game object's buffer position (`00825c00`: the word at +0x14).
fn position(e: &mut Engine) -> u32 {
    let game = save_load(e);
    e.mem.u32(game.wrapping_add(0x14))
}

/// The form being loaded (`004fd3c0`: the save/load object's word at +0x84).
fn loading_form(e: &mut Engine) -> u32 {
    let game = save_load(e);
    e.mem.u32(game.wrapping_add(0x84))
}

/// The save version byte (`008df040`: the save/load object's byte at +0x80).
fn save_version(e: &mut Engine) -> u8 {
    let game = save_load(e);
    e.mem.u8(game.wrapping_add(0x80))
}

/// Whether the trace setting's byte is set.
fn tracing(e: &mut Engine) -> bool {
    let at = setting_byte_address(e, TRACE_SETTING);
    e.mem.u8(at) != 0
}

/// The form id at `info`, its form's name (virtual slot `+0x130`, no words) and the word at
/// `info + 5`: the words the traces print.
fn form_words(e: &mut Engine, info: u32) -> (u32, u32, u32) {
    let id = e.mem.u32(info);
    let form = typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    let flags = e.mem.u32(info.wrapping_add(5));
    let name = e.vcall(form, 0x130, &args![]).u32();
    (e.mem.u32(info), name, flags)
}

/// Reads `items` dialogue items: each a new 0x1c-byte `DialogueItem` (`0083c4d0`; null when the
/// allocation fails) loaded by `load` and added to the list (`00905820`, through a stack word
/// holding it).
fn load_items(
    e: &mut Engine,
    this: Ptr<Conversation>,
    items: u32,
    slot: u32,
    load_item: &dyn Fn(&mut Engine, u32),
) {
    for _ in 0..items {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x1cu32)
        )
        .addr();
        let item = if block != 0 {
            typed_call!(
                super::FAMILY,
                0x0083_c4d0,
                super::dialogue_item::dialogue_item_default_constructor(e, Ptr::new(block))
            )
            .addr()
        } else {
            0
        };
        e.mem.set_u32(slot, item);
        load_item(e, item);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5820,
            crate::ai::actor_state::highprocess_update_operator_new(
                e,
                crate::word_as(this),
                crate::word_as(slot)
            )
        );
    }
}

// Typed from 0083b830
pub fn conversation_conversation(e: &mut Engine, this: Ptr<Conversation>) -> Ptr<Conversation> {
    list_construct(e, this.addr());
    e.set(this, Conversation::pCurrentItem, 0);
    this
}

// Typed from 0083b850
/// `Conversation::Conversation_ov2` (Xbox PDB), thiscall `(topic, speaker, third)`: constructs
/// the item list, clears `pCurrentItem` and fills the conversation through
/// `TESTopic::CreateConversation(topic, speaker, this, third)`. Answers `this`.
///
/// The exception frame (`FS:[0]`) is not translated.
pub fn conversation_conversation_ov2(
    e: &mut Engine,
    this: Ptr<Conversation>,
    topic: u32,
    speaker: u32,
    third: u32,
) -> Ptr<Conversation> {
    let base = this.addr();
    list_construct(e, base);
    e.set(this, Conversation::pCurrentItem, 0);
    e.call(
        TOPIC_CREATE_CONVERSATION,
        &args![topic, speaker, base, third],
    );
    this
}

// Typed from 0083b8d0
/// `Conversation::~Conversation` (unnamed in the engine map; the body is the destructor):
/// deletes the items (`0083b930`) and destroys the list.
///
/// The exception frame (`FS:[0]`) is not translated.
pub fn fn_0083b8d0(e: &mut Engine, this: Ptr<Conversation>) {
    typed_call!(super::FAMILY, 0x0083_b930, fn_0083b930(e, this));
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this))
    );
}

// Typed from 0083b930
pub fn fn_0083b930(e: &mut Engine, this: Ptr<Conversation>) {
    let list = this.addr();
    while list != 0 && !node_is_empty(e, list) {
        let item = node_item(e, list);
        if item != 0 {
            typed_call!(
                crate::scripts::FAMILY,
                0x005c_90d0,
                crate::scripts::dialogue::dialogue_item_scalar_deleting_destructor(
                    e,
                    crate::word_as(item),
                    1u32
                )
            );
        }
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
    }
    e.mem.set_u32(list.wrapping_add(CURRENT_ITEM), 0);
}

// Typed from 0083b9a0
pub fn conversation_first_item(e: &mut Engine, this: Ptr<Conversation>) -> bool {
    let base = this.addr();
    e.set(this, Conversation::pCurrentItem, base);
    let current = e.get(this, Conversation::pCurrentItem);
    if current == 0 {
        return false;
    }
    let current = e.get(this, Conversation::pCurrentItem);
    node_item(e, current) != 0
}

// Typed from 0083b9f0
pub fn conversation_next_item(e: &mut Engine, this: Ptr<Conversation>) -> bool {
    let at = this.addr() + CURRENT_ITEM;
    if e.mem.u32(at) != 0 {
        let node = e.mem.u32(at);
        let next = node_next(e, node);
        e.mem.set_u32(at, next);
    }
    if e.mem.u32(at) == 0 {
        return false;
    }
    let node = e.mem.u32(at);
    e.mem.u32(node) != 0
}

// Typed from 0083ba50
pub fn conversation_get_dialogue_item_index(
    e: &mut Engine,
    this: Ptr<Conversation>,
    item: u32,
) -> u16 {
    let mut index = 0u16;
    let mut node = this.addr();
    while node != 0 && !node_is_empty(e, node) {
        if item == node_item(e, node) {
            return index;
        }
        index = index.wrapping_add(1);
        node = node_next(e, node);
    }
    e.call(PRINT_MESSAGE, &args![ITEM_NOT_FOUND_MESSAGE]);
    0
}

// Typed from 0083bac0
pub fn conversation_get_dialogue_item_by_index(
    e: &mut Engine,
    this: Ptr<Conversation>,
    index: u32,
) -> u32 {
    let mut at = 0i16;
    let mut node = this.addr();
    while node != 0 && !node_is_empty(e, node) {
        if at == low_u16(index) as i16 {
            return node_item(e, node);
        }
        at = at.wrapping_add(1);
        node = node_next(e, node);
    }
    e.call(PRINT_MESSAGE, &args![INDEX_TOO_LARGE_MESSAGE]);
    0
}

// Typed from 0083bb30
pub fn fn_0083bb30(e: &mut Engine, this: Ptr<Conversation>) -> u16 {
    let mut size = 0u16;
    let start = size;
    if has_block_headers(e) {
        size = size.wrapping_add(4);
        size = size.wrapping_add(2);
    }
    size = size.wrapping_add(2);
    let mut node = this.addr();
    while node != 0 && !node_is_empty(e, node) {
        let item = node_item(e, node);
        let item_size = typed_call!(
            super::FAMILY,
            0x0083_c9e0,
            super::dialogue_item::fn_0083c9e0(e, Ptr::new(item))
        );
        size = size.wrapping_add(item_size);
        node = node_next(e, node);
    }
    size = size.wrapping_add(2);
    if tracing(e) {
        let game = save_load(e);
        let info = typed_call!(
            crate::multibound::FAMILY,
            0x004f_d3e0,
            crate::multibound::getters::world_space(e, crate::word_as(game))
        );
        let length = u32::from(size).wrapping_sub(u32::from(start));
        if info != 0 {
            let (id, name, flags) = form_words(e, info);
            typed_call!(engine_core::typed::leaf::FAMILY, 0x0040_fbe0, engine_core::typed::leaf::nothing(e); words TEXT_SAVE_SIZE_FORM, length, id, name, flags, 0xc0u32, SOURCE_FILE);
        } else {
            typed_call!(engine_core::typed::leaf::FAMILY, 0x0040_fbe0, engine_core::typed::leaf::nothing(e); words TEXT_SAVE_SIZE, length, 0xc0u32, SOURCE_FILE);
        }
    }
    size
}

// Typed from 0083bc80
pub fn fn_0083bc80(e: &mut Engine, this: Ptr<Conversation>) {
    e.with_stack(0x20, |e, locals| {
        let l = locals.addr();
        let header = l;
        let count = l + 4;
        let index = l + 8;
        let block_size = l + 0xc;
        e.mem.set_u16(block_size, 0);
        let mut size_place = 0u32;
        let mut start = position(e);
        if tracing(e) {
            start = position(e);
        }
        if has_block_headers(e) {
            e.mem.set_u32(header, BLOCK_HEADER);
            let game = save_load(e);
            typed_call!(crate::forms::FAMILY, 0x0085_79b0, crate::forms::operations::tessaveloadgame_invoke_memcpy(e, crate::word_as(game), crate::word_as(header), 4u32));
            size_place = position(e);
            let game = save_load(e);
            typed_call!(crate::forms::FAMILY, 0x0085_79b0, crate::forms::operations::tessaveloadgame_invoke_memcpy(e, crate::word_as(game), crate::word_as(block_size), 2u32));
        }
        e.mem.set_u16(count, 0);
        let count_place = position(e);
        let game = save_load(e);
        typed_call!(crate::forms::FAMILY, 0x0085_79b0, crate::forms::operations::tessaveloadgame_invoke_memcpy(e, crate::word_as(game), crate::word_as(count), 2u32));
        let mut node = this.addr();
        while node != 0 && !node_is_empty(e, node) {
            let item = node_item(e, node);
            typed_call!(
                super::FAMILY,
                0x0083_ca90,
                super::dialogue_item::dialogue_item_save_game_ov1(e, Ptr::new(item))
            );
            let n = e.mem.u16(count).wrapping_add(1);
            e.mem.set_u16(count, n);
            node = node_next(e, node);
        }
        let n = e.mem.u16(count);
        e.mem.set_u16(count_place, n);
        e.mem.set_u16(index, 0xffff);
        if e.mem.u32(this.addr().wrapping_add(CURRENT_ITEM)) != 0 {
            let current = e.mem.u32(this.addr().wrapping_add(CURRENT_ITEM));
            let item = node_item(e, current);
            let at = typed_call!(
                super::FAMILY,
                0x0083_ba50,
                conversation_get_dialogue_item_index(e, this, item)
            );
            e.mem.set_u16(index, at);
        }
        let game = save_load(e);
        typed_call!(crate::forms::FAMILY, 0x0085_79b0, crate::forms::operations::tessaveloadgame_invoke_memcpy(e, crate::word_as(game), crate::word_as(index), 2u32));
        if tracing(e) {
            let end = position(e);
            let game = save_load(e);
            let info = typed_call!(crate::multibound::FAMILY, 0x004f_d3e0, crate::multibound::getters::world_space(e, crate::word_as(game)));
            let length = end.wrapping_sub(start);
            if info != 0 {
                let (id, name, flags) = form_words(e, info);
                typed_call!(engine_core::typed::leaf::FAMILY, 0x0040_fbe0, engine_core::typed::leaf::nothing(e); words TEXT_SAVE_GAME_FORM, length, id, name, flags, 0xe1u32, SOURCE_FILE);
            } else {
                typed_call!(engine_core::typed::leaf::FAMILY, 0x0040_fbe0, engine_core::typed::leaf::nothing(e); words TEXT_SAVE_GAME, length, 0xe1u32, SOURCE_FILE);
            }
        }
        if has_block_headers(e) {
            let end = position(e);
            if end > size_place.wrapping_add(0xffff) {
                e.call(
                    PRINT_MESSAGE,
                    &args![TEXT_BLOCK_TOO_LARGE, SOURCE_FILE, 0xe1u32],
                );
            }
            e.mem
                .set_u16(size_place, low_u16(end.wrapping_sub(size_place)));
        }
    });
}

// Typed from 0083bec0
/// `Conversation::LoadGame` (engine map; `thiscall`, plain `RET`), through the save/load game
/// object (`011de45c`): with block headers the 4-byte header (a message when it is not
/// `"KOLB"`, with the loaded form's id, name, byte `+9` and word `+5`, or the byte
/// `008df040`), then the 16-bit block size (its position kept); the 16-bit item count and
/// that many items (`0083cc10`); the 16-bit current index (`GetDialogueItemByIndex` and
/// `0083c8a0`, or `pCurrentItem` cleared for -1). With block headers, a message when the
/// position is past or short of the block's end.
///
/// The exception frame (`FS:[0]`) is not translated.
pub fn conversation_load_game(e: &mut Engine, this: Ptr<Conversation>) {
    e.with_stack(0x20, |e, locals| {
        let l = locals.addr();
        let header = l;
        let block_size = l + 4;
        let count = l + 8;
        let index = l + 0xc;
        let slot = l + 0x10;
        e.mem.set_u16(block_size, 0);
        let mut start = 0u32;
        if has_block_headers(e) {
            let game = save_load(e);
            typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(game),
                    crate::word_as(header),
                    4u32
                )
            );
            if e.mem.u32(header) != BLOCK_HEADER {
                let info = loading_form(e);
                if info != 0 {
                    let id = e.mem.u32(info);
                    let form = typed_call!(
                        crate::forms::FAMILY,
                        0x0048_39c0,
                        crate::forms::tesform::form_by_id(e, crate::word_as(id))
                    );
                    let word = e.mem.u32(info.wrapping_add(5));
                    let byte = u32::from(e.mem.u8(info.wrapping_add(9)));
                    let name = e.vcall(form, 0x130, &args![]).u32();
                    let id = e.mem.u32(info);
                    e.call(
                        PRINT_MESSAGE,
                        &args![
                            TEXT_BAD_HEADER_FORM,
                            SOURCE_FILE,
                            0xe7u32,
                            id,
                            name,
                            byte,
                            word
                        ],
                    );
                } else {
                    let byte = u32::from(save_version(e));
                    e.call(
                        PRINT_MESSAGE,
                        &args![TEXT_BAD_HEADER, SOURCE_FILE, 0xe7u32, byte],
                    );
                }
            }
            start = position(e);
            let game = save_load(e);
            typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(game),
                    crate::word_as(block_size),
                    2u32
                )
            );
        }
        let game = save_load(e);
        typed_call!(
            crate::forms::FAMILY,
            0x0085_79e0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                e,
                crate::word_as(game),
                crate::word_as(count),
                2u32
            )
        );
        let items = u32::from(e.mem.u16(count));
        load_items(e, this, items, slot, &|e, item| {
            typed_call!(
                super::FAMILY,
                0x0083_cc10,
                super::dialogue_item::dialogue_item_load_game(e, Ptr::new(item))
            );
        });
        let game = save_load(e);
        typed_call!(
            crate::forms::FAMILY,
            0x0085_79e0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                e,
                crate::word_as(game),
                crate::word_as(index),
                2u32
            )
        );
        if e.mem.u16(index) as i16 != -1 {
            let at = u32::from(e.mem.u16(index));
            let item = typed_call!(
                super::FAMILY,
                0x0083_bac0,
                conversation_get_dialogue_item_by_index(e, this, at)
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0083_c8a0,
                crate::interface::dialogue_item::dialogue_item_set_current_response(
                    e,
                    crate::word_as(this),
                    crate::word_as(item)
                )
            );
        } else {
            e.set(this, Conversation::pCurrentItem, 0);
        }
        if !has_block_headers(e) {
            return;
        }
        let end = position(e);
        let info = loading_form(e);
        let expected = u32::from(e.mem.u16(block_size)).wrapping_add(start);
        if info != 0 {
            let id = e.mem.u32(info);
            let form = typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(id))
            );
            let (text, amount) = if end > expected {
                (TEXT_OVERRUN_FORM, end.wrapping_sub(expected))
            } else if end < expected {
                (TEXT_UNDERRUN_FORM, expected.wrapping_sub(end))
            } else {
                return;
            };
            let word = e.mem.u32(info.wrapping_add(5));
            let byte = u32::from(e.mem.u8(info.wrapping_add(9)));
            let name = e.vcall(form, 0x130, &args![]).u32();
            let id = e.mem.u32(info);
            e.call(
                PRINT_MESSAGE,
                &args![text, amount, SOURCE_FILE, 0xfdu32, id, name, byte, word],
            );
        } else {
            let (text, amount) = if end > expected {
                (TEXT_OVERRUN, end.wrapping_sub(expected))
            } else if end < expected {
                (TEXT_UNDERRUN, expected.wrapping_sub(end))
            } else {
                return;
            };
            let byte = u32::from(save_version(e));
            e.call(
                PRINT_MESSAGE,
                &args![text, amount, SOURCE_FILE, 0xfdu32, byte],
            );
        }
    });
}

// Typed from 0083c220
pub fn fn_0083c220(e: &mut Engine, this: Ptr<Conversation>) {
    let mut node = this.addr();
    while node != 0 && !node_is_empty(e, node) {
        let item = node_item(e, node);
        typed_call!(
            super::FAMILY,
            0x0083_cdf0,
            super::dialogue_item::fn_0083cdf0(e, Ptr::new(item))
        );
        node = node_next(e, node);
    }
}

// Typed from 0083c270
pub fn conversation_save_game(e: &mut Engine, this: Ptr<Conversation>, buffer: u32) {
    let base = this.addr();
    let mut count = 0u32;
    let mark = typed_call!(
        crate::save::FAMILY,
        0x0086_5f20,
        crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
    );
    let mut node = base;
    while node != 0 {
        let item = node_item(e, node);
        if item != 0 {
            typed_call!(
                super::FAMILY,
                0x0083_ce40,
                super::dialogue_item::dialogue_item_save_game(e, Ptr::new(item), buffer)
            );
            count += 1;
        }
        node = node_next(e, node);
    }
    typed_call!(
        crate::save::FAMILY,
        0x0086_5ff0,
        crate::save::savegame_buffer::finish_variable_value(
            e,
            crate::word_as(buffer),
            crate::word_as(count),
            crate::word_as(mark)
        )
    );
    let index = if e.mem.u32(base.wrapping_add(CURRENT_ITEM)) != 0 {
        let current = e.mem.u32(base.wrapping_add(CURRENT_ITEM));
        let item = node_item(e, current);
        typed_call!(
            super::FAMILY,
            0x0083_ba50,
            conversation_get_dialogue_item_index(e, this, item)
        )
    } else {
        0xffff
    };
    e.with_stack(4, |e, value| {
        e.mem.set_u16(value.addr(), index);
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(value),
                2u32,
                0u32
            )
        );
    });
}

// Typed from 0083c330
/// `Conversation::LoadGame_ov2` (engine map; `thiscall`, `RET 4`: the load buffer): the
/// buffer's count (`00864a60`) of items, each a new `DialogueItem` loaded from the buffer
/// (`0083cf40`) and added; then the 16-bit current index read (`00864980`), made current when
/// it is not -1.
///
/// The exception frame (`FS:[0]`) is not translated.
pub fn conversation_load_game_ov2(e: &mut Engine, this: Ptr<Conversation>, buffer: u32) {
    e.with_stack(8, |e, locals| {
        let slot = locals.addr();
        let index = locals.addr() + 4;
        let items = typed_call!(
            crate::save::FAMILY,
            0x0086_4a60,
            crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
        );
        load_items(e, this, items, slot, &|e, item| {
            typed_call!(
                super::FAMILY,
                0x0083_cf40,
                super::dialogue_item::dialogue_item_load_game_ov2(e, Ptr::new(item), buffer)
            );
        });
        e.mem.set_u16(index, 0xffff);
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(index),
                2u32
            )
        );
        if e.mem.u16(index) as i16 != -1 {
            let at = u32::from(e.mem.u16(index));
            let item = typed_call!(
                super::FAMILY,
                0x0083_bac0,
                conversation_get_dialogue_item_by_index(e, this, at)
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0083_c8a0,
                crate::interface::dialogue_item::dialogue_item_set_current_response(
                    e,
                    crate::word_as(this),
                    crate::word_as(item)
                )
            );
        }
    });
}

// Typed from 0083c420
pub fn fn_0083c420(e: &mut Engine, this: Ptr<Conversation>, value: u32) {
    let mut node = this.addr();
    while node != 0 {
        let item = node_item(e, node);
        if item != 0 {
            typed_call!(
                super::FAMILY,
                0x0083_d0d0,
                super::dialogue_item::dialogue_item_init_load_game(e, Ptr::new(item), value)
            );
        }
        node = node_next(e, node);
    }
}

// Typed from 0083c470
pub fn conversation_precache_sounds(e: &mut Engine, this: Ptr<Conversation>) {
    let mut node = this.addr();
    while node != 0 && !node_is_empty(e, node) {
        if node != 0 && node_item(e, node) != 0 {
            let item = node_item(e, node);
            typed_call!(
                super::FAMILY,
                0x0083_d130,
                super::dialogue_run::fn_0083d130(e, Ptr::new(item))
            );
        }
        node = node_next(e, node);
    }
}

/// This file's typed functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0083_b830,
            conversation_conversation(Ptr<Conversation>) -> Ptr<Conversation>
        ),
        entry!(
            0x0083_b850,
            conversation_conversation_ov2(Ptr<Conversation>, u32, u32, u32) -> Ptr<Conversation>
        ),
        entry!(0x0083_b8d0, fn_0083b8d0(Ptr<Conversation>)),
        entry!(0x0083_b930, fn_0083b930(Ptr<Conversation>)),
        entry!(
            0x0083_b9a0,
            conversation_first_item(Ptr<Conversation>) -> bool
        ),
        entry!(
            0x0083_b9f0,
            conversation_next_item(Ptr<Conversation>) -> bool
        ),
        entry!(
            0x0083_ba50,
            conversation_get_dialogue_item_index(Ptr<Conversation>, u32) -> u16
        ),
        entry!(
            0x0083_bac0,
            conversation_get_dialogue_item_by_index(Ptr<Conversation>, u32) -> u32
        ),
        entry!(0x0083_bb30, fn_0083bb30(Ptr<Conversation>) -> u16),
        entry!(0x0083_bc80, fn_0083bc80(Ptr<Conversation>)),
        entry!(0x0083_bec0, conversation_load_game(Ptr<Conversation>)),
        entry!(0x0083_c220, fn_0083c220(Ptr<Conversation>)),
        entry!(0x0083_c270, conversation_save_game(Ptr<Conversation>, u32)),
        entry!(
            0x0083_c330,
            conversation_load_game_ov2(Ptr<Conversation>, u32)
        ),
        entry!(0x0083_c420, fn_0083c420(Ptr<Conversation>, u32)),
        entry!(0x0083_c470, conversation_precache_sounds(Ptr<Conversation>)),
    ]
}
