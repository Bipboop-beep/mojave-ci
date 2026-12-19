//! Static and skinned geometry decals share a pixel program but switch vertex declarations
//! and constant map entries with the selected pass.
use super::{
    bs_shader::{
        assign_pointer, clear_pass, clear_pointer, pass_render_state, release_pass,
        release_reference, stage_release,
    },
    property::{add_constant_entry, make_constant_map},
    shader_inline::{compile_source, set_up_sources, ShaderBuffers, ShaderSource},
    FAMILY,
};
use crate::{
    crt, dispatch, draw,
    native::{float_precision, Main24, Real},
    render,
};
use engine_core::{prelude::*, x87::x87_quiet_bits};

const DECLARATIONS: [u32; 2] = [0x0120_21e0, 0x0120_21e4];
const CURRENT_PASS: u32 = 0x0126_f74c;
const VTABLE: u32 = 0x010b_b588;

const DECAL_VERTEX_SOURCE_010BB728: u32 = 0x010b_b728;
const DECAL_PIXEL_SOURCE_010BB6D4: u32 = 0x010b_b6d4;
const MACRO_DECAL_010BB720: u32 = 0x010b_b720;
const MACRO_GEOMDECAL_010BB714: u32 = 0x010b_b714;
const MACRO_MAXDECALS_010BB708: u32 = 0x010b_b708;
const MACRO_SKIN_010AEC10: u32 = 0x010a_ec10;
const DECAL_EMPTY_STRING_01011584: u32 = 0x0101_1584;
const DECAL_ONE_STRING_01063F48: u32 = 0x0106_3f48;
const OUTPUT_GDECAL_VSO_010BB6FC: u32 = 0x010b_b6fc;
const OUTPUT_GDECALS_VSO_010BB6F0: u32 = 0x010b_b6f0;
const OUTPUT_GDECAL_PSO_010BB6C8: u32 = 0x010b_b6c8;
const DECAL_PROFILE_VS_1_1_010A93EC: u32 = 0x010a_93ec;
const DECAL_STATE_VALUE_01200458: u32 = 0x0120_0458;
const DECAL_OFFSET_010BB750: u32 = 0x010b_b750;
const WORLD_VIEW_PROJ_TRANSPOSE_010A1E50: u32 = 0x010a_1e50;
const SKIN_WORLD_VIEW_PROJ_TRANSPOSE_010A1D20: u32 = 0x010a_1d20;
const BONE_MATRIX3_010A1CAC: u32 = 0x010a_1cac;
const DECAL_FADE_010BB744: u32 = 0x010b_b744;
const DECAL_FADE_012021C0: u32 = 0x0120_21c0;
const HALF_01016248: u32 = 0x0101_6248;
const DECAL_ALPHA_012021C4: u32 = 0x0120_21c4;
const RTTI_01202228: u32 = 0x0120_2228;
const STATE_OBJECT_011F9508: u32 = 0x011f_9508;
const DECAL_OFFSET: u32 = 0x0120_21d0;

fn fade<R: Real>(bits: u32) -> u32 {
    let mut value = bits;
    let mut exponent = 10u32;
    let mut power = 1.0f32.to_bits();
    loop {
        let factor = R::load(value);
        if exponent & 1 != 0 {
            power = (R::load(power) * factor).store();
        }
        exponent >>= 1;
        if exponent == 0 {
            break;
        }
        value = (factor * factor).store();
    }
    (R::load(1.0f32.to_bits()) - R::load(power)).store()
}
const DECAL_VERTEX_BLOCK: ShaderSource = ShaderSource {
    offset: 0xa8,
    words: &[
        DECAL_VERTEX_SOURCE_010BB728,
        MACRO_DECAL_010BB720,
        DECAL_EMPTY_STRING_01011584,
        MACRO_GEOMDECAL_010BB714,
        DECAL_EMPTY_STRING_01011584,
        MACRO_MAXDECALS_010BB708,
        DECAL_ONE_STRING_01063F48,
        0,
    ],
    cleared: 0x2c,
};

