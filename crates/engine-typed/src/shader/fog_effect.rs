//! BSShader: fog effect.
use super::bolt_effect::{delete_parameter, destroy_texture, new_texture, texture_at};
use super::FAMILY;
use engine_core::prelude::*;

const VTABLE_010B9F04: u32 = 0x010b_9f04;

const VTABLE_010B9F58: u32 = 0x010b_9f58;

const WORDS_011A9BE0: u32 = 0x011a_9be0;

const WORDS_01200800: u32 = 0x0120_0800;

const VTABLE_010B9E38: u32 = 0x010b_9e38;

const TEXTURE_01200810: u32 = 0x0120_0810;

const TEXTURE_01200814: u32 = 0x0120_0814;

const TEXTURE_01200818: u32 = 0x0120_0818;

const TEXTURE_0120083C: u32 = 0x0120_083c;

const TEXTURE_01200840: u32 = 0x0120_0840;

const SCANLINES_PATH_01078990: u32 = 0x0107_8990;

const DISTORT_PATH_010B9F24: u32 = 0x010b_9f24;

const TWO_TO_32_01099378: u32 = 0x0109_9378;

const CONSTANT_011AE5EC: u32 = 0x011a_e5ec;

const CONSTANT_012007E8: u32 = 0x0120_07e8;

const CONSTANT_011AE5F4: u32 = 0x011a_e5f4;

const CONSTANT_011AE5F0: u32 = 0x011a_e5f0;

const CONSTANT_012007F0: u32 = 0x0120_07f0;

const CONSTANT_012007F4: u32 = 0x0120_07f4;

const CONSTANT_011AE5F8: u32 = 0x011a_e5f8;

const FLAG_012007F8: u32 = 0x0120_07f8;

const SCALE_011AE5E8: u32 = 0x011a_e5e8;

const CONSTANT_011AE600: u32 = 0x011a_e600;

const CONSTANT_0120081C: u32 = 0x0120_081c;

const CONSTANT_01200820: u32 = 0x0120_0820;

const CONSTANT_011AE604: u32 = 0x011a_e604;

const CONSTANT_01200824: u32 = 0x0120_0824;

const CONSTANT_01200828: u32 = 0x0120_0828;

const CONSTANT_011AE608: u32 = 0x011a_e608;

const CONSTANT_0120082C: u32 = 0x0120_082c;

const CONSTANT_01200830: u32 = 0x0120_0830;

const CONSTANT_01200834: u32 = 0x0120_0834;

const PASSES_01200EC0: u32 = 0x0120_0ec0;

const CALL_00C072C0: u32 = 0x00c0_72c0;

const FOG_RTTI_012007E0: u32 = 0x0120_07e0;

const LABEL_010B9EE0: u32 = 0x010b_9ee0;

const LABEL_010B9ECC: u32 = 0x010b_9ecc;

const CONSTANT_011AE5FC: u32 = 0x011a_e5fc;

const PARAMETER_VALUE_012007EC: u32 = 0x0120_07ec;

const PASS_012007FC: u32 = 0x0120_07fc;

const MANAGER_CALL_00C072C0: u32 = 0x00c0_72c0;

const OBJECTS_01200DD8: u32 = 0x0120_0dd8;

const OBJECTS_01200C48: u32 = 0x0120_0c48;

const OBJECTS_01200D10: u32 = 0x0120_0d10;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const NEW_PASS_00E804D0: u32 = 0x00e8_04d0;

fn inverse_dimension(e: &mut Engine, object: u32, slot: u32) -> f64 {
    let value = e.vcall(object, slot, &args![]).u32();
    let mut loaded = f64::from(value.cast_signed());
    if (value.cast_signed()) < 0 {
        loaded = x87_add(loaded, x87_m32(e.global::<u32>(TWO_TO_32_01099378)));
    }
    x87_div(1.0, loaded)
}

fn new_parameter(e: &mut Engine) -> u32 {
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x88u32])
        .u32();
    if block != 0 {
        typed_call!(
            FAMILY,
            0x00b8_a9e0,
            crate::shader::effect_parameters::construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    }
}

fn set_pixel_constant(e: &mut Engine, parameter: u32, index: u32, words: [u32; 4]) {
    typed_call!(
        FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(parameter),
            crate::word_as(index),
            crate::word_as(words[0]),
            crate::word_as(words[1]),
            crate::word_as(words[2]),
            crate::word_as(words[3])
        )
    );
}

