//! BSShader: effect passes.
use super::FAMILY;
use engine_core::prelude::*;

const VTABLE_010B80A8: u32 = 0x010b_80a8;

const ELEMENT_COUNT_012003EC: u32 = 0x0120_03ec;

const SHADER_MODEL_011F91C0: u32 = 0x011f_91c0;

const TEXTURE_CONSTRUCT_004EBB70: u32 = 0x004e_bb70;

const TEXTURE_DESTRUCT_00BA3A00: u32 = 0x00ba_3a00;

const VTABLE_010B8008: u32 = 0x010b_8008;

const VTABLE_010B8030: u32 = 0x010b_8030;

const WORDS_011A9490: u32 = 0x011a_9490;

const WORDS_012003D4: u32 = 0x0120_03d4;

const EFFECT_VTABLE_010B7FE4: u32 = 0x010b_7fe4;

const ARRAY_VTABLE_010B8004: u32 = 0x010b_8004;

const ARRAY_VTABLE_010B9D24: u32 = 0x010b_9d24;

const EFFECT_LIST: u32 = 0x8;

const EFFECT_PARAM_LIST: u32 = 0x18;

const EFFECT_TEXTURES: u32 = 0x28;

const MEMORY_FREE: u32 = 0x00aa_4060;

const TWO_TO_32_01099378: u32 = 0x0109_9378;

const EFFECT_LEVEL_012003C4: u32 = 0x0120_03c4;

const CONSTANT_012003C8: u32 = 0x0120_03c8;

const CONSTANT_011ADBD4: u32 = 0x011a_dbd4;

const LERPED_011ADBE0: u32 = 0x011a_dbe0;

const ROWS_011ADE30: u32 = 0x011a_de30;

const LEVEL_TABLE_011ADBD8: u32 = 0x011a_dbd8;

const BLUR_FLAG_012003CC: u32 = 0x0120_03cc;

const BLUR_FLAG_011F94A9: u32 = 0x011f_94a9;

const BLUR_STRENGTH_012003D0: u32 = 0x0120_03d0;

const PASS_COUNTER_011FF9F0: u32 = 0x011f_f9f0;

const RENDERER_011F9508: u32 = 0x011f_9508;

const BLUR_DATA_011ADD48: u32 = 0x011a_dd48;

const LEVEL_DATA_011ADC28: u32 = 0x011a_dc28;

const POINTER_012003F4: u32 = 0x0120_03f4;

const VERTEX_FILE_010B808C: u32 = 0x010b_808c;

const VERTEX_OUTPUT_010B807C: u32 = 0x010b_807c;

const PIXEL_FILE_010B8060: u32 = 0x010b_8060;

const PIXEL_OUTPUT_010B8050: u32 = 0x010b_8050;

const VERTEX_PROFILE_010A93E4: u32 = 0x010a_93e4;

const PIXEL_PROFILE_00B4F380: u32 = 0x00b4_f380;

const CURRENT_PASS_0126F74C: u32 = 0x0126_f74c;

const RENDERER_011F4748: u32 = 0x011f_4748;

const SCALE_011ADCC8: u32 = 0x011a_dcc8;

const INVERSE_011ADCCC: u32 = 0x011a_dccc;

const ASPECT_011ADCD0: u32 = 0x011a_dcd0;

const ONE_011ADCD4: u32 = 0x011a_dcd4;

const ONE_011ADCD8: u32 = 0x011a_dcd8;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const BS_SHADER_CONSTRUCT: u32 = 0x00be_2200;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

use super::shader_inline::{compile_source, set_up_sources, ShaderBuffers, ShaderSource};

fn allocate_array(e: &mut Engine, count: u32, size: u32) -> u32 {
    let bytes = count.saturating_mul(size);
    e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, bytes]).u32()
}

fn set_at(e: &mut Engine, array: u32, index: u32, value: u32) {
    e.with_stack(4, |e, word| {
        e.mem.set_u32(word.addr(), value);
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3aa0,
            crate::scene::frame::texture_array_set_at(
                e,
                crate::word_as(array),
                crate::word_as(index),
                crate::word_as(word)
            )
        );
    });
}

fn element(e: &Engine, elements: u32, index: u32) -> u32 {
    let base = e.mem.u32(elements);
    e.mem.u32(base.wrapping_add(index.wrapping_mul(4)))
}

fn render_sub_effect(e: &mut Engine, base: u32, index: u32, words: [u32; 4]) {
    typed_call!(FAMILY, 0x00ba_3e30, supply_inputs(e, Ptr::new(base), index));
    e.vcall(base, 0x1c, &args![words[2]]);
    let sub = element(e, base + 0xc, index);
    let param = element(e, base + 0x1c, index);
    e.vcall(sub, 4, &args![words[0], words[1], param, words[3]]);
}

