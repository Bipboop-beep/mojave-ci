use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `LipSynchAnim` (Xbox PDB), 0x10 bytes (the PC code allocates 0x10 and
    /// uses these offsets).
    pub struct LipSynchAnim: 0x10 {
        /// `iNumFrames` (Xbox PDB).
        0x00 iNumFrames: u32,
        /// `iStartingFrame` (Xbox PDB).
        0x04 iStartingFrame: i32,
        /// `ppPhonemes` (Xbox PDB): `float **`, one row of 16 per frame.
        0x08 ppPhonemes: u32,
        /// `ppModifiers` (Xbox PDB): `float **`, one row of 17 per frame.
        0x0C ppModifiers: u32,
    }
}

/// The game's allocator (`00401000`, `cdecl`, size).
const ALLOCATE: u32 = 0x0040_1000;
/// The game's `operator delete` (`00401030`, `cdecl`).
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `memset` (`00403d30`, `cdecl`: destination, value, count).
const MEMSET: u32 = 0x0040_3d30;
/// `00462d80`: reads bytes from a file (`thiscall`: buffer, count); the
/// count read.
const FILE_READ: u32 = 0x0046_2d80;
/// The word passed with 1 to the file's slot `0x14` (a seek) when the data
/// is unpacked a second time.
const SEEK_ARGUMENT_010A2480: u32 = 0x010a_2480;
/// `00403e20`: the address of a setting's value (`thiscall`).
const SETTING_VALUE: u32 = 0x0040_3e20;
/// The three settings that scale modifiers 14, 15 and 16.
const SETTING_011C6528: u32 = 0x011c_6528;
const SETTING_011C6534: u32 = 0x011c_6534;
const SETTING_011C651C: u32 = 0x011c_651c;
/// The most frames a file may have.
const MAX_FRAMES: u32 = 0xf_4240;

/// `MUL` by `factor` with the compiler's overflow guard (`SETO; NEG; OR`):
/// `0xffffffff` when the product does not fit in a word.
fn checked_size(count: u32, factor: u32) -> u32 {
    let product = u64::from(count) * u64::from(factor);
    if product > u64::from(u32::MAX) {
        u32::MAX
    } else {
        product as u32
    }
}

// Typed from 004d4f70
/// No map name: the [`LipSynchAnim`] constructor for `frames` frames from
/// `start`: allocates the two row tables and one zeroed block of
/// `frames * 0x440` bytes, giving frame `i` phoneme row `block + 0x84 * i`
/// and modifier row `block + 0x84 * i + 0x40`. Returns `this`.
pub fn fn_004d4f70(
    e: &mut Engine,
    this: Ptr<LipSynchAnim>,
    frames: u32,
    start: i32,
) -> Ptr<LipSynchAnim> {
    e.set(this, LipSynchAnim::iNumFrames, frames);
    e.set(this, LipSynchAnim::iStartingFrame, start);
    let count = e.get(this, LipSynchAnim::iNumFrames);
    let phonemes = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(checked_size(count, 4)))
    )
    .into_ret()
    .u32();
    e.set(this, LipSynchAnim::ppPhonemes, phonemes);
    let count = e.get(this, LipSynchAnim::iNumFrames);
    let modifiers = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(checked_size(count, 4)))
    )
    .into_ret()
    .u32();
    e.set(this, LipSynchAnim::ppModifiers, modifiers);
    let count = e.get(this, LipSynchAnim::iNumFrames);
    let mut block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(
            e,
            crate::word_as(checked_size(count.wrapping_mul(0x110), 4))
        )
    )
    .into_ret()
    .u32();
    let count = e.get(this, LipSynchAnim::iNumFrames);
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(block),
            crate::word_as(0u32),
            crate::word_as(count.wrapping_mul(0x440))
        )
    );
    let mut index = 0u32;
    while index < e.get(this, LipSynchAnim::iNumFrames) {
        let phonemes = e.get(this, LipSynchAnim::ppPhonemes);
        e.mem.set_u32(phonemes.wrapping_add(index * 4), block);
        block = block.wrapping_add(0x40);
        let modifiers = e.get(this, LipSynchAnim::ppModifiers);
        e.mem.set_u32(modifiers.wrapping_add(index * 4), block);
        block = block.wrapping_add(0x44);
        index += 1;
    }
    this
}

