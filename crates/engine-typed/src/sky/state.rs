//! Serialization, blend state and sound timing for the sky.
use super::{clouds, pointer_get, pointer_set, run_00639ce0, FAMILY};
use crate::native::to_float;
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

// Typed from 00639bf0
/// Copy the handle through a stack temporary, then attach the weather and sound metadata.
#[allow(clippy::too_many_arguments)]
pub fn init_sound(
    e: &mut Engine,
    sound: u32,
    id: u32,
    flag: u32,
    status: u32,
    weather: u32,
    kind: u32,
    form: u32,
) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0041_a250,
        extra_data::access::sound_handle_init(e, sound)
    );
    e.with_stack(12, |e, temp| {
        let temp = temp.addr();
        e.mem.set_u32(temp, id);
        e.mem.set_u32(temp + 4, flag);
        e.mem.set_u32(temp + 8, status);
        typed_call!(
            extra_data::FAMILY,
            0x0041_8900,
            extra_data::access::sound_handle_copy(e, sound, temp)
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, temp)
        );
    });
    e.mem.set_u32(sound + 12, weather);
    e.mem.set_u32(sound + 16, kind);
    e.mem.set_u32(sound + 20, form);
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(e, Ptr::new(sound + 24), 0i32, 4u32)
    );
    sound
}

// Typed from 0063b0a0
/// Refresh colors and fog in the short update, then tick the atmosphere and sun in order.
pub fn short_update(e: &mut Engine, sky: u32, delta: f32) {
    typed_call!(FAMILY, 0x0063_b120, super::palette::update(e, sky));
    typed_call!(FAMILY, 0x0063_bce0, super::fog::update(e, sky));
    super::frame::components(e, sky, delta, &[0x20, 0x28]);
    super::frame::publish_fog(e, sky);
}

// Typed from 0063dd50
/// Read the weather byte at a signed displacement from the start of its data block.
pub fn weather_byte(e: &mut Engine, weather: u32, index: i32) -> u8 {
    e.mem
        .u8(weather.wrapping_add(0xe0).wrapping_add_signed(index))
}

