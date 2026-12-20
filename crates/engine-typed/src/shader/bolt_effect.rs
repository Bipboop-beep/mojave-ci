//! BSShader: bolt effect.
use super::FAMILY;
use engine_core::prelude::*;

const VTABLE_010BA350: u32 = 0x010b_a350;

const FLOATS_01201F30: u32 = 0x0120_1f30;

const TEXTURE_01201F40: u32 = 0x0120_1f40;

const TEXTURE_01201F44: u32 = 0x0120_1f44;

const TEXTURE_01201F48: u32 = 0x0120_1f48;

const POINTER_01201F58: u32 = 0x0120_1f58;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const SCANLINES_PATH_01078990: u32 = 0x0107_8990;

const DISTORT_PATH_010B9F24: u32 = 0x010b_9f24;

const CONSTANT_011AE614: u32 = 0x011a_e614;

const CONSTANT_01201F2C: u32 = 0x0120_1f2c;

const CONSTANT_011AE618: u32 = 0x011a_e618;

const BOLT_VERTEX_SOURCE_010BA39C: u32 = 0x010b_a39c;

const BOLT_PIXEL_SOURCE_010BA37C: u32 = 0x010b_a37c;

const BOLT_VERTEX_NAME_010BA390: u32 = 0x010b_a390;

const BOLT_PIXEL_NAME_010BA370: u32 = 0x010b_a370;

const PROFILE_VS_1_1_010A93EC: u32 = 0x010a_93ec;

const BOLT_FRAME_BYTES: u32 = 0x2b4;

const BOLT_BUFFERS: ShaderBuffers = ShaderBuffers {
    name: 0xa8,
    path: 0x1ac,
};

const BOLT_VERTEX_BLOCK: ShaderSource = ShaderSource {
    offset: 0x5c,
    words: &[BOLT_VERTEX_SOURCE_010BA39C, 0, 0],
    cleared: 0x40,
};

const BOLT_PIXEL_BLOCK: ShaderSource = ShaderSource {
    offset: 0x10,
    words: &[BOLT_PIXEL_SOURCE_010BA37C, 0, 0],
    cleared: 0x40,
};

const SEGMENT_COUNT_01201F50: u32 = 0x0120_1f50;

const SHADER_MODEL_011F91C0: u32 = 0x011f_91c0;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const MAKE_PATH: u32 = 0x00be_0c00;

const COMPILE_VERTEX_SHADER: u32 = 0x00be_0fe0;

const COMPILE_PIXEL_SHADER: u32 = 0x00be_1750;

struct ShaderSource {
    offset: u32,
    words: &'static [u32],
    cleared: u32,
}

struct ShaderCompile {
    source: u32,
    output: u32,
    profile: u32,
    pixel: bool,
    slot: u32,
}

struct ShaderBuffers {
    name: u32,
    path: u32,
}

fn set_up_sources(e: &mut Engine, frame: u32, sources: &[ShaderSource]) {
    for source in sources {
        let block = frame + source.offset;
        for (index, word) in source.words.iter().enumerate() {
            e.mem
                .set_u32(block + 4 * u32::try_from(index).unwrap(), *word);
        }
        if source.cleared != 0 {
            let rest = block + 4 * u32::try_from(source.words.len()).unwrap();
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_61c0,
                crate::crt::mem::memset(e, crate::word_as(rest), 0, crate::word_as(source.cleared))
            );
        }
    }
}

fn compile_shader(
    e: &mut Engine,
    this: u32,
    frame: u32,
    buffers: &ShaderBuffers,
    step: &ShaderCompile,
) -> u32 {
    let block = frame + step.source;
    let file = e.mem.u32(block);
    let path = frame + buffers.path;
    let name = frame + buffers.name;
    e.call(MAKE_PATH, &args![file, path]);
    typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![name, 0x104u32, step.output]); words name, 0x104u32, step.output);
    let compile = if step.pixel {
        COMPILE_PIXEL_SHADER
    } else {
        COMPILE_VERTEX_SHADER
    };
    e.call(compile, &args![this, path, block + 4, step.profile, name])
        .u32()
}

