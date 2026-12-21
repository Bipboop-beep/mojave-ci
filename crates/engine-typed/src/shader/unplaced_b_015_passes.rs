//! Native rewrites of the 8 large shader pass-initialization functions in `unplaced-b-015`
//! (`00c072c0`, `00c0d200`, `00c0e630`, `00c0fdc0`, `00c11980`, `00c124c0`, `00c16400`,
//! `00c17510`).

use engine_core::ptr::Ptr;
use engine_core::x87::{x87_add, x87_load32, x87_store32};
use engine_core::{entry, typed_call, AbiFn, Engine};

use super::unplaced_b_015::{
    assign_counted, hold_pass, release_pass, release_stage, set_pass_render_state, stage_at,
    stage_next, switch_pass, switch_pass_cell, switch_pass_checked_cell,
};
use super::FAMILY;

#[inline]
fn create_stage_in_cell(e: &mut Engine, stage: u32) {
    typed_call!(
        FAMILY,
        0x00e7_edf0,
        super::d3d_shader_declaration::create_new_stage(e, Ptr::new(stage))
    );
}

#[inline]
fn setup_default_stage(e: &mut Engine, made: u32, a: u32, b: u32, c: u32, d: u32) {
    typed_call!(
        FAMILY,
        0x00be_0cf0,
        super::shader_base::setup_stage(e, Ptr::new(made), a, b, c, d != 0)
    );
}

#[inline]
fn pass_set_stage(e: &mut Engine, pass: u32, idx: u32, made: u32) {
    typed_call!(
        FAMILY,
        0x00e8_02b0,
        super::d3d_pass::set_stage(e, Ptr::new(pass), idx, Ptr::new(made))
    );
}

#[inline]
fn pass_set_vs(e: &mut Engine, pass: u32, shader: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b7_9950,
        crate::dispatch::methods::ni_pointer_update_import_interlocked_decrement(
            e,
            Ptr::new(pass),
            Ptr::new(shader)
        )
    );
}

#[inline]
fn pass_set_ps(e: &mut Engine, pass: u32, shader: u32) {
    typed_call!(
        FAMILY,
        0x00b8_0600,
        super::splatter::set_pixel_shader(e, Ptr::new(pass), Ptr::new(shader))
    );
}

#[inline]
fn pass_set_blend(e: &mut Engine, pass: u32, src: u32, dst: u32, flag: u32) {
    typed_call!(
        FAMILY,
        0x00b8_0040,
        super::package::set_blend(e, Ptr::new(pass), src, dst, flag)
    );
}

#[inline]
fn assign_pass_cell(e: &mut Engine, cell: u32, global: u32) {
    typed_call!(
        FAMILY,
        0x00ba_53c0,
        super::effect_passes::assign_pass(e, Ptr::new(cell), Ptr::new(global))
    );
}

#[inline]
fn stage_set_filter_mode(e: &mut Engine, stage: u32, mode: u32) {
    typed_call!(
        FAMILY,
        0x00e7_def0,
        super::state::set_filter_mode(e, crate::word_as(stage), mode)
    );
}

#[inline]
fn stage_set_address_modes(e: &mut Engine, stage: u32, mode: u32) {
    typed_call!(
        FAMILY,
        0x00e7_de90,
        super::state::set_address_modes(e, crate::word_as(stage), mode)
    );
}

// Typed from 00c0d200
/// Configures 8 passes (`01202230`..`0120224c`) with stages, shader programs, render states, and constant masks.
pub fn setup_shadow_group_a(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(4, |e, stage| {
        let stage = stage.addr();
        let mut held: u32;
        let word_1 = e.mem.u32(0x0120_2230);
        held = word_1;
        hold_pass(e, held);
        let word_2 = e.mem.u32(held + 0x18);
        if word_2 < 7u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            create_stage_in_cell(e, stage);
            let made_11 = e.mem.u32(stage);
            setup_default_stage(e, made_11, 4u32, 3u32, 0u32, 1u32);
            let made_12 = e.mem.u32(stage);
            let word_13 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_12 + 0x8, word_13);
            let made_14 = e.mem.u32(stage);
            e.mem.set_u32(made_14 + 0xc, 1u32);
            let made_15 = e.mem.u32(stage);
            pass_set_stage(e, held, 4u32, made_15);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
            stage_at(e, held, stage, [6u32, 3u32, 0u32, 1u32], 6u32);
        }
        let word_20 = e.mem.u32(base + 0xac);
        assign_counted(e, held + 0x5c, word_20);
        let word_21 = e.mem.u32(base + 0x110);
        assign_counted(e, held + 0x44, word_21);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_cfe4, 0x780u32);
        e.mem.set_u32(0x011f_c404, 0x2cu32);
        held = switch_pass(e, held, 0x0120_2234);
        if e.mem.u32(held + 0x18) < 7u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            create_stage_in_cell(e, stage);
            let made_30 = e.mem.u32(stage);
            setup_default_stage(e, made_30, 4u32, 3u32, 0u32, 1u32);
            let made_31 = e.mem.u32(stage);
            let word_32 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_31 + 0x8, word_32);
            let made_33 = e.mem.u32(stage);
            e.mem.set_u32(made_33 + 0xc, 1u32);
            let made_34 = e.mem.u32(stage);
            pass_set_stage(e, held, 4u32, made_34);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
            stage_at(e, held, stage, [6u32, 3u32, 0u32, 1u32], 6u32);
        }
        let word_39 = e.mem.u32(base + 0xac);
        assign_counted(e, held + 0x5c, word_39);
        let word_40 = e.mem.u32(base + 0x114);
        assign_counted(e, held + 0x44, word_40);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_cfe8, 0x780u32);
        e.mem.set_u32(0x011f_c408, 0x3cu32);
        held = switch_pass(e, held, 0x0120_2238);
        if e.mem.u32(held + 0x18) < 7u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            create_stage_in_cell(e, stage);
            let made_49 = e.mem.u32(stage);
            setup_default_stage(e, made_49, 4u32, 3u32, 0u32, 1u32);
            let made_50 = e.mem.u32(stage);
            let word_51 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_50 + 0x8, word_51);
            let made_52 = e.mem.u32(stage);
            e.mem.set_u32(made_52 + 0xc, 1u32);
            let made_53 = e.mem.u32(stage);
            pass_set_stage(e, held, 4u32, made_53);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
            stage_at(e, held, stage, [6u32, 3u32, 0u32, 1u32], 6u32);
        }
        let word_58 = e.mem.u32(base + 0xb0);
        assign_counted(e, held + 0x5c, word_58);
        let word_59 = e.mem.u32(base + 0x118);
        assign_counted(e, held + 0x44, word_59);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_d008, 0x7f0u32);
        e.mem.set_u32(0x011f_c428, 0x2cu32);
        held = switch_pass(e, held, 0x0120_223c);
        if e.mem.u32(held + 0x18) < 7u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            create_stage_in_cell(e, stage);
            let made_68 = e.mem.u32(stage);
            setup_default_stage(e, made_68, 4u32, 3u32, 0u32, 1u32);
            let made_69 = e.mem.u32(stage);
            let word_70 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_69 + 0x8, word_70);
            let made_71 = e.mem.u32(stage);
            e.mem.set_u32(made_71 + 0xc, 1u32);
            let made_72 = e.mem.u32(stage);
            pass_set_stage(e, held, 4u32, made_72);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
            stage_at(e, held, stage, [6u32, 3u32, 0u32, 1u32], 6u32);
        }
        let word_77 = e.mem.u32(base + 0xb0);
        assign_counted(e, held + 0x5c, word_77);
        let word_78 = e.mem.u32(base + 0x11c);
        assign_counted(e, held + 0x44, word_78);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_d00c, 0x7f0u32);
        e.mem.set_u32(0x011f_c42c, 0x3cu32);
        held = switch_pass(e, held, 0x0120_2240);
        if e.mem.u32(held + 0x18) < 7u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            create_stage_in_cell(e, stage);
            let made_87 = e.mem.u32(stage);
            setup_default_stage(e, made_87, 4u32, 3u32, 0u32, 1u32);
            let made_88 = e.mem.u32(stage);
            let word_89 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_88 + 0x8, word_89);
            let made_90 = e.mem.u32(stage);
            e.mem.set_u32(made_90 + 0xc, 1u32);
            let made_91 = e.mem.u32(stage);
            pass_set_stage(e, held, 4u32, made_91);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
            stage_at(e, held, stage, [6u32, 3u32, 0u32, 1u32], 6u32);
        }
        let word_96 = e.mem.u32(base + 0xb4);
        assign_counted(e, held + 0x5c, word_96);
        let word_97 = e.mem.u32(base + 0x120);
        assign_counted(e, held + 0x44, word_97);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_d02c, 0x780u32);
        e.mem.set_u32(0x011f_c44c, 0x2cu32);
        held = switch_pass(e, held, 0x0120_2244);
        if e.mem.u32(held + 0x18) < 7u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            create_stage_in_cell(e, stage);
            let made_106 = e.mem.u32(stage);
            setup_default_stage(e, made_106, 4u32, 3u32, 0u32, 1u32);
            let made_107 = e.mem.u32(stage);
            let word_108 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_107 + 0x8, word_108);
            let made_109 = e.mem.u32(stage);
            e.mem.set_u32(made_109 + 0xc, 1u32);
            let made_110 = e.mem.u32(stage);
            pass_set_stage(e, held, 4u32, made_110);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
            stage_at(e, held, stage, [6u32, 3u32, 0u32, 1u32], 6u32);
        }
        let word_115 = e.mem.u32(base + 0xb4);
        assign_counted(e, held + 0x5c, word_115);
        let word_116 = e.mem.u32(base + 0x124);
        assign_counted(e, held + 0x44, word_116);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_d030, 0x780u32);
        e.mem.set_u32(0x011f_c450, 0x3cu32);
        held = switch_pass(e, held, 0x0120_2248);
        if e.mem.u32(held + 0x18) < 7u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            create_stage_in_cell(e, stage);
            let made_125 = e.mem.u32(stage);
            setup_default_stage(e, made_125, 4u32, 3u32, 0u32, 1u32);
            let made_126 = e.mem.u32(stage);
            let word_127 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_126 + 0x8, word_127);
            let made_128 = e.mem.u32(stage);
            e.mem.set_u32(made_128 + 0xc, 1u32);
            let made_129 = e.mem.u32(stage);
            pass_set_stage(e, held, 4u32, made_129);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
            stage_at(e, held, stage, [6u32, 3u32, 0u32, 1u32], 6u32);
        }
        let word_134 = e.mem.u32(base + 0xb8);
        assign_counted(e, held + 0x5c, word_134);
        let word_135 = e.mem.u32(base + 0x128);
        assign_counted(e, held + 0x44, word_135);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_d050, 0x7f0u32);
        e.mem.set_u32(0x011f_c470, 0x2cu32);
        held = switch_pass(e, held, 0x0120_224c);
        if e.mem.u32(held + 0x18) < 7u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            create_stage_in_cell(e, stage);
            let made_144 = e.mem.u32(stage);
            setup_default_stage(e, made_144, 4u32, 3u32, 0u32, 1u32);
            let made_145 = e.mem.u32(stage);
            let word_146 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_145 + 0x8, word_146);
            let made_147 = e.mem.u32(stage);
            e.mem.set_u32(made_147 + 0xc, 1u32);
            let made_148 = e.mem.u32(stage);
            pass_set_stage(e, held, 4u32, made_148);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
            stage_at(e, held, stage, [6u32, 3u32, 0u32, 1u32], 6u32);
        }
        let word_153 = e.mem.u32(base + 0xb8);
        assign_counted(e, held + 0x5c, word_153);
        let word_154 = e.mem.u32(base + 0x12c);
        assign_counted(e, held + 0x44, word_154);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        let made_155 = e.mem.u32(stage);
        e.mem.set_u32(0x011f_d054, 0x7f0u32);
        e.mem.set_u32(0x011f_c474, 0x3cu32);
        release_stage(e, made_155);
        release_pass(e, held);
    });
}

// Typed from 00c0e630
/// Configures 9 passes (`01202250`..`01202270`) with stages, shader programs, render states, and constant masks.
pub fn setup_shadow_group_b(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(4, |e, stage| {
        let stage = stage.addr();
        let mut held: u32;
        let word_1 = e.mem.u32(0x0120_2250);
        held = word_1;
        hold_pass(e, held);
        let word_2 = e.mem.u32(held + 0x18);
        if word_2 < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_13 = e.mem.u32(stage);
            setup_default_stage(e, made_13, 5u32, 3u32, 0u32, 1u32);
            let made_14 = e.mem.u32(stage);
            let word_15 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_14 + 0x8, word_15);
            let made_16 = e.mem.u32(stage);
            e.mem.set_u32(made_16 + 0xc, 1u32);
            let made_17 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_17);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_22 = e.mem.u32(base + 0x8c);
        assign_counted(e, held + 0x5c, word_22);
        let word_23 = e.mem.u32(base + 0xdc);
        assign_counted(e, held + 0x44, word_23);
        e.mem.set_u32(0x011f_d084, 0x780u32);
        e.mem.set_u32(0x011f_c4a4, 0x2cu32);
        held = switch_pass(e, held, 0x0120_2254);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_34 = e.mem.u32(stage);
            setup_default_stage(e, made_34, 5u32, 3u32, 0u32, 1u32);
            let made_35 = e.mem.u32(stage);
            let word_36 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_35 + 0x8, word_36);
            let made_37 = e.mem.u32(stage);
            e.mem.set_u32(made_37 + 0xc, 1u32);
            let made_38 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_38);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_43 = e.mem.u32(base + 0x8c);
        assign_counted(e, held + 0x5c, word_43);
        let word_44 = e.mem.u32(base + 0xe0);
        assign_counted(e, held + 0x44, word_44);
        e.mem.set_u32(0x011f_d088, 0x780u32);
        e.mem.set_u32(0x011f_c4a8, 0x2cu32);
        held = switch_pass(e, held, 0x0120_2258);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_55 = e.mem.u32(stage);
            setup_default_stage(e, made_55, 5u32, 3u32, 0u32, 1u32);
            let made_56 = e.mem.u32(stage);
            let word_57 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_56 + 0x8, word_57);
            let made_58 = e.mem.u32(stage);
            e.mem.set_u32(made_58 + 0xc, 1u32);
            let made_59 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_59);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_64 = e.mem.u32(base + 0x8c);
        assign_counted(e, held + 0x5c, word_64);
        let word_65 = e.mem.u32(base + 0xe4);
        assign_counted(e, held + 0x44, word_65);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_d08c, 0x780u32);
        e.mem.set_u32(0x011f_c4ac, 0x3cu32);
        held = switch_pass(e, held, 0x0120_225c);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_76 = e.mem.u32(stage);
            setup_default_stage(e, made_76, 5u32, 3u32, 0u32, 1u32);
            let made_77 = e.mem.u32(stage);
            let word_78 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_77 + 0x8, word_78);
            let made_79 = e.mem.u32(stage);
            e.mem.set_u32(made_79 + 0xc, 1u32);
            let made_80 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_80);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_85 = e.mem.u32(base + 0x90);
        assign_counted(e, held + 0x5c, word_85);
        let word_86 = e.mem.u32(base + 0xe8);
        assign_counted(e, held + 0x44, word_86);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_d0b8, 0x7f0u32);
        e.mem.set_u32(0x011f_c4d8, 0x2cu32);
        held = switch_pass(e, held, 0x0120_2260);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_97 = e.mem.u32(stage);
            setup_default_stage(e, made_97, 5u32, 3u32, 0u32, 1u32);
            let made_98 = e.mem.u32(stage);
            let word_99 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_98 + 0x8, word_99);
            let made_100 = e.mem.u32(stage);
            e.mem.set_u32(made_100 + 0xc, 1u32);
            let made_101 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_101);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_106 = e.mem.u32(base + 0x90);
        assign_counted(e, held + 0x5c, word_106);
        let word_107 = e.mem.u32(base + 0xec);
        assign_counted(e, held + 0x44, word_107);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_d0bc, 0x7f0u32);
        e.mem.set_u32(0x011f_c4dc, 0x3cu32);
        held = switch_pass(e, held, 0x0120_2264);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_118 = e.mem.u32(stage);
            setup_default_stage(e, made_118, 5u32, 3u32, 0u32, 1u32);
            let made_119 = e.mem.u32(stage);
            let word_120 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_119 + 0x8, word_120);
            let made_121 = e.mem.u32(stage);
            e.mem.set_u32(made_121 + 0xc, 1u32);
            let made_122 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_122);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_127 = e.mem.u32(base + 0x94);
        assign_counted(e, held + 0x5c, word_127);
        let word_128 = e.mem.u32(base + 0xf0);
        assign_counted(e, held + 0x44, word_128);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_d0e4, 0x780u32);
        e.mem.set_u32(0x011f_c504, 0x2cu32);
        held = switch_pass(e, held, 0x0120_2268);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_139 = e.mem.u32(stage);
            setup_default_stage(e, made_139, 5u32, 3u32, 0u32, 1u32);
            let made_140 = e.mem.u32(stage);
            let word_141 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_140 + 0x8, word_141);
            let made_142 = e.mem.u32(stage);
            e.mem.set_u32(made_142 + 0xc, 1u32);
            let made_143 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_143);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_148 = e.mem.u32(base + 0x94);
        assign_counted(e, held + 0x5c, word_148);
        let word_149 = e.mem.u32(base + 0xf4);
        assign_counted(e, held + 0x44, word_149);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_d0e8, 0x780u32);
        e.mem.set_u32(0x011f_c508, 0x3cu32);
        held = switch_pass(e, held, 0x0120_226c);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_160 = e.mem.u32(stage);
            setup_default_stage(e, made_160, 5u32, 3u32, 0u32, 1u32);
            let made_161 = e.mem.u32(stage);
            let word_162 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_161 + 0x8, word_162);
            let made_163 = e.mem.u32(stage);
            e.mem.set_u32(made_163 + 0xc, 1u32);
            let made_164 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_164);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_169 = e.mem.u32(base + 0x98);
        assign_counted(e, held + 0x5c, word_169);
        let word_170 = e.mem.u32(base + 0xf8);
        assign_counted(e, held + 0x44, word_170);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_d110, 0x7f0u32);
        e.mem.set_u32(0x011f_c530, 0x2cu32);
        held = switch_pass(e, held, 0x0120_2270);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_181 = e.mem.u32(stage);
            setup_default_stage(e, made_181, 5u32, 3u32, 0u32, 1u32);
            let made_182 = e.mem.u32(stage);
            let word_183 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_182 + 0x8, word_183);
            let made_184 = e.mem.u32(stage);
            e.mem.set_u32(made_184 + 0xc, 1u32);
            let made_185 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_185);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_190 = e.mem.u32(base + 0x98);
        assign_counted(e, held + 0x5c, word_190);
        let word_191 = e.mem.u32(base + 0xfc);
        assign_counted(e, held + 0x44, word_191);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        let made_192 = e.mem.u32(stage);
        e.mem.set_u32(0x011f_d114, 0x7f0u32);
        e.mem.set_u32(0x011f_c534, 0x3cu32);
        release_stage(e, made_192);
        release_pass(e, held);
    });
}

