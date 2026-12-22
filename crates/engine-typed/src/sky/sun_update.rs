//! `Sun::Update` (`00641830`): the sun's height, brightness and glare from the hour, the light that
//! follows it, and the light's angles indoors.
//!
//! Each step of the float maths goes through the [`engine_core::x87`] helpers, in the exe's order, so it
//! rounds as the thread's control word says.

use engine_core::extend::SunLightSeam;
use engine_core::prelude::*;

use super::pointer_get;
use super::sun::setting_value;
use engine_core::{entry, layout, typed_call, AbiFn};

layout! {
    /// `Sun` (Xbox PDB), 0x2c bytes (`Sky::Initialize` allocates 0x2c).
    pub struct Sun: 0x2C {
        /// `SkyObject::spRoot` (Xbox PDB).
        0x04 spRoot: u32,
        /// `spSunBaseNode` (Xbox PDB): `NiPointer<NiBillboardNode>`.
        0x08 spSunBaseNode: u32,
        /// `spSunGlareNode` (Xbox PDB): `NiPointer<NiBillboardNode>`.
        0x0C spSunGlareNode: u32,
        /// `spSunBase` (Xbox PDB): `NiPointer<NiTriShape>`.
        0x10 spSunBase: u32,
        /// `spSunGlare` (Xbox PDB): `NiPointer<NiTriShape>`.
        0x14 spSunGlare: u32,
        /// `pSunGlarePick` (Xbox PDB): `NiPick*`.
        0x18 pSunGlarePick: u32,
        /// `spLight` (Xbox PDB): `NiPointer<NiDirectionalLight>`.
        0x1C spLight: u32,
        /// `fGlareScale` (Xbox PDB).
        0x20 fGlareScale: f32,
        /// `bDoOcclusionTests` (Xbox PDB).
        0x24 bDoOcclusionTests: bool,
        /// `spSunAccumulator` (Xbox PDB): `NiPointer<BSShaderAccumulator>`.
        0x28 spSunAccumulator: u32,
    }
}

/// The scope timer (`00404eb0`: kind, 1, file, line; `00404ee0` ends it) and the file name
/// it is given (`0104f2ac`).
const SUN_SOURCE_FILE_NAME: u32 = 0x0104_f2ac;
/// The `NiPoint3` the normals and the starting direction are copied from (`011f426c`).
const ZERO_POINT: u32 = 0x011f_426c;
/// The identity matrix (`011a9448`, nine words).
const IDENTITY_MATRIX: u32 = 0x011a_9448;
/// The pointer global (`011dea10`) whose `+0x34` (`005f36f0`) is the cell `Update`'s
/// interior branch reads and whose `+0xc` (`0084e3a0`) gates the occlusion; the cell's two
/// angles (`00544910`, `00544970`; whole numbers) and the degrees-to-radians `double`
/// (`01023128`).
const TES: u32 = 0x011d_ea10;
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
/// The interior sun angle (`0104f2a8`, a `float`).
const INTERIOR_ANGLE: u32 = 0x0104_f2a8;
/// `double`s: 2.0 (`01011590`), 0.5 (`01011588`), 24.0 (`010356d8`), 1.0 (`01012070`).
const TWO: u32 = 0x0101_1590;
const HALF: u32 = 0x0101_1588;
const HOURS_PER_DAY: u32 = 0x0103_56d8;
const ONE: u32 = 0x0101_2070;
/// Settings (their `float`s through `00403e20`, or `00450410` which answers the value in
/// `ST0`): the transition length (`011ccea4`), the sun's height (`011cce94`), its distance
/// (`011ccf0c`), the light's height (`011cceb4`), the glare step (`011cceec`) and the glare
/// limit (`011ccec0`).
const TRANSITION_SETTING: u32 = 0x011c_cea4;
const HEIGHT_SETTING: u32 = 0x011c_ce94;
const DISTANCE_SETTING: u32 = 0x011c_cf0c;
const LIGHT_HEIGHT_SETTING: u32 = 0x011c_ceb4;
const GLARE_STEP_SETTING: u32 = 0x011c_ceec;
const GLARE_LIMIT_SETTING: u32 = 0x011c_cec0;
/// The occlusion curve `004dd130` (`cdecl`, two `float`s; `ST0`) and its second argument
/// (`010162c0`, a `float`).
const OCCLUSION_EXPONENT: u32 = 0x0101_62c0;

