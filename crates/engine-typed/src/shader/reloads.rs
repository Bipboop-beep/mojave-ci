//! Image-space source pairs. The two descriptions occupy 19 words each. The test-shader
//! switch changes both the pixel path and the effect name before the pixel block is copied.

use super::bs_shader::{assign_pointer, pass_render_state, stage_release};
use super::shader_inline::{set_up_sources, ShaderSource};
use super::FAMILY;
use engine_core::prelude::*;

const TEST_SHADERS: u32 = 0x011f_94fc;

fn source(offset: u32, words: &'static [u32]) -> ShaderSource {
    let size = u32::try_from(words.len()).expect("a shader description fits in 19 words") * 4;
    ShaderSource {
        offset,
        words,
        cleared: 0x4c - size,
    }
}

fn install(e: &mut Engine, this: Ptr, vertex: u32, pixel: u32, name: u32, vs: u32, ps: u32) {
    e.vcall(this.addr(), 0x13c, &args![vertex, pixel, name, vs, ps]);
    e.vcall(this.addr(), 0x14c, &[]);
}

fn reload(
    e: &mut Engine,
    this: Ptr,
    sources: [ShaderSource; 2],
    name: u32,
    vs: u32,
    ps: Option<u32>,
    scanlines: bool,
) {
    e.with_stack(0x98, |e, frame| {
        let base = frame.addr();
        set_up_sources(e, base, &sources);
        let profile = ps.unwrap_or_else(|| engine_core::typed_call!(crate::shader::FAMILY, 0x00b4_f380, crate::shader::manager::pixel_profile(e, crate::word_as(1u32)); words 1u32));
        install(
            e,
            this,
            base + sources[0].offset,
            base + sources[1].offset,
            name,
            vs,
            profile,
        );
        if scanlines {
            let pass = e.mem.u32(this.addr() + 0x5c);
            pass_render_state(e, pass, 0x1b, 1);
            let pass = e.mem.u32(this.addr() + 0x5c);
            pass_render_state(e, pass, 0x13, 5);
            pass_render_state(e, pass, 0x14, 6);
        }
    });
}

fn install_copy(e: &mut Engine, this: Ptr, pixel: u32, name: u32) {
    let copy = pixel + 0xa0;
    for index in 0..19 {
        let word = e.mem.u32(pixel + index * 4);
        e.mem.set_u32(copy + index * 4, word);
    }
    install(e, this, pixel + 0x50, copy, name, 0x010a_93ec, 0x010a_93c4);
}

fn reload_pair(
    e: &mut Engine,
    this: Ptr,
    vertex: ShaderSource,
    defines: &'static [u32],
    paths: [u32; 2],
    names: [u32; 2],
) {
    let start = vertex.offset - 0x50;
    e.with_stack(0xf0 + start, |e, frame| {
        let base = frame.addr();
        let pixel = base + start;
        set_up_sources(e, base, &[vertex]);
        set_up_sources(
            e,
            pixel,
            &[ShaderSource {
                offset: 4,
                words: defines,
                cleared: 0,
            }],
        );
        let index = usize::from(e.global::<u8>(TEST_SHADERS) != 0);
        e.mem.set_u32(pixel, paths[index]);
        let end = 4 + u32::try_from(defines.len()).expect("at most nine defines") * 4;
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, pixel + end, 0u32, 0x4c - end)
        );
        install_copy(e, this, pixel, names[index]);
    });
}

fn set_states(e: &mut Engine, this: Ptr, states: &[(u32, u32)]) {
    for &(state, value) in states {
        let pass = e.mem.u32(this.addr() + 0x5c);
        pass_render_state(e, pass, state, value);
    }
}

const BLEND: &[(u32, u32)] = &[(0x34, 1), (0x38, 3), (0x39, 1)];

enum PassSetup {
    Keep,
    Normal,
    SeparateLast,
}

fn stages(e: &mut Engine, this: Ptr, setup: PassSetup) -> u8 {
    let base = this.addr();
    let slot = base + 0x5c;
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), 0);
        engine_core::typed_call!(crate::shader::FAMILY, 0x00e8_04d0, crate::shader::decal_passes::new_pass(e, crate::word_as(slot)));
        let mut index = 0;
        while index < u32::from(e.mem.u16(base + 0x9c)) {
            typed_call!(
                FAMILY,
                0x00e7_edf0,
                super::d3d_shader_declaration::create_new_stage(e, local)
            );
            let count = u32::from(e.mem.u16(base + 0x9c));
            let stage = e.mem.u32(local.addr());
            let mode = if matches!(setup, PassSetup::SeparateLast) && index < count.wrapping_sub(1)
            {
                3u32
            } else {
                1
            };
            engine_core::typed_call!(crate::shader::FAMILY, 0x00be_0cf0, crate::shader::shader_base::setup_stage(e, crate::word_as(stage), crate::word_as(index), crate::word_as(mode), 2, crate::word_as(1u32)); words stage, index, mode, 2u32, 1u32);
            let pass = e.mem.u32(slot);
            let stage = e.mem.u32(local.addr());
            let position = e.mem.u32(pass + 0x14);
            typed_call!(
                FAMILY,
                0x00e8_02b0,
                super::d3d_pass::set_stage(e, Ptr::new(pass), position, Ptr::new(stage))
            );
            index += 1;
        }
        set_states(
            e,
            this,
            &[(7, 0), (0xe, 0), (0x1b, 0), (0xf, 0), (0xa8, 0xf)],
        );
        e.vcall(base, 0x150, &[]);
        for (target, program) in [(0x5c, 0xc4), (0x44, 0xc8)] {
            let pass = e.mem.u32(slot);
            let shader = e.mem.u32(base + program);
            assign_pointer(e, pass + target, shader);
        }
        if matches!(setup, PassSetup::Keep) {
            let pass = e.mem.u32(slot);
            e.set_global::<u32>(0x0126_f74c, pass);
        }
        let stage = e.mem.u32(local.addr());
        stage_release(e, stage);
    });
    1
}

