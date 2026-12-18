//! `NiFrustum::GetViewerString` (the `NiFrustum` constructors live in `culling::camera`).

use super::helpers::{ni_alloc, NI_SPRINTF};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_load32;
use engine_core::{args, entry, AbiFn, Engine};

/// `NiFrustum` field offsets, format string and allocation margin.
const FIELD_LEFT: u32 = 0x00;
const FIELD_RIGHT: u32 = 0x04;
const FIELD_TOP: u32 = 0x08;
const FIELD_BOTTOM: u32 = 0x0c;
const FIELD_NEAR: u32 = 0x10;
const FIELD_FAR: u32 = 0x14;
const FIELD_ORTHO: u32 = 0x18;
const FORMAT_FRUSTUM: u32 = 0x0109_cd10;
const VIEWER_STRING_EXTRA_BYTES: u32 = 0x50;

// Typed from 00a71bc0
pub fn get_viewer_string(e: &mut Engine, this: Ptr, name: Ptr) -> Ptr {
    let size = u32::try_from(e.mem.cstr(name.addr()).len())
        .unwrap_or(u32::MAX)
        .wrapping_add(VIEWER_STRING_EXTRA_BYTES);
    let buffer = ni_alloc(e, size);
    let base = this.addr();
    let plane = |e: &Engine, offset: u32| x87_load32(e.mem.u32(base + offset));
    let (near, far) = (plane(e, FIELD_NEAR), plane(e, FIELD_FAR));
    let (left, right) = (plane(e, FIELD_LEFT), plane(e, FIELD_RIGHT));
    let (top, bottom) = (plane(e, FIELD_TOP), plane(e, FIELD_BOTTOM));
    let ortho = u32::from(e.mem.u8(base + FIELD_ORTHO));
    e.call(
        NI_SPRINTF,
        &args![
            buffer,
            size,
            FORMAT_FRUSTUM,
            name,
            near,
            far,
            left,
            right,
            top,
            bottom,
            ortho
        ],
    );
    Ptr::new(buffer)
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x00a7_1bc0, get_viewer_string(Ptr, Ptr) -> Ptr)]
}
