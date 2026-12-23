use crate::crt::{low_byte, low_half};
use crate::native::to_float;
use engine_core::prelude::*;
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

const SECTION_NAME_TABLE: u32 = 0x0119_9a50;
const INVALID_ACTION_LOG: u32 = 0x005b_5e40;

const ANIM_NAME_TABLE: u32 = 0x0119_77d8;
const ANIM_LOOP_TABLE: u32 = 0x0119_77e0;
const ANIM_CATEGORY_TABLE: u32 = 0x0119_77e4;
const ANIM_SECTION_TABLE: u32 = 0x0119_77e8;
const SECTION_OVERRIDE_TABLE: u32 = 0x0119_9ad4;
const ENUM_NAME_TABLE: u32 = 0x0119_9b50;
const NOTE_SPECIAL_PREFIX: u32 = 0x011a_8244;
const NOTE_FRAME_SCALE: u32 = 0x0101_db88;

fn anim_prefix(e: &mut Engine, text: u32, prefix: u32) -> bool {
    let length = typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(prefix))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_7ec0,
        crate::crt::string::strnicmp(
            e,
            crate::word_as(text),
            crate::word_as(prefix),
            crate::word_as(length)
        )
    )
    .into_ret()
    .i32()
        == 0
}

fn anim_bad_note(e: &mut Engine, note: u32, time: f32, filename: Ptr) {
    let line_end = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b9d0,
        crate::dispatch::forward::modelloader_forward_strchr(
            e,
            crate::word_as(note),
            crate::word_as(13u32)
        )
    )
    .addr();
    if line_end != 0 {
        e.mem.set_u8(line_end, 0);
    }
    anim_bad_note_truncated(e, note, time, filename);
    if line_end != 0 {
        e.mem.set_u8(line_end, 13);
    }
}

fn anim_bad_note_truncated(e: &mut Engine, note: u32, time: f32, filename: Ptr) {
    let scale = e.global::<f64>(NOTE_FRAME_SCALE);
    let frame_time = (x87_step(f64::from(time)) * scale).single();
    // The conversion helper takes the float in one stack word; the filename
    // pushed before it remains on the stack for the subsequent log call.
    let frame = typed_call!(
        crate::crt::FAMILY,
        0x0040_6d90,
        crate::crt::game_wrappers::round_to_int(e, crate::word_as(frame_time))
    )
    .into_ret()
    .u32();
    e.call(
        INVALID_ACTION_LOG,
        &args![0x0104_8748u32, note, frame, filename],
    );
}

fn anim_split_field(e: &mut Engine, text: u32) -> u32 {
    let comma = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b9d0,
        crate::dispatch::forward::modelloader_forward_strchr(
            e,
            crate::word_as(text),
            crate::word_as(44u32)
        )
    )
    .addr();
    let separator = if comma == 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b9d0,
            crate::dispatch::forward::modelloader_forward_strchr(
                e,
                crate::word_as(text),
                crate::word_as(32u32)
            )
        )
        .addr()
    } else {
        comma
    };
    if separator == 0 {
        0
    } else {
        e.mem.set_u8(separator, 0);
        separator.wrapping_add(1)
    }
}

