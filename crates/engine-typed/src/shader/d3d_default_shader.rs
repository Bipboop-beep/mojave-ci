//! `NiD3DDefaultShader`, `NiD3DRenderStateGroup::RestoreRenderStates`, and
//! `NiD3DShaderConstantManager` deleting destructor (`gamebryo-051`, 11 functions).

use crate::nimain::helpers::{low_u8, name_release, ni_free, ni_sized_delete};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const FIXED_STRING_MAKE: u32 = 0x00a5_b690;
const DEFAULT_NAME: u32 = 0x010e_ee94;
const DEFAULT_SHADER_VTABLE: u32 = 0x010e_ecac;
const DEFAULT_SHADER_SIZE: u32 = 0x5c;

const CURRENT_PASS: u32 = 0x0126_f74c;
const STAGE_LIMIT_BLEND: u32 = 0x011b_f558;
const STAGE_LIMIT_TEXTURES: u32 = 0x011b_f55c;
const D3DRS_LIGHTING: u32 = 0x89;

const RENDER_STATE_GLOBAL: u32 = 0x0126_f714;
const SAVED_RENDER_STATES_OFFSET: u32 = 0x10;
const RENDER_STATE_SLOT_SET: u32 = 0x68;
const SAVED_VALUES_OFFSET: u32 = 0x124;

const CONSTANT_MANAGER_SIZE: u32 = 0x88;

fn set_stage_state(e: &mut Engine, stage: u32, state: u32, value: u32) {
    let states = e.mem.u32(stage + 0x10);
    typed_call!(
        super::FAMILY,
        0x00e8_8fc0,
        super::d3d_stage_state_pool::stage_state_set_render_state(
            e,
            Ptr::new(states),
            state,
            value,
            0u8
        )
    );
}

// Typed from 00e7c6b0
pub fn default_shader_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00e8_18a0,
        super::d3d_render_state_group::shader_interface_construct(e, this)
    );
    e.mem.set_u8(base + 0x24, 0);
    e.mem.set_u8(base + 0x25, 0);
    for offset in [0x28u32, 0x2c, 0x30, 0x34, 0x38] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u32(base, DEFAULT_SHADER_VTABLE);
    for offset in [0x50u32, 0x54, 0x58] {
        e.mem.set_u32(base + offset, 0);
    }
    let old = e.mem.u32(base + 8);
    if old != DEFAULT_NAME {
        let name = e.call(FIXED_STRING_MAKE, &args![DEFAULT_NAME]).u32();
        e.mem.set_u32(base + 8, name);
        name_release(e, old);
    }
    e.mem.set_u8(base + 0x20, 1);
    this
}

// Typed from 00e7c560
pub fn default_shader_initialize(e: &mut Engine, this: Ptr) -> bool {
    if e.mem.u8(this.addr() + 0x10) == 0 {
        let initialized = typed_call!(
            crate::dispatch::FAMILY,
            0x00e8_0570,
            crate::dispatch::forward::forward_shader_interface_initialize(e, this.addr())
        );
        if low_u8(initialized) == 0 {
            return false;
        }
        typed_call!(
            crate::crt::FAMILY,
            0x00a2_9680,
            crate::crt::ni_alloc::empty(e);
            words this
        );
    }
    true
}

// Typed from 00e7c580
#[allow(clippy::too_many_arguments)]
pub fn default_shader_post_process_pipeline(
    e: &mut Engine,
    this: Ptr,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    f: u32,
    g: u32,
    h: u32,
) -> u32 {
    let t = this.addr();
    let states = e.mem.u32(t + 0x1c);
    let value = e.mem.u32(t + 0x4c);
    e.vcall(states, 0x68, &args![D3DRS_LIGHTING, value, 0u32, 0u32]);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00e8_05f0,
        crate::dispatch::components::ni_d3_d_render_state_group_query_restore_render_states(
            e, t, a, b, c, d, f, g, h,
        )
    )
}

