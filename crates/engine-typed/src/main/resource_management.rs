//! File record reconstruction, stream access, and playback state.
use engine_core::prelude::*;
use engine_core::x87::x87_step;
use engine_core::x87::{x87_quiet_bits, x87_store32};

use crate::native::to_float;

layout! {



    pub struct TESSound: 0x68 {

        0x44 iMin: u8,

        0x45 iMax: u8,

        0x4C iAttenuation: u16,

        0x4E iTimeConstraints: u16,


        0x50 pAttenuationCurve: u16,

        0x5A iReverbAttenuation: u16,

        0x5C iPriority: u32,
    }


    pub struct SoundData: 0x24 {

        0x02 iPitch: u8,

        0x04 iFlags: u32,

        0x1C iLoopBegin: u32,

        0x20 iLoopEnd: u32,
    }


    pub struct TESRegionSound: 0x0C {

        0x00 uiSound: u32,

        0x04 uiFlags: u32,

        0x08 uiChance: u32,
    }
}
layout! {

    pub struct SeenData: 0x24 {

        0x04 pSeenBits: u32,
    }


    pub struct IntSeenData: 0x2c {

        0x24 cSectionX: u8,

        0x25 cSectionY: u8,

        0x28 pNextSection: u32,
    }
}
const ACQUIRE_OBJECT_SIZE: u32 = 0xb4;
const ADDED_COUNT: u32 = 0x30;
const AMBIENT_LOOP: u32 = 0x011d_d0d8;
const AMBIENT_REPLACED_FLAG: u32 = 0x011d_cfb0;
const AUDIO_DATA_HANDLER: u32 = 0x011c_3f2c;
const AUDIO_GET_SOUND_HANDLE_BY_FILENAME: u32 = 0x00ad_7480;
const CELLS_MAP_SIZE: u32 = 0x10;
const CELL_BLOCKS_MAP_SIZE: u32 = 0x18;
const CELL_NOT_RECONSTRUCTED: u32 = 0x0107_ea24;
const CHANCE_DIVISOR: u32 = 0x0107_c898;
const CHUNK_XCLC: u32 = 0x434c_4358;
const COPY_SOUND_DATA: u32 = 0x004e_75d0;
const CURRENT_REGION_SOUNDS: u32 = 0x011d_d014;
const CURRENT_SPACE: u32 = 0x011d_cfb4;
const CURRENT_TIME_SLOT: u32 = 0x011d_cfac;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const DAWN_TIME: u32 = 0x011f_6dc0;
const DAY_TIME: u32 = 0x011f_6dcc;
const DUSK_TIME: u32 = 0x011f_6dd8;
const FALLBACK_HEIGHT: u32 = 0x004d_c200;
const FALLBACK_WIDTH: u32 = 0x004d_c1f0;
const FAS_FADE_IN_TIME: u32 = 0x011d_d094;
const FAS_FADE_OUT_TIME: u32 = 0x011d_d050;
const FAS_FADE_START_TIME: u32 = 0x011d_d044;
const FILE_MAP_SIZE: u32 = 0x1c;
const FIVE: u32 = 0x0102_0998;
const FORMS_IN_FILE_MAP_VTABLE: u32 = 0x0107_e9d0;
const FORMS_MAP_SIZE: u32 = 0x14;
const FORM_NAME_SLOT: u32 = 0x130;
const FORM_NOT_RECONSTRUCTED: u32 = 0x0107_e9ec;
const HALF: u32 = 0x0101_6248;
const HALF_SECOND_SCALE: u32 = 0x0103_01a8;
const HEIGHT_OFFSET: u32 = 0x0102_31d8;
const IMPACT_MIXER_INIT_FOOTSTEPS: u32 = 0x0083_9ab0;
const IMPACT_MIXER_UPDATE: u32 = 0x0083_9d30;
const INIT_WORN: u32 = 0x0060_47c0;
const LAST_REGION_UPDATE: u32 = 0x011d_cfc0;
const LISTENER_POSITION_SLOT: u32 = 0xc;
const LOCK_ACOUSTIC_SPACE: u32 = 0x011d_cfa7;
const LOG_MESSAGE: u32 = 0x005b_5e40;
const MILLISECONDS_PER_SECOND: u32 = 0x0101_7b70;
const MINUS_ONE: u32 = 0x0101_a6b0;
const MODE_HEIGHT: u32 = 0x004d_e0f0;
const MODE_WIDTH: u32 = 0x004d_e0e0;
const MOVIE_PLAYER: u32 = 0x0126_fac4;
const MUTED_BY_MOVIE: u32 = 0x011d_e714;
const MYSTERIOUS_STRANGER_A01: u32 = 0x0107_c8cc;
const MYSTERIOUS_STRANGER_A02: u32 = 0x0107_c8b0;
const NEXT_SPACE: u32 = 0x011d_cfb8;
const NIGHT_TIME: u32 = 0x011f_6de4;
const NO_ACTIVATION_SOUND: u32 = 0x011d_cfa8;
const NO_FILE_CELL_MESSAGE: u32 = 0x0107_eaf0;
const NO_FILE_FORM_MESSAGE: u32 = 0x0107_ea90;
const NO_FILE_WORLD_MESSAGE: u32 = 0x0107_eb48;
const ONE_HUNDRED: u32 = 0x0101_7a40;
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_POSITION_SLOT: u32 = 0x1f4;
const PROCESS_LISTS: u32 = 0x011e_0e80;
const RECONSTRUCT_CELL: u32 = 0x011c_3f30;
const REFERENCE_SET_SCALE: u32 = 0x0056_7490;
const REGION_LOOP_FADE_IN_TIME: u32 = 0x011d_d06c;
const REGION_LOOP_FADE_OUT_TIME: u32 = 0x011d_cfe4;
const REGION_UPDATE_DISABLED: u32 = 0x011d_cfa6;
const SAVE_GAME_WARNING: u32 = 0x0084_5cc0;
const SAVE_LOAD_GAME: u32 = 0x011d_df38;
const SCOPE_NAME: u32 = 0x0108_2518;
const SCRAP_ARRAY_VTABLE: u32 = 0x0107_ed3c;
const SOUND_HANDLE_SET_FLAG_BYTE: u32 = 0x004f_15a0;
const SOUND_HANDLE_SET_POSITION: u32 = 0x00ad_8b60;
const SOUND_NOT_FOUND_MESSAGE: u32 = 0x0107_c854;
const SCOPE_SOURCE_FILE: u32 = 0x0107_d0a8;
const STREAM_READ_BYTES: u32 = 0x0046_2d80;
const RESOURCE_TABLE: u32 = 0x011d_d87c;
const TAG_BY_FORM_TYPE: u32 = 0x0118_7008;
const TAG_CELL: u32 = 0x0118_72b4;
const TAG_GRUP: u32 = 0x0118_7020;
const TAG_TES4: u32 = 0x0118_7014;
const TAG_TOFT: u32 = 0x0118_73c8;
const TAG_WRLD: u32 = 0x0118_7314;
const TES: u32 = 0x011d_ea10;
const TES_SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const THREAD_SCRAP_HEAP: u32 = 0x00aa_42e0;
const TIME_STEP: u32 = 0x0103_4200;
const TLS_FLAGS: u32 = 0x294;
const UI_ACTIVATE_NOTHING: u32 = 0x0107_47e0;
const UNDERWATER_LOOP: u32 = 0x011d_d0a0;
const UNDERWATER_LOOP_NAME: u32 = 0x0107_c8a0;
const UPDATE_ACOUSTIC_SPACE: u32 = 0x011d_cfb1;
const WORLD_SPACES_MAP_SIZE: u32 = 0x10;

fn any_value(e: &mut Engine, this: Ptr, test: impl Fn(&mut Engine, u32) -> bool) -> bool {
    e.with_stack(12, |e, locals| {
        let position_at = locals;
        let key_at = locals.byte_add(4);
        let value_at = locals.byte_add(8);
        let position = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, crate::word_as(this))
        );
        e.mem.set_u32(position_at.addr(), position);
        while e.mem.u32(position_at.addr()) != 0 {
            e.mem.set_u32(key_at.addr(), 0);
            e.mem.set_u32(value_at.addr(), 0);
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006b_7f20,
                crate::pathing::navmesh_info_map::map_step(
                    e,
                    crate::word_as(this),
                    crate::word_as(position_at),
                    crate::word_as(key_at),
                    crate::word_as(value_at)
                )
            );
            let value = e.mem.u32(value_at.addr());
            if test(e, value) {
                return true;
            }
        }
        false
    })
}

fn assign_file_handle(e: &mut Engine, target: u32, form: u32, flags: u32) {
    let file = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0051_1840,
        crate::dispatch::forward::forward_to_member_get_location_name(e, crate::word_as(form))
    );
    e.with_stack(0xC, |e, temporary| {
        let audio = audio_instance(e);
        let handle = e
            .call(
                AUDIO_GET_SOUND_HANDLE_BY_FILENAME,
                &args![audio, temporary, file, flags, form],
            )
            .u32();
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8900,
            crate::extra_data::access::sound_handle_copy(
                e,
                crate::word_as(target),
                crate::word_as(handle)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
        );
    });
}

fn audio_instance(e: &mut Engine) -> u32 {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    )
}

fn count_added(e: &mut Engine, this: Ptr) {
    let count = e.mem.u32(this.addr() + ADDED_COUNT);
    e.mem
        .set_u32(this.addr() + ADDED_COUNT, count.wrapping_add(1));
}

fn delete_values(e: &mut Engine, this: Ptr) {
    e.with_stack(12, |e, locals| {
        let position_at = locals;
        let key_at = locals.byte_add(4);
        let value_at = locals.byte_add(8);
        let position = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, crate::word_as(this))
        );
        e.mem.set_u32(position_at.addr(), position);
        while e.mem.u32(position_at.addr()) != 0 {
            e.mem.set_u32(key_at.addr(), 0);
            e.mem.set_u32(value_at.addr(), 0);
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006b_7f20,
                crate::pathing::navmesh_info_map::map_step(
                    e,
                    crate::word_as(this),
                    crate::word_as(position_at),
                    crate::word_as(key_at),
                    crate::word_as(value_at)
                )
            );
            let value = e.mem.u32(value_at.addr());
            if value != 0 {
                e.vcall(value, 0, &args![1u32]);
            }
        }
    });
}

fn drain_region_sound_map(e: &mut Engine) {
    e.with_stack(0xC, |e, scratch| {
        let position = scratch.addr();
        let key = scratch.addr() + 4;
        let handle = scratch.addr() + 8;
        let first = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, crate::word_as(CURRENT_REGION_SOUNDS))
        );
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006b_7f20,
                crate::pathing::navmesh_info_map::map_step(
                    e,
                    crate::word_as(CURRENT_REGION_SOUNDS),
                    crate::word_as(position),
                    crate::word_as(key),
                    crate::word_as(handle)
                )
            );
            let removed = e.mem.u32(key);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0040_5430,
                crate::ai::combat_threat_map::remove_at(
                    e,
                    crate::word_as(CURRENT_REGION_SOUNDS),
                    crate::word_as(removed)
                )
            );
            let first = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x004b_9ba0,
                crate::scene::maths::map_first(e, crate::word_as(CURRENT_REGION_SOUNDS))
            );
            e.mem.set_u32(position, first);
            let sound_handle = e.mem.u32(handle);
            fade_out_and_release(e, sound_handle, 300);
            let sound_handle = e.mem.u32(handle);
            if sound_handle != 0 {
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x007b_3fa0,
                    crate::interface::methods::racesexmenu_destruct_2(
                        e,
                        crate::word_as(sound_handle),
                        1u32
                    )
                );
            }
            e.mem.set_u32(handle, 0);
        }
    });
}

fn fade_out_ambient(e: &mut Engine, scale_at: u32) {
    let seconds = setting_value(e, FAS_FADE_OUT_TIME);
    let milliseconds = truncated_scaled(e, seconds, scale_at);
    fade_out_and_release(e, AMBIENT_LOOP, milliseconds);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_88d0,
        crate::extra_data::access::sound_handle_new(e, crate::word_as(AMBIENT_LOOP))
    );
}

fn fade_out_and_release(e: &mut Engine, handle: u32, milliseconds: u32) {
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8da0,
        crate::bs_audio::handle::fade_out_and_release(
            e,
            crate::word_as(handle),
            crate::word_as(milliseconds)
        )
    );
}

fn file_map_for(e: &mut Engine, this: Ptr, file: u32) -> u32 {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        if !(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0085_3130,
            crate::dispatch::refs::map_lookup(
                e,
                crate::word_as(this),
                crate::word_as(file),
                crate::word_as(slot)
            )
        ) != 0)
        {
            let block = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(FILE_MAP_SIZE))
            )
            .addr();
            let map = if block != 0 {
                engine_core::typed_call!(
                    crate::main_unit::FAMILY,
                    0x0084_2180,
                    crate::main_unit::operations::bgs_reconstruct_forms_in_file_map_constructor(
                        e,
                        crate::word_as(block)
                    )
                )
                .addr()
            } else {
                0
            };
            e.mem.set_u32(slot.addr(), map);
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0084_4700,
                crate::save::refs::set_at(
                    e,
                    crate::word_as(this),
                    crate::word_as(file),
                    crate::word_as(map)
                )
            );
        }
        e.mem.u32(slot.addr())
    })
}

fn inner(e: &mut Engine, interface: Ptr) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, interface.addr().wrapping_sub(0xc))
    )
}

fn is_playing(e: &mut Engine, handle: u32) -> bool {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8930,
        crate::bs_audio::handle::is_playing(e, crate::word_as(handle))
    ))
    .bool()
}

fn jip_pending_space(e: &mut Engine, next: u32) -> bool {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        return e.site(0x0082_d8ca, &[next]).is_some();
    }
    false
}

fn jip_sound_request(e: &mut Engine, handle: Ptr, sound: Ptr<TESSound>) {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        e.site(0x0082_d416, &[handle.addr(), sound.addr()]);
    }
}

fn member_or_new(
    e: &mut Engine,
    owner: u32,
    offset: u32,
    size: u32,
    make: fn(&mut Engine, u32) -> u32,
) -> u32 {
    if e.mem.u32(owner + offset) == 0 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(size))
        )
        .addr();
        let value = if block != 0 { make(e, block) } else { 0 };
        e.mem.set_u32(owner + offset, value);
    }
    e.mem.u32(owner + offset)
}

fn new_section(e: &mut Engine) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x2cu32)
    )
    .addr();
    if block == 0 {
        return 0;
    }
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0087_a100, crate::dispatch::misc_018::fn_0087a100(e, crate::word_as(block), 0u8, 0u8); words block, 0u32, 0u32).addr()
}

fn parent_cell_space(e: &mut Engine, player: u32) -> u32 {
    if engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
    ) == 0
    {
        0
    } else {
        let cell = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_7590,
            crate::cell_refs::methods::tes_object_cell_get_acoustic_space(e, crate::word_as(cell))
        )
    }
}

fn region_sound_allowed(
    e: &mut Engine,
    entry: Ptr<TESRegionSound>,
    sky: u32,
    game_hour: f32,
    (window_start, window_end): (f32, f32),
) -> bool {
    let mut allowed = true;
    if sky == 0 {
        return allowed;
    }
    let flags = e.get(entry, TESRegionSound::uiFlags);
    if flags & 0xffff != 0
        && engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0044_edb0,
            crate::facegen::keyframe::word_at_10(e, crate::word_as(sky))
        ) != 0
    {
        let weather = engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0044_edb0,
            crate::facegen::keyframe::word_at_10(e, crate::word_as(sky))
        );
        let mask = u32::from(engine_core::typed_call!(
            crate::sky::FAMILY,
            0x0063_dd50,
            crate::sky::state::weather_byte(e, weather, 0xbi32)
        ));
        if flags & 0xffff & mask == 0 && mask != 0 {
            allowed = false;
        }
    }
    let width = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0040_8840,
        crate::pathing::point::abs(e, crate::word_as(window_end - window_start))
    ) as f64;
    let step: f64 = e.global(TIME_STEP);
    if width >= step
        && ((window_start < window_end && (game_hour < window_start || window_end < game_hour))
            || (window_end < window_start && game_hour < window_start && window_end < game_hour))
    {
        allowed = false;
    }
    allowed
}