// Typed from 00b8bdb0
pub fn reload_interface_vats_scanlines_blend(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0]),
            source(0x0, &[0x010b_0130, 0x010b_0124, 0, 0x0106_3538, 0, 0]),
        ],
        0x010b_0114,
        0x010a_93ec,
        Some(0x010a_93cc),
        true,
    );
}

// Typed from 00b8bf10
pub fn reload_sunbeams(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0]),
            source(0x0, &[0x010b_02f8, 0]),
        ],
        0x010b_02ec,
        0x010a_93ec,
        Some(0x010a_93c4),
        false,
    );
}

// Typed from 00b8c0e0
pub fn reload_tv(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0]),
            source(0x0, &[0x010b_0490, 0]),
        ],
        0x010b_048c,
        0x010a_93ec,
        Some(0x010a_93cc),
        false,
    );
}

// Typed from 00b8d3a0
pub fn reload_volumetric_fog(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0, 0]),
            source(0x0, &[0x010b_0674, 0, 0]),
        ],
        0x010b_066c,
        0x010a_93ec,
        Some(0x010a_93cc),
        false,
    );
}

// Typed from 00b8d620
pub fn reload_alphamult(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0]),
            source(0x0, &[0x010b_0820, 0x010b_0814, 0x0101_1584, 0]),
        ],
        0x010b_0814,
        0x010a_93ec,
        Some(0x010a_93cc),
        false,
    );
}

// Typed from 00b8d770
pub fn reload_blend(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x0, &[0x010b_0158, 0x010b_09d4, 0x0101_1584, 0, 0]),
            source(0x4c, &[0x010b_09b4, 0]),
        ],
        0x0109_ab38,
        0x010a_93ec,
        Some(0x010a_93cc),
        false,
    );
}

// Typed from 00b8d8c0
pub fn reload_blur(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0]),
            source(0x0, &[0x010b_0b5c, 0]),
        ],
        0x010b_0b54,
        0x010a_93ec,
        Some(0x010a_93c4),
        false,
    );
}

// Typed from 00b8da00
pub fn reload_blur3(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0]),
            source(0x0, &[0x010b_0cfc, 0x010b_0cf4, 0x0106_3f30, 0]),
        ],
        0x010b_0cec,
        0x010a_93ec,
        Some(0x010a_93c4),
        false,
    );
}

// Typed from 00b8db50
pub fn reload_blur5(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0]),
            source(0x0, &[0x010b_0cfc, 0x010b_0cf4, 0x0106_3f18, 0]),
        ],
        0x010b_0e94,
        0x010a_93ec,
        Some(0x010a_93c4),
        false,
    );
}

// Typed from 00b8dca0
pub fn reload_blur7(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0]),
            source(0x0, &[0x010b_0cfc, 0x010b_0cf4, 0x0106_3f00, 0]),
        ],
        0x010b_1014,
        0x010a_93ec,
        Some(0x010a_93c4),
        false,
    );
}

// Typed from 00b8ddf0
pub fn reload_blur9(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0]),
            source(0x0, &[0x010b_0cfc, 0x010b_0cf4, 0x0106_3ee8, 0]),
        ],
        0x010b_1194,
        0x010a_93ec,
        Some(0x010a_93c4),
        false,
    );
}

// Typed from 00b8df40
pub fn reload_blur11(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0]),
            source(0x0, &[0x010b_0cfc, 0x010b_0cf4, 0x010b_131c, 0]),
        ],
        0x010b_1314,
        0x010a_93ec,
        Some(0x010a_93c4),
        false,
    );
}

// Typed from 00b8e090
pub fn reload_blur13(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0]),
            source(0x0, &[0x010b_0cfc, 0x010b_0cf4, 0x010b_149c, 0]),
        ],
        0x010b_1494,
        0x010a_93ec,
        Some(0x010a_93c4),
        false,
    );
}

// Typed from 00b8e1e0
pub fn reload_blur15(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0]),
            source(0x0, &[0x010b_0cfc, 0x010b_0cf4, 0x010b_161c, 0]),
        ],
        0x010b_1614,
        0x010a_93ec,
        Some(0x010a_93c4),
        false,
    );
}

// Typed from 00b8e330
pub fn reload_brightpass_blur3(e: &mut Engine, this: Ptr) {
    reload_pair(
        e,
        this,
        source(0x54, &[0x010b_0158, 0]),
        &[0x010b_17cc, 0x0101_1584, 0x010b_0cf4, 0x0106_3f30, 0],
        [0x010b_0cfc, 0x010b_17a8],
        [0x010b_1794, 0x010b_179c],
    );
}

