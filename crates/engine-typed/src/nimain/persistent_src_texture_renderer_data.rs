//! `NiPersistentSrcTextureRendererData`: its data allocation and free, link, streamables,
//! equality, loader registration, deleting destructor, binary save and load, and viewer strings.

use super::particle_meshes_data::release;
use super::particles_data::append_viewer_string;
use engine_core::layout;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, AbiFn, Engine};

layout! {
    /// `NiPersistentSrcTextureRendererData` (Xbox PDB), 0x94 bytes (the sized delete frees
    /// 0x94); its own fields at the PC offsets the code uses. The `NiTexture::RendererData`
    /// base holds the texture (+8), width (+0xc), height (+0x10) and pixel format (+0x14).
    pub struct NiPersistentSrcTextureRendererData: 0x94 {
        /// `m_pucPixels` (Xbox PDB).
        0x60 m_pucPixels: u32,
        /// `m_puiWidth` (Xbox PDB).
        0x64 m_puiWidth: u32,
        /// `m_puiHeight` (Xbox PDB).
        0x68 m_puiHeight: u32,
        /// `m_puiOffsetInBytes` (Xbox PDB).
        0x6c m_puiOffsetInBytes: u32,
        /// `m_uiPadOffsetInBytes` (Xbox PDB).
        0x70 m_uiPadOffsetInBytes: u32,
        /// `m_uiMipmapLevels` (Xbox PDB).
        0x74 m_uiMipmapLevels: u32,
        /// `m_uiPixelStride` (Xbox PDB).
        0x78 m_uiPixelStride: u32,
        /// `m_uiFaces` (Xbox PDB).
        0x7c m_uiFaces: u32,
        /// `m_eTargetPlatform` (Xbox PDB).
        0x80 m_eTargetPlatform: u32,
        /// `m_pucPristinePixels` (Xbox PDB).
        0x84 m_pucPristinePixels: u32,
        /// `m_uiPristineMaxOffsetInBytes` (Xbox PDB).
        0x88 m_uiPristineMaxOffsetInBytes: u32,
        /// `m_uiPristinePadOffsetInBytes` (Xbox PDB).
        0x8c m_uiPristinePadOffsetInBytes: u32,
        /// `m_spPalette` (Xbox PDB).
        0x90 m_spPalette: u32,
    }
}

/// `NiPersistentSrcTextureRendererData::ms_RTTI` (the record `IsEqual` looks for in the
/// other object's RTTI chain, and whose first word is the class name).
const NI_PERSISTENT_SRC_TEXTURE_RENDERER_DATA_RTTI: u32 = 0x011f_5f04;
/// `011f5f00`: a byte that, when set, keeps a pristine copy of the pixels on load and saves
/// it instead of the pixels (`ms_bToolModeStreaming` in the Xbox PDB, by its use; not
/// confirmed).
const TOOL_MODE_STREAMING: u32 = 0x011f_5f00;
/// `NiStream::GetObjectFromLinkID` (Xbox PDB) and `00a645b0` (`thiscall` on the stream, no
/// stack word): the next link id's object, and the reading of a link id.
const GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const READ_LINK_ID: u32 = 0x00a6_45b0;
/// `NiObject::RegisterStreamables`, `IsEqual`, `LoadBinary` and `GetViewerStrings` (Xbox
/// PDB, `thiscall`, one stack word each).
const OBJECT_REGISTER_STREAMABLES: u32 = 0x00a5_d2f0;
const OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
const OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
const OBJECT_GET_VIEWER_STRINGS: u32 = 0x00a5_d6e0;
/// `00a765c0` (`thiscall`, the other pixel format): the exe treats a nonzero answer as the
/// formats differing; `00a7ced0` and `00a7d1a0`: the pixel format's load and save.
const PIXEL_FORMAT_COMPARE: u32 = 0x00a7_65c0;
/// The import slots of `InterlockedIncrement` and `InterlockedDecrement`.
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
/// `NiStream`'s file version (+0xd8), input (+0x24c, read function at +8) and output
/// (+0x250, write function at +0xc); a file's position is at +4.
const STREAM_VERSION: u32 = 0xd8;
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
/// The first file version that stores the pad offset (20.2.0.6).
const VERSION_WITH_PAD: u32 = 0x1402_0006;
/// `NiGetViewerString` (Xbox PDB, `cdecl`, one word), its `unsigned int` overload `_ov8`
/// and its string overload `_ov11` (`cdecl`, name and value).
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const GET_VIEWER_STRING_UINT: u32 = 0x00a7_d510;
const GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
/// The viewer-string names and values.
const NAME_WIDTH: u32 = 0x0109_dc8c;
const NAME_HEIGHT: u32 = 0x0109_dc84;
const NAME_MIPMAP_LEVELS: u32 = 0x010a_09a8;
const NAME_FACES: u32 = 0x010a_09a0;
const NAME_TOTAL_SIZE: u32 = 0x0109_dc50;
const NAME_FACE_SIZE: u32 = 0x0109_dc40;
const NAME_TARGET_PLATFORM: u32 = 0x010a_0974;
const PLATFORM_ANY: u32 = 0x010a_0984;
const PLATFORM_XENON: u32 = 0x010a_0960;
const PLATFORM_PS3: u32 = 0x010a_0958;
const PLATFORM_DX9: u32 = 0x010a_096c;
const PLATFORM_UNKNOWN: u32 = 0x010a_094c;

