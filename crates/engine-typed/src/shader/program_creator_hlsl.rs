//! `NiD3DShaderProgramCreatorHLSL`, `NiD3DShaderProgram`, `NiD3DVertexShader`, `NiD3DPixelShader`,
//! `NiD3DHLSLVertexShader` and `NiD3DHLSLPixelShader` methods (`gamebryo-053`).
//!
//! No floating-point maths; all operations are pointer, string, COM and D3DX wrapper calls in
//! guest memory.

use super::dx9_renderer::call_ni_alloc;
use super::layout::{
    NiD3DHLSLPixelShader, NiD3DHLSLVertexShader, NiD3DPixelShader, NiD3DShaderProgram,
    NiD3DShaderProgramCreatorHLSL, NiD3DVertexShader,
};
use super::program_factory::{
    alloc_cstr_copy, com_add_ref, com_release, copy_cstr, cstr_len, delete_virtual,
    free_sized_if_deleting, is_null_or_empty_global, ni_alloc_bytes, ni_free_bytes,
    resolve_shader_file_name, REPORT_ERROR,
};
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// Non-native callees kept as `e.call`.
const CREATE_D3D_VERTEX_SHADER: u32 = 0x00e9_8890;
const CREATE_D3D_PIXEL_SHADER: u32 = 0x00e9_88d0;
const D3DX_COMPILE_SHADER: u32 = 0x00ee_6e0a;
const D3DX_GET_SHADER_CONSTANT_TABLE: u32 = 0x00ee_6e40;
const IMPORT_D3DX_GET_VERTEX_SHADER_PROFILE: u32 = 0x00fd_f3f0;

/// `NiD3DShaderProgramCreator` static globals (`0126fa24`..`0126fa2c`).
const UNIVERSAL_CREATION_FLAGS: u32 = 0x0126_fa24;
const CREATOR_DEVICE: u32 = 0x0126_fa28;
const CREATOR_RENDERER: u32 = 0x0126_fa2c;

/// `.rdata` string constants and error format strings.
const DEFAULT_ENTRY_POINT: u32 = 0x0109_4d90;
const FAILED_CREATE_VERTEX_SHADER: u32 = 0x010f_1258;
const FAILED_CREATE_PIXEL_SHADER: u32 = 0x010f_1280;
const INVALID_SHADER_FILE_NAME: u32 = 0x010f_12a8;
const FAILED_COMPILE_FILE: u32 = 0x010f_12c4;
const FAILED_COMPILE_FILE_MESSAGES: u32 = 0x010f_1304;
const FAILED_FIND_FILE: u32 = 0x010f_1338;
const INVALID_SHADER_BUFFER: u32 = 0x010f_1360;
const FAILED_ASSEMBLE_BUFFER: u32 = 0x010f_1378;
const FAILED_ASSEMBLE_BUFFER_MESSAGES: u32 = 0x010f_13b8;

/// Vtables and RTTI records.
const HLSL_PIXEL_SHADER_VTABLE: u32 = 0x010f_10f4;
const HLSL_VERTEX_SHADER_VTABLE: u32 = 0x010f_119c;
const PIXEL_SHADER_RTTI: u32 = 0x0126_f9ac;
const VERTEX_SHADER_RTTI: u32 = 0x0126_f9b4;
const HLSL_PIXEL_SHADER_RTTI: u32 = 0x0126_fa40;
const HLSL_VERTEX_SHADER_RTTI: u32 = 0x0126_fa48;

/// Object sizes, stack sizes, offsets and program type codes.
const PIXEL_SHADER_SIZE: u32 = 0x30;
const VERTEX_SHADER_SIZE: u32 = 0x3c;
const HLSL_PIXEL_SHADER_SIZE: u32 = 0x3c;
const HLSL_VERTEX_SHADER_SIZE: u32 = 0x48;
const PROGRAM_TYPE_VERTEX: u32 = 0;
const PROGRAM_TYPE_PIXEL: u32 = 2;
const WORD_SIZE: u32 = 4;
const PATH_BUFFER_SIZE: u32 = 0x104;
const LOAD_FILE_FRAME_SIZE: u32 = PATH_BUFFER_SIZE + WORD_SIZE * 2;
const ERROR_KIND_SHADER: u32 = 1;

const PROGRAM_NAME_OFFSET: u32 = 0x0c;
const SHADER_PROGRAM_NAME_OFFSET: u32 = 0x10;
const HLSL_PS_ENTRY_OFFSET: u32 = 0x30;
const HLSL_PS_TARGET_OFFSET: u32 = 0x34;
const HLSL_PS_TABLE_OFFSET: u32 = 0x38;
const HLSL_VS_ENTRY_OFFSET: u32 = 0x3c;
const HLSL_VS_TARGET_OFFSET: u32 = 0x40;
const HLSL_VS_TABLE_OFFSET: u32 = 0x44;

/// Virtual slots on `ID3DXBuffer`, `NiD3DShaderProgram` and its HLSL subclasses.
const SLOT_BUF_GET_POINTER: u32 = 0x0c;
const SLOT_BUF_GET_SIZE: u32 = 0x10;
const SLOT_SET_NAME: u32 = 0x54;
const SLOT_SET_PROGRAM_NAME: u32 = 0x5c;
const SLOT_GET_CODE: u32 = 0x64;
const SLOT_SET_CODE: u32 = 0x68;
const SLOT_SET_CREATOR: u32 = 0x70;
const SLOT_VS_GET_USAGE: u32 = 0x7c;
const SLOT_VS_SET_USAGE: u32 = 0x80;
const SLOT_PS_SET_HANDLE: u32 = 0x80;
const SLOT_VS_SET_HANDLE: u32 = 0x88;
const SLOT_VS_GET_DECLARATION: u32 = 0x8c;
const SLOT_PS_SET_ENTRY_POINT: u32 = 0x90;
const SLOT_PS_SET_SHADER_TARGET: u32 = 0x98;
const SLOT_VS_SET_SOFTWARE_VP: u32 = 0x98;
const SLOT_PS_SET_CONSTANT_TABLE: u32 = 0xa0;
const SLOT_VS_SET_ENTRY_POINT: u32 = 0xa8;
const SLOT_VS_SET_SHADER_TARGET: u32 = 0xb0;
const SLOT_VS_SET_CONSTANT_TABLE: u32 = 0xb8;

#[inline(always)]
fn guest_memcpy(e: &mut Engine, dst: u32, src: u32, size: u32) {
    let _ = typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(e, dst, src, size)
    );
}

#[inline(always)]
fn entry_point_or_main(entry_point: u32) -> u32 {
    if entry_point == 0 {
        DEFAULT_ENTRY_POINT
    } else {
        entry_point
    }
}

