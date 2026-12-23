//! The counted-pointer steps the compiler put into their callers: an object's reference count at +4
//! (`NiPointer`) and a pooled string's at -8 (`NiFixedString`).

use engine_core::{args, Engine};

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// The empty string's handle, whose count never moves.
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
/// An object's `DeleteThis` slot.
const SLOT_DELETE_THIS: u32 = 4;

/// Counts a reference to `object` (`InterlockedIncrement` of the count at +4).
pub(crate) fn add_ref(e: &mut Engine, object: u32) {
    e.call(INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
}

/// Drops a reference to `object` (`InterlockedDecrement` of the count at +4); at zero the object's
/// `DeleteThis` (slot 4) runs.
pub(crate) fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, SLOT_DELETE_THIS, &args![]);
    }
}

/// `NiPointer::operator=` for the pointer at `slot`: when `new` differs, the old object is released,
/// `new` stored and then counted; null is neither released nor counted.
pub(crate) fn assign_pointer(e: &mut Engine, slot: u32, new: u32) {
    let old = e.mem.u32(slot);
    if old != new {
        if old != 0 {
            release(e, old);
        }
        e.mem.set_u32(slot, new);
        if new != 0 {
            add_ref(e, new);
        }
    }
}

/// The same from the pointer at `source`, read again after the release.
pub(crate) fn assign_pointer_from(e: &mut Engine, slot: u32, source: u32) {
    let old = e.mem.u32(slot);
    if old != e.mem.u32(source) {
        if old != 0 {
            release(e, old);
        }
        let new = e.mem.u32(source);
        e.mem.set_u32(slot, new);
        if new != 0 {
            add_ref(e, new);
        }
    }
}

/// Counts a reference to a pooled string (the count at `handle - 8`), unless it is the empty one.
pub(crate) fn fixed_string_add_ref(e: &mut Engine, handle: u32) {
    if handle != e.global::<u32>(EMPTY_FIXED_STRING) {
        e.call(INTERLOCKED_INCREMENT, &args![handle.wrapping_sub(8)]);
    }
}

/// Drops a reference to a pooled string (the count at `handle - 8`), unless it is the empty one.
pub(crate) fn fixed_string_release(e: &mut Engine, handle: u32) {
    if handle != e.global::<u32>(EMPTY_FIXED_STRING) {
        e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
    }
}

/// `NiFixedString::operator=` for the handle at `slot`: when `new` differs it is counted first, then
/// the old one is released and `new` stored.
pub(crate) fn assign_fixed_string(e: &mut Engine, slot: u32, new: u32) {
    let old = e.mem.u32(slot);
    if old != new {
        fixed_string_add_ref(e, new);
        let old = e.mem.u32(slot);
        fixed_string_release(e, old);
        e.mem.set_u32(slot, new);
    }
}
