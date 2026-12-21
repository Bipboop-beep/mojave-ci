//! PAR2, skin and hair program arrays, declarations and texture stages.
use super::{
    bs_shader::{clear_pass as pass_pointer_clear, release_reference, stage_release},
    shader_inline::{
        compile_source, ni_pointer_assign, ni_pointer_clear, set_up_sources, ShaderBuffers,
        ShaderSource,
    },
    FAMILY,
};
use crate::nimain::helpers::{ni_new, ni_sized_delete};
use engine_core::{args, entry, ptr::Ptr, typed_call, AbiFn, Engine};

const PROGRAM_DELETE: u32 = 0x00b6_6f20;
const PASS_DELETE: u32 = 0x00b7_9930;

fn declarations(e: &mut Engine, entries: u32) -> u32 {
    let renderer = e.global::<u32>(0x011f_9508);
    typed_call!(
        FAMILY,
        0x00e7_6700,
        super::d3d_xenon_decl::xenon_shader_declaration_create(
            e,
            Ptr::new(renderer),
            entries,
            1u32
        )
    )
    .addr()
}

fn fill(e: &mut Engine, declaration: u32, entries: &[[u32; 5]]) {
    for entry in entries {
        e.vcall(declaration, 0x8c, entry);
    }
    e.vcall(declaration, 0xb4, &args![]);
}

fn finish(e: &mut Engine, shader: Ptr, declaration: u32) -> Ptr {
    for slot in [0x4cu32, 0x144, 0x150, 0x11c] {
        e.vcall(shader.addr(), slot, &args![]);
    }
    e.vcall(shader.addr(), 0xc0, &args![declaration]);
    shader
}

fn construct_pointer_array(e: &mut Engine, array: u32, count: u32, destructor: u32) {
    e.call(
        0x00ec_782f,
        &args![array, 4u32, count, 0x00b5_4620u32, destructor],
    );
}
fn destroy_array(e: &mut Engine, array: u32, count: u32, destructor: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            Ptr::new(array),
            4u32,
            count as i32,
            destructor
        )
    );
}

struct NumberedCompile {
    first_file: u32,
    slot: u32,
    format: u32,
    profile: u32,
    pixel: bool,
    path: u32,
    name: u32,
    skip_null: bool,
}
fn compile_numbered(
    e: &mut Engine,
    this: u32,
    frame: u32,
    step: &NumberedCompile,
    indices: std::ops::Range<u32>,
) {
    let buffers = ShaderBuffers {
        path: step.path,
        name: step.name,
    };
    for index in indices {
        let block = frame + step.first_file + 0x4c * index;
        if step.skip_null && e.mem.u32(block) == 0 {
            continue;
        }
        let shader = compile_source(
            e,
            this,
            frame,
            &buffers,
            block,
            step.format,
            Some(index),
            step.profile,
            step.pixel,
        );
        ni_pointer_assign(e, this + step.slot + 4 * index, shader);
    }
}
const SIX_ENTRIES: [[u32; 5]; 6] = [
    [0, 0, 0, 2, 0],
    [1, 3, 3, 2, 0],
    [2, 5, 4, 3, 0],
    [3, 7, 5, 1, 0],
    [4, 0xe, 0xd, 2, 0],
    [5, 0xf, 0xe, 2, 0],
];
const EIGHT_ENTRIES: [[u32; 5]; 8] = [
    [0, 0, 0, 2, 0],
    [1, 1, 1, 3, 0],
    [2, 2, 2, 4, 0],
    [3, 3, 3, 2, 0],
    [4, 5, 4, 3, 0],
    [5, 7, 5, 1, 0],
    [6, 0xe, 0xd, 2, 0],
    [7, 0xf, 0xe, 2, 0],
];
const PARALLAX_VTABLE: u32 = 0x010b_b7a8;
const SKIN_VTABLE: u32 = 0x010b_b980;
const HAIR_VTABLE: u32 = 0x010b_bb50;
const SHADER_LEVEL: u32 = 0x011f_91c0;
const HAIR_STAGES: [(u32, [u32; 3]); 5] = [
    (0, [1, 2, 1]),
    (1, [1, 2, 1]),
    (2, [1, 2, 1]),
    (3, [3, 2, 1]),
    (4, [1, 2, 1]),
];
const HAIR_GLOBALS: [(u32, u32); 4] = [
    (0x011f_cf84, 0x482),
    (0x011f_cf88, 0x482),
    (0x011f_c3a4, 0x2c),
    (0x011f_c3a8, 0x3c),
];
const HAIR_ARRAYS: [(u32, u32); 4] = [(0x94, 7), (0xbc, 7), (0xb0, 3), (0xd8, 3)];
const HAIR_RTTI: u32 = 0x0120_2330;
fn clear_pointer_arrays(e: &mut Engine, arrays: &[(u32, u32)]) {
    for (array, count) in arrays {
        for index in 0..*count {
            ni_pointer_clear(e, array + index * 4);
        }
    }
}
fn clear_pass_table(e: &mut Engine, table: u32, end: u32) {
    let mut slot = table;
    while slot < end {
        pass_pointer_clear(e, slot);
        slot += 4;
    }
}
fn destroy_two_array_shader(
    e: &mut Engine,
    this: u32,
    vtable: u32,
    second: (u32, u32),
    table: (u32, u32),
    first_count: u32,
) {
    e.mem.set_u32(this, vtable);
    clear_pointer_arrays(
        e,
        &[(this + 0x8c, first_count), (this + second.0, second.1)],
    );
    clear_pass_table(e, table.0, table.1);
    destroy_array(e, this + second.0, second.1, PROGRAM_DELETE);
    destroy_array(e, this + 0x8c, first_count, PROGRAM_DELETE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b7_9de0,
        crate::dispatch::unplaced_b_g4_a::fn_00b79de0(e, Ptr::new(this))
    );
}
fn call_each(e: &mut Engine, this: u32, offset: u32, count: u32, slot: u32) {
    for index in 0..count {
        let object = e.mem.u32(this + offset + 4 * index);
        if object != 0 {
            e.vcall(object, slot, &args![]);
        }
    }
}
fn each_pass(e: &mut Engine, this: u32, table: u32, end: u32) {
    let mut slot = table;
    while slot < end {
        let pass = e.mem.u32(slot);
        e.vcall(this, 0x128, &args![pass]);
        slot = slot.wrapping_add(4);
    }
}
fn add_stage(e: &mut Engine, pass_slot: u32, local: u32, index: u32, setup: [u32; 3]) {
    typed_call!(
        FAMILY,
        0x00e7_edf0,
        super::d3d_shader_declaration::create_new_stage(e, Ptr::new(local))
    );
    let stage = e.mem.u32(local);
    engine_core::typed_call!(crate::shader::FAMILY, 0x00be_0cf0, crate::shader::shader_base::setup_stage(e, crate::word_as(stage), crate::word_as(index), crate::word_as(setup[0]), crate::word_as(setup[1]), crate::word_as(setup[2])); words stage, index, setup[0], setup[1], setup[2]);
    let pass = e.mem.u32(pass_slot);
    let stage = e.mem.u32(local);
    let position = e.mem.u32(pass + 0x14);
    typed_call!(
        FAMILY,
        0x00e8_02b0,
        super::d3d_pass::set_stage(e, Ptr::new(pass), position, Ptr::new(stage))
    );
}

