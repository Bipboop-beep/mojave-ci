//! `NiD3DShaderFactory`, `NiSprintf`, and its shader/library string maps (`gamebryo-052`, 47
//! functions; `00b4f580` and `00e6e830` are already native in `draw_f` and `scene_node`).

use crate::nimain::helpers::{add_ref, ni_alloc, ni_free, ni_new, ni_sized_delete, release_ref};
use crate::nimain::string::cstr_len;
use engine_core::abi::RetVal;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ret};

const MEMORY_MANAGER_OBJECT: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;

const INITIALIZE_CRITICAL_SECTION: u32 = 0x00fd_f054;
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

const FACTORY_VTABLE: u32 = 0x010f_0cc4;
const FACTORY_SIZE: u32 = 0x100;
const FACTORY_SLOT: u32 = 0x0126_fa0c;
const FACTORY_ALIAS_SLOT: u32 = 0x011f_6044;
const FACTORY_INIT_FAIL_TEXT: u32 = 0x010f_0d40;

const SHADER_MAP_BASE_VTABLE: u32 = 0x010f_0bc0;
const SHADER_MAP_PTR_VTABLE: u32 = 0x010f_0be0;
const SHADER_MAP_STR_VTABLE: u32 = 0x010f_0c00;
const SHADER_MAP_FINAL_VTABLE: u32 = 0x010f_0c80;
const LIBRARY_MAP_BASE_VTABLE: u32 = 0x010f_0c20;
const LIBRARY_MAP_PTR_VTABLE: u32 = 0x010f_0c40;
const LIBRARY_MAP_STR_VTABLE: u32 = 0x010f_0c60;
const LIBRARY_MAP_FINAL_VTABLE: u32 = 0x010f_0ca0;

const SHADER_STRING_MAP_VTABLES: [u32; 3] = [
    SHADER_MAP_STR_VTABLE,
    SHADER_MAP_PTR_VTABLE,
    SHADER_MAP_BASE_VTABLE,
];
const LIBRARY_STRING_MAP_VTABLES: [u32; 3] = [
    LIBRARY_MAP_STR_VTABLE,
    LIBRARY_MAP_PTR_VTABLE,
    LIBRARY_MAP_BASE_VTABLE,
];

const MAP_OBJECT_SIZE: u32 = 0x14;
const SHADER_MAP_BUCKETS: u32 = 0x3b;
const SHADER_MAP_BUCKET_BYTES: u32 = SHADER_MAP_BUCKETS * 4;
const LIBRARY_MAP_BUCKETS: u32 = 0x25;
const LIBRARY_MAP_BUCKET_BYTES: u32 = LIBRARY_MAP_BUCKETS * 4;
const KEY_BUFFER_SIZE: u32 = 0x104;

const SHADER_KEY_FORMAT: u32 = 0x0109_4c50;
const RENDERER_STRING: u32 = 0x010f_005c;
const LOG_GLOBAL: u32 = 0x011f_6388;
const NO_RENDERER_TEXT: u32 = 0x010f_0b84;
const NO_NAME_TEXT: u32 = 0x010f_0b20;
const NOT_FOUND_TEXT: u32 = 0x010f_0b54;
const SHADER_INTERFACE_RTTI: u32 = 0x0126_f75c;

const FIRST_PROGRAM_DIRECTORY: u32 = 0x00e9_2fe0;
const ADD_PROGRAM_DIRECTORY: u32 = 0x00e9_3960;
const REMOVE_PROGRAM_DIRECTORY: u32 = 0x00e9_3bb0;
const REMOVE_ALL_PROGRAM_DIRECTORIES: u32 = 0x00e9_3cc0;

pub(super) fn release_if_non_null(e: &mut Engine, object: u32) {
    if object != 0 {
        release_ref(e, object);
    }
}

pub(super) fn map_remove_all(e: &mut Engine, map: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_01a0,
        crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(e, Ptr::new(map))
    );
}

pub(super) fn map_remove_at(e: &mut Engine, map: u32, key: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00e9_1fd0,
        crate::dispatch::object_callbacks::remove_at_get_slot(e, Ptr::new(map), key)
    );
}

fn make_slot_table(
    e: &mut Engine,
    first: u32,
    second: u32,
    size: u32,
    block_bytes: u32,
    flag: u8,
) -> u32 {
    let table = e
        .call(
            MEMORY_MANAGER_ALLOCATE,
            &args![MEMORY_MANAGER_OBJECT, MAP_OBJECT_SIZE],
        )
        .u32();
    if table == 0 {
        return 0;
    }
    e.mem.set_u32(table, first);
    e.mem.set_u32(table + 4, size);
    e.mem.set_u32(table + 0xc, 0);
    let slots = ni_alloc(e, block_bytes);
    let bytes = e.mem.u32(table + 4).wrapping_mul(4);
    e.mem.set_u32(table + 8, slots);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, slots, 0, bytes)
    );
    e.mem.set_u8(table + 0x10, flag);
    e.mem.set_u32(table, second);
    table
}

