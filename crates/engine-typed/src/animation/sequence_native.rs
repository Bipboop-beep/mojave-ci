//! `NiSequence`: the controller sequence object's binary load, its controllers array's
//! assignment, the add of a named controller, the stream link, the constructor and the
//! destructors.
//!
//! Fields as the code reads them (Xbox PDB, the same offsets on PC): the name (+8), the names
//! array (+0xc, `NiTArray`), the controllers array (+0x1c, `NiTArray`), the text keys (+0x2c)
//! and their link reference (+0x30). An `NiTArray` holds its elements at +4, its capacity at
//! +8, its size at +0xa, its count of non-null elements at +0xc and its growth step at +0xe.
//!
//! **Floats.** Nothing here computes with floats: the 4-byte time and the link ids the binary
//! load reads go into memory as the stream writes them, word for word.

use super::{frustum_fov, path_controller, FAMILY};
use crate::image;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

image! {
    /// `NiSequence` (Xbox PDB), 0x34 bytes: an `NiObject` with the name, the two arrays
    /// (`NiTPrimitiveArray<char *>` at +0xc, `NiTObjectArray<NiPointer<NiInterpController>>` at
    /// +0x1c: vtable, elements, capacity, size, non-null count and growth step each) and the
    /// text keys.
    pub struct NiSequence / NiSequenceImage: 0x34 {
        0x00 m_vtable: u32,
        0x04 m_uiRefCount: u32,
        0x08 m_pcName: u32,
        0x0C m_kObjectName_vtable: u32,
        0x10 m_kObjectName_elements: u32,
        0x14 m_kObjectName_capacity: u16,
        0x16 m_kObjectName_size: u16,
        0x18 m_kObjectName_held: u16,
        0x1A m_kObjectName_grow_by: u16,
        0x1C m_kCtrl_vtable: u32,
        0x20 m_kCtrl_elements: u32,
        0x24 m_kCtrl_capacity: u16,
        0x26 m_kCtrl_size: u16,
        0x28 m_kCtrl_held: u16,
        0x2A m_kCtrl_grow_by: u16,
        0x2C m_spTextKeys: u32,
        0x30 m_uiTextKeyReference: u32,
    }
}

/// The `NiTArray` offsets: elements, capacity, size, non-null count and growth step.
const ARRAY_BASE: u32 = 0x04;
const ARRAY_CAPACITY: u32 = 0x08;
const ARRAY_SIZE: u32 = 0x0a;
const ARRAY_HELD: u32 = 0x0c;
const ARRAY_GROW_BY: u32 = 0x0e;
/// The two arrays inside the sequence.
const NAMES: u32 = 0x0c;
const CONTROLLERS: u32 = 0x1c;

/// `NiSequence`'s vtable, the vtables its constructor gives the two arrays (`01021024`,
/// `010984e4`) and its destructor (`0102102c`, `0109844c`).
const NI_SEQUENCE_VTABLE: u32 = 0x0109_8454;
const NAMES_VTABLE: u32 = 0x0102_1024;
const CONTROLLERS_VTABLE: u32 = 0x0109_84e4;
const NAMES_BASE_VTABLE: u32 = 0x0102_102c;
const CONTROLLERS_BASE_VTABLE: u32 = 0x0109_844c;
/// The function-local `static` null `NiPointer` the controllers' `SetAt` compares with
/// (`011f3f40`), its guard word (bit 0, `011f3f44`), its `atexit` destructor (`00fdae10`)
/// and `_atexit` (`00ec658f`, `cdecl`).
const NULL_POINTER: u32 = 0x011f_3f40;
const NULL_POINTER_GUARD: u32 = 0x011f_3f44;
const NULL_POINTER_DESTRUCTOR: u32 = 0x00fd_ae10;
const ATEXIT: u32 = 0x00ec_658f;
/// `InterlockedIncrement` and `InterlockedDecrement` (import slots).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const STRCPY_S: u32 = 0x00ec_65a6;
/// The sized delete (`00aa1460`, `cdecl`, (block, size)).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
/// `NiObject`'s constructor (`00a5d3a0`), destructor body (`00a5d3d0`) and `LoadBinary`
/// (`00a5d610`, the stream); the base `LinkObject` `00a89af0` (the stream).
const OBJECT_LINK_OBJECT: u32 = 0x00a8_9af0;
/// `NiStream`'s input `NiBinaryStream` (+0x24c): its position (+4) and read function (+8).
const STREAM_INPUT: u32 = 0x24c;
const STREAM_POSITION: u32 = 0x04;
const STREAM_READ: u32 = 0x08;
/// The names array's `SetSize` (`0096ad30`) and `SetAt` (`0096ae90`, (index, address of the
/// element)); the controllers array's `SetSize` (`00a47770`), its element getter (`00a47540`,
/// `thiscall`, (address of the result pointer, index); answers the element's address) and
/// its `delete[]` of the pointers (`00a47600`, `cdecl`).
const NAMES_SET_SIZE: u32 = 0x0096_ad30;
const NAMES_SET_AT: u32 = 0x0096_ae90;
const CONTROLLERS_SET_SIZE: u32 = 0x00a4_7770;
/// `DeleteThis`, the virtual slot a released object's last reference calls.
const SLOT_DELETE_THIS: u32 = 0x04;
/// `NiSequenceStreamHelper` vtable and size.
const SEQUENCE_STREAM_HELPER_VTABLE: u32 = 0x0109_83bc;
const SEQUENCE_STREAM_HELPER_SIZE: u32 = 0x18;
/// `NiRTTI` records checked during `NiSequence` stream-helper conversion and lookup.
const SEQUENCE_STREAM_HELPER_RTTI: u32 = 0x011f_3f38;
const TEXT_KEY_EXTRA_DATA_RTTI: u32 = 0x011f_3f28;
const STRING_EXTRA_DATA_RTTI: u32 = 0x011f_4a38;
const TRANSFORM_CONTROLLER_RTTI: u32 = 0x011f_36ec;
const SEQUENCE_RTTI: u32 = 0x011f_3f48;
/// First NIF file version that stores `NiSequence` directly instead of `NiSequenceStreamHelper`.
const SEQUENCE_VERSION: u32 = 0x0401_0003;
const SEQUENCE_SIZE: u32 = 0x34;
const STREAM_FILE_VERSION: u32 = 0xd8;
const STREAM_TOP_OBJECTS: u32 = 0x220;
const STREAM_TOP_COUNT: u32 = 0x228;