fn float_global(e: &Engine, addr: u32) -> u32 {
    x87_quiet_bits(e.global::<u32>(addr))
}

fn effect_constants(e: &mut Engine, parameter: u32) -> u32 {
    let words = [float_global(e, CONSTANT_011AE600), 0, 0, 0];
    set_pixel_constant(e, parameter, 1, words);
    let words = [
        float_global(e, CONSTANT_0120081C),
        float_global(e, CONSTANT_01200820),
        float_global(e, CONSTANT_011AE604),
        0,
    ];
    set_pixel_constant(e, parameter, 2, words);
    let words = [
        float_global(e, CONSTANT_01200824),
        float_global(e, CONSTANT_01200828),
        float_global(e, CONSTANT_011AE608),
        0,
    ];
    set_pixel_constant(e, parameter, 3, words);
    let words = [
        float_global(e, CONSTANT_0120082C),
        float_global(e, CONSTANT_01200830),
        float_global(e, CONSTANT_01200834),
        1.0f32.to_bits(),
    ];
    typed_call!(FAMILY, 0x00b8_a790, crate::shader::effect_parameters::set_pixel(e, crate::word_as(parameter), 4, crate::word_as(words[0]), crate::word_as(words[1]), crate::word_as(words[2]), crate::word_as(words[3])); registers parameter, 4u32, words[0], words[1], words[2], words[3])
    .u32()
}
// Typed from 00bb8250
pub fn delete_property(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE_010B9E38);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_c240,
        crate::nimain::object_net::destruct(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), 0x64)
        );
    }
    this
}

// Typed from 00bb8280
pub fn clone_property(e: &mut Engine, this: Ptr, word: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x64)
    );
    let made = if block != 0 {
        typed_call!(
            FAMILY,
            0x00bb_8180,
            crate::shader::fog_property::construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_9e00,
        crate::nimain::fog_property::copy_members(
            e,
            crate::word_as(this),
            crate::word_as(made),
            crate::word_as(word)
        )
    );
    made
}

// Typed from 00bb8300
pub fn viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let base = this.addr();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_a2a0,
        crate::nimain::fog_property::get_viewer_strings(
            e,
            crate::word_as(base),
            crate::word_as(strings)
        )
    );
    let rtti = e.global::<u32>(FOG_RTTI_012007E0);
    let string = typed_call!(
        crate::nimain::FAMILY,
        0x00a7_d330,
        crate::nimain::viewer_strings::class_name(e, crate::word_as(rtti))
    )
    .addr();
    super::property::add_viewer_string(e, strings, string);
    for (offset, label) in [(0x2cu32, LABEL_010B9EE0), (0x30, LABEL_010B9ECC)] {
        let value = x87_quiet_bits(e.mem.u32(base + offset));
        let string = typed_call!(
            crate::nimain::FAMILY,
            0x00a7_d550,
            crate::nimain::viewer_strings::f32_value(
                e,
                crate::word_as(label),
                crate::word_as(value)
            )
        )
        .addr();
        super::property::add_viewer_string(e, strings, string);
    }
}