fn string_map_destruct(e: &mut Engine, this: Ptr, tables: [u32; 3]) {
    let base = this.addr();
    free_string_keys(e, this, tables[0]);
    map_level_down(e, this, tables[1]);
    map_level_down(e, this, tables[2]);
    let buckets = e.mem.u32(base.wrapping_add(8));
    ni_free(e, buckets);
}

pub(super) fn free_string_keys(e: &mut Engine, this: Ptr, table: u32) {
    let base = this.addr();
    e.mem.set_u32(base, table);
    if e.mem.u8(base.wrapping_add(0x10)) != 0 {
        let mut bucket = 0u32;
        while bucket < e.mem.u32(base.wrapping_add(4)) {
            let buckets = e.mem.u32(base.wrapping_add(8));
            let mut item = e.mem.u32(buckets.wrapping_add(bucket.wrapping_mul(4)));
            while item != 0 {
                let key = e.mem.u32(item.wrapping_add(4));
                item = e.mem.u32(item);
                ni_free(e, key);
            }
            bucket += 1;
        }
    }
}

pub(super) fn map_free(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let buckets = e.mem.u32(this.addr().wrapping_add(8));
    ni_free(e, buckets);
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER_OBJECT, this]);
    }
    this
}

pub(super) fn map_level_down(e: &mut Engine, this: Ptr, table: u32) {
    e.mem.set_u32(this.addr(), table);
    map_remove_all(e, this.addr());
}

fn assign_by_value_item(e: &mut Engine, item: u32, value: u32) {
    let held = e.mem.u32(item.wrapping_add(8));
    if held != value {
        release_if_non_null(e, held);
        e.mem.set_u32(item.wrapping_add(8), value);
        if value == 0 {
            return;
        }
        add_ref(e, value);
    }
    release_if_non_null(e, value);
}

pub(super) fn first_map_item(e: &Engine, map: u32) -> u32 {
    let size = e.mem.u32(map.wrapping_add(4));
    if size == 0 {
        return 0;
    }
    let buckets = e.mem.u32(map.wrapping_add(8));
    for bucket in 0..size {
        let item = e.mem.u32(buckets.wrapping_add(bucket.wrapping_mul(4)));
        if item != 0 {
            return item;
        }
    }
    0
}

fn next_library(e: &mut Engine, map: u32, iterator: u32) -> u32 {
    e.with_stack(8, |e, frame| {
        let value = frame.addr();
        let key = value + 4;
        e.mem.set_u32(value, 0);
        typed_call!(
            super::FAMILY,
            0x00e6_e630,
            super::d3d_renderer_misc::pointer_map_get_next_ref(
                e,
                Ptr::new(map),
                Ptr::new(iterator),
                Ptr::new(key),
                Ptr::new(value),
            )
        );
        let library = e.mem.u32(value);
        release_if_non_null(e, library);
        library
    })
}

fn on_program_factory(e: &mut Engine, target: u32, word: Option<u32>) -> u32 {
    let factory = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e9_2eb0,
        crate::shader::program_factory::get_instance(e)
    ))
    .u32();
    if factory == 0 {
        return 0;
    }
    match word {
        Some(word) => e.call(target, &args![factory, word]).u32(),
        None => e.call(target, &args![factory]).u32(),
    }
}

fn any_library(e: &mut Engine, base: u32, ask: impl Fn(&mut Engine, u32) -> bool) -> bool {
    let lock = base.wrapping_add(0x80);
    e.call(ENTER_CRITICAL_SECTION, &args![lock]);
    let mut library = e.vcall(base, 0x38, &args![]).u32();
    let mut released = false;
    while library != 0 {
        if ask(e, library) {
            released = true;
            break;
        }
        library = e.vcall(base, 0x3c, &args![]).u32();
    }
    e.call(LEAVE_CRITICAL_SECTION, &args![lock]);
    released
}

fn format_shader_key(e: &mut Engine, buffer: u32, name: u32, number: u32) {
    typed_call!(
        super::FAMILY,
        0x00a3_05b0,
        ni_sprintf_entry(e, &args![buffer, KEY_BUFFER_SIZE, SHADER_KEY_FORMAT, name, number]);
        words buffer, KEY_BUFFER_SIZE, SHADER_KEY_FORMAT, name, number
    );
}

pub fn ni_sprintf(
    e: &mut Engine,
    buffer: Ptr,
    size: u32,
    format: Ptr,
    variable_arguments: &[u32],
) -> i32 {
    if size == 0 {
        return 1;
    }
    let count = u32::try_from(variable_arguments.len().max(1)).unwrap_or(1);
    let list = e.mem.alloc(4 * count);
    for (i, word) in variable_arguments.iter().enumerate() {
        let offset = u32::try_from(i).unwrap_or(0) * 4;
        e.mem.set_u32(list + offset, *word);
    }
    let result = typed_call!(
        crate::crt::FAMILY,
        0x00ec_6bb5,
        crate::crt::printf::vsprintf_s(e, buffer.addr(), size, format.addr(), list)
    );
    e.mem.free(list);
    e.mem
        .set_u8(buffer.addr().wrapping_add(size).wrapping_sub(1), 0);
    result
}

