//! `NiPSysEmitterCtlrData` key replacement, destructor, streaming, equality and viewer strings
//! (`gamebryo-044`: 9 functions).

use super::shared::{push_viewer_class_name, push_viewer_string, stream_read, stream_write};
use super::FAMILY;
use crate::nimain::helpers::{ni_sized_delete, viewer_str, viewer_u32};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `NiPSysEmitterCtlrData` RTTI record, vtable, size and field offsets.
const RTTI: u32 = 0x0120_2760;
const VTABLE: u32 = 0x010b_fd54;
const OBJECT_SIZE: u32 = 0x28;
const NUM_BIRTH_KEYS: u32 = 0x08;
const BIRTH_KEYS: u32 = 0x0c;
const BIRTH_KEY_TYPE: u32 = 0x10;
const BIRTH_KEY_SIZE: u32 = 0x14;
const NUM_ACTIVE_KEYS: u32 = 0x18;
const ACTIVE_KEYS: u32 = 0x1c;
const ACTIVE_KEY_TYPE: u32 = 0x20;
const ACTIVE_KEY_SIZE: u32 = 0x24;

/// Animation-key function and size tables indexed by key type.
const KEY_EQUAL_TABLE: u32 = 0x011f_3ae0;
const BIRTH_KEY_DELETE_TABLE: u32 = 0x011f_38a0;
const ACTIVE_KEY_DELETE_TABLE: u32 = 0x011f_3918;
const BIRTH_KEY_LOAD_TABLE: u32 = 0x011f_3db0;
const ACTIVE_KEY_LOAD_TABLE: u32 = 0x011f_3e28;
const BIRTH_KEY_FILL_TABLE: u32 = 0x011f_3780;
const ACTIVE_KEY_FILL_TABLE: u32 = 0x011f_37f8;
const BIRTH_KEY_SAVE_TABLE: u32 = 0x011f_3a50;
const ACTIVE_KEY_SAVE_TABLE: u32 = 0x011f_3ac8;
const BIRTH_KEY_SIZES: u32 = 0x011f_3758;
const ACTIVE_KEY_SIZES: u32 = 0x011f_3776;

/// Stream file-version field and emitter-active key-type version threshold (`10.1.0.104`).
const STREAM_VERSION: u32 = 0xd8;
const VERSION_ACTIVE_KEY_TYPE: u32 = 0x0a01_0068;
const DEFAULT_ACTIVE_KEY_TYPE: u32 = 5;

/// Viewer-string labels and key-type names.
const LABEL_NUM_BIRTH_KEYS: u32 = 0x010b_fe24;
const LABEL_BIRTH_KEY_TYPE: u32 = 0x010b_fdf8;
const LABEL_NUM_ACTIVE_KEYS: u32 = 0x010b_fde0;
const TEXT_LINKEY: u32 = 0x010b_fe0c;
const TEXT_BEZKEY: u32 = 0x010b_fe14;
const TEXT_TCBKEY: u32 = 0x010b_fe1c;
const TEXT_UNKNOWN: u32 = 0x0106_f148;

fn key_function(e: &Engine, table: u32, key_type: u32) -> u32 {
    e.global::<u32>(table.wrapping_add(key_type.wrapping_mul(4)))
}

// Typed from 00a724d0
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, this, stream.addr())
    );
}

// Typed from 00c2baa0
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c2bab0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d470,
        crate::nimain::object::is_equal(e, this, other)
    ) {
        return false;
    }
    let a = this.addr();
    let b = other.addr();
    if e.mem.u32(b + NUM_BIRTH_KEYS) != e.mem.u32(a + NUM_BIRTH_KEYS)
        || e.mem.u32(b + BIRTH_KEY_TYPE) != e.mem.u32(a + BIRTH_KEY_TYPE)
        || e.mem.u32(b + NUM_ACTIVE_KEYS) != e.mem.u32(a + NUM_ACTIVE_KEYS)
        || e.mem.u8(b + BIRTH_KEY_SIZE) != e.mem.u8(a + BIRTH_KEY_SIZE)
    {
        return false;
    }
    let equal = key_function(e, KEY_EQUAL_TABLE, e.mem.u32(a + BIRTH_KEY_TYPE));
    let mut index = 0u32;
    while index < e.mem.u32(a + NUM_BIRTH_KEYS) {
        let offset = u32::from(e.mem.u8(a + BIRTH_KEY_SIZE)).wrapping_mul(index);
        let ours = e.mem.u32(a + BIRTH_KEYS).wrapping_add(offset);
        let theirs = e.mem.u32(b + BIRTH_KEYS).wrapping_add(offset);
        if !e.call(equal, &args![theirs, ours]).bool() {
            return false;
        }
        index += 1;
    }
    let mut index = 0u32;
    while index < e.mem.u32(a + NUM_ACTIVE_KEYS) {
        let offset = u32::from(e.mem.u8(a + ACTIVE_KEY_SIZE)).wrapping_mul(index);
        let ours = e.mem.u32(a + ACTIVE_KEYS).wrapping_add(offset);
        let theirs = e.mem.u32(b + ACTIVE_KEYS).wrapping_add(offset);
        if !e.call(equal, &args![theirs, ours]).bool() {
            return false;
        }
        index += 1;
    }
    true
}