/// Vertex shader target, defaulting to `D3DXGetVertexShaderProfile` (`00ee6e2e`) when null.
fn vertex_target_or_profile(e: &mut Engine, shader_target: u32) -> u32 {
    if shader_target == 0 {
        let device = e.global::<u32>(CREATOR_DEVICE);
        typed_call!(
            FAMILY,
            0x00ee_6e2e,
            d3dx_get_vertex_shader_profile(e, device)
        )
    } else {
        shader_target
    }
}

/// Pixel shader target, defaulting to `D3DXGetPixelShaderProfile` (`00ee6e28`) when null.
fn pixel_target_or_profile(e: &mut Engine, shader_target: u32) -> u32 {
    if shader_target == 0 {
        let device = e.global::<u32>(CREATOR_DEVICE);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00ee_6e28,
            crate::dispatch::forward::forward_70(e, device)
        )
        .addr()
    } else {
        shader_target
    }
}

/// Shared body for `NiD3DShaderProgram::SetName` (`00be0920`) and `SetShaderProgramName`
/// (`00be09e0`): reuses the held block when it is already long enough, frees and clears for null
/// or empty strings.
fn set_program_string(e: &mut Engine, field: u32, name: u32) {
    if is_null_or_empty_global(e, name) {
        let held = e.mem.u32(field);
        ni_free_bytes(e, held);
        e.mem.set_u32(field, 0);
        return;
    }
    let size = cstr_len(e, name).wrapping_add(1);
    let held = e.mem.u32(field);
    if held != 0 && cstr_len(e, held) < size {
        ni_free_bytes(e, held);
        e.mem.set_u32(field, 0);
    }
    if e.mem.u32(field) == 0 {
        let block = ni_alloc_bytes(e, size);
        e.mem.set_u32(field, block);
    }
    let block = e.mem.u32(field);
    copy_cstr(e, block, size, name);
}

/// Shared body for HLSL entry-point (`clear_when_empty = true`) and shader-target
/// (`clear_when_empty = false`, matching the executable which leaves the freed pointer on empty).
fn replace_hlsl_string(e: &mut Engine, field: u32, value: u32, clear_when_empty: bool) {
    let held = e.mem.u32(field);
    if held == value {
        return;
    }
    ni_free_bytes(e, held);
    if value != 0 && e.mem.u8(value) != 0 {
        let block = alloc_cstr_copy(e, value);
        e.mem.set_u32(field, block);
    } else if clear_when_empty {
        e.mem.set_u32(field, 0);
    }
}

/// Shared body for HLSL `SetConstantTable` (`00e95dc0` and `00e95ef0`).
fn replace_constant_table(e: &mut Engine, field: u32, table: u32) {
    let held = e.mem.u32(field);
    if held == table {
        return;
    }
    if held != 0 {
        com_release(e, held);
    }
    e.mem.set_u32(field, table);
    if table != 0 {
        com_add_ref(e, table);
    }
}

/// Inlined `NiD3DHLSLVertexShader` constructor body shared by `00e95f20`, `00e96610`, `00e967d0`.
fn construct_hlsl_vertex_shader(e: &mut Engine, shader: Ptr<NiD3DHLSLVertexShader>) {
    let renderer = e.global::<u32>(CREATOR_RENDERER);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e8_97d0,
        crate::shader::d3d_shader_interface::program_construct(
            e,
            crate::word_as(shader),
            crate::word_as(renderer),
            crate::word_as(PROGRAM_TYPE_VERTEX)
        )
    );
    e.set(shader, NiD3DHLSLVertexShader::m_bSoftwareVP, 0);
    e.set(shader, NiD3DHLSLVertexShader::m_uiUsage, 0);
    e.set(shader, NiD3DHLSLVertexShader::m_hShader, 0);
    e.set(shader, NiD3DHLSLVertexShader::m_hDecl, 0);
    e.mem.set_u32(shader.addr(), HLSL_VERTEX_SHADER_VTABLE);
    e.set(shader, NiD3DHLSLVertexShader::m_pcEntryPoint, 0);
    e.set(shader, NiD3DHLSLVertexShader::m_pcShaderTarget, 0);
    e.set(shader, NiD3DHLSLVertexShader::m_pkConstantTable, 0);
}

/// Inlined `NiD3DHLSLPixelShader` constructor body shared by `00e96100`, `00e96990`, `00e96b10`.
fn construct_hlsl_pixel_shader(e: &mut Engine, shader: Ptr<NiD3DHLSLPixelShader>) {
    let renderer = e.global::<u32>(CREATOR_RENDERER);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e8_97d0,
        crate::shader::d3d_shader_interface::program_construct(
            e,
            crate::word_as(shader),
            crate::word_as(renderer),
            crate::word_as(PROGRAM_TYPE_PIXEL)
        )
    );
    e.set(shader, NiD3DHLSLPixelShader::m_hShader, 0);
    e.mem.set_u32(shader.addr(), HLSL_PIXEL_SHADER_VTABLE);
    e.set(shader, NiD3DHLSLPixelShader::m_pcEntryPoint, 0);
    e.set(shader, NiD3DHLSLPixelShader::m_pcShaderTarget, 0);
    e.set(shader, NiD3DHLSLPixelShader::m_pkConstantTable, 0);
}

/// Common shader-program prefix setters (`SetName`, `SetShaderProgramName`, `SetCode`, `SetCreator`).
fn fill_program_common(
    e: &mut Engine,
    shader: u32,
    creator: u32,
    name: u32,
    program_name: u32,
    code_size: u32,
    code_ptr: u32,
) {
    e.vcall(shader, SLOT_SET_NAME, &[name]);
    e.vcall(shader, SLOT_SET_PROGRAM_NAME, &[program_name]);
    e.vcall(shader, SLOT_SET_CODE, &[code_size, code_ptr]);
    e.vcall(shader, SLOT_SET_CREATOR, &[creator]);
}

/// Releases the temporary constant table reference held in `table_slot` after assigning it.
fn assign_and_release_table(e: &mut Engine, shader: u32, table_slot: u32, set_slot: u32) {
    let held = e.mem.u32(table_slot);
    e.vcall(shader, set_slot, &[held]);
    let held = e.mem.u32(table_slot);
    if held != 0 {
        com_release(e, held);
    }
}

#[allow(clippy::too_many_arguments)]
fn fill_vertex_shader(
    e: &mut Engine,
    shader: u32,
    creator: u32,
    name: u32,
    program_name: u32,
    code: (u32, u32),
    handle: u32,
    usage: u32,
    software_vp: u32,
    entry_point: u32,
    shader_target: u32,
    table_slot: u32,
) {
    fill_program_common(e, shader, creator, name, program_name, code.0, code.1);
    e.vcall(shader, SLOT_VS_SET_HANDLE, &[handle]);
    e.vcall(shader, SLOT_VS_SET_USAGE, &[usage]);
    e.vcall(shader, SLOT_VS_SET_SOFTWARE_VP, &[software_vp]);
    e.vcall(shader, SLOT_VS_SET_ENTRY_POINT, &[entry_point]);
    e.vcall(shader, SLOT_VS_SET_SHADER_TARGET, &[shader_target]);
    assign_and_release_table(e, shader, table_slot, SLOT_VS_SET_CONSTANT_TABLE);
}

