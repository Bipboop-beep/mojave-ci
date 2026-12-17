//! `NiObject`: constructor, destructor, deleting destructor, cloning, streaming, equality,
//! deep copy, viewer strings and `NiTMapBase<..., NiObject*, bool>::SetAt`.

use super::helpers::{
    add_ref, ni_free, ni_sized_delete, read_u32_stream, release_ref, INTERLOCKED_DECREMENT,
    INTERLOCKED_INCREMENT, NI_REF_OBJECT_VTABLE, REF_OBJECT_COUNT, VIEWER_STRING_NAME,
};
use super::layout::{NiObject, NiTPointerMap};
use super::particles_data::append_viewer_string;
use crate::geometry::low_byte;
use crate::shader::layout::NiTArray;
use engine_core::ptr::{Layout, Ptr};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiObject` vtable (`0109b4f4`) and `NiObject::ms_RTTI` (`011f4418`).
const NI_OBJECT_VTABLE: u32 = 0x0109_b4f4;
const NI_OBJECT_RTTI: u32 = 0x011f_4418;

/// `NiObject` vtable slots (Xbox PDB).
const GET_RTTI_SLOT: u32 = 0x08;
const CREATE_CLONE_SLOT: u32 = 0x48;
const PROCESS_CLONE_SLOT: u32 = 0x68;
const SET_GROUP_SLOT: u32 = 0x84;
/// `NiStream::RegisterSaveObject` slot.
const STREAM_REGISTER_SLOT: u32 = 0x24;

/// `NiTMapBase` vtable slots and `NiTMapItem` field offsets.
const MAP_KEY_TO_HASH_INDEX_SLOT: u32 = 0x04;
const MAP_IS_KEYS_EQUAL_SLOT: u32 = 0x08;
const MAP_SET_VALUE_SLOT: u32 = 0x0c;
const MAP_NEW_ITEM_SLOT: u32 = 0x14;
const ITEM_NEXT: u32 = 0x0;
const ITEM_KEY: u32 = 0x4;
const ITEM_VALUE: u32 = 0x8;

/// `NiTPointerMap<NiObject*, NiObject*>::GetAt` (`00a53c30`).
const CLONE_MAP_GET_AT: u32 = 0x00a5_3c30;

/// `NiCloningProcess` size and map offsets, and default hash bucket count.
const CLONING_PROCESS_SIZE: u32 = 0x10;
const CLONE_MAP: u32 = 0x0;
const PROCESS_MAP: u32 = 0x4;
const CLONE_MAP_BUCKETS: u32 = 0x101;

/// `NiStream` size, field offsets, version bounds for group id, and methods.
const NI_STREAM_SIZE: u32 = 0x5c4;
const STREAM_FILE_VERSION: u32 = 0xd8;
const STREAM_TOP_OBJECTS: u32 = 0x220;
const GROUP_ID_FIRST_VERSION: u32 = 0x0500_0006;
const GROUP_ID_END_VERSION: u32 = 0x0a01_0072;
const STREAM_CONSTRUCT: u32 = 0x00a6_6150;
const STREAM_INSERT_OBJECT: u32 = 0x00a6_6370;
const STREAM_SAVE_TO_BUFFER: u32 = 0x00a6_35e0;
const STREAM_LOAD_FROM_BUFFER: u32 = 0x00a6_32f0;
const STREAM_DESTRUCT: u32 = 0x00a6_5300;
const STREAM_GET_GROUP_FROM_ID: u32 = 0x00a6_34e0;

/// Viewer-string builders and labels `"this"` / `"m_uiRefCount"`.
const VIEWER_STRING_POINTER: u32 = 0x00a7_d5a0;
const VIEWER_STRING_UNSIGNED: u32 = 0x00a7_d510;
const TEXT_THIS: u32 = 0x0104_08ec;
const TEXT_REF_COUNT: u32 = 0x0109_b580;

// Typed from 00a5d3a0
pub fn construct(e: &mut Engine, this: Ptr<NiObject>) -> Ptr<NiObject> {
    e.set(this, NiObject::m_vtable, NI_REF_OBJECT_VTABLE);
    e.set(this, NiObject::m_uiRefCount, 0);
    e.call(INTERLOCKED_INCREMENT, &args![REF_OBJECT_COUNT]);
    e.set(this, NiObject::m_vtable, NI_OBJECT_VTABLE);
    this
}

// Typed from 00a5d3d0
pub fn destruct(e: &mut Engine, this: Ptr<NiObject>) {
    e.set(this, NiObject::m_vtable, NI_REF_OBJECT_VTABLE);
    e.call(INTERLOCKED_DECREMENT, &args![REF_OBJECT_COUNT]);
}

// Typed from 00a5d2c0
pub fn clone_with_process(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let clone = e
        .vcall(this.addr(), CREATE_CLONE_SLOT, &args![cloning])
        .u32();
    e.vcall(this.addr(), PROCESS_CLONE_SLOT, &args![cloning]);
    Ptr::new(clone)
}

// Typed from 00a5d2f0
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    e.vcall(stream.addr(), STREAM_REGISTER_SLOT, &args![this])
        .bool()
}

// Typed from 00a5d310
pub fn get_streamable_rtti(e: &mut Engine, this: Ptr) -> Ptr {
    e.vcall(this.addr(), GET_RTTI_SLOT, &args![]).ptr()
}

// Typed from 00a5d320
pub fn pointer_map_set_at(e: &mut Engine, this: Ptr<NiTPointerMap>, key: u32, value: u32) {
    let map = this.addr();
    let index = e.vcall(map, MAP_KEY_TO_HASH_INDEX_SLOT, &args![key]).u32();
    let table = e.get(this, NiTPointerMap::m_ppkHashTable);
    let mut item = e.mem.u32(table.wrapping_add(index.wrapping_mul(4)));
    while item != 0 {
        let item_key = e.mem.u32(item.wrapping_add(ITEM_KEY));
        if e.vcall(map, MAP_IS_KEYS_EQUAL_SLOT, &args![key, item_key])
            .bool()
        {
            e.mem.set_u8(item.wrapping_add(ITEM_VALUE), low_byte(value));
            return;
        }
        item = e.mem.u32(item.wrapping_add(ITEM_NEXT));
    }
    let item = e.vcall(map, MAP_NEW_ITEM_SLOT, &args![]).u32();
    e.vcall(map, MAP_SET_VALUE_SLOT, &args![item, key, value]);
    let table = e.get(this, NiTPointerMap::m_ppkHashTable);
    let head = e.mem.u32(table.wrapping_add(index.wrapping_mul(4)));
    e.mem.set_u32(item.wrapping_add(ITEM_NEXT), head);
    let table = e.get(this, NiTPointerMap::m_ppkHashTable);
    e.mem
        .set_u32(table.wrapping_add(index.wrapping_mul(4)), item);
    let count = e.get(this, NiTPointerMap::m_uiCount);
    e.set(this, NiTPointerMap::m_uiCount, count.wrapping_add(1));
}

// Typed from 00a5d3f0
pub fn find_or_create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let clone_map = e.mem.u32(cloning.addr().wrapping_add(CLONE_MAP));
    let found = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), cloning.addr());
        let found = e
            .call(CLONE_MAP_GET_AT, &args![clone_map, this, slot])
            .bool();
        found.then(|| e.mem.u32(slot.addr()))
    });
    match found {
        Some(clone) => Ptr::new(clone),
        None => e
            .vcall(this.addr(), CREATE_CLONE_SLOT, &args![cloning])
            .ptr(),
    }
}

// Typed from 00a5d430
pub fn process_clone(e: &mut Engine, this: Ptr, cloning: Ptr) {
    let process_map = e.mem.u32(cloning.addr().wrapping_add(PROCESS_MAP));
    typed_call!(
        super::FAMILY,
        0x00a5_d320,
        pointer_map_set_at(e, Ptr::new(process_map), this.addr(), 1)
    );
}

// Typed from 00a5d450
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning: Ptr) {
    let clone_map = e.mem.u32(cloning.addr().wrapping_add(CLONE_MAP));
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b5_7ea0,
        crate::dispatch::object_callbacks::set_at_initialize_slot(
            e,
            Ptr::new(clone_map),
            this.addr(),
            clone.addr()
        )
    );
}

// Typed from 00a5d510
pub fn create_deep_copy(e: &mut Engine, this: Ptr, result: Ptr) {
    e.with_stack(8 + NI_STREAM_SIZE, |e, frame| {
        let buffer = frame.addr();
        let size = buffer + 4;
        let stream = buffer + 8;
        e.call(STREAM_CONSTRUCT, &args![stream]);
        e.call(STREAM_INSERT_OBJECT, &args![stream, this]);
        e.mem.set_u32(buffer, 0);
        e.mem.set_u32(size, 0);
        e.call(STREAM_SAVE_TO_BUFFER, &args![stream, buffer, size]);
        let data = e.mem.u32(buffer);
        let length = e.mem.u32(size);
        e.call(STREAM_LOAD_FROM_BUFFER, &args![stream, data, length]);
        let top_objects = e.mem.u32(stream + STREAM_TOP_OBJECTS);
        let object = e.mem.u32(top_objects);
        if object != 0 {
            add_ref(e, object);
        }
        let data = e.mem.u32(buffer);
        ni_free(e, data);
        let old = e.mem.u32(result.addr());
        if old != object {
            if old != 0 {
                release_ref(e, old);
            }
            e.mem.set_u32(result.addr(), object);
            if object != 0 {
                add_ref(e, object);
            }
        }
        if object != 0 {
            release_ref(e, object);
        }
        e.call(STREAM_DESTRUCT, &args![stream]);
    });
}

// Typed from 00a5d610
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let version = e.mem.u32(stream.addr().wrapping_add(STREAM_FILE_VERSION));
    if !(GROUP_ID_FIRST_VERSION..GROUP_ID_END_VERSION).contains(&version) {
        return;
    }
    let group_id = e.with_stack(8, |e, frame| {
        let id = frame.addr();
        let component_size = id + 4;
        read_u32_stream(e, stream, id, component_size);
        e.mem.u32(id)
    });
    let group = e
        .call(STREAM_GET_GROUP_FROM_ID, &args![stream, group_id])
        .u32();
    e.vcall(this.addr(), SET_GROUP_SLOT, &args![group]);
}

// Typed from 00a5d680
pub fn clone_default(e: &mut Engine, this: Ptr) -> Ptr {
    e.with_stack(CLONING_PROCESS_SIZE, |e, cloning| {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_d0c0,
            crate::cell_refs::methods::bipedanim_initialize(e, cloning, CLONE_MAP_BUCKETS)
        );
        let clone = e
            .vcall(this.addr(), CREATE_CLONE_SLOT, &args![cloning])
            .u32();
        e.vcall(this.addr(), PROCESS_CLONE_SLOT, &args![cloning]);
        for offset in [CLONE_MAP, PROCESS_MAP] {
            let map = e.mem.u32(cloning.addr() + offset);
            if map != 0 {
                e.vcall(map, 0, &args![1u32]);
            }
        }
        Ptr::new(clone)
    })
}

// Typed from 00a5d470
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if other.is_null() {
        return false;
    }
    let other_rtti = e.vcall(other.addr(), GET_RTTI_SLOT, &args![]).u32();
    let mut theirs = e.mem.u32(other_rtti);
    let own_rtti = e.vcall(this.addr(), GET_RTTI_SLOT, &args![]).u32();
    let mut ours = e.mem.u32(own_rtti);
    loop {
        let byte = e.mem.u8(ours);
        if byte != e.mem.u8(theirs) {
            return false;
        }
        if byte == 0 {
            return true;
        }
        ours = ours.wrapping_add(1);
        theirs = theirs.wrapping_add(1);
    }
}

// Typed from 00a5d4e0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), NI_REF_OBJECT_VTABLE);
    e.call(INTERLOCKED_DECREMENT, &args![REF_OBJECT_COUNT]);
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), NiObject::SIZE);
    }
    this
}

// Typed from 00a5d6e0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr<NiTArray>) {
    e.with_stack(4, |e, slot| {
        let name = e.mem.u32(NI_OBJECT_RTTI);
        let text = e.call(VIEWER_STRING_NAME, &args![name]).u32();
        e.mem.set_u32(slot.addr(), text);
        append_viewer_string(e, strings.cast(), slot.addr());
        let text = e.call(VIEWER_STRING_POINTER, &args![TEXT_THIS, this]).u32();
        e.mem.set_u32(slot.addr(), text);
        append_viewer_string(e, strings.cast(), slot.addr());
        let count = e.mem.u32(this.addr() + 4);
        let text = e
            .call(VIEWER_STRING_UNSIGNED, &args![TEXT_REF_COUNT, count])
            .u32();
        e.mem.set_u32(slot.addr(), text);
        append_viewer_string(e, strings.cast(), slot.addr());
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a5_d3a0, construct(Ptr<NiObject>) -> Ptr<NiObject>),
        entry!(0x00a5_d3d0, destruct(Ptr<NiObject>)),
        entry!(0x00a5_d2c0, clone_with_process(Ptr, Ptr) -> Ptr),
        entry!(0x00a5_d2f0, register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a5_d310, get_streamable_rtti(Ptr) -> Ptr),
        entry!(
            0x00a5_d320,
            pointer_map_set_at(Ptr<NiTPointerMap>, u32, u32)
        ),
        entry!(0x00a5_d3f0, find_or_create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a5_d430, process_clone(Ptr, Ptr)),
        entry!(0x00a5_d450, copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00a5_d470, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a5_d4e0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a5_d510, create_deep_copy(Ptr, Ptr)),
        entry!(0x00a5_d610, load_binary(Ptr, Ptr)),
        entry!(0x00a5_d680, clone_default(Ptr) -> Ptr),
        entry!(0x00a5_d6e0, get_viewer_strings(Ptr, Ptr<NiTArray>)),
    ]
}
