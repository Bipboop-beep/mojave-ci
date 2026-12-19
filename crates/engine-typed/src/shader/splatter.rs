//! The flare pass uses the projected light and the image-space texture.

use super::{
    bs_shader::{assign_pointer, clear_pass, clear_pointer, pass_render_state, stage_release},
    property::{add_constant_entry, make_constant_map},
    shader_inline::{compile_source, set_up_sources, ShaderBuffers, ShaderSource},
    FAMILY,
};
use crate::{
    crt, culling, dispatch, lights,
    native::{float_precision, Main24, Real},
};
use engine_core::{prelude::*, x87::x87_quiet_bits};
const RENDERER_011F9508: u32 = 0x011f_9508;

// Typed from 00b80e70
pub fn create(e: &mut Engine) -> Ptr {
    let renderer = e.global::<u32>(RENDERER_011F9508);
    let declaration = typed_call!(
        FAMILY,
        0x00e7_6700,
        super::d3d_xenon_decl::xenon_shader_declaration_create(e, Ptr::new(renderer), 2, 1)
    )
    .addr();
    for entry in [[0u32, 0, 0, 2, 0], [1, 7, 5, 1, 0]] {
        e.vcall(declaration, 0x8c, &entry);
    }
    e.vcall(declaration, 0xb4, &args![]);
    let block = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, 0x84));
    let shader = if block != 0 {
        typed_call!(FAMILY, 0x00b8_0d30, construct(e, Ptr::new(block))).addr()
    } else {
        0
    };
    e.vcall(shader, 0x4c, &args![]);
    typed_call!(FAMILY, 0x00b8_0090, load_shaders(e, Ptr::new(shader)));
    typed_call!(FAMILY, 0x00b8_07d0, load_passes(e, Ptr::new(shader)));
    e.vcall(shader, 0x11c, &args![]);
    e.vcall(shader, 0xc0, &args![declaration]);
    Ptr::new(shader)
}

const BLOOD_SPLATTER_VTABLE_010AF760: u32 = 0x010a_f760;
const VALUE_010177E8: u32 = 0x0101_77e8;
const VALUE_0101E2BC: u32 = 0x0101_e2bc;
const FLOATS_011FED94: u32 = 0x011f_ed94;
const GET_TEXTURE: u32 = 0x00b5_5840;
const TEXTURE_NAME_010AF89C: u32 = 0x010a_f89c;
const TEXTURE_POINTER_011FEDC4: u32 = 0x011f_edc4;

pub(super) fn construct_two_pass(e: &mut Engine, base: u32, vtable: u32) {
    e.call(0x00be_2200, &args![base]);
    e.mem.set_u32(base, vtable);
    for (offset, destructor) in [
        (0x6c, 0x00b7_9930u32),
        (0x74, 0x00b6_6f20),
        (0x7c, 0x00b6_6f20),
    ] {
        e.call(
            0x00ec_782f,
            &args![base + offset, 4u32, 2u32, 0x00b5_4620u32, destructor],
        );
    }
}

// Typed from 00b80d30
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    construct_two_pass(e, base, BLOOD_SPLATTER_VTABLE_010AF760);
    let first = x87_quiet_bits(e.global::<u32>(VALUE_010177E8));
    let second = x87_quiet_bits(e.global::<u32>(VALUE_0101E2BC));
    e.mem.set_u32(base + 0x68, 0x17);
    e.set_global::<u32>(FLOATS_011FED94, first);
    e.set_global::<u32>(FLOATS_011FED94 + 4, first);
    e.set_global::<f32>(FLOATS_011FED94 + 8, 0.0);
    e.set_global::<u32>(FLOATS_011FED94 + 0xc, second);
    e.call(
        GET_TEXTURE,
        &args![
            TEXTURE_NAME_010AF89C,
            1u32,
            TEXTURE_POINTER_011FEDC4,
            1u32,
            0u32
        ],
    );
    this
}
const VERTEX_SOURCE_010AF738: u32 = 0x010a_f738;
const PIXEL_SOURCE_010AF714: u32 = 0x010a_f714;
const MACRO_FLARE_010AF70C: u32 = 0x010a_f70c;
const EMPTY_STRING_01011584: u32 = 0x0101_1584;
const OUTPUT_BS_VSO_010AF704: u32 = 0x010a_f704;
const OUTPUT_BSF_VSO_010AF6FC: u32 = 0x010a_f6fc;
const OUTPUT_BS_PSO_010AF6F4: u32 = 0x010a_f6f4;
const OUTPUT_BSF_PSO_010AF6EC: u32 = 0x010a_f6ec;
const PROFILE_VS_1_1_010A93EC: u32 = 0x010a_93ec;
const PROFILE_PS_2_A_010A93C4: u32 = 0x010a_93c4;