#[allow(clippy::too_many_arguments)]
fn anim_sound_or_enum(
    e: &mut Engine,
    group: Ptr,
    note: u32,
    line_base: u32,
    key_index: u32,
    time: f32,
    filename: Ptr,
    is_enum: bool,
    frame: u32,
) -> bool {
    if group.is_null() {
        return false;
    }
    let line_end = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b9d0,
        crate::dispatch::forward::modelloader_forward_strchr(
            e,
            crate::word_as(note),
            crate::word_as(13u32)
        )
    )
    .addr();
    if line_end != 0 {
        e.mem.set_u8(line_end, 0);
    }
    let prefix = if is_enum { 0x0104_877c } else { 0x0102_38a8 };
    let value_start = note.wrapping_add(
        typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(prefix))
        )
        .into_ret()
        .u32(),
    );
    let value_buffer = frame.wrapping_add(0x350);
    typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(value_buffer),
            crate::word_as(0x104u32),
            crate::word_as(value_start)
        )
    );
    let mut second = anim_split_field(e, value_buffer);
    while second != 0 && e.mem.u8(second) == b' ' {
        second = second.wrapping_add(1);
    }
    let third = if second != 0 {
        anim_split_field(e, second)
    } else {
        0
    };
    let mut bad = false;
    if is_enum {
        let mut enum_index = 0u32;
        while enum_index < 0x1f {
            let name = e.mem.u32(ENUM_NAME_TABLE + enum_index * 4);
            if e.call(0x0040_4dc0, &args![name, value_buffer]).i32() == 0 {
                break;
            }
            enum_index += 1;
        }
        if enum_index == 0x1f {
            bad = true;
        } else {
            let index = typed_call!(
                crate::ai::FAMILY,
                0x005f_36f0,
                crate::ai::movement::word_at_34(e, crate::word_as(group))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::animation::FAMILY,
                0x005f_2820,
                crate::animation::anim_group::set_note_count(
                    e,
                    crate::word_as(group),
                    crate::word_as(index.wrapping_add(1))
                )
            );
            typed_call!(
                crate::animation::FAMILY,
                0x005f_29f0,
                crate::animation::anim_group::set_note_time(
                    e,
                    crate::word_as(group),
                    crate::word_as(index),
                    crate::word_as(time)
                )
            );
            let packed = note.wrapping_sub(line_base).wrapping_shl(8) | key_index;
            typed_call!(
                crate::animation::FAMILY,
                0x005f_2a70,
                crate::animation::anim_group::set_note_priority_weight(
                    e,
                    crate::word_as(group),
                    crate::word_as(index),
                    crate::word_as(low_byte(enum_index)),
                    crate::word_as(packed)
                )
            );
        }
    } else {
        let handler = e.global::<u32>(0x011c_3f2c);
        let sound = typed_call!(
            crate::forms::FAMILY,
            0x0046_16c0,
            crate::forms::methods::tes_data_handler_get_sound_ov2(
                e,
                crate::word_as(handler),
                crate::word_as(value_buffer)
            )
        )
        .addr();
        if sound == 0 {
            bad = true;
        } else {
            let audio_value = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
            let audio = typed_call!(
                crate::game_update::FAMILY,
                0x0045_3a70,
                crate::game_update::readers::audio(e)
            )
            .into_ret()
            .u32();
            engine_core::typed_call!(
                crate::audio::FAMILY,
                0x00ad_8050,
                crate::audio::bsaudio::bs_audio_precache_ov2(
                    e,
                    crate::word_as(audio),
                    crate::word_as(audio_value),
                    crate::word_as(0u32)
                )
            );
            let index = typed_call!(
                crate::ai::FAMILY,
                0x005f_36f0,
                crate::ai::movement::word_at_34(e, crate::word_as(group))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::animation::FAMILY,
                0x005f_2820,
                crate::animation::anim_group::set_note_count(
                    e,
                    crate::word_as(group),
                    crate::word_as(index.wrapping_add(1))
                )
            );
            typed_call!(
                crate::animation::FAMILY,
                0x005f_29f0,
                crate::animation::anim_group::set_note_time(
                    e,
                    crate::word_as(group),
                    crate::word_as(index),
                    crate::word_as(time)
                )
            );
            typed_call!(
                crate::animation::FAMILY,
                0x005f_2a30,
                crate::animation::anim_group::set_note_word(
                    e,
                    crate::word_as(group),
                    crate::word_as(index),
                    crate::word_as(sound)
                )
            );
            if second != 0 && e.mem.u8(second) != 0 {
                let number = to_float(
                    typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_a573,
                        crate::crt::str2::atof(e, crate::word_as(second))
                    )
                    .into_ret()
                    .f64(),
                );
                typed_call!(
                    crate::animation::FAMILY,
                    0x005f_2ac0,
                    crate::animation::anim_group::set_note_priority(
                        e,
                        crate::word_as(group),
                        crate::word_as(index),
                        crate::word_as(number)
                    )
                );
            }
            if third != 0 {
                let number = to_float(
                    typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_a573,
                        crate::crt::str2::atof(e, crate::word_as(third))
                    )
                    .into_ret()
                    .f64(),
                );
                typed_call!(
                    crate::animation::FAMILY,
                    0x005f_2b20,
                    crate::animation::anim_group::set_note_weight(
                        e,
                        crate::word_as(group),
                        crate::word_as(index),
                        crate::word_as(number.to_bits())
                    )
                );
            }
        }
    }
    if bad {
        anim_bad_note_truncated(e, note, time, filename);
    }
    if line_end != 0 {
        e.mem.set_u8(line_end, 13);
    }
    bad
}

