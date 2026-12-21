//! `NiShaderFactory` and `NiGlobalConstantEntry` (`gamebryo-033`, 11 functions):
//! singleton access, global constant registration/release, error reporting, and teardown.

use super::default_av_object_palette;
use super::helpers::{
    add_ref, empty_fixed_string, name_add_ref, name_release, ni_free, ni_new, ni_sized_delete,
    release_ref, INTERLOCKED_DECREMENT, INTERLOCKED_INCREMENT, NI_REF_OBJECT_VTABLE,
    REF_OBJECT_COUNT,
};
use engine_core::abi::Ret;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const SHADER_FACTORY_SINGLETON: u32 = 0x011f_6044;
const NI_SHADER_FACTORY_VTABLE: u32 = 0x010a_2164;
const NI_SHADER_FACTORY_SIZE: u32 = 0x24;

const CONSTANT_MAP_VTABLE: u32 = 0x010a_2154;
const CONSTANT_MAP_BASE_VTABLE: u32 = 0x010a_2138;

const GLOBAL_CONSTANT_ENTRY_VTABLE: u32 = 0x010a_2148;
const GLOBAL_CONSTANT_ENTRY_SIZE: u32 = 0x18;
const ENTRY_NAME: u32 = 0x08;
const ENTRY_TYPE: u32 = 0x0c;
const ENTRY_DATA_SIZE: u32 = 0x10;
const ENTRY_DATA: u32 = 0x14;

const FACTORY_MAP_OFFSET: u32 = 0x08;
const FACTORY_ERROR_CALLBACK: u32 = 0x20;
const FACTORY_UNREGISTER_ALL_SHADERS_SLOT: u32 = 0x20;
const FACTORY_UNREGISTER_ALL_LIBRARIES_SLOT: u32 = 0x34;

const REPORT_ERROR_BUFFER_BYTES: u32 = 0x800;

const FIXED_STRING_FROM: u32 = 0x00a5_b690;

/// Overridable `MemoryManager` singleton and allocator/deallocator.
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;

fn remove_all_fixed_string_map(e: &mut Engine, map: u32) {
    typed_call!(
        crate::animation::FAMILY,
        0x00aa_01f0,
        crate::animation::controller_manager::fixed_string_map_remove_all(e, Ptr::new(map))
    );
}

// Typed from 00a9fff0
pub fn get_instance(e: &mut Engine) -> u32 {
    e.mem.u32(SHADER_FACTORY_SINGLETON)
}

// Typed from 00aa0000
pub fn unregister_all_shaders(e: &mut Engine) {
    let factory = e.global::<u32>(SHADER_FACTORY_SINGLETON);
    if factory != 0 {
        e.vcall(factory, FACTORY_UNREGISTER_ALL_SHADERS_SLOT, &args![]);
    }
}

pub fn report_error(e: &mut Engine, code: u32, detail: u32, format: Ptr, rest: &[u32]) -> u32 {
    let factory = e.global::<u32>(SHADER_FACTORY_SINGLETON);
    if factory == 0 {
        return 0;
    }
    let rest_bytes = u32::try_from(rest.len())
        .unwrap_or(u32::MAX / 4)
        .wrapping_mul(4);
    let size = REPORT_ERROR_BUFFER_BYTES.wrapping_add(rest_bytes);
    e.with_stack(size, |e, frame| {
        let buffer = frame.addr();
        let list = buffer.wrapping_add(REPORT_ERROR_BUFFER_BYTES);
        for (i, word) in rest.iter().enumerate() {
            let offset = u32::try_from(i).unwrap_or(0).wrapping_mul(4);
            e.mem.set_u32(list.wrapping_add(offset), *word);
        }
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_6bb5,
            crate::crt::printf::vsprintf_s(
                e,
                buffer,
                REPORT_ERROR_BUFFER_BYTES,
                format.addr(),
                list
            )
        );
        let factory = e.global::<u32>(SHADER_FACTORY_SINGLETON);
        let callback = e.mem.u32(factory + FACTORY_ERROR_CALLBACK);
        if callback == 0 {
            return 0;
        }
        e.call(callback, &args![buffer, code, detail]).u32()
    })
}

// Typed from 00aa0020
pub fn report_error_entry(e: &mut Engine, words: &[u32]) -> Ret {
    let result = report_error(e, words[0], words[1], Ptr::new(words[2]), &words[3..]);
    Ret {
        eax: result,
        ..Ret::default()
    }
}

// Typed from 00aa00c0
pub fn stub_false(_e: &mut Engine, _this: Ptr, _a0: u32, _a1: u32) -> bool {
    false
}

