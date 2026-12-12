//! The save game's sized values (`fallout_misc/bgssaveloaddefines.rs`): a size type (0, 1, 2:
//! one, two or four bytes) chosen by the value, and the variable-sized value whose low two bits
//! are its size type, each followed by a `|` separator in a buffer; the file wrappers and the
//! warning they and the location lookup go through.
//!
//! Each function keeps the translation's body and call structure. Integer and pointer work only:
//! every function is exact.

use engine_core::ptr::Ptr;
use engine_core::{args, Engine, Ret};

/// The bytes of each size type (`011a2040`, three words: 1, 2, 4).
const SIZE_TYPE_SIZES: u32 = 0x011a_2040;
/// The save/load error report (`cdecl`: format, ...).
const SAVE_LOAD_ERROR: u32 = 0x0084_5cc0;
/// The error formats for a value too large to save and for a missing separator.
const FORMAT_VALUE_TOO_LARGE: u32 = 0x0107_ee00;
const FORMAT_NO_SEPARATOR: u32 = 0x0107_ee40;
/// The separator after each value.
const SEPARATOR: u8 = b'|';
/// The save/load game singleton pointer (`011ddf38`).
const SAVE_LOAD_GAME: u32 = 0x011d_df38;

// Typed from 00845d00
pub fn save_game_data_to_file_function(e: &mut Engine, file: u32, data: u32, size: u32) -> u32 {
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_6330,
        crate::save::save_file::file_write(
            e,
            crate::word_as(file),
            crate::word_as(data),
            crate::word_as(size)
        )
    )
}

// Typed from 00845d20
pub fn load_game_data_from_file_function(
    e: &mut Engine,
    file: u32,
    destination: u32,
    size: u32,
) -> u32 {
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_6300,
        crate::save::save_file::file_read(
            e,
            crate::word_as(file),
            crate::word_as(destination),
            crate::word_as(size)
        )
    )
}

// Typed from 00845d40
pub fn get_size_type_for_size(_e: &mut Engine, size: u32) -> u32 {
    if size <= 0xff {
        0
    } else if size <= 0xffff {
        1
    } else {
        2
    }
}

// Typed from 00845d70
pub fn get_size_type_size(e: &mut Engine, size_type: u32) -> u32 {
    e.global::<u32>(SIZE_TYPE_SIZES.wrapping_add(size_type.wrapping_mul(4)))
}

// Typed from 00845d80
pub fn save_game_size_to_file(e: &mut Engine, file: u32, value: u32, size_type: u32) {
    e.with_stack(4, |e, local| {
        let local = local.addr();
        let size = match size_type {
            0 => {
                e.mem.set_u8(local, crate::crt::low_byte(value));
                1u32
            }
            1 => {
                e.mem.set_u16(local, crate::crt::low_half(value));
                2
            }
            2 => {
                e.mem.set_u32(local, value);
                4
            }
            _ => return,
        };
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_6330,
            crate::save::save_file::file_write(
                e,
                crate::word_as(file),
                crate::word_as(local),
                crate::word_as(size)
            )
        );
    });
}

// Typed from 00845de0
pub fn save_game_size_to_buffer(e: &mut Engine, buffer: u32, value: u32, size_type: u32) {
    e.with_stack(4, |e, local| {
        let local = local.addr();
        let size = match size_type {
            0 => {
                e.mem.set_u8(local, crate::crt::low_byte(value));
                1u32
            }
            1 => {
                e.mem.set_u16(local, crate::crt::low_half(value));
                2
            }
            2 => {
                e.mem.set_u32(local, value);
                4
            }
            _ => return,
        };
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(
                e,
                crate::word_as(buffer),
                crate::word_as(local),
                crate::word_as(size)
            )
        );
    });
}

// Typed from 00845e50
pub fn load_game_size_from_file(e: &mut Engine, file: u32, output: Ptr, size_type: u32) -> u32 {
    match size_type {
        0 => {
            let value = e.with_stack(4, |e, local| {
                e.mem.set_u8(local.addr(), 0);
                engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0084_6300,
                    crate::save::save_file::file_read(
                        e,
                        crate::word_as(file),
                        crate::word_as(local),
                        1u32
                    )
                );
                e.mem.u8(local.addr())
            });
            e.mem.set_u32(output.addr(), u32::from(value));
            1
        }
        1 => {
            let value = e.with_stack(4, |e, local| {
                e.mem.set_u16(local.addr(), 0);
                engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0084_6300,
                    crate::save::save_file::file_read(
                        e,
                        crate::word_as(file),
                        crate::word_as(local),
                        2u32
                    )
                );
                e.mem.u16(local.addr())
            });
            e.mem.set_u32(output.addr(), u32::from(value));
            2
        }
        2 => {
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0084_6300,
                crate::save::save_file::file_read(
                    e,
                    crate::word_as(file),
                    crate::word_as(output),
                    4u32
                )
            );
            4
        }
        _ => 0,
    }
}

