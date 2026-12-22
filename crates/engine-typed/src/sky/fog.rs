//! Fog distances, density, underwater colour and scene visibility.
use super::{clouds, colors, pointer_get, state, weather_fields, FAMILY};
use crate::{
    ai, ai_queries, cell_refs, dispatch, draw, draw_f, forms, game_update, native::to_float, scene,
};
use engine_core::x87::x87_step;
use engine_core::{prelude::*, typed::leaf};

const NEAR: u32 = 0xd4;
const FAR: u32 = 0xd8;
const POWER: u32 = 0xe8;
const DEFAULT_DISTANCE: u32 = 0x0103_17c4;

fn camera(e: &mut Engine) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x0045_c670,
        game_update::readers::world_root(e)
    )
}
fn forced(e: &mut Engine) -> bool {
    typed_call!(
        cell_refs::FAMILY,
        0x004e_3c40,
        cell_refs::fields::teswater_read_water_flag(e)
    ) != 0
}
fn cell_height(e: &mut Engine, player: u32) -> f32 {
    let cell = typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, player)
    );
    typed_call!(
        cell_refs::FAMILY,
        0x0054_71e0,
        cell_refs::reference_updates::tes_object_cell_get_water_height(e, Ptr::new(cell))
    )
}
fn camera_underwater(e: &mut Engine, water: u32) -> Option<f32> {
    if typed_call!(
        forms::FAMILY,
        0x004e_2180,
        forms::fields::read_water_underwater(e)
    ) == 0
        && !forced(e)
    {
        return None;
    }
    let root = camera(e);
    let node = typed_call!(
        game_update::FAMILY,
        0x0055_8310,
        game_update::readers::first_child(e, root)
    );
    let position = typed_call!(
        draw::FAMILY,
        0x0045_bb80,
        draw::packet::world_translate(e, node)
    );
    let z = e.mem.f32(position + 8);
    if water == 0 {
        return None;
    }
    if forced(e) {
        return Some(z);
    }
    let player = e.global::<u32>(0x011d_ea3c);
    (z < cell_height(e, player)).then_some(z)
}

fn set_hidden(e: &mut Engine, node: u32, hide: u8) {
    typed_call!(
        scene::FAMILY,
        0x0045_0f90,
        scene::trees::set_app_culled(e, Ptr::new(node), hide)
    );
}
fn cloud_bank(e: &mut Engine, sky: u32) -> u32 {
    typed_call!(
        ai_queries::FAMILY,
        0x0055_b980,
        ai_queries::queries::word_at_2c(e, sky)
    )
}
fn visibility(e: &mut Engine, sky: u32, hide: u8) {
    let bank = cloud_bank(e, sky);
    let count = typed_call!(
        FAMILY,
        0x0063_4830,
        clouds::clouds_get_num_layers(e, Ptr::new(bank))
    );
    for layer in 0..i32::from_ne_bytes(count.to_ne_bytes()) {
        let bank = cloud_bank(e, sky);
        let node = typed_call!(FAMILY, 0x0063_c440, state::cloud_node(e, bank, layer));
        set_hidden(e, node.addr(), hide);
    }
    let atmosphere = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, sky));
    let node = typed_call!(
        scene::FAMILY,
        0x0055_85e0,
        scene::frame::held_at_8(e, Ptr::new(atmosphere))
    );
    set_hidden(e, node, hide);
    let sun = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, sky));
    let node = typed_call!(
        scene::FAMILY,
        0x0055_85e0,
        scene::frame::held_at_8(e, Ptr::new(sun))
    );
    set_hidden(e, node, hide);
    let sun = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, sky));
    let node = typed_call!(
        dispatch::FAMILY,
        0x0043_b230,
        dispatch::scene::first_controller(e, Ptr::new(sun))
    );
    set_hidden(e, node.addr(), hide);
    let root = pointer_get(e, sky + 4);
    set_hidden(e, root, hide);
}

