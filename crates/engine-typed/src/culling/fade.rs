//! `BSFadeNode::OnVisible` (`00b4e490`): a fade node met by the culling walk decides how far it has
//! faded in or out (by the camera's distance, its type's multiplier, the frame time) and walks its
//! children only while its fade and its most alpha are not 0. About 700 of them in a street frame,
//! on the main thread and the parallel walk's helpers.
//!
//! What stays a call: the alpha set down the subtree (`RecursiveSetPropertyFadeAlpha`, `00b6bb30`),
//! the accumulator's kind test and its alpha grouping (a parallel walk logs those for main), and the
//! most-alpha callback. The float getters it calls (`0040ebd0`, `00404010`) are done in place, and the
//! square root of a stored float, stored again, is `f32::sqrt`.
//!
//! **Floats.** Both threads' control words: every other operation keeps the exe's x87 steps through
//! the exact helpers, each stored where the exe stores it.

use super::FAMILY;
use crate::nimain::{
    self,
    helpers::{assign_ref_counted, name_release, ni_new, release_and_clear},
};
use crate::nimain::{
    helpers::{
        append_slot_bool_viewer, append_slot_viewer_text, viewer_class_name, viewer_f32_bits,
        viewer_i32_word,
    },
    particles_data::append_viewer_string,
};
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// `BSFadeNode` fields (PC offsets): the world bound (+0x20), the flags (+0x30), the world
/// translation (+0x8c), the near and far distances (+0xac, +0xb0), `fLastFade` (+0xb4),
/// `fCurrentFade` (+0xb8), `fBoundRadius` (+0xbc), `eMultType` (+0xc4), `iFrameCounter` (+0xc8).
const TIME_SINCE_UPDATE: u32 = 0xc0;
const USER_DATA: u32 = 0xcc;
const BOUND_ARRAY: u32 = 0xd0;
const PARENT_ROOM_LIST: u32 = 0xd4;
const PARENT_PORTAL_LIST: u32 = 0xdc;
const FADE_NODE_RTTI: u32 = 0x011f_9140;
const MIN_NEAR_DISTANCE: u32 = 0x011f_914c;
const FADE_NODE_ANIM_NAME: u32 = 0x011f_913c;
const FADE_ALPHA: u32 = 0x011f_9154;
const FADE_NODE_ANIM_TEXT: u32 = 0x010a_9090;
const DEFAULT_DISTANCE: u32 = 0x0101_6970;
const CAPPED_FAR: u32 = 0x010a_90a4;
const CAPPED_NEAR: u32 = 0x010a_90a0;
const FADE_NODE_VTABLE: u32 = 0x010a_8f90;
const ALPHA_PROPERTY_VTABLE: u32 = 0x0101_62dc;
const FIXED_STRING_FROM_TEXT: u32 = 0x00a5_b690;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const DISABLED_DISTANCE: u32 = 0x0102_31b0;
const NEAR_DISABLED_TEXT: u32 = 0x010a_917c;
const NEAR_FORMAT: u32 = 0x010a_9168;
const FAR_DISABLED_TEXT: u32 = 0x010a_9150;
const FAR_FORMAT: u32 = 0x010a_913c;
const MULT_TYPE_FORMAT: u32 = 0x010a_912c;
const LAST_FADE_NAME: u32 = 0x010a_9120;
const CURRENT_FADE_NAME: u32 = 0x010a_9110;
const TIME_SINCE_UPDATE_NAME: u32 = 0x010a_90fc;
const FRAME_COUNTER_NAME: u32 = 0x010a_90ec;
const FADED_IN_NAME: u32 = 0x010a_90e0;
const IGNORE_FADE_NAME: u32 = 0x010a_90d4;
const LOD_FADING_OUT_NAME: u32 = 0x010a_90c4;
const HAS_MOVING_SOUND_NAME: u32 = 0x010a_90b4;
const HIGH_DETAIL_NAME: u32 = 0x010a_90a8;
const BSX_FLAGS_NAME: u32 = 0x0120_2ddc;
const WORLD_BOUND: u32 = 0x20;
const FLAGS: u32 = 0x30;
const WORLD_TRANSLATE: u32 = 0x8c;
const NEAR: u32 = 0xac;
const FAR: u32 = 0xb0;
const LAST_FADE: u32 = 0xb4;
const CURRENT_FADE: u32 = 0xb8;
const BOUND_RADIUS: u32 = 0xbc;
const MULT_TYPE: u32 = 0xc4;
const FRAME_COUNTER: u32 = 0xc8;
/// The camera's `m_fLODAdjust` (+0x110) and the process's camera (+0xc).
const CAMERA_LOD_ADJUST: u32 = 0x110;
const PROCESS_CAMERA: u32 = 0xc;
/// The statics: fading on, the multipliers, the times, thresholds, distance multiplier and most
/// increment, the frame time, the fade counter, the most-alpha callback.
const FADE_ENABLED: u32 = 0x011a_d7b4;
const MULTIPLIERS: u32 = 0x011a_d7b8;
const FADE_IN_TIME: u32 = 0x011a_d7e4;
const FADE_OUT_TIME: u32 = 0x011a_d7e8;
const FADE_IN_THRESHOLD: u32 = 0x011a_d7ec;
const FADE_OUT_THRESHOLD: u32 = 0x011a_d7f0;
const DISTANCE_MULTIPLIER: u32 = 0x011a_d7f4;
const MAX_FADE_INCREMENT: u32 = 0x011a_d7f8;
const FRAME_TIME: u32 = 0x011f_63a0;
const FADE_COUNTER: u32 = 0x011f_9138;
const MAX_ALPHA_ACCESS: u32 = 0x011f_9134;
/// 0.2 (the scale for a type whose multiplier is not positive) and 600.0 (the snap radius).
const UNSCALED_DISTANCE: u32 = 0x0101_df44;
const SNAP_RADIUS: u32 = 0x0101_786c;
const ONE: u32 = 0x3f80_0000;
/// The scene global (its +8 the accumulator), the accumulator's kind test and its argument, the
/// default bound, the alpha grouping, the subtree's fade alpha.
const SCENE_GLOBAL: u32 = 0x011f_4748;
const ACCUMULATOR_CHECK: u32 = 0x0043_b300;
const ACCUMULATOR_CHECK_ARGUMENT: u32 = 0x011f_a000;
const DEFAULT_BOUND: u32 = 0x011f_4288;

