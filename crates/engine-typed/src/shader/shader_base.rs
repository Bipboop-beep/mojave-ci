//! BSShader: shader base.

use super::FAMILY;
use engine_core::prelude::*;

const SHADER_ROOT: u32 = 0x011f_9308;

const BS_SHADER_VTABLE: u32 = 0x010b_c618;

const CACHE_ROOT: u32 = 0x011f_9200;

const HDR_MACRO: u32 = 0x011f_941e;

const RENDERER: u32 = 0x011f_9508;

const VERTEX_SHADER_VTABLE: u32 = 0x010e_f87c;

const HDR_FOLDER: u32 = 0x010b_c608;

const DESTRUCT: u32 = 0x00b7_9930;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

use super::bs_shader::clear_pass as pass_pointer_clear;

use super::render_targets::construct_pointer_array;

fn get_file(e: &mut Engine, path: u32) -> u32 {
    typed_call!(
        crate::archives::FAMILY,
        0x00af_df20,
        crate::archives::finder::get_file_ov2(e, crate::word_as(path), 0, 0x4000, 0x20)
    )
}
// Typed from 00be0b30
pub fn construct_vertex(e: &mut Engine, this: Ptr, renderer: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00e8_97d0,
        crate::shader::d3d_shader_interface::program_construct(
            e,
            crate::word_as(base),
            crate::word_as(renderer),
            0
        )
    );
    e.mem.set_u8(base + 0x2c, 0);
    for offset in [0x30u32, 0x34, 0x38] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u32(base, VERTEX_SHADER_VTABLE);
    this
}

// Typed from 00be0c00
pub fn make_path(e: &mut Engine, file: Ptr, path: Ptr) {
    if path.addr() == 0 {
        return;
    }
    e.with_stack(0x2a4, |e, frame| {
        let frame = frame.addr();
        let extension = frame;
        let drive = frame + 8;
        let name = frame + 0x18;
        let root_folder = frame + 0x98;
        let file_folder = frame + 0x19c;
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_7f1e,
            crate::crt::ni_path::splitpath_s(
                e,
                crate::word_as(file),
                crate::word_as(drive),
                0x10,
                crate::word_as(file_folder),
                0x104,
                crate::word_as(name),
                0x80,
                crate::word_as(extension),
                8
            )
        );
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_7f1e,
            crate::crt::ni_path::splitpath_s(
                e,
                crate::word_as(SHADER_ROOT),
                crate::word_as(drive),
                0x10,
                crate::word_as(root_folder),
                0x104,
                0,
                0,
                0,
                0
            )
        );
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_6bd2,
            crate::crt::string::strcat_s(
                e,
                crate::word_as(root_folder),
                0x104,
                crate::word_as(file_folder)
            )
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_825b,
            crate::crt::unplaced_b_g5::makepath_s(
                e,
                crate::word_as(path),
                crate::word_as(0x104u32),
                crate::word_as(drive),
                crate::word_as(root_folder),
                crate::word_as(name),
                crate::word_as(extension)
            )
        );
    });
}

// Typed from 00be0cf0
pub fn setup_stage(e: &mut Engine, stage: Ptr, index: u32, mode: u32, sampler: u32, filter: bool) {
    let stage = stage.addr();
    let block = e.mem.u32(stage + 0x10);
    e.mem.set_u32(stage + 4, index);
    typed_call!(FAMILY, 0x00e8_8fc0, crate::shader::d3d_stage_state_pool::stage_state_set_render_state(e, crate::word_as(block), 0xb, crate::word_as(index), crate::word_as(0u32)); words block, 0xbu32, index, 0u32);
    for (state, value) in [(1u32, 1u32), (2, 2), (4, 1), (5, 2)] {
        let block = e.mem.u32(stage + 0x10);
        typed_call!(FAMILY, 0x00e8_8fc0, crate::shader::d3d_stage_state_pool::stage_state_set_render_state(e, crate::word_as(block), crate::word_as(state), crate::word_as(value), crate::word_as(0u32)); words block, state, value, 0u32);
    }
    let block = e.mem.u32(stage + 0x10);
    e.mem.set_u8(stage + 0x5e, 0);
    typed_call!(FAMILY, 0x00e8_8fc0, crate::shader::d3d_stage_state_pool::stage_state_set_render_state(e, crate::word_as(block), 0x18, 0, crate::word_as(0u32)); words block, 0x18u32, 0u32, 0u32);
    let stage_mode = if mode == 3 { 0u32 } else { 3 };
    typed_call!(
        FAMILY,
        0x00e7_de90,
        crate::shader::state::set_address_modes(
            e,
            crate::word_as(stage),
            crate::word_as(stage_mode)
        )
    );
    for state in [5u32, 6, 7] {
        let block = e.mem.u32(stage + 0x10);
        typed_call!(
            leaf::FAMILY,
            0x00e8_90c0,
            leaf::set_state_slot(e, block, state, sampler, 0u32, 0u32)
        );
    }
    let filter_mode = u32::from(filter) * 4 + 2;
    typed_call!(
        FAMILY,
        0x00e7_def0,
        crate::shader::state::set_filter_mode(
            e,
            crate::word_as(stage),
            crate::word_as(filter_mode)
        )
    );
}

