//! BSShader: hdr.
use super::FAMILY;
use engine_core::prelude::*;

const VTABLE_010B8C8C: u32 = 0x010b_8c8c;

const DATA_011ADD0C: u32 = 0x011a_dd0c;

const ADAPTED_LIGHT_012005A4: u32 = 0x0120_05a4;

const RENDERER_011F4748: u32 = 0x011f_4748;

const FLAG_011F941F: u32 = 0x011f_941f;

const FLAG_011F9420: u32 = 0x011f_9420;

const TABLE_011ADD48: u32 = 0x011a_dd48;

const TABLE_011ADD88: u32 = 0x011a_dd88;

const TABLE_011ADE88: u32 = 0x011a_de88;

struct HdrParam {
    index: u32,
    map: u32,
    clear_55: bool,
    clear_56: bool,
    set_up: bool,
    constants: Option<Option<(u32, u32)>>,
    effect: (u32, u32),
    param_first: bool,
}

const HDR_PARAMS: [HdrParam; 11] = [
    HdrParam {
        index: 7,
        map: 0,
        clear_55: true,
        clear_56: false,
        set_up: true,
        constants: None,
        effect: (0x88, 0x88),
        param_first: true,
    },
    HdrParam {
        index: 5,
        map: 0x18,
        clear_55: true,
        clear_56: false,
        set_up: true,
        constants: Some(None),
        effect: (0x104, 0xfc),
        param_first: false,
    },
    HdrParam {
        index: 0xc,
        map: 0x18,
        clear_55: false,
        clear_56: false,
        set_up: true,
        constants: Some(None),
        effect: (0x108, 0x110),
        param_first: false,
    },
    HdrParam {
        index: 0xb,
        map: 0x18,
        clear_55: false,
        clear_56: true,
        set_up: true,
        constants: Some(None),
        effect: (0x10c, 0x114),
        param_first: false,
    },
    HdrParam {
        index: 6,
        map: 0x18,
        clear_55: true,
        clear_56: false,
        set_up: true,
        constants: Some(Some((TABLE_011ADE88, 0x90))),
        effect: (0x100, 0x100),
        param_first: false,
    },
    HdrParam {
        index: 0xa,
        map: 0x18,
        clear_55: true,
        clear_56: false,
        set_up: true,
        constants: None,
        effect: (0x11c, 0x11c),
        param_first: false,
    },
    HdrParam {
        index: 9,
        map: 0x18,
        clear_55: true,
        clear_56: true,
        set_up: true,
        constants: None,
        effect: (0x118, 0x118),
        param_first: false,
    },
    HdrParam {
        index: 8,
        map: 0x18,
        clear_55: false,
        clear_56: false,
        set_up: true,
        constants: None,
        effect: (0xf8, 0xf8),
        param_first: false,
    },
    HdrParam {
        index: 2,
        map: 0x18,
        clear_55: false,
        clear_56: false,
        set_up: false,
        constants: None,
        effect: (0xe8, 0xe8),
        param_first: false,
    },
    HdrParam {
        index: 3,
        map: 0x18,
        clear_55: false,
        clear_56: false,
        set_up: false,
        constants: None,
        effect: (0xec, 0xec),
        param_first: false,
    },
    HdrParam {
        index: 4,
        map: 0x18,
        clear_55: false,
        clear_56: false,
        set_up: false,
        constants: None,
        effect: (0xf0, 0xf0),
        param_first: false,
    },
];

const TEXTURE_MANAGER_011F91A8: u32 = 0x011f_91a8;

const D3D_RENDERER_011F9508: u32 = 0x011f_9508;

const IMAGE_SPACE_MANAGER_011F91AC: u32 = 0x011f_91ac;

const DEBUG_TEXTURES_012005A0: u32 = 0x0120_05a0;

const FLAG_012005A2: u32 = 0x0120_05a2;

const TWO_TO_32_01099378: u32 = 0x0109_9378;

const LEVEL_012003C4: u32 = 0x0120_03c4;

const VALUE_012003C8: u32 = 0x0120_03c8;

const VALUE_011ADBD4: u32 = 0x011a_dbd4;
const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

use super::effects::set_at;

fn reciprocal(e: &mut Engine, size: u32) -> u32 {
    let mut value = f64::from(size.cast_signed());
    if (size.cast_signed()) < 0 {
        value = x87_add(value, x87_m32(e.global::<u32>(TWO_TO_32_01099378)));
    }
    x87_store32(x87_div(1.0, value))
}