fn get(e: &Engine, node: u32, field: u32) -> u32 {
    e.mem.u32(node.wrapping_add(field))
}

fn put(e: &mut Engine, node: u32, field: u32, value: u32) {
    e.mem.set_u32(node.wrapping_add(field), value);
}

/// `0040ebd0`: the smaller of two floats (`b` when `b <= a`, so `a` on an unordered compare),
/// quieted as its `FLD` does.
fn float_min(a: u32, b: u32) -> f64 {
    let (a, b) = (x87_load32(a), x87_load32(b));
    if b <= a {
        b
    } else {
        a
    }
}

/// `00404010`: the larger of two floats (`a` when `b < a`, else `b`).
fn float_max(a: u32, b: u32) -> f64 {
    let (a, b) = (x87_load32(a), x87_load32(b));
    if b < a {
        a
    } else {
        b
    }
}

fn set_fade_alpha(e: &mut Engine, node: u32, bits: u32) {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_bb30,
        crate::shader::shader_util::fade_alpha(e, crate::word_as(node), crate::word_as(bits))
    );
}

fn set_fades(e: &mut Engine, node: u32, bits: u32) {
    put(e, node, CURRENT_FADE, bits);
    put(e, node, LAST_FADE, bits);
}

/// The fade-in step: the fade grows by the frame time over the fade-in time (at most the most
/// increment), up to 1; the alpha goes down the subtree, `fLastFade` follows, and flag 0x4000 is
/// set once the fade reaches 1.
fn fade_in_step(e: &mut Engine, node: u32) {
    let step = x87_store32(x87_div(
        x87_load32(e.global::<u32>(FRAME_TIME)),
        x87_m32(e.global::<u32>(FADE_IN_TIME)),
    ));
    let increment = x87_quiet_bits(e.global::<u32>(MAX_FADE_INCREMENT));
    let first = float_min(step, increment);
    let sum = x87_store32(x87_add(first, x87_m32(get(e, node, CURRENT_FADE))));
    let value = x87_quiet_bits(x87_store32(float_min(ONE, sum)));
    put(e, node, CURRENT_FADE, value);
    set_fade_alpha(e, node, value);
    let current = x87_quiet_bits(get(e, node, CURRENT_FADE));
    put(e, node, LAST_FADE, current);
    if 1.0 <= x87_m32(get(e, node, CURRENT_FADE)) {
        let flags = get(e, node, FLAGS);
        put(e, node, FLAGS, flags | 0x4000);
    }
}

