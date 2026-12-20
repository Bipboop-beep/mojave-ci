//! BSShader: debug passes.
use super::FAMILY;
use engine_core::prelude::*;

const RENDERER_011F9508: u32 = 0x011f_9508;

const DEBUG_SHADER_VTABLE_010BBD08: u32 = 0x010b_bd08;

const POINTER_CONSTRUCT_006694E0: u32 = 0x0066_94e0;

const POINTER_DESTRUCT_0045CEC0: u32 = 0x0045_cec0;

const VERTEX_SOURCE_010BBCE8: u32 = 0x010b_bce8;

const PIXEL_SOURCE_010B0820: u32 = 0x010b_0820;

const MACRO_CHANNELMASK_010BBCC4: u32 = 0x010b_bcc4;

const EMPTY_STRING_01011584: u32 = 0x0101_1584;

const OUTPUT_VSO_010BBCDC: u32 = 0x010b_bcdc;

const OUTPUT_PSO_010BBCD0: u32 = 0x010b_bcd0;

const OUTPUT_PSO_010BBCB8: u32 = 0x010b_bcb8;

const PROFILE_VS_1_1_010A93EC: u32 = 0x010a_93ec;

const VERTEX_BLOCK: ShaderSource = ShaderSource {
    offset: 0xa8,
    words: &[VERTEX_SOURCE_010BBCE8, 0, 0],
    cleared: 0x40,
};

const PIXEL_BLOCK: ShaderSource = ShaderSource {
    offset: 0x5c,
    words: &[PIXEL_SOURCE_010B0820, 0, 0],
    cleared: 0x40,
};

const MASKED_PIXEL_BLOCK: ShaderSource = ShaderSource {
    offset: 0x10,
    words: &[
        PIXEL_SOURCE_010B0820,
        MACRO_CHANNELMASK_010BBCC4,
        EMPTY_STRING_01011584,
        0,
    ],
    cleared: 0x3c,
};

const LOAD_SHADERS_BUFFERS: ShaderBuffers = ShaderBuffers {
    name: 0xf4,
    path: 0x1f8,
};

const RENDERER_OBJECT_011F4748: u32 = 0x011f_4748;

const TWO_POWER_32_01099378: u32 = 0x0109_9378;

const RECT_LEFT_010181BC: u32 = 0x0101_81bc;

const RECT_OFFSET_0103C7C8: u32 = 0x0103_c7c8;

const COLUMN_STEP_01011588: u32 = 0x0101_1588;

const ROW_STEP_01011598: u32 = 0x0101_1598;

const WIDTH_SCALE_0106B168: u32 = 0x0106_b168;

const HEIGHT_SCALE_010760F0: u32 = 0x0107_60f0;

const ONE_BITS: u32 = 0x3f80_0000;

const CALL_00BE0870: u32 = 0x00be_0870;

const RECT_LEFT_01012054: u32 = 0x0101_2054;

const RECT_WIDTH_010162C0: u32 = 0x0101_62c0;

const RECT_HEIGHT_0104A494: u32 = 0x0104_a494;

const CHANNEL_MASK_010BBE44: u32 = 0x010b_be44;

const CHANNEL_MASK_011AE620: u32 = 0x011a_e620;

const CURRENT_PASS_0126F74C: u32 = 0x0126_f74c;

const TEXTURE_INDEX_01202338: u32 = 0x0120_2338;

const RTTI_011F444C: u32 = 0x011f_444c;

const RTTI_011F4AC4: u32 = 0x011f_4ac4;
const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const DESTRUCT_00B66F20: u32 = 0x00b6_6f20;

use super::shader_inline::{compile_source, set_up_sources, ShaderBuffers, ShaderSource};

use super::shader_inline::ShaderCompile;

const CONSTANT_EMPTY_NAME_01011584: u32 = 0x0101_1584;