fn compile_shaders(
    e: &mut Engine,
    this: u32,
    frame: u32,
    buffers: &ShaderBuffers,
    steps: &[ShaderCompile],
) {
    for step in steps {
        let shader = compile_shader(e, this, frame, buffers, step);
        super::bs_shader::assign_pointer(e, this + step.slot, shader);
    }
}

pub(super) fn destroy_texture(e: &mut Engine, base: u32, index: u32, local: u32) {
    let elements = e.mem.u32(base + 0x2c);
    if e.mem.u32(elements + 4 * index) != 0 {
        let texture = e.mem.u32(elements + 4 * index);
        if texture != 0 {
            typed_call!(
                crate::scene::FAMILY,
                0x00ba_3a00,
                crate::scene::frame::image_space_texture_destruct(e, crate::word_as(texture))
            );
            e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, texture]);
        }
        e.mem.set_u32(local, 0);
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3aa0,
            crate::scene::frame::texture_array_set_at(
                e,
                crate::word_as(base + 0x28),
                crate::word_as(index),
                crate::word_as(local)
            )
        );
    }
}

pub(super) fn delete_parameter(e: &mut Engine, base: u32, index: u32, local: u32) {
    let elements = e.mem.u32(base + 0x1c);
    if e.mem.u32(elements + 4 * index) != 0 {
        let parameter = e.mem.u32(elements + 4 * index);
        if parameter != 0 {
            e.vcall(parameter, 0, &args![1u32]);
        }
        e.mem.set_u32(local, 0);
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3aa0,
            crate::scene::frame::texture_array_set_at(
                e,
                crate::word_as(base + 0x18),
                crate::word_as(index),
                crate::word_as(local)
            )
        );
    }
}

pub(super) fn new_texture(e: &mut Engine, base: u32, index: u32, local: u32) {
    let texture = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x10u32])
        .u32();
    if texture != 0 {
        for offset in 0..3 {
            e.mem.set_u8(texture + offset, 0);
        }
        for offset in [4u32, 8, 0xc] {
            e.mem.set_u32(texture + offset, 0);
        }
    }
    e.mem.set_u32(local, texture);
    typed_call!(
        crate::scene::FAMILY,
        0x00ba_3aa0,
        crate::scene::frame::texture_array_set_at(
            e,
            crate::word_as(base + 0x28),
            crate::word_as(index),
            crate::word_as(local)
        )
    );
}

pub(super) fn texture_at(e: &Engine, base: u32, index: u32) -> u32 {
    let elements = e.mem.u32(base + 0x2c);
    e.mem.u32(elements + 4 * index)
}
// Typed from 00bc0360
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_010BA350);
    for pointer in [TEXTURE_01201F40, TEXTURE_01201F44, TEXTURE_01201F48] {
        super::bs_shader::clear_pointer(e, pointer);
    }
    e.with_stack(4, |e, local| {
        let local = local.addr();
        delete_parameter(e, base, 0, local);
        for index in [3u32, 4, 2] {
            destroy_texture(e, base, index, local);
        }
    });
    typed_call!(
        FAMILY,
        0x00ba_3d30,
        crate::shader::effect_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00bc0500
pub fn release_textures(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    super::bs_shader::clear_pointer(e, TEXTURE_01201F44);
    for index in 0..5 {
        let texture = texture_at(e, base, index);
        if texture != 0 {
            typed_call!(
                FAMILY,
                0x00ba_37f0,
                crate::shader::effect_texture::set_texture(e, crate::word_as(texture), 0)
            );
        }
    }
}

// Typed from 00bc0550
pub fn supply(e: &mut Engine, this: Ptr, _unused_0: u32) -> bool {
    let base = this.addr();
    for (index, shared) in [
        (3u32, TEXTURE_01201F40),
        (4, TEXTURE_01201F48),
        (2, TEXTURE_01201F44),
    ] {
        let value = e.global::<u32>(shared);
        let texture = texture_at(e, base, index);
        typed_call!(
            FAMILY,
            0x00ba_37f0,
            crate::shader::effect_texture::set_texture(
                e,
                crate::word_as(texture),
                crate::word_as(value)
            )
        );
    }
    let parameters = e.mem.u32(base + 0x1c);
    let parameter = e.mem.u32(parameters);
    let quiet = |e: &Engine, addr: u32| x87_quiet_bits(e.global::<u32>(addr));
    let words = [
        quiet(e, CONSTANT_011AE614),
        quiet(e, CONSTANT_01201F2C),
        quiet(e, CONSTANT_011AE618),
        0.0f32.to_bits(),
    ];
    typed_call!(
        FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(parameter),
            1,
            crate::word_as(words[0]),
            crate::word_as(words[1]),
            crate::word_as(words[2]),
            crate::word_as(words[3])
        )
    );
    let words = [0u32, 4, 8, 0xc].map(|offset| quiet(e, FLOATS_01201F30 + offset));
    typed_call!(
        FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(parameter),
            2,
            crate::word_as(words[0]),
            crate::word_as(words[1]),
            crate::word_as(words[2]),
            crate::word_as(words[3])
        )
    );
    false
}

