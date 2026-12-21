//! Native rewrites for the scene, math, splatter and container functions of batch
//! `unplaced-a-004`: vtable destructor `004b0530`, vector/motion/diagnostic helpers
//! (`004b4a10`..`004b5020`), float `asin`/`atan2` wrappers, 3x3 matrix access and
//! scene-graph property searches (`004b5510`..`004b5710`), frustum & text-key
//! helpers (`004b61d0`, `004b6220`), `ScreenCustomSplatter` and `ScreenSplatter`
//! setup/geometry/update/RNG (`004deb30`..`004e04e0`), map/array destructors and
//! list push (`004ed8c0`..`004edcc0`), and controller link visitors
//! (`004f05c0`..`004f06d0`).

use super::tree_geometry::copy_words;
use super::FAMILY;
use engine_core::abi::Ret;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

const VTABLE_4B0530: u32 = 0x0101_fc80;

const TRANSFORM_POINTS_FN: u32 = 0x011a_a050;
const GET_USER_NAME_IAT: u32 = 0x00fd_f014;
const USER_NAME_BUF: u32 = 0x011c_5fa0;
const FMT_PERCENT_S: u32 = 0x0101_9f08;
const FMT_COMPUTER_NAME: u32 = 0x0101_ffa8;
const COMPONENT_SCALE_ADDR: u32 = 0x011c_6294;
const DEFAULT_F30: u32 = 0x0101_6248;
const DEFAULT_F34: u32 = 0x0101_7870;
const DEFAULT_F38: u32 = 0x0101_b2d0;
const DEFAULT_F3C: u32 = 0x0101_ffc0;

const FRUSTUM_LOCAL_CTOR: u32 = 0x0062_40d0;
const TEXT_KEY_RTTI: u32 = 0x011f_36ac;
const FIND_BY_NAME_47A520: u32 = 0x0047_a520;
const ENTRY_OBJECT_717E50: u32 = 0x0071_7e50;

const SPLATTER_ENABLED: u32 = 0x011c_77e8;
const SPLATTER_FADE_FLAG: u32 = 0x011c_77e9;
const SPLATTER_FADE_TIME: u32 = 0x011c_77ec;
const SPLATTER_COUNT: u32 = 0x011c_77dc;
const SPLATTER_TEXTURES: u32 = 0x011c_7804;
const SPLATTER_ROOT: u32 = 0x011c_7810;
const SPLATTER_CAMERA: u32 = 0x011c_781c;
const SPLATTER_W_RADIUS: u32 = 0x0118_9500;
const SPLATTER_H_RADIUS: u32 = 0x0118_9504;
const SPLATTER_SECOND_LAYER: u32 = 0x011f_941e;

const DBL_SCALE_SIGNED: u32 = 0x0102_29b8;
const DBL_SCALE_UNSIGNED: u32 = 0x0102_29c0;
const DBL_ONE: u32 = 0x0101_2070;
const DBL_ZERO: u32 = 0x0101_2060;
const DBL_HALF: u32 = 0x0101_1588;
const DBL_MINUS_HALF: u32 = 0x0101_1598;
const FLT_HALF: u32 = 0x0101_6248;
const FLT_MINUS_HALF: u32 = 0x0102_295c;
const FLT_FAR: u32 = 0x0102_2958;
const FLT_CAMERA_Z: u32 = 0x0102_2960;

const SPD_TAG_GLOBAL: u32 = 0x011c_7830;
const SPD_TAG_LITERAL: u32 = 0x0102_2a18;
const SPLATTER_UPDATE_ENABLED: u32 = 0x011c_7834;
const SPLATTER_NODE_OWNER: u32 = 0x011c_786c;
const SPLATTER_RUNNING_TOTAL: u32 = 0x011c_7828;
const FRAME_TIMER_GLOBAL: u32 = 0x011f_6394;
const SETTING_FADE: u32 = 0x011c_fc2c;
const SETTING_FLARE_A: u32 = 0x011c_eeb4;
const SETTING_FLARE_B: u32 = 0x011c_f6a8;
const DBL_RATE_DIVISOR: u32 = 0x0102_28a0;
const SPLATTER_DATA_VTABLE: u32 = 0x0102_2a24;
const SETTING_LIMIT: u32 = 0x011c_f2b8;
const SETTING_DURATION: u32 = 0x011c_fd4c;
const ROOT_NAME_LITERAL: u32 = 0x0102_28a8;
const MAKE_SPLATTER_NODE: u32 = 0x004e_08a0;

const LINK_NODE_559A70: u32 = 0x0055_9a70;
const MAP_CLEAR_438AF0: u32 = 0x0043_8af0;

const MULTI_TARGET_TRANSFORM_RTTI: u32 = 0x011f_36bc;
const TREAD_TRANSFORM_RTTI: u32 = 0x011f_36e4;
const INVALID_LINK_INDEX: u32 = 0x0109_6320;
const FIND_TRANSFORM_LINK: u32 = 0x0043_b3b0;

const FLOAT_ZERO_BITS: u32 = 0;
const FLOAT_ONE_BITS: u32 = 0x3f80_0000;

#[inline]
fn signed_bits(bits: u32, negate: bool) -> u32 {
    let quiet = x87_quiet_bits(bits);
    if negate {
        quiet ^ 0x8000_0000
    } else {
        quiet
    }
}

// Typed from 004b0530
/// Destructor that writes vtable `0101fc80` to `this`.
pub fn vtable_destructor_4b0530(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_4B0530);
}

// Typed from 004b4a10
/// Calls the function pointer stored at `011aa050` with a zero-extended 16-bit
/// count and three pointer arguments, returning its `u32` result.
pub fn transform_points_dispatch(
    e: &mut Engine,
    count: u16,
    source: u32,
    destination: u32,
    transform: u32,
) -> u32 {
    let target: u32 = e.global(TRANSFORM_POINTS_FN);
    e.call(
        target,
        &args![u32::from(count), source, destination, transform],
    )
    .u32()
}

// Typed from 004b4a30
/// Queries `GetUserNameA` into `011c5fa0` with buffer size `0x104`; on success
/// logs `text` and `"Computer Name: %s"` formatted via `sprintf` to `0040fbe0`.
pub fn report_user_computer_name(e: &mut Engine, text: u32) {
    e.with_stack(0x110, |e, frame| {
        let line = frame.addr();
        let size_slot = frame.addr().wrapping_add(0x10c);
        e.mem.set_u32(size_slot, 0x104);
        if e.call(GET_USER_NAME_IAT, &args![USER_NAME_BUF, size_slot])
            .u32()
            != 0
        {
            typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words FMT_PERCENT_S, text);
            let name = typed_call!(
                crate::forms::FAMILY,
                0x0046_4f30,
                crate::forms::fields::tesdatahandler_return_self(e, USER_NAME_BUF);
                words USER_NAME_BUF; unused 0u32
            );
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_623a,
                crate::crt::printf::sprintf_entry(e, &args![line, FMT_COMPUTER_NAME, name]);
                words line, FMT_COMPUTER_NAME, name
            );
            typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words line);
        }
    });
}

// Typed from 004b4d10
/// Loads four floats from `this` via x87 `FLD`/`FSTP` (quieting signaling NaNs)
/// and forwards them to `004b4d50(out, x, y, z, w)`, returning `out`.
pub fn copy_four_floats_quiet(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let base = this.addr();
    let w = f32::from_bits(x87_quiet_bits(e.mem.u32(base.wrapping_add(12))));
    let z = f32::from_bits(x87_quiet_bits(e.mem.u32(base.wrapping_add(8))));
    let y = f32::from_bits(x87_quiet_bits(e.mem.u32(base.wrapping_add(4))));
    let x = f32::from_bits(x87_quiet_bits(e.mem.u32(base)));
    typed_call!(
        FAMILY,
        0x004b_4d50,
        store_four_floats_raw(e, out, x, y, z, w)
    );
    out
}

// Typed from 004b4d50
/// Packs four raw `f32` bit patterns into `[this..this+0x10]` using SSE moves
/// without quieting NaNs, returning `this`.
pub fn store_four_floats_raw(e: &mut Engine, this: Ptr, x: f32, y: f32, z: f32, w: f32) -> Ptr {
    let base = this.addr();
    for (idx, val) in [x, y, z, w].into_iter().enumerate() {
        let offset = u32::try_from(idx).unwrap_or(0).wrapping_mul(4);
        e.mem.set_u32(base.wrapping_add(offset), val.to_bits());
    }
    this
}

// Typed from 004b4db0
/// Extracts four vector lanes from `source` (`00458700` into aligned locals, then
/// `004586d0`) and stores each via x87 `FSTP` into `this[0..4]`, returning `this`.
pub fn load_four_lane_floats(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let base = this.addr();
    e.with_stack(0x50, |e, frame| {
        for idx in 0..4u32 {
            let local = frame.addr().wrapping_add(0x30).wrapping_sub(idx * 0x10);
            let elem = typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_8700,
                crate::cell_refs::tes_p2::fn_00458700(
                    e,
                    source,
                    Ptr::new(local),
                    crate::word_as::<i32>(idx)
                )
            );
            let value = typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_86d0,
                crate::cell_refs::tes_p2::fn_004586d0(e, elem)
            );
            e.mem.set_u32(
                base.wrapping_add(idx.wrapping_mul(4)),
                x87_store32(x87_load32(value.to_bits())),
            );
        }
    });
    this
}