// Typed from 00bb83d0
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_010B9F04);
    for pointer in [TEXTURE_01200810, TEXTURE_01200814, TEXTURE_01200818] {
        super::bs_shader::clear_pointer(e, pointer);
    }
    e.with_stack(4, |e, local| {
        let local = local.addr();
        for index in [0u32, 1] {
            delete_parameter(e, base, index, local);
        }
        for index in [3u32, 4, 2] {
            destroy_texture(e, base, index, local);
        }
    });
    typed_call!(
        crate::shader::FAMILY,
        0x00ba_3d30,
        crate::shader::effect_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00bb8590
pub fn release_textures(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    super::bs_shader::clear_pointer(e, TEXTURE_01200818);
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

// Typed from 00bb85e0
pub fn supply(e: &mut Engine, this: Ptr, _unused_0: u32) -> bool {
    let base = this.addr();
    let value = e.global::<u32>(TEXTURE_01200810);
    let texture = texture_at(e, base, 3);
    typed_call!(
        FAMILY,
        0x00ba_37f0,
        crate::shader::effect_texture::set_texture(
            e,
            crate::word_as(texture),
            crate::word_as(value)
        )
    );
    let value = e.global::<u32>(TEXTURE_01200814);
    let texture = texture_at(e, base, 4);
    typed_call!(
        FAMILY,
        0x00ba_37f0,
        crate::shader::effect_texture::set_texture(
            e,
            crate::word_as(texture),
            crate::word_as(value)
        )
    );
    let shared = e.global::<u32>(TEXTURE_01200818);
    let value = if shared != 0 {
        shared
    } else {
        let texture = texture_at(e, base, 1);
        typed_call!(
            FAMILY,
            0x00ba_3780,
            crate::shader::effect_texture::texture(e, crate::word_as(texture))
        )
    };
    let texture = texture_at(e, base, 2);
    typed_call!(
        FAMILY,
        0x00ba_37f0,
        crate::shader::effect_texture::set_texture(
            e,
            crate::word_as(texture),
            crate::word_as(value)
        )
    );
    let mut width = 0.0f32.to_bits();
    let mut height = 0.0f32.to_bits();
    let second = texture_at(e, base, 2);
    if second != 0 {
        let object = typed_call!(
            FAMILY,
            0x00ba_3780,
            crate::shader::effect_texture::texture(e, crate::word_as(second))
        );
        let inverse = inverse_dimension(e, object, 0x94);
        let scale = e.global::<u32>(SCALE_011AE5E8);
        width = x87_store32(x87_mul(inverse, x87_m32(scale)));
        let inverse = inverse_dimension(e, object, 0x98);
        let scale = e.global::<u32>(SCALE_011AE5E8);
        height = x87_store32(x87_mul(inverse, x87_m32(scale)));
    }
    let first_words = [
        float_global(e, CONSTANT_011AE5EC),
        float_global(e, CONSTANT_012007E8),
        float_global(e, CONSTANT_011AE5F4),
        float_global(e, CONSTANT_011AE5F0),
    ];
    let parameters = e.mem.u32(base + 0x1c);
    let second_pass = e.global::<u32>(PASS_012007FC) != 0;
    let parameter = e.mem.u32(parameters + if second_pass { 4 } else { 0 });
    set_pixel_constant(e, parameter, 0, first_words);
    let flag = if e.global::<u8>(FLAG_012007F8) != 0 {
        1.0f32
    } else {
        0.0
    };
    let words = [
        float_global(e, CONSTANT_012007F0),
        float_global(e, CONSTANT_012007F4),
        float_global(e, CONSTANT_011AE5F8),
        flag.to_bits(),
    ];
    set_pixel_constant(e, parameter, 1, words);
    let words = [0u32, 4, 8, 0xc].map(|offset| float_global(e, WORDS_01200800 + offset));
    set_pixel_constant(e, parameter, 2, words);
    set_pixel_constant(
        e,
        parameter,
        3,
        [x87_quiet_bits(width), x87_quiet_bits(height), 0, 0],
    );
    if second_pass {
        let words = [float_global(e, CONSTANT_011AE5FC), 0, 0, 0];
        set_pixel_constant(e, parameter, 4, words);
    }
    let word = e.global::<u32>(PARAMETER_VALUE_012007EC);
    e.mem.set_u32(parameter + 0x28, word);
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(base + 0x32)) {
        let texture = texture_at(e, base, index);
        typed_call!(
            crate::draw::FAMILY,
            0x00d4_7a40,
            crate::draw::packet::set_camera(e, crate::word_as(texture), 1)
        );
        index += 1;
    }
    false
}

// Typed from 00bb8890
pub fn render(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32, fourth: u32) {
    let base = this.addr();
    e.vcall(base, 0x10, &args![third]);
    let index = e.global::<u32>(PASS_012007FC);
    let parameters = e.mem.u32(base + 0x1c);
    let parameter = e.mem.u32(parameters.wrapping_add(index.wrapping_mul(4)));
    typed_call!(
        FAMILY,
        0x00ba_3e30,
        crate::shader::effect_passes::supply_inputs(e, crate::word_as(base), crate::word_as(index))
    );
    e.vcall(base, 0x1c, &args![parameter]);
    let objects = e.mem.u32(base + 0xc);
    let object = if e.global::<u32>(PASS_012007FC) == 1 {
        e.mem.u32(objects + 4)
    } else {
        e.mem.u32(objects)
    };
    e.vcall(object, 4, &args![first, second, parameter, fourth]);
    e.vcall(base, 0x14, &args![]);
}

// Typed from 00bb8900
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_4080,
        crate::shader::effect_passes::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, VTABLE_010B9F04);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(e, crate::word_as(base + 0x28), 5)
    );
    e.mem.set_u8(base + 4, 0);
    let words: Vec<u32> = (0..4u32)
        .map(|index| e.global::<u32>(WORDS_011A9BE0 + 4 * index))
        .collect();
    for index in [0usize, 3, 1, 2] {
        e.set_global(
            WORDS_01200800 + 4 * u32::try_from(index).unwrap(),
            words[index],
        );
    }
    this
}

