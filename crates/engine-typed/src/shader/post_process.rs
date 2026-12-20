//! BSShader: post process.
use super::FAMILY;
use engine_core::prelude::*;

const VECTOR_CONSTRUCT_00EC782F: u32 = 0x00ec_782f;

const TEXTURE_CONSTRUCT_004EBB70: u32 = 0x004e_bb70;

const TEXTURE_DESTRUCT_00BA3A00: u32 = 0x00ba_3a00;

const VTABLE_010BC8A4: u32 = 0x010b_c8a4;

const VTABLE_010BC8D0: u32 = 0x010b_c8d0;

const FIRST_FLAGS_011FEBD8: u32 = 0x011f_ebd8;

const SECOND_FLAGS_011FEC30: u32 = 0x011f_ec30;

const FIRST_MASKS_011FCC80: u32 = 0x011f_cc80;

const SECOND_MASKS_011FC0A0: u32 = 0x011f_c0a0;

const FLAG_OBJECT_011FEC6C: u32 = 0x011f_ec6c;

const FLAG_OBJECT_011FEC44: u32 = 0x011f_ec44;

const FLAG_011F9427: u32 = 0x011f_9427;

const FALLBACK_011F95D4: u32 = 0x011f_95d4;

const TEXTURE_011F9510: u32 = 0x011f_9510;

const MEMORY_DEALLOCATE_00AA4060: u32 = 0x00aa_4060;

const CONSTANT_012023F4: u32 = 0x0120_23f4;

const CONSTANT_012023F8: u32 = 0x0120_23f8;

const STRENGTH_01202400: u32 = 0x0120_2400;

const STRENGTH_0120240C: u32 = 0x0120_240c;

const TIME_011F940C: u32 = 0x011f_940c;

const DIVISOR_01012640: u32 = 0x0101_2640;

const FACTOR_0104EEA0: u32 = 0x0104_eea0;

const FACTOR_012023FC: u32 = 0x0120_23fc;

const LEVEL_SOURCE_010162C0: u32 = 0x0101_62c0;

const LEVEL_012003C4: u32 = 0x0120_03c4;

const RENDERER_011F9508: u32 = 0x011f_9508;

const TWO_TO_32_01099378: u32 = 0x0109_9378;

const CURRENT_PASS_0126F74C: u32 = 0x0126_f74c;

const PASS_TYPE_011F91E4: u32 = 0x011f_91e4;

const RENDERING_011F91E0: u32 = 0x011f_91e0;

const STATE_VALUE_011AE680: u32 = 0x011a_e680;
const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

fn set_flags(e: &mut Engine, objects: u32, masks: u32, pass: u32) {
    let mut bit = 1u32;
    for index in 0..22u32 {
        let object = e.mem.u32(objects + 4 * index);
        if object != 0 {
            let mask = bit.rotate_left(1);
            let word = e.mem.u32(masks.wrapping_add(pass.wrapping_mul(4)));
            e.mem.set_u8(object + 8, u8::from(word & mask != 0));
        }
        bit = bit.rotate_left(1);
    }
}

fn set_at(e: &mut Engine, array: u32, index: u32, value: u32) {
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), value);
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3aa0,
            crate::scene::frame::texture_array_set_at(
                e,
                crate::word_as(array),
                crate::word_as(index),
                crate::word_as(local.addr())
            )
        );
    });
}

fn delete_param(e: &mut Engine, this: u32, index: u32) {
    let element = e.mem.u32(this + 0x1c) + 4 * index;
    if e.mem.u32(element) != 0 {
        let param = e.mem.u32(element);
        if param != 0 {
            e.vcall(param, 0, &args![1u32]);
        }
        set_at(e, this + 0x18, index, 0);
    }
}