// Typed from 004b4e50
/// Scales the three floats at `source` by the global factor at `011c6294` (reloading
/// the global per component on x87), writes them to `this[0..3]` with `0.0` at
/// `this[3]`, and returns `this`.
pub fn scale_vec3_zero_w(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let dst = this.addr();
    let src = source.addr();
    for lane in 0..3u32 {
        let off = lane.wrapping_mul(4);
        let scale = e.mem.u32(COMPONENT_SCALE_ADDR);
        let comp = e.mem.u32(src.wrapping_add(off));
        let prod = x87_store32(x87_mul(x87_load32(scale), x87_m32(comp)));
        e.mem.set_u32(dst.wrapping_add(off), prod);
    }
    e.mem.set_u32(dst.wrapping_add(0xc), 0);
    this
}

// Typed from 004b4ea0
/// Resolves `009d9f40(this)` and delegates to `hkpMotion::getMass` (`00c86430`),
/// forwarding its return registers unchanged.
pub fn motion_get_mass(e: &mut Engine, this: Ptr) -> Ret {
    let part = typed_call!(
        crate::dispatch::FAMILY,
        0x009d_9f40,
        crate::dispatch::scene::part_e0(e, this)
    );
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_6430,
        crate::havok::mopp_compilation::hkpmotion_sdk::hkp_motion_get_mass(e, part);
        registers part
    )
}

// Typed from 004b4ec0
/// Resolves `009d9f40(this)` and delegates to `004b4ee0`.
pub fn motion_position_from_part(e: &mut Engine, this: Ptr) -> Ptr {
    let part = typed_call!(
        crate::dispatch::FAMILY,
        0x009d_9f40,
        crate::dispatch::scene::part_e0(e, this)
    );
    typed_call!(FAMILY, 0x004b_4ee0, member_position_at_10(e, part))
}

// Typed from 004b4ee0
/// Passes `006815c0(this + 0x10)` to `00436aa0` and returns its pointer result.
pub fn member_position_at_10(e: &mut Engine, this: Ptr) -> Ptr {
    let member = typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.byte_add(0x10))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0043_6aa0,
        crate::dispatch::refs::position(e, Ptr::new(member))
    )
}

// Typed from 004b4f00
/// Resolves `009d9f40(this)` and delegates to `004b4f20`.
pub fn motion_member_at_10(e: &mut Engine, this: Ptr) -> Ptr {
    let part = typed_call!(
        crate::dispatch::FAMILY,
        0x009d_9f40,
        crate::dispatch::scene::part_e0(e, this)
    );
    typed_call!(FAMILY, 0x004b_4f20, member_at_10(e, part))
}

// Typed from 004b4f20
/// Returns `006815c0(this + 0x10)`.
pub fn member_at_10(e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.byte_add(0x10))
    ))
}

// Typed from 004b4f40
/// Constructs base `00537bb0`, zero-initializes the vec4 members at `+0x10` and
/// `+0x20` via `004b4fa0`, and copies default floats (`0.5`, `0.3`, `250.0`,
/// `0.95`) through x87 `FLD`/`FSTP` to `+0x30..+0x3c`.
pub fn construct_physics_bounds(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_7bb0,
        crate::cell_refs::tesland::fn_00537bb0(e, base)
    );
    typed_call!(
        FAMILY,
        0x004b_4fa0,
        vec4_default_construct(e, Ptr::new(base.wrapping_add(0x10)))
    );
    typed_call!(
        FAMILY,
        0x004b_4fa0,
        vec4_default_construct(e, Ptr::new(base.wrapping_add(0x20)))
    );
    for (offset, src) in [
        (0x30u32, DEFAULT_F30),
        (0x34, DEFAULT_F34),
        (0x38, DEFAULT_F38),
        (0x3c, DEFAULT_F3C),
    ] {
        let bits = x87_quiet_bits(e.mem.u32(src));
        e.mem.set_u32(base.wrapping_add(offset), bits);
    }
    this
}

// Typed from 004b4fa0
/// Default-constructs a 4-float vector at `this` by calling `004b4fc0` and
/// returning `this`.
pub fn vec4_default_construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x004b_4fc0, vec4_zero_fill(e, this));
    this
}

// Typed from 004b4fc0
/// Zero-fills four floats at `this` by calling `004b4ff0(this, 0, 0, 0, 0)`.
pub fn vec4_zero_fill(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x004b_4ff0,
        vec4_store_quiet(e, this, 0.0f32, 0.0f32, 0.0f32, 0.0f32)
    )
}

// Typed from 004b4ff0
/// Stores four floats to `[this..this+0x10]` via x87 `FLD`/`FSTP` (quieting
/// signaling NaNs) and returns `this`.
pub fn vec4_store_quiet(e: &mut Engine, this: Ptr, x: f32, y: f32, z: f32, w: f32) -> Ptr {
    let base = this.addr();
    for (idx, val) in [x, y, z, w].into_iter().enumerate() {
        let offset = u32::try_from(idx).unwrap_or(0).wrapping_mul(4);
        e.mem
            .set_u32(base.wrapping_add(offset), x87_quiet_bits(val.to_bits()));
    }
    this
}

// Typed from 004b5020
/// Invokes `006815c0(this)`, clears the word at `+0`, and returns `this`.
pub fn clear_first_word_after_self(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this));
    e.mem.set_u32(this.addr(), 0);
    this
}

// Typed from 004b5510
/// Forwards `value` through x87 `FLD`/`FSTP` to `004b5530`.
pub fn asinf_outer(e: &mut Engine, value: f32) -> f32 {
    typed_call!(FAMILY, 0x004b_5530, asinf_inner(e, x87_quiet(value)))
}

// Typed from 004b5530
/// Widens `value` to `f64`, calls CRT `asin` (`00ec9610`), and rounds the result
/// to `f32` via x87 `FSTP`.
pub fn asinf_inner(e: &mut Engine, value: f32) -> f32 {
    let wide = x87_load32(value.to_bits());
    let result = typed_call!(
        crate::crt::FAMILY,
        0x00ec_9610,
        crate::crt::math_a::asin(e, wide)
    );
    f32::from_bits(x87_store32(result))
}

// Typed from 004b5570
/// Forwards `y` and `x` through x87 `FLD`/`FSTP` to `004b5590`.
pub fn atan2f_outer(e: &mut Engine, y: f32, x: f32) -> f32 {
    typed_call!(
        FAMILY,
        0x004b_5590,
        atan2f_inner(e, x87_quiet(y), x87_quiet(x))
    )
}

// Typed from 004b5590
/// Widens `y` and `x` to `f64`, calls CRT `atan2` (`00ec9760`), and rounds the
/// result to `f32` via x87 `FSTP`.
pub fn atan2f_inner(e: &mut Engine, y: f32, x: f32) -> f32 {
    let wy = x87_load32(y.to_bits());
    let wx = x87_load32(x.to_bits());
    let result = typed_call!(
        crate::crt::FAMILY,
        0x00ec_9760,
        crate::crt::crt_e::atan2(e, wy, wx)
    );
    f32::from_bits(x87_store32(result))
}

// Typed from 004b55c0
/// Reads element `(row, column)` of a 3x3 float matrix at `this` via x87 `FLD`.
pub fn matrix3_element(e: &mut Engine, this: Ptr, row: u32, column: u32) -> f32 {
    let addr = this
        .addr()
        .wrapping_add(row.wrapping_mul(12))
        .wrapping_add(column.wrapping_mul(4));
    x87_quiet(e.mem.f32(addr))
}

fn find_matching_shader_property(e: &mut Engine, object: u32) -> Option<u32> {
    let kind = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_8220,
        crate::cell_refs::fields::extradataobjects_return_constant(e)
    );
    let prop = typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(e, object, crate::word_as::<i32>(kind))
    );
    if prop == 0 {
        return None;
    }
    let low = crate::word_as::<i32>(typed_call!(
        crate::pathing::FAMILY,
        0x0044_1110,
        crate::pathing::location::world_space(e, Ptr::new(prop))
    ));
    if low >= 8 {
        let high = crate::word_as::<i32>(typed_call!(
            crate::pathing::FAMILY,
            0x0044_1110,
            crate::pathing::location::world_space(e, Ptr::new(prop))
        ));
        if high <= 12 {
            return Some(prop);
        }
    }
    None
}

// Typed from 004b55e0
/// Walks the children of `node` in forward order, recursing into `NiNode`
/// children (vtable `+0xc`) and returning the first geometry child (vtable
/// `+0x18`) whose property kind 3 has type word in `8..=12`.
pub fn find_shader_property_forward(e: &mut Engine, node: u32) -> u32 {
    let mut found = 0u32;
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b480,
        crate::dispatch::scene::child_count(e, Ptr::new(node))
    ) == 0
    {
        return 0;
    }
    let count = u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b480,
        crate::dispatch::scene::child_count(e, Ptr::new(node))
    ));
    let mut index = 0u32;
    while index < count {
        if found != 0 {
            return found;
        }
        let child = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, Ptr::new(node), index)
        )
        .addr();
        if child != 0 {
            if e.vcall(child, 0xc, &args![]).u32() != 0 {
                found = typed_call!(FAMILY, 0x004b_55e0, find_shader_property_forward(e, child));
            } else if e.vcall(child, 0x18, &args![]).u32() != 0 {
                if let Some(prop) = find_matching_shader_property(e, child) {
                    return prop;
                }
            }
        }
        index = index.wrapping_add(1);
    }
    found
}