fn screen_size(e: &mut Engine, size: u32, fallback: Option<u32>) -> u32 {
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_e070,
        crate::cell_refs::fields::renderer_read_eyefinity_flag(e)
    ) != 0
        && engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_e080,
            crate::cell_refs::methods::renderer_read_global_eyefinity_flag(e)
        ) != 0
    {
        let value = e.call(size, &args![]).f64();
        return truncate_to_word(value);
    }
    match fallback {
        Some(function) => e.call(function, &args![]).u32(),
        None => 0,
    }
}

fn setting_below(e: &mut Engine, setting: u32, game_hour: f32) -> bool {
    setting_value(e, setting) < game_hour
}

fn setting_value(e: &mut Engine, setting: u32) -> f32 {
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    e.mem.f32(value)
}

fn sound_data<T: Scalar>(e: &mut Engine, sound: u32, field: Field<SoundData, T>) -> T {
    e.with_stack(0x24, |e, copy| {
        let block = e
            .call(COPY_SOUND_DATA, &args![sound, copy])
            .ptr::<SoundData>();
        e.get(block, field)
    })
}

fn start_ambient(e: &mut Engine, form: u32, fade_in_seconds: f32) {
    assign_file_handle(e, AMBIENT_LOOP, form, 0x11011);
    let milliseconds = truncated_scaled(e, fade_in_seconds, MILLISECONDS_PER_SECOND);
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8d60,
        crate::bs_audio::handle::fn_00ad8d60(
            e,
            crate::word_as(AMBIENT_LOOP),
            crate::word_as(milliseconds)
        )
    );
}

fn stream_ready(e: &mut Engine, this: u32) -> bool {
    let stream = e.mem.u32(this.wrapping_add(0x108));
    stream != 0
        && (engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0089_05f0,
            crate::ai::actor_p2_trap::byte_at_2c(e, crate::word_as(stream))
        ) != 0)
}

fn truncate_to_word(value: f64) -> u32 {
    let [a, b, c, d, ..] = engine_core::x87::fistp_chop64(value).to_le_bytes();
    u32::from_le_bytes([a, b, c, d])
}

fn truncated_scaled(e: &Engine, value: f32, scale_at: u32) -> u32 {
    let scale: f64 = e.global(scale_at);
    truncate_to_word((x87_step(f64::from(value)) * scale).value())
}

fn update_ambient_loop(e: &mut Engine, player: u32, game_hour: f32, fade_in_seconds: f32) {
    let current: u32 = e.global(CURRENT_SPACE);
    if current == 0 || player == 0 {
        fade_out_and_release(e, AMBIENT_LOOP, 1000);
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_88d0,
            crate::extra_data::access::sound_handle_new(e, crate::word_as(AMBIENT_LOOP))
        );
        return;
    }
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_a200,
        crate::forms::lifecycle::get_b_is_interior(e, crate::word_as(current))
    ) != 0)
    {
        let mut replace = e.global::<u8>(UPDATE_ACOUSTIC_SPACE) != 0;
        if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8ce0,
            crate::bs_audio::handle::is_valid(e, crate::word_as(AMBIENT_LOOP))
        ))
        .bool()
        {
            replace = true;
        }
        if replace {
            if e.global::<u8>(UPDATE_ACOUSTIC_SPACE) != 0 {
                e.set_global(NEXT_SPACE, 0u32);
                e.set_global(UPDATE_ACOUSTIC_SPACE, 0u8);
            }
            if is_playing(e, AMBIENT_LOOP) {
                fade_out_ambient(e, HALF_SECOND_SCALE);
            }
            e.set_global(AMBIENT_REPLACED_FLAG, 0u8);
            let sound = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x005f_36f0,
                crate::ai::movement::word_at_34(e, crate::word_as(current))
            );
            if sound != 0 {
                start_ambient(e, sound, fade_in_seconds);
            }
        }
        return;
    }
    let mut replace = e.global::<u8>(UPDATE_ACOUSTIC_SPACE) != 0;
    if !replace {
        replace = match e.global::<u32>(CURRENT_TIME_SLOT) {
            0 => setting_below(e, DAY_TIME, game_hour),
            1 => setting_below(e, DUSK_TIME, game_hour),
            2 => setting_below(e, NIGHT_TIME, game_hour),
            3 => setting_below(e, DAWN_TIME, game_hour) && setting_value(e, NIGHT_TIME) > game_hour,
            _ => false,
        };
    }
    if !replace {
        return;
    }
    if e.global::<u8>(UPDATE_ACOUSTIC_SPACE) != 0 {
        e.set_global(NEXT_SPACE, 0u32);
        e.set_global(UPDATE_ACOUSTIC_SPACE, 0u8);
    } else {
        fade_out_ambient(e, MILLISECONDS_PER_SECOND);
    }
    e.set_global(AMBIENT_REPLACED_FLAG, 0u8);
    let (sound, slot) = if !setting_below(e, DAWN_TIME, game_hour) {
        (
            engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(current))
            ),
            3u32,
        )
    } else if !setting_below(e, DAY_TIME, game_hour) {
        (
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x005f_36f0,
                crate::ai::movement::word_at_34(e, crate::word_as(current))
            ),
            0,
        )
    } else if !setting_below(e, DUSK_TIME, game_hour) {
        (
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x009e_32d0,
                crate::ai::fields::detailedactorpathhandler_read_u32_at_38(
                    e,
                    crate::word_as(current)
                )
            ),
            1,
        )
    } else if !setting_below(e, NIGHT_TIME, game_hour) {
        (
            engine_core::typed_call!(
                crate::sky::FAMILY,
                0x0063_9b40,
                crate::sky::precipitation::word_at_3c(e, crate::word_as(current))
            ),
            2,
        )
    } else {
        (
            engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(current))
            ),
            3,
        )
    };
    e.set_global(CURRENT_TIME_SLOT, slot);
    if sound != 0 {
        start_ambient(e, sound, fade_in_seconds);
    }
}

fn update_region_loops(e: &mut Engine, region_sound_list: u32, sky: u32, game_hour: f32) {
    let local = e.mem.alloc(0xC);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_bd10,
        crate::cell_refs::lifecycle::tesobjectrefr_initialize_field_4(
            e,
            crate::word_as(local),
            0u32
        )
    );
    let audio = audio_instance(e);
    let listener = engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(audio))
    );
    let mut node = region_sound_list;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let entry = Ptr::<TESRegionSound>::new(e.mem.u32(node));
        let sound = Ptr::<TESSound>::new(e.mem.u32(entry.addr()));
        if entry.is_null() || sound.is_null() {
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            continue;
        }
        let time_step: f64 = e.global(TIME_STEP);
        let window_start = (x87_step(f64::from(engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0082_d6e0,
            crate::main_unit::methods::falloutaudio_address_of_i_time_constraints(
                e,
                crate::word_as(sound)
            )
        ))) * time_step)
            .single();
        let window_end = (x87_step(f64::from(engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0082_d700,
            crate::main_unit::methods::falloutaudio_address_of_i_time_constraints_2(
                e,
                crate::word_as(sound)
            )
        ))) * time_step)
            .single();
        let sound_flags = sound_data(e, sound.addr(), SoundData::iFlags);
        let looping = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005e_39b0,
            crate::forms::run_005e::map_sound_flags(e, crate::word_as(sound_flags))
        ) != 0;
        let allowed = region_sound_allowed(e, entry, sky, game_hour, (window_start, window_end));
        let key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
        let found = e.with_stack(4, |e, out| {
            let found = (engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0085_3130,
                crate::dispatch::refs::map_lookup(
                    e,
                    crate::word_as(CURRENT_REGION_SOUNDS),
                    crate::word_as(key),
                    crate::word_as(out)
                )
            ) != 0);
            (found, e.mem.u32(out.addr()))
        });
        let (tracked, tracked_handle) = found;
        if looping && !tracked && allowed {
            let block = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 0xCu32)
            )
            .addr();
            let handle = if block == 0 {
                0
            } else {
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_a250,
                    crate::extra_data::access::sound_handle_init(e, crate::word_as(block))
                )
            };
            assign_file_handle(e, handle, sound.addr(), 0x11011);
            e.call(SOUND_HANDLE_SET_FLAG_BYTE, &args![handle, 1u32]);
            let key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0084_4700,
                crate::save::refs::set_at(
                    e,
                    crate::word_as(CURRENT_REGION_SOUNDS),
                    crate::word_as(key),
                    crate::word_as(handle)
                )
            );
            let seconds = setting_value(e, REGION_LOOP_FADE_IN_TIME);
            let milliseconds = truncated_scaled(e, seconds, MILLISECONDS_PER_SECOND);
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8d60,
                crate::bs_audio::handle::fn_00ad8d60(
                    e,
                    crate::word_as(handle),
                    crate::word_as(milliseconds)
                )
            );
        } else if looping && tracked {
            if is_playing(e, tracked_handle) && !allowed {
                let seconds = setting_value(e, REGION_LOOP_FADE_OUT_TIME);
                let milliseconds = truncated_scaled(e, seconds, MILLISECONDS_PER_SECOND);
                fade_out_and_release(e, tracked_handle, milliseconds);
                let key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0040_5430,
                    crate::ai::combat_threat_map::remove_at(
                        e,
                        crate::word_as(CURRENT_REGION_SOUNDS),
                        crate::word_as(key)
                    )
                );
                if tracked_handle != 0 {
                    engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x007b_3fa0,
                        crate::interface::methods::racesexmenu_destruct_2(
                            e,
                            crate::word_as(tracked_handle),
                            1u32
                        )
                    );
                }
            } else if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8ce0,
                crate::bs_audio::handle::is_valid(e, crate::word_as(tracked_handle))
            ))
            .bool()
                && !is_playing(e, tracked_handle)
                && allowed
            {
                let seconds = setting_value(e, REGION_LOOP_FADE_IN_TIME);
                let milliseconds = truncated_scaled(e, seconds, MILLISECONDS_PER_SECOND);
                engine_core::typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8d60,
                    crate::bs_audio::handle::fn_00ad8d60(
                        e,
                        crate::word_as(tracked_handle),
                        crate::word_as(milliseconds)
                    )
                );
            }
        } else if !looping && allowed {
            let chance_word = e.get(entry, TESRegionSound::uiChance);
            let divisor: f64 = e.global(CHANCE_DIVISOR);
            let chance = (x87_step(chance_word as f64) / divisor).single();
            if engine_core::typed_call!(
                crate::scene::FAMILY,
                0x004d_ff00,
                crate::scene::unplaced_a_004::random_chance(e, crate::word_as(chance))
            ) {
                let flags = sound_data(e, sound.addr(), SoundData::iFlags);
                let file_flags = if flags & 0x40 != 0 {
                    0x11101u32
                } else {
                    0x11102
                };
                assign_file_handle(e, local, sound.addr(), file_flags);
                let player_now: u32 = e.global(PLAYER);
                let position = e.vcall(player_now, PLAYER_POSITION_SLOT, &[]).u32();
                let mut x = e.mem.f32(position);
                let mut y = e.mem.f32(position + 4);
                let mut z = e.mem.f32(position + 8);
                if listener != 0 {
                    let position = e.vcall(listener, LISTENER_POSITION_SLOT, &[]).u32();
                    x = e.mem.f32(position);
                    y = e.mem.f32(position + 4);
                    z = e.mem.f32(position + 8);
                }
                let mut offset_x = (engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_7f50,
                    crate::forms::leveled_list::random_number(e)
                ) % 0x28a
                    + 100) as f32;
                let mut offset_y = (engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_7f50,
                    crate::forms::leveled_list::random_number(e)
                ) % 0x28a
                    + 100) as f32;
                let half: f32 = e.global(HALF);
                let minus_one: f64 = e.global(MINUS_ONE);
                if engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x004d_ff00,
                    crate::scene::unplaced_a_004::random_chance(e, crate::word_as(half))
                ) {
                    offset_x = (x87_step(offset_x as f64) * minus_one).single();
                }
                if engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x004d_ff00,
                    crate::scene::unplaced_a_004::random_chance(e, crate::word_as(half))
                ) {
                    offset_y = (x87_step(offset_y as f64) * minus_one).single();
                }
                x = to_float(x as f64 + offset_x as f64);
                y = to_float(y as f64 + offset_y as f64);
                let height: f64 = e.global(HEIGHT_OFFSET);
                z = (x87_step(z as f64) + height).single();
                engine_core::typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_9030,
                    crate::bs_audio::handle::set_priority(
                        e,
                        crate::word_as(local),
                        crate::word_as(0xffu32)
                    )
                );
                e.call(SOUND_HANDLE_SET_POSITION, &args![local, x, y, z]);
                engine_core::typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8830,
                    crate::bs_audio::handle::play(e, crate::word_as(local), crate::word_as(0u32))
                );
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }

    e.with_stack(0xC, |e, scratch| {
        let position = scratch.addr();
        let key = scratch.addr() + 4;
        let handle = scratch.addr() + 8;
        let mut found = false;
        let first = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, crate::word_as(CURRENT_REGION_SOUNDS))
        );
        e.mem.set_u32(position, first);
        let mut cursor = region_sound_list;
        while e.mem.u32(position) != 0 {
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006b_7f20,
                crate::pathing::navmesh_info_map::map_step(
                    e,
                    crate::word_as(CURRENT_REGION_SOUNDS),
                    crate::word_as(position),
                    crate::word_as(key),
                    crate::word_as(handle)
                )
            );
            let tracked_key = e.mem.u32(key);
            while cursor != 0
                && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, cursor))
            {
                let entry = e.mem.u32(cursor);
                let sound = e.mem.u32(entry);
                if tracked_key == typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound))
                {
                    found = true;
                    break;
                }
                cursor = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, cursor));
            }
            if !found {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0040_5430,
                    crate::ai::combat_threat_map::remove_at(
                        e,
                        crate::word_as(CURRENT_REGION_SOUNDS),
                        crate::word_as(tracked_key)
                    )
                );
                let first = engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x004b_9ba0,
                    crate::scene::maths::map_first(e, crate::word_as(CURRENT_REGION_SOUNDS))
                );
                e.mem.set_u32(position, first);
                let seconds = setting_value(e, REGION_LOOP_FADE_OUT_TIME);
                let milliseconds = truncated_scaled(e, seconds, MILLISECONDS_PER_SECOND);
                let sound_handle = e.mem.u32(handle);
                fade_out_and_release(e, sound_handle, milliseconds);
                let sound_handle = e.mem.u32(handle);
                if sound_handle != 0 {
                    engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x007b_3fa0,
                        crate::interface::methods::racesexmenu_destruct_2(
                            e,
                            crate::word_as(sound_handle),
                            1u32
                        )
                    );
                }
                e.mem.set_u32(handle, 0);
            }
        }
    });
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(local))
    );
    e.mem.free(local);
}

fn value_or_new(
    e: &mut Engine,
    map: u32,
    key: u32,
    size: u32,
    make: fn(&mut Engine, u32) -> u32,
) -> u32 {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        if !(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0085_3130,
            crate::dispatch::refs::map_lookup(
                e,
                crate::word_as(map),
                crate::word_as(key),
                crate::word_as(slot)
            )
        ) != 0)
        {
            let block = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(size))
            )
            .addr();
            let value = if block != 0 { make(e, block) } else { 0 };
            e.mem.set_u32(slot.addr(), value);
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0084_4700,
                crate::save::refs::set_at(
                    e,
                    crate::word_as(map),
                    crate::word_as(key),
                    crate::word_as(value)
                )
            );
        }
        e.mem.u32(slot.addr())
    })
}

