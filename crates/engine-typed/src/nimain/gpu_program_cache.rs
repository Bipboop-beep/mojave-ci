//! `NiGPUProgramCache`, its descriptor map, and fixed-string/resource set helpers
//! (`gamebryo-026`, 33 functions): directory validation/resolution, cache load/save/append,
//! entry serialization, constant pruning, lookup, map item lifecycle, and construction/teardown.

use super::helpers::{
    add_ref, assign_fixed_string, assign_ref_counted, binary_stream_io_one, cstr_equal,
    empty_fixed_string, low_u8, name_add_ref, name_release, ni_alloc, ni_free, ni_new,
    ni_sized_delete, release_and_clear, release_ref, INTERLOCKED_DECREMENT, INTERLOCKED_INCREMENT,
    NI_REF_OBJECT_VTABLE, REF_OBJECT_COUNT,
};
use super::string::cstr_len;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const NI_GPU_PROGRAM_CACHE_VTABLE: u32 = 0x0110_13b4;
const NI_GPU_PROGRAM_CACHE_SIZE: u32 = 0x3c;
const PROGRAM_DESC_VTABLE: u32 = 0x010f_0134;
const PROGRAM_DESC_SIZE: u32 = 0x18;
const MATERIAL_RESOURCE_SIZE: u32 = 0x2c;
const MAP_BASE_VTABLE: u32 = 0x0110_1378;
const MAP_VTABLE: u32 = 0x0110_1388;
const MAP_HASH_BUCKETS: u32 = 0x25;
const MAP_TABLE_BYTES: u32 = MAP_HASH_BUCKETS * 4;
const MAP_ITEM_SIZE: u32 = 0x0c;
const VALID_TARGETS_INITIAL_CAPACITY: u32 = 0x0a;

const FIELD_CACHED_PROGRAMS: u32 = 0x08;
const FIELD_FILE_NAME: u32 = 0x18;
const FIELD_WORKING_DIR: u32 = 0x1c;
const FIELD_PATH_AND_FILENAME: u32 = 0x20;
const FIELD_SHADER_PROFILE: u32 = 0x24;
const FIELD_VALID_TARGETS: u32 = 0x28;
const FIELD_VERSION: u32 = 0x34;
const FIELD_AUTO_WRITE: u32 = 0x38;
const FIELD_LOADED: u32 = 0x39;
const FIELD_LOCKED: u32 = 0x3a;

const PATH_BUFFER_BYTES: u32 = 0x104;
const LOAD_TEXT_BUFFER_BYTES: u32 = 0x200;
const PRUNE_FLAGS_BYTES: u32 = 0x400;
const FILE_BUFFER_BYTES: u32 = 0x8000;
const CACHE_FILE_VERSION: u32 = 5;

const VALIDATE_DIRECTORY_CELL: u32 = 0x011a_c230;
const OVERWRITE_DEPRECATED_CACHE_FILES: u32 = 0x011c_2fdd;
const TEXT_CACHE_FILE: u32 = 0x0110_1394;

/// Overridable `MemoryManager` singleton and allocator/deallocator.
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;

/// Unconverted callees remaining on `e.call`.
const GET_FIXED_STRING: u32 = 0x00a5_b690;

const SLOT_DELETE: u32 = 0x00;
const SLOT_FILE_IS_GOOD: u32 = 0x04;
const SLOT_FILE_POSITION: u32 = 0x0c;
const SLOT_FILE_SIZE: u32 = 0x1c;
const SLOT_PROGRAM_VAR_COUNT: u32 = 0x48;
const SLOT_PROGRAM_VAR_NAME: u32 = 0x4c;
const SLOT_GET_SHADER_PROFILE: u32 = 0x54;
const SLOT_GET_CODE_ID: u32 = 0x60;
const SLOT_GET_PLATFORM: u32 = 0x64;
const SLOT_SAVE: u32 = 0x6c;
const SLOT_CLEAR: u32 = 0x70;
const SLOT_COMPUTE_FULL_FILENAME: u32 = 0x80;
const SLOT_SAVE_ENTRY: u32 = 0x88;
const SLOT_LOAD_ENTRY: u32 = 0x8c;
const SLOT_SAVE_GPU_PROGRAM: u32 = 0x90;
const SLOT_LOAD_GPU_PROGRAM: u32 = 0x94;

const FRAME_TEXT_BUFFER: u32 = 0x54;

fn fixed_string(e: &mut Engine, text: u32) -> u32 {
    e.call(GET_FIXED_STRING, &args![text]).u32()
}

fn write_word(e: &mut Engine, stream: u32, value: u32) {
    e.with_stack(8, |e, local| {
        e.mem.set_u32(local.addr(), value);
        binary_stream_io_one(e, stream, true, local.addr(), 4, local.addr() + 4, 4);
    });
}

fn working_directory_ready(e: &mut Engine, this: u32) -> bool {
    let directory = e.mem.u32(this + FIELD_WORKING_DIR);
    if directory == empty_fixed_string(e) {
        return false;
    }
    if typed_call!(
        super::FAMILY,
        0x00aa_1ab0,
        validate_directory(e, Ptr::new(directory))
    ) {
        return true;
    }
    let directory = e.mem.u32(this + FIELD_WORKING_DIR);
    typed_call!(
        crate::shader::FAMILY,
        0x00aa_1bb0,
        crate::shader::d3d_renderer_misc::create_directory_recursive(e, directory)
    )
}

fn destroy_map_base(e: &mut Engine, map: Ptr, flags: u32) -> Ptr {
    let m = map.addr();
    e.mem.set_u32(m, MAP_BASE_VTABLE);
    typed_call!(
        crate::animation::FAMILY,
        0x00aa_01f0,
        crate::animation::controller_manager::fixed_string_map_remove_all(e, map)
    );
    let table = e.mem.u32(m + 8);
    ni_free(e, table);
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, map]);
    }
    map
}

fn save_handle(e: &mut Engine, file: Ptr, at: u32) {
    let text = e.mem.u32(at);
    typed_call!(
        super::FAMILY,
        0x00ee_9230,
        save_string(e, file, Ptr::new(text))
    );
}