// Typed from 00b8e4d0
pub fn reload_brightpass_blur5(e: &mut Engine, this: Ptr) {
    reload_pair(
        e,
        this,
        source(0x54, &[0x010b_0158, 0]),
        &[0x010b_17cc, 0x0101_1584, 0x010b_0cf4, 0x0106_3f18, 0],
        [0x010b_0cfc, 0x010b_17a8],
        [0x010b_194c, 0x010b_1954],
    );
}

// Typed from 00b8e670
pub fn reload_brightpass_blur7(e: &mut Engine, this: Ptr) {
    reload_pair(
        e,
        this,
        source(0x54, &[0x010b_0158, 0]),
        &[0x010b_17cc, 0x0101_1584, 0x010b_0cf4, 0x0106_3f00, 0],
        [0x010b_0cfc, 0x010b_17a8],
        [0x010b_1ad4, 0x010b_1adc],
    );
}

// Typed from 00b8e810
pub fn reload_brightpass_blur9(e: &mut Engine, this: Ptr) {
    reload_pair(
        e,
        this,
        source(0x54, &[0x010b_0158, 0]),
        &[0x010b_17cc, 0x0101_1584, 0x010b_0cf4, 0x0106_3ee8, 0],
        [0x010b_0cfc, 0x010b_17a8],
        [0x010b_1c5c, 0x010b_1c64],
    );
}

// Typed from 00b8e9b0
pub fn reload_brightpass_blur11(e: &mut Engine, this: Ptr) {
    reload_pair(
        e,
        this,
        source(0x54, &[0x010b_0158, 0]),
        &[0x010b_17cc, 0x0101_1584, 0x010b_0cf4, 0x010b_131c, 0],
        [0x010b_0cfc, 0x010b_17a8],
        [0x010b_1de4, 0x010b_1df0],
    );
}

// Typed from 00b8eb50
pub fn reload_brightpass_blur13(e: &mut Engine, this: Ptr) {
    reload_pair(
        e,
        this,
        source(0x54, &[0x010b_0158, 0]),
        &[0x010b_17cc, 0x0101_1584, 0x010b_0cf4, 0x010b_149c, 0],
        [0x010b_0cfc, 0x010b_17a8],
        [0x010b_1f74, 0x010b_1f80],
    );
}

// Typed from 00b8ecf0
pub fn reload_brightpass_blur15(e: &mut Engine, this: Ptr) {
    reload_pair(
        e,
        this,
        source(0x54, &[0x010b_0158, 0]),
        &[0x010b_17cc, 0x0101_1584, 0x010b_0cf4, 0x010b_161c, 0],
        [0x010b_0cfc, 0x010b_17a8],
        [0x010b_2104, 0x010b_2110],
    );
}

// Typed from 00b8ee90
pub fn reload_cinematic(e: &mut Engine, this: Ptr) {
    e.with_stack(0x98, |e, frame| {
        let base = frame.addr();
        set_up_sources(e, base, &[source(0x4c, &[0x010b_0158, 0])]);
        for offset in [8, 16, 24, 32] {
            e.mem.set_u32(base + offset, 0x0101_1584);
        }
        for offset in (0x28..0x4c).step_by(4) {
            e.mem.set_u32(base + offset, 0);
        }
        for (offset, word) in [
            (0, 0x010b_22bc),
            (4, 0x010b_22b4),
            (12, 0x010b_22a8),
            (20, 0x010b_22a0),
            (28, 0x010b_2294),
            (36, 0),
        ] {
            e.mem.set_u32(base + offset, word);
        }
        install(
            e,
            this,
            base + 0x4c,
            base,
            0x0105_ea48,
            0x010a_93ec,
            0x010a_93c4,
        );
    });
}

// Typed from 00b8f080
pub fn reload_copy_render_target1(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0]),
            source(0x0, &[0x010b_0820, 0x010b_2464, 0x0101_1584, 0]),
        ],
        0x010b_245c,
        0x010a_93ec,
        Some(0x010a_93cc),
        false,
    );
}

// Typed from 00b8f220
pub fn reload_stencilcopy(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0]),
            source(0x0, &[0x010b_0820, 0]),
        ],
        0x010b_25e4,
        0x010a_93ec,
        None,
        false,
    );
}

// Typed from 00b8f3d0
pub fn reload_stencilcopy_notex_nodepth(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0]),
            source(0x0, &[0x010b_0820, 0x010b_277c, 0x0101_1584, 0]),
        ],
        0x010b_2764,
        0x010a_93ec,
        None,
        false,
    );
}

// Typed from 00b8f590
pub fn reload_null(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x0, &[0x010b_0158, 0x010b_277c, 0x0101_1584, 0]),
            source(0x4c, &[0, 0]),
        ],
        0x0101_f7a8,
        0x010a_93ec,
        Some(0x0000_0000),
        false,
    );
}

// Typed from 00b8f710
pub fn reload_copy(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0]),
            source(0x0, &[0x010b_0820, 0]),
        ],
        0x010b_22e0,
        0x010a_93ec,
        None,
        false,
    );
}

// Typed from 00b8f850
pub fn reload_depth_of_field(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x0, &[0x010b_0158, 0x010b_09d4, 0x0101_1584, 0, 0]),
            source(0x4c, &[0x010b_2d68, 0, 0]),
        ],
        0x010b_2d64,
        0x010a_93ec,
        Some(0x010a_93cc),
        false,
    );
}