/// The fade-out step: the fade shrinks by the frame time over the fade-out time (at most the most
/// increment), down to 0; the alpha goes down the subtree, `fLastFade` follows, and flag 0x4000 is
/// cleared once the fade is 0.
fn fade_out_step(e: &mut Engine, node: u32) {
    let current = x87_load32(get(e, node, CURRENT_FADE));
    let step = x87_store32(x87_div(
        x87_load32(e.global::<u32>(FRAME_TIME)),
        x87_m32(e.global::<u32>(FADE_OUT_TIME)),
    ));
    let increment = x87_quiet_bits(e.global::<u32>(MAX_FADE_INCREMENT));
    let decrement = float_min(step, increment);
    let lowered = x87_store32(x87_sub(current, decrement));
    let value = x87_quiet_bits(x87_store32(float_max(0, lowered)));
    put(e, node, CURRENT_FADE, value);
    set_fade_alpha(e, node, value);
    let current = x87_quiet_bits(get(e, node, CURRENT_FADE));
    put(e, node, LAST_FADE, current);
    if x87_m32(get(e, node, CURRENT_FADE)) <= 0.0 {
        let flags = get(e, node, FLAGS);
        put(e, node, FLAGS, flags & 0xffff_bfff);
    }
}

fn distance_vector(e: &Engine, t: u32, camera: u32) -> [u32; 3] {
    [0u32, 4, 8].map(|i| {
        let own = x87_load32(e.mem.u32(t.wrapping_add(WORLD_TRANSLATE + i)));
        let other = x87_m32(e.mem.u32(camera.wrapping_add(WORLD_TRANSLATE + i)));
        x87_store32(x87_sub(own, other))
    })
}

/// `(first² + second²) + third²` in the exe's operand order.
fn sum_of_squares(first: f64, second: f64, third: f64) -> f64 {
    let first_square = x87_mul(first, first);
    let second_square = x87_mul(second, second);
    let sum = x87_add(second_square, first_square);
    x87_add(sum, x87_mul(third, third))
}

/// The node's most alpha (`00b4df80`): the callback's answer rounded to a float, else 1.0.
// Typed from 00b4df80
pub fn most_alpha(e: &mut Engine, node: u32) -> f32 {
    let access = e.global::<u32>(MAX_ALPHA_ACCESS);
    if access != 0 {
        let value = e.call(access, &args![node]).st0;
        f32::from_bits(x87_quiet_bits(x87_store32(value)))
    } else {
        1.0
    }
}

fn node_on_visible(e: &mut Engine, node: u32, process: u32) {
    typed_call!(
        FAMILY,
        0x00a5_dbe0,
        super::visible::node_on_visible(e, Ptr::new(node), Ptr::new(process))
    );
}

// Typed from 00b4e490
/// `BSFadeNode::OnVisible` (`thiscall(node, process)`), as the translation describes it: with fading
/// off or flag 0x8000 simply visible; type 6 only fades in; otherwise the fade target from the
/// camera distance (scaled by the camera's LOD adjust over the type's multiplier, or 0.2 with the node
/// marked faded in when the multiplier is not positive), 1 up to the near distance and falling to the
/// far one (type 10: flag 0x10000000); a small node unseen for 20 fade frames snaps; the counter is
/// stored; the most alpha groups the node's alphas or the fade steps in or out; visible while the
/// fade and the most alpha are not 0.
pub fn on_visible(e: &mut Engine, this: Ptr, process: Ptr) {
    let (t, p) = (this.addr(), process.addr());
    let decision = decide(e, t, p);
    super::compact::note_fade(t, decision.visible);
    if decision.visible {
        node_on_visible(e, t, p);
    }
    finish(e, decision);
}

/// What [`decide`] found: whether the children are walked, and whether [`finish`] stops an alpha
/// grouping it started.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Decision {
    pub(crate) visible: bool,
    pub(crate) grouping: bool,
}

/// After the children: the alpha grouping [`decide`] started is stopped.
pub(crate) fn finish(e: &mut Engine, decision: Decision) {
    if decision.grouping {
        // The accumulator read again, as the exe reads it after the children.
        let accumulator = e.mem.u32(e.global::<u32>(SCENE_GLOBAL).wrapping_add(8));
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_3090,
            crate::shader::accumulator_passes::stop_grouping(e, crate::word_as(accumulator))
        );
    }
}

