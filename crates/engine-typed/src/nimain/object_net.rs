//! `NiObjectNET`: extra data array management, name handling, controller chain management,
//! cloning, binary load/save, linking, equality and viewer strings.

use super::geometry_data;
use super::helpers::{
    add_ref, append_viewer_text, empty_fixed_string, name_add_ref, name_release, ni_alloc, ni_free,
    ni_sized_delete, release_ref, viewer_class_name, viewer_str, write_u32_stream,
    ENTER_CRITICAL_SECTION, LEAVE_CRITICAL_SECTION,
};
use super::layout::NiObjectNET;
use super::object;
use super::palette::memory_deallocate;
use super::particle_meshes_data::assign;
use super::time_controller;
use crate::geometry::low_half;
use crate::shader::layout::NiTArray;
use engine_core::ptr::{Layout, Ptr};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// Critical section protecting every `NiObjectNET` extra-data array access.
const EXTRA_DATA_LOCK: u32 = 0x011f_4380;

/// Vtables and RTTI records.
const NI_OBJECT_NET_VTABLE: u32 = 0x0109_b244;
const USHORT_ARRAY_VTABLE: u32 = 0x0109_b23c;
const USHORT_PRIMITIVE_ARRAY_VTABLE: u32 = 0x0109_b2d4;
const NI_OBJECT_NET_RTTI: u32 = 0x011f_4304;
const VERT_WEIGHTS_EXTRA_DATA_RTTI: u32 = 0x011f_5b78;

/// Exe string literals.
const EXTRA_DATA_TEXT: u32 = 0x0109_b224;
const EXTRA_DATA_NAME_FORMAT: u32 = 0x0109_b230;
const NAME_FIELD_TEXT: u32 = 0x0109_b2d8;

/// Callees not yet native.
const NI_SPRINTF: u32 = 0x00a3_05b0;
const FIXED_STRING_CREATE: u32 = 0x00a5_b690;

/// Stream field offset and version thresholds.
const STREAM_FILE_VERSION: u32 = 0xd8;
const VERSION_FIXED_STRINGS: u32 = 0x1401_0001;
const VERSION_EXTRA_DATA_ARRAY: u32 = 0x0500_000b;

/// Vtable slots.
const SLOT_GET_RTTI: u32 = 0x08;
const SLOT_CREATE_CLONE: u32 = 0x48;
const SLOT_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_IS_EQUAL: u32 = 0x5c;
const SLOT_PROCESS_CLONE: u32 = 0x68;
const SLOT_EXTRA_STREAMABLE: u32 = 0x8c;
const SLOT_EXTRA_CLONEABLE: u32 = 0x90;
const SLOT_CONTROLLER_SAVEABLE: u32 = 0xac;
const SLOT_STREAM_REGISTER_FIXED_STRING: u32 = 0x20;
const SLOT_STREAM_SAVE_LINK_ID: u32 = 0x30;

/// `NiCloningProcess` field offsets and copy-type values.
const PROCESS_COPY_TYPE: u32 = 0x08;
const PROCESS_APPEND_CHAR: u32 = 0x0c;
const COPY_EXACT: u32 = 1;
const COPY_UNIQUE: u32 = 2;

/// `NiTimeController::m_spNext` offset.
const CONTROLLER_NEXT: u32 = 0x30;

fn lock_extra(e: &mut Engine) {
    e.call(ENTER_CRITICAL_SECTION, &args![EXTRA_DATA_LOCK]);
}

fn unlock_extra(e: &mut Engine) {
    e.call(LEAVE_CRITICAL_SECTION, &args![EXTRA_DATA_LOCK]);
}

fn extra_name(e: &mut Engine, extra: u32) -> u32 {
    let address = typed_call!(
        crate::animation::FAMILY,
        0x00a6_2660,
        crate::animation::bspline::degree3_basis(e, Ptr::new(extra))
    )
    .addr();
    e.mem.u32(address)
}

fn extra_count(e: &Engine, this: Ptr<NiObjectNET>) -> u16 {
    e.get(this, NiObjectNET::m_usExtraDataSize)
}