// Typed from 004b5710
/// Searches children of `node` from last to first for a child whose vtable `+0xc`
/// result yields a first sub-child (`0045bc00(0)`) with matching property kind 3
/// (`8..=12`), falling back to `004b55e0(node)`.
pub fn find_shader_property_backward(e: &mut Engine, node: u32) -> u32 {
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b480,
        crate::dispatch::scene::child_count(e, Ptr::new(node))
    ) == 0
    {
        return 0;
    }
    let mut index = u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b480,
        crate::dispatch::scene::child_count(e, Ptr::new(node))
    ))
    .wrapping_sub(1);
    loop {
        let child = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, Ptr::new(node), index)
        )
        .addr();
        if child != 0 {
            let inner = e.vcall(child, 0xc, &args![]).u32();
            if inner != 0 {
                let target = typed_call!(
                    crate::multibound::FAMILY,
                    0x0045_bc00,
                    crate::multibound::getters::node_child(e, Ptr::new(inner), 0)
                );
                if target != 0 {
                    if let Some(prop) = find_matching_shader_property(e, target) {
                        return prop;
                    }
                }
            }
        }
        if index == 0 {
            break;
        }
        index -= 1;
    }
    typed_call!(FAMILY, 0x004b_55e0, find_shader_property_forward(e, node))
}

// Typed from 004b61d0
/// Builds a bounding sphere on the stack from `(point_x, point_y, point_z)` and
/// quieted `radius`, then tests visibility against `camera` via `004b5ff0`.
pub fn test_point_in_frustum(
    e: &mut Engine,
    point_x: u32,
    point_y: u32,
    point_z: u32,
    camera: u32,
    radius: f32,
) -> u8 {
    if camera == 0 {
        return 0;
    }
    e.with_stack(0x1c, |e, frame| {
        let local = frame.addr();
        let point = local.wrapping_add(0x10);
        e.mem.set_u32(point, point_x);
        e.mem.set_u32(point.wrapping_add(4), point_y);
        e.mem.set_u32(point.wrapping_add(8), point_z);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_40d0,
            crate::havok::collision_listener::construct_record(e, crate::word_as(local))
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0098_ddd0,
            crate::ai::combat_behavior::combatgroup_initialize(e, Ptr::new(local), Ptr::new(point))
        );
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f790,
            crate::sky::runs::store_float_at_0c(e, Ptr::new(local), x87_quiet(radius))
        );
        u8::from(typed_call!(
            crate::dispatch::FAMILY,
            0x004b_5ff0,
            crate::dispatch::scene::in_frustum(e, Ptr::new(local), Ptr::new(camera))
        ))
    })
}

// Typed from 004b6220
/// Finds the first text-key entry matching prefix `text` (case-insensitively) on
/// sequence `name` of `object`'s controller manager, returning its time in `ST0`
/// or `0.0`.
pub fn lookup_text_key_time(e: &mut Engine, object: u32, name: u32, text: u32) -> f64 {
    if object == 0 {
        return 0.0;
    }
    let controller = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b230,
        crate::dispatch::scene::first_controller(e, Ptr::new(object))
    )
    .addr();
    let manager = typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(e, TEXT_KEY_RTTI, controller)
    );
    if manager == 0 {
        return 0.0;
    }
    let sequence = e.with_stack(4, |e, fixed| {
        let made = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(e, fixed, name)
        );
        let seq = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_a520,
            crate::forms::bgsopencloseform::fn_0047a520(
                e,
                crate::word_as(manager),
                crate::word_as(made)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, fixed)
        );
        seq
    });
    if sequence == 0 {
        return 0.0;
    }
    let keys = typed_call!(
        crate::interface::FAMILY,
        0x0070_0300,
        crate::interface::interface_ranges::fn_00700300(e, Ptr::new(sequence))
    );
    let (entries, count) = e.with_stack(4, |e, count_slot| {
        let ptr = typed_call!(
            crate::animation::FAMILY,
            0x0049_5f30,
            crate::animation::anim_object::text_key_entries(e, Ptr::new(keys), count_slot)
        );
        (ptr, e.mem.u32(count_slot.addr()))
    });
    let length = typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, text)
    );
    if length == 0 {
        return 0.0;
    }
    for idx in 0..count {
        let entry = entries.wrapping_add(idx.wrapping_mul(8));
        let key_obj = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, crate::word_as(entry))
        );
        let entry_str = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b1b0,
            crate::dispatch::forward::modelloader_forward(e, Ptr::new(key_obj))
        );
        if entry_str != 0
            && typed_call!(
                crate::crt::FAMILY,
                0x00ec_7ec0,
                crate::crt::string::strnicmp(e, entry_str, text, length)
            ) == 0
        {
            return typed_call!(
                crate::pathing::FAMILY,
                0x006a_7f50,
                crate::pathing::search::first_float(e, Ptr::new(entry))
            );
        }
    }
    0.0
}

fn read_setting_float_bits(e: &mut Engine, setting: u32) -> u32 {
    let addr = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, setting)
    );
    e.mem.u32(addr)
}

fn read_setting_float(e: &mut Engine, setting: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(read_setting_float_bits(e, setting)))
}

fn load_splatter_textures(e: &mut Engine) {
    let path1 = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, 0x011c_e918)
    );
    typed_call!(
        crate::sky::FAMILY,
        0x0063_fb70,
        crate::sky::run_0063fb70::texture_request(e, SPLATTER_TEXTURES + 4, path1)
    );
    let path0 = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, 0x011c_e284)
    );
    typed_call!(
        crate::sky::FAMILY,
        0x0063_fb70,
        crate::sky::run_0063fb70::texture_request(e, SPLATTER_TEXTURES, path0)
    );
    if e.global::<u8>(SPLATTER_SECOND_LAYER) != 0 {
        let path2 = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, 0x011c_ede8)
        );
        typed_call!(
            crate::sky::FAMILY,
            0x0063_fb70,
            crate::sky::run_0063fb70::texture_request(e, SPLATTER_TEXTURES + 8, path2)
        );
    }
}

fn alloc_ni_node(e: &mut Engine) -> u32 {
    let mem = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xac)
    );
    if mem == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x00a5_ecb0,
            super::node::node_new(e, Ptr::new(mem), 0)
        )
        .addr()
    }
}

fn alloc_constructed_array(e: &mut Engine, count: u32, elem_size: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, count.saturating_mul(elem_size))
    )
    .addr();
    if block != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                block,
                elem_size,
                crate::word_as::<i32>(count),
                0x0068_15c0
            )
        );
    }
    block
}

fn alloc_tri_shape(e: &mut Engine, count: u32, positions: u32, uvs: u32, triangles: u32) -> u32 {
    let mem = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xc4)
    );
    if mem == 0 {
        return 0;
    }
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_4410,
        crate::nimain::tri_shape::construct_from_arrays(
            e,
            Ptr::new(mem),
            count << 2,
            positions,
            0,
            0,
            uvs,
            1,
            0,
            count << 1,
            triangles
        )
    )
    .addr()
}

fn alloc_splatter_property(e: &mut Engine) -> u32 {
    let mem = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x70)
    );
    if mem == 0 {
        0
    } else {
        typed_call!(
            crate::shader::FAMILY,
            0x00b8_1200,
            crate::shader::splatter_property::construct(e, Ptr::new(mem))
        )
        .addr()
    }
}

fn attach_splatter_shape(e: &mut Engine, node: u32, shape: u32, prop: u32) {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9410,
        crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
            e,
            Ptr::new(shape),
            Ptr::new(prop)
        )
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00b5_7e30,
        crate::shader::manager::prepare_object(e, shape, 0, 0)
    );
    e.vcall(node, 0xdc, &args![shape, 1u32]);
}

