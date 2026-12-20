//! Image-space shaders. The draw enters through the effect subobject, 0x6c bytes
//! past the shader. Targets and texture dimensions can change during a virtual call.

use super::bs_shader::{assign_pointer, clear_pointer, release_reference};
use super::shader_inline::{compile_source, ShaderBuffers};
use super::{batch, FAMILY};
use crate::scene;
use engine_core::prelude::*;

const RENDERER: u32 = 0x011f_4748;
const DEVICE: u32 = 0x011f_9508;
const CLEAR_BLACK: u32 = 0x011f_9426;
const IMAGE_PASS: u32 = 0x2f6;

// Typed from 00c03a20
/// Release pixel before vertex, then destroy the effect and shader bases.
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, 0x010b_c8f8);
    e.mem.set_u32(base + 0x6c, 0x010b_0318);
    for offset in [0xc8, 0xc4] {
        let program = e.mem.u32(base + offset);
        if program != 0 {
            release_reference(e, program);
        }
    }
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_3d30,
        crate::shader::effect_base::destroy(e, crate::word_as(base + 0x6c))
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_0f10,
        crate::shader::shader_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00c03ae0
/// Both compiles reuse the buffers. A missing pixel profile releases the old pixel shader.
pub fn load(e: &mut Engine, this: Ptr, vertex: u32, pixel: u32, name: u32, vs: u32, ps: u32) {
    let base = this.addr();
    let buffers = ShaderBuffers {
        name: 0,
        path: 0x104,
    };
    e.with_stack(0x208, |e, frame| {
        let program = compile_source(
            e,
            base,
            frame.addr(),
            &buffers,
            vertex,
            0x010b_ca58,
            Some(name),
            vs,
            false,
        );
        assign_pointer(e, base + 0xc4, program);
        if ps == 0 {
            clear_pointer(e, base + 0xc8);
        } else {
            let program = compile_source(
                e,
                base,
                frame.addr(),
                &buffers,
                pixel,
                0x010b_ca4c,
                Some(name),
                ps,
                true,
            );
            assign_pointer(e, base + 0xc8, program);
        }
    });
}

fn target_size(e: &mut Engine, offset: u32) -> u32 {
    let renderer = e.global::<u32>(RENDERER);
    let group = e.vcall(renderer, 0xc8, &[]).u32();
    if group == 0 {
        return 0;
    }
    let buffer = e.vcall(group, 0xb0, &args![0u32]).u32();
    if buffer == 0 {
        0
    } else {
        e.mem.u32(buffer + offset)
    }
}

// Typed from 00c03c80
/// Query height before width, falling back to the current target for missing textures.
pub fn set_vs_constants(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let mut index = 0;
    while index < u32::from(e.mem.u16(base + 0x9e)) {
        let entries = e.mem.u32(base + 0x98);
        let entry = e.mem.u32(entries.wrapping_add(index * 4));
        let texture = if entry == 0 {
            0
        } else {
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00ba_3780,
                crate::shader::effect_texture::texture(e, crate::word_as(entry))
            )
        };
        if e.mem.u32(base + 0xcc) != 0 {
            let (height, width) = if texture == 0 {
                (target_size(e, 0xc), target_size(e, 8))
            } else {
                (
                    e.vcall(texture, 0x98, &[]).u32(),
                    e.vcall(texture, 0x94, &[]).u32(),
                )
            };
            let param = e.mem.u32(base + 0xcc);
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b8_a6e0,
                crate::shader::effect_parameters::texel_offset(
                    e,
                    crate::word_as(param),
                    crate::word_as(index),
                    crate::word_as(width),
                    crate::word_as(height)
                )
            );
        }
        index += 1;
    }
}

// Typed from 00c03d70
/// The slot takes a word, but publishes the shader's own field.
pub fn publish(e: &mut Engine, this: Ptr, _unused: u32) {
    e.set_global(0x0126_f74c, e.mem.u32(this.addr() + 0x5c));
}