// Typed from 00aa00d0
pub fn global_constant_entry_construct(
    e: &mut Engine,
    this: Ptr,
    name: Ptr,
    kind: u32,
    data_size: u32,
    data: Ptr,
) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, NI_REF_OBJECT_VTABLE);
    e.mem.set_u32(base + 4, 0);
    e.call(INTERLOCKED_INCREMENT, &args![REF_OBJECT_COUNT]);
    e.mem.set_u32(base, GLOBAL_CONSTANT_ENTRY_VTABLE);
    let empty = empty_fixed_string(e);
    e.mem.set_u32(base + ENTRY_NAME, empty);
    e.mem.set_u32(base + ENTRY_TYPE, 0);
    e.mem.set_u32(base + ENTRY_DATA_SIZE, 0);
    e.mem.set_u32(base + ENTRY_DATA, 0);
    let holder = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, 4u32])
        .u32();
    if holder != 0 {
        let handle = if name.is_null() {
            empty_fixed_string(e)
        } else {
            e.call(FIXED_STRING_FROM, &args![name]).u32()
        };
        e.mem.set_u32(holder, handle);
    }
    let handle = e.mem.u32(holder);
    if e.mem.u32(base + ENTRY_NAME) != handle {
        name_add_ref(e, handle);
        let old = e.mem.u32(base + ENTRY_NAME);
        name_release(e, old);
        e.mem.set_u32(base + ENTRY_NAME, handle);
    }
    e.mem.set_u32(base + ENTRY_TYPE, kind);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1010,
        crate::dispatch::operations::ni_global_constant_entry_construct(e, this, data_size, data)
    );
    this
}

// Typed from 00aa0190
pub fn global_constant_entry_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    let base = this.addr();
    let data = e.mem.u32(base + ENTRY_DATA);
    e.mem.set_u32(base, GLOBAL_CONSTANT_ENTRY_VTABLE);
    ni_free(e, data);
    let name = e.mem.u32(base + ENTRY_NAME);
    name_release(e, name);
    e.mem.set_u32(base, NI_REF_OBJECT_VTABLE);
    e.call(INTERLOCKED_DECREMENT, &args![REF_OBJECT_COUNT]);
    if flags & 1 != 0 {
        ni_sized_delete(e, base, GLOBAL_CONSTANT_ENTRY_SIZE);
    }
    this
}

// Typed from 00aa02f0
pub fn constant_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let map = this.addr();
    e.mem.set_u32(map, CONSTANT_MAP_VTABLE);
    remove_all_fixed_string_map(e, map);
    e.mem.set_u32(map, CONSTANT_MAP_BASE_VTABLE);
    remove_all_fixed_string_map(e, map);
    let buckets = e.mem.u32(map + 8);
    ni_free(e, buckets);
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00aa0400
pub fn register_global_shader_constant(
    e: &mut Engine,
    name: Ptr,
    kind: u32,
    data_size: u32,
    data: Ptr,
) -> bool {
    let factory = e.global::<u32>(SHADER_FACTORY_SINGLETON);
    if factory == 0 {
        return false;
    }
    let key = e.mem.u32(name.addr());
    let bucket = key % e.mem.u32(factory + 0x0c);
    let mut item = e.mem.u32(
        e.mem
            .u32(factory + 0x10)
            .wrapping_add(bucket.wrapping_mul(4)),
    );
    while item != 0 {
        if key == e.mem.u32(item + 4) {
            let entry = e.mem.u32(item + 8);
            if entry == 0 {
                break;
            }
            if e.mem.u32(entry + ENTRY_TYPE) != kind {
                return false;
            }
            add_ref(e, entry);
            return true;
        }
        item = e.mem.u32(item);
    }
    let block = ni_new(e, GLOBAL_CONSTANT_ENTRY_SIZE);
    if block == 0 {
        return false;
    }
    let handle = e.mem.u32(name.addr());
    let entry = typed_call!(
        super::FAMILY,
        0x00aa_00d0,
        global_constant_entry_construct(
            e,
            Ptr::new(block),
            Ptr::new(handle),
            kind,
            data_size,
            data
        )
    )
    .addr();
    if entry == 0 {
        return false;
    }
    add_ref(e, entry);
    let key = e.mem.u32(name.addr());
    name_add_ref(e, key);
    let factory = e.global::<u32>(SHADER_FACTORY_SINGLETON);
    let key = e.mem.u32(name.addr());
    e.with_stack(4, |e, copy| {
        e.mem.set_u32(copy.addr(), key);
        typed_call!(
            crate::animation::FAMILY,
            0x00a6_e980,
            crate::animation::controller_manager::fixed_string_map_set_at(
                e,
                Ptr::new(factory.wrapping_add(FACTORY_MAP_OFFSET)),
                copy,
                Ptr::new(entry)
            )
        );
    });
    name_release(e, key);
    true
}

