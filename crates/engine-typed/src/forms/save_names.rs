//! Save descriptions derived from a filename or, for custom names, the header.
use super::{save_maps::temporary, FAMILY};
use crate::{crt, dispatch, game_update};
use engine_core::prelude::*;

pub(super) fn save_filename(e: &mut Engine, file: Ptr) -> u32 {
    e.vcall(file.addr(), 0x18, &args![]).u32()
}
fn save_basename(e: &mut Engine, name: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0040_ab30,
        dispatch::forward::magicitem_forward_crt_strrchr(e, Ptr::new(name), 0x5cu32)
    )
    .addr()
    .wrapping_add(1)
}
pub(super) fn find_text(e: &mut Engine, text: u32, pattern: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x0048_12f0,
        super::component_members::find_substring(e, text, pattern)
    )
}
pub(super) fn label_length(e: &mut Engine, text: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x0044_a670,
        super::debug_string::text_length(e, text)
    )
}
fn copy_label(e: &mut Engine, out: Ptr, source: u32) {
    typed_call!(
        crt::FAMILY,
        0x0040_6d30,
        crt::game_wrappers::strcpy_s(e, out, 255, Ptr::new(source))
    );
}
pub(super) fn label_setting(e: &mut Engine, key: u32) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x0040_3df0,
        game_update::readers::setting_string(e, key)
    )
}
fn copy_field(e: &mut Engine, work: Ptr, start: u32, end: u32) {
    let count = end.wrapping_sub(start);
    typed_call!(
        dispatch::FAMILY,
        0x004a_dd50,
        dispatch::forward::bipedanim_forward_to_member_strncpy_s(e, work, Ptr::new(start), count)
    );
    // Two commas in a row leave less than nothing; the exe's zero then lands outside its buffer,
    // where nothing reads it.
    if count as i32 >= 0 {
        e.mem.set_u8(work.addr() + count, 0);
    }
}
fn last_commas(e: &mut Engine, leaf: u32) -> Option<(u32, u32)> {
    let mut pair = (0, 0);
    let mut cursor = leaf;
    loop {
        cursor = find_text(e, cursor + 1, 0x0106_3cd8);
        if cursor == 0 {
            return (pair.0 != 0 && pair.1 != 0).then_some(pair);
        }
        pair = (pair.1, cursor);
    }
}
fn extract_time(e: &mut Engine, time: Ptr, playing: u32) {
    copy_label(e, time, playing + 13);
    let extension = find_text(e, time.addr(), 0x0108_06b0);
    if extension != 0 {
        e.mem.set_u8(extension, 0);
    }
    let mut i = 0;
    while i < label_length(e, time.addr()) {
        if e.mem.u8(time.addr() + i) == b'.' {
            e.mem.set_u8(time.addr() + i, b':');
        }
        i += 1;
    }
}
// Typed from 008607e0
pub fn parse_name(
    e: &mut Engine,
    _game: Ptr,
    file: Ptr,
    number: Ptr,
    label: Ptr,
    time: Ptr,
) -> bool {
    let path = save_filename(e, file);
    let leaf = save_basename(e, path);
    let playing = find_text(e, leaf, 0x0108_1aec);
    let dash = find_text(e, leaf, 0x0103_45e0);
    if playing == 0
        || dash == 0
        || typed_call!(
            crt::FAMILY,
            0x00ec_8a19,
            crt::string::strncmp(e, leaf, 0x0108_06a8u32, 5u32)
        ) != 0
    {
        return false;
    }
    temporary(e, 0x10c, |e, work| {
        if !number.is_null() {
            copy_field(e, work, leaf + 5, dash);
            let value = typed_call!(crt::FAMILY, 0x00ec_a6d3, crt::str2::atol(e, work));
            e.mem.set_u32(number.addr(), value as u32);
        }
        if label.is_null() && time.is_null() {
            return true;
        }
        let Some((previous, last)) = last_commas(e, leaf) else {
            return false;
        };
        if !label.is_null() {
            let mut start = previous + 2;
            let length = label_length(e, leaf);
            while e.mem.u8(start) != b' ' && start < leaf + length {
                start += 1;
            }
            copy_field(e, work, start, last);
            let word = label_setting(e, 0x011d_2028);
            e.call(
                0x0040_6d00,
                &args![label, 255u32, 0x0101_996cu32, word, work],
            );
        }
        if !time.is_null() {
            extract_time(e, time, playing);
        }
        true
    })
}
fn describe_kind(e: &mut Engine, file: Ptr) -> Option<u32> {
    let name = save_filename(e, file);
    if find_text(e, name, 0x0107_fad4) != 0 {
        return Some(0x011d_327c);
    }
    let name = save_filename(e, file);
    (find_text(e, name, 0x0107_fae0) != 0).then_some(0x011d_3ed4)
}
// Typed from 0085fed0
pub fn describe(
    e: &mut Engine,
    game: Ptr,
    file: Ptr,
    number: Ptr,
    name: Ptr,
    label: Ptr,
    time: Ptr,
) {
    if !name.is_null() {
        copy_label(e, name, 0x0101_1584);
    }
    if typed_call!(
        FAMILY,
        0x0086_07e0,
        parse_name(e, game, file, number, label, time)
    ) {
        return;
    }
    typed_call!(
        FAMILY,
        0x0086_00b0,
        read_description(
            e,
            game,
            file,
            number,
            Ptr::<()>::NULL,
            label,
            Ptr::<()>::NULL,
            Ptr::<()>::NULL,
            Ptr::<()>::NULL,
            time,
            Ptr::<()>::NULL,
            0u8
        )
    );
    if name.is_null() {
        return;
    }
    if let Some(kind) = describe_kind(e, file) {
        let text = label_setting(e, kind);
        copy_label(e, name, text);
        for source in [Ptr::new(0x0108_1aa8), label] {
            typed_call!(
                crt::FAMILY,
                0x0040_6d50,
                crt::game_wrappers::strcat_s(e, name, 255, source)
            );
        }
    } else {
        let path = save_filename(e, file);
        let leaf = save_basename(e, path);
        if !super::save_files::matches_prefix(e, Ptr::new(leaf), 0x0108_06a8, 5) {
            copy_label(e, name, leaf);
            let length = label_length(e, name.addr());
            if length > 4 {
                e.mem.set_u8(name.addr() + length - 4, 0);
            }
            if length > 18 {
                e.mem.set_u8(name.addr() + 18, 0);
            }
        }
    }
}
fn format_description(e: &mut Engine, fields: Ptr, save: Ptr, level: Ptr, time: Ptr, date: Ptr) {
    if !save.is_null() {
        let prefix = label_setting(e, 0x011d_2028);
        let number = u32::from(e.mem.u16(fields.addr()));
        e.call(
            0x0040_6d00,
            &args![save, 300u32, 0x0108_1ad4u32, prefix, number],
        );
    }
    if !level.is_null() {
        // The x87 conversion yields the integer indefinite on overflow.
        let value = f64::from(e.mem.f32(fields.addr() + 4));
        let number = super::impact_records::truncate_low_word(value);
        let prefix = label_setting(e, 0x011d_4624);
        e.call(
            0x0040_6d00,
            &args![level, 300u32, 0x0108_1ad4u32, prefix, number],
        );
    }
    if !time.is_null() {
        let seconds = e.mem.u32(fields.addr() + 24) / 1000;
        e.call(
            0x0040_6d00,
            &args![
                time,
                300u32,
                0x0108_1ac4u32,
                seconds / 3600,
                seconds / 60 % 60,
                seconds % 60
            ],
        );
    }
    if !date.is_null() {
        let [month, day, year, hour, minute] =
            [2, 6, 0, 8, 10].map(|offset| u32::from(e.mem.u16(fields.addr() + 8 + offset)));
        e.call(
            0x0040_6d00,
            &args![date, 300u32, 0x0108_1aacu32, month, day, year, hour, minute],
        );
    }
}
// Typed from 008600b0
#[allow(clippy::too_many_arguments)]
pub fn read_description(
    e: &mut Engine,
    game: Ptr,
    file: Ptr,
    value: Ptr,
    name: Ptr,
    save: Ptr,
    location: Ptr,
    level: Ptr,
    date: Ptr,
    time: Ptr,
    height: Ptr,
    is_open: u8,
) -> u32 {
    let opened = if is_open == 0 {
        typed_call!(
            FAMILY,
            0x0085_7370,
            super::save_files::open_save(e, game, file, Ptr::<()>::NULL, 2u32)
        )
    } else {
        file
    };
    let close_owned = |e: &mut Engine| {
        if is_open == 0 {
            typed_call!(FAMILY,0x0085_78b0,super::record_streams::tessaveloadgame_destruct(e,game,opened,2u32);inline);
        }
    };
    let size = if !opened.is_null()
        && typed_call!(
            crate::ai::FAMILY,
            0x0089_05f0,
            crate::ai::actor_p2_trap::byte_at_2c(e, opened)
        ) != 0
    {
        typed_call!(
            FAMILY,
            0x0086_0e20,
            super::save_header::read_header(e, game, opened, false)
        )
    } else {
        0
    };
    if size == 0 {
        if !value.is_null() {
            e.mem.set_u32(value.addr(), 0);
        }
        for text in [name, save, location, level, date, time] {
            if !text.is_null() {
                typed_call!(
                    crt::FAMILY,
                    0x0040_6d30,
                    crt::game_wrappers::strcpy_s(e, text, 300, Ptr::new(0x0101_1584))
                );
            }
        }
        if !height.is_null() {
            e.mem.set_u32(height.addr(), 0);
        }
        close_owned(e);
        return 0;
    }
    temporary(e, 32, |e, fields| {
        // The data reader receives the caller's file, even when open returned another handle.
        let texture = typed_call!(
            FAMILY,
            0x0086_0390,
            super::save_header::read_details(
                e,
                game,
                file,
                size,
                value,
                name,
                fields,
                location,
                fields.byte_add(4),
                fields.byte_add(8),
                fields.byte_add(24),
                height
            )
        );
        format_description(e, fields, save, level, time, date);
        let mode: u32 = e.global(0x010a_2480);
        e.vcall(opened.addr(), 0x14, &args![0u32, mode]);
        close_owned(e);
        texture
    })
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0085_fed0, describe(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)),
        entry!(0x0086_00b0,read_description(Ptr,Ptr,Ptr,Ptr,Ptr,Ptr,Ptr,Ptr,Ptr,Ptr,u8)->u32),
        entry!(0x0086_07e0,parse_name(Ptr,Ptr,Ptr,Ptr,Ptr)->bool),
    ]
}
