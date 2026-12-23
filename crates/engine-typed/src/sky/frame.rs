//! Per-frame sky dispatch, moon phase changes and flash timing.
use super::{
    climate, fog, palette, precipitation, run_006368f0, state, transition, weather_audio, wind,
    FAMILY,
};
use crate::{
    ai_queries, cell_refs, dispatch, draw, extra_data, game_update, native::to_float, save, scene,
};
use engine_core::prelude::*;
use engine_core::x87::x87_step;

const PLAYER: u32 = 0x011d_ea3c;
const CALENDAR: u32 = 0x011d_e7b8;
const FLAGS: u32 = 0x118;

fn parent_cell(e: &mut Engine, player: u32) -> u32 {
    typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, player)
    )
}

fn underwater(e: &mut Engine, player: u32) -> bool {
    if player == 0 || parent_cell(e, player) == 0 {
        return false;
    }
    let root = typed_call!(
        game_update::FAMILY,
        0x0045_c670,
        game_update::readers::world_root(e)
    );
    let child = typed_call!(
        game_update::FAMILY,
        0x0055_8310,
        game_update::readers::first_child(e, root)
    );
    let position = typed_call!(
        draw::FAMILY,
        0x0045_bb80,
        draw::packet::world_translate(e, child)
    );
    let surface = typed_call!(
        cell_refs::FAMILY,
        0x0057_b0a0,
        cell_refs::reference_streams::tes_object_refr_get_relevant_water_height(
            e,
            Ptr::new(player)
        )
    );
    e.mem.f32(position + 8) < surface
}

fn days(e: &mut Engine) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0086_7de0,
        dispatch::misc_018::fn_00867de0(e, Ptr::new(CALENDAR))
    )
}

fn phases(e: &mut Engine, sky: u32) {
    let changed = e.mem.u32(sky + FLAGS) & 0x20 != 0 && {
        let today = days(e);
        e.mem.u32(sky + 0x108) < today
    };
    let world = e.global::<u32>(0x011d_df38);
    if !changed
        && !typed_call!(
            extra_data::FAMILY,
            0x0042_ce10,
            extra_data::classes::flag_2_of_244(e, world)
        )
    {
        return;
    }
    let enabled = typed_call!(
        FAMILY,
        0x0063_68f0,
        run_006368f0::moon_phase_applies(e, sky)
    );
    for offset in [0x30, 0x34] {
        let moon = e.mem.u32(sky + offset);
        if moon != 0 && enabled && e.mem.u32(moon + 0x70) == 0 {
            let locked = transition::world_locked(e);
            e.mem.set_u32(moon + 0x70, u32::from(locked) + 1);
        }
    }
    let today = days(e);
    e.mem.set_u32(sky + 0x108, today);
}

fn fade(e: &mut Engine, sky: u32) {
    let zero = e.global::<f64>(0x0101_2060);
    if f64::from(e.mem.f32(sky + 0x100)) > zero {
        let now = typed_call!(
            scene::FAMILY,
            0x0082_5c00,
            scene::frame::word_at_14(e, Ptr::new(0x011f_6394))
        );
        let elapsed = now.wrapping_sub(e.mem.u32(sky + 0x104));
        let seconds = f64::from(transition::setting(e, 0x011c_cc34));
        let millis = e.global::<f64>(0x0101_7b70);
        let remaining =
            (x87_step(1.0) - x87_step(f64::from(elapsed)) / (x87_step(seconds) * millis)).value();
        e.mem.set_f32(sky + 0x100, to_float(remaining));
    }
    if f64::from(e.mem.f32(sky + 0x100)) < zero {
        e.mem.set_f32(sky + 0x100, 0.0);
    }
}

pub(super) fn components(e: &mut Engine, sky: u32, delta: f32, offsets: &[u32]) {
    for &offset in offsets {
        let component = e.mem.u32(sky + offset);
        if component != 0 {
            e.vcall(component, 12, &args![sky, delta]);
        }
    }
}
pub(super) fn publish_fog(e: &mut Engine, sky: u32) {
    typed_call!(
        cell_refs::FAMILY,
        0x004d_ce50,
        cell_refs::reference_lifecycle::renderer_test_renderer_getter(e, Ptr::new(sky + 0x48))
    );
}

// Typed from 0063ac70
pub fn update(e: &mut Engine, sky: u32, delta: f32) {
    state::timed(e, 0x1d8, |e| {
        let player = e.global::<u32>(PLAYER);
        if parent_cell(e, player) == 0 {
            return;
        }
        let hour = typed_call!(
            save::FAMILY,
            0x0086_7da0,
            save::calendar::calendar_get_hour(e, Ptr::new(CALENDAR))
        );
        e.mem.set_f32(sky + 0xec, hour);
        let player = e.global::<u32>(PLAYER);
        let flags = e.mem.u32(sky + FLAGS);
        let below = underwater(e, player);
        e.mem
            .set_u32(sky + FLAGS, if below { flags | 4 } else { flags & !4 });
        let world = e.global::<u32>(0x011d_df38);
        if e.mem.u32(sky + 0xf8) == 1
            && !typed_call!(
                extra_data::FAMILY,
                0x0042_ce10,
                extra_data::classes::flag_2_of_244(e, world)
            )
        {
            typed_call!(FAMILY, 0x0063_b0a0, state::short_update(e, sky, delta));
            return;
        }
        typed_call!(FAMILY, 0x0063_ca20, climate::rebuild(e, sky));
        if transition::world_locked(e) {
            let flags = e.mem.u32(sky + FLAGS);
            e.mem.set_u32(sky + FLAGS, flags | 1);
        }
        typed_call!(FAMILY, 0x0063_d1d0, transition::update(e, sky));
        typed_call!(FAMILY, 0x0063_b120, palette::update(e, sky));
        typed_call!(FAMILY, 0x0063_bce0, fog::update(e, sky));
        typed_call!(FAMILY, 0x0063_c490, wind::update_wind(e, sky));
        typed_call!(FAMILY, 0x0063_d5e0, weather_audio::update(e, sky));
        components(e, sky, delta, &[0x20, 0x24, 0x2c, 0x28]);
        phases(e, sky);
        components(e, sky, delta, &[0x30, 0x34]);
        let rain = e.mem.u32(sky + 0x38);
        if rain != 0 {
            typed_call!(
                FAMILY,
                0x0063_6ed0,
                precipitation::precipitation_update(e, Ptr::new(rain), delta)
            );
        }
        fade(e, sky);
        publish_fog(e, sky);
        let flags = e.mem.u32(sky + FLAGS);
        e.mem.set_u32(sky + FLAGS, flags & !3);
    });
}