fn set_texel_size(e: &mut Engine, param: u32, holder: u32) {
    let first = typed_call!(
        FAMILY,
        0x00ba_3780,
        crate::shader::effect_texture::texture(e, crate::word_as(holder))
    );
    let second = typed_call!(
        FAMILY,
        0x00ba_3780,
        crate::shader::effect_texture::texture(e, crate::word_as(holder))
    );
    let height = e.vcall(first, 0x98, &args![]).u32();
    let inverse_height = reciprocal(e, height);
    let width = e.vcall(second, 0x94, &args![]).u32();
    let inverse_width = reciprocal(e, width);
    typed_call!(
        FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(param),
            2,
            crate::word_as(inverse_width),
            crate::word_as(inverse_height),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
}

fn set_tex_offset(e: &mut Engine, param: u32, height_holder: u32, width_holder: u32) {
    let first = typed_call!(
        FAMILY,
        0x00ba_3780,
        crate::shader::effect_texture::texture(e, crate::word_as(height_holder))
    );
    let second = typed_call!(
        FAMILY,
        0x00ba_3780,
        crate::shader::effect_texture::texture(e, crate::word_as(width_holder))
    );
    let height = e.vcall(first, 0x98, &args![]).u32();
    let width = e.vcall(second, 0x94, &args![]).u32();
    typed_call!(
        FAMILY,
        0x00b8_a6e0,
        crate::shader::effect_parameters::texel_offset(
            e,
            crate::word_as(param),
            crate::word_as(0u32),
            crate::word_as(width),
            crate::word_as(height)
        )
    );
}

fn debug_texture(e: &mut Engine, holder: u32) {
    let texture = typed_call!(
        FAMILY,
        0x00ba_3780,
        crate::shader::effect_texture::texture(e, crate::word_as(holder))
    );
    let shader = typed_call!(
        FAMILY,
        0x00b5_5560,
        crate::shader::manager::get_shader(e, 9)
    )
    .addr();
    typed_call!(
        FAMILY,
        0x00bd_22c0,
        crate::shader::debug_passes::set_texture(
            e,
            crate::word_as(shader),
            crate::word_as(texture)
        )
    );
}

fn render_effect(e: &mut Engine, effect: u32, geometry: u32, renderer: u32, param: u32) {
    e.vcall(effect, 4, &args![geometry, renderer, param, 1u32]);
}

fn set_texture(e: &mut Engine, effect: u32, index: u32, holder: u32, filter: u32) {
    typed_call!(
        crate::scene::FAMILY,
        0x00ba_3cb0,
        crate::scene::frame::effect_set_texture(
            e,
            crate::word_as(effect),
            crate::word_as(index),
            crate::word_as(holder),
            crate::word_as(filter)
        )
    );
}

fn sub_effect(e: &Engine, this: u32, index: u32) -> (u32, u32) {
    let effect = e.mem.u32(e.mem.u32(this + 0xc) + 4 * index);
    let param = e.mem.u32(e.mem.u32(this + 0x1c) + 4 * index);
    (effect, param)
}

fn device_state(e: &mut Engine, value: u32) {
    let renderer = e.global::<u32>(RENDERER_011F4748);
    let device = e.mem.u32(renderer + 0x288);
    e.vcall(device, 0x114, &args![0u32, 0xau32, value]);
}
// Typed from 00bad400
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_010B8C8C);
    for index in 0..0xdu32 {
        let element = e.mem.u32(base + 0x1c).wrapping_add(4 * index);
        if e.mem.u32(element) != 0 {
            let parameter = e.mem.u32(element);

            if parameter != 0 {
                e.vcall(parameter, 0, &args![1u32]);
            }
            set_at(e, base + 0x18, index, 0);
        }
    }
    typed_call!(
        FAMILY,
        0x00ba_3d30,
        crate::shader::effect_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00bad4a0
pub fn clear_adapted_light(e: &mut Engine) {
    let texture = typed_call!(
        FAMILY,
        0x00ba_3780,
        crate::shader::effect_texture::texture(e, crate::word_as(ADAPTED_LIGHT_012005A4))
    );
    if texture != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_39a0,
            crate::scene::frame::return_rendered_texture(e, crate::word_as(ADAPTED_LIGHT_012005A4))
        );
        typed_call!(
            FAMILY,
            0x00ba_38b0,
            crate::shader::effect_texture::clear(e, crate::word_as(ADAPTED_LIGHT_012005A4))
        );
    }
}

// Typed from 00bad500
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_4080,
        crate::shader::effect_passes::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, VTABLE_010B8C8C);
    e.mem.set_u32(base + 0x6c, DATA_011ADD0C);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(e, crate::word_as(base + 0x28), 3)
    );
    this
}

