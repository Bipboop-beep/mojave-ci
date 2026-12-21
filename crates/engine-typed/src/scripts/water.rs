//! The water shader commands of `tesscriptfunctions_p6.rs` (`005d29d0` to `005d3930`): the water
//! system's two switches and flag, `ModifyWaterShader` (the `mws` command) with its settings, and
//! the three colour commands. Typed as members of the scripts family.
//!
//! The bodies are `cdecl` script commands ([`ScriptArgs`]) reading the game's globals and water
//! shader property at their PC offsets, exactly as the translation does.

use super::commands::{console_print, float_to_int, parse, parse_params, ScriptArgs};
use super::FAMILY;
use engine_core::typed::leaf;
use engine_core::x87::x87_step;
use engine_core::{args, typed_call, Engine};

// ---- Callees (by exe address) -----------------------------------------------------------

/// `thiscall` on the water system (`004e8030`, `reference`): finds an object of the reference's
/// scene graph (through its slot `0x1d0`) or returns null.
const WATER_SYSTEM_GET_OBJECT: u32 = 0x004e_8030;
/// `thiscall` on the water system (`004e6620`, `1, 0`).
const WATER_SYSTEM_DISABLE: u32 = 0x004e_6620;
/// `thiscall` on the water system (`004e6370`, `1, 1, 1`).
const WATER_SYSTEM_TOGGLE_LOD: u32 = 0x004e_6370;
/// `thiscall` on a four-float colour (`red, green, blue, alpha`): fills the colour and returns it.
const COLOUR_CONSTRUCT: u32 = 0x0041_4430;
/// `__stricmp` through `00404dc0` (`cdecl`, `a, b`): 0 when the strings are equal ignoring case.
const STRICMP: u32 = 0x0040_4dc0;
/// `sprintf_s` (`cdecl`, `buffer, size, format, ...`).
const SPRINTF_S: u32 = 0x0040_6d00;
/// Import slot of `QueryPerformanceFrequency`.
const QUERY_PERFORMANCE_FREQUENCY: u32 = 0x00fd_f0a4;
/// Import slot of `QueryPerformanceCounter`.
const QUERY_PERFORMANCE_COUNTER: u32 = 0x00fd_f0a0;
/// `thiscall` on a cell (`00451cb0`): its name.
const CELL_GET_NAME: u32 = 0x0045_1cb0;

// ---- Globals ----------------------------------------------------------------------------

/// The TES singleton pointer.
const TES_SINGLETON: u32 = 0x011d_ea10;
/// Byte: the water system flag `005d2a40` reads.
const WATER_SYSTEM_FLAG: u32 = 0x0118_9624;
/// Byte set by `005d2a50` and by `ModifyWaterShader` to say that the global water settings
/// changed.
const WATER_SETTINGS_CHANGED: u32 = 0x011c_7a65;
/// Byte set by `005d2a50`.
const WATER_SYSTEM_ENABLED_FLAG: u32 = 0x011c_7a64;
/// `double` `0.0`.
const DOUBLE_ZERO: u32 = 0x0101_2060;
/// `double` `1.0`.
const DOUBLE_ONE: u32 = 0x0101_2070;
/// `double` `100.0`.
const DOUBLE_HUNDRED: u32 = 0x0101_7a40;
/// `double` `20.0`.
const DOUBLE_TWENTY: u32 = 0x0102_fc70;
/// `double` `255.0`.
const DOUBLE_255: u32 = 0x0101_e568;
/// `double` `1e-6`.
const DOUBLE_MICRO: u32 = 0x0101_e3d0;
/// The global water objects whose value byte `reflect`, `refract` and `depth` toggle.
const GLOBAL_REFLECT_OBJECT: u32 = 0x011c_7b6c;
const GLOBAL_REFRACT_OBJECT: u32 = 0x011c_7c60;
const GLOBAL_DEPTH_OBJECT: u32 = 0x011c_7bbc;

/// Virtual slot `0x1d0` of a reference, no arguments.
const REFR_GET_TARGET_SLOT: u32 = 0x1d0;