fn submerged(e: &mut Engine, sky: u32, water: u32, z: f32) {
    let near = typed_call!(
        cell_refs::FAMILY,
        0x004e_3d00,
        cell_refs::records::get_tes_water_form_f_underwater_fog_dist_near(e, Ptr::new(water))
    );
    e.mem.set_f32(sky + NEAR, near);
    let far = typed_call!(
        forms::FAMILY,
        0x0050_7b20,
        forms::fields::teseffectshader_read_f32_at_118(e, Ptr::new(water))
    );
    e.mem.set_f32(sky + FAR, far);
    e.mem.set_f32(sky + POWER, 1.0);
    let mut surface = typed_call!(FAMILY, 0x0063_c480, weather_fields::water_surface(e));
    let player = e.global::<u32>(0x011d_ea3c);
    if z < cell_height(e, player) {
        surface = cell_height(e, player);
    }
    let scale = e.global::<f32>(0x011c_cc60);
    let mut depth = ((x87_step(f64::from(surface)) - f64::from(z)) * f64::from(scale)).single();
    if f64::from(depth) > e.global::<f64>(0x0101_2070) {
        depth = 1.0;
    }
    e.with_stack(32, |e, temp| {
        let shallow = typed_call!(
            scene::FAMILY,
            0x004f_9bf0,
            scene::helpers::word_at_ac(e, Ptr::new(water))
        );
        let deep = typed_call!(
            ai::FAMILY,
            0x009e_e040,
            ai::operations::dialogue_package_get_actor_started_conversation(e, Ptr::new(water))
        )
        .addr();
        let sample = temp.addr();
        let inverse = to_float(1.0 - f64::from(depth));
        for (offset, word) in [
            (0, shallow),
            (4, deep),
            (8, 0),
            (12, 0),
            (16, inverse.to_bits()),
            (20, depth.to_bits()),
            (24, 0),
            (28, 0),
        ] {
            e.mem.set_u32(sample + offset, word);
        }
        typed_call!(
            FAMILY,
            0x0063_c690,
            colors::flash_color(e, sky, sky + 0x48, sample, 0.0)
        );
    });
    if matches!(e.mem.u32(sky + 0xf8), 2 | 3) {
        let half = e.global::<f64>(0x0101_1588);
        visibility(e, sky, u8::from(f64::from(depth) > half));
    }
}

fn sunlight(e: &mut Engine, sky: u32) -> f64 {
    let dawn = f64::from(typed_call!(FAMILY, 0x0063_b9b0, colors::dawn(e, sky)));
    let day = f64::from(typed_call!(
        forms::FAMILY,
        0x0059_5f50,
        forms::media::level_1(e, Ptr::new(sky))
    ));
    let evening = f64::from(typed_call!(
        forms::FAMILY,
        0x0059_5fc0,
        forms::media::level_2(e, Ptr::new(sky))
    ));
    let dusk = f64::from(typed_call!(FAMILY, 0x0063_ba30, colors::dusk(e, sky)));
    let hour = f64::from(e.mem.f32(sky + 0xec));
    let fraction = if dawn < hour && hour < day {
        ((x87_step(hour) - dawn) / (x87_step(day) - dawn)).value()
    } else if day <= hour && hour <= evening {
        1.0
    } else if evening < hour && hour < dusk {
        ((x87_step(dusk) - hour) / (x87_step(dusk) - evening)).value()
    } else {
        0.0
    };
    f64::from(to_float(fraction))
}

fn outside(e: &mut Engine, sky: u32, weather: u32) {
    let light = sunlight(e, sky);
    let dark = f64::from((x87_step(1.0) - light).single());
    let mix = |e: &mut Engine, source: u32, day: i32, night: i32| {
        let a = typed_call!(
            FAMILY,
            0x0063_c420,
            weather_fields::fog_parameter(e, source, day)
        );
        let b = typed_call!(
            FAMILY,
            0x0063_c420,
            weather_fields::fog_parameter(e, source, night)
        );
        (x87_step(f64::from(b)) * dark + x87_step(f64::from(a)) * light).value()
    };
    const PARAMETERS: [(u32, i32, i32); 3] = [(NEAR, 0, 2), (FAR, 1, 3), (POWER, 4, 5)];
    for (offset, day, night) in PARAMETERS {
        let value = mix(e, weather, day, night);
        e.mem.set_f32(sky + offset, to_float(value));
    }
    let previous = e.mem.u32(sky + 0x14);
    if previous == 0 {
        return;
    }
    for (offset, day, night) in PARAMETERS {
        let pct = f64::from(e.mem.f32(sky + 0xf4));
        let value = f64::from(e.mem.f32(sky + offset));
        e.mem.set_f32(sky + offset, to_float(value * pct));
        let rest = (x87_step(1.0) - f64::from(e.mem.f32(sky + 0xf4))).value();
        let old = mix(e, previous, day, night);
        let combined = (x87_step(old) * rest + f64::from(e.mem.f32(sky + offset))).single();
        e.mem.set_f32(sky + offset, combined);
    }
}

