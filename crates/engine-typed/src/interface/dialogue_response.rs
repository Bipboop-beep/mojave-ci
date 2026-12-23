//! The `DialogueResponse` unit (the translation is engine-fallout-interface's
//! `units/fallout_dialogue/dialogueresponse.rs`, which these functions replace at the same
//! addresses): the response's constructors, its older save format's size, writer and reader,
//! its newer writer and reader, and the string-length forwarder.
//!
//! Native as the rest of the family is: the plain word reads and the `BSStringT` constructor
//! are done in place, the family's own functions are called with `typed_call!`, and every
//! other call the exe makes stays a call by address, in the exe's order. The exception
//! frames (`FS:[0]` and the /GS cookie check) are not translated, as in the translation.

use super::dialogue_item::cast_form;
use super::dialogue_item::word_at_0;
use engine_core::prelude::*;
use engine_core::typed_call;

layout! {
    /// `DialogueResponse` (Xbox PDB), 0x2c bytes (the PC code allocates 0x2c).
    pub struct DialogueResponse: 0x2c {
        /// `cText` (Xbox PDB): a `BSStringT<char>`.
        0x00 cText: u32,
        /// `eEmotion` (Xbox PDB).
        0x08 eEmotion: u32,
        /// `uiEmotion` (Xbox PDB).
        0x0C uiEmotion: u32,
        /// `cVoice` (Xbox PDB): a `BSStringT<char>`.
        0x10 cVoice: u32,
        /// `pSpeakerIdle` (Xbox PDB): `TESIdleForm*`.
        0x18 pSpeakerIdle: u32,
        /// `pListenIdle` (Xbox PDB): `TESIdleForm*`.
        0x1C pListenIdle: u32,
        /// `pVoiceSound` (Xbox PDB): `TESSound*`.
        0x20 pVoiceSound: u32,
        /// `bUseEmotion` (Xbox PDB).
        0x24 bUseEmotion: u8,
        /// `nResponseID` (Xbox PDB).
        0x28 nResponseID: u32,
    }
}

/// The `BSStringT<char>` `Set` from a C string `004037f0` (`thiscall`, two words), `Set` from a
/// string `00438470` (`thiscall`, one word) and the destructor `004037d0`.
/// The constructor's `RET 0x14` (`0x83D413`, JohnnyGuitar's `DialogueResponseOverride` jump): a
/// seam on both paths with the response and the five arguments.
const RESPONSE_BUILT_SITE: u32 = 0x0083_d413;
/// `TESTopic::GetOwnerTopic` (engine map, `0061a310`, `cdecl`, one word).
const GET_OWNER_TOPIC: u32 = 0x0061_a310;
/// The save/load singleton holder (`011de45c`) and its `thiscall` write (`008579b0`) and read
/// (`008579e0`), both (address, size).
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
/// The empty C string (`01011584`).
const EMPTY_STRING: u32 = 0x0101_1584;
const IDLE_TYPE: u32 = 0x0118_6a18;
const SOUND_TYPE: u32 = 0x0118_32fc;
/// The security cookie (`011c16bc`) and `__security_check_cookie` (`00ec408c`, fastcall).
const SECURITY_COOKIE: u32 = 0x011c_16bc;

/// The word at +4 (`00726070`).
fn word_at_4(e: &mut Engine, at: u32) -> u32 {
    e.mem.u32(at.wrapping_add(4))
}

/// The word at +0x20 (`007af430`).
fn word_at_20(e: &mut Engine, at: u32) -> u32 {
    e.mem.u32(at.wrapping_add(0x20))
}

/// `BSStringT<char>`'s constructor (`004037b0`, which the family does in place): the 8 bytes
/// of an empty string.
fn string_construct(e: &mut Engine, string: u32) {
    e.mem.set_u32(string, 0);
    e.mem.set_u16(string.wrapping_add(4), 0);
    e.mem.set_u16(string.wrapping_add(6), 0);
}

/// `memset(at, 0, count)` (`00403d30` forwards to the runtime's `_memset`).
pub(super) fn zero_bytes(e: &mut Engine, at: u32, count: u32) {
    let mut i = 0;
    while i < count {
        e.mem.set_u8(at.wrapping_add(i), 0);
        i += 1;
    }
}

/// The save/load singleton.
fn save_load(e: &Engine) -> u32 {
    e.global::<u32>(SAVE_LOAD_GAME)
}

// Typed from 0083d890
/// A forwarder: it hands `this` (`ECX`) to `004048e0` of unit effectitem (the cached string
/// length, calculated when the field holds the sentinel 0xffff), and returns its result (a
/// `u32`).
pub fn fn_0083d890(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        crate::magic::FAMILY,
        0x0040_48e0,
        crate::magic::methods::effectitem_query_offset(e, crate::word_as(this))
    )
}