// ---- String literals (addresses in the exe's data) --------------------------------------

/// `"Water System On"`
const MSG_WATER_SYSTEM_ON: u32 = 0x0103_bf1c;
/// `"Water System Off"`
const MSG_WATER_SYSTEM_OFF: u32 = 0x0103_bf2c;
/// `"GeneratePlaceableWaterForCell() for cell %s: Ticks: %I64d, Microseconds: %f"`
const MSG_GENERATE_WATER_TIMING: u32 = 0x0103_bf40;
/// `"autowater"`
const NAME_AUTOWATER: u32 = 0x0103_bf8c;
/// `"Toggle LOD Water"`
const MSG_TOGGLE_LOD_WATER: u32 = 0x0103_bf98;
/// `"lod"`
const NAME_LOD: u32 = 0x0103_bfac;
/// `"set fog amount to %d"`
const MSG_FOG_AMOUNT: u32 = 0x0103_bfb0;
/// `"fog"`
const NAME_FOG: u32 = 0x0103_bfc8;
/// `"Toggle Global Water Depth : ON"`
const MSG_GLOBAL_DEPTH_ON: u32 = 0x0103_bfcc;
/// `"Toggle Global Water Depth : OFF"`
const MSG_GLOBAL_DEPTH_OFF: u32 = 0x0103_bfec;
/// `"Toggle Depth : ON"`
const MSG_DEPTH_ON: u32 = 0x0103_c00c;
/// `"Toggle Depth : OFF"`
const MSG_DEPTH_OFF: u32 = 0x0103_c020;
/// `"depth"`
const NAME_DEPTH: u32 = 0x0103_c034;
/// `"Toggle Global Water Refractions : ON"`
const MSG_GLOBAL_REFRACTIONS_ON: u32 = 0x0103_c03c;
/// `"Toggle Global Water Refractions : OFF"`
const MSG_GLOBAL_REFRACTIONS_OFF: u32 = 0x0103_c064;
/// `"Toggle Refractions : ON"`
const MSG_REFRACTIONS_ON: u32 = 0x0103_c08c;
/// `"Toggle Refractions : OFF"`
const MSG_REFRACTIONS_OFF: u32 = 0x0103_c0a4;
/// `"refract"`
const NAME_REFRACT: u32 = 0x0103_c0c0;
/// `"Toggle Global Water Reflections : ON"`
const MSG_GLOBAL_REFLECTIONS_ON: u32 = 0x0103_c0c8;
/// `"Toggle Global Water Reflections : OFF"`
const MSG_GLOBAL_REFLECTIONS_OFF: u32 = 0x0103_c0f0;
/// `"Toggle Reflections : ON"`
const MSG_REFLECTIONS_ON: u32 = 0x0103_c118;
/// `"Toggle Reflections : OFF"`
const MSG_REFLECTIONS_OFF: u32 = 0x0103_c130;
/// `"reflect"`
const NAME_REFLECT: u32 = 0x0103_c14c;
/// `"rainsize"`
const NAME_RAIN_SIZE: u32 = 0x0103_c154;
/// `"rainfalloff"`
const NAME_RAIN_FALLOFF: u32 = 0x0103_c160;
/// `"rainvelocity"`
const NAME_RAIN_VELOCITY: u32 = 0x0103_c16c;
/// `"rainforce"`
const NAME_RAIN_FORCE: u32 = 0x0103_c17c;
/// `"displacedampener"`
const NAME_DISPLACE_DAMPENER: u32 = 0x0103_c188;
/// `"displacefalloff"`
const NAME_DISPLACE_FALLOFF: u32 = 0x0103_c19c;
/// `"displacevelocity"`
const NAME_DISPLACE_VELOCITY: u32 = 0x0103_c1ac;
/// `"displaceforce"`
const NAME_DISPLACE_FORCE: u32 = 0x0103_c1c0;
/// `"usage : mws noise (0.0 - 100.0)"`
const MSG_USAGE_NOISE: u32 = 0x0103_c1d0;
/// `"set noise to %f"`
const MSG_NOISE: u32 = 0x0103_c1f0;
/// `"set noise scale to %f"`
const MSG_NOISE_SCALE: u32 = 0x0103_c200;
/// `"noise"`
const NAME_NOISE: u32 = 0x0103_c218;
/// `"blend"`
const NAME_BLEND: u32 = 0x0103_c220;
/// `"usage : mws opacity (0.0 - 100.0)"`
const MSG_USAGE_OPACITY: u32 = 0x0103_c228;
/// `"set water opacity to %d"`
const MSG_OPACITY: u32 = 0x0103_c24c;
/// `"opacity"`
const NAME_OPACITY: u32 = 0x0103_c264;
/// `"usage : mws fresnel (0.0 - 1.0)"`
const MSG_USAGE_FRESNEL: u32 = 0x0103_c26c;
/// `"set fresnel term to %f"`
const MSG_FRESNEL: u32 = 0x0103_c28c;
/// `"fresnel"`
const NAME_FRESNEL: u32 = 0x0103_c2a4;
/// `"set water distortion amount to %f"`
const MSG_DISTORTION: u32 = 0x0103_c2ac;
/// `"distort"`
const NAME_DISTORT: u32 = 0x0103_c2d0;
/// `"usage : mws reflectamt (0.0 - 1.0)"`
const MSG_USAGE_REFLECT_AMOUNT: u32 = 0x0103_c2d8;
/// `"set water reflectivity amount to %f"`
const MSG_REFLECT_AMOUNT: u32 = 0x0103_c2fc;
/// `"reflectamt"`
const NAME_REFLECT_AMOUNT: u32 = 0x0103_c320;
/// `"frequency"`
const NAME_FREQUENCY: u32 = 0x0103_c32c;
/// `"amplitude"`
const NAME_AMPLITUDE: u32 = 0x0103_c338;
/// `"direction"`
const NAME_DIRECTION: u32 = 0x0103_c350;
/// `"velocity"`
const NAME_VELOCITY: u32 = 0x0103_c35c;
/// `"reflectamt, fresnel, opacity, speed, noise, reflect, refract, lod"`
const MSG_MWS_USAGE: u32 = 0x0103_c368;
/// `"off"`
const NAME_OFF: u32 = 0x0103_94c8;

