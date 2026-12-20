//! BSShader: tree programs.
use super::FAMILY;
use engine_core::prelude::*;

const RENDERER_011F9508: u32 = 0x011f_9508;

const DISTANT_TREE_VTABLE_010B9AA8: u32 = 0x010b_9aa8;

const INSTANCE_COUNT_012007B8: u32 = 0x0120_07b8;

const SHADER_MODEL_011F91C0: u32 = 0x011f_91c0;

const VERTEX_SOURCE_010B9A7C: u32 = 0x010b_9a7c;

const PIXEL_SOURCE_010B9A5C: u32 = 0x010b_9a5c;

const MACRO_DTTEST_010B9A9C: u32 = 0x010b_9a9c;

const MACRO_SILHOUETTE_010AEEA4: u32 = 0x010a_eea4;

const EMPTY_STRING_01011584: u32 = 0x0101_1584;

const OUTPUT_VSO_010B9A4C: u32 = 0x010b_9a4c;

const OUTPUT_PSO_010B9A3C: u32 = 0x010b_9a3c;

const OUTPUT_SILHOUETTE_PSO_010B9A2C: u32 = 0x010b_9a2c;

const PROFILE_VS_1_1_010A93EC: u32 = 0x010a_93ec;

const PROFILE_PS_2_A_010A93C4: u32 = 0x010a_93c4;

const LOAD_SHADERS_SOURCES: [ShaderSource; 3] = [
    ShaderSource {
        offset: 0xa8,
        words: &[
            VERTEX_SOURCE_010B9A7C,
            MACRO_DTTEST_010B9A9C,
            EMPTY_STRING_01011584,
            0,
        ],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x5c,
        words: &[
            PIXEL_SOURCE_010B9A5C,
            MACRO_DTTEST_010B9A9C,
            EMPTY_STRING_01011584,
            0,
        ],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x10,
        words: &[
            PIXEL_SOURCE_010B9A5C,
            MACRO_DTTEST_010B9A9C,
            EMPTY_STRING_01011584,
            MACRO_SILHOUETTE_010AEEA4,
            EMPTY_STRING_01011584,
            0,
        ],
        cleared: 0x34,
    },
];

const LOAD_SHADERS_BUFFERS: ShaderBuffers = ShaderBuffers {
    name: 0xf4,
    path: 0x1f8,
};

const LOAD_SHADERS_STEPS: [ShaderCompile; 3] = [
    ShaderCompile {
        source: 0xa8,
        output: OUTPUT_VSO_010B9A4C,
        profile: PROFILE_VS_1_1_010A93EC,
        pixel: false,
        slot: 0x74,
    },
    ShaderCompile {
        source: 0x5c,
        output: OUTPUT_PSO_010B9A3C,
        profile: PROFILE_PS_2_A_010A93C4,
        pixel: true,
        slot: 0x78,
    },
    ShaderCompile {
        source: 0x10,
        output: OUTPUT_SILHOUETTE_PSO_010B9A2C,
        profile: PROFILE_PS_2_A_010A93C4,
        pixel: true,
        slot: 0x7c,
    },
];

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const WORLD_VIEW_PROJ_TRANSPOSE_010A1E50: u32 = 0x010a_1e50;

const FOG_0103BFC8: u32 = 0x0103_bfc8;

const INSTANCES_010B9C18: u32 = 0x010b_9c18;

const DIFFUSE_LIGHT_DIRECTION_010B9C00: u32 = 0x010b_9c00;

const DIFFUSE_LIGHT_COLOR_010B9BEC: u32 = 0x010b_9bec;

const AMBIENT_COLOR_010B8FE4: u32 = 0x010b_8fe4;

const CURRENT_PASS_0126F74C: u32 = 0x0126_f74c;

const LEAF_TEXTURE_012007C4: u32 = 0x0120_07c4;

const FOG_KIND_011F91C4: u32 = 0x011f_91c4;

