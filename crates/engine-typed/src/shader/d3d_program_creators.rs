//! `NiD3DShaderProgramCreator` (2), `NiD3DShaderProgramCreatorAsm` (8), and
//! `NiD3DShaderProgramCreatorObj` (2) (`gamebryo-055`, 12 functions).

use super::d3d_shader_interface::program_construct;
use crate::nimain::helpers::{ni_alloc, ni_free, ni_new};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const CREATOR_DEVICE_GLOBAL: u32 = 0x0126_fa28;
const CREATOR_RENDERER_GLOBAL: u32 = 0x0126_fa2c;
const CREATION_FLAGS_GLOBAL: u32 = 0x0126_fa24;

const VERTEX_SHADER_VTABLE: u32 = 0x010e_f87c;
const PIXEL_SHADER_VTABLE: u32 = 0x010e_f7d4;
const VERTEX_SHADER_SIZE: u32 = 0x3c;
const PIXEL_SHADER_SIZE: u32 = 0x30;

const REPORT_ERROR: u32 = 0x00aa_0020;

const IMPORT_CREATE_FILE: u32 = 0x00fd_f088;
const IMPORT_GET_FILE_SIZE: u32 = 0x00fd_f084;
const IMPORT_READ_FILE: u32 = 0x00fd_f080;
const IMPORT_CLOSE_HANDLE: u32 = 0x00fd_f07c;

const DEVICE_VERTEX_FAILED_FMT: u32 = 0x010f_166c;
const DEVICE_PIXEL_FAILED_FMT: u32 = 0x010f_169c;
const ASM_VERTEX_FAILED_FMT: u32 = 0x010f_1258;
const ASM_PIXEL_FAILED_FMT: u32 = 0x010f_1280;
const INVALID_FILE_NAME_FMT: u32 = 0x010f_12a8;
const FILE_NOT_FOUND_FMT: u32 = 0x010f_1338;
const INVALID_BUFFER_FMT: u32 = 0x010f_1360;
const ASM_FILE_FAILED_NONE_FMT: u32 = 0x010f_155c;
const ASM_FILE_FAILED_FMT: u32 = 0x010f_1590;
const ASM_BUFFER_FAILED_NONE_FMT: u32 = 0x010f_15b8;
const ASM_BUFFER_FAILED_FMT: u32 = 0x010f_15f4;
const OBJ_INVALID_FILE_FMT: u32 = 0x010f_1628;

const SLOT_DELETE: u32 = 0x00;
const SLOT_COM_RELEASE: u32 = 0x08;
const SLOT_D3DX_BUFFER_DATA: u32 = 0x0c;
const SLOT_D3DX_BUFFER_SIZE: u32 = 0x10;
const SLOT_LOAD_FROM_FILE: u32 = 0x24;
const SLOT_LOAD_FROM_BUFFER: u32 = 0x28;
const SLOT_SHADER_SET_NAME: u32 = 0x54;
const SLOT_SHADER_SET_PROGRAM_NAME: u32 = 0x5c;
const SLOT_SHADER_GET_CODE: u32 = 0x64;
const SLOT_SHADER_SET_CODE: u32 = 0x68;
const SLOT_SHADER_SET_CREATOR: u32 = 0x70;
const SLOT_VS_GET_USAGE: u32 = 0x7c;
const SLOT_VS_SET_USAGE: u32 = 0x80;
const SLOT_PS_SET_HANDLE: u32 = 0x80;
const SLOT_VS_SET_HANDLE: u32 = 0x88;
const SLOT_VS_GET_DECL: u32 = 0x8c;
const SLOT_VS_SET_DECL: u32 = 0x90;
const SLOT_VS_SET_SOFTWARE_VP: u32 = 0x98;
const SLOT_DEVICE_CREATE_VS: u32 = 0x16c;
const SLOT_DEVICE_CREATE_PS: u32 = 0x1a8;