/// A `float` loaded with `FLD dword` and pushed or stored with `FSTP dword`.
fn copied_float(e: &Engine, address: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(address))
}

/// `Update`'s light orientation outside the exterior modes (sky modes 0 and 1): the
/// identity, turned by the current cell's two angles (degrees, `004a0c90` and the Y
/// rotation, multiplied) when the holder at `011dea10` has a cell, else with elements
/// (1, 0) and (2, 0) set to `0104f2a8`; it becomes the light's rotation, and the light takes
/// the sky's colours at `+0x60`, `+0x6c` and `SunSpecularColor`.
fn update_interior_light(e: &mut Engine, base: u32, sky: u32) {
    e.with_stack(0x24 * 3, |e, frame| {
        let matrix = frame.addr();
        let turn = matrix + 0x24;
        let product = matrix + 0x48;
        for word in 0..9 {
            let value = e.mem.u32(IDENTITY_MATRIX + 4 * word);
            e.mem.set_u32(matrix + 4 * word, value);
        }
        let holder = e.global::<u32>(TES);
        let cell = if holder != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x005f_36f0,
                crate::ai::movement::word_at_34(e, crate::word_as(holder))
            )
            .into_ret()
            .u32()
        } else {
            0
        };
        if cell != 0 {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, turn));
            let to_radians = e.global::<f64>(DEGREES_TO_RADIANS);
            let first = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_4910,
                crate::cell_refs::cell_lighting::direction_xy(e, crate::word_as(cell))
            )
            .into_ret()
            .u32();
            let angle = x87_store32(x87_mul(f64::from(first), to_radians));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_0c90,
                crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                    e,
                    crate::word_as(matrix),
                    crate::word_as(x87_quiet_bits(angle))
                )
            );
            let second = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_4970,
                crate::cell_refs::cell_lighting::direction_z(e, crate::word_as(cell))
            )
            .into_ret()
            .u32();
            let angle = x87_store32(x87_mul(f64::from(second), to_radians));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_f850,
                crate::cell_refs::model_requests::ni_matrix3_make_y_rotation(
                    e,
                    crate::word_as(turn),
                    crate::word_as(x87_quiet_bits(angle))
                )
            );
            let made = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_f8d0,
                crate::dispatch::math::multiply(
                    e,
                    crate::word_as(matrix),
                    crate::word_as(product),
                    crate::word_as(turn)
                )
            )
            .addr();
            for word in 0..9 {
                let value = e.mem.u32(made + 4 * word);
                e.mem.set_u32(matrix + 4 * word, value);
            }
        } else {
            for row in [1u32, 2] {
                let angle = copied_float(e, INTERIOR_ANGLE);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0064_2660,
                    crate::forms::unplaced_a_006::matrix3_set_entry(
                        e,
                        crate::word_as(matrix),
                        crate::word_as(row),
                        crate::word_as(0u32),
                        crate::word_as(angle)
                    )
                );
            }
        }
        let light = pointer_get(e, base + 0x1c);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fa80,
            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                crate::word_as(light),
                crate::word_as(matrix)
            )
        );
    });
    set_light_colors(e, base, sky);
}