// Typed from 00bcc570
pub fn reload_parallax(e: &mut Engine, this: Ptr) {
    e.vcall(this.addr(), 0x144, &args![]);
    e.vcall(this.addr(), 0x158, &args![]);
}

// Typed from 00bcc6f0
pub fn visit_parallax(e: &mut Engine, this: Ptr) {
    call_each(e, this.addr(), 0x8c, 0x14, 0xa0);
    call_each(e, this.addr(), 0xdc, 0x21, 0x88);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b7_1b90,
        crate::shader::pass_reset::reset(e, crate::word_as(this))
    );
}
const PARALLAX_VERTICES: [ShaderSource; 20] = [
    ShaderSource {
        offset: 0x1c,
        words: &[0x010a_ebf4, 0x010b_a0bc, 0x0101_1584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x68,
        words: &[
            0x010a_ebf4,
            0x010b_a0bc,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0xb4,
        words: &[
            0x010a_ebf4,
            0x010a_eb98,
            0x0106_3f3c,
            0x010b_a0bc,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x100,
        words: &[
            0x010a_ebf4,
            0x010a_eb98,
            0x0106_3f3c,
            0x010b_a0bc,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x14c,
        words: &[
            0x010a_ebf4,
            0x010a_eb8c,
            0x0101_1584,
            0x010b_a0bc,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x198,
        words: &[
            0x010a_ebf4,
            0x010a_eb8c,
            0x0101_1584,
            0x010b_a0bc,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x1e4,
        words: &[
            0x010a_ebf4,
            0x010a_eb8c,
            0x0101_1584,
            0x010a_eb98,
            0x0106_3f3c,
            0x010b_a0bc,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x27c,
        words: &[
            0x010a_eb54,
            0x010a_eb98,
            0x0106_3f3c,
            0x010b_a0bc,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x2c8,
        words: &[
            0x010a_eb54,
            0x010a_eb98,
            0x0106_3f3c,
            0x010b_a0bc,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x314,
        words: &[
            0x010a_eb54,
            0x010a_eb98,
            0x0106_3f30,
            0x010b_a0bc,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x360,
        words: &[
            0x010a_eb54,
            0x010a_eb98,
            0x0106_3f30,
            0x010b_a0bc,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x3ac,
        words: &[
            0x010a_eb34,
            0x010a_eb98,
            0x0106_3f3c,
            0x010b_a0bc,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x3f8,
        words: &[
            0x010a_eb34,
            0x010a_eb98,
            0x0106_3f30,
            0x010b_a0bc,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x444,
        words: &[0x010b_b784, 0x010b_a0bc, 0x0101_1584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x490,
        words: &[0x010a_eb14, 0x010b_a0bc, 0x0101_1584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x4dc,
        words: &[
            0x010a_eb14,
            0x010b_a0bc,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x528,
        words: &[
            0x010a_eb14,
            0x010a_eb0c,
            0x0101_1584,
            0x010b_a0bc,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x574,
        words: &[
            0x010a_eb14,
            0x010a_eafc,
            0x0106_3f3c,
            0x010a_eb0c,
            0x0101_1584,
            0x010b_a0bc,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x5c0,
        words: &[
            0x010a_eb14,
            0x010a_eafc,
            0x0106_3f30,
            0x010a_eb0c,
            0x0101_1584,
            0x010b_a0bc,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x230,
        words: &[
            0x010a_ebf4,
            0x010a_eb8c,
            0x0101_1584,
            0x010a_eb98,
            0x0106_3f3c,
            0x010b_a0bc,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ],
        cleared: 0,
    },
];

// Typed from 00bcc750
pub fn parallax_vertices(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(0x818, |e, frame| {
        let frame = frame.addr();
        set_up_sources(e, frame, &PARALLAX_VERTICES);
        if e.global::<i32>(SHADER_LEVEL) >= 2 {
            let step = NumberedCompile {
                first_file: 0x1c,
                slot: 0x8c,
                format: 0x010b_b774,
                profile: 0x010a_93e4,
                pixel: false,
                path: 0x60c,
                name: 0x710,
                skip_null: false,
            };
            compile_numbered(e, base, frame, &step, 0..0x14);
        }
    });
}

// Typed from 00bcce10
pub fn parallax_passes(e: &mut Engine, this: Ptr) {
    each_pass(e, this.addr(), 0x0120_2230, 0x0120_22b4);
}

// Typed from 00bcd380
pub fn parallax_declaration(e: &mut Engine, this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    e.mem.u32(this.addr() + 0x6c)
}

// Typed from 00bcd390
pub fn construct_parallax(e: &mut Engine, this: Ptr, declaration: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00b7_9b00,
        super::d3d_renderer_misc::bs_shader_derived_construct(
            e,
            this,
            declaration,
            Ptr::NULL,
            Ptr::NULL,
            Ptr::NULL
        )
    );
    e.mem.set_u32(base, PARALLAX_VTABLE);
    construct_pointer_array(e, base + 0x8c, 0x14, PROGRAM_DELETE);
    construct_pointer_array(e, base + 0xdc, 0x21, PROGRAM_DELETE);
    e.mem.set_u32(base + 0x68, 3);
    e.mem.set_u8(base + 0x64, 0);
    ni_pointer_assign(e, base + 0x6c, declaration.addr());
    ni_pointer_clear(e, base + 0x70);
    e.mem.set_u32(base + 0x60, 0);
    this
}

// Typed from 00bcd4a0
pub fn destroy_parallax(e: &mut Engine, this: Ptr) {
    destroy_two_array_shader(
        e,
        this.addr(),
        PARALLAX_VTABLE,
        (0xdc, 0x21),
        (0x0120_2230, 0x0120_22b4),
        0x14,
    );
}

// Typed from 00bcd5d0
pub fn reset_parallax(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00be_0870,
        crate::dispatch::unplaced_b_g4_a::fn_00be0870(e, Ptr::new(base))
    );
    clear_pointer_arrays(e, &[(base + 0x8c, 0x14), (base + 0xdc, 0x21)]);
    clear_pass_table(e, 0x0120_2230, 0x0120_22b4);
    true
}

// Typed from 00bcd680
pub fn create_parallax(e: &mut Engine) -> Ptr {
    let first = declarations(e, 6);
    fill(e, first, &SIX_ENTRIES);
    let block = ni_new(e, 0x160);
    let shader = if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(
            FAMILY,
            0x00bc_d390,
            construct_parallax(e, Ptr::new(block), Ptr::new(first))
        )
    };
    finish(e, shader, first)
}
const PARALLAX_PIXELS: [ShaderSource; 33] = [
    ShaderSource {
        offset: 0x20,
        words: &[0x010a_f114, 0x010b_a0bc, 0x0101_1584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x6c,
        words: &[
            0x010a_f114,
            0x010b_a0bc,
            0x0101_1584,
            0x010a_eb6c,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0xb8,
        words: &[
            0x010a_f114,
            0x010b_a0bc,
            0x0101_1584,
            0x010a_ec48,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x104,
        words: &[
            0x010a_f114,
            0x010b_a0bc,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x150,
        words: &[
            0x010a_f114,
            0x010b_a0bc,
            0x0101_1584,
            0x010a_ec48,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x19c,
        words: &[
            0x010a_f114,
            0x010a_eb98,
            0x0106_3f3c,
            0x010b_a0bc,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x1e8,
        words: &[
            0x010a_f114,
            0x010a_eb98,
            0x0106_3f3c,
            0x010b_a0bc,
            0x0101_1584,
            0x010a_ec48,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x234,
        words: &[
            0x010a_f114,
            0x010a_eb98,
            0x0106_3f3c,
            0x010b_a0bc,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x2cc,
        words: &[
            0x010a_f114,
            0x010a_eb8c,
            0x0101_1584,
            0x010b_a0bc,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x318,
        words: &[
            0x010a_f114,
            0x010a_eb8c,
            0x0101_1584,
            0x010b_a0bc,
            0x0101_1584,
            0x010a_ec48,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x364,
        words: &[
            0x010a_f114,
            0x010a_eb8c,
            0x0101_1584,
            0x010b_a0bc,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x3fc,
        words: &[
            0x010a_f0b0,
            0x010a_eb98,
            0x0106_3f3c,
            0x010b_a0bc,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x448,
        words: &[
            0x010a_f0b0,
            0x010a_eb98,
            0x0106_3f3c,
            0x010b_a0bc,
            0x0101_1584,
            0x010a_ec48,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x494,
        words: &[
            0x010a_f0b0,
            0x010a_eb98,
            0x0106_3f3c,
            0x010b_a0bc,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x52c,
        words: &[
            0x010a_f0b0,
            0x010a_eb98,
            0x0106_3f30,
            0x010b_a0bc,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x578,
        words: &[
            0x010a_f0b0,
            0x010a_eb98,
            0x0106_3f30,
            0x010b_a0bc,
            0x0101_1584,
            0x010a_ec48,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x5c4,
        words: &[
            0x010a_f0b0,
            0x010a_eb98,
            0x0106_3f30,
            0x010b_a0bc,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x65c,
        words: &[
            0x010a_f090,
            0x010a_eb98,
            0x0106_3f3c,
            0x010b_a0bc,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x6a8,
        words: &[
            0x010a_f090,
            0x010a_eb98,
            0x0106_3f30,
            0x010b_a0bc,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x6f4,
        words: &[0x010b_b92c, 0x010b_a0bc, 0x0101_1584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x740,
        words: &[0x010a_f070, 0x010b_a0bc, 0x0101_1584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x78c,
        words: &[
            0x010a_f070,
            0x010b_a0bc,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x7d8,
        words: &[
            0x010a_f070,
            0x010a_eb0c,
            0x0101_1584,
            0x010b_a0bc,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x824,
        words: &[
            0x010a_f070,
            0x010a_eafc,
            0x0106_3f3c,
            0x010a_eb0c,
            0x0101_1584,
            0x010b_a0bc,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x870,
        words: &[
            0x010a_f070,
            0x010a_eafc,
            0x0106_3f30,
            0x010a_eb0c,
            0x0101_1584,
            0x010b_a0bc,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x8bc,
        words: &[
            0x010a_f114,
            0x010a_eb8c,
            0x0101_1584,
            0x010a_eb98,
            0x0106_3f3c,
            0x010b_a0bc,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x280,
        words: &[
            0x010a_f114,
            0x010a_eb98,
            0x0106_3f3c,
            0x010b_a0bc,
            0x0101_1584,
            0x010a_ec48,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ],
        cleared: 0,
    },
    ShaderSource {
        offset: 0x3b0,
        words: &[
            0x010a_f114,
            0x010a_eb8c,
            0x0101_1584,
            0x010b_a0bc,
            0x0101_1584,
            0x010a_ec48,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ],
        cleared: 0,
    },
    ShaderSource {
        offset: 0x4e0,
        words: &[
            0x010a_f0b0,
            0x010a_eb98,
            0x0106_3f3c,
            0x010b_a0bc,
            0x0101_1584,
            0x010a_ec48,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ],
        cleared: 0,
    },
    ShaderSource {
        offset: 0x610,
        words: &[
            0x010a_f0b0,
            0x010a_eb98,
            0x0106_3f30,
            0x010b_a0bc,
            0x0101_1584,
            0x010a_ec48,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ],
        cleared: 0,
    },
    ShaderSource {
        offset: 0x908,
        words: &[
            0x010a_f114,
            0x010a_eb8c,
            0x0101_1584,
            0x010a_eb98,
            0x0106_3f3c,
            0x010b_a0bc,
            0x0101_1584,
            0x010a_ec48,
            0x0101_1584,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ],
        cleared: 0,
    },
    ShaderSource {
        offset: 0x954,
        words: &[
            0x010a_f114,
            0x010a_eb8c,
            0x0101_1584,
            0x010a_eb98,
            0x0106_3f3c,
            0x010b_a0bc,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ],
        cleared: 0,
    },
    ShaderSource {
        offset: 0x9a0,
        words: &[
            0x010a_f114,
            0x010a_eb8c,
            0x0101_1584,
            0x010a_eb98,
            0x0106_3f3c,
            0x010b_a0bc,
            0x0101_1584,
            0x010a_ec48,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ],
        cleared: 0,
    },
];

// Typed from 00bcd7c0
pub fn parallax_pixels(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(0xbf8, |e, frame| {
        let frame = frame.addr();
        set_up_sources(e, frame, &PARALLAX_PIXELS);
        let level = e.global::<i32>(SHADER_LEVEL);
        if level < 2 {
            return;
        }
        let step = NumberedCompile {
            first_file: 0x20,
            slot: 0xdc,
            format: 0x010b_b91c,
            profile: 0x010a_93cc,
            pixel: true,
            path: 0x9ec,
            name: 0xaf0,
            skip_null: false,
        };
        compile_numbered(e, base, frame, &step, 0..0x1d);
        if level >= 5 {
            compile_numbered(e, base, frame, &step, 0x1d..0x21);
        }
    });
}

// Typed from 00bce7d0
pub fn delete_parallax(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00bc_d4a0, destroy_parallax(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), 0x160);
    }
    this
}

// Typed from 00bce8f0
pub fn visit_skin(e: &mut Engine, this: Ptr) {
    call_each(e, this.addr(), 0x8c, 0x1a, 0xa0);
    call_each(e, this.addr(), 0xf4, 0xd, 0x88);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b7_1b90,
        crate::shader::pass_reset::reset(e, crate::word_as(this))
    );
}
const SKIN_VERTICES: [ShaderSource; 26] = [
    ShaderSource {
        offset: 0x1c,
        words: &[0x010a_ebf4, 0x010a_ed54, 0x0101_1584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x68,
        words: &[
            0x010a_ebf4,
            0x010a_ec10,
            0x0101_1584,
            0x010a_ed54,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0xb4,
        words: &[
            0x010a_ebf4,
            0x010a_ed54,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x100,
        words: &[
            0x010a_ebf4,
            0x010a_ec10,
            0x0101_1584,
            0x010a_ed54,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x14c,
        words: &[
            0x010a_ebf4,
            0x010a_eb98,
            0x0106_3f3c,
            0x010a_ed54,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x198,
        words: &[
            0x010a_ebf4,
            0x010a_ec10,
            0x0101_1584,
            0x010a_eb98,
            0x0106_3f3c,
            0x010a_ed54,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x1e4,
        words: &[
            0x010a_ebf4,
            0x010a_eb98,
            0x0106_3f3c,
            0x010a_ed54,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x27c,
        words: &[
            0x010a_eb54,
            0x010a_eb98,
            0x0106_3f3c,
            0x010a_ed54,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x2c8,
        words: &[
            0x010a_eb54,
            0x010a_ec10,
            0x0101_1584,
            0x010a_eb98,
            0x0106_3f3c,
            0x010a_ed54,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x314,
        words: &[
            0x010a_eb54,
            0x010a_eb98,
            0x0106_3f3c,
            0x010a_ed54,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x3ac,
        words: &[
            0x010a_eb54,
            0x010a_eb98,
            0x0106_3f30,
            0x010a_ed54,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x3f8,
        words: &[
            0x010a_eb54,
            0x010a_ec10,
            0x0101_1584,
            0x010a_eb98,
            0x0106_3f30,
            0x010a_ed54,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x444,
        words: &[
            0x010a_eb54,
            0x010a_eb98,
            0x0106_3f30,
            0x010a_ed54,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x4dc,
        words: &[
            0x010a_eb34,
            0x010a_eb98,
            0x0106_3f3c,
            0x010a_ed54,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x528,
        words: &[
            0x010a_eb34,
            0x010a_eb98,
            0x0106_3f3c,
            0x010a_ec10,
            0x0101_1584,
            0x010a_ed54,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x574,
        words: &[
            0x010a_eb34,
            0x010a_eb98,
            0x0106_3f30,
            0x010a_ed54,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x5c0,
        words: &[
            0x010a_eb34,
            0x010a_eb98,
            0x0106_3f30,
            0x010a_ec10,
            0x0101_1584,
            0x010a_ed54,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x60c,
        words: &[
            0x010a_eb70,
            0x010a_eb98,
            0x0106_3ee8,
            0x010a_ed54,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x658,
        words: &[
            0x010a_eb70,
            0x010a_eb98,
            0x0106_3ee8,
            0x010a_ec10,
            0x0101_1584,
            0x010a_ed54,
            0,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x6a4,
        words: &[
            0x010a_eb70,
            0x010a_eb98,
            0x0106_3f24,
            0x010a_ed54,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x6f0,
        words: &[
            0x010a_eb70,
            0x010a_eb98,
            0x0106_3f24,
            0x010a_ec10,
            0x0101_1584,
            0x010a_ed54,
            0,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x73c,
        words: &[
            0x010a_eb70,
            0x010a_eb8c,
            0x0101_1584,
            0x010a_eb98,
            0x0106_3f24,
            0x010a_ed54,
            0,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x230,
        words: &[
            0x010a_ebf4,
            0x010a_ec10,
            0x0101_1584,
            0x010a_eb98,
            0x0106_3f3c,
            0x010a_ed54,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ],
        cleared: 0,
    },
    ShaderSource {
        offset: 0x360,
        words: &[
            0x010a_eb54,
            0x010a_ec10,
            0x0101_1584,
            0x010a_eb98,
            0x0106_3f3c,
            0x010a_ed54,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ],
        cleared: 0,
    },
    ShaderSource {
        offset: 0x490,
        words: &[
            0x010a_eb54,
            0x010a_ec10,
            0x0101_1584,
            0x010a_eb98,
            0x0106_3f30,
            0x010a_ed54,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ],
        cleared: 0,
    },
    ShaderSource {
        offset: 0x788,
        words: &[
            0x010a_eb70,
            0x010a_eb8c,
            0x0101_1584,
            0x010a_eb98,
            0x0106_3f24,
            0x010a_ec10,
            0x0101_1584,
            0x010a_ed54,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ],
        cleared: 0,
    },
];

// Typed from 00bce950
pub fn skin_vertices(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(0x9e0, |e, frame| {
        let frame = frame.addr();
        set_up_sources(e, frame, &SKIN_VERTICES);
        if e.global::<i32>(SHADER_LEVEL) >= 2 {
            let step = NumberedCompile {
                first_file: 0x1c,
                slot: 0x8c,
                format: 0x010b_b95c,
                profile: 0x010a_93e4,
                pixel: false,
                path: 0x8d8,
                name: 0x7d4,
                skip_null: true,
            };
            compile_numbered(e, base, frame, &step, 0..0x1a);
        }
    });
}
const SKIN_PIXELS: [ShaderSource; 13] = [
    ShaderSource {
        offset: 0x1c,
        words: &[0x010a_f114, 0x010a_ed54, 0x0101_1584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x68,
        words: &[
            0x010a_f114,
            0x010a_ed54,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0xb4,
        words: &[
            0x010a_f114,
            0x010a_eb98,
            0x0106_3f3c,
            0x010a_ed54,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x100,
        words: &[
            0x010a_f114,
            0x010a_eb98,
            0x0106_3f3c,
            0x010a_ed54,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x14c,
        words: &[
            0x010a_f0b0,
            0x010a_eb98,
            0x0106_3f3c,
            0x010a_ed54,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x198,
        words: &[
            0x010a_f0b0,
            0x010a_eb98,
            0x0106_3f3c,
            0x010a_ed54,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x1e4,
        words: &[
            0x010a_f0b0,
            0x010a_eb98,
            0x0106_3f30,
            0x010a_ed54,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x230,
        words: &[
            0x010a_f0b0,
            0x010a_eb98,
            0x0106_3f30,
            0x010a_ed54,
            0x0101_1584,
            0x010a_eba0,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x27c,
        words: &[
            0x010a_f090,
            0x010a_eb98,
            0x0106_3f3c,
            0x010a_ed54,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x2c8,
        words: &[
            0x010a_f090,
            0x010a_eb98,
            0x0106_3f30,
            0x010a_ed54,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x314,
        words: &[0x010a_f0c8, 0x010a_eb98, 0x0106_3ee8, 0x010a_ed54, 0, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x360,
        words: &[0x010a_f0c8, 0x010a_eb98, 0x0106_3f24, 0x010a_ed54, 0, 0],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x3ac,
        words: &[
            0x010a_f0c8,
            0x010a_eb8c,
            0x0101_1584,
            0x010a_eb98,
            0x0106_3f24,
            0x010a_ed54,
            0,
            0,
        ],
        cleared: 0x2c,
    },
];

// Typed from 00bcf320
pub fn skin_pixels(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(0x604, |e, frame| {
        let frame = frame.addr();
        set_up_sources(e, frame, &SKIN_PIXELS);
        if e.global::<i32>(SHADER_LEVEL) >= 2 {
            let step = NumberedCompile {
                first_file: 0x1c,
                slot: 0xf4,
                format: 0x010b_b96c,
                profile: 0x010a_93cc,
                pixel: true,
                path: 0x4fc,
                name: 0x3f8,
                skip_null: true,
            };
            compile_numbered(e, base, frame, &step, 0..0xd);
        }
    });
}

// Typed from 00bcf7c0
pub fn skin_passes(e: &mut Engine, this: Ptr) {
    each_pass(e, this.addr(), 0x0120_22c0, 0x0120_2328);
}

// Typed from 00bcf7f0
pub fn construct_skin(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00b7_9b00,
        super::d3d_renderer_misc::bs_shader_derived_construct(
            e,
            this,
            first,
            second,
            Ptr::NULL,
            Ptr::NULL
        )
    );
    e.mem.set_u32(base, SKIN_VTABLE);
    construct_pointer_array(e, base + 0x8c, 0x1a, PROGRAM_DELETE);
    construct_pointer_array(e, base + 0xf4, 0xd, PROGRAM_DELETE);
    e.mem.set_u32(base + 0x68, 4);
    e.mem.set_u8(base + 0x64, 0);
    ni_pointer_assign(e, base + 0x6c, first.addr());
    ni_pointer_assign(e, base + 0x70, second.addr());
    e.mem.set_u32(base + 0x60, 0);
    this
}

// Typed from 00bcf920
pub fn destroy_skin(e: &mut Engine, this: Ptr) {
    destroy_two_array_shader(
        e,
        this.addr(),
        SKIN_VTABLE,
        (0xf4, 0xd),
        (0x0120_22c0, 0x0120_2328),
        0x1a,
    );
}

// Typed from 00bcfa50
pub fn reset_skin(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00be_0870,
        crate::dispatch::unplaced_b_g4_a::fn_00be0870(e, Ptr::new(base))
    );
    clear_pointer_arrays(e, &[(base + 0x8c, 0x1a), (base + 0xf4, 0xd)]);
    clear_pass_table(e, 0x0120_22c0, 0x0120_2328);
    true
}

// Typed from 00bcfb00
pub fn create_skin(e: &mut Engine) -> Ptr {
    let first = declarations(e, 6);
    let second = declarations(e, 8);
    fill(e, first, &SIX_ENTRIES);
    fill(e, second, &EIGHT_ENTRIES);
    let block = ni_new(e, 0x128);
    let shader = if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(
            FAMILY,
            0x00bc_f7f0,
            construct_skin(e, Ptr::new(block), Ptr::new(first), Ptr::new(second))
        )
    };
    finish(e, shader, first)
}

// Typed from 00bd0420
pub fn skin_declaration(e: &mut Engine, this: Ptr, geometry: u32, _unused_2: u32) -> u32 {
    let base = this.addr();
    if e.mem.u32(geometry + 0xbc) != 0 {
        e.mem.u32(base + 0x70)
    } else {
        e.mem.u32(base + 0x6c)
    }
}

// Typed from 00bd0440
pub fn delete_skin(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00bc_f920, destroy_skin(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), 0x128);
    }
    this
}

// Typed from 00bd0470
pub fn reload_hair(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.vcall(base, 0x148, &args![]);
    e.vcall(base, 0x14c, &args![]);
}

// Typed from 00bd0490
pub fn load_hair(e: &mut Engine, this: Ptr) {
    e.vcall(this.addr(), 0x144, &args![]);
}

// Typed from 00bd04a0
pub fn visit_hair(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 0x28) != 0 {
        call_each(e, base, 0x94, 7, 0xa0);
        call_each(e, base, 0xbc, 7, 0xa0);
    }
    for index in 0..3u32 {
        call_each(e, base, 0xb0 + 4 * index, 1, 0x88);
        call_each(e, base, 0xd8 + 4 * index, 1, 0x88);
    }
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b7_1b90,
        crate::shader::pass_reset::reset(e, crate::word_as(this))
    );
}
const HAIR_VERTICES: [ShaderSource; 14] = [
    ShaderSource {
        offset: 0x230,
        words: &[0x010b_bb38, 0x010b_bb30, 0x0101_1584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x27c,
        words: &[
            0x010b_bb38,
            0x010b_bb30,
            0x0101_1584,
            0x010b_bb2c,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x2c8,
        words: &[
            0x010b_bb38,
            0x010b_bb28,
            0x0101_1584,
            0x010b_bb20,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x314,
        words: &[
            0x010b_bb38,
            0x010b_bb30,
            0x0101_1584,
            0x010b_bb2c,
            0x0101_1584,
            0x010b_bb1c,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x360,
        words: &[
            0x010b_bb38,
            0x010b_bb28,
            0x0101_1584,
            0x010b_bb20,
            0x0101_1584,
            0x010b_bb1c,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x3ac,
        words: &[
            0x010b_bb38,
            0x010b_bb28,
            0x0101_1584,
            0x010b_bb2c,
            0x0101_1584,
            0x010b_bb1c,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x3f8,
        words: &[
            0x010b_bb38,
            0x010b_bb28,
            0x0101_1584,
            0x010b_bb2c,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x1c,
        words: &[0x010b_bb08, 0x010b_bb30, 0x0101_1584, 0],
        cleared: 0x3c,
    },
    ShaderSource {
        offset: 0x68,
        words: &[
            0x010b_bb08,
            0x010b_bb30,
            0x0101_1584,
            0x010b_bb2c,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0xb4,
        words: &[
            0x010b_bb08,
            0x010b_bb28,
            0x0101_1584,
            0x010b_bb20,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
    ShaderSource {
        offset: 0x100,
        words: &[
            0x010b_bb08,
            0x010b_bb30,
            0x0101_1584,
            0x010b_bb2c,
            0x0101_1584,
            0x010b_bb1c,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x14c,
        words: &[
            0x010b_bb08,
            0x010b_bb28,
            0x0101_1584,
            0x010b_bb20,
            0x0101_1584,
            0x010b_bb1c,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x198,
        words: &[
            0x010b_bb08,
            0x010b_bb28,
            0x0101_1584,
            0x010b_bb2c,
            0x0101_1584,
            0x010b_bb1c,
            0x0101_1584,
            0,
        ],
        cleared: 0x2c,
    },
    ShaderSource {
        offset: 0x1e4,
        words: &[
            0x010b_bb08,
            0x010b_bb28,
            0x0101_1584,
            0x010b_bb2c,
            0x0101_1584,
            0,
        ],
        cleared: 0x34,
    },
];

// Typed from 00bd0540
pub fn hair_vertices(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(0x650, |e, frame| {
        let frame = frame.addr();
        set_up_sources(e, frame, &HAIR_VERTICES);
        let first = NumberedCompile {
            first_file: 0x230,
            slot: 0x94,
            format: 0x010b_baf8,
            profile: 0x010a_93ec,
            pixel: false,
            path: 0x548,
            name: 0x444,
            skip_null: true,
        };
        compile_numbered(e, base, frame, &first, 0..7);
        if e.global::<i32>(SHADER_LEVEL) >= 2 {
            let second = NumberedCompile {
                first_file: 0x1c,
                slot: 0xbc,
                format: 0x010b_bae8,
                profile: 0x010a_93e4,
                pixel: false,
                path: 0x548,
                name: 0x444,
                skip_null: false,
            };
            compile_numbered(e, base, frame, &second, 0..7);
        }
    });
}

// Typed from 00bd0ae0
pub fn hair_stages(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    e.with_stack(4, |e, local| {
        let local = local.addr();
        for pass_index in 0..2u32 {
            let pass_slot = base + 0x8c + pass_index * 4;
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00e8_04d0,
                crate::shader::decal_passes::new_pass(e, crate::word_as(pass_slot))
            );
            e.mem.set_u32(local, 0);
            for (index, setup) in HAIR_STAGES {
                add_stage(e, pass_slot, local, index, setup);
            }
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_c060,
                crate::cell_refs::methods::renderer_get_value_when_set(e, 0u8)
            ) >= 2
            {
                add_stage(e, pass_slot, local, 5, [3, 2, 1]);
            }
            let stage = e.mem.u32(local);
            stage_release(e, stage);
        }
    });
    for (address, value) in HAIR_GLOBALS {
        e.mem.set_u32(address, value);
    }
    true
}

// Typed from 00bd0cb0
pub fn hair_passes(e: &mut Engine, this: Ptr) {
    each_pass(e, this.addr(), 0x011f_dff8, 0x011f_e000);
}

// Typed from 00bd0ce0
pub fn destroy_hair(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, HAIR_VTABLE);
    let arrays = HAIR_ARRAYS.map(|(offset, count)| (base + offset, count));
    clear_pointer_arrays(e, &arrays);
    clear_pass_table(e, base + 0x8c, base + 0x94);
    ni_pointer_clear(e, base + 0xe4);
    ni_pointer_clear(e, base + 0xe8);
    e.mem.set_u32(base + 0x60, 0);
    for offset in [0xe8u32, 0xe4] {
        let object = e.mem.u32(base + offset);
        if object != 0 {
            release_reference(e, object);
        }
    }
    for (offset, count) in [(0xd8u32, 3u32), (0xbc, 7), (0xb0, 3), (0x94, 7)] {
        destroy_array(e, base + offset, count, PROGRAM_DELETE);
    }
    destroy_array(e, base + 0x8c, 2u32, PASS_DELETE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b7_9de0,
        crate::dispatch::unplaced_b_g4_a::fn_00b79de0(e, Ptr::new(base))
    );
}

// Typed from 00bd0f60
pub fn hair_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(HAIR_RTTI)
}

// Typed from 00bd0f70
pub fn reset_hair(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00be_0870,
        crate::dispatch::unplaced_b_g4_a::fn_00be0870(e, Ptr::new(base))
    );
    let arrays = HAIR_ARRAYS.map(|(offset, count)| (base + offset, count));
    clear_pointer_arrays(e, &arrays);
    clear_pass_table(e, base + 0x8c, base + 0x94);
    true
}

// Typed from 00bd1090
pub fn hair_constants(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let source = engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b5_5560,
        crate::shader::manager::get_shader(e, 1)
    )
    .addr();
    let first = e.mem.u32(source + 0x30);
    if first != 0 {
        e.call(0x00fd_f1c0, &args![first + 4]);
    }
    let second = e.mem.u32(source + 0x34);
    if second != 0 {
        e.call(0x00fd_f1c0, &args![second + 4]);
    }
    ni_pointer_assign(e, base + 0x34, second);
    ni_pointer_assign(e, base + 0x30, first);
    for offset in [0x7cu32, 0x80, 0x84, 0x88] {
        let object = e.mem.u32(source + offset);
        ni_pointer_assign(e, base + offset, object);
    }
    if second != 0 {
        release_reference(e, second);
    }
    if first != 0 {
        release_reference(e, first);
    }
}

// Typed from 00bd12c0
pub fn construct_hair(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00b7_9b00,
        super::d3d_renderer_misc::bs_shader_derived_construct(
            e,
            this,
            first,
            second,
            Ptr::NULL,
            Ptr::NULL
        )
    );
    e.mem.set_u32(base, HAIR_VTABLE);
    construct_pointer_array(e, base + 0x8c, 2, PASS_DELETE);
    construct_pointer_array(e, base + 0x94, 7, PROGRAM_DELETE);
    construct_pointer_array(e, base + 0xb0, 3, PROGRAM_DELETE);
    construct_pointer_array(e, base + 0xbc, 7, PROGRAM_DELETE);
    construct_pointer_array(e, base + 0xd8, 3, PROGRAM_DELETE);
    e.mem.set_u32(base + 0xe4, 0);
    e.mem.set_u32(base + 0xe8, 0);
    e.mem.set_u32(base + 0x68, 2);
    ni_pointer_assign(e, base + 0xe4, first.addr());
    ni_pointer_assign(e, base + 0xe8, second.addr());
    let kept = e.mem.u32(base + 0xe8);
    ni_pointer_assign(e, base + 0x28, kept);
    e.mem.set_u32(base + 0x60, 0);
    this
}

// Typed from 00bd1480
pub fn delete_hair(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00bd_0ce0, destroy_hair(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), 0xec);
    }
    this
}

// Typed from 00bd14b0
pub fn create_hair(e: &mut Engine) -> Ptr {
    let first = declarations(e, 6);
    let second = declarations(e, 8);
    fill(e, first, &SIX_ENTRIES);
    fill(e, second, &EIGHT_ENTRIES);
    let block = ni_new(e, 0xec);
    let shader = if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(
            FAMILY,
            0x00bd_12c0,
            construct_hair(e, Ptr::new(block), Ptr::new(first), Ptr::new(second))
        )
    };
    finish(e, shader, first)
}

// Typed from 00bd16d0
pub fn setup_geometry(e: &mut Engine, this: Ptr, word: u32) -> u32 {
    u32::from(typed_call!(
        FAMILY,
        0x00e8_1880,
        super::d3d_render_state_group::d3d_shader_setup_geometry(e, this, word)
    ))
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00bc_c570, reload_parallax(Ptr)),
        entry!(0x00bc_c6f0, visit_parallax(Ptr)),
        entry!(0x00bc_c750, parallax_vertices(Ptr)),
        entry!(0x00bc_ce10, parallax_passes(Ptr)),
        entry!(0x00bc_d380, parallax_declaration(Ptr, u32, u32) -> u32),
        entry!(0x00bc_d390, construct_parallax(Ptr, Ptr) -> Ptr),
        entry!(0x00bc_d4a0, destroy_parallax(Ptr)),
        entry!(0x00bc_d5d0, reset_parallax(Ptr) -> bool),
        entry!(0x00bc_d680, create_parallax() -> Ptr),
        entry!(0x00bc_d7c0, parallax_pixels(Ptr)),
        entry!(0x00bc_e7d0, delete_parallax(Ptr, u32) -> Ptr),
        entry!(0x00bc_e8f0, visit_skin(Ptr)),
        entry!(0x00bc_e950, skin_vertices(Ptr)),
        entry!(0x00bc_f320, skin_pixels(Ptr)),
        entry!(0x00bc_f7c0, skin_passes(Ptr)),
        entry!(0x00bc_f7f0, construct_skin(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00bc_f920, destroy_skin(Ptr)),
        entry!(0x00bc_fa50, reset_skin(Ptr) -> bool),
        entry!(0x00bc_fb00, create_skin() -> Ptr),
        entry!(0x00bd_0420, skin_declaration(Ptr, u32, u32) -> u32),
        entry!(0x00bd_0440, delete_skin(Ptr, u32) -> Ptr),
        entry!(0x00bd_0470, reload_hair(Ptr)),
        entry!(0x00bd_0490, load_hair(Ptr)),
        entry!(0x00bd_04a0, visit_hair(Ptr)),
        entry!(0x00bd_0540, hair_vertices(Ptr)),
        entry!(0x00bd_0ae0, hair_stages(Ptr) -> bool),
        entry!(0x00bd_0cb0, hair_passes(Ptr)),
        entry!(0x00bd_0ce0, destroy_hair(Ptr)),
        entry!(0x00bd_0f60, hair_rtti() -> Ptr),
        entry!(0x00bd_0f70, reset_hair(Ptr) -> bool),
        entry!(0x00bd_1090, hair_constants(Ptr)),
        entry!(0x00bd_12c0, construct_hair(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00bd_1480, delete_hair(Ptr, u32) -> Ptr),
        entry!(0x00bd_14b0, create_hair() -> Ptr),
        entry!(0x00bd_16d0, setup_geometry(Ptr, u32) -> u32),
    ]
}
