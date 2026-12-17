//! `NiPixelFormat` bit masks/shifts, word byte-swapping, and `NiTexture::RendererData`
//! replacement checkerboard helpers (from `NiAnimation/run_00a62150`).
//!
//! **Floats.** Colour component scaling in [`create_checkerboard`] runs at the thread's x87
//! precision ([`Real`]) and truncates via [`fistp_chop64`] to match the exe's `FMUL` + `FISTP`.

use super::{old_animation_converter, FAMILY};
use crate::native::{directed_rounding, float_precision, Main24, Real};
use engine_core::ptr::Ptr;
use engine_core::x87::fistp_chop64;
use engine_core::{typed_call, Engine};

/// `NiPixelFormat` offsets and flags.
const FORMAT_BITS_PER_PIXEL: u32 = 0x01;
const FORMAT_COMPONENTS: u32 = 0x14;
const COMPONENT_SIZE: u32 = 0x0c;
const COMPONENT_BITS: u32 = 0x08;
const COMPONENT_COUNT: u32 = 4;
const FLAG_LITTLE_ENDIAN: u8 = 0x01;

/// `NiTexture::RendererData` replacement globals.
const REPLACEMENT_DATA: u32 = 0x011f_4514;
const REPLACEMENT_DATA_COUNT: u32 = 10;
const REPLACEMENT_FORMAT: u32 = 0x011f_4600;
const PIXEL_FORMAT_WORDS: u32 = 0x11;
/// `.rdata` double constant `255.0`.
const COMPONENT_SCALE: u32 = 0x0101_e568;
/// Checkerboard dimensions (32x32 with 16x16 tiles).
const BOARD_SIDE: u32 = 0x20;
const PIXEL_DATA_SIZE: u32 = 0x74;

/// `NiPixelData` fields written when filling the checkerboard.
const PIXEL_DATA_PIXELS: u32 = 0x50;
const PIXEL_DATA_OFFSETS: u32 = 0x5c;
const PIXEL_DATA_LEVELS: u32 = 0x60;

fn find_component(e: &Engine, format: u32, kind: u32) -> Option<(u32, u32)> {
    let mut before = 0u32;
    for index in 0..COMPONENT_COUNT {
        let entry = format.wrapping_add(FORMAT_COMPONENTS + index * COMPONENT_SIZE);
        if e.mem.u32(entry) == kind {
            return Some((index, before));
        }
        before = before.wrapping_add(u32::from(e.mem.u8(entry.wrapping_add(COMPONENT_BITS))));
    }
    None
}

// Typed from 00a62150
/// Reverses the byte order of `count` 32-bit words in place.
pub fn swap_words(e: &mut Engine, words: Ptr, count: u32) {
    let mut at = words.addr();
    for _ in 0..count {
        let (b0, b1, b2, b3) = (
            e.mem.u8(at),
            e.mem.u8(at.wrapping_add(1)),
            e.mem.u8(at.wrapping_add(2)),
            e.mem.u8(at.wrapping_add(3)),
        );
        e.mem.set_u8(at, b3);
        e.mem.set_u8(at.wrapping_add(3), b0);
        e.mem.set_u8(at.wrapping_add(1), b2);
        e.mem.set_u8(at.wrapping_add(2), b1);
        at = at.wrapping_add(4);
    }
}

// Typed from 00a62190
/// `NiPixelFormat::GetMask`: returns the bitmask for component `kind`, or 0 when absent or
/// zero-width.
pub fn get_mask(e: &mut Engine, this: Ptr, kind: u32) -> u32 {
    let format = this.addr();
    let Some((index, before)) = find_component(e, format, kind) else {
        return 0;
    };
    let bits = e.mem.u8(format
        .wrapping_add(FORMAT_COMPONENTS + index * COMPONENT_SIZE)
        .wrapping_add(COMPONENT_BITS));
    if bits == 0 {
        return 0;
    }
    let mut sum = 0u32;
    let mut k = bits - 1;
    while k != 0 {
        sum = sum.wrapping_add(1u32.wrapping_shl(u32::from(k)));
        k -= 1;
    }
    let mask = sum.wrapping_add(1).wrapping_shl(before);
    if e.mem.u8(format) & FLAG_LITTLE_ENDIAN != 0 {
        return mask;
    }
    let bits_per_pixel = u32::from(e.mem.u8(format.wrapping_add(FORMAT_BITS_PER_PIXEL)));
    mask.swap_bytes()
        .wrapping_shr(0x20u32.wrapping_sub(bits_per_pixel))
}

