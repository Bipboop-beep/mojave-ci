// The functions at 00b43db0 to 00b4dea0 are an altered version of zlib 1.2.1, Copyright (C)
// 1995-2003 Jean-loup Gailly and Mark Adler, zlib licence: see ../../LICENSE-zlib.
//! Field tests, component operations, and calls through object slots.

use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

// Typed from 00800700
pub fn initialize_offset(e: &mut Engine, this: Ptr) {
    const FIELD_2B4: u32 = 0x2b4;
    const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
    const FIELD_2B8: u32 = 0x2b8;
    const FIELD_2BC: u32 = 0x2bc;
    let at = this.addr();
    if e.mem.u8(at + FIELD_2B4) == 0 {
        e.mem.set_u8(at + FIELD_2B4, 1);
        let minus_one = e.mem.u32(MINUS_ONE_FLOAT);
        e.mem
            .set_u32(at + FIELD_2B8, engine_core::x87::x87_quiet_bits(minus_one));
        e.mem.set_u32(at + FIELD_2BC, 0.0f32.to_bits());
    }
}

// Typed from 008009d0
pub fn set_offset(e: &mut Engine, this: Ptr) {
    const FIELD_2B4: u32 = 0x2b4;
    const FIELD_2B5: u32 = 0x2b5;
    if (e.mem.u8(this.addr() + FIELD_2B4)) != 0 {
        e.mem.set_u8(this.addr() + FIELD_2B5, 1);
    }
}

// Typed from 00802220
pub fn set_body_part_enabled_invoke_set_body_part_enabled(
    e: &mut Engine,
    _this: Ptr,
    instance: u32,
    part: u32,
    enabled: u8,
) {
    const MASK: u32 = 0xffff;
    const STRIDE: u32 = 0x3e8;
    let enabled = u32::from(enabled);
    e.call(0x005e_4810, &args![instance, part & MASK, enabled]);
    e.call(
        0x005e_4810,
        &args![instance, part.wrapping_mul(STRIDE), enabled],
    );
}

// Typed from 00802260
pub fn invoke_biped_entry(e: &mut Engine, _this: Ptr, actor: u32, slot: u32, visible: u8) {
    const SLOT: u32 = 0x1e8;
    const FIELD_8: u32 = 8;
    let biped = e.vcall(actor, SLOT, &args![]).u32();
    if biped == 0 {
        return;
    }
    let entry = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_f220,
        crate::cell_refs::model_requests::biped_slot(e, Ptr::new(biped), slot)
    )
    .addr();
    let object = e.mem.u32(entry + FIELD_8);
    if object != 0 {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(object), crate::word_as(u32::from(visible == 0))); words object, u32::from(visible == 0));
    }
}

// Typed from 008041c0
pub fn update_form_type(e: &mut Engine, this: Ptr, form: u32) {
    const FIELD_3C: u32 = 0x3c;
    const LIMIT: u32 = 0x18;
    const LIMIT_2: u32 = 0x1a;
    const ARGUMENT: u32 = 0x100;
    let t = this.addr();
    e.mem.set_u32(t + FIELD_3C, form);
    if e.mem.u32(t + FIELD_3C) == 0 {
        return;
    }
    let stored = e.mem.u32(t + FIELD_3C);
    if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(stored)); registers stored).u32() != LIMIT {
        let stored = e.mem.u32(t + FIELD_3C);
        if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(stored)); registers stored).u32() != LIMIT_2 {
            return;
        }
    }
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_3e80,
        crate::magic::active_effect_lifetime::set_flags(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT)
        )
    );
}

// Typed from 0083da30
pub fn object_get(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let text = e.mem.u32(this.addr());
    let offset = if text != 0 { index } else { 0u32 };
    offset.wrapping_add(text)
}

// Typed from 0083de40
pub fn test_callee(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_28: u32 = 0x28;
    (engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_48e0,
        crate::magic::methods::effectitem_query_offset(e, crate::word_as(this.addr() + FIELD_28))
    )) != 0
}

// Typed from 0083de60
pub fn get_limit(e: &mut Engine, this: Ptr) -> bool {
    const LIMIT: u32 = 0xfd;
    const LIMIT_2: u32 = 0x118;
    ((engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, this)
    )) == LIMIT)
        || ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, this)
        )) == LIMIT_2)
}

// Typed from 0083dea0
pub fn query_callee(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_34: u32 = 0x34;
    let value = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_48e0,
        crate::magic::methods::effectitem_query_offset(e, crate::word_as(this.addr() + FIELD_34))
    );
    u32::from(value != 0)
}

// Typed from 00844c90
pub fn update_should_shrink(e: &mut Engine, this: Ptr, index: u32, shrink: u8) {
    const SLOT: u32 = 4;
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 8;
    const FIELD_8: u32 = 8;
    const STEP: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let at = this.addr();
    if (shrink != 0)
        && engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006f_3170,
            crate::pathing::search::smoother_array_should_shrink(e, crate::word_as(at))
        )
    {
        let capacity = engine_core::typed_call!(
            crate::misc_arrays::FAMILY,
            0x0086_9600,
            crate::misc_arrays::arrays::fn_00869600(e, crate::word_as(at))
        );
        let buffer = e.vcall(at, SLOT, &args![capacity]).u32();
        let old = e.mem.u32(at + FIELD_4);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0069_2480,
            crate::pathing::arrays::move_2480(
                e,
                crate::word_as(at),
                crate::word_as(buffer),
                crate::word_as(old),
                crate::word_as(index)
            )
        );
        let element = e
            .mem
            .u32(at + FIELD_4)
            .wrapping_add(index.wrapping_mul(STRIDE));
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_ba80,
            crate::interface::fields::recipemenu_empty_callback(
                e,
                crate::word_as(at),
                crate::word_as(element),
                1u32
            )
        );
        let count = e.mem.u32(at + FIELD_8).wrapping_sub(1);
        let source = e
            .mem
            .u32(at + FIELD_4)
            .wrapping_add(index.wrapping_mul(STRIDE))
            .wrapping_add(STEP);
        let destination = buffer.wrapping_add(index.wrapping_mul(STRIDE));
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0069_2480,
            crate::pathing::arrays::move_2480(
                e,
                crate::word_as(at),
                crate::word_as(destination),
                crate::word_as(source),
                crate::word_as(count)
            )
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_8500,
            crate::pathing::search::free_data(e, crate::word_as(at))
        );
        e.mem.set_u32(at + FIELD_4, buffer);
        e.mem.set_u32(at + FIELD_C, capacity);
    } else {
        let element = e
            .mem
            .u32(at + FIELD_4)
            .wrapping_add(index.wrapping_mul(STRIDE));
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_ba80,
            crate::interface::fields::recipemenu_empty_callback(
                e,
                crate::word_as(at),
                crate::word_as(element),
                1u32
            )
        );
        let count = e.mem.u32(at + FIELD_8).wrapping_sub(index).wrapping_sub(1);
        let source = e
            .mem
            .u32(at + FIELD_4)
            .wrapping_add(index.wrapping_mul(STRIDE))
            .wrapping_add(STEP);
        let destination = e
            .mem
            .u32(at + FIELD_4)
            .wrapping_add(index.wrapping_mul(STRIDE));
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0069_2480,
            crate::pathing::arrays::move_2480(
                e,
                crate::word_as(at),
                crate::word_as(destination),
                crate::word_as(source),
                crate::word_as(count)
            )
        );
    }
    let count = e.mem.u32(at + FIELD_8).wrapping_sub(1);
    e.mem.set_u32(at + FIELD_8, count);
}

// Typed from 00844fc0
pub fn query_step(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    const STEP: u32 = 3;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(count.wrapping_shl(STEP)))
    )
    .addr()
}

// Typed from 0084b630
pub fn query_free_sized(e: &mut Engine, _this: Ptr, block: u32, count: u32) -> u32 {
    const SHIFT: u32 = 2;
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f5d0,
        crate::extra_data::arrays::reallocate(
            e,
            crate::word_as(block),
            crate::word_as(count << SHIFT)
        )
    )
}

// Typed from 0084fd30
pub fn initialize_globals(e: &mut Engine) {
    const SAVE_LOAD_OBJECT: u32 = 0x011d_e134;
    let object = e.mem.u32(SAVE_LOAD_OBJECT);
    if object != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0084_fd70,
            crate::dispatch::operations::destruct(e, crate::word_as(object), 1u32)
        );
    }
    e.mem.set_u32(SAVE_LOAD_OBJECT, 0);
}

// Typed from 0084fec0
pub fn invoke_string_copy(e: &mut Engine, _this: Ptr, name: u32, out: u32) {
    const PATH_SIZE: u32 = 0x104;
    const LIMIT: u32 = 4;
    const STEP: u32 = 4;
    const SAVE_EXTENSION: u32 = 0x0107_6e74;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(out),
            crate::word_as(PATH_SIZE),
            crate::word_as(name)
        )
    );
    let length = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(out))
    );
    if length >= LIMIT {
        let tail = out.wrapping_add(length).wrapping_sub(STEP);
        if e.call(0x0040_4dc0, &args![tail, SAVE_EXTENSION]).u32() == 0 {
            return;
        }
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d50,
        crate::crt::game_wrappers::strcat_s(
            e,
            crate::word_as(out),
            crate::word_as(PATH_SIZE),
            crate::word_as(SAVE_EXTENSION)
        )
    );
}

// Typed from 00852700
pub fn get_offset(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_4: u32 = 4;
    const MASK: u32 = 0x20;
    const MASK_2: u32 = 0x80;
    let flags = e.mem.u32(this.addr() + FIELD_4);
    ((flags & MASK) != 0) || ((flags & MASK_2) != 0)
}

// Typed from 008527d0
pub fn initialize_globals_2(e: &mut Engine) {
    const SLOT: u32 = 0xc;
    const TEXT: u32 = 0x0107_fabc;
    const SAVE_LOAD_GLOBAL: u32 = 0x011d_e134;
    const FIELD_1C: u32 = 0x1c;
    let object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00af_2e50,
        crate::crt::platform::save_data_utility(e)
    )
    .addr();
    let answer = e.vcall(object, SLOT, &args![TEXT, 0u32, 0u32]).u32();
    let save_load = e.mem.u32(SAVE_LOAD_GLOBAL);
    e.mem.set_u8(save_load + FIELD_1C, u8::from(answer > 0));
}

// Typed from 00867090
pub fn initialize_globals_held_object(e: &mut Engine) {
    const HELD_OBJECT: u32 = 0x0126_fac4;
    const SLOT: u32 = 0;
    let object = e.mem.u32(HELD_OBJECT);
    if object != 0 {
        e.vcall(object, SLOT, &args![1u32]);
    }
    e.mem.set_u32(HELD_OBJECT, 0);
}

// Typed from 008a8170
pub fn query_extra_list(e: &mut Engine, this: Ptr) -> u8 {
    const SLOT: u32 = 0x22c;
    const ARGUMENT: u32 = 0x5f;
    if !e.vcall(this.addr(), SLOT, &args![0u32]).bool() {
        return 0;
    }
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(this))
    );
    let extra = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0041_0220, crate::dispatch::extra::get_extra_data(e, crate::word_as(list), crate::word_as(ARGUMENT)); words list, ARGUMENT).addr();
    if extra != 0 {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x008a_81c0,
            crate::save::load_form_buffer::get_version(e, crate::word_as(extra))
        )
    } else {
        0
    }
}

// Typed from 0097e490
pub fn get_offset_2(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    let at = this.addr();
    u32::from(e.mem.u32(at + FIELD_8) >= e.mem.u32(at + FIELD_4))
}

// Typed from 009d9f20
pub fn address_of_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_D4: u32 = 0xd4;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_D4))
    )
}

// Typed from 009fce80
pub fn interlocked_decrement_destruct(e: &mut Engine) {
    const OBJECT_COUNT: u32 = 0x011f_3298;
    const OBJECT_COUNT_MODULE: u32 = 0x011f_3294;
    let count = e.call(0x00fd_f1c4, &args![OBJECT_COUNT]).u32();
    if count == 0 {
        let module = e.mem.u32(OBJECT_COUNT_MODULE);
        if module != 0 {
            e.call(0x00fd_f0a8, &args![module]);
            e.mem.set_u32(OBJECT_COUNT_MODULE, 0u32);
        }
    }
}

