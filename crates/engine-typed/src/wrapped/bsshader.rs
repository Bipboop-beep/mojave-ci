use engine_core::prelude::*;
use engine_core::units::platform::MEMORY_MANAGER;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};
/// The memory manager's allocation method (thiscall, one word: the size).
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const FORMAT_TEXT: u32 = 0x0040_6d00;
const D3DX_COMPILE_SHADER: u32 = 0x00ee_6e0a;
const FCLOSE: u32 = 0x00ec_9907;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
/// The settings and globals the compiles read: the shader package (`011f9498`), the byte that
/// turns on the source and cache time checks (`011ae638`), the byte that allows the
/// `"cache:\\"` retry (`011f94a7`), the cache root string (`011f9200`), the byte that adds the
/// `HDR` macro (`011f941e`), the package that makes shaders from bytes (`011f9494`) and the
/// renderer (`011f9508`; its Direct3D device at +0x288).
const SHADER_PACKAGE: u32 = 0x011f_9498;
const CHECK_FILE_TIMES: u32 = 0x011a_e638;
const CACHE_RETRY: u32 = 0x011f_94a7;
const CACHE_ROOT: u32 = 0x011f_9200;
const HDR_MACRO: u32 = 0x011f_941e;
const SHADER_MAKER: u32 = 0x011f_9494;
const RENDERER: u32 = 0x011f_9508;
/// Strings: `"vso"`, `"pso"`, `"cache:\\"`, `"HDR"`, `""`, `" /D"`, `"=1"`,
/// `"="`, `", "`, `"main"`, `"wb"`, `"ps_2_0"` (only its first four bytes compared), and the
/// messages.
const VERTEX_EXTENSION: u32 = 0x010b_c868;
const PIXEL_EXTENSION: u32 = 0x010b_c8a0;
const CACHE_ROOT_STRING: u32 = 0x010b_c860;
const MACRO_HDR: u32 = 0x010b_c828;
const EMPTY_STRING: u32 = 0x0101_1584;
const DEFINE_OPTION: u32 = 0x010b_c824;
const EQUALS_ONE: u32 = 0x010b_c820;
const EQUALS_SIGN: u32 = 0x0106_3ec8;
const SEPARATOR: u32 = 0x0101_2630;
const ENTRY_POINT_NAME: u32 = 0x0109_4d90;
const MODE_WRITE_BINARY: u32 = 0x0106_e798;
const PIXEL_PROFILE_2_0: u32 = 0x010a_93cc;
/// `"SHADER ERROR : error opening HLSL source file : %s"`.
const SOURCE_ERROR: u32 = 0x010b_c82c;
/// `"compiling : %s\n %s %s"` and `"%s\n %s\n %s"`.
const COMPILING: u32 = 0x010b_c808;
const COMPILE_ERRORS: u32 = 0x010b_c7fc;
/// `"invalid cache file : %s"`.
const INVALID_CACHE: u32 = 0x010b_c7e4;
/// `"SHADER ERROR : error opening hlsl file : %s"`.
const HLSL_OPEN_ERROR: u32 = 0x010b_c7b8;
/// `"SHADER ERROR : failed to create vertex shader : %s"` and `".. pixel shader : %s"`.
const VERTEX_CREATE_ERROR: u32 = 0x010b_c784;
const PIXEL_CREATE_ERROR: u32 = 0x010b_c86c;
/// `"SHADER ERROR : error opening cache file : %s"`.
const CACHE_OPEN_ERROR: u32 = 0x010b_c754;
/// The include handler's vtable (`010bc610`) the compile passes.
const INCLUDE_VTABLE: u32 = 0x010b_c610;
/// `NiD3DVertexShader::NiD3DVertexShader` (`00be0b30`) and the pixel shader's constructor
/// `00be08f0` (unnamed) (`thiscall`, one word: the renderer).
const VERTEX_SHADER_CONSTRUCT: u32 = 0x00be_0b30;
const PIXEL_SHADER_CONSTRUCT: u32 = 0x00be_08f0;

/// What differs between `CompileVertexShaderHLSL` and `CompilePixelShaderHLSL`: the stack
/// frame (offsets of the buffers their callees see), the order of the time checks, the pixel
/// profile choice, the error macro list's loop, the cache write and the shader creation.
struct HlslCompile {
    frame: u32,
    extension: u32,
    cache_path: u32,
    cache_time: u32,
    source_time: u32,
    source_first: bool,
    source_error: u32,
    cache_error: u32,
    include: u32,
    macro_list: u32,
    command_line: u32,
    log: u32,
    constants: u32,
    handle: u32,
    pixel: bool,
    create_slot: u32,
    create_error: u32,
    object_size: u32,
    constructor: u32,
    object_slot: u32,
}

