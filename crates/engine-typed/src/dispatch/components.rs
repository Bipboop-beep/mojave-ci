//! Object fields and shared component operations.

use engine_core::{args, entry, AbiFn, Engine, Ptr};
fn component_element(e: &mut Engine, number: u32) -> u32 {
    let object = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004e_3270,
        crate::game_update::image_space::image_space_manager(e)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_bbc0,
        crate::cell_refs::components::teswater_get_offset(
            e,
            crate::word_as(object),
            crate::word_as(number)
        )
    )
}

fn component_interface_of(e: &mut Engine, this: Ptr, by: u32, out: Ptr) -> u32 {
    if !this.is_null() {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009f_ceb0,
            crate::dispatch::methods::e_pointer_get_e_pointer(
                e,
                crate::word_as(Ptr::<()>::new(this.addr().wrapping_add(by))),
                crate::word_as(out)
            )
        )
    } else {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009f_ceb0,
            crate::dispatch::methods::e_pointer_get_e_pointer(
                e,
                crate::word_as(Ptr::<()>::NULL),
                crate::word_as(out)
            )
        )
    }
}

fn component_enter(e: &mut Engine, section: u32) {
    e.call(0x00fd_f05c, &args![section]);
}

fn component_leave(e: &mut Engine, section: u32) {
    e.call(0x00fd_f100, &args![section]);
}

fn component_flag_set(e: &mut Engine, this: Ptr, value: u32, mask: u32) -> u32 {
    const ARGUMENT: u32 = 4;
    let flags = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    let flags = if value != 0 {
        flags | mask
    } else {
        flags & (!mask)
    };
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), flags);
    0
}

fn component_allocated_or_out_of_memory(block: u32) -> u32 {
    const MASK: u32 = 0x7ff8_fff2;
    const E_OUTOFMEMORY: u32 = 0x8007_000e;
    let mask = if block != 0 { u32::MAX } else { 0u32 };
    (mask & MASK).wrapping_add(E_OUTOFMEMORY)
}

fn component_reader_alignment(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x18;
    const SLOT: u32 = 0x10;
    let held = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    e.vcall(held, SLOT, &args![]).u32()
}

fn component_pad_word(e: &mut Engine, this: Ptr, index: i32, offset: u32) -> u32 {
    const STRIDE: u32 = 0x2c;
    e.mem.u32(
        this.addr()
            .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE))
            .wrapping_add(offset),
    )
}

fn component_binding_addr(this: Ptr, device: i32, slot: i32) -> u32 {
    const BINDINGS: u32 = 0x1b94;
    const BINDING_SLOTS: i32 = 0x1c;
    {
        let index = device.wrapping_mul(BINDING_SLOTS).wrapping_add(slot);
        this.addr()
            .wrapping_add(BINDINGS)
            .wrapping_add(u32::from_ne_bytes(index.to_ne_bytes()))
    }
}

fn component_release(e: &mut Engine, field: u32) {
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 4;
    let object = e.mem.u32(field);
    if (object != 0) && (e.call(0x00fd_f1c4, &args![object + FIELD_4]).u32() == 0) {
        e.vcall(object, SLOT, &args![]);
    }
}

fn component_put_byte(e: &mut Engine, state: u32, byte: u32) {
    const DS_PENDING_BUFFER: u32 = 8;
    const DS_PENDING: u32 = 0x14;
    let buffer = e.mem.u32(state + DS_PENDING_BUFFER);
    let pending = e.mem.u32(state + DS_PENDING);
    e.mem
        .set_u8(buffer.wrapping_add(pending), byte.to_le_bytes()[0]);
    e.mem.set_u32(state + DS_PENDING, pending.wrapping_add(1));
}

fn component_memory_free(e: &mut Engine, block: u32) {
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    e.call(0x00aa_4060, &args![MEMORY_MANAGER, block]);
}

fn component_release_fixed_string(e: &mut Engine, handle: u32) {
    const FIXED_STRING_EMPTY: u32 = 0x0109_b220;
    const STEP: u32 = 8;
    if handle != e.mem.u32(FIXED_STRING_EMPTY) {
        e.call(0x00fd_f1c4, &args![handle.wrapping_sub(STEP)]);
    }
}

fn component_release_array(e: &mut Engine, array: u32) {
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 8;
    const SLOT: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.i32(array + FIELD_8);
    e.mem.set_u32(array + FIELD_4, 0);
    if capacity >= 0 {
        let bytes = (u32::from_ne_bytes(capacity.to_ne_bytes()) & MASK).wrapping_mul(STRIDE);
        let data = e.mem.u32(array);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + FIELD_8, RECORD);
}

fn component_release_2(e: &mut Engine, object: u32) {
    const REF_COUNT: u32 = 4;
    const SLOT: u32 = 4;
    if object != 0 {
        let count = e.call(0x00fd_f1c4, &args![object + REF_COUNT]).u32();
        if count == 0 {
            e.vcall(object, SLOT, &args![]);
        }
    }
}

fn component_release_facet(e: &mut Engine, facet: u32) {
    const SLOT: u32 = 0;
    let deleted = engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x00ac_b770,
        crate::facegen::streambuf::facet_decref(e, crate::word_as(facet))
    )
    .addr();
    if deleted != 0 {
        e.vcall(deleted, SLOT, &args![1u32]);
    }
}

fn component_register_at_exit(e: &mut Engine, exit_fn: u32) {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(exit_fn))
    );
}

fn component_four_floats(e: &mut Engine, value: u32, this: u32) {
    let f = engine_core::x87::x87_quiet_bits(e.mem.u32(value));
    engine_core::typed_call!(
        crate::anim_keys::FAMILY,
        0x00a6_db50,
        crate::anim_keys::quaternion::from_floats(
            e,
            crate::word_as(this),
            crate::word_as(f),
            crate::word_as(f),
            crate::word_as(f),
            crate::word_as(f)
        )
    );
}

fn component_bits_or(e: &mut Engine, global: u32, keep: u32, value: u32) {
    let old = e.mem.u32(global);
    e.mem.set_u32(global, (old & keep) | value);
}

fn component_object_with_vtable(e: &mut Engine, this: u32, word: u32, vtable: u32, exit_fn: u32) {
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00b0_0e40,
        crate::archives::tasklets::callback_construct(
            e,
            crate::word_as(this),
            crate::word_as(word)
        )
    );
    e.mem.set_u32(this, vtable);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(exit_fn))
    );
}

fn component_cleared_table(e: &mut Engine, this: u32, count: u32, vtable: u32, exit_fn: u32) {
    const ARGUMENT: u32 = 0x94;
    const FIELD_8: u32 = 8;
    const STRIDE: u32 = 4;
    let block = e.call(0x00aa_1070, &args![ARGUMENT]).u32();
    let n = e.mem.u32(count);
    e.mem.set_u32(this + FIELD_8, block);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(
            e,
            crate::word_as(block),
            0u32,
            crate::word_as(n.wrapping_mul(STRIDE))
        )
    );
    e.mem.set_u32(this, vtable);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(exit_fn))
    );
}

fn component_tls_index(e: &mut Engine, global: u32, destructor: u32) {
    let index = e.call(0x00fd_f048, &args![]).u32();
    e.mem.set_u32(global, index);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(destructor))
    );
}

// Typed from 00800d10
pub fn initialize_offset(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD_240: u32 = 0x240;
    const STRIDE: u32 = 4;
    const FIELD_244: u32 = 0x244;
    let at = this.addr();
    let count = e.mem.u32(at + FIELD_240);
    e.mem.set_u32(
        at.wrapping_add(count.wrapping_mul(STRIDE)) + FIELD_244,
        value,
    );
    let count = e.mem.u32(at + FIELD_240).wrapping_add(1);
    e.mem.set_u32(at + FIELD_240, count);
}

// Typed from 008019d0
pub fn update_switch(e: &mut Engine, _this: Ptr) {
    const ARGUMENT: u32 = 0xa;
    const ARGUMENT_2: u32 = 0xb;
    const SLOT: u32 = 0x14;
    const SHADER_ON: u32 = 0x0120_07fc;
    let first = component_element(e, ARGUMENT);
    e.call(0x004f_15a0, &args![first, 0u32]);
    let second = component_element(e, ARGUMENT_2);
    e.call(0x004f_15a0, &args![second, 0u32]);
    let first = component_element(e, ARGUMENT);
    e.vcall(first, SLOT, &args![]);
    let second = component_element(e, ARGUMENT_2);
    e.vcall(second, SLOT, &args![]);
    e.mem.set_u32(SHADER_ON, 0);
}

// Typed from 00864050
pub fn destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0086_3d60,
            crate::forms::lifecycle::tessaveloadgame_destruct(e, crate::word_as(this))
        );
        if (flags & 1) != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(this))
            );
        }
        this
    }
}

// Typed from 00864080
pub fn destruct_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0085_7350,
            crate::dispatch::forward::tessaveloadgame_forward_init_array_destruct(
                e,
                crate::word_as(this)
            )
        );
        if (flags & 1) != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(this))
            );
        }
        this
    }
}

// Typed from 008640b0
pub fn destruct_3(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    {
        e.call(0x0086_3f00, &args![this]);
        if (flags & 1) != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(this))
            );
        }
        this
    }
}