const PATH_BUFFER_SIZE: u32 = 0x104;
const GENERIC_READ: u32 = 0x8000_0000;
const FILE_SHARE_READ: u32 = 1;
const OPEN_EXISTING: u32 = 3;
const INVALID_HANDLE_VALUE: u32 = u32::MAX;

const CODE: u32 = 0;
const WORD_4: u32 = 4;
const WORD_8: u32 = 8;
const WORD_C: u32 = 0xc;

enum CodeSource {
    File(u32),
    Buffer(u32, u32),
}

fn create_device_shader(e: &mut Engine, slot: u32, code: u32, failed_fmt: u32) -> u32 {
    let device = e.mem.u32(CREATOR_DEVICE_GLOBAL);
    e.with_stack(4, |e, word| {
        let word = word.addr();
        e.mem.set_u32(word, code);
        let pixel = slot == SLOT_DEVICE_CREATE_PS;
        let result = match engine_core::native_draw::create_shader(e, device, pixel, code, word) {
            Some(hr) => i32::from_le_bytes(hr.to_le_bytes()),
            None => e.vcall(device, slot, &args![code, word]).i32(),
        };
        if result < 0 {
            let hr_word = u32::from_le_bytes(result.to_le_bytes());
            e.call(REPORT_ERROR, &args![1u32, 0u32, failed_fmt, hr_word]);
            return 0;
        }
        e.mem.u32(word)
    })
}

fn new_vertex_shader(e: &mut Engine) -> u32 {
    let shader = ni_new(e, VERTEX_SHADER_SIZE);
    if shader == 0 {
        return 0;
    }
    let renderer = e.mem.u32(CREATOR_RENDERER_GLOBAL);
    typed_call!(
        super::FAMILY,
        0x00e8_97d0,
        program_construct(e, Ptr::new(shader), Ptr::new(renderer), 0)
    );
    e.mem.set_u32(shader, VERTEX_SHADER_VTABLE);
    e.mem.set_u8(shader.wrapping_add(0x2c), 0);
    for offset in [0x30u32, 0x34, 0x38] {
        e.mem.set_u32(shader.wrapping_add(offset), 0);
    }
    shader
}

fn new_pixel_shader(e: &mut Engine) -> u32 {
    let shader = ni_new(e, PIXEL_SHADER_SIZE);
    if shader == 0 {
        return 0;
    }
    let renderer = e.mem.u32(CREATOR_RENDERER_GLOBAL);
    typed_call!(
        super::FAMILY,
        0x00e8_97d0,
        program_construct(e, Ptr::new(shader), Ptr::new(renderer), 2)
    );
    e.mem.set_u32(shader, PIXEL_SHADER_VTABLE);
    e.mem.set_u32(shader.wrapping_add(0x2c), 0);
    shader
}

