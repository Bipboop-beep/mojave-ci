// The functions at 00b43db0 to 00b4dea0 are an altered version of zlib 1.2.1, Copyright (C)
// 1995-2003 Jean-loup Gailly and Mark Adler, zlib licence: see ../../LICENSE-zlib.
//! Field tests, component operations, and calls through object slots.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 00801a60
pub fn invoke_check(e: &mut Engine, this: Ptr, first: u32, texture: u32, third: u32, flag: u8) {
    const FIELD_129: u32 = 0x129;
    const FIELD_2B4: u32 = 0x2b4;
    if (engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_9d00,
        crate::interface::interface_cpp_p3::fn_00709d00(e)
    ) != 0)
    {
        return;
    }
    let at = this.addr();
    if e.mem.u8(at + FIELD_129) == 0 {
        return;
    }
    if e.mem.u8(at + FIELD_2B4) != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0080_1ad0,
            crate::dispatch::unplaced_b_g1::vats_camera::vats_apply_fade_shader(
                e, this, first, texture, third, flag
            )
        );
    } else {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0080_1bb0,
            crate::dispatch::unplaced_b_g1::vats_camera::vats_apply_glow_shader(
                e, this, first, texture, third, flag
            )
        );
    }
}

// Typed from 008027d0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 0x25;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const ARGUMENT_2: u32 = 0x44;
    const ARGUMENT_3: u32 = 0x40;
    const ARGUMENT_4: u32 = 0x0080_2860;
    let at = this.addr();
    e.mem.set_u32(at, 1);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0080_2b20,
        crate::dispatch::lifecycle::construct_2(
            e,
            crate::word_as(Ptr::<()>::new(at + FIELD_4)),
            crate::word_as(ARGUMENT)
        )
    );
    e.mem.set_u32(at + FIELD_14, 0);
    e.mem.set_u32(at + FIELD_18, 0);
    e.mem.set_u32(at + FIELD_1C, 0);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(
            e,
            crate::word_as(at + FIELD_20),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3),
            crate::word_as(ARGUMENT_4)
        )
    );
    this
}

// Typed from 008029c0
pub fn test_offset(e: &mut Engine, this: Ptr, name: u32, value: u32) -> bool {
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    let index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0080_2a20,
        crate::dispatch::runtime_objects::query_compare(
            e,
            crate::word_as(this),
            crate::word_as(name)
        )
    ))
    .i32();
    if index != (-1) {
        e.mem.set_u32(
            this.addr() + FIELD_18,
            u32::from_ne_bytes(index.to_ne_bytes()),
        );
        e.mem.set_u32(this.addr() + FIELD_1C, value);
    }
    index != (-1)
}

// Typed from 00802a90
pub fn initialize_globals(e: &mut Engine) {
    const TABLE_GLOBAL: u32 = 0x011d_b800;
    const ARGUMENT: u32 = 0x1120;
    if e.mem.u32(TABLE_GLOBAL) != 0 {
        return;
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    let table = if block != 0 {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0080_27d0,
            crate::dispatch::operations::construct(e, crate::word_as(Ptr::<()>::new(block)))
        ))
        .ptr::<()>()
        .addr()
    } else {
        0u32
    };
    e.mem.set_u32(TABLE_GLOBAL, table);
}

// Typed from 00844ff0
pub fn bs_scrap_array_destruct(e: &mut Engine, this: Ptr) {
    const SCRAP_ARRAY_VTABLE: u32 = 0x0107_ed3c;
    e.mem.set_u32(this.addr(), SCRAP_ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0084_4fa0,
        crate::dispatch::lifecycle::bs_simple_array_destruct(e, crate::word_as(this))
    );
}

// Typed from 0084fd70
pub fn destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0084_fe50,
        crate::dispatch::lifecycle::bs_string_t_destruct(e, crate::word_as(this))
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

// Typed from 00864130
pub fn destruct_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0086_4100,
        crate::dispatch::lifecycle::destruct_6(e, crate::word_as(this))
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

// Typed from 00864240
pub fn set_at_grow_query_array_set_at(e: &mut Engine, this: Ptr, index: u32, element: Ptr) -> u32 {
    const M_UI_MAX_SIZE: u32 = 8;
    const M_UI_GROW_BY: u32 = 0x14;
    if index >= e.mem.u32(this.byte_add(M_UI_MAX_SIZE).addr()) {
        let grow_by = e.mem.u32(this.byte_add(M_UI_GROW_BY).addr());
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0086_4280,
            crate::dispatch::unplaced_b_g2::large_array_set_size(
                e,
                crate::word_as(this),
                crate::word_as(index.wrapping_add(grow_by))
            )
        );
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0061_bd20, crate::forms::unplaced_a_006::large_array_set_at(e, crate::word_as(this), crate::word_as(index), crate::word_as(element)); registers this, index, element);
    index
}

// Typed from 009f9a30
pub fn clear(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 0x48;
    const ARGUMENT_2: u32 = 0x28;
    const ARGUMENT_3: u32 = 0x20;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, crate::word_as(this), 0u32, crate::word_as(ARGUMENT))
    );
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), 1);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_3), 1);
}

// Typed from 009f9a50
pub fn query_interface_id(e: &mut Engine, media_type: Ptr) -> u32 {
    const INTERFACE_ID: u32 = 0x0109_3f04;
    const ARGUMENT: u32 = 0x2c;
    let any = Ptr::<()>::new(INTERFACE_ID);
    if (engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_9980,
        crate::dispatch::unplaced_b_g1::directshow::guid_equal(e, media_type, any)
    ) == 0)
        && (engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009f_9980,
            crate::dispatch::unplaced_b_g1::directshow::guid_equal(
                e,
                Ptr::<()>::new(media_type.addr().wrapping_add(ARGUMENT)),
                any
            )
        ) == 0)
    {
        return 0;
    }
    1
}

// Typed from 009f9c20
pub fn co_task_mem_free_update_co_task_mem_free(e: &mut Engine, media_type: Ptr) {
    const ARGUMENT: u32 = 0x40;
    const ARGUMENT_2: u32 = 0x44;
    const ARGUMENT_3: u32 = 0x3c;
    const SLOT: u32 = 8;
    if e.mem.u32(media_type.addr().wrapping_add(ARGUMENT)) != 0 {
        let format = e.mem.u32(media_type.addr().wrapping_add(ARGUMENT_2));
        e.call(0x00fd_f45c, &args![format]);
        e.mem.set_u32(media_type.addr().wrapping_add(ARGUMENT), 0);
        e.mem.set_u32(media_type.addr().wrapping_add(ARGUMENT_2), 0);
    }
    let unknown = e.mem.u32(media_type.addr().wrapping_add(ARGUMENT_3));
    if unknown != 0 {
        e.vcall(unknown, SLOT, &args![]);
        e.mem.set_u32(media_type.addr().wrapping_add(ARGUMENT_3), 0);
    }
}

// Typed from 009f9c60
pub fn destruct_3(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_9c20,
        crate::dispatch::operations::co_task_mem_free_update_co_task_mem_free(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 009f9c70
pub fn construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_9a30,
        crate::dispatch::operations::clear(e, crate::word_as(this))
    );
    this
}

// Typed from 009f9cb0
pub fn co_task_mem_free_invoke_co_task_mem_free(e: &mut Engine, media_type: Ptr) {
    if !media_type.is_null() {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009f_9c20,
            crate::dispatch::operations::co_task_mem_free_update_co_task_mem_free(
                e,
                crate::word_as(media_type)
            )
        );
        e.call(0x00fd_f45c, &args![media_type]);
    }
}

// Typed from 009f9d10
pub fn query(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_9c80,
        crate::dispatch::components::e_outofmemory_query_e_outofmemory(
            e,
            crate::word_as(this),
            crate::word_as(source)
        )
    );
    this
}

// Typed from 009f9d30
pub fn query_2(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_9d10,
        crate::dispatch::operations::query(e, crate::word_as(this), crate::word_as(source))
    );
    this
}

// Typed from 009f9d90
pub fn e_pointer_get_e_pointer(e: &mut Engine, this: Ptr, _unused_1: u32, out: Ptr) -> u32 {
    const E_POINTER: u32 = 0x8000_4003;
    const ARGUMENT: u32 = 8;
    if out.is_null() {
        return E_POINTER;
    }
    let value = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    e.mem.set_u32(out.addr(), value);
    0
}

// Typed from 009f9db0
pub fn c_async_reader_get_u32(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x18;
    const VFW_E_NO_CLOCK: u32 = 0x8004_0213;
    const SLOT: u32 = 0xc;
    const ARGUMENT_2: u32 = 0x20;
    const ARGUMENT_3: u32 = 0x24;
    const STEP: u32 = 4;
    let clock = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    if clock == 0 {
        return VFW_E_NO_CLOCK;
    }
    let hr = e.vcall(clock, SLOT, &args![out]).u32();
    if (i32::from_ne_bytes(hr.to_ne_bytes())) < 0 {
        return hr;
    }
    let low = e.mem.u32(out.addr());
    let start_low = e.mem.u32(this.addr().wrapping_add(ARGUMENT_2));
    e.mem.set_u32(out.addr(), low.wrapping_sub(start_low));
    let borrow = u32::from(low < start_low);
    let start_high = e.mem.u32(this.addr().wrapping_add(ARGUMENT_3));
    let high = e.mem.u32(out.addr().wrapping_add(STEP));
    e.mem.set_u32(
        out.addr().wrapping_add(STEP),
        high.wrapping_sub(start_high).wrapping_sub(borrow),
    );
    0
}

// Typed from 009f9df0
pub fn e_pointer_update_e_pointer(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    const E_POINTER: u32 = 0x8000_4003;
    const ARGUMENT: u32 = 0x30;
    const ARGUMENT_3: u32 = 0x80;
    const ARGUMENT_2: u32 = 0x34;
    const ARGUMENT_4: u32 = 0x100;
    const SLOT: u32 = 4;
    if out.is_null() {
        return E_POINTER;
    }
    let name = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    if name != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009f_cff0,
            crate::dispatch::unplaced_b_g1::directshow::wide_string_copy_n(
                e,
                out,
                Ptr::<()>::new(name),
                ARGUMENT_3
            )
        );
    } else {
        e.mem.set_u16(out.addr(), 0);
    }
    let object = e.mem.u32(this.addr().wrapping_add(ARGUMENT_2));
    e.mem.set_u32(out.addr().wrapping_add(ARGUMENT_4), object);
    if e.mem.u32(this.addr().wrapping_add(ARGUMENT_2)) != 0 {
        let object = e.mem.u32(this.addr().wrapping_add(ARGUMENT_2));
        e.vcall(object, SLOT, &args![]);
    }
    0
}