/// The offsets in the water shader property (`NiAVObject::GetProperty(3)` of the water object),
/// PC build. Each is described by what `ModifyWaterShader` does with it.
mod shader {
    /// Byte: cleared by every setting, set by `off`.
    pub const MANUAL_FLAG: u32 = 0x7f;
    /// Byte toggled by `reflect` (and set by `refract`, see there).
    pub const REFLECT_FLAG: u32 = 0x80;
    /// Byte toggled by `refract`.
    pub const REFRACT_FLAG: u32 = 0x81;
    /// Byte toggled by `depth`.
    pub const DEPTH_FLAG: u32 = 0x63;
    /// `float`: `reflectamt`.
    pub const REFLECT_AMOUNT: u32 = 0xbc;
    /// `float`: `opacity` (divided by 100).
    pub const OPACITY: u32 = 0xc0;
    /// `float`: `distort`.
    pub const DISTORTION: u32 = 0xc4;
    /// `float`: `fresnel`.
    pub const FRESNEL: u32 = 0x118;
    /// `float`: `noise`.
    pub const NOISE_SCALE: u32 = 0x11c;
    /// `float`: `fog` (divided by 100).
    pub const FOG: u32 = 0x120;
}

// ---- Helpers ---------------------------------------------------------------------------

/// Whether `0 <= value <= upper` (`upper` read as a `double` from the exe): false for NaN too.
fn within(e: &Engine, value: f32, upper_address: u32) -> bool {
    let value = f64::from(value);
    value >= e.global::<f64>(DOUBLE_ZERO) && value <= e.global::<f64>(upper_address)
}

