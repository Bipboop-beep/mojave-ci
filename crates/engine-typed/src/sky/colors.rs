//! The sunrise and sunset margins and the colour samples used for blending skies.
use super::{weather_fields, FAMILY};
use crate::{draw_f, forms, game_update, native::to_float};
use engine_core::prelude::*;
use engine_core::x87::x87_step;

fn margin(e: &mut Engine) -> f64 {
    let address = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, 0x011c_cbd8)
    );
    f64::from(e.mem.f32(address))
}

// Typed from 0063b9b0
/// Recompute the start of dawn only when its cache bit is stale.
pub fn dawn(e: &mut Engine, sky: u32) -> f32 {
    if e.mem.u32(sky + 0x118) & 0x1000 != 0 {
        let begin = typed_call!(
            forms::FAMILY,
            0x0059_5ea0,
            forms::media::level_0(e, Ptr::new(sky))
        );
        let early = (x87_step(f64::from(begin)) - margin(e)).single();
        let hour = typed_call!(
            draw_f::FAMILY,
            0x0040_4010,
            draw_f::helpers::float_max(e, 0.0, early)
        );
        e.set_global(0x011c_ccfc, hour);
        let flags = e.mem.u32(sky + 0x118);
        e.mem.set_u32(sky + 0x118, flags & !0x1000);
    }
    e.global(0x011c_ccfc)
}

// Typed from 0063ba30
/// Extend evening by the configured margin without crossing the end of day.
pub fn dusk(e: &mut Engine, sky: u32) -> f32 {
    if e.mem.u32(sky + 0x118) & 0x2000 != 0 {
        let end = typed_call!(
            forms::FAMILY,
            0x0059_6030,
            forms::media::level_3(e, Ptr::new(sky))
        );
        let late = (x87_step(margin(e)) + f64::from(end)).single();
        let upper = e.global::<f32>(0x0104_ede4);
        let hour = typed_call!(
            draw_f::FAMILY,
            0x0040_ebd0,
            draw_f::helpers::float_min(e, upper, late)
        );
        e.set_global(0x011c_cd00, hour);
        let flags = e.mem.u32(sky + 0x118);
        e.mem.set_u32(sky + 0x118, flags & !0x2000);
    }
    e.global(0x011c_cd00)
}

// Typed from 0063bc60
/// A weather with no cloud rows uses built-in colours. Otherwise excess
/// layers fall back to the first row and negative indices stay signed.
pub fn cloud_sample(e: &mut Engine, weather: u32, layer: i32, time: i32) -> u32 {
    let rows = e.mem.i32(weather + 0x368);
    if rows <= 0 {
        return match time {
            0 => 0x5b4b46,
            1 => 0x9b9b9b,
            3 => 0x1c140f,
            _ => 0x6c5953,
        };
    }
    let row = if layer >= rows { 0 } else { layer };
    weather_fields::packed_sample(e, weather.wrapping_add(0x68), row, time)
}

/// Read each time immediately before its sample. The output may alias the indices.
fn gather(
    e: &mut Engine,
    out: u32,
    weathers: [u32; 2],
    times: [u32; 2],
    mut sample_at: impl FnMut(&mut Engine, u32, i32) -> u32,
) {
    if weathers[0] == 0 {
        return;
    }
    for (weather, base) in weathers.into_iter().zip([out, out + 8]) {
        if weather == 0 {
            e.mem.set_u32(base + 4, 0);
            e.mem.set_u32(base, 0);
        } else {
            for (index, dest) in times.into_iter().zip([base, base + 4]) {
                let time = e.mem.i32(index);
                let value = sample_at(e, weather, time);
                e.mem.set_u32(dest, value);
            }
        }
    }
}

// Typed from 0063bab0
/// Gather two times each for the current and previous weather colours.
#[allow(clippy::too_many_arguments)]
pub fn sky_colors(
    e: &mut Engine,
    _sky: u32,
    out: u32,
    current: u32,
    previous: u32,
    index: i32,
    first: u32,
    second: u32,
) {
    gather(
        e,
        out,
        [current, previous],
        [first, second],
        |e, weather, time| {
            typed_call!(
                FAMILY,
                0x0063_bb40,
                weather_fields::color_sample(e, weather, index, time)
            )
        },
    );
}

// Typed from 0063bb70
/// Gather the matching four colours for one cloud layer; between two weathers a black one is the
/// other weather's.
#[allow(clippy::too_many_arguments)]
pub fn cloud_colors(
    e: &mut Engine,
    _sky: u32,
    out: u32,
    current: u32,
    previous: u32,
    layer: i32,
    first: u32,
    second: u32,
) {
    gather(
        e,
        out,
        [current, previous],
        [first, second],
        |e, weather, time| typed_call!(FAMILY, 0x0063_bc60, cloud_sample(e, weather, layer, time)),
    );
    if current == 0 || previous == 0 {
        return;
    }
    for (target, other) in [(0, 8), (4, 0xc), (8, 0), (0xc, 4)] {
        if e.mem.u32(out + target) == 0 {
            let color = e.mem.u32(out + other);
            e.mem.set_u32(out + target, color);
        }
    }
}