const MODE_011F91B8: u32 = 0x011f_91b8;

const FAR_010AD6E0: u32 = 0x010a_d6e0;

const WORDS_011A9BD0: u32 = 0x011a_9bd0;

const ACCUMULATOR_011F91E0: u32 = 0x011f_91e0;

const FALLBACK_011F4288: u32 = 0x011f_4288;

const HIDDEN_010B9BE8: u32 = 0x010b_9be8;

const DESTRUCT_00B79930: u32 = 0x00b7_9930;

const DESTRUCT_00B66F20: u32 = 0x00b6_6f20;

const MEMORY_MANAGER: u32 = 0x011f_6238;

use super::bs_shader::clear_pass as pass_pointer_clear;

use super::bs_shader::stage_release;

use super::render_targets::construct_pointer_array;

fn compile_shaders(
    e: &mut Engine,
    this: u32,
    frame: u32,
    buffers: &ShaderBuffers,
    steps: &[ShaderCompile],
) {
    for step in steps {
        let shader = super::shader_inline::compile_source(
            e,
            this,
            frame,
            buffers,
            frame + step.source,
            step.output,
            None,
            step.profile,
            step.pixel,
        );
        super::bs_shader::assign_pointer(e, this + step.slot, shader);
    }
}

use super::effect_passes::allocate_array;

const CONSTANT_EMPTY_NAME_01011584: u32 = 0x0101_1584;

use super::property::make_constant_map;

use super::property::add_constant_entry;

fn copy_default_words(e: &mut Engine, base: u32, offset: u32) {
    for index in 0..4u32 {
        let word = e.global::<u32>(WORDS_011A9BD0 + 4 * index);
        e.mem.set_u32(base + offset + 4 * index, word);
    }
}
// Typed from 00bb6030
pub fn max_instances(e: &mut Engine) -> u32 {
    let mut count = e.global::<u32>(INSTANCE_COUNT_012007B8);
    if count == 0 {
        count = if e.global::<i32>(SHADER_MODEL_011F91C0) < 2 {
            0x28
        } else {
            0x72
        };
        e.set_global(INSTANCE_COUNT_012007B8, count);
    }
    count
}

// Typed from 00bb6060
pub fn load(e: &mut Engine, this: Ptr) {
    e.with_stack(0x300, |e, frame| {
        set_up_sources(e, frame.addr(), &LOAD_SHADERS_SOURCES);
        compile_shaders(
            e,
            this.addr(),
            frame.addr(),
            &LOAD_SHADERS_BUFFERS,
            &LOAD_SHADERS_STEPS,
        );
    });
}

// Typed from 00bb62b0
pub fn select_pass(e: &mut Engine, this: Ptr, kind: u32) -> Ret {
    let base = this.addr();
    let pass_offset = match kind {
        0x236 => 0x6c,
        0x237 => 0x70,
        _ => {
            return Ret {
                eax: kind.wrapping_sub(0x237),
                ..Ret::default()
            }
        }
    };
    let pass = e.mem.u32(base + pass_offset);
    e.set_global(CURRENT_PASS_0126F74C, pass);
    let word = e.mem.u32(base + 0x80);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a5_f860,
        crate::dispatch::methods::interlocked_decrement_initialize(
            e,
            crate::word_as(base + 0x28),
            crate::word_as(word)
        )
    )
    .into_ret()
}

// Typed from 00bb6300
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, DISTANT_TREE_VTABLE_010B9AA8);
    for index in 0..2u32 {
        pass_pointer_clear(e, base + 0x6c + 4 * index);
    }
    super::bs_shader::clear_pointer(e, base + 0x74);
    for index in 0..2u32 {
        super::bs_shader::clear_pointer(e, base + 0x78 + 4 * index);
    }
    let instances = e.mem.u32(base + 0xa8);
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, instances]);
    super::bs_shader::clear_pointer(e, base + 0x80);
    let held = e.mem.u32(base + 0x80);
    if held != 0 {
        super::bs_shader::release_reference(e, held);
    }
    for (offset, count, destructor) in [
        (0x78u32, 2u32, DESTRUCT_00B66F20),
        (0x74, 1, DESTRUCT_00B66F20),
        (0x6c, 2, DESTRUCT_00B79930),
    ] {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_5fce,
            crate::crt::runtime::eh_vector_destructor_iterator(
                e,
                crate::word_as(base + offset),
                4,
                crate::word_as(count),
                crate::word_as(destructor)
            )
        );
    }
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_0f10,
        crate::shader::shader_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00bb64a0
