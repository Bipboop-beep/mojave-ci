use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `NiDX9Renderer` (PC only; RTTI `.?AVNiDX9Renderer@@`), 0xB80 bytes (its deleting
    /// destructor frees 0xB80). Fields by their use in this unit.
    pub struct NiDX9Renderer: 0xB80 {
        /// A `CRITICAL_SECTION` guarding the textures' renderer data (+0x180).
        0x180 texture_lock: u32,
        /// The vertex declaration `00e696a0` makes (position, normal, colour, one UV set).
        0x280 declaration_pncu: u32,
        /// The vertex declaration `00e69790` makes (the same with a second UV float).
        0x284 declaration_pncuu: u32,
        /// `IDirect3DDevice9*`.
        0x288 device: u32,
        /// The background colour as a `D3DCOLOR` (`0xAARRGGBB`; bytes B, G, R, A).
        0x5E0 background_color: u32,
        /// The word `00e757d0` answers.
        0x5EC word_5ec: u32,
        /// The word `00e695e0` answers.
        0x8A0 word_8a0: u32,
        /// The byte `00e695f0` answers.
        0x8A4 byte_8a4: u8,
        /// The object `00e69600` answers and `00e69620` calls.
        0x884 object_884: u32,
        /// The current render target group (`00e75810` answers it; the clear and the
        /// viewport read its size).
        0x888 target_group: u32,
        /// The object `00e69960`, `00e69970` and `00e699c0` call.
        0x8B8 object_8b8: u32,
        /// The object `00e69660` calls `00e8bf80` on.
        0x8BC object_8bc: u32,
        /// The object `00e69640` calls (vtable `010f086c`).
        0x8C4 object_8c4: u32,
        /// The object `00e71cc0` calls `00e8bd40` on.
        0x8C8 object_8c8: u32,
        /// The shaders `PurgeAllD3DShaders` releases: an `NiTPointerList` (head, tail, count).
        0x90C shader_list_head: u32,
        0x910 shader_list_tail: u32,
        0x914 shader_list_count: u32,
    }
}

/// `00a29680` (`cdecl`, a format and its arguments): the debug print.
/// `InterlockedIncrement` / `InterlockedDecrement` (KERNEL32 import slots).
/// `EnterCriticalSection` / `LeaveCriticalSection` (KERNEL32 import slots).
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

// Typed from 00e6dc40
/// Makes the renderer's data for a texture under the renderer's lock. True when it has data.
pub fn fn_00e6dc40(e: &mut Engine, this: Ptr<NiDX9Renderer>, texture: Ptr) -> bool {
    let lock = this.addr().wrapping_add(0x180);
    e.call(ENTER_CRITICAL_SECTION, &args![lock]);
    let mut data = e.mem.u32(texture.addr().wrapping_add(0x24));
    if data == 0 {
        data = typed_call!(
            crate::render::FAMILY,
            0x00e6_8ef0,
            crate::render::unplaced_b_g5::source_texture_create_data(
                e,
                crate::word_as(texture),
                crate::word_as(this)
            )
        )
        .addr();
    }
    e.call(LEAVE_CRITICAL_SECTION, &args![lock]);
    data != 0
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x00e6_dc40,
        fn_00e6dc40(Ptr<NiDX9Renderer>, Ptr) -> bool
    )]
}
