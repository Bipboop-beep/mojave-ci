//! `NiD3DShader` lifecycle, SDM init/shutdown, `NiSCMExtraData::AddEntry`, skinning setup, and
//! texture-transform coordinate matrix packers (`gamebryo-051`, 13 functions).

use crate::nimain::helpers::{empty_fixed_string, name_release, ni_sized_delete, release_ref};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const SHADER_VTABLE: u32 = 0x010e_eda4;
const SHADER_RTTI: u32 = 0x0126_f754;
const SHADER_SIZE: u32 = 0x3c;

const SDM_NAME_GLOBAL: u32 = 0x0126_f750;
const SDM_NAME_LITERAL: u32 = 0x010e_f37c;
const SDM_MATRIX_FUNC_TABLE: u32 = 0x0126_f738;
const CURRENT_SHADER_GLOBAL: u32 = 0x0126_f74c;
const ENTRY_SHIFT_GLOBAL: u32 = 0x0110_1294;
const TRANSFORM_FLAGS_GLOBAL: u32 = 0x0126_f0e4;

const GET_FIXED_STRING: u32 = 0x00a5_b690;

const SHADER_MATRIX_FUNCTIONS: [u32; 5] = [
    0x00e8_0860,
    0x00e8_0a50,
    0x00e8_0c50,
    0x00e8_0de0,
    0x00e8_0f70,
];

type MatrixElement = (u32, [(u32, u32); 3]);

fn x87_term_product(e: &Engine, (loaded, operand): (u32, u32)) -> f64 {
    x87_mul(x87_load32(e.mem.u32(loaded)), x87_m32(e.mem.u32(operand)))
}

fn x87_sum3(e: &Engine, terms: [(u32, u32); 3]) -> f64 {
    x87_add(
        x87_add(x87_term_product(e, terms[0]), x87_term_product(e, terms[1])),
        x87_term_product(e, terms[2]),
    )
}

fn rotation_elements(r: u32, m: u32) -> [MatrixElement; 9] {
    [
        (
            0x1c,
            [(r + 4, m + 0xa44), (m + 0xa40, r), (m + 0xa48, r + 8)],
        ),
        (
            0x2c,
            [(r, m + 0xa50), (r + 4, m + 0xa54), (r + 8, m + 0xa58)],
        ),
        (
            0x3c,
            [(r, m + 0xa60), (r + 4, m + 0xa64), (r + 8, m + 0xa68)],
        ),
        (
            0x20,
            [
                (r + 0x10, m + 0xa44),
                (m + 0xa40, r + 0xc),
                (m + 0xa48, r + 0x14),
            ],
        ),
        (
            0x30,
            [
                (r + 0x10, m + 0xa54),
                (r + 0xc, m + 0xa50),
                (m + 0xa58, r + 0x14),
            ],
        ),
        (
            0x40,
            [
                (r + 0x10, m + 0xa64),
                (r + 0xc, m + 0xa60),
                (m + 0xa68, r + 0x14),
            ],
        ),
        (
            0x24,
            [
                (m + 0xa40, r + 0x18),
                (r + 0x1c, m + 0xa44),
                (r + 0x20, m + 0xa48),
            ],
        ),
        (
            0x34,
            [
                (m + 0xa54, r + 0x1c),
                (r + 0x18, m + 0xa50),
                (r + 0x20, m + 0xa58),
            ],
        ),
        (
            0x44,
            [
                (m + 0xa64, r + 0x1c),
                (r + 0x18, m + 0xa60),
                (r + 0x20, m + 0xa68),
            ],
        ),
    ]
}

fn store_elements(e: &mut Engine, stage: u32, elements: &[MatrixElement]) {
    for (offset, terms) in elements {
        let value = x87_store32(x87_sum3(e, *terms));
        e.mem.set_u32(stage.wrapping_add(*offset), value);
    }
}

