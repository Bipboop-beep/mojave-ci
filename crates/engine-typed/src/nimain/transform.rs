//! `NiTransform`: inequality comparison and binary stream load (`00a86c30`, `00a86c80`;
//! `MakeIdentity` lives in `dispatch::math`).

use super::helpers::stream_io_stack;
use super::matrix3;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiTransform` field offsets (`m_Rotate` +0x00, `m_Translate` +0x24, `m_fScale` +0x30).
const FIELD_TRANSLATE: u32 = 0x24;
const FIELD_SCALE: u32 = 0x30;
const FLOAT_BYTES: u32 = 4;

/// Unconverted `NiPoint3::LoadBinary` (`thiscall(point, stream)`).
const POINT_LOAD_BINARY: u32 = 0x00a5_9be0;

// Typed from 00a86c30
/// `NiTransform::operator!=`: compares rotation, translation and scale (NaN scales count as unequal).
pub fn not_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let rotation_equal = typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_9ae0,
        crate::cell_refs::reference_updates::ni_matrix3_operator_eq(e, this, other)
    );
    if rotation_equal {
        let translation_differs = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9090,
            crate::cell_refs::operations::multi_bound_marker_data_differs(
                e,
                Ptr::new(this.addr().wrapping_add(FIELD_TRANSLATE)),
                Ptr::new(other.addr().wrapping_add(FIELD_TRANSLATE)),
            )
        );
        if !translation_differs {
            let mine = e.mem.f32(this.addr().wrapping_add(FIELD_SCALE));
            let theirs = e.mem.f32(other.addr().wrapping_add(FIELD_SCALE));
            if theirs == mine {
                return false;
            }
        }
    }
    true
}

// Typed from 00a86c80
/// `NiTransform::LoadBinary`: loads rotation, translation and the 4-byte scale from the stream.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_9a30,
        matrix3::load_binary(e, this, stream)
    );
    e.call(
        POINT_LOAD_BINARY,
        &args![base.wrapping_add(FIELD_TRANSLATE), stream],
    );
    stream_io_stack(
        e,
        stream,
        false,
        base.wrapping_add(FIELD_SCALE),
        FLOAT_BYTES,
    );
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a8_6c30, not_equal(Ptr, Ptr) -> bool),
        entry!(0x00a8_6c80, load_binary(Ptr, Ptr)),
    ]
}
