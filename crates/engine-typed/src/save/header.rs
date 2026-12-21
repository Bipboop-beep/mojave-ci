//! `BGSSaveLoadHeader` (`fallout_misc/bgssaveloadheader.rs`): the header of a save file, written
//! (magic string, header size, a 0x40-byte block, screenshot size, manager word, player name and
//! title, level, location, play time, then the screenshot's pixels) and read back (the magic
//! check, the size-dependent block, the width and height, and the pixels skipped); the entry fill
//! from a header and the screenshot image loader.

use super::FAMILY;
use crate::crt;
use engine_core::layout;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_div, x87_m32, x87_mul, x87_store32};
use engine_core::{args, typed_call, Engine};

layout! {
    /// `BGSLoadGameBuffer` (Xbox PDB), 0x10 bytes.
    pub struct BGSLoadGameBuffer: 0x10 {
        0x04 pBuffer: Ptr,
        0x08 iBufferSize: u32,
        0x0c iBufferPosition: u32,
    }
}

const HEADER_MAGIC: u32 = 0x011a_2224;
const SAVE_LOAD_MANAGER: u32 = 0x011d_e134;
const PLAYER_POINTER: u32 = 0x011d_ea3c;
const FULL_HEADER_SIZE: u32 = 0x30;
const RATIO_LIMIT: u32 = 0x0101_de30;
const PLAYER_NAME: u32 = 0x0055_d520;
const GAME_NAME_SETTING: u32 = 0x011c_3cb4;
const SCREENSHOT_DIRECTORY_SETTING: u32 = 0x011c_3f74;
const SCREENSHOT_ENABLED_SETTING: u32 = 0x011d_e2fc;
const SCREENSHOT_EXTENSION: u32 = 0x0107_f794;
const TAKE_SCREENSHOT: u32 = 0x0087_8f60;
const DEFAULT_NAME: u32 = 0x0101_8348;

const LARGE_SIZE: u32 = 0x200;
const SMALL_SIZE: u32 = 0x1b0;

// Offsets in `SaveHeader`'s frame.
const FRAME_WRITER: u32 = 0x000;
const FRAME_VERSION_WORD: u32 = 0x020;
const FRAME_WIDTH: u32 = 0x024;
const FRAME_HEIGHT: u32 = 0x028;
const FRAME_MANAGER_WORD: u32 = 0x02c;
const FRAME_LEVEL_WORD: u32 = 0x030;
const FRAME_NAME_BLOCK: u32 = 0x040;
const FRAME_PATH: u32 = 0x080;
const FRAME_LOCATION: u32 = 0x200;
const FRAME_PLAY_TIME: u32 = 0x320;
const FRAME_SIZE: u32 = 0x440;

/// The text capacity of the path, location and play-time buffers.
const TEXT_SIZE: u32 = 0x104;

