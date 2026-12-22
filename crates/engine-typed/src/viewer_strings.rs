//! The inlined `Add` of a viewer-string array (`NiTPrimitiveArray<char*>`): when the 16-bit size
//! (+0xa) has reached the capacity (+8) the array grows to its step (+0xe) plus the size; then the
//! string is stored at the old size.

use engine_core::{typed_call, Engine};

/// The array's size, after growing it when it is full.
fn size_with_room(e: &mut Engine, strings: u32) -> u32 {
    let size = u32::from(e.mem.u16(strings.wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.wrapping_add(0xe)));
        typed_call!(
            crate::ai::FAMILY,
            0x0096_ad30,
            crate::ai::run_0096ad00::fn_0096ad30(
                e,
                crate::word_as(strings),
                crate::word_as(step.wrapping_add(size))
            )
        );
    }
    size
}

/// Stores the string in the stack word at `slot` as element `index`.
fn set_at(e: &mut Engine, strings: u32, index: u32, slot: u32) {
    typed_call!(
        crate::process::FAMILY,
        0x0096_ae90,
        crate::process::array::set_element(
            e,
            crate::word_as(strings),
            crate::word_as(index),
            crate::word_as(slot)
        )
    );
}

/// Appends `text`, through a stack word of its own.
pub(crate) fn push_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = size_with_room(e, strings);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        set_at(e, strings, size, slot.addr());
    });
}

/// Appends the string in the stack word at `slot`.
pub(crate) fn add_viewer_string(e: &mut Engine, strings: u32, slot: u32) {
    let size = size_with_room(e, strings);
    set_at(e, strings, size, slot);
}