// Typed from 00a305b0
pub fn ni_sprintf_entry(e: &mut Engine, words: &[u32]) -> Ret {
    ni_sprintf(
        e,
        Ptr::new(words[0]),
        words[1],
        Ptr::new(words[2]),
        &words[3..],
    )
    .into_ret()
}

// Typed from 00a4d5f0
pub fn map_base_set_value(e: &mut Engine, _this: Ptr, item: Ptr, key: u32, value: u32) {
    let item = item.addr();
    e.mem.set_u32(item.wrapping_add(4), key);
    assign_by_value_item(e, item, value);
}

// Typed from 00e91e60
pub fn set_renderer(e: &mut Engine, this: Ptr, renderer: u32) {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(0x24)) == renderer {
        return;
    }
    e.mem.set_u32(base.wrapping_add(0x24), renderer);
    let mut shader = e.vcall(base, 0x38, &args![]).u32();
    while shader != 0 {
        e.vcall(shader, 0x1c, &args![renderer]);
        shader = e.vcall(base, 0x3c, &args![]).u32();
    }
}

// Typed from 00e91ea0
pub fn purge_all_shader_renderer_data(e: &mut Engine, this: Ptr) {
    let renderer = e.mem.u32(this.addr().wrapping_add(0x24));
    if renderer != 0 {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e7_5380,
            crate::shader::dx9_renderer_ops::purge_all_d3d_shaders(e, crate::word_as(renderer))
        );
    }
}

// Typed from 00e91eb0
pub fn get_minor_pixel_shader_version(_e: &mut Engine, _this: Ptr, version: u32) -> u32 {
    version & 0xff
}

// Typed from 00e91ec0
pub fn create_pixel_shader_version(_e: &mut Engine, _this: Ptr, major: u32, minor: u32) -> u32 {
    ((major | 0xffff_ff00) << 8) | minor
}

// Typed from 00e91ee0
pub fn get_major_pixel_shader_version(_e: &mut Engine, _this: Ptr, version: u32) -> u32 {
    (version >> 8) & 0xff
}

// Typed from 00e91ef0
pub fn create_vertex_shader_version(_e: &mut Engine, _this: Ptr, major: u32, minor: u32) -> u32 {
    ((major | 0xffff_fe00) << 8) | minor
}

// Typed from 00e91f10
pub fn get_instance(e: &mut Engine) -> u32 {
    e.mem.u32(FACTORY_SLOT)
}

// Typed from 00e91f20
pub fn get_first_program_directory(e: &mut Engine, _this: Ptr, word: u32) -> u32 {
    on_program_factory(e, FIRST_PROGRAM_DIRECTORY, Some(word))
}

// Typed from 00e91f40
pub fn get_next_program_directory(e: &mut Engine, _this: Ptr, word: u32) -> u32 {
    let factory = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e9_2eb0,
        crate::shader::program_factory::get_instance(e)
    ))
    .u32();
    if factory == 0 {
        return 0;
    }
    engine_core::typed_call!(crate::shader::FAMILY, 0x00e9_3000, crate::shader::program_factory::get_next_program_directory(e, crate::word_as(word)); registers word).u32()
}

// Typed from 00e91f60
pub fn add_program_directory(e: &mut Engine, _this: Ptr, word: u32) -> u32 {
    on_program_factory(e, ADD_PROGRAM_DIRECTORY, Some(word))
}

// Typed from 00e91f80
pub fn remove_program_directory(e: &mut Engine, _this: Ptr, word: u32) -> u32 {
    on_program_factory(e, REMOVE_PROGRAM_DIRECTORY, Some(word))
}

// Typed from 00e91fa0
pub fn remove_all_program_directories(e: &mut Engine, _this: Ptr) -> u32 {
    on_program_factory(e, REMOVE_ALL_PROGRAM_DIRECTORIES, None)
}

// Typed from 00e91fc0
pub fn get_renderer_string(_e: &mut Engine, _this: Ptr) -> u32 {
    RENDERER_STRING
}

// Typed from 00e92080
pub fn sdm_shutdown(e: &mut Engine) {
    let factory = e.mem.u32(FACTORY_SLOT);
    if factory != 0 {
        e.vcall(factory, 0, &args![1u32]);
        e.mem.set_u32(FACTORY_SLOT, 0);
    }
}