// Typed from 00c2bb70
pub fn replace_birth_rate_keys(e: &mut Engine, this: Ptr, keys: u32, count: u32, key_type: u32) {
    let base = this.addr();
    let old = e.mem.u32(base + BIRTH_KEYS);
    if old != 0 {
        let delete = key_function(e, BIRTH_KEY_DELETE_TABLE, e.mem.u32(base + BIRTH_KEY_TYPE));
        e.call(delete, &args![old]);
    }
    if keys != 0 && count != 0 {
        let size = e.global::<u8>(BIRTH_KEY_SIZES.wrapping_add(key_type));
        e.mem.set_u32(base + BIRTH_KEYS, keys);
        e.mem.set_u8(base + BIRTH_KEY_SIZE, size);
        e.mem.set_u32(base + NUM_BIRTH_KEYS, count);
        e.mem.set_u32(base + BIRTH_KEY_TYPE, key_type);
        return;
    }
    e.mem.set_u32(base + NUM_BIRTH_KEYS, 0);
    e.mem.set_u32(base + BIRTH_KEYS, 0);
    e.mem.set_u32(base + BIRTH_KEY_TYPE, 0);
    e.mem.set_u8(base + BIRTH_KEY_SIZE, 0);
}

// Typed from 00c2bbd0
pub fn replace_emitter_active_keys(
    e: &mut Engine,
    this: Ptr,
    keys: u32,
    count: u32,
    key_type: u32,
) {
    let base = this.addr();
    let old = e.mem.u32(base + ACTIVE_KEYS);
    if old != 0 {
        // Exe indexes the birth-rate delete table (`011f38a0`) by the active key type here.
        let delete = key_function(e, BIRTH_KEY_DELETE_TABLE, e.mem.u32(base + ACTIVE_KEY_TYPE));
        e.call(delete, &args![old]);
    }
    if keys != 0 && count != 0 {
        let size = e.global::<u8>(ACTIVE_KEY_SIZES.wrapping_add(key_type));
        e.mem.set_u32(base + ACTIVE_KEYS, keys);
        e.mem.set_u8(base + ACTIVE_KEY_SIZE, size);
        e.mem.set_u32(base + NUM_ACTIVE_KEYS, count);
        e.mem.set_u32(base + ACTIVE_KEY_TYPE, key_type);
        return;
    }
    e.mem.set_u32(base + NUM_ACTIVE_KEYS, 0);
    e.mem.set_u32(base + ACTIVE_KEYS, 0);
    e.mem.set_u8(base + ACTIVE_KEY_SIZE, 0);
}

// Typed from 00c2bc30
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    let keys = e.mem.u32(base + BIRTH_KEYS);
    if keys != 0 {
        let delete = key_function(e, BIRTH_KEY_DELETE_TABLE, e.mem.u32(base + BIRTH_KEY_TYPE));
        e.call(delete, &args![keys]);
    }
    let keys = e.mem.u32(base + ACTIVE_KEYS);
    if keys != 0 {
        let delete = key_function(
            e,
            ACTIVE_KEY_DELETE_TABLE,
            e.mem.u32(base + ACTIVE_KEY_TYPE),
        );
        e.call(delete, &args![keys]);
    }
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d3d0,
        crate::nimain::object::destruct(e, this.cast())
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, base, OBJECT_SIZE);
    }
    this
}

