//! Shared helpers for the `nimain` family: reference counting, pooled string handles,
//! Gamebryo allocators, viewer-string appends and 4-byte binary stream transfers.

use super::particle_meshes_data::release;
use super::particles_data::append_viewer_string;
use super::persistent_src_texture_renderer_data::stream_transfer;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// Import slots for reference counting and critical sections (`stdcall`, one word).
pub(super) const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
pub(super) const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
pub(super) const INITIALIZE_CRITICAL_SECTION: u32 = 0x00fd_f054;
pub(super) const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
pub(super) const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
pub(super) const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

/// Global `NiRefObject::ms_uiObjects` count and `NiRefObject` vtable.
pub(super) const REF_OBJECT_COUNT: u32 = 0x011f_4400;
pub(super) const NI_REF_OBJECT_VTABLE: u32 = 0x0101_dce4;
/// The handle of the empty `NiFixedString` (not reference-counted).
pub(super) const EMPTY_FIXED_STRING: u32 = 0x0109_b220;

/// Viewer-string builder for a class name (`NiGetViewerString`, `cdecl`: class name).
pub(super) const VIEWER_STRING_NAME: u32 = 0x00a7_d330;

/// `InterlockedIncrement` of a counted object's reference count at +4.
pub(super) fn add_ref(e: &mut Engine, object: u32) {
    e.call(INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
}

/// The handle of the empty `NiFixedString`.
pub(super) fn empty_fixed_string(e: &Engine) -> u32 {
    e.global::<u32>(EMPTY_FIXED_STRING)
}

/// Increments a pooled `NiFixedString` handle's count (8 bytes before the characters) unless empty.
pub(super) fn name_add_ref(e: &mut Engine, handle: u32) {
    if handle != empty_fixed_string(e) {
        e.call(INTERLOCKED_INCREMENT, &args![handle.wrapping_sub(8)]);
    }
}

/// Decrements a pooled `NiFixedString` handle's count (8 bytes before the characters) unless empty.
pub(super) fn name_release(e: &mut Engine, handle: u32) {
    if handle != empty_fixed_string(e) {
        e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
    }
}

/// Releases the non-null object at `object` (`InterlockedDecrement` at +4, `DeleteThis` at zero).
pub(super) fn release_ref(e: &mut Engine, object: u32) {
    release(e, object);
}

/// Allocates `bytes` through the Ni allocator (`00aa1070`).
pub(super) fn ni_alloc(e: &mut Engine, bytes: u32) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, bytes)
    )
    .addr()
}

/// Frees `block` through the Ni allocator (`00aa10f0`).
pub(super) fn ni_free(e: &mut Engine, block: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, Ptr::new(block))
    );
}

/// Allocates `bytes` through `operator new` (`00aa13e0`).
pub(super) fn ni_new(e: &mut Engine, bytes: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, bytes)
    )
}

/// Frees `block` of `size` bytes through sized `operator delete` (`00aa1460`).
pub(super) fn ni_sized_delete(e: &mut Engine, block: u32, size: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_1460,
        crate::crt::ni_file::free_sized(e, block, size)
    );
}

/// Appends one viewer-string pointer `text` to the `NiTArray<char *>` at `strings`.
pub(super) fn append_viewer_text(e: &mut Engine, strings: Ptr, text: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        append_viewer_string(e, strings, slot.addr());
    });
}

/// Reads one 4-byte word from `stream`'s input (`NiStream +0x24c`) into `destination`, setting
/// the byte-count local at `count_slot` to 4.
pub(super) fn read_u32_stream(e: &mut Engine, stream: Ptr, destination: u32, count_slot: u32) {
    stream_transfer(e, stream, false, destination, 4, count_slot, 4);
}

/// Writes one 4-byte word from `source` to `stream`'s output (`NiStream +0x250`), setting the
/// byte-count local at `count_slot` to 4.
pub(super) fn write_u32_stream(e: &mut Engine, stream: Ptr, source: u32, count_slot: u32) {
    stream_transfer(e, stream, true, source, 4, count_slot, 4);
}