// Typed from 00e920a0
pub fn retrieve_shader(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    implementation: u32,
    report: u8,
) -> u32 {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(0x24)) == 0 {
        let log = e.mem.u32(LOG_GLOBAL);
        if log != 0 {
            e.vcall(log, 0x14, &args![4u32, NO_RENDERER_TEXT, 0u32, 0u32, 0u32]);
        }
        return 0;
    }
    if name == 0 || e.mem.u8(name) == 0 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00aa_0020,
            crate::nimain::shader_factory::report_error_entry(e, &args![1u32, 0u32, NO_NAME_TEXT]);
            words 1u32, 0u32, NO_NAME_TEXT
        );
        return 0;
    }
    let mut shader = e.vcall(base, 0xc, &args![name, implementation]).u32();
    if shader == 0 {
        let lock = base.wrapping_add(0x80);
        e.call(ENTER_CRITICAL_SECTION, &args![lock]);
        let mut library = e.vcall(base, 0x38, &args![]).u32();
        shader = e.vcall(base, 0xc, &args![name, implementation]).u32();
        if shader == 0 {
            while library != 0 {
                let renderer = e.mem.u32(base.wrapping_add(0x24));
                shader = e
                    .vcall(library, 8, &args![renderer, name, implementation])
                    .u32();
                if shader != 0 {
                    e.vcall(base, 0x18, &args![shader, implementation]);
                    let renderer = e.mem.u32(base.wrapping_add(0x24));
                    engine_core::typed_call!(
                        crate::shader::FAMILY,
                        0x00e7_52b0,
                        crate::shader::dx9_renderer_ops::register_d3d_shader(
                            e,
                            crate::word_as(renderer),
                            crate::word_as(shader)
                        )
                    );
                    let renderer = e.mem.u32(base.wrapping_add(0x24));
                    typed_call!(
                        super::FAMILY,
                        0x00e8_18d0,
                        super::d3d_shader_interface::set_d3d_renderer(
                            e,
                            Ptr::new(shader),
                            renderer
                        )
                    );
                    break;
                }
                library = e.vcall(base, 0x3c, &args![]).u32();
            }
        }
        e.call(LEAVE_CRITICAL_SECTION, &args![lock]);
    }
    if report != 0 && shader == 0 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00aa_0020,
            crate::nimain::shader_factory::report_error_entry(e, &args![1u32, 0u32, NOT_FOUND_TEXT, name, implementation]);
            words 1u32, 0u32, NOT_FOUND_TEXT, name, implementation
        );
    }
    shader
}

// Typed from 00e921d0
pub fn find_shader(e: &mut Engine, this: Ptr, name: u32, number: u32) -> u32 {
    let map = e.mem.u32(this.addr().wrapping_add(0x28));
    if map == 0 {
        return 0;
    }
    e.with_stack(0x108, |e, frame| {
        let found = frame.addr();
        let buffer = found + 4;
        e.mem.set_u32(found, 0);
        format_shader_key(e, buffer, name, number);
        let map = e.mem.u32(this.addr().wrapping_add(0x28));
        let hit = engine_core::typed_call!(crate::animation::FAMILY, 0x00a5_3c30, crate::animation::sequence_map::pointer_map_get_at(e, crate::word_as(map), crate::word_as(buffer), crate::word_as(found)); registers map, buffer, found).u8();
        if hit != 0 {
            e.mem.u32(found)
        } else {
            0
        }
    })
}

// Typed from 00e92270
pub fn release_shader_from_library(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    implementation: u32,
) -> bool {
    let base = this.addr();
    if name == 0 || e.mem.u8(name) == 0 {
        return false;
    }
    if e.vcall(base, 0xc, &args![name, implementation]).u32() == 0 {
        let any = e.vcall(base, 0xc, &args![name, 0xffff_ffffu32]).u32();
        if any == 0 || engine_core::typed_call!(crate::shader::FAMILY, 0x00cc_0760, crate::shader::program_creator_hlsl::get_name(e, crate::word_as(any)); registers any).u32() != implementation {
            return false;
        }
    }
    any_library(e, base, |e, library| {
        e.vcall(library, 0x10, &args![name, implementation]).bool()
    })
}

// Typed from 00e92330
pub fn release_shader_from_library_by_shader(e: &mut Engine, this: Ptr, shader: u32) -> bool {
    let base = this.addr();
    if shader == 0 {
        return false;
    }
    let name_at = typed_call!(
        crate::animation::FAMILY,
        0x00a6_2660,
        crate::animation::bspline::degree3_basis(e, Ptr::new(shader))
    )
    .addr();
    let name = e.mem.u32(name_at);
    let implementation = engine_core::typed_call!(crate::shader::FAMILY, 0x00cc_0760, crate::shader::program_creator_hlsl::get_name(e, crate::word_as(shader)); registers shader).u32();
    let found = e.vcall(base, 0xc, &args![name, implementation]).u32();
    if found == 0 || found != shader {
        let name_at = typed_call!(
            crate::animation::FAMILY,
            0x00a6_2660,
            crate::animation::bspline::degree3_basis(e, Ptr::new(shader))
        )
        .addr();
        let name = e.mem.u32(name_at);
        let found = e.vcall(base, 0xc, &args![name, 0xffff_ffffu32]).u32();
        if found == 0 || found != shader {
            return false;
        }
    }
    any_library(e, base, |e, library| {
        e.vcall(library, 0xc, &args![shader]).bool()
    })
}