/// Whether the parsed setting name is `name` (`__stricmp` is 0).
fn name_is(e: &mut Engine, buffer: u32, name: u32) -> bool {
    e.call(STRICMP, &args![buffer, name]).i32() == 0
}

/// A range-checked setting of the global water values: stores the value at `global` and raises
/// the "changed" byte when it is within `0..upper`.
fn set_global_water_value(e: &mut Engine, value: f32, upper_address: u32, global: u32) {
    if within(e, value, upper_address) {
        e.set_global(global, value);
        e.set_global(WATER_SETTINGS_CHANGED, 1u8);
    }
}

/// A toggle of a flag byte of the water shader property (`property_flag` offset) or, without a
/// property, of the value byte of the global object at `global_object`, with the four messages:
/// property off/on, global off/on. `set_offset` is the byte the property branch writes when the
/// flag was clear (the same as `property_flag` except for `refract`).
fn toggle_water_flag(
    e: &mut Engine,
    property: u32,
    property_flag: u32,
    set_offset: u32,
    global_object: u32,
    messages: [u32; 4],
) {
    let [property_off, property_on, global_off, global_on] = messages;
    if property != 0 {
        if e.mem.u8(property + property_flag) != 0 {
            e.mem.set_u8(property + property_flag, 0);
            console_print(e, &args![property_off]);
        } else {
            e.mem.set_u8(property + set_offset, 1);
            console_print(e, &args![property_on]);
        }
    } else {
        let value_address = typed_call!(
            crate::game_update::FAMILY,
            0x0040_8d60,
            crate::game_update::readers::setting_byte(e, crate::word_as(global_object))
        );
        if e.mem.u8(value_address) != 0 {
            typed_call!(crate::cell_refs::FAMILY, 0x004d_e2d0, crate::cell_refs::operations::renderer_query(e, crate::word_as(global_object), 0u8); words global_object, 0u32);
            console_print(e, &args![global_off]);
        } else {
            typed_call!(crate::cell_refs::FAMILY, 0x004d_e2d0, crate::cell_refs::operations::renderer_query(e, crate::word_as(global_object), 1u8); words global_object, 1u32);
            console_print(e, &args![global_on]);
        }
    }
}

