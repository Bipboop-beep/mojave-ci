//! `BSAnimNoteListener`'s receiver array (`NiTPrimitiveArray<BSAnimNoteListener::BSAnimReceiverType *>`):
//! lookup, construction, insertion, element teardown, and deleting destructor.
//!
//! No float maths: all operations are integer and pointer manipulations on `NiTArray`.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::types::NiTArray;
use engine_core::{args, typed_call, Engine};

/// The memory manager singleton and its overridable `Allocate` / `Deallocate` methods.
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
/// `NiTArray::SetSize` (`00a90180`, `thiscall`, new capacity).
/// Vtables of `NiTArray` and `NiTPrimitiveArray` for `BSAnimReceiverType *`.
const RECEIVER_ARRAY_VTABLE: u32 = 0x0109_76ec;
const RECEIVER_PRIMITIVE_ARRAY_VTABLE: u32 = 0x0109_76f4;
/// Byte size of one `BSAnimReceiverType` record (two words).
const RECEIVER_RECORD_SIZE: u32 = 8;

// Typed from 00a413d0
/// Returns the last index in the receiver array whose two-word record equals `(first, second)`,
/// or `-1` when none matches.
pub fn find_receiver(e: &mut Engine, this: Ptr<NiTArray>, first: u32, second: u32) -> i32 {
    let size = u32::from(e.get(this, NiTArray::m_usSize));
    let mut found = -1i32;
    let base = e.get(this, NiTArray::m_pBase);
    for index in 0..size {
        let record = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
        if e.mem.u32(record) == first && e.mem.u32(record.wrapping_add(4)) == second {
            found = index as i32;
        }
    }
    found
}

// Typed from 00a41450
/// Pops and deallocates every receiver record from the end, resets the vtable to `NiTArray`, and
/// frees the backing storage.
pub fn destruct_receivers(e: &mut Engine, this: Ptr<NiTArray>) {
    let count = e.get(this, NiTArray::m_usSize);
    for _ in 0..count {
        let size = e.get(this, NiTArray::m_usSize);
        let element = if size == 0 {
            0
        } else {
            let base = e.get(this, NiTArray::m_pBase);
            let size = size - 1;
            e.set(this, NiTArray::m_usSize, size);
            let slot = base.wrapping_add(u32::from(size).wrapping_mul(4));
            let element = e.mem.u32(slot);
            e.mem.set_u32(slot, 0);
            if element != 0 {
                let used = e.get(this, NiTArray::m_usESize).wrapping_add(0xffff);
                e.set(this, NiTArray::m_usESize, used);
            }
            element
        };
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, element]);
    }
    let base = e.get(this, NiTArray::m_pBase);
    e.mem.set_u32(this.addr(), RECEIVER_ARRAY_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, Ptr::new(base))
    );
}

// Typed from 00a414c0
/// Deleting destructor of `NiTArray<BSAnimNoteListener::BSAnimReceiverType *>`: restores the
/// `NiTArray` vtable, frees storage, and when bit 0 of `flags` is set deallocates `this`.
pub fn array_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiTArray>,
    flags: u32,
) -> Ptr<NiTArray> {
    let base = e.get(this, NiTArray::m_pBase);
    e.mem.set_u32(this.addr(), RECEIVER_ARRAY_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, Ptr::new(base))
    );
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00a414f0
/// Constructs an empty `NiTPrimitiveArray<BSAnimNoteListener::BSAnimReceiverType *>` with a grow
/// step of 1 and returns `this`.
pub fn construct_receivers(e: &mut Engine, this: Ptr<NiTArray>) -> Ptr<NiTArray> {
    e.set(this, NiTArray::m_usGrowBy, 1);
    e.set(this, NiTArray::m_usMaxSize, 0);
    e.set(this, NiTArray::m_usSize, 0);
    e.set(this, NiTArray::m_usESize, 0);
    e.set(this, NiTArray::m_pBase, 0);
    e.mem.set_u32(this.addr(), RECEIVER_PRIMITIVE_ARRAY_VTABLE);
    this
}

// Typed from 00a41520
/// Appends a newly allocated two-word record `(first, second)` when no equal record exists,
/// growing the array when full; returns false on all paths.
pub fn add_receiver(e: &mut Engine, this: Ptr<NiTArray>, first: u32, second: u32) -> bool {
    if typed_call!(FAMILY, 0x00a4_13d0, find_receiver(e, this, first, second)) != -1 {
        return false;
    }
    let block = e
        .call(
            MEMORY_ALLOCATE,
            &args![MEMORY_MANAGER, RECEIVER_RECORD_SIZE],
        )
        .u32();
    let record = if block != 0 {
        e.mem.set_u32(block, first);
        e.mem.set_u32(block.wrapping_add(4), second);
        block
    } else {
        0
    };
    let size = e.get(this, NiTArray::m_usSize);
    if size >= e.get(this, NiTArray::m_usMaxSize) {
        let capacity = u32::from(e.get(this, NiTArray::m_usGrowBy)) + u32::from(size);
        engine_core::typed_call!(
            crate::nimain::FAMILY,
            0x00a9_0180,
            crate::nimain::old_screen_space::element_array_set_size(
                e,
                crate::word_as(this),
                crate::word_as(capacity)
            )
        );
    }
    e.with_stack(4, |e, element| {
        e.mem.set_u32(element.addr(), record);
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3aa0,
            crate::scene::frame::texture_array_set_at(e, this.cast(), u32::from(size), element)
        );
    });
    false
}