const DECAL_SKINNED_VERTEX_BLOCK: ShaderSource = ShaderSource {
    offset: 0x10,
    words: &[
        DECAL_VERTEX_SOURCE_010BB728,
        MACRO_DECAL_010BB720,
        DECAL_EMPTY_STRING_01011584,
        MACRO_GEOMDECAL_010BB714,
        DECAL_EMPTY_STRING_01011584,
        MACRO_MAXDECALS_010BB708,
        DECAL_ONE_STRING_01063F48,
        MACRO_SKIN_010AEC10,
        DECAL_EMPTY_STRING_01011584,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ],
    cleared: 0,
};
const DECAL_PIXEL_BLOCK: ShaderSource = ShaderSource {
    offset: 0x5c,
    words: &[
        DECAL_PIXEL_SOURCE_010BB6D4,
        MACRO_DECAL_010BB720,
        DECAL_EMPTY_STRING_01011584,
        MACRO_GEOMDECAL_010BB714,
        DECAL_EMPTY_STRING_01011584,
        MACRO_MAXDECALS_010BB708,
        DECAL_ONE_STRING_01063F48,
        0,
    ],
    cleared: 0x2c,
};
const DECAL_LOAD_SHADERS_BUFFERS: ShaderBuffers = ShaderBuffers {
    name: 0xf4,
    path: 0x1f8,
};

fn decal_stages(e: &mut Engine, pass: u32, local: u32) {
    if e.mem.u32(pass + 0x18) >= 2 {
        return;
    }
    for (index, setup) in [(0u32, 1u32), (1, 3)] {
        typed_call!(
            FAMILY,
            0x00e7_edf0,
            super::d3d_shader_declaration::create_new_stage(e, Ptr::new(local))
        );
        let stage = e.mem.u32(local);
        e.call(0x00be_0cf0, &args![stage, index, setup, 2u32, 1u32]);
        let stage = e.mem.u32(local);
        let position = e.mem.u32(pass + 0x14);
        typed_call!(
            FAMILY,
            0x00e8_02b0,
            super::d3d_pass::set_stage(e, Ptr::new(pass), position, Ptr::new(stage))
        );
    }
}

fn hold_pass(e: &mut Engine, pass: u32) {
    if pass != 0 {
        let count = e.mem.u32(pass + 0x64).wrapping_add(1);
        e.mem.set_u32(pass + 0x64, count);
    }
}

fn keep_entry(e: &mut Engine, base: u32, name: u32, slot: u32) {
    let map = e.mem.u32(base + 0x34);
    let entry = e.vcall(map, 0x70, &args![name]).u32();
    assign_pointer(e, base + slot, entry);
}

// Typed from 00bcb180
pub fn select_pass(e: &mut Engine, this: Ptr, pass: u32) {
    let base = this.addr();
    let (pass_offset, declaration) = match pass.wrapping_sub(0x24c) {
        0 => (0x6c, DECLARATIONS[0]),
        1 => (0x70, DECLARATIONS[1]),
        _ => return,
    };
    let current = e.mem.u32(base + pass_offset);
    let declaration = e.global::<u32>(declaration);
    e.set_global(CURRENT_PASS, current);
    typed_call!(
        dispatch::FAMILY,
        0x00a5_f860,
        dispatch::methods::interlocked_decrement_initialize(
            e,
            Ptr::new(base + 0x28),
            Ptr::new(declaration)
        )
    );
}

// Typed from 00bcb1d0
pub fn select_matrices(e: &mut Engine, this: Ptr, pass: u32) -> u32 {
    let base = this.addr();
    let first_entry = e.mem.u32(base + 0x84);
    let second_pass = if pass == 0x24d {
        e.mem.set_u8(first_entry + 8, 0);
        1u8
    } else {
        e.mem.set_u8(first_entry + 8, 1);
        0
    };
    let entry = e.mem.u32(base + 0x88);
    e.mem.set_u8(entry + 8, second_pass);
    let entry = e.mem.u32(base + 0x8c);
    e.mem.set_u8(entry + 8, second_pass);
    let object = e.mem.u32(base + 0x34);
    e.vcall(object, 0x24, &args![]).u32()
}

// Typed from 00bcb210
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    for offset in [0x84u32, 0x88, 0x8c] {
        clear_pointer(e, base + offset);
    }
    for index in 0..2u32 {
        clear_pass(e, base + 0x6c + 4 * index);
        clear_pointer(e, base + 0x74 + 4 * index);
        clear_pointer(e, base + 0x7c + 4 * index);
    }
    clear_pointer(e, DECLARATIONS[0]);
    clear_pointer(e, DECLARATIONS[1]);
    for offset in [0x8cu32, 0x88, 0x84] {
        let held = e.mem.u32(base + offset);
        if held != 0 {
            release_reference(e, held);
        }
    }
    super::splatter::destroy_two_pass(e, base);
}

