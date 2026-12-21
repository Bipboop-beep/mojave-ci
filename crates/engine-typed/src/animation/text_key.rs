//! `NiTextKey::LoadBinary`: a text key's time and text read from a NIF stream, the text as a
//! C string made a fixed string before file version `0x14010001` and as a fixed string from then
//! on.
//!
//! Fields as the code reads them (Xbox PDB, the same offsets on PC): a text key (8 bytes) holds
//! its time at +0 and its text as an `NiFixedString` handle at +4; `NiStream` has its NIF file
//! version at +0xd8 and its input binary stream at +0x24c; a binary stream has its position at
//! +4 and its read function at +8.
//!
//! **Floats.** Nothing here computes with floats: the 4-byte time goes into the key as the
//! stream writes it.

use crate::image;
use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

image! {
    /// `NiTextKey` (Xbox PDB), 8 bytes: the time and the text's fixed-string handle.
    pub struct NiTextKey / NiTextKeyImage: 0x08 {
        /// `m_fTime` (Xbox PDB).
        0x00 m_fTime: u32,
        /// `m_kText` (Xbox PDB): an `NiFixedString` handle.
        0x04 m_kText: u32,
    }

    /// `NiBinaryStream` (Xbox PDB), 0x10 bytes as this unit reads it: the position and the read
    /// and write function pointers.
    pub struct NiBinaryStream / NiBinaryStreamImage: 0x10 {
        /// The vtable.
        0x00 m_vtable: u32,
        /// `m_uiAbsoluteCurrentPos` (Xbox PDB).
        0x04 m_uiAbsoluteCurrentPos: u32,
        /// `m_pfnRead` (Xbox PDB).
        0x08 m_pfnRead: u32,
        /// `m_pfnWrite` (Xbox PDB).
        0x0C m_pfnWrite: u32,
    }
}

/// `NiStream`'s NIF file version (+0xd8) and input binary stream (+0x24c).
const STREAM_NIF_VERSION: u32 = 0xd8;
const STREAM_INPUT: u32 = 0x24c;
/// The version from which the text is a fixed string.
const FIXED_STRING_VERSION: u32 = 0x1401_0001;

// Typed from 00a578d0
/// `NiTextKey::LoadBinary` (Xbox PDB): the 4-byte time from the stream's input into the key
/// (`+0`; the stream argument's stack word is the byte-count word, set to 4), then the text
/// (`+4`): before file version `0x14010001` (`NiStream` +0xd8) as a C string made a fixed
/// string (`NiStream::LoadCStringAsFixedString`), from then on as a fixed string
/// (`NiStream::LoadFixedString`).
pub fn ni_text_key_load_binary(e: &mut Engine, this: Ptr<NiTextKey>, stream: Ptr) {
    let input = Ptr::<NiBinaryStream>::new(e.mem.u32(stream.addr().wrapping_add(STREAM_INPUT)));
    let function = e.get(input, NiBinaryStream::m_pfnRead);
    let done = e.with_stack(4, |e, count| {
        e.mem.set_u32(count.addr(), 4);
        e.call(function, &args![input, this, 4u32, count, 1u32])
            .u32()
    });
    let position = e.get(input, NiBinaryStream::m_uiAbsoluteCurrentPos);
    e.set(
        input,
        NiBinaryStream::m_uiAbsoluteCurrentPos,
        position.wrapping_add(done),
    );
    let text = this.addr().wrapping_add(4);
    if e.mem.u32(stream.addr().wrapping_add(STREAM_NIF_VERSION)) < FIXED_STRING_VERSION {
        engine_core::typed_call!(
            crate::nimain::FAMILY,
            0x00a6_4ea0,
            crate::nimain::stream::load_c_string_as_fixed_string(e, stream.cast(), Ptr::new(text))
        );
    } else {
        engine_core::typed_call!(
            crate::nimain::FAMILY,
            0x00a6_4df0,
            crate::nimain::stream::load_fixed_string(e, stream.cast(), Ptr::new(text))
        );
    }
}

fn stream_read_n(e: &mut Engine, object: Ptr, dest: u32, width: u32) {
    let stream = Ptr::<NiBinaryStream>::new(object.addr());
    let function = e.get(stream, NiBinaryStream::m_pfnRead);
    let done = e.with_stack(4, |e, size| {
        e.mem.set_u32(size.addr(), width);
        e.call(function, &args![object, dest, width, size, 1u32])
            .u32()
    });
    let position = e.get(stream, NiBinaryStream::m_uiAbsoluteCurrentPos);
    e.set(
        stream,
        NiBinaryStream::m_uiAbsoluteCurrentPos,
        position.wrapping_add(done),
    );
}

// Typed from 00a57580
/// Reads 1 byte from an `NiBinaryStream` into `dest` and advances its position.
pub fn stream_read_byte(e: &mut Engine, object: Ptr, dest: u32) {
    stream_read_n(e, object, dest, 1);
}

// Typed from 00a575b0
/// Reads 4 bytes from an `NiBinaryStream` into `dest` and advances its position.
pub fn stream_read_word(e: &mut Engine, object: Ptr, dest: u32) {
    stream_read_n(e, object, dest, 4);
}

/// `InterlockedIncrement` / `InterlockedDecrement` and the pooled empty `NiFixedString` handle.
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const STREAM_OUTPUT: u32 = 0x250;

// Typed from 00a57870
/// Releases the `NiFixedString` handle at `this + 4` unless it is the empty-string handle.
pub fn release_text(e: &mut Engine, this: Ptr) {
    let handle = e.mem.u32(this.addr().wrapping_add(4));
    if handle != e.global::<u32>(EMPTY_FIXED_STRING) {
        e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
    }
}

// Typed from 00a57890
/// Assigns the `NiFixedString` handle at `source` to `this + 4`, retaining the new handle and
/// releasing the old one when they differ (skipping the empty-string handle).
pub fn assign_text(e: &mut Engine, this: Ptr, source: Ptr) {
    let handle = e.mem.u32(source.addr());
    let slot = this.addr().wrapping_add(4);
    if e.mem.u32(slot) == handle {
        return;
    }
    if handle != e.global::<u32>(EMPTY_FIXED_STRING) {
        e.call(INTERLOCKED_INCREMENT, &args![handle.wrapping_sub(8)]);
    }
    let old = e.mem.u32(slot);
    if old != e.global::<u32>(EMPTY_FIXED_STRING) {
        e.call(INTERLOCKED_DECREMENT, &args![old.wrapping_sub(8)]);
    }
    e.mem.set_u32(slot, handle);
}

// Typed from 00a57930
/// `NiTextKey::SaveBinary`: writes the 4-byte time at `this` through `NiStream`'s output binary
/// stream, then saves the `NiFixedString` at `this + 4` via `NiStream::SaveFixedString`.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let output = Ptr::<NiBinaryStream>::new(e.mem.u32(stream.addr().wrapping_add(STREAM_OUTPUT)));
    let function = e.get(output, NiBinaryStream::m_pfnWrite);
    let done = e.with_stack(4, |e, count| {
        e.mem.set_u32(count.addr(), 4);
        e.call(function, &args![output, this, 4u32, count, 1u32])
            .u32()
    });
    let position = e.get(output, NiBinaryStream::m_uiAbsoluteCurrentPos);
    e.set(
        output,
        NiBinaryStream::m_uiAbsoluteCurrentPos,
        position.wrapping_add(done),
    );
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_41f0,
        crate::nimain::stream::save_fixed_string(
            e,
            stream.cast(),
            Ptr::new(this.addr().wrapping_add(4))
        )
    );
}
