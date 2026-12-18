//! `NiBound` (`gamebryo-024`, 1 function): viewer-string formatting.

use super::helpers::format_float_viewer_string;
use engine_core::ptr::Ptr;
use engine_core::{entry, AbiFn, Engine};

const FORMAT_BOUND: u32 = 0x0109_df6c;
const BOUND_COMPONENTS: u32 = 4;
const BOUND_EXTRA_BYTES: u32 = 0x41;

// Typed from 00a7fb20
pub fn get_viewer_string(e: &mut Engine, this: Ptr, name: Ptr) -> Ptr {
    format_float_viewer_string(
        e,
        this,
        name,
        BOUND_COMPONENTS,
        BOUND_EXTRA_BYTES,
        FORMAT_BOUND,
    )
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x00a7_fb20, get_viewer_string(Ptr, Ptr) -> Ptr)]
}