// Typed from 00c0fdc0
/// Configures 8 passes (`01202274`..`01202290`) with stages, shader programs, render states, and constant masks.
pub fn setup_shadow_group_c(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(4, |e, stage| {
        let stage = stage.addr();
        let mut held: u32;
        let word_1 = e.mem.u32(0x0120_2274);
        held = word_1;
        hold_pass(e, held);
        let word_2 = e.mem.u32(held + 0x18);
        if word_2 < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_13 = e.mem.u32(stage);
            setup_default_stage(e, made_13, 5u32, 3u32, 0u32, 1u32);
            let made_14 = e.mem.u32(stage);
            let word_15 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_14 + 0x8, word_15);
            let made_16 = e.mem.u32(stage);
            e.mem.set_u32(made_16 + 0xc, 1u32);
            let made_17 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_17);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_22 = e.mem.u32(base + 0x9c);
        assign_counted(e, held + 0x5c, word_22);
        let word_23 = e.mem.u32(base + 0x100);
        assign_counted(e, held + 0x44, word_23);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_cee4, 0x780u32);
        e.mem.set_u32(0x011f_c304, 0x2cu32);
        held = switch_pass(e, held, 0x0120_2278);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_34 = e.mem.u32(stage);
            setup_default_stage(e, made_34, 5u32, 3u32, 0u32, 1u32);
            let made_35 = e.mem.u32(stage);
            let word_36 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_35 + 0x8, word_36);
            let made_37 = e.mem.u32(stage);
            e.mem.set_u32(made_37 + 0xc, 1u32);
            let made_38 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_38);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_43 = e.mem.u32(base + 0x9c);
        assign_counted(e, held + 0x5c, word_43);
        let word_44 = e.mem.u32(base + 0x104);
        assign_counted(e, held + 0x44, word_44);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_cee8, 0x780u32);
        e.mem.set_u32(0x011f_c308, 0x3cu32);
        held = switch_pass(e, held, 0x0120_227c);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_55 = e.mem.u32(stage);
            setup_default_stage(e, made_55, 5u32, 3u32, 0u32, 1u32);
            let made_56 = e.mem.u32(stage);
            let word_57 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_56 + 0x8, word_57);
            let made_58 = e.mem.u32(stage);
            e.mem.set_u32(made_58 + 0xc, 1u32);
            let made_59 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_59);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_64 = e.mem.u32(base + 0xa0);
        assign_counted(e, held + 0x5c, word_64);
        let word_65 = e.mem.u32(base + 0x108);
        assign_counted(e, held + 0x44, word_65);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_cf10, 0x7f0u32);
        e.mem.set_u32(0x011f_c330, 0x2cu32);
        held = switch_pass(e, held, 0x0120_2280);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_76 = e.mem.u32(stage);
            setup_default_stage(e, made_76, 5u32, 3u32, 0u32, 1u32);
            let made_77 = e.mem.u32(stage);
            let word_78 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_77 + 0x8, word_78);
            let made_79 = e.mem.u32(stage);
            e.mem.set_u32(made_79 + 0xc, 1u32);
            let made_80 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_80);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_85 = e.mem.u32(base + 0xa0);
        assign_counted(e, held + 0x5c, word_85);
        let word_86 = e.mem.u32(base + 0x10c);
        assign_counted(e, held + 0x44, word_86);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_cf14, 0x7f0u32);
        e.mem.set_u32(0x011f_c334, 0x3cu32);
        held = switch_pass(e, held, 0x0120_2284);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_97 = e.mem.u32(stage);
            setup_default_stage(e, made_97, 5u32, 3u32, 0u32, 1u32);
            let made_98 = e.mem.u32(stage);
            let word_99 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_98 + 0x8, word_99);
            let made_100 = e.mem.u32(stage);
            e.mem.set_u32(made_100 + 0xc, 1u32);
            let made_101 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_101);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_106 = e.mem.u32(base + 0xa4);
        assign_counted(e, held + 0x5c, word_106);
        let word_107 = e.mem.u32(base + 0x150);
        assign_counted(e, held + 0x44, word_107);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_cf3c, 0x780u32);
        e.mem.set_u32(0x011f_c35c, 0x2cu32);
        held = switch_pass(e, held, 0x0120_2288);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_118 = e.mem.u32(stage);
            setup_default_stage(e, made_118, 5u32, 3u32, 0u32, 1u32);
            let made_119 = e.mem.u32(stage);
            let word_120 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_119 + 0x8, word_120);
            let made_121 = e.mem.u32(stage);
            e.mem.set_u32(made_121 + 0xc, 1u32);
            let made_122 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_122);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_127 = e.mem.u32(base + 0xa4);
        assign_counted(e, held + 0x5c, word_127);
        let word_128 = e.mem.u32(base + 0x154);
        assign_counted(e, held + 0x44, word_128);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_cf40, 0x780u32);
        e.mem.set_u32(0x011f_c360, 0x3cu32);
        held = switch_pass(e, held, 0x0120_228c);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_139 = e.mem.u32(stage);
            setup_default_stage(e, made_139, 5u32, 3u32, 0u32, 1u32);
            let made_140 = e.mem.u32(stage);
            let word_141 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_140 + 0x8, word_141);
            let made_142 = e.mem.u32(stage);
            e.mem.set_u32(made_142 + 0xc, 1u32);
            let made_143 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_143);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_148 = e.mem.u32(base + 0xa8);
        assign_counted(e, held + 0x5c, word_148);
        let word_149 = e.mem.u32(base + 0x158);
        assign_counted(e, held + 0x44, word_149);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_cf68, 0x7f0u32);
        e.mem.set_u32(0x011f_c388, 0x2cu32);
        held = switch_pass(e, held, 0x0120_2290);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_160 = e.mem.u32(stage);
            setup_default_stage(e, made_160, 5u32, 3u32, 0u32, 1u32);
            let made_161 = e.mem.u32(stage);
            let word_162 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_161 + 0x8, word_162);
            let made_163 = e.mem.u32(stage);
            e.mem.set_u32(made_163 + 0xc, 1u32);
            let made_164 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_164);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_169 = e.mem.u32(base + 0xa8);
        assign_counted(e, held + 0x5c, word_169);
        let word_170 = e.mem.u32(base + 0x15c);
        assign_counted(e, held + 0x44, word_170);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        let made_171 = e.mem.u32(stage);
        e.mem.set_u32(0x011f_cf6c, 0x7f0u32);
        e.mem.set_u32(0x011f_c38c, 0x3cu32);
        release_stage(e, made_171);
        release_pass(e, held);
    });
}

// Translated from 00c11980 (decompiled, FalloutNV.exe 1.4.0.525)

// Typed from 00c11980
/// Configures 5 passes (`012022a0`..`012022b0`) with stages, shader programs, render states, and constant masks.
pub fn setup_shadow_group_d(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(4, |e, stage| {
        let stage = stage.addr();
        let mut held: u32;
        let word_1 = e.mem.u32(0x0120_22a0);
        held = word_1;
        hold_pass(e, held);
        let word_2 = e.mem.u32(held + 0x18);
        if word_2 < 6u32 {
            stage_next(e, held, stage, [0u32, 1u32, 2u32, 1u32]);
            stage_next(e, held, stage, [1u32, 1u32, 2u32, 1u32]);
            stage_next(e, held, stage, [2u32, 1u32, 2u32, 1u32]);
            create_stage_in_cell(e, stage);
            let made_12 = e.mem.u32(stage);
            let word_13 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_12 + 0x8, word_13);
            let made_14 = e.mem.u32(stage);
            e.mem.set_u32(made_14 + 0xc, 1u32);
            let made_15 = e.mem.u32(stage);
            setup_default_stage(e, made_15, 3u32, 3u32, 0u32, 1u32);
            let made_16 = e.mem.u32(stage);
            let word_17 = e.mem.u32(held + 0x14);
            pass_set_stage(e, held, word_17, made_16);
            stage_next(e, held, stage, [4u32, 1u32, 2u32, 1u32]);
            stage_next(e, held, stage, [5u32, 1u32, 2u32, 1u32]);
        }
        let word_24 = e.mem.u32(base + 0xc8);
        assign_counted(e, held + 0x5c, word_24);
        let word_25 = e.mem.u32(base + 0x13c);
        assign_counted(e, held + 0x44, word_25);
        set_pass_render_state(e, held, 0x13u32, 2u32, 1u32);
        set_pass_render_state(e, held, 0x14u32, 2u32, 1u32);
        e.mem.set_u32(0x011f_d1f0, 0x480u32);
        e.mem.set_u32(0x011f_c610, 0x28u32);
        held = switch_pass(e, held, 0x0120_22a4);
        if e.mem.u32(held + 0x18) < 6u32 {
            stage_next(e, held, stage, [0u32, 1u32, 2u32, 1u32]);
            stage_next(e, held, stage, [1u32, 1u32, 2u32, 1u32]);
            stage_next(e, held, stage, [2u32, 1u32, 2u32, 1u32]);
            create_stage_in_cell(e, stage);
            let made_35 = e.mem.u32(stage);
            let word_36 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_35 + 0x8, word_36);
            let made_37 = e.mem.u32(stage);
            e.mem.set_u32(made_37 + 0xc, 1u32);
            let made_38 = e.mem.u32(stage);
            setup_default_stage(e, made_38, 3u32, 3u32, 0u32, 1u32);
            let made_39 = e.mem.u32(stage);
            let word_40 = e.mem.u32(held + 0x14);
            pass_set_stage(e, held, word_40, made_39);
            stage_next(e, held, stage, [4u32, 1u32, 2u32, 1u32]);
            stage_next(e, held, stage, [5u32, 1u32, 2u32, 1u32]);
        }
        let word_47 = e.mem.u32(base + 0xcc);
        assign_counted(e, held + 0x5c, word_47);
        let word_48 = e.mem.u32(base + 0x140);
        assign_counted(e, held + 0x44, word_48);
        set_pass_render_state(e, held, 0x13u32, 2u32, 1u32);
        set_pass_render_state(e, held, 0x14u32, 2u32, 1u32);
        e.mem.set_u32(0x011f_d208, 0x4f0u32);
        e.mem.set_u32(0x011f_c628, 0x28u32);
        held = switch_pass(e, held, 0x0120_22a8);
        if e.mem.u32(held + 0x18) < 6u32 {
            stage_next(e, held, stage, [0u32, 1u32, 2u32, 1u32]);
            stage_next(e, held, stage, [1u32, 1u32, 2u32, 1u32]);
            stage_next(e, held, stage, [2u32, 1u32, 2u32, 1u32]);
            create_stage_in_cell(e, stage);
            let made_58 = e.mem.u32(stage);
            let word_59 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_58 + 0x8, word_59);
            let made_60 = e.mem.u32(stage);
            e.mem.set_u32(made_60 + 0xc, 1u32);
            let made_61 = e.mem.u32(stage);
            setup_default_stage(e, made_61, 3u32, 3u32, 0u32, 1u32);
            let made_62 = e.mem.u32(stage);
            let word_63 = e.mem.u32(held + 0x14);
            pass_set_stage(e, held, word_63, made_62);
            stage_next(e, held, stage, [4u32, 1u32, 2u32, 1u32]);
            stage_next(e, held, stage, [5u32, 1u32, 2u32, 1u32]);
        }
        let word_70 = e.mem.u32(base + 0xd0);
        assign_counted(e, held + 0x5c, word_70);
        let word_71 = e.mem.u32(base + 0x144);
        assign_counted(e, held + 0x44, word_71);
        set_pass_render_state(e, held, 0x13u32, 2u32, 1u32);
        set_pass_render_state(e, held, 0x14u32, 2u32, 1u32);
        let word_72 = e.mem.u32(0x011f_c638);
        e.mem.set_u32(0x011f_d220, 0x480u32);
        e.mem.set_u32(0x011f_c640, word_72);
        held = switch_pass(e, held, 0x0120_22ac);
        if e.mem.u32(held + 0x18) < 6u32 {
            stage_next(e, held, stage, [0u32, 1u32, 2u32, 1u32]);
            stage_next(e, held, stage, [1u32, 1u32, 2u32, 1u32]);
            stage_next(e, held, stage, [2u32, 1u32, 2u32, 1u32]);
            create_stage_in_cell(e, stage);
            let made_82 = e.mem.u32(stage);
            let word_83 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_82 + 0x8, word_83);
            let made_84 = e.mem.u32(stage);
            e.mem.set_u32(made_84 + 0xc, 1u32);
            let made_85 = e.mem.u32(stage);
            setup_default_stage(e, made_85, 3u32, 3u32, 0u32, 1u32);
            let made_86 = e.mem.u32(stage);
            let word_87 = e.mem.u32(held + 0x14);
            pass_set_stage(e, held, word_87, made_86);
            stage_next(e, held, stage, [4u32, 1u32, 2u32, 1u32]);
            stage_next(e, held, stage, [5u32, 1u32, 2u32, 1u32]);
        }
        let word_94 = e.mem.u32(base + 0xd4);
        assign_counted(e, held + 0x5c, word_94);
        let word_95 = e.mem.u32(base + 0x148);
        assign_counted(e, held + 0x44, word_95);
        set_pass_render_state(e, held, 0x13u32, 2u32, 1u32);
        set_pass_render_state(e, held, 0x14u32, 2u32, 1u32);
        let word_96 = e.mem.u32(0x011f_c650);
        e.mem.set_u32(0x011f_d238, 0x480u32);
        e.mem.set_u32(0x011f_c658, word_96);
        held = switch_pass(e, held, 0x0120_22b0);
        if e.mem.u32(held + 0x18) < 6u32 {
            stage_next(e, held, stage, [0u32, 1u32, 2u32, 1u32]);
            stage_next(e, held, stage, [1u32, 1u32, 2u32, 1u32]);
            stage_next(e, held, stage, [2u32, 1u32, 2u32, 1u32]);
            create_stage_in_cell(e, stage);
            let made_106 = e.mem.u32(stage);
            let word_107 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_106 + 0x8, word_107);
            let made_108 = e.mem.u32(stage);
            e.mem.set_u32(made_108 + 0xc, 1u32);
            let made_109 = e.mem.u32(stage);
            setup_default_stage(e, made_109, 3u32, 3u32, 0u32, 1u32);
            let made_110 = e.mem.u32(stage);
            let word_111 = e.mem.u32(held + 0x14);
            pass_set_stage(e, held, word_111, made_110);
            stage_next(e, held, stage, [4u32, 1u32, 2u32, 1u32]);
            stage_next(e, held, stage, [5u32, 1u32, 2u32, 1u32]);
        }
        let word_118 = e.mem.u32(base + 0xd8);
        assign_counted(e, held + 0x5c, word_118);
        let word_119 = e.mem.u32(base + 0x14c);
        assign_counted(e, held + 0x44, word_119);
        set_pass_render_state(e, held, 0x13u32, 2u32, 1u32);
        set_pass_render_state(e, held, 0x14u32, 2u32, 1u32);
        let made_120 = e.mem.u32(stage);
        let word_121 = e.mem.u32(0x011f_c668);
        e.mem.set_u32(0x011f_d250, 0x480u32);
        e.mem.set_u32(0x011f_c670, word_121);
        release_stage(e, made_120);
        release_pass(e, held);
    });
}

// Translated from 00c124c0 (decompiled, FalloutNV.exe 1.4.0.525)