fn store_translated(e: &mut Engine, stage: u32, translation: u32, elements: &[MatrixElement; 3]) {
    for (i, (offset, terms)) in elements.iter().enumerate() {
        let index = u32::try_from(i).unwrap_or(0);
        let added = x87_m32(e.mem.u32(translation.wrapping_add(4 * index)));
        let value = x87_store32(x87_add(x87_sum3(e, *terms), added));
        e.mem.set_u32(stage.wrapping_add(*offset), value);
    }
}

fn clear_column(e: &mut Engine, stage: u32) {
    for offset in [0x58u32, 0x48, 0x38, 0x28] {
        e.mem.set_u32(stage.wrapping_add(offset), 0);
    }
}

fn set_texcoord_states(e: &mut Engine, stage: u32, extra: u32, first: u32, flag: u8, second: u32) {
    let extra_byte = super::low8(extra);
    let target = e.mem.u32(stage.wrapping_add(0x10));
    typed_call!(
        super::FAMILY,
        0x00e8_8fc0,
        super::d3d_stage_state_pool::stage_state_set_render_state(
            e,
            Ptr::new(target),
            0xbu32,
            first,
            extra_byte
        )
    );
    let target = e.mem.u32(stage.wrapping_add(0x10));
    e.mem.set_u8(stage.wrapping_add(0x5e), flag);
    typed_call!(
        super::FAMILY,
        0x00e8_8fc0,
        super::d3d_stage_state_pool::stage_state_set_render_state(
            e,
            Ptr::new(target),
            0x18u32,
            second,
            extra_byte
        )
    );
}

#[allow(clippy::too_many_arguments)]
fn rotation_with_translation(
    e: &mut Engine,
    rotation: u32,
    translation: u32,
    stage: u32,
    extra: u32,
    matrices: u32,
    first: u32,
    second: u32,
) {
    set_texcoord_states(e, stage, extra, first, 1, second);
    store_elements(e, stage, &rotation_elements(rotation, matrices));
    for i in 0..3u32 {
        let value = x87_quiet_bits(e.mem.u32(translation.wrapping_add(4 * i)));
        e.mem.set_u32(stage.wrapping_add(0x4c + 4 * i), value);
    }
    clear_column(e, stage);
}

// Typed from 00aa1ac0
pub fn get_field_20(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x20))
}

// Typed from 00e7c680
pub fn get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    SHADER_RTTI
}

// Typed from 00e7c690
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00e8_06c0, destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), SHADER_SIZE);
    }
    this
}

// Typed from 00e80640
pub fn scm_extra_data_add_entry(
    e: &mut Engine,
    this: Ptr,
    key: u32,
    second: u32,
    list: u32,
    value: u32,
    byte: u8,
) {
    let base = this.addr();
    let high = if byte == 0 { second } else { 0xff };
    let shift = e.mem.u32(ENTRY_SHIFT_GLOBAL) & 0x1f;
    let count_at = base.wrapping_add(list.wrapping_mul(4)).wrapping_add(0x18);
    let array_at = base.wrapping_add(list.wrapping_mul(4)).wrapping_add(0x24);
    let array = e.mem.u32(array_at);
    let count = e.mem.u32(count_at);
    let word = (high << shift) | key;
    e.mem
        .set_u32(array.wrapping_add(count.wrapping_mul(8)), word);
    let count = e.mem.u32(count_at);
    let array = e.mem.u32(array_at);
    e.mem.set_u32(
        array.wrapping_add(count.wrapping_mul(8)).wrapping_add(4),
        value,
    );
    let count = e.mem.u32(count_at);
    e.mem.set_u32(count_at, count.wrapping_add(1));
}

// Typed from 00e80690
pub fn sdm_shutdown(e: &mut Engine) {
    let old = e.mem.u32(SDM_NAME_GLOBAL);
    if old == 0 {
        return;
    }
    let handle = e.call(GET_FIXED_STRING, &args![0u32]).u32();
    e.mem.set_u32(SDM_NAME_GLOBAL, handle);
    name_release(e, old);
}