const LOAD_SHADERS_SOURCES: [ShaderSource; 4] = [
    ShaderSource {
        offset: 0xa8,
        words: &[VERTEX_SOURCE_010AF738, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0xf4,
        words: &[PIXEL_SOURCE_010AF714, 0],
        cleared: 0x44,
    },
    ShaderSource {
        offset: 0x10,
        words: &[
            VERTEX_SOURCE_010AF738,
            MACRO_FLARE_010AF70C,
            EMPTY_STRING_01011584,
            0,
        ],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x5c,
        words: &[
            PIXEL_SOURCE_010AF714,
            MACRO_FLARE_010AF70C,
            EMPTY_STRING_01011584,
            0,
        ],
        cleared: 0x3c,
    },
];
// Typed from 00b80090
pub fn load_shaders(e: &mut Engine, this: Ptr) {
    e.with_stack(0x34c, |e, frame| {
        set_up_sources(e, frame.addr(), &LOAD_SHADERS_SOURCES);
        let buffers = ShaderBuffers {
            name: 0x140,
            path: 0x244,
        };
        for (offset, output, profile, pixel, slot) in [
            (
                0xa8,
                OUTPUT_BS_VSO_010AF704,
                PROFILE_VS_1_1_010A93EC,
                false,
                0x74,
            ),
            (
                0x10,
                OUTPUT_BSF_VSO_010AF6FC,
                PROFILE_VS_1_1_010A93EC,
                false,
                0x78,
            ),
            (
                0xf4,
                OUTPUT_BS_PSO_010AF6F4,
                PROFILE_PS_2_A_010A93C4,
                true,
                0x7c,
            ),
            (
                0x5c,
                OUTPUT_BSF_PSO_010AF6EC,
                PROFILE_PS_2_A_010A93C4,
                true,
                0x80,
            ),
        ] {
            let source = frame.addr() + offset;
            let program = compile_source(
                e,
                this.addr(),
                frame.addr(),
                &buffers,
                source,
                output,
                None,
                profile,
                pixel,
            );
            assign_pointer(e, this.addr() + slot, program);
        }
    });
}
// Typed from 00b807d0
pub fn load_passes(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    for (pass_offset, last_states, shaders) in [
        (0x6cu32, [1u32, 3], [0x74u32, 0x7c]),
        (0x70, [2, 2], [0x78, 0x80]),
    ] {
        let slot = base + pass_offset;
        e.call(0x00e8_04d0, &args![slot]);
        e.with_stack(4, |e, local| {
            for index in 0..2u32 {
                e.mem.set_u32(local.addr(), 0);
                typed_call!(
                    FAMILY,
                    0x00e7_edf0,
                    super::d3d_shader_declaration::create_new_stage(e, local)
                );
                let stage = e.mem.u32(local.addr());
                e.call(0x00be_0cf0, &args![stage, index, 3u32, 2u32, 1u32]);
                let stage = e.mem.u32(local.addr());
                typed_call!(
                    FAMILY,
                    0x00e7_def0,
                    super::state::set_filter_mode(e, Ptr::new(stage), 1)
                );
                let pass = e.mem.u32(slot);
                let stage = e.mem.u32(local.addr());
                let position = e.mem.u32(pass + 0x14);
                typed_call!(
                    FAMILY,
                    0x00e8_02b0,
                    super::d3d_pass::set_stage(e, Ptr::new(pass), position, Ptr::new(stage))
                );
                stage_release(e, e.mem.u32(local.addr()));
            }
        });
        for (state, value) in [(0x1bu32, 1u32), (7, 0), (0xe, 0)] {
            let pass = e.mem.u32(slot);
            pass_render_state(e, pass, state, value);
        }
        let pass = e.mem.u32(slot);
        pass_render_state(e, pass, 0x13, last_states[0]);
        pass_render_state(e, pass, 0x14, last_states[1]);
        let pass = e.mem.u32(slot);
        let vertex = e.mem.u32(base + shaders[0]);
        assign_pointer(e, pass + 0x5c, vertex);
        let pass = e.mem.u32(slot);
        let pixel = e.mem.u32(base + shaders[1]);
        assign_pointer(e, pass + 0x44, pixel);
    }
    true
}

// Typed from 00b80600
pub fn set_pixel_shader(e: &mut Engine, this: Ptr, shader: Ptr) {
    assign_pointer(e, this.addr() + 0x44, shader.addr());
}

const SPLATTER_OBJECT_011F91C8: u32 = 0x011f_91c8;
const PROJECT_VALUE_010718C0: u32 = 0x0107_18c0;
const TWO_01011590: u32 = 0x0101_1590;
const DOT_011FED90: u32 = 0x011f_ed90;

// Typed from 00b803b0
pub fn project_light(e: &mut Engine, geometry: Ptr) {
    if float_precision() {
        project::<Main24>(e, geometry.addr());
    } else {
        project::<f64>(e, geometry.addr());
    }
}

fn project<R: Real>(e: &mut Engine, geometry: u32) {
    e.set_global::<u32>(DOT_011FED90, 0);
    // The frame from the locals to the argument word: L (second output), L+4 (third), L+8
    // (the difference), L+0x14 (the column), L+0x20 (the out point), L+0x34 (the argument).
    e.with_stack(0x38, |e, frame| {
        let frame = frame.addr();
        let second = frame;
        let third = frame + 4;
        let difference = frame + 8;
        let column = frame + 0x14;
        let point = frame + 0x20;
        let first = frame + 0x34;
        e.mem.set_u32(first, geometry);
        let copy_column = |e: &mut Engine| {
            for (index, offset) in (0..3u32).zip([0x68, 0x74, 0x80]) {
                let value = x87_quiet_bits(e.mem.u32(geometry + offset));
                e.mem.set_u32(column + 4 * index, value);
            }
        };
        copy_column(e);
        let object = e.global::<u32>(SPLATTER_OBJECT_011F91C8);
        let translation = geometry + 0x8c;
        let hit = typed_call!(
            lights::FAMILY,
            0x00b5_bca0,
            lights::dominant::dominant_light_direction(
                e,
                Ptr::new(object),
                Ptr::new(translation),
                Ptr::new(column),
                Ptr::new(point)
            )
        );
        let rest_constants = |e: &mut Engine| {
            for word in 0..3u32 {
                e.set_global::<u32>(FLOATS_011FED94 + 4 * word, 0);
            }
            let rest = x87_quiet_bits(e.global::<u32>(VALUE_0101E2BC));
            e.set_global::<u32>(FLOATS_011FED94 + 0xc, rest);
        };
        if super::low8(hit) == 0 {
            rest_constants(e);
            return;
        }
        copy_column(e);
        for word in 0..3u32 {
            let value =
                R::load(e.mem.u32(point + 4 * word)) - R::load(e.mem.u32(translation + 4 * word));
            e.mem.set_u32(difference + 4 * word, value.store());
        }
        for vector in [column, difference] {
            typed_call!(
                dispatch::FAMILY,
                0x004a_0c10,
                dispatch::math::normalize(e, Ptr::new(vector))
            );
        }
        let product = |word: u32| {
            R::load(e.mem.u32(difference + 4 * word)) * R::load(e.mem.u32(column + 4 * word))
        };
        let dot = product(1) + product(0) + product(2);
        e.set_global::<u32>(DOT_011FED90, dot.store());
        let value = x87_quiet_bits(e.global::<u32>(PROJECT_VALUE_010718C0));
        let projected = typed_call!(
            culling::FAMILY,
            0x00a6_fdb0,
            culling::camera::project(
                e,
                Ptr::new(geometry),
                Ptr::new(point),
                Ptr::new(first),
                Ptr::new(second),
                Ptr::new(third),
                f32::from_bits(value)
            )
        );
        if !projected {
            rest_constants(e);
            return;
        }
        // FCOM against 0.0 and then 1.0 (TEST AH,5 / AH,0x41): below 0 becomes 0.0, above 1
        // becomes 1.0, a NaN is left as it is.
        for slot in [first, second] {
            let value = R::load(e.mem.u32(slot));
            if value < R::ZERO {
                e.mem.set_u32(slot, 0);
            } else if value > R::ONE {
                e.mem.set_u32(slot, ONE_BITS);
            }
        }
        let x = R::load(e.mem.u32(first));
        let two = R::narrow(f64::from_bits(e.global::<u64>(TWO_01011590)));
        e.set_global::<u32>(FLOATS_011FED94, (x * two - R::ONE).store());
        let y = R::load(e.mem.u32(second));
        e.set_global::<u32>(FLOATS_011FED94 + 4, (two * y - R::ONE).store());
        let third_value = x87_quiet_bits(e.mem.u32(third));
        e.set_global::<u32>(FLOATS_011FED94 + 8, third_value);
        let rest = x87_quiet_bits(e.global::<u32>(VALUE_0101E2BC));
        e.set_global::<u32>(FLOATS_011FED94 + 0xc, rest);
    });
}

const BS_SHADER_DESTRUCT: u32 = 0x00be_0f10;
const ONE_BITS: u32 = 0x3f80_0000;

// Typed from 00b80650
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, BLOOD_SPLATTER_VTABLE_010AF760);
    for index in 0..2u32 {
        clear_pass(e, base + 0x6c + 4 * index);
    }
    for index in 0..4u32 {
        clear_pointer(e, base + 0x74 + 4 * index);
    }
    clear_pointer(e, TEXTURE_POINTER_011FEDC4);
    destroy_two_pass(e, base);
}

