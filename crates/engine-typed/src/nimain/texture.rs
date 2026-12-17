//! `NiTexture`: memory size, cached fallback color textures and viewer strings
//! (`00a62670`, `00a62690`, `00a62a10`, `00a62a40`).

use super::helpers::{append_slot_viewer_text, VIEWER_STRING_INT, VIEWER_STRING_NAME};
use super::object_net;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiTexture` RTTI, globals and builder constants.
const TEXTURE_RTTI: u32 = 0x011f_450c;
const BUILDER_POINTER: u32 = 0x011a_9600;
const DEFAULT_BUILDER: u32 = 0x00a6_2690;
const COLOR_CACHE: u32 = 0x011f_4514;
const COLOR_CACHE_LEN: u32 = 10;
const REQUEST_INDEX_MASK: u32 = 0x7fff_ffff;
const BUILD_COLOR_TEXTURE: u32 = 0x00a6_2330;
const BUILD_TABLE: u32 = 0x011f_4600;
const TEXT_STATE: u32 = 0x0104_4a7c;

/// `NiTexture` and `NiTexture::RendererData` field offsets.
const FIELD_RENDERER_DATA: u32 = 0x24;
const RENDERER_DATA_WIDTH: u32 = 0x0c;
const RENDERER_DATA_HEIGHT: u32 = 0x10;
const RENDERER_DATA_BITS_PER_PIXEL: u32 = 0x15;
const RENDERER_DATA_STATE: u32 = 0x5b;

/// Float bit patterns for `1.0` and `0.0` stored into the two 4-float RGBA descriptors.
const FLOAT_ONE: u32 = 0x3f80_0000;
const FLOAT_ZERO: u32 = 0;
const COLOR_PAIR_BYTES: u32 = 0x20;
const COLOR_STRIDE: u32 = 0x10;

/// Returns `(first_color, second_color, face_count)` matching the exe jump table at `00a629ec`.
fn fallback_colors(request: u32) -> ([u32; 4], [u32; 4], u32) {
    match request {
        0x8000_0001 => (
            [FLOAT_ONE, FLOAT_ONE, FLOAT_ZERO, FLOAT_ONE],
            [FLOAT_ZERO, FLOAT_ZERO, FLOAT_ONE, FLOAT_ONE],
            1,
        ),
        0x8000_0002 => (
            [FLOAT_ONE, FLOAT_ZERO, FLOAT_ZERO, FLOAT_ONE],
            [FLOAT_ZERO, FLOAT_ONE, FLOAT_ZERO, FLOAT_ONE],
            6,
        ),
        0x8000_0003 => (
            [FLOAT_ONE, FLOAT_ONE, FLOAT_ZERO, FLOAT_ONE],
            [FLOAT_ZERO, FLOAT_ONE, FLOAT_ONE, FLOAT_ONE],
            1,
        ),
        0x8000_0004 => (
            [FLOAT_ONE, FLOAT_ONE, FLOAT_ZERO, FLOAT_ONE],
            [FLOAT_ONE, FLOAT_ZERO, FLOAT_ZERO, FLOAT_ONE],
            1,
        ),
        0x8000_0006 => (
            [FLOAT_ZERO, FLOAT_ONE, FLOAT_ONE, FLOAT_ONE],
            [FLOAT_ZERO, FLOAT_ONE, FLOAT_ONE, FLOAT_ONE],
            1,
        ),
        0x8000_0007 => (
            [FLOAT_ONE, FLOAT_ONE, FLOAT_ZERO, FLOAT_ONE],
            [FLOAT_ZERO, FLOAT_ONE, FLOAT_ZERO, FLOAT_ONE],
            6,
        ),
        0x8000_0008 => (
            [FLOAT_ONE, FLOAT_ZERO, FLOAT_ONE, FLOAT_ONE],
            [FLOAT_ZERO, FLOAT_ONE, FLOAT_ZERO, FLOAT_ONE],
            6,
        ),
        0x8000_0009 => (
            [FLOAT_ZERO, FLOAT_ONE, FLOAT_ONE, FLOAT_ONE],
            [FLOAT_ZERO, FLOAT_ONE, FLOAT_ZERO, FLOAT_ONE],
            6,
        ),
        _ => (
            [FLOAT_ONE, FLOAT_ZERO, FLOAT_ONE, FLOAT_ONE],
            [FLOAT_ONE, FLOAT_ZERO, FLOAT_ONE, FLOAT_ONE],
            1,
        ),
    }
}

// Typed from 00a62670
/// `NiTexture::GetMemorySize`: returns `(bpp >> 3) * height * width`, or 0 without renderer data.
pub fn get_memory_size(e: &mut Engine, this: Ptr) -> u32 {
    let data = e.mem.u32(this.addr().wrapping_add(FIELD_RENDERER_DATA));
    if data == 0 {
        return 0;
    }
    let bytes_per_pixel = u32::from(e.mem.u8(data.wrapping_add(RENDERER_DATA_BITS_PER_PIXEL)) >> 3);
    bytes_per_pixel
        .wrapping_mul(e.mem.u32(data.wrapping_add(RENDERER_DATA_HEIGHT)))
        .wrapping_mul(e.mem.u32(data.wrapping_add(RENDERER_DATA_WIDTH)))
}

// Typed from 00a62690
/// Lazily populates and returns cached fallback texture slot `011f4514[request & 0x7fffffff]`.
pub fn cached_color_texture(e: &mut Engine, _unused: u32, request: u32) -> u32 {
    let index = request & REQUEST_INDEX_MASK;
    if index >= COLOR_CACHE_LEN {
        return 0;
    }
    let slot = COLOR_CACHE.wrapping_add(index.wrapping_mul(4));
    if e.mem.u32(slot) == 0 {
        let (first, second, count) = fallback_colors(request);
        e.with_stack(COLOR_PAIR_BYTES, |e, frame| {
            let first_color = frame.addr();
            let second_color = frame.addr().wrapping_add(COLOR_STRIDE);
            for i in 0..4u32 {
                e.mem
                    .set_u32(first_color.wrapping_add(i * 4), first[i as usize]);
                e.mem
                    .set_u32(second_color.wrapping_add(i * 4), second[i as usize]);
            }
            let object = e
                .call(
                    BUILD_COLOR_TEXTURE,
                    &args![second_color, first_color, BUILD_TABLE, count],
                )
                .u32();
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a5_f860,
                crate::dispatch::methods::interlocked_decrement_initialize(
                    e,
                    Ptr::new(slot),
                    Ptr::new(object),
                )
            );
        });
    }
    e.mem.u32(slot)
}

// Typed from 00a62a10
/// Dispatches negative requests through the builder pointer at `011a9600` (defaulting to `00a62690`).
pub fn request_color_texture(e: &mut Engine, first: u32, request: u32) -> u32 {
    if (request as i32) >= 0 {
        return 0;
    }
    let mut builder = e.global::<u32>(BUILDER_POINTER);
    if builder == 0 {
        builder = DEFAULT_BUILDER;
        e.set_global(BUILDER_POINTER, builder);
    }
    e.call(builder, &args![first, request]).u32()
}

// Typed from 00a62a40
/// `NiTexture::GetViewerStrings`: appends base strings, class name and renderer-data state byte.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_ca80,
        object_net::get_viewer_strings(e, this.cast(), strings)
    );
    e.with_stack(4, |e, slot| {
        let class_name = e.global::<u32>(TEXTURE_RTTI);
        let text = e.call(VIEWER_STRING_NAME, &args![class_name]).u32();
        append_slot_viewer_text(e, strings, slot.addr(), text);
        let data = e.mem.u32(this.addr().wrapping_add(FIELD_RENDERER_DATA));
        let state = if data == 0 {
            0
        } else {
            u32::from(e.mem.u8(data.wrapping_add(RENDERER_DATA_STATE)))
        };
        let text = e.call(VIEWER_STRING_INT, &args![TEXT_STATE, state]).u32();
        append_slot_viewer_text(e, strings, slot.addr(), text);
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a6_2670, get_memory_size(Ptr) -> u32),
        entry!(0x00a6_2690, cached_color_texture(u32, u32) -> u32),
        entry!(0x00a6_2a10, request_color_texture(u32, u32) -> u32),
        entry!(0x00a6_2a40, get_viewer_strings(Ptr, Ptr)),
    ]
}