// Typed from 009fceb0
pub fn e_pointer_get_e_pointer(e: &mut Engine, interface: Ptr, out: Ptr) -> u32 {
    const E_POINTER: u32 = 0x8000_4003;
    const SLOT: u32 = 4;
    if out.is_null() {
        return E_POINTER;
    }
    e.mem.set_u32(out.addr(), interface.addr());
    e.vcall(interface.addr(), SLOT, &args![]);
    0
}

// Typed from 009fcfe0
pub fn close_handle_destruct(e: &mut Engine, this: Ptr) {
    let handle = e.mem.u32(this.addr());
    if handle != 0 {
        e.call(0x00fd_f07c, &args![handle]);
    }
}

// Typed from 009fd0a0
pub fn e_pointer_update_co_task_mem_alloc(e: &mut Engine, text: Ptr, out: Ptr) -> u32 {
    const RECORD: u32 = 0x8000_4003;
    const STRIDE: u32 = 2;
    const STEP: u32 = 2;
    const RECORD_2: u32 = 0x8007_000e;
    if out.addr() == 0 {
        return RECORD;
    }
    let length = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_d080,
        crate::dispatch::unplaced_b_g1::directshow::wide_string_len(e, text)
    );
    let bytes = length.wrapping_mul(STRIDE).wrapping_add(STEP);
    let block = e.call(0x00fd_f460, &args![bytes]).u32();
    e.mem.set_u32(out.addr(), block);
    if block == 0 {
        return RECORD_2;
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(
            e,
            crate::word_as(block),
            crate::word_as(text),
            crate::word_as(bytes)
        )
    );
    0
}

// Typed from 009fd180
pub fn get_step(e: &mut Engine, position: Ptr) -> u32 {
    const STEP: u32 = 4;
    const STEP_2: u32 = 8;
    let node = e.mem.u32(position.addr());
    if node == 0 {
        return 0;
    }
    let next = e.mem.u32(node.wrapping_add(STEP));
    e.mem.set_u32(position.addr(), next);
    e.mem.u32(node.wrapping_add(STEP_2))
}

// Typed from 00a11ee0
pub fn bs_simple_array_update_array_resize(e: &mut Engine, this: Ptr) -> u32 {
    grow_array(e, this, |e, this, grown, size| {
        typed_call!(
            super::FAMILY,
            0x00a0_d0c0,
            super::menu_arrays::resize_traits(e, this, grown, size)
        );
    })
}

pub(super) fn grow_array(
    e: &mut Engine,
    this: Ptr,
    resize_storage: fn(&mut Engine, Ptr, u32, u32),
) -> u32 {
    const I_SIZE: u32 = 8;
    const I_RESERVED_SIZE: u32 = 0xc;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 4;
    const P_BUFFER: u32 = 4;
    const VALUE: u32 = 4;
    const LIMIT: u32 = 0x400;
    const STEP: u32 = 0x400;
    if e.mem.u32(this.byte_add(I_SIZE).addr()) == e.mem.u32(this.byte_add(I_RESERVED_SIZE).addr()) {
        let reserved = e.mem.u32(this.byte_add(I_RESERVED_SIZE).addr());
        if reserved == 0 {
            let buffer = e.vcall(this.addr(), SLOT, &args![ARGUMENT]).u32();
            e.mem.set_u32(this.byte_add(P_BUFFER).addr(), buffer);
            e.mem.set_u32(this.byte_add(I_RESERVED_SIZE).addr(), VALUE);
        } else {
            let grown = if reserved > LIMIT {
                reserved.wrapping_add(STEP)
            } else {
                reserved << 1
            };
            let size = e.mem.u32(this.byte_add(I_SIZE).addr());
            resize_storage(e, this, grown, size);
            e.mem.set_u32(this.byte_add(I_RESERVED_SIZE).addr(), grown);
        }
    }
    let size = e.mem.u32(this.byte_add(I_SIZE).addr()).wrapping_add(1);
    e.mem.set_u32(this.byte_add(I_SIZE).addr(), size);
    e.mem.u32(this.byte_add(I_SIZE).addr()).wrapping_sub(1)
}

// Typed from 00a25f60
pub fn update(e: &mut Engine, _this: u32, cursor: u32, count: u32, source: u32, size: u32) {
    let destination = e.mem.u32(cursor);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(
            e,
            crate::word_as(destination),
            crate::word_as(source),
            crate::word_as(size)
        )
    );
    let advanced = e.mem.u32(count).wrapping_add(size);
    e.mem.set_u32(count, advanced);
    let advanced = e.mem.u32(cursor).wrapping_add(size);
    e.mem.set_u32(cursor, advanced);
}

// Typed from 00a294f0
pub fn initialize_globals_3(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x011f_367e;
    const GLOBAL_2: u32 = 0x011f_3e28;
    const VALUE: u32 = 0x00e7_cd40;
    const GLOBAL_3: u32 = 0x011f_3ac8;
    const VALUE_2: u32 = 0x00a2_9680;
    const GLOBAL_4: u32 = 0x011f_3a38;
    const GLOBAL_5: u32 = 0x011f_39a8;
    const GLOBAL_6: u32 = 0x011f_3918;
    const GLOBAL_7: u32 = 0x011f_3776;
    const VALUE_3: u8 = 8;
    const ARGUMENT: u32 = 5;
    if e.mem.u8(GLOBAL) != 0 {
        return 0;
    }
    e.mem.set_u8(GLOBAL, 1);
    e.mem.set_u32(GLOBAL_2, VALUE);
    e.mem.set_u32(GLOBAL_3, VALUE_2);
    e.mem.set_u32(GLOBAL_4, VALUE_2);
    e.mem.set_u32(GLOBAL_5, VALUE);
    e.mem.set_u32(GLOBAL_6, VALUE_2);
    e.mem.set_u8(GLOBAL_7, VALUE_3);
    engine_core::typed_call!(
        crate::anim_keys::FAMILY,
        0x00a2_91f0,
        crate::anim_keys::key_tables::store_bool_key_row(e, ARGUMENT, 0u32)
    );
    1
}

// Typed from 00a2f8c0
pub fn ni_interp_controller_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_8: u32 = 8;
    const MASK: u16 = 0xffdf;
    const NI_INTERP_CONTROLLER_VTABLE: u32 = 0x0109_632c;
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_d220, crate::nimain::time_controller::construct(e, crate::word_as(this)); registers this);
    let flags = (e.mem.u16(this.addr() + FIELD_8)) & MASK;
    e.mem.set_u16(this.addr() + FIELD_8, flags);
    e.mem.set_u32(this.addr(), NI_INTERP_CONTROLLER_VTABLE);
    this
}

// Typed from 00a30330
pub fn ni_interp_controller_construct_2(e: &mut Engine) -> Ptr {
    const ARGUMENT: u32 = 0x40;
    const FIELD_3C: u32 = 0x3c;
    const NI_MULTI_TARGET_TRANSFORM_CONTROLLER_VTABLE: u32 = 0x0109_6444;
    const FIELD_34: u32 = 0x34;
    const FIELD_38: u32 = 0x38;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    if block == 0 {
        return Ptr::<()>::new(0);
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_f8c0,
        crate::dispatch::methods::ni_interp_controller_construct(e, crate::word_as(block))
    );
    e.mem.set_u16(block + FIELD_3C, 0);
    e.mem
        .set_u32(block, NI_MULTI_TARGET_TRANSFORM_CONTROLLER_VTABLE);
    e.mem.set_u32(block + FIELD_34, 0);
    e.mem.set_u32(block + FIELD_38, 0);
    Ptr::<()>::new(block)
}

// Typed from 00a411c0
pub fn create_blend_interpolator_query_operator_new(
    e: &mut Engine,
    _this: u32,
    _unused_1: u32,
    manager_controlled: u32,
    _unused_3: u32,
    threshold: u32,
    array_size: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x34;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    if block == 0 {
        return Ptr::<()>::new(0);
    }
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00a4_0520,
        crate::animation::float_blend::construct(
            e,
            crate::word_as(block),
            crate::word_as(manager_controlled),
            crate::word_as(engine_core::x87::x87_quiet_bits(threshold)),
            crate::word_as(array_size)
        )
    ))
    .ptr::<()>()
}

// Typed from 00a411f0
pub fn ni_float_extra_data_controller_construct(e: &mut Engine) -> Ptr {
    const ARGUMENT: u32 = 0x40;
    const FLOAT_EXTRA_DATA_CONTROLLER_VTABLE: u32 = 0x0109_75fc;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    if block == 0 {
        return Ptr::<()>::new(0);
    }
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00a5_72a0,
        crate::animation::extra_data_controller::constructor(e, crate::word_as(block))
    );
    e.mem.set_u32(block, FLOAT_EXTRA_DATA_CONTROLLER_VTABLE);
    Ptr::<()>::new(block)
}

// Typed from 00a537f0
pub fn ni_bool_data_create_object(e: &mut Engine) -> Ptr {
    const NI_BOOL_DATA_SIZE: u32 = 0x18;
    const NUM_KEYS: u32 = 8;
    const KEYS: u32 = 0xc;
    const KEY_TYPE: u32 = 0x10;
    const KEY_SIZE: u32 = 0x14;
    const NI_BOOL_DATA_VTABLE: u32 = 0x0109_a1d4;
    let object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(NI_BOOL_DATA_SIZE))
    );
    if object == 0 {
        return Ptr::<()>::NULL;
    }
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3a0, crate::nimain::object::construct(e, crate::word_as(object)); registers object);
    e.mem.set_u32(object + NUM_KEYS, 0);
    e.mem.set_u32(object + KEYS, 0);
    e.mem.set_u32(object + KEY_TYPE, 0);
    e.mem.set_u8(object + KEY_SIZE, 0);
    e.mem.set_u32(object, NI_BOOL_DATA_VTABLE);
    Ptr::<()>::new(object)
}

// Typed from 00a540d0
pub fn destruct(e: &mut Engine, this: u32, flags: u32) -> u32 {
    const MAP_BASE_VTABLE: u32 = 0x0109_a264;
    const FIELD_8: u32 = 8;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    e.mem.set_u32(this, MAP_BASE_VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_01a0,
        crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(
            e,
            crate::word_as(this)
        )
    );
    let buckets = e.mem.u32(this + FIELD_8);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buckets))
    );
    if (flags & 1) != 0 {
        e.call(0x00aa_4060, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00a540a0
pub fn destroy_node_map(e: &mut Engine, this: u32) {
    release_node_buckets(e, this);
}

fn release_node_buckets(e: &mut Engine, this: u32) {
    const POINTER_MAP_VTABLE: u32 = 0x0109_a284;
    const MAP_BASE_VTABLE: u32 = 0x0109_a264;
    const FIELD_8: u32 = 8;
    e.mem.set_u32(this, POINTER_MAP_VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_01a0,
        crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(
            e,
            crate::word_as(this)
        )
    );
    e.mem.set_u32(this, MAP_BASE_VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_01a0,
        crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(
            e,
            crate::word_as(this)
        )
    );
    let buckets = e.mem.u32(this + FIELD_8);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buckets))
    );
}