// Typed from 00c03d80
/// Hold the rendered texture across the draw and optional target restore. The
/// final clear-colour restore depends on the parameter flags *after* drawing.
pub fn render(e: &mut Engine, effect: Ptr, geometry: u32, _unused: u32, param: u32, restore: u8) {
    let param = if param == 0 { 0x0120_2410 } else { param };
    let first = e.mem.u32(e.mem.u32(effect.addr() + 0x2c));
    let texture = typed_call!(
        scene::FAMILY,
        0x00ba_3770,
        scene::frame::rendered_texture_of(e, Ptr::new(first))
    );
    if texture != 0 {
        e.call(0x00fd_f1c0, &args![texture + 4]);
    }
    let shader = effect.addr().wrapping_sub(0x6c);
    e.mem.set_u32(geometry + 0xc0, shader);
    e.vcall(shader, 0x50, &args![geometry]);
    e.vcall(shader, 0x148, &args![param]);
    typed_call!(FAMILY, 0x00c0_3c80, set_vs_constants(e, Ptr::new(shader)));
    e.with_stack(0x20, |e, frame| {
        let saved = frame.addr();
        let pass = saved + 0x10;
        for offset in [0, 4, 8, 12] {
            e.mem.set_u32(saved + offset, 0);
        }
        let mut flags = e.mem.u32(param + 0x28);
        let black = texture == 0 && e.global::<u8>(CLEAR_BLACK) != 0;
        if black || flags & 1 != 0 {
            e.vcall(e.global::<u32>(DEVICE), 0xb4, &args![saved]);
            let colour = if black {
                flags = 1;
                0x011a_9bd0
            } else {
                param + 0x2c
            };
            e.vcall(e.global::<u32>(DEVICE), 0xac, &args![colour]);
        }
        let renderer = e.global::<u32>(RENDERER);
        if e.mem.u32(renderer + 0x200) == 0 {
            if texture == 0 {
                engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_b890, crate::shader::render_targets::begin_group(e, crate::word_as(flags), 0));
            } else {
                let group = typed_call!(
                    scene::FAMILY,
                    0x00b6_b260,
                    scene::frame::render_target_group(e, Ptr::new(texture))
                );
                engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_b8d0, crate::shader::render_targets::begin_default(e, crate::word_as(flags), crate::word_as(group)));
            }
        }
        let renderer = e.global::<u32>(RENDERER);
        let manager = e.global::<u32>(0x011f_91ac);
        let mut target = if texture == e.mem.u32(manager) {
            manager + 0x308
        } else {
            0
        };
        if texture == 0 && e.global::<u8>(CLEAR_BLACK) != 0 {
            let current = e.vcall(renderer, 0xc8, &[]).u32();
            if current == e.vcall(renderer, 0xcc, &[]).u32() {
                target = 0x011a_d840;
            }
        }
        let renderer = e.global::<u32>(RENDERER);
        if matches!(e.mem.u32(renderer + 0x200), 1 | 2) && e.mem.u8(renderer + 0x208) == 1 {
            e.vcall(renderer, 0x190, &args![target]);
        }
        e.vcall(shader, 0xf4, &args![IMAGE_PASS]);
        typed_call!(super::FAMILY, 0x00ba_8ec0, super::pass_list::construct_pass(e, crate::word_as(pass), geometry, crate::word_as(IMAGE_PASS), crate::word_as(1u32), 0u8, 0u32); words pass, geometry, IMAGE_PASS, 1u32, 0u32, 0u32);
        typed_call!(
            FAMILY,
            0x00b9_94f0,
            batch::render_pass(e, Ptr::new(pass), IMAGE_PASS, 0u32, 0u32, 0u32)
        );
        if texture != 0 && restore != 0 {
            let current = e.vcall(e.global::<u32>(RENDERER), 0xc8, &[]).u32();
            if typed_call!(FAMILY, 0x00b6_b100, super::target_stack::top(e)) != current {
                typed_call!(FAMILY, 0x00b6_b790, super::render_targets::leave_mode(e));
            }
        }
        if e.mem.u8(param + 0x28) & 1 != 0 {
            e.vcall(e.global::<u32>(DEVICE), 0xac, &args![saved]);
        }
        engine_core::typed_call!(crate::shader::FAMILY,0x00ba_8cd0,crate::shader::pass_list::destroy_pass(e,crate::word_as(pass)));
    });
    if texture != 0 {
        release_reference(e, texture);
    }
}

// Typed from 00b8b190
pub fn depth_texture(e: &mut Engine, this: Ptr) -> u32 {
    let depth = this.byte_add(0x204);
    if engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_3780,
        crate::shader::effect_texture::texture(e, crate::word_as(depth))
    ) == 0
    {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00ba_3840,
            crate::shader::effect_texture::borrow(e, crate::word_as(depth), 0x21)
        );
    }
    typed_call!(
        scene::FAMILY,
        0x00ba_3770,
        scene::frame::rendered_texture_of(e, depth)
    )
}

// Typed from 00b8b1e0
pub fn set_screen_pair(e: &mut Engine, _this: u32, pair: u32) {
    for offset in [0, 4] {
        let value = e.mem.u32(pair.wrapping_add(offset));
        e.mem.set_u32(0x0120_23f4 + offset, value);
    }
}

// Typed from 00b8b200
pub fn set_effect_option(e: &mut Engine, _this: Ptr, value: u32) {
    e.set_global::<u8>(0x0120_23f0, value.to_le_bytes()[0]);
}