// Typed from 00c2bc90
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let stream_addr = stream.addr();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d610,
        crate::nimain::object::load_binary(e, this, stream)
    );
    e.with_stack(0x10, |e, locals| {
        let birth_count = locals.addr();
        let active_count = locals.addr() + 4;
        let active_type = locals.addr() + 8;
        let word = locals.addr() + 0x0c;
        stream_read(e, stream_addr, birth_count, 4, 4, active_type);
        if e.mem.u32(birth_count) != 0 {
            stream_read(e, stream_addr, word, 4, 4, active_type);
            let key_type = e.mem.u32(word);
            let size = e.global::<u8>(BIRTH_KEY_SIZES.wrapping_add(key_type));
            let count = e.mem.u32(birth_count);
            e.mem.set_u8(word, size);
            let load = key_function(e, BIRTH_KEY_LOAD_TABLE, key_type);
            let keys = e.call(load, &args![stream_addr, count]).u32();
            let size_word = e.mem.u32(word);
            let fill = key_function(e, BIRTH_KEY_FILL_TABLE, key_type);
            let count = e.mem.u32(birth_count);
            e.call(fill, &args![keys, count, size_word]);
            let count = e.mem.u32(birth_count);
            typed_call!(
                FAMILY,
                0x00c2_bb70,
                replace_birth_rate_keys(e, this, keys, count, key_type)
            );
        }
        stream_read(e, stream_addr, active_count, 4, 4, word);
        if e.mem.u32(active_count) != 0 {
            let mut key_type = DEFAULT_ACTIVE_KEY_TYPE;
            if e.mem.u32(stream_addr + STREAM_VERSION) >= VERSION_ACTIVE_KEY_TYPE {
                stream_read(e, stream_addr, active_type, 4, 4, word);
                key_type = e.mem.u32(active_type);
            }
            let size = e.global::<u8>(ACTIVE_KEY_SIZES.wrapping_add(key_type));
            let count = e.mem.u32(active_count);
            e.mem.set_u8(word, size);
            let load = key_function(e, ACTIVE_KEY_LOAD_TABLE, key_type);
            let keys = e.call(load, &args![stream_addr, count]).u32();
            let size_word = e.mem.u32(word);
            let fill = key_function(e, ACTIVE_KEY_FILL_TABLE, key_type);
            let count = e.mem.u32(active_count);
            e.call(fill, &args![keys, count, size_word]);
            let count = e.mem.u32(active_count);
            typed_call!(
                FAMILY,
                0x00c2_bbd0,
                replace_emitter_active_keys(e, this, keys, count, key_type)
            );
        }
    });
}

// Typed from 00c2bdf0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    let stream_addr = stream.addr();
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, this, stream_addr)
    );
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        stream_write(e, stream_addr, base + NUM_BIRTH_KEYS, 4, slot);
        if e.mem.u32(base + NUM_BIRTH_KEYS) != 0 {
            stream_write(e, stream_addr, base + BIRTH_KEY_TYPE, 4, slot);
            let count = e.mem.u32(base + NUM_BIRTH_KEYS);
            let keys = e.mem.u32(base + BIRTH_KEYS);
            let save = key_function(e, BIRTH_KEY_SAVE_TABLE, e.mem.u32(base + BIRTH_KEY_TYPE));
            e.call(save, &args![stream_addr, keys, count]);
        }
        stream_write(e, stream_addr, base + NUM_ACTIVE_KEYS, 4, slot);
        let mut count = e.mem.u32(base + NUM_ACTIVE_KEYS);
        let mut index = 0u32;
        if count != 0 {
            loop {
                if count != 0 {
                    stream_write(e, stream_addr, base + ACTIVE_KEY_TYPE, 4, slot);
                    let count = e.mem.u32(base + NUM_ACTIVE_KEYS);
                    let keys = e.mem.u32(base + ACTIVE_KEYS);
                    let key_type = e.mem.u32(base + ACTIVE_KEY_TYPE);
                    let save = key_function(e, ACTIVE_KEY_SAVE_TABLE, key_type);
                    e.call(save, &args![stream_addr, keys, count]);
                }
                index += 1;
                count = e.mem.u32(base + NUM_ACTIVE_KEYS);
                if index >= count {
                    break;
                }
            }
        }
    });
}

// Typed from 00c2bf00
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let base = this.addr();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d6e0,
        crate::nimain::object::get_viewer_strings(e, this, strings.cast())
    );
    push_viewer_class_name(e, strings, RTTI);
    let count = e.mem.u32(base + NUM_BIRTH_KEYS);
    let text = viewer_u32(e, LABEL_NUM_BIRTH_KEYS, count);
    push_viewer_string(e, strings, text);
    let key_type_text = match e.mem.u32(base + BIRTH_KEY_TYPE) {
        1 => TEXT_LINKEY,
        2 => TEXT_BEZKEY,
        3 => TEXT_TCBKEY,
        _ => TEXT_UNKNOWN,
    };
    let text = viewer_str(e, LABEL_BIRTH_KEY_TYPE, Ptr::new(key_type_text));
    push_viewer_string(e, strings, text);
    let count = e.mem.u32(base + NUM_ACTIVE_KEYS);
    let text = viewer_u32(e, LABEL_NUM_ACTIVE_KEYS, count);
    push_viewer_string(e, strings, text);
}