// Typed from 0082d280
pub fn fallout_audio_resolve_sound_name(
    e: &mut Engine,
    name: u32,
    buffer: u32,
    flags: Ptr,
    out_sound: Ptr,
) -> bool {
    if name == 0 {
        return false;
    }
    let handler: u32 = e.global(AUDIO_DATA_HANDLER);
    let sound = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_16c0,
        crate::forms::methods::tes_data_handler_get_sound_ov2(
            e,
            crate::word_as(handler),
            crate::word_as(name)
        )
    )
    .addr();
    if sound != 0
        && engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0051_1840,
            crate::dispatch::forward::forward_to_member_get_location_name(e, crate::word_as(sound))
        ) != 0
        && buffer != 0
    {
        let file = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0051_1840,
            crate::dispatch::forward::forward_to_member_get_location_name(e, crate::word_as(sound))
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(buffer),
                0x104u32,
                crate::word_as(file)
            )
        );
        let word = e.mem.u32(flags.addr());
        if sound_data(e, sound, SoundData::iFlags) & 0x40 != 0 {
            e.mem.set_u32(flags.addr(), word | 1);
            let word = e.mem.u32(flags.addr());
            e.mem.set_u32(flags.addr(), word & !2);
        } else if word & 1 == 0 && word & 2 == 0 {
            e.mem.set_u32(flags.addr(), word | 2);
            let word = e.mem.u32(flags.addr());
            e.mem.set_u32(flags.addr(), word & !1);
        }
        if sound_data(e, sound, SoundData::iFlags) & 1 != 0 {
            let word = e.mem.u32(flags.addr());
            e.mem.set_u32(flags.addr(), word | 0x40);
        }
        if sound_data(e, sound, SoundData::iFlags) & 0x800 != 0 {
            let word = e.mem.u32(flags.addr());
            e.mem.set_u32(flags.addr(), word | 0x0800_0000);
        }
        let sound_flags = sound_data(e, sound, SoundData::iFlags);
        let bits = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005e_39b0,
            crate::forms::run_005e::map_sound_flags(e, crate::word_as(sound_flags))
        );
        let word = e.mem.u32(flags.addr());
        e.mem.set_u32(flags.addr(), bits | word);
        e.mem.set_u32(out_sound.addr(), sound);
        return true;
    }
    if handler != 0
        && !(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_16b0,
            crate::cell_refs::fields::tes_data_handler_read_u8_at_61a(e, crate::word_as(handler))
        ) != 0)
        && engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0051_f550,
            crate::ai::fields::middle_high_process_get_head_node(e, crate::word_as(handler))
        )
        .addr()
            != 0
    {
        e.call(LOG_MESSAGE, &args![SOUND_NOT_FOUND_MESSAGE, name]);
    }
    false
}

// Typed from 0082d400
pub fn fallout_audio_apply_settings_from_master_file(
    e: &mut Engine,
    handle: Ptr,
    sound: Ptr<TESSound>,
    extra_flags: Ptr,
) -> u32 {
    if sound.is_null() {
        return 0;
    }
    jip_sound_request(e, handle, sound);
    let mut result = 0u32;
    let attenuation = engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0082_d680,
        crate::main_unit::records::get_tes_sound_i_attenuation(e, crate::word_as(sound))
    );
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_89b0,
        crate::bs_audio::handle::set_static_attenuation(
            e,
            crate::word_as(handle),
            crate::word_as(attenuation)
        )
    );
    let mut minimum = engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0082_d660,
        crate::main_unit::records::get_tes_sound_i_min(e, crate::word_as(sound))
    ) as u32;
    let mut maximum = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0055_3b90,
        crate::game_update::cells::sound_range(e, crate::word_as(sound))
    ) as u32;
    if minimum == 0 {
        minimum = 0xe;
    }
    if maximum == 0 {
        maximum = 0x3c;
    }
    if engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0082_d6e0,
        crate::main_unit::methods::falloutaudio_address_of_i_time_constraints(
            e,
            crate::word_as(sound)
        )
    ) != 0
        || engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0082_d700,
            crate::main_unit::methods::falloutaudio_address_of_i_time_constraints_2(
                e,
                crate::word_as(sound)
            )
        ) != 0
    {
        let low = engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0082_d700,
            crate::main_unit::methods::falloutaudio_address_of_i_time_constraints_2(
                e,
                crate::word_as(sound)
            )
        );
        let high = engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0082_d6e0,
            crate::main_unit::methods::falloutaudio_address_of_i_time_constraints(
                e,
                crate::word_as(sound)
            )
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8e20,
            crate::bs_audio::handle::fn_00ad8e20(
                e,
                crate::word_as(handle),
                crate::word_as(high),
                crate::word_as(low)
            )
        );
    }
    let five: f64 = e.global(FIVE);
    let hundred: f64 = e.global(ONE_HUNDRED);
    let near = to_float(minimum as f64 * five);
    let far = to_float(maximum as f64 * hundred);

    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8be0,
        crate::bs_audio::handle::set_min_max(
            e,
            crate::word_as(handle),
            crate::word_as(near),
            crate::word_as(far)
        )
    );
    let curve_4 = engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0082_d6a0,
        crate::main_unit::components::falloutaudio_get_step(e, crate::word_as(sound), 4u32)
    );
    let curve_3 = engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0082_d6a0,
        crate::main_unit::components::falloutaudio_get_step(e, crate::word_as(sound), 3u32)
    );
    let curve_2 = engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0082_d6a0,
        crate::main_unit::components::falloutaudio_get_step(e, crate::word_as(sound), 2u32)
    );
    let curve_1 = engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0082_d6a0,
        crate::main_unit::components::falloutaudio_get_step(e, crate::word_as(sound), 1u32)
    );
    let curve_0 = engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0082_d6a0,
        crate::main_unit::components::falloutaudio_get_step(e, crate::word_as(sound), 0u32)
    );
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8c20,
        crate::bs_audio::handle::fn_00ad8c20(
            e,
            crate::word_as(handle),
            crate::word_as(curve_0),
            crate::word_as(curve_1),
            crate::word_as(curve_2),
            crate::word_as(curve_3),
            crate::word_as(curve_4)
        )
    );
    let reverb = engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0082_d6c0,
        crate::main_unit::records::get_tes_sound_i_reverb_attenuation(e, crate::word_as(sound))
    );
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8c70,
        crate::bs_audio::handle::fn_00ad8c70(e, crate::word_as(handle), crate::word_as(reverb))
    );
    let priority = engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0082_d720,
        crate::main_unit::methods::falloutaudio_address_of_i_priority(e, crate::word_as(sound))
    );
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_9030,
        crate::bs_audio::handle::set_priority(e, crate::word_as(handle), crate::word_as(priority))
    );
    if sound_data(e, sound.addr(), SoundData::iFlags) & 1 != 0 {
        result |= 0x40;
        let pitch = sound_data(e, sound.addr(), SoundData::iPitch);
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8ad0,
            crate::bs_audio::handle::fn_00ad8ad0(e, crate::word_as(handle), crate::word_as(pitch))
        );
    }
    if sound_data(e, sound.addr(), SoundData::iFlags) & 0x800 != 0 {
        result |= 0x0800_0000;
    }
    if !extra_flags.is_null() {
        if sound_data(e, sound.addr(), SoundData::iFlags) & 0x1000 != 0 {
            let word = e.mem.u32(extra_flags.addr());
            e.mem.set_u32(extra_flags.addr(), word | 1);
        }
        if sound_data(e, sound.addr(), SoundData::iFlags) & 0x2000 != 0 {
            let word = e.mem.u32(extra_flags.addr());
            e.mem.set_u32(extra_flags.addr(), word | 2);
        }
    }
    let sound_flags = sound_data(e, sound.addr(), SoundData::iFlags);
    result
        | engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005e_39b0,
            crate::forms::run_005e::map_sound_flags(e, crate::word_as(sound_flags))
        )
}

// Typed from 0082d740
pub fn sound_loop_points(e: &mut Engine, sound: u32, loop_begin: Ptr, loop_end: Ptr) -> bool {
    if sound == 0 {
        return false;
    }
    if sound_data(e, sound, SoundData::iLoopBegin) == 0
        && sound_data(e, sound, SoundData::iLoopEnd) == 0
    {
        return false;
    }
    let begin = sound_data(e, sound, SoundData::iLoopBegin);
    e.mem.set_u32(loop_begin.addr(), begin);
    let end = sound_data(e, sound, SoundData::iLoopEnd);
    e.mem.set_u32(loop_end.addr(), end);
    true
}

// Typed from 0082d7c0
pub fn fallout_audio_update_region_sounds(e: &mut Engine) {
    let player: u32 = e.global(PLAYER);
    let region_sound_list = e
        .inline_helper()
        .call(0x0082_eaa0, &engine_core::args![Ptr::<()>::new(player)])
        .u32();
    let audio = audio_instance(e);
    let underwater = engine_core::typed_call!(
        crate::audio::FAMILY,
        0x00ad_7c50,
        crate::audio::bsaudio::fn_00ad7c50(e, crate::word_as(audio))
    );
    let candidate = if player == 0 {
        0
    } else {
        parent_cell_space(e, player)
    };
    let current: u32 = e.global(CURRENT_SPACE);
    if current != 0
        && !(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0058_a200,
            crate::forms::lifecycle::get_b_is_interior(e, crate::word_as(current))
        ) != 0)
        && candidate != 0
        && (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0058_a200,
            crate::forms::lifecycle::get_b_is_interior(e, crate::word_as(candidate))
        ) != 0)
    {
        typed_call!(
            crate::main_unit::FAMILY,
            0x0082_eae0,
            crate::main_unit::resource_management::set_audio_space(e, candidate)
        );
        e.set_global(UPDATE_ACOUSTIC_SPACE, 0u8);
        e.set_global(NEXT_SPACE, 0u32);
    }
    if e.global::<u8>(UPDATE_ACOUSTIC_SPACE) != 0 {
        let next: u32 = e.global(NEXT_SPACE);
        if jip_pending_space(e, next) {
        } else if next == e.global::<u32>(CURRENT_SPACE) {
            e.set_global(NEXT_SPACE, 0u32);
            e.set_global(UPDATE_ACOUSTIC_SPACE, 0u8);
        } else {
            typed_call!(
                crate::main_unit::FAMILY,
                0x0082_eae0,
                crate::main_unit::resource_management::set_audio_space(e, next)
            );
        }
    }
    if e.global::<u32>(NO_ACTIVATION_SOUND) == 0 {
        let handler: u32 = e.global(AUDIO_DATA_HANDLER);
        let sound = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_16c0,
            crate::forms::methods::tes_data_handler_get_sound_ov2(
                e,
                crate::word_as(handler),
                crate::word_as(UI_ACTIVATE_NOTHING)
            )
        )
        .addr();
        e.set_global(NO_ACTIVATION_SOUND, sound);
        if sound != 0 {
            let file = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0051_1840,
                crate::dispatch::forward::forward_to_member_get_location_name(
                    e,
                    crate::word_as(sound)
                )
            );
            let audio = audio_instance(e);
            engine_core::typed_call!(
                crate::audio::FAMILY,
                0x00ad_8100,
                crate::audio::bsaudio::bs_audio_precache_ov3(
                    e,
                    crate::word_as(audio),
                    crate::word_as(file),
                    0x121u32,
                    crate::word_as(sound)
                )
            );
        }
    }
    let mut changed_space = false;
    if e.global::<u32>(CURRENT_SPACE) == 0 && player != 0 {
        let cell = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        );
        if cell != 0 {
            let cell = engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
            );
            let space = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_7590,
                crate::cell_refs::methods::tes_object_cell_get_acoustic_space(
                    e,
                    crate::word_as(cell)
                )
            );
            if space != e.global::<u32>(CURRENT_SPACE) {
                let cell = engine_core::typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
                );
                let space = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_7590,
                    crate::cell_refs::methods::tes_object_cell_get_acoustic_space(
                        e,
                        crate::word_as(cell)
                    )
                );
                typed_call!(
                    crate::main_unit::FAMILY,
                    0x0082_eae0,
                    crate::main_unit::resource_management::set_audio_space(e, space)
                );
                changed_space = true;
            }
        }
    }
    if !changed_space
        && (player == 0
            || (engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
            ) == 0
                && e.inline_helper()
                    .call(0x0082_eac0, &engine_core::args![Ptr::<()>::new(player)])
                    .u8()
                    == 0))
    {
        typed_call!(
            crate::main_unit::FAMILY,
            0x0082_eb70,
            crate::main_unit::resource_management::fallout_audio_clear_acoustic_space(e, 0)
        );
    }
    let mut region_sound_list = region_sound_list;
    let current: u32 = e.global(CURRENT_SPACE);
    if current != 0
        && engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0067_33e0,
            crate::multibound::getters::word_at_48(e, crate::word_as(current))
        ) != 0
    {
        let owner = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0067_33e0,
            crate::multibound::getters::word_at_48(e, crate::word_as(current))
        );
        let data_list = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(owner))
        );
        let entry = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_35b0,
            crate::forms::region::find_data(e, crate::word_as(data_list), 7u32)
        );
        if entry != 0 {
            region_sound_list = engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0048_d150,
                crate::animation::transform::rotate_of(e, crate::word_as(entry))
            )
            .addr();
        }
    }
    let current: u32 = e.global(CURRENT_SPACE);
    if current != 0 {
        let environment = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_a810,
            crate::magic::fields::bstempeffectparticle_read_u32_at_4c(e, crate::word_as(current))
        );
        let audio = audio_instance(e);
        engine_core::typed_call!(
            crate::audio::FAMILY,
            0x00ad_79b0,
            crate::audio::bsaudio::bs_audio_set_environment(
                e,
                crate::word_as(audio),
                crate::word_as(environment)
            )
        );
    } else {
        let audio = audio_instance(e);
        engine_core::typed_call!(
            crate::audio::FAMILY,
            0x00ad_79b0,
            crate::audio::bsaudio::bs_audio_set_environment(e, crate::word_as(audio), 0u32)
        );
    }

    if underwater != 0
        && engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        ) != 0
        && !is_playing(e, UNDERWATER_LOOP)
    {
        e.with_stack(0xC, |e, temporary| {
            let audio = audio_instance(e);
            let handle = engine_core::typed_call!(
                crate::audio::FAMILY,
                0x00ad_7550,
                crate::audio::bsaudio::bs_audio_get_sound_handle_by_name(
                    e,
                    crate::word_as(audio),
                    crate::word_as(temporary),
                    crate::word_as(UNDERWATER_LOOP_NAME),
                    0x2101u32
                )
            )
            .addr();
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8900,
                crate::extra_data::access::sound_handle_copy(
                    e,
                    crate::word_as(UNDERWATER_LOOP),
                    crate::word_as(handle)
                )
            );
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
            );
        });
        e.call(SOUND_HANDLE_SET_FLAG_BYTE, &args![UNDERWATER_LOOP, 1u32]);
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(UNDERWATER_LOOP), crate::word_as(0u32))
        );
    } else if (underwater == 0
        || engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        ) == 0)
        && is_playing(e, UNDERWATER_LOOP)
    {
        fade_out_and_release(e, UNDERWATER_LOOP, 300);
    }
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x0083_9ab0,
        crate::audio::impactmixer::impact_mixer_init_footsteps(e)
    );
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x0083_9d30,
        crate::audio::impactmixer::fn_00839d30(e)
    );
    if e.global::<u8>(REGION_UPDATE_DISABLED) != 0 {
        return;
    }
    let tes: u32 = e.global(TES);
    let sky = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, tes));
    let game_hour = if sky != 0 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_6a20,
            crate::ai::playercharacter_p3::fn_00966a20(e, crate::word_as(sky))
        )
    } else {
        0.0
    };
    let audio = audio_instance(e);
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x00ad_77f0,
        crate::audio::bsaudio::fn_00ad77f0(
            e,
            crate::word_as(audio),
            crate::word_as(game_hour),
            0u32
        )
    );
    let now = crate::audio::media::audio_clock(e);
    let last: u32 = e.global(LAST_REGION_UPDATE);
    let elapsed = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_fa60,
        crate::interface::barter_menu::fn_0072fa60(e, crate::word_as(now.wrapping_sub(last)))
    );
    if elapsed <= 1000 {
        if typed_call!(
            leaf::FAMILY,
            0x0082_56d0,
            leaf::both_words_zero(e, region_sound_list)
        ) && !engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0069_b080,
            crate::pathing::vertex_map::map_is_empty(e, crate::word_as(CURRENT_REGION_SOUNDS))
        ) {
            drain_region_sound_map(e);
        }
        return;
    }
    if player != 0 {
        e.inline_helper()
            .call(0x0082_ea80, &engine_core::args![Ptr::<()>::new(player)]);
    }
    if !(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2450,
        crate::interface::interface_cpp::interface_is_top_menu_id(e, crate::word_as(0x3f5u32))
    ) != 0)
    {
        let tes: u32 = e.global(TES);
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_5690,
            crate::game_update::cells::update_ref_sounds_pass(e, crate::word_as(tes))
        );
    }
    let mut fade_in_seconds = setting_value(e, FAS_FADE_START_TIME);
    if is_playing(e, AMBIENT_LOOP) {
        fade_in_seconds = setting_value(e, FAS_FADE_IN_TIME);
    }
    update_ambient_loop(e, player, game_hour, fade_in_seconds);
    if !typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, region_sound_list)
    ) && !(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2450,
        crate::interface::interface_cpp::interface_is_top_menu_id(e, crate::word_as(0x3f5u32))
    ) != 0)
    {
        update_region_loops(e, region_sound_list, sky, game_hour);
    }
    let now = crate::audio::media::audio_clock(e);
    e.set_global(LAST_REGION_UPDATE, now);
}