fn unsigned_load(e: &Engine, value: u32) -> f64 {
    let loaded = f64::from(value.cast_signed());
    if (value.cast_signed()) < 0 {
        x87_add(loaded, x87_m32(e.global::<u32>(TWO_POWER_32_01099378)))
    } else {
        loaded
    }
}

fn fitted(ratio: f64) -> (u32, u32) {
    let ratio_bits = x87_store32(ratio);
    let ratio_f = x87_load32(ratio_bits);

    let first = if 1.0 > ratio_f { ONE_BITS } else { ratio_bits };
    let scaled = x87_store32(x87_div(ratio, x87_load32(first)));

    let second = if ratio_f < 1.0 { ONE_BITS } else { ratio_bits };
    (scaled, second)
}

fn has_rtti(e: &mut Engine, texture: u32, rtti: u32) -> bool {
    let mut at = e.vcall(texture, 8, &args![]).u32();
    while at != 0 {
        if at == rtti {
            return true;
        }
        at = e.mem.u32(at + 4);
    }
    false
}
// Typed from 00bd16f0
pub fn load(e: &mut Engine, this: Ptr) {
    let pixel_profile = typed_call!(FAMILY, 0x00b4_f380, crate::shader::manager::pixel_profile(e, crate::word_as(1u32)); words 1u32);
    let steps = [
        (
            VERTEX_BLOCK,
            ShaderCompile {
                source: 0xa8,
                output: OUTPUT_VSO_010BBCDC,
                profile: PROFILE_VS_1_1_010A93EC,
                pixel: false,
                slot: 0xb0,
            },
        ),
        (
            PIXEL_BLOCK,
            ShaderCompile {
                source: 0x5c,
                output: OUTPUT_PSO_010BBCD0,
                profile: pixel_profile,
                pixel: true,
                slot: 0xb4,
            },
        ),
        (
            MASKED_PIXEL_BLOCK,
            ShaderCompile {
                source: 0x10,
                output: OUTPUT_PSO_010BBCB8,
                profile: pixel_profile,
                pixel: true,
                slot: 0xb8,
            },
        ),
    ];
    e.with_stack(0x300, |e, frame| {
        for (block, step) in steps {
            set_up_sources(e, frame.addr(), &[block]);
            let shader = compile_source(
                e,
                this.addr(),
                frame.addr(),
                &LOAD_SHADERS_BUFFERS,
                frame.addr() + step.source,
                step.output,
                None,
                step.profile,
                step.pixel,
            );
            super::bs_shader::assign_pointer(e, this.addr() + step.slot, shader);
        }
    });
}

// Typed from 00bd1940
pub fn reload(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x00bd_16f0, load(e, this));
}

// Typed from 00bd1950
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_2200,
        crate::shader::shader_base::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, DEBUG_SHADER_VTABLE_010BBD08);
    e.call(
        VECTOR_CONSTRUCT,
        &args![
            base + 0x6c,
            4u32,
            0x10u32,
            POINTER_CONSTRUCT_006694E0,
            POINTER_DESTRUCT_0045CEC0
        ],
    );
    e.mem.set_u32(base + 0xac, 0);
    e.mem.set_u32(base + 0xb0, 0);
    super::render_targets::construct_pointer_array(e, base + 0xb4, 2, DESTRUCT_00B66F20);
    e.mem.set_u32(base + 0x68, 10);
    super::bs_shader::clear_pointer(e, base + 0xb0);
    for index in 0..2u32 {
        super::bs_shader::clear_pointer(e, base + 0xb4 + 4 * index);
    }
    super::bs_shader::clear_pointer(e, base + 0xac);
    for index in 0..0x10u32 {
        super::bs_shader::clear_pointer(e, base + 0x6c + 4 * index);
    }
    e.mem.set_u8(base + 0x24, 1);
    this
}

