//! `NiD3DShaderInterface` (10), `NiD3DShaderProgram` (6), and `NiD3DVertexShader` (6)
//! (`gamebryo-055`, 22 functions).

use super::d3d_hlsl_shaders::state_device;
use crate::nimain::helpers::{
    ni_free, ni_new, ni_sized_delete, INTERLOCKED_DECREMENT, INTERLOCKED_INCREMENT,
    NI_REF_OBJECT_VTABLE, REF_OBJECT_COUNT,
};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const SHADER_INTERFACE_RTTI: u32 = 0x0126_f75c;
const SHADER_INTERFACE_VTABLE: u32 = 0x010e_f39c;
const SHADER_INTERFACE_SIZE: u32 = 0x24;

const SHADER_LIBRARY_GLOBAL: u32 = 0x0126_f99c;
const PROGRAM_FACTORY_GLOBAL: u32 = 0x0126_fa10;
const GLOBAL_RENDERER: u32 = 0x011f_4748;
const PROGRAM_FACTORY_SIZE: u32 = 0x80;

const FACTORY_FAILED_FMT: u32 = 0x010e_f488;

const SHADER_PROGRAM_VTABLE: u32 = 0x010e_f73c;
const SHADER_PROGRAM_RTTI: u32 = 0x0126_f9a4;
const SHADER_PROGRAM_SIZE: u32 = 0x2c;

const VERTEX_SHADER_VTABLE: u32 = 0x010e_f87c;
const FACTORY_RECREATE_VERTEX_SHADER: u32 = 0x00e9_2ed0;

const RENDERER_DEVICE_OFFSET: u32 = 0x288;
const RENDERER_STATE_OFFSET: u32 = 0x8b8;

const SLOT_COM_ADD_REF: u32 = 0x04;
const SLOT_COM_RELEASE: u32 = 0x08;
const SLOT_FACTORY_SET_RENDERER: u32 = 0x70;
const SLOT_FACTORY_INIT_PARSERS: u32 = 0x100;
const SLOT_DEVICE_SET_VS_F: u32 = 0x178;
const SLOT_DEVICE_SET_VS_I: u32 = 0x180;
const SLOT_DEVICE_SET_VS_B: u32 = 0x188;

fn swap_renderer_refs(
    e: &mut Engine,
    base: u32,
    renderer: u32,
    device_offset: u32,
    renderer_offset: u32,
    state_offset: u32,
) {
    let old = e.mem.u32(base.wrapping_add(device_offset));
    if renderer != 0 {
        if old != 0 {
            e.vcall(old, SLOT_COM_RELEASE, &args![]);
        }
        e.mem.set_u32(base.wrapping_add(renderer_offset), renderer);
        let device = e.mem.u32(renderer.wrapping_add(RENDERER_DEVICE_OFFSET));
        e.mem.set_u32(base.wrapping_add(device_offset), device);
        if device != 0 {
            e.vcall(device, SLOT_COM_ADD_REF, &args![]);
        }
        let state = e.mem.u32(renderer.wrapping_add(RENDERER_STATE_OFFSET));
        e.mem.set_u32(base.wrapping_add(state_offset), state);
    } else {
        if old != 0 {
            e.vcall(old, SLOT_COM_RELEASE, &args![]);
        }
        e.mem.set_u32(base.wrapping_add(renderer_offset), 0);
        e.mem.set_u32(base.wrapping_add(device_offset), 0);
        e.mem.set_u32(base.wrapping_add(state_offset), 0);
    }
}

fn destruct_interface_body(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let held = e.mem.u32(base.wrapping_add(0x14));
    e.mem.set_u32(base, SHADER_INTERFACE_VTABLE);
    e.mem.set_u32(base.wrapping_add(0x18), 0);
    e.mem.set_u32(base.wrapping_add(0x1c), 0);
    if held != 0 {
        e.vcall(held, SLOT_COM_RELEASE, &args![]);
    }
    e.mem.set_u32(base.wrapping_add(0x14), 0);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_f490,
        crate::nimain::shader::destruct(e, this)
    );
}

fn renderer_vs_constant_call(
    e: &mut Engine,
    renderer: Ptr,
    slot: u32,
    register: u32,
    data: u32,
    count: u32,
) -> bool {
    let device = state_device(e, renderer.addr());
    e.vcall(device, slot, &args![register, data, count]).i32() >= 0
}

// Typed from 00b79d90
pub fn get_is_best_implementation(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x20))
}

// Typed from 00b79da0
pub fn set_is_best_implementation(e: &mut Engine, this: Ptr, best: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x20), best);
}

// Typed from 00e818c0
pub fn get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    SHADER_INTERFACE_RTTI
}

// Typed from 00e818d0
pub fn set_d3d_renderer(e: &mut Engine, this: Ptr, renderer: u32) {
    swap_renderer_refs(e, this.addr(), renderer, 0x14, 0x18, 0x1c);
}

