//! Serialization, blend state and sound timing for the sky.
use super::{clouds, pointer_get, pointer_set, run_00639ce0, FAMILY};
use crate::{ai, draw_f, extra_data, forms, game_update, save};
use engine_core::prelude::*;
use engine_core::typed::leaf;

const BUFFER: u32 = 0x011d_e45c;
const WEATHER_IDS: [u32; 4] = [0x10, 0x14, 0x18, 0x1c];

fn version(e: &mut Engine) -> u8 {
    let buffer = e.global::<u32>(BUFFER);
    typed_call!(
        ai::FAMILY,
        0x008d_f040,
        ai::fields::highprocess_read_u8_at_80(e, Ptr::new(buffer))
    )
}

// Typed from 0063e940
/// The override ID and blend fields were added at separate save versions.
pub fn record_size(e: &mut Engine, _sky: u32) -> u16 {
    let ids = if version(e) >= 0x5d { 16 } else { 12 };
    let data = if version(e) >= 0x69 { 24 } else { 16 };
    ids + data
}

fn write_id(e: &mut Engine, form: u32) {
    e.with_stack(4, |e, temp| {
        let id = if form == 0 {
            0
        } else {
            typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
        };
        e.mem.set_u32(temp.addr(), id);
        let buffer = e.global::<u32>(BUFFER);
        typed_call!(
            forms::FAMILY,
            0x0085_7a10,
            forms::record_streams::tes_save_load_game_save_numeric_id(e, Ptr::new(buffer), temp, 4)
        );
    });
}

fn write_fields(e: &mut Engine, sky: u32, offsets: &[u32]) {
    let buffer = e.global::<u32>(BUFFER);
    for &offset in offsets {
        typed_call!(
            forms::FAMILY,
            0x0085_79b0,
            forms::operations::tessaveloadgame_invoke_memcpy(
                e,
                Ptr::new(buffer),
                Ptr::new(sky + offset),
                4
            )
        );
    }
}

// Typed from 0063e9f0
/// Save the weather IDs and blend state in the versioned global stream.
pub fn save_legacy(e: &mut Engine, sky: u32) {
    for offset in WEATHER_IDS[..3].iter().copied() {
        let form = e.mem.u32(sky + offset);
        write_id(e, form);
    }
    if version(e) >= 0x5d {
        let form = e.mem.u32(sky + WEATHER_IDS[3]);
        write_id(e, form);
    }
    write_fields(e, sky, &[0xec, 0xf0, 0xf4, 0xf8]);
    if version(e) >= 0x69 {
        write_fields(e, sky, &[0x118, 0x110]);
    }
}

// Typed from 0063eb70
/// The explicit buffer format includes all four IDs, followed by eleven words.
pub fn save_to_buffer(e: &mut Engine, sky: u32, buffer: u32) {
    for offset in WEATHER_IDS {
        let form = e.mem.u32(sky + offset);
        typed_call!(
            save::FAMILY,
            0x0086_5df0,
            save::refs::save_form_id(e, Ptr::new(buffer), Ptr::new(form), 0)
        );
    }
    for offset in [
        0xec, 0xf0, 0xf4, 0x118, 0x110, 0xb4, 0xb8, 0xbc, 0xe4, 0xe8, 0xf8,
    ] {
        typed_call!(
            save::FAMILY,
            0x0086_5e50,
            save::savegame_buffer::save_bytes(e, Ptr::new(buffer), Ptr::new(sky + offset), 4, 0)
        );
    }
}

// Typed from 0063ef00
/// Game flag that suppresses player placement and sky restoration.
pub fn skip_restore(e: &mut Engine, game: u32) -> bool {
    e.mem.u32(game.wrapping_add(0x244)) & 0x40 != 0
}