// Typed from 00a62230
/// `NiPixelFormat::GetShift`: returns the bit shift for component `kind`, or 0 when absent.
pub fn get_shift(e: &mut Engine, this: Ptr, kind: u32) -> u8 {
    let format = this.addr();
    let Some((index, before)) = find_component(e, format, kind) else {
        return 0;
    };
    let before = before.to_le_bytes()[0];
    if e.mem.u8(format) & FLAG_LITTLE_ENDIAN != 0 {
        return before;
    }
    let bits = e.mem.u8(format
        .wrapping_add(FORMAT_COMPONENTS + index * COMPONENT_SIZE)
        .wrapping_add(COMPONENT_BITS));
    let used = bits.wrapping_add(before);
    let bits_per_pixel = u32::from(e.mem.u8(format.wrapping_add(FORMAT_BITS_PER_PIXEL)));
    bits_per_pixel.wrapping_sub(u32::from(used)).to_le_bytes()[0]
}

// Typed from 00a62280
/// Releases and clears all ten `NiTexture::RendererData` replacement pointers.
pub fn release_replacement_data(e: &mut Engine) {
    for i in 0..REPLACEMENT_DATA_COUNT {
        let slot = REPLACEMENT_DATA.wrapping_add(4 * i);
        let data = e.mem.u32(slot);
        if data != 0 {
            old_animation_converter::release(e, data);
            e.mem.set_u32(slot, 0);
        }
    }
}

// Typed from 00a622d0
/// Copies the 0x11-word `NiPixelFormat` into `ms_kReplacementFormat` and releases the ten
/// cached replacement data pointers.
pub fn set_replacement_format(e: &mut Engine, format: Ptr) {
    for i in 0..PIXEL_FORMAT_WORDS {
        let word = e.mem.u32(format.addr().wrapping_add(4 * i));
        e.mem.set_u32(REPLACEMENT_FORMAT.wrapping_add(4 * i), word);
    }
    release_replacement_data(e);
}

fn pack_colour_in<R: Real>(e: &mut Engine, format: Ptr, colour: u32) -> u32 {
    let scale = R::narrow(e.mem.f64(COMPONENT_SCALE));
    let mut packed = 0u32;
    for kind in 0..COMPONENT_COUNT {
        let shift = typed_call!(FAMILY, 0x00a6_2230, get_shift(e, format, kind));
        let channel = R::load(e.mem.u32(colour.wrapping_add(4 * kind)));
        let value = (channel * scale).wide();
        let [b0, b1, b2, b3, ..] = fistp_chop64(value).to_le_bytes();
        let placed = u32::from_le_bytes([b0, b1, b2, b3]).wrapping_shl(u32::from(shift));
        let mask = typed_call!(FAMILY, 0x00a6_2190, get_mask(e, format, kind));
        packed |= mask & placed;
    }
    packed
}

fn pack_colour(e: &mut Engine, format: Ptr, colour: u32) -> u32 {
    if directed_rounding() {
        pack_colour_in::<Main24>(e, format, colour)
    } else if float_precision() {
        pack_colour_in::<f32>(e, format, colour)
    } else {
        pack_colour_in::<f64>(e, format, colour)
    }
}

// Typed from 00a62330
/// Creates a 32x32 checkerboard `NiPixelData` of `faces` faces using two RGBA float colours
/// packed into `format`.
pub fn create_checkerboard(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    format: Ptr,
    faces: u32,
) -> Ptr {
    e.with_stack(8, |e, colours| {
        let colours = colours.addr();
        let memory = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, PIXEL_DATA_SIZE)
        );
        let data = if memory != 0 {
            typed_call!(
                crate::nimain::FAMILY,
                0x00a7_c190,
                crate::nimain::pixel_data::sized_constructor(
                    e,
                    Ptr::new(memory),
                    BOARD_SIDE,
                    BOARD_SIDE,
                    Ptr::new(format.addr()),
                    1,
                    faces
                )
            )
            .addr()
        } else {
            0
        };
        let packed = pack_colour(e, format, first.addr());
        e.mem.set_u32(colours, packed);
        let packed = pack_colour(e, format, second.addr());
        e.mem.set_u32(colours.wrapping_add(4), packed);
        for face in 0..faces {
            let offsets = e.mem.u32(data.wrapping_add(PIXEL_DATA_OFFSETS));
            let levels = e.mem.u32(data.wrapping_add(PIXEL_DATA_LEVELS));
            let mut pixel = e
                .mem
                .u32(offsets.wrapping_add(4 * levels))
                .wrapping_mul(face)
                .wrapping_add(e.mem.u32(offsets))
                .wrapping_add(e.mem.u32(data.wrapping_add(PIXEL_DATA_PIXELS)));
            let bytes = u32::from(e.mem.u8(format.addr().wrapping_add(FORMAT_BITS_PER_PIXEL)) >> 3);
            for row in 0..BOARD_SIDE {
                for column in 0..BOARD_SIDE {
                    let colour = colours.wrapping_add(4 * u32::from(row >> 4 != column >> 4));
                    typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_44d0,
                        crate::crt::mem::memcpy(e, pixel, colour, bytes)
                    );
                    pixel = pixel.wrapping_add(bytes);
                }
            }
        }
        Ptr::new(data)
    })
}