/// The body of [`script_modify_water_shader`] after the parameters parsed.
#[allow(clippy::cast_possible_truncation)]
fn modify_water_shader(e: &mut Engine, a: ScriptArgs, buffer: u32, value: f32) {
    let mut property = 0;
    if !a.this_obj.is_null() {
        let tes = e.global::<u32>(TES_SINGLETON);
        let water_system = typed_call!(
            crate::multibound::FAMILY,
            0x0070_ec90,
            crate::multibound::getters::word_at_64(e, crate::word_as(tes))
        );
        let object = e
            .call(WATER_SYSTEM_GET_OBJECT, &args![water_system, a.this_obj])
            .u32();
        property = typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(
                e,
                crate::word_as(object),
                crate::word_as(3u32)
            )
        );
    }
    // `velocity`, `direction`, `amplitude` and `frequency` are accepted and do nothing.
    for ignored in [
        NAME_VELOCITY,
        NAME_DIRECTION,
        NAME_AMPLITUDE,
        NAME_FREQUENCY,
    ] {
        if name_is(e, buffer, ignored) {
            return;
        }
    }
    if name_is(e, buffer, NAME_REFLECT_AMOUNT) {
        if within(e, value, DOUBLE_ONE) {
            if property != 0 {
                e.mem.set_f32(property + shader::REFLECT_AMOUNT, value);
                console_print(e, &args![MSG_REFLECT_AMOUNT, f64::from(value)]);
                e.mem.set_u8(property + shader::MANUAL_FLAG, 0);
            } else {
                e.set_global(0x011f_f3ec, value);
                console_print(e, &args![MSG_REFLECT_AMOUNT, f64::from(value)]);
                e.set_global(WATER_SETTINGS_CHANGED, 1u8);
            }
        } else {
            console_print(e, &args![MSG_USAGE_REFLECT_AMOUNT, f64::from(value)]);
        }
        return;
    }
    if name_is(e, buffer, NAME_DISTORT) {
        if property != 0 {
            e.mem.set_f32(property + shader::DISTORTION, value);
            console_print(e, &args![MSG_DISTORTION, f64::from(value)]);
            e.mem.set_u8(property + shader::MANUAL_FLAG, 0);
        } else {
            e.set_global(0x011f_f3f4, value);
            console_print(e, &args![MSG_DISTORTION, f64::from(value)]);
            e.set_global(WATER_SETTINGS_CHANGED, 1u8);
        }
        return;
    }
    if name_is(e, buffer, NAME_FRESNEL) {
        if within(e, value, DOUBLE_ONE) {
            if property != 0 {
                e.mem.set_f32(property + shader::FRESNEL, value);
                console_print(e, &args![MSG_FRESNEL, f64::from(value)]);
                e.mem.set_u8(property + shader::MANUAL_FLAG, 0);
            } else {
                e.set_global(0x011f_f10c, value);
                console_print(e, &args![MSG_FRESNEL, f64::from(value)]);
                e.set_global(WATER_SETTINGS_CHANGED, 1u8);
            }
        } else {
            console_print(e, &args![MSG_USAGE_FRESNEL, f64::from(value)]);
        }
        return;
    }
    if name_is(e, buffer, NAME_OPACITY) {
        if within(e, value, DOUBLE_HUNDRED) {
            let scaled = (x87_step(f64::from(value)) / e.global::<f64>(DOUBLE_HUNDRED)).single();
            if property != 0 {
                e.mem.set_f32(property + shader::OPACITY, scaled);
                let percent = float_to_int(e, value);
                console_print(e, &args![MSG_OPACITY, percent]);
                e.mem.set_u8(property + shader::MANUAL_FLAG, 0);
            } else {
                e.set_global(0x011f_f3f0, scaled);
                let percent = float_to_int(e, value);
                console_print(e, &args![MSG_OPACITY, percent]);
                e.set_global(WATER_SETTINGS_CHANGED, 1u8);
            }
        } else {
            console_print(e, &args![MSG_USAGE_OPACITY, f64::from(value)]);
        }
        return;
    }
    if name_is(e, buffer, NAME_BLEND) {
        return;
    }
    if name_is(e, buffer, NAME_NOISE) {
        if within(e, value, DOUBLE_HUNDRED) {
            if property != 0 {
                e.mem.set_f32(property + shader::NOISE_SCALE, value);
                console_print(e, &args![MSG_NOISE_SCALE, f64::from(value)]);
                e.mem.set_u8(property + shader::MANUAL_FLAG, 0);
            } else {
                e.set_global(0x011f_fe48, value);
                console_print(e, &args![MSG_NOISE, f64::from(value)]);
                e.set_global(WATER_SETTINGS_CHANGED, 1u8);
            }
        } else {
            console_print(e, &args![MSG_USAGE_NOISE, f64::from(value)]);
        }
        return;
    }
    if name_is(e, buffer, NAME_OFF) {
        if property != 0 {
            e.mem.set_u8(property + shader::MANUAL_FLAG, 1);
        } else {
            e.set_global(WATER_SETTINGS_CHANGED, 0u8);
        }
        return;
    }
    // Settings that only store the value in a global when it is within `0..upper`.
    let ranged_globals = [
        (NAME_DISPLACE_FORCE, DOUBLE_ONE, 0x0120_0014),
        (NAME_DISPLACE_VELOCITY, DOUBLE_ONE, 0x0120_0018),
        (NAME_DISPLACE_FALLOFF, DOUBLE_ONE, 0x0120_001c),
        (NAME_DISPLACE_DAMPENER, DOUBLE_TWENTY, 0x011f_fff0),
        (NAME_RAIN_FORCE, DOUBLE_ONE, 0x0120_0004),
        (NAME_RAIN_VELOCITY, DOUBLE_ONE, 0x0120_0008),
        (NAME_RAIN_FALLOFF, DOUBLE_ONE, 0x0120_000c),
        (NAME_RAIN_SIZE, DOUBLE_ONE, 0x0120_0010),
    ];
    for (name, upper, global) in ranged_globals {
        if name_is(e, buffer, name) {
            set_global_water_value(e, value, upper, global);
            return;
        }
    }
    if name_is(e, buffer, NAME_REFLECT) {
        toggle_water_flag(
            e,
            property,
            shader::REFLECT_FLAG,
            shader::REFLECT_FLAG,
            GLOBAL_REFLECT_OBJECT,
            [
                MSG_REFLECTIONS_OFF,
                MSG_REFLECTIONS_ON,
                MSG_GLOBAL_REFLECTIONS_OFF,
                MSG_GLOBAL_REFLECTIONS_ON,
            ],
        );
        return;
    }
    if name_is(e, buffer, NAME_REFRACT) {
        // The code tests the byte `+0x81` but, when it is clear, sets `+0x80` (the byte
        // `reflect` uses).
        toggle_water_flag(
            e,
            property,
            shader::REFRACT_FLAG,
            shader::REFLECT_FLAG,
            GLOBAL_REFRACT_OBJECT,
            [
                MSG_REFRACTIONS_OFF,
                MSG_REFRACTIONS_ON,
                MSG_GLOBAL_REFRACTIONS_OFF,
                MSG_GLOBAL_REFRACTIONS_ON,
            ],
        );
        return;
    }
    if name_is(e, buffer, NAME_DEPTH) {
        toggle_water_flag(
            e,
            property,
            shader::DEPTH_FLAG,
            shader::DEPTH_FLAG,
            GLOBAL_DEPTH_OBJECT,
            [
                MSG_DEPTH_OFF,
                MSG_DEPTH_ON,
                MSG_GLOBAL_DEPTH_OFF,
                MSG_GLOBAL_DEPTH_ON,
            ],
        );
        return;
    }
    if name_is(e, buffer, NAME_FOG) {
        if within(e, value, DOUBLE_HUNDRED) {
            let scaled = (x87_step(f64::from(value)) / e.global::<f64>(DOUBLE_HUNDRED)).single();
            if property != 0 {
                e.mem.set_f32(property + shader::FOG, scaled);
                let percent = float_to_int(e, value);
                console_print(e, &args![MSG_FOG_AMOUNT, percent]);
                e.mem.set_u8(property + shader::MANUAL_FLAG, 0);
            } else {
                e.set_global(0x011f_f414, scaled);
                let percent = float_to_int(e, value);
                console_print(e, &args![MSG_FOG_AMOUNT, percent]);
                e.set_global(WATER_SETTINGS_CHANGED, 1u8);
            }
        }
        return;
    }
    if name_is(e, buffer, NAME_LOD) {
        let tes = e.global::<u32>(TES_SINGLETON);
        if typed_call!(
            crate::multibound::FAMILY,
            0x0070_ec90,
            crate::multibound::getters::word_at_64(e, crate::word_as(tes))
        ) != 0
        {
            let tes = e.global::<u32>(TES_SINGLETON);
            let water_system = typed_call!(
                crate::multibound::FAMILY,
                0x0070_ec90,
                crate::multibound::getters::word_at_64(e, crate::word_as(tes))
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_6370,
                crate::cell_refs::water::fn_004e6370(
                    e,
                    crate::word_as(water_system),
                    crate::word_as(1u32),
                    crate::word_as(1u32),
                    crate::word_as(1u32)
                )
            );
        }
        console_print(e, &args![MSG_TOGGLE_LOD_WATER]);
        return;
    }
    if name_is(e, buffer, NAME_AUTOWATER) {
        time_water_generation(e);
    }
}

