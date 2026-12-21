//! Input singleton, redeemed content bitmask, and controller rumble waveform routines (`00a259b0`..`00a26a50`).

use engine_core::x87::{
    fistp_chop, x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_store32, x87_sub,
};
use engine_core::{entry, typed_call, AbiFn, Engine, Ptr};

use super::super::components::component_memory_free;
use super::super::FAMILY;

const SINGLETON: u32 = 0x011f_3634;
const SETTINGS: u32 = 0x011f_35a0;
const REDEEMED_CONTENT_NAME: u32 = 0x0108_b5bc;
const NULL_SETTING_WORD: u32 = 0x0120_2800;
const CONTENT_NAMES: [u32; 4] = [0x0109_599c, 0x0109_5994, 0x0109_598c, 0x0101_b7dc];
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const ONE_DOUBLE: u32 = 0x0101_2070;
const TWO_DOUBLE: u32 = 0x0101_1590;

#[inline]
fn chop_low_u16(value: f64) -> u16 {
    let b = fistp_chop(value).to_le_bytes();
    u16::from_le_bytes([b[0], b[1]])
}

fn redeemed_setting_lookup(e: &mut Engine) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x004d_e4a0,
        crate::forms::operations::ini_pref_setting_collection_initialize_globals(e)
    );
    let settings = e.mem.u32(SETTINGS);
    e.with_stack(4, |e, found| {
        e.mem.set_u32(found.addr(), 0);
        typed_call!(
            crate::forms::FAMILY,
            0x005e_0860,
            crate::forms::run_005e::find_item_by_name(
                e,
                Ptr::new(settings),
                REDEEMED_CONTENT_NAME,
                found
            )
        );
        e.mem.u32(found.addr())
    })
}

fn redeemed_setting_word(e: &mut Engine, setting: u32) -> u32 {
    if setting != 0 {
        setting.wrapping_add(4)
    } else {
        e.mem.set_u32(NULL_SETTING_WORD, 0);
        NULL_SETTING_WORD
    }
}

fn rumble_ramp_step(e: &mut Engine, block: u32, step: u32, low: u32, high: u32, scale: u32) -> u32 {
    if e.mem.u32(block.wrapping_add(step)) == 0 {
        return 0;
    }
    let difference = i32::from(e.mem.u16(block.wrapping_add(high)))
        - i32::from(e.mem.u16(block.wrapping_add(low)));
    let divisor = i32::from(e.mem.u16(block.wrapping_add(step)));
    let qb = (difference / divisor).to_le_bytes();
    let quotient = u16::from_le_bytes([qb[0], qb[1]]);
    u32::from(quotient).wrapping_mul(scale & 0xffff)
}

// Typed from 00a259b0
/// Constructs the 0x14280-byte input/platform singleton, zeroing buffers and setting initial flags.
pub fn platform_singleton_construct(e: &mut Engine, this: u32) -> u32 {
    let pair = this + 0x3ac;
    e.mem.set_u32(pair, 0);
    e.mem.set_u32(pair + 4, 0);
    for index in 0..4 {
        e.mem.set_u8(this + index, 0);
    }
    e.mem.set_u32(this + 0x68, 0);
    e.mem.set_u8(this + 4, 0);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, this + 8, 0u32, 0x1cu32)
    );
    e.mem.set_u8(this + 0x24, 0);
    e.mem.set_u32(this + 0x50, 0);
    e.mem.set_u32(this + 0x6c, 0);
    e.mem.set_u32(this + 0x70, 0);
    e.mem.set_u32(this + 0x64, 0);
    e.mem.set_u32(this + 0x74, 1);
    e.mem.set_u32(this + 0x78, 1);
    e.mem.set_u32(this + 0x80, u32::MAX);
    e.mem.set_u32(this + 0x7c, u32::MAX);
    e.mem.set_u8(this + 0x84, 1);
    e.mem.set_u8(this + 0x85, 1);
    e.mem.set_u8(this + 0x86, 0);
    e.mem.set_u8(this + 0x87, 1);
    e.mem.set_u8(this + 0x88, 0);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, this + 0x3b8, 0u32, 0x13ec0u32)
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, this + 0x8c, 0u32, 0x320u32)
    );
    e.mem.set_u32(this + 0x14278, 0);
    e.mem.set_u32(this + 0x3b4, 0);
    this
}

