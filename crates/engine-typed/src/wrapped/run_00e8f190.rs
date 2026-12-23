use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// What the texture manager's two queries use: the renderer (`011f4748`, whose +0x180 is a
/// `CRITICAL_SECTION`) with the imported `EnterCriticalSection` / `LeaveCriticalSection`
/// (import slots), the source lookup `00653290` (
/// `thiscall` on the texture, the word `011f444c`) and the renderer data maker `00e68ef0`
/// (unnamed; `cdecl`: the source, the manager's renderer).
const RENDERER: u32 = 0x011f_4748;
const IMPORT_ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const IMPORT_LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const SOURCE_TEXTURE_RTTI: u32 = 0x011f_444c;

/// The texture's renderer data (+0x24) under the renderer's lock; when there is none it is
/// made from the texture's source (`00653290`, `00e68ef0` with the manager's +0xc); no
/// source answers null.
fn renderer_data(e: &mut Engine, this: Ptr, texture: u32) -> u32 {
    let lock = e.mem.u32(RENDERER).wrapping_add(0x180);
    e.call(IMPORT_ENTER_CRITICAL_SECTION, &args![lock]);
    let mut data = e.mem.u32(texture.wrapping_add(0x24));
    if data == 0 {
        let source = typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3290,
            crate::dispatch::scene::cast(
                e,
                crate::word_as(texture),
                crate::word_as(SOURCE_TEXTURE_RTTI)
            )
        )
        .addr();
        if source == 0 {
            e.call(IMPORT_LEAVE_CRITICAL_SECTION, &args![lock]);
            return 0;
        }
        let renderer = e.mem.u32(this.addr().wrapping_add(0xc));
        data = typed_call!(
            crate::render::FAMILY,
            0x00e6_8ef0,
            crate::render::unplaced_b_g5::source_texture_create_data(
                e,
                crate::word_as(source),
                crate::word_as(renderer)
            )
        )
        .addr();
    }
    e.call(IMPORT_LEAVE_CRITICAL_SECTION, &args![lock]);
    data
}

// Typed from 00e90c70
/// Whether a texture's renderer data is complete, making it first when there is none.
pub fn fn_00e90c70(
    e: &mut Engine,
    this: Ptr,
    texture: u32,
    _unused_1: u32,
    _unused_2: u32,
) -> bool {
    if texture == 0 {
        return false;
    }
    let data = renderer_data(e, this, texture);
    if data == 0 {
        return false;
    }
    let mut target = e.vcall(data, 0xa4, &args![]).u32();
    if target == 0 {
        target = e.vcall(data, 0xac, &args![]).u32();
        if target == 0 {
            return true;
        }
    }
    e.vcall(target, 0x9c, &args![]).u32() != 0
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x00e9_0c70, fn_00e90c70(Ptr, u32, u32, u32) -> bool)]
}