/// The low 16 bits of a word (a count the exe stores as a `u16`).
#[allow(clippy::cast_possible_truncation)]
#[inline(always)]
fn low_half(word: u32) -> u16 {
    word as u16
}

/// Releases a counted object (count at +4; `DeleteThis`, slot +4, at zero).
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, SLOT_DELETE_THIS, &args![]);
    }
}

/// The inlined `strlen`.
fn string_length(e: &Engine, text: u32) -> u32 {
    let mut length = 0u32;
    while e.mem.u8(text.wrapping_add(length)) != 0 {
        length = length.wrapping_add(1);
    }
    length
}

/// The 16-bit non-null count of an array, changed by `delta` (wrapping).
fn count_held(e: &mut Engine, array: u32, delta: u16) {
    let held = e.mem.u16(array.wrapping_add(ARRAY_HELD));
    e.mem
        .set_u16(array.wrapping_add(ARRAY_HELD), held.wrapping_add(delta));
}

/// One 4-byte read from the stream's input (`NiStream::m_pkIstr` +0x24C, `m_pfnRead` +0x8):
/// the component size word at `size_word` set to 4, the bytes read added to the position.
fn read_word(e: &mut Engine, stream: u32, destination: u32, size_word: u32) {
    let input = e.mem.u32(stream.wrapping_add(STREAM_INPUT));
    let read = e.mem.u32(input.wrapping_add(STREAM_READ));
    e.mem.set_u32(size_word, 4);
    let done = e
        .call(read, &args![input, destination, 4u32, size_word, 1u32])
        .u32();
    let position = e.mem.u32(input.wrapping_add(STREAM_POSITION));
    e.mem.set_u32(
        input.wrapping_add(STREAM_POSITION),
        position.wrapping_add(done),
    );
}

