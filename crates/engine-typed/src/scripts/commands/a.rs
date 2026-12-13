//! The first batch of `tesscriptfunctions_p4`: `005c8450` to `005c9cf0` (the condition-function
//! twins, the map marker, target, HDR and debug axis commands) and `005ca4f0`.

use super::{
    cast_to_actor, console_print, one_argument_condition, parse_into, plain_condition,
    saved_acquire_object, ScriptArgs,
};
use crate::scripts::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// `Script::GetDispositionConditionFunction` (Xbox PDB), `cdecl`
/// (`thisObj, actor, 0, result`).
const GET_DISPOSITION_CONDITION: u32 = 0x0059_fdb0;
/// `Script::GetRandomPercentConditionFunction` (Xbox PDB), `cdecl`
/// (`thisObj, 0, 0, result`).
const GET_RANDOM_PERCENT_CONDITION: u32 = 0x005a_0040;
/// `Script::GetLevelConditionFunction` (Xbox PDB), same arguments.
const GET_LEVEL_CONDITION: u32 = 0x005a_00c0;
/// `Script::GetArmorRatingConditionFunction` (Xbox PDB), same arguments.
const GET_ARMOR_RATING_CONDITION: u32 = 0x005a_0150;
/// `Script::GetDeadCountConditionFunction` (Xbox PDB), `cdecl`
/// (`thisObj, form, 0, result`).
const GET_DEAD_COUNT_CONDITION: u32 = 0x005a_01f0;
/// `Script::GetAlertConditionFunction` (Xbox PDB), same arguments as
/// [`GET_RANDOM_PERCENT_CONDITION`].
const GET_ALERT_CONDITION: u32 = 0x005a_0260;
/// A condition function (`thisObj, 0, 0, result`) that stores a whole
/// number as a `double`.
const STORE_WHOLE_NUMBER: u32 = 0x005a_4340;

/// Interface message with icon (`cdecl`: `text, 0, icon path, sound, float,
/// 0`).
const SHOW_MESSAGE: u32 = 0x0070_52f0;
/// The default `NiPoint3` constructor passed to the iterator (a function
/// returning `this`).
const NI_POINT3_DEFAULT_CONSTRUCT: u32 = 0x0068_15c0;
/// The default `NiColorA` constructor passed to the iterator.
const NI_COLOR_A_DEFAULT_CONSTRUCT: u32 = 0x004a_7800;
/// `NiColorA::NiColorA(r, g, b, a)`, `thiscall`: returns `this`.
const NI_COLOR_A_CONSTRUCT: u32 = 0x0041_4430;
/// `NiLines::NiLines` (Xbox PDB), `thiscall` (`vertex count, vertices,
/// colors, texture coordinates, texture sets, NBT method, connections`):
/// returns `this`.
const NI_LINES_CONSTRUCT: u32 = 0x00a7_46e0;

/// Pointer to the `TES` singleton.
const TES_SINGLETON: u32 = 0x011d_ea10;
/// Global `float`: the sunlight dimmer HDR value (`fSunlightDimmer`).
const HDR_SUNLIGHT_DIMMER: u32 = 0x011f_9190;
/// Global `float`: the luminance ramp (`Lum Ramp`).
const HDR_LUM_RAMP: u32 = 0x011a_d87c;
/// Global `float`: `fGrassDimmer`.
const HDR_GRASS_DIMMER: u32 = 0x011f_9188;
/// Global `float`: `fTreeDimmer`.
const HDR_TREE_DIMMER: u32 = 0x011f_918c;
/// `float` the message commands pass as the sound volume.
const MESSAGE_VOLUME: u32 = 0x0101_62c0;
/// `10.0f`: the default half length of the debug axes.
const DEFAULT_AXIS_LENGTH: u32 = 0x0101_7b78;
/// `20.0f`: seconds a debug object stays.
const DEBUG_OBJECT_SECONDS: u32 = 0x0101_7868;
/// `0.5` (`double`).
const HALF: u32 = 0x0101_1588;
/// The string global whose text the map marker message shows.
const MAP_MARKER_MESSAGE: u32 = 0x011d_4768;