fn extra_at(e: &Engine, this: Ptr<NiObjectNET>, index: u32) -> u32 {
    let base = e.get(this, NiObjectNET::m_ppkExtra).addr();
    e.mem.u32(base.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 00a5b870
pub fn ushort_array_set_at(e: &mut Engine, this: Ptr<NiTArray>, index: u32, value: Ptr) {
    let new_value = e.mem.u16(value.addr());
    let size = u32::from(e.get(this, NiTArray::m_usSize));
    let entries = e.get(this, NiTArray::m_usESize);
    if index >= size {
        e.set(this, NiTArray::m_usSize, low_half(index.wrapping_add(1)));
        if new_value != 0 {
            e.set(this, NiTArray::m_usESize, entries.wrapping_add(1));
        }
    } else {
        let base = e.get(this, NiTArray::m_pBase);
        let old = e.mem.u16(base.wrapping_add(index.wrapping_mul(2)));
        if new_value == 0 {
            if old != 0 {
                e.set(this, NiTArray::m_usESize, entries.wrapping_sub(1));
            }
        } else if old == 0 {
            e.set(this, NiTArray::m_usESize, entries.wrapping_add(1));
        }
    }
    let base = e.get(this, NiTArray::m_pBase);
    e.mem
        .set_u16(base.wrapping_add(index.wrapping_mul(2)), new_value);
}

// Typed from 00a5b8f0
pub fn process_clone(e: &mut Engine, this: Ptr<NiObjectNET>, process: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d430,
        object::process_clone(e, this.cast(), process)
    );
    if extra_count(e, this) != 0 {
        let mut index: u16 = 0;
        loop {
            let extra = extra_at(e, this, u32::from(index));
            if extra != 0 {
                e.vcall(extra, SLOT_PROCESS_CLONE, &args![process]);
            }
            index = index.wrapping_add(1);
            if index >= extra_count(e, this) {
                break;
            }
        }
    }
    let controller = e.get(this, NiObjectNET::m_spControllers);
    if !controller.is_null() {
        e.vcall(controller.addr(), SLOT_PROCESS_CLONE, &args![process]);
    }
}

// Typed from 00a5b950
pub fn set_name(e: &mut Engine, this: Ptr<NiObjectNET>, handle: Ptr) {
    let new = e.mem.u32(handle.addr());
    if e.get(this, NiObjectNET::m_kName) == new {
        return;
    }
    name_add_ref(e, new);
    let old = e.get(this, NiObjectNET::m_kName);
    name_release(e, old);
    e.set(this, NiObjectNET::m_kName, new);
}

// Typed from 00a5b990
pub fn remove_extra_data_at(e: &mut Engine, this: Ptr<NiObjectNET>, index: u16) {
    lock_extra(e);
    if index < extra_count(e, this) {
        let extra = extra_at(e, this, u32::from(index));
        release_ref(e, extra);
        let last = i32::from(extra_count(e, this)) - 1;
        if i32::from(index) < last {
            let mut at = u32::from(index);
            loop {
                let base = e.get(this, NiObjectNET::m_ppkExtra).addr();
                let next = e
                    .mem
                    .u32(base.wrapping_add(at.wrapping_mul(4)).wrapping_add(4));
                e.mem.set_u32(base.wrapping_add(at.wrapping_mul(4)), next);
                at = u32::from(low_half(at.wrapping_add(1)));
                if i32::from(low_half(at)) >= i32::from(extra_count(e, this)) - 1 {
                    break;
                }
            }
        }
        let count = extra_count(e, this).wrapping_sub(1);
        e.set(this, NiObjectNET::m_usExtraDataSize, count);
        let base = e.get(this, NiObjectNET::m_ppkExtra).addr();
        e.mem.set_u32(base.wrapping_add(u32::from(count) * 4), 0);
    }
    unlock_extra(e);
}

// Typed from 00a5ba40
pub fn insert_extra_data(e: &mut Engine, this: Ptr<NiObjectNET>, extra: Ptr) -> bool {
    if extra.is_null() {
        return false;
    }
    add_ref(e, extra.addr());
    lock_extra(e);
    let capacity = e.get(this, NiObjectNET::m_usMaxSize);
    if capacity < 1 {
        e.set(this, NiObjectNET::m_usMaxSize, 1);
        e.set(this, NiObjectNET::m_usExtraDataSize, 1);
        let block = ni_alloc(e, 4);
        e.set(this, NiObjectNET::m_ppkExtra, Ptr::new(block));
        e.mem.set_u32(block, extra.addr());
        unlock_extra(e);
        return true;
    }
    if extra_count(e, this) == capacity {
        let new_capacity = low_half(u32::from(capacity) * 2 + 1);
        e.set(this, NiObjectNET::m_usMaxSize, new_capacity);
        let block = ni_alloc(e, u32::from(new_capacity) * 4);
        let bytes = u32::from(extra_count(e, this)) * 4;
        let old = e.get(this, NiObjectNET::m_ppkExtra).addr();
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(e, block, old, bytes)
        );
        ni_free(e, old);
        e.set(this, NiObjectNET::m_ppkExtra, Ptr::new(block));
    }
    let count = extra_count(e, this);
    let base = e.get(this, NiObjectNET::m_ppkExtra).addr();
    e.mem
        .set_u32(base.wrapping_add(u32::from(count) * 4), extra.addr());
    e.set(this, NiObjectNET::m_usExtraDataSize, count.wrapping_add(1));
    let mut clear = extra_count(e, this);
    if clear < e.get(this, NiObjectNET::m_usMaxSize) {
        loop {
            let base = e.get(this, NiObjectNET::m_ppkExtra).addr();
            e.mem.set_u32(base.wrapping_add(u32::from(clear) * 4), 0);
            clear = clear.wrapping_add(1);
            if clear >= e.get(this, NiObjectNET::m_usMaxSize) {
                break;
            }
        }
    }
    let mut at: u16 = extra_count(e, this).wrapping_sub(1);
    while at != 0 {
        let offset = u32::from(at) * 4;
        let base = e.get(this, NiObjectNET::m_ppkExtra).addr();
        let before = e.mem.u32(base.wrapping_add(offset).wrapping_sub(4));
        let before_name = extra_name(e, before);
        let base = e.get(this, NiObjectNET::m_ppkExtra).addr();
        let current = e.mem.u32(base.wrapping_add(offset));
        let current_name = extra_name(e, current);
        let difference = before_name.wrapping_sub(current_name);
        if difference == 0 {
            typed_call!(
                super::FAMILY,
                0x00a5_b990,
                remove_extra_data_at(e, this, at)
            );
            unlock_extra(e);
            return false;
        }
        if (difference as i32) < 0 {
            break;
        }
        let base = e.get(this, NiObjectNET::m_ppkExtra).addr();
        let upper = e.mem.u32(base.wrapping_add(offset));
        let lower = e.mem.u32(base.wrapping_add(offset).wrapping_sub(4));
        e.mem
            .set_u32(base.wrapping_add(offset).wrapping_sub(4), upper);
        let base = e.get(this, NiObjectNET::m_ppkExtra).addr();
        e.mem.set_u32(base.wrapping_add(offset), lower);
        at = at.wrapping_sub(1);
    }
    unlock_extra(e);
    true
}