// Typed from 00bcb450
pub fn rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(RTTI_01202228)
}

// Typed from 00bcb460
#[allow(clippy::too_many_arguments)]
pub fn bones(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    first: u32,
    second: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
    word: u32,
    _unused_8: u32,
) -> u32 {
    let base = this.addr();
    if first == 0 || second == 0 {
        return 0;
    }
    if e.mem.u32(base.wrapping_add(0x38)) != 0 || e.mem.u32(base.wrapping_add(0x8c)) == 0 {
        return 0;
    }
    let state = e.global::<u32>(STATE_OBJECT_011F9508);
    typed_call!(
        draw::FAMILY,
        0x00e6_fe30,
        draw::skin::bone_matrices(e, Ptr::new(state), Ptr::new(first), Ptr::new(word), 0, 3, 1)
    );
    let render_state = e.global::<u32>(CURRENT_PASS);
    let target = e.mem.u32(render_state.wrapping_add(0x5c));
    let last = e.mem.u32(second.wrapping_add(4));
    let count = u32::from(e.mem.u16(second.wrapping_add(0x20)));
    let source = e.mem.u32(first.wrapping_add(0x28));
    let own = e.mem.u32(base.wrapping_add(0x8c));
    e.vcall(target, 0x78, &args![own, source, count, 3u32, last]);
    0
}

// Typed from 00bcb4d0
pub fn load_shaders(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(0x300, |e, frame| {
        let frame = frame.addr();
        let buffers = &DECAL_LOAD_SHADERS_BUFFERS;
        for (source, output, slot) in [
            (DECAL_VERTEX_BLOCK, OUTPUT_GDECAL_VSO_010BB6FC, 0x74),
            (
                DECAL_SKINNED_VERTEX_BLOCK,
                OUTPUT_GDECALS_VSO_010BB6F0,
                0x78,
            ),
            (DECAL_PIXEL_BLOCK, OUTPUT_GDECAL_PSO_010BB6C8, 0x7c),
        ] {
            let pixel = slot == 0x7c;
            let profile = if pixel {
                e.call(0x00b4_f380, &args![1u32]).u32()
            } else {
                DECAL_PROFILE_VS_1_1_010A93EC
            };
            let block = frame + source.offset;
            set_up_sources(e, frame, &[source]);
            let program =
                compile_source(e, base, frame, buffers, block, output, None, profile, pixel);
            assign_pointer(e, base + slot, program);
        }
    });
    super::sky_property::copy_pointer(e, base + 0x7c, base + 0x80);
}

// Typed from 00bcb7f0
pub fn load_passes(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(4, |e, local| {
        let local = local.addr();
        e.mem.set_u32(local, 0);
        let mut pass = e.mem.u32(base + 0x6c);
        hold_pass(e, pass);
        decal_stages(e, pass, local);
        let vertex = e.mem.u32(base + 0x74);
        assign_pointer(e, pass + 0x5c, vertex);
        let pixel = e.mem.u32(base + 0x7c);
        assign_pointer(e, pass + 0x44, pixel);
        let common = [
            (0xa8u32, 0xfu32),
            (0x1b, 1),
            (0x13, 9),
            (0x14, 6),
            (0xf, 1),
            (0x19, 5),
            (0x18, 0),
        ];
        for (state, value) in common {
            pass_render_state(e, pass, state, value);
        }
        pass_render_state(e, pass, 0xe, 0);
        let value = x87_quiet_bits(e.global::<u32>(DECAL_STATE_VALUE_01200458));
        pass_render_state(e, pass, 0xc3, value);
        let second = e.mem.u32(base + 0x70);
        if pass != second {
            release_pass(e, pass);
            pass = e.mem.u32(base + 0x70);
            hold_pass(e, pass);
        }
        decal_stages(e, pass, local);
        let vertex = e.mem.u32(base + 0x78);
        assign_pointer(e, pass + 0x5c, vertex);
        let pixel = e.mem.u32(base + 0x80);
        assign_pointer(e, pass + 0x44, pixel);
        for (state, value) in common {
            pass_render_state(e, pass, state, value);
        }
        let value = x87_quiet_bits(e.global::<u32>(DECAL_STATE_VALUE_01200458));
        pass_render_state(e, pass, 0xc3, value);
        pass_render_state(e, pass, 0xe, 0);
        let stage = e.mem.u32(local);
        stage_release(e, stage);
        release_pass(e, pass);
    });
}