// Typed from 009f9c80
pub fn e_outofmemory_query_e_outofmemory(e: &mut Engine, this: Ptr, source: Ptr) -> u32 {
    const E_OUTOFMEMORY: u32 = 0x8007_000e;
    if source != this {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009f_9c20,
            crate::dispatch::operations::co_task_mem_free_update_co_task_mem_free(
                e,
                crate::word_as(this)
            )
        );
        if {
            let hr = e.call(0x009f_9bb0, &args![this, source]).u32();
            (i32::from_ne_bytes(hr.to_ne_bytes())) < 0
        } {
            return E_OUTOFMEMORY;
        }
    }
    0
}

// Typed from 009f9cd0
pub fn co_task_mem_alloc_query_co_task_mem_alloc(e: &mut Engine, source: Ptr) -> Ptr {
    const ARGUMENT: u32 = 0x48;
    let block = e.call(0x00fd_f460, &args![ARGUMENT]).u32();
    if block == 0 {
        return Ptr::<()>::NULL;
    }
    if !({
        let hr = e
            .call(0x009f_9bb0, &args![Ptr::<()>::new(block), source])
            .u32();
        (i32::from_ne_bytes(hr.to_ne_bytes())) < 0
    }) {
        return Ptr::<()>::new(block);
    }
    e.call(0x00fd_f45c, &args![block]);
    Ptr::<()>::NULL
}

// Typed from 009fa260
pub fn query_interface_id(e: &mut Engine, this: Ptr, id: Ptr, out: Ptr) -> u32 {
    const INTERFACE_ID: u32 = 0x0109_3c3c;
    const ARGUMENT: u32 = 0xc;
    const INTERFACE_ID_2: u32 = 0x0109_3b7c;
    const ARGUMENT_2: u32 = 0x10;
    if e.call(0x009f_9980, &args![id, Ptr::<()>::new(INTERFACE_ID)])
        .u32()
        != 0
    {
        return component_interface_of(e, this, ARGUMENT, out);
    }
    if e.call(0x009f_9980, &args![id, Ptr::<()>::new(INTERFACE_ID_2)])
        .u32()
        == 0
    {
        return engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009f_cf10,
            crate::dispatch::operations::e_pointer_update_e_pointer_2(
                e,
                crate::word_as(this),
                crate::word_as(id),
                crate::word_as(out)
            )
        );
    }
    component_interface_of(e, this, ARGUMENT_2, out)
}

// Typed from 009fa4e0
pub fn c_async_output_pin_update_argument(e: &mut Engine, this: Ptr, value: u32) -> u32 {
    const ARGUMENT: u32 = 0x10;
    const ARGUMENT_2: u32 = 0x1c;
    let section = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    component_enter(e, section);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), value);
    component_leave(e, section);
    0
}

// Typed from 009fa510
#[allow(clippy::too_many_arguments)]
pub fn c_async_output_pin_get_e_notimpl(
    _e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
    _unused_7: u32,
) -> u32 {
    const E_NOTIMPL: u32 = 0x8000_4001;
    E_NOTIMPL
}

// Typed from 009fa800
pub fn c_media_sample_get(e: &mut Engine, this: Ptr, value: u32) -> u32 {
    component_flag_set(e, this, value, 1)
}

// Typed from 009fa840
pub fn c_media_sample_get_u32(e: &mut Engine, this: Ptr, value: u32) -> u32 {
    const ARGUMENT: u32 = 4;
    component_flag_set(e, this, value, ARGUMENT)
}

// Typed from 009fa880
pub fn c_media_sample_get_u32_2(e: &mut Engine, this: Ptr, value: u32) -> u32 {
    const ARGUMENT: u32 = 2;
    component_flag_set(e, this, value, ARGUMENT)
}

// Typed from 009fa8d0
pub fn c_media_sample_update_argument(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    const ARGUMENT: u32 = 4;
    const MASK: u8 = 8;
    const ARGUMENT_2: u32 = 0x3c;
    if (e.mem.u8(this.addr().wrapping_add(ARGUMENT)) & MASK) == 0 {
        e.mem.set_u32(out.addr(), 0);
        return 1;
    }
    let media_type = e.mem.u32(this.addr().wrapping_add(ARGUMENT_2));
    let copy = e
        .call(0x009f_9cd0, &args![Ptr::<()>::new(media_type)])
        .ptr::<()>()
        .addr();
    e.mem.set_u32(out.addr(), copy);
    component_allocated_or_out_of_memory(copy)
}

// Typed from 009fac30
pub fn c_mem_allocator_query_interface_id(e: &mut Engine, this: Ptr, id: Ptr, out: Ptr) -> u32 {
    const INTERFACE_ID: u32 = 0x0109_3bbc;
    const INTERFACE_ID_2: u32 = 0x0109_3bac;
    const ARGUMENT: u32 = 0x5c;
    const ARGUMENT_2: u32 = 0xc;
    let hands_out = (e
        .call(0x009f_9980, &args![id, Ptr::<()>::new(INTERFACE_ID)])
        .u32()
        != 0)
        || ((e
            .call(0x009f_9980, &args![id, Ptr::<()>::new(INTERFACE_ID_2)])
            .u32()
            != 0)
            && (e.mem.u32(this.addr().wrapping_add(ARGUMENT)) != 0));
    if !hands_out {
        return engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009f_cf10,
            crate::dispatch::operations::e_pointer_update_e_pointer_2(
                e,
                crate::word_as(this),
                crate::word_as(id),
                crate::word_as(out)
            )
        );
    }
    component_interface_of(e, this, ARGUMENT_2, out)
}

// Typed from 009fb480
pub fn query_interface_id_2(e: &mut Engine, this: Ptr, id: Ptr, out: Ptr) -> u32 {
    const INTERFACE_ID: u32 = 0x0109_3bec;
    const ARGUMENT: u32 = 0xc;
    const INTERFACE_ID_2: u32 = 0x0109_3bfc;
    const INTERFACE_ID_3: u32 = 0x0109_3f24;
    const INTERFACE_ID_4: u32 = 0x0109_3b9c;
    const ARGUMENT_2: u32 = 0x10;
    if e.call(0x009f_9980, &args![id, Ptr::<()>::new(INTERFACE_ID)])
        .u32()
        != 0
    {
        return component_interface_of(e, this, ARGUMENT, out);
    }
    if e.call(0x009f_9980, &args![id, Ptr::<()>::new(INTERFACE_ID_2)])
        .u32()
        != 0
    {
        return component_interface_of(e, this, ARGUMENT, out);
    }
    if e.call(0x009f_9980, &args![id, Ptr::<()>::new(INTERFACE_ID_3)])
        .u32()
        != 0
    {
        return component_interface_of(e, this, ARGUMENT, out);
    }
    if e.call(0x009f_9980, &args![id, Ptr::<()>::new(INTERFACE_ID_4)])
        .u32()
        != 0
    {
        return component_interface_of(e, this, ARGUMENT_2, out);
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_cf10,
        crate::dispatch::operations::e_pointer_update_e_pointer_2(
            e,
            crate::word_as(this),
            crate::word_as(id),
            crate::word_as(out)
        )
    )
}

// Typed from 009fb5d0
pub fn update_argument(e: &mut Engine, this: Ptr, object: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x2c;
    const SLOT: u32 = 4;
    const ARGUMENT_2: u32 = 0xc;
    const SLOT_2: u32 = 8;
    let section = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    component_enter(e, section);
    if !object.is_null() {
        e.vcall(object.addr(), SLOT, &args![]);
    }
    let old = e.mem.u32(this.addr().wrapping_add(ARGUMENT_2));
    if old != 0 {
        e.vcall(old, SLOT_2, &args![]);
    }
    {
        let value = object.addr();
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), value)
    };
    component_leave(e, section);
    0
}

// Typed from 009fb650
pub fn c_async_reader_update_e_pointer(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    const E_POINTER: u32 = 0x8000_4003;
    const ARGUMENT: u32 = 0x2c;
    const ARGUMENT_2: u32 = 0xc;
    const SLOT: u32 = 4;
    if out.is_null() {
        return E_POINTER;
    }
    let section = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    component_enter(e, section);
    if e.mem.u32(this.addr().wrapping_add(ARGUMENT_2)) != 0 {
        let held = e.mem.u32(this.addr().wrapping_add(ARGUMENT_2));
        e.vcall(held, SLOT, &args![]);
    }
    let held = e.mem.u32(this.addr().wrapping_add(ARGUMENT_2));
    e.mem.set_u32(out.addr(), held);
    component_leave(e, section);
    0
}

// Typed from 009fc300
pub fn vfw_e_not_stopped_query_argument(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x14;
    const ARGUMENT_2: u32 = 0x1c;
    const VFW_E_NOT_STOPPED: u32 = 0x8004_0224;
    const ARGUMENT_3: u32 = 0xc;
    let section = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    component_enter(e, section);
    let owner = e.mem.u32(this.addr().wrapping_add(ARGUMENT_2));
    if ({
        let base = Ptr::<()>::new(owner);
        e.mem.u32(base.addr().wrapping_add(ARGUMENT))
    }) != 0
    {
        component_leave(e, section);
        return VFW_E_NOT_STOPPED;
    }
    let hr = e
        .call(
            0x009f_a380,
            &args![Ptr::<()>::new(this.addr().wrapping_sub(ARGUMENT_3))],
        )
        .u32();
    component_leave(e, section);
    hr
}