/// One read or write through the stream's input (read function at +8) or output (write
/// function at +0xc): `function(file, at, size, count, 1)` with the word at `count` set to
/// `count_value` first, the answer added to the file's position.
pub(super) fn stream_transfer(
    e: &mut Engine,
    stream: Ptr,
    write: bool,
    at: u32,
    size: u32,
    count: u32,
    count_value: u32,
) {
    let (file_slot, function_slot) = if write {
        (STREAM_OUTPUT, 0xc)
    } else {
        (STREAM_INPUT, 8)
    };
    let file = e.mem.u32(stream.addr().wrapping_add(file_slot));
    let function = e.mem.u32(file.wrapping_add(function_slot));
    e.mem.set_u32(count, count_value);
    let done = e.call(function, &args![file, at, size, count, 1u32]).u32();
    let position = e.mem.u32(file.wrapping_add(4)).wrapping_add(done);
    e.mem.set_u32(file.wrapping_add(4), position);
}

// Typed from 00a98090
pub fn allocate_data(
    e: &mut Engine,
    this: Ptr<NiPersistentSrcTextureRendererData>,
    levels: u32,
    faces: u32,
    face_size: u32,
) {
    let pixel_bytes = faces.wrapping_mul(face_size.wrapping_add(3) & !3);
    let size = pixel_bytes
        .wrapping_add(levels.wrapping_mul(12))
        .wrapping_add(4);
    let block = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(size))
    ))
    .u32();
    e.set(this, NiPersistentSrcTextureRendererData::m_pucPixels, block);
    let widths = block.wrapping_add(pixel_bytes);
    e.set(this, NiPersistentSrcTextureRendererData::m_puiWidth, widths);
    let heights = widths.wrapping_add(levels.wrapping_mul(4));
    let offsets = heights.wrapping_add(levels.wrapping_mul(4));
    e.set(
        this,
        NiPersistentSrcTextureRendererData::m_puiHeight,
        heights,
    );
    e.set(
        this,
        NiPersistentSrcTextureRendererData::m_puiOffsetInBytes,
        offsets,
    );
}

// Typed from 00a980e0
pub fn free_data(e: &mut Engine, this: Ptr<NiPersistentSrcTextureRendererData>) {
    use NiPersistentSrcTextureRendererData as D;
    let block = e.get(this, D::m_pucPixels);
    if block != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00aa_10f0,
            crate::dispatch::object_callbacks::release(e, crate::word_as(block))
        );
        e.set(this, D::m_puiOffsetInBytes, 0);
        e.set(this, D::m_puiHeight, 0);
        e.set(this, D::m_puiWidth, 0);
        e.set(this, D::m_pucPixels, 0);
    }
}

