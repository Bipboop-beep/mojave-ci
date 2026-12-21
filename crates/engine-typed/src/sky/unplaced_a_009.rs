//! Sun occlusion and billboard helpers converted from batch `unplaced-a-009`.

use engine_core::x87::{x87_div, x87_load32, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{entry, typed_call, AbiFn, Engine, Ptr};

use super::{pointer_get, pointer_set, FAMILY};
use crate::{ai, cell_refs, dispatch, distant_terrain, pathing, scene, shader};

/// Source path passed to the sun occlusion scope timer.
const SUN_SOURCE_FILE_NAME: u32 = 0x0104_f2ac;
/// Double-precision scale factor (`25.0`) used around the sun occlusion query.
const SCALE_25: u32 = 0x0104_f2f0;
/// RTTI descriptor checked when resetting sun billboard texture properties.
const SHADER_RTTI_KEY: u32 = 0x0120_05b8;
/// Default texture filename reference assigned during billboard texture reset.
const DEFAULT_TEXTURE_NAME: u32 = 0x011f_49e0;

/// Fetches property slot 3 on the object stored in the `NiPointer` at `member`.
fn property_3(e: &mut Engine, member: u32) -> u32 {
    let object = pointer_get(e, member);
    typed_call!(
        cell_refs::FAMILY,
        0x00a5_9d30,
        cell_refs::scenegraph::get_property(e, object, 3)
    )
}

// Typed from 006427a0
/// Stores a float value at offset `+0x98`, quieting signaling NaNs as x87 `FLD`/`FSTP` does.
pub fn set_billboard_radius(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(0x98),
        x87_quiet_bits(value.to_bits()),
    );
}

// Typed from 006426a0
/// Joins the draw thread, opens a frame draw pass, and runs the sun occlusion query while
/// scaling the billboard radius at `+0x98` down and back up by `25.0`.
pub fn sun_occlusion_query(e: &mut Engine, this: Ptr, first: u32, accumulator: Ptr, third: u32) {
    engine_core::draw_thread::finish_at(e, 0x0064_26a0);
    engine_core::native_draw::pass(e, engine_core::native_draw::Pass::Frame, |e| {
        sun_occlusion_query_body(e, this, first, accumulator, third);
    });
}

fn sun_occlusion_query_body(e: &mut Engine, this: Ptr, first: u32, accumulator: Ptr, third: u32) {
    e.with_stack(4, |e, timer| {
        typed_call!(
            scene::FAMILY,
            0x0040_4eb0,
            scene::helpers::scope_enter(e, timer, 0x21, 1, SUN_SOURCE_FILE_NAME, 0x222)
        );
        let object = typed_call!(
            distant_terrain::FAMILY,
            0x006f_a820,
            distant_terrain::runs::held_at_10(e, this)
        );
        if object != 0 && e.mem.u8(this.addr() + 0x24) != 0 && !accumulator.is_null() {
            pointer_set(e, this.addr() + 0x28, accumulator.addr());
            let object = typed_call!(
                distant_terrain::FAMILY,
                0x006f_a820,
                distant_terrain::runs::held_at_10(e, this)
            );
            let value = x87_load32(
                typed_call!(
                    ai::FAMILY,
                    0x008d_01e0,
                    ai::run_008cfbc0::speed(e, Ptr::new(object))
                )
                .to_bits(),
            );
            let scale = e.global::<f64>(SCALE_25);
            let lowered = x87_quiet_bits(x87_store32(x87_div(value, scale)));
            typed_call!(
                FAMILY,
                0x0064_27a0,
                set_billboard_radius(e, Ptr::new(object), f32::from_bits(lowered))
            );
            typed_call!(
                shader::FAMILY,
                0x00b6_4bf0,
                shader::accumulator_passes::sun_occlusion(
                    e,
                    accumulator.cast(),
                    object,
                    first,
                    third,
                )
            );
            let value = x87_load32(
                typed_call!(
                    ai::FAMILY,
                    0x008d_01e0,
                    ai::run_008cfbc0::speed(e, Ptr::new(object))
                )
                .to_bits(),
            );
            let scale = e.global::<f64>(SCALE_25);
            let raised = x87_quiet_bits(x87_store32(x87_mul(value, scale)));
            typed_call!(
                FAMILY,
                0x0064_27a0,
                set_billboard_radius(e, Ptr::new(object), f32::from_bits(raised))
            );
        }
        typed_call!(
            scene::FAMILY,
            0x0040_4ee0,
            scene::helpers::scope_leave(e, timer)
        );
    });
}

// Typed from 00642860
/// Enables sun occlusion updates by setting `+0x24` and refreshing the held accumulator at `+0x28`.
pub fn enable_occlusion_tests(e: &mut Engine, this: Ptr) {
    e.mem.set_u8(this.addr() + 0x24, 1);
    let object = pointer_get(e, this.addr() + 0x28);
    if object != 0 {
        typed_call!(
            shader::FAMILY,
            0x00b6_4d60,
            shader::bound_pass::update(e, Ptr::new(object))
        );
    }
}

// Typed from 00642890
/// Disables sun occlusion updates by clearing the flag at `+0x24`.
pub fn disable_occlusion_tests(e: &mut Engine, this: Ptr) {
    e.mem.set_u8(this.addr() + 0x24, 0);
}

// Typed from 006428b0
/// Returns the float at `+0x6C` of property 3 on the object at `+0x14` if its kind is `0xD`,
/// otherwise `0.0`.
pub fn sun_glare_property_value(e: &mut Engine, this: Ptr) -> f32 {
    let member = this.addr() + 0x14;
    let matches = if property_3(e, member) == 0 {
        false
    } else {
        let prop = property_3(e, member);
        typed_call!(
            pathing::FAMILY,
            0x0044_1110,
            pathing::location::world_space(e, crate::word_as(prop))
        ) == 0xd
    };
    let prop = if matches { property_3(e, member) } else { 0 };
    if prop != 0 {
        f32::from_bits(x87_quiet_bits(e.mem.u32(prop + 0x6c)))
    } else {
        0.0
    }
}

// Typed from 00642940
/// Resets the base texture map and filename on property 3 of the billboard objects at `+0x10`
/// and `+0x14` when they cast to the expected shader property type.
pub fn reset_sun_billboard_textures(e: &mut Engine, this: Ptr) {
    for member in [this.addr() + 0x10, this.addr() + 0x14] {
        let prop = property_3(e, member);
        let found = typed_call!(
            dispatch::FAMILY,
            0x0065_3270,
            dispatch::scene::cast_if(e, SHADER_RTTI_KEY, prop)
        );
        if found != 0 {
            typed_call!(
                FAMILY,
                0x0063_48e0,
                super::clouds::base_map_assign(e, Ptr::new(found), 0)
            );
            typed_call!(
                FAMILY,
                0x0063_4900,
                super::clouds::file_name_assign(e, Ptr::new(found), DEFAULT_TEXTURE_NAME)
            );
        }
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0064_26a0, sun_occlusion_query(Ptr, u32, Ptr, u32)),
        entry!(0x0064_27a0, set_billboard_radius(Ptr, f32)),
        entry!(0x0064_2860, enable_occlusion_tests(Ptr)),
        entry!(0x0064_2890, disable_occlusion_tests(Ptr)),
        entry!(0x0064_28b0, sun_glare_property_value(Ptr) -> f32),
        entry!(0x0064_2940, reset_sun_billboard_textures(Ptr)),
    ]
}