pub fn load_passes(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    e.with_stack(4, |e, local| {
        let local = local.addr();
        let add_stage = |e: &mut Engine, slot: u32| {
            typed_call!(
                FAMILY,
                0x00e7_edf0,
                crate::shader::d3d_shader_declaration::create_new_stage(e, crate::word_as(local))
            );
            let stage = e.mem.u32(local);
            engine_core::typed_call!(crate::shader::FAMILY, 0x00be_0cf0, crate::shader::shader_base::setup_stage(e, crate::word_as(stage), 0, 3, 2, crate::word_as(1u32)); words stage, 0u32, 3u32, 2u32, 1u32);
            let stage = e.mem.u32(local);
            typed_call!(
                FAMILY,
                0x00e7_def0,
                crate::shader::state::set_filter_mode(e, crate::word_as(stage), 1)
            );
            let pass = e.mem.u32(slot);
            let stage = e.mem.u32(local);
            let position = e.mem.u32(pass + 0x14);
            typed_call!(
                FAMILY,
                0x00e8_02b0,
                crate::shader::d3d_pass::set_stage(
                    e,
                    crate::word_as(pass),
                    crate::word_as(position),
                    crate::word_as(stage)
                )
            );
        };
        let shaders = |e: &mut Engine, slot: u32, vertex: u32, pixel: u32| {
            let pass = e.mem.u32(slot);
            let shader = e.mem.u32(base + vertex);
            super::bs_shader::assign_pointer(e, pass + 0x5c, shader);
            let pass = e.mem.u32(slot);
            let shader = e.mem.u32(base + pixel);
            super::bs_shader::assign_pointer(e, pass + 0x44, shader);
        };
        let first = base + 0x6c;
        engine_core::typed_call!(crate::shader::FAMILY, 0x00e8_04d0, crate::shader::decal_passes::new_pass(e, crate::word_as(first)));
        add_stage(e, first);
        shaders(e, first, 0x74, 0x78);
        let second = base + 0x70;
        engine_core::typed_call!(crate::shader::FAMILY, 0x00e8_04d0, crate::shader::decal_passes::new_pass(e, crate::word_as(second)));
        let stage = e.mem.u32(local);
        if stage != 0 {
            stage_release(e, stage);
            e.mem.set_u32(local, 0);
        }
        add_stage(e, second);
        shaders(e, second, 0x74, 0x7c);
        let stage = e.mem.u32(local);
        stage_release(e, stage);
    });
    true
}

// Typed from 00bb66b0
pub fn reload(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(FAMILY, 0x00bb_6060, load(e, this));
    typed_call!(FAMILY, 0x00bb_64a0, load_passes(e, this))
}

// Typed from 00bb66c0
pub fn set_constants(e: &mut Engine, _this: Ptr, _unused_0: u32) {
    let texture = e.global::<u32>(LEAF_TEXTURE_012007C4);
    if texture == 0 {
        return;
    }
    let pass = e.global::<u32>(CURRENT_PASS_0126F74C);
    let stage = e.mem.u32(e.mem.u32(pass + 0x24));
    e.mem.set_u32(stage + 8, texture);
    typed_call!(
        FAMILY,
        0x00e7_de90,
        crate::shader::state::set_address_modes(e, crate::word_as(stage), 0)
    );
    typed_call!(
        FAMILY,
        0x00e7_def0,
        crate::shader::state::set_filter_mode(e, crate::word_as(stage), 5)
    );
    typed_call!(crate::render::FAMILY, 0x00e7_eb00, crate::render::stage::bind(e, crate::word_as(stage), crate::word_as(0u32)); words stage, 0u32);
}