// Typed from 004d5350
/// `LipSynchAnim::LoadFromFile_ov2` (engine map), `cdecl`: reads an
/// animation from an open file and deletes the file (its slot 0 with 1).
/// 0 when there is no file or it does not open (slot `0x20(1, 0)`).
///
/// The file starts with a 12-byte header (format, data size, packed flag).
/// A header whose first word is not 1 is an old file: the rest of the file
/// (its size, slot `0x28`, less one) is read once to count the unpacked
/// size, the file is sought back (slot `0x14(1, [010a2480])`), and the
/// data is read packed; otherwise the size is less the header. The data
/// (in a block 0x10 bytes larger) is unpacked ([`fn_004d5880`]) or read as
/// is, then parsed ([`fn_004d5570`]).
pub fn lip_synch_anim_load_from_file_ov2(e: &mut Engine, file: u32) -> u32 {
    if file == 0 || !e.vcall(file, 0x20, &args![1u32, 0u32]).bool() {
        if file != 0 {
            e.vcall(file, 0, &args![1u32]);
        }
        return 0;
    }
    e.with_stack(0xc, |e, header| {
        let header = header.addr();
        let mut remaining = e.vcall(file, 0x28, &args![]).u32();
        typed_call!(
            crate::forms::FAMILY,
            0x0046_2d80,
            crate::forms::file_records::tesdatahandler_update_frame_bytes(
                e,
                crate::word_as(file),
                crate::word_as(header),
                crate::word_as(0xcu32)
            )
        );
        if e.mem.u32(header) == 1 {
            remaining = remaining.wrapping_sub(0xc);
        } else {
            remaining = remaining.wrapping_sub(1);
            let seek = e.global::<u32>(SEEK_ARGUMENT_010A2480);
            e.vcall(file, 0x14, &args![1u32, seek]);
            let packed = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(remaining))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::forms::FAMILY,
                0x0046_2d80,
                crate::forms::file_records::tesdatahandler_update_frame_bytes(
                    e,
                    crate::word_as(file),
                    crate::word_as(packed),
                    crate::word_as(remaining)
                )
            );
            let end = packed.wrapping_add(remaining);
            let mut size = 0u32;
            let mut offset = 0u32;
            while packed.wrapping_add(offset) < end {
                if e.mem.u8(packed.wrapping_add(offset)) != 0 {
                    size = size.wrapping_add(1);
                    offset = offset.wrapping_add(1);
                } else {
                    offset = offset.wrapping_add(1);
                    let zeros = e.mem.u16(packed.wrapping_add(offset));
                    size = size.wrapping_add(u32::from(zeros));
                    offset = offset.wrapping_add(2);
                }
            }
            e.mem.set_u32(header + 4, size);
            e.mem.set_u32(header, 1);
            e.mem.set_u32(header + 8, 1);
            let seek = e.global::<u32>(SEEK_ARGUMENT_010A2480);
            e.vcall(file, 0x14, &args![1u32, seek]);
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(packed))
            );
        }
        let size = e.mem.u32(header + 4);
        let data = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(size.wrapping_add(0x10)))
        )
        .into_ret()
        .u32();
        if e.mem.u32(header + 8) & 1 != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_5880,
                crate::cell_refs::lipsynchanim::fn_004d5880(
                    e,
                    crate::word_as(file),
                    crate::word_as(data),
                    crate::word_as(remaining),
                    crate::word_as(size)
                )
            )
            .into_ret()
            .bool();
        } else {
            typed_call!(
                crate::forms::FAMILY,
                0x0046_2d80,
                crate::forms::file_records::tesdatahandler_update_frame_bytes(
                    e,
                    crate::word_as(file),
                    crate::word_as(data),
                    crate::word_as(size)
                )
            );
        }
        let anim = typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_5570,
            crate::cell_refs::lipsynchanim::fn_004d5570(
                e,
                crate::word_as(data),
                crate::word_as(size)
            )
        )
        .into_ret()
        .u32();
        e.vcall(file, 0, &args![1u32]);
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(data))
        );
        anim
    })
}