// Typed from 00c124c0
/// Configures 26 passes (`012022c0`..`01202324`) with stages, shader programs, render states, and constant masks.
pub fn setup_shadow_group_e(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(4, |e, stage| {
        let stage = stage.addr();
        let mut held: u32;
        let word_1 = e.mem.u32(0x0120_22c0);
        held = word_1;
        hold_pass(e, held);
        let word_2 = e.mem.u32(held + 0x18);
        if word_2 < 7u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            create_stage_in_cell(e, stage);
            let made_11 = e.mem.u32(stage);
            setup_default_stage(e, made_11, 4u32, 3u32, 0u32, 1u32);
            let made_12 = e.mem.u32(stage);
            let word_13 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_12 + 0x8, word_13);
            let made_14 = e.mem.u32(stage);
            e.mem.set_u32(made_14 + 0xc, 1u32);
            let made_15 = e.mem.u32(stage);
            pass_set_stage(e, held, 4u32, made_15);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
            stage_at(e, held, stage, [6u32, 3u32, 0u32, 1u32], 6u32);
        }
        let word_20 = e.mem.u32(base + 0xac);
        assign_counted(e, held + 0x5c, word_20);
        let word_21 = e.mem.u32(base + 0x104);
        assign_counted(e, held + 0x44, word_21);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_cfec, 0x480u32);
        e.mem.set_u32(0x011f_c40c, 0xcu32);
        held = switch_pass(e, held, 0x0120_22c4);
        if e.mem.u32(held + 0x18) < 7u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            create_stage_in_cell(e, stage);
            let made_30 = e.mem.u32(stage);
            setup_default_stage(e, made_30, 4u32, 3u32, 0u32, 1u32);
            let made_31 = e.mem.u32(stage);
            let word_32 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_31 + 0x8, word_32);
            let made_33 = e.mem.u32(stage);
            e.mem.set_u32(made_33 + 0xc, 1u32);
            let made_34 = e.mem.u32(stage);
            pass_set_stage(e, held, 4u32, made_34);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
            stage_at(e, held, stage, [6u32, 3u32, 0u32, 1u32], 6u32);
        }
        let word_39 = e.mem.u32(base + 0xb0);
        assign_counted(e, held + 0x5c, word_39);
        let word_40 = e.mem.u32(base + 0x104);
        assign_counted(e, held + 0x44, word_40);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_cff8, 0xc80u32);
        e.mem.set_u32(0x011f_c418, 0xcu32);
        held = switch_pass(e, held, 0x0120_22c8);
        if e.mem.u32(held + 0x18) < 7u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            create_stage_in_cell(e, stage);
            let made_49 = e.mem.u32(stage);
            setup_default_stage(e, made_49, 4u32, 3u32, 0u32, 1u32);
            let made_50 = e.mem.u32(stage);
            let word_51 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_50 + 0x8, word_51);
            let made_52 = e.mem.u32(stage);
            e.mem.set_u32(made_52 + 0xc, 1u32);
            let made_53 = e.mem.u32(stage);
            pass_set_stage(e, held, 4u32, made_53);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
            stage_at(e, held, stage, [6u32, 3u32, 0u32, 1u32], 6u32);
        }
        let word_58 = e.mem.u32(base + 0xb4);
        assign_counted(e, held + 0x5c, word_58);
        let word_59 = e.mem.u32(base + 0x108);
        assign_counted(e, held + 0x44, word_59);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_d010, 0x4f0u32);
        e.mem.set_u32(0x011f_c430, 0xcu32);
        held = switch_pass(e, held, 0x0120_22cc);
        if e.mem.u32(held + 0x18) < 7u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            create_stage_in_cell(e, stage);
            let made_68 = e.mem.u32(stage);
            setup_default_stage(e, made_68, 4u32, 3u32, 0u32, 1u32);
            let made_69 = e.mem.u32(stage);
            let word_70 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_69 + 0x8, word_70);
            let made_71 = e.mem.u32(stage);
            e.mem.set_u32(made_71 + 0xc, 1u32);
            let made_72 = e.mem.u32(stage);
            pass_set_stage(e, held, 4u32, made_72);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
            stage_at(e, held, stage, [6u32, 3u32, 0u32, 1u32], 6u32);
        }
        let word_77 = e.mem.u32(base + 0xb8);
        assign_counted(e, held + 0x5c, word_77);
        let word_78 = e.mem.u32(base + 0x108);
        assign_counted(e, held + 0x44, word_78);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_d01c, 0xcf0u32);
        e.mem.set_u32(0x011f_c43c, 0xcu32);
        held = switch_pass(e, held, 0x0120_22d0);
        if e.mem.u32(held + 0x18) < 7u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            create_stage_in_cell(e, stage);
            let made_87 = e.mem.u32(stage);
            setup_default_stage(e, made_87, 4u32, 3u32, 0u32, 1u32);
            let made_88 = e.mem.u32(stage);
            let word_89 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_88 + 0x8, word_89);
            let made_90 = e.mem.u32(stage);
            e.mem.set_u32(made_90 + 0xc, 1u32);
            let made_91 = e.mem.u32(stage);
            pass_set_stage(e, held, 4u32, made_91);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
            stage_at(e, held, stage, [6u32, 3u32, 0u32, 1u32], 6u32);
        }
        let word_96 = e.mem.u32(base + 0xbc);
        assign_counted(e, held + 0x5c, word_96);
        let word_97 = e.mem.u32(base + 0x10c);
        assign_counted(e, held + 0x44, word_97);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_d034, 0x480u32);
        e.mem.set_u32(0x011f_c454, 0xcu32);
        held = switch_pass(e, held, 0x0120_22d4);
        if e.mem.u32(held + 0x18) < 7u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            create_stage_in_cell(e, stage);
            let made_106 = e.mem.u32(stage);
            setup_default_stage(e, made_106, 4u32, 3u32, 0u32, 1u32);
            let made_107 = e.mem.u32(stage);
            let word_108 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_107 + 0x8, word_108);
            let made_109 = e.mem.u32(stage);
            e.mem.set_u32(made_109 + 0xc, 1u32);
            let made_110 = e.mem.u32(stage);
            pass_set_stage(e, held, 4u32, made_110);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
            stage_at(e, held, stage, [6u32, 3u32, 0u32, 1u32], 6u32);
        }
        let word_115 = e.mem.u32(base + 0xc0);
        assign_counted(e, held + 0x5c, word_115);
        let word_116 = e.mem.u32(base + 0x10c);
        assign_counted(e, held + 0x44, word_116);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_d040, 0xc80u32);
        e.mem.set_u32(0x011f_c460, 0xcu32);
        held = switch_pass(e, held, 0x0120_22d8);
        if e.mem.u32(held + 0x18) < 7u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            create_stage_in_cell(e, stage);
            let made_125 = e.mem.u32(stage);
            setup_default_stage(e, made_125, 4u32, 3u32, 0u32, 1u32);
            let made_126 = e.mem.u32(stage);
            let word_127 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_126 + 0x8, word_127);
            let made_128 = e.mem.u32(stage);
            e.mem.set_u32(made_128 + 0xc, 1u32);
            let made_129 = e.mem.u32(stage);
            pass_set_stage(e, held, 4u32, made_129);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
            stage_at(e, held, stage, [6u32, 3u32, 0u32, 1u32], 6u32);
        }
        let word_134 = e.mem.u32(base + 0xc4);
        assign_counted(e, held + 0x5c, word_134);
        let word_135 = e.mem.u32(base + 0x110);
        assign_counted(e, held + 0x44, word_135);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_d058, 0x4f0u32);
        e.mem.set_u32(0x011f_c478, 0xcu32);
        held = switch_pass(e, held, 0x0120_22dc);
        if e.mem.u32(held + 0x18) < 7u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            create_stage_in_cell(e, stage);
            let made_144 = e.mem.u32(stage);
            setup_default_stage(e, made_144, 4u32, 3u32, 0u32, 1u32);
            let made_145 = e.mem.u32(stage);
            let word_146 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_145 + 0x8, word_146);
            let made_147 = e.mem.u32(stage);
            e.mem.set_u32(made_147 + 0xc, 1u32);
            let made_148 = e.mem.u32(stage);
            pass_set_stage(e, held, 4u32, made_148);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
            stage_at(e, held, stage, [6u32, 3u32, 0u32, 1u32], 6u32);
        }
        let word_153 = e.mem.u32(base + 0xc8);
        assign_counted(e, held + 0x5c, word_153);
        let word_154 = e.mem.u32(base + 0x110);
        assign_counted(e, held + 0x44, word_154);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_d064, 0xcf0u32);
        e.mem.set_u32(0x011f_c484, 0xcu32);
        held = switch_pass(e, held, 0x0120_22e0);
        let word_155 = e.mem.u32(held + 0x18);
        if word_155 < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_166 = e.mem.u32(stage);
            setup_default_stage(e, made_166, 5u32, 3u32, 0u32, 1u32);
            let made_167 = e.mem.u32(stage);
            let word_168 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_167 + 0x8, word_168);
            let made_169 = e.mem.u32(stage);
            e.mem.set_u32(made_169 + 0xc, 1u32);
            let made_170 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_170);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_175 = e.mem.u32(base + 0x8c);
        assign_counted(e, held + 0x5c, word_175);
        let word_176 = e.mem.u32(base + 0xf4);
        assign_counted(e, held + 0x44, word_176);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_d080, 0x780u32);
        e.mem.set_u32(0x011f_c4a0, 0x2cu32);
        held = switch_pass(e, held, 0x0120_22e4);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_187 = e.mem.u32(stage);
            setup_default_stage(e, made_187, 5u32, 3u32, 0u32, 1u32);
            let made_188 = e.mem.u32(stage);
            let word_189 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_188 + 0x8, word_189);
            let made_190 = e.mem.u32(stage);
            e.mem.set_u32(made_190 + 0xc, 1u32);
            let made_191 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_191);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_196 = e.mem.u32(base + 0x90);
        assign_counted(e, held + 0x5c, word_196);
        let word_197 = e.mem.u32(base + 0xf4);
        assign_counted(e, held + 0x44, word_197);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_d09c, 0xf80u32);
        e.mem.set_u32(0x011f_c4bc, 0x2cu32);
        held = switch_pass(e, held, 0x0120_22e8);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_208 = e.mem.u32(stage);
            setup_default_stage(e, made_208, 5u32, 3u32, 0u32, 1u32);
            let made_209 = e.mem.u32(stage);
            let word_210 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_209 + 0x8, word_210);
            let made_211 = e.mem.u32(stage);
            e.mem.set_u32(made_211 + 0xc, 1u32);
            let made_212 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_212);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_217 = e.mem.u32(base + 0x94);
        pass_set_vs(e, held, word_217);
        let word_218 = e.mem.u32(base + 0xf8);
        pass_set_ps(e, held, word_218);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_d0b4, 0x7f0u32);
        e.mem.set_u32(0x011f_c4d4, 0x2cu32);
        held = switch_pass(e, held, 0x0120_22ec);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_229 = e.mem.u32(stage);
            setup_default_stage(e, made_229, 5u32, 3u32, 0u32, 1u32);
            let made_230 = e.mem.u32(stage);
            let word_231 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_230 + 0x8, word_231);
            let made_232 = e.mem.u32(stage);
            e.mem.set_u32(made_232 + 0xc, 1u32);
            let made_233 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_233);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_238 = e.mem.u32(base + 0x98);
        pass_set_vs(e, held, word_238);
        let word_239 = e.mem.u32(base + 0xf8);
        pass_set_ps(e, held, word_239);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_d0cc, 0xff0u32);
        e.mem.set_u32(0x011f_c4ec, 0x2cu32);
        held = switch_pass(e, held, 0x0120_22f0);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_250 = e.mem.u32(stage);
            setup_default_stage(e, made_250, 5u32, 3u32, 0u32, 1u32);
            let made_251 = e.mem.u32(stage);
            let word_252 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_251 + 0x8, word_252);
            let made_253 = e.mem.u32(stage);
            e.mem.set_u32(made_253 + 0xc, 1u32);
            let made_254 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_254);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_259 = e.mem.u32(base + 0x9c);
        pass_set_vs(e, held, word_259);
        let word_260 = e.mem.u32(base + 0xfc);
        pass_set_ps(e, held, word_260);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_d0e0, 0x780u32);
        e.mem.set_u32(0x011f_c500, 0x2cu32);
        held = switch_pass(e, held, 0x0120_22f4);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_271 = e.mem.u32(stage);
            setup_default_stage(e, made_271, 5u32, 3u32, 0u32, 1u32);
            let made_272 = e.mem.u32(stage);
            let word_273 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_272 + 0x8, word_273);
            let made_274 = e.mem.u32(stage);
            e.mem.set_u32(made_274 + 0xc, 1u32);
            let made_275 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_275);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_280 = e.mem.u32(base + 0xa0);
        pass_set_vs(e, held, word_280);
        let word_281 = e.mem.u32(base + 0xfc);
        pass_set_ps(e, held, word_281);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_d0f8, 0xf80u32);
        e.mem.set_u32(0x011f_c518, 0x2cu32);
        held = switch_pass(e, held, 0x0120_22f8);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_292 = e.mem.u32(stage);
            setup_default_stage(e, made_292, 5u32, 3u32, 0u32, 1u32);
            let made_293 = e.mem.u32(stage);
            let word_294 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_293 + 0x8, word_294);
            let made_295 = e.mem.u32(stage);
            e.mem.set_u32(made_295 + 0xc, 1u32);
            let made_296 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_296);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_301 = e.mem.u32(base + 0xa4);
        pass_set_vs(e, held, word_301);
        let word_302 = e.mem.u32(base + 0x100);
        pass_set_ps(e, held, word_302);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_d10c, 0x7f0u32);
        e.mem.set_u32(0x011f_c52c, 0x2cu32);
        held = switch_pass(e, held, 0x0120_22fc);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_313 = e.mem.u32(stage);
            setup_default_stage(e, made_313, 5u32, 3u32, 0u32, 1u32);
            let made_314 = e.mem.u32(stage);
            let word_315 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_314 + 0x8, word_315);
            let made_316 = e.mem.u32(stage);
            e.mem.set_u32(made_316 + 0xc, 1u32);
            let made_317 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_317);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_322 = e.mem.u32(base + 0xa8);
        pass_set_vs(e, held, word_322);
        let word_323 = e.mem.u32(base + 0x100);
        pass_set_ps(e, held, word_323);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_d124, 0xff0u32);
        e.mem.set_u32(0x011f_c544, 0x2cu32);
        held = switch_pass(e, held, 0x0120_2300);
        if e.mem.u32(held + 0x18) < 4u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            create_stage_in_cell(e, stage);
            let made_330 = e.mem.u32(stage);
            let word_331 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_330 + 0x8, word_331);
            let made_332 = e.mem.u32(stage);
            e.mem.set_u32(made_332 + 0xc, 1u32);
            let made_333 = e.mem.u32(stage);
            setup_default_stage(e, made_333, 3u32, 3u32, 0u32, 1u32);
            let made_334 = e.mem.u32(stage);
            pass_set_stage(e, held, 3u32, made_334);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
        }
        let word_337 = e.mem.u32(base + 0xcc);
        pass_set_vs(e, held, word_337);
        let word_338 = e.mem.u32(base + 0x114);
        pass_set_ps(e, held, word_338);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        pass_set_blend(e, held, 2u32, 2u32, 0u32);
        e.mem.set_u32(0x011f_d14c, 0x780u32);
        e.mem.set_u32(0x011f_c56c, 0xcu32);
        held = switch_pass(e, held, 0x0120_2304);
        if e.mem.u32(held + 0x18) < 4u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            create_stage_in_cell(e, stage);
            let made_345 = e.mem.u32(stage);
            let word_346 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_345 + 0x8, word_346);
            let made_347 = e.mem.u32(stage);
            e.mem.set_u32(made_347 + 0xc, 1u32);
            let made_348 = e.mem.u32(stage);
            setup_default_stage(e, made_348, 3u32, 3u32, 0u32, 1u32);
            let made_349 = e.mem.u32(stage);
            pass_set_stage(e, held, 3u32, made_349);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
        }
        let word_352 = e.mem.u32(base + 0xd0);
        pass_set_vs(e, held, word_352);
        let word_353 = e.mem.u32(base + 0x114);
        pass_set_ps(e, held, word_353);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        pass_set_blend(e, held, 2u32, 2u32, 0u32);
        e.mem.set_u32(0x011f_d158, 0xf80u32);
        e.mem.set_u32(0x011f_c578, 0xcu32);
        held = switch_pass(e, held, 0x0120_2308);
        if e.mem.u32(held + 0x18) < 4u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            create_stage_in_cell(e, stage);
            let made_360 = e.mem.u32(stage);
            let word_361 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_360 + 0x8, word_361);
            let made_362 = e.mem.u32(stage);
            e.mem.set_u32(made_362 + 0xc, 1u32);
            let made_363 = e.mem.u32(stage);
            setup_default_stage(e, made_363, 3u32, 3u32, 0u32, 1u32);
            let made_364 = e.mem.u32(stage);
            pass_set_stage(e, held, 3u32, made_364);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
        }
        let word_367 = e.mem.u32(base + 0xd4);
        pass_set_vs(e, held, word_367);
        let word_368 = e.mem.u32(base + 0x118);
        pass_set_ps(e, held, word_368);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        pass_set_blend(e, held, 2u32, 2u32, 0u32);
        e.mem.set_u32(0x011f_d17c, 0x780u32);
        e.mem.set_u32(0x011f_c59c, 0xcu32);
        held = switch_pass(e, held, 0x0120_230c);
        if e.mem.u32(held + 0x18) < 4u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            create_stage_in_cell(e, stage);
            let made_375 = e.mem.u32(stage);
            let word_376 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_375 + 0x8, word_376);
            let made_377 = e.mem.u32(stage);
            e.mem.set_u32(made_377 + 0xc, 1u32);
            let made_378 = e.mem.u32(stage);
            setup_default_stage(e, made_378, 3u32, 3u32, 0u32, 1u32);
            let made_379 = e.mem.u32(stage);
            pass_set_stage(e, held, 3u32, made_379);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
        }
        let word_382 = e.mem.u32(base + 0xd8);
        pass_set_vs(e, held, word_382);
        let word_383 = e.mem.u32(base + 0x118);
        pass_set_ps(e, held, word_383);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        pass_set_blend(e, held, 2u32, 2u32, 0u32);
        e.mem.set_u32(0x011f_d188, 0xf80u32);
        e.mem.set_u32(0x011f_c5a8, 0xcu32);
        held = switch_pass(e, held, 0x0120_2310);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_400 = e.mem.u32(base + 0xdc);
        pass_set_vs(e, held, word_400);
        let word_401 = e.mem.u32(base + 0x11c);
        pass_set_ps(e, held, word_401);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_cf94, 0x0008_0780u32);
        e.mem.set_u32(0x011f_c3b4, 0x13cu32);
        e.mem.set_u32(0x011f_b7d4, 0x300u32);
        held = switch_pass(e, held, 0x0120_2314);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_418 = e.mem.u32(base + 0xe0);
        pass_set_vs(e, held, word_418);
        let word_419 = e.mem.u32(base + 0x11c);
        pass_set_ps(e, held, word_419);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_cfa0, 0x0008_0f80u32);
        e.mem.set_u32(0x011f_c3c0, 0x13cu32);
        e.mem.set_u32(0x011f_b7e0, 0x300u32);
        held = switch_pass(e, held, 0x0120_2318);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_436 = e.mem.u32(base + 0xe4);
        pass_set_vs(e, held, word_436);
        let word_437 = e.mem.u32(base + 0x120);
        pass_set_ps(e, held, word_437);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_cfb0, 0x0008_0780u32);
        e.mem.set_u32(0x011f_c3d0, 0x13cu32);
        e.mem.set_u32(0x011f_b7f0, 0x300u32);
        held = switch_pass(e, held, 0x0120_231c);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_454 = e.mem.u32(base + 0xe8);
        pass_set_vs(e, held, word_454);
        let word_455 = e.mem.u32(base + 0x120);
        pass_set_ps(e, held, word_455);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_cfbc, 0x0008_0f80u32);
        e.mem.set_u32(0x011f_c3dc, 0x13cu32);
        e.mem.set_u32(0x011f_b7fc, 0x300u32);
        held = switch_pass(e, held, 0x0120_2320);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_472 = e.mem.u32(base + 0xec);
        pass_set_vs(e, held, word_472);
        let word_473 = e.mem.u32(base + 0x124);
        pass_set_ps(e, held, word_473);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        e.mem.set_u32(0x011f_cfcc, 0x0008_0780u32);
        e.mem.set_u32(0x011f_c3ec, 0x13cu32);
        e.mem.set_u32(0x011f_b80c, 0x300u32);
        held = switch_pass(e, held, 0x0120_2324);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_490 = e.mem.u32(base + 0xf0);
        pass_set_vs(e, held, word_490);
        let word_491 = e.mem.u32(base + 0x124);
        pass_set_ps(e, held, word_491);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        let made_492 = e.mem.u32(stage);
        e.mem.set_u32(0x011f_cfd8, 0x0008_0f80u32);
        e.mem.set_u32(0x011f_c3f8, 0x13cu32);
        e.mem.set_u32(0x011f_b818, 0x300u32);
        release_stage(e, made_492);
        release_pass(e, held);
    });
}

// Translated from 00c16400 (decompiled, FalloutNV.exe 1.4.0.525)