// Typed from 00b8f9a0
pub fn reload_radial_blur(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x0, &[0x010b_0158, 0x010b_09d4, 0x0101_1584, 0, 0]),
            source(0x4c, &[0x010b_2f0c, 0, 0]),
        ],
        0x010b_2f04,
        0x010a_93ec,
        Some(0x010a_93cc),
        false,
    );
}

// Typed from 00b8faf0
pub fn reload_radial_blur_med(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0x010b_09d4, 0x0101_1584, 0, 0]),
            source(0x0, &[0x010b_2f0c, 0x010b_30b4, 0x010b_30ac, 0, 0]),
        ],
        0x010b_30a4,
        0x010a_93ec,
        Some(0x010a_93cc),
        false,
    );
}

// Typed from 00b8fc50
pub fn reload_radial_blur_high(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0x010b_09d4, 0x0101_1584, 0, 0]),
            source(0x0, &[0x010b_2f0c, 0x010b_30b4, 0x010b_323c, 0, 0]),
        ],
        0x010b_3234,
        0x010a_93ec,
        Some(0x010a_93cc),
        false,
    );
}

// Typed from 00b8fdb0
pub fn reload_depth_of_field_mask(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0x010b_09d4, 0x0101_1584, 0, 0]),
            source(0x0, &[0x010b_2d68, 0x010b_33c4, 0x0101_1584, 0, 0]),
        ],
        0x010b_33bc,
        0x010a_93ec,
        Some(0x010a_93cc),
        false,
    );
}

// Typed from 00b8ff10
pub fn reload_doublevis(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x0, &[0x010b_0158, 0x010b_09d4, 0x0101_1584, 0]),
            source(0x4c, &[0x010b_3550, 0]),
        ],
        0x010b_3544,
        0x010a_93ec,
        Some(0x010a_93cc),
        false,
    );
}

// Typed from 00b90060
pub fn reload_hdr_blendinshader(e: &mut Engine, this: Ptr) {
    reload_pair(
        e,
        this,
        source(0x50, &[0x010b_3768, 0x010b_09d4, 0, 0]),
        &[0x010b_3760, 0, 0x010b_3758, 0, 0],
        [0x010b_3700, 0x010b_3734],
        [0x010b_36ec, 0x010b_3720],
    );
}

// Typed from 00b90200
pub fn reload_hdr_blendinshader_cinematic(e: &mut Engine, this: Ptr) {
    reload_pair(
        e,
        this,
        source(0x50, &[0x010b_3768, 0x010b_09d4, 0, 0]),
        &[0x010b_3928, 0, 0x010b_3760, 0, 0x010b_3758, 0, 0],
        [0x010b_3700, 0x010b_3734],
        [0x010b_38fc, 0x010b_3910],
    );
}

// Typed from 00b903a0
pub fn reload_hdr_blendinshader_cinematic_alphamask(e: &mut Engine, this: Ptr) {
    e.with_stack(0xf0, |e, frame| {
        let pixel = frame.addr();
        set_up_sources(e, pixel, &[source(0x50, &[0x010b_3768, 0x010b_09d4, 0, 0])]);
        for offset in [8, 16, 24] {
            e.mem.set_u32(pixel + offset, 0);
        }
        let name = if e.global::<u8>(TEST_SHADERS) == 0 {
            for offset in (0x28..0x4c).step_by(4) {
                e.mem.set_u32(pixel + offset, 0);
            }
            for (offset, word) in [
                (0, 0x010b_3700),
                (4, 0x010b_3ac4),
                (12, 0x010b_3928),
                (20, 0x010b_3760),
                (28, 0x010b_3758),
                (32, 0),
                (36, 0),
            ] {
                e.mem.set_u32(pixel + offset, word);
            }
            0x010b_3aac
        } else {
            for (offset, word) in [
                (0, 0x010b_3734),
                (4, 0x010b_3928),
                (12, 0x010b_3760),
                (20, 0x010b_3758),
                (28, 0),
            ] {
                e.mem.set_u32(pixel + offset, word);
            }
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_61c0,
                crate::crt::mem::memset(e, pixel + 0x20, 0u32, 0x2cu32)
            );
            0x010b_3910
        };
        install_copy(e, this, pixel, name);
    });
}

// Typed from 00b90590
pub fn reload_hdr_blur(e: &mut Engine, this: Ptr) {
    reload_pair(
        e,
        this,
        source(0x54, &[0x010b_3768, 0]),
        &[0x010b_0cf4, 0x010b_161c, 0],
        [0x010b_3700, 0x010b_3734],
        [0x010b_3c44, 0x010b_3c4c],
    );
}

// Typed from 00b90720
pub fn reload_hdr_brightpassfilter(e: &mut Engine, this: Ptr) {
    reload_pair(
        e,
        this,
        source(0x50, &[0x010b_3768, 0]),
        &[0x010b_3de4, 0, 0],
        [0x010b_3700, 0x010b_3734],
        [0x010b_3dcc, 0x010b_3dd8],
    );
}

// Typed from 00b908a0
pub fn reload_hdr_downsample16(e: &mut Engine, this: Ptr) {
    reload_pair(
        e,
        this,
        source(0x54, &[0x010b_3768, 0]),
        &[0x010b_0cf4, 0x010b_3f84, 0],
        [0x010b_3700, 0x010b_3734],
        [0x010b_3f6c, 0x010b_3f78],
    );
}