fn load_entry_string(e: &mut Engine, stream: u32, frame: u32) {
    e.mem.set_u32(frame + 0x14, 0);
    binary_stream_io_one(e, stream, false, frame + 0x14, 4, frame + 0x10, 4);
    let length = e.mem.u32(frame + 0x14);
    if length == 0 {
        e.mem.set_u8(frame + FRAME_TEXT_BUFFER, 0);
        return;
    }
    binary_stream_io_one(
        e,
        stream,
        false,
        frame + FRAME_TEXT_BUFFER,
        length,
        frame + 0x10,
        1,
    );
    let length = e.mem.u32(frame + 0x14);
    e.mem.set_u8(
        frame
            .wrapping_add(FRAME_TEXT_BUFFER + 1)
            .wrapping_add(length),
        0,
    );
}

fn load_resource_string(
    e: &mut Engine,
    stream: u32,
    frame: u32,
    slot: u32,
    set_field: impl FnOnce(&mut Engine, Ptr),
) {
    load_entry_string(e, stream, frame);
    let handle = fixed_string(e, frame + FRAME_TEXT_BUFFER);
    e.mem.set_u32(frame + slot, handle);
    set_field(e, Ptr::new(frame + slot));
    let handle = e.mem.u32(frame + slot);
    name_release(e, handle);
}

fn read_entry_word(e: &mut Engine, stream: u32, frame: u32) -> u32 {
    binary_stream_io_one(e, stream, false, frame + 0x24, 4, frame + 0x10, 4);
    e.mem.u32(frame + 0x24)
}

// Typed from 00aa1ab0
pub fn validate_directory(e: &mut Engine, path: Ptr) -> bool {
    let target = e.global::<u32>(VALIDATE_DIRECTORY_CELL);
    e.call(target, &args![path]).bool()
}

// Typed from 00ee8a70
pub fn get_valid_compile_targets_for_platform(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_add(FIELD_VALID_TARGETS))
}

// Typed from 00ee8a80
pub fn get_shader_profile(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_add(FIELD_SHADER_PROFILE))
}

// Typed from 00ee8a90
pub fn get_working_directory(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_add(FIELD_WORKING_DIR))
}

// Typed from 00ee8aa0
pub fn is_loaded(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + FIELD_LOADED)
}

// Typed from 00ee8ab0
pub fn is_locked(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + FIELD_LOCKED)
}

// Typed from 00ee8ac0
pub fn map_get_first_pos(e: &mut Engine, map: Ptr) -> u32 {
    let size = e.mem.u32(map.addr() + 4);
    let table = e.mem.u32(map.addr() + 8);
    (0..size)
        .map(|index| e.mem.u32(table.wrapping_add(index.wrapping_mul(4))))
        .find(|item| *item != 0)
        .unwrap_or(0)
}

// Typed from 00ee8af0
pub fn set_working_directory(e: &mut Engine, this: Ptr, directory: Ptr) -> bool {
    let t = this.addr();
    let slot = t + FIELD_WORKING_DIR;
    let held = e.mem.u32(slot);
    name_add_ref(e, held);
    let given = e.mem.u32(directory.addr());
    let old = e.mem.u32(slot);
    let relative = given != empty_fixed_string(e)
        && typed_call!(
            crate::crt::FAMILY,
            0x00aa_2cc0,
            crate::crt::ni_path::is_relative(e, Ptr::new(given))
        );
    if relative {
        let made = e.with_stack(PATH_BUFFER_BYTES * 2, |e, buffers| {
            let current = buffers.addr();
            let absolute = current + PATH_BUFFER_BYTES;
            let got_cwd = typed_call!(
                crate::crt::FAMILY,
                0x00aa_2d10,
                crate::crt::ni_path::get_current_working_directory(
                    e,
                    Ptr::new(current),
                    PATH_BUFFER_BYTES
                )
            );
            if low_u8(got_cwd) == 0 {
                return false;
            }
            let given = e.mem.u32(directory.addr());
            let converted = typed_call!(
                crate::crt::FAMILY,
                0x00aa_2ba0,
                crate::crt::ni_path::convert_to_absolute(
                    e,
                    Ptr::new(absolute),
                    PATH_BUFFER_BYTES,
                    given,
                    current
                )
            );
            if converted == 0 {
                return false;
            }
            typed_call!(
                crate::animation::FAMILY,
                0x00a2_e750,
                crate::animation::controller_manager::fixed_string_assign_chars(
                    e,
                    Ptr::new(slot),
                    absolute
                )
            );
            true
        });
        if !made {
            name_release(e, old);
            return false;
        }
    } else {
        let given = e.mem.u32(directory.addr());
        assign_fixed_string(e, slot, given);
    }
    if old != e.mem.u32(slot) {
        e.vcall(t, SLOT_COMPUTE_FULL_FILENAME, &args![]);
    }
    name_release(e, old);
    true
}

// Typed from 00ee8c10
pub fn compute_full_filename(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let empty = empty_fixed_string(e);
    if e.mem.u32(t + FIELD_WORKING_DIR) == empty || e.mem.u32(t + FIELD_FILE_NAME) == empty {
        let old = e.mem.u32(t + FIELD_PATH_AND_FILENAME);
        if old != 0 {
            let handle = fixed_string(e, 0);
            e.mem.set_u32(t + FIELD_PATH_AND_FILENAME, handle);
            name_release(e, old);
        }
        e.mem.set_u8(t + FIELD_LOADED, 0);
        return;
    }
    let held = e.mem.u32(t + FIELD_PATH_AND_FILENAME);
    name_add_ref(e, held);
    let directory = e.mem.u32(t + FIELD_WORKING_DIR);
    let name = e.mem.u32(t + FIELD_FILE_NAME);
    let old = e.mem.u32(t + FIELD_PATH_AND_FILENAME);
    e.with_stack(PATH_BUFFER_BYTES, |e, buffer| {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_2ba0,
            crate::crt::ni_path::convert_to_absolute(e, buffer, PATH_BUFFER_BYTES, name, directory)
        );
        let current = e.mem.u32(t + FIELD_PATH_AND_FILENAME);
        if current != buffer.addr() {
            let handle = fixed_string(e, buffer.addr());
            e.mem.set_u32(t + FIELD_PATH_AND_FILENAME, handle);
            name_release(e, current);
        }
    });
    if old != e.mem.u32(t + FIELD_PATH_AND_FILENAME) {
        e.vcall(t, SLOT_CLEAR, &args![]);
    }
    name_release(e, old);
}