// Typed from 00c16400
/// Configures 10 passes (`01202350`..`01202374`) with stages, shader programs, render states, and constant masks.
pub fn setup_shadow_group_f(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(4, |e, stage| {
        let stage = stage.addr();
        let mut held: u32;
        let word_1 = e.mem.u32(0x0120_2350);
        held = word_1;
        hold_pass(e, held);
        let word_2 = e.mem.u32(held + 0x18);
        if word_2 < 1u32 {
            stage_next(e, held, stage, [0u32, 1u32, 2u32, 1u32]);
        }
        let word_6 = e.mem.u32(base + 0x8c);
        assign_counted(e, held + 0x5c, word_6);
        let word_7 = e.mem.u32(base + 0x104);
        assign_counted(e, held + 0x44, word_7);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        let word_8 = e.mem.u32(0x011f_cde0);
        let word_9 = e.mem.u32(0x011f_c200);
        let word_10 = e.mem.u32(0x011f_b620);
        e.mem.set_u32(0x011f_ce00, word_8);
        let word_11 = e.mem.u32(0x011f_aa40);
        e.mem.set_u32(0x011f_c220, word_9);
        e.mem.set_u32(0x011f_b640, word_10);
        e.mem.set_u32(0x011f_aa60, word_11);
        held = switch_pass(e, held, 0x0120_2354);
        if e.mem.u32(held + 0x18) < 2u32 {
            stage_next(e, held, stage, [0u32, 1u32, 2u32, 1u32]);
            stage_next(e, held, stage, [0u32, 1u32, 2u32, 1u32]);
        }
        let word_18 = e.mem.u32(base + 0x90);
        assign_counted(e, held + 0x5c, word_18);
        let word_19 = e.mem.u32(base + 0x108);
        assign_counted(e, held + 0x44, word_19);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        let word_20 = e.mem.u32(0x011f_ce10);
        let word_21 = e.mem.u32(0x011f_c230);
        let word_22 = e.mem.u32(0x011f_b650);
        e.mem.set_u32(0x011f_ce68, word_20);
        let word_23 = e.mem.u32(0x011f_aa70);
        e.mem.set_u32(0x011f_c288, word_21);
        e.mem.set_u32(0x011f_b6a8, word_22);
        e.mem.set_u32(0x011f_aac8, word_23);
        held = switch_pass(e, held, 0x0120_2358);
        if e.mem.u32(held + 0x18) < 2u32 {
            stage_next(e, held, stage, [0u32, 1u32, 2u32, 1u32]);
            stage_next(e, held, stage, [0u32, 1u32, 2u32, 1u32]);
        }
        let word_30 = e.mem.u32(base + 0x94);
        assign_counted(e, held + 0x5c, word_30);
        let word_31 = e.mem.u32(base + 0x10c);
        assign_counted(e, held + 0x44, word_31);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        let word_32 = e.mem.u32(0x011f_ce7c);
        let word_33 = e.mem.u32(0x011f_c29c);
        let word_34 = e.mem.u32(0x011f_b6bc);
        e.mem.set_u32(0x011f_ce6c, word_32);
        let word_35 = e.mem.u32(0x011f_aadc);
        e.mem.set_u32(0x011f_c28c, word_33);
        e.mem.set_u32(0x011f_b6ac, word_34);
        e.mem.set_u32(0x011f_aacc, word_35);
        held = switch_pass(e, held, 0x0120_235c);
        let word_36 = e.mem.u32(held + 0x18);
        if word_36 < 4u32 {
            stage_next(e, held, stage, [0u32, 1u32, 2u32, 1u32]);
            create_stage_in_cell(e, stage);
            let made_40 = e.mem.u32(stage);
            setup_default_stage(e, made_40, 1u32, 3u32, 2u32, 1u32);
            let made_41 = e.mem.u32(stage);
            let word_42 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_41 + 0x8, word_42);
            let made_43 = e.mem.u32(stage);
            let word_44 = e.mem.u32(held + 0x14);
            pass_set_stage(e, held, word_44, made_43);
            create_stage_in_cell(e, stage);
            let made_45 = e.mem.u32(stage);
            setup_default_stage(e, made_45, 2u32, 3u32, 2u32, 1u32);
            let made_46 = e.mem.u32(stage);
            let word_47 = e.mem.u32(0x011f_9538);
            e.mem.set_u32(made_46 + 0x8, word_47);
            let made_48 = e.mem.u32(stage);
            let word_49 = e.mem.u32(held + 0x14);
            pass_set_stage(e, held, word_49, made_48);
            create_stage_in_cell(e, stage);
            let made_50 = e.mem.u32(stage);
            setup_default_stage(e, made_50, 3u32, 1u32, 2u32, 1u32);
            let made_51 = e.mem.u32(stage);
            let word_52 = e.mem.u32(0x011f_950c);
            e.mem.set_u32(made_51 + 0x8, word_52);
            let made_53 = e.mem.u32(stage);
            let word_54 = e.mem.u32(held + 0x14);
            pass_set_stage(e, held, word_54, made_53);
        }
        let word_55 = e.mem.u32(base + 0x98);
        assign_counted(e, held + 0x5c, word_55);
        let word_56 = e.mem.u32(base + 0x110);
        assign_counted(e, held + 0x44, word_56);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        let word_57 = e.mem.u32(0x011f_ce70);
        let word_58 = e.mem.u32(0x011f_c290);
        let word_59 = e.mem.u32(0x011f_b6b0);
        e.mem.set_u32(0x011f_ce78, word_57);
        let word_60 = e.mem.u32(0x011f_aad0);
        e.mem.set_u32(0x011f_c298, word_58);
        e.mem.set_u32(0x011f_b6b8, word_59);
        e.mem.set_u32(0x011f_aad8, word_60);
        held = switch_pass(e, held, 0x0120_2360);
        if e.mem.u32(held + 0x18) < 1u32 {
            stage_next(e, held, stage, [0u32, 1u32, 2u32, 1u32]);
        }
        let word_64 = e.mem.u32(base + 0x9c);
        assign_counted(e, held + 0x5c, word_64);
        let word_65 = e.mem.u32(base + 0x114);
        assign_counted(e, held + 0x44, word_65);
        set_pass_render_state(e, held, 0x13u32, 2u32, 1u32);
        set_pass_render_state(e, held, 0x14u32, 2u32, 1u32);
        let word_66 = e.mem.u32(0x011f_d130);
        let word_67 = e.mem.u32(0x011f_c550);
        let word_68 = e.mem.u32(0x011f_b970);
        e.mem.set_u32(0x011f_d140, word_66);
        let word_69 = e.mem.u32(0x011f_ad90);
        e.mem.set_u32(0x011f_c560, word_67);
        e.mem.set_u32(0x011f_b980, word_68);
        e.mem.set_u32(0x011f_ada0, word_69);
        held = switch_pass(e, held, 0x0120_2364);
        if e.mem.u32(held + 0x18) < 4u32 {
            stage_next(e, held, stage, [0u32, 1u32, 2u32, 1u32]);
            create_stage_in_cell(e, stage);
            let made_73 = e.mem.u32(stage);
            setup_default_stage(e, made_73, 1u32, 3u32, 2u32, 1u32);
            let made_74 = e.mem.u32(stage);
            let word_75 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_74 + 0x8, word_75);
            let made_76 = e.mem.u32(stage);
            let word_77 = e.mem.u32(held + 0x14);
            pass_set_stage(e, held, word_77, made_76);
            create_stage_in_cell(e, stage);
            let made_78 = e.mem.u32(stage);
            setup_default_stage(e, made_78, 2u32, 3u32, 2u32, 1u32);
            let made_79 = e.mem.u32(stage);
            let word_80 = e.mem.u32(0x011f_9538);
            e.mem.set_u32(made_79 + 0x8, word_80);
            let made_81 = e.mem.u32(stage);
            let word_82 = e.mem.u32(held + 0x14);
            pass_set_stage(e, held, word_82, made_81);
            create_stage_in_cell(e, stage);
            let made_83 = e.mem.u32(stage);
            setup_default_stage(e, made_83, 3u32, 1u32, 2u32, 1u32);
            let made_84 = e.mem.u32(stage);
            let word_85 = e.mem.u32(0x011f_950c);
            e.mem.set_u32(made_84 + 0x8, word_85);
            let made_86 = e.mem.u32(stage);
            let word_87 = e.mem.u32(held + 0x14);
            pass_set_stage(e, held, word_87, made_86);
        }
        let word_88 = e.mem.u32(base + 0xa0);
        assign_counted(e, held + 0x5c, word_88);
        let word_89 = e.mem.u32(base + 0x118);
        assign_counted(e, held + 0x44, word_89);
        set_pass_render_state(e, held, 0x13u32, 2u32, 1u32);
        set_pass_render_state(e, held, 0x14u32, 2u32, 1u32);
        let word_90 = e.mem.u32(0x011f_d134);
        let word_91 = e.mem.u32(0x011f_c554);
        let word_92 = e.mem.u32(0x011f_b974);
        e.mem.set_u32(0x011f_d144, word_90);
        let word_93 = e.mem.u32(0x011f_ad94);
        e.mem.set_u32(0x011f_c564, word_91);
        e.mem.set_u32(0x011f_b984, word_92);
        e.mem.set_u32(0x011f_ada4, word_93);
        held = switch_pass(e, held, 0x0120_236c);
        if e.mem.u32(held + 0x18) < 1u32 {
            stage_next(e, held, stage, [0u32, 1u32, 2u32, 1u32]);
        }
        let word_97 = e.mem.u32(base + 0xa8);
        assign_counted(e, held + 0x5c, word_97);
        let word_98 = e.mem.u32(base + 0x120);
        assign_counted(e, held + 0x44, word_98);
        set_pass_render_state(e, held, 0x13u32, 2u32, 1u32);
        set_pass_render_state(e, held, 0x14u32, 2u32, 1u32);
        let word_99 = e.mem.u32(0x011f_d1d0);
        let word_100 = e.mem.u32(0x011f_c5f0);
        let word_101 = e.mem.u32(0x011f_ba10);
        e.mem.set_u32(0x011f_d1e0, word_99);
        let word_102 = e.mem.u32(0x011f_ae30);
        e.mem.set_u32(0x011f_c600, word_100);
        e.mem.set_u32(0x011f_ba20, word_101);
        e.mem.set_u32(0x011f_ae40, word_102);
        held = switch_pass(e, held, 0x0120_2370);
        if e.mem.u32(held + 0x18) < 4u32 {
            stage_next(e, held, stage, [0u32, 1u32, 2u32, 1u32]);
            create_stage_in_cell(e, stage);
            let made_106 = e.mem.u32(stage);
            setup_default_stage(e, made_106, 1u32, 3u32, 2u32, 1u32);
            let made_107 = e.mem.u32(stage);
            let word_108 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_107 + 0x8, word_108);
            let made_109 = e.mem.u32(stage);
            let word_110 = e.mem.u32(held + 0x14);
            pass_set_stage(e, held, word_110, made_109);
            create_stage_in_cell(e, stage);
            let made_111 = e.mem.u32(stage);
            setup_default_stage(e, made_111, 2u32, 3u32, 2u32, 1u32);
            let made_112 = e.mem.u32(stage);
            let word_113 = e.mem.u32(0x011f_9538);
            e.mem.set_u32(made_112 + 0x8, word_113);
            let made_114 = e.mem.u32(stage);
            let word_115 = e.mem.u32(held + 0x14);
            pass_set_stage(e, held, word_115, made_114);
            create_stage_in_cell(e, stage);
            let made_116 = e.mem.u32(stage);
            setup_default_stage(e, made_116, 3u32, 1u32, 2u32, 1u32);
            let made_117 = e.mem.u32(stage);
            let word_118 = e.mem.u32(0x011f_950c);
            e.mem.set_u32(made_117 + 0x8, word_118);
            let made_119 = e.mem.u32(stage);
            let word_120 = e.mem.u32(held + 0x14);
            pass_set_stage(e, held, word_120, made_119);
        }
        let word_121 = e.mem.u32(base + 0xac);
        assign_counted(e, held + 0x5c, word_121);
        let word_122 = e.mem.u32(base + 0x124);
        assign_counted(e, held + 0x44, word_122);
        set_pass_render_state(e, held, 0x13u32, 2u32, 1u32);
        set_pass_render_state(e, held, 0x14u32, 2u32, 1u32);
        let word_123 = e.mem.u32(0x011f_d1d4);
        let word_124 = e.mem.u32(0x011f_c5f4);
        let word_125 = e.mem.u32(0x011f_ba14);
        e.mem.set_u32(0x011f_d1e4, word_123);
        let word_126 = e.mem.u32(0x011f_ae34);
        e.mem.set_u32(0x011f_c604, word_124);
        e.mem.set_u32(0x011f_ba24, word_125);
        e.mem.set_u32(0x011f_ae44, word_126);
        held = switch_pass(e, held, 0x0120_2368);
        if e.mem.u32(held + 0x18) < 1u32 {
            stage_next(e, held, stage, [0u32, 1u32, 2u32, 1u32]);
        }
        let word_130 = e.mem.u32(base + 0xa4);
        assign_counted(e, held + 0x5c, word_130);
        let word_131 = e.mem.u32(base + 0x11c);
        assign_counted(e, held + 0x44, word_131);
        set_pass_render_state(e, held, 0x13u32, 9u32, 1u32);
        set_pass_render_state(e, held, 0x14u32, 1u32, 1u32);
        let word_132 = e.mem.u32(0x011f_d1a8);
        let word_133 = e.mem.u32(0x011f_c5c8);
        let word_134 = e.mem.u32(0x011f_b9e8);
        e.mem.set_u32(0x011f_d1c4, word_132);
        let word_135 = e.mem.u32(0x011f_ae08);
        e.mem.set_u32(0x011f_c5e4, word_133);
        e.mem.set_u32(0x011f_ba04, word_134);
        e.mem.set_u32(0x011f_ae24, word_135);
        held = switch_pass(e, held, 0x0120_2374);
        if e.mem.u32(held + 0x18) < 1u32 {
            stage_next(e, held, stage, [0u32, 1u32, 2u32, 1u32]);
        }
        let word_139 = e.mem.u32(base + 0xb0);
        assign_counted(e, held + 0x5c, word_139);
        let word_140 = e.mem.u32(base + 0x128);
        assign_counted(e, held + 0x44, word_140);
        set_pass_render_state(e, held, 0x1bu32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x13u32, 5u32, 1u32);
        set_pass_render_state(e, held, 0x14u32, 6u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 3u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 0u32, 1u32);
        let word_141 = e.mem.u32(0x011f_d5c8);
        let word_142 = e.mem.u32(0x011f_c9e8);
        let word_143 = e.mem.u32(0x011f_be08);
        e.mem.set_u32(0x011f_d5d8, word_141);
        let word_144 = e.mem.u32(0x011f_b228);
        e.mem.set_u32(0x011f_b238, word_144);
        let made_145 = e.mem.u32(stage);
        e.mem.set_u32(0x011f_c9f8, word_142);
        e.mem.set_u32(0x011f_be18, word_143);
        release_stage(e, made_145);
        release_pass(e, held);
    });
}