// Typed from 009fa040
pub fn c_enum_pins_query_interlocked_increment(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x14;
    e.call(
        0x00fd_f1c0,
        &args![Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT))],
    )
    .u32()
}

// Typed from 009fa060
pub fn interlocked_decrement_query_interlocked_decrement(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x14;
    const SLOT: u32 = 0x1c;
    let count = e
        .call(
            0x00fd_f1c4,
            &args![Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT))],
        )
        .u32();
    if (count == 0) && (!this.is_null()) {
        e.vcall(this.addr(), SLOT, &args![1u32]);
    }
    count
}

// Typed from 009fa090
pub fn c_enum_pins_query_argument(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x18;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_a0d0,
        crate::dispatch::operations::c_enum_pins_get_u32(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_d140,
        crate::dispatch::object_callbacks::clear(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT)))
        )
    );
    0
}

// Typed from 009fa0d0
pub fn c_enum_pins_get_u32(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0xc;
    const SLOT: u32 = 0x14;
    const ARGUMENT_2: u32 = 0x10;
    const SLOT_2: u32 = 0x18;
    const ARGUMENT_3: u32 = 8;
    const ARGUMENT_4: u32 = 4;
    let filter = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    let version = e.vcall(filter, SLOT, &args![]).u32();
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), version);
    let filter = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    let total = e.vcall(filter, SLOT_2, &args![]).u32();
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_3), total);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_4), 0);
    0
}

// Typed from 009fa180
pub fn c_enum_media_types_query_interlocked_increment(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x10;
    e.call(
        0x00fd_f1c0,
        &args![Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT))],
    )
    .u32()
}

// Typed from 009fa1a0
pub fn interlocked_decrement_query_interlocked_decrement_2(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x10;
    const SLOT: u32 = 0x1c;
    let count = e
        .call(
            0x00fd_f1c4,
            &args![Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT))],
        )
        .u32();
    if (count == 0) && (!this.is_null()) {
        e.vcall(this.addr(), SLOT, &args![1u32]);
    }
    count
}

// Typed from 009fa1d0
pub fn c_enum_media_types_get_u32(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 8;
    const ARGUMENT_2: u32 = 4;
    const SLOT: u32 = 0x10;
    const ARGUMENT_3: u32 = 0xc;
    let pin = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), 0);
    let version = e.vcall(pin, SLOT, &args![]).u32();
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_3), version);
    0
}

// Typed from 009fa1f0
pub fn destruct_4(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 0x14;
    const ARGUMENT_2: u32 = 0x34;
    let name = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(name))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_9c60,
        crate::dispatch::operations::destruct_3(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT_2)))
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_ce80,
        crate::dispatch::methods::interlocked_decrement_destruct(e)
    );
}

// Typed from 009fa330
pub fn query_argument(e: &mut Engine, this: Ptr, source: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x34;
    let hr = e
        .call(
            0x009f_9d50,
            &args![Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT)), source],
        )
        .u32();
    if (i32::from_ne_bytes(hr.to_ne_bytes())) < 0 {
        hr
    } else {
        0
    }
}

// Typed from 009fa380
pub fn get_u32(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x18;
    const SLOT: u32 = 0x2c;
    const SLOT_2: u32 = 8;
    if e.mem.u32(this.addr().wrapping_add(ARGUMENT)) == 0 {
        return 1;
    }
    let hr = e.vcall(this.addr(), SLOT, &args![]).u32();
    if (i32::from_ne_bytes(hr.to_ne_bytes())) < 0 {
        return hr;
    }
    let held = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    e.vcall(held, SLOT_2, &args![]);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), 0);
    0
}

// Typed from 009fa3c0
pub fn e_pointer_get_e_pointer_2(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    const E_POINTER: u32 = 0x8000_4003;
    const ARGUMENT: u32 = 0xc;
    const SLOT: u32 = 4;
    const VFW_E_NOT_CONNECTED: u32 = 0x8004_0209;
    if out.is_null() {
        return E_POINTER;
    }
    let object = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    e.mem.set_u32(out.addr(), object);
    if object != 0 {
        e.vcall(object, SLOT, &args![]);
        return 0;
    }
    VFW_E_NOT_CONNECTED
}

// Typed from 009fa480
pub fn e_pointer_get_e_pointer_3(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    const E_POINTER: u32 = 0x8000_4003;
    const ARGUMENT: u32 = 0x10;
    if out.is_null() {
        return E_POINTER;
    }
    let value = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    e.mem.set_u32(out.addr(), value);
    0
}

// Typed from 009fa560
pub fn c_media_sample_destruct(e: &mut Engine, this: Ptr) {
    const MEDIA_SAMPLE_VTABLE: u32 = 0x0109_3c9c;
    const ARGUMENT: u32 = 0x3c;
    e.mem
        .set_u32(this.addr().wrapping_add(0), MEDIA_SAMPLE_VTABLE);
    let media_type = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    if media_type != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009f_9cb0,
            crate::dispatch::operations::co_task_mem_free_invoke_co_task_mem_free(
                e,
                crate::word_as(Ptr::<()>::new(media_type))
            )
        );
    }
}

// Typed from 009fa5d0
pub fn c_media_sample_query_interlocked_increment(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x44;
    e.call(
        0x00fd_f1c0,
        &args![Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT))],
    )
    .u32()
}

// Typed from 009fa650
pub fn c_media_sample_get_u32(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    const ARGUMENT: u32 = 0xc;
    let buffer = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    e.mem.set_u32(out.addr(), buffer);
    0
}

// Typed from 009fa670
pub fn c_media_sample_get_u32_2(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x14;
    e.mem.u32(this.addr().wrapping_add(ARGUMENT))
}

// Typed from 009fa6f0
pub fn c_media_sample_get_u32_3(e: &mut Engine, this: Ptr, start: Ptr, end: Ptr) -> u32 {
    const ARGUMENT: u32 = 4;
    const MASK: u32 = 0xffff_feef;
    const ARGUMENT_2: u32 = 0x20;
    const STEP: u32 = 4;
    const ARGUMENT_3: u32 = 0x24;
    const MASK_2: u32 = 0xffff_feff;
    const MASK_3: u32 = 0x10;
    const ARGUMENT_4: u32 = 0x28;
    const MASK_4: u32 = 0x110;
    const ARGUMENT_5: u32 = 0x2c;
    if start.is_null() {
        let flags = e.mem.u32(this.addr().wrapping_add(ARGUMENT)) & MASK;
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), flags);
        return 0;
    }
    let s = start.addr();
    if end.is_null() {
        let low = e.mem.u32(s);
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), low);
        let flags = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
        let high = e.mem.u32(s.wrapping_add(STEP));
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_3), high);
        e.mem.set_u32(
            this.addr().wrapping_add(ARGUMENT),
            (flags & MASK_2) | MASK_3,
        );
        return 0;
    }
    let t = end.addr();
    let low = e.mem.u32(s);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), low);
    let high = e.mem.u32(s.wrapping_add(STEP));
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_3), high);
    let low = e.mem.u32(t);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_4), low);
    let high = e.mem.u32(t.wrapping_add(STEP));
    let flags = e.mem.u32(this.addr().wrapping_add(ARGUMENT)) | MASK_4;
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), flags);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_5), high);
    0
}

// Typed from 009fa760
pub fn c_media_sample_get_u32_4(e: &mut Engine, this: Ptr, start: Ptr, end: Ptr) -> u32 {
    const ARGUMENT: u32 = 4;
    const MASK: u8 = 0x20;
    const VFW_E_MEDIA_TIME_NOT_SET: u32 = 0x8004_0251;
    const ARGUMENT_2: u32 = 0x30;
    const ARGUMENT_3: u32 = 0x34;
    const STEP: u32 = 4;
    const ARGUMENT_4: u32 = 0x38;
    if (e.mem.u8(this.addr().wrapping_add(ARGUMENT)) & MASK) == 0 {
        return VFW_E_MEDIA_TIME_NOT_SET;
    }
    let s = start.addr();
    let low = e.mem.u32(this.addr().wrapping_add(ARGUMENT_2));
    e.mem.set_u32(s, low);
    let high = e.mem.u32(this.addr().wrapping_add(ARGUMENT_3));
    e.mem.set_u32(s.wrapping_add(STEP), high);
    let length = e.mem.u32(this.addr().wrapping_add(ARGUMENT_4));
    let low = e.mem.u32(this.addr().wrapping_add(ARGUMENT_2));
    let sum_low = length.wrapping_add(low);
    let carry = u32::from(sum_low < length);
    let sign = if (i32::from_ne_bytes(length.to_ne_bytes())) < 0 {
        u32::MAX
    } else {
        0
    };
    let high = e.mem.u32(this.addr().wrapping_add(ARGUMENT_3));
    let sum_high = sign.wrapping_add(high).wrapping_add(carry);
    let t = end.addr();
    e.mem.set_u32(t, sum_low);
    e.mem.set_u32(t.wrapping_add(STEP), sum_high);
    0
}

// Typed from 009fa7a0
pub fn c_media_sample_get_u32_5(e: &mut Engine, this: Ptr, start: Ptr, end: Ptr) -> u32 {
    const ARGUMENT: u32 = 4;
    const MASK: u32 = 0xffff_ffdf;
    const ARGUMENT_2: u32 = 0x30;
    const STEP: u32 = 4;
    const ARGUMENT_3: u32 = 0x34;
    const MASK_2: u32 = 0x20;
    const ARGUMENT_4: u32 = 0x38;
    if start.is_null() {
        let flags = e.mem.u32(this.addr().wrapping_add(ARGUMENT)) & MASK;
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), flags);
        return 0;
    }
    let s = start.addr();
    let low = e.mem.u32(s);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), low);
    let high = e.mem.u32(s.wrapping_add(STEP));
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_3), high);
    let length = e.mem.u32(end.addr()).wrapping_sub(e.mem.u32(s));
    let flags = e.mem.u32(this.addr().wrapping_add(ARGUMENT)) | MASK_2;
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), flags);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_4), length);
    0
}

// Typed from 009fa7e0
pub fn c_media_sample_get_u32_6(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 4;
    u32::from(!e.mem.u8(this.addr().wrapping_add(ARGUMENT))) & 1
}

// Typed from 009fa820
pub fn c_media_sample_get_u32_7(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 2;
    const ARGUMENT_2: u32 = 4;
    (u32::from(!e.mem.u8(this.addr().wrapping_add(ARGUMENT_2))) >> ARGUMENT) & 1
}

// Typed from 009fa860
pub fn c_media_sample_get_u32_8(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 4;
    (u32::from(!e.mem.u8(this.addr().wrapping_add(ARGUMENT))) >> 1) & 1
}

// Typed from 009fa8a0
pub fn c_media_sample_get_u32_9(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x10;
    e.mem.u32(this.addr().wrapping_add(ARGUMENT))
}