// Typed from 00a54370
pub fn remove_all_destruct(e: &mut Engine, this: u32, flags: u32) -> u32 {
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    release_node_buckets(e, this);
    if (flags & 1) != 0 {
        e.call(0x00aa_4060, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00a54410
pub fn ni_t_array_destruct(e: &mut Engine, this: u32, flags: u32) -> u32 {
    const FIELD_4: u32 = 4;
    const ARRAY_VTABLE: u32 = 0x0109_a2ac;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    let items = e.mem.u32(this + FIELD_4);
    e.mem.set_u32(this, ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(items))
    );
    if (flags & 1) != 0 {
        e.call(0x00aa_4060, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00a57750
pub fn ni_blend_bool_interpolator_construct(
    e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    first: u32,
    _unused_3: u32,
    weight: f32,
    second: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x34;
    let object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    if object == 0 {
        return 0;
    }
    let weight = engine_core::x87::x87_quiet_bits(weight.to_bits());
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00a5_6560,
        crate::animation::bool_blend::construct(
            e,
            crate::word_as(object),
            crate::word_as(first),
            crate::word_as(weight),
            crate::word_as(second)
        )
    )
    .addr()
}

// Typed from 00a5f1e0
pub fn ni_vertex_color_property_construct(e: &mut Engine, this: u32) -> u32 {
    const FIELD_18: u32 = 0x18;
    const VALUE: u16 = 8;
    const VERTEX_COLOR_PROPERTY_VTABLE: u32 = 0x0109_b72c;
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_c200, crate::nimain::object_net::construct(e, crate::word_as(this)); registers this);
    e.mem.set_u16(this + FIELD_18, VALUE);
    e.mem.set_u32(this, VERTEX_COLOR_PROPERTY_VTABLE);
    this
}

// Typed from 00a5f4d0
pub fn ni_z_buffer_property_construct(e: &mut Engine, this: u32) -> u32 {
    const FIELD_18: u32 = 0x18;
    const VALUE: u16 = 0xf;
    const Z_BUFFER_PROPERTY_VTABLE: u32 = 0x0109_b7fc;
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_c200, crate::nimain::object_net::construct(e, crate::word_as(this)); registers this);
    e.mem.set_u16(this + FIELD_18, VALUE);
    e.mem.set_u32(this, Z_BUFFER_PROPERTY_VTABLE);
    this
}

// Typed from 00a5f7b0
pub fn ni_source_texture_construct(e: &mut Engine, this: Ptr) {
    const TEXTURE_LIST_CRITICAL_SECTION: u32 = 0x011f_4580;
    const TEXTURE_LIST_HEAD: u32 = 0x011f_4500;
    const TEXTURE_LIST_TAIL: u32 = 0x011f_4504;
    const TEXTURE_NEXT: u32 = 0x2c;
    const TEXTURE_PREVIOUS: u32 = 0x28;
    let texture = this.addr();
    e.call(0x00fd_f05c, &args![TEXTURE_LIST_CRITICAL_SECTION]);
    if e.mem.u32(TEXTURE_LIST_HEAD) == 0 {
        e.mem.set_u32(TEXTURE_LIST_HEAD, texture);
    }
    let tail = e.mem.u32(TEXTURE_LIST_TAIL);
    if tail != 0 {
        e.mem.set_u32(tail + TEXTURE_NEXT, texture);
        let tail = e.mem.u32(TEXTURE_LIST_TAIL);
        e.mem.set_u32(texture + TEXTURE_PREVIOUS, tail);
    } else {
        e.mem.set_u32(texture + TEXTURE_PREVIOUS, 0);
    }
    e.mem.set_u32(TEXTURE_LIST_TAIL, texture);
    e.mem.set_u32(texture + TEXTURE_NEXT, 0);
    e.call(0x00fd_f100, &args![TEXTURE_LIST_CRITICAL_SECTION]);
}

// Typed from 00a5f860
pub fn interlocked_decrement_initialize(e: &mut Engine, this: Ptr, object: Ptr) -> Ptr {
    const REF_COUNT: u32 = 4;
    const SLOT: u32 = 4;
    let old = e.mem.u32(this.addr());
    if old == object.addr() {
        return this;
    }
    if old != 0 {
        let count = e.call(0x00fd_f1c4, &args![old + REF_COUNT]).u32();
        if count == 0 {
            e.vcall(old, SLOT, &args![]);
        }
    }
    e.mem.set_u32(this.addr(), object.addr());
    if !object.is_null() {
        e.call(0x00fd_f1c0, &args![object.addr() + REF_COUNT]);
    }
    this
}

// Typed from 00a6e960
pub fn ni_default_av_object_palette_invoke_map_remove_all(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    const FIELD_8: u32 = 8;
    if (e.mem.u32(this.addr() + FIELD_18)) == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00aa_01f0,
        crate::animation::controller_manager::fixed_string_map_remove_all(
            e,
            crate::word_as(this.addr() + FIELD_8)
        )
    );
    let scene = e.mem.u32(this.addr() + FIELD_18);
    {
        let arg0 = scene;
        let arg1 = this;
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_e870, crate::nimain::default_av_object_palette::recurse_and_add_objects(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
    };
}

// Typed from 00a6ea00
pub fn remove_all_destruct_2(e: &mut Engine, this: u32, flags: u32) -> u32 {
    const STRING_MAP_VTABLE: u32 = 0x0109_ca08;
    const FIELD_8: u32 = 8;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    e.mem.set_u32(this, STRING_MAP_VTABLE);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00aa_01f0,
        crate::animation::controller_manager::fixed_string_map_remove_all(e, crate::word_as(this))
    );
    let buckets = e.mem.u32(this + FIELD_8);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buckets))
    );
    if (flags & 1) != 0 {
        e.call(0x00aa_4060, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00a724e0
pub fn ni_additional_geometry_data_ni_agd_data_block(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const AGD_DATA_BLOCK_VTABLE: u32 = 0x0109_cf58;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    e.mem.set_u32(this.addr(), AGD_DATA_BLOCK_VTABLE);
    if (flags & 1) != 0 {
        e.call(0x00aa_4060, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00a75ec0
pub fn ni_tri_strips_data_install_table_and_call(e: &mut Engine) -> u32 {
    const ARGUMENT: u32 = 0x50;
    const FIELD_44: u32 = 0x44;
    const FIELD_48: u32 = 0x48;
    const FIELD_4C: u32 = 0x4c;
    const TRI_STRIPS_DATA_VTABLE: u32 = 0x0109_d8ac;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    if block == 0 {
        return 0;
    }
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a8_a970, crate::nimain::tri_based_geom_data::construct(e, crate::word_as(block)); registers block);
    e.mem.set_u16(block + FIELD_44, 0);
    e.mem.set_u32(block + FIELD_48, 0);
    e.mem.set_u32(block + FIELD_4C, 0);
    e.mem.set_u32(block, TRI_STRIPS_DATA_VTABLE);
    block
}

// Typed from 00a7b790
pub fn ni_tri_shape_data_create_object(e: &mut Engine) -> Ptr {
    const NI_TRI_SHAPE_DATA_SIZE: u32 = 0x58;
    const TRI_LIST_LENGTH: u32 = 0x44;
    const TRI_LIST: u32 = 0x48;
    const SHARED_NORMALS: u32 = 0x4c;
    const SNA_MEMORY_BLOCKS: u32 = 0x54;
    const SHARED_NORMALS_ARRAY_SIZE: u32 = 0x50;
    const NI_TRI_SHAPE_DATA_VTABLE: u32 = 0x0109_dac4;
    let object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(NI_TRI_SHAPE_DATA_SIZE))
    );
    if object == 0 {
        return Ptr::<()>::NULL;
    }
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a8_a970, crate::nimain::tri_based_geom_data::construct(e, crate::word_as(object)); registers object);
    e.mem.set_u32(object + TRI_LIST_LENGTH, 0);
    e.mem.set_u32(object + TRI_LIST, 0);
    e.mem.set_u32(object + SHARED_NORMALS, 0);
    e.mem.set_u32(object + SNA_MEMORY_BLOCKS, 0);
    e.mem.set_u16(object + SHARED_NORMALS_ARRAY_SIZE, 0);
    e.mem.set_u32(object, NI_TRI_SHAPE_DATA_VTABLE);
    Ptr::<()>::new(object)
}

// Typed from 00a81760
pub fn ni_tri_shape_dynamic_data_install_table_and_call(e: &mut Engine) -> u32 {
    const OBJECT_SIZE: u32 = 0x5c;
    const SHORT_58: u32 = 0x58;
    const TRI_SHAPE_DYNAMIC_DATA_VTABLE: u32 = 0x0109_e32c;
    const SHORT_5A: u32 = 0x5a;
    let object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(OBJECT_SIZE))
    );
    if object == 0 {
        return 0;
    }
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_b690, crate::nimain::tri_shape_data::construct_default(e, crate::word_as(object)); registers object);
    e.mem.set_u16(object + SHORT_58, 0);
    e.mem.set_u32(object, TRI_SHAPE_DYNAMIC_DATA_VTABLE);
    e.mem.set_u16(object + SHORT_5A, 0);
    object
}

// Typed from 00a99950
pub fn ni_extra_data_destruct(e: &mut Engine, this: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const INTEGERS_EXTRA_DATA_VTABLE: u32 = 0x010a_0c7c;
    let values = e.mem.u32(this + FIELD_10);
    e.mem.set_u32(this, INTEGERS_EXTRA_DATA_VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(values))
    );
    e.mem.set_u32(this + FIELD_10, 0);
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b300,
        crate::nimain::extra_data::destruct(e, crate::word_as(this));
        registers this
    )
    .u32()
}

// Typed from 00a99980
pub fn ni_extra_data_construct(e: &mut Engine, this: u32, count: u32, values: u32) -> u32 {
    const INTEGERS_EXTRA_DATA_VTABLE: u32 = 0x010a_0c7c;
    const FIELD_10: u32 = 0x10;
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b2e0,
        crate::nimain::extra_data::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this, INTEGERS_EXTRA_DATA_VTABLE);
    e.mem.set_u32(this + FIELD_10, 0);
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a9_9800,
        crate::nimain::integers_extra_data::set_array(e, Ptr::new(this), count, Ptr::new(values))
    );
    this
}

// Typed from 00a99a10
pub fn ni_integers_extra_data_install_table_and_call(e: &mut Engine) -> u32 {
    const OBJECT_SIZE: u32 = 0x14;
    const INTEGERS_EXTRA_DATA_VTABLE: u32 = 0x010a_0c7c;
    const WORD_10: u32 = 0x10;
    const WORD_0C: u32 = 0xc;
    let object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(OBJECT_SIZE))
    );
    if object == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b2e0,
        crate::nimain::extra_data::construct(e, crate::word_as(object))
    );
    e.mem.set_u32(object, INTEGERS_EXTRA_DATA_VTABLE);
    e.mem.set_u32(object + WORD_10, 0);
    e.mem.set_u32(object + WORD_0C, 0);
    object
}

// Typed from 00a99cd0
pub fn ni_integer_extra_data_construct(e: &mut Engine) -> Ptr {
    const ARGUMENT: u32 = 0x10;
    const VTABLE: u32 = 0x010a_0d24;
    const FIELD_C: u32 = 0xc;
    let object = Ptr::<()>::new(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    ));
    if !object.is_null() {
        engine_core::typed_call!(
            crate::nimain::FAMILY,
            0x00a7_b2e0,
            crate::nimain::extra_data::construct(e, crate::word_as(object))
        );
        e.mem.set_u32(object.addr(), VTABLE);
        e.mem.set_u32(object.addr() + FIELD_C, 0);
    }
    object
}

// Typed from 00a9aea0
pub fn ni_bsp_node_construct(e: &mut Engine) -> u32 {
    const OBJECT_SIZE: u32 = 0xcc;
    const BSP_NODE_VTABLE: u32 = 0x010a_1024;
    const PLANE_AC: u32 = 0xac;
    const PLANE_BC: u32 = 0xbc;
    const CHILDREN: u32 = 0x9c;
    const CHILD_COUNT: u32 = 2;
    const SHORT_AA: u32 = 0xaa;
    let object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(OBJECT_SIZE))
    );
    if object == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_ecb0,
        crate::scene::node::node_new(e, crate::word_as(object), 0u32)
    );
    e.mem.set_u32(object, BSP_NODE_VTABLE);
    engine_core::typed_call!(
        crate::culling::FAMILY,
        0x00a6_9940,
        crate::culling::camera::plane_new(e, crate::word_as(object + PLANE_AC))
    );
    engine_core::typed_call!(
        crate::culling::FAMILY,
        0x00a6_9940,
        crate::culling::camera::plane_new(e, crate::word_as(object + PLANE_BC))
    );
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0060_bef0,
        crate::scripts::quest::fn_0060bef0(
            e,
            crate::word_as(object + CHILDREN),
            crate::word_as(CHILD_COUNT)
        )
    );
    e.mem.set_u16(object + SHORT_AA, 0);
    object
}