// Typed from 00bd1ab0
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, DEBUG_SHADER_VTABLE_010BBD08);
    super::bs_shader::clear_pointer(e, base + 0xb0);
    for index in 0..2u32 {
        super::bs_shader::clear_pointer(e, base + 0xb4 + 4 * index);
    }
    super::bs_shader::clear_pointer(e, base + 0xac);
    for index in 0..0x10u32 {
        super::bs_shader::clear_pointer(e, base + 0x6c + 4 * index);
    }
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base + 0xb4),
            4,
            crate::word_as(2u32),
            crate::word_as(DESTRUCT_00B66F20)
        )
    );
    for offset in [0xb0u32, 0xac] {
        let held = e.mem.u32(base + offset);
        if held != 0 {
            super::bs_shader::release_reference(e, held);
        }
    }
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base + 0x6c),
            4,
            crate::word_as(0x10u32),
            crate::word_as(POINTER_DESTRUCT_0045CEC0)
        )
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_0f10,
        crate::shader::shader_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00bd1c50
pub fn bind_texture(
    e: &mut Engine,
    this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
) -> u32 {
    let base = this.addr();
    e.vcall(base, 0xec, &args![]);
    let pass = e.mem.u32(base + 0x5c);
    let stage = e.mem.u32(e.mem.u32(pass + 0x24));
    let selected = e.mem.u32(base + 0xbc);
    let texture = e.mem.u32(
        base.wrapping_add(selected.wrapping_mul(4))
            .wrapping_add(0x6c),
    );
    e.mem.set_u32(stage + 8, texture);
    let pass = e.mem.u32(base + 0x5c);
    let index = e.global::<u32>(TEXTURE_INDEX_01202338);
    let new = e
        .mem
        .u32(base.wrapping_add(index.wrapping_mul(4)).wrapping_add(0xb4));
    let old = e.mem.u32(pass + 0x44);
    if old != new {
        if old != 0 {
            let left = e.call(IMPORT_INTERLOCKED_DECREMENT, &args![old + 4]).u32();
            if left == 0 {
                e.vcall(old, 4, &args![]);
            }
        }
        e.mem.set_u32(pass + 0x44, new);
        if new != 0 {
            e.call(IMPORT_INTERLOCKED_INCREMENT, &args![new + 4]);
        }
    }
    let pass = e.mem.u32(base + 0x5c);
    e.set_global(CURRENT_PASS_0126F74C, pass);
    0
}