fn delete_params(e: &mut Engine, base: u32, count: u32) {
    for index in 0..count {
        let elements = e.mem.u32(base + 0x1c);
        let slot = elements.wrapping_add(index * 4);
        if e.mem.u32(slot) != 0 {
            let param = e.mem.u32(slot);
            if param != 0 {
                e.vcall(param, 0, &args![1u32]);
            }
            set_at(e, base + EFFECT_PARAM_LIST, index, 0);
        }
    }
}

fn unsigned_size(e: &Engine, size: u32) -> f64 {
    let value = f64::from(size.cast_signed());
    if (size.cast_signed()) < 0 {
        x87_add(value, x87_m32(e.mem.u32(TWO_TO_32_01099378)))
    } else {
        value
    }
}

fn blur_colour_changed(e: &Engine) -> bool {
    for index in 0..3 {
        let current = e.mem.f32(WORDS_012003D4 + 4 * index);
        let reference = e.mem.f32(WORDS_011A9490 + 4 * index);
        if reference != current {
            return true;
        }
    }
    false
}

fn strength_below_one(e: &Engine) -> bool {
    1.0f32 > e.global::<f32>(BLUR_STRENGTH_012003D0)
}

fn new_shader_param(e: &mut Engine) -> u32 {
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

fn manager_shader(e: &Engine, manager: u32, offset: u32) -> u32 {
    let table = e.mem.u32(manager + 8);
    e.mem.u32(table.wrapping_add(offset))
}
// Typed from 00ba3e30
pub fn supply_inputs(e: &mut Engine, this: Ptr, index: u32) {
    let base = this.addr();
    let sub = element(e, base + 0xc, index);
    let count = u32::from(e.mem.u16(sub + 0x30));
    let mut pair = element(e, base + 0x3c, index);
    let output = element(e, base + 0x4c, index);
    let mut slot = 1u32;
    if 1 < count.cast_signed() {
        loop {
            let texture_index = e.mem.u32(pair);
            if (texture_index.cast_signed()) >= 0 {
                let texture = element(e, base + 0x2c, texture_index);
                let second = e.mem.u32(pair + 4);
                set_at(e, sub + 0x28, slot, texture);
                if texture != 0 {
                    typed_call!(
                        crate::draw::FAMILY,
                        0x00d4_7a40,
                        crate::draw::packet::set_camera(
                            e,
                            crate::word_as(texture),
                            crate::word_as(second)
                        )
                    );
                }
            }
            slot += 1;
            pair = pair.wrapping_add(8);
            if (slot.cast_signed()) >= count.cast_signed() {
                break;
            }
        }
    }
    let texture = element(e, base + 0x2c, output);
    if e.mem.u16(sub + 0x32) == 0 {
        e.mem.set_u16(sub + 0x32, 1);
        if texture != 0 {
            let used = e.mem.u16(sub + 0x34).wrapping_add(1);
            e.mem.set_u16(sub + 0x34, used);
        }
    } else if texture != 0 {
        let first = e.mem.u32(sub + 0x2c);
        if e.mem.u32(first) == 0 {
            let used = e.mem.u16(sub + 0x34).wrapping_add(1);
            e.mem.set_u16(sub + 0x34, used);
        }
    } else {
        let first = e.mem.u32(sub + 0x2c);
        if e.mem.u32(first) != 0 {
            let used = e.mem.u16(sub + 0x34).wrapping_add(0xffff);
            e.mem.set_u16(sub + 0x34, used);
        }
    }
    let first = e.mem.u32(sub + 0x2c);
    e.mem.set_u32(first, texture);
    if texture != 0 {
        typed_call!(
            crate::draw::FAMILY,
            0x00d4_7a40,
            crate::draw::packet::set_camera(e, crate::word_as(texture), 0)
        );
    }
}

// Typed from 00ba3f20
pub fn render(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32, fourth: u32) {
    let base = this.addr();
    e.vcall(base, 0x10, &args![third]);
    let mut index = 0u32;
    if e.mem.u16(base + 0x12) != 0 {
        loop {
            render_sub_effect(e, base, index, [first, second, third, fourth]);
            index += 1;
            if index >= u32::from(e.mem.u16(base + 0x12)) {
                break;
            }
        }
    }
    e.vcall(base, 0x14, &args![]);
}

// Typed from 00ba3f90
pub fn resize(e: &mut Engine, this: Ptr, size: u32) {
    let base = this.addr();
    for array in [EFFECT_LIST, EFFECT_PARAM_LIST, 0x38, 0x48] {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a9_0180,
            crate::nimain::old_screen_space::element_array_set_size(
                e,
                crate::word_as(base + array),
                crate::word_as(size)
            )
        );
    }
}

