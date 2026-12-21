//! Native rewrites of `unplaced-b-015` (23 functions: ImageSpaceEffect lifecycle/setup/update and
//! Lighting30Shader pass/stage setup helpers; the 8 large pass-initializer routines live in
//! [`super::unplaced_b_015_passes`]; overridable `00c058f0` is intentionally skipped).

use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

use super::bs_shader::pass_render_state;
pub(super) use super::bs_shader::{
    assign_pointer as assign_counted, release_held_pass as release_pass,
    stage_release as release_stage,
};
pub(super) use super::decal::hold_pass;
use super::effect_passes::{
    delete_params, manager_shader as manager_texture, new_shader_param as alloc_shader_param,
    unsigned_size,
};
use super::effects::set_at;
use super::fog_effect::set_pixel_constant;
use super::FAMILY;

const EFFECT_PARAMS: u32 = 0x18;
const EFFECT_TEXTURES: u32 = 0x28;

const DEFAULT_STAGE_TEXTURE: u32 = 0x011f_9534;
const RENDERER_GLOBAL: u32 = 0x011f_9508;

#[inline]
fn low_u8(v: u32) -> u8 {
    v.to_le_bytes()[0]
}

#[inline]
fn sign_extend_byte(word: u32) -> u32 {
    i32::from(i8::from_le_bytes([low_u8(word)])) as u32
}

fn set_effect_param(e: &mut Engine, effect: u32, index: u32, value: u32) {
    set_at(e, effect.wrapping_add(EFFECT_PARAMS), index, value);
}

fn new_shader_param(e: &mut Engine, registers: u32) -> u32 {
    let param = alloc_shader_param(e);
    typed_call!(
        FAMILY,
        0x00b8_ab10,
        super::effect_parameters::init_map(e, Ptr::new(param), 0, registers)
    );
    param
}

fn first_param(e: &Engine, effect: u32) -> u32 {
    let list = e.mem.u32(effect.wrapping_add(0x1c));
    e.mem.u32(list)
}

// ---- Shared pass-setup helpers (reused by `unplaced_b_015_passes`) ---------

pub(super) fn new_default_stage(e: &mut Engine, stage: u32, words: [u32; 4]) -> u32 {
    typed_call!(
        FAMILY,
        0x00e7_edf0,
        super::d3d_shader_declaration::create_new_stage(e, Ptr::new(stage))
    );
    let made = e.mem.u32(stage);
    typed_call!(
        FAMILY,
        0x00be_0cf0,
        super::shader_base::setup_stage(
            e,
            Ptr::new(made),
            words[0],
            words[1],
            words[2],
            words[3] != 0
        )
    );
    e.mem.u32(stage)
}

pub(super) fn stage_at(e: &mut Engine, pass: u32, stage: u32, words: [u32; 4], index: u32) {
    let made = new_default_stage(e, stage, words);
    typed_call!(
        FAMILY,
        0x00e8_02b0,
        super::d3d_pass::set_stage(e, Ptr::new(pass), index, Ptr::new(made))
    );
}

pub(super) fn stage_next(e: &mut Engine, pass: u32, stage: u32, words: [u32; 4]) {
    let made = new_default_stage(e, stage, words);
    let index = e.mem.u32(pass.wrapping_add(0x14));
    typed_call!(
        FAMILY,
        0x00e8_02b0,
        super::d3d_pass::set_stage(e, Ptr::new(pass), index, Ptr::new(made))
    );
}

pub(super) fn set_pass_render_state(e: &mut Engine, pass: u32, state: u32, value: u32, flag: u32) {
    if low_u8(flag) == 1 {
        pass_render_state(e, pass, state, value);
        return;
    }
    if e.mem.u32(pass.wrapping_add(0x30)) == 0 {
        let block = typed_call!(
            FAMILY,
            0x00e7_f5d0,
            super::d3d_render_state_group::render_state_group_get_free(e)
        );
        e.mem.set_u32(pass.wrapping_add(0x30), block);
    }
    let block = e.mem.u32(pass.wrapping_add(0x30));
    typed_call!(
        FAMILY,
        0x00e7_f430,
        super::d3d_render_state_group::render_state_group_set_state(
            e,
            Ptr::new(block),
            state,
            value,
            low_u8(flag)
        )
    );
}

pub(super) fn switch_pass(e: &mut Engine, held: u32, global: u32) -> u32 {
    if held == e.mem.u32(global) {
        return held;
    }
    release_pass(e, held);
    let next = e.mem.u32(global);
    hold_pass(e, next);
    next
}

pub(super) fn switch_pass_cell(e: &mut Engine, held: u32, global: u32, cell: u32) -> u32 {
    if held == e.mem.u32(global) {
        return held;
    }
    release_pass(e, held);
    let next = e.mem.u32(global);
    e.mem.set_u32(cell, next);
    hold_pass(e, next);
    next
}

pub(super) fn switch_pass_checked_cell(e: &mut Engine, held: u32, global: u32, cell: u32) -> u32 {
    if held == e.mem.u32(global) {
        return held;
    }
    if held != 0 {
        release_pass(e, held);
    }
    let next = e.mem.u32(global);
    e.mem.set_u32(cell, next);
    hold_pass(e, next);
    next
}

fn copy_stage(e: &mut Engine, pass: u32, stage: u32) {
    typed_call!(
        FAMILY,
        0x00e7_edf0,
        super::d3d_shader_declaration::create_new_stage(e, Ptr::new(stage))
    );
    let made = e.mem.u32(stage);
    let val = e.mem.u32(DEFAULT_STAGE_TEXTURE);
    e.mem.set_u32(made.wrapping_add(8), val);
    let made = e.mem.u32(stage);
    e.mem.set_u32(made.wrapping_add(0xc), 1);
    let made = e.mem.u32(stage);
    typed_call!(
        FAMILY,
        0x00be_0cf0,
        super::shader_base::setup_stage(e, Ptr::new(made), 3, 3, 0, true)
    );
    let made = e.mem.u32(stage);
    typed_call!(
        FAMILY,
        0x00e8_02b0,
        super::d3d_pass::set_stage(e, Ptr::new(pass), 3, Ptr::new(made))
    );
}

// ---- ImageSpaceEffect functions (12) ---------------------------------------

