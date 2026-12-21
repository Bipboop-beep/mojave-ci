use engine_core::prelude::*;
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// Allocator used for the 0x1c byte extra data (`NiAlloc`-style, size).
const ALLOCATE: u32 = 0x00aa_13e0;
/// `NiFixedString(const char*)` constructor.
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
/// `NiFixedString` destructor.
const FIXED_STRING_DESTRUCT: u32 = 0x0043_81b0;
/// `ScreenCustomSplatter::uiCount` (Xbox PDB static).
const SPLATTER_COUNT: u32 = 0x011c_77dc;
/// `ScreenCustomSplatter::bEnabled` (Xbox PDB static, one byte).
const SPLATTER_ENABLED: u32 = 0x011c_77e8;
/// `ScreenCustomSplatter::bSecondsForFade` (Xbox PDB static, one byte).
const SPLATTER_SECONDS_FOR_FADE: u32 = 0x011c_77e9;
/// `ScreenCustomSplatter::fFadeTime` (Xbox PDB static, `float`).
const SPLATTER_FADE_TIME: u32 = 0x011c_77ec;
/// `ScreenCustomSplatter::spRoot` (Xbox PDB static `NiPointer<NiNode>`).
const SPLATTER_ROOT: u32 = 0x011c_7810;
/// `"ScreenSplatterRoot"`: the name given to every splatter node.
const SPLATTER_ROOT_NAME: u32 = 0x0102_28a8;
/// The global time object whose float at `+0xc` is the frame time
/// (`0084d030` reads it).
const FRAME_TIME_OBJECT: u32 = 0x011f_6394;
/// `+0xc` getter of the frame time object, in `ST0`.
const FRAME_TIME_GET: u32 = 0x0084_d030;
/// The game setting `fBloodSplatterDuration` (value at `+4`).
const SETTING_DURATION: u32 = 0x011c_fd4c;
/// The game setting `fBloodSplatterFadeStart`.
const SETTING_FADE_START: u32 = 0x011c_fc2c;
/// The game setting `fBloodSplatterFlareOffsetScale`.
const SETTING_FLARE_OFFSET_SCALE: u32 = 0x011c_eeb4;
/// The game setting `fBloodSplatterFlareMult`.
const SETTING_FLARE_MULT: u32 = 0x011c_f6a8;
/// Setting value pointer getter (`Setting*` to the value at `+4`; null gives
/// a scratch zero).
const SETTING_VALUE: u32 = 0x0040_3e20;
/// `0.0` (`double`).
const ZERO: u32 = 0x0101_2060;
/// `1.0` (`double`).
const ONE: u32 = 0x0101_2070;
/// `0.4` (`double`): the length in seconds of the flare fade in.
const FLARE_FADE_IN_SECONDS: u32 = 0x0102_28a0;
/// Child count of a `NiNode` (the 16-bit count of its child array).
const NODE_CHILD_COUNT: u32 = 0x0043_b480;
/// Child `index` of a `NiNode` (`this`, index).
const NODE_CHILD_AT: u32 = 0x0043_b4a0;
/// `NiObjectNET::GetExtraData(NiFixedString*)`.
const GET_EXTRA_DATA: u32 = 0x00a5_bdd0;
/// `+0xc` of the extra data: the `BSCustomSplatterData`.
const EXTRA_DATA_SPLATTER_DATA: u32 = 0x0048_d150;
/// `lerp(a, b, t0, t1, t)` as `fn_004b3ab0`.
const LERP: u32 = 0x004b_3ab0;
/// `NiUpdateData(time, bool, bool)` constructor (`this`, float, byte, byte).
const UPDATE_DATA_CONSTRUCT: u32 = 0x0043_d410;
/// `NiAVObject::Update(NiUpdateData&)` (the virtual at `+0xa4` with
/// `(data, 0)`, then the parent's at `+0xfc`).
const UPDATE: u32 = 0x00a5_9c60;
/// `min(a, b)` of two floats, in `ST0`.
const MIN: u32 = 0x0040_ebd0;
/// Creates the splatter node (`count`, two floats), returns the node.
const CREATE_SPLATTER_NODE: u32 = 0x004d_f040;
/// `NiObjectNET::AddExtraData(NiExtraData*)`.
const ADD_EXTRA_DATA: u32 = 0x00a5_bca0;
/// `NiObjectNET::SetName(NiFixedString&)`.
const SET_NAME: u32 = 0x00a5_b950;
/// `+0x14` of the extra data: the `fAlpha` of its `BSCustomSplatterData`.
const EXTRA_DATA_ALPHA: u32 = 0x007d_6bb0;
/// Hands the alpha pointer to the blood splatter shader property of every
/// geometry below the node.
const SET_ALPHA_POINTER: u32 = 0x00b8_1420;

/// Virtual slot (byte offset) of `NiNode::AttachChild(child, firstAvailable)`.
const NODE_ATTACH_CHILD_SLOT: u32 = 0xdc;
/// Virtual slot (byte offset) of `NiNode::DetachChildAt(index)`.
const NODE_DETACH_CHILD_AT_SLOT: u32 = 0xf0;