/// The vertex compile's frame (0x12ac bytes below the saved registers).
const VERTEX_COMPILE: HlslCompile = HlslCompile {
    frame: 0x12ac,
    extension: VERTEX_EXTENSION,
    cache_path: 0x60,
    cache_time: 0x2c,
    source_time: 0x40,
    source_first: false,
    source_error: 0x164,
    cache_error: 0x77c,
    include: 0x58,
    macro_list: 0x268,
    command_line: 0x880,
    log: 0xd94,
    constants: 0x50,
    handle: 0x4c,
    pixel: false,
    create_slot: 0x16c,
    create_error: VERTEX_CREATE_ERROR,
    object_size: 0x3c,
    constructor: VERTEX_SHADER_CONSTRUCT,
    object_slot: 0x88,
};

/// The pixel compile's frame (0x12b0 bytes).
const PIXEL_COMPILE: HlslCompile = HlslCompile {
    frame: 0x12b0,
    extension: PIXEL_EXTENSION,
    cache_path: 0x64,
    cache_time: 0x30,
    source_time: 0x38,
    source_first: true,
    source_error: 0x67c,
    cache_error: 0x780,
    include: 0x5c,
    macro_list: 0x168,
    command_line: 0x884,
    log: 0xd98,
    constants: 0x58,
    handle: 0x54,
    pixel: true,
    create_slot: 0x1a8,
    create_error: PIXEL_CREATE_ERROR,
    object_size: 0x30,
    constructor: PIXEL_SHADER_CONSTRUCT,
    object_slot: 0x80,
};

/// The compiled-code buffer and the error buffer the compile fills (`ID3DXBuffer`
/// pointers at +0x1c and +0x20 of both frames).
const COMPILED: u32 = 0x1c;
const ERRORS: u32 = 0x20;

/// `strcat_s(buffer, 0x514, text)`.
fn append(e: &mut Engine, buffer: u32, text: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_6bd2,
        crate::crt::string::strcat_s(
            e,
            crate::word_as(buffer),
            crate::word_as(0x514u32),
            crate::word_as(text)
        )
    );
}

/// A non-empty macro value: not null and its first byte set.
fn has_value(e: &Engine, value: u32) -> bool {
    value != 0 && e.mem.u8(value) != 0
}

/// A file read whole (when its byte +0x2c is set): its size (vtable slot +0x28), a buffer of
/// that size from the memory manager, `00462d80` into it. Answers (buffer, size).
fn read_file(e: &mut Engine, file: u32) -> (u32, u32) {
    let size = e.vcall(file, 0x28, &args![]).u32();
    let buffer = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
    typed_call!(
        crate::forms::FAMILY,
        0x0046_2d80,
        crate::forms::file_records::tesdatahandler_update_frame_bytes(
            e,
            crate::word_as(file),
            crate::word_as(buffer),
            crate::word_as(size)
        )
    );
    (buffer, size)
}

/// `FileFinder::GetFile_ov2(path, 0, 0x4000, 0x20)`.
fn get_file(e: &mut Engine, path: u32) -> u32 {
    typed_call!(
        crate::archives::FAMILY,
        0x00af_df20,
        crate::archives::finder::get_file_ov2(
            e,
            crate::word_as(path),
            crate::word_as(0u32),
            crate::word_as(0x4000u32),
            crate::word_as(0x20u32)
        )
    )
    .into_ret()
    .u32()
}

/// A message formatted into one of the frame's 0x104-byte message buffers (the result 0).
fn report(e: &mut Engine, buffer: u32, format: u32, text: u32) -> u32 {
    e.call(FORMAT_TEXT, &args![buffer, 0x104u32, format, text]);
    0
}