// Typed from 00a47470
/// The controllers array's `SetAt` (unnamed in the map; `NiTArray<NiPointer<..>>`,
/// `thiscall`, (index, address of the pointer), `RET 8`): on first use the function's
/// `static` null pointer is made (guard bit, null, its destructor given to `_atexit`). An
/// index at or past the size makes the size index + 1 and counts a non-null pointer; below
/// the size the non-null count follows the replacement. Then the element is assigned as a
/// counted pointer (the old one released, the new one counted, nothing when they are the
/// same).
pub fn fn_00a47470(e: &mut Engine, this: u32, index: u32, value: u32) {
    if e.mem.u8(NULL_POINTER_GUARD) & 1 == 0 {
        let guard = e.mem.u32(NULL_POINTER_GUARD);
        e.mem.set_u32(NULL_POINTER_GUARD, guard | 1);
        e.mem.set_u32(NULL_POINTER, 0);
        e.call(ATEXIT, &args![NULL_POINTER_DESTRUCTOR]);
    }
    let offset = index.wrapping_mul(4);
    if index >= u32::from(e.mem.u16(this.wrapping_add(ARRAY_SIZE))) {
        e.mem.set_u16(
            this.wrapping_add(ARRAY_SIZE),
            low_half(index.wrapping_add(1)),
        );
        if e.mem.u32(value) != e.mem.u32(NULL_POINTER) {
            count_held(e, this, 1);
        }
    } else {
        let null = e.mem.u32(NULL_POINTER);
        let array = e.mem.u32(this.wrapping_add(ARRAY_BASE));
        let current = e.mem.u32(array.wrapping_add(offset));
        if e.mem.u32(value) != null {
            if current == null {
                count_held(e, this, 1);
            }
        } else if current != null {
            count_held(e, this, 0xffff);
        }
    }
    let element = e
        .mem
        .u32(this.wrapping_add(ARRAY_BASE))
        .wrapping_add(offset);
    let old = e.mem.u32(element);
    if old == e.mem.u32(value) {
        return;
    }
    if old != 0 {
        release(e, old);
    }
    let new = e.mem.u32(value);
    e.mem.set_u32(element, new);
    if new != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![new.wrapping_add(4)]);
    }
}

// Typed from 00a47660
/// `NiSequence::LoadBinary` (Xbox PDB; `thiscall`, the stream): `NiObject::LoadBinary`, the
/// name (`NiStream::LoadCString`, the pointer cleared first), the text-key reference (4
/// bytes), the text keys' link ID (`00a645b0`), the object count (4 bytes, into a local),
/// the names array sized to it (`0096ad30`), then for each object its name (`LoadCString`
/// into the stream argument's own stack slot, cleared first) stored by the inlined `SetAt`
/// and its controller's link ID read. The component size word of the reads is the stream
/// argument's slot.
pub fn ni_sequence_load_binary(e: &mut Engine, this: Ptr<NiSequence>, stream: u32) {
    let t = this.addr();
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d610, crate::nimain::object::load_binary(e, crate::word_as(this), crate::word_as(stream)); registers this, stream);
    e.set(this, NiSequence::m_pcName, 0);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_4ce0,
        crate::nimain::stream::load_c_string(e, Ptr::new(stream), Ptr::new(t.wrapping_add(8)))
    );
    e.with_stack(8, |e, slots| {
        let local = slots.addr();
        let argument = local.wrapping_add(4);
        read_word(e, stream, t.wrapping_add(0x30), argument);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_45b0,
            crate::nimain::stream::read_link_id(e, Ptr::new(stream))
        );
        read_word(e, stream, local, argument);
        let names = t.wrapping_add(NAMES);
        let count = e.mem.u32(local);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_ad30,
            crate::ai::run_0096ad00::fn_0096ad30(e, crate::word_as(names), crate::word_as(count))
        );
        let mut index = 0u32;
        while index < e.mem.u32(local) {
            e.mem.set_u32(argument, 0);
            typed_call!(
                crate::nimain::FAMILY,
                0x00a6_4ce0,
                crate::nimain::stream::load_c_string(e, Ptr::new(stream), Ptr::new(argument))
            );
            let name = e.mem.u32(argument);
            let offset = index.wrapping_mul(4);
            if index >= u32::from(e.mem.u16(names.wrapping_add(ARRAY_SIZE))) {
                e.mem.set_u16(
                    names.wrapping_add(ARRAY_SIZE),
                    low_half(index.wrapping_add(1)),
                );
                if name != 0 {
                    count_held(e, names, 1);
                }
            } else {
                let current = e.mem.u32(
                    e.mem
                        .u32(names.wrapping_add(ARRAY_BASE))
                        .wrapping_add(offset),
                );
                if name != 0 {
                    if current == 0 {
                        count_held(e, names, 1);
                    }
                } else if current != 0 {
                    count_held(e, names, 0xffff);
                }
            }
            let array = e.mem.u32(names.wrapping_add(ARRAY_BASE));
            e.mem.set_u32(array.wrapping_add(offset), name);
            typed_call!(
                crate::nimain::FAMILY,
                0x00a6_45b0,
                crate::nimain::stream::read_link_id(e, Ptr::new(stream))
            );
            index = index.wrapping_add(1);
        }
    });
}