// Typed from 00a25b00
/// Destructs the platform singleton: tears down any live global at `011f3634` and frees the list at +0x3AC.
pub fn platform_singleton_destruct(e: &mut Engine, this: u32) {
    if e.mem.u32(SINGLETON) != 0 {
        let singleton = e.mem.u32(SINGLETON);
        if singleton != 0 {
            typed_call!(
                FAMILY,
                0x00a2_5b00,
                platform_singleton_destruct(e, singleton)
            );
            component_memory_free(e, singleton);
        }
        typed_call!(FAMILY, 0x00a2_5dd0, platform_ignore_value(e, this, 0u32));
    }
    typed_call!(FAMILY, 0x00a2_6240, node_list_destruct(e, this + 0x3ac));
}

// Typed from 00a25bb0
/// No-op stub method (`thiscall`, 0 stack words).
pub fn platform_empty_method_1(_e: &mut Engine, _this: u32) {}

// Typed from 00a25bc0
/// No-op stub method (`thiscall`, 0 stack words).
pub fn platform_empty_method_2(_e: &mut Engine, _this: u32) {}

// Typed from 00a25bd0
/// No-op stub method (`thiscall`, 0 stack words).
pub fn platform_empty_method_3(_e: &mut Engine, _this: u32) {}

// Typed from 00a25be0
/// No-op stub method (`thiscall`, 0 stack words).
pub fn platform_empty_method_4(_e: &mut Engine, _this: u32) {}

// Typed from 00a25d30
/// No-op stub method (`thiscall`, 0 stack words).
pub fn platform_empty_method_5(_e: &mut Engine, _this: u32) {}

// Typed from 00a25d40
/// No-op stub method (`thiscall`, 0 stack words).
pub fn platform_empty_method_6(_e: &mut Engine, _this: u32) {}

// Typed from 00a25d50
/// Returns the word at `+0x14278` of the platform singleton.
pub fn platform_get_word_14278(e: &mut Engine, this: u32) -> u32 {
    e.mem.u32(this + 0x14278)
}

// Typed from 00a25d90
/// No-op stub method (`thiscall`, 0 stack words).
pub fn platform_empty_method_7(_e: &mut Engine, _this: u32) {}

// Typed from 00a25db0
/// No-op stub method (`thiscall`, 0 stack words).
pub fn platform_empty_method_8(_e: &mut Engine, _this: u32) {}

// Typed from 00a25dc0
/// No-op stub method (`thiscall`, 1 stack word).
pub fn platform_empty_method_9(_e: &mut Engine, _this: u32, _unused_1: u32) {}

// Typed from 00a25dd0
/// No-op stub method (`thiscall`, 1 stack word).
pub fn platform_ignore_value(_e: &mut Engine, _this: u32, _unused_1: u32) {}

// Typed from 00a25de0
/// No-op stub method (`thiscall`, 0 stack words).
pub fn platform_empty_method_10(_e: &mut Engine, _this: u32) {}

// Typed from 00a25df0
/// No-op stub method (`thiscall`, 0 stack words).
pub fn platform_empty_method_11(_e: &mut Engine, _this: u32) {}

// Typed from 00a25fb0
/// No-op stub method (`thiscall`, 2 stack words).
pub fn platform_empty_method_12(_e: &mut Engine, _this: u32, _unused_1: u32, _unused_2: u32) {}

// Typed from 00a26020
/// Returns whether the redeemed-content INI setting has the bit for `name` set.
pub fn redeemed_content_is_set(e: &mut Engine, this: u32, name: u32) -> bool {
    let setting = redeemed_setting_lookup(e);
    if setting == 0 {
        return false;
    }
    let bit = typed_call!(FAMILY, 0x00a2_61a0, redeemed_content_bit(e, this, name));
    e.mem.u32(setting + 4) & bit != 0
}