pub(super) fn destroy_two_pass(e: &mut Engine, base: u32) {
    for (offset, destructor) in [
        (0x7cu32, 0x00b6_6f20u32),
        (0x74, 0x00b6_6f20u32),
        (0x6c, 0x00b7_9930u32),
    ] {
        typed_call!(
            crt::FAMILY,
            0x00ec_5fce,
            crt::runtime::eh_vector_destructor_iterator(
                e,
                Ptr::new(base + offset),
                4,
                2,
                destructor
            )
        );
    }
    e.call(BS_SHADER_DESTRUCT, &args![base]);
}

// Typed from 00b807c0
pub fn declaration(e: &mut Engine, this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    e.mem.u32(this.addr() + 0x28)
}

// Typed from 00b80e40
pub fn delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00b8_0650, destroy(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crt::FAMILY,
            0x00aa_1460,
            crt::ni_file::free_sized(e, this.addr(), 0x84)
        );
    }
    this
}

const ALPHA_0103A454: u32 = 0x0103_a454;
const WORLD_VIEW_PROJ_TRANSPOSE_010A1E50: u32 = 0x010a_1e50;
const LIGHTLOC_010AF8C4: u32 = 0x010a_f8c4;
const CTRL_010AF8BC: u32 = 0x010a_f8bc;
const PIXEL_DATA_011FEDB4: u32 = 0x011f_edb4;
const VERTEX_DATA_011FEDA4: u32 = 0x011f_eda4;