// Typed from 00a5bba0
pub fn set_extra_data_size(e: &mut Engine, this: Ptr<NiObjectNET>, size: u16) -> bool {
    if size == 0 {
        return false;
    }
    lock_extra(e);
    let old_capacity = e.get(this, NiObjectNET::m_usMaxSize);
    e.set(this, NiObjectNET::m_usMaxSize, size);
    if old_capacity == 0 {
        let block = ni_alloc(e, u32::from(size) * 4);
        e.set(this, NiObjectNET::m_ppkExtra, Ptr::new(block));
        e.set(this, NiObjectNET::m_usExtraDataSize, 0);
        unlock_extra(e);
        return true;
    }
    let block = ni_alloc(e, u32::from(size) * 4);
    let old = e.get(this, NiObjectNET::m_ppkExtra).addr();
    let bytes = u32::from(extra_count(e, this)) * 4;
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(e, block, old, bytes)
    );
    ni_free(e, old);
    e.set(this, NiObjectNET::m_ppkExtra, Ptr::new(block));
    unlock_extra(e);
    true
}

// Typed from 00a5bc40
pub fn add_extra_data(e: &mut Engine, this: Ptr<NiObjectNET>, name: Ptr, extra: Ptr) -> bool {
    if e.mem.u32(name.addr()) == empty_fixed_string(e) {
        return false;
    }
    if extra.is_null() {
        return false;
    }
    if extra_name(e, extra.addr()) == empty_fixed_string(e) {
        typed_call!(super::FAMILY, 0x00a5_b950, set_name(e, extra.cast(), name));
        return typed_call!(
            super::FAMILY,
            0x00a5_ba40,
            insert_extra_data(e, this, extra)
        );
    }
    let own = extra_name(e, extra.addr());
    if e.mem.u32(name.addr()) == own {
        return typed_call!(
            super::FAMILY,
            0x00a5_ba40,
            insert_extra_data(e, this, extra)
        );
    }
    false
}

// Typed from 00a5bca0
pub fn add_extra_data_unnamed(e: &mut Engine, this: Ptr<NiObjectNET>, extra: Ptr) -> bool {
    if extra.is_null() {
        return false;
    }
    if extra_name(e, extra.addr()) == 0 {
        let rtti = e.vcall(extra.addr(), SLOT_GET_RTTI, &args![]).u32();
        let class_name = e.mem.u32(rtti);
        if class_name != 0 && !e.mem.cstr(class_name).is_empty() {
            let index = u32::from(extra_count(e, this));
            e.with_stack(12, |e, locals| {
                let buffer = locals.addr();
                let handle_slot = locals.addr() + 8;
                e.call(
                    NI_SPRINTF,
                    &args![buffer, 6u32, EXTRA_DATA_NAME_FORMAT, index],
                );
                let found = (engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_7750,
                    crate::crt::unplaced_b_g5::strstr(
                        e,
                        crate::word_as(class_name),
                        crate::word_as(EXTRA_DATA_TEXT)
                    )
                ))
                .addr();
                let prefix = found.saturating_sub(class_name);
                let buf_len = u32::try_from(e.mem.cstr(buffer).len()).unwrap_or(u32::MAX);
                let size = buf_len + prefix + 1;
                let text = ni_alloc(e, size);
                typed_call!(
                    crate::animation::FAMILY,
                    0x00a5_74b0,
                    crate::animation::kfm_tool::strncpy_wrapper(e, text, size, class_name, prefix)
                );
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_6bd2,
                    crate::crt::string::strcat_s(e, text, size, buffer)
                );
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_8170,
                    crate::cell_refs::methods::fixed_string_construct(
                        e,
                        Ptr::new(handle_slot),
                        text
                    )
                );
                typed_call!(
                    super::FAMILY,
                    0x00a5_b950,
                    set_name(e, extra.cast(), Ptr::new(handle_slot))
                );
                let handle = e.mem.u32(handle_slot);
                name_release(e, handle);
                ni_free(e, text);
            });
        }
    }
    typed_call!(
        super::FAMILY,
        0x00a5_ba40,
        insert_extra_data(e, this, extra)
    )
}