// Typed from 00ba3fd0
pub fn render_active(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32, fourth: u32) {
    let base = this.addr();
    e.vcall(base, 0x10, &args![third]);
    let mut index = 0u32;
    if e.mem.u16(base + 0x12) != 0 {
        loop {
            let flags = e.mem.u32(base + 0x5c);
            if e.mem.u8(index.wrapping_add(flags)) != 0 {
                render_sub_effect(e, base, index, [first, second, third, fourth]);
            }
            index += 1;
            if index >= u32::from(e.mem.u16(base + 0x12)) {
                break;
            }
        }
    }
    e.vcall(base, 0x14, &args![]);
}

// Typed from 00ba4050
pub fn delete_buffer(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    let buffer = e.mem.u32(base + 4);
    e.mem.set_u32(base, ARRAY_VTABLE_010B9D24);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buffer))
    );
    if super::low8(flags) & 1 != 0 {
        e.call(MEMORY_FREE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00ba4080
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, EFFECT_VTABLE_010B7FE4);
    e.mem.set_u8(base + 5, 1);
    e.mem.set_u8(base + 4, 0);
    for (array, vtable) in [
        (8u32, ARRAY_VTABLE_010B8004),
        (0x18, ARRAY_VTABLE_010B8004),
        (0x28, ARRAY_VTABLE_010B9D24),
        (0x38, ARRAY_VTABLE_010B9D24),
        (0x48, ARRAY_VTABLE_010B9D24),
    ] {
        let array = base + array;
        e.mem.set_u16(array + 8, 0);
        e.mem.set_u16(array + 0xe, 1);
        e.mem.set_u16(array + 0xa, 0);
        e.mem.set_u16(array + 0xc, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array, vtable);
    }
    this
}