// Typed from 00b90a30
pub fn reload_hdr_downsample9(e: &mut Engine, this: Ptr) {
    reload_pair(
        e,
        this,
        source(0x54, &[0x010b_3768, 0]),
        &[0x010b_0cf4, 0x0106_3ee8, 0],
        [0x010b_3700, 0x010b_3734],
        [0x010b_40fc, 0x010b_4108],
    );
}

// Typed from 00b90bc0
pub fn reload_hdr_downsample4(e: &mut Engine, this: Ptr) {
    reload_pair(
        e,
        this,
        source(0x54, &[0x010b_3768, 0]),
        &[0x010b_0cf4, 0x0106_3f24, 0],
        [0x010b_3700, 0x010b_3734],
        [0x010b_428c, 0x010b_4298],
    );
}

// Typed from 00b90d50
pub fn reload_hdr_lightadapt(e: &mut Engine, this: Ptr) {
    reload_pair(
        e,
        this,
        source(0x54, &[0x010b_3768, 0]),
        &[0x010b_4434, 0x0101_1584, 0],
        [0x010b_3700, 0x010b_3734],
        [0x010b_441c, 0x010b_4428],
    );
}

// Typed from 00b90ee0
pub fn reload_hdr_lumclamp(e: &mut Engine, this: Ptr) {
    reload_pair(
        e,
        this,
        source(0x54, &[0x010b_3768, 0]),
        &[0x010b_45d0, 0x0101_1584, 0],
        [0x010b_3700, 0x010b_3734],
        [0x010b_45b4, 0x010b_45c0],
    );
}

// Typed from 00b91070
pub fn reload_hdr_downsample4_lightadapt(e: &mut Engine, this: Ptr) {
    reload_pair(
        e,
        this,
        source(0x54, &[0x010b_3768, 0]),
        &[0x010b_0cf4, 0x0106_3f24, 0x010b_4770, 0x0101_1584, 0],
        [0x010b_3700, 0x010b_3734],
        [0x010b_4754, 0x010b_4760],
    );
}

// Typed from 00b91210
pub fn reload_hdr_downsample4_lumclamp(e: &mut Engine, this: Ptr) {
    reload_pair(
        e,
        this,
        source(0x54, &[0x010b_3768, 0]),
        &[0x010b_0cf4, 0x0106_3f24, 0x010b_45d0, 0x0101_1584, 0],
        [0x010b_3700, 0x010b_3734],
        [0x010b_48f4, 0x010b_4904],
    );
}

// Typed from 00b913b0
pub fn reload_hdr_downsample16_lightadapt(e: &mut Engine, this: Ptr) {
    reload_pair(
        e,
        this,
        source(0x54, &[0x010b_3768, 0]),
        &[0x010b_0cf4, 0x010b_3f84, 0x010b_4770, 0x0101_1584, 0],
        [0x010b_3700, 0x010b_3734],
        [0x010b_4a8c, 0x010b_4a9c],
    );
}

// Typed from 00b91550
pub fn reload_hdr_downsample16_lumclamp(e: &mut Engine, this: Ptr) {
    reload_pair(
        e,
        this,
        source(0x54, &[0x010b_3768, 0]),
        &[0x010b_0cf4, 0x010b_3f84, 0x010b_45d0, 0x0101_1584, 0],
        [0x010b_3700, 0x010b_3734],
        [0x010b_4c24, 0x010b_4c34],
    );
}

// Typed from 00b916f0
pub fn reload_interface_scanlines_blend(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0]),
            source(0x0, &[0x010b_0130, 0x010b_0124, 0x0101_1584]),
        ],
        0x010b_4dbc,
        0x010a_93ec,
        Some(0x010a_93cc),
        false,
    );
}

// Typed from 00b91830
pub fn reload_map(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0, 0]),
            source(0x0, &[0x010b_4f40, 0, 0]),
        ],
        0x010b_4f3c,
        0x010a_93ec,
        Some(0x010a_93cc),
        false,
    );
}

// Typed from 00b91970
pub fn reload_menubg(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_50fc, 0, 0]),
            source(0x0, &[0x010b_50dc, 0, 0]),
        ],
        0x010b_50d4,
        0x010a_93e4,
        Some(0x010a_93cc),
        false,
    );
}

// Typed from 00b91ab0
pub fn reload_interface_menuunpack(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0]),
            source(0x0, &[0x010b_0820, 0]),
        ],
        0x010b_5294,
        0x010a_93ec,
        None,
        false,
    );
}

// Typed from 00b91bf0
pub fn reload_motion_blur(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0x010b_09d4, 0x0101_1584, 0, 0]),
            source(
                0x0,
                &[
                    0x010b_543c,
                    0x010b_5430,
                    0x010b_5428,
                    0x010b_541c,
                    0x0101_1584,
                    0,
                ],
            ),
        ],
        0x010b_5414,
        0x010a_93ec,
        Some(0x010a_93cc),
        false,
    );
}

// Typed from 00b91d60
pub fn reload_noise_scroll_and_blend(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0, 0]),
            source(0x0, &[0x010b_55fc, 0x010b_55e8, 0, 0, 0]),
        ],
        0x010b_55d4,
        0x010a_93ec,
        None,
        false,
    );
}

// Typed from 00b91eb0
pub fn reload_noise_normalmap(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0, 0]),
            source(0x0, &[0x010b_55fc, 0x010b_57a4, 0, 0, 0]),
        ],
        0x010b_5794,
        0x010a_93ec,
        None,
        false,
    );
}