// Typed from 009fc390
pub fn c_async_output_pin_query_e_pointer(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    const E_POINTER: u32 = 0x8000_4003;
    const ARGUMENT: u32 = 0x14;
    const ARGUMENT_2: u32 = 0xc;
    const ARGUMENT_3: u32 = 0x28;
    const VFW_E_NOT_CONNECTED: u32 = 0x8004_0209;
    if out.is_null() {
        return E_POINTER;
    }
    let section = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    component_enter(e, section);
    if e.mem.u32(this.addr().wrapping_add(ARGUMENT_2)) != 0 {
        e.call(
            0x009f_9bb0,
            &args![out, Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT_3))],
        );
        component_leave(e, section);
        return 0;
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_9a30,
        crate::dispatch::operations::clear(e, crate::word_as(out))
    );
    component_leave(e, section);
    VFW_E_NOT_CONNECTED
}

// Typed from 009fcab0
pub fn e_pointer_update_operator_new(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    const E_POINTER: u32 = 0x8000_4003;
    const ARGUMENT: u32 = 0x14;
    const ARGUMENT_2: u32 = 0xc;
    if out.is_null() {
        return E_POINTER;
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    let made = if block != 0 {
        e.call(
            0x009f_c780,
            &args![
                Ptr::<()>::new(block),
                Ptr::<()>::new(this.addr().wrapping_sub(ARGUMENT_2)),
                Ptr::<()>::NULL
            ],
        )
        .ptr::<()>()
        .addr()
    } else {
        0u32
    };
    e.mem.set_u32(out.addr(), made);
    component_allocated_or_out_of_memory(made)
}

// Typed from 009fcdc0
pub fn e_pointer_update_operator_new_2(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    const E_POINTER: u32 = 0x8000_4003;
    const ARGUMENT: u32 = 0x30;
    const ARGUMENT_2: u32 = 0xc;
    if out.is_null() {
        return E_POINTER;
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    let made = if block != 0 {
        e.call(
            0x009f_c600,
            &args![
                Ptr::<()>::new(block),
                Ptr::<()>::new(this.addr().wrapping_sub(ARGUMENT_2)),
                Ptr::<()>::NULL
            ],
        )
        .ptr::<()>()
        .addr()
    } else {
        0u32
    };
    e.mem.set_u32(out.addr(), made);
    component_allocated_or_out_of_memory(made)
}

// Typed from 009fd200
pub fn update_operator_delete(e: &mut Engine, this: Ptr, position: Ptr) -> u32 {
    const ARGUMENT: u32 = 4;
    const STEP: u32 = 4;
    const ARGUMENT_2: u32 = 8;
    const ARGUMENT_3: u32 = 0x10;
    const ARGUMENT_4: u32 = 0xc;
    const ARGUMENT_5: u32 = 0x14;
    if position.is_null() {
        return 0;
    }
    let node = position;
    let previous = e.mem.u32(node.addr().wrapping_add(0));
    if previous == 0 {
        let next = e.mem.u32(node.addr().wrapping_add(ARGUMENT));
        e.mem.set_u32(this.addr().wrapping_add(0), next);
    } else {
        let next = e.mem.u32(node.addr().wrapping_add(ARGUMENT));
        e.mem.set_u32(previous.wrapping_add(STEP), next);
    }
    let next = e.mem.u32(node.addr().wrapping_add(ARGUMENT));
    if next == 0 {
        let previous = e.mem.u32(node.addr().wrapping_add(0));
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), previous);
    } else {
        let previous = e.mem.u32(node.addr().wrapping_add(0));
        e.mem.set_u32(next, previous);
    }
    let object = e.mem.u32(node.addr().wrapping_add(ARGUMENT_2));
    if (i32::from_ne_bytes(
        e.mem
            .u32(this.addr().wrapping_add(ARGUMENT_3))
            .to_ne_bytes(),
    )) < (i32::from_ne_bytes(
        e.mem
            .u32(this.addr().wrapping_add(ARGUMENT_4))
            .to_ne_bytes(),
    )) {
        let spare = e.mem.u32(this.addr().wrapping_add(ARGUMENT_5));
        e.mem.set_u32(node.addr().wrapping_add(ARGUMENT), spare);
        let spares = e
            .mem
            .u32(this.addr().wrapping_add(ARGUMENT_3))
            .wrapping_add(1);
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_3), spares);
        {
            let value = node.addr();
            e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_5), value)
        };
        let count = e
            .mem
            .u32(this.addr().wrapping_add(ARGUMENT_2))
            .wrapping_sub(1);
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), count);
        return object;
    }
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(node))
    );
    let count = e
        .mem
        .u32(this.addr().wrapping_add(ARGUMENT_2))
        .wrapping_sub(1);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), count);
    object
}

// Typed from 009fded0
#[allow(clippy::too_many_arguments)]
pub fn vfw_e_timeout_get_u32(
    e: &mut Engine,
    this: Ptr,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
    word_6: u32,
    word_7: u32,
    word_8: u32,
    word_9: u32,
) -> u32 {
    const ARGUMENT: u32 = 8;
    const ARGUMENT_2: u32 = 4;
    const ARGUMENT_3: u32 = 0x14;
    const ARGUMENT_4: u32 = 0xc;
    const ARGUMENT_5: u32 = 0x18;
    const ARGUMENT_6: u32 = 0x10;
    const ARGUMENT_7: u32 = 0x20;
    const ARGUMENT_8: u32 = 0x1c;
    const ARGUMENT_9: u32 = 0x24;
    const VFW_E_TIMEOUT: u32 = 0x8004_022e;
    e.mem.set_u32(this.addr().wrapping_add(0), word_1);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), word_3);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), word_2);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_3), word_5);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_4), word_4);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_5), word_7);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_6), word_6);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_7), word_9);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_8), word_8);
    e.mem
        .set_u32(this.addr().wrapping_add(ARGUMENT_9), VFW_E_TIMEOUT);
    0
}

// Typed from 009fe1a0
pub fn e_pointer_get_e_pointer(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    const E_POINTER: u32 = 0x8000_4003;
    if out.is_null() {
        return E_POINTER;
    }
    let alignment = component_reader_alignment(e, this);
    e.mem.set_u32(out.addr(), alignment);
    0
}

// Typed from 009fe2a0
pub fn clear(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0x1c;
    const ARGUMENT: u32 = 0x58;
    const ARGUMENT_2: u32 = 0x34;
    const ARGUMENT_3: u32 = 0x6c;
    let section = this.addr().wrapping_add(STEP);
    component_enter(e, section);
    let pending = i32::from_ne_bytes(e.mem.u32(this.addr().wrapping_add(ARGUMENT)).to_ne_bytes());
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), 0);
    let event = e.mem.u32(this.addr().wrapping_add(ARGUMENT_3));
    if pending > 0 {
        e.call(0x00fd_f0d0, &args![event]);
    } else {
        e.call(0x00fd_f1cc, &args![event]);
    }
    component_leave(e, section);
    0
}

// Typed from 009fe2f0
pub fn query_reset_event(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0x1c;
    const ARGUMENT: u32 = 0x38;
    const ARGUMENT_2: u32 = 0x40;
    const ARGUMENT_3: u32 = 0x68;
    let section = this.addr().wrapping_add(STEP);
    component_enter(e, section);
    let request = e
        .call(
            0x009f_d390,
            &args![Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT))],
        )
        .u32();
    if e.mem.u32(this.addr().wrapping_add(ARGUMENT_2)) == 0 {
        let event = e.mem.u32(this.addr().wrapping_add(ARGUMENT_3));
        e.call(0x00fd_f1cc, &args![event]);
    }
    component_leave(e, section);
    request
}

// Typed from 009fe370
pub fn query_reset_event_2(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0x1c;
    const ARGUMENT: u32 = 0x50;
    const ARGUMENT_2: u32 = 0x58;
    const ARGUMENT_3: u32 = 0x34;
    const ARGUMENT_4: u32 = 0x74;
    const ARGUMENT_5: u32 = 0x6c;
    let section = this.addr().wrapping_add(STEP);
    component_enter(e, section);
    let request = e
        .call(
            0x009f_d390,
            &args![Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT))],
        )
        .u32();
    if (e.mem.u32(this.addr().wrapping_add(ARGUMENT_2)) == 0)
        && ((e.mem.u32(this.addr().wrapping_add(ARGUMENT_3)) == 0)
            || (e.mem.u32(this.addr().wrapping_add(ARGUMENT_4)) != 0))
    {
        let event = e.mem.u32(this.addr().wrapping_add(ARGUMENT_5));
        e.call(0x00fd_f1cc, &args![event]);
    }
    component_leave(e, section);
    request
}