// Typed from 00bc0600
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_4080,
        crate::shader::effect_passes::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, VTABLE_010BA350);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(e, crate::word_as(base + 0x28), 5)
    );
    e.mem.set_u8(base + 4, 0);
    for index in [0u32, 3, 1, 2] {
        e.set_global(FLOATS_01201F30 + 4 * index, 1.0f32);
    }
    this
}

// Typed from 00bc06c0
pub fn setup(e: &mut Engine, this: Ptr, owner: Ptr, _unused_2: u32) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_3f90,
        crate::shader::effect_passes::resize(e, crate::word_as(base), 1)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(e, crate::word_as(base + 0x28), 5)
    );
    typed_call!(FAMILY, 0x00b5_5840, crate::shader::manager::get_texture(e, crate::word_as(SCANLINES_PATH_01078990), crate::word_as(1u32), crate::word_as(TEXTURE_01201F40), crate::word_as(0u32), crate::word_as(0u32)); words SCANLINES_PATH_01078990, 1u32, TEXTURE_01201F40, 0u32, 0u32);
    let scanlines = e.global::<u32>(TEXTURE_01201F40);
    typed_call!(FAMILY, 0x00b5_5840, crate::shader::manager::get_texture(e, crate::word_as(DISTORT_PATH_010B9F24), crate::word_as(1u32), crate::word_as(TEXTURE_01201F48), crate::word_as(0u32), crate::word_as(0u32)); words DISTORT_PATH_010B9F24, 1u32, TEXTURE_01201F48, 0u32, 0u32);
    e.with_stack(8, |e, locals| {
        let first = locals.addr();
        let second = first + 4;
        let distort = e.global::<u32>(TEXTURE_01201F48);
        e.mem.set_u32(second, distort);
        new_texture(e, base, 3, first);
        let texture = texture_at(e, base, 3);
        typed_call!(
            FAMILY,
            0x00ba_37f0,
            crate::shader::effect_texture::set_texture(
                e,
                crate::word_as(texture),
                crate::word_as(scanlines)
            )
        );
        let texture = texture_at(e, base, 3);
        typed_call!(
            FAMILY,
            0x00ba_3760,
            crate::shader::misc::set_word_at_c(e, crate::word_as(texture), 3)
        );
        new_texture(e, base, 4, first);
        let distort = e.mem.u32(second);
        let texture = texture_at(e, base, 4);
        typed_call!(
            FAMILY,
            0x00ba_37f0,
            crate::shader::effect_texture::set_texture(
                e,
                crate::word_as(texture),
                crate::word_as(distort)
            )
        );
        new_texture(e, base, 2, second);
        let texture = texture_at(e, base, 2);
        typed_call!(
            FAMILY,
            0x00ba_37f0,
            crate::shader::effect_texture::set_texture(e, crate::word_as(texture), 0)
        );
    });
    let holder = e.mem.u32(owner.addr() + 8);
    let pointer = e.mem.u32(holder + 0x12c);
    let adjusted = if pointer != 0 {
        pointer.wrapping_sub(0x6c)
    } else {
        0
    };
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x88u32])
        .u32();
    let parameter = if block != 0 {
        typed_call!(
            FAMILY,
            0x00b8_a9e0,
            crate::shader::effect_parameters::construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    typed_call!(
        FAMILY,
        0x00b8_ab10,
        crate::shader::effect_parameters::init_map(e, crate::word_as(parameter), 0, 3)
    );
    e.mem.set_u32(parameter + 0x28, 1);
    let first = [CONSTANT_011AE614, CONSTANT_01201F2C, CONSTANT_011AE618]
        .map(|addr| x87_quiet_bits(e.global::<u32>(addr)));
    typed_call!(
        FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(parameter),
            1,
            crate::word_as(first[0]),
            crate::word_as(first[1]),
            crate::word_as(first[2]),
            crate::word_as(0.0f32)
        )
    );
    let second =
        [0u32, 1, 2, 3].map(|index| x87_quiet_bits(e.global::<u32>(FLOATS_01201F30 + 4 * index)));
    typed_call!(
        FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(parameter),
            2,
            crate::word_as(second[0]),
            crate::word_as(second[1]),
            crate::word_as(second[2]),
            crate::word_as(second[3])
        )
    );
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), parameter);
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3aa0,
            crate::scene::frame::texture_array_set_at(
                e,
                crate::word_as(base + 0x18),
                0,
                crate::word_as(local.addr())
            )
        );
    });
    typed_call!(
        FAMILY,
        0x00ba_3c00,
        crate::shader::effects::set_four_inputs(e, crate::word_as(base), 0, 1, 2, 3, 4, 0, 0, 0, 0)
    );
    let pointer = if adjusted != 0 {
        adjusted.wrapping_add(0x6c)
    } else {
        0
    };
    typed_call!(
        FAMILY,
        0x00ba_3c70,
        crate::shader::effects::set_effect_words(
            e,
            crate::word_as(base),
            0,
            crate::word_as(pointer),
            crate::word_as(parameter),
            0
        )
    );
}