// Typed from 00e7c5d0
pub fn default_shader_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let t = this.addr();
    let storage = e.mem.u32(t + 0x50);
    e.mem.set_u32(t, DEFAULT_SHADER_VTABLE);
    ni_free(e, storage);
    typed_call!(
        super::FAMILY,
        0x00e8_06c0,
        super::d3d_shader::destruct(e, this)
    );
    if low_u8(flags) & 1 != 0 {
        ni_sized_delete(e, t, DEFAULT_SHADER_SIZE);
    }
    this
}

// Typed from 00e7c610
pub fn set_texture_transform_matrix(e: &mut Engine, values: Ptr, stage: Ptr) {
    let s = stage.addr();
    let states = e.mem.u32(s + 0x10);
    e.mem.set_u8(s + 0x5e, 1);
    typed_call!(
        super::FAMILY,
        0x00e8_8fc0,
        super::d3d_stage_state_pool::stage_state_set_render_state(
            e,
            Ptr::new(states),
            0x18u32,
            2u32,
            0u8
        )
    );
    let v = values.addr();
    let load_quiet = |e: &Engine, i: u32| x87_quiet_bits(e.mem.u32(v + 4 * i));
    for (i, offset) in [(0u32, 0x1cu32), (1, 0x2c), (2, 0x3c)] {
        let bits = load_quiet(e, i);
        e.mem.set_u32(s + offset, bits);
    }
    let zero = x87_store32(0.0);
    e.mem.set_u32(s + 0x4c, zero);
    for (i, offset) in [(3u32, 0x20u32), (4, 0x30), (5, 0x40)] {
        let bits = load_quiet(e, i);
        e.mem.set_u32(s + offset, bits);
    }
    for offset in [0x50u32, 0x54, 0x44, 0x34, 0x24, 0x58, 0x48, 0x38, 0x28] {
        e.mem.set_u32(s + offset, zero);
    }
}

// Typed from 00e7c720
#[allow(clippy::too_many_arguments)]
pub fn default_shader_setup_rendering_pass(
    e: &mut Engine,
    this: Ptr,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    f: u32,
    g: u32,
    h: u32,
) -> u32 {
    let t = this.addr();
    let states = e.mem.u32(t + 0x1c);
    e.vcall(states, 8, &args![d]);
    let second = e.mem.u32(d + 0x14);
    let renderer = e.mem.u32(t + 0x18);
    let target = e.mem.u32(renderer + 0x8c8);
    typed_call!(
        super::FAMILY,
        0x00e8_bb70,
        super::d3d_light_manager::light_manager_setup_lighting(
            e,
            Ptr::new(target),
            f,
            second,
            0u32,
        )
    );
    let result = typed_call!(
        super::FAMILY,
        0x00e8_1170,
        super::d3d_render_state_group::d3d_shader_pre_process_pipeline(
            e, this, a, b, c, d, f, g, h
        )
    );
    let states = e.mem.u32(t + 0x1c);
    let value = e.vcall(states, 0x6c, &args![D3DRS_LIGHTING]).u32();
    e.mem.set_u32(t + 0x4c, value);
    result
}