// Typed from 009fa8b0
pub fn c_media_sample_get_u32_10(e: &mut Engine, this: Ptr, length: i32) -> u32 {
    const ARGUMENT: u32 = 0x14;
    const VFW_E_BUFFER_OVERFLOW: u32 = 0x8004_020d;
    const ARGUMENT_2: u32 = 0x10;
    if length > i32::from_ne_bytes(e.mem.u32(this.addr().wrapping_add(ARGUMENT)).to_ne_bytes()) {
        return VFW_E_BUFFER_OVERFLOW;
    }
    e.mem.set_u32(
        this.addr().wrapping_add(ARGUMENT_2),
        u32::from_ne_bytes(length.to_ne_bytes()),
    );
    0
}

// Typed from 009fa910
pub fn c_media_sample_update_argument(e: &mut Engine, this: Ptr, media_type: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x3c;
    const ARGUMENT_2: u32 = 4;
    const MASK: u32 = 0xffff_fff7;
    const E_OUTOFMEMORY: u32 = 0x8007_000e;
    const MASK_2: u32 = 8;
    let held = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    if held != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009f_9cb0,
            crate::dispatch::operations::co_task_mem_free_invoke_co_task_mem_free(
                e,
                crate::word_as(Ptr::<()>::new(held))
            )
        );
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), 0);
    }
    if media_type.is_null() {
        let flags = e.mem.u32(this.addr().wrapping_add(ARGUMENT_2)) & MASK;
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), flags);
        return 0;
    }
    let copy = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_9cd0,
        crate::dispatch::components::co_task_mem_alloc_query_co_task_mem_alloc(
            e,
            crate::word_as(media_type)
        )
    ))
    .ptr::<()>()
    .addr();
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), copy);
    if copy == 0 {
        let flags = e.mem.u32(this.addr().wrapping_add(ARGUMENT_2)) & MASK;
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), flags);
        return E_OUTOFMEMORY;
    }
    let flags = e.mem.u32(this.addr().wrapping_add(ARGUMENT_2)) | MASK_2;
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), flags);
    0
}

// Typed from 009fabb0
pub fn c_mem_allocator_destruct(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 0x30;
    const ARGUMENT_2: u32 = 0x58;
    const SLOT: u32 = 8;
    const ARGUMENT_3: u32 = 0x10;
    let handle = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    if handle != 0 {
        e.call(0x00fd_f07c, &args![handle]);
    }
    if e.mem.u32(this.addr().wrapping_add(ARGUMENT_2)) != 0 {
        let held = e.mem.u32(this.addr().wrapping_add(ARGUMENT_2));
        e.vcall(held, SLOT, &args![]);
    }
    e.call(
        0x00fd_f058,
        &args![Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT_3))],
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_ce80,
        crate::dispatch::methods::interlocked_decrement_destruct(e)
    );
}

// Typed from 009fae70
pub fn release_semaphore_update_release_semaphore(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 0x34;
    const ARGUMENT_2: u32 = 0x30;
    let waiting = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    if waiting != 0 {
        let semaphore = e.mem.u32(this.addr().wrapping_add(ARGUMENT_2));
        e.call(0x00fd_f1b4, &args![semaphore, waiting, 0u32]);
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), 0);
    }
}

// Typed from 009fb020
pub fn vfw_e_sizenotset_get_u32(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x38;
    const ARGUMENT_2: u32 = 0x40;
    const ARGUMENT_3: u32 = 0x44;
    const ARGUMENT_4: u32 = 0x4c;
    const VFW_E_SIZENOTSET: u32 = 0x8004_0212;
    if ((i32::from_ne_bytes(e.mem.u32(this.addr().wrapping_add(ARGUMENT)).to_ne_bytes()) > 0)
        && (i32::from_ne_bytes(
            e.mem
                .u32(this.addr().wrapping_add(ARGUMENT_2))
                .to_ne_bytes(),
        ) > 0))
        && (i32::from_ne_bytes(
            e.mem
                .u32(this.addr().wrapping_add(ARGUMENT_3))
                .to_ne_bytes(),
        ) > 0)
    {
        return u32::from(e.mem.u32(this.addr().wrapping_add(ARGUMENT_4)) == 0);
    }
    VFW_E_SIZENOTSET
}

// Typed from 009fb1c0
pub fn c_mem_allocator_destruct_2(e: &mut Engine, this: Ptr) {
    const MEM_ALLOCATOR_VTABLE: u32 = 0x0109_3d28;
    const ARGUMENT: u32 = 0xc;
    const MEM_ALLOCATOR_VTABLE_C: u32 = 0x0109_3cf8;
    e.mem
        .set_u32(this.addr().wrapping_add(0), MEM_ALLOCATOR_VTABLE);
    e.mem
        .set_u32(this.addr().wrapping_add(ARGUMENT), MEM_ALLOCATOR_VTABLE_C);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_af50,
        crate::dispatch::unplaced_b_g1::directshow::base_allocator_decommit(
            e,
            Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT))
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_b170,
        crate::dispatch::object_callbacks::virtual_free_update_virtual_free(
            e,
            crate::word_as(this)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_abb0,
        crate::dispatch::operations::c_mem_allocator_destruct(e, crate::word_as(this))
    );
}

// Typed from 009fb550
pub fn destruct_5(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 0x3c;
    const ARGUMENT_2: u32 = 0x18;
    const SLOT: u32 = 8;
    let name = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(name))
    );
    let held = e.mem.u32(this.addr().wrapping_add(ARGUMENT_2));
    if held != 0 {
        e.vcall(held, SLOT, &args![]);
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), 0);
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_ce80,
        crate::dispatch::methods::interlocked_decrement_destruct(e)
    );
}

// Typed from 009fbb30
pub fn c_enum_pins_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_9f70,
        crate::dispatch::runtime_objects::c_enum_pins_destruct(e, crate::word_as(this))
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

// Typed from 009fbc50
pub fn c_enum_pins_get_u32_2(e: &mut Engine, this: Ptr, count: u32) -> u32 {
    const ARGUMENT: u32 = 0xc;
    const SLOT: u32 = 0x14;
    const ARGUMENT_2: u32 = 0x10;
    const VFW_E_ENUM_OUT_OF_SYNC: u32 = 0x8004_0203;
    const ARGUMENT_3: u32 = 4;
    const ARGUMENT_4: u32 = 8;
    let filter = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    if e.vcall(filter, SLOT, &args![]).u32() != e.mem.u32(this.addr().wrapping_add(ARGUMENT_2)) {
        return VFW_E_ENUM_OUT_OF_SYNC;
    }
    let position = e.mem.u32(this.addr().wrapping_add(ARGUMENT_3));
    let left = e
        .mem
        .u32(this.addr().wrapping_add(ARGUMENT_4))
        .wrapping_sub(position);
    if count > left {
        return 1;
    }
    e.mem.set_u32(
        this.addr().wrapping_add(ARGUMENT_3),
        position.wrapping_add(count),
    );
    0
}

// Typed from 009fbca0
pub fn c_enum_media_types_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_a100,
        crate::dispatch::runtime_objects::c_enum_media_types_destruct(e, crate::word_as(this))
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

// Typed from 009fc450
pub fn query_wide_string_duplicate(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    const ARGUMENT: u32 = 8;
    let name = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_d0a0,
        crate::dispatch::methods::e_pointer_update_co_task_mem_alloc(
            e,
            crate::word_as(name),
            crate::word_as(out)
        )
    )
}

// Typed from 009fc460
pub fn c_media_sample_destruct_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_a560,
        crate::dispatch::operations::c_media_sample_destruct(e, crate::word_as(this))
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

// Typed from 009fc580
pub fn c_mem_allocator_destruct_3(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_b1c0,
        crate::dispatch::operations::c_mem_allocator_destruct_2(e, crate::word_as(this))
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

// Typed from 009fcb50
pub fn c_media_sample_construct(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    allocator: Ptr,
    _unused_3: u32,
    buffer: u32,
    length: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0xc;
    const ARGUMENT_2: u32 = 0x10;
    const ARGUMENT_3: u32 = 0x14;
    const MEDIA_SAMPLE_VTABLE: u32 = 0x0109_3c9c;
    const ARGUMENT_4: u32 = 4;
    const ARGUMENT_5: u32 = 8;
    const ARGUMENT_6: u32 = 0x18;
    const ARGUMENT_7: u32 = 0x3c;
    const ARGUMENT_8: u32 = 0x40;
    const ARGUMENT_9: u32 = 0x44;
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), buffer);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), length);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_3), length);
    e.mem
        .set_u32(this.addr().wrapping_add(0), MEDIA_SAMPLE_VTABLE);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_4), 0);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_5), 0);
    e.mem
        .set_u32(this.addr().wrapping_add(ARGUMENT_6), allocator.addr());
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_7), 0);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_8), 0);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_9), 0);
    this
}

// Typed from 009fcc20
pub fn c_mem_allocator_construct(
    e: &mut Engine,
    this: Ptr,
    name: Ptr,
    outer: Ptr,
    status: Ptr,
) -> Ptr {
    const MEM_ALLOCATOR_VTABLE: u32 = 0x0109_3d28;
    const ARGUMENT: u32 = 0xc;
    const MEM_ALLOCATOR_VTABLE_C: u32 = 0x0109_3cf8;
    const ARGUMENT_2: u32 = 0x60;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_cb90,
        crate::dispatch::runtime_objects::initialize_critical_section_construct(
            e,
            crate::word_as(this),
            crate::word_as(name),
            crate::word_as(outer),
            crate::word_as(status),
            crate::word_as(1u32),
            crate::word_as(1u32)
        )
    );
    e.mem
        .set_u32(this.addr().wrapping_add(0), MEM_ALLOCATOR_VTABLE);
    e.mem
        .set_u32(this.addr().wrapping_add(ARGUMENT), MEM_ALLOCATOR_VTABLE_C);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), 0);
    this
}

// Typed from 009fcee0
pub fn construct_3(e: &mut Engine, this: Ptr, name: Ptr, outer: Ptr) -> Ptr {
    const ARGUMENT: u32 = 4;
    const ARGUMENT_2: u32 = 8;
    let base = Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_ce60,
        crate::dispatch::lifecycle::interlocked_increment_construct(
            e,
            crate::word_as(base),
            name.addr()
        )
    );
    let outer = if outer.is_null() { this } else { outer };
    e.mem
        .set_u32(this.addr().wrapping_add(ARGUMENT), outer.addr());
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), 0);
    this
}