/// The map marker message's icon path (a text in the exe's data).
const ICON_MAP: u32 = 0x0103_b30c;
/// `"UIPopUpMapMarkerAdded"`
const SOUND_MAP_MARKER_ADDED: u32 = 0x0103_b340;
/// `"Current HDR Params:"`
const MSG_HDR_PARAMS: u32 = 0x0103_b464;
/// `"SISG:"`
const MSG_SISG: u32 = 0x0103_b45c;
/// `"    iNumBlurpasses: %d fBlurRadius: %f"`
const FORMAT_BLUR: u32 = 0x0103_b434;
/// `"    fBrightClamp: %f fBrightScale: %f"`
const FORMAT_BRIGHT: u32 = 0x0103_b40c;
/// `"SSP:"`
const MSG_SSP: u32 = 0x0103_b404;
/// `"    fSunlightDimmer: %f Lum Ramp: %f"`
const FORMAT_SUNLIGHT: u32 = 0x0103_b3dc;
/// `"SHP:"`
const MSG_SHP: u32 = 0x0103_b3d4;
/// `"    fEyeAdaptSpeed: %f fEmissiveHDRMult: %f"`
const FORMAT_EYE_ADAPT: u32 = 0x0103_b3a8;
/// `"    fTreeDimmer: %f fGrassDimmer: %f"`
const FORMAT_DIMMERS: u32 = 0x0103_b380;
/// `"    fUpperLUMClamp: %f fTargetLUM: %f"`
const FORMAT_LUM: u32 = 0x0103_b358;

/// Copies `words` 32-bit words from `from` to `to`.
fn copy_words(e: &mut Engine, to: u32, from: u32, words: u32) {
    for i in 0..words {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

// Typed from 005c8450
pub fn script_get_disposition(e: &mut Engine, a: ScriptArgs) -> bool {
    one_argument_condition(e, a, GET_DISPOSITION_CONDITION)
}

// Typed from 005c84b0
pub fn fn_005c84b0(e: &mut Engine, a: ScriptArgs) -> bool {
    plain_condition(e, a, GET_RANDOM_PERCENT_CONDITION)
}

// Typed from 005c84d0
pub fn fn_005c84d0(e: &mut Engine, a: ScriptArgs) -> bool {
    plain_condition(e, a, GET_LEVEL_CONDITION)
}

// Typed from 005c84f0
pub fn fn_005c84f0(e: &mut Engine, a: ScriptArgs) -> bool {
    plain_condition(e, a, GET_ARMOR_RATING_CONDITION)
}

// Typed from 005c8510
pub fn script_mod_disposition(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([target, amount]) = parse_into(e, a, [0, 0]) else {
        return false;
    };
    let actor = cast_to_actor(e, a.this_obj);
    if actor == 0 || target == 0 {
        return false;
    }
    e.vcall(actor, 0x460, &args![target, amount as i32 as f32]);
    typed_call!(
        crate::scripts::FAMILY,
        0x0059_fdb0,
        crate::scripts::conditions::script_get_disposition_condition_function(
            e,
            crate::word_as(a.this_obj),
            crate::word_as(target),
            0u32,
            crate::word_as(a.result)
        )
    )
}

// Typed from 005c85c0
pub fn script_get_dead_count(e: &mut Engine, a: ScriptArgs) -> bool {
    one_argument_condition(e, a, GET_DEAD_COUNT_CONDITION)
}

// Typed from 005c8620
pub fn script_show_map(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([marker, travel]) = parse_into(e, a, [0, 0]) else {
        return false;
    };
    let mut changed = false;
    if marker != 0
        && engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9060,
            crate::cell_refs::reference_streams::tes_object_refr_get_map_marker_data(
                e,
                crate::word_as(marker)
            )
        ) != 0
    {
        let data = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9060,
            crate::cell_refs::reference_streams::tes_object_refr_get_map_marker_data(
                e,
                crate::word_as(marker)
            )
        );
        if !typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8ed0,
            crate::cell_refs::operations::map_marker_data_get_visible(e, crate::word_as(data))
        ) {
            changed = true;
        }
        let data = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9060,
            crate::cell_refs::reference_streams::tes_object_refr_get_map_marker_data(
                e,
                crate::word_as(marker)
            )
        );
        typed_call!(crate::cell_refs::FAMILY, 0x0044_de40, crate::cell_refs::components::map_marker_data_set_visible(e, crate::word_as(data), true); words data, 1u32);
        e.vcall(marker, 0x48, &args![0x8000_0000u32]);
        if travel != 0 {
            let data = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_9060,
                crate::cell_refs::reference_streams::tes_object_refr_get_map_marker_data(
                    e,
                    crate::word_as(marker)
                )
            );
            if !typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_8ef0,
                crate::cell_refs::operations::map_marker_data_get_travel_loc(
                    e,
                    crate::word_as(data)
                )
            ) {
                changed = true;
            }
            let data = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_9060,
                crate::cell_refs::reference_streams::tes_object_refr_get_map_marker_data(
                    e,
                    crate::word_as(marker)
                )
            );
            typed_call!(crate::cell_refs::FAMILY, 0x0044_de80, crate::cell_refs::components::map_marker_data_set_travel_loc(e, crate::word_as(data), true); words data, 1u32);
        }
    }
    if changed {
        let text = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(MAP_MARKER_MESSAGE))
        );
        let volume: f32 = e.global(MESSAGE_VOLUME);
        e.call(
            SHOW_MESSAGE,
            &args![text, 0u32, ICON_MAP, SOUND_MAP_MARKER_ADDED, volume, 0u32],
        );
    }
    e.mem.set_f64(a.result.addr(), 1.0);
    true
}