// Typed from 00c048b0
/// Destructor body of the motion-blur image-space effect (vtable `010bcaac`): deletes parameter 0,
/// destroys the embedded `ImageSpaceTexture` at `+0x68`, and runs `~ImageSpaceEffect`.
pub fn effect_motion_blur_destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, 0x010b_caac);
    delete_params(e, base, 1);
    typed_call!(
        crate::scene::FAMILY,
        0x00ba_3a00,
        crate::scene::frame::image_space_texture_destruct(e, Ptr::new(base.wrapping_add(0x68)))
    );
    typed_call!(
        FAMILY,
        0x00ba_3d30,
        super::effect_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00c04990
/// `IsActive` for the motion-blur effect: requires shader quality `> 4` (`011f91c0`), global flag
/// `012024a0` set, and `0.0 < [this + 0x58]` (ordered).
pub fn effect_motion_blur_is_active(e: &mut Engine, this: Ptr) -> bool {
    if e.mem.i32(0x011f_91c0) <= 4 || e.mem.u8(0x0120_24a0) == 0 {
        return false;
    }
    let val = x87_m32(e.mem.u32(this.addr().wrapping_add(0x58)));
    0.0 < val
}

// Typed from 00c04aa0
/// `Setup` for the motion-blur effect: resizes effect arrays to 1, creates a 2-register shader
/// parameter, binds inputs `(0, 1, 2, 0, 1)`, and wires texture `+0xd4`.
pub fn effect_motion_blur_setup(e: &mut Engine, this: Ptr, manager: Ptr, _unused: u32) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_3f90,
        super::effect_passes::resize(e, this, 1)
    );
    let param = new_shader_param(e, 2);
    e.mem.set_u8(param.wrapping_add(0x55), 0);
    e.mem.set_u8(param.wrapping_add(0x56), 0);
    let zero = 0.0f32.to_bits();
    let val = x87_quiet_bits(e.mem.u32(base.wrapping_add(0x58)));
    set_pixel_constant(e, param, 0, [val, zero, zero, zero]);
    set_effect_param(e, base, 0, param);
    typed_call!(
        FAMILY,
        0x00ba_3b50,
        super::effects::set_two_inputs(e, this, 0, 1, 2, 0, 1)
    );
    let tex = manager_texture(e, manager.addr(), 0xd4);
    typed_call!(
        FAMILY,
        0x00ba_3c70,
        super::effects::set_effect_words(e, this, 0, tex, param, 0)
    );
}

// Typed from 00c04b90
/// `UpdateParams` for the motion-blur effect: computes pixel constants 0 (strength, inverse width,
/// `+0x60`, `1.0`) and 1 (view-space camera velocity dot products) through x87 arithmetic.
pub fn effect_motion_blur_update_params(e: &mut Engine, this: Ptr, _unused: u32) -> bool {
    let base = this.addr();
    let enabled = e.mem.u8(0x0120_2498) != 0;
    let param = first_param(e, base);
    let use_strength = enabled || {
        let limit = x87_quiet_bits(e.mem.u32(0x011f_9418));
        0.0 < x87_m32(limit)
    };
    let a = if use_strength {
        x87_load32(e.mem.u32(base.wrapping_add(0x58)))
    } else {
        0.0
    };
    let first = x87_store32(a);
    let renderer = e.mem.u32(RENDERER_GLOBAL);
    let obj = e.vcall(renderer, 0xc8, &[]).u32();
    let num = x87_load32(e.mem.u32(base.wrapping_add(0x5c)));
    let count = e.vcall(obj, 0x90, &args![0u32]).u32();
    let denom = unsigned_size(e, count);
    let ratio = x87_store32(x87_div(num, denom));
    let one = 1.0f32.to_bits();
    let third = x87_quiet_bits(e.mem.u32(base.wrapping_add(0x60)));
    set_pixel_constant(
        e,
        param,
        0,
        [x87_quiet_bits(first), x87_quiet_bits(ratio), third, one],
    );
    let cam = e.mem.u32(0x011f_917c);
    let read = |e: &Engine, off: u32| x87_quiet_bits(e.mem.u32(cam.wrapping_add(off)));
    let row_x = read(e, 0x6c);
    let point_y = e.mem.u32(0x0120_04f4);
    let point_x = e.mem.u32(0x0120_04f0);
    let row_y = read(e, 0x78);
    let row_z = read(e, 0x84);
    let col_x = read(e, 0x70);
    let col_y = read(e, 0x7c);
    let col_z = read(e, 0x88);
    let point_z = e.mem.u32(0x0120_04f8);
    let neg = |bits: u32| x87_store32(-x87_load32(bits));
    let (neg_x, neg_y, neg_z) = (neg(row_x), neg(row_y), neg(row_z));
    let g0 = x87_load32(point_x);
    let g1 = x87_load32(point_y);
    let g2 = x87_load32(point_z);
    let y1 = x87_mul(g1, x87_m32(neg_y));
    let x1 = x87_mul(x87_m32(neg_x), g0);
    let s1 = x87_add(x1, y1);
    let z1 = x87_mul(g2, x87_m32(neg_z));
    let first_dot = x87_store32(x87_add(s1, z1));
    let y2 = x87_mul(g1, x87_m32(col_y));
    let x2 = x87_mul(g0, x87_m32(col_x));
    let s2 = x87_add(x2, y2);
    let z2 = x87_mul(g2, x87_m32(col_z));
    let second_dot = x87_store32(x87_add(z2, s2));
    let zero = 0.0f32.to_bits();
    set_pixel_constant(
        e,
        param,
        1,
        [
            x87_quiet_bits(second_dot),
            x87_quiet_bits(first_dot),
            zero,
            zero,
        ],
    );
    true
}