#[allow(clippy::too_many_arguments)]
fn fill_pixel_shader(
    e: &mut Engine,
    shader: u32,
    creator: u32,
    name: u32,
    program_name: u32,
    code: (u32, u32),
    handle: u32,
    entry_point: u32,
    shader_target: u32,
    table_slot: u32,
) {
    fill_program_common(e, shader, creator, name, program_name, code.0, code.1);
    e.vcall(shader, SLOT_PS_SET_HANDLE, &[handle]);
    e.vcall(shader, SLOT_PS_SET_ENTRY_POINT, &[entry_point]);
    e.vcall(shader, SLOT_PS_SET_SHADER_TARGET, &[shader_target]);
    assign_and_release_table(e, shader, table_slot, SLOT_PS_SET_CONSTANT_TABLE);
}

/// Shared compile-failure reporting and COM buffer cleanup for `00e962a0` and `00e964a0`.
fn report_compile_failure(
    e: &mut Engine,
    shader_slot: u32,
    errors_slot: u32,
    entry_point: u32,
    source: Option<u32>,
    recoverable: u32,
    formats: (u32, u32),
) {
    let errors = e.mem.u32(errors_slot);
    let mut copy = 0u32;
    if errors != 0 {
        let text = e.vcall(errors, SLOT_BUF_GET_POINTER, &[]).u32();
        if text != 0 {
            let errors = e.mem.u32(errors_slot);
            let size = e.vcall(errors, SLOT_BUF_GET_SIZE, &[]).u32();
            copy = ni_alloc_bytes(e, size);
            let _ = typed_call!(
                crate::magic::FAMILY,
                0x0040_4d80,
                crate::magic::lifecycle::effectitem_query(e, Ptr::new(copy), size, Ptr::new(text))
            );
            match source {
                Some(file) => e.call(
                    REPORT_ERROR,
                    &args![
                        ERROR_KIND_SHADER,
                        recoverable,
                        formats.1,
                        entry_point,
                        file,
                        copy
                    ],
                ),
                None => e.call(
                    REPORT_ERROR,
                    &args![ERROR_KIND_SHADER, recoverable, formats.1, entry_point, copy],
                ),
            };
        }
        let errors = e.mem.u32(errors_slot);
        com_release(e, errors);
    } else {
        match source {
            Some(file) => e.call(
                REPORT_ERROR,
                &args![ERROR_KIND_SHADER, recoverable, formats.0, entry_point, file],
            ),
            None => e.call(
                REPORT_ERROR,
                &args![ERROR_KIND_SHADER, recoverable, formats.0, entry_point],
            ),
        };
    }
    ni_free_bytes(e, copy);
    let shader_buffer = e.mem.u32(shader_slot);
    if shader_buffer != 0 {
        com_release(e, shader_buffer);
    }
}

/// Shared compile-success buffer copy and COM cleanup for `00e962a0` and `00e964a0`.
fn keep_compiled_code(
    e: &mut Engine,
    shader_slot: u32,
    errors_slot: u32,
    code_out: u32,
    size_out: u32,
) {
    let shader_buffer = e.mem.u32(shader_slot);
    let size = e.vcall(shader_buffer, SLOT_BUF_GET_SIZE, &[]).u32();
    e.mem.set_u32(size_out, size);
    let block = ni_alloc_bytes(e, size);
    e.mem.set_u32(code_out, block);
    let shader_buffer = e.mem.u32(shader_slot);
    let size = e.mem.u32(size_out);
    let source = e.vcall(shader_buffer, SLOT_BUF_GET_POINTER, &[]).u32();
    let block = e.mem.u32(code_out);
    guest_memcpy(e, block, source, size);
    let shader_buffer = e.mem.u32(shader_slot);
    com_release(e, shader_buffer);
    let errors = e.mem.u32(errors_slot);
    if errors != 0 {
        com_release(e, errors);
    }
}

/// Shared creation body for `CreateVertexShaderFromFile` (`00e96610`) and
/// `CreateVertexShaderFromBuffer` (`00e967d0`).
#[allow(clippy::too_many_arguments)]
fn create_vertex_shader_loaded(
    e: &mut Engine,
    this: Ptr<NiD3DShaderProgramCreatorHLSL>,
    name: u32,
    program_name: u32,
    entry_point: u32,
    shader_target: u32,
    declaration: u32,
    usage: u32,
    software_vp: u32,
    recoverable: u32,
    load_code: impl FnOnce(&mut Engine, u32, u32, u32, u32, u32) -> bool,
) -> Ptr<NiD3DHLSLVertexShader> {
    let raw = call_ni_alloc(e, HLSL_VERTEX_SHADER_SIZE);
    if raw == 0 {
        return Ptr::NULL;
    }
    let shader = Ptr::<NiD3DHLSLVertexShader>::new(raw);
    construct_hlsl_vertex_shader(e, shader);
    e.with_stack(WORD_SIZE * 4, |e, locals| {
        let code = locals.addr();
        let table = code.wrapping_add(WORD_SIZE);
        let size = table.wrapping_add(WORD_SIZE);
        for local in [size, code, table] {
            e.mem.set_u32(local, 0);
        }
        let declaration_slot = size.wrapping_add(WORD_SIZE);
        e.mem.set_u32(declaration_slot, declaration);
        let entry_point = entry_point_or_main(entry_point);
        let shader_target = vertex_target_or_profile(e, shader_target);
        if !load_code(e, entry_point, shader_target, code, size, table) {
            delete_virtual(e, raw);
            return Ptr::NULL;
        }
        let code_block = e.mem.u32(code);
        let handle = e
            .call(
                CREATE_D3D_VERTEX_SHADER,
                &args![
                    this,
                    code_block,
                    declaration_slot,
                    usage,
                    0u32,
                    0u32,
                    software_vp
                ],
            )
            .u32();
        if handle == 0 {
            e.call(
                REPORT_ERROR,
                &args![
                    ERROR_KIND_SHADER,
                    recoverable,
                    FAILED_CREATE_VERTEX_SHADER,
                    name
                ],
            );
            delete_virtual(e, raw);
            return Ptr::NULL;
        }
        let code_pair = (e.mem.u32(size), e.mem.u32(code));
        fill_vertex_shader(
            e,
            raw,
            this.addr(),
            name,
            program_name,
            code_pair,
            handle,
            usage,
            software_vp,
            entry_point,
            shader_target,
            table,
        );
        shader
    })
}