// Typed from 005c9670
pub fn script_set_alert_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([alert]) = parse_into(e, a, [0]) else {
        return false;
    };
    if !a.this_obj.is_null() {
        let actor = cast_to_actor(e, a.this_obj);
        if actor != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x008a_5e40,
                crate::ai::actor_alert::set_alert(
                    e,
                    crate::word_as(actor),
                    crate::word_as((alert as i32) > 0)
                )
            );
        }
    }
    true
}

// Typed from 005c9700
pub fn fn_005c9700(e: &mut Engine, a: ScriptArgs) -> bool {
    plain_condition(e, a, GET_ALERT_CONDITION)
}

// Typed from 005c9720
/// A command that is the condition function at `005a4340(thisObj, 0, 0,
/// result)`.
pub fn fn_005c9720(e: &mut Engine, a: ScriptArgs) -> bool {
    plain_condition(e, a, STORE_WHOLE_NUMBER)
}

// Typed from 005c9740
pub fn fn_005c9740(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([object]) = parse_into(e, a, [0]) else {
        return false;
    };
    typed_call!(
        crate::scripts::FAMILY,
        0x0060_c950,
        crate::scripts::quest::fn_0060c950(e, crate::word_as(object), 1u32)
    );
    true
}

// Typed from 005c9790
pub fn fn_005c9790(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([target, look]) = parse_into(e, a, [0, 0]) else {
        return false;
    };
    if a.this_obj.is_null() || target == 0 {
        return true;
    }
    let actor = cast_to_actor(e, a.this_obj);
    if actor == 0 || saved_acquire_object(e, actor) == 0 {
        return true;
    }
    if look == 0 {
        let process = saved_acquire_object(e, actor);
        e.vcall(process, 0x62c, &args![target]);
        let extra_list = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(actor)
            )
        );
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_9dc0,
            crate::extra_data::access::set_item_dropper(
                e,
                crate::word_as(extra_list),
                crate::word_as(target)
            )
        );
    } else {
        let position = e.vcall(target, 0x1f4, &args![]).u32();
        let (x, y, z) = (
            e.mem.u32(position),
            e.mem.u32(position + 4),
            e.mem.u32(position + 8),
        );
        typed_call!(
            crate::ai::FAMILY,
            0x008b_3cd0,
            crate::ai::actor_pathing::set_look_at_target(
                e,
                crate::word_as(actor),
                crate::word_as(x),
                crate::word_as(y),
                crate::word_as(z)
            )
        );
        let process = saved_acquire_object(e, actor);
        e.vcall(process, 0x7ac, &args![target]);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_4db0,
            crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(target), 1u8)
        );
    }
    e.vcall(actor, 0x48, &args![0x8000_0000u32]);
    true
}