// Typed from 0063e860
/// Remember the start of an accelerated blend once. With no previous
/// weather, or when stopping, clear both the flag and saved percentage.
pub fn accelerate(e: &mut Engine, sky: u32, start: bool) {
    let previous = e.mem.u32(sky + 0x14);
    let flags = e.mem.u32(sky + 0x118);
    if !start || previous == 0 {
        e.mem.set_u32(sky + 0x118, flags & !8);
        e.mem.set_u32(sky + 0x110, 0);
    } else if flags & 8 == 0 {
        e.mem.set_u32(sky + 0x118, flags | 8);
        let pct = e.mem.u32(sky + 0xf4);
        e.mem.set_u32(sky + 0x110, pct);
    }
}

// Typed from 0063c440
/// Read the cloud geometry through its layer's smart pointer.
pub fn cloud_node(e: &mut Engine, cloud: u32, layer: i32) -> Ptr {
    Ptr::new(pointer_get(e, clouds::cloud_slot(cloud, layer)))
}

// Typed from 0063e290
/// Detach the star geometry, then release the smart pointer even without a parent.
pub fn detach_stars(e: &mut Engine, stars: u32) {
    if pointer_get(e, stars + 4) != 0 {
        let parent = pointer_get(e, stars + 4);
        let child = pointer_get(e, stars + 8);
        e.vcall(parent, 0xe8, &args![child]);
    }
    pointer_set(e, stars + 8, 0);
}

// Typed from 00639c90
/// Advance the sound deadline only after the current tick passes it.
pub fn advance_sound(e: &mut Engine, sound: Ptr, delay: u32) -> bool {
    let now = typed_call!(
        game_update::FAMILY,
        0x0045_7fe0,
        game_update::readers::ticks(e)
    );
    let deadline = typed_call!(FAMILY, 0x0063_9ce0, run_00639ce0::low_bits_18(e, sound));
    let limit = typed_call!(
        extra_data::FAMILY,
        0x0042_f5a0,
        extra_data::arrays::min_word(e, 0x8000_0000, deadline)
    );
    if now <= limit {
        return false;
    }
    typed_call!(
        FAMILY,
        0x0063_9d00,
        run_00639ce0::set_low_bits_18(e, sound, now.wrapping_add(delay))
    );
    true
}

// Typed from 0063a3c0
/// Destroy the sound record and free its storage when requested by the caller.
pub fn delete_sound(e: &mut Engine, sound: Ptr, flags: u32) -> Ptr {
    typed_call!(
        forms::FAMILY,
        0x0052_d240,
        forms::lifecycle::tesimagespacemodifier_invoke_tes_form_empty(e, sound)
    );
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, sound)
        );
    }
    sound
}

fn sound_item(e: &mut Engine, node: u32) -> u32 {
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(slot)
}

// Typed from 0063e060
/// Find a matching sound and weather before the first empty list entry.
pub fn has_sound(e: &mut Engine, sky: u32, form: u32, weather: u32) -> bool {
    let mut node = e.mem.u32(sky + 0xfc);
    while node != 0 && sound_item(e, node) != 0 {
        let sound = sound_item(e, node);
        if e.mem.u32(sound + 0x14) == form {
            let same_form = sound_item(e, node);
            if e.mem.u32(same_form + 0xc) == weather {
                return true;
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    false
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0063_e940,record_size(u32)->u16),
        entry!(0x0063_e9f0, save_legacy(u32)),
        entry!(0x0063_eb70, save_to_buffer(u32, u32)),
        entry!(0x0063_ef00,skip_restore(u32)->bool),
        entry!(0x0063_e860, accelerate(u32, bool)),
        entry!(0x0063_c440,cloud_node(u32,i32)->Ptr),
        entry!(0x0063_e290, detach_stars(u32)),
        entry!(0x0063_e060,has_sound(u32,u32,u32)->bool),
        entry!(0x0063_9c90,advance_sound(Ptr,u32)->bool),
        entry!(0x0063_a3c0,delete_sound(Ptr,u32)->Ptr),
    ]
}