/// Shared creation body for `CreatePixelShaderFromFile` (`00e96990`) and
/// `CreatePixelShaderFromBuffer` (`00e96b10`).
#[allow(clippy::too_many_arguments)]
fn create_pixel_shader_loaded(
    e: &mut Engine,
    this: Ptr<NiD3DShaderProgramCreatorHLSL>,
    name: u32,
    program_name: u32,
    entry_point: u32,
    shader_target: u32,
    recoverable: u32,
    load_code: impl FnOnce(&mut Engine, u32, u32, u32, u32, u32) -> bool,
) -> Ptr<NiD3DHLSLPixelShader> {
    let raw = call_ni_alloc(e, HLSL_PIXEL_SHADER_SIZE);
    if raw == 0 {
        return Ptr::NULL;
    }
    let shader = Ptr::<NiD3DHLSLPixelShader>::new(raw);
    construct_hlsl_pixel_shader(e, shader);
    e.with_stack(WORD_SIZE * 3, |e, locals| {
        let code = locals.addr();
        let table = code.wrapping_add(WORD_SIZE);
        let size = table.wrapping_add(WORD_SIZE);
        for local in [size, code, table] {
            e.mem.set_u32(local, 0);
        }
        let entry_point = entry_point_or_main(entry_point);
        let shader_target = pixel_target_or_profile(e, shader_target);
        if !load_code(e, entry_point, shader_target, code, size, table) {
            delete_virtual(e, raw);
            return Ptr::NULL;
        }
        let code_block = e.mem.u32(code);
        let handle = e
            .call(CREATE_D3D_PIXEL_SHADER, &args![this, code_block])
            .u32();
        if handle == 0 {
            e.call(
                REPORT_ERROR,
                &args![
                    ERROR_KIND_SHADER,
                    recoverable,
                    FAILED_CREATE_PIXEL_SHADER,
                    name
                ],
            );
            delete_virtual(e, raw);
            return Ptr::NULL;
        }
        let code_pair = (e.mem.u32(size), e.mem.u32(code));
        fill_pixel_shader(
            e,
            raw,
            this.addr(),
            name,
            program_name,
            code_pair,
            handle,
            entry_point,
            shader_target,
            table,
        );
        shader
    })
}

// Typed from 00be0920
pub fn set_name(e: &mut Engine, this: Ptr<NiD3DShaderProgram>, name: u32) {
    set_program_string(e, this.addr().wrapping_add(PROGRAM_NAME_OFFSET), name);
}

// Typed from 00be09e0
pub fn set_shader_program_name(e: &mut Engine, this: Ptr<NiD3DShaderProgram>, name: u32) {
    set_program_string(
        e,
        this.addr().wrapping_add(SHADER_PROGRAM_NAME_OFFSET),
        name,
    );
}

// Typed from 00be0aa0
pub fn get_code(e: &mut Engine, this: Ptr<NiD3DShaderProgram>) -> u32 {
    e.get(this, NiD3DShaderProgram::m_pvCode)
}

// Typed from 00be0ab0
pub fn set_code(e: &mut Engine, this: Ptr<NiD3DShaderProgram>, size: u32, code: u32) {
    e.set(this, NiD3DShaderProgram::m_uiCodeSize, size);
    e.set(this, NiD3DShaderProgram::m_pvCode, code);
}

// Typed from 00be0ad0
pub fn get_creator(e: &mut Engine, this: Ptr<NiD3DShaderProgram>) -> u32 {
    e.get(this, NiD3DShaderProgram::m_pkCreator)
}

// Typed from 00be0ae0
pub fn pixel_shader_get_rtti(_e: &mut Engine) -> u32 {
    PIXEL_SHADER_RTTI
}

// Typed from 00be0af0
pub fn pixel_shader_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiD3DPixelShader>,
    flags: u32,
) -> Ptr<NiD3DPixelShader> {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e8_9970,
        crate::shader::d3d_hlsl_shaders::pixel_shader_destruct(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, PIXEL_SHADER_SIZE)
}

// Typed from 00be0b10
pub fn pixel_shader_get_handle(e: &mut Engine, this: Ptr<NiD3DPixelShader>) -> u32 {
    e.get(this, NiD3DPixelShader::m_hShader)
}

// Typed from 00be0b20
pub fn pixel_shader_set_handle(e: &mut Engine, this: Ptr<NiD3DPixelShader>, handle: u32) {
    e.set(this, NiD3DPixelShader::m_hShader, handle);
}

// Typed from 00be0b60
pub fn vertex_shader_get_rtti(_e: &mut Engine) -> u32 {
    VERTEX_SHADER_RTTI
}

// Typed from 00be0b70
pub fn vertex_shader_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiD3DVertexShader>,
    flags: u32,
) -> Ptr<NiD3DVertexShader> {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e8_9b70,
        crate::shader::d3d_shader_interface::vertex_shader_destruct(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, VERTEX_SHADER_SIZE)
}

// Typed from 00be0b90
pub fn vertex_shader_get_usage(e: &mut Engine, this: Ptr<NiD3DVertexShader>) -> u32 {
    e.get(this, NiD3DVertexShader::m_uiUsage)
}

// Typed from 00be0ba0
pub fn vertex_shader_set_usage(e: &mut Engine, this: Ptr<NiD3DVertexShader>, usage: u32) {
    e.set(this, NiD3DVertexShader::m_uiUsage, usage);
}

// Typed from 00be0bb0
pub fn vertex_shader_set_handle(e: &mut Engine, this: Ptr<NiD3DVertexShader>, handle: u32) {
    e.set(this, NiD3DVertexShader::m_hShader, handle);
}

// Typed from 00be0bc0
pub fn vertex_shader_get_declaration(e: &mut Engine, this: Ptr<NiD3DVertexShader>) -> u32 {
    e.get(this, NiD3DVertexShader::m_hDecl)
}

// Typed from 00be0bd0
pub fn vertex_shader_set_declaration(
    e: &mut Engine,
    this: Ptr<NiD3DVertexShader>,
    declaration: u32,
) {
    e.set(this, NiD3DVertexShader::m_hDecl, declaration);
}

// Typed from 00be0be0
pub fn vertex_shader_get_software_vp(e: &mut Engine, this: Ptr<NiD3DVertexShader>) -> u8 {
    e.get(this, NiD3DVertexShader::m_bSoftwareVP)
}

// Typed from 00be0bf0
pub fn vertex_shader_set_software_vp(e: &mut Engine, this: Ptr<NiD3DVertexShader>, value: u8) {
    e.set(this, NiD3DVertexShader::m_bSoftwareVP, value);
}