// Typed from 00aa02b0
pub fn destruct_2(e: &mut Engine, this: u32, flags: u32) -> u32 {
    const GLOBAL_CONSTANT_MAP_VTABLE: u32 = 0x010a_2138;
    const HASH_TABLE: u32 = 8;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    e.mem.set_u32(this, GLOBAL_CONSTANT_MAP_VTABLE);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00aa_01f0,
        crate::animation::controller_manager::fixed_string_map_remove_all(e, crate::word_as(this))
    );
    let buckets = e.mem.u32(this + HASH_TABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buckets))
    );
    if (flags & 1) != 0 {
        e.call(0x00aa_4060, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00aa0390
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    const RECORD: u32 = 0x0101_dce4;
    const FIELD_4: u32 = 4;
    const OBJECT_COUNT: u32 = 0x011f_4400;
    const RECORD_2: u32 = 0x010a_2164;
    const FIELD_8: u32 = 8;
    const RECORD_3: u32 = 0x010a_2138;
    const FIELD_C: u32 = 0xc;
    const VALUE: u32 = 0x25;
    const FIELD_14: u32 = 0x14;
    const ARGUMENT: u32 = 0x94;
    const STRIDE: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const RECORD_4: u32 = 0x010a_2154;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    e.mem.set_u32(base + FIELD_4, 0);
    e.call(0x00fd_f1c0, &args![OBJECT_COUNT]);
    e.mem.set_u32(base, RECORD_2);
    e.mem.set_u32(base + FIELD_8, RECORD_3);
    e.mem.set_u32(base + FIELD_C, VALUE);
    e.mem.set_u32(base + FIELD_14, 0);
    let block = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(ARGUMENT))
    ))
    .u32();
    let bytes = e.mem.u32(base + FIELD_C).wrapping_mul(STRIDE);
    e.mem.set_u32(base + FIELD_10, block);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, crate::word_as(block), 0u32, crate::word_as(bytes))
    );
    e.mem.set_u32(base + FIELD_8, RECORD_4);
    e.mem.set_u32(base + FIELD_18, 0);
    e.mem.set_u32(base + FIELD_1C, 0);
    e.mem.set_u32(base + FIELD_20, 0);
    this
}

// Typed from 00aa0ff0
pub fn get_offset_3(e: &mut Engine, this: u32) -> bool {
    const FIELD_8: u32 = 8;
    e.mem.u32(this + FIELD_8) != 0
}

// Typed from 00aa1a70
pub fn initialize_callback_slot(e: &mut Engine, callback: u32) {
    const CALLBACK_SLOT: u32 = 0x011a_c228;
    const DEFAULT_CALLBACK: u32 = 0x00aa_1a40;
    e.mem.set_u32(CALLBACK_SLOT, DEFAULT_CALLBACK);
    if callback != 0 {
        e.mem.set_u32(CALLBACK_SLOT, callback);
    }
}

// Typed from 00aa1a90
pub fn ni_file_get_seek_origin(e: &mut Engine, this: u32, offset: u32) -> u32 {
    const SEEK_ORIGIN: u32 = 0x010a_2484;
    const SLOT: u32 = 0x14;
    let origin = e.mem.u32(SEEK_ORIGIN);
    e.vcall(this, SLOT, &args![offset, origin]).u32()
}

// Typed from 00aa3530
pub fn swap_eight_byte_records(e: &mut Engine, first: u32, second: u32) -> u32 {
    const FIELD_4: u32 = 4;
    if first != second {
        let data = e.mem.u32(first);
        let state = e.mem.u32(first + FIELD_4);
        let word = e.mem.u32(second);
        e.mem.set_u32(first, word);
        let word = e.mem.u32(second + FIELD_4);
        e.mem.set_u32(first + FIELD_4, word);
        e.mem.set_u32(second + FIELD_4, state);
        e.mem.set_u32(second, data);
    }
    first
}

// Typed from 00aaa5b0
pub fn abstract_heap_destruct(e: &mut Engine, this: u32, flags: u32) -> u32 {
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_8da0,
        crate::bs_core::abstract_heap_setup::abstract_heap_destruct(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        e.call(0x00aa_4060, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00aaa5e0
pub fn initialize_block_free_previous(e: &mut Engine, this: Ptr) {
    const BLOCK_FREE_PREVIOUS: u32 = 8;
    const BLOCK_FREE_NEXT: u32 = 0xc;
    let block = this.addr();
    if e.mem.u32(block + BLOCK_FREE_PREVIOUS) != 0 {
        let next = e.mem.u32(block + BLOCK_FREE_NEXT);
        let previous = e.mem.u32(block + BLOCK_FREE_PREVIOUS);
        e.mem.set_u32(previous + BLOCK_FREE_NEXT, next);
    }
    if e.mem.u32(block + BLOCK_FREE_NEXT) != 0 {
        let previous = e.mem.u32(block + BLOCK_FREE_PREVIOUS);
        let next = e.mem.u32(block + BLOCK_FREE_NEXT);
        e.mem.set_u32(next + BLOCK_FREE_PREVIOUS, previous);
    }
    e.mem.set_u32(block + BLOCK_FREE_NEXT, 0);
    e.mem.set_u32(block + BLOCK_FREE_PREVIOUS, 0);
}

// Typed from 00ad5e20
pub fn query(e: &mut Engine, first: u32, last: u32, dest: u32, _unused_3: u32) -> u32 {
    let count = last.wrapping_sub(first);
    let end = dest.wrapping_add(count);
    if count != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_7ce3,
            crate::crt::unplaced_b_g5::checked_move(
                e,
                crate::word_as(dest),
                crate::word_as(count),
                crate::word_as(first),
                crate::word_as(count)
            )
        );
    }
    end
}

// Typed from 00ad6990
pub fn invoke_string_npos(e: &mut Engine, place: u32, source: u32) {
    const STRING_NPOS: u32 = 0x0101_73f0;
    if place == 0 {
        return;
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0044_a730, crate::forms::debug_string::tidy(e, crate::word_as(place), false, 0u32); words place, 0u32, 0u32);
    let npos = e.mem.u32(STRING_NPOS);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a580,
        crate::forms::debug_string::assign_range(
            e,
            crate::word_as(place),
            crate::word_as(source),
            0u32,
            crate::word_as(npos)
        )
    );
}

// Typed from 00ae8010
pub fn remove_tail_update_free_node(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    let list = this.addr();
    let node = e.mem.u32(list + FIELD_4);
    let previous = e.mem.u32(e.mem.u32(list + FIELD_4) + FIELD_4);
    e.mem.set_u32(list + FIELD_4, previous);
    if e.mem.u32(list + FIELD_4) == 0 {
        e.mem.set_u32(list, 0);
    } else {
        let tail = e.mem.u32(list + FIELD_4);
        e.mem.set_u32(tail, 0);
    }
    let item = e.mem.u32(node + FIELD_8);
    e.mem.set_u32(node + FIELD_8, 0);
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_cee0,
        crate::game_update::tes_settings::free_node(
            e,
            crate::word_as(list + FIELD_8),
            crate::word_as(node)
        )
    );
    let count = e.mem.u32(list + FIELD_8).wrapping_sub(1);
    e.mem.set_u32(list + FIELD_8, count);
    item
}

// Typed from 00afea20
pub fn bs_simple_array_update_move_words(e: &mut Engine, this: Ptr, index: u32, count: u32) {
    const I_SIZE: u32 = 8;
    const P_BUFFER: u32 = 4;
    const STRIDE: u32 = 4;
    let size = e.mem.u32(this.byte_add(I_SIZE).addr());
    let tail = size.wrapping_sub(index).wrapping_sub(count);
    let moved = if tail < count { tail } else { count };
    let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
    let source = buffer
        .wrapping_add(size.wrapping_mul(STRIDE))
        .wrapping_sub(moved.wrapping_mul(STRIDE));
    let destination = buffer.wrapping_add(index.wrapping_mul(STRIDE));
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_fb60,
        crate::extra_data::arrays::move_words(
            e,
            crate::word_as(this),
            crate::word_as(destination),
            crate::word_as(source),
            crate::word_as(moved)
        )
    );
    let size = e.mem.u32(this.byte_add(I_SIZE).addr());
    e.mem
        .set_u32(this.byte_add(I_SIZE).addr(), size.wrapping_sub(count));
}

// Typed from 00aff060
pub fn flush_file_buffers_query_flush_file_buffers(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_10: u32 = 0x10;
    const VALUE: u32 = 4;
    let handle = e.mem.u32(this.addr() + FIELD_10);
    let done = e.call(0x00fd_f138, &args![handle]).u32();
    if done != 0 {
        0
    } else {
        VALUE
    }
}

// Typed from 00b46170
pub fn get_stream_state(e: &mut Engine, stream: u32) -> i32 {
    const STREAM_STATE: u32 = 0x1c;
    const VALUE: i32 = -2;
    const STATE_MODE: u32 = 0;
    const MODE_STORED_LENGTHS: u32 = 0xd;
    const STATE_BITS: u32 = 0x34;
    if (stream == 0) || (e.mem.u32(stream + STREAM_STATE) == 0) {
        return VALUE;
    }
    let state = e.mem.u32(stream + STREAM_STATE);
    i32::from(
        (e.mem.u32(state + STATE_MODE) == MODE_STORED_LENGTHS)
            && (e.mem.u32(state + STATE_BITS) == 0),
    )
}

// Typed from 00b46990
pub fn get_stream_state_2(e: &mut Engine, stream: u32, bits: u32, value: u32) -> i32 {
    const STREAM_STATE: u32 = 0x1c;
    const VALUE: i32 = -2;
    const DS_BIT_COUNT: u32 = 0x16b4;
    const DS_BIT_BUFFER: u32 = 0x16b0;
    if (stream == 0) || (e.mem.u32(stream + STREAM_STATE) == 0) {
        return VALUE;
    }
    let state = e.mem.u32(stream + STREAM_STATE);
    e.mem.set_u32(state + DS_BIT_COUNT, bits);
    let low = 1u32.wrapping_shl(bits).wrapping_sub(1) & value;
    let state = e.mem.u32(stream + STREAM_STATE);
    e.mem.set_u16(
        state + DS_BIT_BUFFER,
        u16::from_le_bytes([low.to_le_bytes()[0], low.to_le_bytes()[1]]),
    );
    0
}

// Typed from 00b46b00
pub fn query_bound(e: &mut Engine, stream: u32, length: u32) -> u32 {
    const STEP: u32 = 7;
    const SHIFT: u32 = 3;
    const STEP_2: u32 = 0x3f;
    const SHIFT_2: u32 = 6;
    const STEP_3: u32 = 0xb;
    const STREAM_STATE: u32 = 0x1c;
    const DS_WINDOW_BITS: u32 = 0x28;
    const LIMIT: u32 = 0xf;
    const DS_HASH_BITS: u32 = 0x48;
    let bound = (((length.wrapping_add(STEP) >> SHIFT).wrapping_add(length))
        .wrapping_add(length.wrapping_add(STEP_2) >> SHIFT_2))
    .wrapping_add(STEP_3);
    if (stream == 0) || (e.mem.u32(stream + STREAM_STATE) == 0) {
        return bound;
    }
    let state = e.mem.u32(stream + STREAM_STATE);
    if (e.mem.u32(state + DS_WINDOW_BITS) != LIMIT) || (e.mem.u32(state + DS_HASH_BITS) != LIMIT) {
        return bound;
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00b4_dea0,
        crate::dispatch::methods::get_shift(e, crate::word_as(length))
    )
}

// Typed from 00b4dea0
pub fn get_shift(_e: &mut Engine, length: u32) -> u32 {
    const SHIFT: u32 = 0xc;
    const SHIFT_2: u32 = 0xe;
    const STEP: u32 = 0xb;
    (((length >> SHIFT).wrapping_add(length)).wrapping_add(length >> SHIFT_2)).wrapping_add(STEP)
}

