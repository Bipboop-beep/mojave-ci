//! The sunrise and sunset margins and the colour samples used for blending skies.
use super::{weather_fields, FAMILY};
use crate::{draw_f, forms, game_update, native::to_float};
use engine_core::prelude::*;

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
        let early = to_float(f64::from(begin) - margin(e));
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
        let late = to_float(margin(e) + f64::from(end));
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
/// Gather the matching four colours for one cloud layer.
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
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0063_b9b0,dawn(u32)->f32),
        entry!(0x0063_ba30,dusk(u32)->f32),
        entry!(0x0063_bc60,cloud_sample(u32,i32,i32)->u32),
        entry!(0x0063_bab0, sky_colors(u32, u32, u32, u32, i32, u32, u32)),
        entry!(0x0063_bb70, cloud_colors(u32, u32, u32, u32, i32, u32, u32)),
    ]
}