// Typed from 0063c690
/// Mix four packed colors, then limit a lightning flash to the active weather's RGB caps.
pub fn flash_color(e: &mut Engine, sky: u32, dest: u32, source: u32, lightning: f32) {
    let scale = e.global::<f64>(0x0102_31e8);
    for channel in 0..3 {
        let mut sum = 0.0f32;
        for sample in 0..4 {
            let byte = (e.mem.u32(source + 4 * sample) >> (8 * channel)) & 255;
            let weight = e.mem.f32(source + 16 + 4 * sample);
            sum = (x87_step(f64::from(byte)) * f64::from(weight) + f64::from(sum)).single();
        }
        e.mem.set_f32(
            dest + 4 * channel,
            (x87_step(f64::from(sum)) * scale).single(),
        );
    }
    let flash = typed_call!(
        draw_f::FAMILY,
        0x0040_ebd0,
        draw_f::helpers::float_min(e, 1.0, lightning)
    );
    if f64::from(flash) > e.global::<f64>(0x0101_2060) {
        e.with_stack(12, |e, tint| {
            typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0041_6870,
                engine_core::typed::leaf::point3_new(e, tint, flash, flash, flash)
            );
            typed_call!(
                crate::pathing::FAMILY,
                0x0063_c8a0,
                crate::pathing::point::add_to(e, Ptr::new(dest), tint.cast())
            );
        });
        let weather = e.mem.u32(sky + 0x10);
        if weather != 0 {
            for channel in 0..3 {
                let limit = super::wind::fraction(e, weather, 12 + channel);
                let address = dest + 4 * channel;
                typed_call!(
                    game_update::FAMILY,
                    0x0053_30e0,
                    game_update::image_space::clamp(e, address, 0, limit.to_bits())
                );
            }
            return;
        }
    }
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_9690,
        crate::nimain::misc::clamp_color_to_one(e, Ptr::new(dest))
    );
}

fn twilight(
    e: &mut Engine,
    start: f32,
    end: f32,
    hour: f32,
    second: u32,
    before: u32,
    after: u32,
) -> f32 {
    let half =
        ((x87_step(f64::from(end)) - f64::from(start)) * e.global::<f64>(0x0101_1588)).single();
    let middle = to_float(f64::from(start) + f64::from(half));
    let (distance, index) = if middle > hour {
        (
            (x87_step(f64::from(middle)) - f64::from(hour)).value(),
            before,
        )
    } else {
        (
            (x87_step(f64::from(hour)) - f64::from(middle)).value(),
            after,
        )
    };
    let weight = (x87_step(1.0) - x87_step(distance) / f64::from(half)).single();
    e.mem.set_u32(second, index);
    weight
}

fn daylight(start: f32, end: f32, hour: f32) -> f32 {
    let span = to_float(f64::from(end) - f64::from(start));
    (x87_step(1.0) - (x87_step(f64::from(end)) - f64::from(hour)) / f64::from(span)).single()
}

// Typed from 0063b630
/// Select adjacent time-of-day colors and split their weights between the two weathers.
pub fn color_weights(
    e: &mut Engine,
    sky: u32,
    sample: u32,
    weather: u32,
    _unused: u32,
    first: u32,
    second: u32,
) {
    if weather == 0 {
        return;
    }
    let start = typed_call!(FAMILY, 0x0063_b9b0, dawn(e, sky));
    let morning = typed_call!(
        forms::FAMILY,
        0x0059_5f50,
        forms::media::level_1(e, Ptr::new(sky))
    );
    let evening = typed_call!(
        forms::FAMILY,
        0x0059_5fc0,
        forms::media::level_2(e, Ptr::new(sky))
    );
    let end = typed_call!(FAMILY, 0x0063_ba30, dusk(e, sky));
    let hour = e.mem.f32(sky + 0xec);
    let noon = e.mem.f32(sky + 0x12c);
    let blend = if start < hour && hour < morning {
        e.mem.set_u32(first, 0);
        twilight(e, start, morning, hour, second, 3, 1)
    } else if morning <= hour && hour <= noon {
        e.mem.set_u32(second, 1);
        e.mem.set_u32(first, 4);
        daylight(morning, noon, hour)
    } else if noon <= hour && hour <= evening {
        e.mem.set_u32(second, 4);
        e.mem.set_u32(first, 1);
        daylight(noon, evening, hour)
    } else if evening < hour && hour < end {
        e.mem.set_u32(first, 2);
        twilight(e, evening, end, hour, second, 1, 3)
    } else {
        let index = if end <= hour || hour <= start {
            3u32
        } else {
            e.call(0x005b_5e40, &args![0x0104_ee38u32]);
            1
        };
        e.mem.set_u32(second, index);
        e.mem.set_u32(first, index);
        1.0
    };
    let current = f64::from(e.mem.f32(sky + 0xf4));
    let remainder = to_float(1.0 - f64::from(blend));
    for (offset, weight) in [(16, blend), (20, remainder), (24, blend), (28, remainder)] {
        e.mem.set_f32(sample + offset, weight);
    }
    for (offset, ratio) in [
        (16, current),
        (20, current),
        (24, (x87_step(1.0) - current).value()),
        (28, (x87_step(1.0) - current).value()),
    ] {
        let weight = e.mem.f32(sample + offset);
        e.mem.set_f32(
            sample + offset,
            (x87_step(ratio) * f64::from(weight)).single(),
        );
    }
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0063_b630, color_weights(u32, u32, u32, u32, u32, u32)),
        entry!(0x0063_c690, flash_color(u32, u32, u32, f32)),
        entry!(0x0063_b9b0,dawn(u32)->f32),
        entry!(0x0063_ba30,dusk(u32)->f32),
        entry!(0x0063_bc60,cloud_sample(u32,i32,i32)->u32),
        entry!(0x0063_bab0, sky_colors(u32, u32, u32, u32, i32, u32, u32)),
        entry!(0x0063_bb70, cloud_colors(u32, u32, u32, u32, i32, u32, u32)),
    ]
}