// Typed from 00e923f0
pub fn remove_shader(e: &mut Engine, this: Ptr, name: u32, implementation: u32) {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(0x28)) == 0 {
        return;
    }
    e.with_stack(KEY_BUFFER_SIZE, |e, buffer| {
        format_shader_key(e, buffer.addr(), name, implementation);
        let map = e.mem.u32(base.wrapping_add(0x28));
        map_remove_at(e, map, buffer.addr());
    });
}

// Typed from 00e92460
pub fn remove_all_shaders(e: &mut Engine, this: Ptr) {
    let map = e.mem.u32(this.addr().wrapping_add(0x28));
    if map != 0 {
        map_remove_all(e, map);
    }
}

// Typed from 00e92470
pub fn restore_all_shader_renderer_data(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(0x24)) == 0 {
        return;
    }
    let map = e.mem.u32(base.wrapping_add(0x28));
    if map == 0 {
        return;
    }
    e.with_stack(0xc, |e, frame| {
        let value = frame.addr();
        let iterator = value + 4;
        let key = value + 8;
        e.mem.set_u32(value, 0);
        let first = first_map_item(e, map);
        e.mem.set_u32(iterator, first);
        while e.mem.u32(iterator) != 0 {
            let map = e.mem.u32(base.wrapping_add(0x28));
            engine_core::typed_call!(
                crate::misc_arrays::FAMILY,
                0x00b5_7f20,
                crate::misc_arrays::arrays::next_word(e, map, iterator, key, value)
            );
            let shader = e.mem.u32(value);
            if shader != 0 && !e.vcall(shader, 0x48, &args![]).bool() {
                let renderer = e.mem.u32(base.wrapping_add(0x24));
                typed_call!(
                    super::FAMILY,
                    0x00e8_18d0,
                    super::d3d_shader_interface::set_d3d_renderer(e, Ptr::new(shader), renderer)
                );
                e.vcall(shader, 0xd0, &args![]);
                let renderer = e.mem.u32(base.wrapping_add(0x24));
                engine_core::typed_call!(
                    crate::shader::FAMILY,
                    0x00e7_52b0,
                    crate::shader::dx9_renderer_ops::register_d3d_shader(
                        e,
                        crate::word_as(renderer),
                        crate::word_as(shader)
                    )
                );
            }
        }
    });
}

// Typed from 00e92520
pub fn shader_string_map_destruct(e: &mut Engine, this: Ptr) {
    string_map_destruct(e, this, SHADER_STRING_MAP_VTABLES);
}

// Typed from 00e92590
pub fn keys_equal(_e: &mut Engine, _this: Ptr, first: u32, second: u32) -> bool {
    first == second
}

// Typed from 00e925a0
pub fn library_string_map_destruct(e: &mut Engine, this: Ptr) {
    string_map_destruct(e, this, LIBRARY_STRING_MAP_VTABLES);
}

// Typed from 00e92610
pub fn shader_map_base_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    map_level_down(e, this, SHADER_MAP_BASE_VTABLE);
    map_free(e, this, flags)
}

// Typed from 00e92650
pub fn shader_pointer_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    map_level_down(e, this, SHADER_MAP_PTR_VTABLE);
    map_level_down(e, this, SHADER_MAP_BASE_VTABLE);
    map_free(e, this, flags)
}

// Typed from 00e92690
pub fn shader_string_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00e9_2520,
        shader_string_map_destruct(e, this)
    );
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER_OBJECT, this]);
    }
    this
}

// Typed from 00e926b0
pub fn library_map_base_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    map_level_down(e, this, LIBRARY_MAP_BASE_VTABLE);
    map_free(e, this, flags)
}

// Typed from 00e926f0
pub fn library_pointer_map_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    map_level_down(e, this, LIBRARY_MAP_PTR_VTABLE);
    map_level_down(e, this, LIBRARY_MAP_BASE_VTABLE);
    map_free(e, this, flags)
}

// Typed from 00e92730
pub fn is_default_implementation(e: &mut Engine, _this: Ptr, shader: u32) -> bool {
    if shader == 0 {
        return false;
    }
    let interface = typed_call!(
        crate::draw_f::FAMILY,
        0x00b4_f580,
        crate::draw_f::helpers::cast_to_record(e, Ptr::new(shader), SHADER_INTERFACE_RTTI)
    );
    if interface == 0 {
        return false;
    }
    e.vcall(interface, 0xe4, &args![]).bool()
}