fn search_extra_data(e: &mut Engine, this: Ptr<NiObjectNET>, key_slot: u32) -> Option<u16> {
    let mut high: u16 = extra_count(e, this).wrapping_sub(1);
    let mut low: u16 = 0;
    if (high as i16) < 0 {
        return None;
    }
    loop {
        let key = e.mem.u32(key_slot);
        let mid_i32 = (i32::from(high as i16) + i32::from(low as i16)) >> 1;
        let mid = low_half(mid_i32 as u32);
        let extra = extra_at(e, this, i32::from(mid as i16) as u32);
        let name = extra_name(e, extra);
        let difference = key.wrapping_sub(name) as i32;
        if difference == 0 {
            return Some(mid);
        }
        if difference > 0 {
            low = mid.wrapping_add(1);
        } else {
            high = mid.wrapping_sub(1);
        }
        if (low as i16) > (high as i16) {
            return None;
        }
    }
}

// Typed from 00a5be90
pub fn remove_extra_data(e: &mut Engine, this: Ptr<NiObjectNET>, name: Ptr) -> bool {
    if extra_count(e, this) == 0 {
        return false;
    }
    lock_extra(e);
    if e.mem.u32(name.addr()) == empty_fixed_string(e) {
        unlock_extra(e);
        return false;
    }
    let found = search_extra_data(e, this, name.addr());
    let removed = match found {
        Some(index) => {
            typed_call!(
                super::FAMILY,
                0x00a5_b990,
                remove_extra_data_at(e, this, index)
            );
            true
        }
        None => false,
    };
    unlock_extra(e);
    removed
}

// Typed from 00a5bf50
pub fn remove_extra_data_at_checked(e: &mut Engine, this: Ptr<NiObjectNET>, index: u16) -> bool {
    lock_extra(e);
    if index < extra_count(e, this) {
        typed_call!(
            super::FAMILY,
            0x00a5_b990,
            remove_extra_data_at(e, this, index)
        );
        unlock_extra(e);
        return true;
    }
    unlock_extra(e);
    false
}

// Typed from 00a5bfa0
pub fn remove_all_extra_data(e: &mut Engine, this: Ptr<NiObjectNET>) {
    lock_extra(e);
    let mut index: u16 = extra_count(e, this).wrapping_sub(1);
    while (index as i16) >= 0 {
        typed_call!(
            super::FAMILY,
            0x00a5_b990,
            remove_extra_data_at(e, this, index)
        );
        index = index.wrapping_sub(1);
    }
    let base = e.get(this, NiObjectNET::m_ppkExtra).addr();
    ni_free(e, base);
    e.set(this, NiObjectNET::m_ppkExtra, Ptr::NULL);
    e.set(this, NiObjectNET::m_usMaxSize, 0);
    e.set(this, NiObjectNET::m_usExtraDataSize, 0);
    unlock_extra(e);
}

// Typed from 00a5c050
pub fn remove_all_controllers(e: &mut Engine, this: Ptr<NiObjectNET>) {
    let controller = e.get(this, NiObjectNET::m_spControllers);
    if !controller.is_null() {
        release_ref(e, controller.addr());
        e.set(this, NiObjectNET::m_spControllers, Ptr::NULL);
    }
}

// Typed from 00a5c080
pub fn load_binary(e: &mut Engine, this: Ptr<NiObjectNET>, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d610,
        object::load_binary(e, this.cast(), stream)
    );
    let name_slot = this.addr() + 8;
    if e.mem.u32(stream.addr() + STREAM_FILE_VERSION) < VERSION_FIXED_STRINGS {
        typed_call!(
            super::FAMILY,
            0x00a6_4ea0,
            super::stream::load_c_string_as_fixed_string(e, stream.cast(), Ptr::new(name_slot))
        );
    } else {
        typed_call!(
            super::FAMILY,
            0x00a6_4df0,
            super::stream::load_fixed_string(e, stream.cast(), Ptr::new(name_slot))
        );
    }
    if e.mem.u32(stream.addr() + STREAM_FILE_VERSION) < VERSION_EXTRA_DATA_ARRAY {
        typed_call!(
            super::FAMILY,
            0x00a6_45b0,
            super::stream::read_link_id(e, stream.cast())
        );
        typed_call!(
            super::FAMILY,
            0x00a6_45b0,
            super::stream::read_link_id(e, stream.cast())
        );
    } else {
        typed_call!(
            super::FAMILY,
            0x00a6_4670,
            super::stream::read_multiple_link_ids(e, stream.cast())
        );
        typed_call!(
            super::FAMILY,
            0x00a6_45b0,
            super::stream::read_link_id(e, stream.cast())
        );
    }
}

// Typed from 00a5c0e0
pub fn link_object(e: &mut Engine, this: Ptr<NiObjectNET>, stream: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, this.cast(), stream.addr())
    );
    if e.mem.u32(stream.addr() + STREAM_FILE_VERSION) < VERSION_EXTRA_DATA_ARRAY {
        let linked = typed_call!(
            super::FAMILY,
            0x00a6_3430,
            super::stream::get_object_from_link_id(e, stream.cast())
        );
        e.set(this, NiObjectNET::m_ppkExtra, Ptr::new(linked));
    } else {
        let mut remaining = typed_call!(
            super::FAMILY,
            0x00a6_3460,
            super::stream::get_number_of_link_ids(e, stream.cast())
        );
        typed_call!(
            super::FAMILY,
            0x00a5_bba0,
            set_extra_data_size(e, this, low_half(remaining))
        );
        while remaining != 0 {
            let linked = typed_call!(
                super::FAMILY,
                0x00a6_3430,
                super::stream::get_object_from_link_id(e, stream.cast())
            );
            typed_call!(
                super::FAMILY,
                0x00a5_bca0,
                add_extra_data_unnamed(e, this, Ptr::new(linked))
            );
            remaining -= 1;
        }
    }
    let controller = typed_call!(
        super::FAMILY,
        0x00a6_3430,
        super::stream::get_object_from_link_id(e, stream.cast())
    );
    assign(e, this.addr() + 0x0c, controller);
}