fn anim_read_number_tag(e: &mut Engine, group: Ptr, text: u32) -> bool {
    for (prefix, length, target) in [
        (0x0104_87b0u32, 8u32, 0x007f_7c90u32),
        (0x0104_87a4, 9, 0x005f_4b90),
        (0x0104_879c, 6, 0x005f_4b70),
        (0x0104_8794, 6, 0x008b_f4e0),
    ] {
        if typed_call!(
            crate::crt::FAMILY,
            0x00ec_7ec0,
            crate::crt::string::strnicmp(
                e,
                crate::word_as(text),
                crate::word_as(prefix),
                crate::word_as(length)
            )
        )
        .into_ret()
        .i32()
            == 0
        {
            let mut number = text.wrapping_add(length);
            if e.mem.u8(number) == b' ' {
                number = number.wrapping_add(1);
            }
            // The whole word, as the exe pushes it (the frame setters read its low byte).
            let value = typed_call!(
                crate::crt::FAMILY,
                0x00ec_a6d3,
                crate::crt::str2::atol(e, crate::word_as(number))
            )
            .into_ret()
            .u32();
            crate::call_one_of!(e, target, (group, value); (crate::animation::FAMILY, 0x005f_4b70, crate::animation::anim_group::set_blend_frames), (crate::animation::FAMILY, 0x005f_4b90, crate::animation::anim_group::set_blend_out_frames), (crate::interface::FAMILY, 0x007f_7c90, crate::interface::fields::write_u8_at_2a), (crate::ai::FAMILY, 0x008b_f4e0, crate::ai::actor_p7::set_byte_2c));
            return true;
        }
    }
    false
}

fn anim_parent_note(e: &mut Engine, group: Ptr, note_string: u32) {
    let inspected = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b1b0,
        crate::dispatch::forward::modelloader_forward(e, crate::word_as(note_string))
    )
    .into_ret()
    .u32();
    let offset = if e.mem.u8(inspected + 4) == b' ' {
        5
    } else {
        4
    };
    let value = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b1b0,
        crate::dispatch::forward::modelloader_forward(e, crate::word_as(note_string))
    )
    .into_ret()
    .u32()
    .wrapping_add(offset);
    typed_call!(
        crate::animation::FAMILY,
        0x005f_4bb0,
        crate::animation::anim_group::set_parent_name(
            e,
            crate::word_as(group),
            crate::word_as(value)
        )
    );
}

fn anim_time_section(e: &Engine, group_type: u32, section: u32) -> u32 {
    e.mem
        .u32(ANIM_SECTION_TABLE + group_type * 0x24 + section * 4)
}