/// The light's three colours from the sky (`+0x60`, `+0x6c`, `SunSpecularColor`).
fn set_light_colors(e: &mut Engine, base: u32, sky: u32) {
    let color = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_a950,
        crate::cell_refs::fields::sky_member_address_at_60(e, crate::word_as(sky))
    )
    .into_ret()
    .u32();
    let light = pointer_get(e, base + 0x1c);
    typed_call!(
        crate::forms::FAMILY,
        0x004b_c280,
        crate::forms::record_values::update_offset(e, crate::word_as(light), crate::word_as(color))
    );
    let color = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b5d0,
        crate::dispatch::scene::loaded_lock(e, crate::word_as(sky))
    )
    .into_ret()
    .u32();
    let light = pointer_get(e, base + 0x1c);
    typed_call!(
        crate::game_update::FAMILY,
        0x004b_c2e0,
        crate::game_update::cell_frame::light_set_color(
            e,
            crate::word_as(light),
            crate::word_as(color)
        )
    );
    let color = typed_call!(
        crate::forms::FAMILY,
        0x0051_4f30,
        crate::forms::fields::tesobjectbook_member_address_at_c0(e, crate::word_as(sky))
    )
    .into_ret()
    .u32();
    let light = pointer_get(e, base + 0x1c);
    typed_call!(
        crate::forms::FAMILY,
        0x0050_dd50,
        crate::forms::file_records::update_after_change(
            e,
            crate::word_as(light),
            crate::word_as(color)
        )
    );
}

/// A quad's sky shader property (property 3 of type 0xd), else 0, read as the code does.
fn quad_sky_property(e: &mut Engine, slot: u32) -> u32 {
    let property = |e: &mut Engine| {
        let shape = pointer_get(e, slot);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(
                e,
                crate::word_as(shape),
                crate::word_as(3u32)
            )
        )
        .into_ret()
        .u32()
    };
    let is_sky = if property(e) == 0 {
        false
    } else {
        let found = property(e);
        typed_call!(
            crate::pathing::FAMILY,
            0x0044_1110,
            crate::pathing::location::world_space(e, crate::word_as(found))
        )
        .into_ret()
        .u32()
            == 0xd
    };
    if is_sky {
        property(e)
    } else {
        0
    }
}

/// The quad's vertex colour: the sky's colour at `+0x78` with alpha `alpha` (each word
/// read through `00461110` again).
fn set_quad_color(e: &mut Engine, property: u32, sky: u32, alpha: u32) {
    let alpha = x87_quiet_bits(alpha);
    let mut words = [0u32; 3];
    for word in [2usize, 1, 0] {
        let color = typed_call!(
            crate::forms::FAMILY,
            0x0046_1110,
            crate::forms::unplaced_members::member_78(e, crate::word_as(sky))
        )
        .into_ret()
        .u32();
        words[word] = copied_float(e, color + 4 * word as u32);
    }
    e.with_stack(16, |e, local| {
        let made = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(
                e,
                crate::word_as(local.addr()),
                crate::word_as(words[0]),
                crate::word_as(words[1]),
                crate::word_as(words[2]),
                crate::word_as(alpha)
            )
        )
        .into_ret()
        .u32();
        for word in 0..4 {
            let value = e.mem.u32(made + 4 * word);
            e.mem.set_u32(property + 0x60 + 4 * word, value);
        }
    });
}

// Typed from 00641830
/// `Sun::Update` (engine map; `thiscall`, two words: the sky, the time), inside a scope
/// timer (kind 0x21, line 0x12c). The base update `008d0600`. In sky modes 0 and 1 only the
/// light is oriented (see `update_interior_light`). In modes 3 and 2:
/// - the root is hidden unless its node is visible (`006366b0`);
/// - from the sunrise and sunset middles (the averages of their begin and end hours) and
///   half the transition setting, the sun's brightness `f` is 0 before the sunrise starts
///   or after the sunset ends, rises over the sunrise, falls over the sunset and is 1
///   between (each test as the code's flag tests have it, NaN included);
/// - the base quad's vertex colour is the sky's `+0x78` colour with alpha `f`, the glare's
///   with alpha the weathers' fades (`004ed230(4, pct * f, 0)` of the current weather plus
///   `004ed230(4, (1 - pct) * f, 0)` of the last);
/// - the sun's height follows the hour (rising over the day, falling after the sunset and
///   before the sunrise) times the height setting; the root and the glare node move to
///   (height, distance setting, `00408860(height setting) - 00408860(height)`); the light
///   turns towards `(-height, distance, light height)` normalised (port-added: from the sky's
///   discs instead with [`SunLightSeam`]), and takes the sky's colours;
/// - when the holder at `011dea10` has its `+0xc`, the glare scale moves by the glare step
///   (the step setting times the time) towards the occlusion (`004dd130(1 - occlusion, 2)`)
///   or down to 0 below the glare limit; the glare node shows with that scale, or hides;
/// - the sun base node is hidden while the sky's flag 4 is set.
pub fn sun_update(e: &mut Engine, this: Ptr<Sun>, sky: u32, time: f32) {
    let base = this.addr();
    let timer = e.mem.alloc(8);
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4eb0,
        crate::scene::helpers::scope_enter(
            e,
            crate::word_as(timer),
            crate::word_as(0x21u32),
            crate::word_as(1u32),
            crate::word_as(SUN_SOURCE_FILE_NAME),
            crate::word_as(0x12cu32)
        )
    );
    sun_update_body(e, base, sky, time);
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4ee0,
        crate::scene::helpers::scope_leave(e, crate::word_as(timer))
    );
    e.mem.free(timer);
}