// Typed from 0084d4b0
/// `BGSSaveLoadHeader::SaveHeader` (Xbox PDB): writes the header of `file`.
pub fn bgssaveloadheader_save_header(e: &mut Engine, file: Ptr) {
    let magic = e.global::<u32>(HEADER_MAGIC);
    let length = typed_call!(
        crate::crt::FAMILY,
        0x00ec_6130,
        crate::crt::string::strlen(e, crate::word_as(magic))
    );
    typed_call!(
        crate::save::FAMILY,
        0x0084_6330,
        crate::save::save_file::file_write(
            e,
            crate::word_as(file),
            crate::word_as(magic),
            crate::word_as(length)
        )
    );
    e.with_stack(FRAME_SIZE, |e, frame| {
        let base = frame.addr();
        let writer = base + FRAME_WRITER;
        typed_call!(
            crate::save::FAMILY,
            0x0086_5bd0,
            crate::save::savegame_buffer::construct(e, crate::word_as(writer))
        );
        let manager = e.global::<u32>(SAVE_LOAD_MANAGER);
        let save_data = |e: &mut Engine, address: u32, size: u32| {
            typed_call!(
                crate::save::FAMILY,
                0x0086_5e50,
                crate::save::savegame_buffer::save_bytes(
                    e,
                    crate::word_as(writer),
                    crate::word_as(address),
                    crate::word_as(size),
                    0u32
                )
            );
        };

        let version = typed_call!(
            crate::scene::FAMILY,
            0x0066_d730,
            crate::scene::tree_collision::capsule_info_size(e, crate::word_as(manager))
        );
        e.mem.set_u32(base + FRAME_VERSION_WORD, version);
        save_data(e, base + FRAME_VERSION_WORD, 4);

        let name_block = base + FRAME_NAME_BLOCK;
        typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(name_block),
                crate::word_as(0u32),
                0x40u32
            )
        );
        let game_name = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(GAME_NAME_SETTING))
        );
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(name_block),
                0x40u32,
                crate::word_as(game_name)
            )
        );
        save_data(e, name_block, 0x40);

        let numerator = typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c200,
            crate::cell_refs::fields::renderer_read_render_height(e)
        );
        let denominator = typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c1f0,
            crate::cell_refs::fields::renderer_read_render_width(e)
        );
        let ratio = x87_div(f64::from(numerator), f64::from(denominator));
        let limit: f64 = e.global(RATIO_LIMIT);
        let size = if ratio < limit {
            LARGE_SIZE
        } else {
            SMALL_SIZE
        };
        e.mem.set_u32(base + FRAME_WIDTH, size);
        e.mem.set_u32(base + FRAME_HEIGHT, size);

        let path = base + FRAME_PATH;
        e.mem.set_u8(path, 0);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, crate::word_as(path + 1), 0u32, 0x103u32)
        );
        let enabled = typed_call!(
            crate::game_update::FAMILY,
            0x0040_8d60,
            crate::game_update::readers::setting_byte(e, SCREENSHOT_ENABLED_SETTING)
        );
        if e.mem.u8(enabled) != 0 {
            let directory = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(
                    e,
                    crate::word_as(SCREENSHOT_DIRECTORY_SETTING)
                )
            );
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(path),
                    crate::word_as(TEXT_SIZE),
                    crate::word_as(directory)
                )
            );
            let name = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, file));
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d50,
                crate::crt::game_wrappers::strcat_s(
                    e,
                    crate::word_as(path),
                    crate::word_as(TEXT_SIZE),
                    crate::word_as(name)
                )
            );
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d50,
                crate::crt::game_wrappers::strcat_s(
                    e,
                    crate::word_as(path),
                    crate::word_as(TEXT_SIZE),
                    crate::word_as(SCREENSHOT_EXTENSION)
                )
            );
        }

        let mut pixel_data = 0u32;
        if typed_call!(
            crate::extra_data::FAMILY,
            0x0042_4940,
            crate::extra_data::classes::byte_at_c(e, crate::word_as(manager))
        ) == 0
        {
            pixel_data = e
                .call(
                    TAKE_SCREENSHOT,
                    &args![base + FRAME_WIDTH, base + FRAME_HEIGHT, path],
                )
                .u32();
        } else {
            let numerator = typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_c200,
                crate::cell_refs::fields::renderer_read_render_height(e)
            );
            let denominator = typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_c1f0,
                crate::cell_refs::fields::renderer_read_render_width(e)
            );
            let ratio = x87_store32(x87_div(f64::from(numerator), f64::from(denominator)));
            let height = e.mem.i32(base + FRAME_HEIGHT);
            let product = x87_mul(f64::from(height), x87_m32(ratio));
            let scaled = crt::low_word(typed_call!(
                crt::FAMILY,
                0x00ec_62c0,
                crt::math::ftol2_sse(e, product)
            ));
            e.mem.set_u32(base + FRAME_HEIGHT, scaled);
        }
        save_data(e, base + FRAME_WIDTH, 4);
        save_data(e, base + FRAME_HEIGHT, 4);

        let manager_word = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, manager));
        e.mem.set_u32(base + FRAME_MANAGER_WORD, manager_word);
        save_data(e, base + FRAME_MANAGER_WORD, 4);

        let player = e.global::<u32>(PLAYER_POINTER);
        let player_name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(player))
        );
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e70,
            crate::save::savegame_buffer::save_string(
                e,
                crate::word_as(writer),
                crate::word_as(player_name),
                0u32
            )
        );
        let title = typed_call!(
            crate::forms::FAMILY,
            0x0047_e0e0,
            crate::forms::actor_base_data::karmic_title(e, crate::word_as(player))
        );
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e70,
            crate::save::savegame_buffer::save_string(
                e,
                crate::word_as(writer),
                crate::word_as(title),
                0u32
            )
        );
        let level = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai::FAMILY,
            0x0087_f9f0,
            crate::ai::actor_core_values::base_calculated_level(e, crate::word_as(player))
        ))
        .u16();
        e.mem.set_u32(base + FRAME_LEVEL_WORD, u32::from(level));
        save_data(e, base + FRAME_LEVEL_WORD, 4);

        let location = base + FRAME_LOCATION;
        typed_call!(
            crate::save::FAMILY,
            0x0085_1b40,
            crate::save::manager_ops::bgssaveloadmanager_get_player_location_name(
                e,
                crate::word_as(manager),
                crate::word_as(location)
            )
        );
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e70,
            crate::save::savegame_buffer::save_string(
                e,
                crate::word_as(writer),
                crate::word_as(location),
                0u32
            )
        );
        let play_time = base + FRAME_PLAY_TIME;
        typed_call!(
            crate::save::FAMILY,
            0x0085_1bf0,
            crate::save::manager_ops::bgssaveloadmanager_get_play_time_string(
                e,
                crate::word_as(manager),
                crate::word_as(play_time),
                true
            )
        );
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e70,
            crate::save::savegame_buffer::save_string(
                e,
                crate::word_as(writer),
                crate::word_as(play_time),
                0u32
            )
        );

        typed_call!(
            crate::save::FAMILY,
            0x0086_5c40,
            crate::save::savegame_buffer::save(e, crate::word_as(writer), crate::word_as(file))
        );

        let width = e.mem.u32(base + FRAME_WIDTH);
        let height = e.mem.u32(base + FRAME_HEIGHT);
        let byte_count = width.wrapping_mul(height).wrapping_mul(3);
        if typed_call!(
            crate::extra_data::FAMILY,
            0x0042_4940,
            crate::extra_data::classes::byte_at_c(e, crate::word_as(manager))
        ) == 0
        {
            let pixels = typed_call!(
                crate::facegen::FAMILY,
                0x0064_dac0,
                crate::facegen::image::pixel_bytes(e, crate::word_as(pixel_data), 0u32, 0u32)
            );
            typed_call!(
                crate::save::FAMILY,
                0x0084_6330,
                crate::save::save_file::file_write(
                    e,
                    crate::word_as(file),
                    crate::word_as(pixels),
                    crate::word_as(byte_count)
                )
            );
        } else {
            typed_call!(
                crate::save::FAMILY,
                0x0084_6330,
                crate::save::save_file::file_write(
                    e,
                    crate::word_as(file),
                    0u32,
                    crate::word_as(byte_count)
                )
            );
        }
        if pixel_data != 0 {
            e.vcall(pixel_data, 0, &args![1u32]);
        }
        typed_call!(
            crate::save::FAMILY,
            0x0086_5c10,
            crate::save::savegame_buffer::destruct(e, crate::word_as(writer))
        );
    });
}