// Typed from 00e81940
pub fn initialize_shader_system(e: &mut Engine, renderer: u32) -> u32 {
    let state = e.mem.u32(renderer.wrapping_add(RENDERER_STATE_OFFSET));
    e.mem.set_u32(SHADER_LIBRARY_GLOBAL, state);
    typed_call!(
        super::FAMILY,
        0x00e7_f920,
        super::d3d_pass::set_renderer(e, renderer)
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x00e7_e8d0,
        crate::dispatch::object_callbacks::release_initialize_renderer(e, Ptr::new(renderer))
    );
    let factory = typed_call!(
        super::FAMILY,
        0x00e9_1f10,
        super::d3d_shader_factory::get_instance(e)
    );
    if factory != 0 {
        e.vcall(factory, SLOT_FACTORY_INIT_PARSERS, &args![]);
        e.vcall(factory, SLOT_FACTORY_SET_RENDERER, &args![renderer]);
    }
    if e.mem.u32(PROGRAM_FACTORY_GLOBAL) == 0 {
        let block = ni_new(e, PROGRAM_FACTORY_SIZE);
        let program_factory = if block != 0 {
            engine_core::typed_call!(crate::shader::FAMILY, 0x00e9_3ad0, crate::shader::program_factory::construct(e, crate::word_as(block)); registers block).u32()
        } else {
            0
        };
        e.mem.set_u32(PROGRAM_FACTORY_GLOBAL, program_factory);
        if program_factory == 0 {
            typed_call!(
                crate::crt::FAMILY,
                0x00a2_9680,
                crate::crt::ni_alloc::empty(e);
                words FACTORY_FAILED_FMT
            );
        }
    }
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e9_2f70,
        crate::shader::program_factory::set_renderer(e, crate::word_as(renderer))
    );
    typed_call!(
        super::FAMILY,
        0x00e9_3f50,
        super::d3d_vb_blocks::set_active_renderer(e, renderer)
    );
    typed_call!(
        super::FAMILY,
        0x00e7_eea0,
        super::d3d_render_state_group::render_state_group_set_renderer(e, renderer)
    );
    0
}

// Typed from 00e819f0
pub fn shutdown_shader_system(e: &mut Engine) -> u32 {
    let factory = typed_call!(
        super::FAMILY,
        0x00e9_1f10,
        super::d3d_shader_factory::get_instance(e)
    );
    if factory != 0 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00aa_0000,
            crate::nimain::shader_factory::unregister_all_shaders(e)
        );
        e.vcall(factory, SLOT_FACTORY_SET_RENDERER, &args![0u32]);
    }
    typed_call!(
        super::FAMILY,
        0x00e7_f920,
        super::d3d_pass::set_renderer(e, 0)
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x00e7_e8d0,
        crate::dispatch::object_callbacks::release_initialize_renderer(e, Ptr::NULL)
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e9_2ec0,
        crate::shader::program_factory::delete_instance(e)
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e9_2f70,
        crate::shader::program_factory::set_renderer(e, crate::word_as(0u32))
    );
    typed_call!(
        super::FAMILY,
        0x00e9_3f50,
        super::d3d_vb_blocks::set_active_renderer(e, 0u32)
    );
    typed_call!(
        super::FAMILY,
        0x00e7_eea0,
        super::d3d_render_state_group::render_state_group_set_renderer(e, 0u32)
    );
    e.mem.set_u32(SHADER_LIBRARY_GLOBAL, 0);
    0
}

// Typed from 00e81a50
pub fn destruct(e: &mut Engine, this: Ptr) {
    destruct_interface_body(e, this);
}

// Typed from 00e81a90
pub fn initialize(e: &mut Engine, this: Ptr) -> u32 {
    let renderer = e.mem.u32(GLOBAL_RENDERER);
    if renderer == 0 {
        return 0;
    }
    typed_call!(
        super::FAMILY,
        0x00e8_18d0,
        set_d3d_renderer(e, this, renderer)
    );
    u32::from(typed_call!(
        crate::nimain::FAMILY,
        0x00a8_f3d0,
        crate::nimain::shader::initialize(e, this)
    ))
}

// Typed from 00e81ab0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destruct_interface_body(e, this);
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), SHADER_INTERFACE_SIZE);
    }
    this
}

// Typed from 00eea540
pub fn set_d3d_render_state(e: &mut Engine, this: Ptr, state: u32) {
    e.mem.set_u32(this.addr().wrapping_add(0x1c), state);
}

// Typed from 00a8f430
pub fn program_set_shader_constant_array(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> bool {
    false
}

// Typed from 00e89760
pub fn program_set_d3d_renderer(e: &mut Engine, this: Ptr, renderer: Ptr) {
    swap_renderer_refs(e, this.addr(), renderer.addr(), 0x20, 0x24, 0x28);
}

// Typed from 00e897d0
pub fn program_construct(e: &mut Engine, this: Ptr, renderer: Ptr, kind: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base.wrapping_add(4), 0);
    e.call(INTERLOCKED_INCREMENT, &args![REF_OBJECT_COUNT]);
    e.mem.set_u32(base, SHADER_PROGRAM_VTABLE);
    e.mem.set_u32(base.wrapping_add(8), kind);
    for offset in (0xcu32..=0x28).step_by(4) {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    typed_call!(
        super::FAMILY,
        0x00e8_9760,
        program_set_d3d_renderer(e, this, renderer)
    );
    this
}

// Typed from 00e89830
pub fn program_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    SHADER_PROGRAM_RTTI
}