/// The `autowater` setting: generates the placeable water of the current cell, times it with the
/// performance counter and reports the ticks and microseconds through `Error`; then switches the
/// water system on when the flag [`fn_005d2a40`] reads is clear.
fn time_water_generation(e: &mut Engine) {
    // Frequency, start and end (8 bytes each), then the 256-byte message.
    e.with_stack(0x118, |e, block| {
        let (frequency_cell, start_cell, end_cell, text) = (
            block.addr(),
            block.addr() + 8,
            block.addr() + 16,
            block.addr() + 24,
        );
        e.call(QUERY_PERFORMANCE_FREQUENCY, &args![frequency_cell]);
        let frequency = e.mem.u64(frequency_cell) as i64 as f64;
        let ticks_per_microsecond = (x87_step(frequency) * e.global::<f64>(DOUBLE_MICRO)).value();
        e.call(QUERY_PERFORMANCE_COUNTER, &args![start_cell]);
        let tes = e.global::<u32>(TES_SINGLETON);
        let cell = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_7070,
            crate::cell_refs::tes::tes_get_current_cell(e, crate::word_as(tes))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0049_c860,
            crate::cell_refs::reference_lifecycle::bg_auto_water_generate_placeable_water_for_cell(
                e,
                crate::word_as(cell)
            )
        );
        e.call(QUERY_PERFORMANCE_COUNTER, &args![end_cell]);
        let ticks = e.mem.u64(end_cell).wrapping_sub(e.mem.u64(start_cell));
        let microseconds = (x87_step(ticks as i64 as f64) / ticks_per_microsecond).value();
        let cell = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_7070,
            crate::cell_refs::tes::tes_get_current_cell(e, crate::word_as(tes))
        );
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_1cb0,
            crate::cell_refs::tes_rest::fn_00451cb0(e, crate::word_as(cell))
        );
        e.call(
            SPRINTF_S,
            &args![
                text,
                0xffu32,
                MSG_GENERATE_WATER_TIMING,
                name,
                ticks,
                microseconds
            ],
        );
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words text, 0u32);
    });
    if typed_call!(FAMILY, 0x005d_2a40, fn_005d2a40(e)) == 0 {
        let tes = e.global::<u32>(TES_SINGLETON);
        let water_system = typed_call!(
            crate::multibound::FAMILY,
            0x0070_ec90,
            crate::multibound::getters::word_at_64(e, crate::word_as(tes))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_65d0,
            crate::cell_refs::components::tes_water_system_enable_water_system(
                e,
                crate::word_as(water_system)
            )
        );
    }
}