// Typed from 00b4f510
pub fn initialize_globals_4(e: &mut Engine) {
    const HELD_TEXTURE: u32 = 0x011f_949c;
    const TEXTURE_MANAGER: u32 = 0x011f_91a8;
    let texture = e.mem.u32(HELD_TEXTURE);
    if texture != 0 {
        let manager = e.mem.u32(TEXTURE_MANAGER);
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_da10,
            crate::shader::texture_pool::give_back(
                e,
                crate::word_as(manager),
                crate::word_as(texture)
            )
        );
        e.mem.set_u32(HELD_TEXTURE, 0u32);
    }
}

// Typed from 00b4f530
pub fn read_global(e: &mut Engine) -> u32 {
    const IMAGE_SPACE_MANAGER: u32 = 0x011f_91ac;
    let manager = e.mem.u32(IMAGE_SPACE_MANAGER);
    typed_call!(
        crate::shader::FAMILY,
        0x00b8_b190,
        crate::shader::image_space::depth_texture(e, Ptr::new(manager))
    )
}

// Typed from 00b4f570
pub fn initialize_globals_cleared_word(e: &mut Engine) {
    const CLEARED_WORD: u32 = 0x011f_9168;
    e.mem.set_u32(CLEARED_WORD, 0u32);
}

// Typed from 00b79930
pub fn update_release_target(e: &mut Engine, this: Ptr) {
    const FIELD_64: u32 = 0x64;
    let object = e.mem.u32(this.addr());
    if object == 0 {
        return;
    }
    let count = e.mem.u32(object + FIELD_64).wrapping_sub(1);
    e.mem.set_u32(object + FIELD_64, count);
    if count == 0 {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e8_0190,
            crate::shader::d3d_pass::delete_or_recycle(e, engine_core::ptr::Ptr::new(object))
        );
    }
}

// Typed from 00b79950
pub fn ni_pointer_update_import_interlocked_decrement(e: &mut Engine, this: Ptr, object: Ptr) {
    const VERTEX_SHADER: u32 = 0x5c;
    const STEP: u32 = 4;
    const SLOT: u32 = 4;
    let slot = this.addr().wrapping_add(VERTEX_SHADER);
    let object = object.addr();
    let old = e.mem.u32(slot);
    if old == object {
        return;
    }
    if old != 0 {
        let left = e.call(0x00fd_f1c4, &args![old.wrapping_add(STEP)]).u32();
        if left == 0 {
            e.vcall(old, SLOT, &args![]);
        }
    }
    e.mem.set_u32(slot, object);
    if object != 0 {
        e.call(0x00fd_f1c0, &args![object.wrapping_add(STEP)]);
    }
}

// Typed from 00ba8690
pub fn destruct_3(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const SPEEDTREE_BILLBOARD_VTABLE: u32 = 0x010b_8330;
    const OBJECT_SIZE: u32 = 0x104;
    e.mem.set_u32(this.addr(), SPEEDTREE_BILLBOARD_VTABLE);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_7380,
        crate::shader::lighting_textures::destroy(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(OBJECT_SIZE))
        );
    }
    this
}

// Typed from 00ba86c0
pub fn clarify_shader_update_update_properties(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    _unused_2: u32,
    _unused_3: u32,
) -> u32 {
    const STEP: u32 = 0x9c;
    const FIELD_AC: u32 = 0xac;
    const FIELD_58: u32 = 0x58;
    if geometry.wrapping_add(STEP) == 0 {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(geometry))
        );
    }
    let texture_set = e.mem.u32(this.addr() + FIELD_AC);
    if e.mem.u32(texture_set) == 0 {
        e.mem.set_u32(this.addr() + FIELD_58, 0);
    }
    0
}

// Typed from 00bc3040
pub fn set_inner(e: &mut Engine, this: Ptr, out: u32) {
    const INNER: u32 = 0x2c;
    const INNER_FLOAT: u32 = 0x40;
    let inner = e.mem.u32(this.addr() + INNER);
    let bits = e.mem.u32(inner + INNER_FLOAT);
    e.mem.set_u32(out, engine_core::x87::x87_quiet_bits(bits));
}

// Typed from 00bc3350
pub fn destruct_4(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const CONTROLLER_SIZE: u32 = 0x38;
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00a3_60d0,
        crate::animation::transform_controller::fn_00a360d0(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(
                e,
                crate::word_as(this),
                crate::word_as(CONTROLLER_SIZE)
            )
        );
    }
    this
}

// Typed from 00bc3800
pub fn volumetric_fog_shader_property_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const FOG_VTABLE: u32 = 0x010b_ab28;
    const FOG_SIZE: u32 = 0x70;
    e.mem.set_u32(this.addr(), FOG_VTABLE);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_a0e0,
        crate::shader::effects::property_destroy(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(FOG_SIZE))
        );
    }
    this
}

// Typed from 00bc3930
pub fn volumetric_fog_shader_property_test_color_compare(
    e: &mut Engine,
    this: Ptr,
    other: u32,
) -> bool {
    const STEP: u32 = 0x60;
    const FIELD_60: u32 = 0x60;
    let differs = e
        .call(
            0x004a_4c90,
            &args![other.wrapping_add(STEP), this.addr() + FIELD_60],
        )
        .bool();
    if differs {
        return false;
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_a420,
        crate::havok::callbacks::return_false(e, crate::word_as(this), crate::word_as(other))
    )
}

// Typed from 00be08c0
pub fn invoke_get_property(e: &mut Engine, _unused_this: Ptr, object: Ptr) {
    const PROPERTY_INDEX: u32 = 3;
    const SLOT: u32 = 0x9c;
    let property = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(
            e,
            crate::word_as(object),
            crate::word_as(PROPERTY_INDEX)
        )
    );
    e.vcall(property, SLOT, &args![object]);
}

// Typed from 00c04d60
pub fn is_active_get_offset(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_60: u32 = 0x60;
    const GLOBAL: u32 = 0x011f_941e;
    ((e.mem.u32(this.addr() + FIELD_60)) != 0) && (e.mem.u8(GLOBAL) == 0)
}

// Typed from 00c04d80
pub fn initialize_offset_2(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD_58: u32 = 0x58;
    const FIELD_5: u32 = 5;
    let base = this.addr();
    let changed = value != e.mem.u8(base + FIELD_58);
    e.mem.set_u8(base + FIELD_58, value);
    if changed {
        e.mem.set_u8(base + FIELD_5, 1);
    }
}

// Typed from 00c05350
pub fn is_active_get_bool(e: &mut Engine, this: Ptr) -> bool {
    const GLOBAL: u32 = 0x011f_9422;
    const FIELD_58: u32 = 0x58;
    (e.mem.u8(GLOBAL) != 0) && ((e.mem.u32(this.addr() + FIELD_58)) != 0)
}

// Typed from 00c05870
pub fn fld1_get(_e: &mut Engine, _this: Ptr) -> f32 {
    1.0
}

// Typed from 00c05880
pub fn ni_rtti_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const PROPERTY_VTABLE: u32 = 0x010b_cb60;
    const FIELD_100: u32 = 0x100;
    const FIELD_58: u32 = 0x58;
    const VALUE: u32 = 0x1d;
    const FIELD_1C: u32 = 0x1c;
    const VALUE_2: u32 = 0xc;
    const FIELD_24: u32 = 0x24;
    const MASK: u32 = 0x0080_0000;
    const FIELD_38: u32 = 0x38;
    let base = this.addr();
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bb_4520,
        crate::shader::pp_lighting::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(base, PROPERTY_VTABLE);
    e.mem.set_u32(base + FIELD_100, 0);
    e.mem.set_u32(base + FIELD_58, VALUE);
    e.mem.set_u32(base + FIELD_1C, VALUE_2);
    if (e.mem.u32(base + FIELD_24) & MASK) == 0 {
        e.mem.set_u32(base + FIELD_38, 0);
    }
    let flags = e.mem.u32(base + FIELD_24) | MASK;
    e.mem.set_u32(base + FIELD_24, flags);
    this
}

// Typed from 00c058c0
pub fn destruct_5(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const PROPERTY_VTABLE: u32 = 0x010b_cb60;
    const PROPERTY_SIZE: u32 = 0x108;
    e.mem.set_u32(this.addr(), PROPERTY_VTABLE);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bb_45b0,
        crate::shader::pp_lighting::destroy(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(PROPERTY_SIZE))
        );
    }
    this
}

// Typed from 00c0bb20
pub fn initialize_offset_3(e: &mut Engine, _unused_this: Ptr, shader: Ptr, geometry: Ptr) {
    const FIELD_24: u32 = 0x24;
    const FIELD_10: u32 = 0x10;
    const GLOBAL: u32 = 0x011f_9530;
    const FIELD_8: u32 = 8;
    const FIELD_B4: u32 = 0xb4;
    const FIELD_14: u32 = 0x14;
    let stages = e.mem.u32(shader.addr() + FIELD_24);
    let stage = e.mem.u32(stages + FIELD_10);
    let value = e.mem.u32(GLOBAL);
    e.mem.set_u32(stage + FIELD_8, value);
    let source = e.mem.u32(geometry.addr() + FIELD_B4);
    let stages = e.mem.u32(shader.addr() + FIELD_24);
    let stage = e.mem.u32(stages + FIELD_14);
    let value = e.mem.u32(source);
    e.mem.set_u32(stage + FIELD_8, value);
}

// Typed from 00c1a2f0
pub fn query_call(e: &mut Engine, _this: Ptr, pass: u32) -> u32 {
    const MASK: u32 = 0xffff;
    engine_core::typed_call!(
        super::FAMILY,
        0x00b7_a870,
        super::unplaced_b_g4_a::fn_00b7a870(e, pass & MASK);
        words pass & MASK; unused 0u32
    )
    .u32()
}

// Typed from 00c1a450
pub fn destruct_6(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const ARGUMENT: u32 = 0xd8;
    engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00a8_9760,
        crate::geometry::nimain_objects::tri_based_geom_destruct(e, crate::word_as(this))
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

// Typed from 00c1ad50
pub fn initialize(e: &mut Engine, this: Ptr) -> Ptr {
    const USE_COUNT: u32 = 0x0120_24d4;
    const EXIT_HANDLER: u32 = 0x00c1_aa00;
    const EXIT_HANDLER_ARGUMENT: u32 = 0x00c1_a7d0;
    let count = e.mem.u32(USE_COUNT);
    e.mem.set_u32(USE_COUNT, count.wrapping_add(1));
    if count == 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_2080,
            crate::crt::ni_system::register_startup(
                e,
                crate::word_as(EXIT_HANDLER),
                crate::word_as(EXIT_HANDLER_ARGUMENT)
            )
        );
    }
    this
}

// Typed from 00c312a0
pub fn interlocked_decrement_destruct_2(e: &mut Engine, this: Ptr) -> u32 {
    const RECORD: u32 = 0x010c_08ac;
    const FIELD_38: u32 = 0x38;
    const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
    const STEP: u32 = 8;
    const FIELD_34: u32 = 0x34;
    const STEP_2: u32 = 4;
    const SLOT: u32 = 4;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    let name = e.mem.u32(base + FIELD_38);
    if name != e.mem.u32(EMPTY_FIXED_STRING) {
        e.call(0x00fd_f1c4, &args![name.wrapping_sub(STEP)]);
    }
    let object = e.mem.u32(base + FIELD_34);
    if object != 0 {
        let count = e
            .call(0x00fd_f1c4, &args![object.wrapping_add(STEP_2)])
            .u32();
        if count == 0 {
            e.vcall(object, SLOT, &args![]);
        }
    }
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_d290, crate::nimain::time_controller::destruct(e, crate::word_as(this)); registers this).u32()
}