// Typed from 00ee8d20
pub fn ensure_working_directory(e: &mut Engine, this: Ptr) -> bool {
    working_directory_ready(e, this.addr())
}

// Typed from 00ee8d60
pub fn append_entry(e: &mut Engine, this: Ptr, desc: Ptr, name: Ptr) -> u8 {
    let t = this.addr();
    let path = e.mem.u32(t + FIELD_PATH_AND_FILENAME);
    if path == empty_fixed_string(e) {
        return 0;
    }
    let readable = typed_call!(
        crate::crt::FAMILY,
        0x00aa_1a30,
        crate::crt::ni_file::access(e, path, 0)
    );
    if !readable {
        let path = e.mem.u32(t + FIELD_PATH_AND_FILENAME);
        let writable = typed_call!(
            crate::crt::FAMILY,
            0x00aa_1a30,
            crate::crt::ni_file::access(e, path, 1)
        );
        if !writable || !e.vcall(t, SLOT_SAVE, &args![]).bool() {
            return 0;
        }
    }
    let path = e.mem.u32(t + FIELD_PATH_AND_FILENAME);
    let file = typed_call!(
        crate::crt::FAMILY,
        0x00aa_1a20,
        crate::crt::ni_file::get_file(e, path, 2, FILE_BUFFER_BYTES)
    );
    if file == 0 {
        return 0;
    }
    if e.vcall(file, SLOT_FILE_IS_GOOD, &args![]).u8() != 1 {
        e.vcall(file, SLOT_DELETE, &args![1u32]);
        return 0;
    }
    let saved = e.vcall(t, SLOT_SAVE_ENTRY, &args![file, desc, name]).u8();
    e.vcall(file, SLOT_DELETE, &args![1u32]);
    saved
}

// Typed from 00ee8e10
pub fn string_set_remove_all(e: &mut Engine, set: Ptr) {
    let s = set.addr();
    let mut index = 0u32;
    while index < e.mem.u32(s + 4) {
        let slot = e.mem.u32(s).wrapping_add(index.wrapping_mul(4));
        let old = e.mem.u32(slot);
        if old != 0 {
            let handle = fixed_string(e, 0);
            e.mem.set_u32(slot, handle);
            name_release(e, old);
        }
        index += 1;
    }
    e.mem.set_u32(s + 8, 0);
}

// Typed from 00ee8e70
pub fn clear(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(
        crate::animation::FAMILY,
        0x00aa_01f0,
        crate::animation::controller_manager::fixed_string_map_remove_all(
            e,
            Ptr::new(this.addr() + FIELD_CACHED_PROGRAMS)
        )
    );
    e.mem.set_u8(this.addr() + FIELD_LOADED, 0);
    true
}

// Typed from 00ee8e90
pub fn map_get_at(e: &mut Engine, map: Ptr, key: Ptr, value: Ptr) -> bool {
    let handle = e.mem.u32(key.addr());
    let bucket = handle % e.mem.u32(map.addr() + 4);
    let table = e.mem.u32(map.addr() + 8);
    let mut item = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
    while item != 0 {
        if handle == e.mem.u32(item + 4) {
            let found = e.mem.u32(item + 8);
            assign_ref_counted(e, value.addr(), found);
            return true;
        }
        item = e.mem.u32(item);
    }
    false
}

// Typed from 00ee8f10
pub fn map_get_next(e: &mut Engine, map: Ptr, position: Ptr, key: Ptr, value: Ptr) {
    let item = e.mem.u32(position.addr());
    let handle = e.mem.u32(item + 4);
    assign_fixed_string(e, key.addr(), handle);
    let found = e.mem.u32(item + 8);
    assign_ref_counted(e, value.addr(), found);
    let next = e.mem.u32(item);
    if next != 0 {
        e.mem.set_u32(position.addr(), next);
        return;
    }
    let size = e.mem.u32(map.addr() + 4);
    let mut bucket = e.mem.u32(item + 4) % size + 1;
    let table = e.mem.u32(map.addr() + 8);
    while bucket < size {
        let candidate = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
        if candidate != 0 {
            e.mem.set_u32(position.addr(), candidate);
            return;
        }
        bucket += 1;
    }
    e.mem.set_u32(position.addr(), 0);
}

// Typed from 00ee8fe0
pub fn resource_set_remove_at(e: &mut Engine, set: Ptr, index: u32) {
    let s = set.addr();
    let mut position = index;
    while position < e.mem.u32(s + 8).wrapping_sub(1) {
        let slot = e.mem.u32(s).wrapping_add(position.wrapping_mul(4));
        let current = e.mem.u32(slot);
        if current != e.mem.u32(slot + 4) {
            release_ref(e, current);
            // Re-read after releasing `current` to match the exe's load order.
            let next = e.mem.u32(slot + 4);
            e.mem.set_u32(slot, next);
            if next != 0 {
                add_ref(e, next);
            }
        }
        position += 1;
    }
    let used = e.mem.u32(s + 8).wrapping_sub(1);
    e.mem.set_u32(s + 8, used);
    let slot = e.mem.u32(s).wrapping_add(used.wrapping_mul(4));
    release_and_clear(e, slot);
}

// Typed from 00ee9070
pub fn map_base_scalar_deleting_destructor(e: &mut Engine, map: Ptr, flags: u32) -> Ptr {
    destroy_map_base(e, map, flags)
}

// Typed from 00ee90b0
pub fn map_scalar_deleting_destructor(e: &mut Engine, map: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(map.addr(), MAP_VTABLE);
    typed_call!(
        crate::animation::FAMILY,
        0x00aa_01f0,
        crate::animation::controller_manager::fixed_string_map_remove_all(e, map)
    );
    // Exe inlines the base map teardown rather than calling 00ee9070.
    destroy_map_base(e, map, flags)
}