// Typed from 00c17510
/// Configures 20 passes (`01202378`..`012023c4`) with stages, shader programs, render states, and constant masks.
pub fn setup_shadow_group_g(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(4, |e, stage| {
        let stage = stage.addr();
        let mut held: u32;
        let word_1 = e.mem.u32(0x0120_2378);
        held = word_1;
        hold_pass(e, held);
        let word_2 = e.mem.u32(held + 0x18);
        if word_2 < 7u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            create_stage_in_cell(e, stage);
            let made_11 = e.mem.u32(stage);
            setup_default_stage(e, made_11, 4u32, 3u32, 2u32, 1u32);
            let made_12 = e.mem.u32(stage);
            let word_13 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_12 + 0x8, word_13);
            let made_14 = e.mem.u32(stage);
            e.mem.set_u32(made_14 + 0xc, 1u32);
            let made_15 = e.mem.u32(stage);
            pass_set_stage(e, held, 4u32, made_15);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
            stage_at(e, held, stage, [6u32, 3u32, 2u32, 1u32], 6u32);
        }
        let word_20 = e.mem.u32(base + 0xb4);
        assign_counted(e, held + 0x5c, word_20);
        let word_21 = e.mem.u32(0x011f_db9c);
        assign_counted(e, held + 0x44, word_21);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        let word_22 = e.mem.u32(0x011f_cfdc);
        let word_23 = e.mem.u32(0x011f_c3fc);
        let word_24 = e.mem.u32(0x011f_b81c);
        e.mem.set_u32(0x011f_cffc, word_22);
        let word_25 = e.mem.u32(0x011f_ac3c);
        e.mem.set_u32(0x011f_c41c, word_23);
        e.mem.set_u32(0x011f_b83c, word_24);
        e.mem.set_u32(0x011f_ac5c, word_25);
        held = switch_pass(e, held, 0x0120_237c);
        if e.mem.u32(held + 0x18) < 7u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            create_stage_in_cell(e, stage);
            let made_34 = e.mem.u32(stage);
            setup_default_stage(e, made_34, 4u32, 3u32, 2u32, 1u32);
            let made_35 = e.mem.u32(stage);
            let word_36 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_35 + 0x8, word_36);
            let made_37 = e.mem.u32(stage);
            e.mem.set_u32(made_37 + 0xc, 1u32);
            let made_38 = e.mem.u32(stage);
            pass_set_stage(e, held, 4u32, made_38);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
            stage_at(e, held, stage, [6u32, 3u32, 2u32, 1u32], 6u32);
        }
        let word_43 = e.mem.u32(base + 0xb8);
        assign_counted(e, held + 0x5c, word_43);
        let word_44 = e.mem.u32(0x011f_dba4);
        assign_counted(e, held + 0x44, word_44);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        let word_45 = e.mem.u32(0x011f_d000);
        let word_46 = e.mem.u32(0x011f_c420);
        let word_47 = e.mem.u32(0x011f_b840);
        e.mem.set_u32(0x011f_d020, word_45);
        let word_48 = e.mem.u32(0x011f_ac60);
        e.mem.set_u32(0x011f_c440, word_46);
        e.mem.set_u32(0x011f_b860, word_47);
        e.mem.set_u32(0x011f_ac80, word_48);
        held = switch_pass(e, held, 0x0120_2380);
        if e.mem.u32(held + 0x18) < 7u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            create_stage_in_cell(e, stage);
            let made_57 = e.mem.u32(stage);
            setup_default_stage(e, made_57, 4u32, 3u32, 2u32, 1u32);
            let made_58 = e.mem.u32(stage);
            let word_59 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_58 + 0x8, word_59);
            let made_60 = e.mem.u32(stage);
            e.mem.set_u32(made_60 + 0xc, 1u32);
            let made_61 = e.mem.u32(stage);
            pass_set_stage(e, held, 4u32, made_61);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
            stage_at(e, held, stage, [6u32, 3u32, 2u32, 1u32], 6u32);
        }
        let word_66 = e.mem.u32(base + 0xbc);
        assign_counted(e, held + 0x5c, word_66);
        let word_67 = e.mem.u32(0x011f_dbac);
        assign_counted(e, held + 0x44, word_67);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        let word_68 = e.mem.u32(0x011f_d024);
        let word_69 = e.mem.u32(0x011f_c444);
        let word_70 = e.mem.u32(0x011f_b864);
        e.mem.set_u32(0x011f_d044, word_68);
        let word_71 = e.mem.u32(0x011f_ac84);
        e.mem.set_u32(0x011f_c464, word_69);
        e.mem.set_u32(0x011f_b884, word_70);
        e.mem.set_u32(0x011f_aca4, word_71);
        held = switch_pass(e, held, 0x0120_2384);
        if e.mem.u32(held + 0x18) < 7u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            create_stage_in_cell(e, stage);
            let made_80 = e.mem.u32(stage);
            setup_default_stage(e, made_80, 4u32, 3u32, 2u32, 1u32);
            let made_81 = e.mem.u32(stage);
            let word_82 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_81 + 0x8, word_82);
            let made_83 = e.mem.u32(stage);
            e.mem.set_u32(made_83 + 0xc, 1u32);
            let made_84 = e.mem.u32(stage);
            pass_set_stage(e, held, 4u32, made_84);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
            stage_at(e, held, stage, [6u32, 3u32, 2u32, 1u32], 6u32);
        }
        let word_89 = e.mem.u32(base + 0xc0);
        assign_counted(e, held + 0x5c, word_89);
        let word_90 = e.mem.u32(0x011f_dbb4);
        assign_counted(e, held + 0x44, word_90);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        let word_91 = e.mem.u32(0x011f_d048);
        let word_92 = e.mem.u32(0x011f_c468);
        let word_93 = e.mem.u32(0x011f_b888);
        e.mem.set_u32(0x011f_d068, word_91);
        let word_94 = e.mem.u32(0x011f_aca8);
        e.mem.set_u32(0x011f_c488, word_92);
        e.mem.set_u32(0x011f_b8a8, word_93);
        e.mem.set_u32(0x011f_acc8, word_94);
        held = switch_pass(e, held, 0x0120_2388);
        let word_95 = e.mem.u32(held + 0x18);
        if word_95 < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_106 = e.mem.u32(stage);
            setup_default_stage(e, made_106, 5u32, 3u32, 2u32, 1u32);
            let made_107 = e.mem.u32(stage);
            let word_108 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_107 + 0x8, word_108);
            let made_109 = e.mem.u32(stage);
            e.mem.set_u32(made_109 + 0xc, 1u32);
            let made_110 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_110);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 2u32, 1u32], 7u32);
        }
        let word_115 = e.mem.u32(base + 0xc4);
        assign_counted(e, held + 0x5c, word_115);
        let word_116 = e.mem.u32(0x011f_db08);
        assign_counted(e, held + 0x44, word_116);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        let word_117 = e.mem.u32(0x011f_d06c);
        let word_118 = e.mem.u32(0x011f_c48c);
        let word_119 = e.mem.u32(0x011f_b8ac);
        e.mem.set_u32(0x011f_d0a0, word_117);
        let word_120 = e.mem.u32(0x011f_accc);
        e.mem.set_u32(0x011f_c4c0, word_118);
        e.mem.set_u32(0x011f_b8e0, word_119);
        e.mem.set_u32(0x011f_ad00, word_120);
        held = switch_pass(e, held, 0x0120_238c);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_131 = e.mem.u32(stage);
            setup_default_stage(e, made_131, 5u32, 3u32, 2u32, 1u32);
            let made_132 = e.mem.u32(stage);
            let word_133 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_132 + 0x8, word_133);
            let made_134 = e.mem.u32(stage);
            e.mem.set_u32(made_134 + 0xc, 1u32);
            let made_135 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_135);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 2u32, 1u32], 7u32);
        }
        let word_140 = e.mem.u32(base + 0xc8);
        assign_counted(e, held + 0x5c, word_140);
        let word_141 = e.mem.u32(0x011f_db1c);
        assign_counted(e, held + 0x44, word_141);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        let word_142 = e.mem.u32(0x011f_d0a8);
        let word_143 = e.mem.u32(0x011f_c4c8);
        let word_144 = e.mem.u32(0x011f_b8e8);
        e.mem.set_u32(0x011f_d0d0, word_142);
        let word_145 = e.mem.u32(0x011f_ad08);
        e.mem.set_u32(0x011f_c4f0, word_143);
        e.mem.set_u32(0x011f_b910, word_144);
        e.mem.set_u32(0x011f_ad30, word_145);
        held = switch_pass(e, held, 0x0120_2390);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_156 = e.mem.u32(stage);
            setup_default_stage(e, made_156, 5u32, 3u32, 2u32, 1u32);
            let made_157 = e.mem.u32(stage);
            let word_158 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_157 + 0x8, word_158);
            let made_159 = e.mem.u32(stage);
            e.mem.set_u32(made_159 + 0xc, 1u32);
            let made_160 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_160);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 2u32, 1u32], 7u32);
        }
        let word_165 = e.mem.u32(base + 0xcc);
        assign_counted(e, held + 0x5c, word_165);
        let word_166 = e.mem.u32(0x011f_db34);
        assign_counted(e, held + 0x44, word_166);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        let word_167 = e.mem.u32(0x011f_d0d8);
        let word_168 = e.mem.u32(0x011f_c4f8);
        let word_169 = e.mem.u32(0x011f_b918);
        e.mem.set_u32(0x011f_d0fc, word_167);
        let word_170 = e.mem.u32(0x011f_ad38);
        e.mem.set_u32(0x011f_c51c, word_168);
        e.mem.set_u32(0x011f_b93c, word_169);
        e.mem.set_u32(0x011f_ad5c, word_170);
        held = switch_pass(e, held, 0x0120_2394);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_181 = e.mem.u32(stage);
            setup_default_stage(e, made_181, 5u32, 3u32, 2u32, 1u32);
            let made_182 = e.mem.u32(stage);
            let word_183 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_182 + 0x8, word_183);
            let made_184 = e.mem.u32(stage);
            e.mem.set_u32(made_184 + 0xc, 1u32);
            let made_185 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_185);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 2u32, 1u32], 7u32);
        }
        let word_190 = e.mem.u32(base + 0xd0);
        assign_counted(e, held + 0x5c, word_190);
        let word_191 = e.mem.u32(0x011f_db40);
        assign_counted(e, held + 0x44, word_191);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        let word_192 = e.mem.u32(0x011f_d104);
        let word_193 = e.mem.u32(0x011f_c524);
        let word_194 = e.mem.u32(0x011f_b944);
        e.mem.set_u32(0x011f_d128, word_192);
        let word_195 = e.mem.u32(0x011f_ad64);
        e.mem.set_u32(0x011f_c548, word_193);
        e.mem.set_u32(0x011f_b968, word_194);
        e.mem.set_u32(0x011f_ad88, word_195);
        held = switch_pass(e, held, 0x0120_2398);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_206 = e.mem.u32(stage);
            setup_default_stage(e, made_206, 5u32, 3u32, 2u32, 1u32);
            let made_207 = e.mem.u32(stage);
            let word_208 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_207 + 0x8, word_208);
            let made_209 = e.mem.u32(stage);
            e.mem.set_u32(made_209 + 0xc, 1u32);
            let made_210 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_210);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 2u32, 1u32], 7u32);
        }
        let word_215 = e.mem.u32(base + 0xd4);
        assign_counted(e, held + 0x5c, word_215);
        let word_216 = e.mem.u32(0x011f_db4c);
        assign_counted(e, held + 0x44, word_216);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        let word_217 = e.mem.u32(0x011f_ced4);
        let word_218 = e.mem.u32(0x011f_c2f4);
        let word_219 = e.mem.u32(0x011f_b714);
        e.mem.set_u32(0x011f_cefc, word_217);
        let word_220 = e.mem.u32(0x011f_ab34);
        e.mem.set_u32(0x011f_c31c, word_218);
        e.mem.set_u32(0x011f_b73c, word_219);
        e.mem.set_u32(0x011f_ab5c, word_220);
        held = switch_pass(e, held, 0x0120_239c);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_231 = e.mem.u32(stage);
            setup_default_stage(e, made_231, 5u32, 3u32, 2u32, 1u32);
            let made_232 = e.mem.u32(stage);
            let word_233 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_232 + 0x8, word_233);
            let made_234 = e.mem.u32(stage);
            e.mem.set_u32(made_234 + 0xc, 1u32);
            let made_235 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_235);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 2u32, 1u32], 7u32);
        }
        let word_240 = e.mem.u32(base + 0xd8);
        assign_counted(e, held + 0x5c, word_240);
        let word_241 = e.mem.u32(0x011f_db58);
        assign_counted(e, held + 0x44, word_241);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        let word_242 = e.mem.u32(0x011f_cf00);
        let word_243 = e.mem.u32(0x011f_c320);
        let word_244 = e.mem.u32(0x011f_b740);
        e.mem.set_u32(0x011f_cf28, word_242);
        let word_245 = e.mem.u32(0x011f_ab60);
        e.mem.set_u32(0x011f_c348, word_243);
        e.mem.set_u32(0x011f_b768, word_244);
        e.mem.set_u32(0x011f_ab88, word_245);
        held = switch_pass(e, held, 0x0120_23a0);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_256 = e.mem.u32(stage);
            setup_default_stage(e, made_256, 5u32, 3u32, 2u32, 1u32);
            let made_257 = e.mem.u32(stage);
            let word_258 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_257 + 0x8, word_258);
            let made_259 = e.mem.u32(stage);
            e.mem.set_u32(made_259 + 0xc, 1u32);
            let made_260 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_260);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 2u32, 1u32], 7u32);
        }
        let word_265 = e.mem.u32(base + 0xdc);
        assign_counted(e, held + 0x5c, word_265);
        let word_266 = e.mem.u32(0x011f_db64);
        assign_counted(e, held + 0x44, word_266);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        let word_267 = e.mem.u32(0x011f_cf2c);
        let word_268 = e.mem.u32(0x011f_c34c);
        let word_269 = e.mem.u32(0x011f_b76c);
        e.mem.set_u32(0x011f_cf54, word_267);
        let word_270 = e.mem.u32(0x011f_ab8c);
        e.mem.set_u32(0x011f_c374, word_268);
        e.mem.set_u32(0x011f_b794, word_269);
        e.mem.set_u32(0x011f_abb4, word_270);
        held = switch_pass(e, held, 0x0120_23a4);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_281 = e.mem.u32(stage);
            setup_default_stage(e, made_281, 5u32, 3u32, 2u32, 1u32);
            let made_282 = e.mem.u32(stage);
            let word_283 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_282 + 0x8, word_283);
            let made_284 = e.mem.u32(stage);
            e.mem.set_u32(made_284 + 0xc, 1u32);
            let made_285 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_285);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 2u32, 1u32], 7u32);
        }
        let word_290 = e.mem.u32(base + 0xe0);
        assign_counted(e, held + 0x5c, word_290);
        let word_291 = e.mem.u32(0x011f_db70);
        pass_set_ps(e, held, word_291);
        set_pass_render_state(e, held, 0x1bu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 1u32, 1u32);
        let word_292 = e.mem.u32(0x011f_cf58);
        let word_293 = e.mem.u32(0x011f_c378);
        let word_294 = e.mem.u32(0x011f_b798);
        e.mem.set_u32(0x011f_cf80, word_292);
        let word_295 = e.mem.u32(0x011f_abb8);
        e.mem.set_u32(0x011f_c3a0, word_293);
        e.mem.set_u32(0x011f_b7c0, word_294);
        e.mem.set_u32(0x011f_abe0, word_295);
        held = switch_pass(e, held, 0x0120_23a8);
        if e.mem.u32(held + 0x18) < 4u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            create_stage_in_cell(e, stage);
            let made_302 = e.mem.u32(stage);
            let word_303 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_302 + 0x8, word_303);
            let made_304 = e.mem.u32(stage);
            e.mem.set_u32(made_304 + 0xc, 1u32);
            let made_305 = e.mem.u32(stage);
            setup_default_stage(e, made_305, 3u32, 3u32, 2u32, 1u32);
            let made_306 = e.mem.u32(stage);
            pass_set_stage(e, held, 3u32, made_306);
        }
        let word_307 = e.mem.u32(base + 0xe4);
        pass_set_vs(e, held, word_307);
        let word_308 = typed_call!(
            FAMILY,
            0x00c1_63a0,
            super::unplaced_b_015::shader_table_at(e, 0x5du32)
        );
        pass_set_ps(e, held, word_308);
        pass_set_blend(e, held, 2u32, 2u32, 0u32);
        let word_309 = e.mem.u32(0x011f_d148);
        let word_310 = e.mem.u32(0x011f_c568);
        let word_311 = e.mem.u32(0x011f_b988);
        e.mem.set_u32(0x011f_d15c, word_309);
        let word_312 = e.mem.u32(0x011f_ada8);
        e.mem.set_u32(0x011f_c57c, word_310);
        e.mem.set_u32(0x011f_b99c, word_311);
        e.mem.set_u32(0x011f_adbc, word_312);
        held = switch_pass(e, held, 0x0120_23ac);
        if e.mem.u32(held + 0x18) < 4u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            create_stage_in_cell(e, stage);
            let made_319 = e.mem.u32(stage);
            let word_320 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_319 + 0x8, word_320);
            let made_321 = e.mem.u32(stage);
            e.mem.set_u32(made_321 + 0xc, 1u32);
            let made_322 = e.mem.u32(stage);
            setup_default_stage(e, made_322, 3u32, 3u32, 2u32, 1u32);
            let made_323 = e.mem.u32(stage);
            pass_set_stage(e, held, 3u32, made_323);
        }
        let word_324 = e.mem.u32(base + 0xe8);
        pass_set_vs(e, held, word_324);
        let word_325 = typed_call!(
            FAMILY,
            0x00c1_63a0,
            super::unplaced_b_015::shader_table_at(e, 0x5eu32)
        );
        pass_set_ps(e, held, word_325);
        pass_set_blend(e, held, 2u32, 2u32, 0u32);
        let word_326 = e.mem.u32(0x011f_d178);
        let word_327 = e.mem.u32(0x011f_c598);
        let word_328 = e.mem.u32(0x011f_b9b8);
        e.mem.set_u32(0x011f_d18c, word_326);
        let word_329 = e.mem.u32(0x011f_add8);
        e.mem.set_u32(0x011f_c5ac, word_327);
        e.mem.set_u32(0x011f_b9cc, word_328);
        e.mem.set_u32(0x011f_adec, word_329);
        held = switch_pass(e, held, 0x0120_23b0);
        if e.mem.u32(held + 0x18) < 6u32 {
            stage_next(e, held, stage, [0u32, 1u32, 2u32, 1u32]);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            create_stage_in_cell(e, stage);
            let made_337 = e.mem.u32(stage);
            let word_338 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_337 + 0x8, word_338);
            let made_339 = e.mem.u32(stage);
            e.mem.set_u32(made_339 + 0xc, 1u32);
            let made_340 = e.mem.u32(stage);
            setup_default_stage(e, made_340, 3u32, 3u32, 2u32, 1u32);
            let made_341 = e.mem.u32(stage);
            pass_set_stage(e, held, 3u32, made_341);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
        }
        let word_346 = e.mem.u32(base + 0xec);
        pass_set_vs(e, held, word_346);
        let word_347 = typed_call!(
            FAMILY,
            0x00c1_63a0,
            super::unplaced_b_015::shader_table_at(e, 0x5fu32)
        );
        pass_set_ps(e, held, word_347);
        pass_set_blend(e, held, 2u32, 2u32, 0u32);
        let word_348 = e.mem.u32(0x011f_d1e8);
        let word_349 = e.mem.u32(0x011f_c608);
        let word_350 = e.mem.u32(0x011f_ba28);
        e.mem.set_u32(0x011f_d1fc, word_348);
        let word_351 = e.mem.u32(0x011f_ae48);
        e.mem.set_u32(0x011f_c61c, word_349);
        e.mem.set_u32(0x011f_ba3c, word_350);
        e.mem.set_u32(0x011f_ae5c, word_351);
        held = switch_pass(e, held, 0x0120_23b4);
        if e.mem.u32(held + 0x18) < 6u32 {
            stage_next(e, held, stage, [0u32, 1u32, 2u32, 1u32]);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            create_stage_in_cell(e, stage);
            let made_359 = e.mem.u32(stage);
            let word_360 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_359 + 0x8, word_360);
            let made_361 = e.mem.u32(stage);
            e.mem.set_u32(made_361 + 0xc, 1u32);
            let made_362 = e.mem.u32(stage);
            setup_default_stage(e, made_362, 3u32, 3u32, 2u32, 1u32);
            let made_363 = e.mem.u32(stage);
            pass_set_stage(e, held, 3u32, made_363);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
        }
        let word_368 = e.mem.u32(base + 0xf0);
        pass_set_vs(e, held, word_368);
        let word_369 = typed_call!(
            FAMILY,
            0x00c1_63a0,
            super::unplaced_b_015::shader_table_at(e, 0x61u32)
        );
        pass_set_ps(e, held, word_369);
        pass_set_blend(e, held, 2u32, 2u32, 0u32);
        let word_370 = e.mem.u32(0x011f_d200);
        let word_371 = e.mem.u32(0x011f_c620);
        let word_372 = e.mem.u32(0x011f_ba40);
        e.mem.set_u32(0x011f_d214, word_370);
        let word_373 = e.mem.u32(0x011f_ae60);
        e.mem.set_u32(0x011f_c634, word_371);
        e.mem.set_u32(0x011f_ba54, word_372);
        e.mem.set_u32(0x011f_ae74, word_373);
        held = switch_pass(e, held, 0x0120_23b8);
        if e.mem.u32(held + 0x18) < 6u32 {
            stage_next(e, held, stage, [0u32, 1u32, 2u32, 1u32]);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            create_stage_in_cell(e, stage);
            let made_381 = e.mem.u32(stage);
            let word_382 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_381 + 0x8, word_382);
            let made_383 = e.mem.u32(stage);
            e.mem.set_u32(made_383 + 0xc, 1u32);
            let made_384 = e.mem.u32(stage);
            setup_default_stage(e, made_384, 3u32, 3u32, 2u32, 1u32);
            let made_385 = e.mem.u32(stage);
            pass_set_stage(e, held, 3u32, made_385);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
        }
        let word_390 = e.mem.u32(base + 0xf4);
        pass_set_vs(e, held, word_390);
        let word_391 = typed_call!(
            FAMILY,
            0x00c1_63a0,
            super::unplaced_b_015::shader_table_at(e, 0x63u32)
        );
        pass_set_ps(e, held, word_391);
        pass_set_blend(e, held, 2u32, 2u32, 0u32);
        let word_392 = e.mem.u32(0x011f_d218);
        let word_393 = e.mem.u32(0x011f_c638);
        e.mem.set_u32(0x011f_d22c, word_392);
        e.mem.set_u32(0x011f_c64c, word_393);
        held = switch_pass(e, held, 0x0120_23bc);
        if e.mem.u32(held + 0x18) < 6u32 {
            stage_next(e, held, stage, [0u32, 1u32, 2u32, 1u32]);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            create_stage_in_cell(e, stage);
            let made_401 = e.mem.u32(stage);
            let word_402 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_401 + 0x8, word_402);
            let made_403 = e.mem.u32(stage);
            e.mem.set_u32(made_403 + 0xc, 1u32);
            let made_404 = e.mem.u32(stage);
            setup_default_stage(e, made_404, 3u32, 3u32, 2u32, 1u32);
            let made_405 = e.mem.u32(stage);
            pass_set_stage(e, held, 3u32, made_405);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
        }
        let word_410 = e.mem.u32(base + 0xf8);
        pass_set_vs(e, held, word_410);
        let word_411 = typed_call!(
            FAMILY,
            0x00c1_63a0,
            super::unplaced_b_015::shader_table_at(e, 0x65u32)
        );
        pass_set_ps(e, held, word_411);
        pass_set_blend(e, held, 2u32, 2u32, 0u32);
        let word_412 = e.mem.u32(0x011f_d230);
        let word_413 = e.mem.u32(0x011f_c650);
        e.mem.set_u32(0x011f_d244, word_412);
        e.mem.set_u32(0x011f_c664, word_413);
        held = switch_pass(e, held, 0x0120_23c0);
        if e.mem.u32(held + 0x18) < 6u32 {
            stage_next(e, held, stage, [0u32, 1u32, 2u32, 1u32]);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            create_stage_in_cell(e, stage);
            let made_421 = e.mem.u32(stage);
            let word_422 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_421 + 0x8, word_422);
            let made_423 = e.mem.u32(stage);
            e.mem.set_u32(made_423 + 0xc, 1u32);
            let made_424 = e.mem.u32(stage);
            setup_default_stage(e, made_424, 3u32, 3u32, 2u32, 1u32);
            let made_425 = e.mem.u32(stage);
            pass_set_stage(e, held, 3u32, made_425);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            stage_at(e, held, stage, [5u32, 1u32, 2u32, 1u32], 5u32);
        }
        let word_430 = e.mem.u32(base + 0xfc);
        pass_set_vs(e, held, word_430);
        let word_431 = typed_call!(
            FAMILY,
            0x00c1_63a0,
            super::unplaced_b_015::shader_table_at(e, 0x67u32)
        );
        pass_set_ps(e, held, word_431);
        pass_set_blend(e, held, 2u32, 2u32, 0u32);
        let word_432 = e.mem.u32(0x011f_d248);
        let word_433 = e.mem.u32(0x011f_c668);
        e.mem.set_u32(0x011f_d25c, word_432);
        e.mem.set_u32(0x011f_c67c, word_433);
        held = switch_pass(e, held, 0x0120_23c4);
        if e.mem.u32(held + 0x18) < 8u32 {
            stage_at(e, held, stage, [0u32, 1u32, 2u32, 1u32], 0u32);
            stage_at(e, held, stage, [1u32, 1u32, 2u32, 1u32], 1u32);
            stage_at(e, held, stage, [2u32, 1u32, 2u32, 1u32], 2u32);
            stage_at(e, held, stage, [3u32, 1u32, 2u32, 1u32], 3u32);
            stage_at(e, held, stage, [4u32, 1u32, 2u32, 1u32], 4u32);
            create_stage_in_cell(e, stage);
            let made_444 = e.mem.u32(stage);
            setup_default_stage(e, made_444, 5u32, 3u32, 0u32, 1u32);
            let made_445 = e.mem.u32(stage);
            let word_446 = e.mem.u32(0x011f_9534);
            e.mem.set_u32(made_445 + 0x8, word_446);
            let made_447 = e.mem.u32(stage);
            e.mem.set_u32(made_447 + 0xc, 1u32);
            let made_448 = e.mem.u32(stage);
            pass_set_stage(e, held, 5u32, made_448);
            stage_at(e, held, stage, [6u32, 1u32, 2u32, 1u32], 6u32);
            stage_at(e, held, stage, [7u32, 3u32, 0u32, 1u32], 7u32);
        }
        let word_453 = e.mem.u32(base + 0x100);
        pass_set_vs(e, held, word_453);
        let word_454 = typed_call!(
            FAMILY,
            0x00c1_63a0,
            super::unplaced_b_015::shader_table_at(e, 0xc8u32)
        );
        pass_set_ps(e, held, word_454);
        set_pass_render_state(e, held, 0x1bu32, 1u32, 1u32);
        pass_set_blend(e, held, 9u32, 1u32, 0u32);
        set_pass_render_state(e, held, 0xfu32, 0u32, 1u32);
        set_pass_render_state(e, held, 7u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x17u32, 4u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 0u32, 1u32);
        let word_455 = e.mem.u32(0x011f_d544);
        let word_456 = e.mem.u32(0x011f_c964);
        let word_457 = e.mem.u32(0x011f_bd84);
        e.mem.set_u32(0x011f_d550, word_455);
        let word_458 = e.mem.u32(0x011f_b1a4);
        e.mem.set_u32(0x011f_b1b0, word_458);
        let made_459 = e.mem.u32(stage);
        e.mem.set_u32(0x011f_c970, word_456);
        e.mem.set_u32(0x011f_bd90, word_457);
        release_stage(e, made_459);
        release_pass(e, held);
    });
}

