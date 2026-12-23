use crate::havok::ragdoll_motion::release_reference as release;
use engine_core::prelude::*;
const CINFO_ARRAY_FREE_SLOT: u32 = 0x010c_8d08;

const VTABLE_CINFO_ARRAY: u32 = 0x010c_8d00;

fn free_static_array_buffer(e: &mut Engine, array: u32, slot: u32) {
    let buffer = e.mem.u32(array + ARRAY_BUFFER);
    if buffer != 0 {
        let routine = e.mem.u32(slot);
        e.call(routine, &args![array, buffer]);
        e.mem.set_u32(array + ARRAY_BUFFER, 0);
        e.mem.set_u32(array + 0xc, 0);
        e.mem.set_u32(array + ARRAY_SIZE, 0);
    }
}

const ARRAY_BUFFER: u32 = 4;

const ARRAY_SIZE: u32 = 8;

const TYPE_ARRAY_FREE_SLOT: u32 = 0x010c_8d1c;

const VTABLE_TYPE_ARRAY: u32 = 0x010c_8d14;

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const FIXED_STRING_ASSIGN: u32 = 0x00a5_b690;

const FIXED_STRING_DEFAULT: u32 = 0x0109_b220;

const VTABLE_TEMPLATE_DATA: u32 = 0x010c_8d3c;

pub(in crate::havok) fn free_array_buffer(e: &mut Engine, array: u32, buffer: u32) {
    e.vcall(array, 8, &args![buffer]);
    e.mem.set_u32(array + ARRAY_BUFFER, 0);
    e.mem.set_u32(array + 0xc, 0);
    e.mem.set_u32(array + ARRAY_SIZE, 0);
}

// Typed from 00cb9fd0
pub fn frees_the_buffer_of_a_cinfo_array(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_CINFO_ARRAY);
    free_static_array_buffer(e, this.addr(), CINFO_ARRAY_FREE_SLOT);
}

// Typed from 00cba000
pub fn frees_the_buffer_of_a_type_array(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_TYPE_ARRAY);
    free_static_array_buffer(e, this.addr(), TYPE_ARRAY_FREE_SLOT);
}

// Typed from 00cba0d0
pub fn releases_the_non_null_pointers(e: &mut Engine, _this: Ptr, pointers: u32, count: u32) {
    let mut index = 0;
    while index < count {
        let object = e.mem.u32(pointers.wrapping_add(4 * index));
        if object != 0 {
            release(e, object);
        }
        index += 1;
    }
}

// Typed from 00cba110
pub fn constructs_a_template_data(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3a0, crate::nimain::object::construct(e, crate::word_as(this)); words this);
    e.mem.set_u32(me, VTABLE_TEMPLATE_DATA);
    let default_handle: u32 = e.global(FIXED_STRING_DEFAULT);
    e.mem.set_u32(me + 8, default_handle);
    e.mem.set_u32(me + 0xc, VTABLE_CINFO_ARRAY);
    for offset in [0x10u32, 0x14, 0x18] {
        e.mem.set_u32(me + offset, 0);
    }
    e.mem.set_u32(me + 0x1c, VTABLE_TYPE_ARRAY);
    for offset in [0x20u32, 0x24, 0x28] {
        e.mem.set_u32(me + offset, 0);
    }
    let old = e.mem.u32(me + 8);
    if old != 0 {
        let fresh = e.call(FIXED_STRING_ASSIGN, &args![0u32]).u32();
        e.mem.set_u32(me + 8, fresh);
        if old != e.global::<u32>(FIXED_STRING_DEFAULT) {
            e.call(INTERLOCKED_DECREMENT, &args![old.wrapping_sub(8)]);
        }
    }
    this
}

// Typed from 00cba1d0
pub fn destroys_a_template_data(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    e.mem.set_u32(me, VTABLE_TEMPLATE_DATA);
    let size = e.mem.u32(me + 0x14);
    if size != 0 {
        let mut index = 0;
        loop {
            let cinfo = e.mem.u32(e.mem.u32(me + 0x10) + 4 * index);
            if cinfo != 0 {
                e.vcall(cinfo, 0, &args![1u32]);
            }
            index += 1;
            if index >= e.mem.u32(me + 0x14) {
                break;
            }
        }
    }
    let cinfos = me + 0xc;
    let buffer = e.mem.u32(me + 0x10);
    if buffer != 0 {
        free_array_buffer(e, cinfos, buffer);
    }
    let types = me + 0x1c;
    e.mem.set_u32(types, VTABLE_TYPE_ARRAY);
    free_static_array_buffer(e, types, TYPE_ARRAY_FREE_SLOT);
    e.mem.set_u32(cinfos, VTABLE_CINFO_ARRAY);
    free_static_array_buffer(e, cinfos, CINFO_ARRAY_FREE_SLOT);
    let name = e.mem.u32(me + 8);
    if name != e.global::<u32>(FIXED_STRING_DEFAULT) {
        e.call(INTERLOCKED_DECREMENT, &args![name.wrapping_sub(8)]);
    }
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3d0, crate::nimain::object::destruct(e, crate::word_as(this)); words this);
}