// Typed from 00c65710
pub fn attach_point_array_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const ARRAY_BASE_VTABLE: u32 = 0x010c_3a08;
    const FIELD_4: u32 = 4;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    e.mem.set_u32(this.addr(), ARRAY_BASE_VTABLE);
    let base = e.mem.u32(this.addr() + FIELD_4);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(base))
    );
    if (flags & 1) != 0 {
        e.call(0x00aa_4060, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00c65760
pub fn attach_point_array_ctor(e: &mut Engine, this: Ptr, max_size: u16, grow_by: u16) -> Ptr {
    const ARRAY_BASE_VTABLE: u32 = 0x010c_3a08;
    const FIELD_8: u32 = 8;
    const FIELD_E: u32 = 0xe;
    const FIELD_A: u32 = 0xa;
    const FIELD_C: u32 = 0xc;
    const SHIFT: u32 = 2;
    const FIELD_4: u32 = 4;
    let this = this.addr();
    e.mem.set_u32(this, ARRAY_BASE_VTABLE);
    e.mem.set_u16(this + FIELD_8, max_size);
    e.mem.set_u16(this + FIELD_E, grow_by);
    e.mem.set_u16(this + FIELD_A, 0);
    e.mem.set_u16(this + FIELD_C, 0);
    let capacity = u32::from(e.mem.u16(this + FIELD_8));
    let base = if capacity > 0 {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00aa_1070,
            crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(capacity << SHIFT))
        ))
        .u32()
    } else {
        0u32
    };
    e.mem.set_u32(this + FIELD_4, base);
    Ptr::<()>::new(this)
}

// Typed from 00ca9580
pub fn construct_2(e: &mut Engine, this: Ptr, owner: u32, value: u32) -> Ptr {
    const FLOAT_AT_0X20: u32 = 0x0101_7868;
    const FIELD_6: u32 = 6;
    const FIELD_C: u32 = 0xc;
    const VTABLE: u32 = 0x010c_8198;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_8: u32 = 8;
    const FIELD_18: u32 = 0x18;
    const FIELD_20: u32 = 0x20;
    const FLOAT_AT_0X1C: u32 = 0x010c_8190;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_24: u32 = 0x24;
    let base = this.addr();
    let first = engine_core::x87::x87_quiet_bits(e.mem.u32(FLOAT_AT_0X20));
    e.mem.set_u16(base + FIELD_6, 1);
    e.mem.set_u32(base + FIELD_C, owner);
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + FIELD_10, value);
    e.mem.set_u32(base + FIELD_14, value);
    e.mem.set_u32(base + FIELD_8, 0);
    e.mem.set_u8(base + FIELD_18, 1);
    e.mem.set_u32(base + FIELD_20, first);
    let second = engine_core::x87::x87_quiet_bits(e.mem.u32(FLOAT_AT_0X1C));
    let referenced = e.mem.u32(base + FIELD_C);
    e.mem.set_u32(base + FIELD_1C, second);
    e.mem.set_u32(base + FIELD_24, 1.0f32.to_bits());
    e.call(0x00c9_0510, &args![referenced]);
    this
}

// Typed from 00ca9610
pub fn hkp_character_context_construct(
    e: &mut Engine,
    this: Ptr,
    state: u32,
    first: u32,
    second: u32,
) -> u32 {
    const CONTEXT_STATE_MANAGER: u32 = 0xc;
    const CONTEXT_CURRENT_STATE: u32 = 0x10;
    const SLOT: u32 = 0x14;
    const SLOT_2: u32 = 0x10;
    let this = this.addr();
    let manager = e.mem.u32(this + CONTEXT_STATE_MANAGER);
    let old = e.mem.u32(this + CONTEXT_CURRENT_STATE);
    let leaving = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x00cb_c510,
        crate::ai::mobile_object_dialogue::controller_current_state(
            e,
            crate::word_as(manager),
            crate::word_as(old)
        )
    );
    e.vcall(leaving, SLOT, &args![this, state, first, second]);
    let manager = e.mem.u32(this + CONTEXT_STATE_MANAGER);
    e.mem.set_u32(this + CONTEXT_CURRENT_STATE, state);
    let entering = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x00cb_c510,
        crate::ai::mobile_object_dialogue::controller_current_state(
            e,
            crate::word_as(manager),
            crate::word_as(state)
        )
    );
    e.vcall(entering, SLOT_2, &args![this, old, first, second])
        .u32()
}

// Typed from 00ca9840
pub fn set_offset_2(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD_4: u32 = 4;
    const FIELD_1C: u32 = 0x1c;
    let target = e.mem.u32(this.addr() + FIELD_4);
    if target != 0 {
        e.mem
            .set_u32(target + FIELD_1C, engine_core::x87::x87_quiet_bits(value));
    }
}

// Typed from 00cabfd0
pub fn invoke_proxy_fill_info(e: &mut Engine, this: Ptr, destination: Ptr) {
    const FIELD_8: u32 = 8;
    if this.addr() == 0 {
        return;
    }
    let proxy = e.mem.u32(this.addr() + FIELD_8);
    if proxy != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ca_c9a0,
            crate::havok::world_queries::copy_proxy_info(
                e,
                crate::word_as(proxy),
                crate::word_as(destination)
            )
        );
    }
}

// Typed from 00cac860
pub fn get_offset_5(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_1A0: u32 = 0x1a0;
    const FIELD_C: u32 = 0xc;
    engine_core::x87::x87_quiet(e.mem.f32((this.addr() + FIELD_1A0) + FIELD_C))
}

// Typed from 00cbf3c0
pub fn hk_array_clear(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_18: u32 = 0x18;
    const FIELD_14: u32 = 0x14;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 4;
    const SLOT: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    let this = this.addr();
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.i32(this + FIELD_18);
    e.mem.set_u32(this + FIELD_14, 0);
    if capacity >= 0 {
        let bytes = (u32::from_ne_bytes(capacity.to_ne_bytes()) & MASK).wrapping_mul(STRIDE);
        let data = e.mem.u32(this + FIELD_10);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(this + FIELD_18, RECORD);
    e.mem.set_u32(this + FIELD_10, 0);
}

// Typed from 00cc1710
pub fn destruct_7(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const ARGUMENT: u32 = 0x18;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00cc_1520,
        crate::dispatch::object_callbacks::bhk_pose_array_dtor(e, crate::word_as(this))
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

// Typed from 00cc19e0
pub fn destruct_8(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const FIELD_4: u32 = 4;
    const VTABLE_LARGE_ARRAY: u32 = 0x010c_9490;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    let buffer = e.mem.u32(this.addr() + FIELD_4);
    e.mem.set_u32(this.addr(), VTABLE_LARGE_ARRAY);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buffer))
    );
    if (flags & 1) != 0 {
        e.call(0x00aa_4060, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00cf4190
pub fn bhk_position_constraint_motor_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE_POSITION_CONSTRAINT_MOTOR: u32 = 0x010c_c064;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_f560,
        crate::havok::components::construct(e, crate::word_as(this), 0.0f32.to_bits())
    );
    e.mem.set_u32(this.addr(), VTABLE_POSITION_CONSTRAINT_MOTOR);
    this
}

// Typed from 00d213d0
pub fn get_step_2(_e: &mut Engine, this: Ptr) -> Ptr {
    const STEP: u32 = 0x10;
    if this.addr() != 0 {
        Ptr::<()>::new(this.addr().wrapping_add(STEP))
    } else {
        Ptr::<()>::NULL
    }
}

// Typed from 00d54960
pub fn hk_scaled_mopp_bv_tree_shape_destruct(e: &mut Engine, this: Ptr) {
    const SCALED_MOPP_VTABLE: u32 = 0x010c_a330;
    const REFERENCED: u32 = 0x40;
    e.mem.set_u32(this.addr(), SCALED_MOPP_VTABLE);
    let referenced = e.mem.u32(this.addr() + REFERENCED);
    if referenced != 0 {
        e.call(0x00c9_05b0, &args![referenced]);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d5_43e0,
        crate::havok::methods::hkpmoppbvtreeshape_destruct(e, crate::word_as(this))
    );
}

// Typed from 00d54d70
pub fn get_offset_6(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_18: u32 = 0x18;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr() + FIELD_18))
}

// Typed from 00d54db0
pub fn get_offset_7(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_10: u32 = 0x10;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr() + FIELD_10))
}

// Typed from 00d54dd0
pub fn get_offset_8(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_14: u32 = 0x14;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr() + FIELD_14))
}

// Typed from 00d5a4e0
pub fn destroy_and_free_sized_block(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d5_9870,
        crate::havok::components::hkpconvexverticesshape_destruct(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        let size = u32::from(e.mem.u16(this.addr() + FIELD_4));
        e.vcall(allocator, SLOT, &args![this, size]);
    }
    this
}

// Typed from 00e7e7a0
pub fn destruct_9(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const POOL: u32 = 0x011f_6238;
    engine_core::typed_call!(
        crate::render::FAMILY,
        0x00e7_ec60,
        crate::render::unplaced_b_g5::stage_node_list_destroy(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        e.call(0x00aa_4060, &args![POOL, this]);
    }
    this
}

// Typed from 00e7ed80
pub fn initialize_globals_5(e: &mut Engine) {
    const OBJECT: u32 = 0x0126_f6cc;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const ARGUMENT: u32 = 3;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    let object = e.mem.u32(OBJECT);
    if object != 0 {
        let node = e.mem.u32(object + FIELD_C);
        e.mem.set_u32(object + FIELD_8, 0);
        if node != 0 {
            let first = e.mem.u32(node);
            if first != 0 {
                engine_core::typed_call!(
                    crate::render::FAMILY,
                    0x00e7_e7c0,
                    crate::render::unplaced_b_g5::stage_element_deleting_destructor(
                        e,
                        crate::word_as(first),
                        crate::word_as(ARGUMENT)
                    )
                );
            }
            let second = e.mem.u32(node + FIELD_8);
            if second != 0 {
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x00e7_e7a0, crate::dispatch::methods::destruct_9(e, crate::word_as(second), 1u8); words second, 1u32);
            }
            e.call(0x00aa_4060, &args![MEMORY_MANAGER, node]);
        }
        let block = e.mem.u32(object);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00aa_10f0,
            crate::dispatch::object_callbacks::release(e, crate::word_as(block))
        );
        e.call(0x00aa_4060, &args![MEMORY_MANAGER, object]);
    }
    e.mem.set_u32(OBJECT, 0);
}

// Typed from 00e803f0
pub fn memory_manager_initialize_globals(e: &mut Engine) {
    const GLOBAL_OBJECT: u32 = 0x0126_f72c;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    let object = e.mem.u32(GLOBAL_OBJECT);
    if object != 0 {
        {
            let arg0 = object;
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a9_0ac0, crate::nimain::old_screen_space::element_pool_destruct(e, crate::word_as(arg0)); registers arg0)
        };
        e.call(0x00aa_4060, &args![MEMORY_MANAGER, object]);
    }
    e.mem.set_u32(GLOBAL_OBJECT, 0u32);
}

// Typed from 00e98b10
pub fn destruct_10(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const FIELD_4: u32 = 4;
    const VTABLE_PICK_RECORD_ARRAY: u32 = 0x010f_16dc;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    let buffer = e.mem.u32(this.addr() + FIELD_4);
    e.mem.set_u32(this.addr(), VTABLE_PICK_RECORD_ARRAY);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buffer))
    );
    if (flags & 1) != 0 {
        e.call(0x00aa_4060, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00ec3020
pub fn ni_t_map_base_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const VFTABLE: u32 = 0x010f_1ca4;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const SHIFT: u32 = 2;
    const FIELD_8: u32 = 8;
    let base = this.addr();
    e.mem.set_u32(base, VFTABLE);
    e.mem.set_u32(base + FIELD_4, hash_size);
    e.mem.set_u32(base + FIELD_C, 0);
    let bytes = e.mem.u32(base + FIELD_4) << SHIFT;
    let buckets = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(bytes))
    ))
    .u32();
    e.mem.set_u32(base + FIELD_8, buckets);
    let bytes = e.mem.u32(base + FIELD_4) << SHIFT;
    let buckets = e.mem.u32(base + FIELD_8);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, crate::word_as(buckets), 0u32, crate::word_as(bytes))
    );
    this
}

