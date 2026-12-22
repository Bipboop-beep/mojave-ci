use engine_core::prelude::*;

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `NiFile` (Xbox PDB), 0x30 bytes on PC (the Xbox build's is 0x74; on
    /// PC `BSFile`'s own fields start at +0x30). The names are the PDB's;
    /// the offsets are the PC code's, which differ from +0x24 on (the PDB's
    /// `m_eFileMethod`, `m_bUseDoubleBuffer`, `m_hFile` and the overlapped
    /// fields are not in the PC class).
    pub struct NiFile: 0x30 {
        /// `NiBinaryStream::m_uiAbsoluteCurrentPos` (Xbox PDB).
        0x04 m_uiAbsoluteCurrentPos: u32,
        /// `m_uiBufferAllocSize` (Xbox PDB): the buffer's size.
        0x10 m_uiBufferAllocSize: u32,
        /// `m_uiBufferReadSize` (Xbox PDB): bytes read into the buffer.
        0x14 m_uiBufferReadSize: u32,
        /// `m_uiPos` (Xbox PDB): position in the buffer.
        0x18 m_uiPos: u32,
        /// `m_uiCurrentFilePos` (Xbox PDB).
        0x1C m_uiCurrentFilePos: u32,
        /// `m_pBuffer` (Xbox PDB).
        0x20 m_pBuffer: u32,
        /// `m_pFile` (Xbox PDB, +0x2c there): the CRT `FILE`.
        0x24 m_pFile: u32,
        /// `m_eMode` (Xbox PDB, +0x6c there): 0 reads (what the code treats
        /// as the read mode; the other values write).
        0x28 m_eMode: u32,
        /// `m_bGood` (Xbox PDB, +0x70 there).
        0x2C m_bGood: u8,
    }
}

layout! {
    /// `BSFile` (Xbox PDB), 0x158 bytes on PC: an `NiFile` (0x30 bytes on
    /// PC, its fields through [`NiFile`]) and its own fields, 0x44 lower
    /// than the PDB's from `pFileName` on.
    pub struct BSFile: 0x158 {
        /// `pFileName` (Xbox PDB, +0x88 there): `char[260]`.
        0x044 pFileName: u8,
        /// `iTrueFilePos` (Xbox PDB, +0x194 there).
        0x150 iTrueFilePos: u32,
        /// `iFileSize` (Xbox PDB, +0x198 there).
        0x154 iFileSize: u32,
    }
}
/// `fclose` (`00ec9907`, cdecl).
const FCLOSE: u32 = 0x00ec_9907;
/// `fopen_s` mode strings in `.rdata`.
const MODE_RT: u32 = 0x010a_46cc;
const MODE_RB: u32 = 0x010a_46d0;
const MODE_R_PLUS_T: u32 = 0x010a_46d4;
const MODE_R_PLUS_B: u32 = 0x010a_46d8;
const MODE_A_PLUS_T: u32 = 0x010a_46dc;
const MODE_A_PLUS_B: u32 = 0x010a_46e0;
const MODE_WT: u32 = 0x010a_46e4;
const MODE_WB: u32 = 0x010a_46e8;

fn ni_file(this: Ptr<BSFile>) -> Ptr<NiFile> {
    this.cast()
}

// Typed from 00aff300
/// `BSFile::Open`: opens the file in the mode it was made for, creating a file to update that is missing.
pub fn bs_file_open(e: &mut Engine, this: Ptr<BSFile>, _unused_1: u32, text: bool) -> bool {
    let file = ni_file(this);
    if e.get(file, NiFile::m_pFile) != 0 {
        return true;
    }
    e.set(file, NiFile::m_uiPos, 0);
    e.set(file, NiFile::m_uiBufferReadSize, 0);
    e.set(file, NiFile::m_pBuffer, 0);
    let mode = match (e.get(file, NiFile::m_eMode), text) {
        (0, true) => MODE_RT,
        (0, false) => MODE_RB,
        (1, true) => MODE_R_PLUS_T,
        (1, false) => MODE_R_PLUS_B,
        (_, true) => MODE_A_PLUS_T,
        (_, false) => MODE_A_PLUS_B,
    };
    let slot = this.addr() + NiFile::m_pFile.off;
    let name = this.addr() + BSFile::pFileName.off;
    e.set(file, NiFile::m_pFile, 0);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_9a5e,
        crate::crt::stdio_b::fopen_s(
            e,
            crate::word_as(slot),
            crate::word_as(name),
            crate::word_as(mode)
        )
    );
    if e.get(file, NiFile::m_pFile) == 0 && e.get(file, NiFile::m_eMode) == 1 {
        e.set(file, NiFile::m_pFile, 0);
        let create = if text { MODE_WT } else { MODE_WB };
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_9a5e,
            crate::crt::stdio_b::fopen_s(
                e,
                crate::word_as(slot),
                crate::word_as(name),
                crate::word_as(create)
            )
        );
        if e.get(file, NiFile::m_pFile) != 0 {
            let handle = e.get(file, NiFile::m_pFile);
            e.call(FCLOSE, &args![handle]);
        }
        e.set(file, NiFile::m_pFile, 0);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_9a5e,
            crate::crt::stdio_b::fopen_s(
                e,
                crate::word_as(slot),
                crate::word_as(name),
                crate::word_as(mode)
            )
        );
    }
    typed_call!(
        crate::archives::FAMILY,
        0x00af_f490,
        crate::archives::files::check_is_good(e, crate::word_as(this))
    );
    e.get(file, NiFile::m_bGood) != 0
}
/// The `BSFile` vtable slot `Open` (+0x20, two words).
const OPEN_SLOT: u32 = 0x20;

// Typed from 00b004e0
/// The file's size, measured by opening it and seeking to its end.
pub fn fn_00b004e0(e: &mut Engine, this: Ptr<BSFile>) -> u32 {
    e.set(this, BSFile::iFileSize, 0);
    if e.get(ni_file(this), NiFile::m_eMode) == 1 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_15a0,
            crate::crt::ni_file::flush(e, crate::word_as(this))
        );
    }
    e.vcall(this.addr(), OPEN_SLOT, &args![0u32, 0u32]);
    if e.get(ni_file(this), NiFile::m_pFile) != 0 {
        let file = e.get(ni_file(this), NiFile::m_pFile);
        let here = typed_call!(
            crate::crt::FAMILY,
            0x00ec_b562,
            crate::crt::stdio_b::ftell(e, crate::word_as(file))
        )
        .into_ret()
        .u32();
        let file = e.get(ni_file(this), NiFile::m_pFile);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_b65a,
            crate::crt::stdio_b::fseek(
                e,
                crate::word_as(file),
                crate::word_as(0u32),
                crate::word_as(2u32)
            )
        );
        let file = e.get(ni_file(this), NiFile::m_pFile);
        let size = typed_call!(
            crate::crt::FAMILY,
            0x00ec_b562,
            crate::crt::stdio_b::ftell(e, crate::word_as(file))
        )
        .into_ret()
        .u32();
        e.set(this, BSFile::iFileSize, size);
        let file = e.get(ni_file(this), NiFile::m_pFile);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_b65a,
            crate::crt::stdio_b::fseek(
                e,
                crate::word_as(file),
                crate::word_as(here),
                crate::word_as(0u32)
            )
        );
    }
    e.get(this, BSFile::iFileSize)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00af_f300, bs_file_open(Ptr<BSFile>, u32, bool) -> bool),
        entry!(0x00b0_04e0, fn_00b004e0(Ptr<BSFile>) -> u32),
    ]
}
