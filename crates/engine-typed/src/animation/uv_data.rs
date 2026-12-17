//! `NiUVData`: UV animation key storage (U/V offset and U/V tiling tracks).
//!
//! No float arithmetic here: initial float constants (`0.0`, `1.0`) are stored directly as bit
//! patterns.

use super::FAMILY;
use crate::image;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `NiObject`'s constructor (`thiscall`, no stack words).
const OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
/// `NiUVData` vtable and object size.
const NI_UV_DATA_VTABLE: u32 = 0x0109_7f84;
const NI_UV_DATA_SIZE: u32 = 0x4c;

image! {
    /// `NiUVData` (Xbox PDB), 0x4c bytes: four float-key tracks (U offset, V offset, U tiling,
    /// V tiling), their last evaluated values, and their key byte strides.
    pub struct NiUVData / NiUVDataImage: 0x4c {
        /// The vtable.
        0x00 m_vtable: u32,
        /// `NiObject::m_uiRefCount` (Xbox PDB).
        0x04 m_uiRefCount: u32,
        /// `m_uiNumUOffsetKeys` (Xbox PDB).
        0x08 m_uiNumUOffsetKeys: u32,
        /// `m_pkUOffsetKeys` (Xbox PDB).
        0x0C m_pkUOffsetKeys: u32,
        /// `m_eUOffsetType` (Xbox PDB).
        0x10 m_eUOffsetType: u32,
        /// `m_uiNumVOffsetKeys` (Xbox PDB).
        0x14 m_uiNumVOffsetKeys: u32,
        /// `m_pkVOffsetKeys` (Xbox PDB).
        0x18 m_pkVOffsetKeys: u32,
        /// `m_eVOffsetType` (Xbox PDB).
        0x1C m_eVOffsetType: u32,
        /// `m_uiNumUTilingKeys` (Xbox PDB).
        0x20 m_uiNumUTilingKeys: u32,
        /// `m_pkUTilingKeys` (Xbox PDB).
        0x24 m_pkUTilingKeys: u32,
        /// `m_eUTilingType` (Xbox PDB).
        0x28 m_eUTilingType: u32,
        /// `m_uiNumVTilingKeys` (Xbox PDB).
        0x2C m_uiNumVTilingKeys: u32,
        /// `m_pkVTilingKeys` (Xbox PDB).
        0x30 m_pkVTilingKeys: u32,
        /// `m_eVTilingType` (Xbox PDB).
        0x34 m_eVTilingType: u32,
        /// `m_fLastUOffset` (Xbox PDB).
        0x38 m_fLastUOffset: f32,
        /// `m_fLastVOffset` (Xbox PDB).
        0x3C m_fLastVOffset: f32,
        /// `m_fLastUTiling` (Xbox PDB).
        0x40 m_fLastUTiling: f32,
        /// `m_fLastVTiling` (Xbox PDB).
        0x44 m_fLastVTiling: f32,
        /// `m_ucUOffsetSize` (Xbox PDB).
        0x48 m_ucUOffsetSize: u8,
        /// `m_ucVOffsetSize` (Xbox PDB).
        0x49 m_ucVOffsetSize: u8,
        /// `m_ucUTilingSize` (Xbox PDB).
        0x4A m_ucUTilingSize: u8,
        /// `m_ucVTilingSize` (Xbox PDB).
        0x4B m_ucVTilingSize: u8,
    }
}

// Typed from 00a44f90
/// `NiUVData::NiUVData`: initializes the `NiObject` base, clears all four key tracks and strides,
/// sets last offsets to `0.0` and last tilings to `1.0`, stores the vtable, and returns `this`.
pub fn construct(e: &mut Engine, this: Ptr<NiUVData>) -> Ptr<NiUVData> {
    e.call(OBJECT_CONSTRUCT, &args![this]);
    e.set(this, NiUVData::m_fLastUOffset, 0.0);
    e.set(this, NiUVData::m_fLastVOffset, 0.0);
    e.set(this, NiUVData::m_uiNumUOffsetKeys, 0);
    e.set(this, NiUVData::m_pkUOffsetKeys, 0);
    e.set(this, NiUVData::m_fLastUTiling, 1.0);
    e.set(this, NiUVData::m_eUOffsetType, 0);
    e.set(this, NiUVData::m_uiNumVOffsetKeys, 0);
    e.set(this, NiUVData::m_fLastVTiling, 1.0);
    e.set(this, NiUVData::m_pkVOffsetKeys, 0);
    e.set(this, NiUVData::m_eVOffsetType, 0);
    e.set(this, NiUVData::m_uiNumUTilingKeys, 0);
    e.set(this, NiUVData::m_pkUTilingKeys, 0);
    e.set(this, NiUVData::m_eUTilingType, 0);
    e.set(this, NiUVData::m_uiNumVTilingKeys, 0);
    e.set(this, NiUVData::m_pkVTilingKeys, 0);
    e.set(this, NiUVData::m_eVTilingType, 0);
    e.set(this, NiUVData::m_ucUOffsetSize, 0);
    e.set(this, NiUVData::m_ucVOffsetSize, 0);
    e.set(this, NiUVData::m_ucUTilingSize, 0);
    e.set(this, NiUVData::m_ucVTilingSize, 0);
    e.mem.set_u32(this.addr(), NI_UV_DATA_VTABLE);
    this
}

// Typed from 00a44ff0
/// `NiUVData::CreateObject`: allocates `0x4c` bytes and constructs an `NiUVData`, or returns null.
pub fn create_object(e: &mut Engine) -> Ptr<NiUVData> {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, NI_UV_DATA_SIZE)
    );
    if object == 0 {
        return Ptr::NULL;
    }
    typed_call!(FAMILY, 0x00a4_4f90, construct(e, Ptr::new(object)))
}