#[allow(clippy::too_many_arguments)]
fn asm_create_vertex_shader_from(
    e: &mut Engine,
    this: Ptr,
    source: CodeSource,
    name: u32,
    declaration: u32,
    usage: u32,
    software: u32,
    error: u32,
) -> u32 {
    let shader = new_vertex_shader(e);
    if shader == 0 {
        return 0;
    }
    e.with_stack(0x14, |e, frame| {
        let words = frame.addr();
        let declaration_word = words.wrapping_add(0x10);
        for offset in [CODE, WORD_4, WORD_8, WORD_C] {
            e.mem.set_u32(words.wrapping_add(offset), 0);
        }
        e.mem.set_u32(declaration_word, declaration);
        let (loaded, program_name) = match source {
            CodeSource::File(file) => (
                e.vcall(
                    this.addr(),
                    SLOT_LOAD_FROM_FILE,
                    &args![
                        file,
                        words + CODE,
                        words + WORD_C,
                        words + WORD_8,
                        words + WORD_4,
                        error
                    ],
                )
                .bool(),
                file,
            ),
            CodeSource::Buffer(buffer, buffer_size) => (
                e.vcall(
                    this.addr(),
                    SLOT_LOAD_FROM_BUFFER,
                    &args![
                        buffer,
                        buffer_size,
                        words + CODE,
                        words + WORD_C,
                        words + WORD_8,
                        words + WORD_4,
                        error
                    ],
                )
                .bool(),
                0u32,
            ),
        };
        if !loaded {
            e.vcall(shader, SLOT_DELETE, &args![1u32]);
            return 0;
        }
        let code = e.mem.u32(words + CODE);
        let word_4 = e.mem.u32(words + WORD_4);
        let word_8 = e.mem.u32(words + WORD_8);
        let handle = typed_call!(
            super::FAMILY,
            0x00e9_8890,
            create_vertex_shader(
                e,
                this,
                code,
                declaration_word,
                usage,
                word_8,
                word_4,
                software
            )
        );
        if handle == 0 {
            e.call(
                REPORT_ERROR,
                &args![1u32, error, ASM_VERTEX_FAILED_FMT, name],
            );
            e.vcall(shader, SLOT_DELETE, &args![1u32]);
            return 0;
        }
        e.vcall(shader, SLOT_SHADER_SET_NAME, &args![name]);
        e.vcall(shader, SLOT_SHADER_SET_PROGRAM_NAME, &args![program_name]);
        let size = e.mem.u32(words + WORD_C);
        let code = e.mem.u32(words + CODE);
        e.vcall(shader, SLOT_SHADER_SET_CODE, &args![size, code]);
        e.vcall(shader, SLOT_SHADER_SET_CREATOR, &args![this]);
        e.vcall(shader, SLOT_VS_SET_HANDLE, &args![handle]);
        e.vcall(shader, SLOT_VS_SET_USAGE, &args![usage]);
        let declaration = e.mem.u32(declaration_word);
        e.vcall(shader, SLOT_VS_SET_DECL, &args![declaration]);
        e.vcall(shader, SLOT_VS_SET_SOFTWARE_VP, &args![software]);
        shader
    })
}

fn asm_create_pixel_shader_from(
    e: &mut Engine,
    this: Ptr,
    source: CodeSource,
    name: u32,
    error: u32,
) -> u32 {
    let shader = new_pixel_shader(e);
    if shader == 0 {
        return 0;
    }
    e.with_stack(0x10, |e, frame| {
        let words = frame.addr();
        for offset in [CODE, WORD_4, WORD_8, WORD_C] {
            e.mem.set_u32(words.wrapping_add(offset), 0);
        }
        let (loaded, program_name) = match source {
            CodeSource::File(file) => (
                e.vcall(
                    this.addr(),
                    SLOT_LOAD_FROM_FILE,
                    &args![
                        file,
                        words + CODE,
                        words + WORD_4,
                        words + WORD_C,
                        words + WORD_8,
                        error
                    ],
                )
                .bool(),
                file,
            ),
            CodeSource::Buffer(buffer, buffer_size) => (
                e.vcall(
                    this.addr(),
                    SLOT_LOAD_FROM_BUFFER,
                    &args![
                        buffer,
                        buffer_size,
                        words + CODE,
                        words + WORD_4,
                        words + WORD_C,
                        words + WORD_8,
                        error
                    ],
                )
                .bool(),
                0u32,
            ),
        };
        if !loaded {
            e.vcall(shader, SLOT_DELETE, &args![1u32]);
            return 0;
        }
        let code = e.mem.u32(words + CODE);
        let handle = typed_call!(
            super::FAMILY,
            0x00e9_88d0,
            create_pixel_shader(e, this, code)
        );
        if handle == 0 {
            e.call(
                REPORT_ERROR,
                &args![1u32, error, ASM_PIXEL_FAILED_FMT, name],
            );
            e.vcall(shader, SLOT_DELETE, &args![1u32]);
            return 0;
        }
        e.vcall(shader, SLOT_SHADER_SET_NAME, &args![name]);
        e.vcall(shader, SLOT_SHADER_SET_PROGRAM_NAME, &args![program_name]);
        let size = e.mem.u32(words + WORD_4);
        let code = e.mem.u32(words + CODE);
        e.vcall(shader, SLOT_SHADER_SET_CODE, &args![size, code]);
        e.vcall(shader, SLOT_SHADER_SET_CREATOR, &args![this]);
        e.vcall(shader, SLOT_PS_SET_HANDLE, &args![handle]);
        shader
    })
}