// Typed from 009fcf10
pub fn e_pointer_update_e_pointer_2(e: &mut Engine, this: Ptr, id: Ptr, out: Ptr) -> u32 {
    const E_POINTER: u32 = 0x8000_4003;
    const INTERFACE_ID: u32 = 0x0109_3f14;
    const E_NOINTERFACE: u32 = 0x8000_4002;
    if out.is_null() {
        return E_POINTER;
    }
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_9980,
        crate::dispatch::unplaced_b_g1::directshow::guid_equal(e, id, Ptr::<()>::new(INTERFACE_ID))
    ) != 0
    {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009f_ceb0,
            crate::dispatch::methods::e_pointer_get_e_pointer(
                e,
                crate::word_as(this),
                crate::word_as(out)
            )
        );
        return 0;
    }
    e.mem.set_u32(out.addr(), 0);
    E_NOINTERFACE
}

// Typed from 009fcf60
pub fn interlocked_increment_query_interlocked_increment(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 8;
    let count = Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT));
    e.call(0x00fd_f1c0, &args![count]);
    let value = e.mem.u32(count.addr());
    if value > 1 {
        value
    } else {
        1
    }
}

// Typed from 009fcf80
pub fn interlocked_decrement_update_interlocked_decrement(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 8;
    const SLOT: u32 = 0xc;
    let count = Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT));
    if e.call(0x00fd_f1c4, &args![count]).u32() == 0 {
        let value = e.mem.u32(count.addr()).wrapping_add(1);
        e.mem.set_u32(count.addr(), value);
        e.vcall(this.addr(), SLOT, &args![1u32]);
        return 0;
    }
    let value = e.mem.u32(count.addr());
    if value > 1 {
        value
    } else {
        1
    }
}

// Typed from 009fd120
pub fn construct_4(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    const ARGUMENT: u32 = 4;
    const ARGUMENT_2: u32 = 8;
    const ARGUMENT_3: u32 = 0xc;
    const ARGUMENT_4: u32 = 0xa;
    const ARGUMENT_5: u32 = 0x10;
    const ARGUMENT_6: u32 = 0x14;
    e.mem.set_u32(this.addr().wrapping_add(0), 0);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), 0);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), 0);
    e.mem
        .set_u32(this.addr().wrapping_add(ARGUMENT_3), ARGUMENT_4);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_5), 0);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_6), 0);
    this
}

// Typed from 009fd1a0
pub fn get_u32_2(e: &mut Engine, node: Ptr) -> u32 {
    const ARGUMENT: u32 = 8;
    if node.is_null() {
        return 0;
    }
    e.mem.u32(node.addr().wrapping_add(ARGUMENT))
}

// Typed from 009fd390
pub fn query_3(e: &mut Engine, this: Ptr) -> u32 {
    let head = e.mem.u32(this.addr().wrapping_add(0));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_d200,
        crate::dispatch::components::update_operator_delete(
            e,
            crate::word_as(this),
            crate::word_as(Ptr::<()>::new(head))
        )
    )
}

// Typed from 009fd3a0
pub fn get_u32_3(e: &mut Engine, this: Ptr, value: u32) -> u32 {
    const ARGUMENT: u32 = 0x18;
    const SLOT: u32 = 0x10;
    let allocator = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    let alignment = e.vcall(allocator, SLOT, &args![]).u32();
    u32::from((alignment.wrapping_sub(1) & value) == 0)
}

// Typed from 009fd3c0
pub fn c_async_output_pin_destruct(e: &mut Engine, this: Ptr) {
    const ASYNC_OUTPUT_PIN_VTABLE: u32 = 0x0109_3e24;
    const ARGUMENT: u32 = 8;
    const ASYNC_OUTPUT_PIN_VTABLE_8: u32 = 0x0109_3de8;
    const ARGUMENT_2: u32 = 0x14;
    const ASYNC_OUTPUT_PIN_VTABLE_14: u32 = 0x0109_3d9c;
    const ARGUMENT_3: u32 = 0x18;
    const ASYNC_OUTPUT_PIN_VTABLE_18: u32 = 0x0109_3d84;
    e.mem
        .set_u32(this.addr().wrapping_add(0), ASYNC_OUTPUT_PIN_VTABLE);
    e.mem.set_u32(
        this.addr().wrapping_add(ARGUMENT),
        ASYNC_OUTPUT_PIN_VTABLE_8,
    );
    e.mem.set_u32(
        this.addr().wrapping_add(ARGUMENT_2),
        ASYNC_OUTPUT_PIN_VTABLE_14,
    );
    e.mem.set_u32(
        this.addr().wrapping_add(ARGUMENT_3),
        ASYNC_OUTPUT_PIN_VTABLE_18,
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_a1f0,
        crate::dispatch::operations::destruct_4(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT)))
        )
    );
}

// Typed from 009fd3f0
pub fn get_u32_4(e: &mut Engine, this: Ptr, id: Ptr, out: Ptr) -> u32 {
    const ARGUMENT: u32 = 0xc;
    const SLOT: u32 = 0;
    let target = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    e.vcall(target, SLOT, &args![id, out]).u32()
}

// Typed from 009fd410
pub fn get_u32_5(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0xc;
    const SLOT: u32 = 4;
    let target = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    e.vcall(target, SLOT, &args![]).u32()
}

// Typed from 009fd430
pub fn get_u32_6(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0xc;
    const SLOT: u32 = 8;
    let target = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    e.vcall(target, SLOT, &args![]).u32()
}

// Typed from 009fd450
pub fn clear_2(e: &mut Engine, this: Ptr, pin: Ptr) -> u32 {
    const ARGUMENT: u32 = 0xa0;
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), 0);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_a350,
        crate::dispatch::unplaced_b_g1::directshow::base_pin_check_connect(e, this, pin)
    )
}

// Typed from 009fd460
pub fn query_return_zero(e: &mut Engine, this: Ptr, value: u32) -> u32 {
    const ARGUMENT: u32 = 0xa0;
    const STATUS_80040266: u32 = 0x8004_0266;
    if e.mem.u32(this.addr().wrapping_add(ARGUMENT)) != 0 {
        return engine_core::typed_call!(
            crate::animation::FAMILY,
            0x00a3_8de0,
            crate::animation::forwarding::return_zero(e, this, value)
        );
    }
    STATUS_80040266
}

// Typed from 009fd480
pub fn clear_3(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0xa0;
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), 0);
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x00e7_cd40,
        engine_core::typed::leaf::zero(e, this)
    )
}

// Typed from 009fd490
pub fn e_pointer_update_e_pointer_3(e: &mut Engine, this: Ptr, id: Ptr, out: Ptr) -> u32 {
    const E_POINTER: u32 = 0x8000_4003;
    const INTERFACE_ID: u32 = 0x0109_3b4c;
    const ARGUMENT: u32 = 0xa0;
    const ARGUMENT_2: u32 = 8;
    if out.is_null() {
        return E_POINTER;
    }
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_9980,
        crate::dispatch::unplaced_b_g1::directshow::guid_equal(e, id, Ptr::<()>::new(INTERFACE_ID))
    ) != 0
    {
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), 1);
        return engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009f_ceb0,
            crate::dispatch::methods::e_pointer_get_e_pointer(
                e,
                crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(ARGUMENT_2))),
                crate::word_as(out)
            )
        );
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_a260,
        crate::dispatch::components::query_interface_id(
            e,
            crate::word_as(this),
            crate::word_as(id),
            crate::word_as(out)
        )
    )
}

// Typed from 009fd4e0
pub fn e_invalidarg_query_e_invalidarg(
    e: &mut Engine,
    this: Ptr,
    position: i32,
    media_type: Ptr,
) -> u32 {
    const E_INVALIDARG: u32 = 0x8007_0057;
    const VFW_S_NO_MORE_ITEMS: u32 = 0x0004_0103;
    const E_POINTER: u32 = 0x8000_4003;
    const ARGUMENT: u32 = 0x98;
    const E_UNEXPECTED: u32 = 0x8000_ffff;
    const STEP: u32 = 0x1a0;
    if position < 0 {
        return E_INVALIDARG;
    }
    if position > 0 {
        return VFW_S_NO_MORE_ITEMS;
    }
    if media_type.is_null() {
        return E_POINTER;
    }
    let owner = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    if owner == 0 {
        return E_UNEXPECTED;
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_9d30,
        crate::dispatch::operations::query_2(
            e,
            crate::word_as(media_type),
            crate::word_as(Ptr::<()>::new(owner.wrapping_add(STEP)))
        )
    );
    0
}

// Typed from 009fdb60
pub fn query_argument_2(
    e: &mut Engine,
    this: Ptr,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
) -> u32 {
    const ARGUMENT: u32 = 0xa4;
    let reader = Ptr::<()>::new(e.mem.u32(this.addr().wrapping_add(ARGUMENT)));
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_e100,
        crate::dispatch::runtime_objects::update_frame_bytes(
            e,
            crate::word_as(reader),
            crate::word_as(word_1),
            crate::word_as(word_2),
            crate::word_as(word_3),
            crate::word_as(word_4)
        )
    ))
    .u32()
}

// Typed from 009fdb90
pub fn query_argument_3(e: &mut Engine, this: Ptr, out: Ptr, word_2: Ptr) -> u32 {
    const ARGUMENT: u32 = 0xa4;
    let reader = Ptr::<()>::new(e.mem.u32(this.addr().wrapping_add(ARGUMENT)));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_e090,
        crate::dispatch::unplaced_b_g1::directshow::async_io_length(e, reader, out, word_2)
    )
}

// Typed from 009fdbb0
pub fn query_argument_4(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0xa4;
    let reader = Ptr::<()>::new(e.mem.u32(this.addr().wrapping_add(ARGUMENT)));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_e690,
        crate::dispatch::unplaced_b_g1::directshow::async_io_begin_flush(e, reader)
    )
}

// Typed from 009fdbd0
pub fn query_argument_5(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0xa4;
    let reader = Ptr::<()>::new(e.mem.u32(this.addr().wrapping_add(ARGUMENT)));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_e2a0,
        crate::dispatch::components::clear(e, crate::word_as(reader))
    )
}

// Typed from 009fdbf0
pub fn get_u32_7(e: &mut Engine, this: Ptr, word_1: u32, word_2: u32) -> u32 {
    const ARGUMENT: u32 = 0x8c;
    const SLOT: u32 = 0x24;
    let target = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    e.vcall(target, SLOT, &args![word_1, word_2]).u32()
}