// Typed from 0063e010
/// Stop each sky sound up to the first empty node, following links after playback stops.
pub fn stop_sounds(e: &mut Engine, sky: u32) {
    let mut node = e.mem.u32(sky + 0xfc);
    while node != 0 && list_item(e, node) != 0 {
        let handle = list_item(e, node);
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_88f0,
            crate::bs_audio::handle::stop(e, crate::word_as(handle))
        );
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

pub(super) fn list_item(e: &mut Engine, node: u32) -> u32 {
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(slot)
}

// Typed from 0063e060
/// Find a matching sound and weather before the first empty list entry.
pub fn has_sound(e: &mut Engine, sky: u32, form: u32, weather: u32) -> bool {
    let mut node = e.mem.u32(sky + 0xfc);
    while node != 0 && list_item(e, node) != 0 {
        let sound = list_item(e, node);
        if e.mem.u32(sound + 0x14) == form {
            let same_form = list_item(e, node);
            if e.mem.u32(same_form + 0xc) == weather {
                return true;
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    false
}

fn clear_effects(e: &mut Engine, sky: u32) {
    let layers = e.mem.u32(sky + 0x2c);
    if layers != 0 {
        typed_call!(
            FAMILY,
            0x0063_4930,
            clouds::clouds_clear_trans_textures(e, Ptr::new(layers))
        );
    }
    let precipitation = e.mem.u32(sky + 0x38);
    if precipitation != 0 {
        typed_call!(
            FAMILY,
            0x0063_7800,
            super::precipitation::precipitation_flush_all(e, Ptr::new(precipitation))
        );
    }
}

// Typed from 0063d060
/// Drop the active and override weather, then refresh lighting after clearing sky effects.
pub fn reset_weather(e: &mut Engine, sky: u32) {
    let flags = e.mem.u32(sky + 0x118);
    e.mem.set_u32(sky + 0x118, flags | 1);
    for offset in [0x1c, 0x14, 0x10] {
        e.mem.set_u32(sky + offset, 0);
    }
    typed_call!(FAMILY, 0x0063_e860, accelerate(e, sky, false));
    clear_effects(e, sky);
    typed_call!(FAMILY, 0x0063_ef20, super::hdr::update(e, sky));
}

// Typed from 0063d0e0
/// Finish a weather change immediately and invalidate the player's cached region.
pub fn force_weather(e: &mut Engine, sky: u32, weather: u32, override_active: bool) {
    let (selected, other) = if override_active {
        (0x1c, 0x18)
    } else {
        (0x18, 0x1c)
    };
    e.mem.set_u32(sky + selected, weather);
    e.mem.set_u32(sky + 0x10, weather);
    e.mem.set_u32(sky + other, 0);
    e.mem.set_u32(sky + 0x14, 0);
    typed_call!(FAMILY, 0x0063_e860, accelerate(e, sky, false));
    e.mem.set_f32(sky + 0xf4, 1.0);
    let hour = e.mem.f32(sky + 0xec);
    e.mem.set_f32(sky + 0xf0, hour);
    let player = e.global::<u32>(0x011d_ea3c);
    typed_call!(
        ai::FAMILY,
        0x0093_a7a0,
        ai::records::set_player_character_p_occupied_region(e, Ptr::new(player), Ptr::NULL)
    );
    let flags = e.mem.u32(sky + 0x118);
    e.mem.set_u32(sky + 0x118, flags | 2);
    let updated = e.mem.u32(sky + 0x118);
    e.mem.set_u32(sky + 0x118, updated & !1);
    typed_call!(FAMILY, 0x0063_ef20, super::hdr::update(e, sky));
    clear_effects(e, sky);
}

// Typed from 0063e210
/// Release each installed sky component in draw-resource order.
pub fn unload_textures(e: &mut Engine, sky: u32) {
    let layers = e.mem.u32(sky + 0x2c);
    if layers != 0 {
        typed_call!(
            FAMILY,
            0x0063_49e0,
            clouds::clouds_remove_textures(e, Ptr::new(layers))
        );
        let current = e.mem.u32(sky + 0x2c);
        typed_call!(
            FAMILY,
            0x0063_4930,
            clouds::clouds_clear_trans_textures(e, Ptr::new(current))
        );
    }
    for offset in [0x30, 0x34] {
        let moon = e.mem.u32(sky + offset);
        if moon != 0 {
            typed_call!(
                FAMILY,
                0x0063_69a0,
                super::run_006368f0::unload_moon_textures(e, moon)
            );
        }
    }
    let sun = e.mem.u32(sky + 0x28);
    if sun != 0 {
        engine_core::typed_call!(
            crate::sky::FAMILY,
            0x0064_2940,
            crate::sky::unplaced_a_009::reset_sun_billboard_textures(e, crate::word_as(sun))
        );
    }
    let stars = e.mem.u32(sky + 0x24);
    if stars != 0 {
        typed_call!(FAMILY, 0x0063_e290, detach_stars(e, stars));
    }
}

// Typed from 0063e0d0
/// Start a weather sound when due and suppress volume changes within the tolerance.
pub fn play_sound(e: &mut Engine, sound: u32, volume: f32) {
    if typed_call!(
        crate::interface::FAMILY,
        0x0070_2360,
        crate::interface::interface_cpp::interface_is_in_menu_mode(e)
    ) || typed_call!(
        crate::interface::FAMILY,
        0x0070_5ea0,
        crate::interface::interface_cpp_p2::interface_is_in_game_loading_menu_open(e)
    ) {
        return;
    }
    if !engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8ce0, crate::bs_audio::handle::is_valid(e, crate::word_as(sound)); registers sound).bool() {
        let id = pointer_get(e, sound);
        e.with_stack(12, |e, request| {
            let audio = typed_call!(
                game_update::FAMILY,
                0x0045_3a70,
                game_update::readers::audio(e)
            );
            typed_call!(
                crate::audio::FAMILY,
                0x00ad_73b0,
                crate::audio::bsaudio::bs_audio_get_sound_handle_by_numeric_id(
                    e,
                    Ptr::new(audio),
                    request,
                    id,
                    0x20
                )
            );
            typed_call!(
                extra_data::FAMILY,
                0x0041_8900,
                extra_data::access::sound_handle_copy(e, sound, request.addr())
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, request.addr())
            );
        });
    }
    let timed = e.mem.u32(sound + 0x10) != 3;
    if (!timed || typed_call!(FAMILY, 0x0063_9c90, advance_sound(e, Ptr::new(sound), 1000)))
        && !engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8930, crate::bs_audio::handle::is_playing(e, crate::word_as(sound)); registers sound).bool()
    {
        engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8830, crate::bs_audio::handle::play(e, crate::word_as(sound), crate::word_as(u32::from(timed))));
    }
    let current = engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8a20, crate::bs_audio::handle::get_volume(e, crate::word_as(sound)); registers sound).f32();
    let delta = to_float(f64::from(current) - f64::from(volume));
    let distance = typed_call!(
        crate::pathing::FAMILY,
        0x0040_8840,
        crate::pathing::point::abs(e, delta)
    )
    .into_ret()
    .f64();
    if distance > e.global::<f64>(0x0101_6408) {
        e.call(0x00ad_89e0, &args![sound, volume]);
    }
}