// Typed from 00c04da0
/// Destructor body of the cinematic image-space effect (vtable `010bcae8`): deletes parameter 0
/// and runs `~ImageSpaceEffect`.
pub fn effect_cinematic_destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, 0x010b_cae8);
    delete_params(e, base, 1);
    typed_call!(
        FAMILY,
        0x00ba_3d30,
        super::effect_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00c04f50
/// Builds the 16-float parameter block at `this + 0x88..+0xc4` for the cinematic image-space
/// effect and returns `this + 0x88`.
pub fn effect_cinematic_build_constants(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let use_override = e.mem.u8(base.wrapping_add(0x58)) != 0;
    let mut local = [0u32; 14];
    local[7] = e.mem.u32(base.wrapping_add(0x6c));
    local[6] = e.mem.u32(base.wrapping_add(0x68));
    local[9] = e.mem.u32(base.wrapping_add(0x74));
    local[8] = e.mem.u32(base.wrapping_add(0x70));
    let data = e.mem.u32(base.wrapping_add(0x60));
    let one = 1.0f32.to_bits();
    if use_override {
        let other = e.mem.u32(base.wrapping_add(0x5c));
        let first = x87_quiet_bits(e.mem.u32(other.wrapping_add(0xc)));
        let second = x87_quiet_bits(e.mem.u32(data.wrapping_add(0xc)));
        let (a, b) = (f32::from_bits(first), f32::from_bits(second));
        local[0] = if b < a { first } else { second };
        local[2] = x87_quiet_bits(e.mem.u32(other));
        local[3] = x87_quiet_bits(e.mem.u32(other.wrapping_add(4)));
        local[4] = x87_quiet_bits(e.mem.u32(other.wrapping_add(8)));
        local[5] = one;
        local[8] = one;
        local[9] = one;
    } else {
        for (slot, off) in [(0usize, 0xcu32), (2, 0x10), (3, 0x14), (4, 0x18), (5, 0x1c)] {
            local[slot] = x87_quiet_bits(e.mem.u32(data.wrapping_add(off)));
        }
    }
    for (slot, off) in [(10usize, 0x20u32), (11, 0x24), (12, 0x28), (13, 0x2c)] {
        local[slot] = x87_quiet_bits(e.mem.u32(data.wrapping_add(off)));
    }
    for (i, off) in [0u32, 4, 8].into_iter().enumerate() {
        let val = x87_quiet_bits(e.mem.u32(data.wrapping_add(off)));
        e.mem
            .set_u32(base.wrapping_add(0x88 + 4 * u32::try_from(i).unwrap()), val);
    }
    for (i, slot) in [0usize, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13]
        .into_iter()
        .enumerate()
    {
        e.mem.set_u32(
            base.wrapping_add(0x94 + 4 * u32::try_from(i).unwrap()),
            x87_quiet_bits(local[slot]),
        );
    }
    base.wrapping_add(0x88)
}

// Typed from 00c05250
/// Destructor body of the refraction image-space effect (vtable `010bcb18`): deletes parameters
/// 0..3, destroys the two `ImageSpaceTexture` elements at `+0x5c`, and runs `~ImageSpaceEffect`.
pub fn effect_refraction_destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, 0x010b_cb18);
    delete_params(e, base, 3);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            Ptr::new(base.wrapping_add(0x5c)),
            0x10,
            2,
            0x00ba_3a00
        )
    );
    typed_call!(
        FAMILY,
        0x00ba_3d30,
        super::effect_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00c053c0
/// `UpdateParams` for the refraction effect: writes pixel constant 0 from `+0x58` (or default
/// globals `011ae6c8`/`011ae6cc`), copies `0101e570` to `012003c4`, and returns true.
pub fn effect_refraction_update_params(e: &mut Engine, this: Ptr, _unused: u32) -> bool {
    let base = this.addr();
    let param = first_param(e, base);
    let zero = 0.0f32.to_bits();
    let (y, z) = if e.mem.u32(base.wrapping_add(0x58)) != 0 {
        let obj = e.mem.u32(base.wrapping_add(0x58));
        let z = x87_quiet_bits(e.mem.u32(obj.wrapping_add(8)));
        (x87_quiet_bits(e.mem.u32(obj.wrapping_add(4))), z)
    } else {
        let z = x87_quiet_bits(e.mem.u32(0x011a_e6cc));
        (x87_quiet_bits(e.mem.u32(0x011a_e6c8)), z)
    };
    set_pixel_constant(e, param, 0, [zero, y, z, zero]);
    let val = x87_quiet_bits(e.mem.u32(0x0101_e570));
    e.mem.set_u32(0x0120_03c4, val);
    true
}

// Typed from 00c054c0
/// `Setup` for the refraction effect: configures 3 sub-passes, 4 textures, and shader parameters
/// 0 and 2 (parameter 1 null).
pub fn effect_refraction_setup(e: &mut Engine, this: Ptr, manager: Ptr, _unused: u32) {
    let base = this.addr();
    let mgr = manager.addr();
    typed_call!(
        FAMILY,
        0x00ba_3f90,
        super::effect_passes::resize(e, this, 3)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(
            e,
            Ptr::new(base.wrapping_add(EFFECT_TEXTURES)),
            4
        )
    );
    let first = new_shader_param(e, 1);
    let zero = 0.0f32.to_bits();
    let high = x87_quiet_bits(e.mem.u32(0x011a_e6cc));
    let low = x87_quiet_bits(e.mem.u32(0x011a_e6c8));
    set_pixel_constant(e, first, 0, [zero, low, high, zero]);
    set_effect_param(e, base, 0, first);
    typed_call!(
        FAMILY,
        0x00ba_3b10,
        super::effects::set_one_input(e, this, 0, 1, 1)
    );
    let tex = manager_texture(e, mgr, 0xb4);
    typed_call!(
        FAMILY,
        0x00ba_3c70,
        super::effects::set_effect_words(e, this, 0, tex, first, 2)
    );
    set_effect_param(e, base, 1, 0);
    typed_call!(
        FAMILY,
        0x00ba_3b50,
        super::effects::set_two_inputs(e, this, 1, 2, 3, 0, 0)
    );
    let tex = manager_texture(e, mgr, 0x4c);
    typed_call!(
        FAMILY,
        0x00ba_3c70,
        super::effects::set_effect_words(e, this, 1, tex, 0, 2)
    );
    let second = new_shader_param(e, 1);
    e.mem.set_u8(second.wrapping_add(0x56), 0);
    let one = 1.0f32.to_bits();
    set_pixel_constant(e, second, 0, [one; 4]);
    set_effect_param(e, base, 2, second);
    typed_call!(
        FAMILY,
        0x00ba_3b50,
        super::effects::set_two_inputs(e, this, 2, 2, 1, 1, 0)
    );
    let tex = manager_texture(e, mgr, 0xb8);
    typed_call!(
        FAMILY,
        0x00ba_3c70,
        super::effects::set_effect_words(e, this, 2, tex, second, 0)
    );
}

// Typed from 00c056a0
/// Destructor body of the volumetric-fog image-space effect (vtable `010bcb3c`): deletes
/// parameter 0 and runs `~ImageSpaceEffect`.
pub fn effect_volumetric_fog_destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, 0x010b_cb3c);
    delete_params(e, base, 1);
    typed_call!(
        FAMILY,
        0x00ba_3d30,
        super::effect_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00c05730
/// `UpdateParams` for the volumetric-fog effect: uploads `(+0x58, +0x5c, +0x60, 1.0)` as pixel
/// constant 0 and returns false.
pub fn effect_volumetric_fog_update_params(e: &mut Engine, this: Ptr, _unused: u32) -> bool {
    let base = this.addr();
    let list = e.mem.u32(base.wrapping_add(0x1c));
    let z = x87_quiet_bits(e.mem.u32(base.wrapping_add(0x60)));
    let y = x87_quiet_bits(e.mem.u32(base.wrapping_add(0x5c)));
    let x = x87_quiet_bits(e.mem.u32(base.wrapping_add(0x58)));
    let param = e.mem.u32(list);
    set_pixel_constant(e, param, 0, [x, y, z, 1.0f32.to_bits()]);
    false
}

// Typed from 00c05780
/// `Setup` for the volumetric-fog effect: configures 1 sub-pass, 2 textures, a 1-register
/// parameter initialized to `(1, 1, 1, 1)`, and texture `+0xa8`.
pub fn effect_volumetric_fog_setup(e: &mut Engine, this: Ptr, manager: Ptr, _unused: u32) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_3f90,
        super::effect_passes::resize(e, this, 1)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(
            e,
            Ptr::new(base.wrapping_add(EFFECT_TEXTURES)),
            2
        )
    );
    let param = new_shader_param(e, 1);
    set_pixel_constant(e, param, 0, [1.0f32.to_bits(); 4]);
    set_effect_param(e, base, 0, param);
    typed_call!(
        FAMILY,
        0x00ba_3b50,
        super::effects::set_two_inputs(e, this, 0, 1, u32::MAX, 1, 0)
    );
    let tex = manager_texture(e, manager.addr(), 0xa8);
    typed_call!(
        FAMILY,
        0x00ba_3c70,
        super::effects::set_effect_words(e, this, 0, tex, param, 0)
    );
}