// Typed from 00a98110
pub fn link_object(e: &mut Engine, this: Ptr<NiPersistentSrcTextureRendererData>, stream: Ptr) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, crate::word_as(this), crate::word_as(stream))
    );
    let palette = e.call(GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    let slot = this.addr() + 0x90;
    let old = e.mem.u32(slot);
    if old != palette {
        release(e, old);
        e.mem.set_u32(slot, palette);
        if palette != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![palette.wrapping_add(4)]);
        }
    }
}

// Typed from 00a98170
pub fn register_streamables(
    e: &mut Engine,
    this: Ptr<NiPersistentSrcTextureRendererData>,
    stream: Ptr,
) -> bool {
    if !e
        .call(OBJECT_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
    {
        return false;
    }
    let palette = e.get(this, NiPersistentSrcTextureRendererData::m_spPalette);
    if palette != 0 {
        e.vcall(palette, 0x54, &args![stream]);
    }
    true
}

// Typed from 00a982f0
pub fn is_equal(e: &mut Engine, this: Ptr<NiPersistentSrcTextureRendererData>, other: Ptr) -> bool {
    use NiPersistentSrcTextureRendererData as D;
    let theirs = other.addr();
    if theirs == 0 {
        return false;
    }
    let mut rtti = e.vcall(theirs, 8, &args![]).u32();
    loop {
        if rtti == 0 {
            return false;
        }
        if rtti == NI_PERSISTENT_SRC_TEXTURE_RENDERER_DATA_RTTI {
            break;
        }
        rtti = e.mem.u32(rtti + 4);
    }
    if !e.call(OBJECT_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let mine = this.addr();
    if e.call(PIXEL_FORMAT_COMPARE, &args![mine + 0x14, theirs + 0x14])
        .bool()
    {
        return false;
    }
    let palette = e.get(this, D::m_spPalette);
    if palette != 0 {
        let other_palette = e.mem.u32(theirs + 0x90);
        if !e.vcall(palette, 0x5c, &args![other_palette]).bool() {
            return false;
        }
    }
    let levels = e.get(this, D::m_uiMipmapLevels);
    if levels != e.mem.u32(theirs + 0x74) {
        return false;
    }
    if e.get(this, D::m_uiPixelStride) != e.mem.u32(theirs + 0x78) {
        return false;
    }
    let mut i = 0u32;
    if levels != 0 {
        let widths = e.get(this, D::m_puiWidth);
        let gap = e.mem.u32(theirs + 0x64).wrapping_sub(widths);
        loop {
            let at = widths.wrapping_add(4 * i);
            if e.mem.u32(at) != e.mem.u32(at.wrapping_add(gap)) {
                return false;
            }
            let heights = e.get(this, D::m_puiHeight);
            let other_heights = e.mem.u32(theirs + 0x68);
            if e.mem.u32(heights.wrapping_add(4 * i))
                != e.mem.u32(other_heights.wrapping_add(4 * i))
            {
                return false;
            }
            let offsets = e.get(this, D::m_puiOffsetInBytes);
            let other_offsets = e.mem.u32(theirs + 0x6c);
            if e.mem.u32(offsets.wrapping_add(4 * i))
                != e.mem.u32(other_offsets.wrapping_add(4 * i))
            {
                return false;
            }
            i += 1;
            if i >= e.get(this, D::m_uiMipmapLevels) {
                break;
            }
        }
    }
    let levels = e.get(this, D::m_uiMipmapLevels);
    let offsets = e.get(this, D::m_puiOffsetInBytes);
    let other_offsets = e.mem.u32(theirs + 0x6c);
    let last = levels.wrapping_mul(4);
    if e.mem.u32(last.wrapping_add(offsets)) != e.mem.u32(last.wrapping_add(other_offsets)) {
        return false;
    }
    for field in [0x70u32, 0x7c, 0x80] {
        if e.mem.u32(mine + field) != e.mem.u32(theirs + field) {
            return false;
        }
    }
    // The loop's level register holds the level count (read again by the loop).
    let mut size = e.mem.u32(offsets.wrapping_add(levels.wrapping_mul(4)));
    let mut their_pixels = e.mem.u32(theirs + 0x60);
    let mut my_pixels = e.get(this, D::m_pucPixels);
    while size >= 4 {
        if e.mem.u32(my_pixels) != e.mem.u32(their_pixels) {
            return false;
        }
        size -= 4;
        their_pixels = their_pixels.wrapping_add(4);
        my_pixels = my_pixels.wrapping_add(4);
    }
    if size == 0 {
        return true;
    }
    if e.mem.u8(their_pixels) != e.mem.u8(my_pixels) {
        return false;
    }
    if size <= 1 {
        return true;
    }
    if e.mem.u8(their_pixels + 1) != e.mem.u8(my_pixels + 1) {
        return false;
    }
    if size <= 2 {
        return true;
    }
    e.mem.u8(their_pixels + 2) == e.mem.u8(my_pixels + 2)
}

// Typed from 00a98460
/// Unnamed in the engine map (no arguments): passes the class-name string at `0109f0a0` to
/// `00a63520`, then registers it with the creation function `00a982d0`
/// (`NiStream::RegisterLoader`, `00a64900`).
pub fn register_loader(e: &mut Engine) {
    const UNREGISTER_NAME: u32 = 0x00a6_3520;
    const REGISTER_LOADER: u32 = 0x00a6_4900;
    const CLASS_NAME: u32 = 0x0109_f0a0;
    const CREATE_FUNCTION: u32 = 0x00a9_82d0;
    e.call(UNREGISTER_NAME, &args![CLASS_NAME]);
    e.call(REGISTER_LOADER, &args![CLASS_NAME, CREATE_FUNCTION]);
}

// Typed from 00a98480
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiPersistentSrcTextureRendererData>,
    flags: u32,
) -> Ptr<NiPersistentSrcTextureRendererData> {
    const DESTRUCTOR_BODY: u32 = 0x00a9_8240;
    e.call(DESTRUCTOR_BODY, &args![this]);
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), 0x94u32)
        );
    }
    this
}