// Typed from 00bb6700
pub fn fade(e: &mut Engine, this: Ptr, _unused_0: u32) {
    let base = this.addr();
    let kind = u32::from(e.global::<u8>(FOG_KIND_011F91C4));
    let fog = typed_call!(
        crate::draw::FAMILY,
        0x00b5_5520,
        crate::draw::passes::fog_property(e, crate::word_as(kind))
    );
    if fog != 0 {
        let start_bits = x87_quiet_bits(e.mem.u32(fog + 0x2c));
        let colour = [0x20u32, 0x24, 0x28].map(|offset| e.mem.u32(fog + offset));
        let end_bits = x87_quiet_bits(e.mem.u32(fog + 0x30));
        let power_bits = x87_quiet_bits(e.mem.u32(fog + 0x60));
        let start = x87_load32(start_bits);
        let end = x87_load32(end_bits);
        if end == 0.0 && start == 0.0 {
            let far = x87_quiet_bits(e.global::<u32>(FAR_010AD6E0));
            e.mem.set_u32(base + 0x84, far);
            e.mem.set_u32(base + 0x88, x87_store32(0.0));
            e.mem.set_u32(base + 0x8c, power_bits);
            e.mem.set_u32(base + 0x90, x87_store32(0.0));
            copy_default_words(e, base, 0x94);
        } else {
            e.mem.set_u32(base + 0x84, x87_store32(end));
            e.mem.set_u32(base + 0x88, x87_store32(x87_sub(end, start)));
            e.mem.set_u32(base + 0x8c, power_bits);
            e.mem.set_u32(base + 0x90, x87_store32(0.0));
            for (index, word) in colour.iter().enumerate() {
                e.mem.set_u32(
                    base + 0x94 + 4 * u32::try_from(index).unwrap(),
                    x87_quiet_bits(*word),
                );
            }
            e.mem.set_u32(base + 0xa0, x87_store32(1.0));
        }
    }
    if e.global::<u32>(MODE_011F91B8) == 0xf {
        let object = typed_call!(
            crate::dispatch::FAMILY,
            0x00b4_f5d0,
            crate::dispatch::fields::second_accumulator(e)
        );
        for index in 0..4u32 {
            let word = e.mem.u32(object + 0x154 + 4 * index);
            e.mem.set_u32(base + 0xac + 4 * index, word);
        }
        copy_default_words(e, base, 0xcc);
        copy_default_words(e, base, 0xbc);
        return;
    }
    let accumulator = typed_call!(
        crate::render::FAMILY,
        0x00b4_f5c0,
        crate::render::passes::shader_accumulator(e)
    );
    let inner = e.mem.u32(e.mem.u32(accumulator + 0x194) + 0xe0);
    let light = e.mem.u32(inner + 0xf8);
    if light == 0 {
        return;
    }
    let direction = e.with_stack(0xc, |e, point| {
        for index in 0..3u32 {
            let word = e.mem.u32(light + 0xf0 + 4 * index);
            e.mem.set_u32(point.addr() + 4 * index, word);
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, crate::word_as(point))
        );
        [0u32, 4, 8].map(|offset| e.mem.u32(point.addr() + offset))
    });
    let one = x87_store32(1.0);
    for (index, offset) in [0xc8u32, 0xcc, 0xd0].iter().enumerate() {
        let word = x87_quiet_bits(e.mem.u32(light + offset));
        e.mem
            .set_u32(base + 0xac + 4 * u32::try_from(index).unwrap(), word);
    }
    e.mem.set_u32(base + 0xb8, one);
    for (index, offset) in [0xd4u32, 0xd8, 0xdc].iter().enumerate() {
        let word = x87_quiet_bits(e.mem.u32(light + offset));
        e.mem
            .set_u32(base + 0xcc + 4 * u32::try_from(index).unwrap(), word);
    }
    e.mem.set_u32(base + 0xd8, one);
    for (index, word) in direction.iter().enumerate() {
        let negated = x87_store32(-x87_load32(*word));
        e.mem
            .set_u32(base + 0xbc + 4 * u32::try_from(index).unwrap(), negated);
    }
    e.mem.set_u32(base + 0xc8, one);
}