// Typed from 0063a080
/// Run the complete teardown even when the caller owns the allocation.
pub fn delete_sky(e: &mut Engine, sky: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0063_a0b0, destroy_sky(e, sky));
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, Ptr::new(sky))
        );
    }
    sky
}

pub(super) fn root_scene(e: &mut Engine, slot: u32) -> u32 {
    let root = pointer_get(e, slot);
    typed_call!(
        ai::FAMILY,
        0x0096_11e0,
        ai::actor_frame::word_at_18(e, Ptr::new(root))
    )
}

// Typed from 0063a0b0
/// Detach the root after deleting the component objects, then drain the sound list.
pub fn destroy_sky(e: &mut Engine, sky: u32) {
    e.mem.set_u32(sky, 0x0104_edec);
    for offset in [0x20, 0x24, 0x2c, 0x28, 0x30, 0x34, 0x38] {
        super::delete_component(e, sky + offset);
    }
    pointer_set(e, sky + 8, 0);
    let slot = sky + 4;
    if typed_call!(
        forms::FAMILY,
        0x0052_aa80,
        forms::fallout_shared::word_differs(e, slot, 0)
    ) && root_scene(e, slot) != 0
    {
        let scene = root_scene(e, slot);
        let root = pointer_get(e, slot);
        e.vcall(scene, 0xe8, &args![root]);
    }
    pointer_set(e, slot, 0);
    let mut node = e.mem.u32(sky + 0xfc);
    while node != 0 && list_item(e, node) != 0 {
        let item = list_item(e, node);
        if item != 0 {
            typed_call!(FAMILY, 0x0063_a3c0, delete_sound(e, Ptr::new(item), 1));
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let head = e.mem.u32(sky + 0xfc);
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, Ptr::new(head))
    );
    let list = e.mem.u32(sky + 0xfc);
    if list != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, Ptr::new(list), 1)
        );
    }
    for offset in [8, 4] {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, Ptr::new(sky + offset))
        );
    }
}

fn matching_sound(e: &mut Engine, mut node: u32, weather: u32, form: u32, kind: u32) -> bool {
    while node != 0 {
        let item = list_item(e, node);
        if item == 0 {
            break;
        }
        let matches = e.mem.u32(item + 20) == form
            && e.mem.u32(item + 12) == weather
            && e.mem.u32(item + 16) == kind;
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        if matches {
            return true;
        }
    }
    false
}

fn new_weather_sound(e: &mut Engine, handle: u32, weather: u32, kind: u32, form: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x1c)
    );
    if block.is_null() {
        return 0;
    }
    e.with_stack(12, |e, slot| {
        let p = slot.addr();
        typed_call!(
            extra_data::FAMILY,
            0x0041_8900,
            extra_data::access::sound_handle_copy(e, p, handle)
        );
        let id = e.mem.u32(p);
        let flag = e.mem.u32(p + 4);
        let status = e.mem.u32(p + 8);
        typed_call!(
            FAMILY,
            0x0063_9bf0,
            init_sound(e, block.addr(), id, flag, status, weather, kind, form)
        )
    })
}