/// Everything `OnVisible` does before it walks the children (every write and call of it, in order):
/// whether it walks them, and the grouping it started.
pub(crate) fn decide(e: &mut Engine, t: u32, p: u32) -> Decision {
    let plain = Decision {
        visible: true,
        grouping: false,
    };
    let flags = get(e, t, FLAGS);
    if e.global::<u8>(FADE_ENABLED) == 0 || (flags >> 15) & 1 != 0 {
        return plain;
    }
    let mult_type = get(e, t, MULT_TYPE);
    if mult_type == 6 {
        if (flags >> 14) & 1 == 0 {
            fade_in_step(e, t);
        }
        return plain;
    }
    let multiplier = x87_quiet_bits(
        e.mem
            .u32(MULTIPLIERS.wrapping_add(mult_type.wrapping_mul(4))),
    );
    let camera = e.mem.u32(p.wrapping_add(PROCESS_CAMERA));
    let scale = if x87_load32(multiplier) > 0.0 {
        let adjust = x87_m32(e.mem.u32(camera.wrapping_add(CAMERA_LOD_ADJUST)));
        x87_store32(x87_div(adjust, x87_load32(multiplier)))
    } else {
        put(e, t, FLAGS, flags | 0x4000);
        set_fades(e, t, ONE);
        let current = x87_quiet_bits(get(e, t, CURRENT_FADE));
        set_fade_alpha(e, t, current);
        x87_quiet_bits(e.global::<u32>(UNSCALED_DISTANCE))
    };
    let delta = distance_vector(e, t, camera);
    let squared = x87_store32(sum_of_squares(
        x87_load32(delta[0]),
        x87_load32(delta[1]),
        x87_load32(delta[2]),
    ));
    let root = f32::from_bits(squared).sqrt().to_bits();
    let distance = x87_store32(x87_mul(x87_load32(root), x87_m32(scale)));
    let mut fade = ONE;
    let factor = x87_load32(e.global::<u32>(DISTANCE_MULTIPLIER));
    let near = x87_store32(x87_mul(x87_load32(get(e, t, NEAR)), factor));
    let near_value = x87_load32(near);
    let distance_value = x87_load32(distance);
    if near_value < distance_value {
        let beyond = x87_sub(distance_value, near_value);
        let far = x87_store32(x87_mul(factor, x87_load32(get(e, t, FAR))));
        let range = x87_sub(x87_load32(far), near_value);
        fade = x87_store32(x87_sub(1.0, x87_div(beyond, range)));
    }
    let mult_type = get(e, t, MULT_TYPE);
    if mult_type == 10 {
        fade = if (get(e, t, FLAGS) >> 28) & 1 != 0 {
            ONE
        } else {
            x87_store32(0.0)
        };
    }
    let fade_value = x87_load32(fade);
    let counter = i32::from_ne_bytes(e.global::<u32>(FADE_COUNTER).to_ne_bytes());
    let last_seen = i32::from_ne_bytes(get(e, t, FRAME_COUNTER).to_ne_bytes());
    if mult_type != 8
        && last_seen < counter.wrapping_sub(0x14)
        && x87_load32(e.global::<u32>(SNAP_RADIUS)) > x87_m32(get(e, t, BOUND_RADIUS))
    {
        let fade_in = x87_load32(e.global::<u32>(FADE_IN_THRESHOLD));
        let snap_in = fade_in < fade_value
            || ((get(e, t, FLAGS) >> 14) & 1 != 0
                && x87_load32(e.global::<u32>(FADE_OUT_THRESHOLD)) < fade_value);
        if snap_in {
            set_fade_alpha(e, t, ONE);
            put(e, t, CURRENT_FADE, ONE);
            let flags = get(e, t, FLAGS);
            put(e, t, FLAGS, flags | 0x4000);
            put(e, t, LAST_FADE, ONE);
        } else {
            set_fade_alpha(e, t, 0);
            put(e, t, CURRENT_FADE, 0);
            let flags = get(e, t, FLAGS);
            put(e, t, FLAGS, flags & 0xffff_bfff);
            put(e, t, LAST_FADE, 0);
        }
    }
    let counter = e.global::<u32>(FADE_COUNTER);
    put(e, t, FRAME_COUNTER, counter);
    let most = typed_call!(FAMILY, 0x00b4_df80, most_alpha(e, t)).to_bits();
    let most_value = x87_load32(most);
    let faded_in = (get(e, t, FLAGS) >> 14) & 1 != 0;
    let mut grouping = false;
    if faded_in && 0.0 < most_value && 1.0 > most_value {
        let accumulator = e.mem.u32(e.global::<u32>(SCENE_GLOBAL).wrapping_add(8));
        if e.call(
            ACCUMULATOR_CHECK,
            &args![ACCUMULATOR_CHECK_ARGUMENT, accumulator],
        )
        .u8()
            != 0
        {
            let bound = match get(e, t, WORLD_BOUND) {
                0 => DEFAULT_BOUND,
                bound => bound,
            };
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_3500,
                crate::shader::accumulator_passes::start_grouping(
                    e,
                    crate::word_as(accumulator),
                    crate::word_as(bound),
                    1
                )
            );
            grouping = true;
            set_fade_alpha(e, t, most);
            set_fades(e, t, most);
        }
    } else {
        let fade_in = x87_load32(e.global::<u32>(FADE_IN_THRESHOLD));
        let current = x87_m32(get(e, t, CURRENT_FADE));
        let step_in = (!faded_in && fade_value > fade_in)
            || (0.0 < current && 1.0 > current && fade_in < fade_value);
        if step_in {
            fade_in_step(e, t);
        } else {
            let fade_out = x87_load32(e.global::<u32>(FADE_OUT_THRESHOLD));
            let step_out = (faded_in && fade_out > fade_value) || {
                let current = x87_m32(get(e, t, CURRENT_FADE));
                1.0 > current && 0.0 < current && fade_value < fade_out
            };
            if step_out {
                fade_out_step(e, t);
            }
        }
    }
    Decision {
        visible: 0.0 < x87_m32(get(e, t, CURRENT_FADE)) && x87_m32(most) != 0.0,
        grouping,
    }
}

