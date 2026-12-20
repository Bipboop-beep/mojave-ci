//! BSShader: screen quad.
use super::FAMILY;
use engine_core::prelude::*;

const VTABLE_010BCA64: u32 = 0x010b_ca64;

const SET_UP_00BE0870: u32 = 0x00be_0870;

const SHADER_VTABLE_010BC8F8: u32 = 0x010b_c8f8;

const EFFECT_PART_VTABLE_010B0318: u32 = 0x010b_0318;

const RENDERER_011F9508: u32 = 0x011f_9508;

const CURRENT_PASS_0126F74C: u32 = 0x0126_f74c;

const CURRENT_GEOMETRY_011F91E0: u32 = 0x011f_91e0;

const DEFAULT_011F4288: u32 = 0x011f_4288;

const MEMORY_DEALLOCATE_00AA4060: u32 = 0x00aa_4060;
const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const MEMORY_MANAGER: u32 = 0x011f_6238;

fn stage_release(e: &mut Engine, stage: u32) {
    if stage != 0 {
        let left = e.mem.u32(stage + 0x60).wrapping_sub(1);
        e.mem.set_u32(stage + 0x60, left);
        if left == 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00e7_ecd0,
                crate::dispatch::runtime_objects::ni_fixed_string_update_body(
                    e,
                    crate::word_as(stage)
                )
            );
        }
    }
}

fn pass_render_state(e: &mut Engine, pass: u32, state: u32, value: u32) {
    if e.mem.u32(pass + 0x30) == 0 {
        let block = typed_call!(
            FAMILY,
            0x00e7_f5d0,
            crate::shader::d3d_render_state_group::render_state_group_get_free(e)
        );
        e.mem.set_u32(pass + 0x30, block);
    }
    let block = e.mem.u32(pass + 0x30);
    typed_call!(FAMILY, 0x00e7_f430, crate::shader::d3d_render_state_group::render_state_group_set_state(e, crate::word_as(block), crate::word_as(state), crate::word_as(value), crate::word_as(1u32)); words block, state, value, 1u32);
}

fn assign_from(e: &mut Engine, slot: u32, source: u32) {
    let old = e.mem.u32(slot);
    if old == e.mem.u32(source) {
        return;
    }
    if old != 0 {
        super::bs_shader::release_reference(e, old);
    }
    let object = e.mem.u32(source);
    e.mem.set_u32(slot, object);
    if object != 0 {
        e.call(IMPORT_INTERLOCKED_INCREMENT, &args![object + 4]);
    }
}

fn hold_stage(e: &mut Engine, held: u32, next: u32) -> u32 {
    if held == next {
        return held;
    }
    stage_release(e, held);
    if next != 0 {
        let count = e.mem.u32(next + 0x60).wrapping_add(1);
        e.mem.set_u32(next + 0x60, count);
    }
    next
}