// Typed from 00b80f50
pub fn create_constant_maps(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let vector = |name: u32, register: u32, data: u32| {
        [
            name,
            0x1000_0007,
            0,
            register,
            1,
            EMPTY_STRING_01011584,
            0x10,
            4,
            data,
            0,
        ]
    };
    if e.mem.u32(base + 0x30) == 0 {
        make_constant_map(e, base, 0x30, 2);
        add_constant_entry(
            e,
            base,
            0x30,
            vector(ALPHA_0103A454, 0, PIXEL_DATA_011FEDB4),
        );
    }
    if e.mem.u32(base + 0x34) == 0 {
        make_constant_map(e, base, 0x34, 0);
        add_constant_entry(
            e,
            base,
            0x34,
            [
                WORLD_VIEW_PROJ_TRANSPOSE_010A1E50,
                0x2000_0009,
                0,
                0,
                4,
                0,
                0,
                0,
                0,
                0,
            ],
        );
        add_constant_entry(e, base, 0x34, vector(LIGHTLOC_010AF8C4, 4, FLOATS_011FED94));
        add_constant_entry(
            e,
            base,
            0x34,
            vector(CTRL_010AF8BC, 5, VERTEX_DATA_011FEDA4),
        );
    }
}

// Typed from 00b80380
pub fn publish(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for offset in [0x6cu32, 0x70] {
        let pass = e.mem.u32(base + offset);
        e.vcall(base, 0x128, &args![pass]);
    }
}

