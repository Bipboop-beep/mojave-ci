//! Automatic save names and the header written ahead of form data.
use super::{
    door_travel::parent,
    save_files::{exists, folder, path_copy, prefix},
    save_maps::temporary,
    save_names::label_length,
    save_writer::{measuring, position, stats_ptr, write_bytes},
    FAMILY,
};
use crate::crt::{low_byte, low_half, low_word};
use crate::{ai, cell_refs, crt, dispatch, facegen, magic, main_unit, save};
use engine_core::x87::x87_step;
use engine_core::{prelude::*, save_picture, typed::leaf, x87::x87_store32};
const FORMAT: u32 = 0x0040_6d00;
const EMPTY: u32 = 0x0101_1584;
const CALENDAR: u32 = 0x011d_e7b8;
fn new_location(e: &mut Engine, text: Ptr) {
    typed_call!(
        magic::FAMILY,
        0x0040_37b0,
        magic::lifecycle::calendar_get_date_string(e, text)
    );
}
fn drop_location(e: &mut Engine, text: Ptr) {
    typed_call!(
        magic::FAMILY,
        0x0040_37d0,
        magic::lifecycle::destruct(e, text)
    );
}
fn location_text(e: &mut Engine, player: u32, text: Ptr, allow_missing: bool) -> u32 {
    typed_call!(
        cell_refs::FAMILY,
        0x0057_8870,
        cell_refs::scene_effects::reference_location_name(e, Ptr::new(player), text)
    );
    let location = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text.addr()));
    if location != 0 {
        return location;
    }
    if allow_missing && parent(e, player) == 0 {
        return EMPTY;
    }
    let cell = parent(e, player);
    e.vcall(cell, 0x130, &args![]).u32()
}
fn play_time(e: &mut Engine, player: u32) -> u32 {
    typed_call!(
        save::FAMILY,
        0x0085_1cb0,
        save::manager::fn_00851cb0(e, Ptr::new(player))
    )
}
fn player_rank(e: &mut Engine, player: u32) -> u16 {
    low_half(typed_call!(
        ai::FAMILY,
        0x0087_f9f0,
        ai::actor_core_values::base_calculated_level(e, Ptr::new(player))
    ))
}
fn next_number(e: &mut Engine, game: Ptr) -> u32 {
    typed_call!(
        FAMILY,
        0x0086_2370,
        super::operations::tessaveloadgame_query_m_i_next_save_number(e, game)
    )
}
fn clean_filename(e: &mut Engine, mut cursor: Ptr) {
    loop {
        let found = typed_call!(
            dispatch::FAMILY,
            0x0086_0e00,
            dispatch::forward::tessaveloadgame_forward_strpbrk(e, cursor, Ptr::new(0x0108_1afc))
        );
        if found.is_null() {
            break;
        }
        let replacement = if e.mem.u8(found.addr()) == b'"' {
            39
        } else {
            b' '
        };
        e.mem.set_u8(found.addr(), replacement);
        cursor = found.byte_add(1);
    }
}
// Typed from 00860ae0
pub fn automatic_name(e: &mut Engine, game: Ptr, out: Ptr) {
    if out.is_null() {
        return;
    }
    let player: u32 = e.global(0x011d_ea3c);
    temporary(e, 8, |e, text| {
        new_location(e, text);
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(player))
        );
        let location = location_text(e, player, text, true);
        let suffix = Ptr::<()>::new(e.mem.alloc(8));
        let filename = Ptr::<()>::new(e.mem.alloc(260));
        let path = Ptr::<()>::new(e.mem.alloc(260));
        let mut attempt = 0u32;
        loop {
            if attempt == 0 {
                typed_call!(
                    crt::FAMILY,
                    0x0040_6d30,
                    crt::game_wrappers::strcpy_s(e, suffix, 5u32, Ptr::new(EMPTY))
                );
            } else {
                e.call(FORMAT, &args![suffix, 5u32, 0x0108_1b44u32, attempt + 1]);
            }
            let seconds = play_time(e, player) / 1000;
            let rank = u32::from(player_rank(e, player));
            let number = next_number(e, game);
            // The original format ignores its final suffix argument.
            e.call(
                FORMAT,
                &args![
                    filename,
                    260u32,
                    0x0108_1b08u32,
                    number,
                    name,
                    location,
                    rank,
                    seconds / 3600,
                    seconds / 60 % 60,
                    seconds % 60,
                    suffix
                ],
            );
            clean_filename(e, filename);
            let directory = folder(e);
            let base = prefix(e);
            e.call(
                FORMAT,
                &args![path, 260u32, 0x0108_06b8u32, base, directory, filename],
            );
            let present = exists(e, path);
            attempt += 1;
            if !present {
                break;
            }
        }
        path_copy(e, out, filename);
        drop_location(e, text);
        e.mem.free(path.addr());
        e.mem.free(filename.addr());
        e.mem.free(suffix.addr());
    });
}
struct Picture {
    image: u32,
    bytes: u32,
    deferred: bool,
}
fn capture_save_picture(e: &mut Engine, game: Ptr, frame: Ptr) -> Picture {
    e.mem.set_u32(frame.addr() + 0x24, 0);
    e.mem.set_u32(frame.addr() + 0x28, 256);
    e.mem.set_u32(frame.addr() + 0x2c, 256);
    if measuring(e, game) {
        let width = typed_call!(
            cell_refs::FAMILY,
            0x004d_c200,
            cell_refs::fields::renderer_read_render_height(e)
        );
        let height = typed_call!(
            cell_refs::FAMILY,
            0x004d_c1f0,
            cell_refs::fields::renderer_read_render_width(e)
        );
        let aspect = f32::from_bits(x87_store32(
            (x87_step(f64::from(width)) / f64::from(height)).value(),
        ));
        let rows = low_word(typed_call!(
            crt::FAMILY,
            0x00ec_62c0,
            crt::math::ftol2_sse(e, f64::from(aspect))
        ));
        let size = rows.wrapping_mul(256 * 256 * 3).wrapping_add(8);
        e.mem.set_u32(frame.addr() + 0x24, size);
        return Picture {
            image: 0,
            bytes: 0,
            deferred: false,
        };
    }
    let lock: u32 = e.global(0x0120_2d98);
    engine_core::typed_call!(
        crate::io_tasks::FAMILY,
        0x00c3_e340,
        crate::io_tasks::fn_00c3e340(e, crate::word_as(lock))
    );
    save_picture::begin();
    let image = typed_call!(
        main_unit::FAMILY,
        0x0087_8f60,
        main_unit::misc_018::screenshot_take_save_game_screen_shot(
            e,
            frame.byte_add(0x28),
            frame.byte_add(0x2c),
            0u32
        )
    );
    let deferred = save_picture::end();
    engine_core::typed_call!(
        crate::io_tasks::FAMILY,
        0x00c3_e310,
        crate::io_tasks::fn_00c3e310(e, crate::word_as(lock))
    );
    let bytes = if image == 0 {
        0
    } else {
        let bytes = typed_call!(FAMILY,0x0086_1610,super::actor_forms::tessaveloadgame_get_offset(e,Ptr::new(image),0u32,0u32);inline);
        e.mem.set_u32(frame.addr() + 0x24, bytes.wrapping_add(8));
        bytes
    };
    Picture {
        image,
        bytes,
        deferred,
    }
}
fn write_picture(e: &mut Engine, game: Ptr, file: Ptr, frame: Ptr, picture: Picture, size: u32) {
    if measuring(e, game) {
        let measured = e.mem.u32(game.addr() + 0x94);
        e.mem
            .set_u32(game.addr() + 0x94, measured.wrapping_add(size));
    } else if picture.image != 0 {
        write_bytes(e, game, file, frame.byte_add(0x28), 4);
        write_bytes(e, game, file, frame.byte_add(0x2c), 4);
        let pixels = typed_call!(
            facegen::FAMILY,
            0x0064_dac0,
            facegen::image::pixel_bytes(e, picture.image, 0u32, 0u32)
        );
        if picture.deferred {
            let offset = position(e, file);
            save_picture::at(offset, e.mem.bytes(pixels, picture.bytes));
        }
        write_bytes(e, game, file, Ptr::new(pixels), picture.bytes);
        e.vcall(picture.image, 0, &args![1u32]);
    }
}
fn write_signature(e: &mut Engine, game: Ptr, file: Ptr) {
    typed_call!(
        FAMILY,
        0x0086_20f0,
        super::lifecycle::tessaveloadgame_initialize_m_c_major_version(e, game)
    );
    typed_call!(
        FAMILY,
        0x0085_6850,
        super::lifecycle::set_m_c_minor_version(e, game)
    );
    let signature: u32 = e.global(0x011a_2224);
    let length = label_length(e, signature);
    write_bytes(e, game, file, Ptr::new(signature), length);
    write_bytes(e, game, file, game.byte_add(0x74), 1);
    write_bytes(e, game, file, game.byte_add(0x75), 1);
    if e.mem.u32(game.addr() + 0xa8) == 0 {
        e.call(0x00fd_f0e0, &args![game.byte_add(0x98)]);
        let minor = u32::from(e.mem.u8(game.addr() + 0x75));
        e.mem.set_u32(game.addr() + 0xa8, minor);
    }
    write_bytes(e, game, file, game.byte_add(0x98), 16);
    write_bytes(e, game, file, game.byte_add(0xa8), 4);
}
/// `strstr`, called here without the wrapper the name parser goes through.
fn contains(e: &mut Engine, text: u32, pattern: u32) -> bool {
    !typed_call!(
        crate::crt::FAMILY,
        0x00ec_7750,
        crate::crt::unplaced_b_g5::strstr(e, Ptr::new(text), Ptr::new(pattern))
    )
    .is_null()
}
fn write_number(e: &mut Engine, game: Ptr, file: Ptr, name: Ptr, out: Ptr) {
    let numbered = !measuring(e, game)
        && (name.is_null()
            || (!contains(e, name.addr(), 0x0107_fad4) && !contains(e, name.addr(), 0x0107_fae0)));
    let number = if numbered { next_number(e, game) } else { 0 };
    e.mem.set_u32(out.addr(), number);
    write_bytes(e, game, file, out, 4);
    if numbered {
        let next = e.mem.u32(game.addr() + 0x8c);
        e.mem.set_u32(game.addr() + 0x8c, next.wrapping_add(1));
    }
}
fn date_fields(e: &mut Engine, frame: Ptr) {
    let day = typed_call!(
        dispatch::FAMILY,
        0x0086_7de0,
        dispatch::misc_018::fn_00867de0(e, Ptr::new(CALENDAR))
    );
    let hour=typed_call!(save::FAMILY,0x0086_7da0,save::calendar::calendar_get_hour(e,Ptr::new(CALENDAR));registers CALENDAR).f64();
    let hours = e.mem.f64(0x0103_56d8);
    e.mem.set_u32(
        frame.addr() + 12,
        (x87_step(hour) / hours + f64::from(day)).single().to_bits(),
    );
    e.call(0x00fd_f0d8, &args![frame.byte_add(20)]);
}
// Typed from 00861130
pub fn write_header(e: &mut Engine, game: Ptr, file: Ptr, name: Ptr) {
    temporary(e, 64, |e, frame| {
        write_signature(e, game, file);
        let player: u32 = e.global(0x011d_ea3c);
        let player_name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(player))
        );
        let name_size = low_byte(label_length(e, player_name).wrapping_add(1));
        e.mem.set_u8(frame.addr(), name_size);
        let rank = player_rank(e, player);
        e.mem.set_u16(frame.addr() + 2, rank);
        let text = frame.byte_add(4);
        new_location(e, text);
        let location = location_text(e, player, text, false);
        e.mem.set_u8(frame.addr() + 1, 0);
        if location != 0 {
            let count = low_byte(label_length(e, location).wrapping_add(1));
            e.mem.set_u8(frame.addr() + 1, count);
        }
        date_fields(e, frame);
        let picture = capture_save_picture(e, game, frame);
        let elapsed = play_time(e, player);
        e.mem.set_u32(frame.addr() + 16, elapsed);
        let image_size = e.mem.u32(frame.addr() + 0x24);
        let total = image_size
            .wrapping_add(u32::from(name_size) + u32::from(e.mem.u8(frame.addr() + 1)) + 0x24);
        e.mem.set_u32(frame.addr() + 0x30, total);
        write_bytes(e, game, file, frame.byte_add(0x30), 4);
        write_number(e, game, file, name, frame.byte_add(0x34));
        write_bytes(e, game, file, frame, 1);
        write_bytes(e, game, file, Ptr::new(player_name), u32::from(name_size));
        write_bytes(e, game, file, frame.byte_add(2), 2);
        write_bytes(e, game, file, frame.byte_add(1), 1);
        if location != 0 {
            let count = u32::from(e.mem.u8(frame.addr() + 1));
            write_bytes(e, game, file, Ptr::new(location), count);
        }
        for (offset, count) in [(12, 4), (16, 4), (20, 16), (36, 4)] {
            write_bytes(e, game, file, frame.byte_add(offset), count);
        }
        write_picture(e, game, file, frame, picture, image_size);
        let stats = stats_ptr(e, game);
        if !stats.is_null() {
            typed_call!(FAMILY,0x0085_58a0,super::record_streams::save_stats_add_extra_stat(e,stats,total,Ptr::new(0x0108_0694));inline);
        }
        drop_location(e, text);
    });
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0086_0ae0, automatic_name(Ptr, Ptr)),
        entry!(0x0086_1130, write_header(Ptr, Ptr, Ptr)),
    ]
}