/// The three colour commands: parse red, green and blue (0..255), find the water shader property
/// of `thisObj` (slot `0x1d0`, then `0043b4a0(.., 0)` and `NiAVObject::GetProperty(3)`), and when
/// all three are within 0..255 store the colour (each as `value / 255.0`, alpha 1.0) at
/// `property + property_offset` or, without a reference, at the four words at `global`.
#[allow(clippy::cast_possible_truncation)]
fn set_water_colour(e: &mut Engine, a: ScriptArgs, property_offset: u32, global: u32) -> bool {
    let Some([red, green, blue]) = parse_params(e, a, [0, 0, 0]) else {
        return false;
    };
    let mut property = 0;
    if !a.this_obj.is_null() {
        let target = e
            .vcall(a.this_obj.addr(), REFR_GET_TARGET_SLOT, &args![])
            .u32();
        let shape = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, crate::word_as(target), 0u32)
        )
        .addr();
        property = typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(
                e,
                crate::word_as(shape),
                crate::word_as(3u32)
            )
        );
    }
    let in_range = |value: u32| (0..=0xff).contains(&(value as i32));
    if in_range(red) && in_range(green) && in_range(blue) {
        let scale = e.global::<f64>(DOUBLE_255);
        let channel = |value: u32| (f64::from(value as i32) / scale) as f32;
        let (red, green, blue) = (channel(red), channel(green), channel(blue));
        e.with_stack(16, |e, colour| {
            let result = e
                .call(COLOUR_CONSTRUCT, &args![colour, red, green, blue, 1.0f32])
                .u32();
            let destination = if property != 0 {
                property + property_offset
            } else {
                global
            };
            for word in 0..4 {
                let value = e.mem.u32(result + 4 * word);
                e.mem.set_u32(destination + 4 * word, value);
            }
        });
    }
    true
}

