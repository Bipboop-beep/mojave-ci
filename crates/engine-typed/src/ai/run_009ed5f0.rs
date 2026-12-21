use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The save-load object (`0x011de45c`) the package save code asks.
const SAVE_LOAD: u32 = 0x011d_e45c;
/// `TESSaveLoadGame::UseSaveGameBlocks` (`00862110`, Xbox PDB): `thiscall`; a `bool`.
const USE_SAVE_GAME_BLOCKS: u32 = 0x0086_2110;
/// `00825c00` (unnamed): `thiscall`; the save buffer's current position.
const SAVE_POSITION: u32 = 0x0082_5c00;
/// `008579b0` / `008579e0` (unnamed, `tessaveloadgame.cpp`): `thiscall`, two words
/// (`RET 8`): write and read (data, size).
const SAVE_WRITE: u32 = 0x0085_79b0;
const SAVE_READ: u32 = 0x0085_79e0;
/// The block tag `0x424c4f4b` written before and checked after a package's data.
const BLOCK_TAG: u32 = 0x424c_4f4b;
/// The `Setting` (`0x011de4e8`) whose byte (`00408d60`) turns the size reports on.
const SIZE_REPORT_SETTING: u32 = 0x011d_e4e8;
const SETTING_BYTE: u32 = 0x0040_8d60;
/// `004fd3e0` / `004fd3c0` (the first named `TES::GetWorldSpace` in the engine map;
/// folded getters): `thiscall` on the save-load object; the form being saved or loaded.
const SAVED_FORM: u32 = 0x004f_d3e0;
const LOADED_FORM: u32 = 0x004f_d3c0;
/// `004839c0` (unnamed, `tesform.cpp`): `cdecl`, one word (a form id); a form whose slot
/// `+0x130` gives its name.
const FORM_FOR_ID: u32 = 0x0048_39c0;
const REPORT: u32 = 0x005b_5e40;
/// `008df040` (unnamed, `highprocess.cpp`): `thiscall`; a byte for the report.
const FORM_TYPE_008DF040: u32 = 0x008d_f040;
/// The report texts: `"GetSaveSize(): %-5i for form %08X %s with flags ..."`
/// (`0x01012cb0`), `"GetSaveSize(): %-5i ending at line %i in file %s"` (`0x01012c78`),
/// the same two for `SaveGame()` (`0x010153a0`, `0x0101536c`), the save block overflow
/// (`0x01015318`), and the load checks (`0x01015718`, `0x010156a8`, `0x01015588`,
/// `0x01015500`, `0x010154a0`, `0x01015440`); the source file name (`0x01092ee8`).
const GET_SAVE_SIZE_FORM: u32 = 0x0101_2cb0;
const GET_SAVE_SIZE_LINE: u32 = 0x0101_2c78;
const SAVE_GAME_FORM: u32 = 0x0101_53a0;
const SAVE_GAME_LINE: u32 = 0x0101_536c;
const SAVE_BLOCK_OVERFLOW: u32 = 0x0101_5318;
const LOAD_BAD_TAG_FORM: u32 = 0x0101_5718;
const LOAD_BAD_TAG: u32 = 0x0101_56a8;
const LOAD_OVER_FORM: u32 = 0x0101_5588;
const LOAD_UNDER_FORM: u32 = 0x0101_5500;
const LOAD_OVER: u32 = 0x0101_54a0;
const LOAD_UNDER: u32 = 0x0101_5440;
const SOURCE_FILE: u32 = 0x0109_2ee8;
/// `00678fd0` (unnamed, `package.cpp`): `thiscall`; the base package's save size (16-bit).
const PACKAGE_SAVE_SIZE: u32 = 0x0067_8fd0;
/// `00679120` (unnamed, `package.cpp`): `thiscall`; the base package's save.
const PACKAGE_SAVE: u32 = 0x0067_9120;
/// `TESPackage::LoadGame` (`00679340`, engine map): `thiscall`.
const PACKAGE_LOAD: u32 = 0x0067_9340;
/// `TESForm::SaveGameDataOLD` (`00484ce0`) and `TESForm::LoadGameDataOLD` (`00484d00`),
/// engine map: `thiscall`, two words (`RET 8`).
const SAVE_GAME_DATA_OLD: u32 = 0x0048_4ce0;
const LOAD_GAME_DATA_OLD: u32 = 0x0048_4d00;

/// The form `004839c0` finds for the id at `form`, its name (slot `+0x130`), and the
/// words the reports pass: the id (`+0`), the byte at `+9` and the word at `+5`
/// (unaligned).
fn form_report_words(e: &mut Engine, form: u32) -> (u32, u32, u32, u32) {
    let id = e.mem.u32(form);
    let named = typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    )
    .into_ret()
    .u32();
    named_report_words(e, form, named)
}