// Typed from 00bcbc70
pub fn reload(e: &mut Engine, this: Ptr) -> Ret {
    typed_call!(FAMILY, 0x00bc_b4d0, load_shaders(e, this));
    e.vcall(this.addr(), 0x13c, &args![])
}

// Typed from 00bcbc90
pub fn declaration(e: &mut Engine, _this: Ptr, geometry: Ptr, _unused_1: u32) -> u32 {
    if e.mem.u32(geometry.addr() + 0xbc) != 0 {
        e.global::<u32>(DECLARATIONS[1])
    } else {
        e.global::<u32>(DECLARATIONS[0])
    }
}

// Typed from 00bcbcb0
pub fn bind(e: &mut Engine, _this: Ptr, geometry: Ptr) -> Ret {
    let pass = e.global::<u32>(CURRENT_PASS);
    let property = e.mem.u32(geometry.addr() + 0xc);
    let stage = e.mem.u32(e.mem.u32(pass + 0x24) + 4);
    let texture = e.mem.u32(property + 0x7c);
    e.mem.set_u32(stage + 8, texture);
    typed_call!(render::FAMILY,0x00e7_eb00,render::stage::bind(e,Ptr::new(stage),0u8); registers stage,0u32)
}

// Typed from 00bcbce0
pub fn set_constants(e: &mut Engine, this: Ptr, geometry: Ptr) {
    let base = this.addr();
    let scene = super::splatter::ConstantScene::read(e);
    let property = e.mem.u32(geometry.addr() + 0xc);
    let member = e.mem.u32(base + 0x18);
    typed_call!(
        FAMILY,
        0x00e6_fbb0,
        super::accumulator::set_world_transform(e, Ptr::new(member), Ptr::new(scene.list), 0)
    );
    let half = x87_quiet_bits(e.global::<u32>(HALF_01016248));
    let zero = 0u32;
    let words = match e.mem.u8(property + 0xc0) {
        0 => Some([zero, half, zero, half]),
        1 => Some([half, half, zero, half]),
        2 => Some([zero, half, half, half]),
        3 => Some([half, half, half, half]),
        _ => None,
    };
    if let Some(words) = words {
        for (offset, word) in [0, 4, 8, 12].into_iter().zip(words) {
            e.set_global(DECAL_OFFSET + offset, word);
        }
    }
    let bits = x87_quiet_bits(e.mem.u32(property + 0xbc));
    let opacity = if float_precision() {
        fade::<Main24>(bits)
    } else {
        fade::<f64>(bits)
    };
    e.set_global(DECAL_FADE_012021C0, opacity);
    let alpha = x87_quiet_bits(e.mem.u32(property + 0x28));
    e.set_global(DECAL_ALPHA_012021C4, alpha);
    scene.apply(e, base, geometry);
}

// Typed from 00bcbf00
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    super::splatter::construct_two_pass(e, base, VTABLE);
    for offset in [0x84u32, 0x88, 0x8c] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u32(base + 0x68, 0xc);
    e.mem.set_u8(base + 0x24, 1);
    for offset in [0x84u32, 0x88, 0x8c] {
        clear_pointer(e, base + offset);
    }
    for index in 0..2u32 {
        clear_pass(e, base + 0x6c + 4 * index);
    }
    this
}

// Typed from 00bcc070
pub fn delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00bc_b210, destroy(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crt::FAMILY,
            0x00aa_1460,
            crt::ni_file::free_sized(e, crate::word_as(this), 0x90u32)
        );
    }
    this
}