// Typed from 0082eae0
pub fn set_audio_space(e: &mut Engine, space: u32) {
    if e.global::<u32>(CURRENT_SPACE) == space {
        return;
    }
    let seconds = setting_value(e, FAS_FADE_OUT_TIME);
    let milliseconds = truncated_scaled(e, seconds, MILLISECONDS_PER_SECOND);
    fade_out_and_release(e, AMBIENT_LOOP, milliseconds);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_88d0,
        crate::extra_data::access::sound_handle_new(e, crate::word_as(AMBIENT_LOOP))
    );
    if space != 0 {
        let environment = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_a810,
            crate::magic::fields::bstempeffectparticle_read_u32_at_4c(e, crate::word_as(space))
        );
        let audio = audio_instance(e);
        engine_core::typed_call!(
            crate::audio::FAMILY,
            0x00ad_79b0,
            crate::audio::bsaudio::bs_audio_set_environment(
                e,
                crate::word_as(audio),
                crate::word_as(environment)
            )
        );
    }
    e.set_global(CURRENT_SPACE, space);
    e.set_global(UPDATE_ACOUSTIC_SPACE, 1u8);
}

// Typed from 0082eb70
pub fn fallout_audio_clear_acoustic_space(e: &mut Engine, space: u32) {
    if e.global::<u8>(LOCK_ACOUSTIC_SPACE) != 0 {
        return;
    }
    let current: u32 = e.global(CURRENT_SPACE);
    if (space == 0 || space == current) && current != 0 {
        let seconds = setting_value(e, FAS_FADE_OUT_TIME);
        let milliseconds = truncated_scaled(e, seconds, MILLISECONDS_PER_SECOND);
        fade_out_and_release(e, AMBIENT_LOOP, milliseconds);
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_88d0,
            crate::extra_data::access::sound_handle_new(e, crate::word_as(AMBIENT_LOOP))
        );
        e.set_global(CURRENT_SPACE, 0u32);
        e.set_global(UPDATE_ACOUSTIC_SPACE, 1u8);
        let audio = audio_instance(e);
        engine_core::typed_call!(
            crate::audio::FAMILY,
            0x00ad_79b0,
            crate::audio::bsaudio::bs_audio_set_environment(e, crate::word_as(audio), 0u32)
        );
    }
}

// Typed from 0082eca0
pub fn in_hearing_range(e: &mut Engine, object: u32, x: f32, y: f32, z: f32, scale: f32) -> bool {
    let audio = audio_instance(e);
    let listener = engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(audio))
    );
    if object == 0 || listener == 0 {
        return false;
    }
    let position = e.vcall(listener, LISTENER_POSITION_SLOT, &[]).u32();
    let listener_x = e.mem.f32(position);
    let listener_y = e.mem.f32(position + 4);
    let listener_z = e.mem.f32(position + 8);
    let byte = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0055_3b90,
        crate::game_update::cells::sound_range(e, crate::word_as(object))
    );
    let hundred: f64 = e.global(ONE_HUNDRED);
    let reach = to_float((byte as f64 * hundred) * scale as f64);
    let differences = [x - listener_x, y - listener_y, z - listener_z];
    for difference in differences {
        let distance = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0040_8840,
            crate::pathing::point::abs(e, crate::word_as(difference))
        );
        if reach < distance {
            return false;
        }
    }
    true
}

// Typed from 0082ed80
pub fn fallout_audio_mysterious_stranger_appears(e: &mut Engine) {
    e.with_stack(0xC, |e, handle| {
        let audio = audio_instance(e);
        engine_core::typed_call!(
            crate::audio::FAMILY,
            0x00ad_7550,
            crate::audio::bsaudio::bs_audio_get_sound_handle_by_name(
                e,
                crate::word_as(audio),
                crate::word_as(handle),
                crate::word_as(MYSTERIOUS_STRANGER_A01),
                0x0021_0101u32
            )
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
        );
        let audio = audio_instance(e);
        engine_core::typed_call!(
            crate::audio::FAMILY,
            0x00ad_7fa0,
            crate::audio::bsaudio::bs_audio_precache(
                e,
                crate::word_as(audio),
                crate::word_as(MYSTERIOUS_STRANGER_A02),
                0x2020_0101u32
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });
}

// Typed from 0082ee10
pub fn play_stranger_cue(e: &mut Engine) {
    e.with_stack(0xC, |e, handle| {
        let audio = audio_instance(e);
        engine_core::typed_call!(
            crate::audio::FAMILY,
            0x00ad_7550,
            crate::audio::bsaudio::bs_audio_get_sound_handle_by_name(
                e,
                crate::word_as(audio),
                crate::word_as(handle),
                crate::word_as(MYSTERIOUS_STRANGER_A02),
                0x0020_0101u32
            )
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });
}

// Typed from 0082f3c0
pub fn read_stream_bytes(
    e: &mut Engine,
    this: Ptr,
    buffer: u32,
    size: u32,
    _unused_3: u32,
    result: Ptr,
) -> u32 {
    let base = this.addr();
    e.with_stack(4, |e, guard| {
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0082_f520,
            crate::main_unit::operations::construct(
                e,
                crate::word_as(guard),
                crate::word_as(base.wrapping_add(0x10c))
            )
        );
        if !stream_ready(e, base) {
            engine_core::typed_call!(
                crate::main_unit::FAMILY,
                0x0082_f550,
                crate::main_unit::operations::destruct(e, crate::word_as(guard))
            );
            return 1;
        }
        let position = e.mem.u32(base.wrapping_add(0x130));
        let (end_low, carry) = size.overflowing_add(position);
        let end_high = e
            .mem
            .u32(base.wrapping_add(0x134))
            .wrapping_add(u32::from(carry)) as i32;
        let length_high = e.mem.i32(base.wrapping_add(0x12c));
        let fits = end_high < length_high
            || (end_high == length_high && end_low <= e.mem.u32(base.wrapping_add(0x128)));
        let step = if fits {
            size
        } else {
            e.mem
                .u32(base.wrapping_add(0x128))
                .wrapping_sub(e.mem.u32(base.wrapping_add(0x130)))
        };
        let stream = e.mem.u32(base.wrapping_add(0x108));
        let read = e
            .call(STREAM_READ_BYTES, &args![stream, buffer, size])
            .u32();
        e.mem.set_u32(result.addr(), read);
        let position = e.mem.u32(base.wrapping_add(0x130));
        let (low, carry) = step.overflowing_add(position);
        let high = e
            .mem
            .u32(base.wrapping_add(0x134))
            .wrapping_add(u32::from(carry));
        e.mem.set_u32(base.wrapping_add(0x130), low);
        e.mem.set_u32(base.wrapping_add(0x134), high);
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0082_f550,
            crate::main_unit::operations::destruct(e, crate::word_as(guard))
        );
        0
    })
}

// Typed from 0082f570
pub fn stream_length(e: &mut Engine, this: Ptr, result: Ptr) -> u64 {
    let base = this.addr();
    if !stream_ready(e, base) {
        e.mem.set_u32(result.addr(), 0);
        e.mem.set_u32(result.addr().wrapping_add(4), 0);
        return 0;
    }
    let stream = e.mem.u32(base.wrapping_add(0x108));
    let length = e.vcall(stream, 0x1c, &args![]).u32();
    e.mem.set_u32(base.wrapping_add(0x128), length);
    e.mem.set_u32(base.wrapping_add(0x12c), 0);
    let low = e.mem.u32(base.wrapping_add(0x128));
    e.mem.set_u32(result.addr(), low);
    let high = e.mem.u32(base.wrapping_add(0x12c));
    e.mem.set_u32(result.addr().wrapping_add(4), high);
    let low = e.mem.u32(base.wrapping_add(0x128));
    let high = e.mem.u32(base.wrapping_add(0x12c));
    u64::from(low) | (u64::from(high) << 32)
}

// Typed from 00831eb0
pub fn invoke_stream_operation(e: &mut Engine, interface: Ptr, first: u32, second: u32) -> u32 {
    let object = inner(e, interface);
    e.vcall(object, 0x0, &args![first, second]).u32()
}

// Typed from 00831ee0
pub fn forward_stream_slot_four(e: &mut Engine, interface: Ptr) -> u32 {
    let object = inner(e, interface);
    e.vcall(object, 0x4, &[]).u32()
}

// Typed from 00831f10
pub fn forward_stream_slot_eight(e: &mut Engine, interface: Ptr) -> u32 {
    let object = inner(e, interface);
    e.vcall(object, 0x8, &[]).u32()
}

// Typed from 008374e0
pub fn store_table_entry(e: &mut Engine, index: u32, value: u32) {
    let slot = RESOURCE_TABLE.wrapping_add(index.wrapping_mul(4));
    e.mem.set_u32(slot, value);
}

// Typed from 00837520
#[allow(clippy::too_many_arguments)]
pub fn enter_and_leave_table_scope(
    e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
    _unused_7: u32,
    _unused_8: u32,
) {
    e.with_stack(4, |e, guard| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), 0xbu32, 1u8, crate::word_as(SCOPE_SOURCE_FILE), 0x10fu32); words guard, 0xbu32, 1u32, SCOPE_SOURCE_FILE, 0x10fu32);
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
    });
}

// Typed from 00841460
pub fn interior_cell_map(e: &mut Engine, this: Ptr, cell: u32, form: u32, form_id: u32, data: u32) {
    let key = if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0042_5fd0,
        crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
    ) {
        typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, cell))
    } else {
        let y = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0054_4c60,
            crate::game_update::frame::cell_grid_y(e, crate::word_as(cell))
        ))
        .u32();
        let x = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0054_4c30,
            crate::game_update::frame::cell_grid_x(e, crate::word_as(cell))
        ))
        .u32();
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_7410, crate::cell_refs::methods::tesworldspace_get_shift(e, crate::word_as(x), crate::word_as(y)); words x, y)
    };
    let map = value_or_new(e, this.addr(), key, FORMS_MAP_SIZE, make_forms_map);
    if cell == form {
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0084_1320,
            crate::main_unit::methods::bgs_reconstruct_forms_map_set_offset(
                e,
                crate::word_as(Ptr::<()>::new(map)),
                1u32
            )
        );
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0084_1320,
            crate::main_unit::methods::bgs_reconstruct_forms_map_set_offset(
                e,
                crate::word_as(Ptr::<()>::new(map)),
                crate::word_as(data)
            )
        );
    } else {
        {
            let parameters = args![Ptr::<()>::new(map), form, form_id, data];
            e.inline_helper().call(0x0084_1250, &parameters);
        };
    }
}

// Typed from 00841580
#[allow(clippy::too_many_arguments)]
pub fn exterior_cell_map(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    x: u32,
    y: u32,
    form: u32,
    form_id: u32,
    data: u32,
) {
    let key = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_7410, crate::cell_refs::methods::tesworldspace_get_shift(e, crate::word_as(x & 0xffff), crate::word_as(y & 0xffff)); words x & 0xffff, y & 0xffff);
    let map = value_or_new(e, this.addr(), key, FORMS_MAP_SIZE, make_forms_map);
    {
        let parameters = args![Ptr::<()>::new(map), form, form_id, data];
        e.inline_helper().call(0x0084_1250, &parameters);
    };
}

// Typed from 00841660
pub fn any_form_flags(e: &mut Engine, this: Ptr, mask: u32) -> bool {
    any_value(e, this, |e, map| {
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_2420,
            crate::game_update::tes_cells::loaded_has_flags(
                e,
                crate::word_as(map),
                crate::word_as(mask)
            )
        )
    })
}

// Typed from 008417e0
pub fn interior_subblock_map(
    e: &mut Engine,
    this: Ptr,
    cell: u32,
    form: u32,
    form_id: u32,
    data: u32,
) {
    let key = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_4210, crate::cell_refs::cell_state::cell_sub_block_key(e, crate::word_as(cell)); registers cell).u32();
    let map = value_or_new(e, this.addr(), key, CELLS_MAP_SIZE, make_cells_map);
    typed_call!(
        crate::main_unit::FAMILY,
        0x0084_1460,
        crate::main_unit::resource_management::interior_cell_map(
            e,
            Ptr::new(map),
            cell,
            form,
            form_id,
            data
        )
    );
}

// Typed from 008418b0
#[allow(clippy::too_many_arguments)]
pub fn exterior_subblock_map(
    e: &mut Engine,
    this: Ptr,
    world: u32,
    x: u32,
    y: u32,
    form: u32,
    form_id: u32,
    data: u32,
) {
    let key = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_42c0, crate::cell_refs::cell_state::tes_object_cell_calc_ext_group_sub_block_key(e, crate::word_as(x), crate::word_as(y)); registers x, y).u32();
    let map = value_or_new(e, this.addr(), key, CELLS_MAP_SIZE, make_cells_map);
    typed_call!(
        crate::main_unit::FAMILY,
        0x0084_1580,
        crate::main_unit::resource_management::exterior_cell_map(
            e,
            Ptr::new(map),
            world,
            x,
            y,
            form,
            form_id,
            data
        )
    );
}

// Typed from 00841990
pub fn any_cell_flags(e: &mut Engine, this: Ptr, mask: u32) -> bool {
    any_value(e, this, |e, map| {
        typed_call!(
            crate::main_unit::FAMILY,
            0x0084_1660,
            crate::main_unit::resource_management::any_form_flags(e, Ptr::new(map), mask)
        )
    })
}

// Typed from 00841b20
pub fn bgs_reconstruct_cell_blocks_map_add_cell_form(
    e: &mut Engine,
    this: Ptr,
    cell: u32,
    form: u32,
    form_id: u32,
    data: u32,
) {
    let t = this.addr();
    if e.mem.u8(t + 0x14) != 0
        && form != 0
        && e.vcall(form, 0xf0, &args![]).bool()
        && engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_5450,
            crate::cell_refs::refr_animation::persistent_flag(e, crate::word_as(form))
        )
    {
        let map = member_or_new(e, t, 0x10, FORMS_MAP_SIZE, make_forms_map);
        {
            let parameters = args![Ptr::<()>::new(map), form, form_id, data];
            e.inline_helper().call(0x0084_1250, &parameters);
        };
        return;
    }
    let key = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_41b0, crate::cell_refs::cell_state::cell_block_key(e, crate::word_as(cell)); registers cell).u32();
    let map = value_or_new(e, t, key, CELLS_MAP_SIZE, make_sub_blocks_map);
    typed_call!(
        crate::main_unit::FAMILY,
        0x0084_17e0,
        crate::main_unit::resource_management::interior_subblock_map(
            e,
            Ptr::new(map),
            cell,
            form,
            form_id,
            data
        )
    );
}