fn delete_texture(e: &mut Engine, this: u32, index: u32) {
    let element = e.mem.u32(this + 0x2c) + 4 * index;
    if e.mem.u32(element) != 0 {
        let texture = e.mem.u32(element);
        if texture != 0 {
            typed_call!(
                crate::scene::FAMILY,
                0x00ba_3a00,
                crate::scene::frame::image_space_texture_destruct(e, crate::word_as(texture))
            );
            e.call(MEMORY_DEALLOCATE_00AA4060, &args![MEMORY_MANAGER, texture]);
        }
        set_at(e, this + 0x28, index, 0);
    }
}

fn new_param(e: &mut Engine, map: u32) -> u32 {
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x88u32])
        .u32();
    let param = if block != 0 {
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
        crate::shader::effect_parameters::init_map(
            e,
            crate::word_as(param),
            0,
            crate::word_as(map)
        )
    );
    param
}

fn manager_effect(e: &Engine, manager: u32, offset: u32) -> u32 {
    e.mem.u32(e.mem.u32(manager + 8) + offset)
}

fn scaled(e: &Engine, value: f64) -> u32 {
    let value = x87_load32(x87_store32(value));
    let strength = x87_m32(e.global::<u32>(STRENGTH_01202400));
    x87_store32(x87_mul(value, strength))
}
// Typed from 00c02ce0
pub fn select_pass(e: &mut Engine, pass: u32) {
    typed_call!(FAMILY, 0x00c0_2f70, set_masks(e, pass));
    let object = e.global::<u32>(FLAG_OBJECT_011FEC6C);
    let set = pass == 0xc1 || pass == 0xc2;
    e.mem.set_u8(object + 8, u8::from(set));
    // The second flag is read, but no pass is both below 0x2d8 and above 0x2ef.
    let _ = e.global::<u32>(FLAG_OBJECT_011FEC44);
}

// Typed from 00c02d40
pub fn inverse_size(e: &mut Engine, this: Ptr) -> f32 {
    let renderer = e.global::<u32>(RENDERER_011F9508);
    let object = e.vcall(renderer, 0xc8, &args![]).u32();
    let value = x87_load32(e.mem.u32(this.addr() + 0x5c));
    let count = e.vcall(object, 0x90, &args![0u32]).u32();
    let mut divisor = f64::from(count.cast_signed());
    if count.cast_signed() < 0 {
        divisor = x87_add(divisor, x87_m32(e.global::<u32>(TWO_TO_32_01099378)));
    }
    f32::from_bits(x87_store32(x87_div(value, divisor)))
}

// Typed from 00c02e20
pub fn clear_stages(e: &mut Engine, _this: Ptr, pass_type: u32, property: u32) {
    let pass = e.global::<u32>(CURRENT_PASS_0126F74C);
    if pass_type.wrapping_sub(0x1bd) <= 0x24
        && !(0x1c4..=0x1c7).contains(&pass_type)
        && pass_type.wrapping_sub(0x1c8) > 3
    {
        return;
    }
    if (0x2d8..=0x2ef).contains(&pass_type) {
        return;
    }
    let stages = e.mem.u32(pass + 0x24);
    let textures = e.mem.u32(property + 0xac);
    let texture = e.mem.u32(textures);
    let first = e.mem.u32(stages);
    e.mem.set_u32(first + 8, texture);
    let mode = e.vcall(property, 0xe0, &args![]).u32();
    typed_call!(
        FAMILY,
        0x00e7_de90,
        crate::shader::state::set_address_modes(e, crate::word_as(first), crate::word_as(mode))
    );
    let stages = e.mem.u32(pass + 0x24);
    let second = e.mem.u32(stages + 4);
    if second != 0 {
        let textures = e.mem.u32(property + 0xb0);
        let mut texture = e.mem.u32(textures);
        if texture == 0 {
            texture = e.global::<u32>(TEXTURE_011F9510);
        }
        e.mem.set_u32(second + 8, texture);
        let mode = e.vcall(property, 0xe0, &args![]).u32();
        typed_call!(
            FAMILY,
            0x00e7_de90,
            crate::shader::state::set_address_modes(
                e,
                crate::word_as(second),
                crate::word_as(mode)
            )
        );
    }
    if e.global::<u32>(PASS_TYPE_011F91E4).wrapping_sub(0x1c4) > 3 {
        return;
    }
    let lights = typed_call!(
        crate::scene_node::FAMILY,
        0x00b7_04b0,
        crate::scene_node::property::light_count(e, crate::word_as(property))
    );
    if lights == 0 {
        return;
    }
    let rendering = e.global::<u32>(RENDERING_011F91E0);
    let holder = e.mem.u32(rendering + 0xc);
    let object = e.mem.u32(holder);
    if e.mem.u8(object + 0xec) == 0 {
        return;
    }
    let rendered = e.mem.u32(object + 0x10c);
    if rendered == 0 || e.mem.u8(rendering + 9) == 0 {
        return;
    }
    let stages = e.mem.u32(pass + 0x24);
    let third = e.mem.u32(stages + 8);
    let texture = typed_call!(
        crate::scene::FAMILY,
        0x004b_c320,
        crate::scene::helpers::rendered_texture(e, crate::word_as(rendered), 0)
    );
    e.mem.set_u32(third + 8, texture);
    typed_call!(
        FAMILY,
        0x00e7_def0,
        crate::shader::state::set_filter_mode(e, crate::word_as(third), 1)
    );
    typed_call!(
        FAMILY,
        0x00e7_de90,
        crate::shader::state::set_address_modes(e, crate::word_as(third), 0)
    );
}

