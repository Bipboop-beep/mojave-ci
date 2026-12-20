//! `BSAudio/run_00aea5c0` (Xbox PDB source unit), subsystem `BSAudio`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! Two virtual methods of `BSWin32Audio` (RTTI `.?AVBSWin32Audio@@`, PC
//! vtable `010a39d8`): slot +0x14 (`00aea5c0`) and slot +0x18
//! (`00aea640`). By their bodies they create a game sound and fix a sound
//! path; the Xbox PDB's `BSAudio` has `CreateNewGameSound` and
//! `FixSoundPath` one slot later each, so those names are not confirmed.

use engine_core::prelude::*;

/// The game's memory manager object: `ECX` of `MemoryManager::Allocate`.
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// `MemoryManager::Allocate` (platform): `(manager, size)`.
const ALLOCATE: u32 = 0x00aa_3e40;
/// `"data\\sound\\"`.
const SOUND_FOLDER: u32 = 0x0107_ce20;

// Typed from 00aea5c0
/// Construct a Windows sound in a fresh 0x230-byte allocation.
// Translation incomplete: 00aea5c0 - SEH exception frame (FS:[0]) that frees the block if the constructor throws is not modelled.
pub fn fn_00aea5c0(e: &mut Engine, _this: Ptr, argument: u32) -> Ptr {
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x230u32]).u32();
    if block == 0 {
        Ptr::NULL
    } else {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::game_sound::FAMILY,
            0x00ae_ac20,
            crate::game_sound::sound::construct_named(
                e,
                crate::word_as(block),
                crate::word_as(argument)
            )
        ))
        .ptr()
    }
}

// Typed from 00aea640
/// Expand fx and song paths relative to the sound directory.
// Translation incomplete: 00aea640 - the /GS stack cookie check (00ec408c) is not modelled.
pub fn fn_00aea640(e: &mut Engine, _this: Ptr, path: Ptr) {
    if path.is_null() {
        return;
    }
    let p = path.addr();
    let fx = e.mem.u8(p) == b'f' && e.mem.u8(p.wrapping_add(1)) == b'x';
    let song = !fx
        && e.mem.u8(p) == b's'
        && e.mem.u8(p.wrapping_add(1)) == b'o'
        && e.mem.u8(p.wrapping_add(2)) == b'n'
        && e.mem.u8(p.wrapping_add(3)) == b'g';
    if fx || song {
        e.with_stack(0x10c, |e, copy| {
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_65a6,
                crate::crt::string_b::strcpy_s(
                    e,
                    crate::word_as(copy),
                    crate::word_as(0x104u32),
                    crate::word_as(path)
                )
            );
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_65a6,
                crate::crt::string_b::strcpy_s(
                    e,
                    crate::word_as(path),
                    crate::word_as(0x104u32),
                    crate::word_as(SOUND_FOLDER)
                )
            );
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_6bd2,
                crate::crt::string::strcat_s(
                    e,
                    crate::word_as(path),
                    crate::word_as(0x104u32),
                    crate::word_as(copy)
                )
            );
        });
    }
}

const HEAP_FREE: u32 = 0x00aa_4060;

// Typed from 00aea700
/// Tear down Windows audio and honor the caller's free flag.
pub fn fn_00aea700(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ae_a210,
        crate::bs_audio::win_audio::fn_00aea210(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        e.call(HEAP_FREE, &args![MEMORY_MANAGER, this]);
    }
    this
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ae_a700, fn_00aea700(Ptr, u32)-> Ptr),
        entry!(0x00ae_a5c0, fn_00aea5c0(Ptr, u32)-> Ptr),
        entry!(0x00ae_a640, fn_00aea640(Ptr, Ptr)),
    ]
}