// Typed from 00a984b0
pub fn save_binary(e: &mut Engine, this: Ptr<NiPersistentSrcTextureRendererData>, stream: Ptr) {
    use NiPersistentSrcTextureRendererData as D;
    let me = this.addr();
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, crate::word_as(this), crate::word_as(stream))
    );
    e.with_stack(0xc, |e, frame| {
        let first = frame.addr();
        let second = first + 4;
        let argument = first + 8;
        e.mem.set_u32(argument, stream.addr());
        let pristine = e.mem.u8(TOOL_MODE_STREAMING) != 0
            && e.get(this, D::m_uiPristineMaxOffsetInBytes) != 0
            && e.get(this, D::m_uiPristinePadOffsetInBytes) != 0
            && e.get(this, D::m_pucPristinePixels) != 0;
        e.mem.set_u8(argument, u8::from(pristine));
        engine_core::typed_call!(
            crate::geometry::FAMILY,
            0x00a7_d1a0,
            crate::geometry::pixel_format::save(
                e,
                crate::word_as(me + 0x14),
                crate::word_as(stream)
            )
        );
        let palette = e.get(this, D::m_spPalette);
        e.vcall(stream.addr(), 0x30, &args![palette]);
        stream_transfer(e, stream, true, me + 0x74, 4, first, 4);
        stream_transfer(e, stream, true, me + 0x78, 4, first, 4);
        e.mem.set_u32(first, 0);
        if e.get(this, D::m_uiMipmapLevels) != 0 {
            loop {
                let i = e.mem.u32(first);
                for table in [D::m_puiWidth, D::m_puiHeight, D::m_puiOffsetInBytes] {
                    let at = e.get(this, table).wrapping_add(i.wrapping_mul(4));
                    stream_transfer(e, stream, true, at, 4, second, 4);
                }
                let next = e.mem.u32(first).wrapping_add(1);
                e.mem.set_u32(first, next);
                if next >= e.get(this, D::m_uiMipmapLevels) {
                    break;
                }
            }
        }
        let pristine = e.mem.u8(argument) != 0;
        e.mem.set_u32(second, 4);
        if pristine {
            stream_transfer(e, stream, true, me + 0x88, 4, second, 4);
            stream_transfer(e, stream, true, me + 0x8c, 4, second, 4);
        } else {
            let levels = e.get(this, D::m_uiMipmapLevels);
            let last = e
                .get(this, D::m_puiOffsetInBytes)
                .wrapping_add(levels.wrapping_mul(4));
            stream_transfer(e, stream, true, last, 4, second, 4);
            stream_transfer(e, stream, true, me + 0x70, 4, second, 4);
        }
        stream_transfer(e, stream, true, me + 0x7c, 4, second, 4);
        stream_transfer(e, stream, true, me + 0x80, 4, second, 4);
        let pristine = e.mem.u8(argument) != 0;
        if pristine {
            let pixels = e.get(this, D::m_pucPristinePixels);
            let size = e
                .get(this, D::m_uiPristineMaxOffsetInBytes)
                .wrapping_mul(e.get(this, D::m_uiFaces));
            stream_transfer(e, stream, true, pixels, size, argument, 1);
        } else {
            let levels = e.get(this, D::m_uiMipmapLevels);
            let offsets = e.get(this, D::m_puiOffsetInBytes);
            let size = e
                .mem
                .u32(offsets.wrapping_add(levels.wrapping_mul(4)))
                .wrapping_mul(e.get(this, D::m_uiFaces));
            let pixels = e.get(this, D::m_pucPixels);
            stream_transfer(e, stream, true, pixels, size, argument, 1);
        }
    });
}