// Typed from 00841ca0
#[allow(clippy::too_many_arguments)]
pub fn bgs_reconstruct_cell_blocks_map_add_cell_form_ov2(
    e: &mut Engine,
    this: Ptr,
    world: u32,
    x: u32,
    y: u32,
    form: u32,
    form_id: u32,
    data: u32,
) {
    let t = this.addr();
    if form != 0
        && e.vcall(form, 0xf0, &args![]).bool()
        && engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_5450,
            crate::cell_refs::refr_animation::persistent_flag(e, crate::word_as(form))
        )
    {
        let map = member_or_new(e, t, 0x10, FORMS_MAP_SIZE, make_forms_map);
        {
            let parameters = args![Ptr::<()>::new(map), form, form_id, data];
            e.inline_helper().call(0x0084_1250, &parameters);
        };
        return;
    }
    let key = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_4280, crate::cell_refs::cell_state::tes_object_cell_calc_ext_group_block_key(e, crate::word_as(x), crate::word_as(y)); registers x, y).u32();
    let map = value_or_new(e, t, key, CELLS_MAP_SIZE, make_sub_blocks_map);
    typed_call!(
        crate::main_unit::FAMILY,
        0x0084_18b0,
        crate::main_unit::resource_management::exterior_subblock_map(
            e,
            Ptr::new(map),
            world,
            x,
            y,
            form,
            form_id,
            data
        )
    );
}

// Typed from 00841e20
pub fn file_has_flags(e: &mut Engine, this: Ptr, mask: u32) -> bool {
    let own = e.mem.u32(this.addr() + 0x10);
    if own != 0
        && engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_2420,
            crate::game_update::tes_cells::loaded_has_flags(
                e,
                crate::word_as(own),
                crate::word_as(mask)
            )
        )
    {
        return true;
    }
    any_value(e, this, |e, map| {
        typed_call!(
            crate::main_unit::FAMILY,
            0x0084_1990,
            crate::main_unit::resource_management::any_cell_flags(e, Ptr::new(map), mask)
        )
    })
}

// Typed from 00841fc0
pub fn bgs_reconstruct_world_spaces_map_add_cell_form(
    e: &mut Engine,
    this: Ptr,
    cell: u32,
    form: u32,
    form_id: u32,
    data: u32,
) {
    let world = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_ddd0,
        crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))
    );
    let key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, world));
    let map = value_or_new(
        e,
        this.addr(),
        key,
        CELL_BLOCKS_MAP_SIZE,
        make_exterior_blocks_map,
    );
    typed_call!(
        crate::main_unit::FAMILY,
        0x0084_1b20,
        crate::main_unit::resource_management::bgs_reconstruct_cell_blocks_map_add_cell_form(
            e,
            Ptr::new(map),
            cell,
            form,
            form_id,
            data
        )
    );
}

// Typed from 008420a0
#[allow(clippy::too_many_arguments)]
pub fn bgs_reconstruct_world_spaces_map_add_cell_form_ov2(
    e: &mut Engine,
    this: Ptr,
    world: u32,
    x: u32,
    y: u32,
    form: u32,
    form_id: u32,
    data: u32,
) {
    let key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, world));
    let map = value_or_new(
        e,
        this.addr(),
        key,
        CELL_BLOCKS_MAP_SIZE,
        make_exterior_blocks_map,
    );
    typed_call!(
        crate::main_unit::FAMILY,
        0x0084_1ca0,
        crate::main_unit::resource_management::bgs_reconstruct_cell_blocks_map_add_cell_form_ov2(
            e,
            Ptr::new(map),
            world,
            x,
            y,
            form,
            form_id,
            data
        )
    );
}

// Typed from 008421f0
pub fn destroy_forms_in_file(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, FORMS_IN_FILE_MAP_VTABLE);
    delete_values(e, this);
    let interior = e.mem.u32(t + 0x10);
    if interior != 0 {
        e.vcall(interior, 0, &args![1u32]);
    }
    let worlds = e.mem.u32(t + 0x14);
    if worlds != 0 {
        e.vcall(worlds, 0, &args![1u32]);
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0084_4600,
        crate::ai::operations::ni_t_map_base_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 00842310
pub fn bgs_reconstruct_forms_in_file_map_add_form(e: &mut Engine, this: Ptr, form: u32, data: u32) {
    let kind = e.vcall(form, 0x8c, &args![]).u32();
    if e.vcall(form, 0xf0, &args![]).bool() {
        e.with_stack(0x5c, |e, frame| {
            let ebp = frame.addr() + 0x68;
            let position = ebp - 0x34;
            let other = ebp - 0x28;
            let word_at = ebp - 0x14;
            let cell_at = ebp - 0x38;
            let world_at = ebp - 0x18;
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, other));
            e.mem.set_u32(word_at, 0);
            e.mem.set_u32(cell_at, 0);
            e.mem.set_u32(world_at, 0);
            if e.vcall(form, 0x138, &args![position, other, word_at, 0u32])
                .bool()
            {
                let word = e.mem.u32(word_at);
                engine_core::typed_call!(crate::save::FAMILY, 0x0084_6190, crate::save::defines::get_location_cell_or_world(e, crate::word_as(word), crate::word_as(cell_at), crate::word_as(world_at)));
            } else {
                let world = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5d70, crate::cell_refs::reference_streams::tes_object_refr_get_world_space(e, crate::word_as(form)))).u32();
                e.mem.set_u32(world_at, world);
                if world != 0 {
                    let source = e.vcall(form, 0x1f4, &args![]).u32();
                    for i in 0..3 {
                        let word = e.mem.u32(source + 4 * i);
                        e.mem.set_u32(position + 4 * i, word);
                    }
                } else {
                    let cell = engine_core::typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(form)));
                    e.mem.set_u32(cell_at, cell);
                }
            }
            let world = e.mem.u32(world_at);
            if world != 0 {
                let x_bits = x87_quiet_bits(e.mem.u32(position));
                let x_cell: i32 = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_6d90, crate::crt::game_wrappers::round_to_int(e, crate::word_as(x_bits))) >> 12;
                let x = x_cell as u32;
                let y_bits = x87_quiet_bits(e.mem.u32(position + 4));
                let y_cell: i32 = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_6d90, crate::crt::game_wrappers::round_to_int(e, crate::word_as(y_bits))) >> 12;
                let y = y_cell as u32;
                typed_call!(crate::main_unit::FAMILY, 0x0084_2730, crate::main_unit::resource_management::bgs_reconstruct_forms_in_file_map_add_cell_form_ov2(e, this, world, x, y, form, 0, data));
            } else {
                let cell = e.mem.u32(cell_at);
                if cell != 0 {
                    typed_call!(crate::main_unit::FAMILY, 0x0084_2600, crate::main_unit::resource_management::bgs_reconstruct_forms_in_file_map_add_cell_form(e, this, cell, form, 0, data));
                }
            }
        });
        return;
    }
    if kind == 0x43 {
        let cell = crate::forms::unplaced_a_005::read_word_24(e, form);
        let world = if cell != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_ddd0,
                crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))
            )
        } else {
            0
        };
        if world != 0 {
            let y = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0054_4c60,
                crate::game_update::frame::cell_grid_y(e, crate::word_as(cell))
            ))
            .u32();
            let x = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0054_4c30,
                crate::game_update::frame::cell_grid_x(e, crate::word_as(cell))
            ))
            .u32();
            typed_call!(crate::main_unit::FAMILY, 0x0084_2730, crate::main_unit::resource_management::bgs_reconstruct_forms_in_file_map_add_cell_form_ov2(e, this, world, x, y, form, 0, data));
        } else if cell != 0 {
            typed_call!(crate::main_unit::FAMILY, 0x0084_2600, crate::main_unit::resource_management::bgs_reconstruct_forms_in_file_map_add_cell_form(e, this, cell, form, 0, data));
        }
    } else if kind == 0x39 {
        typed_call!(
            crate::main_unit::FAMILY,
            0x0084_2600,
            crate::main_unit::resource_management::bgs_reconstruct_forms_in_file_map_add_cell_form(
                e, this, form, form, 0, data
            )
        );
    } else if kind != 0x41 {
        let kind = e.vcall(form, 0x8c, &args![]).u32();
        let tag = e.global::<u32>(TAG_BY_FORM_TYPE.wrapping_add(kind.wrapping_mul(0xc)));
        let map = value_or_new(e, this.addr(), tag, FORMS_MAP_SIZE, make_forms_map);
        {
            let parameters = args![Ptr::<()>::new(map), form, 0, data];
            e.inline_helper().call(0x0084_1250, &parameters);
        };
        let count = e.mem.u32(this.addr() + 0x18);
        e.mem.set_u32(this.addr() + 0x18, count.wrapping_add(1));
    }
}

// Typed from 00842600
pub fn bgs_reconstruct_forms_in_file_map_add_cell_form(
    e: &mut Engine,
    this: Ptr,
    cell: u32,
    form: u32,
    form_id: u32,
    data: u32,
) {
    let t = this.addr();
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0042_5fd0,
        crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
    ) {
        let map = member_or_new(e, t, 0x10, CELL_BLOCKS_MAP_SIZE, make_interior_blocks_map);
        typed_call!(
            crate::main_unit::FAMILY,
            0x0084_1b20,
            crate::main_unit::resource_management::bgs_reconstruct_cell_blocks_map_add_cell_form(
                e,
                Ptr::new(map),
                cell,
                form,
                form_id,
                data
            )
        );
    } else {
        let map = member_or_new(e, t, 0x14, WORLD_SPACES_MAP_SIZE, make_world_spaces_map);
        typed_call!(
            crate::main_unit::FAMILY,
            0x0084_1fc0,
            crate::main_unit::resource_management::bgs_reconstruct_world_spaces_map_add_cell_form(
                e,
                Ptr::new(map),
                cell,
                form,
                form_id,
                data
            )
        );
    }
    let count = e.mem.u32(t + 0x18);
    e.mem.set_u32(t + 0x18, count.wrapping_add(1));
}

// Typed from 00842730
#[allow(clippy::too_many_arguments)]
pub fn bgs_reconstruct_forms_in_file_map_add_cell_form_ov2(
    e: &mut Engine,
    this: Ptr,
    world: u32,
    x: u32,
    y: u32,
    form: u32,
    form_id: u32,
    data: u32,
) {
    let t = this.addr();
    let map = member_or_new(e, t, 0x14, WORLD_SPACES_MAP_SIZE, make_world_spaces_map);
    typed_call!(
        crate::main_unit::FAMILY,
        0x0084_20a0,
        crate::main_unit::resource_management::bgs_reconstruct_world_spaces_map_add_cell_form_ov2(
            e,
            Ptr::new(map),
            world,
            x,
            y,
            form,
            form_id,
            data
        )
    );
    let count = e.mem.u32(t + 0x18);
    e.mem.set_u32(t + 0x18, count.wrapping_add(1));
}