/// The float a setting holds (`Setting*` to its value, as `00403e20` gives).
fn setting_float(e: &mut Engine, setting: u32) -> f32 {
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.f32(value)
}

/// `NiPointer<NiNode>` dereference of `ScreenCustomSplatter::spRoot`.
fn splatter_root(e: &mut Engine) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, SPLATTER_ROOT))
}

// Typed from 004de600
/// Per-frame step over the splatters of `ScreenCustomSplatter::spRoot`
/// (the statics are those of the Xbox PDB `ScreenCustomSplatter`; the
/// method name is not confirmed). Does nothing while `bEnabled` is 0.
/// Otherwise, for every child that carries the `"CSD"` extra data: adds the
/// frame time to `fAge`; an age that reached `fDuration` takes the child's
/// `uiCount` off the global count and detaches the child (virtual `+0xf0`
/// with the index, which is not adjusted for the shifted children); a
/// younger one gets its `fAlpha` (`1 - lerp(0, 1, start, fDuration, age)`
/// once the fade has begun: with `bSecondsForFade` clear when
/// `age / fDuration >= fFadeTime` and `start = fBloodSplatterFadeStart *
/// fDuration`; set when `age >= fDuration - fFadeTime` and `start =
/// (fDuration - fFadeTime) / fDuration * fDuration`) and is updated with the
/// age as time. Afterwards the flare statics are refreshed from the two
/// flare settings and the fade-in static rises by `frame time / 0.4`
/// (capped at 1.0) while below 1.0.
pub fn fn_004de600(e: &mut Engine) {
    if e.mem.u8(SPLATTER_ENABLED) == 0 {
        return;
    }
    let root = splatter_root(e);
    let count = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b480,
        crate::dispatch::scene::child_count(e, crate::word_as(root))
    )
    .into_ret()
    .u32();
    let frame_time = typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(FRAME_TIME_OBJECT))
    )
    .into_ret()
    .f32();
    let mut index = 0u32;
    while index < count {
        let root = splatter_root(e);
        let child = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, crate::word_as(root), crate::word_as(index))
        )
        .addr();
        if child != 0 {
            let tag: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004d_e890,
                crate::forms::fields::read_splatter_tag(e)
            ))
            .ptr();
            let extra = typed_call!(
                crate::scene::FAMILY,
                0x00a5_bdd0,
                crate::scene::extra::get_extra_data(e, crate::word_as(child), crate::word_as(tag))
            )
            .addr();
            let data = typed_call!(
                crate::animation::FAMILY,
                0x0048_d150,
                crate::animation::transform::rotate_of(e, crate::word_as(extra))
            )
            .addr();
            // BSCustomSplatterData: fAge +0, fDuration +4, fAlpha +8, uiCount +0xc.
            let age = (e.mem.f32(data) as f64 + frame_time as f64) as f32;
            e.mem.set_f32(data, age);
            let duration = e.mem.f32(data + 4);
            if duration <= age {
                let total = e
                    .mem
                    .u32(SPLATTER_COUNT)
                    .wrapping_sub(e.mem.u32(data + 0xc));
                e.mem.set_u32(SPLATTER_COUNT, total);
                let root = splatter_root(e);
                e.vcall(root, NODE_DETACH_CHILD_AT_SLOT, &args![index]);
            } else {
                let fade_time = e.mem.f32(SPLATTER_FADE_TIME);
                if e.mem.u8(SPLATTER_SECONDS_FOR_FADE) == 0 {
                    if fade_time as f64 <= (x87_step(age as f64) / duration as f64).value() {
                        let start =
                            (setting_float(e, SETTING_FADE_START) as f64 * duration as f64) as f32;
                        let lerp = typed_call!(
                            crate::scene::FAMILY,
                            0x004b_3ab0,
                            crate::scene::maths::lerp(
                                e,
                                crate::word_as(0.0f32),
                                crate::word_as(1.0f32),
                                crate::word_as(start),
                                crate::word_as(duration),
                                crate::word_as(age)
                            )
                        )
                        .into_ret()
                        .f64();
                        e.mem.set_f32(data + 8, (x87_step(1.0) - lerp).single());
                    }
                } else if (x87_step(duration as f64) - fade_time as f64).value() <= age as f64 {
                    let fraction =
                        ((x87_step(duration as f64) - fade_time as f64) / duration as f64).single();
                    let start = (fraction as f64 * duration as f64) as f32;
                    let lerp = typed_call!(
                        crate::scene::FAMILY,
                        0x004b_3ab0,
                        crate::scene::maths::lerp(
                            e,
                            crate::word_as(0.0f32),
                            crate::word_as(1.0f32),
                            crate::word_as(start),
                            crate::word_as(duration),
                            crate::word_as(age)
                        )
                    )
                    .into_ret()
                    .f64();
                    e.mem.set_f32(data + 8, (x87_step(1.0) - lerp).single());
                }
                e.with_stack(0x10, |e, update_data| {
                    typed_call!(
                        crate::game_update::FAMILY,
                        0x0043_d410,
                        crate::game_update::frame::update_data_new(
                            e,
                            crate::word_as(update_data),
                            crate::word_as(age),
                            crate::word_as(1u32),
                            crate::word_as(0u32)
                        )
                    );
                    typed_call!(
                        crate::scene::FAMILY,
                        0x00a5_9c60,
                        crate::scene::walk::update(
                            e,
                            crate::word_as(child),
                            crate::word_as(update_data)
                        )
                    );
                });
            }
        }
        index += 1;
    }
    let offset_scale = setting_float(e, SETTING_FLARE_OFFSET_SCALE);
    typed_call!(
        crate::forms::FAMILY,
        0x004d_e8a0,
        crate::forms::fields::write_flare_offset_scale(e, crate::word_as(offset_scale))
    );
    let flare_mult = setting_float(e, SETTING_FLARE_MULT);
    typed_call!(
        crate::forms::FAMILY,
        0x004d_e8b0,
        crate::forms::fields::write_flare_mult(e, crate::word_as(flare_mult))
    );
    let fade_in = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_e8d0,
        crate::forms::fields::read_flare_fade_in(e)
    );
    if (fade_in as f64) < e.mem.f64(ONE) {
        let raised = (x87_step(frame_time as f64) / e.mem.f64(FLARE_FADE_IN_SECONDS)
            + fade_in as f64)
            .single();
        let capped = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(e, crate::word_as(1.0f32), crate::word_as(raised))
        )
        .into_ret()
        .f32();
        typed_call!(
            crate::forms::FAMILY,
            0x004d_e8c0,
            crate::forms::fields::write_flare_fade_in(e, crate::word_as(capped))
        );
    }
}