// Typed from 009fdc10
pub fn c_async_reader_destruct(e: &mut Engine, this: Ptr) {
    const ASYNC_READER_VTABLE: u32 = 0x0109_3eac;
    const ARGUMENT: u32 = 0xc;
    const ASYNC_READER_VTABLE_C: u32 = 0x0109_3e6c;
    const ARGUMENT_2: u32 = 0x10;
    const ASYNC_READER_VTABLE_10: u32 = 0x0109_3e54;
    const ARGUMENT_3: u32 = 0x1a0;
    const ARGUMENT_4: u32 = 0xf0;
    const ARGUMENT_5: u32 = 0x68;
    const ARGUMENT_6: u32 = 0x50;
    e.mem
        .set_u32(this.addr().wrapping_add(0), ASYNC_READER_VTABLE);
    e.mem
        .set_u32(this.addr().wrapping_add(ARGUMENT), ASYNC_READER_VTABLE_C);
    e.mem
        .set_u32(this.addr().wrapping_add(ARGUMENT_2), ASYNC_READER_VTABLE_10);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_9c60,
        crate::dispatch::operations::destruct_3(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT_3)))
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_d3c0,
        crate::dispatch::operations::c_async_output_pin_destruct(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT_4)))
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_e870,
        crate::dispatch::unplaced_b_g1::directshow::async_io_destruct(
            e,
            Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT_5))
        )
    );
    e.call(
        0x00fd_f058,
        &args![Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT_6))],
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_b550,
        crate::dispatch::operations::destruct_5(e, crate::word_as(this))
    );
}

// Typed from 009fdcb0
pub fn get_slot(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    const SLOT: u32 = 0x18;
    const STEP: u32 = 0xf0;
    const ARGUMENT: u32 = 0xf8;
    let count = e.vcall(this.addr(), SLOT, &args![]).i32();
    if ((count > 0) && (index == 0)) && (this.addr().wrapping_add(STEP) != 0) {
        return Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT));
    }
    Ptr::<()>::NULL
}

// Typed from 009fdce0
pub fn query_argument_6(e: &mut Engine, this: Ptr, id: Ptr, out: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x14;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_d3f0,
        crate::dispatch::operations::get_u32_4(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(ARGUMENT))),
            crate::word_as(id),
            crate::word_as(out)
        )
    )
}

// Typed from 009fdcf0
pub fn c_async_output_pin_query_argument(e: &mut Engine, this: Ptr, id: Ptr, out: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x18;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_d3f0,
        crate::dispatch::operations::get_u32_4(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(ARGUMENT))),
            crate::word_as(id),
            crate::word_as(out)
        )
    )
}

// Typed from 009fdd00
pub fn c_async_output_pin_query_argument_2(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x14;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_dbd0,
        crate::dispatch::operations::query_argument_5(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(ARGUMENT)))
        )
    )
}

// Typed from 009fdd10
pub fn query_argument_7(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x14;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_d430,
        crate::dispatch::operations::get_u32_6(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(ARGUMENT)))
        )
    )
}

// Typed from 009fdd20
pub fn c_async_output_pin_query_argument_3(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x18;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_d430,
        crate::dispatch::operations::get_u32_6(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(ARGUMENT)))
        )
    )
}

// Typed from 009fdd30
pub fn c_async_output_pin_query_argument_4(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x14;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_dbb0,
        crate::dispatch::operations::query_argument_4(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(ARGUMENT)))
        )
    )
}

// Typed from 009fdd40
pub fn query_argument_8(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x14;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_d410,
        crate::dispatch::operations::get_u32_5(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(ARGUMENT)))
        )
    )
}

// Typed from 009fdd60
pub fn c_async_output_pin_query_argument_5(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x18;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_d410,
        crate::dispatch::operations::get_u32_5(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(ARGUMENT)))
        )
    )
}

// Typed from 009fdd70
pub fn c_async_output_pin_construct(
    e: &mut Engine,
    this: Ptr,
    status: u32,
    filter: Ptr,
    reader: Ptr,
    lock: Ptr,
) -> Ptr {
    const ARGUMENT: u32 = 8;
    const NAME_STRING: u32 = 0x0109_3ed4;
    const ASYNC_OUTPUT_PIN_VTABLE_8: u32 = 0x0109_3de8;
    const ARGUMENT_2: u32 = 0xa0;
    const ASYNC_OUTPUT_PIN_VTABLE: u32 = 0x0109_3e24;
    const ARGUMENT_3: u32 = 0x14;
    const ASYNC_OUTPUT_PIN_VTABLE_14: u32 = 0x0109_3d9c;
    const ARGUMENT_4: u32 = 0x18;
    const ASYNC_OUTPUT_PIN_VTABLE_18: u32 = 0x0109_3d84;
    const ARGUMENT_5: u32 = 0xa4;
    let pin = Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_c890,
        crate::dispatch::unplaced_b_g1::directshow::base_pin_construct(
            e,
            pin,
            Ptr::<()>::NULL,
            filter,
            lock,
            status,
            Ptr::<()>::new(NAME_STRING),
            1u32
        )
    );
    e.mem.set_u32(
        this.addr().wrapping_add(ARGUMENT),
        ASYNC_OUTPUT_PIN_VTABLE_8,
    );
    e.mem
        .set_u32(this.addr().wrapping_add(ARGUMENT_2), filter.addr());
    e.mem
        .set_u32(this.addr().wrapping_add(0), ASYNC_OUTPUT_PIN_VTABLE);
    e.mem.set_u32(
        this.addr().wrapping_add(ARGUMENT_3),
        ASYNC_OUTPUT_PIN_VTABLE_14,
    );
    e.mem.set_u32(
        this.addr().wrapping_add(ARGUMENT_4),
        ASYNC_OUTPUT_PIN_VTABLE_18,
    );
    e.mem
        .set_u32(this.addr().wrapping_add(ARGUMENT_5), reader.addr());
    this
}

// Typed from 009fddd0
pub fn c_async_output_pin_destruct_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_d3c0,
        crate::dispatch::operations::c_async_output_pin_destruct(e, crate::word_as(this))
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

// Typed from 009fddf0
pub fn c_async_reader_construct(
    e: &mut Engine,
    this: Ptr,
    name: Ptr,
    outer: Ptr,
    stream: Ptr,
    status: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x50;
    const CLASS_ID: u32 = 0x0109_3d70;
    const ASYNC_READER_VTABLE: u32 = 0x0109_3eac;
    const ARGUMENT_2: u32 = 0xc;
    const ASYNC_READER_VTABLE_C: u32 = 0x0109_3e6c;
    const ARGUMENT_3: u32 = 0x10;
    const ASYNC_READER_VTABLE_10: u32 = 0x0109_3e54;
    const ARGUMENT_4: u32 = 0x68;
    const ARGUMENT_5: u32 = 0xf0;
    const ARGUMENT_6: u32 = 0x1a0;
    let section = Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_c5a0,
        crate::dispatch::runtime_objects::construct_named_filter(
            e,
            crate::word_as(this),
            crate::word_as(name),
            crate::word_as(outer),
            crate::word_as(section),
            crate::word_as(Ptr::<()>::new(CLASS_ID)),
            crate::word_as(0u32)
        )
    );
    e.mem
        .set_u32(this.addr().wrapping_add(0), ASYNC_READER_VTABLE);
    e.mem
        .set_u32(this.addr().wrapping_add(ARGUMENT_2), ASYNC_READER_VTABLE_C);
    e.mem
        .set_u32(this.addr().wrapping_add(ARGUMENT_3), ASYNC_READER_VTABLE_10);
    e.call(0x00fd_f054, &args![section]);
    let reader = Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT_4));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_e1d0,
        crate::dispatch::operations::construct_5(e, crate::word_as(reader), crate::word_as(stream))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_dd70,
        crate::dispatch::operations::c_async_output_pin_construct(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT_5))),
            crate::word_as(status),
            crate::word_as(this),
            crate::word_as(reader),
            crate::word_as(section)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_9c70,
        crate::dispatch::operations::construct_2(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT_6)))
        )
    );
    this
}

// Typed from 009fdeb0
pub fn c_async_reader_destruct_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_dc10,
        crate::dispatch::operations::c_async_reader_destruct(e, crate::word_as(this))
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

// Typed from 009fe0c0
pub fn update_set_event(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x7c;
    const ARGUMENT_2: u32 = 0x80;
    let event = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    e.call(0x00fd_f0d0, &args![event]);
    let thread = e.mem.u32(this.addr().wrapping_add(ARGUMENT_2));
    if thread != 0 {
        e.call(0x00fd_f1c8, &args![thread, u32::MAX]);
        let thread = e.mem.u32(this.addr().wrapping_add(ARGUMENT_2));
        e.call(0x00fd_f07c, &args![thread]);
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), 0);
    }
    0
}

// Typed from 009fe1d0
pub fn construct_5(e: &mut Engine, this: Ptr, stream: Ptr) -> Ptr {
    const ARGUMENT: u32 = 0x18;
    const ARGUMENT_2: u32 = 0x1c;
    const ARGUMENT_3: u32 = 0x34;
    const ARGUMENT_4: u32 = 0x38;
    const ARGUMENT_5: u32 = 0x50;
    const ARGUMENT_6: u32 = 0x68;
    const ARGUMENT_7: u32 = 0x6c;
    const ARGUMENT_8: u32 = 0x70;
    const ARGUMENT_9: u32 = 0x74;
    const ARGUMENT_10: u32 = 0x78;
    const ARGUMENT_11: u32 = 0x7c;
    const ARGUMENT_12: u32 = 0x80;
    e.call(0x00fd_f054, &args![this]);
    e.mem
        .set_u32(this.addr().wrapping_add(ARGUMENT), stream.addr());
    e.call(
        0x00fd_f054,
        &args![Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT_2))],
    );
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_3), 0);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_d120,
        crate::dispatch::operations::construct_4(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT_4))),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_d120,
        crate::dispatch::operations::construct_4(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT_5))),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_cfc0,
        crate::dispatch::lifecycle::construct_5(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT_6))),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_cfc0,
        crate::dispatch::lifecycle::construct_5(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT_7))),
            1u32
        )
    );
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_8), 0);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_9), 0);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_cfc0,
        crate::dispatch::lifecycle::construct_5(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT_10))),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_cfc0,
        crate::dispatch::lifecycle::construct_5(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT_11))),
            1u32
        )
    );
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_12), 0);
    this
}

// Typed from 009fe3f0
pub fn set_event_query_set_event(e: &mut Engine, this: Ptr, request: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x50;
    const E_OUTOFMEMORY: u32 = 0x8007_000e;
    const ARGUMENT_2: u32 = 0x6c;
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_d270,
        crate::dispatch::object_callbacks::initialize_2(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT))),
            crate::word_as(request)
        )
    )
    .is_null()
    {
        return E_OUTOFMEMORY;
    }
    let event = e.mem.u32(this.addr().wrapping_add(ARGUMENT_2));
    e.call(0x00fd_f0d0, &args![event]);
    0
}

// Typed from 009fe560
pub fn create_thread_query(e: &mut Engine, this: Ptr) -> u32 {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::dispatch::FAMILY, 0x009f_e500, crate::dispatch::runtime_objects::wait_for_multiple_objects_update_wait_for_multiple_objects(e, crate::word_as(this)))).u32()
}

