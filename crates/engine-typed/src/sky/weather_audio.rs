//! Weather sound list ownership, crossfades and thunder timing.
use super::{clouds, state, weather_fields, FAMILY};
use crate::{ai, cell_refs, crt, forms, native::to_float, scene};
use engine_core::x87::x87_step;
use engine_core::{prelude::*, typed::leaf};

const DIRTY: u32 = 0x011c_cd04;
const THUNDER_COUNT: u32 = 0x011c_cb74;
const SOUND_LIST: u32 = 0xfc;
const CURRENT: u32 = 0x10;
const LAST: u32 = 0x14;
const BLEND: u32 = 0xf4;

fn next(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

fn discard(e: &mut Engine, sound: u32, release: bool) {
    if release {
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8d10,
            crate::bs_audio::handle::release(e, crate::word_as(sound))
        );
    }
    typed_call!(
        FAMILY,
        0x0063_a3c0,
        state::delete_sound(e, Ptr::new(sound), 1)
    );
}

fn contains_form(e: &mut Engine, mut node: u32, sound: u32) -> bool {
    while node != 0 {
        let candidate = state::list_item(e, node);
        if candidate == 0 {
            break;
        }
        let found = e.mem.u32(candidate + 0x14) == e.mem.u32(sound + 0x14);
        node = next(e, node);
        if found {
            return true;
        }
    }
    false
}

fn new_head(e: &mut Engine, storage: Ptr) -> u32 {
    typed_call!(
        ai::FAMILY,
        0x0096_a2d0,
        ai::playercharacter_p4::fn_0096a2d0(e, storage)
    )
    .addr()
}

fn compact(e: &mut Engine, sky: u32) -> u32 {
    let mut node = e.mem.u32(sky + SOUND_LIST);
    let storage = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 8));
    let head = if storage.is_null() {
        0
    } else {
        new_head(e, storage)
    };
    e.with_stack(8, |e, temp| {
        new_head(e, temp);
        while node != 0 {
            let sound = state::list_item(e, node);
            if sound == 0 {
                break;
            }
            if typed_call!(
                FAMILY,
                0x0063_dd70,
                weather_fields::sound_pending_removal(e, sound)
            ) {
                if e.mem.u32(sound + 0x10) == 3 {
                    let count = e.global::<u8>(THUNDER_COUNT);
                    e.set_global(THUNDER_COUNT, count.wrapping_sub(1));
                }
                discard(e, sound, true);
            } else {
                e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), sound);
                    engine_core::typed_call!(crate::forms::FAMILY, 0x005a_e3d0, crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(e, crate::word_as(head), crate::word_as(slot)));
                });
            }
            node = next(e, node);
        }
        // The temporary list normally starts empty. Its constructor and cleanup still run.
        let mut pending = temp.addr();
        while pending != 0 {
            let sound = state::list_item(e, pending);
            if sound == 0 {
                break;
            }
            pending = next(e, pending);
            let valid = engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8ce0, crate::bs_audio::handle::is_valid(e, crate::word_as(sound)); registers sound).bool();
            if !valid || !contains_form(e, head, sound) {
                discard(e, sound, valid);
            }
        }
        typed_call!(
            scene::FAMILY,
            0x0047_0470,
            scene::containers::list_clear(e, temp)
        );
        let old = Ptr::new(e.mem.u32(sky + SOUND_LIST));
        typed_call!(
            scene::FAMILY,
            0x0047_0470,
            scene::containers::list_clear(e, old)
        );
        let old = Ptr::new(e.mem.u32(sky + SOUND_LIST));
        if !old.is_null() {
            typed_call!(
                scene::FAMILY,
                0x0047_02f0,
                scene::containers::list_delete(e, old, 1)
            );
        }
        e.mem.set_u32(sky + SOUND_LIST, head);
        e.set_global(DIRTY, 0u8);
        typed_call!(
            scene::FAMILY,
            0x0046_ffb0,
            scene::containers::list_destruct(e, temp)
        );
    });
    head
}

fn threshold(e: &mut Engine, weather: u32, index: u32) -> f32 {
    let (high, low) = if index & 1 == 0 {
        (e.global::<f32>(0x0102_31e0), 0.0)
    } else {
        (1.0, e.global::<f32>(0x0101_7d00))
    };
    typed_call!(
        cell_refs::FAMILY,
        0x004e_d230,
        cell_refs::reference_updates::teswater_get_step(e, weather, index, high, low)
    )
}

fn rising(pct: f32, start: f32) -> f32 {
    if start > pct {
        return 0.0;
    }
    let start = f64::from(start);
    ((x87_step(f64::from(pct)) - start) / (x87_step(1.0) - start)).single()
}
fn falling(pct: f32, end: f32) -> f32 {
    if end > pct {
        (x87_step(1.0) - x87_step(f64::from(pct)) / f64::from(end)).single()
    } else {
        0.0
    }
}