// Typed from 005c98e0
pub fn fn_005c98e0(e: &mut Engine, a: ScriptArgs) -> bool {
    if a.this_obj.is_null() {
        return true;
    }
    let actor = cast_to_actor(e, a.this_obj);
    if actor == 0 {
        return true;
    }
    let extra_list = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(actor))
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_9dc0,
        crate::extra_data::access::set_item_dropper(e, crate::word_as(extra_list), 0u32)
    );
    if saved_acquire_object(e, actor) != 0 {
        let process = saved_acquire_object(e, actor);
        e.vcall(process, 0x648, &args![1u32]);
        typed_call!(
            crate::ai::FAMILY,
            0x008b_3d30,
            crate::ai::actor_pathing::clear_look_at_target(e, crate::word_as(actor))
        );
        let process = saved_acquire_object(e, actor);
        e.vcall(process, 0x7ac, &args![0u32]);
    }
    true
}

// Typed from 005c9980
pub fn fn_005c9980(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([sunlight, ramp]) = parse_into(e, a, [0, 0]) else {
        return false;
    };
    let value = typed_call!(
        crate::pathing::FAMILY,
        0x0040_8840,
        crate::pathing::point::abs(e, crate::word_as(f32::from_bits(sunlight)))
    );
    e.set_global(HDR_SUNLIGHT_DIMMER, value);
    let value = typed_call!(
        crate::pathing::FAMILY,
        0x0040_8840,
        crate::pathing::point::abs(e, crate::word_as(f32::from_bits(ramp)))
    );
    e.set_global(HDR_LUM_RAMP, value);
    true
}

// Typed from 005c9a00
pub fn script_print_hdr_param_function(e: &mut Engine) -> bool {
    let manager = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::game_update::FAMILY,
        0x004e_3270,
        crate::game_update::image_space::image_space_manager(e)
    ))
    .ptr::<()>();
    console_print(e, &args![MSG_HDR_PARAMS]);
    console_print(e, &args![MSG_SISG]);
    let blur_radius = typed_call!(FAMILY, 0x005c_9b70, fn_005c9b70(e, manager));
    console_print(e, &args![FORMAT_BLUR, f64::from(blur_radius)]);
    let bright_scale = typed_call!(FAMILY, 0x005c_9bf0, fn_005c9bf0(e, manager));
    let bright_clamp = typed_call!(FAMILY, 0x005c_9bb0, fn_005c9bb0(e, manager));
    console_print(
        e,
        &args![
            FORMAT_BRIGHT,
            f64::from(bright_clamp),
            f64::from(bright_scale)
        ],
    );
    console_print(e, &args![MSG_SSP]);
    let sunlight_dimmer: f32 = e.global(HDR_SUNLIGHT_DIMMER);
    let lum_ramp: f32 = e.global(HDR_LUM_RAMP);
    console_print(
        e,
        &args![
            FORMAT_SUNLIGHT,
            f64::from(sunlight_dimmer),
            f64::from(lum_ramp)
        ],
    );
    console_print(e, &args![MSG_SHP]);
    let emissive_mult = typed_call!(FAMILY, 0x005c_9b30, fn_005c9b30(e, manager));
    let eye_adapt_speed = typed_call!(FAMILY, 0x005c_9c30, fn_005c9c30(e, manager));
    console_print(
        e,
        &args![
            FORMAT_EYE_ADAPT,
            f64::from(eye_adapt_speed),
            f64::from(emissive_mult)
        ],
    );
    let grass_dimmer: f32 = e.global(HDR_GRASS_DIMMER);
    let tree_dimmer: f32 = e.global(HDR_TREE_DIMMER);
    console_print(
        e,
        &args![
            FORMAT_DIMMERS,
            f64::from(tree_dimmer),
            f64::from(grass_dimmer)
        ],
    );
    let target_lum = typed_call!(FAMILY, 0x005c_9c70, fn_005c9c70(e, manager));
    let upper_lum_clamp = typed_call!(FAMILY, 0x005c_9cb0, fn_005c9cb0(e, manager));
    console_print(
        e,
        &args![
            FORMAT_LUM,
            f64::from(upper_lum_clamp),
            f64::from(target_lum)
        ],
    );
    true
}

