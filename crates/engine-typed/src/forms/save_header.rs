//! Versioned save signature, player metadata and screenshot decoding.
use super::{
    initial_data::version,
    load_location::loading,
    save_maps::temporary,
    save_names::{label_length, label_setting},
    FAMILY,
};
use crate::{archives, cell_refs, crt, dispatch, facegen, nimain};
use engine_core::prelude::*;

struct SaveInput {
    game: Ptr,
    file: Ptr,
}
impl SaveInput {
    fn read(&self, e: &mut Engine, out: Ptr, count: u32) -> u32 {
        typed_call!(
            dispatch::FAMILY,
            0x0085_7ba0,
            dispatch::forward::tessaveloadgame_forward_file_read(
                e, self.game, self.file, out, count
            )
        )
    }
    fn signature_matches(&self, e: &mut Engine, text: Ptr, length: u32) -> bool {
        if self.read(e, text, length) == 0 {
            return false;
        }
        let mode: u32 = e.global(0x010a_2480);
        if e.mem.u8(text.addr()) == 0 {
            e.vcall(self.file.addr(), 0x14, &args![0u32, mode]);
            return true;
        }
        if typed_call!(
            crt::FAMILY,
            0x00ec_8a19,
            crt::string::strncmp(e, text.addr(), 0x0108_1bbcu32, 4u32)
        ) == 0
        {
            e.vcall(self.file.addr(), 0x14, &args![0xd000u32, mode]);
            e.mem.set_u32(self.game.addr() + 0x90, 0xd000);
            let signature: u32 = e.global(0x011a_2224);
            let length = label_length(e, signature);
            self.read(e, text, length);
        }
        let signature: u32 = e.global(0x011a_2224);
        let length = label_length(e, signature);
        typed_call!(
            crt::FAMILY,
            0x00ec_8a19,
            crt::string::strncmp(e, text.addr(), signature, length)
        ) == 0
    }
    fn version_fields(&self, e: &mut Engine, read_time: bool) -> Ptr {
        let game = self.game;
        self.read(e, game.byte_add(0x74), 1);
        self.read(e, game.byte_add(0x75), 1);
        typed_call!(
            FAMILY,
            0x0085_6850,
            super::lifecycle::set_m_c_minor_version(e, game)
        );
        let singleton = Ptr::new(e.global(0x011d_e45c));
        if version(e, singleton) >= 0x52 {
            if read_time {
                self.read(e, game.byte_add(0x98), 16);
                self.read(e, game.byte_add(0xa8), 4);
            } else {
                let relative: u32 = e.global(0x010a_2484);
                e.vcall(self.file.addr(), 0x14, &args![20u32, relative]);
            }
        }
        if version(e, singleton) < 0x52 && read_time {
            typed_call!(
                crt::FAMILY,
                0x0040_3d30,
                crt::mem::memset_wrapper(e, game.byte_add(0x98), 255i32, 16u32)
            );
            e.mem.set_u32(game.addr() + 0xa8, u32::MAX);
        }
        singleton
    }
}
fn warn_version(e: &mut Engine, singleton: Ptr, major: u8, minor: u8, result: Ptr) {
    temporary(e, 0x220, |e, message| {
        e.call(
            0x00ec_623a,
            &args![
                message,
                0x0108_1b50u32,
                u32::from(major),
                u32::from(minor),
                0u32,
                0x7du32
            ],
        );
        loading(e, singleton, 1);
        let a = label_setting(e, 0x011d_3684);
        let b = label_setting(e, 0x011d_34f8);
        let answer = e
            .call(0x0070_4010, &args![message, 1u32, 5u32, b, a, 0u32])
            .u8();
        loading(e, singleton, 0);
        if answer == 2 {
            e.mem.set_u32(result.addr(), u32::MAX);
        }
    });
}
// Typed from 00860e20
pub fn read_header(e: &mut Engine, game: Ptr, file: Ptr, read_time: bool) -> u32 {
    let input = SaveInput { game, file };
    e.mem.set_u32(game.addr() + 0x90, 0);
    let signature: u32 = e.global(0x011a_2224);
    let length = label_length(e, signature);
    let text = Ptr::new(e.mem.alloc(0x110));
    let result = Ptr::new(e.mem.alloc(4));
    let size = if input.signature_matches(e, text, length) {
        let singleton = input.version_fields(e, read_time);
        input.read(e, result, 4);
        let major = e.mem.u8(game.addr() + 0x74);
        let minor = e.mem.u8(game.addr() + 0x75);
        if major != 0 || (read_time && minor < 0x13) {
            warn_version(e, singleton, major, minor, result);
        }
        e.mem.u32(result.addr())
    } else {
        0
    };
    e.mem.free(text.addr());
    e.mem.free(result.addr());
    size
}
fn consume_bytes(e: &mut Engine, game: Ptr, out: Ptr, count: u32) {
    typed_call!(
        FAMILY,
        0x0085_79e0,
        super::operations::tessaveloadgame_invoke_memcpy_2(e, game, out, count)
    );
}
fn skip_bytes(e: &mut Engine, game: Ptr, count: u32) {
    typed_call!(
        FAMILY,
        0x0085_7bd0,
        super::methods::tessaveloadgame_set_m_p_buffer(e, game, count)
    );
}
fn read_text(e: &mut Engine, game: Ptr, length: Ptr, out: Ptr, location: bool) {
    consume_bytes(e, game, length, 1);
    let count = u32::from(e.mem.u8(length.addr()));
    if location && count == 0 {
        if !out.is_null() {
            let text = label_setting(e, 0x011d_4fcc);
            typed_call!(
                crt::FAMILY,
                0x0040_6d30,
                crt::game_wrappers::strcpy_s(e, out, 300, Ptr::new(text))
            );
        }
    } else if out.is_null() {
        skip_bytes(e, game, count);
    } else {
        consume_bytes(e, game, out, count);
    }
}
fn save_texture(e: &mut Engine, image: u32) -> u32 {
    temporary(e, 12, |e, prefs| {
        typed_call!(
            FAMILY,
            0x004f_31d0,
            super::region::construct_format_prefs(e, prefs)
        );
        e.mem.set_u32(prefs.addr(), 2);
        e.mem.set_u32(prefs.addr() + 8, 0);
        e.mem.set_u32(prefs.addr() + 4, 0);
        temporary(e, 4, |e, name| {
            typed_call!(
                cell_refs::FAMILY,
                0x0043_8170,
                cell_refs::methods::fixed_string_construct(e, name, 0x0108_1adcu32)
            );
            let text = typed_call!(
                dispatch::FAMILY,
                0x0043_b1b0,
                dispatch::forward::modelloader_forward(e, name)
            );
            let texture = typed_call!(
                nimain::FAMILY,
                0x00a5_ff10,
                nimain::source_texture::create_from_pixel_data(
                    e,
                    Ptr::new(image),
                    Ptr::new(text),
                    prefs
                )
            );
            typed_call!(
                cell_refs::FAMILY,
                0x0043_81b0,
                cell_refs::operations::fixed_string_destruct(e, name)
            );
            typed_call!(
                dispatch::FAMILY,
                0x0040_f6e0,
                dispatch::refs::add_reference(e, texture.cast())
            );
            texture.addr()
        })
    })
}
fn screenshot(e: &mut Engine, game: Ptr, singleton: Ptr, scratch: Ptr, height: Ptr) -> u32 {
    consume_bytes(e, game, scratch.byte_add(4), 4);
    let size = e.mem.u32(scratch.addr() + 4);
    if size == 0 {
        return 0;
    }
    if height.is_null() {
        skip_bytes(e, game, size);
        return 0;
    }
    consume_bytes(e, game, scratch.byte_add(0x24), 4);
    consume_bytes(e, game, scratch.byte_add(0x28), 4);
    let width = e.mem.u32(scratch.addr() + 0x24);
    let rows = e.mem.u32(scratch.addr() + 0x28);
    e.mem.set_u32(height.addr(), rows);
    if version(e, singleton) < 0x2e {
        skip_bytes(e, game, 0x24);
    }
    temporary(e, 0x44, |e, format| {
        super::fallout_shared::copy_words(e, format.addr(), 0x011a_a2e8, 17);
        let block = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, 0x74u32));
        // The constructor takes the first dimension twice. The transfer uses both.
        let image = if block == 0 {
            0
        } else {
            typed_call!(
                nimain::FAMILY,
                0x00a7_c190,
                nimain::pixel_data::sized_constructor(
                    e,
                    Ptr::new(block),
                    width,
                    width,
                    format.cast(),
                    1u32,
                    1u32
                )
            )
            .addr()
        };
        let count = width.wrapping_mul(rows).wrapping_mul(3);
        let pixels = typed_call!(
            facegen::FAMILY,
            0x0064_dac0,
            facegen::image::pixel_bytes(e, image, 0u32, 0u32)
        );
        consume_bytes(e, game, Ptr::new(pixels), count);
        save_texture(e, image)
    })
}
fn save_time(e: &mut Engine, input: &SaveInput, singleton: Ptr, date: Ptr, out: Ptr) {
    typed_call!(
        crt::FAMILY,
        0x0040_3d30,
        crt::mem::memset_wrapper(e, date, 0i32, 16u32)
    );
    if version(e, singleton) >= 0x38 {
        consume_bytes(e, input.game, date, 16);
    }
    if version(e, singleton) < 0x38 {
        temporary(e, 16, |e, local| {
            let time = typed_call!(
                archives::FAMILY,
                0x00b0_03c0,
                archives::files::last_write_time(e, input.file.addr(), local.addr())
            );
            super::fallout_shared::copy_words(e, date.addr(), time, 4);
        });
    }
    if !out.is_null() {
        super::fallout_shared::copy_words(e, out.addr(), date.addr(), 4);
    }
}
// Typed from 00860390
#[allow(clippy::too_many_arguments)]
pub fn read_details(
    e: &mut Engine,
    game: Ptr,
    file: Ptr,
    size: u32,
    value: Ptr,
    name: Ptr,
    number: Ptr,
    location: Ptr,
    level: Ptr,
    date: Ptr,
    play_time: Ptr,
    height: Ptr,
) -> u32 {
    temporary(e, 64, |e, scratch| {
        let buffer = typed_call!(
            FAMILY,
            0x0085_8600,
            super::save_sections::create_buffer(e, game, size)
        );
        typed_call!(
            FAMILY,
            0x0085_86d0,
            super::operations::tessaveloadgame_query(e, game, file, buffer, size)
        );
        let singleton = Ptr::new(e.global(0x011d_e45c));
        if version(e, singleton) >= 0x38 {
            consume_bytes(e, game, scratch, 4);
            if !value.is_null() {
                e.mem.set_u32(value.addr(), e.mem.u32(scratch.addr()));
            }
        }
        if version(e, singleton) < 0x38 && !value.is_null() {
            e.mem.set_u32(value.addr(), 0);
        }
        read_text(e, game, scratch.byte_add(4), name, false);
        e.mem.set_u16(scratch.addr() + 8, 0);
        if version(e, singleton) >= 0x34 {
            consume_bytes(e, game, scratch.byte_add(8), 2);
        }
        if !number.is_null() {
            e.mem.set_u16(number.addr(), e.mem.u16(scratch.addr() + 8));
        }
        read_text(e, game, scratch.byte_add(4), location, true);
        consume_bytes(e, game, scratch.byte_add(12), 4);
        if !level.is_null() {
            e.mem.set_f32(level.addr(), e.mem.f32(scratch.addr() + 12));
        }
        e.mem.set_u32(scratch.addr() + 16, 0);
        if version(e, singleton) >= 0x1d {
            consume_bytes(e, game, scratch.byte_add(16), 4);
        }
        if !play_time.is_null() {
            e.mem
                .set_u32(play_time.addr(), e.mem.u32(scratch.addr() + 16));
        }
        save_time(
            e,
            &SaveInput { game, file },
            singleton,
            scratch.byte_add(20),
            date,
        );
        let texture = screenshot(e, game, singleton, scratch, height);
        typed_call!(
            FAMILY,
            0x0085_8700,
            super::components::tessaveloadgame_clear(e, game, buffer)
        );
        texture
    })
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0086_0e20,read_header(Ptr,Ptr,bool)->u32),
        entry!(0x0086_0390,read_details(Ptr,Ptr,u32,Ptr,Ptr,Ptr,Ptr,Ptr,Ptr,Ptr,Ptr)->u32),
    ]
}