/// `CompileVertexShaderHLSL` and `CompilePixelShaderHLSL`, as the exe runs them (see each).
fn compile_hlsl(
    e: &mut Engine,
    kind: &HlslCompile,
    path: u32,
    macros: u32,
    profile: u32,
    name: u32,
) -> u32 {
    e.with_stack(kind.frame, |e, frame| {
        let f = frame.addr();
        let cache_path = f + kind.cache_path;
        e.mem.set_u32(f + COMPILED, 0);
        e.mem.set_u32(f + ERRORS, 0);
        e.mem.set_u32(f + kind.constants, 0);
        typed_call!(
            crate::shader::FAMILY,
            0x00be_0dc0,
            crate::shader::shader_base::compile(
                e,
                crate::word_as(cache_path),
                crate::word_as(path),
                crate::word_as(name),
                crate::word_as(kind.extension)
            )
        );
        let mut use_cache = true;
        let mut cache_found = false;
        let mut packaged = 0u32;
        let package = e.global::<u32>(SHADER_PACKAGE);
        if package != 0 {
            packaged = typed_call!(
                crate::shader::FAMILY,
                0x00b7_fac0,
                crate::shader::package::lookup(e, crate::word_as(package), crate::word_as(name))
            )
            .into_ret()
            .u32();
        }
        if e.global::<u8>(CHECK_FILE_TIMES) != 0 && packaged == 0 {
            for time in [kind.cache_time, kind.source_time] {
                e.mem.set_u32(f + time, 0);
                e.mem.set_u32(f + time + 4, 0);
            }
            let cache_time = f + kind.cache_time;
            let source_time = f + kind.source_time;
            let source_found;
            if kind.source_first {
                source_found = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00af_e7d0,
                    crate::dispatch::components::compile_vertex_shader_hlsl_query_argument(
                        e,
                        crate::word_as(path),
                        crate::word_as(source_time),
                        crate::word_as(0x20u32)
                    )
                )
                .into_ret()
                .u8()
                    != 0;
                cache_found = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00af_e7d0,
                    crate::dispatch::components::compile_vertex_shader_hlsl_query_argument(
                        e,
                        crate::word_as(cache_path),
                        crate::word_as(cache_time),
                        crate::word_as(0x20u32)
                    )
                )
                .into_ret()
                .u8()
                    != 0;
            } else {
                cache_found = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00af_e7d0,
                    crate::dispatch::components::compile_vertex_shader_hlsl_query_argument(
                        e,
                        crate::word_as(cache_path),
                        crate::word_as(cache_time),
                        crate::word_as(0x20u32)
                    )
                )
                .into_ret()
                .u8()
                    != 0;
                source_found = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00af_e7d0,
                    crate::dispatch::components::compile_vertex_shader_hlsl_query_argument(
                        e,
                        crate::word_as(path),
                        crate::word_as(source_time),
                        crate::word_as(0x20u32)
                    )
                )
                .into_ret()
                .u8()
                    != 0;
            }
            if !cache_found && e.global::<u8>(CACHE_RETRY) != 0 {
                if e.global::<u8>(CACHE_ROOT) == 0 {
                    typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_65a6,
                        crate::crt::string_b::strcpy_s(
                            e,
                            crate::word_as(CACHE_ROOT),
                            crate::word_as(0x104u32),
                            crate::word_as(CACHE_ROOT_STRING)
                        )
                    );
                    typed_call!(
                        crate::shader::FAMILY,
                        0x00be_0dc0,
                        crate::shader::shader_base::compile(
                            e,
                            crate::word_as(cache_path),
                            crate::word_as(path),
                            crate::word_as(name),
                            crate::word_as(kind.extension)
                        )
                    );
                }
                cache_found = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00af_e7d0,
                    crate::dispatch::components::compile_vertex_shader_hlsl_query_argument(
                        e,
                        crate::word_as(cache_path),
                        crate::word_as(cache_time),
                        crate::word_as(0x20u32)
                    )
                )
                .into_ret()
                .u8()
                    != 0;
            }
            if !source_found {
                report(e, f + kind.source_error, SOURCE_ERROR, path);
            }
            if !cache_found {
                use_cache = false;
            }
        }
        let mut allocated = false;
        let mut data;
        let mut size = 0u32;
        if packaged != 0 {
            data = packaged.wrapping_add(0x104);
        } else if use_cache {
            let file = get_file(e, cache_path);
            if file == 0 {
                return report(e, f + kind.cache_error, CACHE_OPEN_ERROR, cache_path);
            }
            data = 0;
            if e.mem.u8(file + 0x2c) != 0 {
                (data, size) = read_file(e, file);
                allocated = true;
            }
            e.vcall(file, 0, &args![1u32]);
        } else {
            let mut appended = 0u32;
            if e.global::<u8>(HDR_MACRO) != 0 {
                let mut slot = macros;
                while e.mem.u32(slot) != 0 {
                    slot += 8;
                }
                e.mem.set_u32(slot, MACRO_HDR);
                e.mem.set_u32(slot + 4, EMPTY_STRING);
                appended = slot;
            }
            let mut compile_profile = profile;
            if kind.pixel
                && typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_8a19,
                    crate::crt::string::strncmp(
                        e,
                        crate::word_as(profile),
                        crate::word_as(PIXEL_PROFILE_2_0),
                        crate::word_as(4u32)
                    )
                )
                .into_ret()
                .u32()
                    == 0
            {
                compile_profile = typed_call!(
                    crate::shader::FAMILY,
                    0x00b4_f380,
                    crate::shader::manager::pixel_profile(e, crate::word_as(1u32))
                )
                .into_ret()
                .u32();
                if compile_profile == 0 {
                    compile_profile = profile;
                }
            }
            let file = get_file(e, path);
            if file == 0 {
                return report(e, f + kind.source_error, HLSL_OPEN_ERROR, path);
            }
            if e.mem.u8(file + 0x2c) == 0 {
                e.vcall(file, 0, &args![1u32]);
                return report(e, f + kind.source_error, HLSL_OPEN_ERROR, path);
            }
            let (source, source_size) = read_file(e, file);
            let include = f + kind.include;
            e.mem.set_u32(include + 4, path);
            e.mem.set_u32(include, INCLUDE_VTABLE);
            let list = f + kind.macro_list;
            let command = f + kind.command_line;
            e.mem.set_u8(list, 0);
            e.mem.set_u8(command, 0);
            for pair in 0..8u32 {
                let entry = macros + 8 * pair;
                let macro_name = e.mem.u32(entry);
                if macro_name == 0 {
                    continue;
                }
                append(e, list, macro_name);
                append(e, command, DEFINE_OPTION);
                let macro_name = e.mem.u32(entry);
                append(e, command, macro_name);
                if has_value(e, e.mem.u32(entry + 4)) {
                    append(e, list, EQUALS_SIGN);
                    let value = e.mem.u32(entry + 4);
                    append(e, list, value);
                    append(e, command, EQUALS_SIGN);
                    let value = e.mem.u32(entry + 4);
                    append(e, command, value);
                } else {
                    append(e, command, EQUALS_ONE);
                }
                append(e, list, SEPARATOR);
            }
            e.call(
                FORMAT_TEXT,
                &args![f + kind.log, 0x514u32, COMPILING, path, profile, list],
            );
            let result = e
                .call(
                    D3DX_COMPILE_SHADER,
                    &args![
                        source,
                        source_size,
                        macros,
                        include,
                        ENTRY_POINT_NAME,
                        compile_profile,
                        0u32,
                        f + COMPILED,
                        f + ERRORS,
                        f + kind.constants
                    ],
                )
                .u32();
            e.vcall(file, 0, &args![1u32]);
            e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, source]);
            let errors = e.mem.u32(f + ERRORS);
            if errors != 0 && e.mem.u32(f + COMPILED) == 0 {
                e.mem.set_u8(list, 0);
                for pair in 0..8u32 {
                    let entry = macros + 8 * pair;
                    let macro_name = e.mem.u32(entry);
                    if macro_name == 0 {
                        // The vertex loop stops at the first empty name, the pixel one goes on.
                        if kind.pixel {
                            continue;
                        }
                        break;
                    }
                    append(e, list, macro_name);
                    if has_value(e, e.mem.u32(entry + 4)) {
                        append(e, list, EQUALS_SIGN);
                        let value = e.mem.u32(entry + 4);
                        append(e, list, value);
                    }
                    append(e, list, SEPARATOR);
                }
                let errors = e.mem.u32(f + ERRORS);
                let message = e.vcall(errors, 0xc, &args![]).u32();
                e.call(
                    FORMAT_TEXT,
                    &args![f + kind.log, 0x514u32, COMPILE_ERRORS, path, list, message],
                );
                let errors = e.mem.u32(f + ERRORS);
                e.vcall(errors, 8, &args![]);
                e.mem.set_u32(f + ERRORS, 0);
            }
            let compiled = e.mem.u32(f + COMPILED);
            if result == 0 && compiled != 0 {
                let output = typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_9a47,
                    crate::crt::stdio::fopen(
                        e,
                        crate::word_as(cache_path),
                        crate::word_as(MODE_WRITE_BINARY)
                    )
                )
                .addr();
                if output != 0 || kind.pixel {
                    let compiled = e.mem.u32(f + COMPILED);
                    size = e.vcall(compiled, 0x10, &args![]).u32();
                    let compiled = e.mem.u32(f + COMPILED);
                    let bytes = e.vcall(compiled, 0xc, &args![]).u32();
                    typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_b086,
                        crate::crt::stdio::fwrite(
                            e,
                            crate::word_as(bytes),
                            crate::word_as(size),
                            crate::word_as(1u32),
                            crate::word_as(output)
                        )
                    );
                    if kind.pixel {
                        typed_call!(
                            crate::crt::FAMILY,
                            0x00ec_da70,
                            crate::crt::misc2::fflush(e, crate::word_as(output))
                        );
                    }
                    e.call(FCLOSE, &args![output]);
                    typed_call!(
                        crate::archives::FAMILY,
                        0x00af_5e40,
                        crate::archives::invalidation::invalidate_file(
                            e,
                            crate::word_as(cache_path)
                        )
                    );
                } else {
                    e.call(
                        FORMAT_TEXT,
                        &args![f + kind.source_error, 0xffu32, INVALID_CACHE, cache_path],
                    );
                }
                let compiled = e.mem.u32(f + COMPILED);
                data = e.vcall(compiled, 0xc, &args![]).u32();
            } else {
                if !cache_found {
                    return 0;
                }
                let file = get_file(e, cache_path);
                if file == 0 {
                    return 0;
                }
                data = 0;
                if e.mem.u8(file + 0x2c) != 0 {
                    (data, size) = read_file(e, file);
                    allocated = true;
                }
                e.vcall(file, 0, &args![1u32]);
                if data == 0 {
                    return 0;
                }
            }
            if appended != 0 {
                e.mem.set_u32(appended, 0);
                e.mem.set_u32(appended + 4, 0);
            }
        }
        let mut made = 0u32;
        if data != 0 {
            let maker = e.global::<u32>(SHADER_MAKER);
            if maker != 0 {
                typed_call!(
                    crate::shader::FAMILY,
                    0x00b7_fd90,
                    crate::shader::package::append(
                        e,
                        crate::word_as(maker),
                        crate::word_as(name),
                        crate::word_as(data),
                        crate::word_as(size)
                    )
                );
            } else {
                let renderer = e.global::<u32>(RENDERER);
                let device = e.mem.u32(renderer.wrapping_add(0x288));
                let handle = f + kind.handle;
                // With the native resources on (`NV_NATIVE_DRAW`, DESIGN F stage 4, PR 4.1): made
                // for the renderer directly, the same answer.
                let failed = match engine_core::native_draw::create_shader(
                    e, device, kind.pixel, data, handle,
                ) {
                    Some(failed) => failed,
                    None => e
                        .vcall(device, kind.create_slot, &args![data, handle])
                        .u32(),
                };
                if failed != 0 {
                    return report(e, f + kind.cache_error, kind.create_error, cache_path);
                }
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x00aa_13e0,
                    crate::crt::ni_file::allocate(e, crate::word_as(kind.object_size))
                )
                .into_ret()
                .u32();
                made = if block != 0 {
                    let renderer = e.global::<u32>(RENDERER);
                    e.call(kind.constructor, &args![block, renderer]).u32()
                } else {
                    0
                };
                let handle = e.mem.u32(handle);
                e.vcall(made, kind.object_slot, &args![handle]);
            }
        }
        if allocated {
            e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, data]);
        }
        made
    })
}

