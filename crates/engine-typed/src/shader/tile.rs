//! Tile shader. The shared vertex-colour pair binds both programs before querying
//! either. The other path queries each program immediately after binding it.

use super::{
    bs_shader::{
        assign_pointer, clear_pass, clear_pointer, pass_render_state, release_reference,
        stage_release,
    },
    shader_inline::{compile_source, ShaderBuffers},
    state, FAMILY,
};
use crate::{
    crt, dispatch,
    native::{float_precision, Main24, Real},
    render,
};
use engine_core::prelude::*;
use engine_core::x87::x87_quiet_bits;

const PASS_DTOR: u32 = 0x00b7_9930;
const PROGRAM_DTOR: u32 = 0x00b6_6f20;
const RENDERER: u32 = 0x011f_9508;

// Typed from 00bcae90
pub fn create(e: &mut Engine) -> Ptr {
    let renderer = e.global::<u32>(RENDERER);
    let first = typed_call!(
        FAMILY,
        0x00e7_6700,
        super::d3d_xenon_decl::xenon_shader_declaration_create(e, Ptr::new(renderer), 2, 1)
    )
    .addr();
    let renderer = e.global::<u32>(RENDERER);
    let second = typed_call!(
        FAMILY,
        0x00e7_6700,
        super::d3d_xenon_decl::xenon_shader_declaration_create(e, Ptr::new(renderer), 3, 1)
    )
    .addr();
    for entry in [[0u32, 0, 0, 2, 0], [1, 0, 5, 1, 0]] {
        e.vcall(first, 0x8c, &entry);
    }
    e.vcall(first, 0xb4, &args![]);
    for entry in [[0u32, 0, 0, 2, 0], [1, 0, 5, 1, 0], [2, 0, 4, 3, 0]] {
        e.vcall(second, 0x8c, &entry);
    }
    e.vcall(second, 0xb4, &args![]);
    let block = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, 0x90));
    let shader = if block != 0 {
        typed_call!(
            FAMILY,
            0x00bc_aca0,
            construct(e, Ptr::new(block), Ptr::new(first), Ptr::new(second))
        )
        .addr()
    } else {
        0
    };
    for slot in [0x4cu32, 0x13c, 0x148, 0x14c, 0x11c] {
        e.vcall(shader, slot, &args![]);
    }
    e.vcall(shader, 0xc0, &args![first]);
    Ptr::new(shader)
}

const VTABLE: u32 = 0x010b_b410;

const TILE_COLOUR: u32 = 0x0120_2188;
const TILE_SCALE: u32 = 0x0120_21a8;

// Typed from 00bcaca0
pub fn construct(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_2200,
        crate::shader::shader_base::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, VTABLE);
    for (offset, count, destructor) in [
        (0x6c, 1u32, PASS_DTOR),
        (0x70, 3, PROGRAM_DTOR),
        (0x7c, 3, PROGRAM_DTOR),
    ] {
        e.call(
            0x00ec_782f,
            &args![base + offset, 4u32, count, 0x00b5_4620u32, destructor],
        );
    }
    e.mem.set_u32(base + 0x88, 0);
    e.mem.set_u32(base + 0x8c, 0);
    e.mem.set_u8(base + 0x64, 1);
    e.mem.set_u32(base + 0x68, 0x14);
    assign_pointer(e, base + 0x88, first.addr());
    assign_pointer(e, base + 0x8c, second.addr());
    for index in 0..4u32 {
        e.set_global::<f32>(TILE_COLOUR + 4 * index, 1.0);
    }
    for index in 0..4u32 {
        e.set_global::<f32>(TILE_SCALE + 4 * index, 1.0);
    }
    this
}

const SOURCE: u32 = 0x011a_d83c;

// Typed from 00bca050
pub fn set_inverse(e: &mut Engine, _this: Ptr, _unused_1: u32) {
    let value = e.global::<u32>(SOURCE);
    let inverse = if float_precision() {
        (Main24::ONE / Main24::load(value)).store()
    } else {
        Real::store(1.0 / <f64 as Real>::load(value))
    };
    e.set_global::<u32>(TILE_SCALE, inverse);
}