/// The HDR effect of the image space manager (`005c9b30`'s and its
/// siblings' first step).
fn hdr_effect(e: &mut Engine, manager: Ptr) -> Ptr {
    engine_core::abi::RetVal::into_ret(typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_bbc0,
        crate::cell_refs::components::teswater_get_offset(e, crate::word_as(manager), 1u32)
    ))
    .ptr()
}

/// `ImageSpaceEffectHDR::pfData[index]` (`pfData` at +0x6c, Xbox PDB).
fn hdr_data(e: &mut Engine, effect: Ptr, index: u32) -> f32 {
    let data = e.mem.u32(effect.addr() + 0x6c);
    e.mem.f32(data + 4 * index)
}

// Typed from 005c9b30
pub fn fn_005c9b30(e: &mut Engine, this: Ptr) -> f32 {
    let effect = hdr_effect(e, this);
    typed_call!(FAMILY, 0x005c_9b50, fn_005c9b50(e, effect))
}

// Typed from 005c9b50
/// `ImageSpaceEffectHDR::pfData[HDR_EMISSIVE_MULT]` (index 3).
pub fn fn_005c9b50(e: &mut Engine, this: Ptr) -> f32 {
    hdr_data(e, this, 3)
}

// Typed from 005c9b70
/// The HDR blur radius (`HDR_BLUR_RADIUS`) of the manager's HDR effect.
pub fn fn_005c9b70(e: &mut Engine, this: Ptr) -> f32 {
    let effect = hdr_effect(e, this);
    typed_call!(FAMILY, 0x005c_9b90, fn_005c9b90(e, effect))
}

// Typed from 005c9b90
/// `ImageSpaceEffectHDR::pfData[HDR_BLUR_RADIUS]` (index 1).
pub fn fn_005c9b90(e: &mut Engine, this: Ptr) -> f32 {
    hdr_data(e, this, 1)
}

// Typed from 005c9bb0
/// The HDR bright clamp (`HDR_BRIGHT_CLAMP`) of the manager's HDR effect.
pub fn fn_005c9bb0(e: &mut Engine, this: Ptr) -> f32 {
    let effect = hdr_effect(e, this);
    typed_call!(FAMILY, 0x005c_9bd0, fn_005c9bd0(e, effect))
}

// Typed from 005c9bd0
/// `ImageSpaceEffectHDR::pfData[HDR_BRIGHT_CLAMP]` (index 7).
pub fn fn_005c9bd0(e: &mut Engine, this: Ptr) -> f32 {
    hdr_data(e, this, 7)
}

// Typed from 005c9bf0
/// The HDR bright scale (`HDR_BRIGHT_SCALE`) of the manager's HDR effect.
pub fn fn_005c9bf0(e: &mut Engine, this: Ptr) -> f32 {
    let effect = hdr_effect(e, this);
    typed_call!(FAMILY, 0x005c_9c10, fn_005c9c10(e, effect))
}

// Typed from 005c9c10
/// `ImageSpaceEffectHDR::pfData[HDR_BRIGHT_SCALE]` (index 6).
pub fn fn_005c9c10(e: &mut Engine, this: Ptr) -> f32 {
    hdr_data(e, this, 6)
}

// Typed from 005c9c30
pub fn fn_005c9c30(e: &mut Engine, this: Ptr) -> f32 {
    let effect = hdr_effect(e, this);
    typed_call!(FAMILY, 0x005c_9c50, fn_005c9c50(e, effect))
}

// Typed from 005c9c50
/// `ImageSpaceEffectHDR::pfData[HDR_EYE_ADAPT_SPEED]` (index 0).
pub fn fn_005c9c50(e: &mut Engine, this: Ptr) -> f32 {
    hdr_data(e, this, 0)
}

// Typed from 005c9c70
/// The HDR target luminance (`HDR_TARGET_LUM`) of the manager's HDR
/// effect.
pub fn fn_005c9c70(e: &mut Engine, this: Ptr) -> f32 {
    let effect = hdr_effect(e, this);
    typed_call!(FAMILY, 0x005c_9c90, fn_005c9c90(e, effect))
}

// Typed from 005c9c90
/// `ImageSpaceEffectHDR::pfData[HDR_TARGET_LUM]` (index 4).
pub fn fn_005c9c90(e: &mut Engine, this: Ptr) -> f32 {
    hdr_data(e, this, 4)
}