// Typed from 00b921f0
pub fn reload_refraction(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x0, &[0x010b_0158, 0x010b_09d4, 0x0101_1584, 0, 0]),
            source(0x4c, &[0x010b_592c, 0, 0]),
        ],
        0x010b_5924,
        0x010a_93ec,
        Some(0x010a_93cc),
        false,
    );
}

// Typed from 00b92390
pub fn reload_texture_mask(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_5ad4, 0x010b_33c4, 0x0101_1584, 0]),
            source(0x0, &[0x010b_0820, 0x010b_33c4, 0x0101_1584, 0]),
        ],
        0x010b_5acc,
        0x010a_93ec,
        None,
        false,
    );
}

// Typed from 00b925b0
pub fn reload_interface_vats_scan(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0]),
            source(0x0, &[0x010b_5c70, 0]),
        ],
        0x010b_5c64,
        0x010a_93ec,
        Some(0x010a_93cc),
        true,
    );
}

// Typed from 00b92700
pub fn reload_water_displacement_clear_simulation(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_5e64, 0]),
            source(0x0, &[0x010b_5e44, 0x010b_5e30, 0, 0]),
        ],
        0x010b_5e0c,
        0x010a_93ec,
        None,
        false,
    );
}

// Typed from 00b92850
pub fn reload_water_displacement_tex_offset(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_5e64, 0]),
            source(0x0, &[0x010b_5e44, 0x010b_6018, 0, 0]),
        ],
        0x010b_5ffc,
        0x010a_93ec,
        None,
        false,
    );
}

// Typed from 00b929a0
pub fn reload_water_displacement_wading_ripple(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_5e64, 0x010b_61bc, 0, 0]),
            source(0x0, &[0x010b_5e44, 0x010b_61bc, 0, 0]),
        ],
        0x010b_619c,
        0x010a_93ec,
        None,
        false,
    );
}

// Typed from 00b92af0
pub fn reload_water_displacement_rain_ripple(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_5e64, 0x010b_6360, 0, 0]),
            source(0x0, &[0x010b_5e44, 0x010b_6360, 0, 0]),
        ],
        0x010b_6344,
        0x010a_93ec,
        None,
        false,
    );
}

// Typed from 00b92c40
pub fn reload_water_displacement_wading_heightmap(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_5e64, 0x010b_6510, 0, 0]),
            source(0x0, &[0x010b_5e44, 0x010b_6510, 0, 0]),
        ],
        0x010b_64ec,
        0x010a_93ec,
        None,
        false,
    );
}

// Typed from 00b92e00
pub fn reload_water_displacement_rain_heightmap(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_5e64, 0]),
            source(0x0, &[0x010b_5e44, 0x010b_66bc, 0, 0]),
        ],
        0x010b_669c,
        0x010a_93ec,
        None,
        false,
    );
}

// Typed from 00b92f50
pub fn reload_water_displacement_blend_heightmaps(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_5e64, 0]),
            source(0x0, &[0x010b_5e44, 0x010b_6868, 0, 0]),
        ],
        0x010b_6844,
        0x010a_93ec,
        None,
        false,
    );
}

// Typed from 00b930a0
pub fn reload_water_displacement_smooth_heightmap(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_5e64, 0x010b_6a0c, 0, 0]),
            source(0x0, &[0x010b_5e44, 0x010b_6a0c, 0, 0]),
        ],
        0x010b_69f4,
        0x010a_93ec,
        None,
        false,
    );
}

// Typed from 00b931f0
pub fn reload_water_displacement_normals(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_5e64, 0]),
            source(0x0, &[0x010b_5e44, 0x010b_6bb0, 0, 0]),
        ],
        0x010b_6b94,
        0x010a_93ec,
        None,
        false,
    );
}

// Typed from 00b93340
pub fn reload_water_fft_water_spectrum(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0, 0]),
            source(0x0, &[0x010b_6d50, 0x010b_6d40, 0, 0, 0]),
        ],
        0x010b_6d2c,
        0x010a_93ec,
        None,
        false,
    );
}

// Typed from 00b93670
pub fn reload_water_fft_horizontal_butterfly(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0, 0]),
            source(0x0, &[0x010b_6d50, 0x010b_6efc, 0, 0, 0]),
        ],
        0x010b_6ee4,
        0x010a_93ec,
        None,
        false,
    );
}

// Typed from 00b939c0
pub fn reload_water_fft_vertical_butterfly(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0, 0]),
            source(0x0, &[0x010b_6d50, 0x010b_70a4, 0, 0, 0]),
        ],
        0x010b_708c,
        0x010a_93ec,
        None,
        false,
    );
}

// Typed from 00b93b10
pub fn reload_water_fft_horizontal_scramble(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0, 0]),
            source(0x0, &[0x010b_6d50, 0x010b_7244, 0, 0, 0]),
        ],
        0x010b_722c,
        0x010a_93ec,
        None,
        false,
    );
}

// Typed from 00b93c60
pub fn reload_water_fft_vertical_scramble(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0, 0]),
            source(0x0, &[0x010b_6d50, 0x010b_73e0, 0, 0, 0]),
        ],
        0x010b_73cc,
        0x010a_93ec,
        None,
        false,
    );
}

// Typed from 00b93db0
pub fn reload_water_fft_normals(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0, 0]),
            source(0x0, &[0x010b_6d50, 0x010b_6bb0, 0, 0, 0]),
        ],
        0x010b_756c,
        0x010a_93ec,
        None,
        false,
    );
}