// ---- Lighting30Shader helpers, picker & setup (11) -------------------------

// Typed from 00c06dc0
/// Packs eight signed-byte arguments into a bitmask (`w8` highest, `w1` bit 0) by repeated
/// doubling and bitwise OR.
#[allow(clippy::too_many_arguments)]
pub fn pack_stage_mask(
    _e: &mut Engine,
    w1: u32,
    w2: u32,
    w3: u32,
    w4: u32,
    w5: u32,
    w6: u32,
    w7: u32,
    w8: u32,
) -> u32 {
    let mut mask = sign_extend_byte(w8);
    for w in [w7, w6, w5, w4, w3, w2, w1] {
        mask = mask.wrapping_add(mask) | sign_extend_byte(w);
    }
    mask
}

// Typed from 00c06e10
/// Ensures `pass` has 7 default texture stages with stage `+0x64` flags set from the sign-extended
/// `mask` bits, stores the low byte of `mask` at `pass + 0x4c`, and releases the local stage.
pub fn lighting30_setup_pass_stages(e: &mut Engine, pass: Ptr, mask: u32) {
    let pass = pass.addr();
    e.with_stack(4, |e, stage| {
        let stage = stage.addr();
        if e.mem.u32(pass.wrapping_add(0x18)) < 7 {
            let bits = sign_extend_byte(mask);
            let mut bit = 1u32;
            for idx in 0..7u32 {
                let made = new_default_stage(e, stage, [idx, 1, 2, 1]);
                let slot = e.mem.u32(pass.wrapping_add(0x14));
                typed_call!(
                    FAMILY,
                    0x00e8_02b0,
                    super::d3d_pass::set_stage(e, Ptr::new(pass), slot, Ptr::new(made))
                );
                let made = e.mem.u32(stage);
                e.mem
                    .set_u8(made.wrapping_add(0x64), u8::from(bit & bits != 0));
                bit = bit.rotate_left(1);
            }
        }
        e.mem.set_u8(pass.wrapping_add(0x4c), low_u8(mask));
        let made = e.mem.u32(stage);
        release_stage(e, made);
    });
}

fn add_shader_constant(e: &mut Engine, program: u32, constant: u32) {
    let slot = if e.mem.u32(constant.wrapping_add(0x14)) & 0xf000_0000 == 0x2000_0000 {
        0x84
    } else {
        0x80
    };
    e.vcall(program, slot, &args![constant]);
}

// Typed from 00c06f80
/// Builds vertex and pixel constant maps for the `0x70` Lighting30 passes at `01200ec0` (skipping
/// `0x66` and `0x67`), then assigns shared vertex/pixel maps (`+0x70`, `+0x6c`) to passes
/// `01201058` and `0120105c`.
pub fn lighting30_build_constant_maps(e: &mut Engine, this: Ptr) {
    const PASSES: u32 = 0x0120_0ec0;
    let base = this.addr();
    let mut held = 0u32;
    for idx in 0..0x70u32 {
        let pass = e.mem.u32(PASSES.wrapping_add(idx * 4));
        if held != pass {
            if held != 0 {
                release_pass(e, held);
            }
            held = e.mem.u32(PASSES.wrapping_add(idx * 4));
            hold_pass(e, held);
        }
        if idx == 0x66 || idx == 0x67 {
            continue;
        }
        let mut progs = [0u32; 2];
        for (slot, kind) in progs.iter_mut().zip([0u32, 2]) {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0x44)
            );
            *slot = if block != 0 {
                let renderer = e.mem.u32(base.wrapping_add(0x18));
                typed_call!(
                    FAMILY,
                    0x00b7_e330,
                    super::d3d_fragment_shader::constant_map_construct(
                        e,
                        Ptr::new(block),
                        Ptr::new(renderer),
                        kind
                    )
                )
                .addr()
            } else {
                0
            };
        }
        for (prog, (masks, first, last)) in progs.iter().zip([
            (0x0120_0a28u32, 0x0120_1080u32, 0x0120_10c4u32),
            (0x0120_0868, 0x0120_10c4, 0x0120_10ec),
        ]) {
            let mut bit = 1u32;
            let mut at = first;
            while at < last {
                bit = bit.rotate_left(1);
                let mask = e.mem.u32(masks.wrapping_add(idx * 4));
                if mask & bit != 0 {
                    let constant = e.mem.u32(at);
                    if constant != 0 {
                        add_shader_constant(e, *prog, constant);
                    }
                }
                at += 4;
            }
        }
        assign_counted(e, held.wrapping_add(0x48), progs[0]);
        assign_counted(e, held.wrapping_add(0x34), progs[1]);
    }
    for global in [0x0120_1058u32, 0x0120_105c] {
        let vertex = e.mem.u32(base.wrapping_add(0x70));
        let pass = e.mem.u32(global);
        assign_counted(e, pass.wrapping_add(0x48), vertex);
        let pixel = e.mem.u32(base.wrapping_add(0x6c));
        let pass = e.mem.u32(global);
        assign_counted(e, pass.wrapping_add(0x34), pixel);
    }
    if held != 0 {
        release_pass(e, held);
    }
}