// Typed from 00e92760
pub fn pointer_map_get_at_ref(e: &mut Engine, this: Ptr, key: u32, result: Ptr) -> bool {
    let base = this.addr();
    let index = e.vcall(base, 4, &args![key]).u32();
    let buckets = e.mem.u32(base.wrapping_add(8));
    let mut item = e.mem.u32(buckets.wrapping_add(index.wrapping_mul(4)));
    loop {
        if item == 0 {
            return false;
        }
        let item_key = e.mem.u32(item.wrapping_add(4));
        if e.vcall(base, 8, &args![key, item_key]).u8() != 0 {
            break;
        }
        item = e.mem.u32(item);
    }
    let held = e.mem.u32(result.addr());
    if held != e.mem.u32(item.wrapping_add(8)) {
        release_if_non_null(e, held);
        let value = e.mem.u32(item.wrapping_add(8));
        e.mem.set_u32(result.addr(), value);
        if value != 0 {
            add_ref(e, value);
        }
    }
    true
}

// Typed from 00e927f0
pub fn pointer_map_set_at_ref(e: &mut Engine, this: Ptr, key: u32, value: u32) {
    set_counted(e, this, key, value, true);
}

pub(super) fn set_counted(e: &mut Engine, this: Ptr, key: u32, value: u32, string_keys: bool) {
    let base = this.addr();
    let bucket = e.vcall(base, 4, &args![key]).u32();
    let buckets = e.mem.u32(base.wrapping_add(8));
    let mut item = e.mem.u32(buckets.wrapping_add(bucket.wrapping_mul(4)));
    while item != 0 {
        let item_key = e.mem.u32(item.wrapping_add(4));
        if e.vcall(base, 8, &args![key, item_key]).u8() != 0 {
            if string_keys && e.mem.u8(base.wrapping_add(0x10)) == 0 {
                e.mem.set_u32(item.wrapping_add(4), key);
            }
            assign_by_value_item(e, item, value);
            return;
        }
        item = e.mem.u32(item);
    }
    let count_at = base.wrapping_add(0xc);
    let item = if string_keys {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0043_a010,
            crate::draw_f::helpers::allocate_node(e, Ptr::new(count_at))
        )
        .addr()
    } else {
        e.vcall(base, 0x14, &args![]).u32()
    };
    if value != 0 {
        add_ref(e, value);
    }
    e.vcall(base, 0xc, &args![item, key, value]);
    let buckets = e.mem.u32(base.wrapping_add(8));
    let head = e.mem.u32(buckets.wrapping_add(bucket.wrapping_mul(4)));
    e.mem.set_u32(item, head);
    let buckets = e.mem.u32(base.wrapping_add(8));
    e.mem
        .set_u32(buckets.wrapping_add(bucket.wrapping_mul(4)), item);
    let count = e.mem.u32(count_at);
    e.mem.set_u32(count_at, count.wrapping_add(1));
    release_if_non_null(e, value);
}

// Typed from 00e92910
pub fn string_map_set_value_ref(e: &mut Engine, this: Ptr, item: u32, key: u32, value: u32) {
    set_string_item(e, this, item, key, value);
}

pub(super) fn set_string_item(e: &mut Engine, this: Ptr, item: u32, key: u32, value: u32) {
    if e.mem.u8(this.addr().wrapping_add(0x10)) != 0 {
        let size = cstr_len(e, key).wrapping_add(1);
        let copy = ni_alloc(e, size);
        e.mem.set_u32(item.wrapping_add(4), copy);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_65a6,
            crate::crt::string_b::strcpy_s(e, Ptr::new(copy), size, Ptr::new(key))
        );
    } else {
        e.mem.set_u32(item.wrapping_add(4), key);
    }
    assign_by_value_item(e, item, value);
}

// Typed from 00e929c0
pub fn insert_shader(e: &mut Engine, this: Ptr, shader: u32, implementation: u32) {
    if shader == 0 {
        return;
    }
    let base = this.addr();
    e.with_stack(KEY_BUFFER_SIZE, |e, buffer| {
        let name_at = typed_call!(
            crate::animation::FAMILY,
            0x00a6_2660,
            crate::animation::bspline::degree3_basis(e, Ptr::new(shader))
        )
        .addr();
        let name = e.mem.u32(name_at);
        format_shader_key(e, buffer.addr(), name, implementation);
        let map = e.mem.u32(base.wrapping_add(0x28));
        if map != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a6_42a0,
                crate::dispatch::object_callbacks::set_at_update_allocate_node(
                    e,
                    Ptr::new(map),
                    buffer.addr(),
                    shader,
                )
            );
        }
    });
}

// Typed from 00e92a40
pub fn insert_library(e: &mut Engine, this: Ptr, library: u32) {
    if library == 0 {
        return;
    }
    add_ref(e, library);
    let name = typed_call!(
        crate::nimain::FAMILY,
        0x00d4_7a30,
        crate::nimain::shader::library_get_name(e, Ptr::new(library))
    );
    let map = e.mem.u32(this.addr().wrapping_add(0x30));
    typed_call!(
        super::FAMILY,
        0x00e9_27f0,
        pointer_map_set_at_ref(e, Ptr::new(map), name, library)
    );
}