/// [`form_report_words`] with the form `004839c0` found already.
fn named_report_words(e: &mut Engine, form: u32, named: u32) -> (u32, u32, u32, u32) {
    let word = e.mem.u32(form + 0x5);
    let byte = u32::from(e.mem.u8(form + 0x9));
    let name = e.vcall(named, 0x130, &[]).u32();
    let id = e.mem.u32(form);
    (id, name, byte, word)
}

// Typed from 009ed5f0
/// Unnamed in the engine map (`ECX` only; the `DialoguePackage` save size): the base
/// package's (`00678fd0`), plus 6 with save blocks (`00862110`; the tag and the length),
/// plus 0xc (the point at `+0x80`), all 16-bit. With the size-report setting
/// (`0x011de4e8`) the added size is reported (`Error`, line 0xd3) for the form being saved
/// (`004fd3e0`) or without one.
pub fn fn_009ed5f0(e: &mut Engine, this: Ptr) -> u16 {
    let mut size = 0u16;
    let base_size = typed_call!(
        crate::forms::FAMILY,
        0x0067_8fd0,
        crate::forms::package_save::save_size(e, crate::word_as(this))
    )
    .into_ret()
    .u16();
    size = size.wrapping_add(base_size);
    let base = size;
    let save_load = e.mem.u32(SAVE_LOAD);
    if typed_call!(
        crate::forms::FAMILY,
        0x0086_2110,
        crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
            e,
            crate::word_as(save_load)
        )
    )
    .into_ret()
    .u8()
        != 0
    {
        size = size.wrapping_add(4);
        size = size.wrapping_add(2);
    }
    size = size.wrapping_add(0xc);
    let enabled = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(SIZE_REPORT_SETTING))
    )
    .into_ret()
    .u32();
    if e.mem.u8(enabled) != 0 {
        let added = u32::from(size).wrapping_sub(u32::from(base));
        let save_load = e.mem.u32(SAVE_LOAD);
        let form = typed_call!(
            crate::multibound::FAMILY,
            0x004f_d3e0,
            crate::multibound::getters::world_space(e, crate::word_as(save_load))
        )
        .into_ret()
        .u32();
        if form != 0 {
            let id = e.mem.u32(form);
            let named = typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(id))
            )
            .into_ret()
            .u32();
            let word = e.mem.u32(form + 0x5);
            let name = e.vcall(named, 0x130, &[]).u32();
            let id = e.mem.u32(form);
            typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words GET_SAVE_SIZE_FORM, added, id, name, word, 0xd3u32, SOURCE_FILE);
        } else {
            typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words GET_SAVE_SIZE_LINE, added, 0xd3u32, SOURCE_FILE);
        }
    }
    size
}