// Typed from 00bad580
pub fn setup(e: &mut Engine, this: Ptr, manager: u32, _unused_1: u32) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_3f90,
        crate::shader::effect_passes::resize(e, crate::word_as(base), 0xd)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(e, crate::word_as(base + 0x28), 3)
    );
    let mut aniso = 0u8;
    if e.global::<u8>(FLAG_011F941F) != 0 && e.global::<u8>(FLAG_011F9420) != 0 {
        let renderer = e.global::<u32>(RENDERER_011F4748);
        let object = e.vcall(renderer, 0xc8, &args![]).u32();
        if e.vcall(object, 0x8c, &args![0u32]).u32() <= 0x500 {
            aniso = 1;
        }
    }
    e.mem.set_u8(base + 0x68, aniso);
    for spec in &HDR_PARAMS {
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
                crate::word_as(spec.map)
            )
        );
        if spec.clear_55 {
            e.mem.set_u8(param + 0x55, 0);
        }
        if spec.clear_56 {
            e.mem.set_u8(param + 0x56, 0);
        }
        if spec.set_up {
            typed_call!(
                FAMILY,
                0x00b8_a7c0,
                crate::shader::effect_parameters::select_map(e, crate::word_as(param))
            );
        }
        let offset = match spec.constants {
            Some(None) => {
                let (table, size, offset) = if e.global::<u8>(FLAG_011F941F) != 0 {
                    (TABLE_011ADD48, 0x40u32, spec.effect.0)
                } else {
                    (TABLE_011ADD88, 0x100, spec.effect.1)
                };
                typed_call!(
                    FAMILY,
                    0x00b8_a8b0,
                    crate::shader::effect_parameters::copy_range(
                        e,
                        crate::word_as(param),
                        3,
                        crate::word_as(table),
                        crate::word_as(size)
                    )
                );
                offset
            }
            Some(Some((table, size))) => {
                typed_call!(
                    FAMILY,
                    0x00b8_a8b0,
                    crate::shader::effect_parameters::copy_range(
                        e,
                        crate::word_as(param),
                        3,
                        crate::word_as(table),
                        crate::word_as(size)
                    )
                );
                spec.effect.0
            }
            None => spec.effect.0,
        };
        if spec.param_first {
            set_at(e, base + 0x18, spec.index, param);
        }
        let effect = e.mem.u32(e.mem.u32(manager + 8) + offset);
        typed_call!(
            FAMILY,
            0x00ba_3c70,
            crate::shader::effects::set_effect_words(
                e,
                crate::word_as(base),
                crate::word_as(spec.index),
                crate::word_as(effect),
                crate::word_as(param),
                0
            )
        );
        if !spec.param_first {
            set_at(e, base + 0x18, spec.index, param);
        }
    }
}

