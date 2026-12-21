//! `NiProperty`: its viewer strings and binary load.

use super::object_net;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiStream::m_uiNifFileVersion` (Xbox PDB) +0xD8.
const STREAM_FILE_VERSION: u32 = 0xd8;
/// `NiStream::m_pkIstr` (Xbox PDB) +0x24C: the `NiBinaryStream*` read from.
const STREAM_INPUT: u32 = 0x24c;
/// `NiStream::m_usNiPropertyFlags` (Xbox PDB) +0x288.
const STREAM_PROPERTY_FLAGS: u32 = 0x288;
/// `NiBinaryStream::m_uiAbsoluteCurrentPos` (Xbox PDB) +4.
const BINARY_STREAM_POSITION: u32 = 0x4;
/// `NiBinaryStream::m_pfnRead` (Xbox PDB) +8.
const BINARY_STREAM_READ: u32 = 0x8;
/// The first file version that no longer stores the property flags here.
const FLAGS_IN_SUBCLASS_VERSION: u32 = 0x0a00_0102;
/// `NiProperty::ms_RTTI` (the class's `NiRTTI` record).
const NI_PROPERTY_RTTI: u32 = 0x011f_4420;
/// `NiGetViewerString` (`00a7d330`) and the viewer-string array's grow (`0096ad30`) and set-at
/// (`0096ae90`).
const STRINGS_GROW: u32 = 0x0096_ad30;

// Typed from 00a5d7f0
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_c080,
        object_net::load_binary(e, this.cast(), stream)
    );
    if e.mem.u32(stream.addr().wrapping_add(STREAM_FILE_VERSION)) >= FLAGS_IN_SUBCLASS_VERSION {
        return;
    }
    let input = e.mem.u32(stream.addr().wrapping_add(STREAM_INPUT));
    let read = e.mem.u32(input.wrapping_add(BINARY_STREAM_READ));
    let flags = e.with_stack(8, |e, frame| {
        let buffer = frame.addr();
        let component_size = buffer + 4;
        e.mem.set_u32(buffer, stream.addr());
        e.mem.set_u32(component_size, 2);
        let got = e
            .call(read, &args![input, buffer, 2u32, component_size, 1u32])
            .u32();
        let position = input.wrapping_add(BINARY_STREAM_POSITION);
        let advanced = e.mem.u32(position).wrapping_add(got);
        e.mem.set_u32(position, advanced);
        e.mem.u16(buffer)
    });
    e.mem
        .set_u16(stream.addr().wrapping_add(STREAM_PROPERTY_FLAGS), flags);
}

// Typed from 00a5d850
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_ca80,
        object_net::get_viewer_strings(e, this.cast(), strings)
    );
    let class_name = e.global::<u32>(NI_PROPERTY_RTTI);
    let text = super::helpers::viewer_class_name(e, Ptr::new(class_name));
    let size = u32::from(e.mem.u16(strings.addr() + 0xa));
    if size >= u32::from(e.mem.u16(strings.addr() + 8)) {
        let step = u32::from(e.mem.u16(strings.addr() + 0xe));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_ad30,
            crate::ai::run_0096ad00::fn_0096ad30(
                e,
                crate::word_as(strings),
                crate::word_as(step + size)
            )
        );
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        engine_core::typed_call!(
            crate::process::FAMILY,
            0x0096_ae90,
            crate::process::array::set_element(
                e,
                crate::word_as(strings),
                crate::word_as(size),
                crate::word_as(slot)
            )
        );
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a5_d7f0, load_binary(Ptr, Ptr)),
        entry!(0x00a5_d850, get_viewer_strings(Ptr, Ptr)),
    ]
}