// Typed from 00e92a70
pub fn find_library(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    let map = e.mem.u32(this.addr().wrapping_add(0x30));
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        let found = typed_call!(
            super::FAMILY,
            0x00e9_2760,
            pointer_map_get_at_ref(e, Ptr::new(map), name, slot)
        );
        let library = e.mem.u32(slot.addr());
        release_if_non_null(e, library);
        if found {
            library
        } else {
            0
        }
    })
}

// Typed from 00e92ae0
pub fn remove_library(e: &mut Engine, this: Ptr, name: u32) {
    let base = this.addr();
    let map = e.mem.u32(base.wrapping_add(0x30));
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        let found = typed_call!(
            super::FAMILY,
            0x00e9_2760,
            pointer_map_get_at_ref(e, Ptr::new(map), name, slot)
        );
        let library = e.mem.u32(slot.addr());
        if found && e.mem.u32(library.wrapping_add(4)) == 2 {
            let map = e.mem.u32(base.wrapping_add(0x30));
            map_remove_at(e, map, name);
            release_ref(e, library);
            return;
        }
        release_if_non_null(e, library);
    });
}

// Typed from 00e92b50
pub fn get_first_library(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let map = e.mem.u32(base.wrapping_add(0x30));
    if map == 0 {
        return 0;
    }
    let first = first_map_item(e, map);
    e.mem.set_u32(base.wrapping_add(0x2c), first);
    if first == 0 {
        return 0;
    }
    next_library(e, map, base.wrapping_add(0x2c))
}

// Typed from 00e92be0
pub fn get_next_library(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let map = e.mem.u32(base.wrapping_add(0x30));
    if map == 0 || e.mem.u32(base.wrapping_add(0x2c)) == 0 {
        return 0;
    }
    next_library(e, map, base.wrapping_add(0x2c))
}

// Typed from 00e92c40
pub fn remove_all_libraries(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(0x30)) == 0 {
        return;
    }
    let mut library = typed_call!(super::FAMILY, 0x00e9_2b50, get_first_library(e, this));
    while library != 0 {
        let name = typed_call!(
            crate::nimain::FAMILY,
            0x00d4_7a30,
            crate::nimain::shader::library_get_name(e, Ptr::new(library))
        );
        let map = e.mem.u32(base.wrapping_add(0x30));
        map_remove_at(e, map, name);
        let map = e.mem.u32(base.wrapping_add(0x30));
        if map == 0 || e.mem.u32(base.wrapping_add(0x2c)) == 0 {
            break;
        }
        library = next_library(e, map, base.wrapping_add(0x2c));
    }
    let map = e.mem.u32(base.wrapping_add(0x30));
    map_remove_all(e, map);
}

// Typed from 00e92cd0
pub fn library_string_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00e9_25a0,
        library_string_map_destruct(e, this)
    );
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER_OBJECT, this]);
    }
    this
}

// Typed from 00e92cf0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_0390,
        crate::dispatch::methods::construct(e, this)
    );
    e.mem.set_u32(base, FACTORY_VTABLE);
    e.mem.set_u32(base + 0x24, 0);
    e.call(INITIALIZE_CRITICAL_SECTION, &args![base + 0x80]);
    let first = make_slot_table(
        e,
        SHADER_MAP_BASE_VTABLE,
        SHADER_MAP_FINAL_VTABLE,
        SHADER_MAP_BUCKETS,
        SHADER_MAP_BUCKET_BYTES,
        1,
    );
    e.mem.set_u32(base + 0x28, first);
    let second = make_slot_table(
        e,
        LIBRARY_MAP_BASE_VTABLE,
        LIBRARY_MAP_FINAL_VTABLE,
        LIBRARY_MAP_BUCKETS,
        LIBRARY_MAP_BUCKET_BYTES,
        0,
    );
    e.mem.set_u32(base + 0x30, second);
    this
}

// Typed from 00e92dc0
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, FACTORY_VTABLE);
    let shaders = e.mem.u32(base.wrapping_add(0x28));
    if shaders != 0 {
        map_remove_all(e, shaders);
    }
    typed_call!(super::FAMILY, 0x00e9_2c40, remove_all_libraries(e, this));
    for offset in [0x28u32, 0x30] {
        let map = e.mem.u32(base.wrapping_add(offset));
        if map != 0 {
            e.vcall(map, 0, &args![1u32]);
        }
    }
    e.mem.set_u32(base.wrapping_add(0x28), 0);
    e.mem.set_u32(base.wrapping_add(0x30), 0);
    e.mem.set_u32(base.wrapping_add(0x24), 0);
    e.call(DELETE_CRITICAL_SECTION, &args![base.wrapping_add(0x80)]);
    typed_call!(
        crate::nimain::FAMILY,
        0x00aa_05a0,
        crate::nimain::shader_factory::destruct(e, this)
    );
}