fn assembly_flags(e: &Engine, creator: u32) -> u32 {
    (e.mem.u32(creator.wrapping_add(4)) | e.mem.u32(CREATION_FLAGS_GLOBAL)) & 3
}

fn copy_d3dx_code(e: &mut Engine, buffer_slot: u32, code_out: u32, size_out: u32) {
    let buffer = e.mem.u32(buffer_slot);
    let size = e.vcall(buffer, SLOT_D3DX_BUFFER_SIZE, &args![]).u32();
    e.mem.set_u32(size_out, size);
    let block = ni_alloc(e, size);
    e.mem.set_u32(code_out, block);
    let buffer = e.mem.u32(buffer_slot);
    let size = e.mem.u32(size_out);
    let data = e.vcall(buffer, SLOT_D3DX_BUFFER_DATA, &args![]).u32();
    let destination = e.mem.u32(code_out);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(e, destination, data, size)
    );
}

fn report_d3dx_errors(
    e: &mut Engine,
    errors_slot: u32,
    error: u32,
    with_text_fmt: u32,
    without_fmt: u32,
    before: &[u32],
) {
    let errors = e.mem.u32(errors_slot);
    let mut text = 0u32;
    if errors != 0 {
        let data = e.vcall(errors, SLOT_D3DX_BUFFER_DATA, &args![]).u32();
        if data != 0 {
            let errors = e.mem.u32(errors_slot);
            let size = e.vcall(errors, SLOT_D3DX_BUFFER_SIZE, &args![]).u32();
            text = ni_alloc(e, size);
            typed_call!(
                crate::magic::FAMILY,
                0x0040_4d80,
                crate::magic::lifecycle::effectitem_query(e, Ptr::new(text), size, Ptr::new(data))
            );
            let mut words = vec![1u32, error, with_text_fmt];
            words.extend_from_slice(before);
            words.push(text);
            e.call(REPORT_ERROR, &words);
        }
        let errors = e.mem.u32(errors_slot);
        e.vcall(errors, SLOT_COM_RELEASE, &args![]);
    } else {
        let mut words = vec![1u32, error, without_fmt];
        words.extend_from_slice(before);
        e.call(REPORT_ERROR, &words);
    }
    ni_free(e, text);
}

#[allow(clippy::too_many_arguments)]
fn finish_d3dx_assemble(
    e: &mut Engine,
    result: i32,
    code_slot: u32,
    errors_slot: u32,
    code_out: u32,
    size_out: u32,
    error: u32,
    with_text_fmt: u32,
    without_fmt: u32,
    before: &[u32],
) -> bool {
    if result < 0 {
        report_d3dx_errors(e, errors_slot, error, with_text_fmt, without_fmt, before);
        let code = e.mem.u32(code_slot);
        if code != 0 {
            e.vcall(code, SLOT_COM_RELEASE, &args![]);
        }
        return false;
    }
    copy_d3dx_code(e, code_slot, code_out, size_out);
    let code = e.mem.u32(code_slot);
    e.vcall(code, SLOT_COM_RELEASE, &args![]);
    let errors = e.mem.u32(errors_slot);
    if errors != 0 {
        e.vcall(errors, SLOT_COM_RELEASE, &args![]);
    }
    true
}