// Typed from 00a478f0
/// `NiSequence`'s destructor body (unnamed in the map; `thiscall`): the vtable, the name
/// freed; for each controller slot (up to the controllers' size) the element fetched
/// (`00a47540`, into a local pointer that starts holding `this`) is released and cleared and
/// the local released, and the matching object name taken out of its array (cleared, the
/// non-null count and, for the last one, the size lowered) and freed; then the text keys
/// released, the controllers array's base (vtable `0109844c`, `delete[]` `00a47600`) and the
/// names array's (vtable `0102102c`, pointers freed), and the `NiObject` destructor body (a
/// tail jump; its `EAX` is answered).
pub fn fn_00a478f0(e: &mut Engine, this: Ptr<NiSequence>) -> u32 {
    let t = this.addr();
    let name = e.get(this, NiSequence::m_pcName);
    e.mem.set_u32(t, NI_SEQUENCE_VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(name))
    );
    e.with_stack(4, |e, local| {
        let local = local.addr();
        e.mem.set_u32(local, t);
        let mut index = 0u32;
        while index < u32::from(e.mem.u16(t.wrapping_add(CONTROLLERS + ARRAY_SIZE))) {
            let element = typed_call!(
                FAMILY,
                0x00a4_7540,
                controllers_remove_at(
                    e,
                    Ptr::new(t.wrapping_add(CONTROLLERS)),
                    Ptr::new(local),
                    index
                )
            )
            .addr();
            let object = e.mem.u32(element);
            if object != 0 {
                release(e, object);
                e.mem.set_u32(element, 0);
            }
            let held = e.mem.u32(local);
            if held != 0 {
                release(e, held);
            }
            let name = if index < u32::from(e.mem.u16(t.wrapping_add(NAMES + ARRAY_SIZE))) {
                let at = e
                    .mem
                    .u32(t.wrapping_add(NAMES + ARRAY_BASE))
                    .wrapping_add(index.wrapping_mul(4));
                let name = e.mem.u32(at);
                e.mem.set_u32(at, 0);
                if name != 0 {
                    count_held(e, t.wrapping_add(NAMES), 0xffff);
                }
                let last = e
                    .mem
                    .u16(t.wrapping_add(NAMES + ARRAY_SIZE))
                    .wrapping_sub(1);
                if index == u32::from(last) {
                    e.mem.set_u16(t.wrapping_add(NAMES + ARRAY_SIZE), last);
                }
                name
            } else {
                0
            };
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00aa_10f0,
                crate::dispatch::object_callbacks::release(e, crate::word_as(name))
            );
            index = index.wrapping_add(1);
        }
    });
    let text_keys = e.get(this, NiSequence::m_spTextKeys);
    if text_keys != 0 {
        release(e, text_keys);
    }
    let controllers = e.mem.u32(t.wrapping_add(CONTROLLERS + ARRAY_BASE));
    e.mem
        .set_u32(t.wrapping_add(CONTROLLERS), CONTROLLERS_BASE_VTABLE);
    typed_call!(
        FAMILY,
        0x00a4_7600,
        controllers_delete_storage(e, Ptr::new(controllers))
    );
    let names = e.mem.u32(t.wrapping_add(NAMES + ARRAY_BASE));
    e.mem.set_u32(t.wrapping_add(NAMES), NAMES_BASE_VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(names))
    );
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3d0, crate::nimain::object::destruct(e, crate::word_as(this)); registers this).u32()
}

// Typed from 00a47a20
/// Unnamed in the map (`thiscall`, (name, controller), `RET 8`; by its body the sequence's
/// add): at the names array's size, a copy of `name` (`00aa1070` of its length + 1,
/// `strcpy_s`) is appended to the names (grown by the step when full, `SetAt` with the
/// address of the name argument's own stack slot, which holds the copy) and `controller`
/// (counted while held in that slot) to the controllers (grown when full, `fn_00a47470`).
/// Answers the index.
pub fn fn_00a47a20(e: &mut Engine, this: Ptr<NiSequence>, name: u32, controller: u32) -> u32 {
    let t = this.addr();
    let index = u32::from(e.mem.u16(t.wrapping_add(NAMES + ARRAY_SIZE)));
    let size = string_length(e, name).wrapping_add(1);
    let copy = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(size))
    ))
    .u32();
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, copy);
        e.call(STRCPY_S, &args![copy, size, name]);
        let names = t.wrapping_add(NAMES);
        if index >= u32::from(e.mem.u16(t.wrapping_add(NAMES + ARRAY_CAPACITY))) {
            let step = u32::from(e.mem.u16(names.wrapping_add(ARRAY_GROW_BY)));
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_ad30,
                crate::ai::run_0096ad00::fn_0096ad30(
                    e,
                    crate::word_as(names),
                    crate::word_as(step + index)
                )
            );
        }
        e.call(NAMES_SET_AT, &args![names, index, slot]);
        e.mem.set_u32(slot, controller);
        if controller != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![controller.wrapping_add(4)]);
        }
        let controllers = t.wrapping_add(CONTROLLERS);
        if index >= u32::from(e.mem.u16(t.wrapping_add(CONTROLLERS + ARRAY_CAPACITY))) {
            let step = u32::from(e.mem.u16(controllers.wrapping_add(ARRAY_GROW_BY)));
            e.call(CONTROLLERS_SET_SIZE, &args![controllers, step + index]);
        }
        e.call(0x00a4_7470, &args![controllers, index, slot]);
        if controller != 0 {
            release(e, controller);
        }
    });
    index
}