// Typed from 00e89840
pub fn program_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, SHADER_PROGRAM_VTABLE);
    for offset in [0xcu32, 0x10, 0x18] {
        let block = e.mem.u32(base.wrapping_add(offset));
        ni_free(e, block);
    }
    let device = e.mem.u32(base.wrapping_add(0x20));
    if device != 0 {
        e.vcall(device, SLOT_COM_RELEASE, &args![]);
    }
    for offset in [0x24u32, 0x20, 0x28] {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    e.mem.set_u32(base, NI_REF_OBJECT_VTABLE);
    e.call(INTERLOCKED_DECREMENT, &args![REF_OBJECT_COUNT]);
}

// Typed from 00e898a0
pub fn program_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00e8_9840, program_destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), SHADER_PROGRAM_SIZE);
    }
    this
}

// Typed from 00e89ac0
pub fn vertex_shader_destroy_renderer_data(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(0x34)) != 0 {
        let renderer = e.mem.u32(base.wrapping_add(0x24));
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e6_9a00,
            crate::shader::dx9_renderer::create_geometry_group(
                e,
                crate::word_as(renderer),
                crate::word_as(base)
            )
        );
    }
}

// Typed from 00e89ad0
pub fn vertex_shader_recreate_renderer_data(e: &mut Engine, this: Ptr) -> u32 {
    e.call(FACTORY_RECREATE_VERTEX_SHADER, &args![this]).u32()
}

// Typed from 00e89ae0
pub fn renderer_set_vs_constant_b(
    e: &mut Engine,
    renderer: Ptr,
    register: u32,
    data: u32,
    count: u32,
    _unused_4: u32,
) -> bool {
    renderer_vs_constant_call(e, renderer, SLOT_DEVICE_SET_VS_B, register, data, count)
}

// Typed from 00e89b10
pub fn renderer_set_vs_constant_f(
    e: &mut Engine,
    renderer: Ptr,
    register: u32,
    data: u32,
    count: u32,
    _unused_4: u32,
) -> bool {
    renderer_vs_constant_call(e, renderer, SLOT_DEVICE_SET_VS_F, register, data, count)
}

// Typed from 00e89b40
pub fn renderer_set_vs_constant_i(
    e: &mut Engine,
    renderer: Ptr,
    register: u32,
    data: u32,
    count: u32,
    _unused_4: u32,
) -> bool {
    renderer_vs_constant_call(e, renderer, SLOT_DEVICE_SET_VS_I, register, data, count)
}

// Typed from 00e89b70
pub fn vertex_shader_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VERTEX_SHADER_VTABLE);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e9_3790,
        crate::shader::program_factory::remove_vertex_shader_from_map(e, crate::word_as(base))
    );
    if e.mem.u32(base.wrapping_add(0x34)) != 0 {
        let renderer = e.mem.u32(base.wrapping_add(0x24));
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e6_9a00,
            crate::shader::dx9_renderer::create_geometry_group(
                e,
                crate::word_as(renderer),
                crate::word_as(base)
            )
        );
    }
    typed_call!(super::FAMILY, 0x00e8_9840, program_destruct(e, this));
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a8_f430, program_set_shader_constant_array(Ptr, u32, u32, u32, u32, u32) -> bool),
        entry!(0x00b7_9d90, get_is_best_implementation(Ptr) -> u8),
        entry!(0x00b7_9da0, set_is_best_implementation(Ptr, u8)),
        entry!(0x00e8_18c0, get_rtti(Ptr) -> u32),
        entry!(0x00e8_18d0, set_d3d_renderer(Ptr, u32)),
        entry!(0x00e8_1940, initialize_shader_system(u32) -> u32),
        entry!(0x00e8_19f0, shutdown_shader_system() -> u32),
        entry!(0x00e8_1a50, destruct(Ptr)),
        entry!(0x00e8_1a90, initialize(Ptr) -> u32),
        entry!(0x00e8_1ab0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00e8_9760, program_set_d3d_renderer(Ptr, Ptr)),
        entry!(0x00e8_97d0, program_construct(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00e8_9830, program_get_rtti(Ptr) -> u32),
        entry!(0x00e8_9840, program_destruct(Ptr)),
        entry!(0x00e8_98a0, program_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00e8_9ac0, vertex_shader_destroy_renderer_data(Ptr)),
        entry!(0x00e8_9ad0, vertex_shader_recreate_renderer_data(Ptr) -> u32),
        entry!(0x00e8_9ae0, renderer_set_vs_constant_b(Ptr, u32, u32, u32, u32) -> bool),
        entry!(0x00e8_9b10, renderer_set_vs_constant_f(Ptr, u32, u32, u32, u32) -> bool),
        entry!(0x00e8_9b40, renderer_set_vs_constant_i(Ptr, u32, u32, u32, u32) -> bool),
        entry!(0x00e8_9b70, vertex_shader_destruct(Ptr)),
        entry!(0x00ee_a540, set_d3d_render_state(Ptr, u32)),
    ]
}
