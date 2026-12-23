//! `NiTextureCodec`: DXT block decoders and compressed texture expansion
//! (`00a8b5e0`, `00a8b8c0`, `00a8bdf0`, `00a8be70`).

use super::helpers::ni_new;
use super::pixel_data;
use engine_core::layout;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

layout! {
    /// `NiTextureCodec` (Xbox PDB), 0x210 bytes.
    pub struct NiTextureCodec: 0x210 {
        0x00 m_pfnAlphaBlockDecoder: u32,
        0x04 m_pfnColorBlockDecoder: u32,
        0x08 m_pucSrcPtr: u32,
        0x0c m_uiDestRowStride: u32,
    }
}

/// `NiPixelData` layout constants and DXT format tags.
const PIXEL_DATA_SIZE: u32 = 0x74;
const FIELD_PIXEL_FORMAT: u32 = 0x0c;
const FIELD_PIXELS: u32 = 0x50;
const FIELD_WIDTHS: u32 = 0x54;
const FIELD_HEIGHTS: u32 = 0x58;
const FIELD_OFFSETS: u32 = 0x5c;
const FIELD_MIPMAP_LEVELS: u32 = 0x60;
const FIELD_FACES: u32 = 0x6c;
const FORMAT_DXT1: u32 = 4;
const FORMAT_DXT3: u32 = 5;
const FORMAT_DXT5: u32 = 6;
const EXPANDED_FORMAT: u32 = 0x011a_a2a0;

/// Block decoder entry points installed into `m_pfnAlphaBlockDecoder` / `m_pfnColorBlockDecoder`.
const DECODER_DXT1_COLOR: u32 = 0x00a8_bab0;
const DECODER_DXT3_ALPHA: u32 = 0x00a8_b4b0;
const DECODER_DXT5_ALPHA: u32 = 0x00a8_b5e0;
const DECODER_FOUR_COLOR: u32 = 0x00a8_b8c0;

/// Stack frame layouts matching the exe (partial block: 0x48 bytes; expand: 0x84 bytes).
const PARTIAL_FRAME_BYTES: u32 = 0x48;
const PARTIAL_BLOCK_OFFSET: u32 = 4;
const EXPAND_FRAME_BYTES: u32 = 0x84;
const EXPAND_BLOCK_OFFSET: u32 = 0x40;
const BLOCK_ROW_BYTES: u32 = 0x10;
const PIXEL_BYTES: u32 = 4;

/// Runs the installed alpha (when non-null) and color block decoders into the 64-byte `block`.
fn decode_block(e: &mut Engine, this: Ptr<NiTextureCodec>, block: u32) {
    let alpha = e.get(this, NiTextureCodec::m_pfnAlphaBlockDecoder);
    if alpha != 0 {
        e.call(alpha, &args![this, block.wrapping_add(3)]);
    }
    let color = e.get(this, NiTextureCodec::m_pfnColorBlockDecoder);
    e.call(color, &args![this, block]);
}

/// Computes the starting address of `(face, level)` in `NiPixelData`.
fn level_start(e: &Engine, pixels: u32, face: u32, level: u32) -> u32 {
    let offsets = e.mem.u32(pixels.wrapping_add(FIELD_OFFSETS));
    let levels = e.mem.u32(pixels.wrapping_add(FIELD_MIPMAP_LEVELS));
    let face_size = e.mem.u32(offsets.wrapping_add(levels.wrapping_mul(4)));
    face_size
        .wrapping_mul(face)
        .wrapping_add(e.mem.u32(offsets.wrapping_add(level.wrapping_mul(4))))
        .wrapping_add(e.mem.u32(pixels.wrapping_add(FIELD_PIXELS)))
}

// Typed from 00a8b5e0
/// Decodes an 8-byte DXT5 interpolated alpha block into every fourth byte of `out`, advancing `m_pucSrcPtr` by 8.
pub fn decode_interpolated_alpha_block(e: &mut Engine, this: Ptr<NiTextureCodec>, out: u32) {
    let source = e.get(this, NiTextureCodec::m_pucSrcPtr);
    let a = u32::from(e.mem.u8(source));
    e.set(this, NiTextureCodec::m_pucSrcPtr, source.wrapping_add(1));
    let b = u32::from(e.mem.u8(source.wrapping_add(1)));
    e.set(this, NiTextureCodec::m_pucSrcPtr, source.wrapping_add(2));
    let mut table = [a.to_le_bytes()[0], b.to_le_bytes()[0], 0, 0, 0, 0, 0, 0];
    if a > b {
        let weights = [(6u32, 1u32), (5, 2), (4, 3), (3, 4), (2, 5), (1, 6)];
        for (i, (wa, wb)) in weights.into_iter().enumerate() {
            table[i + 2] = ((a * wa + b * wb) / 7).to_le_bytes()[0];
        }
    } else {
        let weights = [(4u32, 1u32), (3, 2), (2, 3), (1, 4)];
        for (i, (wa, wb)) in weights.into_iter().enumerate() {
            table[i + 2] = ((a * wa + b * wb) / 5).to_le_bytes()[0];
        }
        table[6] = 0;
        table[7] = 0xff;
    }
    for group in 0..2u32 {
        let at = e.get(this, NiTextureCodec::m_pucSrcPtr);
        let s0 = u32::from(e.mem.u8(at));
        let s1 = u32::from(e.mem.u8(at.wrapping_add(1)));
        let s2 = u32::from(e.mem.u8(at.wrapping_add(2)));
        let indices = [
            s0 & 7,
            (s0 >> 3) & 7,
            (s0 >> 6) + (s1 & 1) * 4,
            (s1 >> 1) & 7,
            (s1 >> 4) & 7,
            (s1 >> 7) + (s2 & 3) * 2,
            (s2 >> 2) & 7,
            s2 >> 5,
        ];
        for (i, index) in indices.into_iter().enumerate() {
            let offset = group
                .wrapping_mul(0x20)
                .wrapping_add(u32::try_from(i).unwrap_or(0).wrapping_mul(PIXEL_BYTES));
            e.mem
                .set_u8(out.wrapping_add(offset), table[index as usize]);
        }
        let at = e.get(this, NiTextureCodec::m_pucSrcPtr);
        e.set(this, NiTextureCodec::m_pucSrcPtr, at.wrapping_add(3));
    }
}