// Typed from 004deb30
/// Initializes `ScreenCustomSplatter` inside a heap scope guard: checks the INI
/// enable byte, configures an orthographic-style frustum camera from renderer
/// aspect ratio, sets radii and fade time, creates the root `NiNode`, and loads
/// splatter textures.
pub fn splatter_init(e: &mut Engine) {
    const FRAME: u32 = 0x80;
    e.with_stack(FRAME, |e, frame| {
        let at = |offset: u32| frame.addr().wrapping_add(FRAME).wrapping_sub(offset);
        typed_call!(
            FAMILY,
            0x0040_4eb0,
            super::helpers::scope_enter(e, Ptr::new(at(0x10)), 7, 1, 0x0102_2968, 0xbd)
        );
        let enabled_ptr = typed_call!(
            crate::game_update::FAMILY,
            0x0040_8d60,
            crate::game_update::readers::setting_byte(e, 0x011c_77f4)
        );
        let enabled = e.mem.u8(enabled_ptr);
        e.set_global(SPLATTER_ENABLED, enabled);
        if e.global::<u8>(SPLATTER_ENABLED) != 0 {
            let renderer = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_c4b0,
                crate::cell_refs::fields::model_loader_renderer(e)
            );
            let width = typed_call!(
                FAMILY,
                0x004d_ee10,
                super::frame::renderer_width(e, Ptr::new(renderer))
            );
            let height = typed_call!(
                FAMILY,
                0x004d_ee70,
                super::frame::renderer_height(e, Ptr::new(renderer))
            );
            let aspect = x87_store32(x87_div(f64::from(width), f64::from(height)));

            let cam_mem = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0x114)
            );
            let cam = if cam_mem == 0 {
                0
            } else {
                typed_call!(
                    crate::culling::FAMILY,
                    0x00a7_12f0,
                    crate::culling::camera::camera_new(e, Ptr::new(cam_mem))
                )
                .addr()
            };
            typed_call!(
                FAMILY,
                0x0066_b0d0,
                super::helpers::pointer_assign(e, Ptr::new(SPLATTER_CAMERA), Ptr::new(cam))
            );

            let cam_z = f32::from_bits(x87_quiet_bits(e.global::<u32>(FLT_CAMERA_Z)));
            let pt = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, at(0x60), 0.0f32, 0.0f32, cam_z)
            );
            let cam = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, SPLATTER_CAMERA)
            );
            typed_call!(
                crate::animation::FAMILY,
                0x0044_0460,
                crate::animation::bone::set_translate(e, Ptr::new(cam), Ptr::new(pt))
            );

            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(e, at(0x28), 0.0f32, 0, 0)
            );
            let cam = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, SPLATTER_CAMERA)
            );
            typed_call!(
                FAMILY,
                0x00a5_9c60,
                super::walk::update(e, Ptr::new(cam), at(0x28))
            );

            let cam = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, SPLATTER_CAMERA)
            );
            typed_call!(
                crate::nimain::FAMILY,
                0x00a7_01b0,
                crate::nimain::camera::look_at_world_point(
                    e,
                    Ptr::new(cam),
                    Ptr::new(0x011f_426c),
                    Ptr::new(0x011a_9478)
                )
            );

            let frustum = at(0x48);
            typed_call!(
                crate::culling::FAMILY,
                0x00a7_1b70,
                crate::culling::camera::frustum_new(e, Ptr::new(frustum), 0)
            );
            e.mem.set_u8(frustum.wrapping_add(0x18), 0);
            let top = x87_quiet_bits(e.global::<u32>(FLT_HALF));
            e.mem.set_u32(frustum.wrapping_add(8), top);
            let bottom = x87_quiet_bits(e.global::<u32>(FLT_MINUS_HALF));
            e.mem.set_u32(frustum.wrapping_add(0xc), bottom);
            let left = x87_store32(x87_mul(x87_load32(aspect), e.global::<f64>(DBL_MINUS_HALF)));
            e.mem.set_u32(frustum, left);
            let right = x87_store32(x87_mul(x87_load32(aspect), e.global::<f64>(DBL_HALF)));
            e.mem.set_u32(frustum.wrapping_add(4), right);
            let far = x87_quiet_bits(e.global::<u32>(FLT_FAR));
            e.mem.set_u32(frustum.wrapping_add(0x14), far);
            e.mem.set_u32(frustum.wrapping_add(0x10), FLOAT_ONE_BITS);
            let cam = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, SPLATTER_CAMERA)
            );
            typed_call!(
                crate::culling::FAMILY,
                0x00a6_faf0,
                crate::culling::camera::set_view_frustum(e, Ptr::new(cam), Ptr::new(frustum))
            );

            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(e, at(0x1c), 0.0f32, 0, 0)
            );
            let cam = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, SPLATTER_CAMERA)
            );
            typed_call!(
                FAMILY,
                0x00a5_9c60,
                super::walk::update(e, Ptr::new(cam), at(0x1c))
            );

            let wr = x87_quiet_bits(e.mem.u32(frustum.wrapping_add(4)));
            e.set_global(SPLATTER_W_RADIUS, wr);
            let hr = x87_quiet_bits(e.mem.u32(frustum.wrapping_add(8)));
            e.set_global(SPLATTER_H_RADIUS, hr);

            let fade = x87_quiet_bits(read_setting_float_bits(e, SETTING_FADE));
            e.set_global(SPLATTER_FADE_TIME, fade);
            e.set_global(SPLATTER_FADE_FLAG, 0u8);

            let root = alloc_ni_node(e);
            typed_call!(
                FAMILY,
                0x0066_b0d0,
                super::helpers::pointer_assign(e, Ptr::new(SPLATTER_ROOT), Ptr::new(root))
            );
            e.set_global(SPLATTER_COUNT, 0u32);
            load_splatter_textures(e);
        }
        typed_call!(
            FAMILY,
            0x0040_4ee0,
            super::helpers::scope_leave(e, Ptr::new(at(0x10)))
        );
    });
}

// Typed from 004deed0
/// Requests texture `path` into `ScreenCustomSplatter` texture slot `index`
/// (`0..=2`); returns `false` when `index > 2`.
pub fn splatter_load_texture(e: &mut Engine, path: Ptr, index: u8) -> bool {
    if index > 2 {
        return false;
    }
    typed_call!(
        crate::sky::FAMILY,
        0x0063_fb70,
        crate::sky::run_0063fb70::texture_request(
            e,
            SPLATTER_TEXTURES.wrapping_add(u32::from(index).wrapping_mul(4)),
            path.addr()
        )
    );
    true
}

// Typed from 004def00
/// Stores `fade_time` (quieted via x87) and `flag` for `ScreenCustomSplatter`,
/// returning `true`.
pub fn splatter_set_fade_time(e: &mut Engine, fade_time: f32, flag: u8) -> bool {
    e.set_global(SPLATTER_FADE_TIME, x87_quiet_bits(fade_time.to_bits()));
    e.set_global(SPLATTER_FADE_FLAG, flag);
    true
}

// Typed from 004def20
/// Shuts down `ScreenCustomSplatter`: clears the root's child array and releases
/// root and camera when enabled, disables the flag, and clears all three texture
/// smart pointers.
pub fn splatter_shutdown(e: &mut Engine) {
    if e.global::<u8>(SPLATTER_ENABLED) != 0 {
        let root = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, SPLATTER_ROOT));
        typed_call!(
            FAMILY,
            0x004d_ef90,
            node_clear_temp_effects(e, Ptr::new(root))
        );
        typed_call!(
            FAMILY,
            0x0066_b0d0,
            super::helpers::pointer_assign(e, Ptr::new(SPLATTER_ROOT), Ptr::new(0))
        );
        typed_call!(
            FAMILY,
            0x0066_b0d0,
            super::helpers::pointer_assign(e, Ptr::new(SPLATTER_CAMERA), Ptr::new(0))
        );
    }
    e.set_global(SPLATTER_ENABLED, 0u8);
    for idx in 0..3u32 {
        typed_call!(
            FAMILY,
            0x0066_b0d0,
            super::helpers::pointer_assign(
                e,
                Ptr::new(SPLATTER_TEXTURES.wrapping_add(idx.wrapping_mul(4))),
                Ptr::new(0)
            )
        );
    }
}

// Typed from 004def90
/// Removes all elements from the `NiTArray` at `this + 0x9c` via `004dffa0`.
pub fn node_clear_temp_effects(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::garbage::FAMILY,
        0x004d_ffa0,
        crate::garbage::collector::ni_t_array_ni_pointer_bs_temp_effect_remove_all(
            e,
            Ptr::new(this.addr().wrapping_add(0x9c))
        )
    );
}

// Typed from 004defb0
/// Resets `ScreenCustomSplatter` when enabled: clears root children, resets
/// count/fade fields, and reloads textures from INI settings.
pub fn splatter_reset(e: &mut Engine) {
    if e.global::<u8>(SPLATTER_ENABLED) == 0 {
        return;
    }
    let root = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, SPLATTER_ROOT));
    typed_call!(
        FAMILY,
        0x004d_ef90,
        node_clear_temp_effects(e, Ptr::new(root))
    );
    e.set_global(SPLATTER_COUNT, 0u32);
    e.set_global(SPLATTER_FADE_TIME, FLOAT_ZERO_BITS);
    e.set_global(SPLATTER_FADE_FLAG, 0u8);
    load_splatter_textures(e);
}

const QUAD_CORNERS: [(bool, bool, [u32; 3]); 4] = [
    (true, false, [0xe0, 0xec, 0xf8]),
    (false, false, [0x104, 0x110, 0x11c]),
    (true, true, [0x128, 0x134, 0x140]),
    (false, true, [0x14c, 0x158, 0x164]),
];

const LAYER2_CORNERS: [[u32; 3]; 4] = [
    [0x170, 0x17c, 0x188],
    [0x194, 0x1a0, 0x1ac],
    [0x1b8, 0x1c4, 0x1d0],
    [0x1dc, 0x1e8, 0x1f4],
];

const LAYER1_UV_TEMPS: [[u32; 2]; 4] = [
    [0x1fc, 0x204],
    [0x20c, 0x214],
    [0x21c, 0x224],
    [0x22c, 0x234],
];

const LAYER2_UV_TEMPS: [u32; 4] = [0x23c, 0x244, 0x24c, 0x254];