// Typed from 00c02f30
pub fn update_accumulator(e: &mut Engine, object: u32, word: u32) -> u32 {
    let accumulator = typed_call!(
        crate::render::FAMILY,
        0x00b4_f5c0,
        crate::render::passes::shader_accumulator(e)
    );

    let _ = e.mem.u32(accumulator + 0x194);
    let answer = e.vcall(object, 0xf4, &args![4u32, word]).u32();
    if answer != 0 {
        return answer;
    }
    let _ = e.global::<u8>(FLAG_011F9427);
    e.global::<u32>(FALLBACK_011F95D4)
}

// Typed from 00c02f70
pub fn set_masks(e: &mut Engine, pass: u32) {
    set_flags(e, FIRST_FLAGS_011FEBD8, FIRST_MASKS_011FCC80, pass);
    set_flags(e, SECOND_FLAGS_011FEC30, SECOND_MASKS_011FC0A0, pass);
}

// Typed from 00c03260
pub fn return_texture(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x00ba_39a0,
        crate::scene::frame::return_rendered_texture(e, crate::word_as(this.addr() + 0x58))
    );
}

// Typed from 00c03270
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_010BC8A4);
    delete_param(e, base, 1);
    delete_param(e, base, 0);
    typed_call!(
        crate::scene::FAMILY,
        0x00ba_3a00,
        crate::scene::frame::image_space_texture_destruct(e, crate::word_as(base + 0x58))
    );
    typed_call!(
        FAMILY,
        0x00ba_3d30,
        crate::shader::effect_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00c03350
pub fn update(e: &mut Engine, this: Ptr, _unused_0: u32) -> bool {
    let parameters = e.mem.u32(this.addr() + 0x1c);
    let parameter = e.mem.u32(parameters + 4);
    let first = x87_quiet_bits(e.global::<u32>(CONSTANT_012023F4));
    let second = x87_quiet_bits(e.global::<u32>(CONSTANT_012023F8));
    typed_call!(
        FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(parameter),
            0,
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    e.set_global(STATE_VALUE_011AE680, 0x80u32);
    false
}

// Typed from 00c03390
pub fn borrow(e: &mut Engine, this: Ptr, _unused_0: u32) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_3840,
        crate::shader::effect_texture::borrow(e, crate::word_as(base + 0x58), 3)
    );
    set_at(e, base + 0x28, 2, base + 0x58);
}