// Typed from 00bd1cf0
pub fn select_target(e: &mut Engine, this: Ptr, target: Ptr) {
    let this = this.addr();
    let target = target.addr();
    let (width, height) = if target != 0 {
        let maps = e.mem.u32(target + 0x30);
        let width = if maps != 0 {
            e.vcall(maps, 0x94, &args![]).u32()
        } else {
            0
        };
        let width = x87_store32(unsigned_load(e, width));
        let maps = e.mem.u32(target + 0x30);
        let height = if maps != 0 {
            e.vcall(maps, 0x98, &args![]).u32()
        } else {
            0
        };
        (width, height)
    } else {
        let renderer = e.global::<u32>(RENDERER_OBJECT_011F4748);
        let screen = e.vcall(renderer, 0xc8, &args![]).u32();
        let width = e.vcall(screen, 0x8c, &args![0u32]).u32();
        let width = x87_store32(unsigned_load(e, width));
        let renderer = e.global::<u32>(RENDERER_OBJECT_011F4748);
        let screen = e.vcall(renderer, 0xc8, &args![]).u32();
        let height = e.vcall(screen, 0x90, &args![0u32]).u32();
        (width, height)
    };
    let height = x87_store32(unsigned_load(e, height));
    let ratio = x87_div(x87_load32(height), x87_m32(width));
    let (scaled, second) = fitted(ratio);
    let inverse = x87_store32(x87_div(1.0, x87_m32(second)));
    e.with_stack(0x10, |e, rectangle| {
        let rectangle = rectangle.addr();
        let left = x87_quiet_bits(e.global::<u32>(RECT_LEFT_010181BC));
        e.mem.set_u32(rectangle, left);
        e.mem.set_u32(rectangle + 4, x87_quiet_bits(scaled));
        let offset = f64::from_bits(e.global::<u64>(RECT_OFFSET_0103C7C8));
        let bottom = x87_store32(x87_sub(x87_load32(inverse), offset));
        e.mem.set_u32(rectangle + 8, bottom);
        e.mem.set_u32(rectangle + 0xc, 0);
        let screen = e.mem.u32(this + 0xac);
        if screen != 0 {
            e.call(IMPORT_INTERLOCKED_INCREMENT, &args![screen.wrapping_add(4)]);
        }
        e.mem.set_u32(this + 0xbc, 0);
        loop {
            let index = e.mem.u32(this + 0xbc);
            let texture = e.mem.u32(this + 0x6c + 4 * index);
            if texture != 0 {
                let width = e.vcall(texture, 0x94, &args![]).u32();
                let width = x87_store32(unsigned_load(e, width));
                let index = e.mem.u32(this + 0xbc);
                let texture = e.mem.u32(this + 0x6c + 4 * index);
                let height = e.vcall(texture, 0x98, &args![]).u32();
                let height = x87_store32(unsigned_load(e, height));
                let ratio = x87_div(x87_load32(width), x87_m32(height));
                let (scaled, second) = fitted(ratio);

                let inverse = x87_store32(x87_div(1.0, x87_load32(second)));
                let index = e.mem.u32(this + 0xbc);
                let row = x87_store32(unsigned_load(e, index >> 2));
                let column = x87_store32(unsigned_load(e, index & 3));
                let data = e.mem.u32(screen + 0xb8);
                let step = f64::from_bits(e.global::<u64>(COLUMN_STEP_01011588));

                let x = x87_store32(x87_sub(x87_mul(x87_load32(column), step), 1.0));
                let step = f64::from_bits(e.global::<u64>(ROW_STEP_01011598));
                let y = x87_store32(x87_add(1.0, x87_mul(x87_load32(row), step)));
                let factor = f64::from_bits(e.global::<u64>(WIDTH_SCALE_0106B168));
                let w = x87_store32(x87_mul(x87_load32(scaled), factor));
                let factor = f64::from_bits(e.global::<u64>(HEIGHT_SCALE_010760F0));
                let h = x87_store32(x87_mul(x87_load32(inverse), factor));
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a8_8020,
                    crate::nimain::screen_elements_data::set_rectangle(
                        e,
                        crate::word_as(data),
                        crate::word_as(0u32),
                        crate::word_as(x87_quiet_bits(x)),
                        crate::word_as(x87_quiet_bits(y)),
                        crate::word_as(x87_quiet_bits(w)),
                        crate::word_as(x87_quiet_bits(h))
                    )
                );
                let data = e.mem.u32(screen + 0xb8);
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a8_7900,
                    crate::nimain::screen_elements_data::update_bound(e, crate::word_as(data))
                );
                e.mem.set_u32(screen + 0xc0, this);
                e.vcall(this, 0x50, &args![screen]);
                let renderer = e.global::<u32>(RENDERER_OBJECT_011F4748);
                let mode = e.mem.u32(renderer + 0x200);
                let renderer = if (mode == 1 || mode == 2) && e.mem.u8(renderer + 0x208) == 1 {
                    e.vcall(renderer, 0x190, &args![rectangle]);
                    e.global::<u32>(RENDERER_OBJECT_011F4748)
                } else {
                    renderer
                };
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a8_7790,
                    crate::nimain::screen_elements::draw(
                        e,
                        crate::word_as(screen),
                        crate::word_as(renderer)
                    )
                );
                let index = e.mem.u32(this + 0xbc);
                super::bs_shader::clear_pointer(e, this + 0x6c + 4 * index);
                e.mem.set_u32(screen + 0xc0, 0);
            }
            let next = e.mem.u32(this + 0xbc).wrapping_add(1);
            e.mem.set_u32(this + 0xbc, next);
            if next >= 0x10 {
                break;
            }
        }
        if screen != 0 {
            super::bs_shader::release_reference(e, screen);
        }
    });
}