#[allow(clippy::too_many_arguments)]
fn anim_timing_note(
    e: &mut Engine,
    sequence: Ptr,
    filename: Ptr,
    note: u32,
    time: f32,
    move_type: u32,
    weapon: u32,
    prefixed: u8,
    group: &mut Ptr,
    cached_type: &mut u32,
    section: &mut u32,
) -> (bool, bool) {
    let mut ty = 0u32;
    while ty < 0xf5 {
        if *cached_type != 0xff {
            ty = *cached_type;
        }
        let type_name = e.mem.u32(ANIM_NAME_TABLE + ty * 0x24);
        let name = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_3f40,
            crate::extra_data::records::plane_center(e, crate::word_as(sequence))
        )
        .into_ret()
        .u32();
        let text = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b1b0,
            crate::dispatch::forward::modelloader_forward(e, crate::word_as(name))
        )
        .into_ret()
        .u32();
        if e.call(0x0040_4dc0, &args![text, type_name]).i32() == 0 {
            *cached_type = ty;
            let mut section_id = anim_time_section(e, ty, *section);
            if section_id == u32::MAX {
                return (false, false);
            }
            let category = e.mem.u32(ANIM_CATEGORY_TABLE + ty * 0x24);
            if (ty == 2 && *section == 1) || (category == 5 && *section == 2) {
                let override_name = e.mem.u32(SECTION_OVERRIDE_TABLE + category * 4);
                if anim_prefix(e, note, override_name) {
                    section_id = 3;
                    *section = 3;
                }
            }
            let expected = e
                .mem
                .u32(SECTION_NAME_TABLE + section_id * 0x2c + category * 4);
            if anim_prefix(e, note, expected) {
                if group.is_null() {
                    let allocated = typed_call!(
                        crate::crt::FAMILY,
                        0x00aa_13e0,
                        crate::crt::ni_file::allocate(e, crate::word_as(0x3cu32))
                    )
                    .into_ret()
                    .u32();
                    if allocated != 0 {
                        let group_id = if ty == 2 {
                            ty
                        } else {
                            typed_call!(
                                crate::animation::FAMILY,
                                0x005f_2370,
                                crate::animation::anim_group::pack(
                                    e,
                                    crate::word_as(move_type),
                                    crate::word_as(low_half(weapon)),
                                    crate::word_as(ty),
                                    crate::word_as(prefixed)
                                )
                            )
                            .into_ret()
                            .u32()
                        };
                        *group = Ptr::new(
                            typed_call!(
                                crate::animation::FAMILY,
                                0x005f_21c0,
                                crate::animation::anim_group::construct(
                                    e,
                                    crate::word_as(allocated),
                                    crate::word_as(low_half(group_id))
                                )
                            )
                            .addr(),
                        );
                    }
                }
                if time > -1.0 {
                    typed_call!(
                        crate::animation::FAMILY,
                        0x005f_3740,
                        crate::animation::anim_group::set_time(
                            e,
                            crate::word_as(*group),
                            crate::word_as(section_id),
                            crate::word_as(time)
                        )
                    );
                }
                let not_looping = typed_call!(
                    crate::forms::FAMILY,
                    0x0059_bb30,
                    crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                        e,
                        crate::word_as(sequence)
                    )
                )
                .into_ret()
                .bool();
                if category == 1 && not_looping {
                    if e.mem.u32(ANIM_LOOP_TABLE + ty * 0x24) != 1 {
                        e.call(INVALID_ACTION_LOG, &args![0x0104_8718u32, filename]);
                        *section += 1;
                        return (false, true);
                    }
                } else if category != 1 && !not_looping {
                    e.call(INVALID_ACTION_LOG, &args![0x0104_86e4u32, filename]);
                    *section += 1;
                    return (false, true);
                }
                *section += 1;
                return (false, false);
            }
            let next = anim_time_section(e, ty, *section);
            if *section == 5 || next == u32::MAX {
                anim_bad_note(e, note, time, filename);
                return (false, true);
            }
            return (false, false);
        }
        if ty == *cached_type {
            break;
        }
        ty += 1;
    }
    if ty == 0xf5 {
        let name = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_3f40,
            crate::extra_data::records::plane_center(e, crate::word_as(sequence))
        )
        .into_ret()
        .u32();
        let text = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b1b0,
            crate::dispatch::forward::modelloader_forward(e, crate::word_as(name))
        )
        .into_ret()
        .u32();
        e.call(INVALID_ACTION_LOG, &args![0x0104_86a0u32, text, filename]);
        return (true, true);
    }
    (false, false)
}