// Typed from 00a47ae0
/// `NiSequence::LinkObject` (Xbox PDB; `thiscall`, the stream): the base `LinkObject`
/// (`00a89af0`), the text keys from the stream's next linked object (counted assignment),
/// the controllers array sized to the names' size (`00a47770`), and each controller from
/// the next linked object stored by `fn_00a47470` (counted while held in a local that
/// starts holding `this`).
pub fn ni_sequence_link_object(e: &mut Engine, this: Ptr<NiSequence>, stream: u32) {
    let t = this.addr();
    e.call(OBJECT_LINK_OBJECT, &args![this, stream]);
    let keys = typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3430,
        crate::nimain::stream::get_object_from_link_id(e, Ptr::new(stream))
    );
    let old = e.get(this, NiSequence::m_spTextKeys);
    if old != keys {
        if old != 0 {
            release(e, old);
        }
        e.set(this, NiSequence::m_spTextKeys, keys);
        if keys != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![keys.wrapping_add(4)]);
        }
    }
    let count = u32::from(e.mem.u16(t.wrapping_add(NAMES + ARRAY_SIZE)));
    e.call(
        CONTROLLERS_SET_SIZE,
        &args![t.wrapping_add(CONTROLLERS), count],
    );
    e.with_stack(4, |e, local| {
        let local = local.addr();
        e.mem.set_u32(local, t);
        for index in 0..count {
            let controller = typed_call!(
                crate::nimain::FAMILY,
                0x00a6_3430,
                crate::nimain::stream::get_object_from_link_id(e, Ptr::new(stream))
            );
            e.mem.set_u32(local, controller);
            if controller != 0 {
                e.call(INTERLOCKED_INCREMENT, &args![controller.wrapping_add(4)]);
            }
            e.call(
                0x00a4_7470,
                &args![t.wrapping_add(CONTROLLERS), index, local],
            );
            if controller != 0 {
                release(e, controller);
            }
        }
    });
}

// Typed from 00a47ba0
/// The controllers array base's scalar deleting destructor (unnamed in the map; `thiscall`,
/// the flags): the vtable `0109844c`, the pointers' `delete[]` (`00a47600`), and with bit 0
/// of `flags` the block given back to the memory manager. Answers `this`.
pub fn fn_00a47ba0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let pointers = e.mem.u32(this.addr().wrapping_add(ARRAY_BASE));
    e.mem.set_u32(this.addr(), CONTROLLERS_BASE_VTABLE);
    typed_call!(
        FAMILY,
        0x00a4_7600,
        controllers_delete_storage(e, Ptr::new(pointers))
    );
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00a47bd0
/// `NiSequence`'s constructor (unnamed in the map; `thiscall`, (name, array size, step),
/// `RET 0xC`): `NiObject`'s constructor, the vtable, both arrays empty with step 1 and
/// their vtables, no text keys; the name copied (`00aa1070` of its length + 1, `strcpy_s`)
/// or null; both arrays sized (`0096ad30`, `00a47770`) with the step's low 16 bits as
/// their step; the text keys released and cleared when present; the text-key reference 0.
/// Answers `this`.
pub fn fn_00a47bd0(
    e: &mut Engine,
    this: Ptr<NiSequence>,
    name: u32,
    size: u32,
    step: u32,
) -> Ptr<NiSequence> {
    let t = this.addr();
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3a0, crate::nimain::object::construct(e, crate::word_as(this)); registers this);
    e.mem.set_u32(t, NI_SEQUENCE_VTABLE);
    for (array, vtable) in [
        (t.wrapping_add(NAMES), NAMES_VTABLE),
        (t.wrapping_add(CONTROLLERS), CONTROLLERS_VTABLE),
    ] {
        e.mem.set_u16(array.wrapping_add(ARRAY_CAPACITY), 0);
        e.mem.set_u16(array.wrapping_add(ARRAY_HELD), 0);
        e.mem.set_u16(array.wrapping_add(ARRAY_GROW_BY), 1);
        e.mem.set_u32(array, vtable);
        e.mem.set_u16(array.wrapping_add(ARRAY_SIZE), 0);
        e.mem.set_u32(array.wrapping_add(ARRAY_BASE), 0);
    }
    e.set(this, NiSequence::m_spTextKeys, 0);
    if name != 0 {
        let length = string_length(e, name).wrapping_add(1);
        let copy = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00aa_1070,
            crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(length))
        ))
        .u32();
        e.set(this, NiSequence::m_pcName, copy);
        e.call(STRCPY_S, &args![copy, length, name]);
    } else {
        e.set(this, NiSequence::m_pcName, 0);
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_ad30,
        crate::ai::run_0096ad00::fn_0096ad30(
            e,
            crate::word_as(t.wrapping_add(NAMES)),
            crate::word_as(size)
        )
    );
    e.mem
        .set_u16(t.wrapping_add(NAMES + ARRAY_GROW_BY), low_half(step));
    e.call(
        CONTROLLERS_SET_SIZE,
        &args![t.wrapping_add(CONTROLLERS), size],
    );
    e.mem
        .set_u16(t.wrapping_add(CONTROLLERS + ARRAY_GROW_BY), low_half(step));
    let keys = e.get(this, NiSequence::m_spTextKeys);
    if keys != 0 {
        release(e, keys);
        e.set(this, NiSequence::m_spTextKeys, 0);
    }
    e.set(this, NiSequence::m_uiTextKeyReference, 0);
    this
}