// Typed from 00a23650
pub fn get_stride(e: &mut Engine, this: Ptr, index: i32) -> i32 {
    const STRIDE: u32 = 0x244;
    const STEP: u32 = 0x558;
    const SHIFT: u32 = 8;
    const MASK: u32 = 0xff;
    const LIMIT: u32 = 2;
    const VALUE: i32 = 2;
    let word = e.mem.u32(
        this.addr()
            .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE))
            .wrapping_add(STEP),
    );
    if ((word >> SHIFT) & MASK) == LIMIT {
        VALUE
    } else {
        -1
    }
}

// Typed from 00a23690
pub fn get_u32(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const ARGUMENT: u32 = 0x1760;
    component_pad_word(e, this, index, ARGUMENT)
}

// Typed from 00a236b0
pub fn get_u32_2(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const ARGUMENT: u32 = 0x1764;
    component_pad_word(e, this, index, ARGUMENT)
}

// Typed from 00a236d0
pub fn get_u32_3(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const ARGUMENT: u32 = 0x1768;
    component_pad_word(e, this, index, ARGUMENT)
}

// Typed from 00a24f10
pub fn get_gamepad_bindings(e: &mut Engine, this: Ptr, control: i32) -> u32 {
    const GAMEPAD_BINDINGS: u32 = 0x1be8;
    const SHIFT: u32 = 8;
    const SHIFT_2: u32 = 0x10;
    (u32::from(
        e.mem.u8(this
            .addr()
            .wrapping_add(GAMEPAD_BINDINGS)
            .wrapping_add(u32::from_ne_bytes(control.to_ne_bytes()))),
    ) | (u32::from(e.mem.u8(component_binding_addr(this, 1, control))) << SHIFT))
        | (u32::from(e.mem.u8(component_binding_addr(this, 0, control))) << SHIFT_2)
}

// Typed from 00a24f60
pub fn initialize_shift(e: &mut Engine, this: Ptr, control: i32, packed: u32) {
    const SHIFT: u32 = 0x10;
    const SHIFT_2: u32 = 8;
    const GAMEPAD_BINDINGS: u32 = 0x1be8;
    e.mem.set_u8(
        component_binding_addr(this, 0, control),
        (packed >> SHIFT).to_le_bytes()[0],
    );
    e.mem.set_u8(
        component_binding_addr(this, 1, control),
        (packed >> SHIFT_2).to_le_bytes()[0],
    );
    e.mem.set_u8(
        this.addr()
            .wrapping_add(GAMEPAD_BINDINGS)
            .wrapping_add(u32::from_ne_bytes(control.to_ne_bytes())),
        packed.to_le_bytes()[0],
    );
}

// Typed from 00a25bf0
pub fn get_offset(e: &mut Engine, this: u32, _unused_1: u32) -> u8 {
    const FIELD_68: u32 = 0x68;
    let index = e.mem.u32(this + FIELD_68);
    e.mem.u8(this.wrapping_add(index))
}

// Typed from 00a25c20
pub fn update_offset(e: &mut Engine, this: u32, value: u32) {
    const FIELD_50: u32 = 0x50;
    const STRIDE: u32 = 8;
    const STEP: u32 = 0x2c;
    const FIELD_68: u32 = 0x68;
    const STEP_2: u32 = 0x28;
    if (!engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_6010,
        crate::dispatch::lifecycle::object_get_7(e, crate::word_as(this))
    )) || (value == 0)
    {
        return;
    }
    let count = e.mem.u32(this + FIELD_50);
    let record = this.wrapping_add(count.wrapping_mul(STRIDE));
    e.mem.set_u32(record.wrapping_add(STEP), value);
    let count = e.mem.u32(this + FIELD_50);
    let record = this.wrapping_add(count.wrapping_mul(STRIDE));
    let current = e.mem.u32(this + FIELD_68);
    e.mem.set_u32(record.wrapping_add(STEP_2), current);
    let count = e.mem.u32(this + FIELD_50).wrapping_add(1);
    e.mem.set_u32(this + FIELD_50, count);
}

// Typed from 00a25c80
pub fn invoke_offset(e: &mut Engine, this: u32) {
    const FIELD_68: u32 = 0x68;
    const FIELD_4: u32 = 4;
    const UNUSED_GLOBAL: u32 = 0x011f_63a8;
    const FIELD_87: u32 = 0x87;
    const CHECKED: u32 = 0x011f_363c;
    let index = e.mem.u32(this + FIELD_68);
    if (e.mem.u8(this.wrapping_add(index)) == 0) || (e.mem.u8(this + FIELD_4) == 0) {
        return;
    }
    if !engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_6010,
        crate::dispatch::lifecycle::object_get_7(e, crate::word_as(this))
    ) {
        return;
    }
    let _unused = e.mem.u32(UNUSED_GLOBAL);
    if e.mem.u8(this + FIELD_87) != 0 {
        return;
    }
    let _unused = e.mem.u32(CHECKED);
}

// Typed from 00a85580
pub fn ni_skin_instance_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_14: u32 = 0x14;
    const VTABLE_NI_SKIN_INSTANCE: u32 = 0x0106_9b14;
    const GLOBAL: u32 = 0x011f_4748;
    const SLOT: u32 = 0x104;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    let base = this.addr();
    let block = e.mem.u32(base + FIELD_14);
    e.mem.set_u32(base, VTABLE_NI_SKIN_INSTANCE);
    e.call(0x00aa_10f0, &args![block]);
    let listener = e.mem.u32(GLOBAL);
    if listener != 0 {
        e.vcall(listener, SLOT, &args![base]);
    }
    component_release(e, base + FIELD_C);
    component_release(e, base + FIELD_8);
    e.call(0x00a5_d3d0, &args![base]);
}

// Typed from 00afe7d0
pub fn compile_vertex_shader_hlsl_query_argument(
    e: &mut Engine,
    name: u32,
    out: u32,
    flags: u32,
) -> u32 {
    const ARGUMENT: u32 = 8;
    const SLOT: u32 = 0x18;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, crate::word_as(out), 0u32, crate::word_as(ARGUMENT))
    );
    let archive = engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00af_6160,
        crate::archives::find_file::archive_of(e, crate::word_as(name), crate::word_as(flags))
    );
    let mut name = name;
    if archive != 0 {
        name = e.vcall(archive, SLOT, &args![]).u32();
    }
    e.call(0x00b0_1b60, &args![name, out]).u32()
}

// Typed from 00b47250
pub fn initialize_shift_2(e: &mut Engine, state: u32, value: u32) {
    const SHIFT: u32 = 8;
    const MASK: u32 = 0xff;
    component_put_byte(e, state, value >> SHIFT);
    component_put_byte(e, state, value & MASK);
}

// Typed from 00b472a0
pub fn update_memcpy(e: &mut Engine, stream: u32) {
    const STREAM_STATE: u32 = 0x1c;
    const DS_PENDING: u32 = 0x14;
    const STREAM_OUTPUT_LEFT: u32 = 0x10;
    const STREAM_OUTPUT: u32 = 0xc;
    const DS_PENDING_OUT: u32 = 0x10;
    const STREAM_TOTAL_OUT: u32 = 0x14;
    const DS_PENDING_BUFFER: u32 = 8;
    let state = e.mem.u32(stream + STREAM_STATE);
    let mut length = e.mem.u32(state + DS_PENDING);
    if length > e.mem.u32(stream + STREAM_OUTPUT_LEFT) {
        length = e.mem.u32(stream + STREAM_OUTPUT_LEFT);
    }
    if length == 0 {
        return;
    }
    let output = e.mem.u32(stream + STREAM_OUTPUT);
    let from = e.mem.u32(state + DS_PENDING_OUT);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(
            e,
            crate::word_as(output),
            crate::word_as(from),
            crate::word_as(length)
        )
    );
    let output = e.mem.u32(stream + STREAM_OUTPUT).wrapping_add(length);
    e.mem.set_u32(stream + STREAM_OUTPUT, output);
    let state = e.mem.u32(stream + STREAM_STATE);
    let out = e.mem.u32(state + DS_PENDING_OUT).wrapping_add(length);
    e.mem.set_u32(state + DS_PENDING_OUT, out);
    let total = e.mem.u32(stream + STREAM_TOTAL_OUT).wrapping_add(length);
    e.mem.set_u32(stream + STREAM_TOTAL_OUT, total);
    let left = e.mem.u32(stream + STREAM_OUTPUT_LEFT).wrapping_sub(length);
    e.mem.set_u32(stream + STREAM_OUTPUT_LEFT, left);
    let state = e.mem.u32(stream + STREAM_STATE);
    let pending = e.mem.u32(state + DS_PENDING).wrapping_sub(length);
    e.mem.set_u32(state + DS_PENDING, pending);
    let state = e.mem.u32(stream + STREAM_STATE);
    if e.mem.u32(state + DS_PENDING) == 0 {
        let buffer = e.mem.u32(state + DS_PENDING_BUFFER);
        e.mem.set_u32(state + DS_PENDING_OUT, buffer);
    }
}

// Typed from 00b49020
pub fn query_malloc(e: &mut Engine, opaque: u32, count: u32, size: u32) -> u32 {
    let mut count = count;
    if opaque != 0 {
        count = size.wrapping_sub(size).wrapping_add(count);
    }
    e.call(0x00ec_d1c7, &args![count.wrapping_mul(size)]).u32()
}