// Typed from 0084d8c0
/// `BGSSaveLoadHeader::LoadHeader` (Xbox PDB): reads the header of `file`, 0 without bytes,
/// -1 for another magic string, else the header size.
pub fn bgssaveloadheader_load_header(e: &mut Engine, file: Ptr) -> u32 {
    let magic = e.global::<u32>(HEADER_MAGIC);
    e.with_stack(0x110, |e, buffer| {
        e.mem.set_u8(buffer.addr(), 0);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, crate::word_as(buffer.addr() + 1), 0u32, 0x103u32)
        );
        let length = typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, crate::word_as(magic))
        );
        let read = typed_call!(
            crate::save::FAMILY,
            0x0084_6300,
            crate::save::save_file::file_read(
                e,
                crate::word_as(file),
                crate::word_as(buffer),
                crate::word_as(length)
            )
        );
        if read == 0 {
            return 0;
        }
        if engine_core::abi::RetVal::into_ret(typed_call!(
            crate::dispatch::FAMILY,
            0x0040_8b20,
            crate::dispatch::forward::forward_strcmp(
                e,
                crate::word_as(buffer),
                crate::word_as(magic)
            )
        ))
        .u32()
            != 0
        {
            return u32::MAX;
        }
        e.with_stack(0x10, |e, reader| {
            typed_call!(
                crate::save::FAMILY,
                0x0086_46b0,
                crate::save::load_game_buffer::construct(e, crate::word_as(reader))
            );
            typed_call!(
                crate::save::FAMILY,
                0x0086_4740,
                crate::save::load_game_buffer::bgs_load_game_buffer_load(
                    e,
                    crate::word_as(reader),
                    crate::word_as(file)
                )
            );
            e.with_stack(0x80, |e, scratch| {
                let header_size = scratch.addr();
                let name_block = scratch.addr() + 0x10;
                let width = scratch.addr() + 0x8;
                let height = scratch.addr() + 0xc;
                typed_call!(
                    crate::save::FAMILY,
                    0x0086_4980,
                    crate::save::load_game_buffer::load_raw(
                        e,
                        crate::word_as(reader),
                        crate::word_as(header_size),
                        4u32
                    )
                );
                if e.mem.u32(header_size) == FULL_HEADER_SIZE {
                    let current = typed_call!(
                        FAMILY,
                        0x0084_da90,
                        fn_0084da90(e, reader.cast::<BGSLoadGameBuffer>())
                    );
                    if e.mem.i8(current.wrapping_add(4)) != 0x7c {
                        typed_call!(
                            crate::save::FAMILY,
                            0x0086_4980,
                            crate::save::load_game_buffer::load_raw(
                                e,
                                crate::word_as(reader),
                                crate::word_as(name_block),
                                0x40u32
                            )
                        );
                    }
                } else {
                    typed_call!(
                        crate::save::FAMILY,
                        0x0086_4980,
                        crate::save::load_game_buffer::load_raw(
                            e,
                            crate::word_as(reader),
                            crate::word_as(name_block),
                            0x40u32
                        )
                    );
                }
                typed_call!(
                    crate::save::FAMILY,
                    0x0086_4980,
                    crate::save::load_game_buffer::load_raw(
                        e,
                        crate::word_as(reader),
                        crate::word_as(width),
                        4u32
                    )
                );
                typed_call!(
                    crate::save::FAMILY,
                    0x0086_4980,
                    crate::save::load_game_buffer::load_raw(
                        e,
                        crate::word_as(reader),
                        crate::word_as(height),
                        4u32
                    )
                );
                let pixel_bytes = e
                    .mem
                    .u32(width)
                    .wrapping_mul(e.mem.u32(height))
                    .wrapping_mul(3);
                typed_call!(
                    crate::save::FAMILY,
                    0x0084_6490,
                    crate::save::save_file::seek_current(
                        e,
                        crate::word_as(file),
                        crate::word_as(pixel_bytes)
                    )
                );
                let size = e.mem.u32(header_size);
                typed_call!(
                    crate::save::FAMILY,
                    0x0086_46f0,
                    crate::save::load_game_buffer::fn_008646f0(e, crate::word_as(reader))
                );
                size
            })
        })
    })
}