const TILE_VERTEX_SOURCE: u32 = 0x010b_b3cc;
const MACRO_TEXSCROLL: u32 = 0x010b_b3c0;
const MACRO_VC: u32 = 0x010a_ed64;
const TILE_EMPTY_STRING: u32 = 0x0101_1584;
const TILE_VERTEX_NAME_FORMAT: u32 = 0x010b_b3b0;
const PROFILE_VS_1_1: u32 = 0x010a_93ec;

const TILE_PIXEL_SOURCE: u32 = 0x010b_b3fc;
const MACRO_ALPHAMAP: u32 = 0x010b_b3f0;
const TILE_PIXEL_NAME_FORMAT: u32 = 0x010b_b3e0;

#[allow(clippy::too_many_arguments)]
fn load_tile_shaders(
    e: &mut Engine,
    this: u32,
    frame: u32,
    layout: (u32, ShaderBuffers),
    sources: (u32, u32),
    format: u32,
    profile: Option<u32>,
    slots: u32,
) {
    let (first, buffers) = layout;
    let (file, second) = sources;
    for (offset, macro_name) in [(0, 0), (0x4c, second), (0x98, MACRO_VC)] {
        let block = frame + first + offset;
        e.mem.set_u32(block, file);
        e.mem.set_u32(block + 4, macro_name);
        let used = if offset == 0 {
            8
        } else {
            e.mem.set_u32(block + 8, TILE_EMPTY_STRING);
            e.mem.set_u32(block + 0xc, 0);
            0x10
        };
        typed_call!(
            crt::FAMILY,
            0x00ec_61c0,
            crt::mem::memset(e, block + used, 0, 0x4c - used)
        );
    }
    let (profile, pixel) = match profile {
        Some(profile) => (profile, false),
        None => (
            engine_core::typed_call!(crate::shader::FAMILY, 0x00b4_f380, crate::shader::manager::pixel_profile(e, crate::word_as(1u32)); words 1u32),
            true,
        ),
    };
    for index in 0..3u32 {
        let block = frame + first + 0x4c * index;
        if e.mem.u32(block) == 0 {
            continue;
        }
        let shader = compile_source(
            e,
            this,
            frame,
            &buffers,
            block,
            format,
            Some(index),
            profile,
            pixel,
        );
        assign_pointer(e, this + slots + 4 * index, shader);
    }
}

const TILE_VERTEX_FRAME_BYTES: u32 = 0x308;
const TILE_VERTEX_LAYOUT: (u32, ShaderBuffers) = (
    0x18,
    ShaderBuffers {
        name: 0xfc,
        path: 0x200,
    },
);

const TILE_PIXEL_FRAME_BYTES: u32 = 0x30c;
const TILE_PIXEL_LAYOUT: (u32, ShaderBuffers) = (
    0x1c,
    ShaderBuffers {
        name: 0x100,
        path: 0x204,
    },
);

// Typed from 00bca0d0
pub fn load_vertex(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(TILE_VERTEX_FRAME_BYTES, |e, frame| {
        load_tile_shaders(
            e,
            base,
            frame.addr(),
            TILE_VERTEX_LAYOUT,
            (TILE_VERTEX_SOURCE, MACRO_TEXSCROLL),
            TILE_VERTEX_NAME_FORMAT,
            Some(PROFILE_VS_1_1),
            0x70,
        );
    });
}

// Typed from 00bca240
pub fn load_pixel(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(TILE_PIXEL_FRAME_BYTES, |e, frame| {
        load_tile_shaders(
            e,
            base,
            frame.addr(),
            TILE_PIXEL_LAYOUT,
            (TILE_PIXEL_SOURCE, MACRO_ALPHAMAP),
            TILE_PIXEL_NAME_FORMAT,
            None,
            0x7c,
        );
    });
}