// Typed from 00c072c0
/// Configures the Lighting30 passes (`01200ec0`..`0120107c`), blend/depth-bias states, and constant maps (`00c06f80`).
pub fn setup_lighting30_pass_table(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(4, |e, held_cell| {
        let held_cell = held_cell.addr();
        let mut held: u32;
        e.mem.set_u32(held_cell, 0u32);
        let bits_1 = e.mem.u32(0x0120_0458);
        let wide_2 = x87_load32(bits_1);
        let word_3 = e.mem.u32(0x0120_0ec0);
        let float_4 = x87_store32(wide_2);
        held = word_3;
        e.mem.set_u32(held_cell, held);
        hold_pass(e, held);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0u32)
        );
        let word_5 = e.mem.u32(0x0120_0e9c);
        let _word_6 = e.mem.u32(held + 0x5c);
        assign_counted(e, held + 0x5c, word_5);
        let word_7 = e.mem.u32(0x0120_0cf8);
        assign_counted(e, held + 0x44, word_7);
        set_pass_render_state(e, held, 0x16u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0xa8u32, 0u32, 1u32);
        e.mem.set_u32(0x0120_0a28, 0x8au32);
        e.mem.set_u32(0x0120_0868, 0u32);
        held = switch_pass_cell(e, held, 0x0120_0ec4, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 1u32)
        );
        let word_8 = e.mem.u32(0x0120_0e9c);
        let _word_9 = e.mem.u32(held + 0x5c);
        assign_counted(e, held + 0x5c, word_8);
        let word_10 = e.mem.u32(0x0120_0cf8);
        assign_counted(e, held + 0x44, word_10);
        set_pass_render_state(e, held, 0xa8u32, 0u32, 1u32);
        e.mem.set_u32(0x0120_0a2c, 2u32);
        e.mem.set_u32(0x0120_086c, 0u32);
        held = switch_pass_cell(e, held, 0x0120_0ec8, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 1u32)
        );
        let word_11 = e.mem.u32(0x0120_0ea0);
        let _word_12 = e.mem.u32(held + 0x5c);
        assign_counted(e, held + 0x5c, word_11);
        let word_13 = e.mem.u32(0x0120_0cfc);
        assign_counted(e, held + 0x44, word_13);
        set_pass_render_state(e, held, 0xa8u32, 0u32, 1u32);
        e.mem.set_u32(0x0120_0a30, 0x24u32);
        e.mem.set_u32(0x0120_0870, 0u32);
        held = switch_pass_cell(e, held, 0x0120_0ecc, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 1u32)
        );
        let word_14 = e.mem.u32(0x0120_0ea4);
        let _word_15 = e.mem.u32(held + 0x5c);
        assign_counted(e, held + 0x5c, word_14);
        let word_16 = e.mem.u32(0x0120_0cf8);
        assign_counted(e, held + 0x44, word_16);
        set_pass_render_state(e, held, 0xa8u32, 0u32, 1u32);
        e.mem.set_u32(0x0120_0a34, 2u32);
        e.mem.set_u32(0x0120_0874, 0u32);
        held = switch_pass_cell(e, held, 0x0120_0ed0, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 1u32)
        );
        let word_17 = e.mem.u32(0x0120_0ea8);
        let _word_18 = e.mem.u32(held + 0x5c);
        assign_counted(e, held + 0x5c, word_17);
        let word_19 = e.mem.u32(0x0120_0cfc);
        assign_counted(e, held + 0x44, word_19);
        set_pass_render_state(e, held, 0xa8u32, 0u32, 1u32);
        e.mem.set_u32(0x0120_0a38, 0x24u32);
        e.mem.set_u32(0x0120_0878, 0u32);
        held = switch_pass_cell(e, held, 0x0120_0ed4, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 1u32)
        );
        let word_20 = e.mem.u32(0x0120_0eac);
        let _word_21 = e.mem.u32(held + 0x5c);
        assign_counted(e, held + 0x5c, word_20);
        let word_22 = e.mem.u32(0x0120_0d00);
        assign_counted(e, held + 0x44, word_22);
        set_pass_render_state(e, held, 0xa8u32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x19u32, 5u32, 1u32);
        set_pass_render_state(e, held, 0x18u32, 0u32, 1u32);
        let wide_23 = x87_load32(float_4);
        let wide_24 = x87_add(wide_23, wide_23);
        let float_25 = x87_store32(wide_24);
        let wide_26 = x87_load32(float_25);
        let float_27 = x87_store32(wide_26);
        set_pass_render_state(e, held, 0xc3u32, float_27, 1u32);
        e.mem.set_u32(0x0120_0a3c, 2u32);
        e.mem.set_u32(0x0120_087c, 0u32);
        held = switch_pass_cell(e, held, 0x0120_0ed8, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 1u32)
        );
        let word_28 = e.mem.u32(0x0120_0eb0);
        let _word_29 = e.mem.u32(held + 0x5c);
        assign_counted(e, held + 0x5c, word_28);
        let word_30 = e.mem.u32(0x0120_0d04);
        assign_counted(e, held + 0x44, word_30);
        set_pass_render_state(e, held, 0xa8u32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xfu32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x19u32, 5u32, 1u32);
        set_pass_render_state(e, held, 0x18u32, 0u32, 1u32);
        let wide_31 = x87_load32(float_25);
        let float_32 = x87_store32(wide_31);
        set_pass_render_state(e, held, 0xc3u32, float_32, 1u32);
        e.mem.set_u32(0x0120_0a40, 0x24u32);
        e.mem.set_u32(0x0120_0880, 0u32);
        held = switch_pass_cell(e, held, 0x0120_1024, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 1u32)
        );
        let word_33 = e.mem.u32(0x0120_0eb4);
        let _word_34 = e.mem.u32(held + 0x5c);
        assign_counted(e, held + 0x5c, word_33);
        let word_35 = e.mem.u32(0x0120_0d08);
        assign_counted(e, held + 0x44, word_35);
        set_pass_render_state(e, held, 0xa8u32, 3u32, 1u32);
        e.mem.set_u32(0x0120_0b8c, 2u32);
        e.mem.set_u32(0x0120_09cc, 0x12u32);
        held = switch_pass_cell(e, held, 0x0120_1028, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 1u32)
        );
        let word_36 = e.mem.u32(0x0120_0ea4);
        let _word_37 = e.mem.u32(held + 0x5c);
        assign_counted(e, held + 0x5c, word_36);
        let word_38 = e.mem.u32(0x0120_0d08);
        assign_counted(e, held + 0x44, word_38);
        set_pass_render_state(e, held, 0xa8u32, 3u32, 1u32);
        e.mem.set_u32(0x0120_0b90, 2u32);
        e.mem.set_u32(0x0120_09d0, 0x12u32);
        held = switch_pass_cell(e, held, 0x0120_102c, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 1u32)
        );
        let word_39 = e.mem.u32(0x0120_0eb8);
        let _word_40 = e.mem.u32(held + 0x5c);
        assign_counted(e, held + 0x5c, word_39);
        let word_41 = e.mem.u32(0x0120_0d0c);
        assign_counted(e, held + 0x44, word_41);
        set_pass_render_state(e, held, 0xa8u32, 3u32, 1u32);
        e.mem.set_u32(0x0120_0b94, 0x24u32);
        e.mem.set_u32(0x0120_09d4, 0x12u32);
        held = switch_pass_cell(e, held, 0x0120_1030, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 1u32)
        );
        let word_42 = e.mem.u32(0x0120_0ea8);
        let _word_43 = e.mem.u32(held + 0x5c);
        assign_counted(e, held + 0x5c, word_42);
        let word_44 = e.mem.u32(0x0120_0d0c);
        assign_counted(e, held + 0x44, word_44);
        set_pass_render_state(e, held, 0xa8u32, 3u32, 1u32);
        e.mem.set_u32(0x0120_0b98, 0x24u32);
        e.mem.set_u32(0x0120_09d8, 0x12u32);
        held = switch_pass_cell(e, held, 0x0120_0edc, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 3u32)
        );
        let word_45 = e.mem.u32(0x0120_0dd8);
        let _word_46 = e.mem.u32(held + 0x5c);
        assign_counted(e, held + 0x5c, word_45);
        let word_47 = e.mem.u32(0x0120_0c48);
        assign_counted(e, held + 0x44, word_47);
        e.mem.set_u32(0x0120_0a44, 0x0001_0002u32);
        e.mem.set_u32(0x0120_0884, 0x412u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0ee0, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 3u32)
        );
        let word_48 = e.mem.u32(0x0120_0de0);
        let _word_49 = e.mem.u32(held + 0x5c);
        assign_counted(e, held + 0x5c, word_48);
        let word_50 = e.mem.u32(0x0120_0c48);
        assign_counted(e, held + 0x44, word_50);
        e.mem.set_u32(0x0120_0a48, 0x0001_0024u32);
        e.mem.set_u32(0x0120_0888, 0x412u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0ee4, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x33u32)
        );
        let word_51 = e.mem.u32(0x0120_0de4);
        let _word_52 = e.mem.u32(held + 0x5c);
        assign_counted(e, held + 0x5c, word_51);
        let word_53 = e.mem.u32(0x0120_0c50);
        assign_counted(e, held + 0x44, word_53);
        e.mem.set_u32(0x0120_0a4c, 0x0001_0002u32);
        e.mem.set_u32(0x0120_088c, 0x41eu32);
        held = switch_pass_checked_cell(e, held, 0x0120_0ee8, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x13u32)
        );
        let word_54 = e.mem.u32(0x0120_0dd8);
        let _word_55 = e.mem.u32(held + 0x5c);
        assign_counted(e, held + 0x5c, word_54);
        let word_56 = e.mem.u32(0x0120_0c58);
        assign_counted(e, held + 0x44, word_56);
        e.mem.set_u32(0x0120_0a50, 0x0001_0002u32);
        e.mem.set_u32(0x0120_0890, 0x416u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0eec, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x13u32)
        );
        let word_57 = e.mem.u32(0x0120_0ddc);
        let _word_58 = e.mem.u32(held + 0x5c);
        assign_counted(e, held + 0x5c, word_57);
        let word_59 = e.mem.u32(0x0120_0c5c);
        assign_counted(e, held + 0x44, word_59);
        e.mem.set_u32(0x0120_0a54, 0x0001_0002u32);
        e.mem.set_u32(0x0120_0894, 0x496u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0ef0, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x33u32)
        );
        let word_60 = e.mem.u32(0x0120_0dd8);
        let _word_61 = e.mem.u32(held + 0x5c);
        assign_counted(e, held + 0x5c, word_60);
        let word_62 = e.mem.u32(0x0120_0c68);
        pass_set_ps(e, held, word_62);
        e.mem.set_u32(0x0120_0a58, 0x0001_0002u32);
        e.mem.set_u32(0x0120_0898, 0x416u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0ef4, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x73u32)
        );
        let word_63 = e.mem.u32(0x0120_0de0);
        pass_set_vs(e, held, word_63);
        let word_64 = e.mem.u32(0x0120_0c68);
        pass_set_ps(e, held, word_64);
        e.mem.set_u32(0x0120_0a5c, 0x0001_0024u32);
        e.mem.set_u32(0x0120_089c, 0x416u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0ef8, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x43u32)
        );
        let word_65 = e.mem.u32(0x0120_0dd8);
        pass_set_vs(e, held, word_65);
        let word_66 = e.mem.u32(0x0120_0c70);
        pass_set_ps(e, held, word_66);
        e.mem.set_u32(0x0120_0a60, 0x0001_0002u32);
        e.mem.set_u32(0x0120_08a0, 0x432u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0efc, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x43u32)
        );
        let word_67 = e.mem.u32(0x0120_0de0);
        pass_set_vs(e, held, word_67);
        let word_68 = e.mem.u32(0x0120_0c70);
        pass_set_ps(e, held, word_68);
        e.mem.set_u32(0x0120_0a64, 0x0001_0024u32);
        e.mem.set_u32(0x0120_08a4, 0x432u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f00, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 3u32)
        );
        let word_69 = e.mem.u32(0x0120_0de4);
        pass_set_vs(e, held, word_69);
        let word_70 = e.mem.u32(0x0120_0c48);
        pass_set_ps(e, held, word_70);
        e.mem.set_u32(0x0120_0a68, 0x0001_0002u32);
        e.mem.set_u32(0x0120_08a8, 0x412u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f04, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 3u32)
        );
        let word_71 = e.mem.u32(0x0120_0dec);
        pass_set_vs(e, held, word_71);
        let word_72 = e.mem.u32(0x0120_0c48);
        pass_set_ps(e, held, word_72);
        e.mem.set_u32(0x0120_0a6c, 0x0001_0024u32);
        e.mem.set_u32(0x0120_08ac, 0x412u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f08, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x13u32)
        );
        let word_73 = e.mem.u32(0x0120_0de4);
        pass_set_vs(e, held, word_73);
        let word_74 = e.mem.u32(0x0120_0c58);
        pass_set_ps(e, held, word_74);
        e.mem.set_u32(0x0120_0a70, 0x0001_000au32);
        e.mem.set_u32(0x0120_08b0, 0x416u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f0c, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x13u32)
        );
        let word_75 = e.mem.u32(0x0120_0de8);
        pass_set_vs(e, held, word_75);
        let word_76 = e.mem.u32(0x0120_0c5c);
        pass_set_ps(e, held, word_76);
        e.mem.set_u32(0x0120_0a74, 0x0001_000au32);
        e.mem.set_u32(0x0120_08b4, 0x496u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f10, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x43u32)
        );
        let word_77 = e.mem.u32(0x0120_0de4);
        pass_set_vs(e, held, word_77);
        let word_78 = e.mem.u32(0x0120_0c70);
        pass_set_ps(e, held, word_78);
        e.mem.set_u32(0x0120_0a78, 0x0001_0002u32);
        e.mem.set_u32(0x0120_08b8, 0x432u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f14, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x43u32)
        );
        let word_79 = e.mem.u32(0x0120_0dec);
        pass_set_vs(e, held, word_79);
        let word_80 = e.mem.u32(0x0120_0c70);
        pass_set_ps(e, held, word_80);
        e.mem.set_u32(0x0120_0a7c, 0x0001_0024u32);
        e.mem.set_u32(0x0120_08bc, 0x432u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f18, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 3u32)
        );
        let word_81 = e.mem.u32(0x0120_0dd8);
        pass_set_vs(e, held, word_81);
        let word_82 = e.mem.u32(0x0120_0c4c);
        pass_set_ps(e, held, word_82);
        e.mem.set_u32(0x0120_0a80, 0x0001_0002u32);
        e.mem.set_u32(0x0120_08c0, 0x416u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f1c, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 3u32)
        );
        let word_83 = e.mem.u32(0x0120_0de0);
        pass_set_vs(e, held, word_83);
        let word_84 = e.mem.u32(0x0120_0c4c);
        pass_set_ps(e, held, word_84);
        e.mem.set_u32(0x0120_0a84, 0x0001_0024u32);
        e.mem.set_u32(0x0120_08c4, 0x416u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f20, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x33u32)
        );
        let word_85 = e.mem.u32(0x0120_0de4);
        pass_set_vs(e, held, word_85);
        let word_86 = e.mem.u32(0x0120_0c54);
        pass_set_ps(e, held, word_86);
        e.mem.set_u32(0x0120_0a88, 0x0001_0002u32);
        e.mem.set_u32(0x0120_08c8, 0x41eu32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f24, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x13u32)
        );
        let word_87 = e.mem.u32(0x0120_0dd8);
        pass_set_vs(e, held, word_87);
        let word_88 = e.mem.u32(0x0120_0c60);
        pass_set_ps(e, held, word_88);
        e.mem.set_u32(0x0120_0a8c, 0x0001_0002u32);
        e.mem.set_u32(0x0120_08cc, 0x416u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f28, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x13u32)
        );
        let word_89 = e.mem.u32(0x0120_0ddc);
        pass_set_vs(e, held, word_89);
        let word_90 = e.mem.u32(0x0120_0c64);
        pass_set_ps(e, held, word_90);
        e.mem.set_u32(0x0120_0a90, 0x0001_0002u32);
        e.mem.set_u32(0x0120_08d0, 0x496u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f2c, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x33u32)
        );
        let word_91 = e.mem.u32(0x0120_0dd8);
        pass_set_vs(e, held, word_91);
        let word_92 = e.mem.u32(0x0120_0c6c);
        pass_set_ps(e, held, word_92);
        e.mem.set_u32(0x0120_0a94, 0x0001_0002u32);
        e.mem.set_u32(0x0120_08d4, 0x416u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f30, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x73u32)
        );
        let word_93 = e.mem.u32(0x0120_0de0);
        pass_set_vs(e, held, word_93);
        let word_94 = e.mem.u32(0x0120_0c6c);
        pass_set_ps(e, held, word_94);
        e.mem.set_u32(0x0120_0a98, 0x0001_0024u32);
        e.mem.set_u32(0x0120_08d8, 0x416u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f34, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x43u32)
        );
        let word_95 = e.mem.u32(0x0120_0dd8);
        pass_set_vs(e, held, word_95);
        let word_96 = e.mem.u32(0x0120_0c74);
        pass_set_ps(e, held, word_96);
        e.mem.set_u32(0x0120_0a9c, 0x0001_0002u32);
        e.mem.set_u32(0x0120_08dc, 0x436u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f38, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x43u32)
        );
        let word_97 = e.mem.u32(0x0120_0de0);
        pass_set_vs(e, held, word_97);
        let word_98 = e.mem.u32(0x0120_0c74);
        pass_set_ps(e, held, word_98);
        e.mem.set_u32(0x0120_0aa0, 0x0001_0024u32);
        e.mem.set_u32(0x0120_08e0, 0x436u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f3c, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 3u32)
        );
        let word_99 = e.mem.u32(0x0120_0de4);
        pass_set_vs(e, held, word_99);
        let word_100 = e.mem.u32(0x0120_0c4c);
        pass_set_ps(e, held, word_100);
        e.mem.set_u32(0x0120_0aa4, 0x0001_0002u32);
        e.mem.set_u32(0x0120_08e4, 0x416u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f40, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 3u32)
        );
        let word_101 = e.mem.u32(0x0120_0dec);
        pass_set_vs(e, held, word_101);
        let word_102 = e.mem.u32(0x0120_0c4c);
        pass_set_ps(e, held, word_102);
        e.mem.set_u32(0x0120_0aa8, 0x0001_0024u32);
        e.mem.set_u32(0x0120_08e8, 0x416u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f44, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x13u32)
        );
        let word_103 = e.mem.u32(0x0120_0de4);
        pass_set_vs(e, held, word_103);
        let word_104 = e.mem.u32(0x0120_0c60);
        pass_set_ps(e, held, word_104);
        e.mem.set_u32(0x0120_0aac, 0x0001_000au32);
        e.mem.set_u32(0x0120_08ec, 0x416u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f48, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x13u32)
        );
        let word_105 = e.mem.u32(0x0120_0de8);
        pass_set_vs(e, held, word_105);
        let word_106 = e.mem.u32(0x0120_0c64);
        pass_set_ps(e, held, word_106);
        e.mem.set_u32(0x0120_0ab0, 0x0001_000au32);
        e.mem.set_u32(0x0120_08f0, 0x496u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f4c, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x43u32)
        );
        let word_107 = e.mem.u32(0x0120_0de4);
        pass_set_vs(e, held, word_107);
        let word_108 = e.mem.u32(0x0120_0c74);
        pass_set_ps(e, held, word_108);
        e.mem.set_u32(0x0120_0ab4, 0x0001_0002u32);
        e.mem.set_u32(0x0120_08f4, 0x436u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f50, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x43u32)
        );
        let word_109 = e.mem.u32(0x0120_0dec);
        pass_set_vs(e, held, word_109);
        let word_110 = e.mem.u32(0x0120_0c74);
        pass_set_ps(e, held, word_110);
        e.mem.set_u32(0x0120_0ab8, 0x0001_0024u32);
        e.mem.set_u32(0x0120_08f8, 0x436u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f54, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0xfu32)
        );
        let word_111 = e.mem.u32(0x0120_0df0);
        pass_set_vs(e, held, word_111);
        let word_112 = e.mem.u32(0x0120_0c78);
        pass_set_ps(e, held, word_112);
        e.mem.set_u32(0x0120_0abc, 0x0001_4002u32);
        e.mem.set_u32(0x0120_08fc, 0x412u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f58, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0xfu32)
        );
        let word_113 = e.mem.u32(0x0120_0df8);
        pass_set_vs(e, held, word_113);
        let word_114 = e.mem.u32(0x0120_0c78);
        pass_set_ps(e, held, word_114);
        e.mem.set_u32(0x0120_0ac0, 0x0001_4024u32);
        e.mem.set_u32(0x0120_0900, 0x412u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f5c, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x3fu32)
        );
        let word_115 = e.mem.u32(0x0120_0dfc);
        pass_set_vs(e, held, word_115);
        let word_116 = e.mem.u32(0x0120_0c80);
        pass_set_ps(e, held, word_116);
        e.mem.set_u32(0x0120_0ac4, 0x0001_4002u32);
        e.mem.set_u32(0x0120_0904, 0x41eu32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f60, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x1fu32)
        );
        let word_117 = e.mem.u32(0x0120_0df0);
        pass_set_vs(e, held, word_117);
        let word_118 = e.mem.u32(0x0120_0c88);
        pass_set_ps(e, held, word_118);
        e.mem.set_u32(0x0120_0ac8, 0x0001_4002u32);
        e.mem.set_u32(0x0120_0908, 0x416u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f64, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x1fu32)
        );
        let word_119 = e.mem.u32(0x0120_0df4);
        pass_set_vs(e, held, word_119);
        let word_120 = e.mem.u32(0x0120_0c8c);
        pass_set_ps(e, held, word_120);
        e.mem.set_u32(0x0120_0acc, 0x0001_4002u32);
        e.mem.set_u32(0x0120_090c, 0x496u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f68, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x3fu32)
        );
        let word_121 = e.mem.u32(0x0120_0df0);
        pass_set_vs(e, held, word_121);
        let word_122 = e.mem.u32(0x0120_0c98);
        pass_set_ps(e, held, word_122);
        e.mem.set_u32(0x0120_0ad0, 0x0001_4002u32);
        e.mem.set_u32(0x0120_0910, 0x416u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f6c, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x7fu32)
        );
        let word_123 = e.mem.u32(0x0120_0df8);
        pass_set_vs(e, held, word_123);
        let word_124 = e.mem.u32(0x0120_0c98);
        pass_set_ps(e, held, word_124);
        e.mem.set_u32(0x0120_0ad4, 0x0001_4024u32);
        e.mem.set_u32(0x0120_0914, 0x416u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f70, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x4fu32)
        );
        let word_125 = e.mem.u32(0x0120_0df0);
        pass_set_vs(e, held, word_125);
        let word_126 = e.mem.u32(0x0120_0ca0);
        pass_set_ps(e, held, word_126);
        e.mem.set_u32(0x0120_0ad8, 0x0001_4002u32);
        e.mem.set_u32(0x0120_0918, 0x432u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f74, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x4fu32)
        );
        let word_127 = e.mem.u32(0x0120_0df8);
        pass_set_vs(e, held, word_127);
        let word_128 = e.mem.u32(0x0120_0ca0);
        pass_set_ps(e, held, word_128);
        e.mem.set_u32(0x0120_0adc, 0x0001_4024u32);
        e.mem.set_u32(0x0120_091c, 0x432u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f78, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0xfu32)
        );
        let word_129 = e.mem.u32(0x0120_0dfc);
        pass_set_vs(e, held, word_129);
        let word_130 = e.mem.u32(0x0120_0c78);
        pass_set_ps(e, held, word_130);
        e.mem.set_u32(0x0120_0ae0, 0x0001_4002u32);
        e.mem.set_u32(0x0120_0920, 0x412u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f7c, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0xfu32)
        );
        let word_131 = e.mem.u32(0x0120_0e04);
        pass_set_vs(e, held, word_131);
        let word_132 = e.mem.u32(0x0120_0c78);
        pass_set_ps(e, held, word_132);
        e.mem.set_u32(0x0120_0ae4, 0x0001_4024u32);
        e.mem.set_u32(0x0120_0924, 0x412u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f80, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x1fu32)
        );
        let word_133 = e.mem.u32(0x0120_0dfc);
        pass_set_vs(e, held, word_133);
        let word_134 = e.mem.u32(0x0120_0c88);
        pass_set_ps(e, held, word_134);
        e.mem.set_u32(0x0120_0ae8, 0x0001_4002u32);
        e.mem.set_u32(0x0120_0928, 0x416u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f84, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x1fu32)
        );
        let word_135 = e.mem.u32(0x0120_0e00);
        pass_set_vs(e, held, word_135);
        let word_136 = e.mem.u32(0x0120_0c8c);
        pass_set_ps(e, held, word_136);
        e.mem.set_u32(0x0120_0aec, 0x0001_4002u32);
        e.mem.set_u32(0x0120_092c, 0x496u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f88, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x4fu32)
        );
        let word_137 = e.mem.u32(0x0120_0dfc);
        pass_set_vs(e, held, word_137);
        let word_138 = e.mem.u32(0x0120_0ca0);
        pass_set_ps(e, held, word_138);
        e.mem.set_u32(0x0120_0af0, 0x0001_4002u32);
        e.mem.set_u32(0x0120_0930, 0x432u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f8c, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x4fu32)
        );
        let word_139 = e.mem.u32(0x0120_0e04);
        pass_set_vs(e, held, word_139);
        let word_140 = e.mem.u32(0x0120_0ca0);
        pass_set_ps(e, held, word_140);
        e.mem.set_u32(0x0120_0af4, 0x0001_4024u32);
        e.mem.set_u32(0x0120_0934, 0x432u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f90, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0xfu32)
        );
        let word_141 = e.mem.u32(0x0120_0df0);
        pass_set_vs(e, held, word_141);
        let word_142 = e.mem.u32(0x0120_0c7c);
        pass_set_ps(e, held, word_142);
        e.mem.set_u32(0x0120_0af8, 0x0001_4002u32);
        e.mem.set_u32(0x0120_0938, 0x416u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f94, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0xfu32)
        );
        let word_143 = e.mem.u32(0x0120_0df8);
        pass_set_vs(e, held, word_143);
        let word_144 = e.mem.u32(0x0120_0c7c);
        pass_set_ps(e, held, word_144);
        e.mem.set_u32(0x0120_0afc, 0x0001_4024u32);
        e.mem.set_u32(0x0120_093c, 0x416u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f98, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x3fu32)
        );
        let word_145 = e.mem.u32(0x0120_0dfc);
        pass_set_vs(e, held, word_145);
        let word_146 = e.mem.u32(0x0120_0c84);
        pass_set_ps(e, held, word_146);
        e.mem.set_u32(0x0120_0b00, 0x0001_4002u32);
        e.mem.set_u32(0x0120_0940, 0x41eu32);
        held = switch_pass_checked_cell(e, held, 0x0120_0f9c, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x1fu32)
        );
        let word_147 = e.mem.u32(0x0120_0df0);
        pass_set_vs(e, held, word_147);
        let word_148 = e.mem.u32(0x0120_0c90);
        pass_set_ps(e, held, word_148);
        e.mem.set_u32(0x0120_0b04, 0x0001_4002u32);
        e.mem.set_u32(0x0120_0944, 0x416u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0fa0, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x1fu32)
        );
        let word_149 = e.mem.u32(0x0120_0df4);
        pass_set_vs(e, held, word_149);
        let word_150 = e.mem.u32(0x0120_0c94);
        pass_set_ps(e, held, word_150);
        e.mem.set_u32(0x0120_0b08, 0x0001_4002u32);
        e.mem.set_u32(0x0120_0948, 0x496u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0fa4, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x3fu32)
        );
        let word_151 = e.mem.u32(0x0120_0df0);
        pass_set_vs(e, held, word_151);
        let word_152 = e.mem.u32(0x0120_0c9c);
        pass_set_ps(e, held, word_152);
        e.mem.set_u32(0x0120_0b0c, 0x0001_4002u32);
        e.mem.set_u32(0x0120_094c, 0x416u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0fa8, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x7fu32)
        );
        let word_153 = e.mem.u32(0x0120_0df8);
        pass_set_vs(e, held, word_153);
        let word_154 = e.mem.u32(0x0120_0c9c);
        pass_set_ps(e, held, word_154);
        e.mem.set_u32(0x0120_0b10, 0x0001_4024u32);
        e.mem.set_u32(0x0120_0950, 0x416u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0fac, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x4fu32)
        );
        let word_155 = e.mem.u32(0x0120_0df0);
        pass_set_vs(e, held, word_155);
        let word_156 = e.mem.u32(0x0120_0ca4);
        pass_set_ps(e, held, word_156);
        e.mem.set_u32(0x0120_0b14, 0x0001_4002u32);
        e.mem.set_u32(0x0120_0954, 0x436u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0fb0, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x4fu32)
        );
        let word_157 = e.mem.u32(0x0120_0df8);
        pass_set_vs(e, held, word_157);
        let word_158 = e.mem.u32(0x0120_0ca4);
        pass_set_ps(e, held, word_158);
        e.mem.set_u32(0x0120_0b18, 0x0001_4024u32);
        e.mem.set_u32(0x0120_0958, 0x436u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0fb4, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0xfu32)
        );
        let word_159 = e.mem.u32(0x0120_0dfc);
        pass_set_vs(e, held, word_159);
        let word_160 = e.mem.u32(0x0120_0c7c);
        pass_set_ps(e, held, word_160);
        e.mem.set_u32(0x0120_0b1c, 0x0001_4002u32);
        e.mem.set_u32(0x0120_095c, 0x416u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0fb8, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0xfu32)
        );
        let word_161 = e.mem.u32(0x0120_0e04);
        pass_set_vs(e, held, word_161);
        let word_162 = e.mem.u32(0x0120_0c7c);
        pass_set_ps(e, held, word_162);
        e.mem.set_u32(0x0120_0b20, 0x0001_4024u32);
        e.mem.set_u32(0x0120_0960, 0x416u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0fbc, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x1fu32)
        );
        let word_163 = e.mem.u32(0x0120_0dfc);
        pass_set_vs(e, held, word_163);
        let word_164 = e.mem.u32(0x0120_0c90);
        pass_set_ps(e, held, word_164);
        e.mem.set_u32(0x0120_0964, 0x416u32);
        e.mem.set_u32(0x0120_0b24, 0x0001_4002u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0fc0, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x1fu32)
        );
        let word_165 = e.mem.u32(0x0120_0e00);
        pass_set_vs(e, held, word_165);
        let word_166 = e.mem.u32(0x0120_0c94);
        pass_set_ps(e, held, word_166);
        e.mem.set_u32(0x0120_0b28, 0x0001_4002u32);
        e.mem.set_u32(0x0120_0968, 0x496u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0fc4, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x4fu32)
        );
        let word_167 = e.mem.u32(0x0120_0dfc);
        pass_set_vs(e, held, word_167);
        let word_168 = e.mem.u32(0x0120_0ca4);
        pass_set_ps(e, held, word_168);
        e.mem.set_u32(0x0120_0b2c, 0x0001_4002u32);
        e.mem.set_u32(0x0120_096c, 0x436u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0fc8, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0x4fu32)
        );
        let word_169 = e.mem.u32(0x0120_0e04);
        pass_set_vs(e, held, word_169);
        let word_170 = e.mem.u32(0x0120_0ca4);
        pass_set_ps(e, held, word_170);
        e.mem.set_u32(0x0120_0b30, 0x0001_4024u32);
        e.mem.set_u32(0x0120_0970, 0x436u32);
        held = switch_pass_checked_cell(e, held, 0x0120_0fd4, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0xbu32)
        );
        let word_171 = e.mem.u32(held + 0x24);
        let word_172 = e.mem.u32(word_171 + 0x4);
        stage_set_address_modes(e, word_172, 0u32);
        let word_173 = e.mem.u32(0x0120_0e08);
        pass_set_vs(e, held, word_173);
        let word_174 = e.mem.u32(0x0120_0ca8);
        pass_set_ps(e, held, word_174);
        set_pass_render_state(e, held, 0xeu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 1u32, 1u32);
        pass_set_blend(e, held, 2u32, 2u32, 0u32);
        e.mem.set_u32(0x0120_0b3c, 0x0003_0082u32);
        e.mem.set_u32(0x0120_097c, 0x110u32);
        held = switch_pass_cell(e, held, 0x0120_0fd8, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0xbu32)
        );
        let word_175 = e.mem.u32(held + 0x24);
        let word_176 = e.mem.u32(word_175 + 0x4);
        stage_set_address_modes(e, word_176, 0u32);
        let word_177 = e.mem.u32(0x0120_0e08);
        pass_set_vs(e, held, word_177);
        let word_178 = e.mem.u32(0x0120_0cac);
        pass_set_ps(e, held, word_178);
        set_pass_render_state(e, held, 0xeu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 1u32, 1u32);
        pass_set_blend(e, held, 2u32, 2u32, 0u32);
        e.mem.set_u32(0x0120_0b40, 0x0003_0082u32);
        e.mem.set_u32(0x0120_0980, 0x110u32);
        held = switch_pass_cell(e, held, 0x0120_0fdc, held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0xbu32)
        );
        let word_179 = e.mem.u32(held + 0x24);
        let word_180 = e.mem.u32(word_179 + 0x4);
        stage_set_address_modes(e, word_180, 0u32);
        let word_181 = e.mem.u32(0x0120_0e0c);
        pass_set_vs(e, held, word_181);
        let word_182 = e.mem.u32(0x0120_0ca8);
        pass_set_ps(e, held, word_182);
        set_pass_render_state(e, held, 0xeu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 1u32, 1u32);
        pass_set_blend(e, held, 2u32, 2u32, 0u32);
        e.mem.set_u32(0x0120_0b44, 0x0003_0082u32);
        e.mem.set_u32(0x0120_0984, 0x110u32);
        assign_pass_cell(e, held_cell, 0x0120_0fe0u32);
        held = e.mem.u32(held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0xbu32)
        );
        let word_183 = e.mem.u32(held + 0x24);
        let word_184 = e.mem.u32(word_183 + 0x4);
        stage_set_address_modes(e, word_184, 0u32);
        let word_185 = e.mem.u32(0x0120_0e0c);
        pass_set_vs(e, held, word_185);
        let word_186 = e.mem.u32(0x0120_0cac);
        pass_set_ps(e, held, word_186);
        set_pass_render_state(e, held, 0xeu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 1u32, 1u32);
        pass_set_blend(e, held, 2u32, 2u32, 0u32);
        e.mem.set_u32(0x0120_0b48, 0x0003_0082u32);
        e.mem.set_u32(0x0120_0988, 0x110u32);
        assign_pass_cell(e, held_cell, 0x0120_0fe4u32);
        held = e.mem.u32(held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0xbu32)
        );
        let word_187 = e.mem.u32(held + 0x24);
        let word_188 = e.mem.u32(word_187 + 0x4);
        stage_set_address_modes(e, word_188, 0u32);
        let word_189 = e.mem.u32(0x0120_0e10);
        pass_set_vs(e, held, word_189);
        let word_190 = e.mem.u32(0x0120_0ca8);
        pass_set_ps(e, held, word_190);
        set_pass_render_state(e, held, 0xeu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 1u32, 1u32);
        pass_set_blend(e, held, 2u32, 2u32, 0u32);
        e.mem.set_u32(0x0120_0b4c, 0x0003_8024u32);
        e.mem.set_u32(0x0120_098c, 0x110u32);
        assign_pass_cell(e, held_cell, 0x0120_0fe8u32);
        held = e.mem.u32(held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0xbu32)
        );
        let word_191 = e.mem.u32(held + 0x24);
        let word_192 = e.mem.u32(word_191 + 0x4);
        stage_set_address_modes(e, word_192, 0u32);
        let word_193 = e.mem.u32(0x0120_0e14);
        pass_set_vs(e, held, word_193);
        let word_194 = e.mem.u32(0x0120_0ca8);
        pass_set_ps(e, held, word_194);
        set_pass_render_state(e, held, 0xeu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 1u32, 1u32);
        pass_set_blend(e, held, 2u32, 2u32, 0u32);
        e.mem.set_u32(0x0120_0b50, 0x0003_8024u32);
        e.mem.set_u32(0x0120_0990, 0x110u32);
        assign_pass_cell(e, held_cell, 0x0120_0fecu32);
        held = e.mem.u32(held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 0xbu32)
        );
        let word_195 = e.mem.u32(held + 0x24);
        let word_196 = e.mem.u32(word_195 + 0x4);
        stage_set_address_modes(e, word_196, 0u32);
        let word_197 = e.mem.u32(0x0120_0e18);
        pass_set_vs(e, held, word_197);
        let word_198 = e.mem.u32(0x0120_0cb0);
        pass_set_ps(e, held, word_198);
        set_pass_render_state(e, held, 0xeu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 1u32, 1u32);
        pass_set_blend(e, held, 2u32, 2u32, 0u32);
        e.mem.set_u32(0x0120_0b54, 0x0003_2082u32);
        e.mem.set_u32(0x0120_0994, 0x510u32);
        assign_pass_cell(e, held_cell, 0x0120_1060u32);
        let word_199 = e.mem.u32(0x0120_0e1c);
        held = e.mem.u32(held_cell);
        pass_set_vs(e, held, word_199);
        let word_200 = e.mem.u32(0x0120_0cb4);
        pass_set_ps(e, held, word_200);
        set_pass_render_state(e, held, 0xa8u32, 3u32, 1u32);
        let wide_201 = x87_load32(float_4);
        let float_202 = x87_store32(wide_201);
        set_pass_render_state(e, held, 0xc3u32, float_202, 1u32);
        e.mem.set_u32(0x0120_0bc8, 0x8au32);
        e.mem.set_u32(0x0120_0a08, 0x200u32);
        assign_pass_cell(e, held_cell, 0x0120_1064u32);
        let word_203 = e.mem.u32(0x0120_0e20);
        held = e.mem.u32(held_cell);
        pass_set_vs(e, held, word_203);
        let word_204 = e.mem.u32(0x0120_0cb4);
        pass_set_ps(e, held, word_204);
        set_pass_render_state(e, held, 0xa8u32, 3u32, 1u32);
        let wide_205 = x87_load32(float_4);
        let float_206 = x87_store32(wide_205);
        set_pass_render_state(e, held, 0xc3u32, float_206, 1u32);
        e.mem.set_u32(0x0120_0bcc, 0x34u32);
        e.mem.set_u32(0x0120_0a0c, 0x200u32);
        assign_pass_cell(e, held_cell, 0x0120_1068u32);
        held = e.mem.u32(held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 1u32)
        );
        let word_207 = e.mem.u32(0x0120_0e24);
        pass_set_vs(e, held, word_207);
        let word_208 = e.mem.u32(0x0120_0cb8);
        pass_set_ps(e, held, word_208);
        set_pass_render_state(e, held, 0xa8u32, 3u32, 1u32);
        let wide_209 = x87_load32(float_4);
        let float_210 = x87_store32(wide_209);
        set_pass_render_state(e, held, 0xc3u32, float_210, 1u32);
        e.mem.set_u32(0x0120_0bd0, 0x8au32);
        e.mem.set_u32(0x0120_0a10, 0x200u32);
        assign_pass_cell(e, held_cell, 0x0120_106cu32);
        held = e.mem.u32(held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 1u32)
        );
        let word_211 = e.mem.u32(0x0120_0e28);
        pass_set_vs(e, held, word_211);
        let word_212 = e.mem.u32(0x0120_0cb8);
        pass_set_ps(e, held, word_212);
        set_pass_render_state(e, held, 0xa8u32, 3u32, 1u32);
        let wide_213 = x87_load32(float_4);
        let float_214 = x87_store32(wide_213);
        set_pass_render_state(e, held, 0xc3u32, float_214, 1u32);
        e.mem.set_u32(0x0120_0bd4, 0x34u32);
        e.mem.set_u32(0x0120_0a14, 0x200u32);
        assign_pass_cell(e, held_cell, 0x0120_1070u32);
        let word_215 = e.mem.u32(0x0120_0e2c);
        held = e.mem.u32(held_cell);
        pass_set_vs(e, held, word_215);
        let word_216 = e.mem.u32(0x0120_0cb4);
        pass_set_ps(e, held, word_216);
        set_pass_render_state(e, held, 0xa8u32, 3u32, 1u32);
        let wide_217 = x87_load32(float_4);
        let float_218 = x87_store32(wide_217);
        set_pass_render_state(e, held, 0xc3u32, float_218, 1u32);
        e.mem.set_u32(0x0120_0bd8, 0x8au32);
        e.mem.set_u32(0x0120_0a18, 0x200u32);
        assign_pass_cell(e, held_cell, 0x0120_1074u32);
        let word_219 = e.mem.u32(0x0120_0e30);
        held = e.mem.u32(held_cell);
        pass_set_vs(e, held, word_219);
        let word_220 = e.mem.u32(0x0120_0cb4);
        pass_set_ps(e, held, word_220);
        set_pass_render_state(e, held, 0xa8u32, 3u32, 1u32);
        let wide_221 = x87_load32(float_4);
        let float_222 = x87_store32(wide_221);
        set_pass_render_state(e, held, 0xc3u32, float_222, 1u32);
        e.mem.set_u32(0x0120_0bdc, 0x34u32);
        e.mem.set_u32(0x0120_0a1c, 0x200u32);
        assign_pass_cell(e, held_cell, 0x0120_1078u32);
        held = e.mem.u32(held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 1u32)
        );
        let word_223 = e.mem.u32(0x0120_0e34);
        pass_set_vs(e, held, word_223);
        let word_224 = e.mem.u32(0x0120_0cb8);
        pass_set_ps(e, held, word_224);
        set_pass_render_state(e, held, 0xa8u32, 3u32, 1u32);
        let wide_225 = x87_load32(float_4);
        let float_226 = x87_store32(wide_225);
        set_pass_render_state(e, held, 0xc3u32, float_226, 1u32);
        e.mem.set_u32(0x0120_0be0, 0x8au32);
        e.mem.set_u32(0x0120_0a20, 0x200u32);
        assign_pass_cell(e, held_cell, 0x0120_107cu32);
        held = e.mem.u32(held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 1u32)
        );
        let word_227 = e.mem.u32(0x0120_0e38);
        pass_set_vs(e, held, word_227);
        let word_228 = e.mem.u32(0x0120_0cb8);
        pass_set_ps(e, held, word_228);
        set_pass_render_state(e, held, 0xa8u32, 3u32, 1u32);
        let wide_229 = x87_load32(float_4);
        let float_230 = x87_store32(wide_229);
        set_pass_render_state(e, held, 0xc3u32, float_230, 1u32);
        e.mem.set_u32(0x0120_0be4, 0x34u32);
        e.mem.set_u32(0x0120_0a24, 0x200u32);
        assign_pass_cell(e, held_cell, 0x0120_0ff0u32);
        held = e.mem.u32(held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 5u32)
        );
        let word_231 = e.mem.u32(held + 0x24);
        let word_232 = e.mem.u32(word_231 + 0x8);
        stage_set_address_modes(e, word_232, 0u32);
        let word_233 = e.mem.u32(0x011f_91b0);
        if word_233 == 1u32 || word_233 == 2u32 {
            let word_234 = e.mem.u32(held + 0x24);
            let word_235 = e.mem.u32(word_234 + 0x8);
            stage_set_filter_mode(e, word_235, 0u32);
        }
        let word_236 = e.mem.u32(0x0120_0e3c);
        pass_set_vs(e, held, word_236);
        let word_237 = e.mem.u32(0x0120_0cbc);
        pass_set_ps(e, held, word_237);
        set_pass_render_state(e, held, 0xeu32, 0u32, 1u32);
        let wide_238 = x87_load32(float_4);
        let float_239 = x87_store32(wide_238);
        set_pass_render_state(e, held, 0xc3u32, float_239, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 1u32, 1u32);
        pass_set_blend(e, held, 9u32, 1u32, 0u32);
        set_pass_render_state(e, held, 0x98u32, 0x3fu32, 1u32);
        e.mem.set_u32(0x0120_0b58, 0x0001_0082u32);
        e.mem.set_u32(0x0120_0998, 0x410u32);
        assign_pass_cell(e, held_cell, 0x0120_0ff4u32);
        held = e.mem.u32(held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 5u32)
        );
        let word_240 = e.mem.u32(held + 0x24);
        let word_241 = e.mem.u32(word_240 + 0x8);
        stage_set_address_modes(e, word_241, 0u32);
        let word_242 = e.mem.u32(0x011f_91b0);
        if word_242 == 1u32 || word_242 == 2u32 {
            let word_243 = e.mem.u32(held + 0x24);
            let word_244 = e.mem.u32(word_243 + 0x8);
            stage_set_filter_mode(e, word_244, 0u32);
        }
        let word_245 = e.mem.u32(0x0120_0e40);
        pass_set_vs(e, held, word_245);
        let word_246 = e.mem.u32(0x0120_0cbc);
        pass_set_ps(e, held, word_246);
        set_pass_render_state(e, held, 0xeu32, 0u32, 1u32);
        let wide_247 = x87_load32(float_4);
        let float_248 = x87_store32(wide_247);
        set_pass_render_state(e, held, 0xc3u32, float_248, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 1u32, 1u32);
        pass_set_blend(e, held, 9u32, 1u32, 0u32);
        set_pass_render_state(e, held, 0x98u32, 0x3fu32, 1u32);
        e.mem.set_u32(0x0120_0b5c, 0x0001_0082u32);
        e.mem.set_u32(0x0120_099c, 0x410u32);
        assign_pass_cell(e, held_cell, 0x0120_0ff8u32);
        held = e.mem.u32(held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), 5u32)
        );
        let word_249 = e.mem.u32(held + 0x24);
        let word_250 = e.mem.u32(word_249 + 0x8);
        stage_set_address_modes(e, word_250, 0u32);
        let word_251 = e.mem.u32(0x011f_91b0);
        if word_251 == 1u32 || word_251 == 2u32 {
            let word_252 = e.mem.u32(held + 0x24);
            let word_253 = e.mem.u32(word_252 + 0x8);
            stage_set_filter_mode(e, word_253, 0u32);
        }
        let word_254 = e.mem.u32(0x0120_0e44);
        pass_set_vs(e, held, word_254);
        let word_255 = e.mem.u32(0x0120_0cbc);
        pass_set_ps(e, held, word_255);
        set_pass_render_state(e, held, 0xeu32, 0u32, 1u32);
        let wide_256 = x87_load32(float_4);
        let float_257 = x87_store32(wide_256);
        set_pass_render_state(e, held, 0xc3u32, float_257, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 1u32, 1u32);
        pass_set_blend(e, held, 9u32, 1u32, 0u32);
        set_pass_render_state(e, held, 0x98u32, 0x3fu32, 1u32);
        e.mem.set_u32(0x0120_0b60, 0x0001_00a4u32);
        e.mem.set_u32(0x0120_09a0, 0x410u32);
        assign_pass_cell(e, held_cell, 0x0120_0ffcu32);
        let word_258 = typed_call!(
            FAMILY,
            0x00c0_6dc0,
            super::unplaced_b_015::pack_stage_mask(
                e, 1u32, 0u32, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32
            )
        );
        held = e.mem.u32(held_cell);
        let byte_259 = word_258 & 0xff;
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), byte_259)
        );
        let word_260 = e.mem.u32(held + 0x24);
        let word_261 = e.mem.u32(word_260 + 0x8);
        stage_set_address_modes(e, word_261, 0u32);
        let word_262 = e.mem.u32(0x011f_91b0);
        if word_262 == 1u32 || word_262 == 2u32 {
            let word_263 = e.mem.u32(held + 0x24);
            let word_264 = e.mem.u32(word_263 + 0x8);
            stage_set_filter_mode(e, word_264, 0u32);
        }
        let word_265 = e.mem.u32(0x0120_0e48);
        pass_set_vs(e, held, word_265);
        let word_266 = e.mem.u32(0x0120_0cbc);
        pass_set_ps(e, held, word_266);
        set_pass_render_state(e, held, 0xeu32, 0u32, 1u32);
        let wide_267 = x87_load32(float_4);
        let float_268 = x87_store32(wide_267);
        set_pass_render_state(e, held, 0xc3u32, float_268, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 1u32, 1u32);
        pass_set_blend(e, held, 9u32, 1u32, 0u32);
        set_pass_render_state(e, held, 0x98u32, 0x3fu32, 1u32);
        e.mem.set_u32(0x0120_0b64, 0x0001_00a4u32);
        e.mem.set_u32(0x0120_09a4, 0x410u32);
        assign_pass_cell(e, held_cell, 0x0120_1010u32);
        let word_269 = typed_call!(
            FAMILY,
            0x00c0_6dc0,
            super::unplaced_b_015::pack_stage_mask(
                e, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32
            )
        );
        held = e.mem.u32(held_cell);
        let byte_270 = word_269 & 0xff;
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), byte_270)
        );
        let word_271 = e.mem.u32(0x0120_0e5c);
        pass_set_vs(e, held, word_271);
        let word_272 = e.mem.u32(0x0120_0cc8);
        pass_set_ps(e, held, word_272);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        e.mem.set_u32(0x0120_0b78, 0xau32);
        e.mem.set_u32(0x0120_09b8, 0x40u32);
        assign_pass_cell(e, held_cell, 0x0120_1014u32);
        held = e.mem.u32(held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), byte_270)
        );
        let word_273 = e.mem.u32(0x0120_0e60);
        pass_set_vs(e, held, word_273);
        let word_274 = e.mem.u32(0x0120_0ccc);
        pass_set_ps(e, held, word_274);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        e.mem.set_u32(0x0120_0b7c, 0x34u32);
        e.mem.set_u32(0x0120_09bc, 0x40u32);
        assign_pass_cell(e, held_cell, 0x0120_1018u32);
        held = e.mem.u32(held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), byte_270)
        );
        let word_275 = e.mem.u32(0x0120_0e64);
        pass_set_vs(e, held, word_275);
        let word_276 = e.mem.u32(0x0120_0cd0);
        pass_set_ps(e, held, word_276);
        set_pass_render_state(e, held, 0x1bu32, 1u32, 1u32);
        pass_set_blend(e, held, 5u32, 6u32, 0u32);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 0u32, 1u32);
        e.mem.set_u32(0x0120_0b80, 0x140au32);
        e.mem.set_u32(0x0120_09c0, 0x40u32);
        assign_pass_cell(e, held_cell, 0x0120_101cu32);
        let word_277 = e.mem.u32(0x0120_0e68);
        held = e.mem.u32(held_cell);
        pass_set_vs(e, held, word_277);
        let word_278 = e.mem.u32(0x0120_0cd4);
        pass_set_ps(e, held, word_278);
        set_pass_render_state(e, held, 7u32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        e.mem.set_u32(0x0120_0b84, 2u32);
        e.mem.set_u32(0x0120_09c4, 0u32);
        assign_pass_cell(e, held_cell, 0x0120_1020u32);
        let word_279 = e.mem.u32(0x0120_0e6c);
        held = e.mem.u32(held_cell);
        pass_set_vs(e, held, word_279);
        let word_280 = e.mem.u32(0x0120_0cd8);
        pass_set_ps(e, held, word_280);
        set_pass_render_state(e, held, 7u32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 0u32, 1u32);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        e.mem.set_u32(0x0120_0b88, 0x24u32);
        e.mem.set_u32(0x0120_09c8, 0u32);
        assign_pass_cell(e, held_cell, 0x0120_0fccu32);
        held = e.mem.u32(held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), byte_270)
        );
        let word_281 = e.mem.u32(0x0120_0dd8);
        pass_set_vs(e, held, word_281);
        let word_282 = e.mem.u32(0x0120_0cdc);
        pass_set_ps(e, held, word_282);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        e.mem.set_u32(0x0120_0b34, 0x0001_0002u32);
        e.mem.set_u32(0x0120_0974, 0x12u32);
        assign_pass_cell(e, held_cell, 0x0120_0fd0u32);
        held = e.mem.u32(held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), byte_270)
        );
        let word_283 = e.mem.u32(0x0120_0de4);
        pass_set_vs(e, held, word_283);
        let word_284 = e.mem.u32(0x0120_0cdc);
        pass_set_ps(e, held, word_284);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        e.mem.set_u32(0x0120_0b38, 0x0001_0002u32);
        e.mem.set_u32(0x0120_0978, 0x12u32);
        assign_pass_cell(e, held_cell, 0x0120_1034u32);
        let word_285 = e.mem.u32(0x0120_0e70);
        held = e.mem.u32(held_cell);
        pass_set_vs(e, held, word_285);
        let word_286 = e.mem.u32(0x0120_0ce0);
        pass_set_ps(e, held, word_286);
        e.mem.set_u32(0x0120_0b9c, 0x80au32);
        e.mem.set_u32(0x0120_09dc, 0u32);
        assign_pass_cell(e, held_cell, 0x0120_1038u32);
        let word_287 = e.mem.u32(0x0120_0e74);
        held = e.mem.u32(held_cell);
        pass_set_vs(e, held, word_287);
        let word_288 = e.mem.u32(0x0120_0ce0);
        pass_set_ps(e, held, word_288);
        e.mem.set_u32(0x0120_0ba0, 0x80au32);
        e.mem.set_u32(0x0120_09e0, 0u32);
        assign_pass_cell(e, held_cell, 0x0120_103cu32);
        let word_289 = e.mem.u32(0x0120_0e78);
        held = e.mem.u32(held_cell);
        pass_set_vs(e, held, word_289);
        let word_290 = e.mem.u32(0x0120_0ce0);
        pass_set_ps(e, held, word_290);
        e.mem.set_u32(0x0120_0ba4, 0x834u32);
        e.mem.set_u32(0x0120_09e4, 0u32);
        assign_pass_cell(e, held_cell, 0x0120_1040u32);
        let word_291 = e.mem.u32(0x0120_0e7c);
        held = e.mem.u32(held_cell);
        pass_set_vs(e, held, word_291);
        let word_292 = e.mem.u32(0x0120_0ce0);
        pass_set_ps(e, held, word_292);
        e.mem.set_u32(0x0120_0ba8, 0x834u32);
        e.mem.set_u32(0x0120_09e8, 0u32);
        assign_pass_cell(e, held_cell, 0x0120_1044u32);
        let word_293 = e.mem.u32(0x0120_0e80);
        held = e.mem.u32(held_cell);
        pass_set_vs(e, held, word_293);
        let word_294 = e.mem.u32(0x0120_0ce4);
        pass_set_ps(e, held, word_294);
        let wide_295 = x87_load32(float_4);
        let float_296 = x87_store32(wide_295);
        set_pass_render_state(e, held, 0xc3u32, float_296, 1u32);
        set_pass_render_state(e, held, 0x16u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        e.mem.set_u32(0x0120_0bac, 0xb0au32);
        e.mem.set_u32(0x0120_09ec, 0u32);
        assign_pass_cell(e, held_cell, 0x0120_1048u32);
        let word_297 = e.mem.u32(0x0120_0e84);
        held = e.mem.u32(held_cell);
        pass_set_vs(e, held, word_297);
        let word_298 = e.mem.u32(0x0120_0ce4);
        pass_set_ps(e, held, word_298);
        let wide_299 = x87_load32(float_4);
        let float_300 = x87_store32(wide_299);
        set_pass_render_state(e, held, 0xc3u32, float_300, 1u32);
        set_pass_render_state(e, held, 0x16u32, 1u32, 1u32);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        e.mem.set_u32(0x0120_0bb0, 0xb74u32);
        e.mem.set_u32(0x0120_09f0, 0u32);
        assign_pass_cell(e, held_cell, 0x0120_1058u32);
        let word_301 = typed_call!(
            FAMILY,
            0x00c0_6dc0,
            super::unplaced_b_015::pack_stage_mask(
                e, 1u32, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32
            )
        );
        held = e.mem.u32(held_cell);
        let byte_302 = word_301 & 0xff;
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), byte_302)
        );
        let word_303 = e.mem.u32(0x0120_0e94);
        pass_set_vs(e, held, word_303);
        let word_304 = e.mem.u32(0x0120_0cf0);
        pass_set_ps(e, held, word_304);
        set_pass_render_state(e, held, 0x1bu32, 1u32, 1u32);
        pass_set_blend(e, held, 5u32, 6u32, 0u32);
        set_pass_render_state(e, held, 0xabu32, 1u32, 1u32);
        set_pass_render_state(e, held, 0xeu32, 0u32, 1u32);
        let wide_305 = x87_load32(float_4);
        let float_306 = x87_store32(wide_305);
        set_pass_render_state(e, held, 0xc3u32, float_306, 1u32);
        e.mem.set_u32(0x0120_0bc0, 0u32);
        e.mem.set_u32(0x0120_0a00, 0u32);
        assign_pass_cell(e, held_cell, 0x0120_105cu32);
        held = e.mem.u32(held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), byte_302)
        );
        let word_307 = e.mem.u32(0x0120_0e98);
        pass_set_vs(e, held, word_307);
        let word_308 = e.mem.u32(0x0120_0cf4);
        pass_set_ps(e, held, word_308);
        set_pass_render_state(e, held, 0xabu32, 1u32, 1u32);
        set_pass_render_state(e, held, 0x1bu32, 1u32, 1u32);
        pass_set_blend(e, held, 5u32, 6u32, 0u32);
        set_pass_render_state(e, held, 0xeu32, 0u32, 1u32);
        let wide_309 = x87_load32(float_4);
        let float_310 = x87_store32(wide_309);
        set_pass_render_state(e, held, 0xc3u32, float_310, 1u32);
        e.mem.set_u32(0x0120_0bc4, 0u32);
        e.mem.set_u32(0x0120_0a04, 0u32);
        assign_pass_cell(e, held_cell, 0x0120_1000u32);
        held = e.mem.u32(held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), byte_302)
        );
        let word_311 = e.mem.u32(0x0120_0e4c);
        pass_set_vs(e, held, word_311);
        let word_312 = e.mem.u32(0x0120_0cc0);
        pass_set_ps(e, held, word_312);
        e.mem.set_u32(0x0120_0b68, 0xau32);
        e.mem.set_u32(0x0120_09a8, 0x400u32);
        assign_pass_cell(e, held_cell, 0x0120_1004u32);
        held = e.mem.u32(held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), byte_302)
        );
        let word_313 = e.mem.u32(0x0120_0e50);
        pass_set_vs(e, held, word_313);
        let word_314 = e.mem.u32(0x0120_0cc0);
        pass_set_ps(e, held, word_314);
        e.mem.set_u32(0x0120_0b6c, 0xau32);
        e.mem.set_u32(0x0120_09ac, 0x400u32);
        assign_pass_cell(e, held_cell, 0x0120_1008u32);
        held = e.mem.u32(held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), byte_302)
        );
        let word_315 = e.mem.u32(0x0120_0e54);
        pass_set_vs(e, held, word_315);
        let word_316 = e.mem.u32(0x0120_0cc0);
        pass_set_ps(e, held, word_316);
        e.mem.set_u32(0x0120_0b70, 0x34u32);
        e.mem.set_u32(0x0120_09b0, 0x400u32);
        assign_pass_cell(e, held_cell, 0x0120_100cu32);
        held = e.mem.u32(held_cell);
        typed_call!(
            FAMILY,
            0x00c0_6e10,
            super::unplaced_b_015::lighting30_setup_pass_stages(e, Ptr::new(held), byte_302)
        );
        let word_317 = e.mem.u32(0x0120_0e58);
        pass_set_vs(e, held, word_317);
        let word_318 = e.mem.u32(0x0120_0cc0);
        pass_set_ps(e, held, word_318);
        e.mem.set_u32(0x0120_0b74, 0x34u32);
        e.mem.set_u32(0x0120_09b4, 0x400u32);
        assign_pass_cell(e, held_cell, 0x0120_104cu32);
        let word_319 = e.mem.u32(0x0120_0e88);
        held = e.mem.u32(held_cell);
        pass_set_vs(e, held, word_319);
        let word_320 = e.mem.u32(0x0120_0ce8);
        pass_set_ps(e, held, word_320);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        e.mem.set_u32(0x0120_0bb4, 0xau32);
        e.mem.set_u32(0x0120_09f4, 0u32);
        assign_pass_cell(e, held_cell, 0x0120_1050u32);
        let word_321 = e.mem.u32(0x0120_0e8c);
        held = e.mem.u32(held_cell);
        pass_set_vs(e, held, word_321);
        let word_322 = e.mem.u32(0x0120_0ce8);
        pass_set_ps(e, held, word_322);
        e.mem.set_u32(0x0120_0bb8, 0x34u32);
        e.mem.set_u32(0x0120_09f8, 0u32);
        assign_pass_cell(e, held_cell, 0x0120_1054u32);
        let word_323 = e.mem.u32(0x0120_0e90);
        held = e.mem.u32(held_cell);
        pass_set_vs(e, held, word_323);
        let word_324 = e.mem.u32(0x0120_0cec);
        pass_set_ps(e, held, word_324);
        set_pass_render_state(e, held, 0x17u32, 8u32, 1u32);
        set_pass_render_state(e, held, 0xa8u32, 0xfu32, 1u32);
        e.mem.set_u32(0x0120_0bbc, 2u32);
        e.mem.set_u32(0x0120_09fc, 0u32);
        typed_call!(
            FAMILY,
            0x00c0_6f80,
            super::unplaced_b_015::lighting30_build_constant_maps(e, Ptr::new(base))
        );
        release_pass(e, held);
    });
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c0_72c0, setup_lighting30_pass_table(Ptr)),
        entry!(0x00c0_d200, setup_shadow_group_a(Ptr)),
        entry!(0x00c0_e630, setup_shadow_group_b(Ptr)),
        entry!(0x00c0_fdc0, setup_shadow_group_c(Ptr)),
        entry!(0x00c1_1980, setup_shadow_group_d(Ptr)),
        entry!(0x00c1_24c0, setup_shadow_group_e(Ptr)),
        entry!(0x00c1_6400, setup_shadow_group_f(Ptr)),
        entry!(0x00c1_7510, setup_shadow_group_g(Ptr)),
    ]
}
