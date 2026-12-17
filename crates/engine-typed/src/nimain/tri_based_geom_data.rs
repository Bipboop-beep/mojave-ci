//! `NiTriBasedGeomData`: constructor, equality, RTTI, deleting destructor, binary streaming
//! and viewer strings (`00a8a970`..`00a8aab0`).

use super::geometry_data;
use super::helpers::{
    append_slot_viewer_text, ni_sized_delete, stream_io_stack, VIEWER_STRING_NAME,
    VIEWER_STRING_SHORT,
};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiTriBasedGeomData` vtable, RTTI, object size, field offset and label.
const TRI_BASED_GEOM_DATA_VTABLE: u32 = 0x0109_f2f4;
const TRI_BASED_GEOM_DATA_RTTI: u32 = 0x011f_5b90;
const TRI_BASED_GEOM_DATA_SIZE: u32 = 0x44;
const FIELD_TRIANGLES: u32 = 0x40;
const TRIANGLE_COUNT_BYTES: u32 = 2;
const TEXT_TRIANGLES: u32 = 0x0109_f3a8;

/// Reads (`write == false`) or writes (`write == true`) the 2-byte `m_usTriangles` field.
fn transfer_triangle_count(e: &mut Engine, this: Ptr, stream: Ptr, write: bool) {
    stream_io_stack(
        e,
        stream,
        write,
        this.addr().wrapping_add(FIELD_TRIANGLES),
        TRIANGLE_COUNT_BYTES,
    );
}

// Typed from 00a8a970
/// `NiTriBasedGeomData::NiTriBasedGeomData`: constructs `NiGeometryData`, zeroes `m_usTriangles`, installs vtable.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00a6_7c00,
        geometry_data::construct(e, this)
    );
    e.mem.set_u16(this.addr().wrapping_add(FIELD_TRIANGLES), 0);
    e.mem.set_u32(this.addr(), TRI_BASED_GEOM_DATA_VTABLE);
    this
}

// Typed from 00a8a9c0
/// `NiTriBasedGeomData::IsEqual`: requires `NiGeometryData::IsEqual` and identical `m_usTriangles`.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let base_equal = typed_call!(
        super::FAMILY,
        0x00a6_7840,
        geometry_data::is_equal(e, this, other)
    );
    if !base_equal {
        return false;
    }
    e.mem.u16(this.addr().wrapping_add(FIELD_TRIANGLES))
        == e.mem.u16(other.addr().wrapping_add(FIELD_TRIANGLES))
}

// Typed from 00a8a9f0
/// `NiTriBasedGeomData::GetRTTI`.
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(TRI_BASED_GEOM_DATA_RTTI)
}

// Typed from 00a8aa00
/// `NiTriBasedGeomData` scalar deleting destructor: runs `NiGeometryData` destructor and frees 0x44 bytes if bit 0 is set.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), TRI_BASED_GEOM_DATA_VTABLE);
    typed_call!(
        crate::geometry::FAMILY,
        0x00a6_7c70,
        crate::geometry::lifecycle::destruct(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), TRI_BASED_GEOM_DATA_SIZE);
    }
    this
}

// Typed from 00a8aa30
/// `NiTriBasedGeomData::LoadBinary`: loads base `NiGeometryData` and the 16-bit triangle count.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::geometry::FAMILY,
        0x00a6_7ea0,
        crate::geometry::lifecycle::load_binary(e, this, stream)
    );
    transfer_triangle_count(e, this, stream, false);
}

// Typed from 00a8aa70
/// `NiTriBasedGeomData::SaveBinary`: saves base `NiGeometryData` and the 16-bit triangle count.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::geometry::FAMILY,
        0x00a6_8520,
        crate::geometry::lifecycle::save_binary(e, this, stream)
    );
    transfer_triangle_count(e, this, stream, true);
}

// Typed from 00a8aab0
/// `NiTriBasedGeomData::GetViewerStrings`: appends base strings, class name and `m_usTriangles`.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a6_88b0,
        geometry_data::get_viewer_strings(e, this, strings)
    );
    e.with_stack(4, |e, slot| {
        let class_name = e.global::<u32>(TRI_BASED_GEOM_DATA_RTTI);
        let text = e.call(VIEWER_STRING_NAME, &args![class_name]).u32();
        append_slot_viewer_text(e, strings, slot.addr(), text);
        let triangles = u32::from(e.mem.u16(this.addr().wrapping_add(FIELD_TRIANGLES)));
        let text = e
            .call(VIEWER_STRING_SHORT, &args![TEXT_TRIANGLES, triangles])
            .u32();
        append_slot_viewer_text(e, strings, slot.addr(), text);
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a8_a970, construct(Ptr) -> Ptr),
        entry!(0x00a8_a9c0, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a8_a9f0, get_rtti() -> Ptr),
        entry!(0x00a8_aa00, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a8_aa30, load_binary(Ptr, Ptr)),
        entry!(0x00a8_aa70, save_binary(Ptr, Ptr)),
        entry!(0x00a8_aab0, get_viewer_strings(Ptr, Ptr)),
    ]
}
