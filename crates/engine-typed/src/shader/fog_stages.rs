//! BSShader: fog stages.
use super::FAMILY;
use engine_core::prelude::*;

const THIRD_PASS_ENABLED: u32 = 0x011a_d80e;

const STATES_BEFORE: [(u32, u32); 5] = [(0xa8, 0xf), (7, 0), (0xe, 0), (0x17, 8), (0x1b, 1)];

const STATES_AFTER: [(u32, u32); 5] = [(0x34, 1), (0x38, 8), (0x39, 1), (0x37, 3), (0x36, 3)];

fn add_default_stages(e: &mut Engine, pass_slot: u32, count: u32, setup: [u32; 3], filter: u32) {
    e.with_stack(4, |e, local| {
        let local = local.addr();
        for index in 0..count {
            e.mem.set_u32(local, 0);
            typed_call!(
                FAMILY,
                0x00e7_edf0,
                crate::shader::d3d_shader_declaration::create_new_stage(e, crate::word_as(local))
            );
            let stage = e.mem.u32(local);
            engine_core::typed_call!(crate::shader::FAMILY, 0x00be_0cf0, crate::shader::shader_base::setup_stage(e, crate::word_as(stage), crate::word_as(index), crate::word_as(setup[0]), crate::word_as(setup[1]), crate::word_as(setup[2])); words stage, index, setup[0], setup[1], setup[2]);
            let stage = e.mem.u32(local);
            typed_call!(
                FAMILY,
                0x00e7_def0,
                crate::shader::state::set_filter_mode(
                    e,
                    crate::word_as(stage),
                    crate::word_as(filter)
                )
            );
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
            let stage = e.mem.u32(local);
            super::bs_shader::stage_release(e, stage);
        }
    });
}

// Typed from 00bc5450
pub fn stop(e: &mut Engine, this: Ptr) -> u8 {
    let base = this.addr();
    let answer = typed_call!(
        crate::dispatch::FAMILY,
        0x00be_0870,
        crate::dispatch::unplaced_b_g4_a::fn_00be0870(e, Ptr::new(base));
        registers base
    )
    .u8();
    for offset in [0x6cu32, 0x70, 0x74] {
        super::bs_shader::clear_pass(e, base + offset);
    }
    for offset in [0x78u32, 0x7c, 0x80, 0x84] {
        super::bs_shader::clear_pointer(e, base + offset);
    }
    answer
}

// Typed from 00bc5510
pub fn setup(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    for index in 0..3u32 {
        if index == 2 && e.global::<u8>(THIRD_PASS_ENABLED) == 0 {
            continue;
        }
        let slot = base + 0x6c + 4 * index;
        if e.mem.u32(slot) == 0 {
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00e8_04d0,
                crate::shader::decal_passes::new_pass(e, crate::word_as(slot))
            );
            add_default_stages(e, slot, 1, [3, 2, 1], 0);
        }
        let shaders = match index {
            0 | 1 => Some((0x80u32, 0x78u32)),
            2 => Some((0x84, 0x7c)),
            _ => None,
        };
        if let Some((pixel, vertex)) = shaders {
            let pass = e.mem.u32(slot);
            let shader = e.mem.u32(base + pixel);
            super::bs_shader::assign_pointer(e, pass + 0x44, shader);
            let shader = e.mem.u32(base + vertex);
            let pass = e.mem.u32(slot);
            super::bs_shader::assign_pointer(e, pass + 0x5c, shader);
        }
        for (state, value) in STATES_BEFORE {
            let pass = e.mem.u32(slot);
            super::bs_shader::pass_render_state(e, pass, state, value);
        }
        let pass = e.mem.u32(slot);
        super::bs_shader::pass_render_state(e, pass, 0x13, 2);
        super::bs_shader::pass_render_state(e, pass, 0x14, 2);
        let blend = match index {
            1 => Some((0x70u32, 3u32)),
            0 => Some((0x6c, 2)),
            2 => Some((0x74, 1)),
            _ => None,
        };
        if let Some((offset, value)) = blend {
            let pass = e.mem.u32(base + offset);
            super::bs_shader::pass_render_state(e, pass, 0x16, value);
        }
        for (state, value) in STATES_AFTER {
            let pass = e.mem.u32(slot);
            super::bs_shader::pass_render_state(e, pass, state, value);
        }
    }
    true
}