// Typed from 00e978d0
pub fn asm_recreate_vertex_shader(e: &mut Engine, this: Ptr, shader: u32) -> bool {
    let code = e.vcall(shader, SLOT_SHADER_GET_CODE, &args![]).u32();
    if code == 0 {
        return false;
    }
    let declaration = e.vcall(shader, SLOT_VS_GET_DECL, &args![]).u32();
    let handle = e.with_stack(4, |e, word| {
        let word = word.addr();
        e.mem.set_u32(word, declaration);
        let usage = e.vcall(shader, SLOT_VS_GET_USAGE, &args![]).u32();
        typed_call!(
            super::FAMILY,
            0x00e9_8890,
            create_vertex_shader(e, this, code, word, usage, 0, 0, 0)
        )
    });
    if handle == 0 {
        return false;
    }
    e.vcall(shader, SLOT_VS_SET_HANDLE, &args![handle]);
    true
}

// Typed from 00e97940
pub fn asm_recreate_pixel_shader(e: &mut Engine, this: Ptr, shader: u32) -> bool {
    let code = e.vcall(shader, SLOT_SHADER_GET_CODE, &args![]).u32();
    if code == 0 {
        return false;
    }
    let handle = typed_call!(
        super::FAMILY,
        0x00e9_88d0,
        create_pixel_shader(e, this, code)
    );
    if handle == 0 {
        return false;
    }
    e.vcall(shader, SLOT_PS_SET_HANDLE, &args![handle]);
    true
}

// Typed from 00e97980
#[allow(clippy::too_many_arguments)]
pub fn asm_create_vertex_shader_from_file(
    e: &mut Engine,
    this: Ptr,
    file: u32,
    name: u32,
    _unused_3: u32,
    _unused_4: u32,
    declaration: u32,
    usage: u32,
    software: u32,
    error: u32,
) -> u32 {
    asm_create_vertex_shader_from(
        e,
        this,
        CodeSource::File(file),
        name,
        declaration,
        usage,
        software,
        error,
    )
}

// Typed from 00e97af0
#[allow(clippy::too_many_arguments)]
pub fn asm_create_vertex_shader_from_buffer(
    e: &mut Engine,
    this: Ptr,
    buffer: u32,
    buffer_size: u32,
    name: u32,
    _unused_4: u32,
    _unused_5: u32,
    declaration: u32,
    usage: u32,
    software: u32,
    error: u32,
) -> u32 {
    asm_create_vertex_shader_from(
        e,
        this,
        CodeSource::Buffer(buffer, buffer_size),
        name,
        declaration,
        usage,
        software,
        error,
    )
}

// Typed from 00e97c60
#[allow(clippy::too_many_arguments)]
pub fn asm_create_pixel_shader_from_file(
    e: &mut Engine,
    this: Ptr,
    file: u32,
    name: u32,
    _unused_3: u32,
    _unused_4: u32,
    error: u32,
) -> u32 {
    asm_create_pixel_shader_from(e, this, CodeSource::File(file), name, error)
}

// Typed from 00e97d80
#[allow(clippy::too_many_arguments)]
pub fn asm_create_pixel_shader_from_buffer(
    e: &mut Engine,
    this: Ptr,
    buffer: u32,
    buffer_size: u32,
    name: u32,
    _unused_4: u32,
    _unused_5: u32,
    error: u32,
) -> u32 {
    asm_create_pixel_shader_from(
        e,
        this,
        CodeSource::Buffer(buffer, buffer_size),
        name,
        error,
    )
}