// Typed from 00ba4170
pub fn delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x00ba_3d30,
        crate::shader::effect_base::destroy(e, crate::word_as(this))
    );
    if super::low8(flags) & 1 != 0 {
        e.call(MEMORY_FREE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00ba4190
pub fn destroy_pair(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_010B8008);
    delete_params(e, base, 2);
    typed_call!(
        FAMILY,
        0x00ba_3d30,
        crate::shader::effect_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00ba4270
pub fn interpolate(e: &mut Engine, this: Ptr, _unused_0: u32) -> u32 {
    let base = this.addr();
    let textures = e.mem.u32(base + 0x2c);
    let holder = e.mem.u32(textures + 8);
    let texture = typed_call!(
        FAMILY,
        0x00ba_3780,
        crate::shader::effect_texture::texture(e, crate::word_as(holder))
    );
    let width = e.vcall(texture, 0x94, &args![]).u32();
    let width = x87_store32(unsigned_size(e, width));
    let textures = e.mem.u32(base + 0x2c);
    let holder = e.mem.u32(textures + 4);
    let texture = typed_call!(
        FAMILY,
        0x00ba_3780,
        crate::shader::effect_texture::texture(e, crate::word_as(holder))
    );
    let height = e.vcall(texture, 0x98, &args![]).u32();
    let height = x87_store32(unsigned_size(e, height));
    let level = e.mem.i32(base + 0x58);
    let high = level.min(7);
    let low = level.wrapping_sub(1).max(1);
    let shifted = x87_sub(
        f64::from(level),
        x87_m32(e.global::<u32>(EFFECT_LEVEL_012003C4)),
    );
    let stored = x87_store32(x87_sub(1.0, shifted));
    let mut factor = x87_load32(stored);
    if factor == 0.0 {
        factor = x87_load32(1.0f32.to_bits());
    }
    let high_row = (high.cast_unsigned())
        .wrapping_mul(0xf0)
        .wrapping_add(ROWS_011ADE30);
    let low_row = (low.cast_unsigned())
        .wrapping_mul(0xf0)
        .wrapping_add(ROWS_011ADE30);
    for index in 0..15u32 {
        let offset = index * 0x10;
        let from = e.mem.u32(low_row.wrapping_add(offset));
        let to = e.mem.u32(high_row.wrapping_add(offset));
        let value = x87_sub(x87_load32(to), x87_m32(from));
        let value = x87_mul(value, factor);
        let value = x87_add(value, x87_m32(from));
        e.mem.set_u32(LERPED_011ADBE0 + offset, x87_store32(value));
    }
    let params = e.mem.u32(base + 0x1c);
    let first = e.mem.u32(params);
    let inverse_height = x87_store32(x87_div(1.0, x87_load32(height)));
    typed_call!(
        FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(first),
            0,
            crate::word_as(0u32),
            crate::word_as(x87_quiet_bits(inverse_height)),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    if e.mem.u8(base + 0x5c) != 0 {
        let x = x87_quiet_bits(e.global::<u32>(CONSTANT_012003C8));
        let y = x87_quiet_bits(e.global::<u32>(CONSTANT_011ADBD4));
        typed_call!(
            FAMILY,
            0x00b8_a790,
            crate::shader::effect_parameters::set_pixel(
                e,
                crate::word_as(first),
                0x11,
                crate::word_as(x),
                crate::word_as(y),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
    }
    let high = high.cast_unsigned();
    let table = LEVEL_TABLE_011ADBD8.wrapping_add(7u32.wrapping_sub(high).wrapping_mul(0x10));
    let bytes = (high << 5).wrapping_add(0x10);
    typed_call!(
        FAMILY,
        0x00b8_a8b0,
        crate::shader::effect_parameters::copy_range(
            e,
            crate::word_as(first),
            1,
            crate::word_as(table),
            crate::word_as(bytes)
        )
    );
    let params = e.mem.u32(base + 0x1c);
    let second = e.mem.u32(params + 4);
    let inverse_width = x87_store32(x87_div(1.0, x87_load32(width)));
    typed_call!(
        FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(second),
            0,
            crate::word_as(x87_quiet_bits(inverse_width)),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    let answer = typed_call!(FAMILY, 0x00b8_a8b0, crate::shader::effect_parameters::copy_range(e, crate::word_as(second), 1, crate::word_as(table), crate::word_as(bytes)); registers second, 1u32, table, bytes)
        .u32();
    answer & 0xffff_ff00
}

// Typed from 00ba4480
pub fn destroy_composite(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_010B8030);
    delete_params(e, base, 0xb);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base + 0x58),
            0x10,
            crate::word_as(3u32),
            crate::word_as(TEXTURE_DESTRUCT_00BA3A00)
        )
    );
    typed_call!(
        FAMILY,
        0x00ba_3d30,
        crate::shader::effect_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00ba4530
pub fn borrow_textures(e: &mut Engine, this: Ptr, _unused_0: u32) {
    let base = this.addr();
    for (texture, index) in [(base + 0x58, 2u32), (base + 0x68, 3)] {
        typed_call!(
            FAMILY,
            0x00ba_3840,
            crate::shader::effect_texture::borrow(e, crate::word_as(texture), 0x18)
        );
        set_at(e, base + EFFECT_TEXTURES, index, texture);
    }
}

// Typed from 00ba4580
pub fn return_textures(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for index in [2u32, 3] {
        let texture = element(e, base + 0x2c, index);
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_39a0,
            crate::scene::frame::return_rendered_texture(e, crate::word_as(texture))
        );
        set_at(e, base + EFFECT_TEXTURES, index, 0);
    }
}

// Typed from 00ba45d0
pub fn active(e: &mut Engine, _unused_0: Ptr) -> u32 {
    if blur_colour_changed(e)
        && e.global::<u8>(BLUR_FLAG_012003CC) != 0
        && e.global::<u8>(BLUR_FLAG_011F94A9) != 0
    {
        return 1;
    }
    let strength = e.global::<f32>(BLUR_STRENGTH_012003D0);
    u32::from(0.0f32 < strength)
}

// Typed from 00ba4640
pub fn construct_pair(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_4080,
        crate::shader::effect_passes::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, VTABLE_010B8008);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(e, crate::word_as(base + 0x28), 4)
    );
    e.mem.set_u32(base + 0x58, 0xffff_ffff);
    this
}

// Typed from 00ba46c0
pub fn setup_pair(e: &mut Engine, this: Ptr, manager: Ptr, _unused_1: u32) {
    let base = this.addr();
    let manager = manager.addr();
    typed_call!(FAMILY, 0x00ba_3f90, resize(e, this, 2));
    let textures = if e.mem.u8(base + 0x5c) != 0 { 4u32 } else { 3 };
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(
            e,
            crate::word_as(base + EFFECT_TEXTURES),
            crate::word_as(textures)
        )
    );
    let level = e.mem.u32(base + 0x58).wrapping_sub(1);
    let data = LEVEL_DATA_011ADC28.wrapping_sub(level.wrapping_shl(4));
    let extra = if e.mem.u8(base + 0x5c) != 0 { 7u32 } else { 0 };
    let shader_index = extra.wrapping_add(0x4e).wrapping_add(level);
    let first = new_shader_param(e);
    typed_call!(
        FAMILY,
        0x00b8_ab10,
        crate::shader::effect_parameters::init_map(e, crate::word_as(first), 0, 0x12)
    );
    let bytes = level.wrapping_shl(5).wrapping_add(0x10);
    typed_call!(
        FAMILY,
        0x00b8_a8b0,
        crate::shader::effect_parameters::copy_range(
            e,
            crate::word_as(first),
            1,
            crate::word_as(data),
            crate::word_as(bytes)
        )
    );
    typed_call!(
        FAMILY,
        0x00b8_a7c0,
        crate::shader::effect_parameters::select_map(e, crate::word_as(first))
    );
    set_at(e, base + EFFECT_PARAM_LIST, 0, first);
    if e.mem.u8(base + 0x5c) != 0 {
        typed_call!(
            FAMILY,
            0x00ba_3b50,
            crate::shader::effects::set_two_inputs(e, crate::word_as(base), 0, 1, 3, 0, 0)
        );
    } else {
        typed_call!(
            FAMILY,
            0x00ba_3b10,
            crate::shader::effects::set_one_input(e, crate::word_as(base), 0, 1, 0)
        );
    }
    let shader = manager_shader(e, manager, shader_index.wrapping_mul(4));
    typed_call!(
        FAMILY,
        0x00ba_3c70,
        crate::shader::effects::set_effect_words(
            e,
            crate::word_as(base),
            0,
            crate::word_as(shader),
            crate::word_as(first),
            2
        )
    );
    let second = new_shader_param(e);
    typed_call!(
        FAMILY,
        0x00b8_ab10,
        crate::shader::effect_parameters::init_map(e, crate::word_as(second), 0, 0x12)
    );
    typed_call!(
        FAMILY,
        0x00b8_a8b0,
        crate::shader::effect_parameters::copy_range(
            e,
            crate::word_as(second),
            1,
            crate::word_as(data),
            crate::word_as(bytes)
        )
    );
    typed_call!(
        FAMILY,
        0x00b8_a7c0,
        crate::shader::effect_parameters::select_map(e, crate::word_as(second))
    );
    set_at(e, base + EFFECT_PARAM_LIST, 1, second);
    typed_call!(
        FAMILY,
        0x00ba_3b10,
        crate::shader::effects::set_one_input(e, crate::word_as(base), 1, 2, 0)
    );
    let shader = manager_shader(e, manager, level.wrapping_mul(4).wrapping_add(0x138));
    typed_call!(
        FAMILY,
        0x00ba_3c70,
        crate::shader::effects::set_effect_words(
            e,
            crate::word_as(base),
            1,
            crate::word_as(shader),
            crate::word_as(second),
            0
        )
    );
}

// Typed from 00ba4880
pub fn construct_composite(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_4080,
        crate::shader::effect_passes::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, VTABLE_010B8030);
    e.call(
        VECTOR_CONSTRUCT,
        &args![
            base + 0x58,
            0x10u32,
            3u32,
            TEXTURE_CONSTRUCT_004EBB70,
            TEXTURE_DESTRUCT_00BA3A00
        ],
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(e, crate::word_as(base + 0x28), 4)
    );
    let third = e.global::<u32>(WORDS_011A9490 + 8);
    let first = e.global::<u32>(WORDS_011A9490);
    let second = e.global::<u32>(WORDS_011A9490 + 4);
    e.set_global(WORDS_012003D4 + 8, third);
    e.set_global(WORDS_012003D4, first);
    e.set_global(WORDS_012003D4 + 4, second);
    this
}