// Typed from 00bc0940
pub fn clear_global(e: &mut Engine) {
    super::bs_shader::clear_pointer(e, POINTER_01201F58);
}

// Typed from 00bc0970
pub fn reset(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 0x28) != 0 {
        let object = e.mem.u32(base + 0x18c);
        e.vcall(object, 0xa0, &args![]);
        let object = e.mem.u32(base + 0x190);
        e.vcall(object, 0x88, &args![]);
    }
    typed_call!(
        FAMILY,
        0x00e8_14b0,
        crate::shader::d3d_render_state_group::d3d_shader_recreate_renderer_data(
            e,
            crate::word_as(base)
        )
    );
}

// Typed from 00bc09b0
pub fn compile(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(BOLT_FRAME_BYTES, |e, frame| {
        let frame = frame.addr();
        set_up_sources(e, frame, &[BOLT_VERTEX_BLOCK]);
        let vertex = ShaderCompile {
            source: BOLT_VERTEX_BLOCK.offset,
            output: BOLT_VERTEX_NAME_010BA390,
            profile: PROFILE_VS_1_1_010A93EC,
            pixel: false,
            slot: 0x18c,
        };
        compile_shaders(e, base, frame, &BOLT_BUFFERS, &[vertex]);
        let profile = typed_call!(FAMILY, 0x00b4_f380, crate::shader::manager::pixel_profile(e, crate::word_as(1u32)); words 1u32);
        set_up_sources(e, frame, &[BOLT_PIXEL_BLOCK]);
        let pixel = ShaderCompile {
            source: BOLT_PIXEL_BLOCK.offset,
            output: BOLT_PIXEL_NAME_010BA370,
            profile,
            pixel: true,
            slot: 0x190,
        };
        compile_shaders(e, base, frame, &BOLT_BUFFERS, &[pixel]);
    });
}

// Typed from 00bc0b40
pub fn segment_count(e: &mut Engine) -> u32 {
    let count = e.global::<u32>(SEGMENT_COUNT_01201F50);
    if count != 0 {
        return count;
    }
    let below = u32::from(e.global::<i32>(SHADER_MODEL_011F91C0) < 2);
    let count = (below.wrapping_sub(1) & 0xa0) + 0x4b;
    e.set_global(SEGMENT_COUNT_01201F50, count);
    count
}