// Typed from 00ee90f0
pub fn prune_unused_constants(e: &mut Engine, _this: Ptr, program: Ptr, resources: Ptr) -> bool {
    let p = program.addr();
    let r = resources.addr();
    let used = e.mem.u32(r + 8);
    e.with_stack(PRUNE_FLAGS_BYTES, |e, flags| {
        let flags = flags.addr();
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, flags, 0, PRUNE_FLAGS_BYTES)
        );
        let mut variable = 0u32;
        if e.vcall(p, SLOT_PROGRAM_VAR_COUNT, &args![]).u32() != 0 {
            loop {
                let name = e.vcall(p, SLOT_PROGRAM_VAR_NAME, &args![variable]).u32();
                for index in 0..used {
                    let resource = e.mem.u32(e.mem.u32(r).wrapping_add(index.wrapping_mul(4)));
                    if resource == 0 {
                        continue;
                    }
                    let handle_ptr = typed_call!(
                        super::FAMILY,
                        0x00ee_a510,
                        super::material_resource::get_variable(e, Ptr::new(resource))
                    );
                    let handle = e.mem.u32(handle_ptr.addr());
                    if handle == name || (name != 0 && handle != 0 && cstr_equal(e, handle, name)) {
                        e.mem.set_u8(flags.wrapping_add(index), 1);
                        break;
                    }
                }
                variable += 1;
                if variable >= e.vcall(p, SLOT_PROGRAM_VAR_COUNT, &args![]).u32() {
                    break;
                }
            }
        }
        let mut index = i32::from_ne_bytes(used.wrapping_sub(1).to_ne_bytes());
        while index >= 0 {
            let slot = u32::from_ne_bytes(index.to_ne_bytes());
            if e.mem.u8(flags.wrapping_add(slot)) == 0 {
                typed_call!(
                    super::FAMILY,
                    0x00ee_8fe0,
                    resource_set_remove_at(e, resources, slot)
                );
            }
            index -= 1;
        }
    });
    true
}

// Typed from 00ee9230
pub fn save_string(e: &mut Engine, stream: Ptr, text: Ptr) -> bool {
    let s = stream.addr();
    if text.is_null() {
        write_word(e, s, 0);
        return true;
    }
    let length = cstr_len(e, text.addr()) + 1;
    write_word(e, s, length);
    e.with_stack(4, |e, size| {
        binary_stream_io_one(e, s, true, text.addr(), length, size.addr(), 1);
    });
    true
}

// Typed from 00ee92d0
pub fn load_string(e: &mut Engine, stream: Ptr, buffer: Ptr, size: u32) -> bool {
    if size == 0 || buffer.is_null() {
        return false;
    }
    let s = stream.addr();
    let b = buffer.addr();
    let length = e.with_stack(8, |e, words| {
        let w = words.addr();
        e.mem.set_u32(w, 0);
        binary_stream_io_one(e, s, false, w, 4, w + 4, 4);
        e.mem.u32(w)
    });
    if length == 0 {
        e.mem.set_u8(b, 0);
        return true;
    }
    typed_call!(
        crate::geometry::FAMILY,
        0x00a8_d8b0,
        crate::geometry::nimain_image::stream_read_plain(e, stream, buffer, length)
    );
    // Exe writes the trailing NUL one byte past `length`.
    e.mem.set_u8(b.wrapping_add(length).wrapping_add(1), 0);
    true
}

// Typed from 00ee9350
pub fn load(e: &mut Engine, this: Ptr) -> bool {
    let t = this.addr();
    if !working_directory_ready(e, t) {
        return false;
    }
    if e.mem.u8(t + FIELD_LOADED) != 0 {
        return true;
    }
    let path = e.mem.u32(t + FIELD_PATH_AND_FILENAME);
    let file = typed_call!(
        crate::crt::FAMILY,
        0x00aa_1a20,
        crate::crt::ni_file::get_file(e, path, 0, FILE_BUFFER_BYTES)
    );
    if file == 0 {
        return false;
    }
    let delete = |e: &mut Engine| {
        e.vcall(file, SLOT_DELETE, &args![1u32]);
    };
    if e.vcall(file, SLOT_FILE_IS_GOOD, &args![]).u8() != 1 {
        delete(e);
        return false;
    }
    e.with_stack(0x20c, |e, frame| {
        let f = frame.addr();
        let buffer = f + 0x0c;
        let length = cstr_len(e, TEXT_CACHE_FILE) + 1;
        typed_call!(
            crate::geometry::FAMILY,
            0x00a8_d8b0,
            crate::geometry::nimain_image::stream_read_plain(
                e,
                Ptr::new(file),
                Ptr::new(buffer),
                length
            )
        );
        let header_diff = typed_call!(
            crate::crt::FAMILY,
            0x00aa_1360,
            crate::crt::ni_system::ni_stricmp(e, buffer, TEXT_CACHE_FILE)
        );
        if header_diff != 0 {
            delete(e);
            return false;
        }
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x00a5_7580,
            crate::animation::text_key::stream_read_byte(
                e,
                crate::word_as(file),
                crate::word_as(f + 7)
            )
        );
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x00a5_75b0,
            crate::animation::text_key::stream_read_word(
                e,
                crate::word_as(file),
                crate::word_as(f + 8)
            )
        );
        if e.mem.u32(f + 8) < CACHE_FILE_VERSION {
            delete(e);
            if e.mem.u8(OVERWRITE_DEPRECATED_CACHE_FILES) != 0 {
                e.vcall(t, SLOT_SAVE, &args![]);
            }
            return false;
        }
        for slot in [SLOT_GET_PLATFORM, SLOT_GET_CODE_ID, SLOT_GET_SHADER_PROFILE] {
            typed_call!(
                super::FAMILY,
                0x00ee_92d0,
                load_string(e, Ptr::new(file), Ptr::new(buffer), LOAD_TEXT_BUFFER_BYTES)
            );
            let mut expected = e.vcall(t, slot, &args![]).u32();
            if slot == SLOT_GET_SHADER_PROFILE {
                expected = e.mem.u32(expected);
            }
            let diff = typed_call!(
                crate::crt::FAMILY,
                0x00aa_1360,
                crate::crt::ni_system::ni_stricmp(e, buffer, expected)
            );
            if diff != 0 {
                delete(e);
                return false;
            }
        }
        let mut stale = false;
        let mut size = e.vcall(file, SLOT_FILE_SIZE, &args![]).u32();
        while e.vcall(file, SLOT_FILE_POSITION, &args![]).u32() < size {
            e.mem.set_u8(f + 6, 0);
            if !e.vcall(t, SLOT_LOAD_ENTRY, &args![file, f + 6]).bool() {
                delete(e);
                return false;
            }
            if e.mem.u8(f + 6) != 0 {
                stale = true;
            }
            size = e.vcall(file, SLOT_FILE_SIZE, &args![]).u32();
        }
        delete(e);
        e.mem.set_u8(t + FIELD_LOADED, 1);
        if stale && e.mem.u8(OVERWRITE_DEPRECATED_CACHE_FILES) != 0 {
            e.vcall(t, SLOT_SAVE, &args![]);
        }
        true
    })
}