// Typed from 00a47cc0
/// `NiSequence::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor body at
/// `00a478f0`, then the sized delete (`00aa1460`, `(this, size)`) of 0x34 bytes when bit 0
/// of `flags` is set. Answers `this`.
pub fn ni_sequence_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x00a4_78f0, &args![this]);
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), 0x34u32)
        );
    }
    this
}

fn release_and_clear(e: &mut Engine, slot: u32) {
    let object = e.mem.u32(slot);
    if object != 0 {
        release(e, object);
        e.mem.set_u32(slot, 0);
    }
}

// Typed from 00a47380
/// `NiSequenceStreamHelper::CreateObject`: allocates 0x18 bytes, runs `NiObjectNET::NiObjectNET`,
/// installs the vtable, and returns the object (or null on allocation failure).
pub fn stream_helper_create(e: &mut Engine) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, SEQUENCE_STREAM_HELPER_SIZE)
    );
    if object == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_c200,
        crate::nimain::object_net::construct(e, Ptr::new(object))
    );
    e.mem.set_u32(object, SEQUENCE_STREAM_HELPER_VTABLE);
    Ptr::new(object)
}

// Typed from 00a473b0
/// `NiSequenceStreamHelper::_scalar_deleting_destructor_`: runs `NiObjectNET`'s destructor body
/// and frees 0x18 bytes when flag bit 0 is set.
pub fn stream_helper_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_c240,
        crate::nimain::object_net::destruct(e, this.cast())
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), SEQUENCE_STREAM_HELPER_SIZE)
        );
    }
    this
}

// Typed from 00a473d0
/// `NiSequence::SetName`: frees and clears the C string at `+8`, then allocates and copies `text`
/// when non-null.
pub fn set_name(e: &mut Engine, this: Ptr, text: u32) {
    let slot = this.addr().wrapping_add(8);
    let old = e.mem.u32(slot);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, Ptr::new(old))
    );
    e.mem.set_u32(slot, 0);
    if text == 0 {
        return;
    }
    let size = string_length(e, text).wrapping_add(1);
    let copy = typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, size)
    )
    .addr();
    e.mem.set_u32(slot, copy);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_65a6,
        crate::crt::string_b::strcpy_s(e, Ptr::new(copy), size, Ptr::new(text))
    );
}

// Typed from 00a47420
/// `NiSequence::SetTextKeys`: smart-pointer store into `m_spTextKeys` (`+0x2c`).
pub fn set_text_keys(e: &mut Engine, this: Ptr, object: u32) {
    path_controller::assign_counted(e, this.addr().wrapping_add(0x2c), object);
}