fn thunder(e: &mut Engine, sky: u32, sound: u32) {
    if engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8930, crate::bs_audio::handle::is_playing(e, crate::word_as(sound)); registers sound).bool()
        || !typed_call!(
            FAMILY,
            0x0063_9c90,
            state::advance_sound(e, Ptr::new(sound), 30)
        )
    {
        return;
    }
    let draw = typed_call!(
        forms::FAMILY,
        0x0048_7f50,
        forms::leveled_list::random_number(e)
    );
    let weather = e.mem.u32(sound + 0xc);
    let period = typed_call!(FAMILY, 0x0063_dd50, state::weather_byte(e, weather, 10));
    let divisor = u32::from(period) * u32::from(e.global::<u8>(THUNDER_COUNT));
    // Preserve the original division fault when the period or count is zero.
    if draw % divisor != 0 {
        return;
    }
    let pct = e.mem.f32(sky + BLEND);
    let current = e.mem.u32(sky + CURRENT);
    let volume = if e.mem.u32(sound + 0xc) == current {
        rising(pct, threshold(e, current, 8))
    } else {
        let last = e.mem.u32(sky + LAST);
        falling(pct, threshold(e, last, 9))
    };
    if f64::from(volume) != e.global::<f64>(0x0101_2060) {
        typed_call!(FAMILY, 0x0063_e0d0, state::play_sound(e, sound, volume));
        e.mem.set_f32(sky + 0x100, volume);
        let ticks = typed_call!(
            scene::FAMILY,
            0x0082_5c00,
            scene::frame::word_at_14(e, Ptr::new(0x011f_6394))
        );
        e.mem.set_u32(sky + 0x104, ticks);
    }
}

fn shared(e: &mut Engine, sky: u32, sound: u32) -> bool {
    let current = e.mem.u32(sky + CURRENT);
    let other = if e.mem.u32(sound + 0xc) == current {
        e.mem.u32(sky + LAST)
    } else {
        current
    };
    let form = e.mem.u32(sound + 0x14);
    typed_call!(FAMILY, 0x0063_e060, state::has_sound(e, sky, form, other))
}

fn crossfade(e: &mut Engine, sky: u32, sound: u32) {
    let pct = e.mem.f32(sky + BLEND);
    let current = e.mem.u32(sky + CURRENT);
    let incoming = e.mem.u32(sound + 0xc) == current;
    let (rise, fall) = if e.mem.u32(sound + 0x10) == 1 {
        let start = threshold(e, current, 6);
        let last = e.mem.u32(sky + LAST);
        let end = if last == 0 {
            0.0
        } else {
            threshold(e, last, 7)
        };
        (rising(pct, start), falling(pct, end))
    } else {
        (pct, to_float(1.0 - f64::from(pct)))
    };
    let (volume, other) = if incoming { (rise, fall) } else { (fall, rise) };
    if !shared(e, sky, sound) || other <= volume {
        typed_call!(FAMILY, 0x0063_e0d0, state::play_sound(e, sound, volume));
    }
}

// Typed from 0063d5e0
pub fn update(e: &mut Engine, sky: u32) {
    let mut node = if e.global::<u8>(DIRTY) != 0 {
        compact(e, sky)
    } else {
        e.mem.u32(sky + SOUND_LIST)
    };
    if typed_call!(FAMILY, 0x0063_4870, clouds::sky_flags_set(e, sky)) != 0 {
        let current = e.mem.u32(sky + CURRENT);
        typed_call!(FAMILY, 0x0063_ddb0, state::add_sounds(e, sky, current));
    }
    while node != 0 {
        let sound = state::list_item(e, node);
        if sound == 0 {
            break;
        }
        if engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8ce0, crate::bs_audio::handle::is_valid(e, crate::word_as(sound)); registers sound).bool() {
            let mode = e.mem.u32(sky + 0xf8);
            let weather = e.mem.u32(sound + 0xc);
            if matches!(mode, 2 | 3)
                && (weather == e.mem.u32(sky + CURRENT) || weather == e.mem.u32(sky + LAST))
            {
                if e.mem.u32(sound + 0x10) == 3 {
                    thunder(e, sky, sound);
                } else {
                    crossfade(e, sky, sound);
                }
            } else {
                if engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8930, crate::bs_audio::handle::is_playing(e, crate::word_as(sound)); registers sound).bool() && !shared(e, sky, sound) {
                    engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_88f0, crate::bs_audio::handle::stop(e, crate::word_as(sound)));
                }
                typed_call!(
                    FAMILY,
                    0x0063_dd90,
                    weather_fields::mark_sound_for_removal(e, sound)
                );
                e.set_global(DIRTY, 1u8);
            }
        }
        node = next(e, node);
    }
}
