use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};
/// `"*.wav"`.
const WAV_PATTERN: u32 = 0x0104_51c4;
/// `"*.ogg"`.
const OGG_PATTERN: u32 = 0x0104_51bc;
/// `fn_005e3630`'s ten remembered name hashes (`int[10]`).
const RECENT_HASHES: u32 = 0x011c_af04;
/// The choice remembered with each hash (`char[10]`).
const RECENT_CHOICES: u32 = 0x011c_af2c;
/// The slot the next hash is written to (`char`).
const RECENT_SLOT: u32 = 0x011c_af36;

// Typed from 005e3630
/// Picks a random sound file of a directory, another one than last time. The path becomes the file's.
pub fn fn_005e3630(e: &mut Engine, path: Ptr) -> u8 {
    e.with_stack(0x318, |e, locals| {
        let wav = locals.addr();
        let base = locals.addr() + 0x108;
        let ogg = locals.addr() + 0x210;
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(wav),
                crate::word_as(0x104u32),
                crate::word_as(path)
            )
        );
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(base),
                crate::word_as(0x104u32),
                crate::word_as(path)
            )
        );
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(wav),
                crate::word_as(0x104u32),
                crate::word_as(WAV_PATTERN)
            )
        );
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(ogg),
                crate::word_as(0x104u32),
                crate::word_as(path)
            )
        );
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(ogg),
                crate::word_as(0x104u32),
                crate::word_as(OGG_PATTERN)
            )
        );
        if typed_call!(
            crate::forms::FAMILY,
            0x005e_39a0,
            crate::forms::run_005e::use_file_lists(e)
        )
        .into_ret()
        .u8()
            == 0
        {
            let found = typed_call!(
                crate::archives::FAMILY,
                0x00af_7400,
                crate::archives::file_queries::random_file_in_directory(
                    e,
                    crate::word_as(wav),
                    crate::word_as(base),
                    crate::word_as(8u32)
                )
            )
            .into_ret()
            .u8();
            if found != 0 {
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(path),
                        crate::word_as(0x104u32),
                        crate::word_as(base)
                    )
                );
            }
            return found;
        }
        let mut list = typed_call!(
            crate::archives::FAMILY,
            0x00af_e420,
            crate::archives::finder::build_file_list(
                e,
                crate::word_as(ogg),
                crate::word_as(base),
                crate::word_as(8u32),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        if list == 0 {
            list = typed_call!(
                crate::archives::FAMILY,
                0x00af_e420,
                crate::archives::finder::build_file_list(
                    e,
                    crate::word_as(wav),
                    crate::word_as(base),
                    crate::word_as(8u32),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
        }
        if list == 0 {
            return 0;
        }
        let count = typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(list))
        )
        .into_ret()
        .u32();
        if count == 0 {
            typed_call!(
                crate::scene::FAMILY,
                0x0047_02f0,
                crate::scene::containers::list_delete(
                    e,
                    crate::word_as(list),
                    crate::word_as(1u32)
                )
            );
            return 0;
        }
        let mut choice = typed_call!(
            crate::forms::FAMILY,
            0x0048_7f50,
            crate::forms::leveled_list::random_number(e)
        )
        .into_ret()
        .u32()
            % count;
        if count > 1 {
            let hash = typed_call!(
                crate::bs_audio::FAMILY,
                0x00ae_9d80,
                crate::bs_audio::bsgamesound::bs_game_sound_get_name_hash(e, crate::word_as(path))
            )
            .into_ret()
            .u32();
            let mut index = 0u32;
            while index < 10 {
                if e.mem.u32(RECENT_HASHES + 4 * index) == hash {
                    while choice == e.mem.i8(RECENT_CHOICES + index) as i32 as u32 {
                        choice = typed_call!(
                            crate::scripts::FAMILY,
                            0x005a_00a0,
                            crate::scripts::conditions::fn_005a00a0(e, crate::word_as(count))
                        )
                        .into_ret()
                        .u32();
                    }
                    break;
                }
                index += 1;
            }
            let slot = e.mem.i8(RECENT_SLOT) as i32;
            e.mem
                .set_u32(RECENT_HASHES.wrapping_add((slot * 4) as u32), hash);
            let slot = e.mem.i8(RECENT_SLOT) as i32;
            e.mem.set_u8(
                RECENT_CHOICES.wrapping_add(slot as u32),
                crate::crt::low_byte(choice),
            );
            let slot = e.mem.i8(RECENT_SLOT) as i32;
            e.mem.set_u8(RECENT_SLOT, (slot % 10) as u8);
        }
        let mut node = list;
        while node != 0 {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(item) != 0 {
                if choice == 0 {
                    let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                    let name = e.mem.u32(item);
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d30,
                        crate::crt::game_wrappers::strcpy_s(
                            e,
                            crate::word_as(path),
                            crate::word_as(0x104u32),
                            crate::word_as(name)
                        )
                    );
                }
                let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let name = e.mem.u32(item);
                typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1030,
                    crate::draw_f::memory::operator_delete(e, crate::word_as(name))
                );
            }
            choice = choice.wrapping_sub(1);
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(list))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, crate::word_as(list), crate::word_as(1u32))
        );
        1
    })
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x005e_3630, fn_005e3630(Ptr) -> u8)]
}