// Typed from 00ec3192
pub fn destruct_11(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x00ac_b720,
        crate::facegen::streambuf::locale_release(e, crate::word_as(this))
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

// Typed from 00ec32e3
pub fn lockit_ctor(e: &mut Engine, this: Ptr, kind: i32) -> Ptr {
    const LIMIT: i32 = 4;
    const STRIDE: i32 = 0x18;
    const OBJECTS_START: u32 = 0x0126_fb30;
    e.mem.set_i32(this.addr(), kind);
    if kind < LIMIT {
        let section = (u32::from_ne_bytes(kind.wrapping_mul(STRIDE).to_ne_bytes()))
            .wrapping_add(OBJECTS_START);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_3aef,
            crate::dispatch::forward::mtxlock(e, crate::word_as(section))
        );
    }
    this
}

// Typed from 00ec330b
pub fn destruct_12(e: &mut Engine, this: Ptr) {
    const LIMIT: i32 = 4;
    const STRIDE: i32 = 0x18;
    const OBJECTS_START: u32 = 0x0126_fb30;
    let kind = e.mem.i32(this.addr());
    if kind < LIMIT {
        let section = (u32::from_ne_bytes(kind.wrapping_mul(STRIDE).to_ne_bytes()))
            .wrapping_add(OBJECTS_START);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_3aff,
            crate::dispatch::forward::mtxunlock(e, crate::word_as(section))
        );
    }
}

// Typed from 00ec3437
pub fn at_module_exit(e: &mut Engine, function: u32) {
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(function))
    ))
    .u32()
        != 0
    {
        engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_f335, crate::crt::misc3::abort(e));
    }
}

// Typed from 00ec34da
pub fn set_global_locale(e: &mut Engine, locale: u32) {
    const REGISTERED: u32 = 0x0126_fbbc;
    const ARGUMENT: u32 = 0x00ec_34a8;
    const GLOBAL_LOCALE: u32 = 0x0126_fb98;
    if e.mem.u8(REGISTERED) == 0 {
        e.mem.set_u8(REGISTERED, 1);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_3b0f,
            crate::dispatch::object_callbacks::std_atexit(e, crate::word_as(ARGUMENT))
        );
    }
    e.mem.set_u32(GLOBAL_LOCALE, locale);
}

// Typed from 00ec35d7
pub fn locinfo_dtor(e: &mut Engine, locinfo: Ptr) -> u32 {
    const FIELD_50: u32 = 0x50;
    const FIELD_54: u32 = 0x54;
    const LIMIT: u32 = 0x10;
    const FIELD_40: u32 = 0x40;
    let base = locinfo.addr();
    if e.mem.u32(base + FIELD_50) == 0 {
        return base;
    }
    let name = if e.mem.u32(base + FIELD_54) >= LIMIT {
        e.mem.u32(base + FIELD_40)
    } else {
        base + FIELD_40
    };
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ed_036e,
        crate::crt::glue::setlocale(e, 0u32, crate::word_as(name))
    )
}

// Typed from 00ec38a9
pub fn getctype(e: &mut Engine, result: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 0x100;
    const ARGUMENT_2: u32 = 2;
    const FIELD_8: u32 = 8;
    const ARGUMENT_3: u32 = 0x200;
    const FIELD_C: u32 = 0xc;
    let vector = result.addr();
    let handles = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ed_0cb9,
        crate::crt::glue::lc_handle_func(e)
    );
    let handle = e.mem.u32(handles + FIELD_4);
    e.mem.set_u32(vector, handle);
    let codepage = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ed_0c93,
        crate::crt::time::lc_codepage_func(e)
    );
    e.mem.set_u32(vector + FIELD_4, codepage);
    let table = e.call(0x00ed_0d24, &args![ARGUMENT, ARGUMENT_2]).u32();
    e.mem.set_u32(vector + FIELD_8, table);
    if table != 0 {
        let source = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ed_08c8,
            crate::crt::glue::pctype_func(e)
        );
        let destination = e.mem.u32(vector + FIELD_8);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(destination),
                crate::word_as(source),
                crate::word_as(ARGUMENT_3)
            )
        );
        e.mem.set_u32(vector + FIELD_C, 1);
    } else {
        let source = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ed_08c8,
            crate::crt::glue::pctype_func(e)
        );
        e.mem.set_u32(vector + FIELD_C, 0);
        e.mem.set_u32(vector + FIELD_8, source);
    }
    result
}

// Typed from 00ec3b9a
pub fn query_atexit(e: &mut Engine) -> u32 {
    const ARGUMENT: u32 = 0x00ec_3b5a;
    const VALUE: u32 = 0x18;
    let result = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT))
    ))
    .u32();
    if result != 0 {
        VALUE
    } else {
        0
    }
}

// Typed from 00ec3bda
pub fn get_shift_2(_e: &mut Engine, value: u32) -> u32 {
    const SHIFT: u32 = 8;
    const SHIFT_2: u16 = 8;
    const MASK: u32 = 0xffff_0000;
    let shifted = value << SHIFT;
    let low = (u16::from_le_bytes([shifted.to_le_bytes()[0], shifted.to_le_bytes()[1]]))
        .wrapping_add(
            (u16::from_le_bytes([value.to_le_bytes()[0], value.to_le_bytes()[1]])) >> SHIFT_2,
        );
    (shifted & MASK) | u32::from(low)
}

// Typed from 00ec3cdf
pub fn unwind_nested_frames(e: &mut Engine, frame: Ptr, record: Ptr) {
    const UNWIND_CONTINUATION: u32 = 0x00ec_3d0a;
    const FIELD_4: u32 = 4;
    const MASK: u32 = 0xffff_fffd;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00ee_8210,
        crate::dispatch::forward::forward_82(
            e,
            crate::word_as(frame),
            crate::word_as(UNWIND_CONTINUATION),
            crate::word_as(record),
            engine_core::Ptr::new(0)
        )
    );
    let flags = e.mem.u32(record.addr() + FIELD_4);
    e.mem.set_u32(record.addr() + FIELD_4, flags & MASK);
}

// Typed from 00ec3f87
pub fn create_frame_info(e: &mut Engine, frame: Ptr, object: u32) -> Ptr {
    const PTD_FRAME_INFOS: u32 = 0x98;
    const FIELD_4: u32 = 4;
    e.mem.set_u32(frame.addr(), object);
    let ptd = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ed_11de,
        crate::crt::threads::getptd(e)
    );
    let head = e.mem.u32(ptd + PTD_FRAME_INFOS);
    e.mem.set_u32(frame.addr() + FIELD_4, head);
    let ptd = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ed_11de,
        crate::crt::threads::getptd(e)
    );
    e.mem.set_u32(ptd + PTD_FRAME_INFOS, frame.addr());
    frame
}

// Typed from 00ec408c
pub fn security_check_cookie(e: &mut Engine, cookie: u32) {
    const SECURITY_COOKIE: u32 = 0x011c_16bc;
    if cookie == e.mem.u32(SECURITY_COOKIE) {
        return;
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ed_159c,
        crate::crt::threads::report_gsfailure(e)
    );
}

// Typed from 00ec7ad2
pub fn bad_typeid_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const BAD_TYPEID_VTABLE: u32 = 0x010f_1fd0;
    e.mem.set_u32(this.addr(), BAD_TYPEID_VTABLE);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_79a1,
        crate::crt::misc2::exception_destructor(e, crate::word_as(this))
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

// Typed from 00ec7d40
pub fn object_get_2(_e: &mut Engine, value: i32) -> i32 {
    if value >= 0 {
        value
    } else {
        value.wrapping_neg()
    }
}

// Typed from 00ed417e
pub fn initialize_globals_6(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x0127_1a90;
    const VALUE: i32 = -3;
    if e.mem.u32(GLOBAL) == 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ed_3fe4,
            crate::crt::locale3::setmbcp(
                e,
                crate::word_as(u32::from_ne_bytes((VALUE).to_ne_bytes()))
            )
        );
        e.mem.set_u32(GLOBAL, 1);
    }
    0
}

// Typed from 00ee6236
pub fn get_fmode(e: &mut Engine, mode: Ptr) -> u32 {
    const VALUE: u32 = 0x16;
    const FMODE: u32 = 0x0127_08dc;
    if mode.is_null() {
        let error =
            engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_85e3, crate::crt::math::errno(e))
                .addr();
        e.mem.set_u32(error, VALUE);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_7c30,
            crate::crt::runtime::fn_00ec7c30(e, 0u32, 0u32, 0u32, 0u32, 0u32)
        );
        return VALUE;
    }
    let value = e.mem.u32(FMODE);
    e.mem.set_u32(mode.addr(), value);
    0
}

// Typed from 00ee626f
pub fn invalid_handle_value_initialize_globals(e: &mut Engine) {
    const CONOUT_NAME: u32 = 0x0110_08b4;
    const RECORD: u32 = 0x4000_0000;
    const ARGUMENT: u32 = 3;
    const CONSOLE_OUTPUT_HANDLE: u32 = 0x011c_2f74;
    let handle = e
        .call(
            0x00fd_f088,
            &args![CONOUT_NAME, RECORD, ARGUMENT, 0u32, ARGUMENT, 0u32, 0u32],
        )
        .u32();
    e.mem.set_u32(CONSOLE_OUTPUT_HANDLE, handle);
}

// Typed from 00ee6c1b
pub fn strdup(e: &mut Engine, source: Ptr) -> Ptr {
    if source.is_null() {
        return Ptr::<()>::NULL;
    }
    let size = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_6130,
        crate::crt::string::strlen(e, crate::word_as(source))
    )
    .wrapping_add(1);
    let copy = e.call(0x00ec_d1c7, &args![size]).u32();
    if copy == 0 {
        return Ptr::<()>::NULL;
    }
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_65a6,
        crate::crt::string_b::strcpy_s(
            e,
            crate::word_as(copy),
            crate::word_as(size),
            crate::word_as(source)
        )
    ))
    .u32()
        != 0
    {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_7b08,
            crate::crt::unplaced_b_g5::invoke_watson(
                e,
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
    }
    Ptr::<()>::new(copy)
}

// Typed from 00fb5f40
pub fn initialize_globals_7(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x0101_6248;
    const GLOBAL_2: u32 = 0x011a_b5a4;
    const GLOBAL_3: u32 = 0x011a_b5b0;
    const GLOBAL_4: u32 = 0x011a_b59c;
    const GLOBAL_5: u32 = 0x011a_b598;
    const GLOBAL_6: u32 = 0x011a_b5ac;
    const GLOBAL_7: u32 = 0x011a_b5a8;
    const RECORD: u32 = 0x011a_b598;
    let a = engine_core::x87::x87_quiet_bits(e.mem.u32(GLOBAL));
    let one = 1.0f32.to_bits();
    let zero = 0.0f32.to_bits();
    e.mem.set_u32(GLOBAL_2, one);
    e.mem.set_u32(GLOBAL_3, a);
    e.mem.set_u32(GLOBAL_4, zero);
    e.mem.set_u32(GLOBAL_5, zero);
    e.mem.set_u32(GLOBAL_6, a);
    e.mem.set_u32(GLOBAL_7, one);
    engine_core::typed_call!(crate::geometry::FAMILY, 0x00a8_8cd0, crate::geometry::nimain_transform::matrix_update(e, crate::word_as(RECORD)); registers RECORD).u32()
}

// Typed from 00fbffc0
pub fn initialize_globals_8(e: &mut Engine) {
    const GLOBAL: u32 = 0x010d_6ae4;
    const GLOBAL_2: u32 = 0x011b_7b89;
    let one = e.mem.u32(GLOBAL) == 1;
    e.mem.set_u8(GLOBAL_2, u8::from(one));
}