// Typed from 008427f0
pub fn bgs_reconstruct_forms_in_file_map_reconstruct_forms(
    e: &mut Engine,
    this: Ptr,
    file: u32,
    arrays: u32,
) {
    let t = this.addr();
    if e.mem.u32(t + 0x18) == 0 {
        return;
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_1f80, crate::forms::components::tes_file_tes_rewind(e, crate::word_as(file), 1u8); words file, 1u32);
    let header = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_2270,
        crate::forms::fields::tesdatahandler_member_address_at_240(e, crate::word_as(file))
    )
    .addr();
    while e.mem.u32(header) == e.global::<u32>(TAG_TES4) {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_2150,
            crate::forms::component_queries::tes_file_next_form(
                e,
                crate::word_as(file),
                crate::word_as(1u32)
            )
        ; words file, 1u32);
    }

    e.with_stack(0xa8, |e, frame| {
        let ebp = frame.addr() + 0xa8;
        let blocks_at = ebp - 0x44;
        let sub_blocks_at = ebp - 0x40;
        let cells_at = ebp - 0x10;
        let forms_at = ebp - 0x1c;
        let offsets = ebp - 0x30;
        let pair = ebp - 0x58;
        let id_at = ebp - 0x60;
        let chunk_buffer = ebp - 0x78;
        let cell_data = ebp - 0x84;
        let record = ebp - 0x94;
        let next = |e: &mut Engine| {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2150, crate::forms::component_queries::tes_file_next_form(e, crate::word_as(file), crate::word_as(1u32)); words file, 1u32);
        };
        let skip = |e: &mut Engine| {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_3660, crate::forms::operations::tesfile_test_form_header_size(e, crate::word_as(file)));
        };
        let found = |e: &mut Engine, map: u32, key: u32, out: u32| -> bool {
            (engine_core::typed_call!(crate::dispatch::FAMILY, 0x0085_3130, crate::dispatch::refs::map_lookup(e, crate::word_as(map), crate::word_as(key), crate::word_as(out))) != 0)
        };
        e.mem.set_u32(blocks_at, 0);
        e.mem.set_u32(sub_blocks_at, 0);
        e.mem.set_u32(cells_at, 0);
        e.mem.set_u32(forms_at, 0);
        let mut world_id = 0u32;
        let mut cell_id = 0u32;
        e.set_global(RECONSTRUCT_CELL, 0u32);
        let optimized = engine_core::typed_call!(crate::forms::FAMILY, 0x0047_1ca0, crate::forms::operations::tes_file_get_optimized_file(e, crate::word_as(file)); registers file).u8() != 0;
        let mut done = 0u32;
        engine_core::typed_call!(crate::main_unit::FAMILY, 0x0084_3190, crate::main_unit::operations::bgs_offset_data_array_construct(e, crate::word_as(Ptr::<()>::new(offsets))));
        let mut index = 0u32;
        let mut end = 0u32;
        while e.mem.u32(header) != 0 && done < e.mem.u32(t + 0x18) {
            engine_core::typed_call!(crate::ai::FAMILY, 0x0096_a2d0, crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(pair)));
            let tag = e.mem.u32(header);
            if tag == e.global::<u32>(TAG_GRUP) {
                if e.mem.u32(header + 8) == e.global::<u32>(TAG_CELL)
                    || e.mem.u32(header + 8) == e.global::<u32>(TAG_WRLD)
                {
                    e.mem.set_u32(blocks_at, 0);
                    let is_world = e.mem.u32(header + 8) == e.global::<u32>(TAG_WRLD);
                    if is_world {
                        if e.mem.u32(t + 0x14) != 0 {
                            next(e);
                        } else {
                            skip(e);
                        }
                    } else if e.mem.u32(t + 0x10) != 0 {
                        let interior = e.mem.u32(t + 0x10);
                        e.mem.set_u32(blocks_at, interior);
                        next(e);
                    } else {
                        skip(e);
                    }
                    e.mem.set_u32(sub_blocks_at, 0);
                    e.mem.set_u32(cells_at, 0);
                    e.mem.set_u32(forms_at, 0);
                } else if e.mem.u32(header + 0xc) != 0 {
                    match e.mem.u32(header + 0xc) {
                        1 => {
                            let label = e.mem.u32(header + 8);
                            e.mem.set_u32(id_at, label);
                            engine_core::typed_call!(crate::forms::FAMILY, 0x0048_5d50, crate::forms::tesform::add_compile_index(e, crate::word_as(id_at), crate::word_as(file)));
                            let worlds = e.mem.u32(t + 0x14);
                            let id = e.mem.u32(id_at);
                            if found(e, worlds, id, blocks_at) {
                                let blocks = e.mem.u32(blocks_at);
                                if optimized && typed_call!(crate::main_unit::FAMILY, 0x0084_1e20, crate::main_unit::resource_management::file_has_flags(e, Ptr::new(blocks), 5)) {
                                    let offset = e.mem.u32(header + 0x10);
                                    typed_call!(crate::main_unit::FAMILY, 0x0084_31c0, crate::main_unit::resource_management::insert_form_entry(e, Ptr::new(offsets), offset, 0));
                                }
                                next(e);
                            } else {
                                skip(e);
                            }
                            e.mem.set_u32(sub_blocks_at, 0);
                            e.mem.set_u32(cells_at, 0);
                            e.mem.set_u32(forms_at, 0);
                        }
                        2 | 4 => {
                            let blocks = e.mem.u32(blocks_at);
                            let label = e.mem.u32(header + 8);
                            if found(e, blocks, label, sub_blocks_at) {
                                next(e);
                            } else {
                                skip(e);
                            }
                            e.mem.set_u32(cells_at, 0);
                            e.mem.set_u32(forms_at, 0);
                        }
                        3 | 5 => {
                            let sub_blocks = e.mem.u32(sub_blocks_at);
                            let label = e.mem.u32(header + 8);
                            if found(e, sub_blocks, label, cells_at) {
                                next(e);
                            } else {
                                skip(e);
                            }
                            e.mem.set_u32(forms_at, 0);
                        }
                        6 => {
                            let forms = e.mem.u32(forms_at);
                            if forms != 0 {
                                let mask_2 =
                                    engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_2420, crate::game_update::tes_cells::loaded_has_flags(e, crate::word_as(forms), 2u32));
                                let mut mask_4 =
                                    engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_2420, crate::game_update::tes_cells::loaded_has_flags(e, crate::word_as(forms), 4u32));
                                if optimized && world_id == 0 && mask_4 {
                                    let offset = e.mem.u32(header + 0x10);
                                    typed_call!(crate::main_unit::FAMILY, 0x0084_31c0, crate::main_unit::resource_management::insert_form_entry(e, Ptr::new(offsets), offset, forms));
                                    mask_4 = false;
                                }
                                if mask_2 || mask_4 {
                                    next(e);
                                } else {
                                    skip(e);
                                }
                            } else {
                                skip(e);
                            }
                        }
                        8 => {
                            let forms = e.mem.u32(forms_at);
                            if engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_2420, crate::game_update::tes_cells::loaded_has_flags(e, crate::word_as(forms), 2u32)) {
                                next(e);
                            } else {
                                skip(e);
                            }
                        }
                        9 => {
                            let forms = e.mem.u32(forms_at);
                            if engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_2420, crate::game_update::tes_cells::loaded_has_flags(e, crate::word_as(forms), 4u32)) {
                                next(e);
                            } else {
                                skip(e);
                            }
                        }


                        _ => skip(e),
                    }
                } else {
                    let label = e.mem.u32(header + 8);
                    if found(e, t, label, forms_at) {
                        next(e);
                    } else {
                        skip(e);
                    }
                }
            } else if tag == e.global::<u32>(TAG_WRLD) {
                world_id = e.mem.u32(header + 0xc);
                next(e);
            } else if tag == e.global::<u32>(TAG_CELL) {
                if e.mem.u32(cells_at) != 0 {
                    cell_id = e.mem.u32(header + 0xc);
                    let mut key = cell_id;
                    let blocks = e.mem.u32(blocks_at);
                    if blocks != 0
                        && engine_core::typed_call!(crate::main_unit::FAMILY, 0x0084_3150, crate::main_unit::fields::bgsreconstructformsinallfilesmap_read_u8_at_14(e, crate::word_as(Ptr::<()>::new(blocks))))
                            != 0
                    {
                        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_0720, crate::cell_refs::lifecycle::tesland_construct_2(e, crate::word_as(chunk_buffer)));
                        engine_core::typed_call!(crate::crt::FAMILY, 0x0040_3d30, crate::crt::mem::memset_wrapper(e, crate::word_as(chunk_buffer), crate::word_as(0u32), 0xcu32));
                        let mut chunk = engine_core::typed_call!(crate::forms::FAMILY, 0x0047_26b0, crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file)));
                        while chunk != 0 {
                            if chunk == CHUNK_XCLC {
                                engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(chunk_buffer), crate::word_as(0xcu32)); registers file, chunk_buffer, 0xcu32);
                                if (engine_core::typed_call!(crate::forms::FAMILY, 0x0040_1680, crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(file))) != 0) {
                                    engine_core::typed_call!(crate::forms::FAMILY, 0x0046_2230, crate::forms::lifecycle::tesdatahandler_invoke_swap_word(e, crate::word_as(chunk_buffer)));
                                }
                                break;
                            }
                            chunk = if engine_core::typed_call!(crate::forms::FAMILY, 0x0047_26f0, crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))) {
                                engine_core::typed_call!(crate::forms::FAMILY, 0x0047_26b0, crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file)))
                            } else {
                                0
                            };
                        }
                        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2000, crate::forms::components::tesfile_update_form_header_size(e, crate::word_as(file)));
                        let x = u32::from(e.mem.u16(chunk_buffer));
                        let y = u32::from(e.mem.u16(chunk_buffer + 4));
                        key = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_7410, crate::cell_refs::methods::tesworldspace_get_shift(e, crate::word_as(x), crate::word_as(y)); words x, y);
                    }
                    e.set_global(RECONSTRUCT_CELL, 0u32);
                    let cells = e.mem.u32(cells_at);
                    if found(e, cells, key, forms_at) {
                        let forms = e.mem.u32(forms_at);
                        if engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_2420, crate::game_update::tes_cells::loaded_has_flags(e, crate::word_as(forms), 1u32)) {
                            let handler = e.global::<u32>(DATA_HANDLER);
                            engine_core::typed_call!(crate::forms::FAMILY, 0x0046_7bd0, crate::forms::plugin_loading::load_record_by_id(e, crate::word_as(handler), crate::word_as(file), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32)); registers handler, file, 0u32, 0u32, 0u32);
                            next(e);
                            let cell = engine_core::typed_call!(crate::forms::FAMILY, 0x0048_39c0, crate::forms::tesform::form_by_id(e, crate::word_as(cell_id)));
                            if cell != 0 {
                                let forms = e.mem.u32(forms_at);
                                let flags = engine_core::typed_call!(crate::facegen::FAMILY, 0x0044_edb0, crate::facegen::keyframe::word_at_10(e, crate::word_as(forms)));
                                engine_core::typed_call!(crate::animation::FAMILY, 0x004b_0680, crate::animation::anim_note_receiver::construct_type(e, crate::word_as(cell_data), crate::word_as(cell), crate::word_as(flags)));
                                engine_core::typed_call!(crate::main_unit::FAMILY, 0x0084_3270, crate::main_unit::operations::bgsreconstructformsinallfilesmap_query_form_type(e, crate::word_as(Ptr::<()>::new(arrays)), crate::word_as(cell_data)));
                            } else {
                                e.call(SAVE_GAME_WARNING, &args![CELL_NOT_RECONSTRUCTED, cell_id]);
                            }
                            done = done.wrapping_add(1);
                        } else {
                            next(e);
                        }
                    } else {
                        next(e);
                    }
                } else {
                    let blocks = e.mem.u32(blocks_at);
                    let forms = engine_core::typed_call!(crate::facegen::FAMILY, 0x0044_edb0, crate::facegen::keyframe::word_at_10(e, crate::word_as(blocks)));
                    e.mem.set_u32(forms_at, forms);
                    cell_id = e.mem.u32(header + 0xc);
                    e.set_global(RECONSTRUCT_CELL, 0u32);
                    next(e);
                }
            } else if tag == e.global::<u32>(TAG_TOFT) {
                let value = e.mem.u32(header + 0xc);
                if value == u32::MAX || value == 0xffff_fffe {
                    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, offsets)) != 0 {
                        let entry = engine_core::typed_call!(crate::main_unit::FAMILY, 0x0084_4160, crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_query_array_element(e, crate::word_as(Ptr::<()>::new(offsets)), crate::word_as(index)));
                        let offset = e.mem.u32(entry);
                        let map = e.mem.u32(entry + 4);
                        e.mem.set_u32(pair, offset);
                        e.mem.set_u32(pair + 4, map);
                        index = index.wrapping_add(1);

                    } else {
                        e.mem.set_u32(header, 0);
                    }
                } else {
                    next(e);
                }
            } else {
                engine_core::typed_call!(crate::ai::FAMILY, 0x0096_a2d0, crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(record)));
                let id = e.mem.u32(header + 0xc);
                let forms = e.mem.u32(forms_at);
                engine_core::typed_call!(crate::main_unit::FAMILY, 0x0084_1320, crate::main_unit::methods::bgs_reconstruct_forms_map_set_offset(e, crate::word_as(Ptr::<()>::new(forms)), 0x10000u32));
                if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::ai::FAMILY, 0x0084_43f0, crate::ai::actor_state::ni_t_map_base_get_slot(e, crate::word_as(forms), crate::word_as(id), crate::word_as(record)))).bool() {
                    if cell_id != 0 {
                        let current = e.global::<u32>(RECONSTRUCT_CELL);
                        if current == 0
                            || typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, current))
                                != cell_id
                        {
                            let cell = engine_core::typed_call!(crate::forms::FAMILY, 0x0048_39c0, crate::forms::tesform::form_by_id(e, crate::word_as(cell_id)));
                            e.set_global(RECONSTRUCT_CELL, cell);
                        }
                    }
                    let handler = e.global::<u32>(DATA_HANDLER);
                    let form = e.mem.u32(record);
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0046_7bd0, crate::forms::plugin_loading::load_record_by_id(e, crate::word_as(handler), crate::word_as(file), crate::word_as(0u32), crate::word_as(form), crate::word_as(1u32)); registers handler, file, 0u32, form, 1u32);
                    next(e);
                    if e.mem.u32(record) == 0 {
                        let form = engine_core::typed_call!(crate::forms::FAMILY, 0x0048_39c0, crate::forms::tesform::form_by_id(e, crate::word_as(id)));
                        e.mem.set_u32(record, form);
                    }
                    if e.mem.u32(record) != 0 {
                        engine_core::typed_call!(crate::main_unit::FAMILY, 0x0084_3270, crate::main_unit::operations::bgsreconstructformsinallfilesmap_query_form_type(e, crate::word_as(Ptr::<()>::new(arrays)), crate::word_as(record)));
                    } else {
                        let tag = e.mem.u32(header);
                        let kind = engine_core::typed_call!(crate::forms::FAMILY, 0x0048_6890, crate::forms::tesform::form_type_from_string(e, crate::word_as(tag)));
                        let name = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_12b0, crate::forms::unplaced_members::form_type_name(e, crate::word_as(kind)); words kind);
                        e.call(SAVE_GAME_WARNING, &args![FORM_NOT_RECONSTRUCTED, id, name]);
                    }
                    done = done.wrapping_add(1);
                } else {
                    next(e);
                }
            }
            if end != 0 && end <= engine_core::typed_call!(crate::forms::FAMILY, 0x0046_7bb0, crate::forms::fields::tesdatahandler_read_u32_at_264(e, crate::word_as(file))) {
                if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, offsets)) > index {
                    let entry = engine_core::typed_call!(crate::main_unit::FAMILY, 0x0084_4160, crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_query_array_element(e, crate::word_as(Ptr::<()>::new(offsets)), crate::word_as(index)));
                    let offset = e.mem.u32(entry);
                    let map = e.mem.u32(entry + 4);
                    e.mem.set_u32(pair, offset);
                    e.mem.set_u32(pair + 4, map);
                    index = index.wrapping_add(1);
                } else {
                    e.mem.set_u32(header, 0);
                }
            }
            if engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_a4f0, crate::scripts::commands::a::fn_005ca4f0(e, crate::word_as(pair))) {
                let offset = e.mem.u32(pair);
                engine_core::typed_call!(crate::forms::FAMILY, 0x0047_23a0, crate::forms::plugin_loading::set_offset(e, crate::word_as(file), crate::word_as(offset)); registers file, offset);
                let (world_label, size) = if e.mem.u32(header + 0xc) == 1 {
                    let label = e.mem.u32(header + 8);
                    let size = e.mem.u32(header + 4);
                    next(e);
                    (label, size)
                } else {
                    (0, e.mem.u32(header + 4))
                };
                e.mem.set_u32(blocks_at, 0);
                e.mem.set_u32(sub_blocks_at, 0);
                e.mem.set_u32(cells_at, 0);
                e.mem.set_u32(forms_at, 0);
                cell_id = 0;
                world_id = 0;
                end = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_7bb0, crate::forms::fields::tesdatahandler_read_u32_at_264(e, crate::word_as(file))).wrapping_add(size);
                if world_label != 0 {
                    world_id = world_label;
                    let worlds = e.mem.u32(t + 0x14);
                    found(e, worlds, world_id, blocks_at);
                } else {
                    let map = e.mem.u32(pair + 4);
                    e.mem.set_u32(forms_at, map);
                    cell_id = e.mem.u32(header + 8);
                }
                engine_core::typed_call!(crate::main_unit::FAMILY, 0x0084_3170, crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_clear_field_4(e, crate::word_as(Ptr::<()>::new(pair))));
                if world_id != 0 && e.mem.u32(header + 0xc) == 9 {
                    skip(e);
                }
            }
        }
        e.set_global(RECONSTRUCT_CELL, 0u32);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_3220, crate::dispatch::forward::bgsreconstructformsinallfilesmap_forward(e, crate::word_as(Ptr::<()>::new(offsets))));
    });
}

// Typed from 008431c0
pub fn insert_form_entry(e: &mut Engine, this: Ptr, first: u32, second: u32) -> u32 {
    e.with_stack(8, |e, entry| {
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x004b_0680,
            crate::animation::anim_note_receiver::construct_type(
                e,
                crate::word_as(entry),
                crate::word_as(first),
                crate::word_as(second)
            )
        );
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0084_4eb0,
            crate::main_unit::components::bgsreconstructformsinallfilesmap_update_array_next_index(
                e,
                crate::word_as(this),
                entry.addr()
            )
        )
    })
}

// Typed from 00843330
pub fn form_entry_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
    let entry = if index < count {
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0084_4160,
            crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_query_array_element(
                e,
                crate::word_as(this),
                crate::word_as(index)
            )
        )
    } else {
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0084_4160,
            crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_query_array_element(
                e,
                crate::word_as(this.byte_add(0x10)),
                crate::word_as(index.wrapping_sub(count))
            )
        )
    };
    e.mem.u32(entry)
}

// Typed from 008435a0
pub fn delete_file_maps(e: &mut Engine, this: Ptr) {
    e.with_stack(12, |e, locals| {
        let position_at = locals;
        let key_at = locals.byte_add(4);
        let value_at = locals.byte_add(8);
        let position = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, crate::word_as(this))
        );
        e.mem.set_u32(position_at.addr(), position);
        while e.mem.u32(position_at.addr()) != 0 {
            e.mem.set_u32(key_at.addr(), 0);
            e.mem.set_u32(value_at.addr(), 0);
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006b_7f20,
                crate::pathing::navmesh_info_map::map_step(
                    e,
                    crate::word_as(this),
                    crate::word_as(position_at),
                    crate::word_as(key_at),
                    crate::word_as(value_at)
                )
            );
            let value = e.mem.u32(value_at.addr());
            if value != 0 {
                e.vcall(value, 0, &args![1u32]);
            }
        }
    });
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_3240,
        crate::main_unit::operations::bgsreconstructformsinallfilesmap_call_member_offset(
            e,
            crate::word_as(this.byte_add(0x10))
        )
    );
    e.mem.set_u32(this.addr() + 0x30, 0);
}

// Typed from 00843630
pub fn bgs_reconstruct_forms_in_all_files_map_add_form(
    e: &mut Engine,
    this: Ptr,
    form: u32,
    data: u32,
) {
    if form == 0 {
        return;
    }
    let file = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4e60,
        crate::forms::tesform::get_file(e, crate::word_as(form), crate::word_as(u32::MAX))
    );
    if file == 0 {
        let type_text = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_0e30,
            crate::cell_refs::reference_updates::modelloader_get_c_form_type(
                e,
                crate::word_as(form)
            )
        ))
        .u32();
        let name = e.vcall(form, FORM_NAME_SLOT, &args![]).u32();
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
        e.call(
            SAVE_GAME_WARNING,
            &args![NO_FILE_FORM_MESSAGE, id, name, type_text],
        );
        return;
    }
    let map = file_map_for(e, this, file);
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_2310,
        crate::main_unit::resource_management::bgs_reconstruct_forms_in_file_map_add_form(
            e,
            crate::word_as(map),
            crate::word_as(form),
            crate::word_as(data)
        )
    );
    count_added(e, this);
}