// Typed from 0083d1e0
/// `DialogueResponse::DialogueResponse` (engine map; `thiscall`): constructs `cText` and
/// `cVoice` (`004037b0`) and clears the two idles, `eEmotion`, `uiEmotion`, the voice sound and
/// `nResponseID` (`bUseEmotion` is left as it is). Returns `this`.
///
/// The exception frame (`FS:[0]`) is not translated.
pub fn dialogue_response_default_constructor(
    e: &mut Engine,
    this: Ptr<DialogueResponse>,
) -> Ptr<DialogueResponse> {
    string_construct(e, this.addr());
    string_construct(e, this.addr().wrapping_add(0x10));
    e.set(this, DialogueResponse::pSpeakerIdle, 0);
    e.set(this, DialogueResponse::pListenIdle, 0);
    e.set(this, DialogueResponse::eEmotion, 0);
    e.set(this, DialogueResponse::uiEmotion, 0);
    e.set(this, DialogueResponse::pVoiceSound, 0);
    e.set(this, DialogueResponse::nResponseID, 0);
    this
}

// Typed from 0083d420
pub fn fn_0083d420(e: &mut Engine, this: Ptr<DialogueResponse>) -> u16 {
    let mut size = 0u16;
    for string in [0u32, 0x10] {
        #[allow(clippy::cast_possible_truncation)]
        let length = typed_call!(
            super::FAMILY,
            0x0083_d890,
            fn_0083d890(e, Ptr::new(this.addr().wrapping_add(string)))
        ) as u8;
        size = size.wrapping_add(u16::from(length)).wrapping_add(1);
    }
    size.wrapping_add(4).wrapping_add(4)
}

// Typed from 0083d490
pub fn fn_0083d490(e: &mut Engine, this: Ptr<DialogueResponse>) {
    e.with_stack(4, |e, length_at| {
        for string in [0u32, 0x10] {
            let string = this.addr().wrapping_add(string);
            #[allow(clippy::cast_possible_truncation)]
            let length =
                typed_call!(super::FAMILY, 0x0083_d890, fn_0083d890(e, Ptr::new(string))) as u8;
            e.mem.set_u8(length_at.addr(), length);
            let saver = save_load(e);
            typed_call!(
                crate::forms::FAMILY,
                0x0085_79b0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy(
                    e,
                    crate::word_as(saver),
                    crate::word_as(length_at),
                    1u32
                )
            );
            let length = e.mem.u8(length_at.addr());
            if length != 0 {
                let chars = word_at_0(e, string);
                let saver = save_load(e);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0085_79b0,
                    crate::forms::operations::tessaveloadgame_invoke_memcpy(
                        e,
                        crate::word_as(saver),
                        crate::word_as(chars),
                        u32::from(length)
                    )
                );
            }
        }
    });
    for offset in [8u32, 0xc] {
        let saver = save_load(e);
        typed_call!(
            crate::forms::FAMILY,
            0x0085_79b0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy(
                e,
                crate::word_as(saver),
                crate::word_as(this.addr().wrapping_add(offset)),
                4u32
            )
        );
    }
}

// Typed from 0083d550
/// Unnamed (`thiscall`): loads the response the older way through the `TESSaveLoadGame` at
/// `011de45c`: for `cText` and `cVoice` a length byte and, when not 0, that many characters into
/// a zeroed 0x104-byte stack buffer (`memset`), the string set from it (`004037f0` with 0); a 0
/// length sets the empty string (`01011584`). Then `eEmotion` and `uiEmotion` (4 bytes each).
///
/// The /GS cookie check is not translated.
pub fn fn_0083d550(e: &mut Engine, this: Ptr<DialogueResponse>) {
    let cookie = e.global::<u32>(SECURITY_COOKIE);
    e.with_stack(0x210, |e, frame| {
        let lengths = frame.addr();
        let buffers = [frame.addr() + 4, frame.addr() + 0x108];
        for (k, string) in [0u32, 0x10].into_iter().enumerate() {
            let length_at = lengths + crate::crt::small(k);
            let loader = save_load(e);
            typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(loader),
                    crate::word_as(length_at),
                    1u32
                )
            );
            let length = e.mem.u8(length_at);
            let target = this.addr().wrapping_add(string);
            if length != 0 {
                let buffer = buffers[k];
                zero_bytes(e, buffer, 0x104);
                let length = e.mem.u8(length_at);
                let loader = save_load(e);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0085_79e0,
                    crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                        e,
                        crate::word_as(loader),
                        crate::word_as(buffer),
                        u32::from(length)
                    )
                );
                engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37f0,
                    crate::magic::effect_processing::bs_string_set(
                        e,
                        crate::word_as(target),
                        crate::word_as(buffer),
                        crate::word_as(0u32)
                    )
                );
            } else {
                engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37f0,
                    crate::magic::effect_processing::bs_string_set(
                        e,
                        crate::word_as(target),
                        crate::word_as(EMPTY_STRING),
                        crate::word_as(0u32)
                    )
                );
            }
        }
    });
    for offset in [8u32, 0xc] {
        let loader = save_load(e);
        typed_call!(
            crate::forms::FAMILY,
            0x0085_79e0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                e,
                crate::word_as(loader),
                crate::word_as(this.addr().wrapping_add(offset)),
                4u32
            )
        );
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00ec_408c,
        crate::dispatch::methods::security_check_cookie(e, crate::word_as(cookie))
    );
}