// Typed from 00a237f0
pub fn test_keyboard_device(e: &mut Engine, this: Ptr, out: Ptr) -> bool {
    const KEYBOARD_DEVICE: u32 = 0x2c;
    ((Ptr::<()>::new(e.mem.u32(this.byte_add(KEYBOARD_DEVICE).addr()))) != (Ptr::<()>::NULL))
        && (engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a2_3820,
            crate::dispatch::unplaced_b_g2::controls_read_keyboard_event(
                e,
                crate::word_as(this),
                crate::word_as(out)
            )
        ) == 1)
}

// Typed from 00a25880
pub fn initialize_globals_2(e: &mut Engine) {
    const SINGLETON: u32 = 0x011f_3634;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    const ARGUMENT: u32 = 0x0001_4280;
    if e.mem.u32(SINGLETON) == 0 {
        let block = e.call(0x00aa_3e40, &args![MEMORY_MANAGER, ARGUMENT]).u32();
        let object = if block != 0 {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a2_59b0,
                crate::dispatch::unplaced_b_g1::input_rumble::platform_singleton_construct(
                    e, block
                )
            )
        } else {
            0u32
        };
        e.mem.set_u32(SINGLETON, object);
    }
    let singleton = e.mem.u32(SINGLETON);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_5de0,
        crate::dispatch::unplaced_b_g1::input_rumble::platform_empty_method_10(e, singleton)
    );
}

// Typed from 00a25920
pub fn initialize_globals_3(e: &mut Engine) -> u32 {
    const SINGLETON: u32 = 0x011f_3634;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    const ARGUMENT: u32 = 0x0001_4280;
    if e.mem.u32(SINGLETON) == 0 {
        let block = e.call(0x00aa_3e40, &args![MEMORY_MANAGER, ARGUMENT]).u32();
        let object = if block != 0 {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a2_59b0,
                crate::dispatch::unplaced_b_g1::input_rumble::platform_singleton_construct(
                    e, block
                )
            )
        } else {
            0u32
        };
        e.mem.set_u32(SINGLETON, object);
    }
    e.mem.u32(SINGLETON)
}

// Typed from 00a26220
pub fn query_4(e: &mut Engine, this: u32) -> u32 {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_6240,
        crate::dispatch::unplaced_b_g1::input_rumble::node_list_destruct(e, this)
    )
}

// Typed from 00a5b660
pub fn memory_manager_initialize_globals(e: &mut Engine) {
    const STRING_TABLE: u32 = 0x011f_42c0;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    let table = e.mem.u32(STRING_TABLE);
    if table != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a5_b470,
            crate::dispatch::unplaced_b_g2::global_string_table_destruct(e, Ptr::<()>::new(table))
        );
        e.call(0x00aa_4060, &args![MEMORY_MANAGER, table]);
    }
    e.mem.set_u32(STRING_TABLE, 0);
}

// Typed from 00a982d0
pub fn ni_persistent_src_texture_renderer_data_query_argument(e: &mut Engine) -> u32 {
    const ARGUMENT: u32 = 0x94;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    if block == 0 {
        return 0;
    }
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a9_81d0,
        crate::dispatch::runtime_objects::ni_persistent_src_texture_renderer_data_construct(
            e,
            crate::word_as(block)
        )
    ))
    .u32()
}

// Typed from 00aa1010
pub fn ni_global_constant_entry_construct(e: &mut Engine, this: Ptr, size: u32, source: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    let data_size = this.addr() + FIELD_10;
    let data = this.addr() + FIELD_14;
    if e.mem.u32(data_size) < size {
        let old = Ptr::<()>::new(e.mem.u32(data));
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00aa_10f0,
            crate::dispatch::object_callbacks::release(e, crate::word_as(old))
        );
        e.mem.set_u32(data, 0);
        e.mem.set_u32(data_size, size);
    }
    if e.mem.u32(data) == 0 {
        let wanted = e.mem.u32(data_size);
        let buffer = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00aa_1070,
            crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(wanted))
        ))
        .ptr::<()>();
        e.mem.set_u32(data, buffer.addr());
    }
    if !source.is_null() {
        let buffer = e.mem.u32(data);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(buffer),
                crate::word_as(source),
                crate::word_as(size)
            )
        );
    }
}

// Typed from 00afe7b0
pub fn resolve_archive_name_with_all_flags(e: &mut Engine, name: u32, out: u32) -> u32 {
    const ARGUMENT_3: u32 = 0xffff;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00af_e7d0,
        crate::dispatch::components::compile_vertex_shader_hlsl_query_argument(
            e,
            crate::word_as(name),
            crate::word_as(out),
            crate::word_as(ARGUMENT_3)
        )
    )
}

// Typed from 00b43fe0
pub fn initialize_inflate_stream(e: &mut Engine, stream: u32, version: u32, size: u32) -> i32 {
    const ARGUMENT_2: i32 = 0xf;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00b4_3e70,
        crate::dispatch::object_callbacks::update_in_order(
            e,
            crate::word_as(stream),
            crate::word_as(ARGUMENT_2),
            crate::word_as(version),
            crate::word_as(size)
        )
    )
}

// Typed from 00b45e30
pub fn update_data_checksum(e: &mut Engine, stream: u32, dictionary: u32, length: u32) -> i32 {
    const STREAM_STATE: u32 = 0x1c;
    const VALUE: i32 = -2;
    const STATE_MODE: u32 = 0;
    const MODE_DICTIONARY: u32 = 0xa;
    const STATE_CHECKSUM: u32 = 0x14;
    const VALUE_2: i32 = -3;
    const STREAM_OUTPUT_LEFT: u32 = 0x10;
    const MODE_NO_MEMORY: u32 = 0x1c;
    const VALUE_3: i32 = -4;
    const STATE_WINDOW_SIZE: u32 = 0x20;
    const STATE_WINDOW: u32 = 0x2c;
    const STATE_WINDOW_FILL: u32 = 0x24;
    const STATE_HAVE_DICTIONARY: u32 = 0xc;
    if (stream == 0) || (e.mem.u32(stream + STREAM_STATE) == 0) {
        return VALUE;
    }
    let state = e.mem.u32(stream + STREAM_STATE);
    if e.mem.u32(state + STATE_MODE) != MODE_DICTIONARY {
        return VALUE;
    }
    let start = engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00b4_9e20,
        crate::archives::unplaced_b_g3::adler32(e, 0u32, 0u32, 0u32)
    );
    let checksum = engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00b4_9e20,
        crate::archives::unplaced_b_g3::adler32(e, start, dictionary, length)
    );
    if checksum != e.mem.u32(state + STATE_CHECKSUM) {
        return VALUE_2;
    }
    let left = e.mem.u32(stream + STREAM_OUTPUT_LEFT);
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00b4_5c00,
        crate::dispatch::object_callbacks::update_memcpy(
            e,
            crate::word_as(stream),
            crate::word_as(left)
        )
    ) != 0
    {
        e.mem.set_u32(state + STATE_MODE, MODE_NO_MEMORY);
        return VALUE_3;
    }
    let size = e.mem.u32(state + STATE_WINDOW_SIZE);
    if length > size {
        let window = e.mem.u32(state + STATE_WINDOW);
        let from = dictionary.wrapping_add(length).wrapping_sub(size);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(window),
                crate::word_as(from),
                crate::word_as(size)
            )
        );
        let size = e.mem.u32(state + STATE_WINDOW_SIZE);
        e.mem.set_u32(state + STATE_WINDOW_FILL, size);
    } else {
        let window = e.mem.u32(state + STATE_WINDOW);
        let to = window.wrapping_add(size).wrapping_sub(length);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(to),
                crate::word_as(dictionary),
                crate::word_as(length)
            )
        );
        e.mem.set_u32(state + STATE_WINDOW_FILL, length);
    }
    e.mem.set_u32(state + STATE_HAVE_DICTIONARY, 1);
    0
}

// Typed from 00b46360
pub fn query_argument_3_2(e: &mut Engine, stream: u32, level: i32, version: u32, size: i32) -> i32 {
    const ARGUMENT_3: i32 = 8;
    const ARGUMENT_4: i32 = 0xf;
    const ARGUMENT_5: i32 = 8;
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00b4_6390,
        crate::archives::unplaced_b_g3::deflate_init2(
            e, stream, level, ARGUMENT_3, ARGUMENT_4, ARGUMENT_5, 0i32, version, size
        )
    )
}

// Typed from 00b46880
pub fn update_header_checksum(e: &mut Engine, stream: u32) -> i32 {
    const STREAM_STATE: u32 = 0x1c;
    const STREAM_ALLOCATE: u32 = 0x20;
    const STREAM_FREE: u32 = 0x24;
    const VALUE: i32 = -2;
    const STREAM_TOTAL_OUT: u32 = 0x14;
    const STREAM_TOTAL_IN: u32 = 8;
    const STREAM_MESSAGE: u32 = 0x18;
    const STREAM_DATA_TYPE: u32 = 0x2c;
    const VALUE_2: u32 = 2;
    const DS_PENDING: u32 = 0x14;
    const DS_PENDING_BUFFER: u32 = 8;
    const DS_PENDING_OUT: u32 = 0x10;
    const DS_WRAP: u32 = 0x18;
    const STATUS_INIT: u32 = 0x2a;
    const STATUS_BUSY: u32 = 0x71;
    const DS_STATUS: u32 = 4;
    const LIMIT: u32 = 2;
    const STREAM_ADLER: u32 = 0x30;
    const DS_LAST_FLUSH: u32 = 0x20;
    if (((stream == 0) || (e.mem.u32(stream + STREAM_STATE) == 0))
        || (e.mem.u32(stream + STREAM_ALLOCATE) == 0))
        || (e.mem.u32(stream + STREAM_FREE) == 0)
    {
        return VALUE;
    }
    e.mem.set_u32(stream + STREAM_TOTAL_OUT, 0);
    e.mem.set_u32(stream + STREAM_TOTAL_IN, 0);
    e.mem.set_u32(stream + STREAM_MESSAGE, 0);
    e.mem.set_u32(stream + STREAM_DATA_TYPE, VALUE_2);
    let state = e.mem.u32(stream + STREAM_STATE);
    e.mem.set_u32(state + DS_PENDING, 0);
    let buffer = e.mem.u32(state + DS_PENDING_BUFFER);
    e.mem.set_u32(state + DS_PENDING_OUT, buffer);
    if (i32::from_ne_bytes(e.mem.u32(state + DS_WRAP).to_ne_bytes())) < 0 {
        let wrap = e.mem.u32(state + DS_WRAP).wrapping_neg();
        e.mem.set_u32(state + DS_WRAP, wrap);
    }
    let status = if e.mem.u32(state + DS_WRAP) != 0 {
        STATUS_INIT
    } else {
        STATUS_BUSY
    };
    e.mem.set_u32(state + DS_STATUS, status);
    let start = if e.mem.u32(state + DS_WRAP) == LIMIT {
        engine_core::typed_call!(
            crate::archives::FAMILY,
            0x00b4_a070,
            crate::archives::unplaced_b_g3::crc32(e, 0u32, 0u32, 0u32)
        )
    } else {
        engine_core::typed_call!(
            crate::archives::FAMILY,
            0x00b4_9e20,
            crate::archives::unplaced_b_g3::adler32(e, 0u32, 0u32, 0u32)
        )
    };
    e.mem.set_u32(stream + STREAM_ADLER, start);
    e.mem.set_u32(state + DS_LAST_FLUSH, 0);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00b4_aad0,
        crate::dispatch::runtime_objects::install_table_and_call(e, crate::word_as(state))
    );
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00b4_76f0,
        crate::archives::unplaced_b_g3::lm_init(e, state)
    );
    0
}