// Typed from 00bb89b0
pub fn setup(e: &mut Engine, this: Ptr, owner: Ptr, _unused_2: u32) {
    let base = this.addr();
    e.mem.set_u8(base + 4, 0);
    typed_call!(
        FAMILY,
        0x00ba_3f90,
        crate::shader::effect_passes::resize(e, crate::word_as(base), 2)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(e, crate::word_as(base + 0x28), 5)
    );
    typed_call!(FAMILY, 0x00b5_5840, crate::shader::manager::get_texture(e, crate::word_as(SCANLINES_PATH_01078990), crate::word_as(1u32), crate::word_as(TEXTURE_01200810), crate::word_as(0u32), crate::word_as(0u32)); words SCANLINES_PATH_01078990, 1u32, TEXTURE_01200810, 0u32, 0u32);
    let scanlines = e.global::<u32>(TEXTURE_01200810);
    typed_call!(FAMILY, 0x00b5_5840, crate::shader::manager::get_texture(e, crate::word_as(DISTORT_PATH_010B9F24), crate::word_as(1u32), crate::word_as(TEXTURE_01200814), crate::word_as(0u32), crate::word_as(0u32)); words DISTORT_PATH_010B9F24, 1u32, TEXTURE_01200814, 0u32, 0u32);
    let distort = e.global::<u32>(TEXTURE_01200814);
    e.with_stack(4, |e, local| {
        let local = local.addr();
        new_texture(e, base, 3, local);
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
        new_texture(e, base, 4, local);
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
        let texture = texture_at(e, base, 4);
        typed_call!(
            FAMILY,
            0x00ba_3760,
            crate::shader::misc::set_word_at_c(e, crate::word_as(texture), 0)
        );
        new_texture(e, base, 2, local);
        let texture = texture_at(e, base, 2);
        typed_call!(
            FAMILY,
            0x00ba_3760,
            crate::shader::misc::set_word_at_c(e, crate::word_as(texture), 0)
        );
        let texture = texture_at(e, base, 2);
        typed_call!(
            FAMILY,
            0x00ba_37f0,
            crate::shader::effect_texture::set_texture(e, crate::word_as(texture), 0)
        );
    });
    super::bs_shader::clear_pointer(e, TEXTURE_01200818);
    let mut width = 0.0f32.to_bits();
    let mut height = 0.0f32.to_bits();
    let first = texture_at(e, base, 0);
    if first != 0 {
        let object = typed_call!(
            FAMILY,
            0x00ba_3780,
            crate::shader::effect_texture::texture(e, crate::word_as(first))
        );
        let scale = e.global::<u32>(SCALE_011AE5E8);
        let inverse = inverse_dimension(e, object, 0x94);
        width = x87_store32(x87_mul(inverse, x87_m32(scale)));
        let scale = e.global::<u32>(SCALE_011AE5E8);
        let inverse = inverse_dimension(e, object, 0x98);
        height = x87_store32(x87_mul(inverse, x87_m32(scale)));
    }
    let mut parameters = [0u32; 2];
    for (which, registers) in [(0usize, 4u32), (1, 5)] {
        let parameter = new_parameter(e);
        parameters[which] = parameter;
        typed_call!(
            FAMILY,
            0x00b8_ab10,
            crate::shader::effect_parameters::init_map(
                e,
                crate::word_as(parameter),
                0,
                crate::word_as(registers)
            )
        );
        e.mem.set_u8(parameter + 0x55, 1);
        e.mem.set_u8(parameter + 0x56, 1);
        let words = [
            float_global(e, CONSTANT_011AE5EC),
            float_global(e, CONSTANT_012007E8),
            float_global(e, CONSTANT_011AE5F4),
            float_global(e, CONSTANT_011AE5F0),
        ];
        set_pixel_constant(e, parameter, 0, words);
        let flag = if e.global::<u8>(FLAG_012007F8) != 0 {
            1.0f32
        } else {
            0.0
        };
        let words = [
            float_global(e, CONSTANT_012007F0),
            float_global(e, CONSTANT_012007F4),
            float_global(e, CONSTANT_011AE5F8),
            flag.to_bits(),
        ];
        set_pixel_constant(e, parameter, 1, words);
        let words = [0u32, 4, 8, 0xc].map(|offset| float_global(e, WORDS_01200800 + offset));
        set_pixel_constant(e, parameter, 2, words);
        set_pixel_constant(
            e,
            parameter,
            3,
            [x87_quiet_bits(width), x87_quiet_bits(height), 0, 0],
        );
        if which == 1 {
            set_pixel_constant(e, parameter, 4, [1.0f32.to_bits(), 0, 0, 0]);
        }
    }
    e.with_stack(4, |e, local| {
        let local = local.addr();
        for (index, parameter) in parameters.iter().enumerate() {
            e.mem.set_u32(local, *parameter);
            typed_call!(
                crate::scene::FAMILY,
                0x00ba_3aa0,
                crate::scene::frame::texture_array_set_at(
                    e,
                    crate::word_as(base + 0x18),
                    crate::word_as(u32::try_from(index).unwrap()),
                    crate::word_as(local)
                )
            );
        }
    });
    for index in [0u32, 1] {
        typed_call!(
            FAMILY,
            0x00ba_3c00,
            crate::shader::effects::set_four_inputs(
                e,
                crate::word_as(base),
                crate::word_as(index),
                2,
                1,
                3,
                4,
                0,
                0,
                0,
                0
            )
        );
    }
    for (index, offset) in [(0u32, 0x120u32), (1, 0x124)] {
        let textures = e.mem.u32(owner.addr() + 8);
        let texture = e.mem.u32(textures + offset);
        typed_call!(
            FAMILY,
            0x00ba_3c70,
            crate::shader::effects::set_effect_words(
                e,
                crate::word_as(base),
                crate::word_as(index),
                crate::word_as(texture),
                crate::word_as(parameters[index as usize]),
                0
            )
        );
    }
}