// Typed from 00b4dec0
pub fn set_lod_type(e: &mut Engine, this: Ptr, mult_type: u32) {
    put(e, this.addr(), MULT_TYPE, mult_type);
}

// Typed from 00b4dee0
pub fn load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    typed_call!(
        nimain::FAMILY,
        0x00a5_dd40,
        nimain::node::load_binary(e, this, stream)
    );
}

// Typed from 00b4def0
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: u32) -> bool {
    typed_call!(
        nimain::FAMILY,
        0x00a5_e5b0,
        nimain::node::register_streamables(e, this, stream)
    )
}

// Typed from 00b4df10
pub fn save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    typed_call!(
        nimain::FAMILY,
        0x00a5_e880,
        nimain::node::save_binary(e, this, stream)
    );
}

// Typed from 00b4df20
pub fn is_equal(e: &mut Engine, this: Ptr, other: u32) -> u32 {
    u32::from(typed_call!(
        nimain::FAMILY,
        0x00a5_e600,
        nimain::node::is_equal(e, this, other)
    ))
}

// Typed from 00b4df30
pub fn clear_parents(e: &mut Engine, this: Ptr) {
    let link = this.addr().wrapping_add(4);
    if e.mem.u32(link) != 0 {
        loop {
            let node = e.mem.u32(link);
            let next = e.mem.u32(node.wrapping_add(4));
            e.mem.set_u32(node.wrapping_add(4), 0);
            let node = e.mem.u32(link);
            if node != 0 {
                typed_call!(FAMILY, 0x00b4_df30, clear_parents(e, Ptr::new(node)));
                e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, node]);
            }
            e.mem.set_u32(link, next);
            if next == 0 {
                break;
            }
        }
    }
    e.mem.set_u32(this.addr(), 0);
}

// Typed from 00b4dfb0
pub fn mark_moving_sound(e: &mut Engine, object: u32) {
    if object == 0 {
        return;
    }
    let node = e.vcall(object, 0x10, &args![]).u32();
    if node != 0 {
        let flags = e.mem.u32(node.wrapping_add(0x30));
        e.mem.set_u32(node.wrapping_add(0x30), flags | 0x2_0000);
    }
}

// Typed from 00b4dfd0
pub fn set_range(e: &mut Engine, this: Ptr, near: f32, far: f32) {
    let least = x87_store32(f64::from(e.global::<u32>(MIN_NEAR_DISTANCE) as i32));
    let least = x87_load32(least);
    let mut near_bits = near.to_bits();
    let mut far_bits = far.to_bits();
    if least > x87_load32(near_bits) {
        near_bits = x87_store32(least);
        let twice = x87_add(least, least);
        if x87_load32(far_bits) < twice {
            far_bits = x87_store32(twice);
        }
    }
    put(e, this.addr(), NEAR, x87_quiet_bits(near_bits));
    put(e, this.addr(), FAR, x87_quiet_bits(far_bits));
}