// Typed from 00b4de80
pub fn query_5(e: &mut Engine, destination: u32, size: u32, source: u32, length: u32) -> i32 {
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00b4_ddb0,
        crate::archives::unplaced_b_g3::compress2(e, destination, size, source, length, -1i32)
    )
}

// Typed from 00ba86f0
pub fn create_clone_query_ni_allocate(e: &mut Engine, this: Ptr, process: u32) -> u32 {
    const OBJECT_SIZE: u32 = 0x104;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(OBJECT_SIZE))
    );
    let clone = if block != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00ba_8630,
            crate::dispatch::lifecycle::ni_rtti_construct(e, crate::word_as(Ptr::<()>::new(block)))
        )
        .addr()
    } else {
        0u32
    };
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_65d0,
        crate::shader::lighting_slots::copy_and_apply(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(process)
        )
    );
    clone
}

// Typed from 00bc38c0
pub fn volumetric_fog_shader_property_query_ni_allocate(e: &mut Engine) -> u32 {
    const FOG_SIZE: u32 = 0x70;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(FOG_SIZE))
    );
    if block == 0 {
        return 0;
    }
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00bc_37b0,
        crate::dispatch::runtime_objects::volumetric_fog_shader_property_construct(
            e,
            crate::word_as(Ptr::<()>::new(block))
        )
    ))
    .ptr::<()>()
    .addr()
}

// Typed from 00bc3d80
pub fn hair_shader_property_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const HAIR_SIZE: u32 = 0x180;
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bc_39f0,
        crate::shader::unplaced_b_014::hair_shader_property_destroy(e, this)
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(HAIR_SIZE))
        );
    }
    this
}

// Typed from 00c64d10
pub fn attach_point_pair_ctor(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) -> Ptr {
    const FIXED_STRING_EMPTY: u32 = 0x0109_b220;
    const FIELD_4: u32 = 4;
    let empty = e.mem.u32(FIXED_STRING_EMPTY);
    e.mem.set_u32(this.addr(), empty);
    let empty = e.mem.u32(FIXED_STRING_EMPTY);
    e.mem.set_u32(this.addr() + FIELD_4, empty);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c6_4da0,
        crate::dispatch::forward::attach_point_pair_set_first(
            e,
            crate::word_as(this),
            crate::word_as(first)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c6_4dc0,
        crate::dispatch::forward::attach_point_pair_set_second(
            e,
            crate::word_as(this),
            crate::word_as(second)
        )
    );
    this
}

// Typed from 00c64de0
pub fn bs_attach_points_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    const ATTACH_POINTS_STRING: u32 = 0x0120_43ec;
    const ATTACH_POINTS_VTABLE: u32 = 0x010c_396c;
    const ATTACH_POINTS_ARRAY: u32 = 0xc;
    const ARRAY_VTABLE: u32 = 0x010c_3960;
    let name = e.mem.u32(ATTACH_POINTS_STRING);
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b440,
        crate::nimain::extra_data::construct_with_name(e, this, crate::word_as(name))
    );
    e.mem.set_u32(this.addr(), ATTACH_POINTS_VTABLE);
    let array = this.addr() + ATTACH_POINTS_ARRAY;
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00c6_5760, crate::dispatch::methods::attach_point_array_ctor(e, crate::word_as(Ptr::<()>::new(array)), crate::word_as(0u16), crate::word_as(1u16)); words Ptr::<()>::new(array), 0u16, 1u16);
    e.mem.set_u32(array, ARRAY_VTABLE);
    this
}

// Typed from 00c652c0
pub fn bs_attach_points_create_object(e: &mut Engine) -> Ptr {
    const ARGUMENT: u32 = 0x1c;
    const CREATE_OBJECT_RECORD: u32 = 0x011f_49e0;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    let object = if block != 0 {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00c6_4de0,
            crate::dispatch::operations::bs_attach_points_ctor(
                e,
                crate::word_as(Ptr::<()>::new(block))
            )
        ))
        .ptr::<()>()
        .addr()
    } else {
        0u32
    };
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(object), crate::word_as(CREATE_OBJECT_RECORD)); registers object, CREATE_OBJECT_RECORD);
    Ptr::<()>::new(object)
}

// Typed from 00c65650
pub fn bs_attach_points_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const ARGUMENT: u32 = 0x1c;
    engine_core::typed_call!(
        super::FAMILY,
        0x00c6_4e70,
        super::unplaced_b_g4_b::bs_attach_points_dtor(e, this)
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00cbc5e0
pub fn bhk_liquid_action_create(e: &mut Engine) -> Ptr {
    const ARGUMENT: u32 = 0x40;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    if block != 0 {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00cb_c550,
            crate::dispatch::runtime_objects::bhk_liquid_action_ctor(
                e,
                crate::word_as(Ptr::<()>::new(block))
            )
        ))
        .ptr::<()>()
    } else {
        Ptr::<()>::new(0)
    }
}

// Typed from 00d2c840
pub fn destruct_6(e: &mut Engine, block: Ptr, argument: u32) {
    const VTABLE: u32 = 0x010c_e740;
    if block.addr() != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00d2_c7e0,
            crate::dispatch::lifecycle::hkp_action_construct(
                e,
                crate::word_as(block),
                crate::word_as(argument)
            )
        );
        e.mem.set_u32(block.addr(), VTABLE);
    }
}

// Typed from 00d5a4c0
pub fn invoke(e: &mut Engine, this: Ptr, allocator: Ptr, index: u32, source: Ptr, count: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d5_a410,
        crate::havok::unplaced_b_g5::splice_vector_array(
            e,
            crate::word_as(this),
            crate::word_as(allocator),
            crate::word_as(index),
            crate::word_as(0u32),
            crate::word_as(source),
            crate::word_as(count)
        )
    );
}

// Typed from 00ec3466
pub fn fac_node_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00ec_3451,
        crate::dispatch::components::fac_node_dtor(e, crate::word_as(this))
    );
    if ((flags.to_le_bytes()[0]) & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00ec3599
pub fn facet_register(e: &mut Engine, facet: u32) {
    const FACET_LIST: u32 = 0x0126_fb94;
    const ARGUMENT: u32 = 0x00ec_3564;
    const ARGUMENT_2: u32 = 8;
    const FIELD_4: u32 = 4;
    if e.mem.u32(FACET_LIST) == 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_3437,
            crate::dispatch::methods::at_module_exit(e, crate::word_as(ARGUMENT))
        );
    }
    let node = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_2))
    )
    .addr();
    if node != 0 {
        let head = e.mem.u32(FACET_LIST);
        e.mem.set_u32(node, head);
        e.mem.set_u32(node + FIELD_4, facet);
    }
    e.mem.set_u32(FACET_LIST, node);
}

// Typed from 00ec3b35
pub fn destruct_7(e: &mut Engine) {
    engine_core::typed_call!(
        super::FAMILY,
        0x00ec_3b4f,
        super::unplaced_b_g4_c::fn_00ec3b4f(e)
    );
}

// Typed from 00ec3d69
pub fn catch_guard_handler(
    e: &mut Engine,
    record: Ptr,
    guard: Ptr,
    context: Ptr,
    _unused_3: u32,
) -> u32 {
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    let node = guard.addr();
    let cookie = e.mem.u32(node + FIELD_8) ^ node;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00ec_408c,
        crate::dispatch::methods::security_check_cookie(e, crate::word_as(cookie))
    );
    let frame = e.mem.u32(node + FIELD_10);
    let info = e.mem.u32(node + FIELD_C);
    let level = e.mem.u32(node + FIELD_14);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_eeb8,
        crate::crt::cxxframe::internal_cxx_frame_handler(
            e,
            crate::word_as(record),
            crate::word_as(frame),
            crate::word_as(context),
            0u32,
            crate::word_as(info),
            crate::word_as(level),
            crate::word_as(node),
            0u32
        )
    )
}

// Typed from 00ec8244
pub fn mbscmp(e: &mut Engine, first: Ptr, second: Ptr) -> i32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_811d,
        crate::crt::unplaced_b_g5::mbscmp_l(
            e,
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(0u32)
        )
    )
}

// Typed from 00ec858a
pub fn mbsicmp(e: &mut Engine, first: Ptr, second: Ptr) -> i32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_8364,
        crate::crt::unplaced_b_g5::mbsicmp_l(
            e,
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(0u32)
        )
    )
}

// Typed from 00ee63a9
pub fn mbsnbicoll(e: &mut Engine, first: Ptr, second: Ptr, count: u32) -> i32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ee_62bb,
        crate::crt::unplaced_b_g5::mbsnbicoll_l(
            e,
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(count),
            crate::word_as(0u32)
        )
    )
}