// Typed from 00843750
pub fn bgs_reconstruct_forms_in_all_files_map_add_reference(
    e: &mut Engine,
    this: Ptr,
    form: u32,
    first: u32,
    second: u32,
) {
    if form == 0 {
        return;
    }
    let file = if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0042_5fd0,
        crate::game_update::frame::cell_is_interior(e, crate::word_as(form))
    ) {
        let key = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0046_0140,
            crate::dispatch::refs::at_10(e, crate::word_as(form))
        )
        .addr();
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0084_3fe0,
            crate::main_unit::methods::bgs_reconstruct_forms_in_all_files_map_get_file_for_form_id(
                e,
                crate::word_as(this),
                crate::word_as(key),
                crate::word_as(first)
            )
        )
    } else {
        let world = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ddd0,
            crate::cell_refs::cell_members::world_space(e, crate::word_as(form))
        );
        let key = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0046_0140,
            crate::dispatch::refs::at_10(e, crate::word_as(world))
        )
        .addr();
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0084_3fe0,
            crate::main_unit::methods::bgs_reconstruct_forms_in_all_files_map_get_file_for_form_id(
                e,
                crate::word_as(this),
                crate::word_as(key),
                crate::word_as(first)
            )
        )
    };
    if file == 0 {
        let name = e.vcall(form, FORM_NAME_SLOT, &args![]).u32();
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
        e.call(SAVE_GAME_WARNING, &args![NO_FILE_CELL_MESSAGE, id, name]);
        return;
    }
    let map = file_map_for(e, this, file);
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_2600,
        crate::main_unit::resource_management::bgs_reconstruct_forms_in_file_map_add_cell_form(
            e,
            crate::word_as(map),
            crate::word_as(form),
            0u32,
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    count_added(e, this);
}

// Typed from 008438b0
pub fn bgs_reconstruct_forms_in_all_files_map_add_reference_ov2(
    e: &mut Engine,
    this: Ptr,
    world: u32,
    x: u32,
    y: u32,
    form_id: u32,
    data: u32,
) {
    if world == 0 {
        return;
    }
    let key = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0046_0140,
        crate::dispatch::refs::at_10(e, crate::word_as(world))
    )
    .addr();
    let file = engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_3fe0,
        crate::main_unit::methods::bgs_reconstruct_forms_in_all_files_map_get_file_for_form_id(
            e,
            crate::word_as(this),
            crate::word_as(key),
            crate::word_as(form_id)
        )
    );
    if file == 0 {
        let name = e.vcall(world, FORM_NAME_SLOT, &args![]).u32();
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, world));
        e.call(SAVE_GAME_WARNING, &args![NO_FILE_WORLD_MESSAGE, id, name]);
        return;
    }
    let map = file_map_for(e, this, file);
    typed_call!(
        crate::main_unit::FAMILY,
        0x0084_2730,
        crate::main_unit::resource_management::bgs_reconstruct_forms_in_file_map_add_cell_form_ov2(
            e,
            Ptr::new(map),
            world,
            x,
            y,
            0,
            form_id,
            data
        )
    );
    count_added(e, this);
}

// Typed from 008439e0
pub fn reconstruct_all_files(e: &mut Engine, this: Ptr) {
    let arrays = this.byte_add(0x10);
    let tls_owner = Ptr::new(e.global::<u32>(0x011d_df38));
    typed_call!(
        crate::main_unit::FAMILY,
        0x0084_3c10,
        crate::main_unit::resource_management::set_reconstruction_flag(e, tls_owner, true)
    );
    let reserve = e.mem.u32(this.addr() + 0x30);
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_3be0,
        crate::main_unit::operations::bgsreconstructformsinallfilesmap_call_member_offset_3(
            e,
            crate::word_as(arrays),
            crate::word_as(reserve)
        )
    );
    let setting_owner = e.global::<u32>(0x011c_3f2c);
    let saved = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_16b0,
        crate::cell_refs::fields::tes_data_handler_read_u8_at_61a(e, crate::word_as(setting_owner))
    );
    let setting_owner = e.global::<u32>(0x011c_3f2c);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_0890, crate::cell_refs::cell_file::set_loading_temp_data(e, crate::word_as(setting_owner), 1u8); words setting_owner, 1u32);
    e.with_stack(12, |e, locals| {
        let position_at = locals;
        let key_at = locals.byte_add(4);
        let value_at = locals.byte_add(8);
        let position = engine_core::typed_call!(crate::scene::FAMILY, 0x004b_9ba0, crate::scene::maths::map_first(e, crate::word_as(this)));
        e.mem.set_u32(position_at.addr(), position);
        while e.mem.u32(position_at.addr()) != 0 {
            e.mem.set_u32(key_at.addr(), 0);
            e.mem.set_u32(value_at.addr(), 0);
            engine_core::typed_call!(crate::pathing::FAMILY, 0x006b_7f20, crate::pathing::navmesh_info_map::map_step(e, crate::word_as(this), crate::word_as(position_at), crate::word_as(key_at), crate::word_as(value_at)));
            let key = e.mem.u32(key_at.addr());
            let file = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0047_39b0, crate::forms::file_records::tes_file_get_thread_safe_file(e, crate::word_as(key)))).u32();
            let value = e.mem.u32(value_at.addr());
            engine_core::typed_call!(crate::main_unit::FAMILY, 0x0084_27f0, crate::main_unit::resource_management::bgs_reconstruct_forms_in_file_map_reconstruct_forms(e, crate::word_as(value), crate::word_as(file), crate::word_as(arrays)));
        }
    });
    let setting_owner = e.global::<u32>(0x011c_3f2c);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_0890, crate::cell_refs::cell_file::set_loading_temp_data(e, crate::word_as(setting_owner), crate::word_as(u32::from(saved))); words setting_owner, u32::from(saved));
    let mut index = 0u32;
    while index
        < engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0084_3bb0,
            crate::main_unit::methods::bgsreconstructformsinallfilesmap_get_offset(
                e,
                crate::word_as(arrays)
            )
        )
    {
        let entry = engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0084_32e0,
            crate::main_unit::operations::bgsreconstructformsinallfilesmap_query_offset(
                e,
                crate::word_as(arrays),
                crate::word_as(index)
            )
        );
        let form = e.mem.u32(entry);
        if e.vcall(form, 0xf0, &args![]).bool() {
            let form = e.mem.u32(entry);
            if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, form)) == 0 {
                engine_core::typed_call!(
                    crate::main_unit::FAMILY,
                    0x0084_3380,
                    crate::main_unit::methods::bgsreconstructformsinallfilesmap_test_array_remove(
                        e,
                        crate::word_as(arrays),
                        crate::word_as(index)
                    )
                );
                index = index.wrapping_sub(1);
            }
        }
        index = index.wrapping_add(1);
    }
    let count = engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_3bb0,
        crate::main_unit::methods::bgsreconstructformsinallfilesmap_get_offset(
            e,
            crate::word_as(arrays)
        )
    );
    for index in 0..count {
        let entry = engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0084_32e0,
            crate::main_unit::operations::bgsreconstructformsinallfilesmap_query_offset(
                e,
                crate::word_as(arrays),
                crate::word_as(index)
            )
        );
        let form = e.mem.u32(entry);
        if !engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_13e0,
            crate::dispatch::form_words::flag_8(e, crate::word_as(form))
        ) {
            let form = e.mem.u32(entry);
            e.vcall(form, 0x88, &args![]);
        }
    }
    for index in 0..count {
        let entry = engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0084_32e0,
            crate::main_unit::operations::bgsreconstructformsinallfilesmap_query_offset(
                e,
                crate::word_as(arrays),
                crate::word_as(index)
            )
        );
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0084_3c90,
            crate::main_unit::resource_management::finish_form_entry(
                e,
                crate::word_as(this),
                crate::word_as(entry)
            )
        );
    }
    let tls_owner = Ptr::new(e.global::<u32>(0x011d_df38));
    typed_call!(
        crate::main_unit::FAMILY,
        0x0084_3c10,
        crate::main_unit::resource_management::set_reconstruction_flag(e, tls_owner, false)
    );
}

// Typed from 00843c10
pub fn set_reconstruction_flag(e: &mut Engine, _this: Ptr, set: bool) {
    let tls = e.tls();
    let flags = e.mem.u32(tls + TLS_FLAGS);
    let flags = if set { flags | 4 } else { flags & 0xffff_fffb };
    e.mem.set_u32(tls + TLS_FLAGS, flags);
}

// Typed from 00843c90
pub fn finish_form_entry(e: &mut Engine, _this: Ptr, entry: u32) {
    let form = e.mem.u32(entry);
    if e.vcall(form, 0xf0, &args![]).bool() {
        let refr = e.mem.u32(entry);
        let object = e.vcall(refr, 0x1d0, &args![]).u32();
        if object != 0 {
            let saved = engine_core::typed_call!(crate::ai::FAMILY, 0x009c_dae0, crate::ai::fields::combatprocedureattackmelee_read_f32_at_64(e, crate::word_as(object)); registers object).f64();
            let scale = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_7400, crate::cell_refs::refr_ownership::scale(e, crate::word_as(refr)); registers refr).f64();

            if saved != scale {
                let value = engine_core::typed_call!(crate::forms::FAMILY, 0x0059_8040, crate::forms::media::level_float(e, crate::word_as(refr)); registers refr).f64();
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7490,
                    crate::cell_refs::refr_models::fn_00567490(
                        e,
                        crate::word_as(refr),
                        crate::word_as(x87_store32(value))
                    )
                );
            }
        }
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_1580,
            crate::forms::methods::tesdatahandler_get_offset(e, crate::word_as(entry), 8u32)
        ) {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, refr));
            if engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_9580,
                crate::cell_refs::fields::tesobjectcell_test_bit_6_at_8(e, crate::word_as(base))
            ) && typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, refr))
            {
                let world = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5d70,
                    crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                        e,
                        crate::word_as(refr)
                    )
                ))
                .u32();
                if world != 0 {
                    let terrain = engine_core::typed_call!(
                        crate::game_update::FAMILY,
                        0x0058_6170,
                        crate::game_update::cell_frame::world_terrain_manager(
                            e,
                            crate::word_as(world)
                        )
                    );
                    engine_core::typed_call!(crate::distant_terrain::FAMILY, 0x006f_cfa0, crate::distant_terrain::terrain_manager::hide_tree(e, crate::word_as(terrain), crate::word_as(refr), 1u8); words terrain, refr, 1u32);
                }
            }
        }
        if e.vcall(refr, 0xfc, &args![]).bool() {
            if engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_7b90,
                crate::cell_refs::fields::extradataobjects_test_u32_at_8(e, crate::word_as(refr))
            ) {
                if engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0046_1580,
                    crate::forms::methods::tesdatahandler_get_offset(
                        e,
                        crate::word_as(entry),
                        8u32
                    )
                ) && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, refr)) != 0
                {
                    let kind = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0093_1850,
                        crate::ai::mobile_object::current_process_type(e, crate::word_as(refr))
                    ))
                    .u32();
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0096_d470,
                        crate::ai::process_lists::remove_reference(
                            e,
                            crate::word_as(PROCESS_LISTS),
                            crate::word_as(refr),
                            crate::word_as(kind)
                        )
                    );
                    let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, refr));
                    if object != 0 {
                        e.vcall(object, 0, &args![1u32]);
                    }
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0040_7800,
                        crate::ai::fields::middle_high_process_set_saved_acquire_object(
                            e,
                            crate::word_as(refr),
                            engine_core::Ptr::new(0)
                        )
                    );
                }
            } else if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, refr)) == 0 {
                let block = engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, crate::word_as(ACQUIRE_OBJECT_SIZE))
                )
                .addr();
                let object = if block != 0 {
                    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0090_6dc0,
                        crate::ai::process_tasks::construct(e, crate::word_as(block))
                    ))
                    .u32()
                } else {
                    0
                };
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0040_7800,
                    crate::ai::fields::middle_high_process_set_saved_acquire_object(
                        e,
                        crate::word_as(refr),
                        crate::word_as(object)
                    )
                );
                e.vcall(refr, 0x260, &args![]);
            }
            if e.vcall(refr, 0x100, &args![]).bool() {
                let save_load = e.global::<u32>(SAVE_LOAD_GAME);
                engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0084_a520,
                    crate::save::game::bgssaveloadgame_queue_init_package_locations(
                        e,
                        crate::word_as(save_load),
                        crate::word_as(refr)
                    )
                );
                if engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0046_1580,
                    crate::forms::methods::tesdatahandler_get_offset(
                        e,
                        crate::word_as(entry),
                        8u32
                    )
                ) && e.vcall(refr, 0x1d0, &args![]).u32() != 0
                {
                    if e.vcall(refr, 0x21c, &args![]).bool() {
                        let base = engine_core::typed_call!(
                            crate::extra_data::FAMILY,
                            0x0041_81e0,
                            crate::extra_data::access::save_form(e, crate::word_as(refr))
                        );
                        engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x005f_9e00,
                            crate::forms::creature::init_default_worn(
                                e,
                                crate::word_as(base),
                                crate::word_as(refr),
                                crate::word_as(1u32),
                                crate::word_as(1u32),
                                crate::word_as(1u32)
                            )
                        );
                    } else {
                        let base = engine_core::typed_call!(
                            crate::extra_data::FAMILY,
                            0x0041_81e0,
                            crate::extra_data::access::save_form(e, crate::word_as(refr))
                        );
                        e.call(INIT_WORN, &args![base, refr, 1u32, 1u32, 0u32, 1u32]);
                    }
                }
            }
        }
    } else if e.vcall(e.mem.u32(entry), 0xf8, &args![]).bool() {
        let form = e.mem.u32(entry);
        let member = if form != 0 { form + 0x30 } else { 0 };
        e.vcall(member, 0x10, &args![0u32]);
    } else if u32::from(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(e.mem.u32(entry)))
    )) == 0x43
    {
        let form = e.mem.u32(entry);
        if engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0068_efb0,
            crate::pathing::navmesh::info(e, crate::word_as(form))
        ) != 0
        {
            let byte = u32::from(
                typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, form))
                    .into_ret()
                    .u8(),
            );
            let object = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0068_efb0,
                crate::pathing::navmesh::info(e, crate::word_as(form))
            );
            engine_core::typed_call!(crate::pathing::FAMILY, 0x0069_3ef0, crate::pathing::navmesh_loadsave::info_flag_10(e, crate::word_as(object), crate::word_as(byte)); words object, byte);
        }
    }
}