// Typed from 00bca3c0
pub fn make_pass(e: &mut Engine, this: Ptr) -> bool {
    let slot = this.addr() + 0x6c;
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e8_04d0,
        crate::shader::decal_passes::new_pass(e, crate::word_as(slot))
    );
    e.with_stack(4, |e, local| {
        let local = local.addr();
        e.mem.set_u32(local, 0);
        for index in 0..2u32 {
            typed_call!(
                FAMILY,
                0x00e7_edf0,
                super::d3d_shader_declaration::create_new_stage(e, Ptr::new(local))
            );
            let stage = e.mem.u32(local);
            engine_core::typed_call!(crate::shader::FAMILY, 0x00be_0cf0, crate::shader::shader_base::setup_stage(e, crate::word_as(stage), crate::word_as(index), 1, 2, crate::word_as(1u32)); words stage, index, 1u32, 2u32, 1u32);
            let pass = e.mem.u32(slot);
            let stage = e.mem.u32(local);
            let position = e.mem.u32(pass + 0x14);
            typed_call!(
                FAMILY,
                0x00e8_02b0,
                super::d3d_pass::set_stage(e, Ptr::new(pass), position, Ptr::new(stage))
            );
            if index == 0 {
                let stage = e.mem.u32(local);
                typed_call!(
                    FAMILY,
                    0x00e7_def0,
                    state::set_filter_mode(e, Ptr::new(stage), 1)
                );
            }
        }
        for (state, value) in [(7u32, 0u32), (0xe, 0), (0xa8, 0xf)] {
            let pass = e.mem.u32(slot);
            pass_render_state(e, pass, state, value);
        }
        let stage = e.mem.u32(local);
        stage_release(e, stage);
    });
    true
}

const RENDER_STATE: u32 = 0x0126_f74c;

// Typed from 00bca500
pub fn publish(e: &mut Engine, this: Ptr, _unused_1: u32) {
    let pass = e.mem.u32(this.addr() + 0x6c);
    e.set_global::<u32>(RENDER_STATE, pass);
}

// Typed from 00bca510
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    for offset in [0x70u32, 0x74, 0x78, 0x7c, 0x80, 0x84] {
        clear_pointer(e, base + offset);
    }
    clear_pass(e, base + 0x6c);
    e.mem.set_u8(base + 0x64, 0);
    clear_pointer(e, base + 0x88);
    e.mem.set_u32(base + 0x60, 0);
    for offset in [0x8cu32, 0x88] {
        let object = e.mem.u32(base + offset);
        if object != 0 {
            release_reference(e, object);
        }
    }
    for (array, count, destructor) in [
        (0x7cu32, 3i32, PROGRAM_DTOR),
        (0x70, 3, PROGRAM_DTOR),
        (0x6c, 1, PASS_DTOR),
    ] {
        typed_call!(
            crt::FAMILY,
            0x00ec_5fce,
            crt::runtime::eh_vector_destructor_iterator(
                e,
                Ptr::new(base + array),
                4,
                count,
                destructor
            )
        );
    }
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_0f10,
        crate::shader::shader_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00bca6b0
pub fn constant_block(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_21b8
}

// Typed from 00bca6c0
pub fn release(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00be_0870,
        crate::dispatch::unplaced_b_g4_a::fn_00be0870(e, this)
    );
    for offset in [0x70u32, 0x74, 0x78, 0x7c, 0x80, 0x84] {
        clear_pointer(e, base + offset);
    }
    clear_pass(e, base + 0x6c);
    true
}

fn stage_hold(e: &mut Engine, stage: u32) {
    if stage != 0 {
        let count = e.mem.u32(stage + 0x60).wrapping_add(1);
        e.mem.set_u32(stage + 0x60, count);
    }
}