// Typed from 00be0fe0
/// `BSShader::CompileVertexShaderHLSL`: the shader from the package, from a cache file that is new enough, or from the
/// compiler. Null when none gives one the device takes.
pub fn bs_shader_compile_vertex_shader_hlsl(
    e: &mut Engine,
    _unused_this: Ptr,
    path: Ptr,
    macros: Ptr,
    profile: Ptr,
    name: Ptr,
) -> Ptr {
    let made = compile_hlsl(
        e,
        &VERTEX_COMPILE,
        path.addr(),
        macros.addr(),
        profile.addr(),
        name.addr(),
    );
    Ptr::new(made)
}

// Typed from 00be1750
/// `BSShader::CompilePixelShaderHLSL`: as [`bs_shader_compile_vertex_shader_hlsl`], but it asks for the source's time
/// first, and `00b4f380` can replace a `ps_2` profile.
pub fn bs_shader_compile_pixel_shader_hlsl(
    e: &mut Engine,
    _unused_this: Ptr,
    path: Ptr,
    macros: Ptr,
    profile: Ptr,
    name: Ptr,
) -> Ptr {
    let made = compile_hlsl(
        e,
        &PIXEL_COMPILE,
        path.addr(),
        macros.addr(),
        profile.addr(),
        name.addr(),
    );
    Ptr::new(made)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00be_0fe0, bs_shader_compile_vertex_shader_hlsl(Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00be_1750, bs_shader_compile_pixel_shader_hlsl(Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr),
    ]
}