// Typed from 00b4e030
pub fn within_limit(e: &mut Engine, this: Ptr, camera: Ptr, scale: f32) -> bool {
    let t = this.addr();
    let cam = camera.addr();
    let mult_type = get(e, t, MULT_TYPE) as i32;
    let mut adjust = x87_quiet_bits(e.mem.u32(cam.wrapping_add(CAMERA_LOD_ADJUST)));
    if mult_type == 9 {
        return false;
    }
    if (0..0xb).contains(&mult_type) {
        let multiplier = x87_load32(e.mem.u32(MULTIPLIERS + 4 * mult_type as u32));
        // FUCOM (multiplier vs 0); TEST AH,0x44; JNP: no division when it equals 0.
        if multiplier != 0.0 {
            adjust = x87_store32(x87_div(x87_m32(adjust), multiplier));
        }
    }
    let [dx, dy, dz] = distance_vector(e, t, cam);
    let squared = x87_store32(sum_of_squares(
        x87_load32(dy),
        x87_load32(dx),
        x87_load32(dz),
    ));
    let root = typed_call!(
        crate::crt::FAMILY,
        0x00ec_6040,
        crate::crt::math::ci_sqrt(e, x87_load32(squared))
    );
    let root = x87_store32(root);
    let mut distance = x87_store32(x87_mul(x87_load32(root), x87_m32(scale.to_bits())));
    // FLDZ; FCOM [distance]; TEST AH,0x41; JNZ: 0 replaces a negative distance.
    if 0.0 > x87_m32(distance) {
        distance = x87_store32(0.0);
    }
    let distance = x87_store32(x87_mul(x87_load32(distance), x87_m32(adjust)));
    let far = x87_mul(
        x87_load32(get(e, t, FAR)),
        x87_m32(e.global::<u32>(DISTANCE_MULTIPLIER)),
    );
    // FCOMPP (far vs distance); TEST AH,0x5; JNP: false when far < distance.
    far.partial_cmp(&x87_load32(distance)) != Some(std::cmp::Ordering::Less)
}

// Typed from 00b4e150
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_ecb0,
        crate::scene::node::node_new(e, this, 0)
    );
    let distance = x87_quiet_bits(e.global::<u32>(DEFAULT_DISTANCE));
    let t = this.addr();
    e.mem.set_u32(t, FADE_NODE_VTABLE);
    for offset in [0xd4, 0xd8, 0xdc, 0xe0] {
        e.mem.set_u32(t.wrapping_add(offset), 0);
    }
    put(e, t, NEAR, distance);
    let flags = get(e, t, FLAGS);
    put(e, t, FLAGS, flags & 0xfffd_3fff);
    put(e, t, FAR, distance);
    put(e, t, BOUND_ARRAY, 0);
    put(e, t, LAST_FADE, 0);
    put(e, t, MULT_TYPE, 0);
    put(e, t, CURRENT_FADE, 0);
    put(e, t, USER_DATA, 0);
    put(e, t, BOUND_RADIUS, 0);
    put(e, t, TIME_SINCE_UPDATE, 0);
    this
}

// Typed from 00b4e1e0
pub fn destroy(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), FADE_NODE_VTABLE);
    for offset in [
        PARENT_ROOM_LIST,
        PARENT_PORTAL_LIST,
        PARENT_PORTAL_LIST,
        PARENT_ROOM_LIST,
    ] {
        typed_call!(FAMILY, 0x00b4_df30, clear_parents(e, this.byte_add(offset)));
    }
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_e930,
        crate::scene::node::node_drop(e, this)
    );
}

// Typed from 00b4e270
pub fn init_sdm(e: &mut Engine) {
    let property = ni_new(e, 0x1c);
    if property != 0 {
        typed_call!(
            nimain::FAMILY,
            0x00a5_c200,
            nimain::object_net::construct(e, Ptr::new(property))
        );
        e.mem.set_u32(property, ALPHA_PROPERTY_VTABLE);
        e.mem.set_u16(property.wrapping_add(0x18), 0xec);
        e.mem.set_u8(property.wrapping_add(0x1a), 0);
    }
    assign_ref_counted(e, FADE_ALPHA, property);
    let alpha = e.global::<u32>(FADE_ALPHA);
    let flags = e.mem.u16(alpha.wrapping_add(0x18));
    e.mem.set_u16(alpha.wrapping_add(0x18), flags | 1);
    let name = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 4u32]).u32();
    if name != 0 {
        let handle = e
            .call(FIXED_STRING_FROM_TEXT, &args![FADE_NODE_ANIM_TEXT])
            .u32();
        e.mem.set_u32(name, handle);
        e.set_global(FADE_NODE_ANIM_NAME, name);
    } else {
        e.set_global(FADE_NODE_ANIM_NAME, 0u32);
    }
}