// Typed from 00cc0760
pub fn get_name(e: &mut Engine, this: Ptr<NiD3DShaderProgram>) -> u32 {
    e.get(this, NiD3DShaderProgram::m_pszName)
}

// Typed from 00e8bf90
pub fn hlsl_vertex_shader_get_entry_point(e: &mut Engine, this: Ptr<NiD3DHLSLVertexShader>) -> u32 {
    e.get(this, NiD3DHLSLVertexShader::m_pcEntryPoint)
}

// Typed from 00e95ba0
pub fn recreate_vertex_shader(
    e: &mut Engine,
    this: Ptr<NiD3DShaderProgramCreatorHLSL>,
    shader: Ptr,
) -> bool {
    let shader = shader.addr();
    let code = e.vcall(shader, SLOT_GET_CODE, &[]).u32();
    if code == 0 {
        return false;
    }
    let declaration = e.vcall(shader, SLOT_VS_GET_DECLARATION, &[]).u32();
    e.with_stack(WORD_SIZE * 2, |e, locals| {
        let declaration_slot = locals.addr();
        // The executable reuses the `shader` argument slot for the constant-table out parameter.
        let table_slot = declaration_slot.wrapping_add(WORD_SIZE);
        e.mem.set_u32(declaration_slot, declaration);
        e.mem.set_u32(table_slot, shader);
        let usage = e.vcall(shader, SLOT_VS_GET_USAGE, &[]).u32();
        let handle = e
            .call(
                CREATE_D3D_VERTEX_SHADER,
                &args![this, code, declaration_slot, usage, 0u32, 0u32, 0u32],
            )
            .u32();
        if handle == 0 {
            return false;
        }
        e.vcall(shader, SLOT_VS_SET_HANDLE, &[handle]);
        let result = e
            .call(D3DX_GET_SHADER_CONSTANT_TABLE, &args![code, table_slot])
            .i32();
        if result >= 0 {
            let table = e.mem.u32(table_slot);
            e.vcall(shader, SLOT_VS_SET_CONSTANT_TABLE, &[table]);
        }
        let table = e.mem.u32(table_slot);
        if table != 0 {
            com_release(e, table);
        }
        true
    })
}

// Typed from 00e95c40
pub fn recreate_pixel_shader(
    e: &mut Engine,
    this: Ptr<NiD3DShaderProgramCreatorHLSL>,
    shader: Ptr,
) -> bool {
    let shader = shader.addr();
    let code = e.vcall(shader, SLOT_GET_CODE, &[]).u32();
    if code == 0 {
        return false;
    }
    let handle = engine_core::typed_call!(crate::shader::FAMILY, 0x00e9_88d0, crate::shader::d3d_program_creators::create_pixel_shader(e, crate::word_as(this), crate::word_as(code)); registers this, code).u32();
    if handle == 0 {
        return false;
    }
    e.vcall(shader, SLOT_PS_SET_HANDLE, &[handle]);
    e.with_stack(WORD_SIZE, |e, table_slot| {
        // The executable reuses the `shader` argument slot for the constant-table out parameter.
        let table_slot = table_slot.addr();
        e.mem.set_u32(table_slot, shader);
        let result = e
            .call(D3DX_GET_SHADER_CONSTANT_TABLE, &args![code, table_slot])
            .i32();
        if result >= 0 {
            let table = e.mem.u32(table_slot);
            e.vcall(shader, SLOT_PS_SET_CONSTANT_TABLE, &[table]);
        }
        let table = e.mem.u32(table_slot);
        if table != 0 {
            com_release(e, table);
        }
    });
    true
}

// Typed from 00e95cc0
pub fn hlsl_pixel_shader_get_rtti(_e: &mut Engine) -> u32 {
    HLSL_PIXEL_SHADER_RTTI
}

// Typed from 00e95cd0
pub fn hlsl_pixel_shader_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiD3DHLSLPixelShader>,
    flags: u32,
) -> Ptr<NiD3DHLSLPixelShader> {
    typed_call!(FAMILY, 0x00e9_6c90, hlsl_pixel_shader_destruct(e, this));
    free_sized_if_deleting(e, this, flags, HLSL_PIXEL_SHADER_SIZE)
}

// Typed from 00e95cf0
pub fn hlsl_pixel_shader_set_entry_point(
    e: &mut Engine,
    this: Ptr<NiD3DHLSLPixelShader>,
    entry_point: u32,
) {
    replace_hlsl_string(
        e,
        this.addr().wrapping_add(HLSL_PS_ENTRY_OFFSET),
        entry_point,
        true,
    );
}

// Typed from 00e95d50
pub fn hlsl_pixel_shader_get_shader_target(e: &mut Engine, this: Ptr<NiD3DHLSLPixelShader>) -> u32 {
    e.get(this, NiD3DHLSLPixelShader::m_pcShaderTarget)
}

// Typed from 00e95d60
pub fn hlsl_pixel_shader_set_shader_target(
    e: &mut Engine,
    this: Ptr<NiD3DHLSLPixelShader>,
    target: u32,
) {
    replace_hlsl_string(
        e,
        this.addr().wrapping_add(HLSL_PS_TARGET_OFFSET),
        target,
        false,
    );
}

// Typed from 00e95dc0
pub fn hlsl_pixel_shader_set_constant_table(
    e: &mut Engine,
    this: Ptr<NiD3DHLSLPixelShader>,
    table: u32,
) {
    replace_constant_table(e, this.addr().wrapping_add(HLSL_PS_TABLE_OFFSET), table);
}

// Typed from 00e95df0
pub fn hlsl_vertex_shader_get_rtti(_e: &mut Engine) -> u32 {
    HLSL_VERTEX_SHADER_RTTI
}

// Typed from 00e95e00
pub fn hlsl_vertex_shader_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiD3DHLSLVertexShader>,
    flags: u32,
) -> Ptr<NiD3DHLSLVertexShader> {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e9_71d0,
        crate::shader::d3d_renderer_helpers::hlsl_vertex_shader_destruct(e, crate::word_as(this))
    );
    free_sized_if_deleting(e, this, flags, HLSL_VERTEX_SHADER_SIZE)
}

// Typed from 00e95e20
pub fn hlsl_vertex_shader_set_entry_point(
    e: &mut Engine,
    this: Ptr<NiD3DHLSLVertexShader>,
    entry_point: u32,
) {
    replace_hlsl_string(
        e,
        this.addr().wrapping_add(HLSL_VS_ENTRY_OFFSET),
        entry_point,
        true,
    );
}

// Typed from 00e95e80
pub fn hlsl_vertex_shader_set_shader_target(
    e: &mut Engine,
    this: Ptr<NiD3DHLSLVertexShader>,
    target: u32,
) {
    replace_hlsl_string(
        e,
        this.addr().wrapping_add(HLSL_VS_TARGET_OFFSET),
        target,
        false,
    );
}