// Typed from 00bca760
pub fn bind(e: &mut Engine, this: Ptr, geometry: Ptr) {
    let base = this.addr();
    let property = e.mem.u32(geometry.addr() + 0xc);
    let separate = e.mem.u8(property + 0x91);
    let second_texture = e.mem.u32(property + 0x64) != 0;
    let shared = e.mem.u8(property + 0x92);
    let state = e.global::<u32>(RENDER_STATE);
    let object = typed_call!(
        FAMILY,
        0x00e7_f7c0,
        super::d3d_render_state_group::pass_get_render_state(e, Ptr::new(state))
    );
    let state = e.global::<u32>(RENDER_STATE);
    let declaration = if shared == 0 {
        let vertex = if separate != 0 {
            e.mem.u32(base + 0x74)
        } else {
            e.mem.u32(base + 0x70)
        };
        typed_call!(
            dispatch::FAMILY,
            0x00b7_9950,
            dispatch::methods::ni_pointer_update_import_interlocked_decrement(
                e,
                Ptr::new(state),
                Ptr::new(vertex)
            )
        );
        let state = e.global::<u32>(RENDER_STATE);
        let source = e.mem.u32(state + 0x5c);
        let value = e.vcall(source, 0x84, &[]).u32();
        e.vcall(object, 0x8c, &args![value, 0u32]);
        let state = e.global::<u32>(RENDER_STATE);
        let pixel = if second_texture {
            e.mem.u32(base + 0x80)
        } else {
            e.mem.u32(base + 0x7c)
        };
        typed_call!(
            FAMILY,
            0x00b8_0600,
            super::splatter::set_pixel_shader(e, Ptr::new(state), Ptr::new(pixel))
        );
        let state = e.global::<u32>(RENDER_STATE);
        let source = e.mem.u32(state + 0x44);
        let value = e.vcall(source, 0x7c, &[]).u32();
        e.vcall(object, 0x7c, &args![value, 0u32]);
        e.mem.u32(base + 0x88)
    } else {
        let vertex = e.mem.u32(base + 0x78);
        typed_call!(
            dispatch::FAMILY,
            0x00b7_9950,
            dispatch::methods::ni_pointer_update_import_interlocked_decrement(
                e,
                Ptr::new(state),
                Ptr::new(vertex)
            )
        );
        let pixel = e.mem.u32(base + 0x84);
        let state = e.global::<u32>(RENDER_STATE);
        typed_call!(
            FAMILY,
            0x00b8_0600,
            super::splatter::set_pixel_shader(e, Ptr::new(state), Ptr::new(pixel))
        );
        let state = e.global::<u32>(RENDER_STATE);
        let source = e.mem.u32(state + 0x5c);
        let value = e.vcall(source, 0x84, &[]).u32();
        e.vcall(object, 0x8c, &args![value, 0u32]);
        let state = e.global::<u32>(RENDER_STATE);
        let source = e.mem.u32(state + 0x44);
        let value = e.vcall(source, 0x7c, &[]).u32();
        e.vcall(object, 0x7c, &args![value, 0u32]);
        e.mem.u32(base + 0x8c)
    };
    e.vcall(base, 0xc0, &args![declaration]);
    let mode = if separate != 0 {
        3
    } else {
        e.mem.u32(property + 0x8c)
    };
    let state = e.global::<u32>(RENDER_STATE);
    let stages = e.mem.u32(state + 0x24);
    let first = e.mem.u32(stages);
    stage_hold(e, first);
    let state = e.global::<u32>(RENDER_STATE);
    let stages = e.mem.u32(state + 0x24);
    let second = e.mem.u32(stages + 4);
    stage_hold(e, second);
    typed_call!(
        FAMILY,
        0x00e7_de90,
        state::set_address_modes(e, Ptr::new(first), mode)
    );
    if e.mem.u8(property + 0x93) == 0 {
        let texture = e.mem.u32(property + 0x60);
        if texture != 0 {
            e.mem.set_u32(first + 8, texture);
            typed_call!(
                render::FAMILY,
                0x00e7_eb00,
                render::stage::bind(e, Ptr::new(first), 1)
            );
        }
    }
    let texture = e.mem.u32(property + 0x64);
    if texture != 0 {
        typed_call!(
            FAMILY,
            0x00e7_de90,
            state::set_address_modes(e, Ptr::new(second), 0u32)
        );
        e.mem.set_u32(second + 8, texture);
        typed_call!(
            render::FAMILY,
            0x00e7_eb00,
            render::stage::bind(e, Ptr::new(second), 0)
        );
    } else if second != 0 {
        e.mem.set_u32(second + 8, 0);
    }
    stage_release(e, second);
    stage_release(e, first);
}

const SCENE_HOLDER: u32 = 0x011f_91e0;
const DEFAULT: u32 = 0x011f_4288;
const SCROLL: u32 = 0x0120_2198;
const ADJUST: u32 = 0x011f_9426;
const SCENE_RENDERER: u32 = 0x011f_4748;
const VIEWPORT: u32 = 0x011a_d840;
const TWO_TO_32: u32 = 0x0109_9378;

fn load_unsigned<R: Real>(e: &Engine, value: u32) -> R {
    let signed = crt::signed(value);
    let loaded = R::narrow(f64::from(signed));
    if signed < 0 {
        loaded + R::load(e.global::<u32>(TWO_TO_32))
    } else {
        loaded
    }
}