// Typed from 00a98740
pub fn get_viewer_strings(
    e: &mut Engine,
    this: Ptr<NiPersistentSrcTextureRendererData>,
    strings: Ptr,
) {
    use NiPersistentSrcTextureRendererData as D;
    e.call(OBJECT_GET_VIEWER_STRINGS, &args![this, strings]);
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.global::<u32>(NI_PERSISTENT_SRC_TEXTURE_RENDERER_DATA_RTTI);
        let text = e.call(GET_VIEWER_STRING, &args![class_name]).u32();
        e.mem.set_u32(slot, text);
        append_viewer_string(e, strings, slot);
        let face_size = |e: &Engine| {
            let levels = e.get(this, D::m_uiMipmapLevels);
            let offsets = e.get(this, D::m_puiOffsetInBytes);
            e.mem.u32(offsets.wrapping_add(levels.wrapping_mul(4)))
        };
        for item in 0..6 {
            // Each value is read right before its call, as the exe reads it.
            let (name, value) = match item {
                0 => (NAME_WIDTH, e.mem.u32(e.get(this, D::m_puiWidth))),
                1 => (NAME_HEIGHT, e.mem.u32(e.get(this, D::m_puiHeight))),
                2 => (NAME_MIPMAP_LEVELS, e.get(this, D::m_uiMipmapLevels)),
                3 => (NAME_FACES, e.get(this, D::m_uiFaces)),
                4 => (
                    NAME_TOTAL_SIZE,
                    face_size(e).wrapping_mul(e.get(this, D::m_uiFaces)),
                ),
                _ => (NAME_FACE_SIZE, face_size(e)),
            };
            let text = e.call(GET_VIEWER_STRING_UINT, &args![name, value]).u32();
            e.mem.set_u32(slot, text);
            append_viewer_string(e, strings, slot);
        }
        let platform = match e.get(this, D::m_eTargetPlatform) {
            0 => Some(PLATFORM_ANY),
            1 => Some(PLATFORM_XENON),
            2 => Some(PLATFORM_PS3),
            3 => Some(PLATFORM_DX9),
            _ => None,
        };
        match platform {
            Some(text) => {
                let text = e
                    .call(GET_VIEWER_STRING_TEXT, &args![NAME_TARGET_PLATFORM, text])
                    .u32();
                e.mem.set_u32(slot, text);
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0096_a610,
                    crate::ai::playercharacter_p4::fn_0096a610(
                        e,
                        crate::word_as(strings),
                        crate::word_as(slot)
                    )
                );
            }
            None => {
                let text = e
                    .call(
                        GET_VIEWER_STRING_TEXT,
                        &args![NAME_TARGET_PLATFORM, PLATFORM_UNKNOWN],
                    )
                    .u32();
                e.mem.set_u32(slot, text);
                append_viewer_string(e, strings, slot);
            }
        }
    });
}