// Typed from 00bb6a80
pub fn setup_geometry(e: &mut Engine, this: Ptr, geometry: Ptr) {
    let base = this.addr();
    let accumulator = e.mem.u32(e.global::<u32>(ACCUMULATOR_011F91E0));
    let mut object = e.mem.u32(accumulator + 0x20);
    let space = accumulator + 0x68;
    if object == 0 {
        object = FALLBACK_011F4288;
    }
    let word_34 = e.mem.u32(e.mem.u32(accumulator + 0xb8) + 0x34);
    let word_bc = e.mem.u32(accumulator + 0xbc);
    e.vcall(base, 0x13c, &args![geometry]);
    let member = e.mem.u32(base + 0x18);
    typed_call!(FAMILY, 0x00e6_fbb0, crate::shader::accumulator::set_world_transform(e, crate::word_as(member), crate::word_as(space), crate::word_as(0u32)); words member, space, 0u32);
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
                space,
                object,
                0u32,
                1u32
            ],
        );
    }
}

// Typed from 00bb6b60
pub fn choose_pass(e: &mut Engine, _this: Ptr, geometry: Ptr) {
    let property = e.mem.u32(geometry.addr() + 0xc);
    if property != 0 && e.mem.u32(property + 0x24) & 0x1_0000 != 0 {
        typed_call!(FAMILY, 0x00b9_8480, crate::shader::state::set_fill_mode(e, crate::word_as(0u32), 0); words 0u32, 0u32);
    }
}

// Typed from 00bb6b90
pub fn copy_instances(e: &mut Engine, this: Ptr, geometry: Ptr) {
    let base = this.addr();
    let property = e.mem.u32(geometry.addr() + 0xc);
    let used = e.mem.u32(property + 0x60);
    let records = e.mem.u32(property + 0x64);
    let block = e.mem.u32(base + 0xa8);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(
            e,
            crate::word_as(block),
            crate::word_as(records),
            crate::word_as(used << 5)
        )
    );
    let count = typed_call!(FAMILY, 0x00bb_6030, max_instances(e));
    if used < count {
        let hidden = x87_quiet_bits(e.global::<u32>(HIDDEN_010B9BE8));
        let mut offset = used << 5;
        for _ in 0..count - used {
            let block = e.mem.u32(base + 0xa8);
            e.mem.set_u32(block.wrapping_add(offset), 0);
            e.mem.set_u32(block.wrapping_add(offset + 4), 0);
            e.mem.set_u32(block.wrapping_add(offset + 8), hidden);
            e.mem.set_u32(block.wrapping_add(offset + 0xc), 0);
            offset = offset.wrapping_add(0x20);
        }
    }
}

// Typed from 00bb6c30
pub fn construct(e: &mut Engine, this: Ptr, declaration: Ptr) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_2200,
        crate::shader::shader_base::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, DISTANT_TREE_VTABLE_010B9AA8);
    construct_pointer_array(e, base + 0x6c, 2, DESTRUCT_00B79930);
    construct_pointer_array(e, base + 0x74, 1, DESTRUCT_00B66F20);
    construct_pointer_array(e, base + 0x78, 2, DESTRUCT_00B66F20);
    e.mem.set_u32(base + 0x80, 0);
    for offset in (0x84u32..=0xa0).step_by(4) {
        e.mem.set_f32(base + offset, 0.0);
    }
    for offset in (0xacu32..=0xf8).step_by(4) {
        e.mem.set_f32(base + offset, 0.0);
    }
    e.mem.set_u32(base + 0x68, 0x19);
    super::bs_shader::assign_pointer(e, base + 0x80, declaration.addr());
    if e.global::<u32>(INSTANCE_COUNT_012007B8) == 0 {
        let count = if e.global::<i32>(SHADER_MODEL_011F91C0) < 2 {
            0x28
        } else {
            0x72
        };
        e.set_global::<u32>(INSTANCE_COUNT_012007B8, count);
    }
    let count = e.global::<u32>(INSTANCE_COUNT_012007B8);
    let elements = allocate_array(e, count, 0x20);
    e.mem.set_u32(base + 0xa8, elements);
    this
}