// Typed from 00e97ea0
#[allow(clippy::too_many_arguments)]
pub fn asm_load_shader_code_from_file(
    e: &mut Engine,
    this: Ptr,
    file: u32,
    code_out: u32,
    size_out: u32,
    third_out: u32,
    fourth_out: u32,
    error: u32,
) -> bool {
    e.mem.set_u32(code_out, 0);
    e.mem.set_u32(size_out, 0);
    e.mem.set_u32(third_out, 0);
    e.mem.set_u32(fourth_out, 0);
    if file == 0 || e.mem.u8(file) == 0 {
        e.call(REPORT_ERROR, &args![1u32, 0u32, INVALID_FILE_NAME_FMT]);
        return false;
    }
    e.with_stack(0x10c, |e, frame| {
        let errors_slot = frame.addr();
        let code_slot = errors_slot.wrapping_add(4);
        let path = errors_slot.wrapping_add(8);
        let resolved = engine_core::typed_call!(
            super::FAMILY,
            0x00e9_30a0,
            super::program_factory::resolve_shader_file_name(e, file, path, PATH_BUFFER_SIZE)
        );
        if !resolved {
            e.call(REPORT_ERROR, &args![1u32, error, FILE_NOT_FOUND_FMT, file]);
            return false;
        }
        let flags = assembly_flags(e, this.addr());
        let result = typed_call!(
            crate::dispatch::FAMILY,
            0x00ee_6e4c,
            crate::dispatch::forward::forward_73(e, path, 0, 0, flags, code_slot, errors_slot)
        );
        finish_d3dx_assemble(
            e,
            result,
            code_slot,
            errors_slot,
            code_out,
            size_out,
            error,
            ASM_FILE_FAILED_FMT,
            ASM_FILE_FAILED_NONE_FMT,
            &[file],
        )
    })
}

// Typed from 00e98080
#[allow(clippy::too_many_arguments)]
pub fn asm_load_shader_code_from_buffer(
    e: &mut Engine,
    this: Ptr,
    source: u32,
    length: u32,
    code_out: u32,
    size_out: u32,
    third_out: u32,
    fourth_out: u32,
    error: u32,
) -> bool {
    e.mem.set_u32(code_out, 0);
    e.mem.set_u32(size_out, 0);
    e.mem.set_u32(third_out, 0);
    e.mem.set_u32(fourth_out, 0);
    if source == 0 || length == 0 {
        e.call(REPORT_ERROR, &args![1u32, error, INVALID_BUFFER_FMT]);
        return false;
    }
    e.with_stack(8, |e, words| {
        let code_slot = words.addr();
        let errors_slot = code_slot.wrapping_add(4);
        e.mem.set_u32(code_slot, code_out);
        e.mem.set_u32(errors_slot, size_out);
        let flags = assembly_flags(e, this.addr());
        let result = typed_call!(
            crate::dispatch::FAMILY,
            0x00ee_6e52,
            crate::dispatch::forward::forward_74(
                e,
                source,
                length,
                0,
                0,
                flags,
                code_slot,
                errors_slot
            )
        );
        finish_d3dx_assemble(
            e,
            result,
            code_slot,
            errors_slot,
            code_out,
            size_out,
            error,
            ASM_BUFFER_FAILED_FMT,
            ASM_BUFFER_FAILED_NONE_FMT,
            &[],
        )
    })
}

// Typed from 00e981f0
#[allow(clippy::too_many_arguments)]
pub fn obj_load_shader_code_from_file(
    e: &mut Engine,
    _this: Ptr,
    file: u32,
    code_out: u32,
    size_out: u32,
    other_pointer_out: u32,
    other_size_out: u32,
    recoverable: u32,
) -> bool {
    e.mem.set_u32(code_out, 0);
    e.mem.set_u32(size_out, 0);
    e.mem.set_u32(other_pointer_out, 0);
    e.mem.set_u32(other_size_out, 0);
    if file == 0 || e.mem.u8(file) == 0 {
        e.call(
            REPORT_ERROR,
            &args![1u32, recoverable, INVALID_FILE_NAME_FMT],
        );
        return false;
    }
    e.with_stack(0x108, |e, locals| {
        let read = locals.addr();
        let path = read.wrapping_add(4);
        if !engine_core::typed_call!(
            super::FAMILY,
            0x00e9_30a0,
            super::program_factory::resolve_shader_file_name(e, file, path, PATH_BUFFER_SIZE)
        ) {
            e.call(
                REPORT_ERROR,
                &args![1u32, recoverable, FILE_NOT_FOUND_FMT, file],
            );
            return false;
        }
        let handle = e
            .call(
                IMPORT_CREATE_FILE,
                &args![
                    path,
                    GENERIC_READ,
                    FILE_SHARE_READ,
                    0u32,
                    OPEN_EXISTING,
                    0u32,
                    0u32
                ],
            )
            .u32();
        if handle == INVALID_HANDLE_VALUE {
            e.call(
                REPORT_ERROR,
                &args![1u32, recoverable, OBJ_INVALID_FILE_FMT, path],
            );
            return false;
        }
        let size = e.call(IMPORT_GET_FILE_SIZE, &args![handle, 0u32]).u32();
        let bytes = size.wrapping_add(4);
        let block = ni_alloc(e, bytes);
        if block == 0 {
            return false;
        }
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, block, 0, bytes)
        );
        e.call(IMPORT_READ_FILE, &args![handle, block, size, read, 0u32]);
        e.call(IMPORT_CLOSE_HANDLE, &args![handle]);
        if e.mem.u32(read) != size {
            ni_free(e, block);
            return false;
        }
        e.mem.set_u32(size_out, size);
        e.mem.set_u32(code_out, block);
        true
    })
}