// Typed from 00b4e380
pub fn shutdown_sdm(e: &mut Engine) {
    release_and_clear(e, FADE_ALPHA);
    let name = e.global::<u32>(FADE_NODE_ANIM_NAME);
    if name != 0 {
        let handle = e.mem.u32(name);
        name_release(e, handle);
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, name]);
    }
    e.set_global(FADE_NODE_ANIM_NAME, 0u32);
}

// Typed from 00b4eaa0
pub fn create(e: &mut Engine) -> Ptr {
    new_fade(e)
}

fn new_fade(e: &mut Engine) -> Ptr {
    let block = ni_new(e, 0xe4);
    if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x00b4_e150, construct(e, Ptr::new(block)))
    }
}

// Typed from 00b4e3f0
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let clone = new_fade(e);
    typed_call!(
        nimain::FAMILY,
        0x00a5_dc80,
        nimain::node::copy_members(e, this, clone.addr(), cloning)
    );
    let flags = get(e, clone.addr(), FLAGS);
    put(e, clone.addr(), FLAGS, flags & 0xfffd_3fff);
    for offset in [NEAR, FAR] {
        let distance = x87_quiet_bits(get(e, this.addr(), offset));
        put(e, clone.addr(), offset, distance);
    }
    let mult = get(e, this.addr(), MULT_TYPE);
    put(e, clone.addr(), MULT_TYPE, mult);
    clone
}

// Typed from 00b4eb10
pub fn check_radius(e: &mut Engine, this: Ptr, camera: Ptr, _unused_2: u32) -> bool {
    let t = this.addr();
    if e.global::<u8>(FADE_ENABLED) != 0 {
        let cam = camera.addr();
        let adjust = x87_quiet_bits(e.mem.u32(cam.wrapping_add(CAMERA_LOD_ADJUST)));
        let mult_type = get(e, t, MULT_TYPE) as i32;
        let [dx, dy, dz] = distance_vector(e, t, cam);
        let mut multiplier = ONE;
        if mult_type > 0 && mult_type < 0xb {
            multiplier = x87_quiet_bits(e.mem.u32(MULTIPLIERS + 4 * mult_type as u32));
        }
        let mut fade_out = false;
        if mult_type == 6 {
            fade_out = true;
        } else {
            if mult_type == 10 {
                return true;
            }
            let capped_far = e.global::<u32>(CAPPED_FAR);
            // FLD 2600; FCOM [far]; TEST AH,0x5; JP: cap only when 2600 < far.
            if x87_load32(capped_far) < x87_m32(get(e, t, FAR)) {
                put(e, t, FAR, x87_quiet_bits(capped_far));
                let capped_near = x87_quiet_bits(e.global::<u32>(CAPPED_NEAR));
                put(e, t, NEAR, capped_near);
                let counter = e.global::<u32>(FADE_COUNTER) as i32;
                if (get(e, t, FRAME_COUNTER) as i32) < counter.wrapping_sub(0x14) {
                    fade_out = true;
                }
            }
        }
        if fade_out {
            let flags = get(e, t, FLAGS);
            put(e, t, FLAGS, flags & 0xffff_bfff);
            set_fades(e, t, x87_store32(0.0));
        }
        let bound = get(e, t, WORLD_BOUND);
        if bound != 0 {
            let radius = x87_quiet_bits(e.mem.u32(bound.wrapping_add(0xc)));
            put(e, t, BOUND_RADIUS, radius);
        }
        if matches!(mult_type, 1 | 5 | 4 | 6) {
            let counter = e.global::<u32>(FADE_COUNTER);
            put(e, t, FRAME_COUNTER, counter);
            return false;
        }
        let multiplier = x87_load32(multiplier);
        // FCOM (multiplier vs 0); TEST AH,0x41; JNZ: only a positive multiplier tests.
        if multiplier > 0.0 {
            let adjust = x87_store32(x87_div(x87_m32(adjust), multiplier));
            let length = e.with_stack(0xc, |e, vector| {
                for (i, word) in [dx, dy, dz].iter().enumerate() {
                    e.mem.set_u32(vector.addr() + 4 * i as u32, *word);
                }
                f64::from(typed_call!(
                    crate::pathing::FAMILY,
                    0x0045_7990,
                    crate::pathing::point::length(e, vector.cast())
                ))
            });
            let mut length = x87_store32(length);
            // FLDZ; FCOM [length]; TEST AH,0x41; JNZ: 0 replaces a negative length.
            if 0.0 > x87_m32(length) {
                length = x87_store32(0.0);
            }
            let distance = x87_store32(x87_mul(x87_load32(length), x87_m32(adjust)));
            let factor = x87_load32(e.global::<u32>(DISTANCE_MULTIPLIER));
            let near = x87_store32(x87_mul(x87_load32(get(e, t, NEAR)), factor));
            let far = x87_store32(x87_mul(factor, x87_m32(get(e, t, FAR))));
            let distance_value = x87_load32(distance);
            // FLD far; FCOM (far vs distance); TEST AH,0x5; JP: false only when far < it.
            if x87_load32(far) < distance_value {
                return false;
            }
            let near_value = x87_load32(near);
            // FLD near; FCOM ST2 (near vs distance); TEST AH,0x5; JP: in when not near < it.
            if near_value < distance_value {
                let beyond = x87_sub(distance_value, near_value);
                let range = x87_store32(x87_sub(x87_load32(far), near_value));
                let ratio = x87_div(beyond, x87_m32(range));
                let fade = x87_store32(x87_sub(1.0, ratio));
                // FLD threshold; FCOMPP (threshold vs fade); TEST AH,0x41; JNZ: in unless
                // the threshold is above the fade.
                if x87_load32(e.global::<u32>(FADE_OUT_THRESHOLD)) > x87_load32(fade) {
                    return false;
                }
            }
        }
    }
    let flags = get(e, t, FLAGS);
    put(e, t, FLAGS, flags | 0x4000);
    set_fades(e, t, ONE);
    set_fade_alpha(e, t, ONE);
    true
}