fn anim_validate(e: &mut Engine, group: Ptr, sequence: Ptr, filename: Ptr) -> bool {
    typed_call!(
        crate::animation::FAMILY,
        0x005f_4d00,
        crate::animation::anim_group::fill_priorities(
            e,
            crate::word_as(group),
            crate::word_as(sequence)
        )
    );
    let ty = typed_call!(
        crate::animation::FAMILY,
        0x005f_2420,
        crate::animation::anim_group::kind(e, crate::word_as(group))
    )
    .into_ret()
    .u32();
    let category = e.mem.u32(ANIM_CATEGORY_TABLE + ty * 0x24);
    let mut last = 1u32;
    match category {
        2 => {
            let one = typed_call!(
                crate::animation::FAMILY,
                0x005f_3780,
                crate::animation::anim_group::time_at(
                    e,
                    crate::word_as(group),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .f64();
            let zero = typed_call!(
                crate::animation::FAMILY,
                0x005f_3780,
                crate::animation::anim_group::time_at(
                    e,
                    crate::word_as(group),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .f64();
            if one < zero {
                // 005f49ea asks again.
                let zero = typed_call!(
                    crate::animation::FAMILY,
                    0x005f_3780,
                    crate::animation::anim_group::time_at(
                        e,
                        crate::word_as(group),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .f64();
                typed_call!(
                    crate::animation::FAMILY,
                    0x005f_3740,
                    crate::animation::anim_group::set_time(
                        e,
                        crate::word_as(group),
                        crate::word_as(1u32),
                        crate::word_as(to_float(zero))
                    )
                );
            }
            let two = typed_call!(
                crate::animation::FAMILY,
                0x005f_3780,
                crate::animation::anim_group::time_at(
                    e,
                    crate::word_as(group),
                    crate::word_as(2u32)
                )
            )
            .into_ret()
            .f64();
            let one = typed_call!(
                crate::animation::FAMILY,
                0x005f_3780,
                crate::animation::anim_group::time_at(
                    e,
                    crate::word_as(group),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .f64();
            // 005f4a1f TEST AH,0x1: the time at 2 moves when it is not above the time at 1.
            if two <= one {
                let three = typed_call!(
                    crate::animation::FAMILY,
                    0x005f_3780,
                    crate::animation::anim_group::time_at(
                        e,
                        crate::word_as(group),
                        crate::word_as(3u32)
                    )
                )
                .into_ret()
                .f64();
                typed_call!(
                    crate::animation::FAMILY,
                    0x005f_3740,
                    crate::animation::anim_group::set_time(
                        e,
                        crate::word_as(group),
                        crate::word_as(2u32),
                        crate::word_as(to_float(three))
                    )
                );
            }
            last = 3;
        }
        3 | 4 => last = 2,
        5 => {
            let two = typed_call!(
                crate::animation::FAMILY,
                0x005f_3780,
                crate::animation::anim_group::time_at(
                    e,
                    crate::word_as(group),
                    crate::word_as(2u32)
                )
            )
            .into_ret()
            .f64();
            let one = typed_call!(
                crate::animation::FAMILY,
                0x005f_3780,
                crate::animation::anim_group::time_at(
                    e,
                    crate::word_as(group),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .f64();
            if two < one {
                // 005f497e asks again.
                let one = typed_call!(
                    crate::animation::FAMILY,
                    0x005f_3780,
                    crate::animation::anim_group::time_at(
                        e,
                        crate::word_as(group),
                        crate::word_as(1u32)
                    )
                )
                .into_ret()
                .f64();
                typed_call!(
                    crate::animation::FAMILY,
                    0x005f_3740,
                    crate::animation::anim_group::set_time(
                        e,
                        crate::word_as(group),
                        crate::word_as(2u32),
                        crate::word_as(to_float(one))
                    )
                );
            }
            last = 4;
        }
        6 | 10 => last = 2,
        7 => last = 4,
        8 | 9 => last = 3,
        _ => {}
    }
    let end = typed_call!(
        crate::animation::FAMILY,
        0x005f_3780,
        crate::animation::anim_group::time_at(e, crate::word_as(group), crate::word_as(last))
    )
    .into_ret()
    .f64();
    let start = typed_call!(
        crate::animation::FAMILY,
        0x005f_3780,
        crate::animation::anim_group::time_at(e, crate::word_as(group), crate::word_as(0u32))
    )
    .into_ret()
    .f64();
    let mut bad = false;
    if end <= start {
        let current_type = typed_call!(
            crate::animation::FAMILY,
            0x005f_2420,
            crate::animation::anim_group::kind(e, crate::word_as(group))
        )
        .into_ret()
        .u32();
        let name = e.mem.u32(ANIM_NAME_TABLE + current_type * 0x24);
        e.call(INVALID_ACTION_LOG, &args![0x0104_8658u32, name, filename]);
        bad = true;
    }
    let blend = e.mem.u8(group.addr() + 0x29);
    let blend_in = e.mem.u8(group.addr() + 0x2a);
    let blend_out = e.mem.u8(group.addr() + 0x2b);
    if blend != 0 && (blend_in != 0 || blend_out != 0) {
        let current_type = typed_call!(
            crate::animation::FAMILY,
            0x005f_2420,
            crate::animation::anim_group::kind(e, crate::word_as(group))
        )
        .into_ret()
        .u32();
        let name = e.mem.u32(ANIM_NAME_TABLE + current_type * 0x24);
        e.call(
            INVALID_ACTION_LOG,
            &args![0x0104_8600u32, name, filename, blend, blend_in, blend_out],
        );
        bad = true;
    }
    bad
}

// Typed from 005f3a20
/// `TESAnimGroup::LoadAnimGroup`.
pub fn fn_005f3a20(e: &mut Engine, sequence: Ptr, filename: Ptr) -> Ptr {
    e.with_stack(0x500, |e, frame| {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_6e30,
            crate::crt::unplaced_b_g5::strrchr(
                e,
                crate::word_as(filename),
                crate::word_as(0x5cu32)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_b2b0,
            crate::cell_refs::methods::message_handler_inc_disable_warning_count(
                e,
                crate::word_as(1u32)
            )
        );
        let model = typed_call!(
            crate::pathing::FAMILY,
            0x006c_9900,
            crate::pathing::search::at_5c(e, crate::word_as(sequence))
        )
        .into_ret()
        .u32();
        let model_name = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b1b0,
            crate::dispatch::forward::modelloader_forward(e, crate::word_as(model))
        )
        .into_ret()
        .u32();
        let non_accum_name = frame.addr();
        e.call(
            0x0040_6d00,
            &args![non_accum_name, 0x40u32, 0x0104_884cu32, model_name],
        );
        let mut model_index = u32::MAX;
        let mut non_accum_index = u32::MAX;
        let object_name = frame.addr() + 0x80;
        let mut index = 0u32;
        loop {
            let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sequence));
            if index >= count {
                break;
            }
            typed_call!(
                crate::animation::FAMILY,
                0x00a3_07c0,
                crate::animation::controller_sequence::ni_controller_sequence_get_object_name_at(
                    e,
                    crate::word_as(sequence),
                    crate::word_as(index),
                    crate::word_as(object_name)
                )
            );
            if e.mem.u8(object_name) == 0 {
                let name = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_3f40,
                    crate::extra_data::records::plane_center(e, crate::word_as(sequence))
                )
                .into_ret()
                .u32();
                let text = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b1b0,
                    crate::dispatch::forward::modelloader_forward(e, crate::word_as(name))
                )
                .into_ret()
                .u32();
                e.call(INVALID_ACTION_LOG, &args![0x0104_881cu32, index, text]);
            } else if e.call(0x0040_4dc0, &args![model_name, object_name]).i32() == 0 {
                model_index = index;
            } else if e
                .call(0x0040_4dc0, &args![non_accum_name, object_name])
                .i32()
                == 0
            {
                non_accum_index = index;
            }
            if model_index != u32::MAX && non_accum_index != u32::MAX {
                let priority = low_byte(
                    typed_call!(
                        crate::animation::FAMILY,
                        0x005f_4c00,
                        crate::animation::anim_group::item_priority(
                            e,
                            crate::word_as(sequence),
                            crate::word_as(model_index)
                        )
                    )
                    .into_ret()
                    .u32(),
                );
                typed_call!(
                    crate::animation::FAMILY,
                    0x005f_4bd0,
                    crate::animation::anim_group::set_item_priority(
                        e,
                        crate::word_as(sequence),
                        crate::word_as(non_accum_index),
                        crate::word_as(priority)
                    )
                );
                break;
            }
            index += 1;
        }
        let out_move = frame.addr() + 0x190;
        let out_weapon = out_move + 4;
        let out_prefixed = out_move + 8;
        typed_call!(
            crate::animation::FAMILY,
            0x005f_38d0,
            crate::animation::anim_group::parse_file_name(
                e,
                crate::word_as(filename),
                crate::word_as(out_move),
                crate::word_as(out_weapon),
                crate::word_as(out_prefixed)
            )
        );
        let mut group = Ptr::NULL;
        let mut bad = false;
        if !sequence.is_null()
            && typed_call!(
                crate::interface::FAMILY,
                0x0070_0300,
                crate::interface::interface_ranges::fn_00700300(e, crate::word_as(sequence))
            )
            .into_ret()
            .u32()
                != 0
        {
            let note_out = frame.addr() + 0x1a0;
            let notes = typed_call!(
                crate::interface::FAMILY,
                0x0070_0300,
                crate::interface::interface_ranges::fn_00700300(e, crate::word_as(sequence))
            )
            .into_ret()
            .u32();
            let note_keys = typed_call!(
                crate::animation::FAMILY,
                0x0049_5f30,
                crate::animation::anim_object::text_key_entries(
                    e,
                    crate::word_as(notes),
                    crate::word_as(note_out)
                )
            )
            .into_ret()
            .u32();
            let note_count = e.mem.u32(note_out);
            let mut cached_type = 0xffu32;
            let mut section = 0u32;
            let mut stop_notes = false;
            for key_index in 0..note_count {
                let key = note_keys + key_index * 8;
                let handle = engine_core::typed_call!(
                    engine_core::typed::shared::FAMILY,
                    0x0071_7e50,
                    engine_core::typed::shared::address_plus_4(e, key)
                );
                let note_string = frame.addr() + 0x1b0;
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_af40,
                    crate::forms::lifecycle::tesmodeltextureswap_initialize(
                        e,
                        crate::word_as(note_string),
                        crate::word_as(handle)
                    )
                );
                let time = to_float(
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006a_7f50,
                        crate::pathing::search::first_float(e, crate::word_as(key))
                    )
                    .into_ret()
                    .f64(),
                );
                if !typed_call!(
                    crate::forms::FAMILY,
                    0x0048_af70,
                    crate::forms::methods::tesmodeltextureswap_get_bool(
                        e,
                        crate::word_as(note_string)
                    )
                )
                .into_ret()
                .bool()
                {
                    let name = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_3f40,
                        crate::extra_data::records::plane_center(e, crate::word_as(sequence))
                    )
                    .into_ret()
                    .u32();
                    let text = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0043_b1b0,
                        crate::dispatch::forward::modelloader_forward(e, crate::word_as(name))
                    )
                    .into_ret()
                    .u32();
                    e.call(
                        INVALID_ACTION_LOG,
                        &args![0x0104_87c8u32, f64::from(time), text, filename],
                    );
                    bad = true;
                } else {
                    let compare_source = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0043_b1b0,
                        crate::dispatch::forward::modelloader_forward(
                            e,
                            crate::word_as(note_string)
                        )
                    )
                    .into_ret()
                    .u32();
                    // 005f3c8c-005f3c9f: the parent prefix (010487bc) is compared with the
                    // constant length 4 (PUSH 0x4); no strlen call is made for it.
                    if typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_7ec0,
                        crate::crt::string::strnicmp(
                            e,
                            crate::word_as(compare_source),
                            crate::word_as(0x0104_87bcu32),
                            crate::word_as(4u32)
                        )
                    )
                    .into_ret()
                    .i32()
                        == 0
                    {
                        anim_parent_note(e, group, note_string);
                    } else {
                        let source = typed_call!(
                            crate::dispatch::FAMILY,
                            0x0043_b1b0,
                            crate::dispatch::forward::modelloader_forward(
                                e,
                                crate::word_as(note_string)
                            )
                        )
                        .into_ret()
                        .u32();
                        let copied = frame.addr() + 0x1c0;
                        typed_call!(
                            crate::crt::FAMILY,
                            0x0040_6d30,
                            crate::crt::game_wrappers::strcpy_s(
                                e,
                                crate::word_as(copied),
                                crate::word_as(0x104u32),
                                crate::word_as(source)
                            )
                        );
                        let mut note = copied;
                        while note != 0
                            && typed_call!(
                                crate::forms::FAMILY,
                                0x0044_a670,
                                crate::forms::debug_string::text_length(e, crate::word_as(note))
                            )
                            .into_ret()
                            .u32()
                                != 0
                        {
                            // 005f3d59-005f3d6d: a leading CR skips to the next
                            // line, and the result reaches the _strnicmp at
                            // 005f3d90 unchecked, a null pointer included. A null
                            // there (a CR with no line feed after it) ends the
                            // process: 00ec7ec0 reports it through 00ec7c30, and
                            // with no handler installed that goes to
                            // __invoke_watson (00ec7b08).
                            if e.mem.u8(note) == 13 {
                                note = typed_call!(
                                    crate::animation::FAMILY,
                                    0x005f_3870,
                                    crate::animation::anim_group::next_line(
                                        e,
                                        crate::word_as(note)
                                    )
                                )
                                .addr();
                            }
                            let special = e.global::<u32>(NOTE_SPECIAL_PREFIX);
                            if anim_prefix(e, note, special) {
                                if !typed_call!(
                                    crate::ai::FAMILY,
                                    0x0097_4d90,
                                    crate::ai::movement::byte_at_28(e, crate::word_as(group))
                                )
                                .into_ret()
                                .bool()
                                {
                                    typed_call!(
                                        crate::game_update::FAMILY,
                                        0x0092_9260,
                                        crate::game_update::cell_frame::terrain_set_flag(
                                            e,
                                            crate::word_as(group),
                                            crate::word_as(e.mem.u8(note + 2))
                                        )
                                    );
                                }
                            } else if !anim_read_number_tag(e, group, note) {
                                let is_sound = anim_prefix(e, note, 0x0104_878c);
                                if is_sound || anim_prefix(e, note, 0x0104_8784) {
                                    // 005f3fb2 asks for the prefix again.
                                    let is_enum = anim_prefix(e, note, 0x0104_8784);
                                    bad |= anim_sound_or_enum(
                                        e,
                                        group,
                                        note,
                                        copied,
                                        key_index,
                                        time,
                                        filename,
                                        is_enum,
                                        frame.addr(),
                                    );
                                } else {
                                    let (stop, note_bad) = anim_timing_note(
                                        e,
                                        sequence,
                                        filename,
                                        note,
                                        time,
                                        e.mem.u32(out_move),
                                        e.mem.u32(out_weapon),
                                        e.mem.u8(out_prefixed),
                                        &mut group,
                                        &mut cached_type,
                                        &mut section,
                                    );
                                    bad |= note_bad;
                                    if stop {
                                        stop_notes = true;
                                        break;
                                    }
                                }
                            }
                            // 005f4881 CMP [EBP-0x3b8],0 / JZ 005f489f: only a
                            // non-null note advances to the next line.
                            if note != 0 {
                                note = typed_call!(
                                    crate::animation::FAMILY,
                                    0x005f_3870,
                                    crate::animation::anim_group::next_line(
                                        e,
                                        crate::word_as(note)
                                    )
                                )
                                .addr();
                            }
                        }
                    }
                }
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_81b0,
                    crate::cell_refs::operations::fixed_string_destruct(
                        e,
                        crate::word_as(note_string)
                    )
                );
                if stop_notes {
                    break;
                }
            }
            if !group.is_null() {
                bad |= anim_validate(e, group, sequence, filename);
            }
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_b2b0,
            crate::cell_refs::methods::message_handler_inc_disable_warning_count(
                e,
                crate::word_as(0u32)
            )
        );
        if bad {
            let path = typed_call!(
                crate::dispatch::FAMILY,
                0x00c3_bb80,
                crate::dispatch::answers::handler_path(e)
            )
            .into_ret()
            .u32();
            e.call(INVALID_ACTION_LOG, &args![0x0104_85c8u32, path]);
        }
        group
    })
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x005f_3a20, fn_005f3a20(Ptr, Ptr) -> Ptr)]
}