// Typed from 00ba4940
pub fn setup_composite(e: &mut Engine, this: Ptr, manager: Ptr, _unused_1: u32) {
    let base = this.addr();
    let manager = manager.addr();
    typed_call!(FAMILY, 0x00ba_3f90, resize(e, this, 0xb));
    let param = new_shader_param(e);
    typed_call!(
        FAMILY,
        0x00b8_ab10,
        crate::shader::effect_parameters::init_map(e, crate::word_as(param), 0, 0x18)
    );
    e.mem.set_u8(param.wrapping_add(0x55), 0);
    typed_call!(
        FAMILY,
        0x00b8_a8b0,
        crate::shader::effect_parameters::copy_range(
            e,
            crate::word_as(param),
            3,
            crate::word_as(BLUR_DATA_011ADD48),
            0x40
        )
    );
    let shader = manager_shader(e, manager, 0x104);
    typed_call!(
        FAMILY,
        0x00ba_3c70,
        crate::shader::effects::set_effect_words(
            e,
            crate::word_as(base),
            0,
            crate::word_as(shader),
            crate::word_as(param),
            2
        )
    );
    set_at(e, base + EFFECT_PARAM_LIST, 0, param);
    typed_call!(
        FAMILY,
        0x00ba_3b10,
        crate::shader::effects::set_one_input(e, crate::word_as(base), 0, 1, 1)
    );
    for index in 1..=7u32 {
        set_at(e, base + EFFECT_PARAM_LIST, index, 0);
        typed_call!(
            FAMILY,
            0x00ba_3b50,
            crate::shader::effects::set_two_inputs(
                e,
                crate::word_as(base),
                crate::word_as(index),
                2,
                3,
                0,
                0
            )
        );
        let shader = manager_shader(e, manager, 0x40 + 4 * (index - 1));
        typed_call!(
            FAMILY,
            0x00ba_3c70,
            crate::shader::effects::set_effect_words(
                e,
                crate::word_as(base),
                crate::word_as(index),
                crate::word_as(shader),
                0,
                2
            )
        );
    }
    for index in [8u32, 9] {
        let param = new_shader_param(e);
        typed_call!(
            FAMILY,
            0x00b8_ab10,
            crate::shader::effect_parameters::init_map(e, crate::word_as(param), 0, 0x18)
        );
        typed_call!(
            FAMILY,
            0x00b8_a8b0,
            crate::shader::effect_parameters::copy_range(
                e,
                crate::word_as(param),
                3,
                crate::word_as(BLUR_DATA_011ADD48),
                0x40
            )
        );
        let shader = manager_shader(e, manager, 0x104);
        typed_call!(
            FAMILY,
            0x00ba_3c70,
            crate::shader::effects::set_effect_words(
                e,
                crate::word_as(base),
                crate::word_as(index),
                crate::word_as(shader),
                crate::word_as(param),
                0
            )
        );
        set_at(e, base + EFFECT_PARAM_LIST, index, param);
        typed_call!(
            FAMILY,
            0x00ba_3b10,
            crate::shader::effects::set_one_input(
                e,
                crate::word_as(base),
                crate::word_as(index),
                2,
                1
            )
        );
    }
    let param = new_shader_param(e);
    typed_call!(
        FAMILY,
        0x00b8_ab10,
        crate::shader::effect_parameters::init_map(e, crate::word_as(param), 0, 0x18)
    );
    let shader = manager_shader(e, manager, 0x88);
    typed_call!(
        FAMILY,
        0x00ba_3c70,
        crate::shader::effects::set_effect_words(
            e,
            crate::word_as(base),
            0xa,
            crate::word_as(shader),
            crate::word_as(param),
            0
        )
    );
    set_at(e, base + EFFECT_PARAM_LIST, 0xa, param);
    typed_call!(
        FAMILY,
        0x00ba_3b10,
        crate::shader::effects::set_one_input(e, crate::word_as(base), 0xa, 1, 0)
    );
}