// Typed from 00e95ee0
pub fn hlsl_vertex_shader_get_constant_table(
    e: &mut Engine,
    this: Ptr<NiD3DHLSLVertexShader>,
) -> u32 {
    e.get(this, NiD3DHLSLVertexShader::m_pkConstantTable)
}

// Typed from 00e95ef0
pub fn hlsl_vertex_shader_set_constant_table(
    e: &mut Engine,
    this: Ptr<NiD3DHLSLVertexShader>,
    table: u32,
) {
    replace_constant_table(e, this.addr().wrapping_add(HLSL_VS_TABLE_OFFSET), table);
}

// Typed from 00e95f20
#[allow(clippy::too_many_arguments)]
pub fn create_vertex_shader_from_d3dx_buffer(
    e: &mut Engine,
    this: Ptr<NiD3DShaderProgramCreatorHLSL>,
    buffer: u32,
    code_size: u32,
    name: u32,
    entry_point: u32,
    shader_target: u32,
    declaration: u32,
    usage: u32,
    software_vp: u32,
    recoverable: u32,
) -> Ptr<NiD3DHLSLVertexShader> {
    let raw = call_ni_alloc(e, HLSL_VERTEX_SHADER_SIZE);
    if raw == 0 {
        return Ptr::NULL;
    }
    let shader = Ptr::<NiD3DHLSLVertexShader>::new(raw);
    construct_hlsl_vertex_shader(e, shader);
    e.with_stack(WORD_SIZE * 2, |e, locals| {
        let table = locals.addr();
        let declaration_slot = table.wrapping_add(WORD_SIZE);
        e.mem.set_u32(declaration_slot, declaration);
        e.mem.set_u32(table, 0);
        let code = e.vcall(buffer, SLOT_BUF_GET_POINTER, &[]).u32();
        let result = e
            .call(D3DX_GET_SHADER_CONSTANT_TABLE, &args![code, table])
            .i32();
        if result < 0 {
            return Ptr::NULL;
        }
        let entry_point = entry_point_or_main(entry_point);
        let shader_target = vertex_target_or_profile(e, shader_target);
        let code = e.vcall(buffer, SLOT_BUF_GET_POINTER, &[]).u32();
        let handle = e
            .call(
                CREATE_D3D_VERTEX_SHADER,
                &args![this, code, declaration_slot, usage, 0u32, 0u32, software_vp],
            )
            .u32();
        if handle == 0 {
            e.call(
                REPORT_ERROR,
                &args![
                    ERROR_KIND_SHADER,
                    recoverable,
                    FAILED_CREATE_VERTEX_SHADER,
                    name
                ],
            );
            delete_virtual(e, raw);
            return Ptr::NULL;
        }
        let block = ni_alloc_bytes(e, code_size);
        let size = e.vcall(buffer, SLOT_BUF_GET_SIZE, &[]).u32();
        let source = e.vcall(buffer, SLOT_BUF_GET_POINTER, &[]).u32();
        guest_memcpy(e, block, source, size);
        fill_vertex_shader(
            e,
            raw,
            this.addr(),
            name,
            0,
            (code_size, block),
            handle,
            usage,
            software_vp,
            entry_point,
            shader_target,
            table,
        );
        shader
    })
}

// Typed from 00e96100
#[allow(clippy::too_many_arguments)]
pub fn create_pixel_shader_from_d3dx_buffer(
    e: &mut Engine,
    this: Ptr<NiD3DShaderProgramCreatorHLSL>,
    buffer: u32,
    code_size: u32,
    name: u32,
    entry_point: u32,
    shader_target: u32,
    recoverable: u32,
) -> Ptr<NiD3DHLSLPixelShader> {
    let raw = call_ni_alloc(e, HLSL_PIXEL_SHADER_SIZE);
    if raw == 0 {
        return Ptr::NULL;
    }
    let shader = Ptr::<NiD3DHLSLPixelShader>::new(raw);
    construct_hlsl_pixel_shader(e, shader);
    e.with_stack(WORD_SIZE, |e, table| {
        let table = table.addr();
        e.mem.set_u32(table, 0);
        let code = e.vcall(buffer, SLOT_BUF_GET_POINTER, &[]).u32();
        let result = e
            .call(D3DX_GET_SHADER_CONSTANT_TABLE, &args![code, table])
            .i32();
        if result < 0 {
            return Ptr::NULL;
        }
        let entry_point = entry_point_or_main(entry_point);
        let shader_target = pixel_target_or_profile(e, shader_target);
        let code = e.vcall(buffer, SLOT_BUF_GET_POINTER, &[]).u32();
        let handle = engine_core::typed_call!(crate::shader::FAMILY, 0x00e9_88d0, crate::shader::d3d_program_creators::create_pixel_shader(e, crate::word_as(this), crate::word_as(code)); registers this, code).u32();
        if handle == 0 {
            e.call(
                REPORT_ERROR,
                &args![
                    ERROR_KIND_SHADER,
                    recoverable,
                    FAILED_CREATE_PIXEL_SHADER,
                    name
                ],
            );
            delete_virtual(e, raw);
            return Ptr::NULL;
        }
        let block = ni_alloc_bytes(e, code_size);
        let size = e.vcall(buffer, SLOT_BUF_GET_SIZE, &[]).u32();
        let source = e.vcall(buffer, SLOT_BUF_GET_POINTER, &[]).u32();
        guest_memcpy(e, block, source, size);
        fill_pixel_shader(
            e,
            raw,
            this.addr(),
            name,
            0,
            (code_size, block),
            handle,
            entry_point,
            shader_target,
            table,
        );
        shader
    })
}