// Typed from 0084da90
/// The reader's current position as an address: the buffer pointer plus the position.
pub fn fn_0084da90(e: &mut Engine, this: Ptr<BGSLoadGameBuffer>) -> u32 {
    let buffer = e.get(this, BGSLoadGameBuffer::pBuffer);
    let position = e.get(this, BGSLoadGameBuffer::iBufferPosition);
    buffer.addr().wrapping_add(position)
}

// Typed from 0084dab0
/// Fills the list entry `entry` from the header of `file`, handing each field to one of the
/// entry's setters.
pub fn fn_0084dab0(e: &mut Engine, file: Ptr, entry: Ptr) {
    typed_call!(
        crate::save::FAMILY,
        0x0084_6440,
        crate::save::save_file::seek_set(e, crate::word_as(file), 0u32)
    );
    let magic = e.global::<u32>(HEADER_MAGIC);
    e.with_stack(0x110, |e, buffer| {
        e.mem.set_u8(buffer.addr(), 0);
        let length = typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, crate::word_as(magic))
        );
        typed_call!(
            crate::save::FAMILY,
            0x0084_6300,
            crate::save::save_file::file_read(
                e,
                crate::word_as(file),
                crate::word_as(buffer),
                crate::word_as(length)
            )
        );
        if engine_core::abi::RetVal::into_ret(typed_call!(
            crate::dispatch::FAMILY,
            0x0040_8b20,
            crate::dispatch::forward::forward_strcmp(
                e,
                crate::word_as(buffer),
                crate::word_as(magic)
            )
        ))
        .u32()
            != 0
        {
            return;
        }
        e.with_stack(0x10, |e, reader| {
            typed_call!(
                crate::save::FAMILY,
                0x0086_46b0,
                crate::save::load_game_buffer::construct(e, crate::word_as(reader))
            );
            typed_call!(
                crate::save::FAMILY,
                0x0086_4740,
                crate::save::load_game_buffer::bgs_load_game_buffer_load(
                    e,
                    crate::word_as(reader),
                    crate::word_as(file)
                )
            );
            e.with_stack(0x80, |e, scratch| {
                let header_size = scratch.addr();
                let width = scratch.addr() + 0x4;
                let height = scratch.addr() + 0x8;
                let third_word = scratch.addr() + 0xc;
                let fourth_word = scratch.addr() + 0x10;
                let name_block = scratch.addr() + 0x20;
                typed_call!(
                    crate::save::FAMILY,
                    0x0086_4980,
                    crate::save::load_game_buffer::load_raw(
                        e,
                        crate::word_as(reader),
                        crate::word_as(header_size),
                        4u32
                    )
                );
                let size = e.mem.u32(header_size);
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_e500,
                    crate::magic::fields::spellitem_write_u32_at_38(
                        e,
                        crate::word_as(entry),
                        crate::word_as(size)
                    )
                );
                if size == FULL_HEADER_SIZE {
                    let current = typed_call!(
                        FAMILY,
                        0x0084_da90,
                        fn_0084da90(e, reader.cast::<BGSLoadGameBuffer>())
                    );
                    if e.mem.i8(current.wrapping_add(4)) == 0x7c {
                        typed_call!(
                            FAMILY,
                            0x0084_dd70,
                            entry_set_name_block(e, entry, DEFAULT_NAME)
                        );
                    } else {
                        typed_call!(
                            crate::save::FAMILY,
                            0x0086_4980,
                            crate::save::load_game_buffer::load_raw(
                                e,
                                crate::word_as(reader),
                                crate::word_as(name_block),
                                0x40u32
                            )
                        );
                        typed_call!(
                            FAMILY,
                            0x0084_dd70,
                            entry_set_name_block(e, entry, name_block)
                        );
                    }
                } else {
                    typed_call!(
                        crate::save::FAMILY,
                        0x0086_4980,
                        crate::save::load_game_buffer::load_raw(
                            e,
                            crate::word_as(reader),
                            crate::word_as(name_block),
                            0x40u32
                        )
                    );
                    typed_call!(
                        FAMILY,
                        0x0084_dd70,
                        entry_set_name_block(e, entry, name_block)
                    );
                }
                typed_call!(
                    crate::save::FAMILY,
                    0x0086_4980,
                    crate::save::load_game_buffer::load_raw(
                        e,
                        crate::word_as(reader),
                        crate::word_as(width),
                        4u32
                    )
                );
                typed_call!(
                    crate::save::FAMILY,
                    0x0086_4980,
                    crate::save::load_game_buffer::load_raw(
                        e,
                        crate::word_as(reader),
                        crate::word_as(height),
                        4u32
                    )
                );
                e.mem.set_u32(third_word, 0);
                typed_call!(
                    crate::save::FAMILY,
                    0x0086_4980,
                    crate::save::load_game_buffer::load_raw(
                        e,
                        crate::word_as(reader),
                        crate::word_as(third_word),
                        4u32
                    )
                );
                let third = e.mem.u32(third_word);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_3550,
                    crate::cell_refs::extra_list::set_next(
                        e,
                        crate::word_as(entry),
                        crate::word_as(third)
                    )
                );
                let text = typed_call!(
                    crate::save::FAMILY,
                    0x0086_49a0,
                    crate::save::load_game_buffer::bgs_load_game_buffer_load_string(
                        e,
                        crate::word_as(reader),
                        0u32
                    )
                );
                typed_call!(
                    crate::magic::FAMILY,
                    0x0041_fd00,
                    crate::magic::fields::non_actor_magic_caster_set_current_spell(
                        e,
                        crate::word_as(entry),
                        crate::word_as(text)
                    )
                );
                let text = typed_call!(
                    crate::save::FAMILY,
                    0x0086_49a0,
                    crate::save::load_game_buffer::bgs_load_game_buffer_load_string(
                        e,
                        crate::word_as(reader),
                        0u32
                    )
                );
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_7730,
                    crate::cell_refs::records::set_extra_say_to_topic_info_p_topic(
                        e,
                        crate::word_as(entry),
                        crate::word_as(text)
                    )
                );
                // 0084dca8: CMP [size],0x2f / JLE, a signed test of the word in memory.
                if e.mem.i32(header_size) > 0x2f {
                    e.mem.set_u32(fourth_word, 0);
                    typed_call!(
                        crate::save::FAMILY,
                        0x0086_4980,
                        crate::save::load_game_buffer::load_raw(
                            e,
                            crate::word_as(reader),
                            crate::word_as(fourth_word),
                            4u32
                        )
                    );
                    let fourth = e.mem.u32(fourth_word);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0050_f9a0,
                        crate::forms::object::set_previous(
                            e,
                            crate::word_as(entry),
                            crate::word_as(fourth)
                        )
                    );
                }
                let text = typed_call!(
                    crate::save::FAMILY,
                    0x0086_49a0,
                    crate::save::load_game_buffer::bgs_load_game_buffer_load_string(
                        e,
                        crate::word_as(reader),
                        0u32
                    )
                );
                engine_core::typed_call!(crate::forms::FAMILY, 0x0060_0ab0, crate::forms::unplaced_a_006::set_word_14(e, crate::word_as(entry), crate::word_as(text)); registers entry, text);
                let text = typed_call!(
                    crate::save::FAMILY,
                    0x0086_49a0,
                    crate::save::load_game_buffer::bgs_load_game_buffer_load_string(
                        e,
                        crate::word_as(reader),
                        0u32
                    )
                );
                typed_call!(
                    crate::ai::FAMILY,
                    0x0098_4f60,
                    crate::ai::fields::write_u32_at_18(
                        e,
                        crate::word_as(entry),
                        crate::word_as(text)
                    )
                );
                let width_value = e.mem.u32(width);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0050_f9c0,
                    crate::forms::object::set_word_20(
                        e,
                        crate::word_as(entry),
                        crate::word_as(width_value)
                    )
                );
                let height_value = e.mem.u32(height);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0070_37c0,
                    crate::dispatch::refs::set_date(
                        e,
                        crate::word_as(entry),
                        crate::word_as(height_value)
                    )
                );
                let position = typed_call!(
                    crate::save::FAMILY,
                    0x0084_6400,
                    crate::save::save_file::get_file_position(e, crate::word_as(file))
                );
                typed_call!(
                    crate::forms::FAMILY,
                    0x0061_cc40,
                    crate::forms::records::set_tes_response_p_next(
                        e,
                        crate::word_as(entry),
                        crate::word_as(position)
                    )
                );
                typed_call!(
                    crate::save::FAMILY,
                    0x0086_46f0,
                    crate::save::load_game_buffer::fn_008646f0(e, crate::word_as(reader))
                );
            });
        });
    });
}