// Typed from 005c9cb0
pub fn fn_005c9cb0(e: &mut Engine, this: Ptr) -> f32 {
    let effect = hdr_effect(e, this);
    typed_call!(FAMILY, 0x005c_9cd0, fn_005c9cd0(e, effect))
}

// Typed from 005c9cd0
/// `ImageSpaceEffectHDR::pfData[HDR_UPPER_LUM_CLAMP]` (index 5).
pub fn fn_005c9cd0(e: &mut Engine, this: Ptr) -> f32 {
    hdr_data(e, this, 5)
}

// Typed from 005c9cf0
pub fn fn_005c9cf0(e: &mut Engine, a: ScriptArgs) -> bool {
    if a.this_obj.is_null() {
        return true;
    }
    let this = a.this_obj.addr();
    let mut length: f32 = e.global(DEFAULT_AXIS_LENGTH);
    if e.vcall(this, 0x1d0, &args![]).u32() != 0 {
        let node = e.vcall(this, 0x1d0, &args![]).u32();
        let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
        let radius = typed_call!(
            FAMILY,
            0x0084_d030,
            crate::scripts::run::float_at_c(e, Ptr::new(bound))
        );
        let half: f64 = e.global(HALF);
        #[allow(clippy::cast_possible_truncation)] // The product stored as a float.
        let half_radius = (radius * half) as f32;
        // `FCOMPP`/`TEST AH,0x41`/`JNZ`: the default is kept unless it is greater;
        // an unordered comparison keeps it too (005c9d73).
        if length > half_radius {
            length = half_radius;
        }
    }

    // Six `NiPoint3` vertices, six `NiColorA` colors and six connection
    // bytes.
    let vertices = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x48u32)
    )
    .addr();
    if vertices != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                crate::word_as(vertices),
                0xcu32,
                crate::word_as(6u32),
                crate::word_as(NI_POINT3_DEFAULT_CONSTRUCT)
            )
        );
    }
    let colors = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x60u32)
    )
    .addr();
    if colors != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                crate::word_as(colors),
                0x10u32,
                crate::word_as(6u32),
                crate::word_as(NI_COLOR_A_DEFAULT_CONSTRUCT)
            )
        );
    }
    let connections = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 6u32)
    )
    .addr();
    for (i, flag) in [1u8, 0, 1, 0, 1, 0].into_iter().enumerate() {
        e.mem.set_u8(connections + super::index(i), flag);
    }

    for i in 0..6 {
        e.with_stack(0x10, |e, temp| {
            let color = e
                .call(
                    NI_COLOR_A_CONSTRUCT,
                    &args![temp, 1.0f32, 1.0f32, 0.0f32, 1.0f32],
                )
                .u32();
            copy_words(e, colors + 0x10 * i, color, 4);
        });
    }

    let points = [
        (-length, 0.0f32, 0.0f32),
        (length, 0.0, 0.0),
        (0.0, -length, 0.0),
        (0.0, length, 0.0),
        (0.0, 0.0, -length),
        (0.0, 0.0, length),
    ];
    for (i, (x, y, z)) in points.into_iter().enumerate() {
        e.with_stack(0xc, |e, temp| {
            let point = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, temp, x, y, z)
            );
            copy_words(e, vertices + 0xc * super::index(i), point, 3);
        });
    }

    let storage = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xc4u32)
    );
    let lines = if storage == 0 {
        0
    } else {
        e.call(
            NI_LINES_CONSTRUCT,
            &args![
                storage,
                6u32,
                vertices,
                colors,
                0u32,
                1u32,
                0u32,
                connections
            ],
        )
        .u32()
    };
    let position = e.vcall(this, 0x1f4, &args![]).u32();
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(e, crate::word_as(lines), crate::word_as(position))
    );
    let seconds: f32 = e.global(DEBUG_OBJECT_SECONDS);
    let tes = e.global::<u32>(TES_SINGLETON);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8e20,
        crate::cell_refs::tes_p2::tes_add_temp_debug_object(
            e,
            crate::word_as(tes),
            crate::word_as(lines),
            crate::word_as(seconds)
        )
    );
    true
}

// Typed from 005ca4f0
/// Whether the pointer stored at `this` is non-null.
pub fn fn_005ca4f0(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr()) != 0
}