// Typed from 00845ee0
pub fn load_game_size_from_buffer(e: &mut Engine, buffer: u32, output: Ptr, size_type: u32) -> u32 {
    e.with_stack(4, |e, local| {
        let local = local.addr();
        match size_type {
            0 => {
                e.mem.set_u8(local, 0);
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1460,
                    crate::crt::mem::memcpy_wrapper(
                        e,
                        crate::word_as(local),
                        crate::word_as(buffer),
                        1u32
                    )
                );
                let value = u32::from(e.mem.u8(local));
                e.mem.set_u32(output.addr(), value);
                1
            }
            1 => {
                e.mem.set_u16(local, 0);
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1460,
                    crate::crt::mem::memcpy_wrapper(
                        e,
                        crate::word_as(local),
                        crate::word_as(buffer),
                        2u32
                    )
                );
                let value = u32::from(e.mem.u16(local));
                e.mem.set_u32(output.addr(), value);
                2
            }
            2 => {
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1460,
                    crate::crt::mem::memcpy_wrapper(
                        e,
                        crate::word_as(output),
                        crate::word_as(buffer),
                        4u32
                    )
                );
                4
            }
            _ => 0,
        }
    })
}

// Typed from 00845f70
pub fn fn_00845f70(_e: &mut Engine, value: u32) -> u32 {
    let size = if value < 0x40 {
        1
    } else if value < 0x4000 {
        2
    } else if value < 0x4000_0000 {
        4
    } else {
        0
    };
    size + 1
}

// Typed from 00845fc0
pub fn save_variable_sized_value_to_buffer(e: &mut Engine, buffer: u32, value: u32) {
    let size = e.with_stack(4, |e, local| {
        let local = local.addr();
        if value < 0x40 {
            e.mem.set_u8(local, crate::crt::low_byte(value << 2));
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1460,
                crate::crt::mem::memcpy_wrapper(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(local),
                    1u32
                )
            );
            1
        } else if value < 0x4000 {
            e.mem.set_u16(local, crate::crt::low_half(value << 2 | 1));
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1460,
                crate::crt::mem::memcpy_wrapper(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(local),
                    2u32
                )
            );
            2
        } else if value < 0x4000_0000 {
            e.mem.set_u32(local, value << 2 | 2);
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1460,
                crate::crt::mem::memcpy_wrapper(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(local),
                    4u32
                )
            );
            4
        } else {
            e.call(SAVE_LOAD_ERROR, &args![FORMAT_VALUE_TOO_LARGE, value]);
            0
        }
    });
    e.mem.set_u8(buffer.wrapping_add(size), SEPARATOR);
}

// Typed from 00846080
pub fn load_variable_sized_value_from_buffer(e: &mut Engine, buffer: u32, output: Ptr) -> u32 {
    let tag = e.mem.u8(buffer) & 3;
    let size = e.with_stack(4, |e, local| {
        let local = local.addr();
        match tag {
            0 => {
                e.mem.set_u8(local, 0);
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1460,
                    crate::crt::mem::memcpy_wrapper(
                        e,
                        crate::word_as(local),
                        crate::word_as(buffer),
                        1u32
                    )
                );
                let value = e.mem.u8(local) >> 2;
                e.mem.set_u32(output.addr(), u32::from(value));
                1
            }
            1 => {
                e.mem.set_u16(local, 0);
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1460,
                    crate::crt::mem::memcpy_wrapper(
                        e,
                        crate::word_as(local),
                        crate::word_as(buffer),
                        2u32
                    )
                );
                let value = e.mem.u16(local) >> 2;
                e.mem.set_u32(output.addr(), u32::from(value));
                2
            }
            2 => {
                e.mem.set_u32(local, 0);
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1460,
                    crate::crt::mem::memcpy_wrapper(
                        e,
                        crate::word_as(local),
                        crate::word_as(buffer),
                        4u32
                    )
                );
                let value = e.mem.u32(local) >> 2;
                e.mem.set_u32(output.addr(), value);
                4
            }
            _ => 0,
        }
    });
    if e.mem.u8(buffer.wrapping_add(size)) != SEPARATOR {
        e.call(SAVE_LOAD_ERROR, &args![FORMAT_NO_SEPARATOR]);
    }
    size + 1
}

// Typed from 00846190
pub fn get_location_cell_or_world(
    e: &mut Engine,
    form: u32,
    type_39_out: Ptr,
    type_41_out: Ptr,
) -> bool {
    if form == 0 {
        return false;
    }
    if u32::from(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    )) == 0x41
    {
        e.mem.set_u32(type_41_out.addr(), form);
        return true;
    }
    if u32::from(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    )) == 0x39
    {
        e.mem.set_u32(type_39_out.addr(), form);
        return true;
    }
    false
}

/// `SaveGameWarning` (engine map; cdecl with variable arguments): with a save/load game
/// (`011ddf38`), hands it `format` and the address of the argument words after it
/// (`BGSSaveLoadGame::SaveGameWarningFunction`).
pub fn save_game_warning(e: &mut Engine, words: &[u32]) -> Ret {
    assert!(
        !words.is_empty(),
        "SaveGameWarning needs the format, got no argument words"
    );
    let format = words[0];
    let arguments = &words[1..];
    let list = e.mem.alloc(4 * crate::crt::small(arguments.len().max(1)));
    for (i, word) in arguments.iter().enumerate() {
        e.mem.set_u32(list + 4 * crate::crt::small(i), *word);
    }
    let game = e.global::<u32>(SAVE_LOAD_GAME);
    if game != 0 {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_ab00,
            crate::save::game::bgssaveloadgame_save_game_warning_function(
                e,
                crate::word_as(game),
                crate::word_as(format),
                crate::word_as(list)
            )
        );
    }
    e.mem.free(list);
    Ret::default()
}