// Typed from 00ee9620
pub fn save(e: &mut Engine, this: Ptr) -> bool {
    let t = this.addr();
    if !working_directory_ready(e, t) {
        return false;
    }
    let path = e.mem.u32(t + FIELD_PATH_AND_FILENAME);
    let file = typed_call!(
        crate::crt::FAMILY,
        0x00aa_1a20,
        crate::crt::ni_file::get_file(e, path, 1, FILE_BUFFER_BYTES)
    );
    if file == 0 || e.vcall(file, SLOT_FILE_IS_GOOD, &args![]).u8() != 1 {
        return false;
    }
    let length = cstr_len(e, TEXT_CACHE_FILE) + 1;
    let _: u32 = typed_call!(
        crate::shader::FAMILY,
        0x00e9_84d0,
        crate::shader::d3d_vb_blocks::stream_invoke_and_advance(e, file, TEXT_CACHE_FILE, length)
    );
    e.with_stack(8, |e, locals| {
        let l = locals.addr();
        e.mem.set_u8(l, 1);
        binary_stream_io_one(e, file, true, l, 1, l + 4, 1);
    });
    write_word(e, file, CACHE_FILE_VERSION);
    let platform = e.vcall(t, SLOT_GET_PLATFORM, &args![]).u32();
    typed_call!(
        super::FAMILY,
        0x00ee_9230,
        save_string(e, Ptr::new(file), Ptr::new(platform))
    );
    let code = e.vcall(t, SLOT_GET_CODE_ID, &args![]).u32();
    typed_call!(
        super::FAMILY,
        0x00ee_9230,
        save_string(e, Ptr::new(file), Ptr::new(code))
    );
    let profile = e.vcall(t, SLOT_GET_SHADER_PROFILE, &args![]).u32();
    let profile = e.mem.u32(profile);
    typed_call!(
        super::FAMILY,
        0x00ee_9230,
        save_string(e, Ptr::new(file), Ptr::new(profile))
    );
    let map = Ptr::new(t + FIELD_CACHED_PROGRAMS);
    let first = typed_call!(super::FAMILY, 0x00ee_8ac0, map_get_first_pos(e, map));
    e.with_stack(0x0c, |e, locals| {
        let l = locals.addr();
        e.mem.set_u32(l + 8, first);
        while e.mem.u32(l + 8) != 0 {
            let empty = empty_fixed_string(e);
            e.mem.set_u32(l, empty);
            e.mem.set_u32(l + 4, 0);
            typed_call!(
                super::FAMILY,
                0x00ee_8f10,
                map_get_next(e, map, Ptr::new(l + 8), Ptr::new(l), Ptr::new(l + 4))
            );
            let desc = e.mem.u32(l + 4);
            e.vcall(t, SLOT_SAVE_ENTRY, &args![file, desc, l]);
            let key = e.mem.u32(l);
            name_release(e, key);
            release_ref(e, desc);
        }
    });
    e.vcall(file, SLOT_DELETE, &args![1u32]);
    true
}

// Typed from 00ee97e0
pub fn save_entry(e: &mut Engine, this: Ptr, file: Ptr, desc: Ptr, name: Ptr) -> bool {
    let t = this.addr();
    let f = file.addr();
    let d = desc.addr();
    e.with_stack(4, |e, size| {
        binary_stream_io_one(e, f, true, t + FIELD_VERSION, 4, size.addr(), 4);
    });
    let handle = e.mem.u32(name.addr());
    typed_call!(
        super::FAMILY,
        0x00ee_9230,
        save_string(e, file, Ptr::new(handle))
    );
    let program = e.mem.u32(d + 8);
    if !e
        .vcall(t, SLOT_SAVE_GPU_PROGRAM, &args![file, program])
        .bool()
    {
        return false;
    }
    let count = e.mem.u32(d + 0x14);
    write_word(e, f, count);
    for index in 0..count {
        let resource = Ptr::new(
            e.mem
                .u32(e.mem.u32(d + 0x0c).wrapping_add(index.wrapping_mul(4))),
        );
        let at = typed_call!(
            crate::animation::FAMILY,
            0x00a6_2660,
            crate::animation::bspline::degree3_basis(e, resource)
        );
        save_handle(e, file, at.addr());
        let at = typed_call!(super::FAMILY, 0x00ee_a4f0, resource_field_0c(e, resource));
        save_handle(e, file, at.addr());
        let at = typed_call!(super::FAMILY, 0x00ee_a500, resource_field_10(e, resource));
        save_handle(e, file, at.addr());
        let at = typed_call!(
            super::FAMILY,
            0x00ee_a510,
            super::material_resource::get_variable(e, resource)
        );
        save_handle(e, file, at.addr());
        let at = typed_call!(
            crate::dispatch::FAMILY,
            0x00ee_a520,
            crate::dispatch::lifecycle::ni_material_resource_get_field_18(e, resource)
        );
        save_handle(e, file, at.addr());

        let w0 = engine_core::typed_call!(crate::shader::FAMILY, 0x00be_0ad0, crate::shader::program_creator_hlsl::get_creator(e, crate::word_as(resource)); registers resource).u32();
        write_word(e, f, w0);
        let w1 = typed_call!(
            crate::shader::FAMILY,
            0x00aa_1ac0,
            crate::shader::d3d_shader::get_field_20(e, resource)
        );
        write_word(e, f, w1);
        let w2 = typed_call!(
            crate::havok::FAMILY,
            0x00db_bc00,
            crate::havok::records::get_hk_data_array_native_element_type(e, resource)
        );
        write_word(e, f, w2);
        let w3 = typed_call!(
            crate::dispatch::FAMILY,
            0x00ee_a530,
            crate::dispatch::lifecycle::get_field_28(e, resource)
        );
        write_word(e, f, w3);
    }
    true
}