// Typed from 00bcc0a0
pub fn create(e: &mut Engine) -> Ptr {
    for (slot, count) in DECLARATIONS.into_iter().zip([2, 4]) {
        let renderer = e.mem.u32(0x011f_9508);
        let declaration = typed_call!(
            FAMILY,
            0x00e7_6700,
            super::d3d_xenon_decl::xenon_shader_declaration_create(e, Ptr::new(renderer), count, 1)
        );
        assign_pointer(e, slot, declaration.addr());
    }
    for entry in [[0u32, 0, 0, 2, 0], [1, 3, 3, 2, 0]] {
        let declaration = e.global::<u32>(DECLARATIONS[0]);
        e.vcall(declaration, 0x8c, &entry);
    }
    let declaration = e.global::<u32>(DECLARATIONS[0]);
    e.vcall(declaration, 0xb4, &args![]);
    for entry in [
        [0u32, 0, 0, 2, 0],
        [1, 1, 1, 3, 0],
        [2, 2, 2, 4, 0],
        [3, 3, 3, 2, 0],
    ] {
        let declaration = e.global::<u32>(DECLARATIONS[1]);
        e.vcall(declaration, 0x8c, &entry);
    }
    let declaration = e.global::<u32>(DECLARATIONS[1]);
    e.vcall(declaration, 0xb4, &args![]);
    let block = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, 0x90u32));
    let shader = if block != 0 {
        typed_call!(FAMILY, 0x00bc_bf00, construct(e, Ptr::new(block))).addr()
    } else {
        0
    };
    e.vcall(shader, 0x4c, &args![]);
    typed_call!(FAMILY, 0x00bc_b4d0, load_shaders(e, Ptr::new(shader)));
    for word in [0x6cu32, 0x70] {
        e.call(0x00e8_04d0, &args![shader.wrapping_add(word)]);
    }
    e.vcall(shader, 0x13c, &args![]);
    e.vcall(shader, 0x11c, &args![]);
    let declaration = e.global::<u32>(DECLARATIONS[0]);
    e.vcall(shader, 0xc0, &args![declaration]);
    Ptr::new(shader)
}

// Typed from 00bcc2b0
pub fn create_constant_maps(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let empty = 0x0101_1584u32;
    if e.mem.u32(base + 0x30) == 0 {
        make_constant_map(e, base, 0x30, 2);
        add_constant_entry(
            e,
            base,
            0x30,
            [
                DECAL_OFFSET_010BB750,
                0x1000_0007,
                0,
                0xf,
                1,
                empty,
                0x10,
                4,
                DECAL_OFFSET,
                0,
            ],
        );
    }
    if e.mem.u32(base + 0x34) != 0 {
        return;
    }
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
    keep_entry(e, base, WORLD_VIEW_PROJ_TRANSPOSE_010A1E50, 0x84);
    let map = e.mem.u32(base + 0x34);
    e.vcall(
        map,
        0x68,
        &args![
            SKIN_WORLD_VIEW_PROJ_TRANSPOSE_010A1D20,
            0x2000_0009u32,
            1u32,
            empty,
            0u32,
            0u32,
            0u32,
            0u32
        ],
    );
    keep_entry(e, base, SKIN_WORLD_VIEW_PROJ_TRANSPOSE_010A1D20, 0x88);
    add_constant_entry(
        e,
        base,
        0x34,
        [
            BONE_MATRIX3_010A1CAC,
            0x2000_0009,
            0x12_0000,
            0x2c,
            0x36,
            0,
            0,
            0,
            0,
            0,
        ],
    );
    keep_entry(e, base, BONE_MATRIX3_010A1CAC, 0x8c);
    add_constant_entry(
        e,
        base,
        0x34,
        [
            DECAL_FADE_010BB744,
            0x1000_0007,
            0,
            0x1f,
            1,
            empty,
            0x10,
            4,
            DECAL_FADE_012021C0,
            0,
        ],
    );
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00bc_b180, select_pass(Ptr, u32)),
        entry!(0x00bc_b1d0, select_matrices(Ptr, u32) -> u32),
        entry!(0x00bc_b210, destroy(Ptr)),
        entry!(0x00bc_b450, rtti() -> Ptr),
        entry!(0x00bc_b460, bones(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00bc_b4d0, load_shaders(Ptr)),
        entry!(0x00bc_b7f0, load_passes(Ptr)),
        entry!(0x00bc_bc70, reload(Ptr) -> Ret),
        entry!(0x00bc_bc90, declaration(Ptr, Ptr, u32) -> u32),
        entry!(0x00bc_bcb0, bind(Ptr, Ptr) -> Ret),
        entry!(0x00bc_bce0, set_constants(Ptr, Ptr)),
        entry!(0x00bc_bf00, construct(Ptr) -> Ptr),
        entry!(0x00bc_c070, delete(Ptr, u32) -> Ptr),
        entry!(0x00bc_c0a0, create() -> Ptr),
        entry!(0x00bc_c2b0, create_constant_maps(Ptr)),
    ]
}