// Typed from 00e962a0
/// The executable's `/GS` stack cookie check (`00ec408c`) is omitted, matching the translation.
#[allow(clippy::too_many_arguments)]
pub fn load_shader_code_from_file(
    e: &mut Engine,
    this: Ptr<NiD3DShaderProgramCreatorHLSL>,
    file: u32,
    entry_point: u32,
    shader_target: u32,
    code_out: u32,
    size_out: u32,
    table_out: u32,
    recoverable: u32,
) -> bool {
    e.mem.set_u32(code_out, 0);
    e.mem.set_u32(size_out, 0);
    if file == 0 || e.mem.u8(file) == 0 {
        e.call(
            REPORT_ERROR,
            &args![ERROR_KIND_SHADER, recoverable, INVALID_SHADER_FILE_NAME],
        );
        return false;
    }
    e.with_stack(LOAD_FILE_FRAME_SIZE, |e, locals| {
        let path = locals.addr();
        let shader_slot = path.wrapping_add(PATH_BUFFER_SIZE);
        let errors_slot = shader_slot.wrapping_add(WORD_SIZE);
        let found = typed_call!(
            FAMILY,
            0x00e9_30a0,
            resolve_shader_file_name(e, file, path, PATH_BUFFER_SIZE)
        );
        if !found {
            e.call(
                REPORT_ERROR,
                &args![ERROR_KIND_SHADER, recoverable, FAILED_FIND_FILE, file],
            );
            return false;
        }
        let flags = e.get(this, NiD3DShaderProgramCreatorHLSL::m_uiShaderCreationFlags)
            | e.global::<u32>(UNIVERSAL_CREATION_FLAGS);
        let result = typed_call!(
            crate::dispatch::FAMILY,
            0x00ee_6e46,
            crate::dispatch::components::d3_dx_compile_shader_from_file_a_query_import_slot(
                e,
                path,
                0u32,
                0u32,
                entry_point,
                shader_target,
                flags,
                shader_slot,
                errors_slot,
                table_out,
            )
        );
        if result >= 0 {
            keep_compiled_code(e, shader_slot, errors_slot, code_out, size_out);
            return true;
        }
        report_compile_failure(
            e,
            shader_slot,
            errors_slot,
            entry_point,
            Some(file),
            recoverable,
            (FAILED_COMPILE_FILE, FAILED_COMPILE_FILE_MESSAGES),
        );
        false
    })
}

// Typed from 00e964a0
#[allow(clippy::too_many_arguments)]
pub fn load_shader_code_from_buffer(
    e: &mut Engine,
    this: Ptr<NiD3DShaderProgramCreatorHLSL>,
    source: u32,
    source_size: u32,
    entry_point: u32,
    shader_target: u32,
    code_out: u32,
    size_out: u32,
    table_out: u32,
    recoverable: u32,
) -> bool {
    e.mem.set_u32(code_out, 0);
    e.mem.set_u32(size_out, 0);
    if source == 0 || source_size == 0 {
        e.call(
            REPORT_ERROR,
            &args![ERROR_KIND_SHADER, recoverable, INVALID_SHADER_BUFFER],
        );
        return false;
    }
    let flags = e.get(this, NiD3DShaderProgramCreatorHLSL::m_uiShaderCreationFlags)
        | e.global::<u32>(UNIVERSAL_CREATION_FLAGS);
    e.with_stack(WORD_SIZE * 2, |e, slots| {
        let shader_slot = slots.addr();
        let errors_slot = shader_slot.wrapping_add(WORD_SIZE);
        // The executable reuses the `code_out`/`size_out` argument slots for the buffer outs.
        e.mem.set_u32(shader_slot, code_out);
        e.mem.set_u32(errors_slot, size_out);
        let result = e
            .call(
                D3DX_COMPILE_SHADER,
                &args![
                    source,
                    source_size,
                    0u32,
                    0u32,
                    entry_point,
                    shader_target,
                    flags,
                    shader_slot,
                    errors_slot,
                    table_out
                ],
            )
            .i32();
        if result >= 0 {
            keep_compiled_code(e, shader_slot, errors_slot, code_out, size_out);
            return true;
        }
        report_compile_failure(
            e,
            shader_slot,
            errors_slot,
            entry_point,
            None,
            recoverable,
            (FAILED_ASSEMBLE_BUFFER, FAILED_ASSEMBLE_BUFFER_MESSAGES),
        );
        false
    })
}

// Typed from 00e96610
#[allow(clippy::too_many_arguments)]
pub fn create_vertex_shader_from_file(
    e: &mut Engine,
    this: Ptr<NiD3DShaderProgramCreatorHLSL>,
    file: u32,
    name: u32,
    entry_point: u32,
    shader_target: u32,
    declaration: u32,
    usage: u32,
    software_vp: u32,
    recoverable: u32,
) -> Ptr<NiD3DHLSLVertexShader> {
    create_vertex_shader_loaded(
        e,
        this,
        name,
        file,
        entry_point,
        shader_target,
        declaration,
        usage,
        software_vp,
        recoverable,
        |e, entry_point, shader_target, code, size, table| {
            typed_call!(
                FAMILY,
                0x00e9_62a0,
                load_shader_code_from_file(
                    e,
                    this,
                    file,
                    entry_point,
                    shader_target,
                    code,
                    size,
                    table,
                    recoverable,
                )
            )
        },
    )
}

// Typed from 00e967d0
#[allow(clippy::too_many_arguments)]
pub fn create_vertex_shader_from_buffer(
    e: &mut Engine,
    this: Ptr<NiD3DShaderProgramCreatorHLSL>,
    source: u32,
    source_size: u32,
    name: u32,
    entry_point: u32,
    shader_target: u32,
    declaration: u32,
    usage: u32,
    software_vp: u32,
    recoverable: u32,
) -> Ptr<NiD3DHLSLVertexShader> {
    create_vertex_shader_loaded(
        e,
        this,
        name,
        0,
        entry_point,
        shader_target,
        declaration,
        usage,
        software_vp,
        recoverable,
        |e, entry_point, shader_target, code, size, table| {
            typed_call!(
                FAMILY,
                0x00e9_64a0,
                load_shader_code_from_buffer(
                    e,
                    this,
                    source,
                    source_size,
                    entry_point,
                    shader_target,
                    code,
                    size,
                    table,
                    recoverable,
                )
            )
        },
    )
}

// Typed from 00e96990
#[allow(clippy::too_many_arguments)]
pub fn create_pixel_shader_from_file(
    e: &mut Engine,
    this: Ptr<NiD3DShaderProgramCreatorHLSL>,
    file: u32,
    name: u32,
    entry_point: u32,
    shader_target: u32,
    recoverable: u32,
) -> Ptr<NiD3DHLSLPixelShader> {
    create_pixel_shader_loaded(
        e,
        this,
        name,
        file,
        entry_point,
        shader_target,
        recoverable,
        |e, entry_point, shader_target, code, size, table| {
            typed_call!(
                FAMILY,
                0x00e9_62a0,
                load_shader_code_from_file(
                    e,
                    this,
                    file,
                    entry_point,
                    shader_target,
                    code,
                    size,
                    table,
                    recoverable,
                )
            )
        },
    )
}

// Typed from 00e96b10
#[allow(clippy::too_many_arguments)]
pub fn create_pixel_shader_from_buffer(
    e: &mut Engine,
    this: Ptr<NiD3DShaderProgramCreatorHLSL>,
    source: u32,
    source_size: u32,
    name: u32,
    entry_point: u32,
    shader_target: u32,
    recoverable: u32,
) -> Ptr<NiD3DHLSLPixelShader> {
    create_pixel_shader_loaded(
        e,
        this,
        name,
        0,
        entry_point,
        shader_target,
        recoverable,
        |e, entry_point, shader_target, code, size, table| {
            typed_call!(
                FAMILY,
                0x00e9_64a0,
                load_shader_code_from_buffer(
                    e,
                    this,
                    source,
                    source_size,
                    entry_point,
                    shader_target,
                    code,
                    size,
                    table,
                    recoverable,
                )
            )
        },
    )
}

