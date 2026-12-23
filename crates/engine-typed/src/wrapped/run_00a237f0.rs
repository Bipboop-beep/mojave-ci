use engine_core::prelude::*;

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `Controls` (engine map), PC layout. Only the fields these functions
    /// use are declared; the size is a lower bound covering the last binding
    /// byte this unit writes (`+0x1c03`), not the object's real size.
    pub struct Controls: 0x1c08 {
        /// Flag word: bit 0 is set while joysticks are enumerated, bit 3
        /// while the mouse is in the exclusive cooperative mode.
        0x04 flags: u32,
        /// DirectInput-shaped interface pointer (see the module note).
        0x08 direct_input: Ptr,
        /// Keyboard device pointer.
        0x2c keyboard_device: Ptr,
        /// Mouse device pointer.
        0x30 mouse_device: Ptr,
        /// The first joystick's hat (`rgdwPOV[0]` of its 0x50-byte state),
        /// `-1` when centred.
        0x54 first_hat: i32,
        /// Number of joystick devices found.
        0x18f4 joystick_count: i32,
        /// Mouse state word 0 (x movement).
        0x1b24 mouse_x: i32,
        /// Mouse state word 1 (y movement).
        0x1b28 mouse_y: i32,
        /// Mouse state word 2 (wheel).
        0x1b2c mouse_wheel: i32,
        /// Non-zero when the first two mouse buttons are swapped.
        0x1b4c mouse_buttons_swapped: u32,
        /// Control slot being rebound (`fn_00a251e0`).
        0x1b8c rebinding_slot: i32,
        /// Written by `fn_00a251e0` (1 while no key was caught).
        0x1b90 nothing_caught: u8,
        /// Written by `fn_00a251e0` (1 once a key was caught).
        0x1b91 something_caught: u8,
        /// Control flags word (bit 3 is toggled by `fn_00a24660`).
        0x1b92 control_flags: u16,
    }
}

// Typed from 00a239e0
/// The mouse's movement on one axis: 1 across, 2 down, 3 the wheel.
pub fn fn_00a239e0(e: &mut Engine, this: Ptr<Controls>, axis: i32) -> i32 {
    match axis {
        1 => e.get(this, Controls::mouse_x),
        2 => e.get(this, Controls::mouse_y),
        3 => e.get(this, Controls::mouse_wheel),
        _ => 0,
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x00a2_39e0, fn_00a239e0(Ptr<Controls>, i32) -> i32)]
}
