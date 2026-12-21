//! Climate selection and progression of the active weather blend.
use super::{hdr, precipitation, state, weather_fields, FAMILY};
use crate::{cell_refs, crt, extra_data, forms, game_update, native::to_float};
use engine_core::x87::x87_step;
use engine_core::{extend::Hook, prelude::*, typed::leaf};

const CLIMATE: u32 = 0xc;
const CURRENT: u32 = 0x10;
const LAST: u32 = 0x14;
const DEFAULT: u32 = 0x18;
const OVERRIDE: u32 = 0x1c;
const HOUR: u32 = 0xec;
const UPDATED: u32 = 0xf0;
const PERCENT: u32 = 0xf4;
const MODE: u32 = 0xf8;
const ACCEL_BEGIN: u32 = 0x110;
const FLAGS: u32 = 0x118;

fn elapsed(e: &Engine, sky: u32) -> f64 {
    let now = f64::from(e.mem.f32(sky + HOUR));
    let prior = f64::from(e.mem.f32(sky + UPDATED));
    let wrap = if prior > now { 24.0 } else { 0.0 };
    (wrap + now) - prior
}

fn refresh_due(e: &mut Engine, sky: u32, climate: u32) -> bool {
    if e.mem.u32(sky + FLAGS) & 1 != 0 || e.mem.u32(sky + DEFAULT) == 0 {
        return true;
    }
    let hours = elapsed(e, sky);
    let rate = typed_call!(
        cell_refs::FAMILY,
        0x0045_1cd0,
        cell_refs::fields::tes_read_u8_at_54(e, Ptr::new(climate))
    );
    let interval =
        (x87_step(f64::from((255 - u32::from(rate)) * 22)) * e.global::<f64>(0x0102_31e8) + 1.0)
            .value();
    hours > interval && e.mem.u32(sky + LAST) == 0
}

fn refresh(e: &mut Engine, sky: u32) {
    let climate = e.mem.u32(sky + CLIMATE);
    let weather = typed_call!(
        FAMILY,
        0x0063_d5c0,
        weather_fields::pick_weather(e, climate)
    );
    e.mem.set_u32(sky + DEFAULT, weather.addr());
    if e.mem.u32(sky + DEFAULT) == 0 {
        let form = typed_call!(
            forms::FAMILY,
            0x0048_39c0,
            forms::tesform::form_by_id(e, 0x15e)
        );
        let fallback = typed_call!(
            crt::FAMILY,
            0x00ec_43fb,
            crt::rtti::rt_dyn_cast(e, form, 0, 0x0118_3028, 0x0118_629c, 0)
        );
        e.mem.set_u32(sky + DEFAULT, fallback);
    }
    let holder = e.global::<u32>(0x011c_3f2c);
    let owner = typed_call!(
        extra_data::FAMILY,
        0x0041_69d0,
        extra_data::records::word_1d8(e, holder)
    );
    if owner == 0 {
        return;
    }
    let mut node = owner + 4;
    while node != 0 && state::list_item(e, node) != 0 {
        let region = state::list_item(e, node);
        typed_call!(
            forms::FAMILY,
            0x004f_1050,
            forms::region::update_weather(e, Ptr::new(region))
        );
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

pub(super) fn world_locked(e: &mut Engine) -> bool {
    let world = e.global::<u32>(0x011d_df38);
    typed_call!(
        extra_data::FAMILY,
        0x0042_ce10,
        extra_data::classes::flag_2_of_244(e, world)
    )
}

fn choose(e: &mut Engine, sky: u32) -> u32 {
    let overridden = e.mem.u32(sky + OVERRIDE) != 0;
    let locked = e.mem.u32(sky + CURRENT) != 0 && world_locked(e);
    if overridden || locked {
        return e.mem.u32(sky + OVERRIDE);
    }
    let default = e.mem.u32(sky + DEFAULT);
    let player = e.global::<u32>(0x011d_ea3c);
    let area = typed_call!(
        cell_refs::FAMILY,
        0x0054_54d0,
        cell_refs::fields::tesobjectcell_read_u32_at_760(e, Ptr::new(player))
    );
    if !area.is_null()
        && engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0059_bb30,
            crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(e, crate::word_as(area))
        ) != 0
        && e.mem.u32(sky + MODE) != 2
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0059_bb30,
            crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(e, crate::word_as(area))
        )
    } else {
        default
    }
}