// Typed from 00a47540
/// `NiTArray<NiPointer<...>>::RemoveAt`: removes element `index`, updating `m_usESize` and
/// `m_usSize`, and writes the returned `NiPointer` into `result`.
pub fn controllers_remove_at(e: &mut Engine, this: Ptr, result: Ptr, index: u32) -> Ptr {
    let base = this.addr();
    let size = u32::from(e.mem.u16(base.wrapping_add(ARRAY_SIZE)));
    if index >= size {
        e.mem.set_u32(result.addr(), 0);
        return result;
    }
    let offset = index.wrapping_mul(4);
    let element = e.mem.u32(
        e.mem
            .u32(base.wrapping_add(ARRAY_BASE))
            .wrapping_add(offset),
    );
    if element != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![element.wrapping_add(4)]);
    }
    let slot = e
        .mem
        .u32(base.wrapping_add(ARRAY_BASE))
        .wrapping_add(offset);
    let old = e.mem.u32(slot);
    if old != 0 {
        release(e, old);
        e.mem.set_u32(slot, 0);
    }
    if element != 0 {
        count_held(e, base, 0xffff);
    }
    let last = e.mem.u16(base.wrapping_add(ARRAY_SIZE)).wrapping_sub(1);
    if index == u32::from(last) {
        e.mem.set_u16(base.wrapping_add(ARRAY_SIZE), last);
    }
    e.mem.set_u32(result.addr(), element);
    if element != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![element.wrapping_add(4)]);
        release(e, element);
    }
    result
}

// Typed from 00a47600
/// Vector-deleting storage free for an `NiPointer` array: releases each non-null pointer in
/// reverse order using the prepended count word, then deallocates the block via `MemoryManager`.
pub fn controllers_delete_storage(e: &mut Engine, elements: Ptr) {
    if elements.is_null() {
        return;
    }
    let count = e.mem.u32(elements.addr().wrapping_sub(4));
    let mut cursor = elements.addr().wrapping_add(count.wrapping_mul(4));
    let mut remaining = count.wrapping_sub(1) as i32;
    while remaining >= 0 {
        cursor = cursor.wrapping_sub(4);
        let object = e.mem.u32(cursor);
        if object != 0 {
            release(e, object);
        }
        remaining = remaining.wrapping_sub(1);
    }
    e.call(
        MEMORY_DEALLOCATE,
        &args![MEMORY_MANAGER, elements.addr().wrapping_sub(4)],
    );
}

// Typed from 00a47ce0
/// Builds an `NiSequence` from an old NIF stream's `NiSequenceStreamHelper` top object.
pub fn create_from_stream_helper(e: &mut Engine, stream: Ptr, index: u32, name: u32) -> Ptr {
    let s = stream.addr();
    if e.mem.u32(s.wrapping_add(STREAM_FILE_VERSION)) >= SEQUENCE_VERSION
        || index >= e.mem.u32(s.wrapping_add(STREAM_TOP_COUNT))
    {
        return Ptr::NULL;
    }
    let top = e.mem.u32(
        e.mem
            .u32(s.wrapping_add(STREAM_TOP_OBJECTS))
            .wrapping_add(index.wrapping_mul(4)),
    );
    if top == 0 {
        return Ptr::NULL;
    }
    let helper = typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3290,
        crate::dispatch::scene::cast(e, Ptr::new(top), SEQUENCE_STREAM_HELPER_RTTI)
    )
    .addr();
    if helper == 0 {
        return Ptr::NULL;
    }
    let name = if name == 0 {
        e.mem.u32(helper.wrapping_add(8))
    } else {
        name
    };
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, SEQUENCE_SIZE)
    );
    let sequence = if object != 0 {
        typed_call!(
            FAMILY,
            0x00a4_7bd0,
            fn_00a47bd0(e, Ptr::<NiSequence>::new(object), name, 0xcu32, 0xcu32)
        )
        .addr()
    } else {
        0
    };
    e.mem.set_u32(sequence.wrapping_add(0x30), 0);
    let entry = |e: &Engine, i: u32| {
        let entries = e.mem.u32(helper.wrapping_add(0x10));
        e.mem.u32(entries.wrapping_add((i & 0xffff) * 4))
    };
    let mut i = 0u32;
    while i < u32::from(e.mem.u16(helper.wrapping_add(0x14))) {
        let extra = entry(e, i);
        if extra != 0 {
            let keys = typed_call!(
                crate::dispatch::FAMILY,
                0x0065_3290,
                crate::dispatch::scene::cast(e, Ptr::new(extra), TEXT_KEY_EXTRA_DATA_RTTI)
            )
            .addr();
            if keys != 0 {
                typed_call!(
                    FAMILY,
                    0x00a4_7420,
                    set_text_keys(e, Ptr::new(sequence), keys)
                );
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a5_bf50,
                    crate::nimain::object_net::remove_extra_data_at_checked(
                        e,
                        Ptr::new(helper),
                        low_half(i)
                    )
                );
                break;
            }
        }
        i += 1;
    }
    let mut controller = e.mem.u32(helper.wrapping_add(0xc));
    if controller != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![controller.wrapping_add(4)]);
    }
    let mut j = 0u32;
    while j < u32::from(e.mem.u16(helper.wrapping_add(0x14))) {
        let extra = entry(e, j);
        let text = if extra != 0 && frustum_fov::is_kind_of(e, extra, STRING_EXTRA_DATA_RTTI) {
            extra
        } else {
            0
        };
        let transform = if controller != 0
            && frustum_fov::is_kind_of(e, controller, TRANSFORM_CONTROLLER_RTTI)
        {
            controller
        } else {
            0
        };
        let text_name = e.mem.u32(text.wrapping_add(0xc));
        typed_call!(
            FAMILY,
            0x00a4_7a20,
            fn_00a47a20(e, Ptr::<NiSequence>::new(sequence), text_name, transform)
        );
        let next = e.mem.u32(controller.wrapping_add(0x30));
        if next != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![next.wrapping_add(4)]);
        }
        release_and_clear(e, controller.wrapping_add(0x30));
        if controller != next {
            release(e, controller);
            controller = next;
            if next != 0 {
                e.call(INTERLOCKED_INCREMENT, &args![next.wrapping_add(4)]);
                release(e, next);
            }
        } else if next != 0 {
            release(e, next);
        }
        j += 1;
    }
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_bfa0,
        crate::nimain::object_net::remove_all_extra_data(e, Ptr::new(helper))
    );
    if controller != 0 {
        release(e, controller);
    }
    Ptr::new(sequence)
}