// ---- The typed functions ---------------------------------------------------------------

// Typed from 005d29d0
pub fn script_toggle_water_system(e: &mut Engine, _args: ScriptArgs) -> bool {
    let tes = e.global::<u32>(TES_SINGLETON);
    typed_call!(
        crate::multibound::FAMILY,
        0x0070_ec90,
        crate::multibound::getters::word_at_64(e, crate::word_as(tes))
    );
    if typed_call!(FAMILY, 0x005d_2a40, fn_005d2a40(e)) != 0 {
        console_print(e, &args![MSG_WATER_SYSTEM_OFF]);
        let tes = e.global::<u32>(TES_SINGLETON);
        let water = typed_call!(
            crate::multibound::FAMILY,
            0x0070_ec90,
            crate::multibound::getters::word_at_64(e, crate::word_as(tes))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_6620,
            crate::cell_refs::water::fn_004e6620(
                e,
                crate::word_as(water),
                crate::word_as(1u32),
                crate::word_as(0u32)
            )
        )
    } else {
        console_print(e, &args![MSG_WATER_SYSTEM_ON]);
        let tes = e.global::<u32>(TES_SINGLETON);
        let water = typed_call!(
            crate::multibound::FAMILY,
            0x0070_ec90,
            crate::multibound::getters::word_at_64(e, crate::word_as(tes))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_65d0,
            crate::cell_refs::components::tes_water_system_enable_water_system(
                e,
                crate::word_as(water)
            )
        )
    }
}

// Typed from 005d2a40
/// The byte at `01189624` (the water system flag the water commands test).
pub fn fn_005d2a40(e: &mut Engine) -> u8 {
    e.global::<u8>(WATER_SYSTEM_FLAG)
}

// Typed from 005d2a50
pub fn fn_005d2a50(e: &mut Engine, _args: ScriptArgs) -> bool {
    let tes = e.global::<u32>(TES_SINGLETON);
    typed_call!(
        crate::multibound::FAMILY,
        0x0070_ec90,
        crate::multibound::getters::word_at_64(e, crate::word_as(tes))
    );
    if typed_call!(FAMILY, 0x005d_2a40, fn_005d2a40(e)) != 0 {
        e.set_global(WATER_SYSTEM_ENABLED_FLAG, 1u8);
    }
    true
}

// Typed from 005d2a80
/// `Script::ModifyWaterShader` (Xbox PDB), the `mws` command: parses a setting name (a text
/// buffer) and a `float`; when they do not parse, prints the list of settings and fails. The
/// settings apply to the water shader property of `thisObj` (found through the water system and
/// `NiAVObject::GetProperty(3)`) or, without a reference, to the global water values.
pub fn script_modify_water_shader(e: &mut Engine, a: ScriptArgs) -> bool {
    // The text buffer (0x208 bytes) and the float local of the stack frame.
    e.with_stack(0x20c, |e, block| {
        let buffer = block.addr();
        let value_cell = buffer + 0x208;
        e.mem.set_f32(value_cell, 0.0);
        if !parse(e, a, &[buffer, value_cell]) {
            console_print(e, &args![MSG_MWS_USAGE]);
            return false;
        }
        modify_water_shader(e, a, buffer, e.mem.f32(value_cell));
        true
    })
}

// Typed from 005d35d0
pub fn fn_005d35d0(e: &mut Engine, a: ScriptArgs) -> bool {
    set_water_colour(e, a, 0x88, 0x011f_f3b8)
}

// Typed from 005d3780
pub fn fn_005d3780(e: &mut Engine, a: ScriptArgs) -> bool {
    set_water_colour(e, a, 0x98, 0x011f_f3c8)
}

// Typed from 005d3930
pub fn fn_005d3930(e: &mut Engine, a: ScriptArgs) -> bool {
    set_water_colour(e, a, 0xa8, 0x011f_f3d8)
}