// Typed from 004df040
/// Builds a splatter `NiNode` containing `count` randomly positioned and sized
/// quads (and a second layer shape when `011f941e` is nonzero), attaches shader
/// properties with the active splatter textures, and returns the node.
pub fn splatter_build_geometry(
    e: &mut Engine,
    count: u32,
    width_scale: f32,
    depth_scale: f32,
) -> Ptr {
    const FRAME: u32 = 0x2a0;
    let node = alloc_ni_node(e);
    let positions = alloc_constructed_array(e, count << 2, 0xc);
    let uvs = alloc_constructed_array(e, count << 2, 8);
    let triangles = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, count.wrapping_mul(6).saturating_mul(2))
    )
    .addr();
    let (pos2, uv2, tri2) = if e.global::<u8>(SPLATTER_SECOND_LAYER) != 0 {
        let p = alloc_constructed_array(e, count << 2, 0xc);
        let u = alloc_constructed_array(e, count << 2, 8);
        let t = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, count.wrapping_mul(6).saturating_mul(2))
        )
        .addr();
        (p, u, t)
    } else {
        (0, 0, 0)
    };

    e.with_stack(FRAME, |e, frame| {
        let at = |offset: u32| frame.addr().wrapping_add(FRAME).wrapping_sub(offset);
        let translation = at(0x88);
        let matrix = at(0x7c);
        let uv_offset = at(0x50);
        for i in 0..count {
            let rx = typed_call!(FAMILY, 0x004d_fea0, random_signed_unit(e));
            let x = x87_store32(x87_mul(
                x87_load32(rx.to_bits()),
                x87_m32(e.global::<u32>(SPLATTER_W_RADIUS)),
            ));
            let ry = typed_call!(FAMILY, 0x004d_fea0, random_signed_unit(e));
            let y = x87_store32(x87_mul(
                x87_load32(ry.to_bits()),
                x87_m32(e.global::<u32>(SPLATTER_H_RADIUS)),
            ));
            typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(
                    e,
                    translation,
                    f32::from_bits(x87_quiet_bits(x)),
                    f32::from_bits(x87_quiet_bits(y)),
                    0.0f32
                )
            );

            let high = read_setting_float(e, 0x011c_faa0);
            let low = read_setting_float(e, 0x011c_f9a4);
            let raw_size = typed_call!(
                crate::forms::FAMILY,
                0x0047_6b70,
                crate::forms::operations::random_float(e, low, high)
            );
            let size_bits = x87_store32(x87_mul(
                x87_load32(x87_store32(x87_load32(raw_size.to_bits()))),
                x87_m32(width_scale.to_bits()),
            ));

            let high = read_setting_float(e, 0x011c_f980);
            let low = read_setting_float(e, 0x011c_fae0);
            let raw_depth = typed_call!(
                crate::forms::FAMILY,
                0x0047_6b70,
                crate::forms::operations::random_float(e, low, high)
            );
            let high = read_setting_float(e, 0x011c_f920);
            let low = read_setting_float(e, 0x011c_eca0);
            let raw_other = typed_call!(
                crate::forms::FAMILY,
                0x0047_6b70,
                crate::forms::operations::random_float(e, low, high)
            );
            let mut depth_bits = x87_store32(x87_mul(
                x87_load32(x87_store32(x87_load32(raw_depth.to_bits()))),
                x87_m32(depth_scale.to_bits()),
            ));
            let other_depth_bits = x87_store32(x87_mul(
                x87_load32(x87_store32(x87_load32(raw_other.to_bits()))),
                x87_m32(depth_scale.to_bits()),
            ));

            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
            typed_call!(
                FAMILY,
                0x004d_fdd0,
                matrix3_set_identity(e, Ptr::new(matrix))
            );
            let chance = read_setting_float(e, 0x011c_efe4);
            if typed_call!(FAMILY, 0x004d_ff00, random_chance(e, chance)) {
                depth_bits = x87_quiet_bits(other_depth_bits);
            }

            let ru = typed_call!(FAMILY, 0x004d_fea0, random_signed_unit(e));
            let u_bits = if x87_load32(ru.to_bits()) > e.global::<f64>(DBL_ZERO) {
                FLOAT_ZERO_BITS
            } else {
                x87_store32(e.global::<f64>(DBL_HALF))
            };
            let rv = typed_call!(FAMILY, 0x004d_fea0, random_signed_unit(e));
            let v_bits = if x87_load32(rv.to_bits()) > e.global::<f64>(DBL_ZERO) {
                FLOAT_ZERO_BITS
            } else {
                x87_store32(e.global::<f64>(DBL_HALF))
            };
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_2dc0,
                crate::dispatch::math::point2_new(
                    e,
                    Ptr::new(uv_offset),
                    f32::from_bits(x87_quiet_bits(u_bits)),
                    f32::from_bits(x87_quiet_bits(v_bits))
                )
            );
            let half_size_bits = x87_quiet_bits(read_setting_float_bits(e, 0x011c_f2c4));

            let first = i << 2;
            let place_corner = |e: &mut Engine, xb: u32, yb: u32, temps: [u32; 3], dst: u32| {
                let pt = typed_call!(
                    leaf::FAMILY,
                    0x0041_6870,
                    leaf::point3_new(
                        e,
                        at(temps[0]),
                        f32::from_bits(xb),
                        f32::from_bits(yb),
                        f32::from_bits(x87_quiet_bits(depth_bits))
                    )
                );
                let rotated = typed_call!(
                    crate::dispatch::FAMILY,
                    0x004b_4500,
                    crate::dispatch::math::rotate(
                        e,
                        Ptr::new(matrix),
                        Ptr::new(at(temps[1])),
                        Ptr::new(pt)
                    )
                )
                .addr();
                let moved = typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9e90,
                    crate::pathing::point::add(
                        e,
                        Ptr::new(rotated),
                        Ptr::new(at(temps[2])),
                        Ptr::new(translation)
                    )
                )
                .addr();
                copy_words(e, moved, dst, 3);
            };

            for (j, &(neg_x, neg_y, temps)) in QUAD_CORNERS.iter().enumerate() {
                let j = u32::try_from(j).unwrap_or(0);
                let dst = first
                    .wrapping_add(j)
                    .wrapping_mul(12)
                    .wrapping_add(positions);
                place_corner(
                    e,
                    signed_bits(size_bits, neg_x),
                    signed_bits(size_bits, neg_y),
                    temps,
                    dst,
                );
            }
            if e.global::<u8>(SPLATTER_SECOND_LAYER) != 0 {
                for (j, &temps) in LAYER2_CORNERS.iter().enumerate() {
                    let (neg_x, neg_y, _) = QUAD_CORNERS[j];
                    let j = u32::try_from(j).unwrap_or(0);
                    let dst = first.wrapping_add(j).wrapping_mul(12).wrapping_add(pos2);
                    place_corner(
                        e,
                        signed_bits(half_size_bits, neg_x),
                        signed_bits(half_size_bits, neg_y),
                        temps,
                        dst,
                    );
                }
            }

            let uv_base = first.wrapping_mul(8).wrapping_add(uvs);
            for (j, temps) in LAYER1_UV_TEMPS.into_iter().enumerate() {
                let half = || f32::from_bits(x87_quiet_bits(e.global::<u32>(FLT_HALF)));
                let cv = if j < 2 { half() } else { 0.0 };
                let cu = if j % 2 == 0 { half() } else { 0.0 };
                let j = u32::try_from(j).unwrap_or(0);
                let pair = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_2dc0,
                    crate::dispatch::math::point2_new(e, Ptr::new(at(temps[0])), cu, cv)
                );
                let sum = typed_call!(
                    FAMILY,
                    0x004d_fe30,
                    point2_add(e, pair, Ptr::new(at(temps[1])), Ptr::new(uv_offset))
                )
                .addr();
                e.mem
                    .set_u64(uv_base.wrapping_add(j.wrapping_mul(8)), e.mem.u64(sum));
            }
            if e.global::<u8>(SPLATTER_SECOND_LAYER) != 0 {
                let whole = [(1.0f32, 1.0f32), (0.0, 1.0), (1.0, 0.0), (0.0, 0.0)];
                let uv2_base = first.wrapping_mul(8).wrapping_add(uv2);
                for (j, ((cu, cv), temp)) in whole.iter().zip(LAYER2_UV_TEMPS).enumerate() {
                    let j = u32::try_from(j).unwrap_or(0);
                    let pair = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0045_2dc0,
                        crate::dispatch::math::point2_new(e, Ptr::new(at(temp)), *cu, *cv)
                    )
                    .addr();
                    e.mem
                        .set_u64(uv2_base.wrapping_add(j.wrapping_mul(8)), e.mem.u64(pair));
                }
            }

            let order = [0u32, 2, 1, 1, 2, 3];
            let tri_off = i.wrapping_mul(6).wrapping_mul(2);
            for (j, &k) in order.iter().enumerate() {
                let j = u32::try_from(j).unwrap_or(0);
                let idx16 = crate::word_as::<u16>(first.wrapping_add(k));
                e.mem.set_u16(
                    triangles
                        .wrapping_add(tri_off)
                        .wrapping_add(j.wrapping_mul(2)),
                    idx16,
                );
            }
            if e.global::<u8>(SPLATTER_SECOND_LAYER) != 0 {
                for (j, &k) in order.iter().enumerate() {
                    let j = u32::try_from(j).unwrap_or(0);
                    let idx16 = crate::word_as::<u16>(first.wrapping_add(k));
                    e.mem.set_u16(
                        tri2.wrapping_add(tri_off).wrapping_add(j.wrapping_mul(2)),
                        idx16,
                    );
                }
            }
        }
    });

    let shape = alloc_tri_shape(e, count, positions, uvs, triangles);
    let prop = alloc_splatter_property(e);
    let tex1 = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, SPLATTER_TEXTURES + 4)
    );
    typed_call!(
        FAMILY,
        0x004d_fe80,
        splatter_set_property_texture(e, Ptr::new(prop), 0, Ptr::new(tex1))
    );
    let tex0 = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, SPLATTER_TEXTURES)
    );
    typed_call!(
        FAMILY,
        0x004d_fe80,
        splatter_set_property_texture(e, Ptr::new(prop), 1, Ptr::new(tex0))
    );
    attach_splatter_shape(e, node, shape, prop);

    if e.global::<u8>(SPLATTER_SECOND_LAYER) != 0 {
        let shape2 = alloc_tri_shape(e, count, pos2, uv2, tri2);
        let prop2 = alloc_splatter_property(e);
        let tex2 = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, SPLATTER_TEXTURES + 8)
        );
        typed_call!(
            FAMILY,
            0x004d_fe80,
            splatter_set_property_texture(e, Ptr::new(prop2), 0, Ptr::new(tex2))
        );
        attach_splatter_shape(e, node, shape2, prop2);
    }
    Ptr::new(node)
}