// Typed from 00ee99b0
pub fn map_new_item(e: &mut Engine, _this: Ptr) -> Ptr {
    let item = e
        .call(
            MEMORY_MANAGER_ALLOCATE,
            &args![MEMORY_MANAGER, MAP_ITEM_SIZE],
        )
        .u32();
    if item == 0 {
        e.mem.set_u32(4, 0);
        return Ptr::NULL;
    }
    e.mem.set_u32(item + 8, 0);
    e.mem.set_u32(item + 4, 0);
    Ptr::new(item)
}

// Typed from 00ee99d0
pub fn map_delete_item(e: &mut Engine, _this: Ptr, item: Ptr) {
    let i = item.addr();
    let key = e.mem.u32(i.wrapping_add(4));
    if key != 0 {
        let handle = fixed_string(e, 0);
        e.mem.set_u32(i.wrapping_add(4), handle);
        name_release(e, key);
    }
    release_and_clear(e, i.wrapping_add(8));
    if i != 0 {
        let value = e.mem.u32(i + 8);
        release_ref(e, value);
        let key = e.mem.u32(i + 4);
        name_release(e, key);
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, item]);
    }
}

// Typed from 00ee9a60
pub fn destruct(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, NI_GPU_PROGRAM_CACHE_VTABLE);
    typed_call!(
        super::FAMILY,
        0x00ee_8e10,
        string_set_remove_all(e, Ptr::new(t + FIELD_VALID_TARGETS))
    );
    let strings = e.mem.u32(t + FIELD_VALID_TARGETS);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a6_44a0,
        crate::dispatch::unplaced_b_g2::fixed_string_array_free(e, crate::word_as(strings))
    );
    for offset in [
        FIELD_SHADER_PROFILE,
        FIELD_PATH_AND_FILENAME,
        FIELD_WORKING_DIR,
        FIELD_FILE_NAME,
    ] {
        let handle = e.mem.u32(t + offset);
        name_release(e, handle);
    }
    let map = Ptr::new(t + FIELD_CACHED_PROGRAMS);
    e.mem.set_u32(map.addr(), MAP_VTABLE);
    typed_call!(
        crate::animation::FAMILY,
        0x00aa_01f0,
        crate::animation::controller_manager::fixed_string_map_remove_all(e, map)
    );
    e.mem.set_u32(map.addr(), MAP_BASE_VTABLE);
    typed_call!(
        crate::animation::FAMILY,
        0x00aa_01f0,
        crate::animation::controller_manager::fixed_string_map_remove_all(e, map)
    );
    let table = e.mem.u32(map.addr() + 8);
    ni_free(e, table);
    e.mem.set_u32(t, NI_REF_OBJECT_VTABLE);
    e.call(INTERLOCKED_DECREMENT, &args![REF_OBJECT_COUNT]);
}

// Typed from 00ee9b10
pub fn find_cached_program(e: &mut Engine, this: Ptr, name: Ptr, resources: Ptr) -> Ptr {
    let t = this.addr();
    let handle = if name.is_null() {
        empty_fixed_string(e)
    } else {
        fixed_string(e, name.addr())
    };
    let program = e.with_stack(8, |e, locals| {
        let l = locals.addr();
        e.mem.set_u32(l, handle);
        e.mem.set_u32(l + 4, 0);
        let map = Ptr::new(t + FIELD_CACHED_PROGRAMS);
        let found = typed_call!(
            super::FAMILY,
            0x00ee_8e90,
            map_get_at(e, map, Ptr::new(l), Ptr::new(l + 4))
        );
        if !found {
            let desc = e.mem.u32(l + 4);
            release_ref(e, desc);
            return 0;
        }
        let desc = e.mem.u32(l + 4);
        let mut index = 0u32;
        while index < e.mem.u32(desc + 0x14) {
            let entry = e.mem.u32(desc + 0x0c).wrapping_add(index.wrapping_mul(4));
            typed_call!(
                crate::shader::FAMILY,
                0x00e8_ea60,
                crate::shader::d3d_program_cache::resource_set_add(e, resources, entry)
            );
            index += 1;
        }
        let program = e.mem.u32(desc + 8);
        release_ref(e, desc);
        program
    });
    name_release(e, handle);
    Ptr::new(program)
}