// Typed from 00bd20e0
pub fn load_passes(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    let slot = base + 0x5c;
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e8_04d0,
        crate::shader::decal_passes::new_pass(e, crate::word_as(slot))
    );
    e.with_stack(4, |e, local| {
        let local = local.addr();
        typed_call!(
            FAMILY,
            0x00e7_edf0,
            crate::shader::d3d_shader_declaration::create_new_stage(e, crate::word_as(local))
        );
        let stage = e.mem.u32(local);
        engine_core::typed_call!(crate::shader::FAMILY, 0x00be_0cf0, crate::shader::shader_base::setup_stage(e, crate::word_as(stage), 0, 3, 2, crate::word_as(1u32)); words stage, 0u32, 3u32, 2u32, 1u32);
        let stage = e.mem.u32(local);
        typed_call!(
            FAMILY,
            0x00e7_def0,
            crate::shader::state::set_filter_mode(e, crate::word_as(stage), 0)
        );
        let pass = e.mem.u32(slot);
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
        let pass = e.mem.u32(slot);
        let vertex = e.mem.u32(base + 0xb0);
        super::bs_shader::assign_pointer(e, pass + 0x5c, vertex);
        let pass = e.mem.u32(slot);
        let pixel = e.mem.u32(base + 0xb4);
        super::bs_shader::assign_pointer(e, pass + 0x44, pixel);
        for (state, value) in [(7u32, 0u32), (0xe, 0), (0x1b, 0)] {
            let pass = e.mem.u32(slot);
            super::bs_shader::pass_render_state(e, pass, state, value);
        }
        let pass = e.mem.u32(slot);
        super::bs_shader::pass_render_state(e, pass, 0x13, 2);
        super::bs_shader::pass_render_state(e, pass, 0x14, 2);
        let pass = e.mem.u32(slot);
        super::bs_shader::pass_render_state(e, pass, 0xa8, 0xf);
        let stage = e.mem.u32(local);
        super::bs_shader::stage_release(e, stage);
    });
    true
}

// Typed from 00bd22c0
pub fn set_texture(e: &mut Engine, this: Ptr, texture: Ptr) {
    let base = this.addr();
    let Some(slot) = (0..0x10u32).find(|index| e.mem.u32(base + 0x6c + 4 * index) == 0) else {
        return;
    };
    let texture = texture.addr();
    if texture == 0 {
        return;
    }
    if !has_rtti(e, texture, RTTI_011F444C) && !has_rtti(e, texture, RTTI_011F4AC4) {
        return;
    }
    let at = base + 0x6c + 4 * slot;
    let old = e.mem.u32(at);
    if old == texture {
        return;
    }
    if old != 0 {
        let left = e.call(IMPORT_INTERLOCKED_DECREMENT, &args![old + 4]).u32();
        if left == 0 {
            e.vcall(old, 4, &args![]);
        }
    }
    e.mem.set_u32(at, texture);
    e.call(IMPORT_INTERLOCKED_INCREMENT, &args![texture + 4]);
}