fn effect_at(e: &Engine, base: u32, index: u32) -> u32 {
    let array = e.mem.u32(base + 8);
    e.mem.u32(array.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 00b8b2e0
pub fn clear_effects(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(4, |e, empty| {
        for index in 0..0x74 {
            let effect = effect_at(e, base, index);
            if effect == 0 {
                continue;
            }
            e.vcall(effect, 0xc, &[]);
            e.vcall(effect, 0, &args![1u32]);
            e.mem.set_u32(empty.addr(), 0);
            typed_call!(
                scene::FAMILY,
                0x00ba_3aa0,
                scene::frame::texture_array_set_at(e, this.byte_add(4), index, empty)
            );
        }
    });
    let mut index = 0u16;
    while index < e.mem.u16(base + 0xe) {
        let array = e.mem.u32(base + 8);
        e.mem.set_u32(array + 4 * u32::from(index), 0);
        index += 1;
    }
    e.mem.set_u16(base + 0xe, 0);
    e.mem.set_u16(base + 0x10, 0);
}

// Typed from 00b8b360
pub fn setup_effects(e: &mut Engine, this: Ptr) {
    for index in 0..0x22 {
        let effect = effect_at(e, this.addr(), index);
        if effect != 0 {
            e.vcall(effect, 8, &args![this, 0u32]);
        }
    }
}

// Typed from 00b8b390
pub fn effect_status(e: &mut Engine, this: Ptr, index: u32) -> u8 {
    let effect = effect_at(e, this.addr(), index);
    if effect == 0 {
        0
    } else {
        e.vcall(effect, 0x18, &[]).u32().to_le_bytes()[0]
    }
}

// Typed from 00b8b3b0
pub fn reload_effects(e: &mut Engine, this: Ptr) {
    for index in 0x22..0x74 {
        let slot = e.mem.u32(this.addr() + 8).wrapping_add(4 * index);
        if e.mem.u32(slot) != 0 {
            let effect = e.mem.u32(slot);
            let shader = if effect == 0 {
                0
            } else {
                effect.wrapping_sub(0x6c)
            };
            e.vcall(shader, 0x120, &[]);
        }
    }
}

// Typed from 00b8b3f0
pub fn count_active(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base + 0x1ec, u32::MAX);
    e.mem.set_u32(base + 0x1e8, 0);
    if e.global::<u8>(0x011a_d884) == 0 {
        return;
    }
    for index in 0..13 {
        let effect = effect_at(e, base, index);
        if effect != 0 && e.vcall(effect, 0x18, &[]).u32().to_le_bytes()[0] != 0 {
            let count = e.mem.u32(base + 0x1e8);
            e.mem.set_u32(base + 0x1e8, count.wrapping_add(1));
            e.mem.set_u32(base + 0x1ec, index);
        }
    }
}

// Typed from 00b8bda0
pub fn enabled_byte(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 4)
}

// Typed from 00b8c690
pub fn release_geometry(e: &mut Engine, this: Ptr) {
    for offset in [0x1f0, 0x1f8, 0x1f4, 0x200] {
        let slot = this.addr() + offset;
        let held = e.mem.u32(slot);
        if held != 0 {
            release_reference(e, held);
            e.mem.set_u32(slot, 0);
        }
    }
}

fn store_override(e: &mut Engine, slot: u32, value: u32) {
    let context = e.tls().wrapping_add(0x2b4);
    let saved = e.mem.u32(context);
    e.mem.set_u32(slot, value);
    e.mem.set_u32(context, saved);
}

// Typed from 00b8cad0
pub fn set_primary_override(e: &mut Engine, this: Ptr, value: u32) {
    store_override(e, this.addr() + 0xac, value);
}

// Typed from 00b8cb00
pub fn set_image_override(e: &mut Engine, this: Ptr, value: u32) {
    store_override(e, this.addr() + 0xb0, value);
}

// Typed from 00b8d440
pub fn has_fog_texture(e: &mut Engine, this: Ptr) -> u32 {
    let third = e.mem.u32(this.addr() + 0x2c).wrapping_add(8);
    if e.mem.u32(third) == 0 {
        return 0;
    }
    let texture = e.mem.u32(third);
    u32::from(
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00ba_3780,
            crate::shader::effect_texture::texture(e, crate::word_as(texture))
        ) != 0,
    )
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00b8_b190, depth_texture(Ptr) -> u32),
        entry!(0x00b8_b1e0, set_screen_pair(u32, u32)),
        entry!(0x00b8_b200, set_effect_option(Ptr, u32)),
        entry!(0x00b8_b2e0, clear_effects(Ptr)),
        entry!(0x00b8_b360, setup_effects(Ptr)),
        entry!(0x00b8_b390, effect_status(Ptr, u32) -> u8),
        entry!(0x00b8_b3b0, reload_effects(Ptr)),
        entry!(0x00b8_b3f0, count_active(Ptr)),
        entry!(0x00b8_bda0, enabled_byte(Ptr) -> u8),
        entry!(0x00b8_c690, release_geometry(Ptr)),
        entry!(0x00b8_cad0, set_primary_override(Ptr, u32)),
        entry!(0x00b8_cb00, set_image_override(Ptr, u32)),
        entry!(0x00b8_d440, has_fog_texture(Ptr) -> u32),
        entry!(0x00c0_3a20, destroy(Ptr)),
        entry!(0x00c0_3ae0, load(Ptr, u32, u32, u32, u32, u32)),
        entry!(0x00c0_3c80, set_vs_constants(Ptr)),
        entry!(0x00c0_3d70, publish(Ptr, u32)),
        entry!(0x00c0_3d80, render(Ptr, u32, u32, u32, u8)),
    ]
}
