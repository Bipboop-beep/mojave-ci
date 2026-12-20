//! BSShader: noise passes.
use super::FAMILY;
use engine_core::prelude::*;

const VTABLE_010B7E6C: u32 = 0x010b_7e6c;

const EFFECT_011FFE44: u32 = 0x011f_fe44;

const TABLE_011AD900: u32 = 0x011a_d900;

const FLOATS_011FFE4C: u32 = 0x011f_fe4c;

const SEED_011F9410: u32 = 0x011f_9410;
const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

use super::effects::set_at;

fn sub_effect(e: &Engine, this: u32, index: u32) -> u32 {
    let effect = e.mem.u32(e.mem.u32(this + 0xc) + 4 * index);
    if effect == 0 || effect.wrapping_sub(0x6c) == 0 {
        0
    } else {
        effect
    }
}

fn set_common_constants(e: &mut Engine, param: u32) {
    let float = |e: &Engine, addr: u32| x87_quiet_bits(e.global::<u32>(addr));
    for (index, first) in [(0u32, 0x011f_fe4cu32), (1, 0x011f_fe5c), (2, 0x011f_fe6c)] {
        let x = float(e, first);
        let y = float(e, first + 4);
        typed_call!(
            FAMILY,
            0x00b8_a790,
            crate::shader::effect_parameters::set_pixel(
                e,
                crate::word_as(param),
                crate::word_as(index),
                crate::word_as(x),
                crate::word_as(y),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
    }
    let x = float(e, 0x011f_fe48);
    typed_call!(
        FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(param),
            3,
            crate::word_as(x),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
}

fn fill_tables(e: &mut Engine, this: Ptr) {
    let value = X87Ext::load32(e.global::<u32>(SEED_011F9410));
    let bits = x87_fistp64_chop(value).to_le_bytes();
    let initial = u32::from_le_bytes(bits[..4].try_into().unwrap());
    typed_call!(FAMILY, 0x00b9_b400, seed(e, this, initial));
    e.mem.set_u8(this.addr() + 0x2b8, 1);
}
// Typed from 00b9b400
pub fn seed(e: &mut Engine, this: Ptr, seed: u32) {
    let start = seed.wrapping_mul(0x5391_313d).wrapping_add(0x22fc_2945) >> 24;
    for index in 0..0x100u32 {
        let byte = e.mem.u8(TABLE_011AD900 + ((index + start) & 0xff));
        e.mem.set_u8(this.addr() + 0x198 + index, byte);
        e.mem.set_u8(this.addr() + 0x98 + index, byte);
    }
}

// Typed from 00b9b450
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_010B7E6C);
    for index in 0..2u32 {
        let element = e.mem.u32(base + 0x1c) + 4 * index;
        if e.mem.u32(element) != 0 {
            let param = e.mem.u32(element);
            if param != 0 {
                e.vcall(param, 0, &args![1u32]);
            }
            set_at(e, base + 0x18, index, 0);
        }
    }
    for offset in [0x88u32, 0x78, 0x68, 0x58] {
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3a00,
            crate::scene::frame::image_space_texture_destruct(e, crate::word_as(base + offset))
        );
    }
    typed_call!(
        FAMILY,
        0x00ba_3d30,
        crate::shader::effect_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00b9b540
pub fn update(e: &mut Engine, this: Ptr, first: u32, second: u32, active: u32, _unused_3: u32) {
    let base = this.addr();
    if e.mem.u8(base + 5) != 0 {
        let value = e.vcall(base, 0x1c, &args![active]).u8();
        e.mem.set_u8(base + 5, value);
    }
    let borrowed = base + 0x68;
    typed_call!(
        FAMILY,
        0x00ba_3840,
        crate::shader::effect_texture::borrow(e, crate::word_as(borrowed), 0x32)
    );
    let effect = sub_effect(e, base, 0);
    let param = e.mem.u32(e.mem.u32(base + 0x1c));
    set_common_constants(e, param);
    let float = |e: &Engine, addr: u32| x87_quiet_bits(e.global::<u32>(addr));
    for (index, first_float) in [(4u32, 0x011f_fe7cu32), (5, 0x011f_fe8c)] {
        let x = float(e, first_float);
        let y = float(e, first_float + 4);
        let z = float(e, first_float + 8);
        typed_call!(
            FAMILY,
            0x00b8_a790,
            crate::shader::effect_parameters::set_pixel(
                e,
                crate::word_as(param),
                crate::word_as(index),
                crate::word_as(x),
                crate::word_as(y),
                crate::word_as(z),
                crate::word_as(0u32)
            )
        );
    }
    typed_call!(
        crate::scene::FAMILY,
        0x00ba_3cb0,
        crate::scene::frame::effect_set_texture(
            e,
            crate::word_as(effect),
            0,
            crate::word_as(borrowed),
            0
        )
    );
    let texture_1 = e.mem.u32(e.mem.u32(base + 0x2c) + 4);
    typed_call!(
        crate::scene::FAMILY,
        0x00ba_3cb0,
        crate::scene::frame::effect_set_texture(
            e,
            crate::word_as(effect),
            1,
            crate::word_as(texture_1),
            1
        )
    );
    for index in 0..2u32 {
        let texture = e.mem.u32(e.mem.u32(base + 0x2c) + 4 * index);
        typed_call!(
            FAMILY,
            0x00ba_3760,
            crate::shader::misc::set_word_at_c(e, crate::word_as(texture), 3)
        );
    }
    e.vcall(effect, 4, &args![first, second, param, 1u32]);
    let effect = sub_effect(e, base, 1);
    let param = e.mem.u32(e.mem.u32(base + 0x1c) + 4);
    set_common_constants(e, param);
    let texture_0 = e.mem.u32(e.mem.u32(base + 0x2c));
    typed_call!(
        crate::scene::FAMILY,
        0x00ba_3cb0,
        crate::scene::frame::effect_set_texture(
            e,
            crate::word_as(effect),
            0,
            crate::word_as(texture_0),
            0
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x00ba_3cb0,
        crate::scene::frame::effect_set_texture(
            e,
            crate::word_as(effect),
            1,
            crate::word_as(borrowed),
            0
        )
    );
    for index in 0..2u32 {
        let texture = e.mem.u32(e.mem.u32(base + 0x2c) + 4 * index);
        typed_call!(
            FAMILY,
            0x00ba_3760,
            crate::shader::misc::set_word_at_c(e, crate::word_as(texture), 3)
        );
    }
    e.vcall(effect, 4, &args![first, second, param, 1u32]);
    typed_call!(
        crate::scene::FAMILY,
        0x00ba_39a0,
        crate::scene::frame::return_rendered_texture(e, crate::word_as(borrowed))
    );
}

// Typed from 00b9b7f0
pub fn active(e: &mut Engine, this: Ptr) {
    fill_tables(e, this);
}

// Typed from 00b9b830
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_4080,
        crate::shader::effect_passes::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, VTABLE_010B7E6C);
    for block in [0x58u32, 0x68, 0x78, 0x88] {
        for byte in 0..3u32 {
            e.mem.set_u8(base + block + byte, 0);
        }
        for word in [4u32, 8, 0xc] {
            e.mem.set_u32(base + block + word, 0);
        }
    }
    e.set_global(EFFECT_011FFE44, base);
    e.mem.set_u8(base + 0x2b8, 0);
    for index in 0..0x100u32 {
        let byte = e.mem.u8(TABLE_011AD900 + index);
        e.mem.set_u8(base + 0x198 + index, byte);
        e.mem.set_u8(base + 0x98 + index, byte);
    }
    for group in 0..5u32 {
        for word in 0..3u32 {
            e.mem.set_u32(FLOATS_011FFE4C + 0x10 * group + 4 * word, 0);
        }
    }
    this
}

// Typed from 00b9b950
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
        crate::nimain::old_screen_space::element_array_set_size(e, crate::word_as(base + 0x28), 4)
    );
    if e.mem.u8(base + 0x2b8) == 0 {
        fill_tables(e, this);
    }
    for index in 0..2u32 {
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
            crate::shader::effect_parameters::init_map(e, crate::word_as(param), 3, 6)
        );
        e.mem.set_u8(param + 0x55, 0);
        set_at(e, base + 0x18, index, param);
        let effect = e.mem.u32(e.mem.u32(manager + 8) + 0x1c8 + 4 * index);
        typed_call!(
            FAMILY,
            0x00ba_3c70,
            crate::shader::effects::set_effect_words(
                e,
                crate::word_as(base),
                crate::word_as(index),
                crate::word_as(effect),
                crate::word_as(param),
                0
            )
        );
    }
}

// Typed from 00b9bac0
pub fn render(e: &mut Engine, this: Ptr, _unused_0: u32) -> bool {
    if e.mem.u8(this.addr() + 0x2b8) == 0 {
        fill_tables(e, this);
    }
    true
}