// Typed from 00be0dc0
pub fn compile(e: &mut Engine, buffer: Ptr, source: Ptr, name: Ptr, _unused_3: u32) {
    let buffer = buffer.addr();
    if buffer == 0 || source.addr() == 0 {
        return;
    }
    if name.addr() == 0 {
        return;
    }
    let root = if e.global::<u8>(CACHE_ROOT) != 0 {
        CACHE_ROOT
    } else {
        SHADER_ROOT
    };
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_65a6,
        crate::crt::string_b::strcpy_s(e, crate::word_as(buffer), 0x104, crate::word_as(root))
    );
    if e.global::<u8>(HDR_MACRO) != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_6bd2,
            crate::crt::string::strcat_s(
                e,
                crate::word_as(buffer),
                0x104,
                crate::word_as(HDR_FOLDER)
            )
        );
    }
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_6bd2,
        crate::crt::string::strcat_s(e, crate::word_as(buffer), 0x104, crate::word_as(name))
    );
}

// Typed from 00be0f10
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, BS_SHADER_VTABLE);
    pass_pointer_clear(e, base + 0x5c);
    let renderer = e.global::<u32>(RENDERER);
    typed_call!(
        FAMILY,
        0x00e7_5340,
        crate::shader::dx9_renderer_ops::purge_and_unregister_d3d_shader(
            e,
            crate::word_as(renderer),
            crate::word_as(base)
        )
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base + 0x5c),
            4,
            crate::word_as(1u32),
            crate::word_as(DESTRUCT)
        )
    );
    typed_call!(
        FAMILY,
        0x00e7_c540,
        crate::shader::d3d_system_desc::default_shader_destruct(e, crate::word_as(base))
    );
}

// Typed from 00be0fb0
pub fn reset(e: &mut Engine, _this: Ptr, pass: u32) {
    if pass == 0 {
        return;
    }
    let count = e.mem.u32(pass + 0x18) as i32;
    let mut index = 0i32;
    while index < count {
        let stage = e.mem.u32(
            e.mem
                .u32(pass + 0x24)
                .wrapping_add(4 * u32::try_from(index).unwrap()),
        );
        if e.mem.u32(stage + 0xc) != 1 {
            e.mem.set_u32(stage + 8, 0);
        }
        index += 1;
    }
}

// Typed from 00be1eb0
pub fn include(
    e: &mut Engine,
    this: u32,
    _unused_1: u32,
    file_name: u32,
    _unused_3: u32,
    data: Ptr,
    size: Ptr,
) -> u32 {
    let base_path = e.mem.u32(this + 4);
    e.with_stack(0x108, |e, frame| {
        let flag = frame.addr();
        let path = flag + 4;
        typed_call!(
            crate::dispatch::FAMILY,
            0x00af_e830,
            crate::dispatch::unplaced_b_g4_a::fn_00afe830(e, base_path, file_name, path)
        );
        let file = get_file(e, path);
        if file == 0 {
            return 0x8000_4005;
        }
        if e.mem.u8(file + 0x2c) == 0 {
            e.vcall(file, 0, &args![1u32]);
            return 0x8000_4005;
        }
        let bytes = e.vcall(file, 0x28, &args![]).u32();
        let block = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, bytes]).u32();
        e.mem.set_u32(data.addr(), block);
        let read = e.mem.u32(file + 8);
        e.mem.set_u32(flag, 1);
        let got = e.call(read, &args![file, block, bytes, flag, 1u32]).u32();
        let position = e.mem.u32(file + 4).wrapping_add(got);
        e.mem.set_u32(file + 4, position);
        e.mem.set_u32(size.addr(), got);
        e.vcall(file, 0, &args![1u32]);
        0
    })
}

// Typed from 00be2200
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00e7_c6b0,
        crate::shader::d3d_default_shader::default_shader_construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, BS_SHADER_VTABLE);
    construct_pointer_array(e, base + 0x5c, 1, DESTRUCT);
    pass_pointer_clear(e, base + 0x5c);
    e.mem.set_u8(base + 0x64, 0);
    this
}
