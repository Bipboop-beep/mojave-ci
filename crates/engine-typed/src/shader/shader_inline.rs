//! The code the compiler expands in place in the shaders' loaders (the `shader_inline` set of the
//! translation in `engine-bs`'s `geometrydecalshader`): the `NiPointer` assignment and release,
//! the reference counts of passes and texture stages, the source blocks of a loader's stack frame,
//! and the indexed compile loop.
//!
//! The loaders (`00bb01c0`, `00bb0360`, `00bb13d0`) fill source blocks on their stack frame and
//! compile each into a global or member `NiPointer`.

pub(super) use super::bs_shader::assign_pointer as ni_pointer_assign;
pub(super) use super::bs_shader::clear_pointer as ni_pointer_clear;
use engine_core::{args, Engine};

/// `BSShader::MakePath` (`00be0c00`, `cdecl`: the HLSL file name, the 0x104-byte path buffer) and
/// the formatter `00406d00` (`cdecl`: buffer, size, format, then the format's words).
pub(crate) const MAKE_PATH: u32 = 0x00be_0c00;
pub(crate) const FORMAT: u32 = 0x0040_6d00;
/// `BSShader::CompileVertexShaderHLSL` (`00be0fe0`) and `::CompilePixelShaderHLSL` (`00be1750`)
/// (engine map; `thiscall` on the shader: path, macros, profile, compiled file name; they answer
/// the shader object).
pub(crate) const COMPILE_VERTEX_SHADER: u32 = 0x00be_0fe0;
pub(crate) const COMPILE_PIXEL_SHADER: u32 = 0x00be_1750;

/// One source block of a loader's stack frame: at `offset` the explicit words (the HLSL file
/// name, then the macro name/value pairs, then the null name that ends them), then `cleared`
/// bytes cleared through `memset` (none when 0).
pub(crate) struct ShaderSource {
    pub(crate) offset: u32,
    pub(crate) words: &'static [u32],
    pub(crate) cleared: u32,
}

/// The frame offsets of a loader's compiled-name buffer and path buffer (0x104 bytes each).
pub(crate) struct ShaderBuffers {
    pub(crate) name: u32,
    pub(crate) path: u32,
}

/// The source blocks written into the frame, in the exe's order: the explicit words, then
/// `memset` of the rest of the block.
pub(crate) fn set_up_sources(e: &mut Engine, frame: u32, sources: &[ShaderSource]) {
    for source in sources {
        let block = frame + source.offset;
        for (index, word) in source.words.iter().enumerate() {
            let index = u32::try_from(index).expect("a source block's words fit");
            e.mem.set_u32(block + 4 * index, *word);
        }
        if source.cleared != 0 {
            let words = u32::try_from(source.words.len()).expect("a source block's words fit");
            let rest = block + 4 * words;
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_61c0,
                crate::crt::mem::memset(
                    e,
                    crate::word_as(rest),
                    0u32,
                    crate::word_as(source.cleared)
                )
            );
        }
    }
}

/// One compile of a loader: `MakePath` of the file at `source` into the path
/// buffer, the compiled name formatted from `format` with an optional `index` (`00406d00`: buffer, 0x104,
/// format, index), the vertex or pixel compile (`this`, path, the block's macros at +4, profile,
/// name); answers the compiled shader.
#[allow(clippy::too_many_arguments)]
pub(super) fn compile_source(
    e: &mut Engine,
    this: u32,
    frame: u32,
    buffers: &ShaderBuffers,
    source: u32,
    format: u32,
    index: Option<u32>,
    profile: u32,
    pixel: bool,
) -> u32 {
    let file = e.mem.u32(source);
    let path = frame + buffers.path;
    let name = frame + buffers.name;
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_0c00,
        crate::shader::shader_base::make_path(e, crate::word_as(file), crate::word_as(path))
    );
    if let Some(index) = index {
        e.call(FORMAT, &args![name, 0x104u32, format, index]);
    } else {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            FORMAT,
            crate::crt::game_wrappers::sprintf_s(e, &args![name, 0x104u32, format]);
            words name, 0x104u32, format
        );
    }
    let compile = if pixel {
        COMPILE_PIXEL_SHADER
    } else {
        COMPILE_VERTEX_SHADER
    };
    e.call(compile, &args![this, path, source + 4, profile, name])
        .u32()
}

/// The loaders' loop step: a block with a file is compiled ([`compile_source`]) into the
/// `NiPointer` at `slot`; a block without one clears that pointer (releasing what it held).
#[allow(clippy::too_many_arguments)]
pub(crate) fn compile_indexed_or_clear(
    e: &mut Engine,
    this: u32,
    frame: u32,
    buffers: &ShaderBuffers,
    block: u32,
    slot: u32,
    format: u32,
    index: u32,
    profile: u32,
    pixel: bool,
) {
    if e.mem.u32(frame + block) == 0 {
        ni_pointer_clear(e, slot);
        return;
    }
    let shader = compile_source(
        e,
        this,
        frame,
        buffers,
        frame + block,
        format,
        Some(index),
        profile,
        pixel,
    );
    ni_pointer_assign(e, slot, shader);
}

/// A pixel compile of a block with its name formatted from `format`, `MakePath` of the block's
/// file, the compile (`this`, path, the block's macros, profile, name) into `slot`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn compile_pixel_block(
    e: &mut Engine,
    this: u32,
    frame: u32,
    buffers: &ShaderBuffers,
    block: u32,
    slot: u32,
    format: u32,
    index: u32,
    profile: u32,
) {
    let name = frame + buffers.name;
    let path = frame + buffers.path;
    e.call(FORMAT, &args![name, 0x104u32, format, index]);
    let file = e.mem.u32(block);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00be_0c00,
        crate::shader::shader_base::make_path(e, crate::word_as(file), crate::word_as(path))
    );
    let shader = e
        .call(
            COMPILE_PIXEL_SHADER,
            &args![this, path, block + 4, profile, name],
        )
        .u32();
    ni_pointer_assign(e, slot, shader);
}

pub(super) struct ShaderCompile {
    pub(super) source: u32,
    pub(super) output: u32,
    pub(super) profile: u32,
    pub(super) pixel: bool,
    pub(super) slot: u32,
}