// Typed from 0083d280
/// The `DialogueResponse` constructor (unnamed in the engine map; `DialogueItem`'s
/// constructor calls it on 0x2c-byte blocks; `thiscall`, `RET 0x14`: quest, an unread
/// word, info, speaker, the response record). Constructs `cText` and `cVoice`. Without a
/// record it clears the idles, emotion, sound and id and sets `bUseEmotion`. With one:
/// `cText` is set from the record's text (`TESResponse::GetResponseText` into a stack
/// string, `0083d8b0` into a second one, `BSStringT::Set`), the emotion from its words +0
/// and +4, `cVoice` from `00616f40` (speaker, quest, the info's owner topic, info), and the
/// idles, sound, `bUseEmotion` and `nResponseID` from the record's getters. Returns `this`.
///
/// The exception frame (`FS:[0]`) is not translated.
pub fn dialogue_response_constructor(
    e: &mut Engine,
    this: Ptr<DialogueResponse>,
    quest: u32,
    topic: u32,
    info: u32,
    speaker: u32,
    record: u32,
) -> Ptr<DialogueResponse> {
    let text = this.addr() + DialogueResponse::cText.off;
    let voice = this.addr() + DialogueResponse::cVoice.off;
    string_construct(e, text);
    string_construct(e, voice);
    if record == 0 {
        e.set(this, DialogueResponse::pSpeakerIdle, 0);
        e.set(this, DialogueResponse::pListenIdle, 0);
        e.set(this, DialogueResponse::eEmotion, 0);
        e.set(this, DialogueResponse::uiEmotion, 0);
        e.set(this, DialogueResponse::pVoiceSound, 0);
        e.set(this, DialogueResponse::bUseEmotion, 1);
        e.set(this, DialogueResponse::nResponseID, 0);
        e.site(
            RESPONSE_BUILT_SITE,
            &[this.addr(), quest, topic, info, speaker, record],
        );
        return this;
    }
    e.with_stack(0x10, |e, locals| {
        let shown = locals.addr();
        let raw = shown + 8;
        string_construct(e, raw);
        let response_text = typed_call!(
            crate::forms::FAMILY,
            0x0061_6de0,
            crate::forms::methods::tes_response_get_response_text(e, crate::word_as(record))
        );
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(raw),
                crate::word_as(response_text),
                crate::word_as(0u32)
            )
        );
        let shown = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0083_d8b0,
            crate::dispatch::object_callbacks::initialize(
                e,
                crate::word_as(raw),
                crate::word_as(shown)
            )
        )
        .addr();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0043_8470,
            crate::extra_data::object_templates::bs_string_t_set(
                e,
                crate::word_as(text),
                crate::word_as(shown)
            )
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(locals))
        );
        let emotion = word_at_0(e, record);
        e.set(this, DialogueResponse::eEmotion, emotion);
        let value = word_at_4(e, record);
        e.set(this, DialogueResponse::uiEmotion, value);
        let owner = e.call(GET_OWNER_TOPIC, &args![info]).u32();
        typed_call!(
            crate::forms::FAMILY,
            0x0061_6f40,
            crate::forms::operations::tesresponse_test_form_type(
                e,
                crate::word_as(record),
                crate::word_as(speaker),
                crate::word_as(quest),
                crate::word_as(owner),
                crate::word_as(info),
                crate::word_as(voice)
            )
        );
        let idle = word_at_20(e, record);
        e.set(this, DialogueResponse::pSpeakerIdle, idle);
        // 0059bb30: the word at +0x24.
        let idle = e.mem.u32(record.wrapping_add(0x24));
        e.set(this, DialogueResponse::pListenIdle, idle);
        // 0044edb0: the word at +0x10.
        let sound = e.mem.u32(record.wrapping_add(0x10));
        e.set(this, DialogueResponse::pVoiceSound, sound);
        // 00843150: the byte at +0x14.
        let use_emotion = e.mem.u8(record.wrapping_add(0x14));
        e.set(this, DialogueResponse::bUseEmotion, use_emotion);
        let id = u32::from(typed_call!(
            crate::forms::FAMILY,
            0x0061_74b0,
            crate::forms::records::get_tes_response_uc_response_id(e, crate::word_as(record))
        ));
        e.set(this, DialogueResponse::nResponseID, id);
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(raw))
        );
    });
    e.site(
        RESPONSE_BUILT_SITE,
        &[this.addr(), quest, topic, info, speaker, record],
    );
    this
}