fn sun_update_body(e: &mut Engine, base: u32, sky: u32, time: f32) {
    // The direction local starts as the point at 011f426c.
    let mut direction = [0u32; 3];
    for (word, slot) in direction.iter_mut().enumerate() {
        *slot = e.mem.u32(ZERO_POINT + 4 * word as u32);
    }
    let hour = x87_store32(
        typed_call!(
            crate::ai::FAMILY,
            0x0096_6a20,
            crate::ai::playercharacter_p3::fn_00966a20(e, crate::word_as(sky))
        )
        .into_ret()
        .f64(),
    );
    typed_call!(
        crate::ai::FAMILY,
        0x008d_0600,
        crate::ai::process_lists::print_lists(
            e,
            crate::word_as(base),
            crate::word_as(sky),
            crate::word_as(x87_quiet_bits(time.to_bits()))
        )
    );
    if typed_call!(
        crate::scene::FAMILY,
        0x0047_6c90,
        crate::scene::frame::word_at_f8(e, crate::word_as(sky))
    )
    .into_ret()
    .u32()
        == 0
    {
        update_interior_light(e, base, sky);
        return;
    }
    if typed_call!(
        crate::scene::FAMILY,
        0x0047_6c90,
        crate::scene::frame::word_at_f8(e, crate::word_as(sky))
    )
    .into_ret()
    .u32()
        == 1
    {
        update_interior_light(e, base, sky);
        return;
    }
    let exterior = typed_call!(
        crate::scene::FAMILY,
        0x0047_6c90,
        crate::scene::frame::word_at_f8(e, crate::word_as(sky))
    )
    .into_ret()
    .u32()
        == 3
        || typed_call!(
            crate::scene::FAMILY,
            0x0047_6c90,
            crate::scene::frame::word_at_f8(e, crate::word_as(sky))
        )
        .into_ret()
        .u32()
            == 2;
    if !exterior {
        return;
    }
    let root = pointer_get(e, base + 4);
    let visible = typed_call!(
        crate::sky::FAMILY,
        0x0063_66b0,
        crate::sky::runs::test_flag_0x20(e, crate::word_as(root))
    )
    .into_ret()
    .u8();
    let root = pointer_get(e, base + 4);
    typed_call!(
        crate::scene::FAMILY,
        0x0045_0f90,
        crate::scene::trees::set_app_culled(
            e,
            crate::word_as(root),
            crate::word_as((visible == 0) as u32)
        )
    );

    let two = e.global::<f64>(TWO);
    let rise_end = typed_call!(
        crate::forms::FAMILY,
        0x0059_5f50,
        crate::forms::media::level_1(e, crate::word_as(sky))
    )
    .into_ret()
    .f64();
    let rise_begin = typed_call!(
        crate::forms::FAMILY,
        0x0059_5ea0,
        crate::forms::media::level_0(e, crate::word_as(sky))
    )
    .into_ret()
    .f64();
    let rise_middle = x87_store32(x87_div(x87_add(rise_begin, rise_end), two));
    let set_end = typed_call!(
        crate::forms::FAMILY,
        0x0059_6030,
        crate::forms::media::level_3(e, crate::word_as(sky))
    )
    .into_ret()
    .f64();
    let set_begin = typed_call!(
        crate::forms::FAMILY,
        0x0059_5fc0,
        crate::forms::media::level_2(e, crate::word_as(sky))
    )
    .into_ret()
    .f64();
    let set_middle = x87_store32(x87_div(x87_add(set_begin, set_end), two));
    let transition = setting_value(e, TRANSITION_SETTING);
    let half = x87_store32(x87_mul(x87_load32(transition), e.global::<f64>(HALF)));
    let m = x87_m32;
    let rise_low = x87_store32(x87_sub(m(rise_middle), m(half)));
    let rise_high = x87_store32(x87_add(m(rise_middle), m(half)));
    let set_low = x87_store32(x87_sub(m(set_middle), m(half)));
    let set_high = x87_store32(x87_add(m(set_middle), m(half)));
    let h = m(hour);

    // The brightness.
    let mut brightness = 1.0f32.to_bits();
    // FCOMPP, TEST AH,1: the jump is taken when hour < rise_low or unordered.
    if !(h >= m(rise_low) && m(set_high) >= h) {
        brightness = 0.0f32.to_bits();
    } else if h > m(rise_low) && m(rise_high) > h {
        brightness = x87_store32(x87_div(
            x87_sub(h, m(rise_low)),
            x87_sub(m(rise_high), m(rise_low)),
        ));
    } else if h > m(set_low) && m(set_high) > h {
        let fraction = x87_div(x87_sub(h, m(set_low)), x87_sub(m(set_high), m(set_low)));
        brightness = x87_store32(x87_sub(1.0, fraction));
    }

    // The weathers' fade of the glare.
    let current = typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(sky))
    )
    .into_ret()
    .u32();
    let last = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(sky))
    )
    .into_ret()
    .u32();
    let percent = x87_store32(
        typed_call!(
            crate::forms::FAMILY,
            0x0064_47d0,
            crate::forms::fields::combatformulas_read_f32_at_f4(e, crate::word_as(sky))
        )
        .into_ret()
        .f64(),
    );
    let zero = 0.0f32.to_bits();
    let current_fade = if current != 0 {
        let amount = x87_store32(x87_mul(m(percent), m(brightness)));
        let fade = typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_d230,
            crate::cell_refs::reference_updates::teswater_get_step(
                e,
                crate::word_as(current),
                crate::word_as(4u32),
                crate::word_as(x87_quiet_bits(amount)),
                crate::word_as(zero)
            )
        )
        .into_ret()
        .f64();
        x87_store32(fade)
    } else {
        x87_quiet_bits(brightness)
    };
    let last_fade = if last != 0 {
        let amount = x87_store32(x87_mul(x87_sub(1.0, m(percent)), m(brightness)));
        let fade = typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_d230,
            crate::cell_refs::reference_updates::teswater_get_step(
                e,
                crate::word_as(last),
                crate::word_as(4u32),
                crate::word_as(x87_quiet_bits(amount)),
                crate::word_as(zero)
            )
        )
        .into_ret()
        .f64();
        x87_store32(fade)
    } else {
        zero
    };
    let glare_alpha = x87_store32(x87_add(m(current_fade), m(last_fade)));

    let property = quad_sky_property(e, base + 0x10);
    if property != 0 {
        set_quad_color(e, property, sky, brightness);
    }
    let property = quad_sky_property(e, base + 0x14);
    if property != 0 {
        set_quad_color(e, property, sky, glare_alpha);
    }

    // The sun's height.
    let mut height = 0.0f32.to_bits();
    let hours_per_day = e.global::<f64>(HOURS_PER_DAY);
    let one = e.global::<f64>(ONE);
    if h > m(rise_low) && m(set_high) > h {
        let fraction = x87_store32(x87_div(
            x87_sub(h, m(rise_low)),
            x87_sub(m(set_high), m(rise_low)),
        ));
        let factor = x87_sub(1.0, x87_mul(m(fraction), two));
        let scale = setting_value(e, HEIGHT_SETTING);
        height = x87_store32(x87_mul(x87_load32(scale), factor));
    } else if m(set_high) <= h {
        // FCOMPP of set_high against the hour, TEST AH,0x41, JP: below or equal, ordered.
        let numerator = x87_sub(h, m(set_high));
        let denominator = x87_sub(hours_per_day, x87_sub(m(set_high), m(rise_low)));
        let fraction = x87_store32(x87_div(numerator, denominator));
        let factor = x87_sub(x87_mul(m(fraction), two), one);
        let scale = setting_value(e, HEIGHT_SETTING);
        height = x87_store32(x87_mul(x87_load32(scale), factor));
    } else if m(rise_low) >= h {
        // FCOMPP of rise_low against the hour, TEST AH,1, JNZ: skipped when below or
        // unordered.
        let numerator = x87_add(x87_sub(hours_per_day, m(set_high)), h);
        let denominator = x87_sub(hours_per_day, x87_sub(m(set_high), m(rise_low)));
        let fraction = x87_store32(x87_div(numerator, denominator));
        let factor = x87_sub(x87_mul(m(fraction), two), one);
        let scale = setting_value(e, HEIGHT_SETTING);
        height = x87_store32(x87_mul(x87_load32(scale), factor));
    }
    direction[0] = x87_quiet_bits(height);
    direction[1] = x87_store32(
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_0410,
            crate::cell_refs::methods::tes_query_setting_value_address_float(
                e,
                crate::word_as(DISTANCE_SETTING)
            )
        )
        .into_ret()
        .f64(),
    );
    let height_setting = x87_store32(
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_0410,
            crate::cell_refs::methods::tes_query_setting_value_address_float(
                e,
                crate::word_as(HEIGHT_SETTING)
            )
        )
        .into_ret()
        .f64(),
    );
    let first = typed_call!(
        crate::magic::FAMILY,
        0x0040_8860,
        crate::magic::effect_setting::float_abs(e, crate::word_as(x87_quiet_bits(height_setting)))
    )
    .into_ret()
    .f64();
    let second = typed_call!(
        crate::magic::FAMILY,
        0x0040_8860,
        crate::magic::effect_setting::float_abs(e, crate::word_as(x87_quiet_bits(height)))
    )
    .into_ret()
    .f64();
    direction[2] = x87_store32(x87_sub(first, second));

    e.with_stack(0x40, |e, frame| {
        let point = frame.addr();
        let light_point = point + 0xc;
        let matrix = point + 0x18;
        for (word, value) in direction.iter().enumerate() {
            e.mem.set_u32(point + 4 * word as u32, *value);
        }
        let root = pointer_get(e, base + 4);
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(e, crate::word_as(root), crate::word_as(point))
        );
        let glare = pointer_get(e, base + 0xc);
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(e, crate::word_as(glare), crate::word_as(point))
        );
        for word in 0..9 {
            let value = e.mem.u32(IDENTITY_MATRIX + 4 * word);
            e.mem.set_u32(matrix + 4 * word, value);
        }
        let z = x87_store32(
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_0410,
                crate::cell_refs::methods::tes_query_setting_value_address_float(
                    e,
                    crate::word_as(LIGHT_HEIGHT_SETTING)
                )
            )
            .into_ret()
            .f64(),
        );
        let y = x87_store32(
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_0410,
                crate::cell_refs::methods::tes_query_setting_value_address_float(
                    e,
                    crate::word_as(DISTANCE_SETTING)
                )
            )
            .into_ret()
            .f64(),
        );
        // FLD, FCHS, FSTP: the sign flipped (a NaN's too).
        let x = x87_quiet_bits(height) ^ 0x8000_0000;
        // Port-added seam ([`SunLightSeam`]): with it on, the light shines from the disc that is up
        // instead; without it (the default) this is the exe's vector, untouched.
        let turn = e.ext_get::<SunLightSeam>().and_then(SunLightSeam::get);
        let way = turn.and_then(|turn| turn(e, sky, &direction, brightness));
        let (x, y, z) = match way {
            Some(way) => (way[0].to_bits(), way[1].to_bits(), way[2].to_bits()),
            None => (x, y, z),
        };
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, light_point, x, y, z)
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, crate::word_as(light_point))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0047_69c0,
            crate::dispatch::math::set_column(
                e,
                crate::word_as(matrix),
                crate::word_as(0u32),
                crate::word_as(light_point)
            )
        );
        let light = pointer_get(e, base + 0x1c);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fa80,
            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                crate::word_as(light),
                crate::word_as(matrix)
            )
        );
    });
    set_light_colors(e, base, sky);

    let holder = e.global::<u32>(TES);
    if holder != 0 && typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, holder)) != 0 {
        update_glare(e, base, time, direction);
    }
    let hidden = typed_call!(
        crate::sky::FAMILY,
        0x0064_2680,
        crate::sky::sun::sky_flag_4(e, crate::word_as(sky))
    )
    .into_ret()
    .u32()
        != 0;
    let node = typed_call!(
        crate::scene::FAMILY,
        0x0055_85e0,
        crate::scene::frame::held_at_8(e, crate::word_as(base))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::scene::FAMILY,
        0x0045_0f90,
        crate::scene::trees::set_app_culled(e, crate::word_as(node), crate::word_as(hidden as u32))
    );
}