// Typed from 009ed700
/// Unnamed in the engine map (`ECX` only; the `DialoguePackage` save): the base package's
/// (`00679120`); with save blocks the tag `0x424c4f4b` and a 16-bit length placeholder
/// (`008579b0`) whose position (`00825c00`) is kept; a 16-bit 0; the point at `+0x80`
/// (`TESForm::SaveGameDataOLD`, 0xc bytes). With the size-report setting the size written
/// is reported (`Error`, line 0x106). With save blocks the placeholder at the kept
/// position then gets the block's length (a report, line 0x106, when it is above 0xffff).
pub fn fn_009ed700(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::forms::FAMILY,
        0x0067_9120,
        crate::forms::package_save::save_old(e, crate::word_as(this))
    );
    e.with_stack(0x10, |e, frame| {
        let length = frame.addr();
        let tag = frame.addr() + 0x4;
        let zero = frame.addr() + 0x8;
        e.mem.set_u16(length, 0);
        let mut position = 0u32;
        let save_load = e.mem.u32(SAVE_LOAD);
        let mut start = typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(save_load))).into_ret().u32();
        let enabled = typed_call!(crate::game_update::FAMILY, 0x0040_8d60, crate::game_update::readers::setting_byte(e, crate::word_as(SIZE_REPORT_SETTING))).into_ret().u32();
        if e.mem.u8(enabled) != 0 {
            let save_load = e.mem.u32(SAVE_LOAD);
            start = typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(save_load))).into_ret().u32();
        }
        let save_load = e.mem.u32(SAVE_LOAD);
        if typed_call!(crate::forms::FAMILY, 0x0086_2110, crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(e, crate::word_as(save_load))).into_ret().u8() != 0 {
            e.mem.set_u32(tag, BLOCK_TAG);
            let save_load = e.mem.u32(SAVE_LOAD);
            typed_call!(crate::forms::FAMILY, 0x0085_79b0, crate::forms::operations::tessaveloadgame_invoke_memcpy(e, crate::word_as(save_load), crate::word_as(tag), crate::word_as(4u32)));
            let save_load = e.mem.u32(SAVE_LOAD);
            position = typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(save_load))).into_ret().u32();
            let save_load = e.mem.u32(SAVE_LOAD);
            typed_call!(crate::forms::FAMILY, 0x0085_79b0, crate::forms::operations::tessaveloadgame_invoke_memcpy(e, crate::word_as(save_load), crate::word_as(length), crate::word_as(2u32)));
        }
        e.mem.set_u16(zero, 0);
        let save_load = e.mem.u32(SAVE_LOAD);
        let _zero_position = typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(save_load))).into_ret().u32();
        let save_load = e.mem.u32(SAVE_LOAD);
        typed_call!(crate::forms::FAMILY, 0x0085_79b0, crate::forms::operations::tessaveloadgame_invoke_memcpy(e, crate::word_as(save_load), crate::word_as(zero), crate::word_as(2u32)));
        typed_call!(crate::forms::FAMILY, 0x0048_4ce0, crate::forms::tesform::save_game_data_old(e, crate::word_as(this), crate::word_as(this.addr() + 0x80), crate::word_as(0xcu32)));
        let enabled = typed_call!(crate::game_update::FAMILY, 0x0040_8d60, crate::game_update::readers::setting_byte(e, crate::word_as(SIZE_REPORT_SETTING))).into_ret().u32();
        if e.mem.u8(enabled) != 0 {
            let save_load = e.mem.u32(SAVE_LOAD);
            let end = typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(save_load))).into_ret().u32();
            let save_load = e.mem.u32(SAVE_LOAD);
            let form = typed_call!(crate::multibound::FAMILY, 0x004f_d3e0, crate::multibound::getters::world_space(e, crate::word_as(save_load))).into_ret().u32();
            let written = end.wrapping_sub(start);
            if form != 0 {
                let id = e.mem.u32(form);
                let named = typed_call!(crate::forms::FAMILY, 0x0048_39c0, crate::forms::tesform::form_by_id(e, crate::word_as(id))).into_ret().u32();
                let word = e.mem.u32(form + 0x5);
                let name = e.vcall(named, 0x130, &[]).u32();
                let id = e.mem.u32(form);
                typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words SAVE_GAME_FORM, written, id, name, word, 0x106u32, SOURCE_FILE);
            } else {
                typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words SAVE_GAME_LINE, written, 0x106u32, SOURCE_FILE);
            }
        }
        let save_load = e.mem.u32(SAVE_LOAD);
        if typed_call!(crate::forms::FAMILY, 0x0086_2110, crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(e, crate::word_as(save_load))).into_ret().u8() != 0 {
            let save_load = e.mem.u32(SAVE_LOAD);
            let current = typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(save_load))).into_ret().u32();
            let kept = position;
            if current > kept.wrapping_add(0xffff) {
                e.call(REPORT, &args![SAVE_BLOCK_OVERFLOW, SOURCE_FILE, 0x106u32]);
            }
            e.mem.set_u16(position, current.wrapping_sub(kept) as u16);
        }
    });
}