// Typed from 0083d690
pub fn dialogue_response_save_game(e: &mut Engine, this: Ptr<DialogueResponse>, buffer: u32) {
    for string in [0u32, 0x10] {
        let chars = word_at_0(e, this.addr().wrapping_add(string));
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e70,
            crate::save::savegame_buffer::save_string(
                e,
                crate::word_as(buffer),
                crate::word_as(chars),
                0u32
            )
        );
    }
    for (offset, size) in [(8u32, 4u32), (0xc, 4), (0x24, 1)] {
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(this.addr().wrapping_add(offset)),
                crate::word_as(size),
                0u32
            )
        );
    }
    for field in [
        DialogueResponse::pSpeakerIdle,
        DialogueResponse::pListenIdle,
        DialogueResponse::pVoiceSound,
    ] {
        let form = e.get(this, field);
        typed_call!(
            crate::save::FAMILY,
            0x0086_5df0,
            crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(form), 0u32)
        );
    }
}

// Typed from 0083d740
/// `DialogueResponse::LoadGame` (engine map; `thiscall`, `RET 4`: the load buffer): `cText` and
/// `cVoice` from `LoadString` (into one 0x3ec-byte stack buffer, then `004037f0` with 0),
/// `eEmotion` and `uiEmotion` (4 bytes each) and `bUseEmotion` (1 byte), then the two idles and
/// the voice sound from `LoadFormID`, each cast to its type.
///
/// The /GS cookie check is not translated.
pub fn dialogue_response_load_game(e: &mut Engine, this: Ptr<DialogueResponse>, buffer: u32) {
    let cookie = e.global::<u32>(SECURITY_COOKIE);
    let base = this.addr();
    e.with_stack(0x3ec, |e, text| {
        for string in [0u32, 0x10] {
            typed_call!(
                crate::save::FAMILY,
                0x0086_49a0,
                crate::save::load_game_buffer::bgs_load_game_buffer_load_string(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(text)
                )
            );
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_37f0,
                crate::magic::effect_processing::bs_string_set(
                    e,
                    crate::word_as(base + string),
                    crate::word_as(text),
                    crate::word_as(0u32)
                )
            );
        }
    });
    for (offset, size) in [(8u32, 4u32), (0xc, 4), (0x24, 1)] {
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(base + offset),
                crate::word_as(size)
            )
        );
    }
    for (field, target) in [
        (DialogueResponse::pSpeakerIdle, IDLE_TYPE),
        (DialogueResponse::pListenIdle, IDLE_TYPE),
        (DialogueResponse::pVoiceSound, SOUND_TYPE),
    ] {
        let form = typed_call!(
            crate::save::FAMILY,
            0x0086_48a0,
            crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
        );
        let cast = cast_form(e, form, target);
        e.set(this, field, cast);
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00ec_408c,
        crate::dispatch::methods::security_check_cookie(e, crate::word_as(cookie))
    );
}

/// This file's typed functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0083_d890, fn_0083d890(Ptr) -> u32),
        entry!(
            0x0083_d1e0,
            dialogue_response_default_constructor(Ptr<DialogueResponse>) -> Ptr<DialogueResponse>
        ),
        entry!(0x0083_d420, fn_0083d420(Ptr<DialogueResponse>) -> u16),
        entry!(0x0083_d490, fn_0083d490(Ptr<DialogueResponse>)),
        entry!(0x0083_d550, fn_0083d550(Ptr<DialogueResponse>)),
        entry!(
            0x0083_d280,
            dialogue_response_constructor(
                Ptr<DialogueResponse>,
                u32,
                u32,
                u32,
                u32,
                u32,
            ) -> Ptr<DialogueResponse>
        ),
        entry!(
            0x0083_d690,
            dialogue_response_save_game(Ptr<DialogueResponse>, u32)
        ),
        entry!(
            0x0083_d740,
            dialogue_response_load_game(Ptr<DialogueResponse>, u32)
        ),
    ]
}