// Typed from 00e96c90
pub fn hlsl_pixel_shader_destruct(e: &mut Engine, this: Ptr<NiD3DHLSLPixelShader>) {
    let entry_point = e.get(this, NiD3DHLSLPixelShader::m_pcEntryPoint);
    e.mem.set_u32(this.addr(), HLSL_PIXEL_SHADER_VTABLE);
    ni_free_bytes(e, entry_point);
    let target = e.get(this, NiD3DHLSLPixelShader::m_pcShaderTarget);
    ni_free_bytes(e, target);
    let table = e.get(this, NiD3DHLSLPixelShader::m_pkConstantTable);
    if table != 0 {
        com_release(e, table);
        e.set(this, NiD3DHLSLPixelShader::m_pkConstantTable, 0);
    }
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e8_9970,
        crate::shader::d3d_hlsl_shaders::pixel_shader_destruct(e, crate::word_as(this))
    );
}

// Typed from 00ee6e2e
pub fn d3dx_get_vertex_shader_profile(e: &mut Engine, device: u32) -> u32 {
    e.call(IMPORT_D3DX_GET_VERTEX_SHADER_PROFILE, &args![device])
        .u32()
}

/// The 44 functions of `gamebryo-053`, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00be_0920, set_name(Ptr<_>, u32)),
        entry!(0x00be_09e0, set_shader_program_name(Ptr<_>, u32)),
        entry!(0x00be_0aa0, get_code(Ptr<_>) -> u32),
        entry!(0x00be_0ab0, set_code(Ptr<_>, u32, u32)),
        entry!(0x00be_0ad0, get_creator(Ptr<_>) -> u32),
        entry!(0x00be_0ae0, pixel_shader_get_rtti() -> u32),
        entry!(
            0x00be_0af0,
            pixel_shader_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
        ),
        entry!(0x00be_0b10, pixel_shader_get_handle(Ptr<_>) -> u32),
        entry!(0x00be_0b20, pixel_shader_set_handle(Ptr<_>, u32)),
        entry!(0x00be_0b60, vertex_shader_get_rtti() -> u32),
        entry!(
            0x00be_0b70,
            vertex_shader_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
        ),
        entry!(0x00be_0b90, vertex_shader_get_usage(Ptr<_>) -> u32),
        entry!(0x00be_0ba0, vertex_shader_set_usage(Ptr<_>, u32)),
        entry!(0x00be_0bb0, vertex_shader_set_handle(Ptr<_>, u32)),
        entry!(0x00be_0bc0, vertex_shader_get_declaration(Ptr<_>) -> u32),
        entry!(0x00be_0bd0, vertex_shader_set_declaration(Ptr<_>, u32)),
        entry!(0x00be_0be0, vertex_shader_get_software_vp(Ptr<_>) -> u8),
        entry!(0x00be_0bf0, vertex_shader_set_software_vp(Ptr<_>, u8)),
        entry!(0x00cc_0760, get_name(Ptr<_>) -> u32),
        entry!(
            0x00e8_bf90,
            hlsl_vertex_shader_get_entry_point(Ptr<_>) -> u32
        ),
        entry!(0x00e9_5ba0, recreate_vertex_shader(Ptr<_>, Ptr) -> bool),
        entry!(0x00e9_5c40, recreate_pixel_shader(Ptr<_>, Ptr) -> bool),
        entry!(0x00e9_5cc0, hlsl_pixel_shader_get_rtti() -> u32),
        entry!(
            0x00e9_5cd0,
            hlsl_pixel_shader_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
        ),
        entry!(0x00e9_5cf0, hlsl_pixel_shader_set_entry_point(Ptr<_>, u32)),
        entry!(
            0x00e9_5d50,
            hlsl_pixel_shader_get_shader_target(Ptr<_>) -> u32
        ),
        entry!(
            0x00e9_5d60,
            hlsl_pixel_shader_set_shader_target(Ptr<_>, u32)
        ),
        entry!(
            0x00e9_5dc0,
            hlsl_pixel_shader_set_constant_table(Ptr<_>, u32)
        ),
        entry!(0x00e9_5df0, hlsl_vertex_shader_get_rtti() -> u32),
        entry!(
            0x00e9_5e00,
            hlsl_vertex_shader_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
        ),
        entry!(0x00e9_5e20, hlsl_vertex_shader_set_entry_point(Ptr<_>, u32)),
        entry!(
            0x00e9_5e80,
            hlsl_vertex_shader_set_shader_target(Ptr<_>, u32)
        ),
        entry!(
            0x00e9_5ee0,
            hlsl_vertex_shader_get_constant_table(Ptr<_>) -> u32
        ),
        entry!(
            0x00e9_5ef0,
            hlsl_vertex_shader_set_constant_table(Ptr<_>, u32)
        ),
        entry!(
            0x00e9_5f20,
            create_vertex_shader_from_d3dx_buffer(
                Ptr<_>,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
            ) -> Ptr<_>
        ),
        entry!(
            0x00e9_6100,
            create_pixel_shader_from_d3dx_buffer(Ptr<_>, u32, u32, u32, u32, u32, u32) -> Ptr<_>
        ),
        entry!(
            0x00e9_62a0,
            load_shader_code_from_file(Ptr<_>, u32, u32, u32, u32, u32, u32, u32) -> bool
        ),
        entry!(
            0x00e9_64a0,
            load_shader_code_from_buffer(Ptr<_>, u32, u32, u32, u32, u32, u32, u32, u32) -> bool
        ),
        entry!(
            0x00e9_6610,
            create_vertex_shader_from_file(
                Ptr<_>,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
            ) -> Ptr<_>
        ),
        entry!(
            0x00e9_67d0,
            create_vertex_shader_from_buffer(
                Ptr<_>,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
            ) -> Ptr<_>
        ),
        entry!(
            0x00e9_6990,
            create_pixel_shader_from_file(Ptr<_>, u32, u32, u32, u32, u32) -> Ptr<_>
        ),
        entry!(
            0x00e9_6b10,
            create_pixel_shader_from_buffer(Ptr<_>, u32, u32, u32, u32, u32, u32) -> Ptr<_>
        ),
        entry!(0x00e9_6c90, hlsl_pixel_shader_destruct(Ptr<_>)),
        entry!(0x00ee_6e2e, d3dx_get_vertex_shader_profile(u32) -> u32),
    ]
}