// Typed from 00e98370
#[allow(clippy::too_many_arguments)]
pub fn obj_load_shader_code_from_buffer(
    e: &mut Engine,
    _this: Ptr,
    source: u32,
    size: u32,
    code_out: u32,
    size_out: u32,
    other_pointer_out: u32,
    other_size_out: u32,
    recoverable: u32,
) -> bool {
    e.mem.set_u32(code_out, 0);
    e.mem.set_u32(size_out, 0);
    e.mem.set_u32(other_pointer_out, 0);
    e.mem.set_u32(other_size_out, 0);
    if source == 0 || size == 0 {
        e.call(REPORT_ERROR, &args![1u32, recoverable, INVALID_BUFFER_FMT]);
        return false;
    }
    let block = ni_alloc(e, size);
    e.mem.set_u32(code_out, block);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(e, block, source, size)
    );
    e.mem.set_u32(size_out, size);
    true
}

// Typed from 00e98890
#[allow(clippy::too_many_arguments)]
pub fn create_vertex_shader(
    e: &mut Engine,
    _this: Ptr,
    code: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
) -> u32 {
    create_device_shader(e, SLOT_DEVICE_CREATE_VS, code, DEVICE_VERTEX_FAILED_FMT)
}

// Typed from 00e988d0
pub fn create_pixel_shader(e: &mut Engine, _this: Ptr, code: u32) -> u32 {
    create_device_shader(e, SLOT_DEVICE_CREATE_PS, code, DEVICE_PIXEL_FAILED_FMT)
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e9_78d0, asm_recreate_vertex_shader(Ptr, u32) -> bool),
        entry!(0x00e9_7940, asm_recreate_pixel_shader(Ptr, u32) -> bool),
        entry!(
            0x00e9_7980,
            asm_create_vertex_shader_from_file(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00e9_7af0,
            asm_create_vertex_shader_from_buffer(
                Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32
            ) -> u32
        ),
        entry!(
            0x00e9_7c60,
            asm_create_pixel_shader_from_file(Ptr, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00e9_7d80,
            asm_create_pixel_shader_from_buffer(Ptr, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00e9_7ea0,
            asm_load_shader_code_from_file(Ptr, u32, u32, u32, u32, u32, u32) -> bool
        ),
        entry!(
            0x00e9_8080,
            asm_load_shader_code_from_buffer(Ptr, u32, u32, u32, u32, u32, u32, u32) -> bool
        ),
        entry!(
            0x00e9_81f0,
            obj_load_shader_code_from_file(Ptr, u32, u32, u32, u32, u32, u32) -> bool
        ),
        entry!(
            0x00e9_8370,
            obj_load_shader_code_from_buffer(Ptr, u32, u32, u32, u32, u32, u32, u32) -> bool
        ),
        entry!(
            0x00e9_8890,
            create_vertex_shader(Ptr, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00e9_88d0, create_pixel_shader(Ptr, u32) -> u32),
    ]
}
