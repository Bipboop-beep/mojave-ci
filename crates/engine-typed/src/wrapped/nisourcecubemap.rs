use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The word an empty `NiFixedString` holds (`0109b220`); names equal to it are not counted.
const NULL_NAME: u32 = 0x0109_b220;
/// Imported `InterlockedIncrement` / `InterlockedDecrement` (import slots).
const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// The byte that makes the texture load at once (`011a9594`).
const LOAD_AT_ONCE: u32 = 0x011a_9594;

/// `00a5b690` (`cdecl`, the text): a new `NiFixedString` handle for it (with
/// one reference).
const FIXED_STRING_CREATE: u32 = 0x00a5_b690;

// Typed from 00a5fe30
/// `NiSourceCubeMap::Create`: a texture for a cube map file with these format preferences.
pub fn ni_source_cube_map_create(
    e: &mut Engine,
    extra: u32,
    name: Ptr,
    preferences: Ptr,
    flag: u8,
) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(0x48u32))
    )
    .into_ret()
    .u32();
    let texture = if block != 0 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_fc10,
            crate::nimain::source_texture::construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    for word in 0..3u32 {
        let value = e.mem.u32(preferences.addr().wrapping_add(4 * word));
        e.mem.set_u32(texture.wrapping_add(0x18 + 4 * word), value);
    }
    e.mem.set_u8(texture.wrapping_add(0x41), flag);
    e.mem.set_u32(texture.wrapping_add(0x44), extra);
    if !name.is_null() {
        let handle = e.call(FIXED_STRING_CREATE, &args![name]).u32();
        let file = texture.wrapping_add(0x30);
        if e.mem.u32(file) != handle {
            if handle != e.global::<u32>(NULL_NAME) {
                e.call(IMPORT_INTERLOCKED_INCREMENT, &args![handle.wrapping_sub(8)]);
            }
            let old = e.mem.u32(file);
            if old != e.global::<u32>(NULL_NAME) {
                e.call(IMPORT_INTERLOCKED_DECREMENT, &args![old.wrapping_sub(8)]);
            }
            e.mem.set_u32(file, handle);
        }
        typed_call!(
            crate::animation::FAMILY,
            0x00a5_7500,
            crate::animation::kfm_tool::standardize_file_path(e, crate::word_as(file))
        );
        typed_call!(
            crate::nimain::FAMILY,
            0x00a7_6960,
            crate::nimain::image_converter::convert_filename_to_platform_specific_fixed(
                e,
                crate::word_as(file),
                crate::word_as(texture.wrapping_add(0x34))
            )
        );
        if handle != e.global::<u32>(NULL_NAME) {
            e.call(IMPORT_INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
        }
    }
    if e.global::<u8>(LOAD_AT_ONCE) != 0 && !e.vcall(texture, 0xac, &args![]).bool() {
        e.vcall(texture, 0, &args![1u32]);
        return Ptr::NULL;
    }
    Ptr::new(texture)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x00a5_fe30, ni_source_cube_map_create(u32, Ptr, Ptr, u8) -> Ptr)]
}