// Typed from 0084dd70
/// Copies the text `source` into the entry's 0x40-byte block at +0x3c.
pub fn entry_set_name_block(e: &mut Engine, this: Ptr, source: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(this.addr().wrapping_add(0x3c)),
            0x40u32,
            crate::word_as(source)
        )
    );
}

/// The 0x44-byte image format description (`011aa2e8`), the size of the image object and the
/// calls that build and finish it.
const IMAGE_FORMAT: u32 = 0x011a_a2e8;
const IMAGE_FORMAT_SIZE: u32 = 0x44;
const IMAGE_OBJECT_SIZE: u32 = 0x74;
const IMAGE_NAME: u32 = 0x0107_f79c;

// Typed from 0084dda0
/// `BGSSaveLoadHeader::LoadHeaderScreenshot` (Xbox PDB): moves `file` to `position`, builds an
/// image of `width` by `height`, reads its pixels and finishes it; answers that result.
pub fn load_header_screenshot(
    e: &mut Engine,
    file: Ptr,
    position: u32,
    width: u32,
    height: u32,
) -> u32 {
    typed_call!(
        crate::save::FAMILY,
        0x0084_6440,
        crate::save::save_file::seek_set(e, crate::word_as(file), crate::word_as(position))
    );
    e.with_stack(0x80, |e, frame| {
        let format = frame.addr();
        let record = frame.addr() + 0x50;
        let name = frame.addr() + 0x60;
        let description = e.mem.bytes(IMAGE_FORMAT, IMAGE_FORMAT_SIZE);
        e.mem.write(format, &description);
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, crate::word_as(IMAGE_OBJECT_SIZE))
        );
        let image = if block != 0 {
            typed_call!(
                crate::nimain::FAMILY,
                0x00a7_c190,
                crate::nimain::pixel_data::sized_constructor(
                    e,
                    crate::word_as(block),
                    crate::word_as(width),
                    crate::word_as(height),
                    crate::word_as(format),
                    1u32,
                    1u32
                )
            )
            .addr()
        } else {
            0
        };
        let pixels = typed_call!(
            crate::facegen::FAMILY,
            0x0064_dac0,
            crate::facegen::image::pixel_bytes(e, crate::word_as(image), 0u32, 0u32)
        );
        let byte_count = width.wrapping_mul(height).wrapping_mul(3);
        typed_call!(
            crate::save::FAMILY,
            0x0084_6300,
            crate::save::save_file::file_read(
                e,
                crate::word_as(file),
                crate::word_as(pixels),
                crate::word_as(byte_count)
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x004f_31d0,
            crate::forms::region::construct_format_prefs(e, crate::word_as(record))
        );
        e.mem.set_u32(record, 2);
        e.mem.set_u32(record + 4, 0);
        e.mem.set_u32(record + 8, 0);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(name),
                crate::word_as(IMAGE_NAME)
            )
        );
        let text = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b1b0,
            crate::dispatch::forward::modelloader_forward(e, crate::word_as(name))
        );
        let result = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_ff10, crate::nimain::source_texture::create_from_pixel_data(e, crate::word_as(image), crate::word_as(text), crate::word_as(record)); registers image, text, record).u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(name))
        );
        result
    })
}

/// This module's functions, by exe address.
pub fn funcs() -> Vec<(u32, engine_core::abi::AbiFn)> {
    use engine_core::entry;
    vec![
        entry!(0x0084_d4b0, bgssaveloadheader_save_header(Ptr)),
        entry!(0x0084_d8c0, bgssaveloadheader_load_header(Ptr) -> u32),
        entry!(0x0084_da90, fn_0084da90(Ptr<BGSLoadGameBuffer>) -> u32),
        entry!(0x0084_dab0, fn_0084dab0(Ptr, Ptr)),
        entry!(0x0084_dd70, entry_set_name_block(Ptr, u32)),
        entry!(0x0084_dda0, load_header_screenshot(Ptr, u32, u32, u32) -> u32),
    ]
}