// Typed from 00a5c180
pub fn register_streamables(e: &mut Engine, this: Ptr<NiObjectNET>, stream: Ptr) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a5_d2f0,
        object::register_streamables(e, this.cast(), stream)
    ) {
        return false;
    }
    let name_slot = this.addr() + 8;
    if !e
        .vcall(
            stream.addr(),
            SLOT_STREAM_REGISTER_FIXED_STRING,
            &args![name_slot],
        )
        .bool()
    {
        return false;
    }
    if extra_count(e, this) != 0 {
        let mut index: u16 = 0;
        loop {
            let extra = extra_at(e, this, u32::from(index));
            if extra != 0 && e.vcall(extra, SLOT_EXTRA_STREAMABLE, &args![]).bool() {
                e.vcall(extra, SLOT_REGISTER_STREAMABLES, &args![stream]);
            }
            index = index.wrapping_add(1);
            if index >= extra_count(e, this) {
                break;
            }
        }
    }
    let controller = e.get(this, NiObjectNET::m_spControllers);
    if !controller.is_null() {
        e.vcall(controller.addr(), SLOT_REGISTER_STREAMABLES, &args![stream]);
    }
    true
}

// Typed from 00a5c200
pub fn construct(e: &mut Engine, this: Ptr<NiObjectNET>) -> Ptr<NiObjectNET> {
    typed_call!(
        super::FAMILY,
        0x00a5_d3a0,
        object::construct(e, this.cast())
    );
    e.set(this, NiObjectNET::m_vtable, NI_OBJECT_NET_VTABLE);
    let empty = empty_fixed_string(e);
    e.set(this, NiObjectNET::m_kName, empty);
    e.set(this, NiObjectNET::m_spControllers, Ptr::NULL);
    e.set(this, NiObjectNET::m_ppkExtra, Ptr::NULL);
    e.set(this, NiObjectNET::m_usExtraDataSize, 0);
    e.set(this, NiObjectNET::m_usMaxSize, 0);
    this
}

// Typed from 00a5c230
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_OBJECT_NET_RTTI)
}

// Typed from 00a5c240
pub fn destruct(e: &mut Engine, this: Ptr<NiObjectNET>) {
    e.set(this, NiObjectNET::m_vtable, NI_OBJECT_NET_VTABLE);
    typed_call!(super::FAMILY, 0x00a5_bfa0, remove_all_extra_data(e, this));
    let controller = e.get(this, NiObjectNET::m_spControllers);
    release_ref(e, controller.addr());
    let name = e.get(this, NiObjectNET::m_kName);
    name_release(e, name);
    typed_call!(super::FAMILY, 0x00a5_d3d0, object::destruct(e, this.cast()));
}

// Typed from 00a5c290
pub fn copy_members(e: &mut Engine, this: Ptr<NiObjectNET>, clone: Ptr<NiObjectNET>, process: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d450,
        object::copy_members(e, this.cast(), clone.cast(), process)
    );
    let copy_type = e.mem.u32(process.addr() + PROCESS_COPY_TYPE);
    if copy_type == COPY_EXACT {
        let name = e.get(this, NiObjectNET::m_kName);
        if e.get(clone, NiObjectNET::m_kName) != name {
            name_add_ref(e, name);
            let old = e.get(clone, NiObjectNET::m_kName);
            name_release(e, old);
            e.set(clone, NiObjectNET::m_kName, name);
        }
    } else if copy_type == COPY_UNIQUE {
        let name = e.get(this, NiObjectNET::m_kName);
        if name != 0 {
            let name_len = u32::try_from(e.mem.cstr(name).len()).unwrap_or(u32::MAX);
            let size = name_len + 2;
            let text = ni_alloc(e, size);
            let source = e.get(this, NiObjectNET::m_kName);
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_65a6,
                crate::crt::string_b::strcpy_s(e, Ptr::new(text), size, Ptr::new(source))
            );
            let append = e.mem.u8(process.addr() + PROCESS_APPEND_CHAR);
            e.mem.set_u8(text + size - 2, append);
            e.mem.set_u8(text + size - 1, 0);
            let handle = if text == 0 {
                empty_fixed_string(e)
            } else {
                e.call(FIXED_STRING_CREATE, &args![text]).u32()
            };
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), handle);
                typed_call!(super::FAMILY, 0x00a5_b950, set_name(e, clone, slot));
            });
            name_release(e, handle);
            ni_free(e, text);
        }
    }
    let mut index: u16 = 0;
    if extra_count(e, this) != 0 {
        loop {
            let extra = extra_at(e, this, u32::from(index));
            if extra != 0 && e.vcall(extra, SLOT_EXTRA_CLONEABLE, &args![]).bool() {
                let copy = e.vcall(extra, SLOT_CREATE_CLONE, &args![process]).u32();
                typed_call!(
                    super::FAMILY,
                    0x00a5_bca0,
                    add_extra_data_unnamed(e, clone, Ptr::new(copy))
                );
            }
            index = index.wrapping_add(1);
            if index >= extra_count(e, this) {
                break;
            }
        }
    }
    let controller = e.get(this, NiObjectNET::m_spControllers);
    if !controller.is_null() {
        let copy = e
            .vcall(controller.addr(), SLOT_CREATE_CLONE, &args![process])
            .u32();
        assign(e, clone.addr() + 0x0c, copy);
    }
}