// Typed from 00badb90
pub fn render(e: &mut Engine, this: Ptr, geometry: u32, renderer: u32, param: u32, _unused_3: u32) {
    let base = this.addr();
    e.with_stack(0x60, |e, frame| {

        let frame = frame.addr();
        let t1 = frame + 0x10;
        let t2 = frame + 0x20;
        let t3 = frame + 0x30;
        let t5 = frame + 0x40;
        let t4 = frame + 0x50;
        if e.mem.u8(base + 5) != 0 {
            let changed = e.vcall(base, 0x1c, &args![param]).u32();
            e.mem.set_u8(base + 5, super::low8(changed));
        }
        typed_call!(FAMILY, 0x00ba_3840, crate::shader::effect_texture::borrow(e, crate::word_as(t2), 0));
        let source = e.mem.u32(e.mem.u32(base + 0x2c) + 4);
        let rendered = typed_call!(crate::scene::FAMILY, 0x00ba_3770, crate::scene::frame::rendered_texture_of(e, crate::word_as(source)));
        typed_call!(crate::scene::FAMILY, 0x00ba_37a0, crate::scene::frame::set_texture(e, crate::word_as(t1), crate::word_as(rendered)));
        let target = typed_call!(FAMILY, 0x00ba_3780, crate::shader::effect_texture::texture(e, crate::word_as(t2)));
        let mut width = e.vcall(target, 0x94, &args![]).i32();
        let target = typed_call!(FAMILY, 0x00ba_3780, crate::shader::effect_texture::texture(e, crate::word_as(t2)));
        let mut height = e.vcall(target, 0x98, &args![]).i32();
        let flag = u32::from(e.global::<u8>(FLAG_011F941F) != 0);
        if e.mem.u8(base + 0x68) != 0 {
            for offset in 0..3u32 {
                e.mem.set_u8(t5 + offset, 0);
            }
            for offset in [4u32, 8, 0xc] {
                e.mem.set_u32(t5 + offset, 0);
            }
            let (effect, effect_param) = sub_effect(e, base, 7);
            typed_call!(FAMILY, 0x00ba_3840, crate::shader::effect_texture::borrow(e, crate::word_as(t5), 1));
            set_texture(e, effect, 0, t5, 0);
            set_texture(e, effect, 1, t1, 7);
            device_state(e, 8);
            set_tex_offset(e, effect_param, t1, t1);
            render_effect(e, effect, geometry, renderer, effect_param);
            set_texture(e, effect, 0, t2, 0);
            set_texture(e, effect, 1, t5, 0);
            set_tex_offset(e, effect_param, t2, t1);
            let input = e.mem.u32(e.mem.u32(effect + 0x2c) + 4);
            e.mem.set_u8(input, 1);
            render_effect(e, effect, geometry, renderer, effect_param);
            device_state(e, 1);
            typed_call!(crate::scene::FAMILY, 0x00ba_39a0, crate::scene::frame::return_rendered_texture(e, crate::word_as(t5)));
            typed_call!(crate::scene::FAMILY, 0x00ba_3a00, crate::scene::frame::image_space_texture_destruct(e, crate::word_as(t5)));
        } else {
            let (effect, effect_param) = sub_effect(e, base, 5);
            set_texture(e, effect, 0, t2, 0);
            set_texture(e, effect, 1, t1, flag);
            set_texel_size(e, effect_param, t1);
            render_effect(e, effect, geometry, renderer, effect_param);
        }
        if e.global::<u8>(DEBUG_TEXTURES_012005A0) != 0 {
            debug_texture(e, t1);
        }
        let assigned = typed_call!(FAMILY, 0x00ba_3940, crate::shader::effect_texture::assign(e, crate::word_as(t1), crate::word_as(t2))).addr();
        typed_call!(FAMILY, 0x00ba_3940, crate::shader::effect_texture::assign(e, crate::word_as(t3), crate::word_as(assigned)));
        while width > 1 || height > 1 {
            width = (width / 4).max(1);
            height = (height / 4).max(1);
            let manager = e.global::<u32>(TEXTURE_MANAGER_011F91A8);
            let d3d = e.global::<u32>(D3D_RENDERER_011F9508);
            let borrowed = typed_call!(FAMILY, 0x00b6_d5e0, crate::shader::texture_pool::borrow(e, crate::word_as(manager), crate::word_as(d3d), crate::word_as(width.cast_unsigned()), crate::word_as(height.cast_unsigned()), 4, 0x71, 0, 0, 0, 0, 0));
            typed_call!(crate::scene::FAMILY, 0x00ba_37a0, crate::scene::frame::set_texture(e, crate::word_as(t2), crate::word_as(borrowed)));
            typed_call!(FAMILY, 0x00ba_3750, crate::shader::misc::set_borrowed_byte(e, crate::word_as(t2), 1));
            if height > 1 || width > 1 {
                let (effect, effect_param) = sub_effect(e, base, 5);
                set_texture(e, effect, 0, t2, 0);
                set_texture(e, effect, 1, t1, flag);
                set_texel_size(e, effect_param, t1);
                render_effect(e, effect, geometry, renderer, effect_param);
                let source = e.mem.u32(e.mem.u32(base + 0x2c) + 4);
                let source_texture = typed_call!(FAMILY, 0x00ba_3780, crate::shader::effect_texture::texture(e, crate::word_as(source)));
                if typed_call!(FAMILY, 0x00ba_3780, crate::shader::effect_texture::texture(e, crate::word_as(t1))) != source_texture {
                    let kept = typed_call!(FAMILY, 0x00ba_3780, crate::shader::effect_texture::texture(e, crate::word_as(t3)));
                    if typed_call!(FAMILY, 0x00ba_3780, crate::shader::effect_texture::texture(e, crate::word_as(t1))) != kept {
                        typed_call!(crate::scene::FAMILY, 0x00ba_39a0, crate::scene::frame::return_rendered_texture(e, crate::word_as(t1)));
                    }
                }
                typed_call!(FAMILY, 0x00ba_3940, crate::shader::effect_texture::assign(e, crate::word_as(t1), crate::word_as(t2)));
            }
        }
        let light = typed_call!(FAMILY, 0x00ba_3780, crate::shader::effect_texture::texture(e, crate::word_as(ADAPTED_LIGHT_012005A4)));
        let last_param = if light == 0 {
            let (effect, effect_param) = sub_effect(e, base, 0xc);
            set_texture(e, effect, 0, t2, 0);
            set_texture(e, effect, 1, t1, flag);
            set_texel_size(e, effect_param, t2);
            render_effect(e, effect, geometry, renderer, effect_param);
            effect_param
        } else {
            let (effect, effect_param) = sub_effect(e, base, 0xb);
            set_texture(e, effect, 0, t2, 0);
            set_texture(e, effect, 1, t1, flag);
            set_texture(e, effect, 2, ADAPTED_LIGHT_012005A4, 0);
            set_texel_size(e, effect_param, t2);
            render_effect(e, effect, geometry, renderer, effect_param);
            typed_call!(crate::scene::FAMILY, 0x00ba_39a0, crate::scene::frame::return_rendered_texture(e, crate::word_as(ADAPTED_LIGHT_012005A4)));
            effect_param
        };
        typed_call!(FAMILY, 0x00ba_3940, crate::shader::effect_texture::assign(e, crate::word_as(ADAPTED_LIGHT_012005A4), crate::word_as(t2)));
        typed_call!(FAMILY, 0x00ba_3840, crate::shader::effect_texture::borrow(e, crate::word_as(t4), 2));
        let data = e.mem.u32(base + 0x6c);
        let level = x87_load32(e.mem.u32(data + 4));
        let truncated = typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, level); registers level).i32();
        let level = truncated.wrapping_sub(1).clamp(0, 6).cast_unsigned();
        let copied = x87_quiet_bits(e.mem.u32(data + 0x1c));
        e.set_global(VALUE_012003C8, copied);
        let copied = x87_quiet_bits(e.mem.u32(e.mem.u32(base + 0x6c) + 0x18));
        e.set_global(VALUE_011ADBD4, copied);
        e.set_global(LEVEL_012003C4, x87_store32(f64::from(level.cast_signed() + 1)));
        let manager = e.global::<u32>(IMAGE_SPACE_MANAGER_011F91AC);
        let effect = e.mem.u32(e.mem.u32(manager + 8) + 4 * level + 0x5c);
        set_texture(e, effect, 0, t3, 0);
        set_texture(e, effect, 1, t3, 0);
        set_texture(e, effect, 2, t4, 0);
        if level <= 6 {
            set_texture(e, effect, 3, ADAPTED_LIGHT_012005A4, 0);
        }
        render_effect(e, effect, geometry, renderer, last_param);
        let effect = if e.global::<u8>(FLAG_012005A2) != 0 {
            e.mem.u32(e.mem.u32(base + 0xc) + 0x10)
        } else {
            e.mem.u32(e.mem.u32(base + 0xc) + 0xc)
        };
        let textures = e.mem.u32(base + 0x2c);
        let first = e.mem.u32(textures);
        let final_param = e.mem.u32(e.mem.u32(base + 0x1c) + 8);
        set_texture(e, effect, 0, first, 0);
        set_texture(e, effect, 1, t3, flag);
        let second = e.mem.u32(e.mem.u32(base + 0x2c) + 4);
        set_texture(e, effect, 2, second, 0);
        set_texture(e, effect, 3, ADAPTED_LIGHT_012005A4, 0);
        render_effect(e, effect, geometry, renderer, final_param);
        if e.global::<u8>(DEBUG_TEXTURES_012005A0) != 0 {
            debug_texture(e, t3);
            debug_texture(e, ADAPTED_LIGHT_012005A4);
            debug_texture(e, t4);
        }
        typed_call!(crate::scene::FAMILY, 0x00ba_39a0, crate::scene::frame::return_rendered_texture(e, crate::word_as(t3)));
        typed_call!(crate::scene::FAMILY, 0x00ba_39a0, crate::scene::frame::return_rendered_texture(e, crate::word_as(t4)));
        let light = typed_call!(FAMILY, 0x00ba_3780, crate::shader::effect_texture::texture(e, crate::word_as(ADAPTED_LIGHT_012005A4)));
        if typed_call!(FAMILY, 0x00ba_3780, crate::shader::effect_texture::texture(e, crate::word_as(t1))) != light {
            typed_call!(crate::scene::FAMILY, 0x00ba_39a0, crate::scene::frame::return_rendered_texture(e, crate::word_as(t1)));
        }
        for holder in [t4, t3, t2, t1] {
            typed_call!(crate::scene::FAMILY, 0x00ba_3a00, crate::scene::frame::image_space_texture_destruct(e, crate::word_as(holder)));
        }
    });
}
