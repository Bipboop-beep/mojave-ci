//! `NiColor` and `NiColorA` (`gamebryo-024`, 6 functions):
//! binary streaming and viewer-string formatting.

use super::helpers::{format_float_viewer_string, stream_io_one};
use engine_core::ptr::Ptr;
use engine_core::{entry, AbiFn, Engine};

const FORMAT_COLOR: u32 = 0x0109_c344;
const FORMAT_COLOR_A: u32 = 0x0109_c360;
const COLOR_EXTRA_BYTES: u32 = 0x22;
const COLOR_A_EXTRA_BYTES: u32 = 0x24;

fn transfer_components(e: &mut Engine, this: Ptr, stream: Ptr, count: u32, write: bool) {
    e.with_stack(4, |e, size| {
        for word in 0..count {
            let buffer = this.addr().wrapping_add(4 * word);
            stream_io_one(e, stream, write, buffer, 4, size.addr(), 4);
        }
    });
}

// Typed from 00a59be0
pub fn color_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    transfer_components(e, this, stream, 3, false);
}

// Typed from 00a696c0
pub fn color_get_viewer_string(e: &mut Engine, this: Ptr, name: Ptr) -> Ptr {
    format_float_viewer_string(e, this, name, 3, COLOR_EXTRA_BYTES, FORMAT_COLOR)
}

// Typed from 00a69720
pub fn color_a_get_viewer_string(e: &mut Engine, this: Ptr, name: Ptr) -> Ptr {
    format_float_viewer_string(e, this, name, 4, COLOR_A_EXTRA_BYTES, FORMAT_COLOR_A)
}

// Typed from 00a69780
pub fn color_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    transfer_components(e, this, stream, 3, true);
}

// Typed from 00a69800
pub fn color_a_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    transfer_components(e, this, stream, 4, false);
}

// Typed from 00a698a0
pub fn color_a_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    transfer_components(e, this, stream, 4, true);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a5_9be0, color_load_binary(Ptr, Ptr)),
        entry!(0x00a6_96c0, color_get_viewer_string(Ptr, Ptr) -> Ptr),
        entry!(0x00a6_9720, color_a_get_viewer_string(Ptr, Ptr) -> Ptr),
        entry!(0x00a6_9780, color_save_binary(Ptr, Ptr)),
        entry!(0x00a6_9800, color_a_load_binary(Ptr, Ptr)),
        entry!(0x00a6_98a0, color_a_save_binary(Ptr, Ptr)),
    ]
}