// Typed from 00ba4d20
pub fn render_blur(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32, fourth: u32) {
    let base = this.addr();
    let words = [first, second, third, fourth];
    e.vcall(base, 0x10, &args![third]);
    let strength = x87_load32(e.global::<u32>(BLUR_STRENGTH_012003D0));
    let rounded = typed_call!(
        crate::crt::FAMILY,
        0x00ec_9e10,
        crate::crt::arith::ceil(e, strength)
    );
    let rounded = x87_store32(rounded);
    let mut passes = typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, x87_load32(rounded)); registers x87_load32(rounded)).i32();
    if blur_colour_changed(e)
        && e.global::<u8>(BLUR_FLAG_012003CC) != 0
        && e.global::<u8>(BLUR_FLAG_011F94A9) != 0
        && passes < 2
    {
        passes = 2;
    }
    for index in 0..8i32 {
        if index < 1 || index == passes {
            render_sub_effect(e, base, index.cast_unsigned(), words);
        }
    }
    let mut last = 8u32;
    if strength_below_one(e) {
        render_sub_effect(e, base, 0xa, words);
        if strength_below_one(e) {
            typed_call!(FAMILY, 0x00b9_7fa0, crate::shader::state::set_alpha_blend_enable(e, crate::word_as(1u32), 1); words 1u32, 1u32);
            typed_call!(
                FAMILY,
                0x00b9_7ff0,
                crate::shader::state::set_blend(e, 6, 7, 0)
            );
            last = 9;
        }
    }
    render_sub_effect(e, base, last, words);
    if strength_below_one(e) {
        let counter = e.global::<u32>(PASS_COUNTER_011FF9F0).wrapping_sub(1);
        e.set_global(PASS_COUNTER_011FF9F0, counter);
        typed_call!(FAMILY, 0x00b9_7fa0, crate::shader::state::set_alpha_blend_enable(e, crate::word_as(0u32), 0); words 0u32, 0u32);
    }
    e.vcall(base, 0x14, &args![]);
}

