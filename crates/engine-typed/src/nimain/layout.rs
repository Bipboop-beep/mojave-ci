//! The layouts several NiMain units share, declared once: the `NiObject` base, a binary
//! stream, the 3-D maths types and the pixel format.

use crate::image;
use engine_core::layout;
use engine_core::ptr::{Inline, Ptr};

image! {
    /// `NiObject` (Xbox PDB), 8 bytes: the vtable and the reference count.
    pub struct NiObject / NiObjectImage: 0x8 {
        0x00 m_vtable: u32,
        0x04 m_uiRefCount: u32,
    }

    /// `NiObjectNET` (Xbox PDB), 0x18 bytes: `NiObject`, name handle, controller chain and
    /// sorted extra-data pointer array.
    pub struct NiObjectNET / NiObjectNETImage: 0x18 {
        0x00 m_vtable: u32,
        0x04 m_uiRefCount: u32,
        0x08 m_kName: u32,
        0x0c m_spControllers: Ptr,
        0x10 m_ppkExtra: Ptr,
        0x14 m_usExtraDataSize: u16,
        0x16 m_usMaxSize: u16,
    }

    /// `NiTPointerMap` / `NiTMapBase` (Xbox PDB), 0x10 bytes: vtable, hash size, bucket table
    /// and entry count.
    pub struct NiTPointerMap / NiTPointerMapImage: 0x10 {
        0x00 m_vtable: u32,
        0x04 m_uiHashSize: u32,
        0x08 m_ppkHashTable: u32,
        0x0c m_uiCount: u32,
    }

    /// `NiTListItem` (Xbox PDB), 0xc bytes: next, previous and element word.
    pub struct NiTListItem / NiTListItemImage: 0xc {
        0x00 m_pkNext: u32,
        0x04 m_pkPrev: u32,
        0x08 m_element: u32,
    }

    /// `NiTPointerList` (Xbox PDB), 0xc bytes: head, tail and count.
    pub struct NiTPointerList / NiTPointerListImage: 0xc {
        0x00 m_pkHead: u32,
        0x04 m_pkTail: u32,
        0x08 m_uiCount: u32,
    }

    /// `NiBackToFrontAccumulator` (Xbox PDB), 0x30 bytes on PC.
    pub struct NiBackToFrontAccumulator / NiBackToFrontAccumulatorImage: 0x30 {
        0x00 m_vtable: u32,
        0x04 m_uiRefCount: u32,
        0x08 m_pkCamera: u32,
        0x0c m_kItems: Inline<NiTPointerList> = NiTPointerListImage,
        0x18 m_kItemsToSortAndRender: u32,
        0x1c m_iNumItems: i32,
        0x20 m_iMaxItems: i32,
        0x24 m_ppkItems: u32,
        0x28 m_pfDepths: u32,
        0x2c m_iCurrItem: i32,
    }

    /// `NiBinaryStream` (Xbox PDB), 0x10 bytes as these units read it: the position and the
    /// read and write function pointers.
    pub struct NiBinaryStream / NiBinaryStreamImage: 0x10 {
        0x00 m_vtable: u32,
        0x04 m_uiAbsoluteCurrentPos: u32,
        0x08 m_pfnRead: u32,
        0x0c m_pfnWrite: u32,
    }

    /// `NiPoint3` (Xbox PDB), 0xc bytes.
    pub struct NiPoint3 / NiPoint3Image: 0xc {
        0x00 m_fX: f32,
        0x04 m_fY: f32,
        0x08 m_fZ: f32,
    }

    /// `NiPlane` (Xbox PDB), 0x10 bytes.
    pub struct NiPlane / NiPlaneImage: 0x10 {
        0x00 m_kNormal_x: f32,
        0x04 m_kNormal_y: f32,
        0x08 m_kNormal_z: f32,
        0x0c m_fConstant: f32,
    }

    /// `NiQuaternion` (Xbox PDB), 0x10 bytes, in memory order.
    pub struct NiQuaternion / NiQuaternionImage: 0x10 {
        0x00 m_fW: f32,
        0x04 m_fX: f32,
        0x08 m_fY: f32,
        0x0c m_fZ: f32,
    }

    /// `NiPixelFormat` (Xbox PDB), 0x44 bytes. `m_akComponents` (+0x14) is four
    /// `NiComponentSpec`s of 0xc bytes: `m_eComponent` (+0), `m_eRepresentation` (+4),
    /// `m_ucBitsPerComponent` (+8), `m_bSigned` (+9).
    pub struct NiPixelFormat / NiPixelFormatImage: 0x44 {
        0x00 m_uFlags: u8,
        0x01 m_ucBitsPerPixel: u8,
        0x02 padding_02: u16,
        0x04 m_eFormat: u32,
        0x08 m_eTiling: u32,
        0x0c m_uiRendererHint: u32,
        0x10 m_uiExtraData: u32,
        /// The four `NiComponentSpec`s (0x14): 0xc bytes each.
        0x14 m_akComponents: [u8; 0x30],
    }
}

/// Offset of `NiPixelFormat::m_akComponents` (Xbox PDB) and the size of one `NiComponentSpec`.
pub const COMPONENTS: u32 = 0x14;
pub const COMPONENT_SIZE: u32 = 0xc;

layout! {
    /// `NiPixelData` (Xbox PDB), 0x74 bytes (the sized delete frees 0x74); the PC code uses
    /// the same offsets.
    pub struct NiPixelData: 0x74 {
        /// `m_kPixelFormat` (Xbox PDB): an `NiPixelFormat` of 0x44 bytes.
        0x08 m_kPixelFormat: u32,
        /// `m_spPalette` (Xbox PDB).
        0x4c m_spPalette: u32,
        /// `m_pucPixels` (Xbox PDB).
        0x50 m_pucPixels: u32,
        /// `m_puiWidth` (Xbox PDB).
        0x54 m_puiWidth: u32,
        /// `m_puiHeight` (Xbox PDB).
        0x58 m_puiHeight: u32,
        /// `m_puiOffsetInBytes` (Xbox PDB).
        0x5c m_puiOffsetInBytes: u32,
        /// `m_uiMipmapLevels` (Xbox PDB).
        0x60 m_uiMipmapLevels: u32,
        /// `m_uiPixelStride` (Xbox PDB).
        0x64 m_uiPixelStride: u32,
        /// `m_uiRevID` (Xbox PDB).
        0x68 m_uiRevID: u32,
        /// `m_uiFaces` (Xbox PDB).
        0x6c m_uiFaces: u32,
        /// `bNoConvert` (Xbox PDB).
        0x70 bNoConvert: u8,
    }
}