// Typed from 00bd23f0
pub fn create(e: &mut Engine) -> Ptr {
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
    for entry in [[0u32, 0, 0, 2, 0], [1, 7, 5, 1, 0]] {
        e.vcall(declaration, 0x8c, &entry);
    }
    e.vcall(declaration, 0xb4, &args![]);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xc0)
    );
    let shader = if block != 0 {
        typed_call!(
            FAMILY,
            0x00bd_1950,
            crate::shader::debug_passes::construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    e.vcall(shader, 0x4c, &args![]);
    typed_call!(
        FAMILY,
        0x00bd_16f0,
        crate::shader::debug_passes::load(e, crate::word_as(shader))
    );
    typed_call!(
        FAMILY,
        0x00bd_20e0,
        crate::shader::debug_passes::load_passes(e, crate::word_as(shader))
    );
    e.vcall(shader, 0xc0, &args![declaration]);
    Ptr::new(shader)
}

// Typed from 00bd24c0
pub fn initialize(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    let result = e.call(CALL_00BE0870, &args![base]).bool();
    e.with_stack(0xc, |e, record| {
        let record = record.addr();
        e.mem.set_u32(record, 0);
        for offset in 4..9u32 {
            e.mem.set_u8(record + offset, 0);
        }
        let block = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, 0xc4));
        let elements = if block == 0 {
            0
        } else {
            let data_block = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, 0x70));
            let data = if data_block != 0 {
                typed_call!(crate::nimain::FAMILY, 0x00a8_81e0, crate::nimain::screen_elements_data::construct(e, crate::word_as(data_block), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(1u32), crate::word_as(1u32), crate::word_as(1u32), crate::word_as(4u32), crate::word_as(1u32), crate::word_as(2u32), crate::word_as(1u32)); words data_block, 0u32, 0u32, 1u32, 1u32, 1u32, 4u32, 1u32, 2u32, 1u32).addr()
            } else {
                0
            };
            typed_call!(crate::nimain::FAMILY, 0x00a8_7810, crate::nimain::screen_elements::construct(e, crate::word_as(block), crate::word_as(data))).addr()
        };
        super::bs_shader::assign_pointer(e, base + 0xac, elements);
        let data = e.mem.u32(e.mem.u32(base + 0xac) + 0xb8);
        typed_call!(crate::nimain::FAMILY, 0x00a8_7ae0, crate::nimain::screen_elements_data::insert(e, crate::word_as(data), 4, 0, 0));
        let data = e.mem.u32(e.mem.u32(base + 0xac) + 0xb8);
        let floats = [
            RECT_LEFT_01012054,
            0,
            RECT_WIDTH_010162C0,
            RECT_HEIGHT_0104A494,
        ]
        .map(|at| {
            if at == 0 {
                ONE_BITS
            } else {
                x87_quiet_bits(e.global::<u32>(at))
            }
        });
        typed_call!(crate::nimain::FAMILY, 0x00a8_8020, crate::nimain::screen_elements_data::set_rectangle(e, crate::word_as(data), crate::word_as(0u32), crate::word_as(floats[0]), crate::word_as(floats[1]), crate::word_as(floats[2]), crate::word_as(floats[3])));
        let data = e.mem.u32(e.mem.u32(base + 0xac) + 0xb8);
        typed_call!(crate::nimain::FAMILY, 0x00a8_8130, crate::nimain::screen_elements_data::set_textures(e, crate::word_as(data), crate::word_as(0u32), 0, crate::word_as(0u32), crate::word_as(0u32), crate::word_as(ONE_BITS), crate::word_as(ONE_BITS)));
        let data = e.mem.u32(e.mem.u32(base + 0xac) + 0xb8);
        typed_call!(crate::nimain::FAMILY, 0x00a8_7900, crate::nimain::screen_elements_data::update_bound(e, crate::word_as(data)));
        let elements = e.mem.u32(base + 0xac);
        typed_call!(crate::scene::FAMILY, 0x00a5_a040, crate::scene::properties::update_properties(e, crate::word_as(elements)));
        let elements = e.mem.u32(base + 0xac);
        typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(elements), crate::word_as(record)));
    });
    if e.mem.u32(base + 0x30) == 0 {
        super::property::make_constant_map(e, base, 0x30, 2);
        super::property::add_constant_entry(
            e,
            base,
            0x30,
            [
                CHANNEL_MASK_010BBE44,
                0x1000_0007,
                0,
                5,
                1,
                CONSTANT_EMPTY_NAME_01011584,
                0x10,
                4,
                CHANNEL_MASK_011AE620,
                0,
            ],
        );
    }
    result
}