// Typed from 00bca980
pub fn set_constants(e: &mut Engine, this: Ptr, geometry: Ptr) {
    if float_precision() {
        constants::<Main24>(e, this, geometry);
    } else {
        constants::<f64>(e, this, geometry);
    }
}

fn constants<R: Real>(e: &mut Engine, this: Ptr, geometry: Ptr) {
    let holder = e.global::<u32>(SCENE_HOLDER);
    if holder == 0 {
        return;
    }
    let base = this.addr();
    let record = geometry.addr();
    let scene = e.mem.u32(holder);
    let mut fallback = e.mem.u32(scene + 0x20);
    let anchor = scene + 0x68;
    if fallback == 0 {
        fallback = DEFAULT;
    }
    let camera = e.mem.u32(scene + 0xb8);
    let camera_word = e.mem.u32(camera + 0x34);
    let scene_word = e.mem.u32(scene + 0xbc);
    let target = e.mem.u32(base + 0x18);
    let property = e.mem.u32(record + 0xc);
    typed_call!(
        FAMILY,
        0x00e6_fbb0,
        super::accumulator::set_world_transform(e, Ptr::new(target), Ptr::new(anchor), 0)
    );
    if e.mem.u8(property + 0x91) != 0 {
        for index in 0..4u32 {
            let value = x87_quiet_bits(e.mem.u32(property + 0x7c + 4 * index));
            e.set_global::<u32>(SCROLL + 4 * index, value);
        }
    }
    for index in 0..4u32 {
        let value = e.mem.u32(property + 0x68 + 4 * index);
        e.set_global::<u32>(TILE_COLOUR + 4 * index, value);
    }
    let mut scale = 1.0f32.to_bits();
    let source = e.mem.u32(record + 8);
    if source != 0 {
        scale = x87_quiet_bits(e.mem.u32(source + 0x3c));
    }
    let scaled = (R::load(e.mem.u32(property + 0x78)) * R::load(scale)).store();
    e.set_global::<u32>(TILE_COLOUR + 0xc, scaled);
    for (map_offset, state_offset) in [(0x30u32, 0x44u32), (0x34, 0x5c)] {
        let map = e.mem.u32(base + map_offset);
        if map == 0 {
            continue;
        }
        let state = e.global::<u32>(RENDER_STATE);
        let shader = e.mem.u32(state + state_offset);
        if shader == 0 {
            continue;
        }
        e.vcall(
            map,
            0x78,
            &args![
                shader,
                scene,
                scene_word,
                0u32,
                camera_word,
                record,
                0u32,
                anchor,
                fallback,
                0u32,
                1u32
            ],
        );
    }
    if e.mem.u8(property + 0xac) != 0 {
        let left = e.mem.u32(property + 0x9c);
        let mut top = e.mem.u32(property + 0xa0);
        let right = e.mem.u32(property + 0xa4);
        let mut bottom = e.mem.u32(property + 0xa8);
        if e.global::<u8>(ADJUST) != 0 {
            let renderer = e.global::<u32>(SCENE_RENDERER);
            let first = e.vcall(renderer, 0xcc, &args![]).u32();
            let second = e.vcall(renderer, 0xc8, &args![]).u32();
            if first == second {
                let low_bits = e.global::<u32>(VIEWPORT + 8);
                let high_bits = e.global::<u32>(VIEWPORT + 0xc);
                let renderer = e.global::<u32>(SCENE_RENDERER);
                let target = e.vcall(renderer, 0xd4, &args![]).u32();
                let height = e.mem.u32(target + 0xc);
                let renderer = e.global::<u32>(SCENE_RENDERER);
                let other = e.vcall(renderer, 0xd4, &args![]).u32();
                let low = R::load(low_bits);
                let high = R::load(high_bits);
                let span = low - high;
                let start = load_unsigned::<R>(e, height) * high;
                let offset = R::narrow(f64::from(crt::signed(top))) * span;
                top = crt::low_word(typed_call!(
                    crt::FAMILY,
                    0x00ec_62c0,
                    crt::math::ftol2_sse(e, (start + offset).wide())
                ));
                let other_height = e.mem.u32(other + 0xc);
                let start = high * load_unsigned::<R>(e, other_height);
                let offset = span * R::narrow(f64::from(crt::signed(bottom)));
                bottom = crt::low_word(typed_call!(
                    crt::FAMILY,
                    0x00ec_62c0,
                    crt::math::ftol2_sse(e, (offset + start).wide())
                ));
            }
        }
        engine_core::typed_call!(crate::shader::FAMILY, 0x00b9_84f0, crate::shader::scissor_state::enable(e, crate::word_as(1u32), crate::word_as(0u32)); words 1u32, 0u32);
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b9_7d20,
            crate::shader::image_setup::scissor(
                e,
                crate::word_as(left),
                crate::word_as(top),
                crate::word_as(right),
                crate::word_as(bottom),
                crate::word_as(0u32)
            )
        );
    }
    let flags_holder = e.mem.u32(record + 0x10);
    if flags_holder != 0 && e.mem.u8(flags_holder + 0x18) & 1 != 0 {
        typed_call!(FAMILY, 0x00b9_8070, state::set_stencil_enable(e, 1, 0));
        let flags = u32::from(e.mem.u16(flags_holder + 0x18));
        typed_call!(
            FAMILY,
            0x00b9_80c0,
            state::set_stencil_operations(
                e,
                (flags >> 1) & 7,
                (flags >> 4) & 7,
                (flags >> 7) & 7,
                0
            )
        );
        let second = e.mem.u32(flags_holder + 0x20);
        let flags = u32::from(e.mem.u16(flags_holder + 0x18));
        let first = e.mem.u32(flags_holder + 0x1c);
        typed_call!(
            FAMILY,
            0x00b9_8180,
            state::set_stencil_function(e, flags >> 0xc, first, second, 0)
        );
    }
}

