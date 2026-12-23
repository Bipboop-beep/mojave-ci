//! Sky and cloud colours in preview, interior and weather-driven modes.
use super::{clouds, colors, weather_fields, FAMILY};
use crate::{ai, cell_refs, game_update, native::to_float};
use engine_core::{prelude::*, typed::leaf};

pub(super) fn interior(e: &mut Engine) -> u32 {
    let owner = e.global::<u32>(0x011d_ea10);
    if owner == 0 {
        return 0;
    }
    typed_call!(
        ai::FAMILY,
        0x005f_36f0,
        ai::movement::word_at_34(e, Ptr::new(owner))
    )
}

fn propagate(e: &mut Engine, sky: u32, mut source: u32, slots: &[u32]) {
    for &offset in slots {
        weather_fields::copy_rgb(e, sky + offset, source);
        source = sky + offset;
    }
}

fn paint_layers(e: &mut Engine, layers: u32, mut color: impl FnMut(&mut Engine, i32) -> u32) {
    if layers == 0 {
        return;
    }
    let mut layer = 0;
    loop {
        let count = typed_call!(
            FAMILY,
            0x0063_4830,
            clouds::clouds_get_num_layers(e, Ptr::new(layers))
        );
        if layer >= i32::from_ne_bytes(count.to_ne_bytes()) {
            break;
        }
        let rgb = color(e, layer);
        typed_call!(
            FAMILY,
            0x0063_b600,
            weather_fields::set_cloud_color(e, Ptr::new(layers), layer, rgb)
        );
        layer += 1;
    }
}

fn preview(e: &mut Engine, sky: u32, layers: u32) {
    let temp = e.mem.alloc(12);
    let red = e.global::<f32>(0x0101_ffc0);
    let other = e.global::<f32>(0x0101_9de0);
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, temp, red, other, other)
    );
    weather_fields::copy_rgb(e, sky + 0x6c, temp);
    let warm = e.global::<f32>(0x0102_1f44);
    let blue = e.global::<f32>(0x0104_ee30);
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, temp, warm, warm, blue)
    );
    weather_fields::copy_rgb(e, sky + 0x60, temp);
    paint_layers(e, layers, |e, _| {
        let gray = e.global::<f32>(0x0101_e2bc);
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, temp, gray, gray, gray)
        );
        temp
    });
    e.mem.free(temp);
    propagate(e, sky, 0x011f_4998, &[0xc0, 0x9c, 0x78, 0x3c, 0x48, 0x90]);
}

fn indoor(e: &mut Engine, sky: u32, layers: u32) {
    let cell = interior(e);
    typed_call!(
        cell_refs::FAMILY,
        0x0054_4890,
        cell_refs::cell_lighting::directional_rgb(e, cell, sky + 0x6c)
    );
    let cell = interior(e);
    typed_call!(
        cell_refs::FAMILY,
        0x0054_47b0,
        cell_refs::cell_lighting::ambient_rgb(e, cell, sky + 0x60)
    );
    let cell = interior(e);
    typed_call!(
        cell_refs::FAMILY,
        0x0054_4a30,
        cell_refs::cell_lighting::fog_rgb(e, cell, sky + 0x48)
    );
    propagate(e, sky, sky + 0x48, &[0xc0, 0x9c, 0x78, 0x3c, 0x90]);
    paint_layers(e, layers, |_, _| sky + 0x48);
}

fn scaled_flash(e: &mut Engine, flash: f32, key: u32) -> f32 {
    let scale = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, key)
    );
    to_float(f64::from(flash) * f64::from(e.mem.f32(scale)))
}

fn outdoor(e: &mut Engine, sky: u32, layers: u32) {
    let current = e.mem.u32(sky + 0x10);
    let last = e.mem.u32(sky + 0x14);
    let pct = e.mem.u32(sky + 0xf4);
    let flash = e.mem.f32(sky + 0x100);
    let sample = e.mem.alloc(0x20);
    let first = e.mem.alloc(4);
    let second = e.mem.alloc(4);
    typed_call!(
        FAMILY,
        0x0063_b630,
        colors::color_weights(e, sky, sample, current, pct, first, second)
    );
    for index in 0..10u32 {
        typed_call!(
            FAMILY,
            0x0063_bab0,
            colors::sky_colors(
                e,
                sky,
                sample,
                current,
                last,
                crate::word_as(index),
                first,
                second
            )
        );
        let light = match (last, index) {
            (0, 3) => scaled_flash(e, flash, 0x011c_cbc0),
            (0, 4) => scaled_flash(e, flash, 0x011c_cccc),
            _ => 0.0,
        };
        typed_call!(
            FAMILY,
            0x0063_c690,
            colors::flash_color(e, sky, sky + 0x3c + 12 * index, sample, light)
        );
    }
    if layers != 0 {
        let temp = e.mem.alloc(12);
        paint_layers(e, layers, |e, layer| {
            typed_call!(
                FAMILY,
                0x0063_bb70,
                colors::cloud_colors(e, sky, sample, current, last, layer, first, second)
            );
            let light = if last == 0 && layer == 0 { flash } else { 0.0 };
            typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, temp, 0.0, 0.0, 0.0)
            );
            typed_call!(
                FAMILY,
                0x0063_c690,
                colors::flash_color(e, sky, temp, sample, light)
            );
            temp
        });
        e.mem.free(temp);
    }
    for block in [sample, first, second] {
        e.mem.free(block);
    }
    weather_fields::copy_rgb(e, sky + 0xc0, sky + 0x6c);
}

// Typed from 0063b120
pub fn update(e: &mut Engine, sky: u32) {
    let mode = e.mem.u32(sky + 0xf8);
    let layers = e.mem.u32(sky + 0x2c);
    match mode {
        0 => preview(e, sky, layers),
        1 if interior(e) != 0 => indoor(e, sky, layers),
        _ => outdoor(e, sky, layers),
    }
}