// Typed from 00a26090
/// Sets the bit for `name` in the redeemed-content INI setting, returning true if `name` matched.
pub fn redeemed_content_set(e: &mut Engine, this: u32, name: u32) -> bool {
    let setting = redeemed_setting_lookup(e);
    let bit = typed_call!(FAMILY, 0x00a2_61a0, redeemed_content_bit(e, this, name));
    let word = redeemed_setting_word(e, setting);
    let value = e.mem.u32(word) | bit;
    e.mem.set_u32(word, value);
    bit != 0
}

// Typed from 00a26120
/// Clears the bit for `name` in the redeemed-content INI setting.
pub fn redeemed_content_clear(e: &mut Engine, this: u32, name: u32) {
    let setting = redeemed_setting_lookup(e);
    let word = redeemed_setting_word(e, setting);
    let bit = typed_call!(FAMILY, 0x00a2_61a0, redeemed_content_bit(e, this, name));
    let value = !bit & e.mem.u32(word);
    e.mem.set_u32(word, value);
}

// Typed from 00a261a0
/// Maps a pack name (`Classic`, `Tribal`, `Caravan`, `Mercenary`, case-insensitive) to its bitmask, or 0.
pub fn redeemed_content_bit(e: &mut Engine, _this: u32, name: u32) -> u32 {
    let mut index = 0u32;
    while index < 4 {
        if typed_call!(
            crate::crt::FAMILY,
            0x00ec_68e4,
            crate::crt::string::stricmp(e, CONTENT_NAMES[index as usize], name)
        ) == 0
        {
            break;
        }
        index += 1;
    }
    if index == 4 {
        0
    } else {
        1 << index
    }
}

// Typed from 00a26240
/// Recursively destroys and frees every chained node from `this + 4` and clears `this + 0`.
pub fn node_list_destruct(e: &mut Engine, this: u32) -> u32 {
    while e.mem.u32(this + 4) != 0 {
        let first = e.mem.u32(this + 4);
        let next = e.mem.u32(first + 4);
        let first = e.mem.u32(this + 4);
        e.mem.set_u32(first + 4, 0);
        let node = e.mem.u32(this + 4);
        if node != 0 {
            typed_call!(FAMILY, 0x00a2_6240, node_list_destruct(e, node));
            component_memory_free(e, node);
        }
        e.mem.set_u32(this + 4, next);
    }
    e.mem.set_u32(this, 0);
    this
}

// Typed from 00a26300
/// No-op stub destructor (`thiscall`, 0 stack words).
pub fn rumble_noop(_e: &mut Engine, _this: u32) {}

// Typed from 00a26310
/// Loads rumble waveform `block` into channel 0 (`which == 0`) or channel 1 of the rumble controller.
pub fn rumble_attach_channel(e: &mut Engine, this: u32, which: u32, block: u32) {
    let (cleared, kept, copies) = if which == 0 {
        ([0x18, 0x1c], 4, [0xc, 0x10, 0x14])
    } else {
        ([0x2c, 0x30], 8, [0x20, 0x24, 0x28])
    };
    for off in cleared {
        e.mem.set_u32(this + off, 0);
    }
    if e.mem.u32(block + 0xc) == 0 {
        let start = e.mem.u32(block + 8);
        e.mem.set_u32(block + 0xc, start);
    }
    e.mem.set_u32(this + kept, block);
    for (to, from) in copies.into_iter().zip([8, 0x14, 0x1c]) {
        let word = e.mem.u32(block + from);
        e.mem.set_u32(this + to, word);
    }
    let first = e.mem.u16(block);
    e.mem.set_u16(block + 0x1a, first);
    let first = e.mem.u16(block);
    e.mem.set_u16(block + 0x20, first);
}