// Typed from 00844ae0
pub fn resize_form_array(e: &mut Engine, this: Ptr, size: u32, free: u8) {
    let t = this.addr();
    if size == 0 {
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), crate::word_as(u32::from(free))); words this, u32::from(free));
        return;
    }
    let element = |e: &Engine, index: u32| e.mem.u32(t + 4).wrapping_add(index.wrapping_mul(8));
    if size > e.mem.u32(t + 0xc) {
        if e.mem.u32(t + 0xc) == 0 {
            let buffer = e.vcall(t, 4, &args![size]).u32();
            e.mem.set_u32(t + 4, buffer);
            e.mem.set_u32(t + 0xc, size);
        } else {
            let old = e.mem.u32(t + 8);
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006a_2770,
                crate::pathing::pov_search::reserve_moved(
                    e,
                    crate::word_as(this),
                    crate::word_as(size),
                    crate::word_as(old)
                )
            );
            e.mem.set_u32(t + 0xc, size);
        }
        let old = e.mem.u32(t + 8);
        let first = element(e, old);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_5300,
            crate::save::run_00845230::fn_00845300(
                e,
                crate::word_as(this),
                crate::word_as(first),
                crate::word_as(size.wrapping_sub(old))
            )
        );
        e.mem.set_u32(t + 8, size);
    } else if size < e.mem.u32(t + 8) {
        let old = e.mem.u32(t + 8);
        let first = element(e, size);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_ba80,
            crate::interface::fields::recipemenu_empty_callback(
                e,
                crate::word_as(this),
                crate::word_as(first),
                crate::word_as(old.wrapping_sub(size))
            )
        );
        e.mem.set_u32(t + 8, size);
        if free != 0 && size <= e.mem.u32(t + 0xc) >> 2 {
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006a_2770,
                crate::pathing::pov_search::reserve_moved(
                    e,
                    crate::word_as(this),
                    crate::word_as(size),
                    crate::word_as(size)
                )
            );
            e.mem.set_u32(t + 0xc, size);
        }
    } else {
        let old = e.mem.u32(t + 8);
        let first = element(e, old);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_5300,
            crate::save::run_00845230::fn_00845300(
                e,
                crate::word_as(this),
                crate::word_as(first),
                crate::word_as(size.wrapping_sub(old))
            )
        );
        e.mem.set_u32(t + 8, size);
    }
}

// Typed from 00844f00
pub fn construct_scrap_array(e: &mut Engine, this: Ptr, first: u32, second: u32, heap: u32) -> Ptr {
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_5430,
        crate::save::run_00845230::fn_00845430(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), SCRAP_ARRAY_VTABLE);
    let heap = if heap != 0 {
        heap
    } else {
        let manager = engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1020,
            crate::draw_f::memory::memory_manager(e)
        )
        .addr();
        e.call(THREAD_SCRAP_HEAP, &args![manager]).u32()
    };
    e.mem.set_u32(this.addr() + 0x10, heap);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_53a0,
        crate::save::run_00845230::fn_008453a0(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    this
}

// Typed from 00866ff0
pub fn bgs_movie_player_create(e: &mut Engine) {
    e.with_stack(4, |e, guard| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), 0x14u32, 1u8, crate::word_as(SCOPE_NAME), 0x1cu32); words guard, 0x14u32, 1u32, SCOPE_NAME, 0x1cu32);
        let block = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, 0x54u32)).addr();
        let player = if block != 0 {
            engine_core::typed_call!(crate::draw::FAMILY,0x0086_70e0,crate::draw::movie::construct_game_player(e,crate::word_as(block))).addr()
        } else {
            0
        };
        e.mem.set_u32(MOVIE_PLAYER, player);
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
    });
}

// Typed from 008671a0
pub fn bgs_movie_player_mute_audio(e: &mut Engine, _this: Ptr) {
    let audio = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    if engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_b4d0,
        crate::scripts::fields::tesscriptfunctions_read_u8_at_6(e, crate::word_as(audio))
    ) == 0
    {
        let audio = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        engine_core::typed_call!(crate::audio::FAMILY, 0x00ad_7230, crate::audio::bsaudio::bs_audio_set_multi_threaded(e, crate::word_as(audio), 1u8); words audio, 1u32);
        e.mem.set_u8(MUTED_BY_MOVIE, 1);
    }
    let audio = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x007e_b8a0,
        crate::dispatch::forward::vatsmenu_forward_audio_pause_type(e, crate::word_as(audio))
    );
    let audio = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    if engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_b4d0,
        crate::scripts::fields::tesscriptfunctions_read_u8_at_6(e, crate::word_as(audio))
    ) == 0
    {
        e.mem.set_u8(MUTED_BY_MOVIE, 0);
        for _ in 0..2 {
            let audio = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_3a70,
                crate::game_update::readers::audio(e)
            );
            engine_core::typed_call!(crate::audio::FAMILY, 0x00ad_7740, crate::audio::bsaudio::fn_00ad7740(e, crate::word_as(audio), 1u8); words audio, 1u32);
        }
    }
}

// Typed from 008672f0
pub fn bgs_movie_player_get_screen_width(e: &mut Engine, _this: Ptr) -> u32 {
    screen_size(e, MODE_WIDTH, Some(FALLBACK_WIDTH))
}

// Typed from 00867340
pub fn bgs_movie_player_get_screen_height(e: &mut Engine, _this: Ptr) -> u32 {
    screen_size(e, MODE_HEIGHT, Some(FALLBACK_HEIGHT))
}

// Typed from 00867390
pub fn movie_screen_size(e: &mut Engine, _this: Ptr) -> u32 {
    screen_size(e, MODE_WIDTH, None)
}

// Typed from 0087a330
pub fn int_seen_data_save_game(e: &mut Engine, this: Ptr<IntSeenData>, nested: u8) {
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0087_a060,
        crate::main_unit::lifecycle::seen_data_save_game(
            e,
            crate::word_as(this.cast::<()>()),
            0u32
        )
    );
    if nested == 0 {
        let mut count = 1u16;
        let mut section = this.addr();
        loop {
            section = e.mem.u32(section.wrapping_add(0x28));
            if section == 0 {
                break;
            }
            count = count.wrapping_add(1);
        }
        e.with_stack(4, |e, slot| {
            e.mem.set_u16(slot.addr(), count);
            let game = e.global::<u32>(TES_SAVE_LOAD_GAME);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_79b0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy(
                    e,
                    crate::word_as(game),
                    crate::word_as(slot),
                    2u32
                )
            );
        });
    }
    for offset in [0x24u32, 0x25] {
        let game = e.global::<u32>(TES_SAVE_LOAD_GAME);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79b0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy(
                e,
                crate::word_as(game),
                crate::word_as(this.addr().wrapping_add(offset)),
                1u32
            )
        );
    }
    let next = e.get(this, IntSeenData::pNextSection);
    if next != 0 {
        e.vcall(next, 0x10, &args![1u32]);
    }
}

// Typed from 0087a3e0
pub fn int_seen_data_load_game(e: &mut Engine, this: Ptr<IntSeenData>, left: u32) {
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0087_a090,
        crate::main_unit::lifecycle::seen_data_load_game(
            e,
            crate::word_as(this.cast::<()>()),
            0xffffu32
        )
    );
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), left);
        if e.mem.u16(slot.addr()) == 0xffff {
            let game = e.global::<u32>(TES_SAVE_LOAD_GAME);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(game),
                    crate::word_as(slot),
                    2u32
                )
            );
        }
        for offset in [0x24u32, 0x25] {
            let game = e.global::<u32>(TES_SAVE_LOAD_GAME);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(game),
                    crate::word_as(this.addr().wrapping_add(offset)),
                    1u32
                )
            );
        }
        let rest = e.mem.u16(slot.addr()).wrapping_sub(1);
        e.mem.set_u16(slot.addr(), rest);
        if rest != 0 {
            let section = new_section(e);
            e.set(this, IntSeenData::pNextSection, section);
            let next = e.get(this, IntSeenData::pNextSection);
            e.vcall(next, 0x18, &args![u32::from(rest)]);
        }
    });
}

// Typed from 0087a4e0
pub fn int_seen_data_save_game_ov2(e: &mut Engine, this: Ptr<IntSeenData>, buffer: u32) {
    let mut count = 0u32;
    let handle = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5f20,
        crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
    );
    let mut section = this;
    while !section.is_null() {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(section.addr().wrapping_add(0x24)),
                1u32,
                0u32
            )
        );
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(section.addr().wrapping_add(0x25)),
                1u32,
                0u32
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0087_a0c0,
            crate::dispatch::forward::seen_data_save_game_ov2(
                e,
                crate::word_as(section.cast::<()>()),
                crate::word_as(buffer)
            )
        );
        section = Ptr::new(e.get(section, IntSeenData::pNextSection));
        count = count.wrapping_add(1);
    }
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5ff0,
        crate::save::savegame_buffer::finish_variable_value(
            e,
            crate::word_as(buffer),
            crate::word_as(count),
            crate::word_as(handle)
        )
    );
}

// Typed from 0087a570
pub fn int_seen_data_load_game_ov2(e: &mut Engine, this: Ptr<IntSeenData>, buffer: u32) {
    let count = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4a60,
        crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
    );
    let mut section = this.addr();
    let mut index = 0u32;
    while index < count {
        for offset in [0x24u32, 0x25] {
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(section.wrapping_add(offset)),
                    1u32
                )
            );
        }
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0087_a0e0,
            crate::dispatch::forward::seen_data_load_game_ov2(
                e,
                crate::word_as(Ptr::<()>::new(section)),
                crate::word_as(buffer)
            )
        );
        if index < count.wrapping_sub(1) {
            let next = new_section(e);
            e.mem.set_u32(section.wrapping_add(0x28), next);
        }
        section = e.mem.u32(section.wrapping_add(0x28));
        index = index.wrapping_add(1);
    }
}
fn make_cells_map(e: &mut Engine, block: u32) -> u32 {
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_1340,
        crate::main_unit::operations::bgs_reconstruct_cells_map_construct(
            e,
            crate::word_as(Ptr::<()>::new(block))
        )
    )
    .addr()
}
fn make_exterior_blocks_map(e: &mut Engine, block: u32) -> u32 {
    engine_core::typed_call!(crate::main_unit::FAMILY, 0x0084_19f0, crate::main_unit::operations::bgs_reconstruct_cell_blocks_map_constructor(e, crate::word_as(Ptr::<()>::new(block)), crate::word_as(1u8)); words Ptr::<()>::new(block), 1u8).addr()
}
fn make_forms_map(e: &mut Engine, block: u32) -> u32 {
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_1190,
        crate::main_unit::operations::bgs_reconstruct_forms_map_constructor(
            e,
            crate::word_as(Ptr::<()>::new(block))
        )
    )
    .addr()
}
fn make_interior_blocks_map(e: &mut Engine, block: u32) -> u32 {
    engine_core::typed_call!(crate::main_unit::FAMILY, 0x0084_19f0, crate::main_unit::operations::bgs_reconstruct_cell_blocks_map_constructor(e, crate::word_as(Ptr::<()>::new(block)), crate::word_as(0u8)); words Ptr::<()>::new(block), 0u8).addr()
}
fn make_sub_blocks_map(e: &mut Engine, block: u32) -> u32 {
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_16c0,
        crate::main_unit::operations::bgs_reconstruct_cell_sub_blocks_map_construct(
            e,
            crate::word_as(Ptr::<()>::new(block))
        )
    )
    .addr()
}
fn make_world_spaces_map(e: &mut Engine, block: u32) -> u32 {
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_1ea0,
        crate::main_unit::operations::bgs_reconstruct_world_spaces_map_construct(
            e,
            crate::word_as(Ptr::<()>::new(block))
        )
    )
    .addr()
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0082_d280, fallout_audio_resolve_sound_name(u32, u32, Ptr, Ptr) -> bool),
        entry!(
            0x0082_d400,
            fallout_audio_apply_settings_from_master_file(Ptr, Ptr<TESSound>, Ptr) -> u32
        ),
        entry!(0x0082_d740, sound_loop_points(u32, Ptr, Ptr) -> bool),
        entry!(0x0082_d7c0, fallout_audio_update_region_sounds()),
        entry!(0x0082_eae0, set_audio_space(u32)),
        entry!(0x0082_eb70, fallout_audio_clear_acoustic_space(u32)),
        entry!(0x0082_eca0, in_hearing_range(u32, f32, f32, f32, f32) -> bool),
        entry!(0x0082_ed80, fallout_audio_mysterious_stranger_appears()),
        entry!(0x0082_ee10, play_stranger_cue()),
        entry!(0x0082_f3c0, read_stream_bytes(Ptr, u32, u32, u32, Ptr) -> u32),
        entry!(0x0082_f570, stream_length(Ptr, Ptr) -> u64),
        entry!(0x0083_1eb0, invoke_stream_operation(Ptr, u32, u32) -> u32),
        entry!(0x0083_1ee0, forward_stream_slot_four(Ptr) -> u32),
        entry!(0x0083_1f10, forward_stream_slot_eight(Ptr) -> u32),
        entry!(0x0083_74e0, store_table_entry(u32, u32)),
        entry!(
            0x0083_7520,
            enter_and_leave_table_scope(u32, u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x0084_1460, interior_cell_map(Ptr, u32, u32, u32, u32)),
        entry!(
            0x0084_1580,
            exterior_cell_map(Ptr, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x0084_1660, any_form_flags(Ptr, u32) -> bool),
        entry!(0x0084_17e0, interior_subblock_map(Ptr, u32, u32, u32, u32)),
        entry!(
            0x0084_18b0,
            exterior_subblock_map(Ptr, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x0084_1990, any_cell_flags(Ptr, u32) -> bool),
        entry!(
            0x0084_1b20,
            bgs_reconstruct_cell_blocks_map_add_cell_form(Ptr, u32, u32, u32, u32)
        ),
        entry!(
            0x0084_1ca0,
            bgs_reconstruct_cell_blocks_map_add_cell_form_ov2(Ptr, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x0084_1e20, file_has_flags(Ptr, u32) -> bool),
        entry!(
            0x0084_1fc0,
            bgs_reconstruct_world_spaces_map_add_cell_form(Ptr, u32, u32, u32, u32)
        ),
        entry!(
            0x0084_20a0,
            bgs_reconstruct_world_spaces_map_add_cell_form_ov2(Ptr, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x0084_21f0, destroy_forms_in_file(Ptr)),
        entry!(
            0x0084_2310,
            bgs_reconstruct_forms_in_file_map_add_form(Ptr, u32, u32)
        ),
        entry!(
            0x0084_2600,
            bgs_reconstruct_forms_in_file_map_add_cell_form(Ptr, u32, u32, u32, u32)
        ),
        entry!(
            0x0084_2730,
            bgs_reconstruct_forms_in_file_map_add_cell_form_ov2(Ptr, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x0084_27f0,
            bgs_reconstruct_forms_in_file_map_reconstruct_forms(Ptr, u32, u32)
        ),
        entry!(0x0084_31c0, insert_form_entry(Ptr, u32, u32) -> u32),
        entry!(0x0084_3330, form_entry_at(Ptr, u32) -> u32),
        entry!(0x0084_35a0, delete_file_maps(Ptr)),
        entry!(
            0x0084_3630,
            bgs_reconstruct_forms_in_all_files_map_add_form(Ptr, u32, u32)
        ),
        entry!(
            0x0084_3750,
            bgs_reconstruct_forms_in_all_files_map_add_reference(Ptr, u32, u32, u32)
        ),
        entry!(
            0x0084_38b0,
            bgs_reconstruct_forms_in_all_files_map_add_reference_ov2(Ptr, u32, u32, u32, u32, u32)
        ),
        entry!(0x0084_39e0, reconstruct_all_files(Ptr)),
        entry!(0x0084_3c10, set_reconstruction_flag(Ptr, bool)),
        entry!(0x0084_3c90, finish_form_entry(Ptr, u32)),
        entry!(0x0084_4ae0, resize_form_array(Ptr, u32, u8)),
        entry!(0x0084_4f00, construct_scrap_array(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0086_6ff0, bgs_movie_player_create()),
        entry!(0x0086_71a0, bgs_movie_player_mute_audio(Ptr)),
        entry!(0x0086_72f0, bgs_movie_player_get_screen_width(Ptr) -> u32),
        entry!(0x0086_7340, bgs_movie_player_get_screen_height(Ptr) -> u32),
        entry!(0x0086_7390, movie_screen_size(Ptr) -> u32),
        entry!(0x0087_a330, int_seen_data_save_game(Ptr<IntSeenData>, u8)),
        entry!(0x0087_a3e0, int_seen_data_load_game(Ptr<IntSeenData>, u32)),
        entry!(
            0x0087_a4e0,
            int_seen_data_save_game_ov2(Ptr<IntSeenData>, u32)
        ),
        entry!(
            0x0087_a570,
            int_seen_data_load_game_ov2(Ptr<IntSeenData>, u32)
        ),
    ]
}