// Typed from 00ee9bf0
pub fn construct(e: &mut Engine, this: Ptr, version: u32, auto_write: u32, locked: u32) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, NI_REF_OBJECT_VTABLE);
    e.mem.set_u32(t + 4, 0);
    e.call(INTERLOCKED_INCREMENT, &args![REF_OBJECT_COUNT]);
    e.mem.set_u32(t, NI_GPU_PROGRAM_CACHE_VTABLE);
    let map = t + FIELD_CACHED_PROGRAMS;
    e.mem.set_u32(map, MAP_BASE_VTABLE);
    e.mem.set_u32(map + 4, MAP_HASH_BUCKETS);
    e.mem.set_u32(map + 0x0c, 0);
    let table = ni_alloc(e, MAP_TABLE_BYTES);
    e.mem.set_u32(map + 8, table);
    let bytes = e.mem.u32(map + 4).wrapping_mul(4);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, table, 0, bytes)
    );
    e.mem.set_u32(map, MAP_VTABLE);
    for offset in [
        FIELD_FILE_NAME,
        FIELD_WORKING_DIR,
        FIELD_PATH_AND_FILENAME,
        FIELD_SHADER_PROFILE,
    ] {
        let empty = empty_fixed_string(e);
        e.mem.set_u32(t + offset, empty);
    }
    let strings = typed_call!(
        super::FAMILY,
        0x00a6_3ae0,
        super::stream::new_fixed_strings(e, VALID_TARGETS_INITIAL_CAPACITY)
    );
    e.mem.set_u32(t + FIELD_VALID_TARGETS, strings);
    e.mem.set_u32(t + FIELD_VALID_TARGETS + 8, 0);
    e.mem
        .set_u32(t + FIELD_VALID_TARGETS + 4, VALID_TARGETS_INITIAL_CAPACITY);
    e.mem.set_u32(t + FIELD_VERSION, version);
    e.mem.set_u8(t + FIELD_LOADED, 0);
    e.mem.set_u8(t + FIELD_AUTO_WRITE, low_u8(auto_write));
    e.mem.set_u8(t + FIELD_LOCKED, low_u8(locked));
    this
}

// Typed from 00ee9ca0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00ee_9a60, destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), NI_GPU_PROGRAM_CACHE_SIZE);
    }
    this
}

// Typed from 00ee9cc0
pub fn load_entry(e: &mut Engine, this: Ptr, stream: Ptr, flag: Ptr) -> bool {
    let s = stream.addr();
    e.with_stack(0x258, |e, frame| {
        let f = frame.addr();
        e.mem.set_u32(f + 0x30, flag.addr());
        e.mem.set_u32(f + 0x28, this.addr());
        binary_stream_io_one(e, s, false, f + 0x4c, 4, f + 0x1c, 4);
        e.mem.set_u32(f + 0x18, 0);
        binary_stream_io_one(e, s, false, f + 0x18, 4, f + 0x1c, 4);
        let length = e.mem.u32(f + 0x18);
        if length == 0 {
            e.mem.set_u8(f + FRAME_TEXT_BUFFER, 0);
        } else {
            typed_call!(
                crate::geometry::FAMILY,
                0x00a8_d8b0,
                crate::geometry::nimain_image::stream_read_plain(
                    e,
                    stream,
                    Ptr::new(f + FRAME_TEXT_BUFFER),
                    length
                )
            );
            let length = e.mem.u32(f + 0x18);
            e.mem.set_u8(
                f.wrapping_add(FRAME_TEXT_BUFFER + 1).wrapping_add(length),
                0,
            );
        }
        let name = fixed_string(e, f + FRAME_TEXT_BUFFER);
        e.mem.set_u32(f + 0x2c, name);
        e.mem.set_u8(f + 0x20, 0);
        let t = this.addr();
        if e.mem.u32(f + 0x4c) != e.mem.u32(t + FIELD_VERSION) {
            let out = e.mem.u32(f + 0x30);
            e.mem.set_u8(out, 1);
            e.mem.set_u8(f + 0x20, 1);
        }
        e.mem.set_u32(f + 0x18, 0);
        e.mem.set_u32(f + 0x50, t + FIELD_CACHED_PROGRAMS);
        let duplicate = typed_call!(
            super::FAMILY,
            0x00ee_8e90,
            map_get_at(
                e,
                Ptr::new(t + FIELD_CACHED_PROGRAMS),
                Ptr::new(f + 0x2c),
                Ptr::new(f + 0x18)
            )
        );
        if duplicate {
            e.mem.set_u8(f + 0x20, 1);
        }
        let found = e.mem.u32(f + 0x18);
        release_ref(e, found);
        e.mem.set_u32(f + 0x18, 0);
        if e.mem.u8(f + 0x20) == 0 {
            let desc = ni_new(e, PROGRAM_DESC_SIZE);
            if desc != 0 {
                e.mem.set_u32(desc, NI_REF_OBJECT_VTABLE);
                e.mem.set_u32(desc + 4, 0);
                e.call(INTERLOCKED_INCREMENT, &args![REF_OBJECT_COUNT]);
                e.mem.set_u32(desc, PROGRAM_DESC_VTABLE);
                for offset in [8u32, 0x0c, 0x10, 0x14] {
                    e.mem.set_u32(desc + offset, 0);
                }
            }
            e.mem.set_u32(f + 0x18, desc);
        }
        let t = e.mem.u32(f + 0x28);
        let skip = e.mem.u8(f + 0x20);
        e.mem.set_u32(f + 0x3c, 0);
        if !e
            .vcall(
                t,
                SLOT_LOAD_GPU_PROGRAM,
                &args![s, f + 0x2c, f + 0x3c, u32::from(skip)],
            )
            .bool()
        {
            let name = e.mem.u32(f + 0x2c);
            name_release(e, name);
            return false;
        }
        if e.mem.u8(f + 0x20) == 0 {
            let desc = e.mem.u32(f + 0x18);
            let program = e.mem.u32(f + 0x3c);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a5_f860,
                crate::dispatch::methods::interlocked_decrement_initialize(
                    e,
                    Ptr::new(desc.wrapping_add(8)),
                    Ptr::new(program)
                )
            );
        }
        e.mem.set_u32(f + 0x34, 0);
        binary_stream_io_one(e, s, false, f + 0x34, 4, f + 0x1c, 4);
        e.mem.set_u32(f + 0x1c, 0);
        while e.mem.u32(f + 0x1c) < e.mem.u32(f + 0x34) {
            if e.mem.u8(f + 0x20) != 0 {
                for _ in 0..5 {
                    load_entry_string(e, s, f);
                }
                for _ in 0..4 {
                    binary_stream_io_one(e, s, false, f + 0x28, 4, f + 0x10, 4);
                }
            } else {
                let block = ni_new(e, MATERIAL_RESOURCE_SIZE);
                let resource = if block == 0 {
                    0
                } else {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00ee_a580,
                        crate::dispatch::runtime_objects::ni_material_resource_construct(
                            e,
                            Ptr::new(block)
                        )
                    )
                    .addr()
                };
                load_resource_string(e, s, f, 0x38, |e, handle_slot| {
                    typed_call!(
                        super::FAMILY,
                        0x00a5_b950,
                        super::object_net::set_name(e, Ptr::new(resource), handle_slot)
                    );
                });
                load_resource_string(e, s, f, 0x40, |e, handle_slot| {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00ee_a650,
                        crate::dispatch::object_callbacks::ni_fixed_string_update_argument(
                            e,
                            Ptr::new(resource),
                            handle_slot
                        )
                    );
                });
                load_resource_string(e, s, f, 0x44, |e, handle_slot| {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00ee_a690,
                        crate::dispatch::object_callbacks::ni_fixed_string_update_argument_2(
                            e,
                            Ptr::new(resource),
                            handle_slot
                        )
                    );
                });
                load_resource_string(e, s, f, 0x48, |e, handle_slot| {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00ee_a6d0,
                        crate::dispatch::object_callbacks::ni_fixed_string_update_argument_3(
                            e,
                            Ptr::new(resource),
                            handle_slot
                        )
                    );
                });
                load_resource_string(e, s, f, 0x30, |e, handle_slot| {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00ee_a710,
                        crate::dispatch::object_callbacks::ni_fixed_string_update_argument_4(
                            e,
                            Ptr::new(resource),
                            handle_slot
                        )
                    );
                });

                let w0 = read_entry_word(e, s, f);
                typed_call!(
                    crate::shader::FAMILY,
                    0x00ee_a540,
                    crate::shader::d3d_shader_interface::set_d3d_render_state(
                        e,
                        Ptr::new(resource),
                        w0
                    )
                );
                let w1 = read_entry_word(e, s, f);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00ee_a550,
                    crate::dispatch::lifecycle::ni_material_resource_set_field_20(
                        e,
                        Ptr::new(resource),
                        w1
                    )
                );
                let w2 = read_entry_word(e, s, f);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00ee_a560,
                    crate::dispatch::lifecycle::ni_material_resource_set_field_24(
                        e,
                        Ptr::new(resource),
                        w2
                    )
                );
                let w3 = read_entry_word(e, s, f);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00ee_a570,
                    crate::dispatch::lifecycle::ni_material_resource_set_field_28(
                        e,
                        Ptr::new(resource),
                        w3
                    )
                );

                e.mem.set_u32(f + 0x10, resource);
                if resource != 0 {
                    add_ref(e, resource);
                }
                let desc = e.mem.u32(f + 0x18);
                typed_call!(
                    crate::shader::FAMILY,
                    0x00e8_ea60,
                    crate::shader::d3d_program_cache::resource_set_add(
                        e,
                        Ptr::new(desc.wrapping_add(0x0c)),
                        f + 0x10,
                    )
                );
                release_ref(e, resource);
            }
            let next = e.mem.u32(f + 0x1c) + 1;
            e.mem.set_u32(f + 0x1c, next);
        }
        if e.mem.u8(f + 0x20) == 0 {
            let desc = e.mem.u32(f + 0x18);
            if e.mem.u32(desc.wrapping_add(8)) != 0 {
                add_ref(e, desc);
                let map = e.mem.u32(f + 0x50);
                typed_call!(
                    crate::shader::FAMILY,
                    0x00e8_e1d0,
                    crate::shader::d3d_program_cache::program_map_set_at(
                        e,
                        Ptr::new(map),
                        f + 0x2c,
                        desc,
                    )
                );
            }
        }
        let name = e.mem.u32(f + 0x2c);
        name_release(e, name);
        true
    })
}