fn select(e: &mut Engine, sky: u32, weather: u32) {
    let flags = e.mem.u32(sky + FLAGS);
    let fast = flags & 0x10 != 0;
    if weather == 0 || (!fast && e.mem.u32(sky + LAST) != 0) || weather == e.mem.u32(sky + CURRENT)
    {
        e.mem.set_u32(sky + FLAGS, flags & !1);
        return;
    }
    if fast || e.mem.u32(sky + MODE) == 1 {
        e.mem.set_u32(sky + LAST, 0);
        let particles = e.mem.u32(sky + 0x38);
        if particles != 0 {
            typed_call!(
                FAMILY,
                0x0063_7800,
                precipitation::precipitation_flush_all(e, Ptr::new(particles))
            );
        }
    } else {
        let current = e.mem.u32(sky + CURRENT);
        e.mem.set_u32(sky + LAST, current);
    }
    e.mem.set_u32(sky + CURRENT, weather);
    if !world_locked(e) {
        let hour = e.mem.u32(sky + HOUR);
        e.mem.set_u32(sky + UPDATED, hour);
    }
    let flags = e.mem.u32(sky + FLAGS);
    e.mem.set_u32(sky + FLAGS, flags | 1);
}

pub(super) fn setting(e: &mut Engine, key: u32) -> f32 {
    let slot = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, key)
    );
    e.mem.f32(slot)
}

fn progress(e: &mut Engine, sky: u32) -> f32 {
    if e.mem.u32(sky + CURRENT) == 0 {
        return 0.0;
    }
    if e.mem.u32(sky + LAST) == 0 {
        return 1.0;
    }
    let hours = elapsed(e, sky);
    if e.hook_users(Hook::UpdateWeather) != 0 {
        let [a, b, c, d, f, g, h, i] = hours.to_le_bytes();
        if let Some(bits) = e.site(
            0x0063_d4f5,
            &[
                u32::from_le_bytes([a, b, c, d]),
                u32::from_le_bytes([f, g, h, i]),
            ],
        ) {
            return f32::from_bits(bits);
        }
    }
    let low = setting(e, 0x011c_cc08);
    let high = setting(e, 0x011c_cc88);
    let weather = e.mem.u32(sky + CURRENT);
    let length = typed_call!(
        cell_refs::FAMILY,
        0x004e_d230,
        cell_refs::reference_updates::teswater_get_step(e, weather, 3, high, low)
    );
    (x87_step(hours) / f64::from(length)).single()
}

// Typed from 0063d1d0
pub fn update(e: &mut Engine, sky: u32) {
    let climate = e.mem.u32(sky + CLIMATE);
    if climate == 0 {
        return;
    }
    if refresh_due(e, sky, climate) {
        refresh(e, sky);
    }
    let weather = choose(e, sky);
    select(e, sky, weather);
    let pct = progress(e, sky);
    e.mem.set_f32(sky + PERCENT, pct);
    if e.mem.u32(sky + FLAGS) & 8 != 0 {
        let delta = (x87_step(f64::from(pct)) - f64::from(e.mem.f32(sky + ACCEL_BEGIN))).value();
        let scale = (x87_step(f64::from(setting(e, 0x011c_cc28))) + 1.0).value();
        let begin = f64::from(e.mem.f32(sky + ACCEL_BEGIN));
        e.mem
            .set_f32(sky + PERCENT, (x87_step(scale) * delta + begin).single());
    }
    if f64::from(e.mem.f32(sky + PERCENT)) > e.global::<f64>(0x0101_2070) {
        e.mem.set_u32(sky + LAST, 0);
        e.mem.set_f32(sky + PERCENT, 1.0);
        typed_call!(FAMILY, 0x0063_e860, state::accelerate(e, sky, false));
    }
    typed_call!(FAMILY, 0x0063_ef20, hdr::update(e, sky));
}