// Typed from 00a26410
/// Evaluates rumble waveform `block` for kind 0 (clamped constant) or kind 1 (periodic wave via `00a26a50`).
pub fn rumble_eval_kind(e: &mut Engine, this: u32, block: u32, value: u32) -> u16 {
    match e.mem.u32(block + 4) {
        0 => {
            if e.mem.u32(block) > 0xffff {
                0xffff
            } else {
                let bytes = e.mem.u32(block).to_le_bytes();
                u16::from_le_bytes([bytes[0], bytes[1]])
            }
        }
        1 => typed_call!(FAMILY, 0x00a2_6a50, rumble_eval_wave(e, this, block, value)),
        _ => 0,
    }
}

// Typed from 00a26480
/// Computes the attack ramp step for rumble `block` from offsets +0x14, +0x18, +0x1A scaled by `scale & 0xffff`.
pub fn rumble_attack_step(e: &mut Engine, _this: u32, block: u32, scale: u32) -> u32 {
    rumble_ramp_step(e, block, 0x14, 0x18, 0x1a, scale)
}

// Typed from 00a264d0
/// Computes the decay ramp step for rumble `block` from offsets +0x1C, +0x20, +0x22 scaled by `scale & 0xffff`.
pub fn rumble_decay_step(e: &mut Engine, _this: u32, block: u32, scale: u32) -> u32 {
    rumble_ramp_step(e, block, 0x1c, 0x20, 0x22, scale)
}

// Typed from 00a26520
/// Advances rumble channel `which` by `value` ticks and writes the computed motor level into `state`.
pub fn rumble_step_channel(e: &mut Engine, this: u32, which: u32, state: u32, value: u32) {
    let (channel, block) = if which == 0 {
        (this + 0xc, e.mem.u32(this + 4))
    } else {
        (this + 0x20, e.mem.u32(this + 8))
    };
    if e.mem.u32(channel) == 0 {
        return;
    }
    let time = e.mem.u32(channel + 0xc).wrapping_add(value);
    e.mem.set_u32(channel + 0xc, time);
    if e.mem.u32(channel + 0xc) >= e.mem.u32(channel) {
        e.mem.set_u32(this + 0x20, 0);
        e.mem.set_u32(this + 0x2c, 0);
        e.mem.set_u32(this + 0xc, 0);
        e.mem.set_u32(this + 0x18, 0);
        e.mem.set_u16(state, 0);
        e.mem.set_u16(state + 2, 0);
        return;
    }
    let period = e.mem.u32(block + 0xc);
    let half = x87_store32(x87_div(f64::from(period), e.mem.f64(TWO_DOUBLE)));
    let phase = x87_store32(f64::from(e.mem.u32(channel + 0xc) % e.mem.u32(block + 0xc)));
    let is_mirrored = |e: &Engine| which != 0 && e.mem.u8(block + 0x10) != 0;
    let amount = |e: &Engine| f64::from(e.mem.u32(block));
    let rising = || x87_div(x87_load32(phase), x87_m32(half));
    let falling = || x87_div(x87_sub(x87_load32(phase), x87_m32(half)), x87_m32(half));
    let square_level = |e: &Engine| {
        let mirrored = is_mirrored(e);
        let past_half = x87_load32(half) < x87_load32(phase);
        if past_half != mirrored {
            e.mem.u16(block)
        } else {
            0
        }
    };
    let level = match e.mem.u32(block + 4) {
        1 => square_level(e),
        2 => {
            let mirrored = is_mirrored(e);
            let time = f64::from(e.mem.u32(channel + 0xc));
            let ramp = if !mirrored {
                if x87_load32(half) > time {
                    x87_mul(amount(e), rising())
                } else {
                    x87_mul(amount(e), x87_sub(1.0, falling()))
                }
            } else if x87_load32(half) > time {
                x87_mul(amount(e), x87_sub(1.0, rising()))
            } else {
                let unit = x87_div(x87_load32(half), x87_m32(half));
                x87_mul(amount(e), x87_sub(x87_m32(phase), unit))
            };
            let _replaced = chop_low_u16(ramp);
            square_level(e)
        }
        3 => {
            let mirrored = is_mirrored(e);
            let up = x87_load32(half) > x87_load32(phase);
            let scaled = match (mirrored, up) {
                (false, true) => x87_mul(amount(e), rising()),
                (false, false) => x87_mul(amount(e), falling()),
                (true, true) => x87_mul(amount(e), x87_sub(1.0, rising())),
                (true, false) => x87_mul(amount(e), x87_sub(1.0, falling())),
            };
            chop_low_u16(scaled)
        }
        _ => e.mem.u16(block),
    };
    if which == 0 {
        e.mem.set_u16(state, level);
    } else {
        e.mem.set_u16(state + 2, level);
    }
}