// Typed from 009ed8d0
/// Unnamed in the engine map (`ECX` only; the `DialoguePackage` load): the base package's
/// (`TESPackage::LoadGame`); with save blocks the tag (reported when it is not
/// `0x424c4f4b`, line 0x10e, for the form being loaded `004fd3c0` or with `008df040`'s
/// byte) and the 16-bit block length (`008579e0`, its position kept); the point at
/// `+0x80` (`TESForm::LoadGameDataOLD`, 0xc bytes). With save blocks, a position after the
/// load other than the kept position plus the length is reported (line 0x136; by how
/// much, past or short).
pub fn fn_009ed8d0(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::forms::FAMILY,
        0x0067_9340,
        crate::forms::package_save::load_old(e, crate::word_as(this))
    );
    e.with_stack(0x8, |e, frame| {
        let length = frame.addr();
        let tag = frame.addr() + 0x4;
        e.mem.set_u16(length, 0);
        let mut start = 0u32;
        let save_load = e.mem.u32(SAVE_LOAD);
        if typed_call!(
            crate::forms::FAMILY,
            0x0086_2110,
            crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
                e,
                crate::word_as(save_load)
            )
        )
        .into_ret()
        .u8()
            != 0
        {
            let save_load = e.mem.u32(SAVE_LOAD);
            typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(save_load),
                    crate::word_as(tag),
                    crate::word_as(4u32)
                )
            );
            if e.mem.u32(tag) != BLOCK_TAG {
                let save_load = e.mem.u32(SAVE_LOAD);
                let form = typed_call!(
                    crate::forms::FAMILY,
                    0x004f_d3c0,
                    crate::forms::fields::read_u32_at_84(e, crate::word_as(save_load))
                )
                .into_ret()
                .u32();
                if form != 0 {
                    let (id, name, byte, word) = form_report_words(e, form);
                    e.call(
                        REPORT,
                        &args![
                            LOAD_BAD_TAG_FORM,
                            SOURCE_FILE,
                            0x10eu32,
                            id,
                            name,
                            byte,
                            word
                        ],
                    );
                } else {
                    let save_load = e.mem.u32(SAVE_LOAD);
                    let kind = u32::from(
                        typed_call!(
                            crate::ai::FAMILY,
                            0x008d_f040,
                            crate::ai::fields::highprocess_read_u8_at_80(
                                e,
                                crate::word_as(save_load)
                            )
                        )
                        .into_ret()
                        .u8(),
                    );
                    e.call(REPORT, &args![LOAD_BAD_TAG, SOURCE_FILE, 0x10eu32, kind]);
                }
            }
            let save_load = e.mem.u32(SAVE_LOAD);
            start = typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(save_load))
            )
            .into_ret()
            .u32();
            let save_load = e.mem.u32(SAVE_LOAD);
            typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(save_load),
                    crate::word_as(length),
                    crate::word_as(2u32)
                )
            );
        }
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4d00,
            crate::forms::tesform::load_game_data_old(
                e,
                crate::word_as(this),
                crate::word_as(this.addr() + 0x80),
                crate::word_as(0xcu32)
            )
        );
        let save_load = e.mem.u32(SAVE_LOAD);
        if typed_call!(
            crate::forms::FAMILY,
            0x0086_2110,
            crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
                e,
                crate::word_as(save_load)
            )
        )
        .into_ret()
        .u8()
            == 0
        {
            return;
        }
        let save_load = e.mem.u32(SAVE_LOAD);
        let current = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(save_load))
        )
        .into_ret()
        .u32();
        let save_load = e.mem.u32(SAVE_LOAD);
        let form = typed_call!(
            crate::forms::FAMILY,
            0x004f_d3c0,
            crate::forms::fields::read_u32_at_84(e, crate::word_as(save_load))
        )
        .into_ret()
        .u32();
        let expected = u32::from(e.mem.u16(length)).wrapping_add(start);
        if form != 0 {
            let id = e.mem.u32(form);
            let named = typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(id))
            )
            .into_ret()
            .u32();
            if current > expected {
                let (id, name, byte, word) = named_report_words(e, form, named);
                let expected = u32::from(e.mem.u16(length)).wrapping_add(start);
                e.call(
                    REPORT,
                    &args![
                        LOAD_OVER_FORM,
                        current.wrapping_sub(expected),
                        SOURCE_FILE,
                        0x136u32,
                        id,
                        name,
                        byte,
                        word
                    ],
                );
            } else if current < expected {
                let (id, name, byte, word) = named_report_words(e, form, named);
                let expected = u32::from(e.mem.u16(length)).wrapping_add(start);
                e.call(
                    REPORT,
                    &args![
                        LOAD_UNDER_FORM,
                        expected.wrapping_sub(current),
                        SOURCE_FILE,
                        0x136u32,
                        id,
                        name,
                        byte,
                        word
                    ],
                );
            }
        } else if current > expected {
            let save_load = e.mem.u32(SAVE_LOAD);
            let kind = u32::from(
                typed_call!(
                    crate::ai::FAMILY,
                    0x008d_f040,
                    crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load))
                )
                .into_ret()
                .u8(),
            );
            e.call(
                REPORT,
                &args![
                    LOAD_OVER,
                    current.wrapping_sub(expected),
                    SOURCE_FILE,
                    0x136u32,
                    kind
                ],
            );
        } else if current < expected {
            let save_load = e.mem.u32(SAVE_LOAD);
            let kind = u32::from(
                typed_call!(
                    crate::ai::FAMILY,
                    0x008d_f040,
                    crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load))
                )
                .into_ret()
                .u8(),
            );
            e.call(
                REPORT,
                &args![
                    LOAD_UNDER,
                    expected.wrapping_sub(current),
                    SOURCE_FILE,
                    0x136u32,
                    kind
                ],
            );
        }
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x009e_d5f0, fn_009ed5f0(Ptr) -> u16),
        entry!(0x009e_d700, fn_009ed700(Ptr)),
        entry!(0x009e_d8d0, fn_009ed8d0(Ptr)),
    ]
}