// Typed from 00c04a80
pub fn destruct_4(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x00c0_48b0, &args![this]);
    if (flags & 1) != 0 {
        component_memory_free(e, this.addr());
    }
    this
}

// Typed from 00c05160
pub fn destruct_5(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x00c0_4da0, &args![this]);
    if (flags & 1) != 0 {
        component_memory_free(e, this.addr());
    }
    this
}

// Typed from 00c054a0
pub fn destruct_6(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x00c0_5250, &args![this]);
    if (flags & 1) != 0 {
        component_memory_free(e, this.addr());
    }
    this
}

// Typed from 00c05760
pub fn destruct_7(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x00c0_56a0, &args![this]);
    if (flags & 1) != 0 {
        component_memory_free(e, this.addr());
    }
    this
}

// Typed from 00c656b0
pub fn attach_point_pair_dtor(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    let second = e.mem.u32(this.addr() + FIELD_4);
    component_release_fixed_string(e, second);
    let first = e.mem.u32(this.addr());
    component_release_fixed_string(e, first);
}

// Typed from 00cbc4e0
pub fn update_referenced_object_add_reference(e: &mut Engine, this: Ptr, object: Ptr, index: u32) {
    const STRIDE: u32 = 4;
    const STEP: u32 = 8;
    e.call(0x00c9_0510, &args![object]);
    let slot = this
        .addr()
        .wrapping_add(index.wrapping_mul(STRIDE))
        .wrapping_add(STEP);
    let old = e.mem.u32(slot);
    if old != 0 {
        e.call(0x00c9_05b0, &args![old]);
    }
    e.mem.set_u32(slot, object.addr());
}

// Typed from 00d549d0
pub fn hk_array_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_4: u32 = 4;
    component_release_array(e, this.addr() + FIELD_10);
    component_release_array(e, this.addr() + FIELD_4);
}

// Typed from 00e68760
pub fn test_pointer_assign(e: &mut Engine, this: Ptr, palette: Ptr) -> bool {
    const PALETTE_REVISION: u32 = 0x10;
    const M_UI_PAL_REV_ID: u32 = 0x80;
    const FIELD_74: u32 = 0x74;
    let mut changed = false;
    if palette.is_null() {
        return changed;
    }
    let revision = e.mem.u32(palette.addr() + PALETTE_REVISION);
    if e.mem.u32(this.byte_add(M_UI_PAL_REV_ID).addr()) != revision {
        changed = true;
    }
    e.mem
        .set_u32(this.byte_add(M_UI_PAL_REV_ID).addr(), revision);
    let slot = this.addr() + FIELD_74;
    if e.mem.u32(slot) != palette.addr() {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a5_f860,
            crate::dispatch::methods::interlocked_decrement_initialize(
                e,
                crate::word_as(slot),
                crate::word_as(palette)
            )
        );
        changed = true;
    }
    changed
}

// Typed from 00e68830
pub fn ni_dx9_source_texture_data_destruct(e: &mut Engine, this: Ptr) {
    const SOURCE_TEXTURE_DATA_VTABLE: u32 = 0x010e_d37c;
    const M_SP_PALETTE: u32 = 0x74;
    e.mem.set_u32(this.addr(), SOURCE_TEXTURE_DATA_VTABLE);
    let palette = e.mem.u32(this.byte_add(M_SP_PALETTE).addr());
    component_release_2(e, palette);
    e.call(0x00e8_a2b0, &args![this]);
}

// Typed from 00e68ea0
pub fn ni_dx9_source_texture_data_destruct_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const SOURCE_TEXTURE_DATA_VTABLE: u32 = 0x010e_d37c;
    const M_SP_PALETTE: u32 = 0x74;
    const ARGUMENT: u32 = 0x84;
    e.mem.set_u32(this.addr(), SOURCE_TEXTURE_DATA_VTABLE);
    let palette = e.mem.u32(this.byte_add(M_SP_PALETTE).addr());
    component_release_2(e, palette);
    e.call(0x00e8_a2b0, &args![this]);
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00e805b0
#[allow(clippy::too_many_arguments)]
pub fn get_global_object(
    e: &mut Engine,
    _this: u32,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
    sixth: u32,
    seventh: u32,
) -> u32 {
    const GLOBAL_OBJECT: u32 = 0x0126_f74c;
    const SLOT: u32 = 8;
    let object = e.mem.u32(GLOBAL_OBJECT);
    e.vcall(
        object,
        SLOT,
        &args![first, second, third, fourth, fifth, sixth, seventh, 0u32],
    )
    .u32()
}

// Typed from 00e805f0
#[allow(clippy::too_many_arguments)]
pub fn ni_d3_d_render_state_group_query_restore_render_states(
    e: &mut Engine,
    this: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
    _unused_7: u32,
) -> u32 {
    const FIELD_2C: u32 = 0x2c;
    let group = e.mem.u32(this + FIELD_2C);
    if group != 0 {
        e.call(0x00e7_ef40, &args![group]);
    }
    0
}

// Typed from 00ec3451
pub fn fac_node_dtor(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    let facet = e.mem.u32(this.addr() + FIELD_4);
    component_release_facet(e, facet);
}

// Typed from 00ec3487
pub fn delete_global_locale(e: &mut Engine, holder: Ptr) {
    let locale = e.mem.u32(holder.addr());
    if locale != 0 {
        component_release_facet(e, locale);
    }
}

// Typed from 00ec3740
pub fn locinfo_ctor(e: &mut Engine, locinfo: Ptr, name: Ptr) {
    const FIELD_18: u32 = 0x18;
    const LIMIT: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const EMPTY: u32 = 0x0101_1584;
    const FIELD_3C: u32 = 0x3c;
    const STAR: u32 = 0x0101_ffbc;
    const FIELD_58: u32 = 0x58;
    let name = name.addr();
    let characters = if e.mem.u32(name + FIELD_18) >= LIMIT {
        e.mem.u32(name + FIELD_4)
    } else {
        name + FIELD_4
    };
    let mut current = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ed_036e,
        crate::crt::glue::setlocale(e, 0u32, 0u32)
    );
    if current == 0 {
        current = EMPTY;
    }
    let locinfo = locinfo.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a640,
        crate::forms::debug_string::assign_text(
            e,
            crate::word_as(locinfo + FIELD_3C),
            crate::word_as(current)
        )
    );
    let mut chosen = STAR;
    if characters != 0 {
        let result = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ed_036e,
            crate::crt::glue::setlocale(e, 0u32, crate::word_as(characters))
        );
        if result != 0 {
            chosen = result;
        }
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a640,
        crate::forms::debug_string::assign_text(
            e,
            crate::word_as(locinfo + FIELD_58),
            crate::word_as(chosen)
        )
    );
}

// Typed from 00ee6e46
#[allow(clippy::too_many_arguments)]
pub fn d3_dx_compile_shader_from_file_a_query_import_slot(
    e: &mut Engine,
    word_0: u32,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
    word_6: u32,
    word_7: u32,
    word_8: u32,
) -> i32 {
    e.call(
        0x00fd_f3e0,
        &args![word_0, word_1, word_2, word_3, word_4, word_5, word_6, word_7, word_8],
    )
    .i32()
}

// Typed from 00ee81fe
#[allow(clippy::too_many_arguments)]
pub fn query_import_slot(
    e: &mut Engine,
    word_0: u32,
    word_1: Ptr,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
    word_6: u32,
    word_7: u32,
) -> i32 {
    e.call(
        0x00fd_f438,
        &args![word_0, word_1, word_2, word_3, word_4, word_5, word_6, word_7],
    )
    .i32()
}

// Typed from 00f38300
pub fn initialize(e: &mut Engine) {
    const GLOBAL: u32 = 0x011c_63cc;
    const RECORD: u32 = 0x011c_3c90;
    const RECORD_2: u32 = 0x0101_7ffc;
    const ARGUMENT: u32 = 0x00fc_8090;
    let first = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(GLOBAL))
    );
    let second = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(GLOBAL))
    );
    let mut sum = e.mem.u32(first).wrapping_mul(e.mem.u32(second));
    let third = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(GLOBAL))
    );
    sum = sum.wrapping_add(e.mem.u32(third));
    let fourth = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(GLOBAL))
    );
    let last = e.mem.u32(fourth);
    let word = sum.wrapping_add(last).wrapping_add(1);
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_cfe0,
        crate::game_update::tes_settings::ini_setting_word(
            e,
            crate::word_as(RECORD),
            crate::word_as(RECORD_2),
            crate::word_as(word)
        )
    );
    component_register_at_exit(e, ARGUMENT);
}

// Typed from 00f4b250
pub fn initialize_globals(e: &mut Engine) {
    const RECORD: u32 = 0x011c_9fb8;
    const GLOBAL: u32 = 0x011c_9f6c;
    let pointer = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(RECORD))
    );
    let word = e.mem.u32(pointer);
    e.mem.set_u32(GLOBAL, word);
}