// Typed from 00a5c400
pub fn prepend_controller(e: &mut Engine, this: Ptr<NiObjectNET>, controller: Ptr) {
    if controller.is_null() {
        return;
    }
    let head = e.get(this, NiObjectNET::m_spControllers);
    assign(e, controller.addr() + CONTROLLER_NEXT, head.addr());
    assign(e, this.addr() + 0x0c, controller.addr());
}

// Typed from 00a5c480
pub fn remove_controller(e: &mut Engine, this: Ptr<NiObjectNET>, controller: Ptr) {
    if controller.is_null() {
        return;
    }
    let head = e.get(this, NiObjectNET::m_spControllers).addr();
    if head == 0 {
        return;
    }
    let next_slot = controller.addr() + CONTROLLER_NEXT;
    if head == controller.addr() {
        add_ref(e, controller.addr());
        let next = e.mem.u32(next_slot);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a5_f860,
            crate::dispatch::methods::interlocked_decrement_initialize(
                e,
                Ptr::new(this.addr() + 0x0c),
                Ptr::new(next)
            )
        );
        let next = e.mem.u32(next_slot);
        if next != 0 {
            release_ref(e, next);
            e.mem.set_u32(next_slot, 0);
        }
        release_ref(e, controller.addr());
        return;
    }
    let mut before = head;
    let mut current = e.mem.u32(head + CONTROLLER_NEXT);
    if current == 0 {
        return;
    }
    while current != controller.addr() {
        before = current;
        current = e.mem.u32(current + CONTROLLER_NEXT);
        if current == 0 {
            return;
        }
    }
    add_ref(e, controller.addr());
    let next = e.mem.u32(next_slot);
    typed_call!(
        super::FAMILY,
        0x00a6_7260,
        geometry_data::set_additional_data(e, Ptr::new(before), Ptr::new(next))
    );
    let next = e.mem.u32(next_slot);
    if next != 0 {
        release_ref(e, next);
        e.mem.set_u32(next_slot, 0);
    }
    e.with_stack(4, |e, holder| {
        e.mem.set_u32(holder.addr(), controller.addr());
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, holder)
        );
    });
}

// Typed from 00a5c5b0
pub fn save_binary(e: &mut Engine, this: Ptr<NiObjectNET>, stream: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, this.cast(), stream.addr())
    );
    typed_call!(
        super::FAMILY,
        0x00a6_41f0,
        super::stream::save_fixed_string(e, stream.cast(), Ptr::new(this.addr() + 8))
    );
    let mut streamed: u32 = 0;
    let mut index: u16 = 0;
    if extra_count(e, this) != 0 {
        loop {
            let extra = extra_at(e, this, u32::from(index));
            if e.vcall(extra, SLOT_EXTRA_STREAMABLE, &args![]).bool() {
                streamed += 1;
            }
            index = index.wrapping_add(1);
            if index >= extra_count(e, this) {
                break;
            }
        }
    }
    e.with_stack(8, |e, locals| {
        let count_slot = locals.addr();
        let size_slot = locals.addr() + 4;
        e.mem.set_u32(count_slot, streamed);
        write_u32_stream(e, stream, count_slot, size_slot);
    });
    let mut index: u16 = 0;
    if extra_count(e, this) != 0 {
        loop {
            let extra = extra_at(e, this, u32::from(index));
            if e.vcall(extra, SLOT_EXTRA_STREAMABLE, &args![]).bool() {
                e.vcall(stream.addr(), SLOT_STREAM_SAVE_LINK_ID, &args![extra]);
            }
            index = index.wrapping_add(1);
            if index >= extra_count(e, this) {
                break;
            }
        }
    }
    let mut controller = e.get(this, NiObjectNET::m_spControllers).addr();
    while controller != 0
        && !e
            .vcall(controller, SLOT_CONTROLLER_SAVEABLE, &args![])
            .bool()
    {
        controller = e.mem.u32(controller + CONTROLLER_NEXT);
    }
    e.vcall(stream.addr(), SLOT_STREAM_SAVE_LINK_ID, &args![controller]);
}