// Typed from 00a8b8c0
/// Decodes an 8-byte 4-color RGB565 block into the first three bytes of each RGBA pixel in `out`, advancing `m_pucSrcPtr` by 8.
pub fn decode_four_color_block(e: &mut Engine, this: Ptr<NiTextureCodec>, out: u32) {
    let source = e.get(this, NiTextureCodec::m_pucSrcPtr);
    let read_u16 = |e: &Engine, at: u32| {
        u16::from(e.mem.u8(at.wrapping_add(1)))
            .wrapping_mul(0x100)
            .wrapping_add(u16::from(e.mem.u8(at)))
    };
    let first = read_u16(e, source);
    e.set(this, NiTextureCodec::m_pucSrcPtr, source.wrapping_add(2));
    let second = read_u16(e, source.wrapping_add(2));
    let channels = |c: u16| -> [u8; 3] {
        [
            (c >> 8).to_le_bytes()[0] & 0xf8,
            (c >> 3).to_le_bytes()[0] & 0xfe,
            c.to_le_bytes()[0].wrapping_mul(8),
        ]
    };
    let c0 = channels(first);
    let c1 = channels(second);
    e.set(this, NiTextureCodec::m_pucSrcPtr, source.wrapping_add(4));
    let mut palette = [0u8; 12];
    for k in 0..3 {
        let (p, q) = (u32::from(c0[k]), u32::from(c1[k]));
        palette[k] = c0[k];
        palette[3 + k] = c1[k];
        palette[6 + k] = ((q + p * 2) / 3).to_le_bytes()[0];
        palette[9 + k] = ((p + q * 2) / 3).to_le_bytes()[0];
    }
    let mut row_out = out;
    for _ in 0..4 {
        let at = e.get(this, NiTextureCodec::m_pucSrcPtr);
        let bits = e.mem.u8(at);
        for pixel in 0..4u32 {
            let index = usize::from((bits >> (pixel * 2)) & 3);
            for k in 0..3u32 {
                e.mem.set_u8(
                    row_out.wrapping_add(pixel * PIXEL_BYTES + k),
                    palette[index * 3 + k as usize],
                );
            }
        }
        e.set(this, NiTextureCodec::m_pucSrcPtr, at.wrapping_add(1));
        row_out = row_out.wrapping_add(BLOCK_ROW_BYTES);
    }
}

// Typed from 00a8bdf0
/// Decodes one 4x4 block into a stack buffer and copies `width` pixels across `rows` rows into `dest`.
pub fn decode_partial_block(
    e: &mut Engine,
    this: Ptr<NiTextureCodec>,
    dest: u32,
    width: u32,
    rows: u32,
) {
    e.with_stack(PARTIAL_FRAME_BYTES, |e, frame| {
        let mut block = frame.addr().wrapping_add(PARTIAL_BLOCK_OFFSET);
        decode_block(e, this, block);
        let bytes = width.wrapping_mul(PIXEL_BYTES);
        let mut to = dest;
        let mut remaining = rows;
        while remaining != 0 {
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_44d0,
                crate::crt::mem::memcpy(e, to, block, bytes)
            );
            to = to.wrapping_add(e.get(this, NiTextureCodec::m_uiDestRowStride));
            block = block.wrapping_add(BLOCK_ROW_BYTES);
            remaining -= 1;
        }
    });
}