/// The load's stack frame (0xc8 bytes): two byte-count words (+0, +4; the second also
/// takes the platform read), the levels' offsets (+8, one more than the levels), widths
/// (+0x48) and heights (+0x88), room for 16 levels each.
const LOAD_FRAME_SIZE: u32 = 0xc8;
const LOAD_FRAME_OFFSETS: u32 = 0x08;
const LOAD_FRAME_WIDTHS: u32 = 0x48;
const LOAD_FRAME_HEIGHTS: u32 = 0x88;

// Typed from 00e917e0
/// `NiPersistentSrcTextureRendererData::LoadBinary` (Xbox PDB): `NiObject::LoadBinary`, the
/// pixel format (`00a7ced0`), the palette's link id (`00a645b0`), then from the stream's
/// input: the level count and stride, each level's width, height and offset into the stack
/// frame (the exe moves the byte-count word between its two locals, keeping the input in
/// the other), the offset after the last level, the pad offset (read for files from
/// 20.2.0.6 on, else the last offset), the face count and the platform. `AllocateData`
/// (virtual +0x98 with levels, faces and the last offset) makes the buffers, the tables are
/// copied in (`_memcpy`) and the pixels read (`offset[levels] * faces` bytes, byte count 1).
/// With tool-mode streaming (`011f5f00`) a pristine copy of the pixels is kept (`00aa1070`,
/// `_memcpy`).
pub fn load_binary(e: &mut Engine, this: Ptr<NiPersistentSrcTextureRendererData>, stream: Ptr) {
    use NiPersistentSrcTextureRendererData as D;
    let me = this.addr();
    let s = stream.addr();
    e.call(OBJECT_LOAD_BINARY, &args![this, stream]);
    engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00a7_ced0,
        crate::geometry::pixel_format::load(e, crate::word_as(me + 0x14), crate::word_as(stream))
    );
    e.call(READ_LINK_ID, &args![stream]);
    e.with_stack(LOAD_FRAME_SIZE, |e, frame| {
        let low = frame.addr();
        let high = low + 4;
        let offsets = low + LOAD_FRAME_OFFSETS;
        let widths = low + LOAD_FRAME_WIDTHS;
        let heights = low + LOAD_FRAME_HEIGHTS;
        stream_transfer(e, stream, false, me + 0x74, 4, high, 4);
        stream_transfer(e, stream, false, me + 0x78, 4, high, 4);
        let mut i = 0u32;
        while i < e.get(this, D::m_uiMipmapLevels) {
            let at = |table: u32| table.wrapping_add(i.wrapping_mul(4));
            let input = e.mem.u32(s + STREAM_INPUT);
            e.mem.set_u32(low, input);
            stream_transfer(e, stream, false, at(widths), 4, high, 4);
            let input = e.mem.u32(s + STREAM_INPUT);
            e.mem.set_u32(high, input);
            stream_transfer(e, stream, false, at(heights), 4, low, 4);
            let input = e.mem.u32(s + STREAM_INPUT);
            e.mem.set_u32(high, input);
            stream_transfer(e, stream, false, at(offsets), 4, low, 4);
            i += 1;
        }
        let levels = e.get(this, D::m_uiMipmapLevels);
        let last = offsets.wrapping_add(levels.wrapping_mul(4));
        stream_transfer(e, stream, false, last, 4, low, 4);
        if e.mem.u32(s + STREAM_VERSION) >= VERSION_WITH_PAD {
            e.set(this, D::m_uiPadOffsetInBytes, 0);
            stream_transfer(e, stream, false, me + 0x70, 4, low, 4);
        } else {
            let levels = e.get(this, D::m_uiMipmapLevels);
            let pad = e.mem.u32(offsets.wrapping_add(levels.wrapping_mul(4)));
            e.set(this, D::m_uiPadOffsetInBytes, pad);
        }
        stream_transfer(e, stream, false, me + 0x7c, 4, low, 4);
        stream_transfer(e, stream, false, high, 4, low, 4);
        let platform = e.mem.u32(high);
        let levels = e.get(this, D::m_uiMipmapLevels);
        e.set(this, D::m_eTargetPlatform, platform);
        let total = e.mem.u32(offsets.wrapping_add(levels.wrapping_mul(4)));
        let faces = e.get(this, D::m_uiFaces);
        e.vcall(me, 0x98, &args![levels, faces, total]);
        let bytes = e.get(this, D::m_uiMipmapLevels).wrapping_mul(4);
        let to = e.get(this, D::m_puiWidth);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(to),
                crate::word_as(widths),
                crate::word_as(bytes)
            )
        );
        let to = e.get(this, D::m_puiHeight);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(to),
                crate::word_as(heights),
                crate::word_as(bytes)
            )
        );
        let levels = e.get(this, D::m_uiMipmapLevels);
        let to = e.get(this, D::m_puiOffsetInBytes);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(to),
                crate::word_as(offsets),
                crate::word_as(levels.wrapping_mul(4).wrapping_add(4))
            )
        );
        let levels = e.get(this, D::m_uiMipmapLevels);
        let table = e.get(this, D::m_puiOffsetInBytes);
        let size = e
            .mem
            .u32(table.wrapping_add(levels.wrapping_mul(4)))
            .wrapping_mul(e.get(this, D::m_uiFaces));
        let pixels = e.get(this, D::m_pucPixels);
        stream_transfer(e, stream, false, pixels, size, low, 1);
    });
    if e.mem.u8(TOOL_MODE_STREAMING) != 0 {
        let levels = e.get(this, D::m_uiMipmapLevels);
        let table = e.get(this, D::m_puiOffsetInBytes);
        let face_size = e.mem.u32(table.wrapping_add(levels.wrapping_mul(4)));
        let pad = e.get(this, D::m_uiPadOffsetInBytes);
        let size = face_size.wrapping_mul(e.get(this, D::m_uiFaces));
        e.set(this, D::m_uiPristineMaxOffsetInBytes, face_size);
        e.set(this, D::m_uiPristinePadOffsetInBytes, pad);
        let copy = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00aa_1070,
            crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(size))
        ))
        .u32();
        e.set(this, D::m_pucPristinePixels, copy);
        let pixels = e.get(this, D::m_pucPixels);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(copy),
                crate::word_as(pixels),
                crate::word_as(size)
            )
        );
    }
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    type D = NiPersistentSrcTextureRendererData;
    vec![
        entry!(0x00a9_8090, allocate_data(Ptr<D>, u32, u32, u32)),
        entry!(0x00a9_80e0, free_data(Ptr<D>)),
        entry!(0x00a9_8110, link_object(Ptr<D>, Ptr)),
        entry!(0x00a9_8170, register_streamables(Ptr<D>, Ptr) -> bool),
        entry!(0x00a9_82f0, is_equal(Ptr<D>, Ptr) -> bool),
        entry!(0x00a9_8460, register_loader()),
        entry!(
            0x00a9_8480,
            scalar_deleting_destructor(Ptr<D>, u32) -> Ptr<D>
        ),
        entry!(0x00a9_84b0, save_binary(Ptr<D>, Ptr)),
        entry!(0x00a9_8740, get_viewer_strings(Ptr<D>, Ptr)),
        entry!(0x00e9_17e0, load_binary(Ptr<D>, Ptr)),
    ]
}