// Typed from 00a5c6a0
pub fn post_link_object(e: &mut Engine, this: Ptr<NiObjectNET>, stream: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, this.cast(), stream.addr())
    );
    if e.mem.u32(stream.addr() + STREAM_FILE_VERSION) < VERSION_EXTRA_DATA_ARRAY {
        let mut chain = e.get(this, NiObjectNET::m_ppkExtra).addr();
        if chain != 0 {
            e.set(this, NiObjectNET::m_ppkExtra, Ptr::NULL);
            loop {
                let next = extra_name(e, chain);
                typed_call!(
                    crate::draw::FAMILY,
                    0x00aa_0fe0,
                    crate::draw::packet::finish_accumulating(e, Ptr::new(chain))
                );
                typed_call!(
                    super::FAMILY,
                    0x00a5_bca0,
                    add_extra_data_unnamed(e, this, Ptr::new(chain))
                );
                chain = next;
                if chain == 0 {
                    break;
                }
            }
        }
    }
    let mut index: u32 = 0;
    if extra_count(e, this) != 0 {
        loop {
            let extra = extra_at(e, this, u32::from(low_half(index)));
            if extra != 0 {
                let kind = e.vcall(extra, SLOT_GET_RTTI, &args![]).u32();
                if kind == VERT_WEIGHTS_EXTRA_DATA_RTTI {
                    lock_extra(e);
                    let idx16 = low_half(index);
                    if idx16 < extra_count(e, this) {
                        typed_call!(
                            super::FAMILY,
                            0x00a5_b990,
                            remove_extra_data_at(e, this, idx16)
                        );
                    }
                    unlock_extra(e);
                    index = u32::MAX;
                }
            }
            index = index.wrapping_add(1);
            if index >= u32::from(extra_count(e, this)) {
                break;
            }
        }
    }
}

// Typed from 00a5c780
pub fn ushort_array_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.mem.set_u32(this.addr(), USHORT_ARRAY_VTABLE);
    let block = e.mem.u32(this.addr() + 4);
    ni_free(e, block);
    if flags & 1 != 0 {
        memory_deallocate(e, this.addr());
    }
    this
}

// Typed from 00a5c7b0
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiObjectNET>,
    flags: u8,
) -> Ptr<NiObjectNET> {
    typed_call!(super::FAMILY, 0x00a5_c240, destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), NiObjectNET::SIZE);
    }
    this
}

fn init_index_array(e: &mut Engine, array: u32) {
    e.mem.set_u32(array, USHORT_PRIMITIVE_ARRAY_VTABLE);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u16(array + 8, 0);
    e.mem.set_u16(array + 0x0a, 0);
    e.mem.set_u16(array + 0x0c, 0);
    e.mem.set_u16(array + 0x0e, 1);
}

fn collect_streamed_indices(e: &mut Engine, object: Ptr<NiObjectNET>, array: u32, index_slot: u32) {
    let mut index: u32 = 0;
    e.mem.set_u32(index_slot, 0);
    if extra_count(e, object) != 0 {
        loop {
            let extra = extra_at(e, object, u32::from(low_half(index)));
            if e.vcall(extra, SLOT_EXTRA_STREAMABLE, &args![]).bool() {
                let size = u32::from(e.mem.u16(array + 0x0a));
                let capacity = u32::from(e.mem.u16(array + 8));
                if size >= capacity {
                    let grow_by = u32::from(e.mem.u16(array + 0x0e));
                    typed_call!(
                        crate::havok::FAMILY,
                        0x00a5_b790,
                        crate::havok::shape_resources::resize_pointer_array(
                            e,
                            Ptr::new(array),
                            grow_by + size
                        )
                    );
                }
                typed_call!(
                    super::FAMILY,
                    0x00a5_b870,
                    ushort_array_set_at(e, Ptr::new(array), size, Ptr::new(index_slot))
                );
            }
            index = index.wrapping_add(1);
            e.mem.set_u32(index_slot, index);
            if low_half(index) >= extra_count(e, object) {
                break;
            }
        }
    }
}

fn streamed_lists_equal(
    e: &mut Engine,
    this: Ptr<NiObjectNET>,
    other: Ptr<NiObjectNET>,
    mine: u32,
    theirs: u32,
) -> bool {
    if e.mem.u16(mine + 0x0a) != e.mem.u16(theirs + 0x0a) {
        return false;
    }
    let mut at: u16 = 0;
    if at < e.mem.u16(mine + 0x0a) {
        loop {
            let my_indices = e.mem.u32(mine + 4);
            let their_indices = e.mem.u32(theirs + 4);
            let mine_index = u32::from(e.mem.u16(my_indices.wrapping_add(u32::from(at) * 2)));
            let their_index = u32::from(e.mem.u16(their_indices.wrapping_add(u32::from(at) * 2)));
            let mine_extra = extra_at(e, this, mine_index);
            let their_extra = extra_at(e, other, their_index);
            if !e
                .vcall(mine_extra, SLOT_IS_EQUAL, &args![their_extra])
                .bool()
            {
                return false;
            }
            at = at.wrapping_add(1);
            if at >= e.mem.u16(mine + 0x0a) {
                break;
            }
        }
    }
    let mut mine_controller = e.get(this, NiObjectNET::m_spControllers).addr();
    let mut their_controller = e.get(other, NiObjectNET::m_spControllers).addr();
    let mine_length = if mine_controller != 0 {
        typed_call!(
            super::FAMILY,
            0x00a6_cd00,
            time_controller::chain_length(e, Ptr::new(mine_controller))
        )
    } else {
        0
    };
    let their_length = if their_controller != 0 {
        typed_call!(
            super::FAMILY,
            0x00a6_cd00,
            time_controller::chain_length(e, Ptr::new(their_controller))
        )
    } else {
        0
    };
    if mine_length != their_length {
        return false;
    }
    while mine_controller != 0 && their_controller != 0 {
        if !e
            .vcall(mine_controller, SLOT_IS_EQUAL, &args![their_controller])
            .bool()
        {
            return false;
        }
        mine_controller = e.mem.u32(mine_controller + CONTROLLER_NEXT);
        their_controller = e.mem.u32(their_controller + CONTROLLER_NEXT);
    }
    true
}