// Typed from 00aa04e0
pub fn release_global_shader_constant(e: &mut Engine, name: Ptr) -> bool {
    let mut factory = e.global::<u32>(SHADER_FACTORY_SINGLETON);
    if factory == 0 {
        return false;
    }
    let handle = e.mem.u32(name.addr());
    let bucket = handle % e.mem.u32(factory + 0x0c);
    let mut item = e.mem.u32(
        e.mem
            .u32(factory + 0x10)
            .wrapping_add(bucket.wrapping_mul(4)),
    );
    loop {
        if item == 0 {
            return false;
        }
        if handle == e.mem.u32(item + 4) {
            break;
        }
        item = e.mem.u32(item);
    }
    let entry = e.mem.u32(item + 8);
    if entry == 0 {
        return false;
    }
    if handle != empty_fixed_string(e) {
        e.call(INTERLOCKED_INCREMENT, &args![handle.wrapping_sub(8)]);
        factory = e.global::<u32>(SHADER_FACTORY_SINGLETON);
    }
    let kept = e.mem.u32(name.addr());
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), kept);
        if e.mem.u32(entry + 4) == 1 {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00aa_0250,
                crate::dispatch::unplaced_b_g2::ni_t_map_remove_at(
                    e,
                    crate::word_as(factory.wrapping_add(FACTORY_MAP_OFFSET)),
                    crate::word_as(local)
                )
            );
        }
    });
    release_ref(e, entry);
    name_release(e, kept);
    true
}

// Typed from 00aa05a0
pub fn destruct(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, NI_SHADER_FACTORY_VTABLE);
    let mut factory = e.global::<u32>(SHADER_FACTORY_SINGLETON);
    if factory != 0 {
        e.vcall(factory, FACTORY_UNREGISTER_ALL_SHADERS_SLOT, &args![]);
        factory = e.global::<u32>(SHADER_FACTORY_SINGLETON);
        if factory != 0 {
            e.vcall(factory, FACTORY_UNREGISTER_ALL_LIBRARIES_SLOT, &args![]);
            factory = e.global::<u32>(SHADER_FACTORY_SINGLETON);
        }
    }
    let map = t + FACTORY_MAP_OFFSET;
    let size = e.mem.u32(map + 4);
    let buckets = e.mem.u32(map + 8);
    let mut first = 0u32;
    let mut index = 0u32;
    while index < size {
        let item = e.mem.u32(buckets.wrapping_add(index.wrapping_mul(4)));
        if item != 0 {
            first = item;
            break;
        }
        index += 1;
    }
    if first != 0 {
        e.with_stack(12, |e, frame| {
            let key = frame.addr();
            let value = key + 4;
            let position = key + 8;
            e.mem.set_u32(position, first);
            loop {
                let empty = empty_fixed_string(e);
                e.mem.set_u32(key, empty);
                e.mem.set_u32(value, 0);
                typed_call!(
                    super::FAMILY,
                    0x00a8_f770,
                    default_av_object_palette::map_get_next(
                        e,
                        Ptr::new(map),
                        Ptr::new(position),
                        Ptr::new(key),
                        Ptr::new(value)
                    )
                );
                if e.mem.u32(value) != 0 {
                    typed_call!(
                        super::FAMILY,
                        0x00aa_04e0,
                        release_global_shader_constant(e, Ptr::new(key))
                    );
                }
                let name = e.mem.u32(key);
                name_release(e, name);
                if e.mem.u32(position) == 0 {
                    break;
                }
            }
        });
        factory = e.global::<u32>(SHADER_FACTORY_SINGLETON);
    }
    if factory == t {
        e.set_global::<u32>(SHADER_FACTORY_SINGLETON, 0);
    }
    e.mem.set_u32(map, CONSTANT_MAP_VTABLE);
    remove_all_fixed_string_map(e, map);
    e.mem.set_u32(map, CONSTANT_MAP_BASE_VTABLE);
    remove_all_fixed_string_map(e, map);
    let buckets = e.mem.u32(map + 8);
    ni_free(e, buckets);
    e.mem.set_u32(t, NI_REF_OBJECT_VTABLE);
    e.call(INTERLOCKED_DECREMENT, &args![REF_OBJECT_COUNT]);
}

// Typed from 00aa06c0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00aa_05a0, destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), NI_SHADER_FACTORY_SIZE);
    }
    this
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_fff0, get_instance() -> u32),
        entry!(0x00aa_0000, unregister_all_shaders()),
        (0x00aa_0020, report_error_entry as AbiFn),
        entry!(0x00aa_00c0, stub_false(Ptr, u32, u32) -> bool),
        entry!(0x00aa_00d0, global_constant_entry_construct(Ptr, Ptr, u32, u32, Ptr) -> Ptr),
        entry!(0x00aa_0190, global_constant_entry_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00aa_02f0, constant_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00aa_0400, register_global_shader_constant(Ptr, u32, u32, Ptr) -> bool),
        entry!(0x00aa_04e0, release_global_shader_constant(Ptr) -> bool),
        entry!(0x00aa_05a0, destruct(Ptr)),
        entry!(0x00aa_06c0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
    ]
}