// Typed from 00f5cb40
pub fn initialize_2(e: &mut Engine) {
    const RECORD: u32 = 0x011c_d680;
    const RECORD_2: u32 = 0x011c_d708;
    const RECORD_3: u32 = 0x011c_d58c;
    const RECORD_4: u32 = 0x011c_d36c;
    const RECORD_5: u32 = 0x011c_cf70;
    const RECORD_6: u32 = 0x011c_d690;
    const RECORD_7: u32 = 0x011c_deb0;
    const RECORD_8: u32 = 0x011c_d99c;
    const RECORD_9: u32 = 0x011c_d9c4;
    const RECORD_10: u32 = 0x011c_db18;
    const RECORD_11: u32 = 0x011c_d6a0;
    const RECORD_12: u32 = 0x011c_d9a8;
    const RECORD_13: u32 = 0x011c_de44;
    const RECORD_14: u32 = 0x011c_d6b0;
    const RECORD_15: u32 = 0x011c_d0d8;
    const RECORD_16: u32 = 0x011c_d2a0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_44e0,
        crate::forms::lifecycle::construct_16(
            e,
            crate::word_as(RECORD),
            crate::word_as(RECORD_2),
            crate::word_as(RECORD_3),
            crate::word_as(RECORD_4),
            crate::word_as(RECORD_5)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_44e0,
        crate::forms::lifecycle::construct_16(
            e,
            crate::word_as(RECORD_6),
            crate::word_as(RECORD_7),
            crate::word_as(RECORD_8),
            crate::word_as(RECORD_9),
            crate::word_as(RECORD_10)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_44e0,
        crate::forms::lifecycle::construct_16(
            e,
            crate::word_as(RECORD_11),
            crate::word_as(RECORD_12),
            crate::word_as(RECORD_13),
            crate::word_as(RECORD_9),
            crate::word_as(RECORD_10)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_44e0,
        crate::forms::lifecycle::construct_16(
            e,
            crate::word_as(RECORD_14),
            crate::word_as(RECORD_15),
            crate::word_as(RECORD_16),
            crate::word_as(RECORD_9),
            crate::word_as(RECORD_10)
        )
    );
}

// Typed from 00fb33f0
pub fn initialize_globals_2(e: &mut Engine) {
    const GLOBAL: u32 = 0x011f_3368;
    const RECORD: u32 = 0x0101_2120;
    const GLOBAL_2: u32 = 0x011f_3370;
    const RECORD_2: u32 = 0x0109_4ed8;
    const GLOBAL_3: u32 = 0x011f_336c;
    const RECORD_3: u32 = 0x0109_4eb8;
    const RECORD_4: u32 = 0x0101_7720;
    const SETTINGS_COLLECTION: u32 = 0x011f_96a0;
    const SLOT: u32 = 4;
    const RECORD_5: u32 = 0x011f_3368;
    const ARGUMENT: u32 = 0x00fd_a210;
    e.mem.set_u32(GLOBAL, RECORD);
    e.mem.set_u32(GLOBAL_2, RECORD_2);
    e.mem.set_u32(GLOBAL_3, RECORD_3);
    e.mem.set_u32(GLOBAL, RECORD_4);
    e.call(0x0044_f570, &args![]);
    let collection = e.mem.u32(SETTINGS_COLLECTION);
    e.vcall(collection, SLOT, &args![RECORD_5]);
    component_register_at_exit(e, ARGUMENT);
}

// Typed from 00fb4b60
pub fn read_global(e: &mut Engine) {
    const RECORD: u32 = 0x0109_6b8c;
    const RECORD_2: u32 = 0x011f_3704;
    component_four_floats(e, RECORD, RECORD_2);
}

// Typed from 00fb5530
pub fn read_global_2(e: &mut Engine) {
    const RECORD: u32 = 0x0101_5f5c;
    const RECORD_2: u32 = 0x011f_4208;
    component_four_floats(e, RECORD, RECORD_2);
}

// Typed from 00fb8060
pub fn initialize_globals_record(e: &mut Engine) {
    const RECORD: u32 = 0x011f_7184;
    const RECORD_2: u32 = 0x011f_7188;
    const ARGUMENT: u32 = 0x00ff_ffff;
    const ARGUMENT_2: u32 = 0xff;
    const ARGUMENT_3: u32 = 0x18;
    const RECORD_3: u32 = 0xff0f_ffff;
    const ARGUMENT_4: u32 = 0xf;
    const ARGUMENT_5: u32 = 0x14;
    const RECORD_4: u32 = 0xfff0_0000;
    const ARGUMENT_6: u32 = 0x000f_ffff;
    let eax = 0u32;
    component_bits_or(e, RECORD, 0, eax);
    component_bits_or(e, RECORD_2, ARGUMENT, (0 & ARGUMENT_2) << ARGUMENT_3);
    component_bits_or(e, RECORD_2, RECORD_3, (0 & ARGUMENT_4) << ARGUMENT_5);
    component_bits_or(e, RECORD_2, RECORD_4, (0 & ARGUMENT_6) << 0);
}

// Typed from 00fb80d0
pub fn initialize_globals_record_2(e: &mut Engine) {
    const RECORD: u32 = 0x011f_718c;
    const RECORD_2: u32 = 0x011f_7190;
    const ARGUMENT: u32 = 0x00ff_ffff;
    const ARGUMENT_2: u32 = 0xff;
    const ARGUMENT_3: u32 = 0x18;
    const RECORD_3: u32 = 0xff0f_ffff;
    const ARGUMENT_4: u32 = 0xf;
    const ARGUMENT_5: u32 = 0x14;
    const RECORD_4: u32 = 0xfff0_0000;
    const ARGUMENT_6: u32 = 0x000f_ffff;
    let eax = 0u32;
    component_bits_or(e, RECORD, 0, eax);
    component_bits_or(e, RECORD_2, ARGUMENT, (1 & ARGUMENT_2) << ARGUMENT_3);
    component_bits_or(e, RECORD_2, RECORD_3, (0 & ARGUMENT_4) << ARGUMENT_5);
    component_bits_or(e, RECORD_2, RECORD_4, (0 & ARGUMENT_6) << 0);
}

// Typed from 00fb8140
pub fn initialize_globals_record_3(e: &mut Engine) {
    const RECORD: u32 = 0x011f_7194;
    const RECORD_2: u32 = 0x011f_7198;
    const ARGUMENT: u32 = 0x00ff_ffff;
    const ARGUMENT_2: u32 = 0xff;
    const ARGUMENT_3: u32 = 0x18;
    const RECORD_3: u32 = 0xff0f_ffff;
    const ARGUMENT_4: u32 = 0xf;
    const ARGUMENT_5: u32 = 0x14;
    const RECORD_4: u32 = 0xfff0_0000;
    const ARGUMENT_6: u32 = 0x000f_ffff;
    let eax = 1u32;
    component_bits_or(e, RECORD, 0, eax);
    component_bits_or(e, RECORD_2, ARGUMENT, (0 & ARGUMENT_2) << ARGUMENT_3);
    component_bits_or(e, RECORD_2, RECORD_3, (0 & ARGUMENT_4) << ARGUMENT_5);
    component_bits_or(e, RECORD_2, RECORD_4, (0 & ARGUMENT_6) << 0);
}

// Typed from 00fb81b0
pub fn initialize_globals_3(e: &mut Engine) {
    const VALUE: u32 = 2;
    const RECORD: u32 = 0x011f_719c;
    const RECORD_2: u32 = 0x011f_71a0;
    const ARGUMENT: u32 = 0x00ff_ffff;
    const ARGUMENT_2: u32 = 0xff;
    const ARGUMENT_3: u32 = 0x18;
    const RECORD_3: u32 = 0xff0f_ffff;
    const ARGUMENT_4: u32 = 0xf;
    const ARGUMENT_5: u32 = 0x14;
    const RECORD_4: u32 = 0xfff0_0000;
    const ARGUMENT_6: u32 = 0x000f_ffff;
    let eax = VALUE;
    component_bits_or(e, RECORD, 0, eax);
    component_bits_or(e, RECORD_2, ARGUMENT, (0 & ARGUMENT_2) << ARGUMENT_3);
    component_bits_or(e, RECORD_2, RECORD_3, (0 & ARGUMENT_4) << ARGUMENT_5);
    component_bits_or(e, RECORD_2, RECORD_4, (0 & ARGUMENT_6) << 0);
}

// Typed from 00fb8230
pub fn initialize_globals_record_4(e: &mut Engine) {
    const RECORD: u32 = 0x011f_7250;
    const RECORD_2: u32 = 0x011f_7254;
    const ARGUMENT: u32 = 0x00ff_ffff;
    const ARGUMENT_2: u32 = 0xff;
    const ARGUMENT_3: u32 = 0x18;
    const RECORD_3: u32 = 0xff0f_ffff;
    const ARGUMENT_4: u32 = 0xf;
    const ARGUMENT_5: u32 = 0x14;
    const RECORD_4: u32 = 0xfff0_0000;
    const ARGUMENT_6: u32 = 0x000f_ffff;
    let eax = 0u32;
    component_bits_or(e, RECORD, 0, eax);
    component_bits_or(e, RECORD_2, ARGUMENT, (0 & ARGUMENT_2) << ARGUMENT_3);
    component_bits_or(e, RECORD_2, RECORD_3, (0 & ARGUMENT_4) << ARGUMENT_5);
    component_bits_or(e, RECORD_2, RECORD_4, (0 & ARGUMENT_6) << 0);
}

// Typed from 00fb82a0
pub fn initialize_globals_record_5(e: &mut Engine) {
    const RECORD: u32 = 0x011f_7258;
    const RECORD_2: u32 = 0x011f_725c;
    const ARGUMENT: u32 = 0x00ff_ffff;
    const ARGUMENT_2: u32 = 0xff;
    const ARGUMENT_3: u32 = 0x18;
    const RECORD_3: u32 = 0xff0f_ffff;
    const ARGUMENT_4: u32 = 0xf;
    const ARGUMENT_5: u32 = 0x14;
    const RECORD_4: u32 = 0xfff0_0000;
    const ARGUMENT_6: u32 = 0x000f_ffff;
    let eax = 0u32;
    component_bits_or(e, RECORD, 0, eax);
    component_bits_or(e, RECORD_2, ARGUMENT, (1 & ARGUMENT_2) << ARGUMENT_3);
    component_bits_or(e, RECORD_2, RECORD_3, (0 & ARGUMENT_4) << ARGUMENT_5);
    component_bits_or(e, RECORD_2, RECORD_4, (0 & ARGUMENT_6) << 0);
}

// Typed from 00fb8310
pub fn initialize_globals_record_6(e: &mut Engine) {
    const RECORD: u32 = 0x011f_7260;
    const RECORD_2: u32 = 0x011f_7264;
    const ARGUMENT: u32 = 0x00ff_ffff;
    const ARGUMENT_2: u32 = 0xff;
    const ARGUMENT_3: u32 = 0x18;
    const RECORD_3: u32 = 0xff0f_ffff;
    const ARGUMENT_4: u32 = 0xf;
    const ARGUMENT_5: u32 = 0x14;
    const RECORD_4: u32 = 0xfff0_0000;
    const ARGUMENT_6: u32 = 0x000f_ffff;
    let eax = 1u32;
    component_bits_or(e, RECORD, 0, eax);
    component_bits_or(e, RECORD_2, ARGUMENT, (0 & ARGUMENT_2) << ARGUMENT_3);
    component_bits_or(e, RECORD_2, RECORD_3, (0 & ARGUMENT_4) << ARGUMENT_5);
    component_bits_or(e, RECORD_2, RECORD_4, (0 & ARGUMENT_6) << 0);
}

// Typed from 00fb8380
pub fn initialize_globals_4(e: &mut Engine) {
    const VALUE: u32 = 2;
    const RECORD: u32 = 0x011f_7268;
    const RECORD_2: u32 = 0x011f_726c;
    const ARGUMENT: u32 = 0x00ff_ffff;
    const ARGUMENT_2: u32 = 0xff;
    const ARGUMENT_3: u32 = 0x18;
    const RECORD_3: u32 = 0xff0f_ffff;
    const ARGUMENT_4: u32 = 0xf;
    const ARGUMENT_5: u32 = 0x14;
    const RECORD_4: u32 = 0xfff0_0000;
    const ARGUMENT_6: u32 = 0x000f_ffff;
    let eax = VALUE;
    component_bits_or(e, RECORD, 0, eax);
    component_bits_or(e, RECORD_2, ARGUMENT, (0 & ARGUMENT_2) << ARGUMENT_3);
    component_bits_or(e, RECORD_2, RECORD_3, (0 & ARGUMENT_4) << ARGUMENT_5);
    component_bits_or(e, RECORD_2, RECORD_4, (0 & ARGUMENT_6) << 0);
}

// Typed from 00fb8400
pub fn initialize_globals_record_7(e: &mut Engine) {
    const RECORD: u32 = 0x011f_727c;
    const RECORD_2: u32 = 0x011f_7280;
    const ARGUMENT: u32 = 0x00ff_ffff;
    const ARGUMENT_2: u32 = 0xff;
    const ARGUMENT_3: u32 = 0x18;
    const RECORD_3: u32 = 0xff0f_ffff;
    const ARGUMENT_4: u32 = 0xf;
    const ARGUMENT_5: u32 = 0x14;
    const RECORD_4: u32 = 0xfff0_0000;
    const ARGUMENT_6: u32 = 0x000f_ffff;
    let eax = 0u32;
    component_bits_or(e, RECORD, 0, eax);
    component_bits_or(e, RECORD_2, ARGUMENT, (0 & ARGUMENT_2) << ARGUMENT_3);
    component_bits_or(e, RECORD_2, RECORD_3, (0 & ARGUMENT_4) << ARGUMENT_5);
    component_bits_or(e, RECORD_2, RECORD_4, (0 & ARGUMENT_6) << 0);
}

// Typed from 00fb8470
pub fn initialize_globals_record_8(e: &mut Engine) {
    const RECORD: u32 = 0x011f_7284;
    const RECORD_2: u32 = 0x011f_7288;
    const ARGUMENT: u32 = 0x00ff_ffff;
    const ARGUMENT_2: u32 = 0xff;
    const ARGUMENT_3: u32 = 0x18;
    const RECORD_3: u32 = 0xff0f_ffff;
    const ARGUMENT_4: u32 = 0xf;
    const ARGUMENT_5: u32 = 0x14;
    const RECORD_4: u32 = 0xfff0_0000;
    const ARGUMENT_6: u32 = 0x000f_ffff;
    let eax = 0u32;
    component_bits_or(e, RECORD, 0, eax);
    component_bits_or(e, RECORD_2, ARGUMENT, (1 & ARGUMENT_2) << ARGUMENT_3);
    component_bits_or(e, RECORD_2, RECORD_3, (0 & ARGUMENT_4) << ARGUMENT_5);
    component_bits_or(e, RECORD_2, RECORD_4, (0 & ARGUMENT_6) << 0);
}

// Typed from 00fb84e0
pub fn initialize_globals_record_9(e: &mut Engine) {
    const RECORD: u32 = 0x011f_728c;
    const RECORD_2: u32 = 0x011f_7290;
    const ARGUMENT: u32 = 0x00ff_ffff;
    const ARGUMENT_2: u32 = 0xff;
    const ARGUMENT_3: u32 = 0x18;
    const RECORD_3: u32 = 0xff0f_ffff;
    const ARGUMENT_4: u32 = 0xf;
    const ARGUMENT_5: u32 = 0x14;
    const RECORD_4: u32 = 0xfff0_0000;
    const ARGUMENT_6: u32 = 0x000f_ffff;
    let eax = 1u32;
    component_bits_or(e, RECORD, 0, eax);
    component_bits_or(e, RECORD_2, ARGUMENT, (0 & ARGUMENT_2) << ARGUMENT_3);
    component_bits_or(e, RECORD_2, RECORD_3, (0 & ARGUMENT_4) << ARGUMENT_5);
    component_bits_or(e, RECORD_2, RECORD_4, (0 & ARGUMENT_6) << 0);
}

// Typed from 00fb8550
pub fn initialize_globals_5(e: &mut Engine) {
    const VALUE: u32 = 2;
    const RECORD: u32 = 0x011f_7294;
    const RECORD_2: u32 = 0x011f_7298;
    const ARGUMENT: u32 = 0x00ff_ffff;
    const ARGUMENT_2: u32 = 0xff;
    const ARGUMENT_3: u32 = 0x18;
    const RECORD_3: u32 = 0xff0f_ffff;
    const ARGUMENT_4: u32 = 0xf;
    const ARGUMENT_5: u32 = 0x14;
    const RECORD_4: u32 = 0xfff0_0000;
    const ARGUMENT_6: u32 = 0x000f_ffff;
    let eax = VALUE;
    component_bits_or(e, RECORD, 0, eax);
    component_bits_or(e, RECORD_2, ARGUMENT, (0 & ARGUMENT_2) << ARGUMENT_3);
    component_bits_or(e, RECORD_2, RECORD_3, (0 & ARGUMENT_4) << ARGUMENT_5);
    component_bits_or(e, RECORD_2, RECORD_4, (0 & ARGUMENT_6) << 0);
}

// Typed from 00fbcb40
pub fn initialize_globals_6(e: &mut Engine) {
    const RECORD: u32 = 0x0126_782c;
    const RECORD_2: u32 = 0x010c_3b68;
    const ARGUMENT: u32 = 0x00fd_dd20;
    component_object_with_vtable(e, RECORD, 0, RECORD_2, ARGUMENT);
}

// Typed from 00fbcb70
pub fn initialize_globals_7(e: &mut Engine) {
    const RECORD: u32 = 0x0126_7b0c;
    const RECORD_2: u32 = 0x010c_3b74;
    const ARGUMENT: u32 = 0x00fd_dd30;
    component_object_with_vtable(e, RECORD, 1, RECORD_2, ARGUMENT);
}

// Typed from 00fbd4e0
pub fn initialize_globals_8(e: &mut Engine) {
    const RECORD: u32 = 0x011b_02f0;
    const RECORD_2: u32 = 0x011b_02f4;
    const RECORD_3: u32 = 0x010c_4c84;
    const ARGUMENT: u32 = 0x00fd_de70;
    component_cleared_table(e, RECORD, RECORD_2, RECORD_3, ARGUMENT);
}

// Typed from 00fbd520
pub fn initialize_globals_9(e: &mut Engine) {
    const RECORD: u32 = 0x011b_0300;
    const RECORD_2: u32 = 0x011b_0304;
    const RECORD_3: u32 = 0x010c_4cc4;
    const ARGUMENT: u32 = 0x00fd_de80;
    component_cleared_table(e, RECORD, RECORD_2, RECORD_3, ARGUMENT);
}

// Typed from 00fbd610
pub fn hk_memory_router_destruct(e: &mut Engine) {
    const RECORD: u32 = 0x0126_8108;
    const ARGUMENT: u32 = 0x00fd_e150;
    component_tls_index(e, RECORD, ARGUMENT);
}

// Typed from 00fbd8c0
pub fn tls_alloc_destruct(e: &mut Engine) {
    const RECORD: u32 = 0x0126_81d8;
    const ARGUMENT: u32 = 0x00fd_e190;
    component_tls_index(e, RECORD, ARGUMENT);
}

// Typed from 00fbdd80
pub fn hk_monitor_stream_destruct(e: &mut Engine) {
    const RECORD: u32 = 0x0126_835c;
    const ARGUMENT: u32 = 0x00fd_e250;
    component_tls_index(e, RECORD, ARGUMENT);
}

// Typed from 00fbdff0
pub fn initialize_globals_10(e: &mut Engine) {
    const RECORD: u32 = 0x011b_2190;
    const RECORD_2: u32 = 0x011b_2194;
    const RECORD_3: u32 = 0x010c_91c8;
    const ARGUMENT: u32 = 0x00fd_e260;
    component_cleared_table(e, RECORD, RECORD_2, RECORD_3, ARGUMENT);
}

// Typed from 00fbe810
pub fn hk_worker_thread_func_destruct(e: &mut Engine) {
    const RECORD: u32 = 0x0126_87c8;
    const ARGUMENT: u32 = 0x00fd_e270;
    component_tls_index(e, RECORD, ARGUMENT);
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_0d10, initialize_offset(Ptr, u32)),
        entry!(0x0080_19d0, update_switch(Ptr)),
        entry!(0x0086_4050, destruct(Ptr, u32) -> Ptr),
        entry!(0x0086_4080, destruct_2(Ptr, u32) -> Ptr),
        entry!(0x0086_40b0, destruct_3(Ptr, u32) -> Ptr),
        entry!(0x009f_9c80, e_outofmemory_query_e_outofmemory(Ptr, Ptr) -> u32),
        entry!(0x009f_9cd0, co_task_mem_alloc_query_co_task_mem_alloc(Ptr) -> Ptr),
        entry!(0x009f_a260, query_interface_id(Ptr, Ptr, Ptr) -> u32),
        entry!(0x009f_a4e0, c_async_output_pin_update_argument(Ptr, u32) -> u32),
        entry!(0x009f_a510, c_async_output_pin_get_e_notimpl(u32, u32, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x009f_a800, c_media_sample_get(Ptr, u32) -> u32),
        entry!(0x009f_a840, c_media_sample_get_u32(Ptr, u32) -> u32),
        entry!(0x009f_a880, c_media_sample_get_u32_2(Ptr, u32) -> u32),
        entry!(0x009f_a8d0, c_media_sample_update_argument(Ptr, Ptr) -> u32),
        entry!(0x009f_ac30, c_mem_allocator_query_interface_id(Ptr, Ptr, Ptr) -> u32),
        entry!(0x009f_b480, query_interface_id_2(Ptr, Ptr, Ptr) -> u32),
        entry!(0x009f_b5d0, update_argument(Ptr, Ptr) -> u32),
        entry!(0x009f_b650, c_async_reader_update_e_pointer(Ptr, Ptr) -> u32),
        entry!(0x009f_c300, vfw_e_not_stopped_query_argument(Ptr) -> u32),
        entry!(0x009f_c390, c_async_output_pin_query_e_pointer(Ptr, Ptr) -> u32),
        entry!(0x009f_cab0, e_pointer_update_operator_new(Ptr, Ptr) -> u32),
        entry!(0x009f_cdc0, e_pointer_update_operator_new_2(Ptr, Ptr) -> u32),
        entry!(0x009f_d200, update_operator_delete(Ptr, Ptr) -> u32),
        entry!(0x009f_ded0, vfw_e_timeout_get_u32(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x009f_e1a0, e_pointer_get_e_pointer(Ptr, Ptr) -> u32),
        entry!(0x009f_e2a0, clear(Ptr) -> u32),
        entry!(0x009f_e2f0, query_reset_event(Ptr) -> u32),
        entry!(0x009f_e370, query_reset_event_2(Ptr) -> u32),
        entry!(0x00a2_3650, get_stride(Ptr, i32) -> i32),
        entry!(0x00a2_3690, get_u32(Ptr, i32) -> u32),
        entry!(0x00a2_36b0, get_u32_2(Ptr, i32) -> u32),
        entry!(0x00a2_36d0, get_u32_3(Ptr, i32) -> u32),
        entry!(0x00a2_4f10, get_gamepad_bindings(Ptr, i32) -> u32),
        entry!(0x00a2_4f60, initialize_shift(Ptr, i32, u32)),
        entry!(0x00a2_5bf0, get_offset(u32, u32) -> u8),
        entry!(0x00a2_5c20, update_offset(u32, u32)),
        entry!(0x00a2_5c80, invoke_offset(u32)),
        entry!(0x00a8_5580, ni_skin_instance_destruct(Ptr)),
        entry!(0x00af_e7d0, compile_vertex_shader_hlsl_query_argument(u32, u32, u32) -> u32),
        entry!(0x00b4_7250, initialize_shift_2(u32, u32)),
        entry!(0x00b4_72a0, update_memcpy(u32)),
        entry!(0x00b4_9020, query_malloc(u32, u32, u32) -> u32),
        entry!(0x00c0_4a80, destruct_4(Ptr, u32) -> Ptr),
        entry!(0x00c0_5160, destruct_5(Ptr, u32) -> Ptr),
        entry!(0x00c0_54a0, destruct_6(Ptr, u32) -> Ptr),
        entry!(0x00c0_5760, destruct_7(Ptr, u32) -> Ptr),
        entry!(0x00c6_56b0, attach_point_pair_dtor(Ptr)),
        entry!(
            0x00cb_c4e0,
            update_referenced_object_add_reference(Ptr, Ptr, u32)
        ),
        entry!(0x00d5_49d0, hk_array_destruct(Ptr)),
        entry!(0x00e6_8760, test_pointer_assign(Ptr, Ptr) -> bool),
        entry!(0x00e6_8830, ni_dx9_source_texture_data_destruct(Ptr)),
        entry!(0x00e6_8ea0, ni_dx9_source_texture_data_destruct_2(Ptr, u32) -> Ptr),
        entry!(0x00e8_05b0, get_global_object(u32, u32, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00e8_05f0, ni_d3_d_render_state_group_query_restore_render_states(u32, u32, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ec_3451, fac_node_dtor(Ptr)),
        entry!(0x00ec_3487, delete_global_locale(Ptr)),
        entry!(0x00ec_3740, locinfo_ctor(Ptr, Ptr)),
        entry!(0x00ee_6e46, d3_dx_compile_shader_from_file_a_query_import_slot(u32, u32, u32, u32, u32, u32, u32, u32, u32) -> i32),
        entry!(0x00ee_81fe, query_import_slot(u32, Ptr, u32, u32, u32, u32, u32, u32) -> i32),
        entry!(0x00f3_8300, initialize()),
        entry!(0x00f4_b250, initialize_globals()),
        entry!(0x00f5_cb40, initialize_2()),
        entry!(0x00fb_33f0, initialize_globals_2()),
        entry!(0x00fb_4b60, read_global()),
        entry!(0x00fb_5530, read_global_2()),
        entry!(0x00fb_8060, initialize_globals_record()),
        entry!(0x00fb_80d0, initialize_globals_record_2()),
        entry!(0x00fb_8140, initialize_globals_record_3()),
        entry!(0x00fb_81b0, initialize_globals_3()),
        entry!(0x00fb_8230, initialize_globals_record_4()),
        entry!(0x00fb_82a0, initialize_globals_record_5()),
        entry!(0x00fb_8310, initialize_globals_record_6()),
        entry!(0x00fb_8380, initialize_globals_4()),
        entry!(0x00fb_8400, initialize_globals_record_7()),
        entry!(0x00fb_8470, initialize_globals_record_8()),
        entry!(0x00fb_84e0, initialize_globals_record_9()),
        entry!(0x00fb_8550, initialize_globals_5()),
        entry!(0x00fb_cb40, initialize_globals_6()),
        entry!(0x00fb_cb70, initialize_globals_7()),
        entry!(0x00fb_d4e0, initialize_globals_8()),
        entry!(0x00fb_d520, initialize_globals_9()),
        entry!(0x00fb_d610, hk_memory_router_destruct()),
        entry!(0x00fb_d8c0, tls_alloc_destruct()),
        entry!(0x00fb_dd80, hk_monitor_stream_destruct()),
        entry!(0x00fb_dff0, initialize_globals_10()),
        entry!(0x00fb_e810, hk_worker_thread_func_destruct()),
    ]
}