// Typed from 00e7c790
pub fn default_shader_open_pass(
    e: &mut Engine,
    this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
    first: u32,
    second: u32,
) {
    let t = this.addr();
    e.with_stack(4, |e, local| {
        let pass_at = local.addr();
        e.mem.set_u32(pass_at, 0);
        e.mem.set_u32(CURRENT_PASS, 0);
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e8_04d0,
            crate::shader::decal_passes::new_pass(e, crate::word_as(pass_at))
        );
        let pass = e.mem.u32(pass_at);
        let slot = pass.wrapping_add(0x30);
        e.mem.set_u32(CURRENT_PASS, pass);
        if e.mem.u32(slot) == 0 {
            let made = typed_call!(
                super::FAMILY,
                0x00e7_f5d0,
                super::d3d_render_state_group::render_state_group_get_free(e)
            );
            e.mem.set_u32(slot, made);
        }
        let object = e.mem.u32(slot);
        typed_call!(
            super::FAMILY,
            0x00e7_f430,
            super::d3d_render_state_group::render_state_group_set_state(
                e,
                Ptr::new(object),
                0xa8u32,
                7u32,
                1u8,
            )
        );
        let (first, second) = (low_u8(first), low_u8(second));
        e.mem.set_u8(t + 0x3c, first);
        e.mem.set_u8(t + 0x3d, second);
        let count = e.mem.u32(STAGE_LIMIT_BLEND);
        e.mem.set_u32(t + 0x44, count);
        let count = e.mem.u32(STAGE_LIMIT_TEXTURES);
        e.mem.set_u32(t + 0x48, count);
        if first != 0 {
            let count = e.mem.u32(t + 0x44).wrapping_sub(1);
            e.mem.set_u32(t + 0x44, count);
            let count = e.mem.u32(t + 0x48).wrapping_sub(1);
            e.mem.set_u32(t + 0x48, count);
        }
        let pass = e.mem.u32(pass_at);
        if pass != 0 {
            let count = e.mem.u32(pass + 0x64).wrapping_sub(1);
            e.mem.set_u32(pass + 0x64, count);
            if count == 0 {
                typed_call!(
                    super::FAMILY,
                    0x00e8_0190,
                    super::d3d_pass::delete_or_recycle(e, Ptr::new(pass))
                );
            }
        }
    });
}

// Typed from 00e7c830
pub fn default_shader_add_texture_stage(e: &mut Engine, this: Ptr, map: u32, index: u32) -> u32 {
    let t = this.addr();
    let pass = e.mem.u32(CURRENT_PASS);
    if pass == 0 {
        return 0;
    }
    let has_free = typed_call!(
        super::FAMILY,
        0x00e7_f7f0,
        super::d3d_pass::check_free_stages(e, Ptr::new(pass), 1, u32::from(map != 0))
    );
    if !has_free {
        return 0;
    }
    e.with_stack(4, |e, local| {
        let stage_at = local.addr();
        e.mem.set_u32(stage_at, 0);
        typed_call!(
            super::FAMILY,
            0x00e7_edf0,
            super::d3d_shader_declaration::create_new_stage(e, Ptr::new(stage_at))
        );
        let stage = e.mem.u32(stage_at);
        set_stage_state(e, stage, 0x1c, 1);
        let texture = if map != 0 { e.mem.u32(map + 8) } else { 0 };
        if texture != 0 {
            let states = e.mem.u32(stage + 0x10);
            e.mem.set_u32(stage + 8, texture);
            typed_call!(
                super::FAMILY,
                0x00e8_8fc0,
                super::d3d_stage_state_pool::stage_state_set_render_state(
                    e,
                    Ptr::new(states),
                    0xbu32,
                    index,
                    0u8
                )
            );
            for (state, value) in [(1u32, 2u32), (2, 2), (3, 1), (4, 3), (5, 2)] {
                set_stage_state(e, stage, state, value);
            }
            if e.mem.u8(t + 0x3d) != 0 {
                set_stage_state(e, stage, 6, 0);
                e.mem.set_u8(t + 0x3d, 0);
            } else {
                set_stage_state(e, stage, 6, 1);
            }
            let filter = u32::from(e.mem.u8(map + 5)) & 0xf;
            typed_call!(
                super::FAMILY,
                0x00e7_def0,
                super::state::set_filter_mode(e, Ptr::new(stage), filter)
            );
            let clamp = (u32::from(e.mem.u16(map + 4)) >> 12) & 3;
            typed_call!(
                super::FAMILY,
                0x00e7_de90,
                super::state::set_address_modes(e, Ptr::new(stage), clamp)
            );
            let transform = e.mem.u32(map + 0xc);
            if transform == 0 {
                let states = e.mem.u32(stage + 0x10);
                e.mem.set_u8(stage + 0x5e, 0);
                typed_call!(
                    super::FAMILY,
                    0x00e8_8fc0,
                    super::d3d_stage_state_pool::stage_state_set_render_state(
                        e,
                        Ptr::new(states),
                        0x18u32,
                        0u32,
                        0u8
                    )
                );
            } else {
                let matrix = typed_call!(
                    crate::nimain::FAMILY,
                    0x00bc_5c20,
                    crate::nimain::texture_transform::update_matrix(e, Ptr::new(transform))
                );
                typed_call!(
                    super::FAMILY,
                    0x00e7_c610,
                    set_texture_transform_matrix(e, matrix, Ptr::new(stage))
                );
            }
            let count = e.mem.u32(t + 0x48).wrapping_sub(1);
            e.mem.set_u32(t + 0x48, count);
        } else {
            for (state, value) in [(1u32, 2u32), (2, 0), (3, 1)] {
                set_stage_state(e, stage, state, value);
            }
            if e.mem.u8(t + 0x3d) != 0 {
                set_stage_state(e, stage, 4, 2);
                e.mem.set_u8(t + 0x3d, 0);
            } else {
                set_stage_state(e, stage, 4, 3);
            }
            set_stage_state(e, stage, 5, 0);
            set_stage_state(e, stage, 6, 1);
            let count = e.mem.u32(t + 0x48);
            if count != 0 {
                e.mem.set_u32(t + 0x48, count - 1);
            }
        }
        let count = e.mem.u32(t + 0x44).wrapping_sub(1);
        e.mem.set_u32(t + 0x44, count);
        let pass = e.mem.u32(CURRENT_PASS);
        let pass_index = e.mem.u32(pass + 0x14);
        typed_call!(
            super::FAMILY,
            0x00e8_02b0,
            super::d3d_pass::set_stage(e, Ptr::new(pass), pass_index, Ptr::new(stage))
        );
        let held = e.mem.u32(stage_at);
        super::bs_shader::stage_release(e, held);
        stage
    })
}