// Typed from 00c033c0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_4080,
        crate::shader::effect_passes::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, VTABLE_010BC8A4);
    for offset in [0x58u32, 0x59, 0x5a] {
        e.mem.set_u8(base + offset, 0);
    }
    for offset in [0x5cu32, 0x60, 0x64] {
        e.mem.set_u32(base + offset, 0);
    }
    this
}

// Typed from 00c03410
pub fn setup(e: &mut Engine, this: Ptr, manager: u32, _unused_1: u32) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_3f90,
        crate::shader::effect_passes::resize(e, crate::word_as(base), 2)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(e, crate::word_as(base + 0x28), 3)
    );
    let first = new_param(e, 1);
    set_at(e, base + 0x18, 0, first);
    typed_call!(
        FAMILY,
        0x00ba_3b10,
        crate::shader::effects::set_one_input(e, crate::word_as(base), 0, 1, 0)
    );
    let effect = manager_effect(e, manager, 0x9c);
    typed_call!(
        FAMILY,
        0x00ba_3c70,
        crate::shader::effects::set_effect_words(
            e,
            crate::word_as(base),
            0,
            crate::word_as(effect),
            crate::word_as(first),
            2
        )
    );
    let second = new_param(e, 1);
    set_at(e, base + 0x18, 1, second);
    typed_call!(
        FAMILY,
        0x00ba_3b10,
        crate::shader::effects::set_one_input(e, crate::word_as(base), 1, 2, 0)
    );
    let effect = manager_effect(e, manager, 0xe4);
    typed_call!(
        FAMILY,
        0x00ba_3c70,
        crate::shader::effects::set_effect_words(
            e,
            crate::word_as(base),
            1,
            crate::word_as(effect),
            crate::word_as(second),
            0
        )
    );
    let x = x87_quiet_bits(e.global::<u32>(CONSTANT_012023F4));
    let y = x87_quiet_bits(e.global::<u32>(CONSTANT_012023F8));
    typed_call!(
        FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(second),
            0,
            crate::word_as(x),
            crate::word_as(y),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
}

// Typed from 00c03580
pub fn destroy_pair(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_010BC8D0);
    delete_texture(e, base, 2);
    delete_texture(e, base, 3);
    delete_param(e, base, 1);
    delete_param(e, base, 3);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base + 0x5c),
            0x10,
            crate::word_as(2u32),
            crate::word_as(TEXTURE_DESTRUCT_00BA3A00)
        )
    );
    typed_call!(
        FAMILY,
        0x00ba_3d30,
        crate::shader::effect_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00c036b0
pub fn active(e: &mut Engine, _this: Ptr) -> u32 {
    u32::from(0.0 < e.global::<f32>(STRENGTH_01202400) || 0.0 < e.global::<f32>(STRENGTH_0120240C))
}

// Typed from 00c036f0
pub fn borrow_pair(e: &mut Engine, this: Ptr, _unused_0: u32) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_3840,
        crate::shader::effect_texture::borrow(e, crate::word_as(base + 0x5c), 0x1b)
    );
    set_at(e, base + 0x28, 2, base + 0x5c);
    typed_call!(
        FAMILY,
        0x00ba_3840,
        crate::shader::effect_texture::borrow(e, crate::word_as(base + 0x6c), 0x1b)
    );
    set_at(e, base + 0x28, 3, base + 0x6c);
}