fn owner_stage(e: &Engine, owner: u32, idx: u32) -> u32 {
    let stages = e.mem.u32(owner.wrapping_add(0x24));
    e.mem.u32(stages.wrapping_add(4 * idx))
}

fn geometry_first(e: &Engine, geometry: u32, off: u32) -> u32 {
    e.mem.u32(e.mem.u32(geometry.wrapping_add(off)))
}

fn geometry_second(e: &Engine, geometry: u32, off: u32) -> u32 {
    e.mem
        .u32(e.mem.u32(geometry.wrapping_add(off)).wrapping_add(4))
}

fn set_owner_stage(e: &mut Engine, owner: u32, idx: u32, val: u32) {
    let stage = owner_stage(e, owner, idx);
    e.mem.set_u32(stage.wrapping_add(8), val);
}

// Typed from 00c0bc00
/// Selects the stage-1 texture for a Lighting30 shadow pass (from `geometry` vtable `+0xf4(4, 0)`,
/// `011f9544`, or fallback `011f95d4`), stores it at stage 1 `+8`, and returns the stored word.
pub fn lighting30_setup_shadow_stage(
    e: &mut Engine,
    _this: Ptr,
    owner: u32,
    geometry: u32,
    pass: u32,
) -> u32 {
    let acc = typed_call!(
        crate::render::FAMILY,
        0x00b4_f5c0,
        crate::render::passes::shader_accumulator(e)
    );
    let _held = e.mem.u32(acc.wrapping_add(0x194));
    let mut tex = e.vcall(geometry, 0xf4, &args![4u32, 0u32]).u32();
    if tex == 0 {
        let fallback = e.mem.u32(0x011f_95d4);
        let listed = pass == 0x1be || pass == 0x1c0;
        tex = if !listed && e.mem.u32(geometry.wrapping_add(0x20)) & 0x0002_0000 != 0 {
            let val = e.mem.u32(0x011f_9544);
            if val != 0 {
                val
            } else {
                fallback
            }
        } else {
            if !listed && e.mem.u8(0x011f_9427) != 0 {
                typed_call!(
                    crate::render::FAMILY,
                    0x004a_2020,
                    crate::render::passes::has_flag(e, geometry, 0x15)
                );
            }
            fallback
        };
    }
    let stage = owner_stage(e, owner, 1);
    e.mem.set_u32(stage.wrapping_add(8), tex);
    tex
}

#[derive(Clone, Copy)]
enum PickCase {
    Plain,
    LightStages,
    LightStagesShared,
    Stage4,
    Floats4,
    SharedStage4,
    SharedFloats4,
    Pair,
    PairCall,
    SharedPair,
    SharedPairCall,
    Stage6,
    Stage6Shared,
    Shared,
    Shadow,
    ShadowOffset,
    FirstFromAc,
    FirstFromB0,
    Flagged,
    Unflagged,
    UnflaggedFinish,
    UnflaggedLight(bool),
    GeometryBindDiffuse,
}