// Typed from 00bb8ea0
pub fn destroy_overlay(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_010B9F58);
    for pointer in [TEXTURE_0120083C, TEXTURE_01200840] {
        super::bs_shader::clear_pointer(e, pointer);
    }
    e.with_stack(4, |e, local| {
        let local = local.addr();
        for index in [1u32, 2, 3] {
            destroy_texture(e, base, index, local);
        }
        delete_parameter(e, base, 0, local);
    });
    typed_call!(
        crate::shader::FAMILY,
        0x00ba_3d30,
        crate::shader::effect_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00bb9010
pub fn release_overlay(e: &mut Engine, this: Ptr) {
    let texture = texture_at(e, this.addr(), 1);
    typed_call!(
        FAMILY,
        0x00ba_37f0,
        crate::shader::effect_texture::set_texture(e, crate::word_as(texture), 0)
    );
}

// Typed from 00bb9020
pub fn update_overlay(e: &mut Engine, this: Ptr, _unused_1: u32) -> u32 {
    let base = this.addr();
    let mut width = 0.0f32.to_bits();
    let mut height = 0.0f32.to_bits();
    let texture = texture_at(e, base, 1);
    if texture != 0 {
        let object = typed_call!(
            FAMILY,
            0x00ba_3780,
            crate::shader::effect_texture::texture(e, crate::word_as(texture))
        );
        width = x87_store32(inverse_dimension(e, object, 0x94));
        height = x87_store32(inverse_dimension(e, object, 0x98));
    }
    let elements = e.mem.u32(base + 0x1c);
    let parameter = e.mem.u32(elements);
    set_pixel_constant(
        e,
        parameter,
        0,
        [x87_quiet_bits(width), x87_quiet_bits(height), 0, 0],
    );
    effect_constants(e, parameter) & 0xffff_ff00
}

// Typed from 00bb9180
pub fn construct_overlay(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_4080,
        crate::shader::effect_passes::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, VTABLE_010B9F58);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(e, crate::word_as(base + 0x28), 4)
    );
    this
}