// Typed from 00a26a50
/// Evaluates the periodic wave for `block` at degree `value`: calls `sin`, then returns square wave by `value % 360 < 180`.
pub fn rumble_eval_wave(e: &mut Engine, _this: u32, block: u32, value: u32) -> u16 {
    let amount = f64::from(e.mem.u32(block));
    let angle = x87_mul(f64::from(value), e.mem.f64(DEGREES_TO_RADIANS));
    let wave = typed_call!(
        crate::crt::FAMILY,
        0x00ec_a060,
        crate::crt::trig::sin(e, angle)
    );
    let scaled = x87_div(
        x87_mul(x87_add(wave, e.mem.f64(ONE_DOUBLE)), amount),
        e.mem.f64(TWO_DOUBLE),
    );
    let _replaced = chop_low_u16(scaled);
    if value % 360 < 180 {
        e.mem.u16(block)
    } else {
        0
    }
}

#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a2_59b0, platform_singleton_construct(u32) -> u32),
        entry!(0x00a2_5b00, platform_singleton_destruct(u32)),
        entry!(0x00a2_5bb0, platform_empty_method_1(u32)),
        entry!(0x00a2_5bc0, platform_empty_method_2(u32)),
        entry!(0x00a2_5bd0, platform_empty_method_3(u32)),
        entry!(0x00a2_5be0, platform_empty_method_4(u32)),
        entry!(0x00a2_5d30, platform_empty_method_5(u32)),
        entry!(0x00a2_5d40, platform_empty_method_6(u32)),
        entry!(0x00a2_5d50, platform_get_word_14278(u32) -> u32),
        entry!(0x00a2_5d90, platform_empty_method_7(u32)),
        entry!(0x00a2_5db0, platform_empty_method_8(u32)),
        entry!(0x00a2_5dc0, platform_empty_method_9(u32, u32)),
        entry!(0x00a2_5dd0, platform_ignore_value(u32, u32)),
        entry!(0x00a2_5de0, platform_empty_method_10(u32)),
        entry!(0x00a2_5df0, platform_empty_method_11(u32)),
        entry!(0x00a2_5fb0, platform_empty_method_12(u32, u32, u32)),
        entry!(0x00a2_6020, redeemed_content_is_set(u32, u32) -> bool),
        entry!(0x00a2_6090, redeemed_content_set(u32, u32) -> bool),
        entry!(0x00a2_6120, redeemed_content_clear(u32, u32)),
        entry!(0x00a2_61a0, redeemed_content_bit(u32, u32) -> u32),
        entry!(0x00a2_6240, node_list_destruct(u32) -> u32),
        entry!(0x00a2_6300, rumble_noop(u32)),
        entry!(0x00a2_6310, rumble_attach_channel(u32, u32, u32)),
        entry!(0x00a2_6410, rumble_eval_kind(u32, u32, u32) -> u16),
        entry!(0x00a2_6480, rumble_attack_step(u32, u32, u32) -> u32),
        entry!(0x00a2_64d0, rumble_decay_step(u32, u32, u32) -> u32),
        entry!(0x00a2_6520, rumble_step_channel(u32, u32, u32, u32)),
        entry!(0x00a2_6a50, rumble_eval_wave(u32, u32, u32) -> u16),
    ]
}