// Typed from 0063ddb0
/// Attach each distinct weather description, releasing temporary duplicate handles.
pub fn add_sounds(e: &mut Engine, sky: u32, weather: u32) {
    if weather == 0 {
        return;
    }
    let mut node = typed_call!(
        FAMILY,
        0x0063_dff0,
        super::weather_fields::weather_sounds(e, weather)
    )
    .addr();
    while node != 0 {
        let desc = list_item(e, node);
        if desc == 0 {
            break;
        }
        e.with_stack(12, |e, handle| {
            let h = handle.addr();
            typed_call!(
                extra_data::FAMILY,
                0x0041_a250,
                extra_data::access::sound_handle_init(e, h)
            );
            let setting = typed_call!(
                game_update::FAMILY,
                0x0040_8d60,
                game_update::readers::setting_byte(e, 0x011c_cb8c)
            );
            let kind = e.mem.u32(desc + 4);
            if e.mem.u8(setting) != 0 || kind != 1 {
                let flags = if kind == 3 { 0x21 } else { 0x31 };
                e.with_stack(12, |e, result| {
                    let audio = typed_call!(
                        game_update::FAMILY,
                        0x0045_3a70,
                        game_update::readers::audio(e)
                    );
                    let id = e.mem.u32(desc);
                    let filled = typed_call!(
                        crate::audio::FAMILY,
                        0x00ad_73b0,
                        crate::audio::bsaudio::bs_audio_get_sound_handle_by_numeric_id(
                            e,
                            Ptr::new(audio),
                            result,
                            id,
                            flags
                        )
                    );
                    typed_call!(
                        extra_data::FAMILY,
                        0x0041_8900,
                        extra_data::access::sound_handle_copy(e, h, filled.addr())
                    );
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0048_3710,
                        crate::dispatch::refs::nothing_1(e, result.addr())
                    );
                });
            }
            let form = e.mem.u32(desc);
            let head = e.mem.u32(sky + 0xfc);
            if matching_sound(e, head, weather, form, kind) {
                engine_core::typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8d10,
                    crate::bs_audio::handle::release(e, crate::word_as(h))
                );
            } else {
                let item = new_weather_sound(e, h, weather, kind, form);
                let list = e.mem.u32(sky + 0xfc);
                e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), item);
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x005a_e3d0,
                        crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                            e,
                            crate::word_as(list),
                            crate::word_as(slot)
                        )
                    );
                });
                if kind == 3 {
                    let count = e.global::<u8>(0x011c_cb74);
                    e.set_global(0x011c_cb74, count.wrapping_add(1));
                }
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, h)
            );
        });
    }
}

// Typed from 0063d040
/// The same slot holds a sun node, menu reference or audio clock depending on the caller.
pub fn word_at_14(e: &mut Engine, base: u32) -> u32 {
    pointer_get(e, base + 0x14)
}

fn hide_nodes(e: &mut Engine, sky: u32, hidden: u8) {
    if pointer_get(e, sky + 4) != 0 {
        let root = pointer_get(e, sky + 4);
        typed_call!(
            crate::scene::FAMILY,
            0x0045_0f90,
            crate::scene::trees::set_app_culled(e, Ptr::new(root), hidden)
        );
    }
    let sun = e.mem.u32(sky + 0x28);
    if sun != 0 {
        let node = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, Ptr::new(sun))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0045_0f90,
            crate::scene::trees::set_app_culled(e, node, hidden)
        );
    }
}

fn drain_sounds(e: &mut Engine, head: u32) {
    while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, head)) {
        let handle = list_item(e, head);
        if engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8930, crate::bs_audio::handle::is_playing(e, crate::word_as(handle)); registers handle).bool() {
            let active = list_item(e, head);
            engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_88f0, crate::bs_audio::handle::stop(e, crate::word_as(active)));
        }
        let current = list_item(e, head);
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8d10,
            crate::bs_audio::handle::release(e, crate::word_as(current))
        );
        let item = list_item(e, head);
        if item != 0 {
            typed_call!(FAMILY, 0x0063_a3c0, delete_sound(e, Ptr::new(item), 1));
        }
        typed_call!(
            FAMILY,
            0x0063_f7b0,
            super::runs::pop_first_node(e, Ptr::new(head))
        );
    }
}