// Typed from 00e806c0
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, SHADER_VTABLE);
    let empty = empty_fixed_string(e);
    let named = e.mem.u32(base.wrapping_add(8)) != empty && {
        let name = e.mem.u32(base.wrapping_add(8));
        name != empty && e.mem.u32(name.wrapping_sub(4)) != 0
    };
    if named {
        let factory = typed_call!(
            super::FAMILY,
            0x00e9_1f10,
            super::d3d_shader_factory::get_instance(e)
        );
        let name = e.mem.u32(base.wrapping_add(8));
        let other = engine_core::typed_call!(crate::shader::FAMILY, 0x00cc_0760, crate::shader::program_creator_hlsl::get_name(e, crate::word_as(base)); registers base).u32();
        if e.vcall(factory, 0xc, &args![name, other]).u32() == base {
            let name = e.mem.u32(base.wrapping_add(8));
            let other = engine_core::typed_call!(crate::shader::FAMILY, 0x00cc_0760, crate::shader::program_creator_hlsl::get_name(e, crate::word_as(base)); registers base).u32();
            e.vcall(factory, 0x1c, &args![name, other]);
        }
        if e.mem.u8(base.wrapping_add(0x20)) != 0 {
            let name = e.mem.u32(base.wrapping_add(8));
            if e.vcall(factory, 0xc, &args![name, 0xffff_ffffu32]).u32() == base {
                let name = e.mem.u32(base.wrapping_add(8));
                e.vcall(factory, 0x1c, &args![name, 0xffff_ffffu32]);
            }
        }
    }
    let renderer = e.mem.u32(base.wrapping_add(0x18));
    if renderer != 0 {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e7_5310,
            crate::shader::dx9_renderer_ops::unregister_d3d_shader(
                e,
                crate::word_as(renderer),
                crate::word_as(base)
            )
        );
    }
    let block = e.mem.u32(base.wrapping_add(0x2c));
    e.mem.set_u8(base.wrapping_add(0x10), 0);
    typed_call!(
        super::FAMILY,
        0x00e7_f6b0,
        super::d3d_render_state_group::render_state_group_release(e, Ptr::new(block))
    );
    e.mem.set_u32(base.wrapping_add(0x38), 0);
    e.mem.set_u32(CURRENT_SHADER_GLOBAL, 0);
    for offset in [0x34u32, 0x30, 0x28] {
        let object = e.mem.u32(base.wrapping_add(offset));
        if object != 0 {
            release_ref(e, object);
        }
    }
    typed_call!(
        super::FAMILY,
        0x00e8_1a50,
        super::d3d_shader_interface::destruct(e, Ptr::new(base))
    );
}

// Typed from 00e807d0
#[allow(clippy::too_many_arguments)]
pub fn setup_transform(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    second: u32,
    partition: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
    seventh: u32,
    _unused_8: u32,
) -> u32 {
    let base = this.addr();
    if partition != 0 {
        if e.mem.u32(base.wrapping_add(0x38)) == 0 {
            let renderer = e.mem.u32(base.wrapping_add(0x18));
            typed_call!(
                crate::draw::FAMILY,
                0x00e6_fe30,
                crate::draw::skin::bone_matrices(
                    e,
                    Ptr::new(renderer),
                    Ptr::new(second),
                    Ptr::new(seventh),
                    0,
                    4,
                    0,
                )
            );
        }
        let target = e.mem.u32(base.wrapping_add(0x1c));
        let bones = u32::from(e.mem.u16(partition.wrapping_add(0x24)));
        e.vcall(target, 0x2c, &args![bones]);
        let renderer = e.mem.u32(base.wrapping_add(0x18));
        typed_call!(
            super::FAMILY,
            0x00e6_fda0,
            super::d3d_renderer_lifecycle::set_skinned_model_transform(
                e,
                Ptr::new(renderer),
                Ptr::new(second),
                Ptr::new(partition),
                Ptr::new(seventh),
            )
        );
        return 0;
    }
    let renderer = e.mem.u32(base.wrapping_add(0x18));
    if e.mem.u32(base.wrapping_add(0x38)) == 0 || e.mem.u8(renderer.wrapping_add(0x209)) != 0 {
        let target = e.mem.u32(base.wrapping_add(0x1c));
        e.vcall(target, 0x2c, &args![0u32]);
        let renderer = e.mem.u32(base.wrapping_add(0x18));
        typed_call!(
            super::FAMILY,
            0x00e6_fbb0,
            super::accumulator::set_world_transform(e, Ptr::new(renderer), Ptr::new(seventh), 1)
        );
    }
    0
}