// Typed from 004de8e0
/// Adds a splatter (`ScreenCustomSplatter` statics, method name not
/// confirmed; cdecl, five words). Does nothing while `bEnabled` is 0 or
/// `count` is 0. Creates the splatter node (`004df040(count, argument_4,
/// argument_5)`), adds `count` to the global count, gives the node a
/// `BSCustomSplatterExtraData` (age 0, the duration, alpha 1, `count`; the
/// duration is `duration` when it is above 0, else `fBloodSplatterDuration`)
/// and the name `"ScreenSplatterRoot"`, attaches it to `spRoot`, hands the
/// alpha's address to the shader properties below it and updates `spRoot`
/// with time 0.
pub fn fn_004de8e0(
    e: &mut Engine,
    count: u32,
    duration: f32,
    _unused_3: u32,
    argument_4: f32,
    argument_5: f32,
) {
    if e.mem.u8(SPLATTER_ENABLED) == 0 || count == 0 {
        return;
    }
    let node = typed_call!(
        crate::scene::FAMILY,
        0x004d_f040,
        crate::scene::unplaced_a_004::splatter_build_geometry(
            e,
            crate::word_as(count),
            crate::word_as(argument_4),
            crate::word_as(argument_5)
        )
    )
    .addr();
    let total = e.mem.u32(SPLATTER_COUNT).wrapping_add(count);
    e.mem.set_u32(SPLATTER_COUNT, total);
    let duration = if duration as f64 > e.mem.f64(ZERO) {
        duration
    } else {
        setting_float(e, SETTING_DURATION)
    };
    let extra = e.with_stack(0x10, |e, data| {
        e.mem.set_f32(data.addr(), 0.0);
        e.mem.set_f32(data.addr() + 4, duration);
        e.mem.set_f32(data.addr() + 8, 1.0);
        e.mem.set_u32(data.addr() + 0xc, count);
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, crate::word_as(0x1cu32))
        )
        .into_ret()
        .ptr::<()>();
        if block.is_null() {
            0
        } else {
            e.inline_helper()
                .call(0x004d_ea80, &engine_core::args![block, data])
                .ptr::<()>()
                .addr()
        }
    });
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_bca0,
        crate::nimain::object_net::add_extra_data_unnamed(
            e,
            crate::word_as(node),
            crate::word_as(extra)
        )
    );
    e.with_stack(4, |e, name| {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(name),
                crate::word_as(SPLATTER_ROOT_NAME)
            )
        );
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_b950,
            crate::nimain::object_net::set_name(e, crate::word_as(node), crate::word_as(name))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(name))
        );
    });
    let root = splatter_root(e);
    e.vcall(root, NODE_ATTACH_CHILD_SLOT, &args![node, 1u32]);
    let alpha = typed_call!(
        crate::scene::FAMILY,
        0x007d_6bb0,
        crate::scene::frame::member_at_14(e, crate::word_as(extra))
    )
    .addr();
    typed_call!(
        crate::shader::FAMILY,
        0x00b8_1420,
        crate::shader::splatter_property::set_fade(e, crate::word_as(node), crate::word_as(alpha))
    );
    e.with_stack(0x10, |e, update_data| {
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(update_data),
                crate::word_as(0.0f32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        let root = splatter_root(e);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(root), crate::word_as(update_data))
        );
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004d_e600, fn_004de600()),
        entry!(0x004d_e8e0, fn_004de8e0(u32, f32, u32, f32, f32)),
    ]
}
