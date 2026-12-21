//! Distant LOD lighting property, its shared data and the two lazy shader maps.

use super::{
    bs_shader::assign_pointer,
    d3d_shader_factory::{self as factory, release_if_non_null},
    program_factory::{free_mm_if_deleting, free_sized_if_deleting},
    FAMILY,
};
use crate::nimain::helpers::{ni_alloc, ni_new};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

const VTABLE: u32 = 0x010a_dad0;
const GROUP: u32 = 0x7c;
const TEXTURE: u32 = 0x80;
const CLAMP: u32 = 0x84;
const PARAMETERS: u32 = 0x88;
const PROPERTY_SIZE: u32 = 0x8c;
const MAP_VTABLE: u32 = 0x010a_dbac;
const BASE_VTABLE: u32 = 0x010a_de34;
const MEMORY_MANAGER: u32 = 0x011f_6238;

fn construct_distant(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::scene_node::FAMILY,
        0x00b7_1720,
        crate::scene_node::property::construct(e, this)
    );
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + TEXTURE, 0);
    e.mem.set_u32(base + GROUP, 0);
    e.mem.set_u32(base + 0x58, 3);
    e.mem.set_u32(base + 0x1c, 2);
    this
}

pub(super) fn init_buckets(e: &mut Engine, map: u32, base: u32, count: u32) {
    e.mem.set_u32(map, base);
    e.mem.set_u32(map + 4, count);
    e.mem.set_u32(map + 12, 0);
    let table = ni_alloc(e, count * 4);
    let bytes = e.mem.u32(map + 4).wrapping_mul(4);
    e.mem.set_u32(map + 8, table);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, table, 0, bytes)
    );
}

pub(super) fn static_map(
    e: &mut Engine,
    map: u32,
    base: u32,
    vtable: u32,
    cleanup: u32,
    owns_keys: bool,
) -> u32 {
    let guard = map + if owns_keys { 0x14 } else { 0x10 };
    if e.mem.u32(guard) & 1 == 0 {
        e.mem.set_u32(guard, e.mem.u32(guard) | 1);
        init_buckets(e, map, base, 0x25);
        if owns_keys {
            e.mem.set_u8(map + 0x10, 1);
        }
        e.mem.set_u32(map, vtable);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_658f,
            crate::crt::runtime::atexit(e, Ptr::new(cleanup))
        );
    }
    map
}

// Typed from 00b57e70
pub fn init_list(e: &mut Engine, list: Ptr) {
    for offset in [8, 4, 0] {
        e.mem.set_u32(list.addr() + offset, 0);
    }
}

// Typed from 00b57e80
pub fn set_clamp_d3d(e: &mut Engine, this: Ptr, mode: u32) {
    e.mem
        .set_u32(this.addr() + CLAMP, if mode == 3 { 0 } else { 3 });
}

// Typed from 00b57f90
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    construct_distant(e, this)
}

// Typed from 00b57fe0
pub fn set_clamp(e: &mut Engine, this: Ptr, mode: u32) {
    e.mem.set_u32(this.addr() + CLAMP, mode);
}

// Typed from 00b57ff0
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + GROUP, 0);
    let texture = e.mem.u32(base + TEXTURE);
    release_if_non_null(e, texture);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b7_1410,
        crate::dispatch::lifecycle::destruct_8(e, this)
    );
}

// Typed from 00b58070
pub fn set_hidden(e: &mut Engine, on: u8) -> u8 {
    let word = e.mem.u32(0x011f_9644).wrapping_add(0x30);
    let previous = e.mem.u8(word) & 1;
    let flags = e.mem.u32(word);
    e.mem
        .set_u32(word, if on != 0 { flags | 1 } else { flags & !1 });
    previous
}

// Typed from 00b58090
pub fn base_texture(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + TEXTURE)
}

// Typed from 00b580a0
pub fn destroy_map(e: &mut Engine, this: Ptr) {
    factory::map_level_down(e, this, MAP_VTABLE);
    factory::map_level_down(e, this, BASE_VTABLE);
    factory::map_free(e, this, 0);
}

// Typed from 00b58110
pub fn delete(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(FAMILY, 0x00b5_7ff0, destroy(e, this));
    free_sized_if_deleting(e, this, u32::from(flags), PROPERTY_SIZE)
}

// Typed from 00b58140
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, process: u32) {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b7_02b0,
        crate::shader::lod_stream::copy(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(process)
        )
    );
    let texture = e.mem.u32(this.addr() + TEXTURE);
    assign_pointer(e, clone.addr() + TEXTURE, texture);
    for offset in [CLAMP, PARAMETERS, GROUP] {
        let value = e.mem.u32(this.addr() + offset);
        e.mem.set_u32(clone.addr() + offset, value);
    }
}