// Typed from 004d5570
/// No map name, `cdecl`: parses `size` bytes of animation data: frame
/// count (at most 1000000), starting frame, then per frame 16 phoneme and
/// 17 modifier floats (copied through the FPU); modifiers 14, 15 and 16 are
/// scaled by the settings at `011c6528`, `011c6534` and `011c651c`. 0 for
/// no data, too many frames, or data that ends early (the animation built
/// so far is deleted).
pub fn fn_004d5570(e: &mut Engine, data: u32, size: u32) -> u32 {
    if data == 0 || size == 0 {
        return 0;
    }
    let mut offset = 0u32;
    let mut anim = 0u32;
    let fail = |e: &mut Engine, anim: u32| {
        if anim != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_5850,
                crate::cell_refs::destroy::lip_synch_anim_scalar_deleting_destructor(
                    e,
                    crate::word_as(Ptr::<()>::new(anim)),
                    crate::word_as(1u32)
                )
            );
        }
        0
    };
    if offset.wrapping_add(4) > size {
        return fail(e, anim);
    }
    let frames = e.mem.u32(data.wrapping_add(offset));
    offset = offset.wrapping_add(4);
    if frames > MAX_FRAMES {
        return 0;
    }
    if offset.wrapping_add(4) > size {
        return fail(e, anim);
    }
    let start = e.mem.i32(data.wrapping_add(offset));
    offset = offset.wrapping_add(4);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x10u32))
    )
    .into_ret()
    .u32();
    anim = if block != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_4f70,
            crate::cell_refs::lipsynchanim::fn_004d4f70(
                e,
                crate::word_as(Ptr::<()>::new(block)),
                crate::word_as(frames),
                crate::word_as(start)
            )
        )
        .into_ret()
        .ptr::<()>()
        .addr()
    } else {
        0
    };
    let this = Ptr::<LipSynchAnim>::new(anim);
    for frame in 0..frames {
        for index in 0..0x10u32 {
            if offset.wrapping_add(4) > size {
                return fail(e, anim);
            }
            let row = e.mem.u32(e.get(this, LipSynchAnim::ppPhonemes) + frame * 4);
            let value = x87_quiet_bits(e.mem.u32(data.wrapping_add(offset)));
            e.mem.set_u32(row.wrapping_add(index * 4), value);
            offset = offset.wrapping_add(4);
        }
        for index in 0..0x11u32 {
            if offset.wrapping_add(4) > size {
                return fail(e, anim);
            }
            let row = e
                .mem
                .u32(e.get(this, LipSynchAnim::ppModifiers) + frame * 4);
            let value = x87_quiet_bits(e.mem.u32(data.wrapping_add(offset)));
            e.mem.set_u32(row.wrapping_add(index * 4), value);
            offset = offset.wrapping_add(4);
        }
        for (field, setting) in [
            (0x38u32, SETTING_011C6528),
            (0x3c, SETTING_011C6534),
            (0x40, SETTING_011C651C),
        ] {
            let source = e
                .mem
                .u32(e.get(this, LipSynchAnim::ppModifiers) + frame * 4);
            let factor = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, crate::word_as(setting))
            )
            .into_ret()
            .u32();
            let product = x87_mul(
                x87_load32(e.mem.u32(source + field)),
                x87_m32(e.mem.u32(factor)),
            );
            let target = e
                .mem
                .u32(e.get(this, LipSynchAnim::ppModifiers) + frame * 4);
            e.mem.set_u32(target + field, x87_store32(product));
        }
    }
    anim
}

// Typed from 004d5880
/// No map name, `cdecl`: unpacks `remaining` bytes of the file into `out`:
/// a non-zero byte is copied, a 0 byte is followed by a 16-bit count of
/// zero bytes to write (`memset`) and counts as three. False when a read of
/// the next byte returns 0 (the rest is left). The fourth word is passed
/// but not read.
pub fn fn_004d5880(e: &mut Engine, file: u32, out: u32, remaining: u32, _unused_3: u32) -> bool {
    let mut out = out;
    let mut left = remaining;
    e.with_stack(0x10, |e, frame| {
        let count = frame.addr();
        let byte = frame.addr() + 7;
        while left != 0 {
            e.mem.set_u8(byte, 0);
            if typed_call!(
                crate::forms::FAMILY,
                0x0046_2d80,
                crate::forms::file_records::tesdatahandler_update_frame_bytes(
                    e,
                    crate::word_as(file),
                    crate::word_as(byte),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .u32()
                == 0
            {
                return false;
            }
            let value = e.mem.u8(byte);
            if value != 0 {
                e.mem.set_u8(out, value);
                out = out.wrapping_add(1);
                left = left.wrapping_sub(1);
            } else {
                e.mem.set_u16(count, 0);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0046_2d80,
                    crate::forms::file_records::tesdatahandler_update_frame_bytes(
                        e,
                        crate::word_as(file),
                        crate::word_as(count),
                        crate::word_as(2u32)
                    )
                );
                let zeros = u32::from(e.mem.u16(count));
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_3d30,
                    crate::crt::mem::memset_wrapper(
                        e,
                        crate::word_as(out),
                        crate::word_as(0u32),
                        crate::word_as(zeros)
                    )
                );
                out = out.wrapping_add(zeros);
                left = left.wrapping_sub(3);
            }
        }
        true
    })
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x004d_4f70,
            fn_004d4f70(Ptr<LipSynchAnim>, u32, i32) -> Ptr<LipSynchAnim>
        ),
        entry!(0x004d_5350, lip_synch_anim_load_from_file_ov2(u32) -> u32),
        entry!(0x004d_5570, fn_004d5570(u32, u32) -> u32),
        entry!(0x004d_5880, fn_004d5880(u32, u32, u32, u32) -> bool),
    ]
}