fn print_distance(e: &mut Engine, slot: u32, value: f64, disabled: u32, format: u32) {
    let buffer = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x40u32])
        .u32();
    e.mem.set_u32(slot, buffer);
    if value == e.global::<f64>(DISABLED_DISTANCE) {
        e.call(0x0040_6d00, &args![buffer, 0x40u32, disabled]);
    } else {
        e.call(0x0040_6d00, &args![buffer, 0x40u32, format, value]);
    }
}

// Typed from 00b4ed70
pub fn viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let node = this.addr();
    typed_call!(
        nimain::FAMILY,
        0x00a5_ea70,
        nimain::node::get_viewer_strings(e, this, strings.addr())
    );
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, strings.addr());
        let class = e.global::<u32>(FADE_NODE_RTTI);
        let text = viewer_class_name(e, Ptr::new(class));
        append_slot_viewer_text(e, strings, slot, text);
        let near = x87_load32(get(e, node, NEAR));
        let far = x87_load32(get(e, node, FAR));
        for (value, disabled, format) in [
            (near, NEAR_DISABLED_TEXT, NEAR_FORMAT),
            (far, FAR_DISABLED_TEXT, FAR_FORMAT),
        ] {
            print_distance(e, slot, value, disabled, format);
            append_viewer_string(e, strings, slot);
        }
        let buffer = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x40u32])
            .u32();
        let kind = get(e, node, MULT_TYPE);
        e.mem.set_u32(slot, buffer);
        e.call(0x0040_6d00, &args![buffer, 0x40u32, MULT_TYPE_FORMAT, kind]);
        append_viewer_string(e, strings, slot);
        for (label, field) in [
            (LAST_FADE_NAME, LAST_FADE),
            (CURRENT_FADE_NAME, CURRENT_FADE),
            (TIME_SINCE_UPDATE_NAME, TIME_SINCE_UPDATE),
        ] {
            let bits = x87_quiet_bits(get(e, node, field));
            let text = viewer_f32_bits(e, label, bits);
            append_slot_viewer_text(e, strings, slot, text);
        }
        let counter = get(e, node, FRAME_COUNTER);
        let text = viewer_i32_word(e, FRAME_COUNTER_NAME, counter);
        append_slot_viewer_text(e, strings, slot, text);
        for (label, bit) in [
            (FADED_IN_NAME, 14),
            (IGNORE_FADE_NAME, 15),
            (LOD_FADING_OUT_NAME, 16),
            (HAS_MOVING_SOUND_NAME, 17),
            (HIGH_DETAIL_NAME, 24),
        ] {
            let flag = (get(e, node, FLAGS) >> bit) & 1;
            append_slot_bool_viewer(e, strings, slot, label, flag as u8);
        }
    });
    let name = e.global::<u32>(BSX_FLAGS_NAME);
    let extra = typed_call!(
        crate::scene::FAMILY,
        0x00a5_bdd0,
        crate::scene::extra::get_extra_data(e, this, Ptr::new(name))
    );
    if !extra.is_null() {
        e.vcall(extra.addr(), 0x60, &args![strings]);
    }
}