// Typed from 00b93f00
pub fn reload_water_fft_filter(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0, 0]),
            source(0x0, &[0x010b_6d50, 0x010b_76f8, 0, 0, 0]),
        ],
        0x010b_76ec,
        0x010a_93ec,
        None,
        false,
    );
}

// Typed from 00b94050
pub fn reload_water_fft_display_normals(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0, 0]),
            source(0x0, &[0x010b_6d50, 0x010b_7888, 0, 0, 0]),
        ],
        0x010b_7874,
        0x010a_93ec,
        None,
        false,
    );
}

// Typed from 00b941a0
pub fn reload_water_fft_display_highw(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0, 0]),
            source(0x0, &[0x010b_6d50, 0x010b_7a1c, 0, 0, 0]),
        ],
        0x010b_7a0c,
        0x010a_93ec,
        None,
        false,
    );
}

// Typed from 00b942f0
pub fn reload_water_fft_display_amplitude(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0, 0]),
            source(0x0, &[0x010b_6d50, 0x010b_7bb8, 0, 0, 0]),
        ],
        0x010b_7ba4,
        0x010a_93ec,
        None,
        false,
    );
}

// Typed from 00b94440
pub fn reload_water_fft_display_water_height(e: &mut Engine, this: Ptr) {
    reload(
        e,
        this,
        [
            source(0x4c, &[0x010b_0158, 0, 0]),
            source(0x0, &[0x010b_6d50, 0x010b_7d5c, 0, 0, 0]),
        ],
        0x010b_7d44,
        0x010a_93ec,
        None,
        false,
    );
}

// Typed from 00b8d460
pub fn set_blend(e: &mut Engine, this: Ptr) {
    set_states(e, this, BLEND);
}

// Typed from 00b92d20
pub fn set_optional_blend(e: &mut Engine, this: Ptr) {
    if e.global::<u8>(0x011a_d832) != 0 {
        set_states(e, this, BLEND);
    }
}

// Typed from 00b8bfe0
pub fn sunbeam_states(e: &mut Engine, this: Ptr) {
    set_states(e, this, &[(0x34, 1), (0x38, 7), (0x39, 0x80), (0x37, 1)]);
}

// Typed from 00b8f160
pub fn copy_states(e: &mut Engine, this: Ptr) {
    set_states(e, this, &[(0xa8, 0), (0xbe, 0xf)]);
}

// Typed from 00b8f2f0
pub fn stencil_states(e: &mut Engine, this: Ptr) {
    set_states(e, this, &[(0x34, 1), (0x38, 4)]);
    let pass = e.mem.u32(this.addr() + 0x5c);
    let value = e.global::<u32>(0x011a_e680);
    pass_render_state(e, pass, 0x39, value);
}

// Typed from 00b8f4b0
pub fn stencil_no_depth_states(e: &mut Engine, this: Ptr) {
    set_states(e, this, &[(0xe, 0), (0x34, 1), (0x38, 3)]);
}

// Typed from 00b91f90
pub fn create_shared_pass(e: &mut Engine, this: Ptr) -> u8 {
    stages(e, this, PassSetup::Keep)
}

// Typed from 00b93420
pub fn create_pass(e: &mut Engine, this: Ptr) -> u8 {
    stages(e, this, PassSetup::Normal)
}