// Typed from 00c03740
pub fn update_pair(e: &mut Engine, this: Ptr, _unused_0: u32) -> bool {
    let time = x87_load32(e.global::<u32>(TIME_011F940C));
    let param = e.mem.u32(e.mem.u32(this.addr() + 0x1c) + 0xc);
    let divided = x87_div(time, e.global::<f64>(DIVISOR_01012640));
    let angle = x87_store32(x87_mul(divided, e.global::<f64>(FACTOR_0104EEA0)));
    let strength = x87_load32(e.global::<u32>(STRENGTH_0120240C));
    let fourth = x87_store32(strength);
    let third = x87_store32(x87_mul(strength, x87_m32(e.global::<u32>(FACTOR_012023FC))));
    typed_call!(
        FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(param),
            0,
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(third),
            crate::word_as(fourth)
        )
    );
    let cosine = typed_call!(
        crate::crt::FAMILY,
        0x00ec_9f70,
        crate::crt::trig::ci_cos(e, x87_load32(angle))
    );
    let second = scaled(e, cosine);
    let sine = typed_call!(
        crate::crt::FAMILY,
        0x00ec_a0a0,
        crate::crt::trig::ci_sin(e, x87_load32(angle))
    );
    let first = scaled(e, sine);
    typed_call!(
        FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(param),
            1,
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(0x3f80_0000u32),
            crate::word_as(0x3f80_0000u32)
        )
    );
    let level = x87_quiet_bits(e.global::<u32>(LEVEL_SOURCE_010162C0));
    e.set_global(LEVEL_012003C4, level);
    true
}

// Typed from 00c03810
pub fn construct_pair(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_4080,
        crate::shader::effect_passes::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, VTABLE_010BC8D0);
    e.call(
        VECTOR_CONSTRUCT_00EC782F,
        &args![
            base + 0x5c,
            0x10u32,
            2u32,
            TEXTURE_CONSTRUCT_004EBB70,
            TEXTURE_DESTRUCT_00BA3A00
        ],
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(e, crate::word_as(base + 0x28), 4)
    );
    this
}

// Typed from 00c038b0
pub fn setup_pair(e: &mut Engine, this: Ptr, manager: u32, _unused_1: u32) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_3f90,
        crate::shader::effect_passes::resize(e, crate::word_as(base), 4)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(e, crate::word_as(base + 0x28), 4)
    );
    set_at(e, base + 0x18, 0, 0);
    typed_call!(
        FAMILY,
        0x00ba_3b10,
        crate::shader::effects::set_one_input(e, crate::word_as(base), 0, 1, 0)
    );
    let effect = manager_effect(e, manager, 0x88);
    typed_call!(
        FAMILY,
        0x00ba_3c70,
        crate::shader::effects::set_effect_words(
            e,
            crate::word_as(base),
            0,
            crate::word_as(effect),
            0,
            2
        )
    );
    set_at(e, base + 0x18, 1, 0);
    typed_call!(
        FAMILY,
        0x00ba_3b50,
        crate::shader::effects::set_two_inputs(e, crate::word_as(base), 1, 2, 3, 0, 0)
    );
    let effect = manager_effect(e, manager, 0x44);
    typed_call!(
        FAMILY,
        0x00ba_3c70,
        crate::shader::effects::set_effect_words(
            e,
            crate::word_as(base),
            1,
            crate::word_as(effect),
            0,
            2
        )
    );
    set_at(e, base + 0x18, 2, 0);
    typed_call!(
        FAMILY,
        0x00ba_3b50,
        crate::shader::effects::set_two_inputs(e, crate::word_as(base), 2, 2, 3, 0, 0)
    );
    let effect = manager_effect(e, manager, 0x44);
    typed_call!(
        FAMILY,
        0x00ba_3c70,
        crate::shader::effects::set_effect_words(
            e,
            crate::word_as(base),
            2,
            crate::word_as(effect),
            0,
            2
        )
    );
    let param = new_param(e, 2);
    e.mem.set_u8(param + 0x56, 0);
    set_at(e, base + 0x18, 3, param);
    typed_call!(
        FAMILY,
        0x00ba_3b50,
        crate::shader::effects::set_two_inputs(e, crate::word_as(base), 3, 1, 2, 0, 0)
    );
    let effect = manager_effect(e, manager, 0xb0);
    typed_call!(
        FAMILY,
        0x00ba_3c70,
        crate::shader::effects::set_effect_words(
            e,
            crate::word_as(base),
            3,
            crate::word_as(effect),
            crate::word_as(param),
            0
        )
    );
}