// Typed from 00a5c820
pub fn is_equal(e: &mut Engine, this: Ptr<NiObjectNET>, other: Ptr<NiObjectNET>) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a5_d470,
        object::is_equal(e, this.cast(), other.cast())
    ) {
        return false;
    }
    if e.get(this, NiObjectNET::m_kName) != e.get(other, NiObjectNET::m_kName) {
        return false;
    }
    e.with_stack(0x24, |e, locals| {
        let mine = locals.addr();
        let theirs = locals.addr() + 0x10;
        let index_slot = locals.addr() + 0x20;
        init_index_array(e, mine);
        init_index_array(e, theirs);
        collect_streamed_indices(e, this, mine, index_slot);
        collect_streamed_indices(e, other, theirs, index_slot);
        let equal = streamed_lists_equal(e, this, other, mine, theirs);
        let storage = e.mem.u32(theirs + 4);
        ni_free(e, storage);
        let storage = e.mem.u32(mine + 4);
        ni_free(e, storage);
        equal
    })
}

// Typed from 00a5ca80
pub fn get_viewer_strings(e: &mut Engine, this: Ptr<NiObjectNET>, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d6e0,
        object::get_viewer_strings(e, this.cast(), strings.cast())
    );
    let class_name = e.global::<u32>(NI_OBJECT_NET_RTTI);
    let line = viewer_class_name(e, Ptr::new(class_name));
    append_viewer_text(e, strings, line);
    let name = e.get(this, NiObjectNET::m_kName);
    let line = viewer_str(e, NAME_FIELD_TEXT, Ptr::new(name));
    append_viewer_text(e, strings, line);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a5_b870, ushort_array_set_at(Ptr<NiTArray>, u32, Ptr)),
        entry!(0x00a5_b8f0, process_clone(Ptr<NiObjectNET>, Ptr)),
        entry!(0x00a5_b950, set_name(Ptr<NiObjectNET>, Ptr)),
        entry!(0x00a5_b990, remove_extra_data_at(Ptr<NiObjectNET>, u16)),
        entry!(
            0x00a5_ba40,
            insert_extra_data(Ptr<NiObjectNET>, Ptr) -> bool
        ),
        entry!(
            0x00a5_bba0,
            set_extra_data_size(Ptr<NiObjectNET>, u16) -> bool
        ),
        entry!(
            0x00a5_bc40,
            add_extra_data(Ptr<NiObjectNET>, Ptr, Ptr) -> bool
        ),
        entry!(
            0x00a5_bca0,
            add_extra_data_unnamed(Ptr<NiObjectNET>, Ptr) -> bool
        ),
        entry!(
            0x00a5_be90,
            remove_extra_data(Ptr<NiObjectNET>, Ptr) -> bool
        ),
        entry!(
            0x00a5_bf50,
            remove_extra_data_at_checked(Ptr<NiObjectNET>, u16) -> bool
        ),
        entry!(0x00a5_bfa0, remove_all_extra_data(Ptr<NiObjectNET>)),
        entry!(0x00a5_c050, remove_all_controllers(Ptr<NiObjectNET>)),
        entry!(0x00a5_c080, load_binary(Ptr<NiObjectNET>, Ptr)),
        entry!(0x00a5_c0e0, link_object(Ptr<NiObjectNET>, Ptr)),
        entry!(
            0x00a5_c180,
            register_streamables(Ptr<NiObjectNET>, Ptr) -> bool
        ),
        entry!(0x00a5_c200, construct(Ptr<NiObjectNET>) -> Ptr<NiObjectNET>),
        entry!(0x00a5_c230, get_rtti() -> Ptr),
        entry!(0x00a5_c240, destruct(Ptr<NiObjectNET>)),
        entry!(
            0x00a5_c290,
            copy_members(Ptr<NiObjectNET>, Ptr<NiObjectNET>, Ptr)
        ),
        entry!(0x00a5_c400, prepend_controller(Ptr<NiObjectNET>, Ptr)),
        entry!(0x00a5_c480, remove_controller(Ptr<NiObjectNET>, Ptr)),
        entry!(0x00a5_c5b0, save_binary(Ptr<NiObjectNET>, Ptr)),
        entry!(0x00a5_c6a0, post_link_object(Ptr<NiObjectNET>, Ptr)),
        entry!(
            0x00a5_c780,
            ushort_array_scalar_deleting_destructor(Ptr, u8) -> Ptr
        ),
        entry!(
            0x00a5_c7b0,
            scalar_deleting_destructor(Ptr<NiObjectNET>, u8) -> Ptr<NiObjectNET>
        ),
        entry!(
            0x00a5_c820,
            is_equal(Ptr<NiObjectNET>, Ptr<NiObjectNET>) -> bool
        ),
        entry!(0x00a5_ca80, get_viewer_strings(Ptr<NiObjectNET>, Ptr)),
    ]
}