// Typed from 00e7cc10
#[allow(clippy::too_many_arguments)]
pub fn default_shader_update_pipeline(
    e: &mut Engine,
    this: Ptr,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    f: u32,
    g: u32,
    h: u32,
) -> u32 {
    e.vcall(this.addr(), 0xec, &[]);
    typed_call!(
        super::FAMILY,
        0x00e7_cac0,
        super::d3d_system_desc::default_shader_construct_pipeline(
            e,
            this,
            Ptr::new(a),
            b,
            Ptr::new(c),
            Ptr::new(d),
            f,
            g,
            h,
        )
    )
}

// Typed from 00e7ef40
pub fn render_state_group_restore_render_states(e: &mut Engine, this: Ptr) -> u32 {
    let mut entry = e.mem.u32(this.addr() + SAVED_RENDER_STATES_OFFSET);
    while entry != 0 {
        let state = e.mem.u32(entry);
        let render_state: u32 = e.global(RENDER_STATE_GLOBAL);
        let value = e.mem.u32(
            render_state
                .wrapping_add(state.wrapping_mul(8))
                .wrapping_add(SAVED_VALUES_OFFSET),
        );
        e.vcall(
            render_state,
            RENDER_STATE_SLOT_SET,
            &args![state, value, 0u32, 0u32],
        );
        entry = e.mem.u32(entry + 8);
    }
    0
}

// Typed from 00e98a70
pub fn shader_constant_manager_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00e9_89c0,
        super::d3d_renderer_helpers::constant_desc_base_destruct(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), CONSTANT_MANAGER_SIZE);
    }
    this
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e7_c560, default_shader_initialize(Ptr) -> bool),
        entry!(
            0x00e7_c580,
            default_shader_post_process_pipeline(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00e7_c5d0,
            default_shader_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x00e7_c610, set_texture_transform_matrix(Ptr, Ptr)),
        entry!(0x00e7_c6b0, default_shader_construct(Ptr) -> Ptr),
        entry!(
            0x00e7_c720,
            default_shader_setup_rendering_pass(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00e7_c790,
            default_shader_open_pass(Ptr, u32, u32, u32, u32)
        ),
        entry!(
            0x00e7_c830,
            default_shader_add_texture_stage(Ptr, u32, u32) -> u32
        ),
        entry!(
            0x00e7_cc10,
            default_shader_update_pipeline(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00e7_ef40,
            render_state_group_restore_render_states(Ptr) -> u32
        ),
        entry!(
            0x00e9_8a70,
            shader_constant_manager_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
    ]
}