/// `Update`'s glare: the camera node's point and the normalised direction are taken into
/// locals (nothing reads them afterwards); the occlusion is `004dd130(1 - occlusion, 2)` of
/// the accumulator's `float` (`006427c0`), and occlusion tests are switched off
/// (`00642890`). When the accumulator's value is at least 1 or the byte `004e2180` reads is
/// set, or the glare limit is above the occlusion, the glare scale drops by the step (to 0
/// and hidden when the limit is above the result); otherwise it moves up by the step
/// towards the occlusion. A glare node that is not visible is hidden.
fn update_glare(e: &mut Engine, base: u32, time: f32, direction: [u32; 3]) {
    let m = x87_m32;
    let holder = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    )
    .into_ret()
    .u32();
    let node = typed_call!(
        crate::game_update::FAMILY,
        0x0055_8310,
        crate::game_update::readers::first_child(e, crate::word_as(holder))
    )
    .into_ret()
    .u32();
    let point = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c490,
        crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(node))
    )
    .addr();
    let step = e.with_stack(0x1c, |e, frame| {
        let origin = frame.addr();
        let ray = origin + 0xc;
        for word in 0..3 {
            let value = e.mem.u32(point + 4 * word);
            e.mem.set_u32(origin + 4 * word, value);
            e.mem.set_u32(ray + 4 * word, direction[word as usize]);
        }
        let scale = setting_value(e, GLARE_STEP_SETTING);
        let step = x87_store32(x87_mul(x87_load32(scale), m(time.to_bits())));
        e.mem.set_u32(ray + 0xc, step);
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, crate::word_as(ray))
        );
        step
    });
    let this = Ptr::<Sun>::new(base);
    let value = typed_call!(
        crate::sky::FAMILY,
        0x0064_27c0,
        crate::sky::sun::accumulator_float(e, crate::word_as(this))
    )
    .into_ret()
    .f32();
    // FCOMP with 1.0, TEST AH,1, JZ: at least 1 (ordered) sets the flag at once.
    let forced = if x87_load32(value.to_bits()) >= e.global::<f64>(ONE) {
        true
    } else {
        let holder = e.global::<u32>(TES);
        typed_call!(
            crate::multibound::FAMILY,
            0x0070_ec90,
            crate::multibound::getters::word_at_64(e, crate::word_as(holder))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x004e_2180,
            crate::forms::fields::read_water_underwater(e)
        )
        .into_ret()
        .u8()
            != 0
    };
    let exponent = copied_float(e, OCCLUSION_EXPONENT);
    let value = typed_call!(
        crate::sky::FAMILY,
        0x0064_27c0,
        crate::sky::sun::accumulator_float(e, crate::word_as(this))
    )
    .into_ret()
    .f32();
    let rest = x87_store32(x87_sub(1.0, x87_load32(value.to_bits())));
    let occlusion = x87_store32(
        typed_call!(
            crate::dispatch::FAMILY,
            0x004d_d130,
            crate::dispatch::forward::renderer_forward_powf(
                e,
                crate::word_as(x87_quiet_bits(rest)),
                crate::word_as(exponent)
            )
        )
        .into_ret()
        .f64(),
    );
    typed_call!(
        crate::sky::FAMILY,
        0x0064_2890,
        crate::sky::unplaced_a_009::disable_occlusion_tests(e, crate::word_as(this))
    );
    let goes_down = forced || {
        let limit = setting_value(e, GLARE_LIMIT_SETTING);
        // FCOMPP of the limit against the occlusion, TEST AH,0x41, JNZ: above, ordered.
        m(limit) > m(occlusion)
    };
    if goes_down {
        let scale = e.mem.u32(base + 0x20);
        let lowered = x87_sub(x87_load32(scale), m(step));
        let limit = setting_value(e, GLARE_LIMIT_SETTING);
        if m(limit) > lowered {
            let glare = pointer_get(e, base + 0xc);
            typed_call!(
                crate::scene::FAMILY,
                0x0045_0f90,
                crate::scene::trees::set_app_culled(e, crate::word_as(glare), crate::word_as(1u32))
            );
            e.mem.set_f32(base + 0x20, 0.0);
        } else {
            let glare = pointer_get(e, base + 0xc);
            typed_call!(
                crate::scene::FAMILY,
                0x0045_0f90,
                crate::scene::trees::set_app_culled(e, crate::word_as(glare), crate::word_as(0u32))
            );
            let scale = e.mem.u32(base + 0x20);
            let lowered = x87_store32(x87_sub(x87_load32(scale), m(step)));
            e.mem.set_u32(base + 0x20, lowered);
            let scale = copied_float(e, base + 0x20);
            let glare = pointer_get(e, base + 0xc);
            typed_call!(
                crate::animation::FAMILY,
                0x0044_0490,
                crate::animation::bone::set_scale(e, crate::word_as(glare), crate::word_as(scale))
            );
        }
    } else {
        let scale = e.mem.u32(base + 0x20);
        let raised = x87_add(x87_load32(scale), m(step));
        // FCOMPP of the occlusion against scale + step, TEST AH,0x41, JNP: not above.
        let reaches = m(occlusion) <= raised;
        let takes_occlusion = reaches || {
            let scale = e.mem.u32(base + 0x20);
            // TEST AH,0x41, JP: above or unordered adds the step.
            m(occlusion) <= m(scale)
        };
        if takes_occlusion {
            e.mem.set_u32(base + 0x20, x87_quiet_bits(occlusion));
        } else {
            let scale = e.mem.u32(base + 0x20);
            let raised = x87_store32(x87_add(x87_load32(scale), m(step)));
            e.mem.set_u32(base + 0x20, raised);
        }
        let glare = pointer_get(e, base + 0xc);
        typed_call!(
            crate::scene::FAMILY,
            0x0045_0f90,
            crate::scene::trees::set_app_culled(e, crate::word_as(glare), crate::word_as(0u32))
        );
        let scale = copied_float(e, base + 0x20);
        let glare = pointer_get(e, base + 0xc);
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0490,
            crate::animation::bone::set_scale(e, crate::word_as(glare), crate::word_as(scale))
        );
    }
    let glare = pointer_get(e, base + 0xc);
    if typed_call!(
        crate::sky::FAMILY,
        0x0063_66b0,
        crate::sky::runs::test_flag_0x20(e, crate::word_as(glare))
    )
    .into_ret()
    .u8()
        == 0
    {
        let glare = pointer_get(e, base + 0xc);
        typed_call!(
            crate::scene::FAMILY,
            0x0045_0f90,
            crate::scene::trees::set_app_culled(e, crate::word_as(glare), crate::word_as(1u32))
        );
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0064_1830, sun_update(Ptr<Sun>, u32, f32))]
}