// Typed from 00e80860
pub fn pack_world_parallel_matrix(
    e: &mut Engine,
    rotation: u32,
    translation: u32,
    stage: u32,
    extra: u32,
    matrices: u32,
) {
    set_texcoord_states(e, stage, extra, 0x20000, 1, 2);
    let (r, m) = (rotation, matrices);
    store_elements(e, stage, &rotation_elements(r, m));
    let translated = [
        (
            0x4c,
            [(r, m + 0xa70), (r + 4, m + 0xa74), (r + 8, m + 0xa78)],
        ),
        (
            0x50,
            [
                (r + 0x10, m + 0xa74),
                (m + 0xa70, r + 0xc),
                (r + 0x14, m + 0xa78),
            ],
        ),
        (
            0x54,
            [
                (m + 0xa70, r + 0x18),
                (r + 0x1c, m + 0xa74),
                (r + 0x20, m + 0xa78),
            ],
        ),
    ];
    store_translated(e, stage, translation, &translated);
    clear_column(e, stage);
}

// Typed from 00e80a50
pub fn pack_world_perspective_matrix(
    e: &mut Engine,
    rotation: u32,
    translation: u32,
    stage: u32,
    extra: u32,
    matrices: u32,
) {
    let extra_byte = super::low8(extra);
    let target = e.mem.u32(stage.wrapping_add(0x10));
    typed_call!(
        super::FAMILY,
        0x00e8_8fc0,
        super::d3d_stage_state_pool::stage_state_set_render_state(
            e,
            Ptr::new(target),
            0xbu32,
            0x20000u32,
            extra_byte
        )
    );
    let flags = e.mem.u32(TRANSFORM_FLAGS_GLOBAL);
    let flag = u8::from(flags != 0 && flags != 0x100);
    e.mem.set_u8(stage.wrapping_add(0x5e), flag);
    let target = e.mem.u32(stage.wrapping_add(0x10));
    typed_call!(
        super::FAMILY,
        0x00e8_8fc0,
        super::d3d_stage_state_pool::stage_state_set_render_state(
            e,
            Ptr::new(target),
            0x18u32,
            flags,
            extra_byte
        )
    );
    let (r, m) = (rotation, matrices);
    let elements = [
        (
            0x1c,
            [(m + 0xa40, r), (m + 0xa44, r + 4), (m + 0xa48, r + 8)],
        ),
        (
            0x2c,
            [(r + 4, m + 0xa54), (r, m + 0xa50), (r + 8, m + 0xa58)],
        ),
        (
            0x3c,
            [(r + 4, m + 0xa64), (r, m + 0xa60), (r + 8, m + 0xa68)],
        ),
        (
            0x20,
            [
                (m + 0xa40, r + 0xc),
                (m + 0xa44, r + 0x10),
                (r + 0x14, m + 0xa48),
            ],
        ),
        (
            0x30,
            [
                (r + 0x10, m + 0xa54),
                (r + 0xc, m + 0xa50),
                (r + 0x14, m + 0xa58),
            ],
        ),
        (
            0x40,
            [
                (r + 0x10, m + 0xa64),
                (r + 0xc, m + 0xa60),
                (r + 0x14, m + 0xa68),
            ],
        ),
        (
            0x24,
            [
                (m + 0xa40, r + 0x18),
                (m + 0xa44, r + 0x1c),
                (r + 0x20, m + 0xa48),
            ],
        ),
        (
            0x34,
            [
                (r + 0x18, m + 0xa50),
                (m + 0xa54, r + 0x1c),
                (r + 0x20, m + 0xa58),
            ],
        ),
        (
            0x44,
            [
                (r + 0x18, m + 0xa60),
                (m + 0xa64, r + 0x1c),
                (r + 0x20, m + 0xa68),
            ],
        ),
    ];
    store_elements(e, stage, &elements);
    let translated = [
        (
            0x4c,
            [(r, m + 0xa70), (m + 0xa74, r + 4), (m + 0xa78, r + 8)],
        ),
        (
            0x50,
            [
                (r + 0xc, m + 0xa70),
                (m + 0xa74, r + 0x10),
                (r + 0x14, m + 0xa78),
            ],
        ),
        (
            0x54,
            [
                (m + 0xa74, r + 0x1c),
                (r + 0x18, m + 0xa70),
                (m + 0xa78, r + 0x20),
            ],
        ),
    ];
    store_translated(e, stage, translation, &translated);
    clear_column(e, stage);
}