// Typed from 00bb9200
pub fn setup_overlay(e: &mut Engine, this: Ptr, owner: Ptr, _unused_2: u32) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_3f90,
        crate::shader::effect_passes::resize(e, crate::word_as(base), 1)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(e, crate::word_as(base + 0x28), 4)
    );
    typed_call!(FAMILY, 0x00b5_5840, crate::shader::manager::get_texture(e, crate::word_as(DISTORT_PATH_010B9F24), crate::word_as(1u32), crate::word_as(TEXTURE_01200840), crate::word_as(0u32), crate::word_as(0u32)); words DISTORT_PATH_010B9F24, 1u32, TEXTURE_01200840, 0u32, 0u32);
    typed_call!(FAMILY, 0x00b5_5840, crate::shader::manager::get_texture(e, crate::word_as(SCANLINES_PATH_01078990), crate::word_as(1u32), crate::word_as(TEXTURE_0120083C), crate::word_as(0u32), crate::word_as(0u32)); words SCANLINES_PATH_01078990, 1u32, TEXTURE_0120083C, 0u32, 0u32);
    let scanlines = e.global::<u32>(TEXTURE_0120083C);
    let distort = e.global::<u32>(TEXTURE_01200840);
    e.with_stack(4, |e, local| {
        let local = local.addr();
        for (index, mode, texture) in [(1u32, 0u32, 0u32), (2, 0, distort), (3, 3, scanlines)] {
            new_texture(e, base, index, local);
            let record = texture_at(e, base, index);
            typed_call!(
                FAMILY,
                0x00ba_3760,
                crate::shader::misc::set_word_at_c(e, crate::word_as(record), crate::word_as(mode))
            );
            let record = texture_at(e, base, index);
            typed_call!(
                FAMILY,
                0x00ba_37f0,
                crate::shader::effect_texture::set_texture(
                    e,
                    crate::word_as(record),
                    crate::word_as(texture)
                )
            );
        }
    });
    let mut width = 0.0f32.to_bits();
    let mut height = 0.0f32.to_bits();
    let first = texture_at(e, base, 0);
    if first != 0 {
        let object = typed_call!(
            FAMILY,
            0x00ba_3780,
            crate::shader::effect_texture::texture(e, crate::word_as(first))
        );
        width = x87_store32(inverse_dimension(e, object, 0x94));
        height = x87_store32(inverse_dimension(e, object, 0x98));
    }
    let parameter = new_parameter(e);
    typed_call!(
        FAMILY,
        0x00b8_ab10,
        crate::shader::effect_parameters::init_map(e, crate::word_as(parameter), 0, 5)
    );
    e.mem.set_u8(parameter + 0x55, 0);
    e.mem.set_u8(parameter + 0x56, 0);
    set_pixel_constant(
        e,
        parameter,
        0,
        [x87_quiet_bits(width), x87_quiet_bits(height), 0, 0],
    );
    effect_constants(e, parameter);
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
        0x00ba_3ba0,
        crate::shader::effects::set_three_inputs(e, crate::word_as(base), 0, 1, 2, 3, 0, 0, 0)
    );
    let textures = e.mem.u32(owner.addr() + 8);
    let texture = e.mem.u32(textures + 0x134);
    typed_call!(
        FAMILY,
        0x00ba_3c70,
        crate::shader::effects::set_effect_words(
            e,
            crate::word_as(base),
            0,
            crate::word_as(texture),
            crate::word_as(parameter),
            0
        )
    );
}

// Typed from 00bb9560
pub fn allocate_passes(e: &mut Engine, this: Ptr) -> bool {
    for index in 0..0x70u32 {
        e.call(NEW_PASS_00E804D0, &args![PASSES_01200EC0 + 4 * index]);
    }
    e.call(CALL_00C072C0, &args![this]);
    true
}

// Typed from 00bb9590
pub fn initialize(e: &mut Engine, this: Ptr) {
    e.vcall(this.addr(), 0x148, &args![]);
    e.call(MANAGER_CALL_00C072C0, &args![this]);
}

// Typed from 00bb9640
pub fn set_stage(e: &mut Engine, _this: Ptr, stage: u32, object: Ptr) {
    let value = e.vcall(object.addr(), 0xe0, &args![]).u32();
    typed_call!(
        FAMILY,
        0x00e7_de90,
        crate::shader::state::set_address_modes(e, crate::word_as(stage), crate::word_as(value))
    );
}

// Typed from 00bb9660
pub fn reset(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 0x28) != 0 {
        for offset in (0..0xe4u32).step_by(4) {
            let object = e.global::<u32>(OBJECTS_01200DD8 + offset);
            if object != 0 {
                e.vcall(object, 0xa0, &args![]);
            }
        }
    }
    for offset in (0..200u32).step_by(4) {
        let object = e.global::<u32>(OBJECTS_01200C48 + offset);
        if object != 0 {
            e.vcall(object, 0x88, &args![]);
        }
        let object = e.global::<u32>(OBJECTS_01200D10 + offset);
        if object != 0 {
            e.vcall(object, 0x88, &args![]);
        }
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