// Typed from 00b581c0
pub fn destroy_parameters(e: &mut Engine, this: Ptr) {
    for offset in [0x24, 0x20, 0x1c, 0x18, 8] {
        let member = e.mem.u32(this.addr() + offset);
        release_if_non_null(e, member);
    }
    e.mem.set_u32(this.addr(), 0x0101_dce4);
    e.call(0x00fd_f1c4, &args![0x011f_4400u32]);
}

// Typed from 00b582b0
pub fn set_shared(e: &mut Engine, this: Ptr, key: u32, value: u32) {
    factory::set_counted(e, this, key, value, false);
}

// Typed from 00b58400
pub fn delete_map(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(FAMILY, 0x00b5_80a0, destroy_map(e, this));
    free_mm_if_deleting(e, this, u32::from(flags))
}

// Typed from 00b58420
pub fn create_clone(e: &mut Engine, this: Ptr, process: u32) -> Ptr {
    let clone = Ptr::new(ni_new(e, PROPERTY_SIZE));
    if !clone.is_null() {
        construct_distant(e, clone);
    }
    typed_call!(FAMILY, 0x00b5_8140, copy_members(e, this, clone, process));
    clone
}

// Typed from 00b584c0
pub fn delete_parameters(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(FAMILY, 0x00b5_81c0, destroy_parameters(e, this));
    free_sized_if_deleting(e, this, u32::from(flags), 0x34)
}

// Typed from 00b584e0
pub fn append(e: &mut Engine, list: Ptr, element: Ptr) {
    let item = e.call(0x00aa_3e40, &args![MEMORY_MANAGER, 12u32]).u32();
    crate::scene_node::pointer_list::link_word(e, list.addr(), item, element, true);
}

// Typed from 00b58530
pub fn clear(e: &mut Engine, list: Ptr) {
    let mut item = e.mem.u32(list.addr());
    while item != 0 {
        let next = e.mem.u32(item);
        e.mem.set_u32(item.wrapping_add(8), 0);
        e.call(0x00aa_4060, &args![MEMORY_MANAGER, item]);
        item = next;
    }
    for offset in [8, 0, 4] {
        e.mem.set_u32(list.addr() + offset, 0);
    }
}

// Typed from 00b585c0
pub fn group_map(e: &mut Engine) -> u32 {
    static_map(e, 0x011f_965c, 0x010a_de18, 0x010a_f6b0, 0x00fd_cc40, false)
}

// Typed from 00b58670
pub fn shared_map(e: &mut Engine) -> u32 {
    static_map(e, 0x011f_9670, BASE_VTABLE, MAP_VTABLE, 0x00fd_cc30, false)
}

// Typed from 00b58720
pub fn has_shared(e: &mut Engine, key: u32) -> bool {
    if key == 0 {
        return false;
    }
    e.with_stack(4, |e, result| {
        let map = typed_call!(FAMILY, 0x00b5_8670, shared_map(e));
        let found = typed_call!(
            FAMILY,
            0x00e9_2760,
            factory::pointer_map_get_at_ref(e, Ptr::new(map), key, result)
        );
        let held = e.mem.u32(result.addr());
        release_if_non_null(e, held);
        found && held != 0
    })
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00b5_7e70, init_list(Ptr)),
        entry!(0x00b5_7e80, set_clamp_d3d(Ptr, u32)),
        entry!(0x00b5_7f90,construct(Ptr) -> Ptr),
        entry!(0x00b5_7fe0, set_clamp(Ptr, u32)),
        entry!(0x00b5_7ff0, destroy(Ptr)),
        entry!(0x00b5_8070,set_hidden(u8) -> u8),
        entry!(0x00b5_8090,base_texture(Ptr) -> u32),
        entry!(0x00b5_80a0, destroy_map(Ptr)),
        entry!(0x00b5_8110,delete(Ptr,u8) -> Ptr),
        entry!(0x00b5_8140, copy_members(Ptr, Ptr, u32)),
        entry!(0x00b5_81c0, destroy_parameters(Ptr)),
        entry!(0x00b5_82b0, set_shared(Ptr, u32, u32)),
        entry!(0x00b5_8400,delete_map(Ptr,u8) -> Ptr),
        entry!(0x00b5_8420,create_clone(Ptr,u32) -> Ptr),
        entry!(0x00b5_84c0,delete_parameters(Ptr,u8) -> Ptr),
        entry!(0x00b5_84e0, append(Ptr, Ptr)),
        entry!(0x00b5_8530, clear(Ptr)),
        entry!(0x00b5_85c0,group_map() -> u32),
        entry!(0x00b5_8670,shared_map() -> u32),
        entry!(0x00b5_8720,has_shared(u32) -> bool),
    ]
}
