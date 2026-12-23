//! The `run_0083d130` unit (the translation is engine-fallout-interface's
//! `units/fallout_dialogue/run_0083d130.rs`, which this function replaces at the same address):
//! the sound precache of a dialogue item's responses.
//!
//! Native as the rest of the family is: the `BSSimpleList` node helpers (the item, the next
//! node, emptiness) and the word at +0 are read in place, and every call the exe makes stays a
//! call by address, in the exe's order.

use super::conversation::node_is_empty;
use super::conversation::node_next;
use super::dialogue_item::word_at_0;
use engine_core::prelude::*;

/// The audio object the precache is given (`00453a70`: the word at `011f6d98`).
const AUDIO_OBJECT: u32 = 0x011f_6d98;
/// The flags the precache gets.
const PRECACHE_FLAGS: u32 = 0x2010_0001;

/// The item of a list node (`006815c0`: the node itself), then read: the node's first word.
fn item_of(e: &mut Engine, node: u32) -> u32 {
    e.mem.u32(node)
}

// Typed from 0083d130
pub fn fn_0083d130(e: &mut Engine, this: Ptr) {
    let mut node = this.addr();
    while node != 0 && !node_is_empty(e, node) {
        let item = item_of(e, node);
        if word_at_0(e, item) != 0 {
            let item = item_of(e, node);
            let text = word_at_0(e, item);
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0044_a670,
                crate::forms::debug_string::text_length(e, crate::word_as(text))
            ) > 1
            {
                let item = e.mem.u32(node);
                let member = item.wrapping_add(0x10);
                let path = word_at_0(e, member);
                let audio = e.mem.u32(AUDIO_OBJECT);
                engine_core::typed_call!(
                    crate::audio::FAMILY,
                    0x00ad_8100,
                    crate::audio::bsaudio::bs_audio_precache_ov3(
                        e,
                        crate::word_as(audio),
                        crate::word_as(path),
                        crate::word_as(PRECACHE_FLAGS),
                        0u32
                    )
                );
            }
        }
        node = node_next(e, node);
    }
}

/// This file's typed functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0083_d130, fn_0083d130(Ptr))]
}