const CURRENT_PASS_0126F74C: u32 = 0x0126_f74c;
const PASS_KIND_011F91E4: u32 = 0x011f_91e4;

// Typed from 00b805d0
pub fn select_pass(e: &mut Engine, this: Ptr, kind: u32) {
    let base = this.addr();
    match kind {
        0x2f0 => {
            let pass = e.mem.u32(base + 0x70);
            e.set_global(CURRENT_PASS_0126F74C, pass);
        }
        0x2f1 => {
            let pass = e.mem.u32(base + 0x6c);
            e.set_global(CURRENT_PASS_0126F74C, pass);
        }
        _ => {}
    }
}

const RECORD_011FEDC8: u32 = 0x011f_edc8;

// Typed from 00b807b0
pub fn record(_e: &mut Engine, _this: Ptr) -> u32 {
    RECORD_011FEDC8
}

// Typed from 00b80b20
pub fn reload(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(FAMILY, 0x00b8_0090, load_shaders(e, this));
    typed_call!(FAMILY, 0x00b8_07d0, load_passes(e, this))
}

const GET_TEXTURE_00BA3780: u32 = 0x00ba_3780;
const IMAGE_SPACE_TEXTURE_012005A4: u32 = 0x0120_05a4;

fn set_stage_texture(e: &mut Engine, stage: u32, texture: u32, property: u32) {
    e.mem.set_u32(stage + 8, texture);
    let value = e.vcall(property, 0xcc, &args![]).u32();
    typed_call!(
        FAMILY,
        0x00e7_de90,
        super::state::set_address_modes(e, Ptr::new(stage), value)
    );
}

// Typed from 00b80b30
pub fn bind(e: &mut Engine, this: Ptr, geometry: Ptr) {
    let base = this.addr();
    let property = e.mem.u32(geometry.addr() + 0xc);
    let kind = e.global::<u32>(PASS_KIND_011F91E4);
    if kind == 0x2f1 {
        let pass = e.mem.u32(base + 0x6c);
        for index in 0..2u32 {
            let stages = e.mem.u32(pass + 0x24);
            let stage = e.mem.u32(stages + 4 * index);
            let texture = e.mem.u32(property + 0x60 + 4 * index);
            set_stage_texture(e, stage, texture, property);
        }
    } else if kind == 0x2f0 {
        let pass = e.mem.u32(base + 0x70);
        let stage = e.mem.u32(e.mem.u32(pass + 0x24));
        let texture = e.mem.u32(property + 0x60);
        set_stage_texture(e, stage, texture, property);
        let second = e.mem.u32(e.mem.u32(pass + 0x24) + 4);
        let image = e
            .call(GET_TEXTURE_00BA3780, &args![IMAGE_SPACE_TEXTURE_012005A4])
            .u32();
        let texture = if image != 0 {
            e.call(GET_TEXTURE_00BA3780, &args![IMAGE_SPACE_TEXTURE_012005A4])
                .u32()
        } else {
            e.global::<u32>(TEXTURE_POINTER_011FEDC4)
        };
        set_stage_texture(e, second, texture, property);
    }
    e.vcall(base, 0x108, &args![]);
}

const ACCUMULATOR_011F91E0: u32 = 0x011f_91e0;
const FALLBACK_011F4288: u32 = 0x011f_4288;
const SCALE_011AD878: u32 = 0x011a_d878;
const SCALE_011AD874: u32 = 0x011a_d874;

// Typed from 00b80c20
pub fn set_constants(e: &mut Engine, this: Ptr, geometry: Ptr) {
    let base = this.addr();
    if float_precision() {
        constants::<Main24>(e, base, geometry);
    } else {
        constants::<f64>(e, base, geometry);
    }
}