// Typed from 00b93750
pub fn create_fft_pass(e: &mut Engine, this: Ptr) -> u8 {
    stages(e, this, PassSetup::SeparateLast)
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00b8_bdb0, reload_interface_vats_scanlines_blend(Ptr)),
        entry!(0x00b8_bf10, reload_sunbeams(Ptr)),
        entry!(0x00b8_c0e0, reload_tv(Ptr)),
        entry!(0x00b8_d3a0, reload_volumetric_fog(Ptr)),
        entry!(0x00b8_d620, reload_alphamult(Ptr)),
        entry!(0x00b8_d770, reload_blend(Ptr)),
        entry!(0x00b8_d8c0, reload_blur(Ptr)),
        entry!(0x00b8_da00, reload_blur3(Ptr)),
        entry!(0x00b8_db50, reload_blur5(Ptr)),
        entry!(0x00b8_dca0, reload_blur7(Ptr)),
        entry!(0x00b8_ddf0, reload_blur9(Ptr)),
        entry!(0x00b8_df40, reload_blur11(Ptr)),
        entry!(0x00b8_e090, reload_blur13(Ptr)),
        entry!(0x00b8_e1e0, reload_blur15(Ptr)),
        entry!(0x00b8_e330, reload_brightpass_blur3(Ptr)),
        entry!(0x00b8_e4d0, reload_brightpass_blur5(Ptr)),
        entry!(0x00b8_e670, reload_brightpass_blur7(Ptr)),
        entry!(0x00b8_e810, reload_brightpass_blur9(Ptr)),
        entry!(0x00b8_e9b0, reload_brightpass_blur11(Ptr)),
        entry!(0x00b8_eb50, reload_brightpass_blur13(Ptr)),
        entry!(0x00b8_ecf0, reload_brightpass_blur15(Ptr)),
        entry!(0x00b8_ee90, reload_cinematic(Ptr)),
        entry!(0x00b8_f080, reload_copy_render_target1(Ptr)),
        entry!(0x00b8_f220, reload_stencilcopy(Ptr)),
        entry!(0x00b8_f3d0, reload_stencilcopy_notex_nodepth(Ptr)),
        entry!(0x00b8_f590, reload_null(Ptr)),
        entry!(0x00b8_f710, reload_copy(Ptr)),
        entry!(0x00b8_f850, reload_depth_of_field(Ptr)),
        entry!(0x00b8_f9a0, reload_radial_blur(Ptr)),
        entry!(0x00b8_faf0, reload_radial_blur_med(Ptr)),
        entry!(0x00b8_fc50, reload_radial_blur_high(Ptr)),
        entry!(0x00b8_fdb0, reload_depth_of_field_mask(Ptr)),
        entry!(0x00b8_ff10, reload_doublevis(Ptr)),
        entry!(0x00b9_0060, reload_hdr_blendinshader(Ptr)),
        entry!(0x00b9_0200, reload_hdr_blendinshader_cinematic(Ptr)),
        entry!(
            0x00b9_03a0,
            reload_hdr_blendinshader_cinematic_alphamask(Ptr)
        ),
        entry!(0x00b9_0590, reload_hdr_blur(Ptr)),
        entry!(0x00b9_0720, reload_hdr_brightpassfilter(Ptr)),
        entry!(0x00b9_08a0, reload_hdr_downsample16(Ptr)),
        entry!(0x00b9_0a30, reload_hdr_downsample9(Ptr)),
        entry!(0x00b9_0bc0, reload_hdr_downsample4(Ptr)),
        entry!(0x00b9_0d50, reload_hdr_lightadapt(Ptr)),
        entry!(0x00b9_0ee0, reload_hdr_lumclamp(Ptr)),
        entry!(0x00b9_1070, reload_hdr_downsample4_lightadapt(Ptr)),
        entry!(0x00b9_1210, reload_hdr_downsample4_lumclamp(Ptr)),
        entry!(0x00b9_13b0, reload_hdr_downsample16_lightadapt(Ptr)),
        entry!(0x00b9_1550, reload_hdr_downsample16_lumclamp(Ptr)),
        entry!(0x00b9_16f0, reload_interface_scanlines_blend(Ptr)),
        entry!(0x00b9_1830, reload_map(Ptr)),
        entry!(0x00b9_1970, reload_menubg(Ptr)),
        entry!(0x00b9_1ab0, reload_interface_menuunpack(Ptr)),
        entry!(0x00b9_1bf0, reload_motion_blur(Ptr)),
        entry!(0x00b9_1d60, reload_noise_scroll_and_blend(Ptr)),
        entry!(0x00b9_1eb0, reload_noise_normalmap(Ptr)),
        entry!(0x00b9_21f0, reload_refraction(Ptr)),
        entry!(0x00b9_2390, reload_texture_mask(Ptr)),
        entry!(0x00b9_25b0, reload_interface_vats_scan(Ptr)),
        entry!(0x00b9_2700, reload_water_displacement_clear_simulation(Ptr)),
        entry!(0x00b9_2850, reload_water_displacement_tex_offset(Ptr)),
        entry!(0x00b9_29a0, reload_water_displacement_wading_ripple(Ptr)),
        entry!(0x00b9_2af0, reload_water_displacement_rain_ripple(Ptr)),
        entry!(0x00b9_2c40, reload_water_displacement_wading_heightmap(Ptr)),
        entry!(0x00b9_2e00, reload_water_displacement_rain_heightmap(Ptr)),
        entry!(0x00b9_2f50, reload_water_displacement_blend_heightmaps(Ptr)),
        entry!(0x00b9_30a0, reload_water_displacement_smooth_heightmap(Ptr)),
        entry!(0x00b9_31f0, reload_water_displacement_normals(Ptr)),
        entry!(0x00b9_3340, reload_water_fft_water_spectrum(Ptr)),
        entry!(0x00b9_3670, reload_water_fft_horizontal_butterfly(Ptr)),
        entry!(0x00b9_39c0, reload_water_fft_vertical_butterfly(Ptr)),
        entry!(0x00b9_3b10, reload_water_fft_horizontal_scramble(Ptr)),
        entry!(0x00b9_3c60, reload_water_fft_vertical_scramble(Ptr)),
        entry!(0x00b9_3db0, reload_water_fft_normals(Ptr)),
        entry!(0x00b9_3f00, reload_water_fft_filter(Ptr)),
        entry!(0x00b9_4050, reload_water_fft_display_normals(Ptr)),
        entry!(0x00b9_41a0, reload_water_fft_display_highw(Ptr)),
        entry!(0x00b9_42f0, reload_water_fft_display_amplitude(Ptr)),
        entry!(0x00b9_4440, reload_water_fft_display_water_height(Ptr)),
        entry!(0x00b8_d460, set_blend(Ptr)),
        entry!(0x00b9_2d20, set_optional_blend(Ptr)),
        entry!(0x00b8_bfe0, sunbeam_states(Ptr)),
        entry!(0x00b8_f160, copy_states(Ptr)),
        entry!(0x00b8_f2f0, stencil_states(Ptr)),
        entry!(0x00b8_f4b0, stencil_no_depth_states(Ptr)),
        entry!(0x00b9_1f90,create_shared_pass(Ptr) -> u8),
        entry!(0x00b9_3420,create_pass(Ptr) -> u8),
        entry!(0x00b9_3750,create_fft_pass(Ptr) -> u8),
    ]
}
