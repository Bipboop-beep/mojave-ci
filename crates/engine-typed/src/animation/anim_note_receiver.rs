//! `BSAnimNoteReceiver` (Xbox PDB): the object that keeps pairs of animation-note type and
//! callback and calls the callbacks of a note's type. Its destructor and deleting destructors, the
//! array's destruction, the add of a pair (only when it is not there yet), the pair's construction,
//! the search for it and the update that runs the callbacks.
//!
//! Fields as the code reads them (Xbox PDB, the same offsets on PC): the vtable (+0), the reference
//! (+4), the array of `BSAnimNoteReceiverType*` (+8) - its data at +4 and 16-bit count at +0xa -
//! and an 8-byte pair: the type (+0) and the callback (+4).
//!
//! **Native.** The exe's order of work. The array element and a note's type are the leaf family's;
//! `operator new` and `operator delete` the C runtime's; the array's size the scene family's. The
//! array's other operations and the interface's destructor stay by address.

use super::FAMILY;
use crate::crt;
use crate::draw_f;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The receiver's vtable, the array at +8, the reference at +4, and the pair's size.
const RECEIVER_VTABLE: u32 = 0x0101_fc74;
const CALL_TYPES: u32 = 0x8;
const OBJ_REFR: u32 = 0x4;
const PAIR_SIZE: u32 = 8;
/// `IBSAnimNoteReceiver`'s destructor (`004b0530`).

fn at(this: u32, offset: u32) -> u32 {
    this.wrapping_add(offset)
}

// Typed from 004b0480
/// `BSAnimNoteReceiver`'s destructor (`thiscall`): its vtable stored, then each entry of the array
/// taken off the end and freed (as many as the count was at the start), the array destroyed and
/// the `IBSAnimNoteReceiver` base.
pub fn destructor(e: &mut Engine, this: u32) {
    let array = at(this, CALL_TYPES);
    e.mem.set_u32(this, RECEIVER_VTABLE);
    let count = u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0065_8930,
        crate::dispatch::scene::array_size(e, crate::word_as(array))
    ));
    for _ in 0..count {
        let entry = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_07e0,
            crate::forms::file_records::ni_t_array_get_m_us_size(e, crate::word_as(array))
        );
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, Ptr::new(entry))
        );
    }
    typed_call!(FAMILY, 0x004b_05b0, destroy_array(e, Ptr::new(array)));
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_0530,
        crate::scene::unplaced_a_004::vtable_destructor_4b0530(e, crate::word_as(this))
    );
}

// Typed from 004b0550
/// `IBSAnimNoteReceiver::scalar deleting destructor` (`thiscall(this, flags)`): the base
/// destructor (`004b0530`), then `operator delete` when bit 0 of `flags` is set. Returns `this`.
pub fn interface_scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_0530,
        crate::scene::unplaced_a_004::vtable_destructor_4b0530(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, Ptr::new(this))
        );
    }
    this
}

// Typed from 004b0580
/// `BSAnimNoteReceiver::scalar deleting destructor` (`thiscall(this, flags)`): the destructor,
/// then `operator delete` when bit 0 of `flags` is set. Returns `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x004b_0480, destructor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, Ptr::new(this))
        );
    }
    this
}

// Typed from 004b05b0
/// Destroys the array (`004b07b0` on it).
pub fn destroy_array(e: &mut Engine, array: Ptr) {
    typed_call!(
        crate::forms::FAMILY,
        0x004b_07b0,
        crate::forms::lifecycle::destruct_7(e, crate::word_as(array))
    );
}

// Typed from 004b0680
/// Constructs a pair of words: `first` at +0, `second` at +4. Returns `this`.
pub fn construct_type(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    e.mem.set_u32(this.addr(), first);
    e.mem.set_u32(this.addr().wrapping_add(4), second);
    this
}

// Typed from 004b06b0
/// The index of the last array entry with this type and callback, or 0xffffffff when there is
/// none (every entry is checked).
pub fn find_type(e: &mut Engine, this: u32, kind: u32, callback: u32) -> u32 {
    let array = at(this, CALL_TYPES);
    let mut found = u32::MAX;
    let mut index = 0u32;
    while index
        < u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0065_8930,
            crate::dispatch::scene::array_size(e, crate::word_as(array))
        ))
    {
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, array, index)
        );
        let entry = e.mem.u32(slot);
        if e.mem.u32(entry) == kind {
            let slot = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, array, index)
            );
            let entry = e.mem.u32(slot);
            if e.mem.u32(entry.wrapping_add(4)) == callback {
                found = index;
            }
        }
        index += 1;
    }
    found
}

// Typed from 004b05d0
/// Adds a receiver for note type `kind` with `callback` unless the same pair is already there: a
/// new 8-byte entry (null if the allocation fails, else built by [`construct_type`]) appended to
/// the array through a stack word holding it. Returns 0 (a `bool` the function never sets).
pub fn add_type(e: &mut Engine, this: u32, kind: u32, callback: u32) -> bool {
    if typed_call!(FAMILY, 0x004b_06b0, find_type(e, this, kind, callback)) == u32::MAX {
        let block = typed_call!(
            crt::FAMILY,
            0x0040_1000,
            crt::crt_a::operator_new(e, PAIR_SIZE)
        )
        .addr();
        let entry = if block == 0 {
            0
        } else {
            typed_call!(
                FAMILY,
                0x004b_0680,
                construct_type(e, Ptr::new(block), kind, callback)
            )
            .addr()
        };
        e.with_stack(4, |e, value| {
            e.mem.set_u32(value.addr(), entry);
            typed_call!(
                crate::ai::FAMILY,
                0x0096_a610,
                crate::ai::playercharacter_p4::fn_0096a610(
                    e,
                    crate::word_as(at(this, CALL_TYPES)),
                    value.addr()
                )
            );
        });
    }
    false
}

// Typed from 004b0730
/// `BSAnimNoteReceiver::Update` (`thiscall(this, note)`): for every array entry whose type is
/// the note's, calls its callback (cdecl) with the reference and the note.
pub fn update(e: &mut Engine, this: u32, note: u32) {
    let array = at(this, CALL_TYPES);
    let mut index = 0u32;
    while index
        < u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0065_8930,
            crate::dispatch::scene::array_size(e, crate::word_as(array))
        ))
    {
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, array, index)
        );
        let entry = e.mem.u32(slot);
        let kind = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, note));
        if e.mem.u32(entry) == kind {
            let reference = e.mem.u32(at(this, OBJ_REFR));
            let slot = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, array, index)
            );
            let entry = e.mem.u32(slot);
            let callback = e.mem.u32(entry.wrapping_add(4));
            e.call(callback, &args![reference, note]);
        }
        index += 1;
    }
}