fn constants<R: Real>(e: &mut Engine, base: u32, geometry: Ptr) {
    let scene = ConstantScene::read(e);
    let member = e.mem.u32(base + 0x18);
    typed_call!(
        FAMILY,
        0x00e6_fbb0,
        super::accumulator::set_world_transform(e, Ptr::new(member), Ptr::new(scene.list), 0)
    );
    let kind = e.global::<u32>(PASS_KIND_011F91E4);
    let property = e.mem.u32(geometry.addr() + 0xc);
    let value = e.mem.u32(e.mem.u32(property + 0x6c));
    let product = (R::load(value) * R::load(e.mem.u32(property + 0x28))).store();
    let alpha = R::load(product) * R::load(e.global::<u32>(SCALE_011AD878));
    e.set_global(PIXEL_DATA_011FEDB4, alpha.store());
    if kind == 0x2f0 {
        let scaled =
            R::load(e.global::<u32>(SCALE_011AD874)) * R::load(e.global::<u32>(DOT_011FED90));
        let alpha = scaled * R::load(e.global::<u32>(PIXEL_DATA_011FEDB4));
        e.set_global(PIXEL_DATA_011FEDB4, alpha.store());
    }
    scene.apply(e, base, geometry);
}

pub(super) struct ConstantScene {
    accumulator: u32,
    object: u32,
    pub(super) list: u32,
    word_34: u32,
    word_bc: u32,
}
impl ConstantScene {
    pub(super) fn read(e: &Engine) -> Self {
        let accumulator = e.mem.u32(e.global::<u32>(ACCUMULATOR_011F91E0));
        let mut object = e.mem.u32(accumulator + 0x20);
        let list = accumulator + 0x68;
        if object == 0 {
            object = FALLBACK_011F4288;
        }
        let word_34 = e.mem.u32(e.mem.u32(accumulator + 0xb8) + 0x34);
        let word_bc = e.mem.u32(accumulator + 0xbc);
        Self {
            accumulator,
            object,
            list,
            word_34,
            word_bc,
        }
    }
    pub(super) fn apply(self, e: &mut Engine, base: u32, geometry: Ptr) {
        let Self {
            accumulator,
            object,
            list,
            word_34,
            word_bc,
        } = self;
        for (map_offset, pass_offset) in [(0x30u32, 0x44u32), (0x34, 0x5c)] {
            let map = e.mem.u32(base + map_offset);
            if map == 0 {
                continue;
            }
            let pass = e.global::<u32>(CURRENT_PASS_0126F74C);
            let shader = e.mem.u32(pass + pass_offset);
            if shader == 0 {
                continue;
            }
            e.vcall(
                map,
                0x78,
                &args![
                    shader,
                    accumulator,
                    word_bc,
                    0u32,
                    word_34,
                    geometry,
                    0u32,
                    list,
                    object,
                    0u32,
                    1u32
                ],
            );
        }
    }
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00b8_0380, publish(Ptr)),
        entry!(0x00b8_05d0, select_pass(Ptr, u32)),
        entry!(0x00b8_07b0, record(Ptr) -> u32),
        entry!(0x00b8_0b20, reload(Ptr) -> bool),
        entry!(0x00b8_0b30, bind(Ptr, Ptr)),
        entry!(0x00b8_0c20, set_constants(Ptr, Ptr)),
        entry!(0x00b8_0d30, construct(Ptr) -> Ptr),
        entry!(0x00b8_0090, load_shaders(Ptr)),
        entry!(0x00b8_07d0, load_passes(Ptr) -> bool),
        entry!(
            0x00b8_0e70,
            create() -> Ptr
        ),
        entry!(0x00b8_0600, set_pixel_shader(Ptr, Ptr)),
        entry!(0x00b8_03b0, project_light(Ptr)),
        entry!(0x00b8_0650, destroy(Ptr)),
        entry!(0x00b8_07c0, declaration(Ptr, u32, u32) -> u32),
        entry!(0x00b8_0e40, delete(Ptr, u32) -> Ptr),
        entry!(0x00b8_0f50, create_constant_maps(Ptr)),
    ]
}