// Typed from 00a8be70
/// `NiTextureCodec::ExpandCompressedData`: expands DXT1/DXT3/DXT5 `NiPixelData` into a newly allocated RGBA `NiPixelData`.
pub fn expand_compressed_data(e: &mut Engine, this: Ptr<NiTextureCodec>, source: Ptr) -> u32 {
    let src = source.addr();
    let (alpha, color) = match e.mem.u32(src.wrapping_add(FIELD_PIXEL_FORMAT)) {
        FORMAT_DXT1 => (0, DECODER_DXT1_COLOR),
        FORMAT_DXT3 => (DECODER_DXT3_ALPHA, DECODER_FOUR_COLOR),
        FORMAT_DXT5 => (DECODER_DXT5_ALPHA, DECODER_FOUR_COLOR),
        _ => return 0,
    };
    e.set(this, NiTextureCodec::m_pfnAlphaBlockDecoder, alpha);
    e.set(this, NiTextureCodec::m_pfnColorBlockDecoder, color);
    let memory = ni_new(e, PIXEL_DATA_SIZE);
    let data = if memory == 0 {
        0
    } else {
        let faces = e.mem.u32(src.wrapping_add(FIELD_FACES));
        let levels = e.mem.u32(src.wrapping_add(FIELD_MIPMAP_LEVELS));
        let height = e.mem.u32(e.mem.u32(src.wrapping_add(FIELD_HEIGHTS)));
        let width = e.mem.u32(e.mem.u32(src.wrapping_add(FIELD_WIDTHS)));
        typed_call!(
            super::FAMILY,
            0x00a7_c190,
            pixel_data::sized_constructor(
                e,
                Ptr::new(memory),
                width,
                height,
                Ptr::new(EXPANDED_FORMAT),
                levels,
                faces,
            )
        )
        .addr()
    };
    let faces = e.mem.u32(src.wrapping_add(FIELD_FACES));
    let levels = e.mem.u32(src.wrapping_add(FIELD_MIPMAP_LEVELS));
    e.with_stack(EXPAND_FRAME_BYTES, |e, frame| {
        let block = frame.addr().wrapping_add(EXPAND_BLOCK_OFFSET);
        let mut face = 0u32;
        while face < faces {
            let mut level = 0u32;
            while level < levels {
                let from = level_start(e, src, face, level);
                e.set(this, NiTextureCodec::m_pucSrcPtr, from);
                let mut dest = level_start(e, data, face, level);
                let width = e.mem.u32(
                    e.mem
                        .u32(src.wrapping_add(FIELD_WIDTHS))
                        .wrapping_add(level.wrapping_mul(4)),
                );
                let height = e.mem.u32(
                    e.mem
                        .u32(src.wrapping_add(FIELD_HEIGHTS))
                        .wrapping_add(level.wrapping_mul(4)),
                );
                let blocks_across = width >> 2;
                let block_rows = height >> 2;
                let rows_left = height & 3;
                let columns_left = width & 3;
                e.set(
                    this,
                    NiTextureCodec::m_uiDestRowStride,
                    width.wrapping_mul(PIXEL_BYTES),
                );
                let row_step = width.wrapping_mul(12);
                for _ in 0..block_rows {
                    for _ in 0..blocks_across {
                        decode_block(e, this, block);
                        let mut to = dest;
                        for row in 0..4u32 {
                            for word in 0..4u32 {
                                let value = e.mem.u32(
                                    block
                                        .wrapping_add(row * BLOCK_ROW_BYTES)
                                        .wrapping_add(word * PIXEL_BYTES),
                                );
                                e.mem.set_u32(to.wrapping_add(word * PIXEL_BYTES), value);
                            }
                            to = to.wrapping_add(e.get(this, NiTextureCodec::m_uiDestRowStride));
                        }
                        dest = dest.wrapping_add(BLOCK_ROW_BYTES);
                    }
                    if columns_left != 0 {
                        typed_call!(
                            super::FAMILY,
                            0x00a8_bdf0,
                            decode_partial_block(e, this, dest, columns_left, 4)
                        );
                        dest = dest.wrapping_add(columns_left.wrapping_mul(PIXEL_BYTES));
                    }
                    dest = dest.wrapping_add(row_step);
                }
                if rows_left != 0 {
                    for _ in 0..blocks_across {
                        typed_call!(
                            super::FAMILY,
                            0x00a8_bdf0,
                            decode_partial_block(e, this, dest, 4, rows_left)
                        );
                        dest = dest.wrapping_add(BLOCK_ROW_BYTES);
                    }
                    if columns_left != 0 {
                        typed_call!(
                            super::FAMILY,
                            0x00a8_bdf0,
                            decode_partial_block(e, this, dest, columns_left, rows_left)
                        );
                    }
                }
                level += 1;
            }
            face += 1;
        }
    });
    data
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00a8_b5e0,
            decode_interpolated_alpha_block(Ptr<NiTextureCodec>, u32)
        ),
        entry!(
            0x00a8_b8c0,
            decode_four_color_block(Ptr<NiTextureCodec>, u32)
        ),
        entry!(
            0x00a8_bdf0,
            decode_partial_block(Ptr<NiTextureCodec>, u32, u32, u32)
        ),
        entry!(
            0x00a8_be70,
            expand_compressed_data(Ptr<NiTextureCodec>, Ptr) -> u32
        ),
    ]
}