// Typed from 0063a3f0
/// Apply visibility and sound changes only when crossing a sky mode boundary.
pub fn set_mode(e: &mut Engine, sky: u32, mode: u32) {
    let old = e.mem.u32(sky + 0xf8);
    match (old, mode) {
        (0 | 1 | 4, 2 | 3) => {
            typed_call!(FAMILY, 0x0063_e2f0, super::climate::load(e, sky));
            let clouds = e.mem.u32(sky + 0x2c);
            if clouds != 0 {
                typed_call!(
                    FAMILY,
                    0x0063_a610,
                    super::weather_fields::mark_clouds(e, clouds)
                );
            }
            hide_nodes(e, sky, 0);
        }
        (2..=4, 0 | 1) => {
            typed_call!(FAMILY, 0x0063_e210, unload_textures(e, sky));
            hide_nodes(e, sky, 1);
            let head = e.mem.u32(sky + 0xfc);
            drain_sounds(e, head);
            e.set_global(0x011c_cb74, 0u8);
            e.mem.set_u32(sky + 0xf8, mode);
            let precip = e.mem.u32(sky + 0x38);
            if precip != 0 {
                typed_call!(
                    FAMILY,
                    0x0063_6ed0,
                    super::precipitation::precipitation_update(e, Ptr::new(precip), 0.0f32)
                );
            }
            e.mem.set_f32(sky + 0x100, 0.0);
        }
        _ => {}
    }
    e.mem.set_u32(sky + 0xf8, mode);
    typed_call!(FAMILY, 0x0063_ef20, super::hdr::update(e, sky));
}

pub(super) fn timed(e: &mut Engine, line: u32, work: impl FnOnce(&mut Engine)) {
    e.with_stack(8, |e, guard| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(e, guard, 0x21, 1u8, 0x0104_edf0, line)
        );
        work(e);
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, guard)
        );
    });
}

// Typed from 0063c8f0
/// Resolve the climate override before deciding whether to reload the default form.
pub fn set_climate(e: &mut Engine, sky: u32, requested: u32, force: bool) {
    timed(e, 0x5b8, |e| {
        let mut climate = requested;
        if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
            climate = e.site(0x0063_c918, &[requested]).unwrap_or(requested);
        }
        if climate == 0 && (e.mem.u32(sky + 12) == 0 || force) {
            let form = typed_call!(
                forms::FAMILY,
                0x0048_39c0,
                forms::tesform::form_by_id(e, 0x15f)
            );
            climate = typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(e, form, 0, 0x0118_3028, 0x0118_4170, 0)
            );
        }
        if climate != 0 && (e.mem.u32(sky + 12) != climate || force) {
            e.mem.set_u32(sky + 12, climate);
            typed_call!(
                FAMILY,
                0x0063_c9f0,
                super::weather_fields::invalidate_climate_times(e, sky)
            );
            typed_call!(FAMILY, 0x0063_d060, reset_weather(e, sky));
            let flags = e.mem.u32(sky + 0x118);
            e.mem.set_u32(sky + 0x118, flags | 0x40);
        }
    });
}

fn read_bytes(e: &mut Engine, buffer: u32, destination: u32, size: u32) {
    typed_call!(
        save::FAMILY,
        0x0086_4980,
        save::load_game_buffer::load_raw(e, Ptr::new(buffer), Ptr::new(destination), size)
    );
}