// Typed from 004dfdd0
/// Writes the 3x3 single-precision identity matrix into `[this..this+0x24]`.
pub fn matrix3_set_identity(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for i in 0..9u32 {
        let bits = if i % 4 == 0 {
            FLOAT_ONE_BITS
        } else {
            FLOAT_ZERO_BITS
        };
        e.mem.set_u32(base.wrapping_add(i.wrapping_mul(4)), bits);
    }
}

// Typed from 004dfe30
/// Adds two 2D float vectors (`this + other`) via x87 `FADD`/`FSTP`, stores the
/// result into `out`, and returns `out`.
pub fn point2_add(e: &mut Engine, this: Ptr, out: Ptr, other: Ptr) -> Ptr {
    let x = e.mem.u32(this.addr());
    let y = e.mem.u32(this.addr().wrapping_add(4));
    let sx = x87_store32(x87_add(x87_load32(x), x87_m32(e.mem.u32(other.addr()))));
    let sy = x87_store32(x87_add(
        x87_load32(y),
        x87_m32(e.mem.u32(other.addr().wrapping_add(4))),
    ));
    e.mem.set_u32(out.addr(), sx);
    e.mem.set_u32(out.addr().wrapping_add(4), sy);
    out
}

// Typed from 004dfe80
/// Assigns `texture` to smart-pointer slot `index` at `this + 0x60 + index * 4`
/// via `0066b0d0`.
pub fn splatter_set_property_texture(e: &mut Engine, this: Ptr, index: u32, texture: Ptr) {
    let slot = this
        .addr()
        .wrapping_add(index.wrapping_mul(4))
        .wrapping_add(0x60);
    typed_call!(
        FAMILY,
        0x0066_b0d0,
        super::helpers::pointer_assign(e, Ptr::new(slot), texture)
    );
}

// Typed from 004dfea0
/// Draws a uniform float in `[-1, 1)` from the global RNG (`00476c00` -> `004dfec0`).
pub fn random_signed_unit(e: &mut Engine) -> f32 {
    let rng = typed_call!(
        crate::forms::FAMILY,
        0x0047_6c00,
        crate::forms::methods::bgsdestructibleobjectform_initialize_globals(e)
    );
    typed_call!(FAMILY, 0x004d_fec0, rng_signed_unit(e, rng))
}

// Typed from 004dfec0
/// Advances RNG `this` via `00476be0`, scales by `2^-31` and subtracts `1.0` on
/// x87, returning the stored `f32`.
pub fn rng_signed_unit(e: &mut Engine, this: Ptr) -> f32 {
    let raw = typed_call!(
        crate::dispatch::FAMILY,
        0x0047_6be0,
        crate::dispatch::forward::bgsdestructibleobjectform_forward_2(e, this)
    );
    let scale: f64 = e.global(DBL_SCALE_SIGNED);
    let one: f64 = e.global(DBL_ONE);
    f32::from_bits(x87_store32(x87_sub(x87_mul(f64::from(raw), scale), one)))
}

// Typed from 004dff00
/// Tests `chance` against the global RNG's `[0, 1)` roll (`00476c00` -> `004dff20`).
pub fn random_chance(e: &mut Engine, chance: f32) -> bool {
    let rng = typed_call!(
        crate::forms::FAMILY,
        0x0047_6c00,
        crate::forms::methods::bgsdestructibleobjectform_initialize_globals(e)
    );
    typed_call!(FAMILY, 0x004d_ff20, rng_chance(e, rng, x87_quiet(chance)))
}

// Typed from 004dff20
/// Returns `true` iff `chance >= rng_unit(this)` (ordered comparison; NaN yields
/// `false`).
pub fn rng_chance(e: &mut Engine, this: Ptr, chance: f32) -> bool {
    let roll = typed_call!(FAMILY, 0x004d_ff60, rng_unit(e, this));
    x87_load32(chance.to_bits()) >= x87_load32(roll.to_bits())
}

// Typed from 004dff60
/// Advances RNG `this` via `00476be0` and scales by `2^-32` on x87, returning
/// the stored `f32`.
pub fn rng_unit(e: &mut Engine, this: Ptr) -> f32 {
    let raw = typed_call!(
        crate::dispatch::FAMILY,
        0x0047_6be0,
        crate::dispatch::forward::bgsdestructibleobjectform_forward_2(e, this)
    );
    let scale: f64 = e.global(DBL_SCALE_UNSIGNED);
    f32::from_bits(x87_store32(x87_mul(f64::from(raw), scale)))
}

// Typed from 004e0050
/// Allocates a 4-byte `BSFixedString` for `"SPD"` and stores it in `011c7830`.
pub fn spd_tag_create(e: &mut Engine) {
    let mem = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 4)
    );
    let tag = if mem.addr() == 0 {
        0
    } else {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(e, mem, SPD_TAG_LITERAL)
        )
        .addr()
    };
    e.set_global(SPD_TAG_GLOBAL, tag);
}

// Typed from 004e00d0
/// Deletes the `BSFixedString` stored at `011c7830` via `004b9900(1)` when
/// non-null, then clears `011c7830`.
pub fn spd_tag_destroy(e: &mut Engine) {
    let tag: u32 = e.global(SPD_TAG_GLOBAL);
    if tag != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x004b_9900,
            crate::forms::destroy::globalfunc_scalar_deleting_destructor(e, Ptr::new(tag), 1)
        );
    }
    e.set_global(SPD_TAG_GLOBAL, 0u32);
}

// Typed from 004e0110
/// Per-frame `ScreenSplatter` update: advances elapsed timers on each child of
/// `011c786c`, removes expired splatters and subtracts their count from
/// `011c7828`, updates fade curves and scene updates for live ones, and ramps
/// flare settings.
pub fn splatter_update_frame(e: &mut Engine) {
    if e.global::<u8>(SPLATTER_UPDATE_ENABLED) == 0 {
        return;
    }
    let owner = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, SPLATTER_NODE_OWNER)
    );
    let count = u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b480,
        crate::dispatch::scene::child_count(e, Ptr::new(owner))
    ));
    let dt_raw = typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, Ptr::new(FRAME_TIMER_GLOBAL))
    );
    let seconds = x87_store32(dt_raw);
    for idx in 0..count {
        let owner = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, SPLATTER_NODE_OWNER)
        );
        let node = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, Ptr::new(owner), idx)
        )
        .addr();
        if node != 0 {
            let key = typed_call!(FAMILY, 0x004e_0320, spd_tag_get(e));
            let extra = typed_call!(
                FAMILY,
                0x00a5_bdd0,
                super::extra::get_extra_data(e, Ptr::new(node), Ptr::new(key))
            );
            let timer = typed_call!(
                crate::animation::FAMILY,
                0x0048_d150,
                crate::animation::transform::rotate_of(e, extra)
            )
            .addr();
            let elapsed = x87_store32(x87_add(x87_load32(e.mem.u32(timer)), x87_m32(seconds)));
            e.mem.set_u32(timer, elapsed);
            let cur_elapsed = x87_load32(e.mem.u32(timer));
            let duration = x87_load32(e.mem.u32(timer.wrapping_add(4)));
            if duration <= cur_elapsed {
                let count_word = e.mem.u32(timer.wrapping_add(0xc));
                let total: u32 = e.global(SPLATTER_RUNNING_TOTAL);
                e.set_global(SPLATTER_RUNNING_TOTAL, total.wrapping_sub(count_word));
                let owner = typed_call!(
                    leaf::FAMILY,
                    0x0055_9450,
                    leaf::word_at_0(e, SPLATTER_NODE_OWNER)
                );
                e.vcall(owner, 0xf0, &args![idx]);
            } else {
                let ratio = x87_div(
                    x87_load32(e.mem.u32(timer)),
                    x87_m32(e.mem.u32(timer.wrapping_add(4))),
                );
                let threshold = x87_load32(read_setting_float_bits(e, SETTING_FADE));
                if threshold <= ratio {
                    let elapsed_arg = f32::from_bits(x87_quiet_bits(e.mem.u32(timer)));
                    let dur_arg = f32::from_bits(x87_quiet_bits(e.mem.u32(timer.wrapping_add(4))));
                    let frac = read_setting_float_bits(e, SETTING_FADE);
                    let start = x87_store32(x87_mul(
                        x87_load32(frac),
                        x87_m32(e.mem.u32(timer.wrapping_add(4))),
                    ));
                    let curve = typed_call!(
                        FAMILY,
                        0x004b_3ab0,
                        super::maths::lerp(
                            e,
                            0.0f32,
                            1.0f32,
                            f32::from_bits(x87_quiet_bits(start)),
                            dur_arg,
                            elapsed_arg
                        )
                    );
                    e.mem.set_u32(
                        timer.wrapping_add(8),
                        x87_store32(x87_sub(1.0, x87_load32(curve.to_bits()))),
                    );
                }
                let elapsed_arg = f32::from_bits(x87_quiet_bits(e.mem.u32(timer)));
                e.with_stack(0xc, |e, upd| {
                    typed_call!(
                        crate::game_update::FAMILY,
                        0x0043_d410,
                        crate::game_update::frame::update_data_new(
                            e,
                            upd.addr(),
                            elapsed_arg,
                            1,
                            0
                        )
                    );
                    typed_call!(
                        FAMILY,
                        0x00a5_9c60,
                        super::walk::update(e, Ptr::new(node), upd.addr())
                    );
                });
            }
        }
    }
    let flare_a = f32::from_bits(x87_quiet_bits(read_setting_float_bits(e, SETTING_FLARE_A)));
    typed_call!(
        crate::forms::FAMILY,
        0x004d_e8a0,
        crate::forms::fields::write_flare_offset_scale(e, flare_a)
    );
    let flare_b = f32::from_bits(x87_quiet_bits(read_setting_float_bits(e, SETTING_FLARE_B)));
    typed_call!(
        crate::forms::FAMILY,
        0x004d_e8b0,
        crate::forms::fields::write_flare_mult(e, flare_b)
    );
    let fade_in = typed_call!(
        crate::forms::FAMILY,
        0x004d_e8d0,
        crate::forms::fields::read_flare_fade_in(e)
    );
    let level = x87_store32(x87_load32(fade_in.to_bits()));
    if x87_load32(level) < e.global::<f64>(DBL_ONE) {
        let grown = x87_store32(x87_add(
            x87_div(x87_load32(seconds), e.global::<f64>(DBL_RATE_DIVISOR)),
            x87_m32(level),
        ));
        let clamped = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(e, 1.0f32, f32::from_bits(x87_quiet_bits(grown)))
        );
        let stored = x87_store32(x87_load32(clamped.to_bits()));
        typed_call!(
            crate::forms::FAMILY,
            0x004d_e8c0,
            crate::forms::fields::write_flare_fade_in(e, f32::from_bits(x87_quiet_bits(stored)))
        );
    }
}