// Typed from 00a47f20
/// `NiSequence::CreateObject`: allocates 0x34 bytes and constructs an `NiSequence(0, 12, 12)`.
pub fn create_object(e: &mut Engine) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, SEQUENCE_SIZE)
    );
    if object == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        FAMILY,
        0x00a4_7bd0,
        fn_00a47bd0(e, Ptr::<NiSequence>::new(object), 0u32, 0xcu32, 0xcu32)
    )
    .cast()
}

// Typed from 00a47f40
/// Extracts or converts the `NiSequence` at `index` from a loaded `NiStream` into `result`.
pub fn create_from_stream(e: &mut Engine, stream: Ptr, index: u32, result: Ptr, name: u32) {
    let s = stream.addr();
    e.with_stack(4, |e, local| {
        let held_at = local.addr();
        e.mem.set_u32(held_at, 0);
        let held = if e.mem.u32(s.wrapping_add(STREAM_FILE_VERSION)) < SEQUENCE_VERSION {
            let sequence = typed_call!(
                FAMILY,
                0x00a4_7ce0,
                create_from_stream_helper(e, stream, index, name)
            )
            .addr();
            if sequence != 0 {
                e.mem.set_u32(held_at, sequence);
                e.call(INTERLOCKED_INCREMENT, &args![sequence.wrapping_add(4)]);
            }
            sequence
        } else {
            if index >= e.mem.u32(s.wrapping_add(STREAM_TOP_COUNT)) {
                release_and_clear(e, result.addr());
                return;
            }
            let top = e.mem.u32(
                e.mem
                    .u32(s.wrapping_add(STREAM_TOP_OBJECTS))
                    .wrapping_add(index.wrapping_mul(4)),
            );
            let sequence = if top == 0 {
                0
            } else {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0065_3290,
                    crate::dispatch::scene::cast(e, Ptr::new(top), SEQUENCE_RTTI)
                )
                .addr()
            };
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a5_f860,
                crate::dispatch::methods::interlocked_decrement_initialize(
                    e,
                    Ptr::new(held_at),
                    Ptr::new(sequence)
                )
            );
            e.mem.u32(held_at)
        };
        if held == 0 {
            release_and_clear(e, result.addr());
            return;
        }
        if name != 0 {
            typed_call!(FAMILY, 0x00a4_73d0, set_name(e, Ptr::new(held), name));
        }
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_63d0,
            crate::havok::bodies::ref_assign(e, result, Ptr::new(held_at))
        );
        release(e, held);
    });
}

// Typed from 00a48070
/// Loads a NIF file into a stack-local `NiStream` and extracts its `index`-th `NiSequence` into
/// `result` (the /GS stack cookie is omitted, matching the translation).
pub fn create_from_file(e: &mut Engine, file_name: u32, index: u32, result: Ptr, name: u32) {
    e.with_stack(0x5c4, |e, stream| {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_6150,
            crate::nimain::stream::construct(e, stream.cast())
        );
        if typed_call!(
            crate::nimain::FAMILY,
            0x00a6_3be0,
            crate::nimain::stream::load_from_file(e, stream.cast(), Ptr::new(file_name))
        ) != 0
        {
            typed_call!(
                FAMILY,
                0x00a4_7f40,
                create_from_stream(e, stream, index, result, name)
            );
        } else {
            release_and_clear(e, result.addr());
        }
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_5300,
            crate::nimain::stream::destruct(e, stream.cast())
        );
    });
}