fn set_to_null(e: &mut Engine, array: u32, index: u32) {
    e.with_stack(4, |e, local| {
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
// Typed from 00c04030
pub fn create_declaration(e: &mut Engine, this: Ptr) {
    let renderer = e.global::<u32>(RENDERER_011F9508);
    let declaration = typed_call!(
        FAMILY,
        0x00e7_6700,
        crate::shader::d3d_xenon_decl::xenon_shader_declaration_create(
            e,
            crate::word_as(renderer),
            2,
            1
        )
    )
    .addr();
    e.vcall(declaration, 0x8c, &args![0u32, 0u32, 0u32, 2u32, 0u32]);
    e.vcall(declaration, 0x8c, &args![1u32, 7u32, 5u32, 1u32, 0u32]);
    e.vcall(declaration, 0xb4, &args![]);
    e.vcall(this.addr(), 0xc0, &args![declaration]);
}

// Typed from 00c04090
pub fn assign_parameters(e: &mut Engine, this: Ptr, param: u32) {
    let base = this.addr();
    assign_from(e, base + 0x34, param + 0x4c);
    assign_from(e, base + 0x30, param + 0x50);
    e.mem.set_u32(base + 0xcc, param);
}

// Typed from 00c04120
pub fn create_pass(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    let pass_slot = base + 0x5c;
    e.with_stack(4, |e, local| {
        let local = local.addr();
        engine_core::typed_call!(crate::shader::FAMILY, 0x00e8_04d0, crate::shader::decal_passes::new_pass(e, crate::word_as(pass_slot)));
        let mut index = 0u32;
        while index < u32::from(e.mem.u16(base + 0x9c)) {
            typed_call!(
                FAMILY,
                0x00e7_edf0,
                crate::shader::d3d_shader_declaration::create_new_stage(e, crate::word_as(local))
            );
            let stage = e.mem.u32(local);
            engine_core::typed_call!(crate::shader::FAMILY, 0x00be_0cf0, crate::shader::shader_base::setup_stage(e, crate::word_as(stage), crate::word_as(index), 3, 2, crate::word_as(1u32)); words stage, index, 3u32, 2u32, 1u32);
            let pass = e.mem.u32(pass_slot);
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
            index += 1;
        }
        for (state, value) in [(7u32, 0u32), (0xe, 0), (0x1b, 0), (0xf, 0), (0xa8, 0xf)] {
            let pass = e.mem.u32(pass_slot);
            pass_render_state(e, pass, state, value);
        }
        e.vcall(base, 0x150, &args![]);
        let pass = e.mem.u32(pass_slot);
        let vertex = e.mem.u32(base + 0xc4);
        super::bs_shader::assign_pointer(e, pass + 0x5c, vertex);
        let pass = e.mem.u32(pass_slot);
        let pixel = e.mem.u32(base + 0xc8);
        super::bs_shader::assign_pointer(e, pass + 0x44, pixel);
        let pass = e.mem.u32(pass_slot);
        e.set_global(CURRENT_PASS_0126F74C, pass);
        let stage = e.mem.u32(local);
        stage_release(e, stage);
    });
    true
}

// Typed from 00c04310
pub fn bind_stages(e: &mut Engine, this: Ptr, _unused_0: u32) {
    let base = this.addr();
    let mut held = 0u32;
    let mut index = 1u32;
    while index < u32::from(e.mem.u16(base + 0x9e)) {
        let pass = e.global::<u32>(CURRENT_PASS_0126F74C);
        let stages = e.mem.u32(pass + 0x24);
        let next = e
            .mem
            .u32(stages.wrapping_add(index.wrapping_mul(4)).wrapping_sub(4));
        held = hold_stage(e, held, next);
        if held != 0 {
            let textures = e.mem.u32(base + 0x98);
            let texture = e.mem.u32(textures.wrapping_add(index.wrapping_mul(4)));
            if texture != 0 {
                typed_call!(
                    FAMILY,
                    0x00ba_38f0,
                    crate::shader::effect_texture::bind(
                        e,
                        crate::word_as(texture),
                        crate::word_as(held)
                    )
                );
            } else {
                e.mem.set_u32(held + 8, 0);
            }
            typed_call!(crate::render::FAMILY, 0x00e7_eb00, crate::render::stage::bind(e, crate::word_as(held), crate::word_as(0u32)); words held, 0u32);
        }
        index += 1;
    }
    stage_release(e, held);
}

// Typed from 00c043f0
pub fn configure_stage(e: &mut Engine, this: Ptr, value: u32) {
    let base = this.addr();
    let holder = e.global::<u32>(CURRENT_GEOMETRY_011F91E0);
    let geometry = e.mem.u32(holder);
    let mut word = e.mem.u32(geometry + 0x20);
    if word == 0 {
        word = DEFAULT_011F4288;
    }
    let inner = e.mem.u32(e.mem.u32(geometry + 0xb8) + 0x34);
    for (map, shader) in [(0x30u32, 0x44u32), (0x34, 0x5c)] {
        let object = e.mem.u32(base + map);
        if object == 0 {
            continue;
        }
        let pass = e.global::<u32>(CURRENT_PASS_0126F74C);
        let pass_shader = e.mem.u32(pass + shader);
        if pass_shader == 0 {
            continue;
        }
        e.vcall(
            object,
            0x78,
            &args![
                pass_shader,
                geometry,
                0u32,
                0u32,
                inner,
                value,
                0u32,
                geometry + 0x68,
                word,
                0u32,
                1u32
            ],
        );
    }
}

// Typed from 00c04490
pub fn clear_stages(e: &mut Engine, this: Ptr, _unused_0: u32) {
    let base = this.addr();
    let mut held = 0u32;
    let mut index = 1u32;
    while index < u32::from(e.mem.u16(base + 0x9e)) {
        let pass = e.global::<u32>(CURRENT_PASS_0126F74C);
        let stages = e.mem.u32(pass + 0x24);
        let next = e
            .mem
            .u32(stages.wrapping_add(index.wrapping_mul(4)).wrapping_sub(4));
        held = hold_stage(e, held, next);
        if held != 0 {
            e.mem.set_u32(held + 8, 0);
            let pass = e.global::<u32>(CURRENT_PASS_0126F74C);
            let device = typed_call!(
                FAMILY,
                0x00e7_f7c0,
                crate::shader::d3d_render_state_group::pass_get_render_state(
                    e,
                    crate::word_as(pass)
                )
            );
            e.vcall(device, 0xdc, &args![index.wrapping_sub(1), 0u32]);
        }
        index += 1;
    }
    stage_release(e, held);
}

// Typed from 00c04570
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_2200,
        crate::shader::shader_base::construct(e, crate::word_as(base))
    );
    typed_call!(
        FAMILY,
        0x00ba_4080,
        crate::shader::effect_passes::construct(e, crate::word_as(base + 0x6c))
    );
    e.mem.set_u32(base, SHADER_VTABLE_010BC8F8);
    e.mem.set_u32(base + 0x6c, EFFECT_PART_VTABLE_010B0318);
    e.mem.set_u32(base + 0xc4, 0);
    e.mem.set_u32(base + 0xc8, 0);
    e.mem.set_u32(base + 0x68, 0x18);
    e.call(SET_UP_00BE0870, &args![base]);
    typed_call!(
        FAMILY,
        0x00c0_4030,
        crate::shader::screen_quad::create_declaration(e, crate::word_as(base))
    );
    this
}

// Typed from 00c04600
pub fn construct_effect(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_4080,
        crate::shader::effect_passes::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, VTABLE_010BCA64);
    e.mem.set_u32(base + 0x58, 0);
    this
}

// Typed from 00c04620
pub fn destroy_effect(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_010BCA64);
    let texture = e.mem.u32(base + 0x58);
    if texture != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3a00,
            crate::scene::frame::image_space_texture_destruct(e, crate::word_as(texture))
        );
        e.call(MEMORY_DEALLOCATE_00AA4060, &args![MEMORY_MANAGER, texture]);
        set_to_null(e, base + 0x28, 2);
    }
    let parameters = e.mem.u32(base + 0x1c);
    if e.mem.u32(parameters) != 0 {
        let parameter = e.mem.u32(parameters);

        if parameter != 0 {
            e.vcall(parameter, 0, &args![1u32]);
        }
        set_to_null(e, base + 0x18, 0);
    }
    typed_call!(
        FAMILY,
        0x00ba_3d30,
        crate::shader::effect_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00c046e0
pub fn update(e: &mut Engine, this: Ptr, _unused_0: u32) -> bool {
    let base = this.addr();
    let parameters = e.mem.u32(base + 0x1c);
    let value = x87_quiet_bits(e.mem.u32(base + 0x5c));
    let parameter = e.mem.u32(parameters);
    typed_call!(
        FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(parameter),
            0,
            crate::word_as(value),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    true
}