fn pick_case(pass: u32) -> Option<(u32, PickCase)> {
    use PickCase::*;
    match pass {
        0x17f => Some((0x0120_0edc, Plain)),
        0x180 => Some((0x0120_0ee0, Plain)),
        0x181 => Some((0x0120_0ee4, LightStages)),
        0x182 => Some((0x0120_0ee8, Stage4)),
        0x183 => Some((0x0120_0eec, Floats4)),
        0x184 => Some((0x0120_0ef0, Pair)),
        0x185 => Some((0x0120_0ef4, PairCall)),
        0x186 => Some((0x0120_0ef8, Stage6)),
        0x187 => Some((0x0120_0efc, Stage6)),
        0x188 => Some((0x0120_0f00, Plain)),
        0x189 => Some((0x0120_0f04, Plain)),
        0x18a => Some((0x0120_0f08, Stage4)),
        0x18b => Some((0x0120_0f0c, Floats4)),
        0x18c => Some((0x0120_0f10, Stage6)),
        0x18d => Some((0x0120_0f14, Stage6)),
        0x18e => Some((0x0120_0f18, Plain)),
        0x18f => Some((0x0120_0f1c, Plain)),
        0x190 => Some((0x0120_0f20, LightStages)),
        0x191 => Some((0x0120_0f24, Stage4)),
        0x192 => Some((0x0120_0f28, Floats4)),
        0x193 => Some((0x0120_0f2c, Pair)),
        0x194 => Some((0x0120_0f30, PairCall)),
        0x195 => Some((0x0120_0f34, Stage6)),
        0x196 => Some((0x0120_0f38, Stage6)),
        0x197 => Some((0x0120_0f3c, Plain)),
        0x198 => Some((0x0120_0f40, Plain)),
        0x199 => Some((0x0120_0f44, Stage4)),
        0x19a => Some((0x0120_0f48, Floats4)),
        0x19b => Some((0x0120_0f4c, Stage6)),
        0x19c => Some((0x0120_0f14, Stage6)),
        0x19d => Some((0x0120_0f54, Shared)),
        0x19e => Some((0x0120_0f58, Shared)),
        0x19f => Some((0x0120_0f5c, LightStagesShared)),
        0x1a0 => Some((0x0120_0f60, SharedStage4)),
        0x1a1 => Some((0x0120_0f64, SharedFloats4)),
        0x1a2 => Some((0x0120_0f68, SharedPair)),
        0x1a3 => Some((0x0120_0f6c, SharedPairCall)),
        0x1a4 => Some((0x0120_0f70, Stage6Shared)),
        0x1a5 => Some((0x0120_0f74, Stage6Shared)),
        0x1a6 => Some((0x0120_0f78, Shared)),
        0x1a7 => Some((0x0120_0f7c, Shared)),
        0x1a8 => Some((0x0120_0f80, SharedStage4)),
        0x1a9 => Some((0x0120_0f84, SharedFloats4)),
        0x1aa => Some((0x0120_0f88, Stage6Shared)),
        0x1ab => Some((0x0120_0f8c, Stage6Shared)),
        0x1ac => Some((0x0120_0f90, Shared)),
        0x1ad => Some((0x0120_0f94, Shared)),
        0x1ae => Some((0x0120_0f98, LightStagesShared)),
        0x1af => Some((0x0120_0f9c, SharedStage4)),
        0x1b0 => Some((0x0120_0fa0, SharedFloats4)),
        0x1b1 => Some((0x0120_0fa4, SharedPair)),
        0x1b2 => Some((0x0120_0fa8, SharedPairCall)),
        0x1b3 => Some((0x0120_0fac, Stage6Shared)),
        0x1b4 => Some((0x0120_0fb0, Stage6Shared)),
        0x1b5 => Some((0x0120_0fb4, Shared)),
        0x1b6 => Some((0x0120_0fb8, Shared)),
        0x1b7 => Some((0x0120_0fbc, SharedStage4)),
        0x1b8 => Some((0x0120_0fc0, SharedFloats4)),
        0x1b9 => Some((0x0120_0fc4, Stage6Shared)),
        0x1ba => Some((0x0120_0fc8, Stage6Shared)),
        0x1bb => Some((0x0120_0fcc, Flagged)),
        0x1bc => Some((0x0120_0fd0, Flagged)),
        0x1bd => Some((0x0120_0fd4, Shadow)),
        0x1be => Some((0x0120_0fd8, Shadow)),
        0x1bf => Some((0x0120_0fdc, Shadow)),
        0x1c0 => Some((0x0120_0fe0, Shadow)),
        0x1c1 => Some((0x0120_0fe4, Shadow)),
        0x1c2 => Some((0x0120_0fe8, Shadow)),
        0x1c3 => Some((0x0120_0fec, ShadowOffset)),
        0x1c4 => Some((0x0120_0ff0, Plain)),
        0x1c5 => Some((0x0120_0ff4, Plain)),
        0x1c6 => Some((0x0120_0ff8, Plain)),
        0x1c7 => Some((0x0120_0ffc, Plain)),
        0x1c8 => Some((0x0120_1000, FirstFromAc)),
        0x1ca => Some((0x0120_1008, FirstFromAc)),
        0x1cc => Some((0x0120_1010, FirstFromB0)),
        0x1ce => Some((0x0120_1014, FirstFromB0)),
        0x1d0 => Some((0x0120_1018, FirstFromB0)),
        0x1d1 => Some((0x0120_101c, Unflagged)),
        0x1d2 => Some((0x0120_1020, Unflagged)),
        0x1d3 => Some((0x0120_1024, Plain)),
        0x1d4 => Some((0x0120_1028, Plain)),
        0x1d5 => Some((0x0120_102c, Plain)),
        0x1d6 => Some((0x0120_1030, Plain)),
        0x1d7 => Some((0x0120_1034, Unflagged)),
        0x1d8 => Some((0x0120_1038, Unflagged)),
        0x1d9 => Some((0x0120_103c, UnflaggedFinish)),
        0x1da => Some((0x0120_1040, UnflaggedFinish)),
        0x1db => Some((0x0120_1044, UnflaggedLight(true))),
        0x1dc => Some((0x0120_1048, UnflaggedLight(false))),
        0x1dd => Some((0x0120_104c, Unflagged)),
        0x1de => Some((0x0120_1050, Unflagged)),
        0x1df => Some((0x0120_1054, Unflagged)),
        0x1e0 => Some((0x0120_1058, GeometryBindDiffuse)),
        0x1e1 => Some((0x0120_105c, GeometryBindDiffuse)),
        0x2da => Some((0x0120_1060, Plain)),
        0x2db => Some((0x0120_1064, Plain)),
        0x2e0 => Some((0x0120_1068, Plain)),
        0x2e1 => Some((0x0120_106c, Plain)),
        0x2e6 => Some((0x0120_1070, Plain)),
        0x2e7 => Some((0x0120_1074, Plain)),
        0x2ec => Some((0x0120_1078, Plain)),
        0x2ed => Some((0x0120_107c, Plain)),
        _ => None,
    }
}