// Typed from 00ee6d2c
pub fn mbschr(e: &mut Engine, string: Ptr, character: u32) -> Ptr {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ee_6c70,
        crate::crt::unplaced_b_g5::mbschr_l(
            e,
            crate::word_as(string),
            crate::word_as(character),
            crate::word_as(0u32)
        )
    )
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_1a60, invoke_check(Ptr, u32, u32, u32, u8)),
        entry!(0x0080_27d0, construct(Ptr) -> Ptr),
        entry!(0x0080_29c0, test_offset(Ptr, u32, u32) -> bool),
        entry!(0x0080_2a90, initialize_globals()),
        entry!(0x0084_4ff0, bs_scrap_array_destruct(Ptr)),
        entry!(0x0084_fd70, destruct(Ptr, u32) -> Ptr),
        entry!(0x0086_4130, destruct_2(Ptr, u32) -> Ptr),
        entry!(0x0086_4240, set_at_grow_query_array_set_at(Ptr, u32, Ptr) -> u32),
        entry!(0x009f_9a30, clear(Ptr)),
        entry!(0x009f_9a50, query_interface_id(Ptr) -> u32),
        entry!(0x009f_9c20, co_task_mem_free_update_co_task_mem_free(Ptr)),
        entry!(0x009f_9c60, destruct_3(Ptr)),
        entry!(0x009f_9c70, construct_2(Ptr) -> Ptr),
        entry!(0x009f_9cb0, co_task_mem_free_invoke_co_task_mem_free(Ptr)),
        entry!(0x009f_9d10, query(Ptr, Ptr) -> Ptr),
        entry!(0x009f_9d30, query_2(Ptr, Ptr) -> Ptr),
        entry!(0x009f_9d90, e_pointer_get_e_pointer(Ptr, u32, Ptr) -> u32),
        entry!(0x009f_9db0, c_async_reader_get_u32(Ptr, Ptr) -> u32),
        entry!(0x009f_9df0, e_pointer_update_e_pointer(Ptr, Ptr) -> u32),
        entry!(0x009f_a040, c_enum_pins_query_interlocked_increment(Ptr) -> u32),
        entry!(0x009f_a060, interlocked_decrement_query_interlocked_decrement(Ptr) -> u32),
        entry!(0x009f_a090, c_enum_pins_query_argument(Ptr) -> u32),
        entry!(0x009f_a0d0, c_enum_pins_get_u32(Ptr) -> u32),
        entry!(0x009f_a180, c_enum_media_types_query_interlocked_increment(Ptr) -> u32),
        entry!(0x009f_a1a0, interlocked_decrement_query_interlocked_decrement_2(Ptr) -> u32),
        entry!(0x009f_a1d0, c_enum_media_types_get_u32(Ptr) -> u32),
        entry!(0x009f_a1f0, destruct_4(Ptr)),
        entry!(0x009f_a330, query_argument(Ptr, Ptr) -> u32),
        entry!(0x009f_a380, get_u32(Ptr) -> u32),
        entry!(0x009f_a3c0, e_pointer_get_e_pointer_2(Ptr, Ptr) -> u32),
        entry!(0x009f_a480, e_pointer_get_e_pointer_3(Ptr, Ptr) -> u32),
        entry!(0x009f_a560, c_media_sample_destruct(Ptr)),
        entry!(0x009f_a5d0, c_media_sample_query_interlocked_increment(Ptr) -> u32),
        entry!(0x009f_a650, c_media_sample_get_u32(Ptr, Ptr) -> u32),
        entry!(0x009f_a670, c_media_sample_get_u32_2(Ptr) -> u32),
        entry!(0x009f_a6f0, c_media_sample_get_u32_3(Ptr, Ptr, Ptr) -> u32),
        entry!(0x009f_a760, c_media_sample_get_u32_4(Ptr, Ptr, Ptr) -> u32),
        entry!(0x009f_a7a0, c_media_sample_get_u32_5(Ptr, Ptr, Ptr) -> u32),
        entry!(0x009f_a7e0, c_media_sample_get_u32_6(Ptr) -> u32),
        entry!(0x009f_a820, c_media_sample_get_u32_7(Ptr) -> u32),
        entry!(0x009f_a860, c_media_sample_get_u32_8(Ptr) -> u32),
        entry!(0x009f_a8a0, c_media_sample_get_u32_9(Ptr) -> u32),
        entry!(0x009f_a8b0, c_media_sample_get_u32_10(Ptr, i32) -> u32),
        entry!(0x009f_a910, c_media_sample_update_argument(Ptr, Ptr) -> u32),
        entry!(0x009f_abb0, c_mem_allocator_destruct(Ptr)),
        entry!(0x009f_ae70, release_semaphore_update_release_semaphore(Ptr)),
        entry!(0x009f_b020, vfw_e_sizenotset_get_u32(Ptr) -> u32),
        entry!(0x009f_b1c0, c_mem_allocator_destruct_2(Ptr)),
        entry!(0x009f_b550, destruct_5(Ptr)),
        entry!(0x009f_bb30, c_enum_pins_destruct(Ptr, u32) -> Ptr),
        entry!(0x009f_bc50, c_enum_pins_get_u32_2(Ptr, u32) -> u32),
        entry!(0x009f_bca0, c_enum_media_types_destruct(Ptr, u32) -> Ptr),
        entry!(0x009f_c450, query_wide_string_duplicate(Ptr, Ptr) -> u32),
        entry!(0x009f_c460, c_media_sample_destruct_2(Ptr, u32) -> Ptr),
        entry!(0x009f_c580, c_mem_allocator_destruct_3(Ptr, u32) -> Ptr),
        entry!(0x009f_cb50, c_media_sample_construct(Ptr, u32, Ptr, u32, u32, u32) -> Ptr),
        entry!(0x009f_cc20, c_mem_allocator_construct(Ptr, Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x009f_cee0, construct_3(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x009f_cf10, e_pointer_update_e_pointer_2(Ptr, Ptr, Ptr) -> u32),
        entry!(0x009f_cf60, interlocked_increment_query_interlocked_increment(Ptr) -> u32),
        entry!(0x009f_cf80, interlocked_decrement_update_interlocked_decrement(Ptr) -> u32),
        entry!(0x009f_d120, construct_4(Ptr, u32) -> Ptr),
        entry!(0x009f_d1a0, get_u32_2(Ptr) -> u32),
        entry!(0x009f_d390, query_3(Ptr) -> u32),
        entry!(0x009f_d3a0, get_u32_3(Ptr, u32) -> u32),
        entry!(0x009f_d3c0, c_async_output_pin_destruct(Ptr)),
        entry!(0x009f_d3f0, get_u32_4(Ptr, Ptr, Ptr) -> u32),
        entry!(0x009f_d410, get_u32_5(Ptr) -> u32),
        entry!(0x009f_d430, get_u32_6(Ptr) -> u32),
        entry!(0x009f_d450, clear_2(Ptr, Ptr) -> u32),
        entry!(0x009f_d460, query_return_zero(Ptr, u32) -> u32),
        entry!(0x009f_d480, clear_3(Ptr) -> u32),
        entry!(0x009f_d490, e_pointer_update_e_pointer_3(Ptr, Ptr, Ptr) -> u32),
        entry!(0x009f_d4e0, e_invalidarg_query_e_invalidarg(Ptr, i32, Ptr) -> u32),
        entry!(0x009f_db60, query_argument_2(Ptr, u32, u32, u32, u32) -> u32),
        entry!(0x009f_db90, query_argument_3(Ptr, Ptr, Ptr) -> u32),
        entry!(0x009f_dbb0, query_argument_4(Ptr) -> u32),
        entry!(0x009f_dbd0, query_argument_5(Ptr) -> u32),
        entry!(0x009f_dbf0, get_u32_7(Ptr, u32, u32) -> u32),
        entry!(0x009f_dc10, c_async_reader_destruct(Ptr)),
        entry!(0x009f_dcb0, get_slot(Ptr, u32) -> Ptr),
        entry!(0x009f_dce0, query_argument_6(Ptr, Ptr, Ptr) -> u32),
        entry!(0x009f_dcf0, c_async_output_pin_query_argument(Ptr, Ptr, Ptr) -> u32),
        entry!(0x009f_dd00, c_async_output_pin_query_argument_2(Ptr) -> u32),
        entry!(0x009f_dd10, query_argument_7(Ptr) -> u32),
        entry!(0x009f_dd20, c_async_output_pin_query_argument_3(Ptr) -> u32),
        entry!(0x009f_dd30, c_async_output_pin_query_argument_4(Ptr) -> u32),
        entry!(0x009f_dd40, query_argument_8(Ptr) -> u32),
        entry!(0x009f_dd60, c_async_output_pin_query_argument_5(Ptr) -> u32),
        entry!(0x009f_dd70, c_async_output_pin_construct(Ptr, u32, Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x009f_ddd0, c_async_output_pin_destruct_2(Ptr, u32) -> Ptr),
        entry!(0x009f_ddf0, c_async_reader_construct(Ptr, Ptr, Ptr, Ptr, u32) -> Ptr),
        entry!(0x009f_deb0, c_async_reader_destruct_2(Ptr, u32) -> Ptr),
        entry!(0x009f_e0c0, update_set_event(Ptr) -> u32),
        entry!(0x009f_e1d0, construct_5(Ptr, Ptr) -> Ptr),
        entry!(0x009f_e3f0, set_event_query_set_event(Ptr, Ptr) -> u32),
        entry!(0x009f_e560, create_thread_query(Ptr) -> u32),
        entry!(0x00a2_37f0, test_keyboard_device(Ptr, Ptr) -> bool),
        entry!(0x00a2_5880, initialize_globals_2()),
        entry!(0x00a2_5920, initialize_globals_3() -> u32),
        entry!(0x00a2_6220, query_4(u32) -> u32),
        entry!(0x00a5_b660, memory_manager_initialize_globals()),
        entry!(0x00a9_82d0, ni_persistent_src_texture_renderer_data_query_argument() -> u32),
        entry!(
            0x00aa_1010,
            ni_global_constant_entry_construct(Ptr, u32, Ptr)
        ),
        entry!(0x00af_e7b0, resolve_archive_name_with_all_flags(u32, u32) -> u32),
        entry!(0x00b4_3fe0, initialize_inflate_stream(u32, u32, u32) -> i32),
        entry!(0x00b4_5e30, update_data_checksum(u32, u32, u32) -> i32),
        entry!(0x00b4_6360, query_argument_3_2(u32, i32, u32, i32) -> i32),
        entry!(0x00b4_6880, update_header_checksum(u32) -> i32),
        entry!(0x00b4_de80, query_5(u32, u32, u32, u32) -> i32),
        entry!(0x00ba_86f0, create_clone_query_ni_allocate(Ptr, u32) -> u32),
        entry!(0x00bc_38c0, volumetric_fog_shader_property_query_ni_allocate() -> u32),
        entry!(0x00bc_3d80, hair_shader_property_destruct(Ptr, u32) -> Ptr),
        entry!(0x00c6_4d10, attach_point_pair_ctor(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00c6_4de0, bs_attach_points_ctor(Ptr) -> Ptr),
        entry!(0x00c6_52c0, bs_attach_points_create_object() -> Ptr),
        entry!(0x00c6_5650, bs_attach_points_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x00cb_c5e0, bhk_liquid_action_create() -> Ptr),
        entry!(0x00d2_c840, destruct_6(Ptr, u32)),
        entry!(0x00d5_a4c0, invoke(Ptr, Ptr, u32, Ptr, u32)),
        entry!(0x00ec_3466, fac_node_scalar_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x00ec_3599, facet_register(u32)),
        entry!(0x00ec_3b35, destruct_7()),
        entry!(0x00ec_3d69, catch_guard_handler(Ptr, Ptr, Ptr, u32) -> u32),
        entry!(0x00ec_8244, mbscmp(Ptr, Ptr) -> i32),
        entry!(0x00ec_858a, mbsicmp(Ptr, Ptr) -> i32),
        entry!(0x00ee_63a9, mbsnbicoll(Ptr, Ptr, u32) -> i32),
        entry!(0x00ee_6d2c, mbschr(Ptr, u32) -> Ptr),
    ]
}