// Typed from 004e0320
/// Returns the `BSFixedString` pointer stored at `011c7830`.
pub fn spd_tag_get(e: &mut Engine) -> u32 {
    e.global(SPD_TAG_GLOBAL)
}

// Typed from 004e0330
/// Spawns up to `request` screen splatters bounded by the remaining quota, builds
/// the splatter node and extra data, attaches and names `"ScreenSplatterRoot"`,
/// links fade state via `00b81420`, and updates the root node.
pub fn splatter_add(e: &mut Engine, request: u32, duration: u32) {
    if e.global::<u8>(SPLATTER_UPDATE_ENABLED) == 0 {
        return;
    }
    let limit_ptr = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, Ptr::new(SETTING_LIMIT))
    );
    let room = e
        .mem
        .u32(limit_ptr)
        .wrapping_sub(e.global::<u32>(SPLATTER_RUNNING_TOTAL));
    let count = typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f5a0,
        crate::extra_data::arrays::min_word(e, request, room)
    );
    if count == 0 {
        return;
    }
    let node = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004e_08a0,
        crate::forms::run_004e0540::fn_004e08a0(e, crate::word_as(count))
    );
    let total = e.global::<u32>(SPLATTER_RUNNING_TOTAL).wrapping_add(count);
    e.set_global(SPLATTER_RUNNING_TOTAL, total);
    e.with_stack(0x20, |e, frame| {
        let values = frame.addr();
        let name_local = values.wrapping_add(0x10);
        let update_local = values.wrapping_add(0x14);
        e.mem.set_u32(values.wrapping_add(8), FLOAT_ONE_BITS);
        e.mem.set_u32(values, FLOAT_ZERO_BITS);
        let zero: f64 = e.global(DBL_ZERO);
        let dur_bits = if x87_load32(duration) > zero {
            x87_quiet_bits(duration)
        } else {
            x87_quiet_bits(read_setting_float_bits(e, SETTING_DURATION))
        };
        e.mem.set_u32(values.wrapping_add(4), dur_bits);
        e.mem.set_u32(values.wrapping_add(0xc), count);

        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x1c)
        );
        let data = if block == 0 {
            0
        } else {
            typed_call!(
                FAMILY,
                0x004e_04e0,
                splatter_extra_data_construct(e, Ptr::new(block), Ptr::new(values))
            )
            .addr()
        };
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_bca0,
            crate::nimain::object_net::add_extra_data_unnamed(e, Ptr::new(node), Ptr::new(data))
        );
        let text = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                Ptr::new(name_local),
                ROOT_NAME_LITERAL
            )
        );
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_b950,
            crate::nimain::object_net::set_name(e, Ptr::new(node), text)
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, Ptr::new(name_local))
        );
        let root = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, SPLATTER_NODE_OWNER)
        );
        e.vcall(root, 0xdc, &args![node, 1u32]);
        let fade_ptr = typed_call!(
            FAMILY,
            0x007d_6bb0,
            super::frame::member_at_14(e, Ptr::new(data))
        )
        .addr();
        typed_call!(
            crate::shader::FAMILY,
            0x00b8_1420,
            crate::shader::splatter_property::set_fade(e, node, fade_ptr)
        );
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(e, update_local, 0.0f32, 0, 0)
        );
        let root = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, SPLATTER_NODE_OWNER)
        );
        typed_call!(
            FAMILY,
            0x00a5_9c60,
            super::walk::update(e, Ptr::new(root), update_local)
        );
    });
}

// Typed from 004e04e0
/// Constructs the `0x1c`-byte splatter extra-data object: initializes `NiExtraData`
/// with the SPD tag (`004e0320`), sets vtable `01022a24`, and copies four words
/// from `values` into `+0xc..+0x18`.
pub fn splatter_extra_data_construct(e: &mut Engine, this: Ptr, values: Ptr) -> Ptr {
    let tag = typed_call!(FAMILY, 0x004e_0320, spd_tag_get(e));
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b440,
        crate::nimain::extra_data::construct_with_name(e, this, Ptr::new(tag))
    );
    let base = this.addr();
    e.mem.set_u32(base, SPLATTER_DATA_VTABLE);
    copy_words(e, values.addr(), base.wrapping_add(0xc), 4);
    this
}

// Typed from 004ed8c0
/// Allocates a list node via `0049fa80`, stores `*item` at `node + 8`, and links
/// the node into `this` via `00559a70`.
pub fn list_push_item(e: &mut Engine, this: Ptr, item: Ptr) {
    let node = typed_call!(
        crate::dispatch::FAMILY,
        0x0049_fa80,
        crate::dispatch::forward::forward_to_member_allocate_node(e, this)
    );
    let word = e.mem.u32(item.addr());
    e.mem.set_u32(node.wrapping_add(8), word);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_9a70,
        crate::cell_refs::cell_queries::fn_00559a70(e, crate::word_as(this), crate::word_as(node))
    );
}

// Typed from 004ed9d0
/// Destroys a pointer map with vtable `010231f4`: clears entries via `00438af0`
/// and runs base destructor `004eda30`.
pub fn map_destruct_31f4(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0102_31f4);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    typed_call!(FAMILY, 0x004e_da30, map_base_destruct_3254(e, this));
}

// Typed from 004eda30
/// Destroys a map base with vtable `01023254`: clears entries via `00438af0` and
/// releases the bucket table at `+8` via `00aa10f0`.
pub fn map_base_destruct_3254(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0102_3254);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let table = e.mem.u32(this.addr().wrapping_add(8));
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, Ptr::new(table))
    );
}

// Typed from 004edad0
/// Destroys a pointer map with vtable `01023214`: clears entries via `00438af0`
/// and runs base destructor `004edb30`.
pub fn map_destruct_3214(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0102_3214);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    typed_call!(FAMILY, 0x004e_db30, map_base_destruct_3274(e, this));
}

// Typed from 004edb30
/// Destroys a map base with vtable `01023274`: clears entries via `00438af0` and
/// releases the bucket table at `+8` via `00aa10f0`.
pub fn map_base_destruct_3274(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0102_3274);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let table = e.mem.u32(this.addr().wrapping_add(8));
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, Ptr::new(table))
    );
}

// Typed from 004edbd0
/// Destroys `NiTPointerMap<TESObjectREFR *, WadingWaterData *>`: sets vtable
/// `01023234`, clears via `00438af0`, and runs base destructor `004edc30`.
pub fn wading_water_map_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0102_3234);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    typed_call!(FAMILY, 0x004e_dc30, wading_water_map_base_destruct(e, this));
}

// Typed from 004edc30
/// Destroys the `NiTMapBase` of the wading-water map: sets vtable `01023294`,
/// clears via `00438af0`, and releases the bucket array at `+8` via `00aa10f0`.
pub fn wading_water_map_base_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0102_3294);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let table = e.mem.u32(this.addr().wrapping_add(8));
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, Ptr::new(table))
    );
}