// Typed from 00e92e30
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00e9_2dc0, destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), FACTORY_SIZE);
    }
    this
}

// Typed from 00e92e60
pub fn sdm_init(e: &mut Engine) {
    if e.mem.u32(FACTORY_SLOT) == 0 {
        let block = ni_new(e, FACTORY_SIZE);
        let factory = if block != 0 {
            typed_call!(super::FAMILY, 0x00e9_2cf0, construct(e, Ptr::new(block))).addr()
        } else {
            0
        };
        e.mem.set_u32(FACTORY_SLOT, factory);
        e.mem.set_u32(FACTORY_ALIAS_SLOT, factory);
    }
    if e.mem.u32(FACTORY_ALIAS_SLOT) == 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00a2_9680,
            crate::crt::ni_alloc::empty(e);
            words FACTORY_INIT_FAIL_TEXT
        );
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        (0x00a3_05b0, ni_sprintf_entry as AbiFn),
        entry!(0x00a4_d5f0, map_base_set_value(Ptr, Ptr, u32, u32)),
        entry!(0x00e9_1e60, set_renderer(Ptr, u32)),
        entry!(0x00e9_1ea0, purge_all_shader_renderer_data(Ptr)),
        entry!(0x00e9_1eb0, get_minor_pixel_shader_version(Ptr, u32) -> u32),
        entry!(0x00e9_1ec0, create_pixel_shader_version(Ptr, u32, u32) -> u32),
        entry!(0x00e9_1ee0, get_major_pixel_shader_version(Ptr, u32) -> u32),
        entry!(0x00e9_1ef0, create_vertex_shader_version(Ptr, u32, u32) -> u32),
        entry!(0x00e9_1f10, get_instance() -> u32),
        entry!(0x00e9_1f20, get_first_program_directory(Ptr, u32) -> u32),
        entry!(0x00e9_1f40, get_next_program_directory(Ptr, u32) -> u32),
        entry!(0x00e9_1f60, add_program_directory(Ptr, u32) -> u32),
        entry!(0x00e9_1f80, remove_program_directory(Ptr, u32) -> u32),
        entry!(0x00e9_1fa0, remove_all_program_directories(Ptr) -> u32),
        entry!(0x00e9_1fc0, get_renderer_string(Ptr) -> u32),
        entry!(0x00e9_2080, sdm_shutdown()),
        entry!(0x00e9_20a0, retrieve_shader(Ptr, u32, u32, u8) -> u32),
        entry!(0x00e9_21d0, find_shader(Ptr, u32, u32) -> u32),
        entry!(0x00e9_2270, release_shader_from_library(Ptr, u32, u32) -> bool),
        entry!(
            0x00e9_2330,
            release_shader_from_library_by_shader(Ptr, u32) -> bool
        ),
        entry!(0x00e9_23f0, remove_shader(Ptr, u32, u32)),
        entry!(0x00e9_2460, remove_all_shaders(Ptr)),
        entry!(0x00e9_2470, restore_all_shader_renderer_data(Ptr)),
        entry!(0x00e9_2520, shader_string_map_destruct(Ptr)),
        entry!(0x00e9_2590, keys_equal(Ptr, u32, u32) -> bool),
        entry!(0x00e9_25a0, library_string_map_destruct(Ptr)),
        entry!(
            0x00e9_2610,
            shader_map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(
            0x00e9_2650,
            shader_pointer_map_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(
            0x00e9_2690,
            shader_string_map_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(
            0x00e9_26b0,
            library_map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(
            0x00e9_26f0,
            library_pointer_map_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x00e9_2730, is_default_implementation(Ptr, u32) -> bool),
        entry!(0x00e9_2760, pointer_map_get_at_ref(Ptr, u32, Ptr) -> bool),
        entry!(0x00e9_27f0, pointer_map_set_at_ref(Ptr, u32, u32)),
        entry!(0x00e9_2910, string_map_set_value_ref(Ptr, u32, u32, u32)),
        entry!(0x00e9_29c0, insert_shader(Ptr, u32, u32)),
        entry!(0x00e9_2a40, insert_library(Ptr, u32)),
        entry!(0x00e9_2a70, find_library(Ptr, u32) -> u32),
        entry!(0x00e9_2ae0, remove_library(Ptr, u32)),
        entry!(0x00e9_2b50, get_first_library(Ptr) -> u32),
        entry!(0x00e9_2be0, get_next_library(Ptr) -> u32),
        entry!(0x00e9_2c40, remove_all_libraries(Ptr)),
        entry!(
            0x00e9_2cd0,
            library_string_map_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x00e9_2cf0, construct(Ptr) -> Ptr),
        entry!(0x00e9_2dc0, destruct(Ptr)),
        entry!(0x00e9_2e30, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00e9_2e60, sdm_init()),
    ]
}