fn inside(e: &mut Engine, sky: u32, mode: u32) {
    let owner = e.global::<u32>(0x011d_ea10);
    let room = |e: &mut Engine| {
        typed_call!(
            ai::FAMILY,
            0x005f_36f0,
            ai::movement::word_at_34(e, Ptr::new(owner))
        )
    };
    if mode != 1 || owner == 0 || room(e) == 0 {
        let default = e.global::<f32>(DEFAULT_DISTANCE);
        e.mem.set_f32(sky + NEAR, default);
        e.mem.set_f32(sky + FAR, default);
        e.mem.set_f32(sky + POWER, 1.0);
        return;
    }
    let default = e.global::<f32>(DEFAULT_DISTANCE);
    let cell = room(e);
    let mut far = typed_call!(
        cell_refs::FAMILY,
        0x0054_4b10,
        cell_refs::cell_lighting::fog_far(e, cell)
    );
    let zero = e.global::<f64>(0x0101_2060);
    let limit = e.global::<f64>(0x0103_a480);
    if f64::from(far) <= zero || f64::from(far) > limit {
        far = default;
    }
    let cell = room(e);
    let mut near = typed_call!(
        cell_refs::FAMILY,
        0x0054_4ab0,
        cell_refs::cell_lighting::fog_near(e, cell)
    );
    if f64::from(near) <= zero || far < near {
        near = (x87_step(f64::from(far)) * e.global::<f64>(0x0104_ee90)).single();
    }
    e.mem.set_f32(sky + NEAR, near);
    e.mem.set_f32(sky + FAR, far);
    let cell = room(e);
    let power = typed_call!(
        cell_refs::FAMILY,
        0x0054_4b70,
        cell_refs::cell_lighting::fog_power(e, cell)
    );
    e.mem.set_f32(sky + POWER, power);
}

fn fit_camera(e: &mut Engine, sky: u32) {
    let root = camera(e);
    let plane = e.vcall(root, 0x100, &[]).f32();
    let slot = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, 0x0120_3144)
    );
    let limit = f64::from(e.mem.f32(slot));
    let far = f64::from(e.mem.f32(sky + FAR));
    let near = f64::from(e.mem.f32(sky + NEAR));
    let ratio = ((x87_step(far) - f64::from(plane)) / (x87_step(far) - limit)).single();
    let adjusted = (x87_step(near) - (x87_step(near) - limit) * f64::from(ratio)).single();
    e.mem.set_f32(sky + NEAR, adjusted);
    e.mem.set_f32(sky + FAR, plane);
    let clipped = typed_call!(
        draw_f::FAMILY,
        0x0040_ebd0,
        draw_f::helpers::float_min(e, plane, adjusted)
    );
    e.mem.set_f32(sky + NEAR, clipped);
}

// Typed from 0063bce0
pub fn update(e: &mut Engine, sky: u32) {
    let water = typed_call!(FAMILY, 0x0063_c470, weather_fields::water_volume(e));
    if let Some(z) = camera_underwater(e, water) {
        submerged(e, sky, water, z);
        return;
    }
    let weather = e.mem.u32(sky + 0x10);
    let mode = e.mem.u32(sky + 0xf8);
    if weather != 0 && matches!(mode, 2 | 3) {
        outside(e, sky, weather);
    } else {
        inside(e, sky, mode);
    }
    if typed_call!(
        FAMILY,
        0x0063_c460,
        weather_fields::fog_distance_step_skipped(e)
    ) == 0
    {
        fit_camera(e, sky);
    }
}
