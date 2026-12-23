//! Weather, wind and climate accessors used by the sky update. Wind values
//! cross the ABI as single-precision words and are stored without arithmetic.
use engine_core::prelude::*;

// Typed from 0063c460
/// The global byte that makes the fog update skip its last, camera-distance step.
pub fn fog_distance_step_skipped(e: &mut Engine) -> u8 {
    e.global(0x0119_f188)
}

// Typed from 0063c470
/// The water volume used to choose fog parameters.
pub fn water_volume(e: &mut Engine) -> u32 {
    e.global(0x011c_7a3c)
}

// Typed from 0063c480
/// The current water surface height.
pub fn water_surface(e: &mut Engine) -> f32 {
    e.global(0x011c_7a5c)
}

// Typed from 0063c640
/// Publish the pair of wind state words.
pub fn store_wind_words(e: &mut Engine, first: u32, second: u32) {
    e.set_global(0x011f_95dc, first);
    e.set_global(0x011f_95dc + 4, second);
}

// Typed from 0063c660
/// Publish the interpolated wind speed.
pub fn store_wind_speed(e: &mut Engine, speed: f32) {
    e.set_global(0x011a_d824, speed);
}

// Typed from 0063c670
/// Publish both horizontal wind components.
pub fn store_wind_vector(e: &mut Engine, first: f32, second: f32) {
    e.set_global(0x011f_d884, first);
    e.set_global(0x011f_d884 + 4, second);
}

// Typed from 0063a610
/// Mark the cloud layer when the sky mode changes.
pub fn mark_clouds(e: &mut Engine, base: u32) {
    e.set(Ptr::new(base), super::layout::Clouds::bForceUpdate, 1);
}

// Typed from 0063c9f0
/// Invalidate all six cached climate times without changing other flags.
pub fn invalidate_climate_times(e: &mut Engine, base: u32) {
    let flags = e.mem.u32(base + 0x118);
    e.mem.set_u32(base + 0x118, flags | 0x3f00);
}

// Typed from 0063d000
/// Whether the climate displays Masser.
pub fn has_masser(e: &mut Engine, base: u32) -> bool {
    e.mem.u8(base + 0x55) & 0x80 != 0
}

// Typed from 0063d020
/// Whether the climate displays Secunda.
pub fn has_secunda(e: &mut Engine, base: u32) -> bool {
    e.mem.u8(base + 0x55) & 0x40 != 0
}

// Typed from 0063dd70
/// The sign bit marks a sky sound for removal.
pub fn sound_pending_removal(e: &mut Engine, base: u32) -> bool {
    e.mem.u32(base + 0x18) & 0x8000_0000 != 0
}

// Typed from 0063dd90
/// Keep the sound identifier while setting the pending-removal bit.
pub fn mark_sound_for_removal(e: &mut Engine, base: u32) {
    let data = e.mem.u32(base + 0x18);
    e.mem.set_u32(base + 0x18, data | 0x8000_0000);
}

// Typed from 0063dff0
/// Return the embedded weather sound list.
pub fn weather_sounds(_e: &mut Engine, base: u32) -> Ptr {
    Ptr::new(base.wrapping_add(0x1f8))
}

// Typed from 0063cfe0
/// Ask the embedded climate model for its geometry.
pub fn climate_geometry(e: &mut Engine, base: u32) -> u32 {
    e.vcall(base.wrapping_add(0x18), 0x14, &[]).u32()
}

// Typed from 0063d5c0
/// Choose weather from the climate’s embedded list.
pub fn pick_weather(e: &mut Engine, base: u32) -> Ptr {
    Ptr::new(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_27d0,
        crate::forms::weather_lists::choose_weather(e, Ptr::new(base.wrapping_add(0x30)))
    ))
}

// Typed from 0063b600
/// Copy the three channels in order, even when the input overlaps the layer.
pub fn set_cloud_color(e: &mut Engine, clouds: Ptr, layer: i32, source: u32) {
    let slot = super::clouds::color_slot(clouds, layer);
    copy_rgb(e, slot, source);
}

pub(super) fn copy_rgb(e: &mut Engine, slot: u32, source: u32) {
    for offset in [0, 4, 8] {
        let bits = e.mem.u32(source + offset);
        e.mem.set_u32(slot + offset, bits);
    }
}

// Typed from 0063bb40
/// Each weather colour has six packed samples, one per time of day.
pub fn color_sample(e: &mut Engine, weather: u32, color: i32, time: i32) -> u32 {
    packed_sample(e, weather.wrapping_add(0x108), color, time)
}

pub(super) fn packed_sample(e: &Engine, table: u32, color: i32, time: i32) -> u32 {
    let index = color.wrapping_mul(6).wrapping_add(time);
    e.mem.u32(table.wrapping_add_signed(index.wrapping_mul(4)))
}

// Typed from 0063c420
/// Read a fog parameter from the weather record.
pub fn fog_parameter(e: &mut Engine, weather: u32, index: i32) -> f32 {
    e.mem.f32(
        weather
            .wrapping_add(0xf0)
            .wrapping_add_signed(index.wrapping_mul(4)),
    )
}

// Typed from 0063cfa0
/// The signed upper bound admits negative indices, including the preceding entry.
pub fn climate_entry(_e: &mut Engine, climate: u32, index: i32) -> Ptr {
    if index >= 2 {
        return Ptr::NULL;
    }
    Ptr::new(
        climate
            .wrapping_add(0x38)
            .wrapping_add_signed(index.wrapping_mul(12)),
    )
}

// Typed from 0063e8f0
/// Entering fast travel drops the override. Leaving it clears only the travel bit.
pub fn set_fast_travel(e: &mut Engine, sky: u32, enabled: bool) {
    if enabled {
        e.mem.set_u32(sky + 0x1c, 0);
    }
    let flags = e.mem.u32(sky + 0x118);
    e.mem.set_u32(
        sky + 0x118,
        if enabled { flags | 0x10 } else { flags & !0x10 },
    );
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0063_b600, set_cloud_color(Ptr, i32, u32)),
        entry!(0x0063_bb40,color_sample(u32,i32,i32)->u32),
        entry!(0x0063_c420,fog_parameter(u32,i32)->f32),
        entry!(0x0063_cfa0,climate_entry(u32,i32)->Ptr),
        entry!(0x0063_e8f0, set_fast_travel(u32, bool)),
        entry!(0x0063_c460, fog_distance_step_skipped() -> u8),
        entry!(0x0063_c470, water_volume() -> u32),
        entry!(0x0063_c480, water_surface() -> f32),
        entry!(0x0063_c640, store_wind_words(u32, u32)),
        entry!(0x0063_c660, store_wind_speed(f32)),
        entry!(0x0063_c670, store_wind_vector(f32, f32)),
        entry!(0x0063_a610, mark_clouds(u32)),
        entry!(0x0063_c9f0, invalidate_climate_times(u32)),
        entry!(0x0063_d000, has_masser(u32) -> bool),
        entry!(0x0063_d020, has_secunda(u32) -> bool),
        entry!(0x0063_dd70, sound_pending_removal(u32) -> bool),
        entry!(0x0063_dd90, mark_sound_for_removal(u32)),
        entry!(0x0063_dff0, weather_sounds(u32) -> Ptr),
        entry!(0x0063_cfe0, climate_geometry(u32) -> u32),
        entry!(0x0063_d5c0, pick_weather(u32) -> Ptr),
    ]
}