// Typed from 00c0bd40
/// Resolves the `NiD3DPass` global for Lighting30 `pass`, binds the pass-specific stages and
/// shader constants from `geometry`, and returns the pass pointer (or 0 for unknown pass IDs).
pub fn lighting30_pick_pass(e: &mut Engine, this: Ptr, pass: u32, geometry: u32) -> u32 {
    match pass {
        10 => return e.mem.u32(0x0120_0ec4),
        11 => return e.mem.u32(0x0120_0ec8),
        12 => return e.mem.u32(0x0120_0ecc),
        13 => return e.mem.u32(0x0120_0ed0),
        14 | 15 => {
            let owner = e
                .mem
                .u32(if pass == 14 { 0x0120_0ed4 } else { 0x0120_0ed8 });
            typed_call!(
                FAMILY,
                0x00bb_dda0,
                super::lighting_programs::bind_normal(e, this, Ptr::new(geometry), Ptr::new(owner))
            );
            return owner;
        }
        0x178 => return e.mem.u32(0x0120_0ec0),
        _ => {}
    }
    let Some((global, case)) = pick_case(pass) else {
        return 0;
    };
    let owner = e.mem.u32(global);
    let stage4 = |e: &mut Engine| {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00c0_bae0,
            crate::dispatch::runtime_objects::update_stage_setup(e, this, owner, geometry, 4)
        );
    };
    let shared = |e: &mut Engine| {
        typed_call!(
            crate::draw::FAMILY,
            0x00c0_bbd0,
            crate::draw::lighting30::pair_stages(e, this, owner)
        );
    };
    let floats = |e: &mut Engine| {
        let first = x87_quiet_bits(e.mem.u32(geometry.wrapping_add(0xe8)));
        e.mem.set_u32(0x0120_1b90, first);
        let second = x87_quiet_bits(e.mem.u32(geometry.wrapping_add(0xec)));
        e.mem.set_u32(0x0120_1b94, second);
    };
    let light_stages = |e: &mut Engine| {
        for word in 0..4u32 {
            let val = e.mem.u32(geometry.wrapping_add(0x84 + 4 * word));
            e.mem.set_u32(0x0120_1b50 + 4 * word, val);
        }
        let val = e.mem.u32(0x011f_9530);
        set_owner_stage(e, owner, 4, val);
        let val = geometry_first(e, geometry, 0xb4);
        set_owner_stage(e, owner, 5, val);
    };
    let pair = |e: &mut Engine| {
        let val = geometry_second(e, geometry, 0xac);
        set_owner_stage(e, owner, 4, val);
        let val = geometry_second(e, geometry, 0xb0);
        set_owner_stage(e, owner, 5, val);
    };
    let pair_call = |e: &mut Engine| {
        pair(e);
        let stage = owner_stage(e, owner, 6);
        let val = e.vcall(geometry, 0xf4, &args![2u32, 0u32]).u32();
        e.mem.set_u32(stage.wrapping_add(8), val);
    };
    let stage6 = |e: &mut Engine| {
        let val = geometry_first(e, geometry, 0xb4);
        set_owner_stage(e, owner, 6, val);
    };
    let shadow = |e: &mut Engine| {
        typed_call!(
            FAMILY,
            0x00c0_bc00,
            lighting30_setup_shadow_stage(e, this, owner, geometry, pass)
        );
        typed_call!(
            crate::draw::FAMILY,
            0x00c0_bc90,
            crate::draw::lighting30::emittance_stage(e, this, owner, geometry)
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x00c0_bcf0,
            crate::dispatch::runtime_objects::update_stage_setup_2(e, this, owner, geometry, 0)
        );
    };
    let flag = |e: &mut Engine, val: u32| {
        typed_call!(
            FAMILY,
            0x00bb_c610,
            super::lighting_programs::clear_textures(e, this, Ptr::new(owner), val)
        );
    };
    match case {
        PickCase::Plain => {}
        PickCase::LightStages => light_stages(e),
        PickCase::LightStagesShared => {
            light_stages(e);
            shared(e);
        }
        PickCase::Stage4 => stage4(e),
        PickCase::Floats4 => {
            floats(e);
            stage4(e);
        }
        PickCase::SharedStage4 => {
            shared(e);
            stage4(e);
        }
        PickCase::SharedFloats4 => {
            floats(e);
            shared(e);
            stage4(e);
        }
        PickCase::Pair => pair(e),
        PickCase::PairCall => pair_call(e),
        PickCase::SharedPair => {
            shared(e);
            pair(e);
        }
        PickCase::SharedPairCall => {
            shared(e);
            pair_call(e);
        }
        PickCase::Stage6 => stage6(e),
        PickCase::Stage6Shared => {
            stage6(e);
            shared(e);
        }
        PickCase::Shared => shared(e),
        PickCase::Shadow => shadow(e),
        PickCase::ShadowOffset => {
            shadow(e);
            let holder = e.mem.u32(e.mem.u32(0x011f_91e0));
            let mut pos = e.mem.u32(holder.wrapping_add(0x20));
            if pos == 0 {
                pos = 0x011f_4288;
            }
            for word in 0..3u32 {
                let diff = x87_sub(
                    x87_load32(e.mem.u32(pos.wrapping_add(4 * word))),
                    x87_m32(e.mem.u32(0x011f_474c + 4 * word)),
                );
                let out = x87_quiet_bits(x87_store32(diff));
                e.mem.set_u32(0x0120_1360 + 4 * word, out);
            }
        }
        PickCase::FirstFromAc => {
            let val = geometry_first(e, geometry, 0xac);
            set_owner_stage(e, owner, 0, val);
            flag(e, 1);
        }
        PickCase::FirstFromB0 => {
            let mut val = geometry_first(e, geometry, 0xb0);
            if val == 0 {
                val = e.mem.u32(0x011f_9510);
            }
            set_owner_stage(e, owner, 0, val);
            flag(e, 1);
        }
        PickCase::Flagged => flag(e, 1),
        PickCase::Unflagged => flag(e, 0),
        PickCase::UnflaggedFinish => {
            flag(e, 0);
            typed_call!(FAMILY, 0x00b7_8a70, super::shadow_programs::reset(e));
        }
        PickCase::UnflaggedLight(finish) => {
            flag(e, 0);
            let light = |e: &Engine| {
                let holder = e.mem.u32(0x011f_91ac);
                e.mem
                    .u32(e.mem.u32(holder.wrapping_add(8)).wrapping_add(0x30))
            };
            let obj = light(e);
            let val = typed_call!(
                FAMILY,
                0x00c0_2d40,
                super::post_process::inverse_size(e, Ptr::new(obj))
            );
            e.mem.set_u32(0x0120_1384, x87_store32(f64::from(val)));
            let obj = light(e);
            let val = x87_quiet_bits(e.mem.u32(obj.wrapping_add(0x58)));
            e.mem.set_u32(0x0120_1388, val);
            e.mem.set_u32(0x0120_138c, 0.0f32.to_bits());
            if finish {
                typed_call!(FAMILY, 0x00b7_8a70, super::shadow_programs::reset(e));
            }
        }
        PickCase::GeometryBindDiffuse => {
            typed_call!(
                FAMILY,
                0x00bb_dcd0,
                super::lighting_programs::bind_diffuse(
                    e,
                    this,
                    Ptr::new(geometry),
                    Ptr::new(owner)
                )
            );
        }
    }
    owner
}

// Typed from 00c0d170
/// Allocates `0x21` shader passes at `01202230..` via `new_pass`, calls virtual slot `+0x158`,
/// and returns true.
pub fn shader_init_passes_21(e: &mut Engine, this: Ptr) -> bool {
    for idx in 0..0x21u32 {
        typed_call!(
            FAMILY,
            0x00e8_04d0,
            super::decal_passes::new_pass(e, Ptr::new(0x0120_2230 + 4 * idx))
        );
    }
    e.vcall(this.addr(), 0x158, &args![]);
    true
}

// Typed from 00c0d1b0
/// Invokes virtual pass-initialization slots `+0x15c` through `+0x16c` and tail-calls `+0x170`.
pub fn shader_run_init_slots(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    for slot in [0x15cu32, 0x160, 0x164, 0x168, 0x16c] {
        e.vcall(base, slot, &args![]);
    }
    e.vcall(base, 0x170, &args![]).u32()
}

// Typed from 00c113b0
/// Configures passes `01202294` and `01202298` with four texture stages (3 default + copy stage),
/// counted shader programs (`+0xbc`/`+0x130` and `+0xc0`/`+0x134`), blend states `(2, 2)`, and
/// constant masks.
pub fn lighting30_setup_copy_passes(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(4, |e, stage| {
        let stage = stage.addr();
        let mut held = e.mem.u32(0x0120_2294);
        hold_pass(e, held);
        if e.mem.u32(held.wrapping_add(0x18)) < 4 {
            for idx in 0..3u32 {
                stage_at(e, held, stage, [idx, 1, 2, 1], idx);
            }
            copy_stage(e, held, stage);
        }
        let vs = e.mem.u32(base.wrapping_add(0xbc));
        assign_counted(e, held.wrapping_add(0x5c), vs);
        let ps = e.mem.u32(base.wrapping_add(0x130));
        assign_counted(e, held.wrapping_add(0x44), ps);
        set_pass_render_state(e, held, 0x13, 2, 1);
        set_pass_render_state(e, held, 0x14, 2, 1);
        e.mem.set_u32(0x011f_d150, 0x480);
        e.mem.set_u32(0x011f_c570, 8);
        held = switch_pass(e, held, 0x0120_2298);
        if e.mem.u32(held.wrapping_add(0x18)) < 4 {
            for idx in 0..3u32 {
                stage_at(e, held, stage, [idx, 1, 2, 1], idx);
            }
            copy_stage(e, held, stage);
        }
        let vs = e.mem.u32(base.wrapping_add(0xc0));
        assign_counted(e, held.wrapping_add(0x5c), vs);
        let ps = e.mem.u32(base.wrapping_add(0x134));
        assign_counted(e, held.wrapping_add(0x44), ps);
        set_pass_render_state(e, held, 0x13, 2, 1);
        set_pass_render_state(e, held, 0x14, 2, 1);
        e.mem.set_u32(0x011f_d180, 0x480);
        e.mem.set_u32(0x011f_c5a0, 8);
        let made = e.mem.u32(stage);
        release_stage(e, made);
        release_pass(e, held);
    });
}