// Typed from 00bb6e30
pub fn create(e: &mut Engine) -> Ptr {
    let renderer = e.global::<u32>(RENDERER_011F9508);
    let declaration = typed_call!(
        FAMILY,
        0x00e7_6700,
        crate::shader::d3d_xenon_decl::xenon_shader_declaration_create(
            e,
            crate::word_as(renderer),
            4,
            1
        )
    )
    .addr();
    for entry in [[0u32, 0, 0, 2, 0], [1, 1, 5, 1, 0], [2, 2, 3, 2, 0]] {
        e.vcall(declaration, 0x8c, &entry);
    }
    e.vcall(
        declaration,
        0x94,
        &args![0u32, 3u32, 3u32, 0x8000_0000u32, 0u32, 5u32, 1u32, 0u32],
    );
    e.vcall(declaration, 0xb4, &args![]);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xfc)
    );
    let shader = if block != 0 {
        typed_call!(
            FAMILY,
            0x00bb_6c30,
            crate::shader::tree_programs::construct(
                e,
                crate::word_as(block),
                crate::word_as(declaration)
            )
        )
        .addr()
    } else {
        0
    };
    e.vcall(shader, 0x4c, &args![]);
    typed_call!(
        FAMILY,
        0x00bb_6060,
        crate::shader::tree_programs::load(e, crate::word_as(shader))
    );
    typed_call!(
        FAMILY,
        0x00bb_64a0,
        crate::shader::tree_programs::load_passes(e, crate::word_as(shader))
    );
    e.vcall(shader, 0x11c, &args![]);
    e.vcall(shader, 0xc0, &args![declaration]);
    Ptr::new(shader)
}

// Typed from 00bb6f40
pub fn create_maps(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let empty = CONSTANT_EMPTY_NAME_01011584;
    if e.mem.u32(base + 0x30) == 0 {
        make_constant_map(e, base, 0x30, 2);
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
    add_constant_entry(
        e,
        base,
        0x34,
        [
            FOG_0103BFC8,
            0x1000_0009,
            0,
            4,
            2,
            empty,
            0x20,
            4,
            base + 0x84,
            0,
        ],
    );
    let instances = e.mem.u32(base + 0xa8);
    let count = e.global::<u32>(INSTANCE_COUNT_012007B8);
    add_constant_entry(
        e,
        base,
        0x34,
        [
            INSTANCES_010B9C18,
            0x1000_0009,
            0,
            9,
            count.wrapping_add(count),
            empty,
            count << 5,
            4,
            instances,
            0,
        ],
    );
    for (name, register, offset) in [
        (DIFFUSE_LIGHT_DIRECTION_010B9C00, 6u32, 0xbcu32),
        (DIFFUSE_LIGHT_COLOR_010B9BEC, 7, 0xcc),
        (AMBIENT_COLOR_010B8FE4, 8, 0xac),
    ] {
        add_constant_entry(
            e,
            base,
            0x34,
            [
                name,
                0x1000_0007,
                0,
                register,
                1,
                empty,
                0x10,
                4,
                base + offset,
                0,
            ],
        );
    }
}

use super::shader_inline::{set_up_sources, ShaderBuffers, ShaderSource};

use super::shader_inline::ShaderCompile;
