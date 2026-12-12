//! `NiPixelData`: its constructors, equality, link, streamables, creation, destructor body,
//! binary load and save, viewer strings, RTTI and deleting destructor.

use super::persistent_src_texture_renderer_data::stream_transfer;
use crate::nimain::layout::{NiPixelData, NiPixelFormat};
use crate::nimain::{palette, pixel_data_xenon, pixel_format};
use engine_core::ptr::Ptr;
use engine_core::sync_direct::{interlocked_decrement, interlocked_increment};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiPixelData::ms_RTTI` (the class's `NiRTTI` record).
const NI_PIXEL_DATA_RTTI: u32 = 0x011f_4a90;

/// `NiPixelData`'s virtual table.
const NI_PIXEL_DATA_VTABLE: u32 = 0x0109_dbb4;
/// The 0x11 words of the pixel format; its `m_eFormat` (+4; `FORMAT_DXT1` .. `FORMAT_DXT5`
/// are 4..6) and `m_ucBitsPerPixel` (+1).
const PIXEL_FORMAT_WORDS: u32 = 0x11;
const FORMAT_BITS_PER_PIXEL: u32 = 0x01;
const FORMAT_KIND: u32 = 0x04;
const FORMAT_DXT1: i32 = 4;
const FORMAT_DXT5: i32 = 6;
/// The constructor's stack frame (0xc4 bytes): the bytes per pixel (+0x00), the offsets of the
/// levels (+0x04, one more than the levels), their widths (+0x44) and heights (+0x84), room
/// for 16 levels each.
const FRAME_SIZE: u32 = 0xc4;
const FRAME_OFFSETS: u32 = 0x04;
const FRAME_WIDTHS: u32 = 0x44;
const FRAME_HEIGHTS: u32 = 0x84;

/// Callees outside this unit.
const NI_OBJECT_CONSTRUCTOR: u32 = 0x00a5_d3a0;
const NI_OBJECT_DESTRUCTOR: u32 = 0x00a5_d3d0;
/// `DeleteThis` (virtual +0x4).
const DELETE_THIS_SLOT: u32 = 0x4;
/// `NiStream::GetObjectFromLinkID` (Xbox PDB, `thiscall`, no stack word).
const GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
/// `NiObject::RegisterStreamables` (Xbox PDB, `thiscall`, the stream).
const OBJECT_REGISTER_STREAMABLES: u32 = 0x00a5_d2f0;
/// `NiObject::IsEqual` (Xbox PDB, `thiscall`, the other object).
const OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
/// `00a765c0` (`thiscall`, the other pixel format): the exe treats a nonzero answer as the
/// formats differing.
const PIXEL_FORMAT_COMPARE: u32 = 0x00a7_65c0;
/// `NiObject::LoadBinary` (Xbox PDB, `thiscall`, the stream).
const OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
/// `00a645b0` (`thiscall` on the stream, no stack word): reads the next link id.
const READ_LINK_ID: u32 = 0x00a6_45b0;
/// `NiStream`'s file version (+0xd8), its input (+0x24c, read function at +8) and output
/// (+0x250, write function at +0xc); a file's position is at +4.
const STREAM_VERSION: u32 = 0xd8;
/// The first file version that stores the face count (10.3.0.6).
const VERSION_WITH_FACES: u32 = 0x0a03_0006;
/// `NiObject::GetViewerStrings` (Xbox PDB, `thiscall`, the string array).
const OBJECT_GET_VIEWER_STRINGS: u32 = 0x00a5_d6e0;
/// `NiGetViewerString` (Xbox PDB, `cdecl`, one word) and its `unsigned int` overload.
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const GET_VIEWER_STRING_UINT: u32 = 0x00a7_d510;
/// The field names.
const NAME_WIDTH: u32 = 0x0109_dc8c;
const NAME_HEIGHT: u32 = 0x0109_dc84;
const NAME_MIPMAP_LEVELS: u32 = 0x0109_dc70;
const NAME_FACES: u32 = 0x0109_dc64;
const NAME_TOTAL_SIZE: u32 = 0x0109_dc50;
const NAME_FACE_SIZE: u32 = 0x0109_dc40;

// Typed from 00a7be30
pub fn compute_mipmap_levels(_e: &mut Engine, width: u32, height: u32) -> u32 {
    if width == 0 || height == 0 {
        return 0;
    }
    let width_levels = 32 - width.leading_zeros();
    let height_levels = 32 - height.leading_zeros();
    if height_levels < width_levels {
        width_levels
    } else {
        height_levels
    }
}

// Typed from 00a7c190
/// `NiPixelData::NiPixelData` (Xbox PDB `NiPixelData_ov2`; `thiscall`, five words: width,
/// height, format, mipmap levels, faces). The `NiObject` constructor, the class's virtual
/// table, the pixel format reset and then copied from `format`, no palette, `bNoConvert`
/// cleared. Zero levels become the full chain ([`compute_mipmap_levels`]). Each level's side
/// is the previous one halved (0 read as 1); its size is `stride * width * height` for an
/// uncompressed format (`stride` = bits per pixel / 8), `width * height / 2` when that
/// stride is 0, and for a DXT format (stride 0) the 4x4 blocks times 8 (DXT1) or 16 bytes.
/// The offsets accumulate on the stack with the sides; `AllocateData(levels, faces, total)`
/// makes the buffers and the sides and offsets are copied in (`_memcpy`). The revision
/// becomes 1. Answers `this`.
pub fn sized_constructor(
    e: &mut Engine,
    this: Ptr<NiPixelData>,
    width: u32,
    height: u32,
    format: Ptr<NiPixelFormat>,
    levels: u32,
    faces: u32,
) -> Ptr<NiPixelData> {
    let base = this.addr();
    let format = format.addr();
    e.call(NI_OBJECT_CONSTRUCTOR, &args![this]);
    e.mem.set_u32(base, NI_PIXEL_DATA_VTABLE);
    typed_call!(
        super::FAMILY,
        0x00a7_cca0,
        pixel_format::default(e, Ptr::new(base + 0x8))
    );
    e.set(this, NiPixelData::m_spPalette, 0);
    e.set(this, NiPixelData::bNoConvert, 0);
    for i in 0..PIXEL_FORMAT_WORDS {
        let word = e.mem.u32(format + 4 * i);
        e.mem.set_u32(base + 0x8 + 4 * i, word);
    }
    let levels = if levels == 0 {
        typed_call!(
            super::FAMILY,
            0x00a7_be30,
            compute_mipmap_levels(e, width, height)
        )
    } else {
        levels
    };
    e.set(this, NiPixelData::m_uiMipmapLevels, levels);
    e.set(this, NiPixelData::m_uiFaces, faces);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let offsets = frame + FRAME_OFFSETS;
        let widths = frame + FRAME_WIDTHS;
        let heights = frame + FRAME_HEIGHTS;
        let slot = |table: u32, i: u32| table.wrapping_add(i.wrapping_mul(4));
        let kind = e.mem.i32(format + FORMAT_KIND);
        e.mem.set_u32(offsets, 0);
        let (mut w, mut h) = (width, height);
        if (FORMAT_DXT1..=FORMAT_DXT5).contains(&kind) {
            e.set(this, NiPixelData::m_uiPixelStride, 0);
            let block = if e.mem.i32(format + FORMAT_KIND) != FORMAT_DXT1 {
                16
            } else {
                8
            };
            let mut i = 0;
            while i < e.get(this, NiPixelData::m_uiMipmapLevels) {
                let side_w = if w != 0 { w } else { 1 };
                e.mem.set_u32(slot(widths, i), side_w);
                let side_h = if h != 0 { h } else { 1 };
                e.mem.set_u32(slot(heights, i), side_h);
                let blocks =
                    ((side_h.wrapping_add(3) & !3).wrapping_mul(side_w.wrapping_add(3) & !3)) >> 4;
                let next = blocks
                    .wrapping_mul(block)
                    .wrapping_add(e.mem.u32(slot(offsets, i)));
                e.mem.set_u32(slot(offsets, i + 1), next);
                i += 1;
                w >>= 1;
                h >>= 1;
            }
        } else {
            let stride = u32::from(e.mem.u8(format + FORMAT_BITS_PER_PIXEL)) >> 3;
            e.mem.set_u32(frame, stride);
            e.set(this, NiPixelData::m_uiPixelStride, stride);
            let mut i = 0;
            while i < e.get(this, NiPixelData::m_uiMipmapLevels) {
                let side_w = if w != 0 { w } else { 1 };
                e.mem.set_u32(slot(widths, i), side_w);
                let side_h = if h != 0 { h } else { 1 };
                e.mem.set_u32(slot(heights, i), side_h);
                let size = if stride != 0 {
                    e.mem.u32(frame).wrapping_mul(side_h).wrapping_mul(side_w)
                } else {
                    side_h.wrapping_mul(side_w) >> 1
                };
                let next = size.wrapping_add(e.mem.u32(slot(offsets, i)));
                e.mem.set_u32(slot(offsets, i + 1), next);
                i += 1;
                w >>= 1;
                h >>= 1;
            }
        }
        let levels = e.get(this, NiPixelData::m_uiMipmapLevels);
        let total = e.mem.u32(slot(offsets, levels));
        typed_call!(
            super::FAMILY,
            0x00a8_f010,
            pixel_data_xenon::allocate_data(e, this, levels, faces, total)
        );
        let levels = e.get(this, NiPixelData::m_uiMipmapLevels);
        let bytes = levels.wrapping_mul(4);
        let to = e.get(this, NiPixelData::m_puiWidth);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(to),
                crate::word_as(widths),
                crate::word_as(bytes)
            )
        );
        let to = e.get(this, NiPixelData::m_puiHeight);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(to),
                crate::word_as(heights),
                crate::word_as(bytes)
            )
        );
        let levels = e.get(this, NiPixelData::m_uiMipmapLevels);
        let to = e.get(this, NiPixelData::m_puiOffsetInBytes);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(to),
                crate::word_as(offsets),
                crate::word_as(levels.wrapping_mul(4).wrapping_add(4))
            )
        );
    });
    e.set(this, NiPixelData::m_uiRevID, 1);
    this
}

/// The palette's reference given up (deleted at the last one).
fn release_palette(e: &mut Engine, palette: u32) {
    if palette != 0 && interlocked_decrement(e, palette + 4) == 0 {
        e.vcall(palette, DELETE_THIS_SLOT, &args![]);
    }
}

// Typed from 00a7c390
pub fn destructor_body(e: &mut Engine, this: Ptr<NiPixelData>) {
    e.mem.set_u32(this.addr(), NI_PIXEL_DATA_VTABLE);
    let palette = e.get(this, NiPixelData::m_spPalette);
    if palette != 0 {
        release_palette(e, palette);
        e.set(this, NiPixelData::m_spPalette, 0);
    }
    typed_call!(
        crate::geometry::FAMILY,
        0x00a8_f060,
        crate::geometry::nimain_lifecycle::free_buffer_pair(e, crate::word_as(this))
    );
    let palette = e.get(this, NiPixelData::m_spPalette);
    if palette != 0 {
        release_palette(e, palette);
    }
    e.call(NI_OBJECT_DESTRUCTOR, &args![this]);
}

// Typed from 00a7be80
pub fn link_object(e: &mut Engine, this: Ptr<NiPixelData>, stream: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, crate::word_as(this), crate::word_as(stream))
    );
    let palette = e.call(GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    let slot = this.addr() + 0x4c;
    let old = e.mem.u32(slot);
    if old != palette {
        release_palette(e, old);
        e.mem.set_u32(slot, palette);
        if palette != 0 {
            interlocked_increment(e, palette.wrapping_add(4));
        }
    }
}

// Typed from 00a7bee0
pub fn register_streamables(e: &mut Engine, this: Ptr<NiPixelData>, stream: Ptr) -> bool {
    if !e
        .call(OBJECT_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
    {
        return false;
    }
    let palette = e.get(this, NiPixelData::m_spPalette);
    if palette != 0 {
        e.vcall(palette, 0x54, &args![stream]);
    }
    true
}

// Typed from 00a7bf10
pub fn is_equal(e: &mut Engine, this: Ptr<NiPixelData>, other: Ptr<NiPixelData>) -> bool {
    if !e.call(OBJECT_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let mine = this.addr();
    let theirs = other.addr();
    if e.call(PIXEL_FORMAT_COMPARE, &args![mine + 8, theirs + 8])
        .bool()
    {
        return false;
    }
    let palette = e.get(this, NiPixelData::m_spPalette);
    if palette != 0 {
        let other_palette = e.mem.u32(theirs + 0x4c);
        if !e.vcall(palette, 0x5c, &args![other_palette]).bool() {
            return false;
        }
    }
    let levels = e.get(this, NiPixelData::m_uiMipmapLevels);
    if levels != e.mem.u32(theirs + 0x60) {
        return false;
    }
    if e.get(this, NiPixelData::m_uiPixelStride) != e.mem.u32(theirs + 0x64) {
        return false;
    }
    let width_gap = e
        .mem
        .u32(theirs + 0x54)
        .wrapping_sub(e.get(this, NiPixelData::m_puiWidth));
    let mut i = 0u32;
    while i < levels {
        let widths = e.get(this, NiPixelData::m_puiWidth).wrapping_add(4 * i);
        if e.mem.u32(widths) != e.mem.u32(width_gap.wrapping_add(widths)) {
            return false;
        }
        let height = e.get(this, NiPixelData::m_puiHeight).wrapping_add(4 * i);
        if e.mem.u32(height) != e.mem.u32(e.mem.u32(theirs + 0x58).wrapping_add(4 * i)) {
            return false;
        }
        let offset = e
            .get(this, NiPixelData::m_puiOffsetInBytes)
            .wrapping_add(4 * i);
        if e.mem.u32(offset) != e.mem.u32(e.mem.u32(theirs + 0x5c).wrapping_add(4 * i)) {
            return false;
        }
        i += 1;
    }
    let offsets = e.get(this, NiPixelData::m_puiOffsetInBytes);
    let other_offsets = e.mem.u32(theirs + 0x5c);
    let last = levels.wrapping_mul(4);
    if e.mem.u32(last.wrapping_add(offsets)) != e.mem.u32(last.wrapping_add(other_offsets)) {
        return false;
    }
    if e.get(this, NiPixelData::m_uiFaces) != e.mem.u32(theirs + 0x6c) {
        return false;
    }
    let mut size = e.mem.u32(offsets.wrapping_add(levels.wrapping_mul(4)));
    let mut theirs = e.mem.u32(theirs + 0x50);
    let mut mine = e.get(this, NiPixelData::m_pucPixels);
    while size >= 4 {
        if e.mem.u32(mine) != e.mem.u32(theirs) {
            return false;
        }
        size -= 4;
        theirs = theirs.wrapping_add(4);
        mine = mine.wrapping_add(4);
    }
    if size == 0 {
        return true;
    }
    if e.mem.u8(theirs) != e.mem.u8(mine) {
        return false;
    }
    if size <= 1 {
        return true;
    }
    if e.mem.u8(theirs + 1) != e.mem.u8(mine + 1) {
        return false;
    }
    if size <= 2 {
        return true;
    }
    e.mem.u8(theirs + 2) == e.mem.u8(mine + 2)
}

/// The copy constructor's stack frame (0xc0 bytes): the offsets of the levels (+0x00, one
/// more than the levels), their widths (+0x40) and heights (+0x80), room for 16 levels each.
const COPY_FRAME_SIZE: u32 = 0xc0;
const COPY_FRAME_WIDTHS: u32 = 0x40;
const COPY_FRAME_HEIGHTS: u32 = 0x80;

// Typed from 00a7c030
/// `NiPixelData::NiPixelData` (Xbox PDB; the copy constructor): the `NiObject` constructor,
/// the class's vtable, the pixel format reset and then copied (0x11 words) from `other`, no
/// palette, `bNoConvert` cleared. When `other` has a palette, a copy of it (0x24 bytes from
/// `00aa13e0`, `NiPalette`'s copy constructor; null when the allocation fails) is assigned
/// as a counted pointer. The level count, faces and stride are copied; the levels' offsets,
/// heights and widths go through the stack frame (`levels & 0x3fffffff` words each, as
/// `REP MOVSD` copies them), the total (`other`'s `offset[levels]`) is stored after the
/// offsets, `AllocateData(levels, faces, total)` makes the buffers, the tables are copied in
/// (`_memcpy`) and so are the `total` pixel bytes. The revision becomes 1. Answers `this`.
pub fn copy_constructor(
    e: &mut Engine,
    this: Ptr<NiPixelData>,
    other: Ptr<NiPixelData>,
) -> Ptr<NiPixelData> {
    let base = this.addr();
    let other = other.addr();
    e.call(NI_OBJECT_CONSTRUCTOR, &args![this]);
    e.mem.set_u32(base, NI_PIXEL_DATA_VTABLE);
    typed_call!(
        super::FAMILY,
        0x00a7_cca0,
        pixel_format::default(e, Ptr::new(base + 0x8))
    );
    e.set(this, NiPixelData::m_spPalette, 0);
    e.set(this, NiPixelData::bNoConvert, 0);
    for i in 0..PIXEL_FORMAT_WORDS {
        let word = e.mem.u32(other + 0x8 + 4 * i);
        e.mem.set_u32(base + 0x8 + 4 * i, word);
    }
    let other_palette = e.mem.u32(other + 0x4c);
    if other_palette != 0 {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x24u32)
        );
        let palette = if block == 0 {
            0
        } else {
            let palette = e.mem.u32(other + 0x4c);
            typed_call!(
                super::FAMILY,
                0x00a8_b080,
                palette::copy_constructor(e, Ptr::new(block), Ptr::new(palette))
            );
            block
        };
        assign_counted(e, base + 0x4c, palette);
    }
    let levels = e.mem.u32(other + 0x60);
    e.set(this, NiPixelData::m_uiMipmapLevels, levels);
    let faces = e.mem.u32(other + 0x6c);
    e.set(this, NiPixelData::m_uiFaces, faces);
    let stride = e.mem.u32(other + 0x64);
    e.set(this, NiPixelData::m_uiPixelStride, stride);
    e.with_stack(COPY_FRAME_SIZE, |e, frame| {
        let offsets = frame.addr();
        let widths = offsets + COPY_FRAME_WIDTHS;
        let heights = offsets + COPY_FRAME_HEIGHTS;
        if levels != 0 {
            let words = levels.wrapping_mul(4) >> 2;
            for (table, to) in [(0x5cu32, offsets), (0x58, heights), (0x54, widths)] {
                let from = e.mem.u32(other + table);
                for i in 0..words {
                    let word = e.mem.u32(from.wrapping_add(4 * i));
                    e.mem.set_u32(to.wrapping_add(4 * i), word);
                }
            }
        }
        let other_offsets = e.mem.u32(other + 0x5c);
        let total = e
            .mem
            .u32(other_offsets.wrapping_add(levels.wrapping_mul(4)));
        let faces = e.get(this, NiPixelData::m_uiFaces);
        e.mem
            .set_u32(offsets.wrapping_add(levels.wrapping_mul(4)), total);
        typed_call!(
            super::FAMILY,
            0x00a8_f010,
            pixel_data_xenon::allocate_data(e, this, levels, faces, total)
        );
        let bytes = e.get(this, NiPixelData::m_uiMipmapLevels).wrapping_mul(4);
        let to = e.get(this, NiPixelData::m_puiWidth);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(to),
                crate::word_as(widths),
                crate::word_as(bytes)
            )
        );
        let to = e.get(this, NiPixelData::m_puiHeight);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(to),
                crate::word_as(heights),
                crate::word_as(bytes)
            )
        );
        let levels = e.get(this, NiPixelData::m_uiMipmapLevels);
        let to = e.get(this, NiPixelData::m_puiOffsetInBytes);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(to),
                crate::word_as(offsets),
                crate::word_as(levels.wrapping_mul(4).wrapping_add(4))
            )
        );
        let from = e.mem.u32(other + 0x50);
        let to = e.get(this, NiPixelData::m_pucPixels);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(to),
                crate::word_as(from),
                crate::word_as(total)
            )
        );
    });
    e.set(this, NiPixelData::m_uiRevID, 1);
    this
}

/// The counted assignment of `object` to the pointer at `slot`: nothing when it is already
/// there; otherwise the old one released, `object` stored and counted.
fn assign_counted(e: &mut Engine, slot: u32, object: u32) {
    let old = e.mem.u32(slot);
    if old == object {
        return;
    }
    release_palette(e, old);
    e.mem.set_u32(slot, object);
    if object != 0 {
        interlocked_increment(e, object.wrapping_add(4));
    }
}

// Typed from 00a7c3f0
pub fn create(e: &mut Engine) -> Ptr<NiPixelData> {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x74u32)
    );
    if block == 0 {
        return Ptr::new(0);
    }
    let this: Ptr<NiPixelData> = Ptr::new(block);
    e.call(NI_OBJECT_CONSTRUCTOR, &args![this]);
    e.mem.set_u32(block, NI_PIXEL_DATA_VTABLE);
    typed_call!(
        super::FAMILY,
        0x00a7_cca0,
        pixel_format::default(e, Ptr::new(block + 0x8))
    );
    e.set(this, NiPixelData::m_spPalette, 0);
    e.set(this, NiPixelData::m_pucPixels, 0);
    e.set(this, NiPixelData::m_puiWidth, 0);
    e.set(this, NiPixelData::m_puiHeight, 0);
    e.set(this, NiPixelData::m_puiOffsetInBytes, 0);
    e.set(this, NiPixelData::m_uiMipmapLevels, 0);
    e.set(this, NiPixelData::m_uiFaces, 0);
    e.set(this, NiPixelData::m_uiPixelStride, 0);
    e.set(this, NiPixelData::m_uiRevID, 1);
    this
}

// Typed from 00a7c470
pub fn load_binary(e: &mut Engine, this: Ptr<NiPixelData>, stream: Ptr) {
    e.call(OBJECT_LOAD_BINARY, &args![this, stream]);
    typed_call!(
        crate::geometry::FAMILY,
        0x00a7_ced0,
        crate::geometry::pixel_format::load(
            e,
            crate::word_as(this.addr() + 8),
            crate::word_as(stream)
        )
    );
    e.call(READ_LINK_ID, &args![stream]);
    let base = this.addr();
    e.with_stack(FRAME_SIZE, |e, frame| {
        let count = frame.addr();
        let offsets = count + FRAME_OFFSETS;
        let widths = count + FRAME_WIDTHS;
        let heights = count + FRAME_HEIGHTS;
        stream_transfer(e, stream, false, base + 0x60, 4, count, 4);
        stream_transfer(e, stream, false, base + 0x64, 4, count, 4);
        let mut i = 0u32;
        while i < e.get(this, NiPixelData::m_uiMipmapLevels) {
            let at = |table: u32| table.wrapping_add(i.wrapping_mul(4));
            stream_transfer(e, stream, false, at(widths), 4, count, 4);
            stream_transfer(e, stream, false, at(heights), 4, count, 4);
            stream_transfer(e, stream, false, at(offsets), 4, count, 4);
            i += 1;
        }
        let levels = e.get(this, NiPixelData::m_uiMipmapLevels);
        let last = offsets.wrapping_add(levels.wrapping_mul(4));
        stream_transfer(e, stream, false, last, 4, count, 4);
        if e.mem.u32(stream.addr() + STREAM_VERSION) < VERSION_WITH_FACES {
            e.set(this, NiPixelData::m_uiFaces, 1);
        } else {
            stream_transfer(e, stream, false, base + 0x6c, 4, count, 4);
        }
        let levels = e.get(this, NiPixelData::m_uiMipmapLevels);
        let total = e.mem.u32(offsets.wrapping_add(levels.wrapping_mul(4)));
        let faces = e.get(this, NiPixelData::m_uiFaces);
        typed_call!(
            super::FAMILY,
            0x00a8_f010,
            pixel_data_xenon::allocate_data(e, this, levels, faces, total)
        );
        let bytes = e.get(this, NiPixelData::m_uiMipmapLevels).wrapping_mul(4);
        let to = e.get(this, NiPixelData::m_puiWidth);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(to),
                crate::word_as(widths),
                crate::word_as(bytes)
            )
        );
        let to = e.get(this, NiPixelData::m_puiHeight);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(to),
                crate::word_as(heights),
                crate::word_as(bytes)
            )
        );
        let levels = e.get(this, NiPixelData::m_uiMipmapLevels);
        let to = e.get(this, NiPixelData::m_puiOffsetInBytes);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(to),
                crate::word_as(offsets),
                crate::word_as(levels.wrapping_mul(4).wrapping_add(4))
            )
        );
        let levels = e.get(this, NiPixelData::m_uiMipmapLevels);
        let table = e.get(this, NiPixelData::m_puiOffsetInBytes);
        let size = e
            .mem
            .u32(table.wrapping_add(levels.wrapping_mul(4)))
            .wrapping_mul(e.get(this, NiPixelData::m_uiFaces));
        let pixels = e.get(this, NiPixelData::m_pucPixels);
        stream_transfer(e, stream, false, pixels, size, count, 1);
    });
}

// Typed from 00a7c670
pub fn save_binary(e: &mut Engine, this: Ptr<NiPixelData>, stream: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, crate::word_as(this), crate::word_as(stream))
    );
    typed_call!(
        crate::geometry::FAMILY,
        0x00a7_d1a0,
        crate::geometry::pixel_format::save(
            e,
            crate::word_as(this.addr() + 8),
            crate::word_as(stream)
        )
    );
    let palette = e.get(this, NiPixelData::m_spPalette);
    e.vcall(stream.addr(), 0x30, &args![palette]);
    let base = this.addr();
    e.with_stack(8, |e, slots| {
        let argument = slots.addr();
        let local = argument + 4;
        stream_transfer(e, stream, true, base + 0x60, 4, argument, 4);
        stream_transfer(e, stream, true, base + 0x64, 4, argument, 4);
        let mut i = 0u32;
        while i < e.get(this, NiPixelData::m_uiMipmapLevels) {
            for table in [
                NiPixelData::m_puiWidth,
                NiPixelData::m_puiHeight,
                NiPixelData::m_puiOffsetInBytes,
            ] {
                let at = e.get(this, table).wrapping_add(i.wrapping_mul(4));
                stream_transfer(e, stream, true, at, 4, local, 4);
            }
            i += 1;
        }
        let levels = e.get(this, NiPixelData::m_uiMipmapLevels);
        let last = e
            .get(this, NiPixelData::m_puiOffsetInBytes)
            .wrapping_add(levels.wrapping_mul(4));
        stream_transfer(e, stream, true, last, 4, argument, 4);
        stream_transfer(e, stream, true, base + 0x6c, 4, argument, 4);
        let levels = e.get(this, NiPixelData::m_uiMipmapLevels);
        let table = e.get(this, NiPixelData::m_puiOffsetInBytes);
        let size = e
            .mem
            .u32(table.wrapping_add(levels.wrapping_mul(4)))
            .wrapping_mul(e.get(this, NiPixelData::m_uiFaces));
        let pixels = e.get(this, NiPixelData::m_pucPixels);
        stream_transfer(e, stream, true, pixels, size, argument, 1);
    });
}

use super::particles_data::append_viewer_string;

// Typed from 00a7c820
pub fn get_viewer_strings(e: &mut Engine, this: Ptr<NiPixelData>, strings: Ptr) {
    e.call(OBJECT_GET_VIEWER_STRINGS, &args![this, strings]);
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.global::<u32>(NI_PIXEL_DATA_RTTI);
        let text = e.call(GET_VIEWER_STRING, &args![class_name]).u32();
        e.mem.set_u32(slot, text);
        append_viewer_string(e, strings, slot);
        let face_size = |e: &Engine| {
            let levels = e.get(this, NiPixelData::m_uiMipmapLevels);
            let table = e.get(this, NiPixelData::m_puiOffsetInBytes);
            e.mem.u32(table.wrapping_add(levels.wrapping_mul(4)))
        };
        for item in 0..6 {
            // Each value is read right before its call, as the exe reads it.
            let (name, value) = match item {
                0 => (NAME_WIDTH, e.mem.u32(e.get(this, NiPixelData::m_puiWidth))),
                1 => (
                    NAME_HEIGHT,
                    e.mem.u32(e.get(this, NiPixelData::m_puiHeight)),
                ),
                2 => (
                    NAME_MIPMAP_LEVELS,
                    e.get(this, NiPixelData::m_uiMipmapLevels),
                ),
                3 => (NAME_FACES, e.get(this, NiPixelData::m_uiFaces)),
                4 => (
                    NAME_TOTAL_SIZE,
                    face_size(e).wrapping_mul(e.get(this, NiPixelData::m_uiFaces)),
                ),
                _ => (NAME_FACE_SIZE, face_size(e)),
            };
            let text = e.call(GET_VIEWER_STRING_UINT, &args![name, value]).u32();
            e.mem.set_u32(slot, text);
            append_viewer_string(e, strings, slot);
        }
    });
}

// Typed from 00a7c020
/// `NiPixelData::GetRTTI` (Xbox PDB): the address of the class's `NiRTTI` record.
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_PIXEL_DATA_RTTI)
}

// Typed from 00a7c450
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiPixelData>,
    flags: u32,
) -> Ptr<NiPixelData> {
    typed_call!(super::FAMILY, 0x00a7_c390, destructor_body(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), 0x74u32)
        );
    }
    this
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a7_be80, link_object(Ptr<NiPixelData>, Ptr)),
        entry!(
            0x00a7_bee0,
            register_streamables(Ptr<NiPixelData>, Ptr) -> bool
        ),
        entry!(
            0x00a7_bf10,
            is_equal(Ptr<NiPixelData>, Ptr<NiPixelData>) -> bool
        ),
        entry!(
            0x00a7_c030,
            copy_constructor(Ptr<NiPixelData>, Ptr<NiPixelData>) -> Ptr<NiPixelData>
        ),
        entry!(0x00a7_c3f0, create() -> Ptr<NiPixelData>),
        entry!(0x00a7_c470, load_binary(Ptr<NiPixelData>, Ptr)),
        entry!(0x00a7_c670, save_binary(Ptr<NiPixelData>, Ptr)),
        entry!(0x00a7_c820, get_viewer_strings(Ptr<NiPixelData>, Ptr)),
        entry!(0x00a7be30, compute_mipmap_levels(u32, u32) -> u32),
        entry!(
            0x00a7c190,
            sized_constructor(
                Ptr<NiPixelData>,
                u32,
                u32,
                Ptr<NiPixelFormat>,
                u32,
                u32,
            ) -> Ptr<NiPixelData>
        ),
        entry!(0x00a7c390, destructor_body(Ptr<NiPixelData>)),
        entry!(0x00a7c020, get_rtti() -> Ptr),
        entry!(
            0x00a7c450,
            scalar_deleting_destructor(Ptr<NiPixelData>, u32) -> Ptr<NiPixelData>
        ),
    ]
}