// Typed from 00c11790
/// Configures pass `0120229c` with three default texture stages, counted shader programs
/// (`+0xc4`/`+0x138`), blend states `(9, 1)`, and constant masks (`0x400`, `0x20`).
pub fn lighting30_setup_three_stage_pass(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(4, |e, stage| {
        let stage = stage.addr();
        let held = e.mem.u32(0x0120_229c);
        hold_pass(e, held);
        if e.mem.u32(held.wrapping_add(0x18)) < 3 {
            for idx in 0..3u32 {
                stage_next(e, held, stage, [idx, 1, 2, 1]);
            }
        }
        let vs = e.mem.u32(base.wrapping_add(0xc4));
        assign_counted(e, held.wrapping_add(0x5c), vs);
        let ps = e.mem.u32(base.wrapping_add(0x138));
        assign_counted(e, held.wrapping_add(0x44), ps);
        set_pass_render_state(e, held, 0x13, 9, 1);
        set_pass_render_state(e, held, 0x14, 1, 1);
        e.mem.set_u32(0x011f_d1cc, 0x400);
        e.mem.set_u32(0x011f_c5ec, 0x20);
        let made = e.mem.u32(stage);
        release_stage(e, made);
        release_pass(e, held);
    });
}

// Typed from 00c163a0
/// Returns the shader pointer at `011fda48 + index * 4` for `index <= 0xcf`, else 0.
pub fn shader_table_at(e: &mut Engine, index: u32) -> u32 {
    if index <= 0xcf {
        e.mem.u32(0x011f_da48u32.wrapping_add(index * 4))
    } else {
        0
    }
}

// Typed from 00c1a3b0
/// Stores center `(x, y, z)` and quieted `radius` at `+0xc8..+0xd4`, lazily allocates the 16-byte
/// world bound (`+0x20`) via slot `+0x78` when null, and updates the world bound.
pub fn set_world_bound_sphere(e: &mut Engine, this: Ptr, x: u32, y: u32, z: u32, radius: f32) {
    let base = this.addr();
    let rad = x87_quiet_bits(radius.to_bits());
    e.mem.set_u32(base.wrapping_add(0xd4), rad);
    e.mem.set_u32(base.wrapping_add(0xc8), x);
    e.mem.set_u32(base.wrapping_add(0xcc), y);
    e.mem.set_u32(base.wrapping_add(0xd0), z);
    if e.mem.u32(base.wrapping_add(0x20)) == 0 {
        let block = super::manager::allocate(e, 0x10);
        e.vcall(base, 0x78, &args![block]);
        let origin_x = e.mem.u32(0x011f_426c);
        let bound = e.mem.u32(base.wrapping_add(0x20));
        e.mem.set_u32(bound, origin_x);
        let origin_y = e.mem.u32(0x011f_4270);
        e.mem.set_u32(bound.wrapping_add(4), origin_y);
        let origin_z = e.mem.u32(0x011f_4274);
        e.mem.set_u32(bound.wrapping_add(0xc), 0.0f32.to_bits());
        e.mem.set_u32(bound.wrapping_add(8), origin_z);
    }
    let bound = e.mem.u32(base.wrapping_add(0x20));
    e.mem.set_u32(bound, x);
    e.mem.set_u32(bound.wrapping_add(4), y);
    e.mem.set_u32(bound.wrapping_add(0xc), rad);
    e.mem.set_u32(bound.wrapping_add(8), z);
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c0_48b0, effect_motion_blur_destroy(Ptr)),
        entry!(0x00c0_4990, effect_motion_blur_is_active(Ptr) -> bool),
        entry!(0x00c0_4aa0, effect_motion_blur_setup(Ptr, Ptr, u32)),
        entry!(0x00c0_4b90, effect_motion_blur_update_params(Ptr, u32) -> bool),
        entry!(0x00c0_4da0, effect_cinematic_destroy(Ptr)),
        entry!(0x00c0_4f50, effect_cinematic_build_constants(Ptr) -> u32),
        entry!(0x00c0_5250, effect_refraction_destroy(Ptr)),
        entry!(0x00c0_53c0, effect_refraction_update_params(Ptr, u32) -> bool),
        entry!(0x00c0_54c0, effect_refraction_setup(Ptr, Ptr, u32)),
        entry!(0x00c0_56a0, effect_volumetric_fog_destroy(Ptr)),
        entry!(0x00c0_5730, effect_volumetric_fog_update_params(Ptr, u32) -> bool),
        entry!(0x00c0_5780, effect_volumetric_fog_setup(Ptr, Ptr, u32)),
        entry!(
            0x00c0_6dc0,
            pack_stage_mask(u32, u32, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00c0_6e10, lighting30_setup_pass_stages(Ptr, u32)),
        entry!(0x00c0_6f80, lighting30_build_constant_maps(Ptr)),
        entry!(0x00c0_bc00, lighting30_setup_shadow_stage(Ptr, u32, u32, u32) -> u32),
        entry!(0x00c0_bd40, lighting30_pick_pass(Ptr, u32, u32) -> u32),
        entry!(0x00c0_d170, shader_init_passes_21(Ptr) -> bool),
        entry!(0x00c0_d1b0, shader_run_init_slots(Ptr) -> u32),
        entry!(0x00c1_13b0, lighting30_setup_copy_passes(Ptr)),
        entry!(0x00c1_1790, lighting30_setup_three_stage_pass(Ptr)),
        entry!(0x00c1_63a0, shader_table_at(u32) -> u32),
        entry!(0x00c1_a3b0, set_world_bound_sphere(Ptr, u32, u32, u32, f32)),
    ]
}