// Typed from 0063ecb0
/// Restore weather references and blend state. Older buffers store the three fog colour
/// components together and the saved flags contribute only the acceleration bit.
pub fn load_sky(e: &mut Engine, sky: u32, buffer: u32) {
    let game = e.global::<u32>(0x011d_df38);
    if typed_call!(FAMILY, 0x0063_ef00, skip_restore(e, game)) {
        return;
    }
    let precip = e.mem.u32(sky + 0x38);
    if precip != 0 {
        typed_call!(
            FAMILY,
            0x0063_7800,
            super::precipitation::precipitation_flush_all(e, Ptr::new(precip))
        );
    }
    let layers = e.mem.u32(sky + 0x2c);
    if layers != 0 {
        typed_call!(
            FAMILY,
            0x0063_4930,
            clouds::clouds_clear_trans_textures(e, Ptr::new(layers))
        );
        let current = e.mem.u32(sky + 0x2c);
        typed_call!(
            FAMILY,
            0x0063_a610,
            super::weather_fields::mark_clouds(e, current)
        );
    }
    for offset in WEATHER_IDS {
        let id = typed_call!(
            save::FAMILY,
            0x0086_48a0,
            save::load_game_buffer::load_form_id(e, Ptr::new(buffer))
        );
        let form = typed_call!(
            forms::FAMILY,
            0x0048_39c0,
            forms::tesform::form_by_id(e, id)
        );
        let weather = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(e, form, 0, 0x0118_3028, 0x0118_629c, 0)
        );
        e.mem.set_u32(sky + offset, weather);
    }
    for offset in [0xec, 0xf0, 0xf4] {
        read_bytes(e, buffer, sky + offset, 4);
    }
    e.with_stack(4, |e, temp| {
        read_bytes(e, buffer, temp.addr(), 4);
        let bit = e.mem.u32(temp.addr()) & 8;
        let old = e.mem.u32(sky + 0x118);
        e.mem.set_u32(sky + 0x118, (old & !8) | bit);
    });
    read_bytes(e, buffer, sky + 0x110, 4);
    if e.vcall(buffer, 0, &[]).u8() < 0x12 {
        read_bytes(e, buffer, sky + 0xb4, 12);
    } else {
        for offset in [0xb4, 0xb8, 0xbc] {
            read_bytes(e, buffer, sky + offset, 4);
        }
    }
    for offset in [0xe4, 0xe8, 0xf8] {
        read_bytes(e, buffer, sky + offset, 4);
    }
    typed_call!(FAMILY, 0x0063_ac70, super::frame::update(e, sky, 0.0));
    typed_call!(FAMILY, 0x0063_ef20, super::hdr::update(e, sky));
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0063_ecb0, load_sky(u32, u32)),
        entry!(0x0063_c8f0, set_climate(u32, u32, bool)),
        entry!(0x0063_a3f0, set_mode(u32, u32)),
        entry!(0x0063_d040,word_at_14(u32)->u32),
        entry!(0x0063_d1d0, super::transition::update(u32)),
        entry!(0x0063_ca20, super::climate::rebuild(u32)),
        entry!(0x0063_e2f0, super::climate::load(u32)),
        entry!(0x0063_a630, super::initialize::initialize(u32, u32, u32)),
        entry!(0x0063_ac70, super::frame::update(u32, f32)),
        entry!(0x0063_ef20, super::hdr::update(u32)),
        entry!(0x0063_d5e0, super::weather_audio::update(u32)),
        entry!(0x0063_ddb0, add_sounds(u32, u32)),
        entry!(0x0063_a080,delete_sky(u32,u32)->u32),
        entry!(0x0063_a0b0, destroy_sky(u32)),
        entry!(0x0063_e210, unload_textures(u32)),
        entry!(0x0063_e0d0, play_sound(u32, f32)),
        entry!(0x0063_d060, reset_weather(u32)),
        entry!(0x0063_d0e0, force_weather(u32, u32, bool)),
        entry!(0x0063_e940,record_size(u32)->u16),
        entry!(0x0063_e9f0, save_legacy(u32)),
        entry!(0x0063_eb70, save_to_buffer(u32, u32)),
        entry!(0x0063_ef00,skip_restore(u32)->bool),
        entry!(0x0063_e860, accelerate(u32, bool)),
        entry!(0x0063_c440,cloud_node(u32,i32)->Ptr),
        entry!(0x0063_e290, detach_stars(u32)),
        entry!(0x0063_9bf0,init_sound(u32,u32,u32,u32,u32,u32,u32)->u32),
        entry!(0x0063_b120, super::palette::update(u32)),
        entry!(0x0063_bce0, super::fog::update(u32)),
        entry!(0x0063_b0a0, short_update(u32, f32)),
        entry!(0x0063_dd50,weather_byte(u32,i32)->u8),
        entry!(0x0063_e010, stop_sounds(u32)),
        entry!(0x0063_e060,has_sound(u32,u32,u32)->bool),
        entry!(0x0063_9c90,advance_sound(Ptr,u32)->bool),
        entry!(0x0063_a3c0,delete_sound(Ptr,u32)->Ptr),
    ]
}