// Typed from 00fc7490
pub fn interlocked_increment_initialize_globals(e: &mut Engine) {
    const GLOBAL: u32 = 0x011f_49e0;
    const EMPTY: u32 = 0x0109_b220;
    const STEP: u32 = 8;
    const GLOBAL_2: u32 = 0x0126_f750;
    const ARGUMENT: u32 = 0x00fd_e370;
    let data = e.mem.u32(GLOBAL);
    if data != e.mem.u32(EMPTY) {
        e.call(0x00fd_f1c0, &args![data.wrapping_sub(STEP)]);
    }
    let data = e.mem.u32(GLOBAL);
    e.mem.set_u32(GLOBAL_2, data);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT))
    );
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_0700, initialize_offset(Ptr)),
        entry!(0x0080_09d0, set_offset(Ptr)),
        entry!(
            0x0080_2220,
            set_body_part_enabled_invoke_set_body_part_enabled(Ptr, u32, u32, u8)
        ),
        entry!(0x0080_2260, invoke_biped_entry(Ptr, u32, u32, u8)),
        entry!(0x0080_41c0, update_form_type(Ptr, u32)),
        entry!(0x0083_da30, object_get(Ptr, u32) -> u32),
        entry!(0x0083_de40, test_callee(Ptr) -> bool),
        entry!(0x0083_de60, get_limit(Ptr) -> bool),
        entry!(0x0083_dea0, query_callee(Ptr) -> u32),
        entry!(0x0084_4c90, update_should_shrink(Ptr, u32, u8)),
        entry!(0x0084_4fc0, query_step(Ptr, u32) -> u32),
        entry!(0x0084_b630, query_free_sized(Ptr, u32, u32) -> u32),
        entry!(0x0084_fd30, initialize_globals()),
        entry!(0x0084_fec0, invoke_string_copy(Ptr, u32, u32)),
        entry!(0x0085_2700, get_offset(Ptr) -> bool),
        entry!(0x0085_27d0, initialize_globals_2()),
        entry!(0x0086_7090, initialize_globals_held_object()),
        entry!(0x008a_8170, query_extra_list(Ptr) -> u8),
        entry!(0x0097_e490, get_offset_2(Ptr) -> u32),
        entry!(0x009d_9f20, address_of_offset(Ptr) -> u32),
        entry!(0x009f_ce80, interlocked_decrement_destruct()),
        entry!(0x009f_ceb0, e_pointer_get_e_pointer(Ptr, Ptr) -> u32),
        entry!(0x009f_cfe0, close_handle_destruct(Ptr)),
        entry!(0x009f_d0a0, e_pointer_update_co_task_mem_alloc(Ptr, Ptr) -> u32),
        entry!(0x009f_d180, get_step(Ptr) -> u32),
        entry!(0x00a1_1ee0, bs_simple_array_update_array_resize(Ptr) -> u32),
        entry!(0x00a2_5f60, update(u32, u32, u32, u32, u32)),
        entry!(0x00a2_94f0, initialize_globals_3() -> u32),
        entry!(0x00a2_f8c0, ni_interp_controller_construct(Ptr) -> Ptr),
        entry!(0x00a3_0330, ni_interp_controller_construct_2() -> Ptr),
        entry!(0x00a4_11c0, create_blend_interpolator_query_operator_new(u32, u32, u32, u32, u32, u32) -> Ptr),
        entry!(0x00a4_11f0, ni_float_extra_data_controller_construct() -> Ptr),
        entry!(0x00a5_37f0, ni_bool_data_create_object() -> Ptr),
        entry!(0x00a5_40d0, destruct(u32, u32) -> u32),
        entry!(0x00a5_40a0, destroy_node_map(u32)),
        entry!(0x00a5_4370, remove_all_destruct(u32, u32) -> u32),
        entry!(0x00a5_4410, ni_t_array_destruct(u32, u32) -> u32),
        entry!(0x00a5_7750, ni_blend_bool_interpolator_construct(Ptr, u32, u32, u32, f32, u32) -> u32),
        entry!(0x00a5_f1e0, ni_vertex_color_property_construct(u32) -> u32),
        entry!(0x00a5_f4d0, ni_z_buffer_property_construct(u32) -> u32),
        entry!(0x00a5_f7b0, ni_source_texture_construct(Ptr)),
        entry!(0x00a5_f860, interlocked_decrement_initialize(Ptr, Ptr) -> Ptr),
        entry!(
            0x00a6_e960,
            ni_default_av_object_palette_invoke_map_remove_all(Ptr)
        ),
        entry!(0x00a6_ea00, remove_all_destruct_2(u32, u32) -> u32),
        entry!(0x00a7_24e0, ni_additional_geometry_data_ni_agd_data_block(Ptr, u32) -> Ptr),
        entry!(0x00a7_5ec0, ni_tri_strips_data_install_table_and_call() -> u32),
        entry!(0x00a7_b790, ni_tri_shape_data_create_object() -> Ptr),
        entry!(0x00a8_1760, ni_tri_shape_dynamic_data_install_table_and_call() -> u32),
        entry!(0x00a9_9950, ni_extra_data_destruct(u32) -> u32),
        entry!(0x00a9_9980, ni_extra_data_construct(u32, u32, u32) -> u32),
        entry!(0x00a9_9a10, ni_integers_extra_data_install_table_and_call() -> u32),
        entry!(0x00a9_9cd0, ni_integer_extra_data_construct() -> Ptr),
        entry!(0x00a9_aea0, ni_bsp_node_construct() -> u32),
        entry!(0x00aa_02b0, destruct_2(u32, u32) -> u32),
        entry!(0x00aa_0390, construct(Ptr) -> Ptr),
        entry!(0x00aa_0ff0, get_offset_3(u32) -> bool),
        entry!(0x00aa_1a70, initialize_callback_slot(u32)),
        entry!(0x00aa_1a90, ni_file_get_seek_origin(u32, u32) -> u32),
        entry!(0x00aa_3530, swap_eight_byte_records(u32, u32) -> u32),
        entry!(0x00aa_a5b0, abstract_heap_destruct(u32, u32) -> u32),
        entry!(0x00aa_a5e0, initialize_block_free_previous(Ptr)),
        entry!(0x00ad_5e20, query(u32, u32, u32, u32) -> u32),
        entry!(0x00ad_6990, invoke_string_npos(u32, u32)),
        entry!(0x00ae_8010, remove_tail_update_free_node(Ptr) -> u32),
        entry!(
            0x00af_ea20,
            bs_simple_array_update_move_words(Ptr, u32, u32)
        ),
        entry!(0x00af_f060, flush_file_buffers_query_flush_file_buffers(Ptr) -> u32),
        entry!(0x00b4_6170, get_stream_state(u32) -> i32),
        entry!(0x00b4_6990, get_stream_state_2(u32, u32, u32) -> i32),
        entry!(0x00b4_6b00, query_bound(u32, u32) -> u32),
        entry!(0x00b4_dea0, get_shift(u32) -> u32),
        entry!(0x00b4_f510, initialize_globals_4()),
        entry!(0x00b4_f530, read_global() -> u32),
        entry!(0x00b4_f570, initialize_globals_cleared_word()),
        entry!(0x00b7_9930, update_release_target(Ptr)),
        entry!(
            0x00b7_9950,
            ni_pointer_update_import_interlocked_decrement(Ptr, Ptr)
        ),
        entry!(0x00ba_8690, destruct_3(Ptr, u32) -> Ptr),
        entry!(0x00ba_86c0, clarify_shader_update_update_properties(Ptr, u32, u32, u32) -> u32),
        entry!(0x00bc_3040, set_inner(Ptr, u32)),
        entry!(0x00bc_3350, destruct_4(Ptr, u32) -> Ptr),
        entry!(0x00bc_3800, volumetric_fog_shader_property_destruct(Ptr, u32) -> Ptr),
        entry!(0x00bc_3930, volumetric_fog_shader_property_test_color_compare(Ptr, u32) -> bool),
        entry!(0x00be_08c0, invoke_get_property(Ptr, Ptr)),
        entry!(0x00c0_4d60, is_active_get_offset(Ptr) -> bool),
        entry!(0x00c0_4d80, initialize_offset_2(Ptr, u8)),
        entry!(0x00c0_5350, is_active_get_bool(Ptr) -> bool),
        entry!(0x00c0_5870, fld1_get(Ptr) -> f32),
        entry!(0x00c0_5880, ni_rtti_construct(Ptr) -> Ptr),
        entry!(0x00c0_58c0, destruct_5(Ptr, u32) -> Ptr),
        entry!(0x00c0_bb20, initialize_offset_3(Ptr, Ptr, Ptr)),
        entry!(0x00c1_a2f0, query_call(Ptr, u32) -> u32),
        entry!(0x00c1_a450, destruct_6(Ptr, u32) -> Ptr),
        entry!(0x00c1_ad50, initialize(Ptr) -> Ptr),
        entry!(0x00c3_12a0, interlocked_decrement_destruct_2(Ptr) -> u32),
        entry!(0x00c6_5710, attach_point_array_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x00c6_5760, attach_point_array_ctor(Ptr, u16, u16) -> Ptr),
        entry!(0x00ca_9580, construct_2(Ptr, u32, u32) -> Ptr),
        entry!(0x00ca_9610, hkp_character_context_construct(Ptr, u32, u32, u32) -> u32),
        entry!(0x00ca_9840, set_offset_2(Ptr, u32)),
        entry!(0x00ca_bfd0, invoke_proxy_fill_info(Ptr, Ptr)),
        entry!(0x00ca_c860, get_offset_5(Ptr) -> f32),
        entry!(0x00cb_f3c0, hk_array_clear(Ptr)),
        entry!(0x00cc_1710, destruct_7(Ptr, u32) -> Ptr),
        entry!(0x00cc_19e0, destruct_8(Ptr, u32) -> Ptr),
        entry!(0x00cf_4190, bhk_position_constraint_motor_ctor(Ptr) -> Ptr),
        entry!(0x00d2_13d0, get_step_2(Ptr) -> Ptr),
        entry!(0x00d5_4960, hk_scaled_mopp_bv_tree_shape_destruct(Ptr)),
        entry!(0x00d5_4d70, get_offset_6(Ptr) -> f32),
        entry!(0x00d5_4db0, get_offset_7(Ptr) -> f32),
        entry!(0x00d5_4dd0, get_offset_8(Ptr) -> f32),
        entry!(0x00d5_a4e0, destroy_and_free_sized_block(Ptr, u8) -> Ptr),
        entry!(0x00e7_e7a0, destruct_9(Ptr, u8) -> Ptr),
        entry!(0x00e7_ed80, initialize_globals_5()),
        entry!(0x00e8_03f0, memory_manager_initialize_globals()),
        entry!(0x00e9_8b10, destruct_10(Ptr, u32) -> Ptr),
        entry!(0x00ec_3020, ni_t_map_base_construct(Ptr, u32) -> Ptr),
        entry!(0x00ec_3192, destruct_11(Ptr, u32) -> Ptr),
        entry!(0x00ec_32e3, lockit_ctor(Ptr, i32) -> Ptr),
        entry!(0x00ec_330b, destruct_12(Ptr)),
        entry!(0x00ec_3437, at_module_exit(u32)),
        entry!(0x00ec_34da, set_global_locale(u32)),
        entry!(0x00ec_35d7, locinfo_dtor(Ptr) -> u32),
        entry!(0x00ec_38a9, getctype(Ptr) -> Ptr),
        entry!(0x00ec_3b9a, query_atexit() -> u32),
        entry!(0x00ec_3bda, get_shift_2(u32) -> u32),
        entry!(0x00ec_3cdf, unwind_nested_frames(Ptr, Ptr)),
        entry!(0x00ec_3f87, create_frame_info(Ptr, u32) -> Ptr),
        entry!(0x00ec_408c, security_check_cookie(u32)),
        entry!(0x00ec_7ad2, bad_typeid_deleting_dtor(Ptr, u32) -> Ptr),
        entry!(0x00ec_7d40, object_get_2(i32) -> i32),
        entry!(0x00ed_417e, initialize_globals_6() -> u32),
        entry!(0x00ee_6236, get_fmode(Ptr) -> u32),
        entry!(0x00ee_626f, invalid_handle_value_initialize_globals()),
        entry!(0x00ee_6c1b, strdup(Ptr) -> Ptr),
        entry!(0x00fb_5f40, initialize_globals_7() -> u32),
        entry!(0x00fb_ffc0, initialize_globals_8()),
        entry!(0x00fc_7490, interlocked_increment_initialize_globals()),
    ]
}