// Typed from 00e80c50
pub fn pack_world_sphere_map_matrix(
    e: &mut Engine,
    rotation: u32,
    translation: u32,
    stage: u32,
    extra: u32,
    matrices: u32,
) {
    rotation_with_translation(e, rotation, translation, stage, extra, matrices, 0x30000, 2);
}

// Typed from 00e80de0
pub fn pack_world_cube_map_matrix(
    e: &mut Engine,
    rotation: u32,
    translation: u32,
    stage: u32,
    extra: u32,
    matrices: u32,
) {
    rotation_with_translation(e, rotation, translation, stage, extra, matrices, 0x30000, 3);
}

// Typed from 00e80f70
pub fn pack_camera_cube_map_matrix(
    e: &mut Engine,
    rotation: u32,
    translation: u32,
    stage: u32,
    extra: u32,
    matrices: u32,
) {
    rotation_with_translation(e, rotation, translation, stage, extra, matrices, 0x10000, 3);
}

// Typed from 00e81100
pub fn sdm_init(e: &mut Engine) {
    let old = e.mem.u32(SDM_NAME_GLOBAL);
    if old != SDM_NAME_LITERAL {
        let handle = e.call(GET_FIXED_STRING, &args![SDM_NAME_LITERAL]).u32();
        e.mem.set_u32(SDM_NAME_GLOBAL, handle);
        name_release(e, old);
    }
    for (index, function) in SHADER_MATRIX_FUNCTIONS.into_iter().enumerate() {
        let offset = u32::try_from(index).unwrap_or(0) * 4;
        e.mem.set_u32(SDM_MATRIX_FUNC_TABLE + offset, function);
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_1ac0, get_field_20(Ptr) -> u32),
        entry!(0x00e7_c680, get_rtti(Ptr) -> u32),
        entry!(0x00e7_c690, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(
            0x00e8_0640,
            scm_extra_data_add_entry(Ptr, u32, u32, u32, u32, u8)
        ),
        entry!(0x00e8_0690, sdm_shutdown()),
        entry!(0x00e8_06c0, destruct(Ptr)),
        entry!(
            0x00e8_07d0,
            setup_transform(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00e8_0860,
            pack_world_parallel_matrix(u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00e8_0a50,
            pack_world_perspective_matrix(u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00e8_0c50,
            pack_world_sphere_map_matrix(u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00e8_0de0,
            pack_world_cube_map_matrix(u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00e8_0f70,
            pack_camera_cube_map_matrix(u32, u32, u32, u32, u32)
        ),
        entry!(0x00e8_1100, sdm_init()),
    ]
}