// Typed from 00ba4ee0
pub fn inverse_size(e: &mut Engine, this: Ptr, _unused_0: u32) -> u32 {
    let base = this.addr();
    let textures = e.mem.u32(base + 0x2c);
    let mut texture = 0;
    if e.mem.u32(textures) != 0 {
        let holder = e.mem.u32(textures);
        texture = typed_call!(
            FAMILY,
            0x00ba_3780,
            crate::shader::effect_texture::texture(e, crate::word_as(holder))
        );
    }
    let (width, height) = if texture != 0 {
        let textures = e.mem.u32(base + 0x2c);
        let holder = e.mem.u32(textures);
        let texture = typed_call!(
            FAMILY,
            0x00ba_3780,
            crate::shader::effect_texture::texture(e, crate::word_as(holder))
        );
        let width = e.vcall(texture, 0x94, &args![]).u32();
        let width = x87_store32(unsigned_size(e, width));
        let textures = e.mem.u32(base + 0x2c);
        let holder = e.mem.u32(textures);
        let texture = typed_call!(
            FAMILY,
            0x00ba_3780,
            crate::shader::effect_texture::texture(e, crate::word_as(holder))
        );
        let height = e.vcall(texture, 0x98, &args![]).u32();
        (width, unsigned_size(e, height))
    } else {
        let renderer = e.global::<u32>(RENDERER_011F9508);
        let object = e.vcall(renderer, 0xc8, &args![]).u32();
        let width = e.vcall(object, 0x8c, &args![0u32]).u32();
        let width = x87_store32(unsigned_size(e, width));
        let renderer = e.global::<u32>(RENDERER_011F9508);
        let object = e.vcall(renderer, 0xc8, &args![]).u32();
        let height = e.vcall(object, 0x90, &args![0u32]).u32();
        (width, unsigned_size(e, height))
    };
    let height = x87_store32(height);
    let inverse_height = x87_store32(x87_div(1.0, x87_load32(height)));
    let inverse_width = x87_store32(x87_div(1.0, x87_m32(width)));
    let params = e.mem.u32(base + 0x1c);
    let param = e.mem.u32(params);
    let (x, y) = (
        x87_quiet_bits(inverse_width),
        x87_quiet_bits(inverse_height),
    );
    typed_call!(
        FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(param),
            2,
            crate::word_as(x),
            crate::word_as(y),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    let params = e.mem.u32(base + 0x1c);
    let param = e.mem.u32(params + 0x20);
    typed_call!(
        FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(param),
            2,
            crate::word_as(x),
            crate::word_as(y),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    let params = e.mem.u32(base + 0x1c);
    let param = e.mem.u32(params + 0x24);
    let strength = x87_quiet_bits(e.global::<u32>(BLUR_STRENGTH_012003D0));
    let answer = typed_call!(FAMILY, 0x00b8_a790, crate::shader::effect_parameters::set_pixel(e, crate::word_as(param), 2, crate::word_as(x), crate::word_as(y), crate::word_as(strength), crate::word_as(0u32)); registers param, 2u32, x, y, strength, 0u32)
        .u32();
    let strength = x87_quiet_bits(e.global::<u32>(BLUR_STRENGTH_012003D0));
    e.set_global(EFFECT_LEVEL_012003C4, strength);
    answer & 0xffff_ff00
}

// Typed from 00ba5060
pub fn map_index(e: &mut Engine, index: u32) -> u32 {
    e.with_stack(0x2c, |e, local| {
        for (i, word) in [1u32, 0, 2, 3, 6, 7, 8, 9, 4, 5, 10].iter().enumerate() {
            e.mem
                .set_u32(local.addr() + 4 * u32::try_from(i).unwrap(), *word);
        }
        e.mem.u32(
            local
                .addr()
                .wrapping_add(index.wrapping_mul(4))
                .wrapping_sub(4),
        )
    })
}

// Typed from 00ba50d0
pub fn release_global(e: &mut Engine) {
    let object = e.global::<u32>(POINTER_012003F4);
    if object != 0 {
        super::bs_shader::release_reference(e, object);
        e.set_global(POINTER_012003F4, 0u32);
    }
}

// Typed from 00ba5100
pub fn restore(e: &mut Engine, this: Ptr) -> Ret {
    let base = this.addr();
    if e.mem.u32(base + 0x28) != 0 {
        let first = e.mem.u32(base + 0x7c);
        e.vcall(first, 0xa0, &args![]);
        let second = e.mem.u32(base + 0x80);
        e.vcall(second, 0x88, &args![]);
    }
    typed_call!(
        FAMILY,
        0x00e8_14b0,
        crate::shader::d3d_render_state_group::d3d_shader_recreate_renderer_data(e,this); registers this
    )
}

// Typed from 00ba5130
pub fn compile(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(0x2b4, |e, frame| {
        let frame = frame.addr();
        let buffers = ShaderBuffers {
            name: 0xa8,
            path: 0x1ac,
        };
        set_up_sources(
            e,
            frame,
            &[ShaderSource {
                offset: 0x5c,
                words: &[VERTEX_FILE_010B808C, 0, 0],
                cleared: 0x40,
            }],
        );
        let shader = compile_source(
            e,
            base,
            frame,
            &buffers,
            frame + 0x5c,
            VERTEX_OUTPUT_010B807C,
            None,
            VERTEX_PROFILE_010A93E4,
            false,
        );
        super::bs_shader::assign_pointer(e, base + 0x7c, shader);
        let profile = e.call(PIXEL_PROFILE_00B4F380, &args![1u32]).u32();
        set_up_sources(
            e,
            frame,
            &[ShaderSource {
                offset: 0x10,
                words: &[PIXEL_FILE_010B8060, 0, 0],
                cleared: 0x40,
            }],
        );
        let shader = compile_source(
            e,
            base,
            frame,
            &buffers,
            frame + 0x10,
            PIXEL_OUTPUT_010B8050,
            None,
            profile,
            true,
        );
        super::bs_shader::assign_pointer(e, base + 0x80, shader);
    });
}

// Typed from 00ba52b0
pub fn select_pass(e: &mut Engine, this: Ptr, kind: u32) {
    let offset = if kind == 0x41 { 0x78 } else { 0x74 };
    let pass = e.mem.u32(this.addr() + offset);
    e.set_global(CURRENT_PASS_0126F74C, pass);
}

// Typed from 00ba52d0
pub fn element_count(e: &mut Engine) -> u32 {
    let mut count = e.global::<u32>(ELEMENT_COUNT_012003EC); // 00ba52d0: MOV EAX,[012003ec]
    if count == 0 {
        count = if e.global::<i32>(SHADER_MODEL_011F91C0) < 2 {
            0x1au32
        } else {
            0x4e
        };
        e.set_global(ELEMENT_COUNT_012003EC, count); // 00ba52ea: MOV [012003ec],EAX
    }
    count // 00ba52ef: RET with the count in EAX on both paths (00ba52d7 JNZ, 00ba52ea)
}

// Typed from 00ba52f0
pub fn init_constants(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for offset in [0x74u32, 0x78] {
        let pass = e.mem.u32(base + offset);
        e.vcall(base, 0x128, &args![pass]);
    }
}

// Typed from 00ba5320
pub fn set_aspect(e: &mut Engine) {
    let renderer = e.global::<u32>(RENDERER_011F4748);
    let group = e.vcall(renderer, 0xc8, &args![]).u32();
    let width = e.vcall(group, 0x8c, &args![0u32]).u32();
    let width_bits = x87_store32(unsigned_size(e, width));
    let renderer = e.global::<u32>(RENDERER_011F4748);
    let group = e.vcall(renderer, 0xc8, &args![]).u32();
    let width = x87_load32(width_bits);
    let height = e.vcall(group, 0x90, &args![0u32]).u32();
    let height = unsigned_size(e, height);
    let aspect_bits = x87_store32(x87_div(width, height));
    let scale = x87_load32(e.global::<u32>(SCALE_011ADCC8));
    let inverse = x87_div(1.0, scale);
    e.set_global(INVERSE_011ADCCC, x87_store32(inverse));
    let product = x87_mul(inverse, x87_m32(aspect_bits));
    e.set_global(ASPECT_011ADCD0, x87_store32(product));
    e.set_global(ONE_011ADCD4, x87_store32(1.0));
    e.set_global(ONE_011ADCD8, x87_store32(1.0));
}

// Typed from 00ba53c0
pub fn assign_pass(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let slot = this.addr();
    let old = e.mem.u32(slot);
    if old != e.mem.u32(source.addr()) {
        if old != 0 {
            let left = e.mem.u32(old + 0x64).wrapping_sub(1);
            e.mem.set_u32(old + 0x64, left);
            if left == 0 {
                typed_call!(
                    FAMILY,
                    0x00e8_0190,
                    crate::shader::d3d_pass::delete_or_recycle(e, crate::word_as(old))
                );
            }
        }
        let pass = e.mem.u32(source.addr());
        e.mem.set_u32(slot, pass);
        if pass != 0 {
            let held = e.mem.u32(pass + 0x64).wrapping_add(1);
            e.mem.set_u32(pass + 0x64, held);
        }
    }
    this
}

// Typed from 00ba53f0
pub fn construct_shader(e: &mut Engine, this: Ptr, declaration: Ptr) -> Ptr {
    let base = this.addr();
    e.call(BS_SHADER_CONSTRUCT, &args![base]);
    e.mem.set_u32(base, VTABLE_010B80A8);
    for offset in [0x74u32, 0x78, 0x7c, 0x80] {
        e.mem.set_u32(base + offset, 0);
    }
    for offset in (0xecu32..=0x128).step_by(4) {
        e.mem.set_f32(base + offset, 0.0);
    }
    e.mem.set_u32(base + 0x68, 0xe);
    e.mem.set_u8(base + 0x24, 1);
    e.mem.set_u32(base + 0x6c, 0x241);
    super::bs_shader::clear_pass(e, base + 0x74);
    super::bs_shader::clear_pass(e, base + 0x78);
    super::bs_shader::assign_pointer(e, base + 0x28, declaration.addr());
    super::bs_shader::clear_pointer(e, base + 0x7c);
    super::bs_shader::clear_pointer(e, base + 0x80);
    for offset in (0xd4u32..=0x128).step_by(4) {
        e.mem.set_f32(base + offset, 0.0);
    }
    let mut count = e.global::<u32>(ELEMENT_COUNT_012003EC);
    if count == 0 {
        count = if e.global::<i32>(SHADER_MODEL_011F91C0) < 2 {
            0x1a
        } else {
            0x4e
        };
        e.set_global::<u32>(ELEMENT_COUNT_012003EC, count);
    }
    let buffer = allocate_array(e, count, 0x30);
    e.mem.set_u32(base + 0x70, buffer);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(
            e,
            crate::word_as(buffer),
            0,
            crate::word_as(count.wrapping_mul(0x30))
        )
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, crate::word_as(base + 0x84), 0, 0x50)
    );
    this
}
