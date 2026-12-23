//! `NiTextureTransform::UpdateMatrix` (`00bc5c20`).

use engine_core::ptr::Ptr;
use engine_core::{entry, typed_call, AbiFn, Engine};

/// `NiTextureTransform` field offsets.
const FIELD_MATRIX_DIRTY: u32 = 0x1c;
const FIELD_MATRIX: u32 = 0x20;

// Typed from 00bc5c20
/// Rebuilds the texture matrix via `00a88cd0` when the dirty flag is nonzero, then returns `&m_kMatrix`.
pub fn update_matrix(e: &mut Engine, this: Ptr) -> Ptr {
    if e.mem.u8(this.addr().wrapping_add(FIELD_MATRIX_DIRTY)) != 0 {
        typed_call!(
            crate::geometry::FAMILY,
            0x00a8_8cd0,
            crate::geometry::nimain_transform::matrix_update(e, this)
        );
    }
    Ptr::new(this.addr().wrapping_add(FIELD_MATRIX))
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x00bc_5c20, update_matrix(Ptr) -> Ptr)]
}
