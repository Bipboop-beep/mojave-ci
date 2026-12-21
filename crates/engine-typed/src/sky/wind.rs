//! Wind sampling and publication for the active weather transition.
use super::{precipitation, weather_fields, FAMILY};
use crate::{cell_refs, forms, game_update, native::to_float};
use engine_core::prelude::*;
use engine_core::x87::x87_step;

pub(super) fn fraction(e: &mut Engine, weather: u32, offset: u32) -> f32 {
    typed_call!(
        cell_refs::FAMILY,
        0x004e_d230,
        cell_refs::reference_updates::teswater_get_step(e, weather, offset, 1.0, 0.0)
    )
}

fn speed(e: &mut Engine, site: u32, weather: u32) -> f32 {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        if let Some(bits) = e.site(site, &[weather]) {
            return f32::from_bits(bits);
        }
    }
    fraction(e, weather, 0)
}

// Typed from 0063c490
/// Blend current and previous wind speeds, then publish the time-dependent gust vector.
pub fn update_wind(e: &mut Engine, sky: u32) {
    let current = e.mem.u32(sky + 0x10);
    if current == 0 || !matches!(e.mem.u32(sky + 0xf8), 2 | 3) {
        return;
    }
    let wind = speed(e, 0x0063_c4d6, current);
    e.mem.set_f32(sky + 0xcc, wind);
    let previous = e.mem.u32(sky + 0x14);
    if previous != 0 {
        let scaled = to_float(f64::from(wind) * f64::from(e.mem.f32(sky + 0xf4)));
        e.mem.set_f32(sky + 0xcc, scaled);
        let remaining = (x87_step(1.0) - f64::from(e.mem.f32(sky + 0xf4))).value();
        let old = speed(e, 0x0063_c52c, previous);
        e.mem.set_f32(
            sky + 0xcc,
            (x87_step(f64::from(old)) * remaining + f64::from(scaled)).single(),
        );
    }
    let first: u32 = e.global(0x011a_9b50);
    let second: u32 = e.global(0x011a_9b54);
    typed_call!(
        FAMILY,
        0x0063_c640,
        weather_fields::store_wind_words(e, first, second)
    );
    let blended = e.mem.f32(sky + 0xcc);
    typed_call!(
        FAMILY,
        0x0063_c660,
        weather_fields::store_wind_speed(e, blended)
    );
    let amplitude = f64::from(e.global::<f32>(0x0101_e580));
    let seconds = typed_call!(
        game_update::FAMILY,
        0x0045_2e70,
        game_update::tes_cells::wind_value(e, 0u8)
    );
    let phase = (x87_step(f64::from(seconds)) / e.global::<f64>(0x0101_2640)
        * e.global::<f64>(0x0104_eea0)
        * amplitude)
        .single();
    let sine = typed_call!(FAMILY, 0x0063_c600, wind_sample(e, phase));
    let x = to_float(f64::from(sine) * amplitude);
    let shifted = (x87_step(f64::from(phase)) * e.global::<f64>(0x0104_ee98)).single();
    let other = typed_call!(
        forms::FAMILY,
        0x0057_e960,
        forms::fallout_shared::table_value(e, shifted)
    );
    let y = to_float(f64::from(other) * amplitude);
    typed_call!(
        FAMILY,
        0x0063_c670,
        weather_fields::store_wind_vector(e, x, y)
    );
}

// Typed from 0063c600
/// Sample the first angle table using the wind-specific divisor.
pub fn wind_sample(e: &mut Engine, angle: f32) -> f32 {
    let index = precipitation::angle_index(e, angle, 0x011c_cc50);
    e.global(precipitation::ANGLE_TABLE_FIRST + 4 * index)
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0063_c490, update_wind(u32)),
        entry!(0x0063_c600,wind_sample(f32)->f32),
    ]
}