// Typed from 00bcac60
pub fn restore(e: &mut Engine, _this: Ptr, geometry: Ptr) {
    let record = geometry.addr();
    let property = e.mem.u32(record + 0xc);
    if e.mem.u8(property + 0xac) != 0 {
        engine_core::typed_call!(crate::shader::FAMILY, 0x00b9_84f0, crate::shader::scissor_state::enable(e, crate::word_as(0u32), crate::word_as(0u32)); words 0u32, 0u32);
    }
    let flags_holder = e.mem.u32(record + 0x10);
    if flags_holder != 0 && e.mem.u8(flags_holder + 0x18) & 1 != 0 {
        typed_call!(FAMILY, 0x00b9_8070, state::set_stencil_enable(e, 0, 0));
    }
}

// Typed from 00bcae60
pub fn delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00bc_a510, destroy(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crt::FAMILY,
            0x00aa_1460,
            crt::ni_file::free_sized(e, this.addr(), 0x90)
        );
    }
    this
}

// Typed from 00bca070
pub fn update(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 0x28) != 0 {
        for index in 0..3 {
            let object = e.mem.u32(base + 0x70 + 4 * index);
            if object != 0 {
                e.vcall(object, 0xa0, &args![]);
            }
        }
    }
    for index in 0..3 {
        let object = e.mem.u32(base + 0x7c + 4 * index);
        if object != 0 {
            e.vcall(object, 0x88, &args![]);
        }
    }
    typed_call!(
        dispatch::FAMILY,
        0x00be_08b0,
        dispatch::forward::forward_thunk_target(e, this)
    );
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00bc_a070, update(Ptr)),
        entry!(0x00bc_aca0, construct(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00bc_ae90, create() -> Ptr),
        entry!(0x00bc_a050, set_inverse(Ptr, u32)),
        entry!(0x00bc_a0d0, load_vertex(Ptr)),
        entry!(0x00bc_a240, load_pixel(Ptr)),
        entry!(0x00bc_a3c0, make_pass(Ptr) -> bool),
        entry!(0x00bc_a500, publish(Ptr, u32)),
        entry!(0x00bc_a510, destroy(Ptr)),
        entry!(0x00bc_a6b0, constant_block(Ptr) -> u32),
        entry!(0x00bc_a6c0, release(Ptr) -> bool),
        entry!(0x00bc_a760, bind(Ptr, Ptr)),
        entry!(0x00bc_a980, set_constants(Ptr, Ptr)),
        entry!(0x00bc_ac60, restore(Ptr, Ptr)),
        entry!(0x00bc_ae60, delete(Ptr, u32) -> Ptr),
    ]
}