// Typed from 00eea4f0
pub fn resource_field_0c(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_add(0x0c))
}

// Typed from 00eea500
pub fn resource_field_10(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_add(0x10))
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_1ab0, validate_directory(Ptr) -> bool),
        entry!(0x00ee_8a70, get_valid_compile_targets_for_platform(Ptr) -> Ptr),
        entry!(0x00ee_8a80, get_shader_profile(Ptr) -> Ptr),
        entry!(0x00ee_8a90, get_working_directory(Ptr) -> Ptr),
        entry!(0x00ee_8aa0, is_loaded(Ptr) -> u8),
        entry!(0x00ee_8ab0, is_locked(Ptr) -> u8),
        entry!(0x00ee_8ac0, map_get_first_pos(Ptr) -> u32),
        entry!(0x00ee_8af0, set_working_directory(Ptr, Ptr) -> bool),
        entry!(0x00ee_8c10, compute_full_filename(Ptr)),
        entry!(0x00ee_8d20, ensure_working_directory(Ptr) -> bool),
        entry!(0x00ee_8d60, append_entry(Ptr, Ptr, Ptr) -> u8),
        entry!(0x00ee_8e10, string_set_remove_all(Ptr)),
        entry!(0x00ee_8e70, clear(Ptr) -> bool),
        entry!(0x00ee_8e90, map_get_at(Ptr, Ptr, Ptr) -> bool),
        entry!(0x00ee_8f10, map_get_next(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00ee_8fe0, resource_set_remove_at(Ptr, u32)),
        entry!(0x00ee_9070, map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ee_90b0, map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ee_90f0, prune_unused_constants(Ptr, Ptr, Ptr) -> bool),
        entry!(0x00ee_9230, save_string(Ptr, Ptr) -> bool),
        entry!(0x00ee_92d0, load_string(Ptr, Ptr, u32) -> bool),
        entry!(0x00ee_9350, load(Ptr) -> bool),
        entry!(0x00ee_9620, save(Ptr) -> bool),
        entry!(0x00ee_97e0, save_entry(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00ee_99b0, map_new_item(Ptr) -> Ptr),
        entry!(0x00ee_99d0, map_delete_item(Ptr, Ptr)),
        entry!(0x00ee_9a60, destruct(Ptr)),
        entry!(0x00ee_9b10, find_cached_program(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00ee_9bf0, construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00ee_9ca0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ee_9cc0, load_entry(Ptr, Ptr, Ptr) -> bool),
        entry!(0x00ee_a4f0, resource_field_0c(Ptr) -> Ptr),
        entry!(0x00ee_a500, resource_field_10(Ptr) -> Ptr),
    ]
}