// Typed from 004edc60
/// Destroys `NiTArray<BSTextureManager::eTextureType>`: writes vtable `010232b4`
/// and frees the buffer at `+4` via `004ede70`.
pub fn texture_type_array_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0102_32b4);
    let data = e.mem.u32(this.addr().wrapping_add(4));
    typed_call!(
        crate::dispatch::FAMILY,
        0x004e_de70,
        crate::dispatch::forward::forward_free(e, data)
    );
}

// Typed from 004edcc0
/// Destroys `NiTArray<NiTexturingProperty::FilterMode>`: writes vtable `010232c4`
/// and frees the buffer at `+4` via `004ede70`.
pub fn filter_mode_array_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0102_32c4);
    let data = e.mem.u32(this.addr().wrapping_add(4));
    typed_call!(
        crate::dispatch::FAMILY,
        0x004e_de70,
        crate::dispatch::forward::forward_free(e, data)
    );
}

// Typed from 004f05c0
/// Walks the controller chain of `this` (`0043b230` / `004a8a90`), casting each
/// controller against RTTI `011f36bc` and `011f36e4` and running `004f0640` /
/// `004f06d0` with `value` when matched.
pub fn controllers_clear_object_links(e: &mut Engine, this: Ptr, value: u32) {
    let mut ctrl = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b230,
        crate::dispatch::scene::first_controller(e, Ptr::new(this.addr()))
    )
    .addr();
    while ctrl != 0 {
        let first = typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3270,
            crate::dispatch::scene::cast_if(e, MULTI_TARGET_TRANSFORM_RTTI, ctrl)
        );
        let second = typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3270,
            crate::dispatch::scene::cast_if(e, TREAD_TRANSFORM_RTTI, ctrl)
        );
        if first != 0 {
            typed_call!(
                FAMILY,
                0x004f_0640,
                clear_transform_target_links(e, Ptr::new(first), value)
            );
        }
        if second != 0 {
            typed_call!(
                FAMILY,
                0x004f_06d0,
                clear_tread_target_links(e, Ptr::new(second), value)
            );
        }
        ctrl = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_8a90,
            crate::dispatch::scene::next_controller(e, Ptr::new(ctrl))
        );
    }
}

// Typed from 004f0640
/// Clears the transform controller's target for this object and each descendant.
pub fn clear_transform_target_links(e: &mut Engine, this: Ptr, object: u32) {
    if object != 0 {
        let index = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_b3b0,
            crate::cell_refs::model_loader::fn_0043b3b0(
                e,
                crate::word_as(this),
                crate::word_as(object)
            )
        );
        if index != e.global::<u16>(INVALID_LINK_INDEX) {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_b320,
                crate::cell_refs::reference_lifecycle::modelloader_update_offset(
                    e,
                    this,
                    index,
                    Ptr::new(0)
                )
            );
        }
    }
    let node = e.vcall(object, 0xc, &args![]).u32();
    if node == 0 {
        return;
    }
    let mut idx = 0u32;
    while idx
        < u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b480,
            crate::dispatch::scene::child_count(e, Ptr::new(node))
        ))
    {
        let child = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, Ptr::new(node), idx)
        )
        .addr();
        typed_call!(
            FAMILY,
            0x004f_0640,
            clear_transform_target_links(e, this, child)
        );
        idx = idx.wrapping_add(1);
    }
}

// Typed from 004f06d0
/// Clears the tread controller's target for this object and each descendant.
pub fn clear_tread_target_links(e: &mut Engine, this: Ptr, object: u32) {
    if object != 0 {
        let index = typed_call!(
            crate::animation::FAMILY,
            0x00a3_5910,
            crate::animation::multi_target::find_link(e, this, Ptr::new(object))
        );
        if index != e.global::<u16>(INVALID_LINK_INDEX) {
            typed_call!(
                crate::animation::FAMILY,
                0x00a3_5fc0,
                crate::animation::multi_target::set_link_target(e, this, index, Ptr::new(0))
            );
        }
    }
    let node = e.vcall(object, 0xc, &args![]).u32();
    if node == 0 {
        return;
    }
    let mut idx = 0u32;
    while idx
        < u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b480,
            crate::dispatch::scene::child_count(e, Ptr::new(node))
        ))
    {
        let child = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, Ptr::new(node), idx)
        )
        .addr();
        typed_call!(
            FAMILY,
            0x004f_06d0,
            clear_tread_target_links(e, this, child)
        );
        idx = idx.wrapping_add(1);
    }
}

/// The native functions of this module, registered by executable address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004b_0530, vtable_destructor_4b0530(Ptr)),
        entry!(0x004b_4a10, transform_points_dispatch(u16, u32, u32, u32) -> u32),
        entry!(0x004b_4a30, report_user_computer_name(u32)),
        entry!(0x004b_4d10, copy_four_floats_quiet(Ptr, Ptr) -> Ptr),
        entry!(0x004b_4d50, store_four_floats_raw(Ptr, f32, f32, f32, f32) -> Ptr),
        entry!(0x004b_4db0, load_four_lane_floats(Ptr, Ptr) -> Ptr),
        entry!(0x004b_4e50, scale_vec3_zero_w(Ptr, Ptr) -> Ptr),
        entry!(0x004b_4ea0, motion_get_mass(Ptr) -> Ret),
        entry!(0x004b_4ec0, motion_position_from_part(Ptr) -> Ptr),
        entry!(0x004b_4ee0, member_position_at_10(Ptr) -> Ptr),
        entry!(0x004b_4f00, motion_member_at_10(Ptr) -> Ptr),
        entry!(0x004b_4f20, member_at_10(Ptr) -> Ptr),
        entry!(0x004b_4f40, construct_physics_bounds(Ptr) -> Ptr),
        entry!(0x004b_4fa0, vec4_default_construct(Ptr) -> Ptr),
        entry!(0x004b_4fc0, vec4_zero_fill(Ptr) -> Ptr),
        entry!(0x004b_4ff0, vec4_store_quiet(Ptr, f32, f32, f32, f32) -> Ptr),
        entry!(0x004b_5020, clear_first_word_after_self(Ptr) -> Ptr),
        entry!(0x004b_5510, asinf_outer(f32) -> f32),
        entry!(0x004b_5530, asinf_inner(f32) -> f32),
        entry!(0x004b_5570, atan2f_outer(f32, f32) -> f32),
        entry!(0x004b_5590, atan2f_inner(f32, f32) -> f32),
        entry!(0x004b_55c0, matrix3_element(Ptr, u32, u32) -> f32),
        entry!(0x004b_55e0, find_shader_property_forward(u32) -> u32),
        entry!(0x004b_5710, find_shader_property_backward(u32) -> u32),
        entry!(0x004b_61d0, test_point_in_frustum(u32, u32, u32, u32, f32) -> u8),
        entry!(0x004b_6220, lookup_text_key_time(u32, u32, u32) -> f64),
        entry!(0x004d_eb30, splatter_init()),
        entry!(0x004d_eed0, splatter_load_texture(Ptr, u8) -> bool),
        entry!(0x004d_ef00, splatter_set_fade_time(f32, u8) -> bool),
        entry!(0x004d_ef20, splatter_shutdown()),
        entry!(0x004d_ef90, node_clear_temp_effects(Ptr)),
        entry!(0x004d_efb0, splatter_reset()),
        entry!(0x004d_f040, splatter_build_geometry(u32, f32, f32) -> Ptr),
        entry!(0x004d_fdd0, matrix3_set_identity(Ptr)),
        entry!(0x004d_fe30, point2_add(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x004d_fe80, splatter_set_property_texture(Ptr, u32, Ptr)),
        entry!(0x004d_fea0, random_signed_unit() -> f32),
        entry!(0x004d_fec0, rng_signed_unit(Ptr) -> f32),
        entry!(0x004d_ff00, random_chance(f32) -> bool),
        entry!(0x004d_ff20, rng_chance(Ptr, f32) -> bool),
        entry!(0x004d_ff60, rng_unit(Ptr) -> f32),
        entry!(0x004e_0050, spd_tag_create()),
        entry!(0x004e_00d0, spd_tag_destroy()),
        entry!(0x004e_0110, splatter_update_frame()),
        entry!(0x004e_0320, spd_tag_get() -> u32),
        entry!(0x004e_0330, splatter_add(u32, u32)),
        entry!(0x004e_04e0, splatter_extra_data_construct(Ptr, Ptr) -> Ptr),
        entry!(0x004e_d8c0, list_push_item(Ptr, Ptr)),
        entry!(0x004e_d9d0, map_destruct_31f4(Ptr)),
        entry!(0x004e_da30, map_base_destruct_3254(Ptr)),
        entry!(0x004e_dad0, map_destruct_3214(Ptr)),
        entry!(0x004e_db30, map_base_destruct_3274(Ptr)),
        entry!(0x004e_dbd0, wading_water_map_destruct(Ptr)),
        entry!(0x004e_dc30, wading_water_map_base_destruct(Ptr)),
        entry!(0x004e_dc60, texture_type_array_destruct(Ptr)),
        entry!(0x004e_dcc0, filter_mode_array_destruct(Ptr)),
        entry!(0x004f_05c0, controllers_clear_object_links(Ptr, u32)),
        entry!(0x004f_0640, clear_transform_target_links(Ptr, u32)),
        entry!(0x004f_06d0, clear_tread_target_links(Ptr, u32)),
    ]
}
