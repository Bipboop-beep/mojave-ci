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
    e.call(0x00ba_3d30, &args![base + 0x6c]);
    e.call(0x00be_0f10, &args![base]);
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
            e.call(0x00ba_3780, &args![entry]).u32()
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
            e.call(0x00b8_a6e0, &args![param, index, width, height]);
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
                e.call(0x00b6_b890, &args![flags, 0u32]);
            } else {
                let group = typed_call!(
                    scene::FAMILY,
                    0x00b6_b260,
                    scene::frame::render_target_group(e, Ptr::new(texture))
                );
                e.call(0x00b6_b8d0, &args![flags, group]);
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
        e.call(
            0x00ba_8ec0,
            &args![pass, geometry, IMAGE_PASS, 1u32, 0u32, 0u32],
        );
        typed_call!(
            FAMILY,
            0x00b9_94f0,
            batch::render_pass(e, Ptr::new(pass), IMAGE_PASS, 0u32, 0u32, 0u32)
        );
        if texture != 0 && restore != 0 {
            let current = e.vcall(e.global::<u32>(RENDERER), 0xc8, &[]).u32();
            if e.call(0x00b6_b100, &[]).u32() != current {
                e.call(0x00b6_b790, &[]);
            }
        }
        if e.mem.u8(param + 0x28) & 1 != 0 {
            e.vcall(e.global::<u32>(DEVICE), 0xac, &args![saved]);
        }
        e.call(0x00ba_8cd0, &args![pass]);
    });
    if texture != 0 {
        release_reference(e, texture);
    }
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c0_3a20, destroy(Ptr)),
        entry!(0x00c0_3ae0, load(Ptr, u32, u32, u32, u32, u32)),
        entry!(0x00c0_3c80, set_vs_constants(Ptr)),
        entry!(0x00c0_3d70, publish(Ptr, u32)),
        entry!(0x00c0_3d80, render(Ptr, u32, u32, u32, u8)),
    ]
}
