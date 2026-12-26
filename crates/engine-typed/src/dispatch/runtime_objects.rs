// The functions at 00b43db0 to 00b4dea0 are an altered version of zlib 1.2.1, Copyright (C)
// 1995-2003 Jean-loup Gailly and Mark Adler, zlib licence: see ../../LICENSE-zlib.

use super::components::{
    component_enter, component_leave, component_memory_free, component_reader_alignment,
};
use crate::native::Real;
use engine_core::{args, entry, AbiFn, Engine, Ptr};

fn component_clone_with(e: &mut Engine, this: u32, cloning: u32, vtable: u32) -> u32 {
    const CONTROLLER_SIZE: u32 = 0x38;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(CONTROLLER_SIZE))
    );
    let clone = if block == 0 {
        0u32
    } else {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a5_7640,
            crate::dispatch::lifecycle::ni_float_interp_controller_construct(
                e,
                crate::word_as(block)
            )
        );
        e.mem.set_u32(block, vtable);
        block
    };
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a5_7620,
        crate::dispatch::forward::forward_28(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(cloning)
        )
    );
    clone
}

fn component_release_pointer(e: &mut Engine, object: u32) {
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 4;
    if (object != 0) && (e.call(0x00fd_f1c4, &args![object + FIELD_4]).u32() == 0) {
        e.vcall(object, SLOT, &args![]);
    }
}

fn component_owner_stage(e: &mut Engine, owner: u32, index: u32) -> u32 {
    const STEP: u32 = 0x24;
    const VALUE: u32 = 4;
    let stages = e.mem.u32(owner.wrapping_add(STEP));
    e.mem.u32(stages.wrapping_add(VALUE * index))
}

fn component_bump(e: &mut Engine, addr: u32) {
    let count = e.mem.u32(addr);
    e.mem.set_u32(addr, count.wrapping_add(1));
}

// Typed from 00802a20
pub fn query_compare(e: &mut Engine, this: Ptr, name: u32) -> i32 {
    const FIELD_14: u32 = 0x14;
    const STRIDE: u32 = 0x44;
    const STEP: u32 = 0x20;
    const ARGUMENT: u32 = 0x40;
    const FIELD_1: i32 = 1;
    let at = this.addr();
    let mut found = -1;
    let mut i = 0i32;
    while (i < e.mem.i32(at + FIELD_14)) && (found == (-1)) {
        let entry = at
            .wrapping_add((u32::from_ne_bytes(i.to_ne_bytes())).wrapping_mul(STRIDE))
            .wrapping_add(STEP);
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_64f0,
            crate::game_update::tes_helpers::strnicmp(
                e,
                crate::word_as(name),
                crate::word_as(entry),
                crate::word_as(ARGUMENT)
            )
        ))
        .u32()
            == 0
        {
            found = i;
        }
        i += FIELD_1;
    }
    found
}

// Typed from 008c71d0
pub fn destruct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_18: u32 = 0x18;
    const ARGUMENT: u32 = 0xc;
    const ARGUMENT_2: u32 = 3;
    const ELEMENT_CONSTRUCTOR: u32 = 0x008c_7250;
    const ELEMENT_DESTRUCTOR: u32 = 0x008c_7270;
    const COUNT: u32 = 3;
    const STRIDE: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_8C: u32 = 0x8c;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_90: u32 = 0x90;
    const FIELD_6C: u32 = 0x6c;
    let base = this.addr();
    e.call(
        0x00ec_782f,
        &args![
            base + FIELD_18,
            ARGUMENT,
            ARGUMENT_2,
            ELEMENT_CONSTRUCTOR,
            ELEMENT_DESTRUCTOR
        ],
    );
    for index in 0..COUNT {
        e.mem.set_u32(base + index * STRIDE, 0);
        e.mem.set_u32((base + FIELD_C) + index * STRIDE, 0);
    }
    e.mem.set_u32(base + FIELD_8C, base + FIELD_3C);
    e.mem.set_u32(base + FIELD_90, base + FIELD_6C);
    this
}

// Typed from 00987820
pub fn invoke_member_count(e: &mut Engine, this: Ptr, actor: u32) {
    const SLOT: u32 = 0x428;
    const FIELD_1: u32 = 1;
    const SLOT_2: u32 = 0x100;
    let count = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_0890,
        crate::ai::methods::bs_simple_array_get_offset(e, crate::word_as(this))
    );
    let mut i = 0u32;
    while i < count {
        let member = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_3600,
            crate::ai::methods::highprocess_query_offset(
                e,
                crate::word_as(this),
                crate::word_as(i)
            )
        );
        let controller = e.vcall(member, SLOT, &args![]).u32();
        if controller != 0 {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0098_0a30,
                crate::ai::combat_decisions::notify_actor_detected(
                    e,
                    crate::word_as(controller),
                    crate::word_as(actor)
                )
            );
        }
        i += FIELD_1;
    }
    if e.vcall(actor, SLOT_2, &args![]).bool() {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_6500,
            crate::ai::combat_roster::remove_target(e, crate::word_as(this), crate::word_as(actor))
        );
    }
}

// Typed from 009f98e0
pub fn trespass_package_update_package_init_load_game(e: &mut Engine, this: Ptr, data: u32) {
    const FIELD_88: u32 = 0x88;
    const FIELD_8C: u32 = 0x8c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_9a90,
        crate::forms::package_save::init_load_game(e, crate::word_as(this), crate::word_as(data))
    );
    for at in [FIELD_88, FIELD_8C] {
        let held = e.mem.u32(this.addr().wrapping_add(at));
        let value = if held != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(held))
            )
        } else {
            0u32
        };
        e.mem.set_u32(this.addr().wrapping_add(at), value);
    }
}

// Typed from 009f9bb0
pub fn copy_media_type(e: &mut Engine, target: Ptr, source: Ptr) -> u32 {
    const WORD: u32 = 4;
    const MEDIA_TYPE_SIZE: u32 = 0x48;
    const FORMAT_SIZE: u32 = 0x40;
    const FORMAT_BLOCK: u32 = 0x44;
    const E_OUTOFMEMORY: u32 = 0x8007_000e;
    const UNKNOWN: u32 = 0x3c;
    const ADD_REF: u32 = 4;
    for i in 0..MEDIA_TYPE_SIZE / WORD {
        let offset = WORD * i;
        let word = e.mem.u32(source.addr().wrapping_add(offset));
        e.mem.set_u32(target.addr().wrapping_add(offset), word);
    }
    let size = e.mem.u32(source.addr().wrapping_add(FORMAT_SIZE));
    if size != 0 {
        let block = e.call(0x00fd_f460, &args![size]).u32();
        e.mem
            .set_u32(target.addr().wrapping_add(FORMAT_BLOCK), block);
        if block == 0 {
            e.mem.set_u32(target.addr().wrapping_add(FORMAT_SIZE), 0);
            return E_OUTOFMEMORY;
        }
        let format = e.mem.u32(source.addr().wrapping_add(FORMAT_BLOCK));
        let length = e.mem.u32(target.addr().wrapping_add(FORMAT_SIZE));
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(block),
                crate::word_as(format),
                crate::word_as(length)
            )
        );
    }
    let unknown = e.mem.u32(target.addr().wrapping_add(UNKNOWN));
    if unknown != 0 {
        e.vcall(unknown, ADD_REF, &args![]);
    }
    0
}

// Typed from 009f9d60
pub fn e_pointer_get_e_pointer(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    const E_POINTER: u32 = 0x8000_4003;
    const COUNT: u32 = 4;
    const VALUE: u32 = 0x1c;
    const VALUE_2: u32 = 4;
    if out.is_null() {
        return E_POINTER;
    }
    for i in 0..COUNT {
        let w = {
            let offset = VALUE + VALUE_2 * i;
            e.mem.u32(this.addr().wrapping_add(offset))
        };
        {
            let offset = VALUE_2 * i;
            e.mem.set_u32(out.addr().wrapping_add(offset), w)
        };
    }
    0
}

// Typed from 009fa580
pub fn c_media_sample_query_interface_id(e: &mut Engine, this: Ptr, id: Ptr, out: Ptr) -> u32 {
    const INTERFACE_ID: u32 = 0x0109_3bdc;
    const INTERFACE_ID_2: u32 = 0x0109_3bcc;
    const INTERFACE_ID_3: u32 = 0x0109_3f14;
    const E_NOINTERFACE: u32 = 0x8000_4002;
    for own in [INTERFACE_ID, INTERFACE_ID_2, INTERFACE_ID_3] {
        if engine_core::typed_call!(crate::dispatch::FAMILY, 0x009f_9980, crate::dispatch::unplaced_b_g1::directshow::guid_equal(e, id, Ptr::<()>::new(own)); inline)
            != 0
        {
            return engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x009f_ceb0,
                crate::dispatch::methods::e_pointer_get_e_pointer(
                    e,
                    crate::word_as(this),
                    crate::word_as(out)
                )
            );
        }
    }
    E_NOINTERFACE
}

// Typed from 009fbe40
pub fn c_enum_media_types_update_argument(e: &mut Engine, this: Ptr, count: u32) -> u32 {
    const ARGUMENT: u32 = 8;
    const SLOT: u32 = 0x10;
    const ARGUMENT_2: u32 = 0xc;
    const VFW_E_ENUM_OUT_OF_SYNC: u32 = 0x8004_0203;
    const ARGUMENT_3: u32 = 4;
    const FRAME_BYTES: u32 = 0x48;
    const SLOT_2: u32 = 0x34;
    if count == 0 {
        return 0;
    }
    let pin = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    if e.vcall(pin, SLOT, &args![]).u32() != e.mem.u32(this.addr().wrapping_add(ARGUMENT_2)) {
        return VFW_E_ENUM_OUT_OF_SYNC;
    }
    let position = e
        .mem
        .u32(this.addr().wrapping_add(ARGUMENT_3))
        .wrapping_add(count);
    e.mem
        .set_u32(this.addr().wrapping_add(ARGUMENT_3), position);
    e.with_stack(FRAME_BYTES, |e, media_type| {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009f_9c70,
            crate::dispatch::operations::construct_2(e, crate::word_as(media_type))
        );
        let pin = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
        let at = e
            .mem
            .u32(this.addr().wrapping_add(ARGUMENT_3))
            .wrapping_sub(1);
        let hr = e.vcall(pin, SLOT_2, &args![at, media_type]).u32();
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009f_9c60,
            crate::dispatch::operations::destruct_3(e, crate::word_as(media_type))
        );
        u32::from(hr != 0)
    })
}

// Typed from 009fc5a0
pub fn construct_named_filter(
    e: &mut Engine,
    this: Ptr,
    name: Ptr,
    outer: Ptr,
    lock: Ptr,
    class_id: Ptr,
    _unused_5: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x14;
    const ARGUMENT_2: u32 = 0x18;
    const ARGUMENT_3: u32 = 0x20;
    const ARGUMENT_4: u32 = 0x24;
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    const VALUE_2: u32 = 0x28;
    const ARGUMENT_5: u32 = 0x38;
    const ARGUMENT_6: u32 = 0x3c;
    const ARGUMENT_7: u32 = 0x40;
    const ARGUMENT_8: u32 = 0x44;
    const ARGUMENT_9: u32 = 0x48;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_cee0,
        crate::dispatch::operations::construct_3(
            e,
            crate::word_as(this),
            crate::word_as(name),
            crate::word_as(outer)
        )
    );
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), 0);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), 0);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_3), 0);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_4), 0);
    for i in 0..COUNT {
        let w = {
            let offset = VALUE * i;
            e.mem.u32(class_id.addr().wrapping_add(offset))
        };
        {
            let offset = VALUE_2 + VALUE * i;
            e.mem.set_u32(this.addr().wrapping_add(offset), w)
        };
    }
    {
        let value = lock.addr();
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_5), value)
    };
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_6), 0);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_7), 0);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_8), 0);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_9), 1);
    this
}

// Typed from 009fc6d0
pub fn c_enum_pins_update_operator_new(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    const E_POINTER: u32 = 0x8000_4003;
    const ARGUMENT: u32 = 0xc;
    const SLOT: u32 = 0x14;
    const ARGUMENT_2: u32 = 0x10;
    const VFW_E_ENUM_OUT_OF_SYNC: u32 = 0x8004_0203;
    const ARGUMENT_3: u32 = 0x30;
    const E_OUTOFMEMORY: u32 = 0x8007_000e;
    if out.is_null() {
        return E_POINTER;
    }
    let filter = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    if e.vcall(filter, SLOT, &args![]).u32() != e.mem.u32(this.addr().wrapping_add(ARGUMENT_2)) {
        e.mem.set_u32(out.addr(), 0);
        return VFW_E_ENUM_OUT_OF_SYNC;
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_3))
    )
    .addr();
    let made = if block != 0 {
        let filter = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009f_c600,
            crate::dispatch::runtime_objects::c_enum_pins_construct(
                e,
                crate::word_as(Ptr::<()>::new(block)),
                crate::word_as(Ptr::<()>::new(filter)),
                crate::word_as(this)
            ); inline))
        .ptr::<()>()
        .addr()
    } else {
        0u32
    };
    e.mem.set_u32(out.addr(), made);
    if made == 0 {
        E_OUTOFMEMORY
    } else {
        0
    }
}

// Typed from 009fc7e0
pub fn c_enum_media_types_update_operator_new(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    const E_POINTER: u32 = 0x8000_4003;
    const ARGUMENT: u32 = 8;
    const SLOT: u32 = 0x10;
    const ARGUMENT_2: u32 = 0xc;
    const VFW_E_ENUM_OUT_OF_SYNC: u32 = 0x8004_0203;
    const ARGUMENT_3: u32 = 0x14;
    const E_OUTOFMEMORY: u32 = 0x8007_000e;
    if out.is_null() {
        return E_POINTER;
    }
    let pin = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    if e.vcall(pin, SLOT, &args![]).u32() != e.mem.u32(this.addr().wrapping_add(ARGUMENT_2)) {
        e.mem.set_u32(out.addr(), 0);
        return VFW_E_ENUM_OUT_OF_SYNC;
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_3))
    )
    .addr();
    let made = if block != 0 {
        let pin = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009f_c780,
            crate::dispatch::runtime_objects::c_enum_media_types_construct(
                e,
                crate::word_as(Ptr::<()>::new(block)),
                crate::word_as(Ptr::<()>::new(pin)),
                crate::word_as(this)
            ); inline))
        .ptr::<()>()
        .addr()
    } else {
        0u32
    };
    e.mem.set_u32(out.addr(), made);
    if made == 0 {
        E_OUTOFMEMORY
    } else {
        0
    }
}

// Typed from 009fe500
pub fn wait_for_multiple_objects_update_wait_for_multiple_objects(
    e: &mut Engine,
    this: Ptr,
) -> u32 {
    const FRAME_BYTES: u32 = 8;
    const ARGUMENT: u32 = 0x7c;
    const ARGUMENT_2: u32 = 0x68;
    const STEP: u32 = 4;
    const ARGUMENT_3: u32 = 2;
    e.with_stack(FRAME_BYTES, |e, handles| {
        let stop = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
        let work = e.mem.u32(this.addr().wrapping_add(ARGUMENT_2));
        e.mem.set_u32(handles.addr(), stop);
        e.mem.set_u32(handles.addr().wrapping_add(STEP), work);
        while e
            .call(0x00fd_f108, &args![ARGUMENT_3, handles, 0u32, u32::MAX])
            .u32()
            == 1
        {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x009f_e420,
                crate::dispatch::runtime_objects::set_event_update_set_event(e, crate::word_as(this)); inline);
        }
    });
    0
}

// Typed from 00a22bf0
pub fn invoke_offset(e: &mut Engine, this: u32) {
    const FIELD_4: u32 = 4;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_30: u32 = 0x30;
    const SLOT: u32 = 0x20;
    const SLOT_2: u32 = 8;
    const FIELD_8: u32 = 8;
    const FIELD_1B84: u32 = 0x1b84;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    if (e.mem.u32(this + FIELD_4) & 1) != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a2_52d0,
            crate::dispatch::unplaced_b_g2::controls_set_joysticks_enabled(
                e,
                crate::word_as(this),
                0u8
            )
        );
    }
    for device in [FIELD_2C, FIELD_30] {
        if e.mem.u32(this + device) != 0 {
            let object = e.mem.u32(this + device);
            e.vcall(object, SLOT, &args![]);
            let object = e.mem.u32(this + device);
            e.vcall(object, SLOT_2, &args![]);
        }
    }
    let direct_input = e.mem.u32(this + FIELD_8);
    e.vcall(direct_input, SLOT_2, &args![]);
    if e.mem.u32(this + FIELD_1B84) != 0 {
        let block = e.mem.u32(this + FIELD_1B84);
        e.call(0x00aa_4060, &args![MEMORY_MANAGER, block]);
    }
}

// Typed from 00a237b0
pub fn controls_clear_keystrokes(e: &mut Engine, this: Ptr) -> u32 {
    const KEYBOARD_DEVICE: u32 = 0x2c;
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0x28;
    const ARGUMENT: u32 = 0x14;
    let keyboard = (Ptr::<()>::new(e.mem.u32(this.byte_add(KEYBOARD_DEVICE).addr()))).addr();
    if keyboard == 0 {
        return this.addr();
    }
    e.with_stack(FRAME_BYTES, |e, count| {
        e.mem.set_u32(count.addr(), u32::MAX);
        e.vcall(keyboard, SLOT, &args![ARGUMENT, 0u32, count, 0u32])
            .u32()
    })
}

// Typed from 00a25810
pub fn clear(e: &mut Engine, this: u32) {
    const FIELD_1B88: u32 = 0x1b88;
    const FRAME_BYTES: u32 = 4;
    const FIELD_2: u32 = 2;
    const FIELD_1B80: u32 = 0x1b80;
    const FIELD_C: u32 = 0xc;
    const FIELD_20: u32 = 0x20;
    if e.mem.u8(this + FIELD_1B88) == 0 {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, state| {
        e.mem.set_u16(state.addr(), 0);
        e.mem.set_u16(state.addr() + FIELD_2, 0);
        let object = e.mem.u32(this + FIELD_1B80);
        e.mem.set_u32(object + FIELD_C, 0);
        e.mem.set_u32(object + FIELD_20, 0);
        e.call(0x00ee_820a, &args![0u32, state.addr()]);
    });
}

// Typed from 00a269f0
pub fn x_input_set_state_update_frame_bytes(e: &mut Engine, this: u32, value: i32) {
    const FRAME_BYTES: u32 = 4;
    const FIELD_2: u32 = 2;
    if value < 1 {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, state| {
        let state = state.addr();
        e.mem.set_u16(state, 0);
        e.mem.set_u16(state + FIELD_2, 0);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a2_6520,
            crate::dispatch::unplaced_b_g1::input_rumble::rumble_step_channel(
                e,
                this,
                0u32,
                state,
                u32::from_ne_bytes(value.to_ne_bytes())
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a2_6520,
            crate::dispatch::unplaced_b_g1::input_rumble::rumble_step_channel(
                e,
                this,
                1u32,
                state,
                u32::from_ne_bytes(value.to_ne_bytes())
            )
        );
        let user = e.mem.u32(this);
        e.call(0x00ee_820a, &args![user, state]);
    });
}

// Typed from 00a29690
pub fn ni_color_key_initialize_offset(
    e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    result: u32,
) {
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const DEFAULT_COLOR: u32 = 0x011a_9bd0;
    for offset in [FIELD_0, FIELD_4, FIELD_8, FIELD_C] {
        let word = e.mem.u32(DEFAULT_COLOR + offset);
        e.mem.set_u32(result + offset, word);
    }
}

// Typed from 00a30640
pub fn update_make_handle(e: &mut Engine, this: Ptr) {
    const COUNT: u32 = 5;
    const VALUE: u32 = 4;
    const NO_STRING_HANDLE: u32 = 0x0109_b220;
    const STEP: u32 = 8;
    for i in 0..COUNT {
        let slot = this.addr() + VALUE * i;
        let old = e.mem.u32(slot);
        if old == 0 {
            continue;
        }
        let handle = e.call(0x00a5_b690, &args![0u32]).u32();
        e.mem.set_u32(slot, handle);
        if old != e.mem.u32(NO_STRING_HANDLE) {
            e.call(0x00fd_f1c4, &args![old.wrapping_sub(STEP)]);
        }
    }
}

// Typed from 00a30700
pub fn delete_this_release(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    const FIELD_0: u32 = 0;
    const REF_COUNT_OFFSET: u32 = 4;
    const SLOT: u32 = 4;
    for off in [FIELD_4, FIELD_0] {
        let object = e.mem.u32(this.addr() + off);
        if object == 0 {
            continue;
        }
        let count = e.call(0x00fd_f1c4, &args![object + REF_COUNT_OFFSET]).u32();
        if count == 0 {
            e.vcall(object, SLOT, &args![]);
        }
    }
}

// Typed from 00a5b4b0
pub fn ni_t_array_update_array_set_size(e: &mut Engine, this: Ptr, value: Ptr) -> u32 {
    const M_US_SIZE: u32 = 0xa;
    const M_P_BASE: u32 = 4;
    const STRIDE: u32 = 4;
    const M_US_E_SIZE: u32 = 0xc;
    const M_US_MAX_SIZE: u32 = 8;
    const M_US_GROW_BY: u32 = 0xe;
    let element = e.mem.u32(value.addr());
    if element == 0 {
        return u32::MAX;
    }
    let size = u32::from(e.mem.u16(this.byte_add(M_US_SIZE).addr()));
    let base = e.mem.u32(this.byte_add(M_P_BASE).addr());
    for index in 0..size {
        let slot = base.wrapping_add(index.wrapping_mul(STRIDE));
        if e.mem.u32(slot) == 0 {
            e.mem.set_u32(slot, element);
            let entries = e.mem.u16(this.byte_add(M_US_E_SIZE).addr());
            e.mem
                .set_u16(this.byte_add(M_US_E_SIZE).addr(), entries.wrapping_add(1));
            return index;
        }
    }
    if size >= u32::from(e.mem.u16(this.byte_add(M_US_MAX_SIZE).addr())) {
        let grow_by = u32::from(e.mem.u16(this.byte_add(M_US_GROW_BY).addr()));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_ad30,
            crate::ai::run_0096ad00::fn_0096ad30(
                e,
                crate::word_as(this),
                crate::word_as(grow_by.wrapping_add(size))
            )
        );
    }
    engine_core::typed_call!(
        crate::process::FAMILY,
        0x0096_ae90,
        crate::process::array::set_element(
            e,
            crate::word_as(this),
            crate::word_as(size),
            crate::word_as(value)
        )
    );
    size
}

// Typed from 00a62110
pub fn initialize_globals_count(e: &mut Engine) {
    const COUNT: u32 = 0x11;
    const COPY_SOURCE: u32 = 0x011a_a2a0;
    const VALUE: u32 = 4;
    const COPY_DESTINATION: u32 = 0x011f_4600;
    for index in 0..COUNT {
        let word = e.mem.u32(COPY_SOURCE + VALUE * index);
        e.mem.set_u32(COPY_DESTINATION + VALUE * index, word);
    }
}

// Typed from 00a854c0
pub fn ni_skin_data_construct(
    e: &mut Engine,
    this: u32,
    bones: u32,
    bone_data: u32,
    transform: u32,
    vertices: u32,
) -> u32 {
    const SKIN_DATA_VTABLE: u32 = 0x0109_e574;
    const FIELD_8: u32 = 8;
    const COUNT: u32 = 0xd;
    const VALUE: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_44: u32 = 0x44;
    const FIELD_40: u32 = 0x40;
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3a0, crate::nimain::object::construct(e, crate::word_as(this)); registers this);
    e.mem.set_u32(this, SKIN_DATA_VTABLE);
    e.mem.set_u32(this + FIELD_8, 0);
    for i in 0..COUNT {
        let word = e.mem.u32(transform + VALUE * i);
        e.mem.set_u32((this + FIELD_C) + VALUE * i, word);
    }
    e.mem.set_u32(this + FIELD_44, bones);
    e.mem.set_u32(this + FIELD_40, bone_data);
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a8_53c0,
        crate::nimain::skin_data::compute_bone_bounds(
            e,
            crate::word_as(this),
            crate::word_as(vertices)
        );
        registers this, vertices
    );
    this
}

// Typed from 00a96800
pub fn destruct_2(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_4C: u32 = 0x4c;
    const RECORD: u32 = 0x010a_05e4;
    const FIELD_54: u32 = 0x54;
    const FIELD_58: u32 = 0x58;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_60: u32 = 0x60;
    const FIELD_44: u32 = 0x44;
    const FIELD_48: u32 = 0x48;
    const FIELD_64: u32 = 0x64;
    const FIELD_68: u32 = 0x68;
    let base = this.addr();
    let first = e.mem.u32(base + FIELD_4C);
    e.mem.set_u32(base, RECORD);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(first))
    );
    let word = e.mem.u32(base + FIELD_54);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(word))
    );
    let word = e.mem.u32(base + FIELD_58);
    e.call(0x00aa_4060, &args![MEMORY_MANAGER, word]);
    let word = e.mem.u32(base + FIELD_5C);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(word))
    );
    let word = e.mem.u32(base + FIELD_60);
    e.call(0x00aa_4060, &args![MEMORY_MANAGER, word]);
    for offset in [FIELD_44, FIELD_48] {
        let word = e.mem.u32(base + offset);
        if word != 0 {
            e.call(0x00aa_4060, &args![MEMORY_MANAGER, word]);
        }
    }
    for offset in [FIELD_64, FIELD_68] {
        let word = e.mem.u32(base + offset);
        if word != 0 {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00aa_10f0,
                crate::dispatch::object_callbacks::release(e, crate::word_as(word))
            );
        }
    }
    engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00a6_7c70,
        crate::geometry::lifecycle::destruct(
            e,
            crate::word_as(this)
        );
        registers this
    )
    .u32()
}

// Typed from 00aa1070
pub fn allocate_bytes(e: &mut Engine, size: u32) -> Ptr {
    const ALLOCATOR_REFERENCE: u32 = 0x011f_6080;
    const FRAME_BYTES: u32 = 8;
    const ALIGNMENT_OFFSET: u32 = 4;
    const ALIGNMENT: u32 = 4;
    const ALLOCATE: u32 = 4;
    const KIND: u32 = 5;
    let size = if size == 0 { 1u32 } else { size };
    let reference = e.mem.u32(ALLOCATOR_REFERENCE);
    let allocator = e.mem.u32(reference);
    e.with_stack(FRAME_BYTES, |e, locals| {
        e.mem.set_u32(locals.addr(), size);
        e.mem.set_u32(locals.addr() + ALIGNMENT_OFFSET, ALIGNMENT);
        e.vcall(
            allocator,
            ALLOCATE,
            &args![
                locals.addr(),
                locals.addr() + ALIGNMENT_OFFSET,
                KIND,
                0u32,
                0u32,
                u32::MAX,
                0u32
            ],
        )
        .ptr::<()>()
    })
}

// Typed from 00ad66e0
pub fn query_string_size(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    const STRING_SIZE: u32 = 0x1c;
    e.with_stack(STRING_SIZE, |e, empty| {
        let empty = empty.addr();
        engine_core::typed_call!(crate::forms::FAMILY, 0x0044_a730, crate::forms::debug_string::tidy(e, crate::word_as(empty), false, 0u32); words empty, 0u32, 0u32);
        let mut from = first;
        let mut to = dest;
        while from != last {
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00ad_6990, crate::dispatch::methods::invoke_string_npos(e, crate::word_as(to), crate::word_as(empty)));
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00ad_6bb0, crate::dispatch::runtime_objects::swap_strings(e, crate::word_as(to), crate::word_as(from)));
            to = to.wrapping_add(STRING_SIZE);
            from = from.wrapping_add(STRING_SIZE);
        }
        engine_core::typed_call!(crate::forms::FAMILY, 0x0044_a730, crate::forms::debug_string::tidy(e, crate::word_as(empty), true, 0u32); words empty, 1u32, 0u32);
        to
    })
}

// Typed from 00ad68c0
pub fn query_string_size_2(
    e: &mut Engine,
    first: u32,
    last: u32,
    dest: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    const STRING_SIZE: u32 = 0x1c;
    let mut from = first;
    let mut to = dest;
    while from != last {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00ad_6990,
            crate::dispatch::methods::invoke_string_npos(
                e,
                crate::word_as(to),
                crate::word_as(from)
            )
        );
        to = to.wrapping_add(STRING_SIZE);
        from = from.wrapping_add(STRING_SIZE);
    }
    to
}

// Typed from 00ad6bb0
pub fn swap_strings(e: &mut Engine, this: u32, other: u32) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    if this == other {
        return;
    }
    for offset in [FIELD_4, FIELD_8, FIELD_C, FIELD_10] {
        let mine = e.mem.u32(this + offset);
        let theirs = e.mem.u32(other + offset);
        e.mem.set_u32(this + offset, theirs);
        e.mem.set_u32(other + offset, mine);
    }
    for offset in [FIELD_14, FIELD_18] {
        let mine = e.mem.u32(this + offset);
        let theirs = e.mem.u32(other + offset);
        e.mem.set_u32(this + offset, theirs);
        e.mem.set_u32(other + offset, mine);
    }
}

// Typed from 00af3bd0
pub fn query_name_buffer(e: &mut Engine, text: Ptr, pattern: Ptr) -> u32 {
    const NAME_BUFFER: u32 = 0x108;
    e.with_stack(NAME_BUFFER, |e, text_name| {
        e.inline_helper()
            .call(0x00af_4070, &engine_core::args![text_name, text]);
        e.with_stack(NAME_BUFFER, |e, pattern_name| {
            e.inline_helper()
                .call(0x00af_4070, &engine_core::args![pattern_name, pattern]);
            u32::from(
                engine_core::typed_call!(
                    super::FAMILY,
                    0x00af_3c40,
                    super::unplaced_b_g4_a::fn_00af3c40(e, text_name, pattern_name);
                    inline
                ) == 1,
            )
        })
    })
}

// Typed from 00b43db0
pub fn reset_stream_state(e: &mut Engine, stream: u32) -> i32 {
    const FIELD_1C: u32 = 0x1c;
    const VALUE: i32 = -2;
    const FIELD_18: u32 = 0x18;
    const FIELD_14: u32 = 0x14;
    const FIELD_8: u32 = 8;
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    const FIELD_64: u32 = 0x64;
    const STEP: u32 = 0x528;
    const FIELD_48: u32 = 0x48;
    const FIELD_44: u32 = 0x44;
    if (stream == 0) || (e.mem.u32(stream + FIELD_1C) == 0) {
        return VALUE;
    }
    let state = e.mem.u32(stream + FIELD_1C);
    e.mem.set_u32(state + FIELD_18, 0);
    e.mem.set_u32(stream + FIELD_14, 0);
    e.mem.set_u32(stream + FIELD_8, 0);
    e.mem.set_u32(stream + FIELD_18, 0);
    for at in [
        FIELD_0, FIELD_4, FIELD_C, FIELD_20, FIELD_24, FIELD_30, FIELD_34,
    ] {
        e.mem.set_u32(state + at, 0);
    }
    e.mem.set_u32(state + FIELD_64, state.wrapping_add(STEP));
    let window = e.mem.u32(state + FIELD_64);
    e.mem.set_u32(state + FIELD_48, window);
    let window = e.mem.u32(state + FIELD_48);
    e.mem.set_u32(state + FIELD_44, window);
    0
}

// Typed from 00b47c50
pub fn update_data_checksum(e: &mut Engine, stream: u32, buffer: u32, size: u32) -> u32 {
    const STREAM_INPUT_LEFT: u32 = 4;
    const STREAM_STATE: u32 = 0x1c;
    const DS_WRAP: u32 = 0x18;
    const STREAM_ADLER: u32 = 0x30;
    const STREAM_INPUT: u32 = 0;
    const LIMIT: u32 = 2;
    const STREAM_TOTAL_IN: u32 = 8;
    let mut length = e.mem.u32(stream + STREAM_INPUT_LEFT);
    if length > size {
        length = size;
    }
    if length == 0 {
        return 0;
    }
    let left = e.mem.u32(stream + STREAM_INPUT_LEFT).wrapping_sub(length);
    e.mem.set_u32(stream + STREAM_INPUT_LEFT, left);
    let wrap = e.mem.u32(e.mem.u32(stream + STREAM_STATE) + DS_WRAP);
    if wrap == 1 {
        let adler = e.mem.u32(stream + STREAM_ADLER);
        let input = e.mem.u32(stream + STREAM_INPUT);
        let adler = engine_core::typed_call!(
            crate::archives::FAMILY,
            0x00b4_9e20,
            crate::archives::unplaced_b_g3::adler32(e, adler, input, length)
        );
        e.mem.set_u32(stream + STREAM_ADLER, adler);
    } else {
        if (e.mem.u32(e.mem.u32(stream + STREAM_STATE) + DS_WRAP)) == LIMIT {
            let crc = e.mem.u32(stream + STREAM_ADLER);
            let input = e.mem.u32(stream + STREAM_INPUT);
            let crc = engine_core::typed_call!(
                crate::archives::FAMILY,
                0x00b4_a070,
                crate::archives::unplaced_b_g3::crc32(e, crc, input, length)
            );
            e.mem.set_u32(stream + STREAM_ADLER, crc);
        }
    }
    let input = e.mem.u32(stream + STREAM_INPUT);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(
            e,
            crate::word_as(buffer),
            crate::word_as(input),
            crate::word_as(length)
        )
    );
    let next = e.mem.u32(stream + STREAM_INPUT).wrapping_add(length);
    e.mem.set_u32(stream + STREAM_INPUT, next);
    let total = e.mem.u32(stream + STREAM_TOTAL_IN).wrapping_add(length);
    e.mem.set_u32(stream + STREAM_TOTAL_IN, total);
    length
}

// Typed from 00b4dab0
pub fn reverse_code_bits(_e: &mut Engine, code: u32, length: i32) -> u32 {
    let mut code = code;
    let mut length = length;
    let mut result = 0u32;
    loop {
        result |= code & 1;
        code >>= 1;
        result <<= 1;
        length -= 1;
        if length <= 0 {
            break;
        }
    }
    result >> 1
}

// Typed from 00ba8780
pub fn get_viewer_strings_update_base_get_viewer_strings(
    e: &mut Engine,
    this: Ptr,
    strings: Ptr,
) -> u32 {
    const SPEEDTREE_BILLBOARD_RTTI: u32 = 0x0120_043c;
    const M_US_SIZE: u32 = 0xa;
    const M_US_MAX_SIZE: u32 = 8;
    const M_US_GROW_BY: u32 = 0xe;
    const FRAME_BYTES: u32 = 4;
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_90d0,
        crate::shader::lighting_textures::viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let name = e.mem.u32(SPEEDTREE_BILLBOARD_RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(name)); registers name).u32();
    let size = u32::from(e.mem.u16(strings.byte_add(M_US_SIZE).addr()));
    let max = u32::from(e.mem.u16(strings.byte_add(M_US_MAX_SIZE).addr()));
    if size >= max {
        let grow = u32::from(e.mem.u16(strings.byte_add(M_US_GROW_BY).addr()));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_ad30,
            crate::ai::run_0096ad00::fn_0096ad30(
                e,
                crate::word_as(strings),
                crate::word_as(grow + size)
            )
        );
    }
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        engine_core::typed_call!(crate::process::FAMILY, 0x0096_ae90, crate::process::array::set_element(e, crate::word_as(strings), crate::word_as(size), crate::word_as(slot)); registers strings, size, slot).u32()
    })
}

// Typed from 00bc3110
pub fn bs_material_emittance_mult_controller_create_clone(
    e: &mut Engine,
    this: Ptr,
    cloning: u32,
) -> u32 {
    const EMITTANCE_MULT_VTABLE: u32 = 0x010b_a858;
    component_clone_with(e, this.addr(), cloning, EMITTANCE_MULT_VTABLE)
}

// Typed from 00bc3370
pub fn bs_refraction_fire_period_controller_create_clone(
    e: &mut Engine,
    this: Ptr,
    cloning: u32,
) -> u32 {
    const FIRE_PERIOD_VTABLE: u32 = 0x010b_a948;
    component_clone_with(e, this.addr(), cloning, FIRE_PERIOD_VTABLE)
}

// Typed from 00bc3620
pub fn bs_refraction_strength_controller_create_clone(
    e: &mut Engine,
    this: Ptr,
    cloning: u32,
) -> u32 {
    const REFRACTION_STRENGTH_VTABLE: u32 = 0x010b_aa38;
    component_clone_with(e, this.addr(), cloning, REFRACTION_STRENGTH_VTABLE)
}

// Typed from 00bc37b0
pub fn volumetric_fog_shader_property_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FOG_VTABLE: u32 = 0x010b_ab28;
    const FIELD_60: u32 = 0x60;
    const FIELD_64: u32 = 0x64;
    const FIELD_68: u32 = 0x68;
    const FIELD_6C: u32 = 0x6c;
    const FOG_ALPHA: u32 = 0x0101_6410;
    const COUNT: u32 = 3;
    const FOG_COLOR: u32 = 0x011a_9be0;
    const VALUE: u32 = 4;
    const FIELD_1C: u32 = 0x1c;
    const VALUE_2: u32 = 0x16;
    let base = this.addr();
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_8e50,
        crate::shader::base_property::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(base, FOG_VTABLE);
    let zero = 0.0f32.to_bits();
    for offset in [FIELD_60, FIELD_64, FIELD_68, FIELD_6C] {
        e.mem.set_u32(base + offset, zero);
    }
    let alpha = engine_core::x87::x87_quiet_bits(e.mem.u32(FOG_ALPHA));
    for word in 0..COUNT {
        let value = e.mem.u32(FOG_COLOR + VALUE * word);
        e.mem.set_u32((base + FIELD_60) + VALUE * word, value);
    }
    e.mem.set_u32(base + FIELD_6C, alpha);
    e.mem.set_u32(base + FIELD_1C, VALUE_2);
    this
}

// Typed from 00bc3db0
pub fn hair_shader_property_update_pp_lighting_copy_members(
    e: &mut Engine,
    this: Ptr,
    clone: u32,
    process: u32,
) {
    const FIELD_17C: u32 = 0x17c;
    const FIELD_4: u32 = 4;
    const COUNT: u32 = 4;
    const FIELD_16C: u32 = 0x16c;
    const VALUE: u32 = 4;
    let base = this.addr();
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
    let old = e.mem.u32(clone + FIELD_17C);
    if old != e.mem.u32(base + FIELD_17C) {
        component_release_pointer(e, old);
        let new = e.mem.u32(base + FIELD_17C);
        e.mem.set_u32(clone + FIELD_17C, new);
        if new != 0 {
            e.call(0x00fd_f1c0, &args![new + FIELD_4]);
        }
    }
    for word in 0..COUNT {
        let value = e.mem.u32((base + FIELD_16C) + VALUE * word);
        e.mem.set_u32((clone + FIELD_16C) + VALUE * word, value);
    }
}

// Typed from 00c04960
pub fn return_textures_update_effect_return(e: &mut Engine, this: Ptr) -> u32 {
    const FRAME_BYTES: u32 = 4;
    const EFFECT_TEXTURES: u32 = 0x28;
    const ARGUMENT: u32 = 2;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00b4_f510,
        crate::dispatch::methods::initialize_globals_4(e)
    );
    e.with_stack(FRAME_BYTES, |e, local| {
        e.mem.set_u32(local.addr(), 0);
        engine_core::typed_call!(crate::scene::FAMILY, 0x00ba_3aa0, crate::scene::frame::texture_array_set_at(e, crate::word_as(this.addr() + EFFECT_TEXTURES), crate::word_as(ARGUMENT), crate::word_as(local)); registers this.addr() + EFFECT_TEXTURES, ARGUMENT, local)
        .u32()
    })
}

// Typed from 00c049c0
pub fn effect_motion_blur_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const RECORD: u32 = 0x010b_caac;
    const FIELD_58: u32 = 0x58;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_60: u32 = 0x60;
    const FIELD_64: u32 = 0x64;
    const FIELD_68: u32 = 0x68;
    const FIELD_69: u32 = 0x69;
    const FIELD_6A: u32 = 0x6a;
    const FIELD_6C: u32 = 0x6c;
    const FIELD_70: u32 = 0x70;
    const FIELD_74: u32 = 0x74;
    const EFFECT_TEXTURES: u32 = 0x28;
    const ARGUMENT: u32 = 3;
    const TABLE: u32 = 0x0101_6248;
    let base = this.addr();
    let zero = 0.0f32.to_bits();
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_4080,
        crate::shader::effect_passes::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(base, RECORD);
    for offset in [FIELD_58, FIELD_5C, FIELD_60, FIELD_64] {
        e.mem.set_u32(base + offset, zero);
    }
    for offset in [FIELD_68, FIELD_69, FIELD_6A] {
        e.mem.set_u8(base + offset, 0);
    }
    for offset in [FIELD_6C, FIELD_70, FIELD_74] {
        e.mem.set_u32(base + offset, 0);
    }
    {
        let arg0 = base + EFFECT_TEXTURES;
        let arg1 = ARGUMENT;
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a9_0180, crate::nimain::old_screen_space::element_array_set_size(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
    };
    let value = engine_core::x87::x87_quiet_bits(e.mem.u32(TABLE));
    e.mem.set_u32(base + FIELD_58, zero);
    e.mem.set_u32(base + FIELD_5C, value);
    e.mem.set_u32(base + FIELD_60, zero);
    e.mem.set_u32(base + FIELD_64, zero);
    this
}

// Typed from 00c05370
pub fn borrow_textures_update_borrow_rendered_texture(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
) -> u32 {
    const FRAME_BYTES: u32 = 4;
    const FIELD_5C: u32 = 0x5c;
    const ARGUMENT: u32 = 0x1a;
    const EFFECT_TEXTURES: u32 = 0x28;
    const ARGUMENT_2: u32 = 2;
    const FIELD_6C: u32 = 0x6c;
    const ARGUMENT_3: u32 = 3;
    let base = this.addr();
    e.with_stack(FRAME_BYTES, |e, local| {
        let local = local.addr();
        e.mem.set_u32(local, base + FIELD_5C);
        engine_core::typed_call!(crate::shader::FAMILY, 0x00ba_3840, crate::shader::effect_texture::borrow(e, crate::word_as(base + FIELD_5C), crate::word_as(ARGUMENT)));
        engine_core::typed_call!(crate::scene::FAMILY, 0x00ba_3aa0, crate::scene::frame::texture_array_set_at(e, crate::word_as(base + EFFECT_TEXTURES), crate::word_as(ARGUMENT_2), crate::word_as(local)));
        e.mem.set_u32(local, base + FIELD_6C);
        engine_core::typed_call!(crate::shader::FAMILY, 0x00ba_3840, crate::shader::effect_texture::borrow(e, crate::word_as(base + FIELD_6C), crate::word_as(ARGUMENT)));
        engine_core::typed_call!(crate::scene::FAMILY, 0x00ba_3aa0, crate::scene::frame::texture_array_set_at(e, crate::word_as(base + EFFECT_TEXTURES), crate::word_as(ARGUMENT_3), crate::word_as(local)); registers base + EFFECT_TEXTURES, ARGUMENT_3, local)
        .u32()
    })
}

// Typed from 00c05680
pub fn effect_volumetric_fog_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const RECORD: u32 = 0x010b_cb3c;
    const FIELD_58: u32 = 0x58;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_60: u32 = 0x60;
    const FIELD_64: u32 = 0x64;
    let base = this.addr();
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_4080,
        crate::shader::effect_passes::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(base, RECORD);
    for offset in [FIELD_58, FIELD_5C, FIELD_60, FIELD_64] {
        e.mem.set_u32(base + offset, 0.0f32.to_bits());
    }
    this
}

// Typed from 00c0bae0
pub fn update_stage_setup(e: &mut Engine, this: Ptr, owner: u32, geometry: u32, index: u32) -> u32 {
    const SLOT: u32 = 0xf4;
    const ARGUMENT: u32 = 3;
    const FIELD_8: u32 = 8;
    let stage = component_owner_stage(e, owner, index);
    let texture = e.vcall(geometry, SLOT, &args![ARGUMENT, 0u32]).u32();
    e.mem.set_u32(stage + FIELD_8, texture);
    engine_core::typed_call!(crate::shader::FAMILY, 0x00bb_9640, crate::shader::fog_effect::set_stage(e, crate::word_as(this), crate::word_as(stage), crate::word_as(geometry)); registers this, stage, geometry).u32()
}

// Typed from 00c0bb50
pub fn initialize_offset_2(e: &mut Engine, _this: Ptr, owner: u32, geometry: u32, flag: u8) {
    const FIELD_AC: u32 = 0xac;
    const STEP: u32 = 4;
    const ARGUMENT: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_B0: u32 = 0xb0;
    const ARGUMENT_2: u32 = 5;
    const ARGUMENT_3: u32 = 6;
    const SLOT: u32 = 0xf4;
    const ARGUMENT_4: u32 = 2;
    let texture = e.mem.u32(e.mem.u32(geometry + FIELD_AC).wrapping_add(STEP));
    let stage = component_owner_stage(e, owner, ARGUMENT);
    e.mem.set_u32(stage + FIELD_8, texture);
    let source = e.mem.u32(geometry + FIELD_B0);
    let stage = component_owner_stage(e, owner, ARGUMENT_2);
    let texture = e.mem.u32(source.wrapping_add(STEP));
    e.mem.set_u32(stage + FIELD_8, texture);
    if flag != 0 {
        let stage = component_owner_stage(e, owner, ARGUMENT_3);
        let texture = e.vcall(geometry, SLOT, &args![ARGUMENT_4, 0u32]).u32();
        e.mem.set_u32(stage + FIELD_8, texture);
    }
}

// Typed from 00c0bba0
pub fn set_offset(e: &mut Engine, _this: Ptr, owner: u32, geometry: u32) {
    const FIELD_B0: u32 = 0xb0;
    const GLOBAL: u32 = 0x011f_9510;
    const FIELD_8: u32 = 8;
    let stage = component_owner_stage(e, owner, 0);
    let mut texture = e.mem.u32(e.mem.u32(geometry + FIELD_B0));
    if texture == 0 {
        texture = e.mem.u32(GLOBAL);
    }
    e.mem.set_u32(stage + FIELD_8, texture);
}

// Typed from 00c0bcf0
pub fn update_stage_setup_2(
    e: &mut Engine,
    this: Ptr,
    owner: u32,
    geometry: u32,
    index: u32,
) -> u32 {
    const FIELD_B0: u32 = 0xb0;
    const FIELD_20: u32 = 0x20;
    const MASK: u32 = 0x80;
    const GLOBAL: u32 = 0x011f_9518;
    const GLOBAL_2: u32 = 0x011f_9510;
    const FIELD_8: u32 = 8;
    let stage = component_owner_stage(e, owner, index);
    let mut texture = e.mem.u32(e.mem.u32(geometry + FIELD_B0));
    if texture == 0 {
        texture = if (e.mem.u32(geometry + FIELD_20) & MASK) != 0 {
            e.mem.u32(GLOBAL)
        } else {
            e.mem.u32(GLOBAL_2)
        };
    }
    e.mem.set_u32(stage + FIELD_8, texture);
    engine_core::typed_call!(crate::shader::FAMILY, 0x00bb_9640, crate::shader::fog_effect::set_stage(e, crate::word_as(this), crate::word_as(stage), crate::word_as(geometry)); registers this, stage, geometry).u32()
}

// Typed from 00c65490
pub fn bs_attach_points_add_pair(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) {
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    const ARGUMENT: u32 = 8;
    const FRAME_BYTES: u32 = 4;
    const ATTACH_POINTS_ARRAY: u32 = 0xc;
    let block = e.call(0x00aa_3e40, &args![MEMORY_MANAGER, ARGUMENT]).u32();
    let pair = if block != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00c6_4d10,
            crate::dispatch::operations::attach_point_pair_ctor(
                e,
                crate::word_as(Ptr::<()>::new(block)),
                crate::word_as(first),
                crate::word_as(second)
            )
        )
        .addr()
    } else {
        0u32
    };
    e.with_stack(FRAME_BYTES, |e, local| {
        e.mem.set_u32(local.addr(), pair);
        engine_core::typed_call!(
            crate::geometry::FAMILY,
            0x00c4_c8d0,
            crate::geometry::polygon::append(
                e,
                crate::word_as(this.addr() + ATTACH_POINTS_ARRAY),
                crate::word_as(local)
            )
        );
    });
}

// Typed from 00cb75d0
pub fn construct_water_listener(e: &mut Engine, this: Ptr) -> Ptr {
    const ENTITIES_ITEM: u32 = 0xc;
    const ENTITIES_NEXT: u32 = 0x10;
    const I_FLAG: u32 = 4;
    const B_ENABLED: u32 = 8;
    const WATER_LISTENER_VTABLE: u32 = 0x010c_88b8;
    e.mem.set_u32(this.byte_add(ENTITIES_ITEM).addr(), 0);
    e.mem.set_u32(this.byte_add(ENTITIES_NEXT).addr(), 0);
    e.mem.set_u32(this.byte_add(I_FLAG).addr(), 0);
    e.mem
        .set_u8(this.byte_add(B_ENABLED).addr(), u8::from(true));
    e.mem.set_u32(this.addr(), WATER_LISTENER_VTABLE);
    this
}

// Typed from 00cbc4a0
pub fn destruct_3(e: &mut Engine, this: Ptr) {
    const CHARACTER_STATE_MANAGER_VTABLE: u32 = 0x010c_9194;
    const COUNT: u32 = 0xb;
    const FIELD_8: u32 = 8;
    const VALUE: u32 = 4;
    const RECORD: u32 = 0x0102_e388;
    let base = this.addr();
    e.mem.set_u32(base, CHARACTER_STATE_MANAGER_VTABLE);
    for index in 0..COUNT {
        let slot = (base + FIELD_8) + VALUE * index;
        let object = e.mem.u32(slot);
        if object != 0 {
            e.call(0x00c9_05b0, &args![object]);
            e.mem.set_u32(slot, 0);
        }
    }
    e.mem.set_u32(base, RECORD);
}

// Typed from 00cbc550
pub fn bhk_liquid_action_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE_BHK_ACTION: u32 = 0x0102_016c;
    const FIELD_C: u32 = 0xc;
    const COUNT_ACTION: u32 = 0x0126_8154;
    const VTABLE_BHK_UNARY_ACTION: u32 = 0x0102_009c;
    const COUNT_UNARY_ACTION: u32 = 0x0126_8118;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_10: u32 = 0x10;
    const FIELD_1C: u32 = 0x1c;
    const VTABLE_BHK_LIQUID_ACTION: u32 = 0x0108_f1bc;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_30: u32 = 0x30;
    const COUNT: u32 = 3;
    const DEFAULT_TRIPLE: u32 = 0x011f_426c;
    const VALUE: u32 = 4;
    const FIELD_3C: u32 = 0x3c;
    const COUNT_LIQUID_ACTION: u32 = 0x0126_841c;
    let base = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, VTABLE_BHK_ACTION);
    e.mem.set_u32(base + FIELD_C, 0);
    component_bump(e, COUNT_ACTION);
    e.mem.set_u32(base, VTABLE_BHK_UNARY_ACTION);
    component_bump(e, COUNT_UNARY_ACTION);
    e.mem.set_f32(base + FIELD_14, 0.0f32);
    e.mem.set_f32(base + FIELD_18, 0.0f32);
    e.mem.set_u32(base + FIELD_10, 0);
    e.mem.set_f32(base + FIELD_1C, 0.0f32);
    e.mem.set_u32(base, VTABLE_BHK_LIQUID_ACTION);
    e.mem.set_f32(base + FIELD_20, 0.0f32);
    for copy in [FIELD_24, FIELD_30] {
        for word in 0..COUNT {
            let value = e.mem.u32(DEFAULT_TRIPLE + VALUE * word);
            e.mem.set_u32((base + copy) + VALUE * word, value);
        }
    }
    e.mem.set_u8(base + FIELD_3C, 1);
    component_bump(e, COUNT_LIQUID_ACTION);
    this
}

// Typed from 00cc1290
pub fn bhk_pose_array_create(e: &mut Engine) -> Ptr {
    const ARGUMENT: u32 = 0x18;
    const POSE_ARRAY_VTABLE: u32 = 0x010c_93fc;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    if block == 0 {
        return Ptr::<()>::new(0);
    }
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3a0, crate::nimain::object::construct(e, crate::word_as(block)); registers block);
    e.mem.set_u32(block, POSE_ARRAY_VTABLE);
    for field in [FIELD_8, FIELD_C, FIELD_10, FIELD_14] {
        e.mem.set_u32(block + field, 0);
    }
    Ptr::<()>::new(block)
}

// Typed from 00cc1310
pub fn bhk_pose_array_register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> u8 {
    const POSE_ARRAY_NUM_BONES: u32 = 8;
    const POSE_ARRAY_BONE_NAMES: u32 = 0xc;
    const SLOT: u32 = 0x20;
    const STRIDE: u32 = 4;
    const FIELD_1: u32 = 1;
    let this = this.addr();
    let registered = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d2f0, crate::nimain::object::register_streamables(e, crate::word_as(this), crate::word_as(stream)); registers this, stream).u8();
    if registered != 0 {
        let mut index = 0u32;
        while index < e.mem.u32(this + POSE_ARRAY_NUM_BONES) {
            let names = e.mem.u32(this + POSE_ARRAY_BONE_NAMES);
            e.vcall(
                stream.addr(),
                SLOT,
                &args![names.wrapping_add(index.wrapping_mul(STRIDE))],
            );
            index += FIELD_1;
        }
    }
    registered
}

// Typed from 00d2c8a0
pub fn construct_local_and_return_descriptor(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x3c;
    const FIELD_4: u32 = 4;
    const SECURITY_COOKIE: u32 = 0x011c_16bc;
    const RETURNED_ADDRESS: u32 = 0x010c_e740;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let object = frame.addr() + FIELD_4;
        e.mem.set_u32(frame.addr(), object);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00d2_c7e0,
            crate::dispatch::lifecycle::hkp_action_construct(e, crate::word_as(object), 0u32)
        );
    });
    let cookie = e.mem.u32(SECURITY_COOKIE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00ec_408c,
        crate::dispatch::methods::security_check_cookie(e, crate::word_as(cookie))
    );
    RETURNED_ADDRESS
}

// Typed from 00d54d80
pub fn initialize_count(e: &mut Engine, this: Ptr, destination: Ptr) -> Ptr {
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    for word in 0..COUNT {
        let value = e.mem.u32(this.addr() + VALUE * word);
        e.mem.set_u32(destination.addr() + VALUE * word, value);
    }
    destination
}

// Typed from 00e7ecd0
pub fn ni_fixed_string_update_body(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 0x5f;
    const ARGUMENT: u32 = 0x68;
    const FRAME_BYTES: u32 = 4;
    const STEP_2: u32 = 8;
    const STEP_3: u32 = 0x10;
    const STEP_4: u32 = 0x18;
    const NULL_NAME: u32 = 0x0109_b220;
    const STEP_5: u32 = 4;
    const STEP_6: u32 = 0xc;
    const STEP_7: u32 = 0x5c;
    const STEP_8: u32 = 0x14;
    const STEP_9: u32 = 0x5e;
    const OBJECT: u32 = 0x0126_f6cc;
    let base = this.addr();
    if e.mem.u8(base.wrapping_add(STEP)) == 0 {
        engine_core::typed_call!(
            crate::render::FAMILY,
            0x00e7_de30,
            crate::render::dx9_buffer_data::texture_stage_destruct(e, this)
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
        return;
    }
    e.with_stack(FRAME_BYTES, |e, local| {
        let local = local.addr();
        e.mem.set_u32(base.wrapping_add(STEP_2), 0);
        let object = e.mem.u32(base.wrapping_add(STEP_3));
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e8_91f0,
            crate::shader::d3d_stage_state_pool::stage_state_clear_render_states(
                e,
                Ptr::new(object)
            )
        );
        let object = e.mem.u32(base.wrapping_add(STEP_3));
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e8_9220,
            crate::shader::d3d_stage_state_pool::stage_state_clear_sampler_states(
                e,
                Ptr::new(object)
            )
        );
        let constant = e.mem.u32(base.wrapping_add(STEP_4));
        if constant != 0 {
            let name = e.mem.u32(constant.wrapping_add(STEP_2));
            if name != e.mem.u32(NULL_NAME) {
                e.call(0x00fd_f1c0, &args![name.wrapping_sub(STEP_2)]);
            }
            let name = e.mem.u32(constant.wrapping_add(STEP_2));
            e.mem.set_u32(local, name);
            engine_core::typed_call!(
                crate::nimain::FAMILY,
                0x00aa_04e0,
                crate::nimain::shader_factory::release_global_shader_constant(
                    e,
                    crate::word_as(local)
                );
                registers local
            );
            let name = e.mem.u32(local);
            if name != e.mem.u32(NULL_NAME) {
                e.call(0x00fd_f1c4, &args![name.wrapping_sub(STEP_2)]);
            }
        }
        e.mem.set_u32(base.wrapping_add(STEP_4), 0);
        e.mem.set_u32(base.wrapping_add(STEP_5), 0);
        e.mem.set_u32(base.wrapping_add(STEP_6), 0);
        e.mem.set_u16(base.wrapping_add(STEP_7), 0);
        e.mem.set_u32(base.wrapping_add(STEP_8), 0);
        e.mem.set_u8(base.wrapping_add(STEP_9), 0);
        let owner = e.mem.u32(OBJECT);
        e.mem.set_u32(local, base);
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x00e7_ec00,
            crate::animation::sequence_update::add_unique(
                e,
                crate::word_as(owner),
                crate::word_as(local)
            )
        );
    });
}

// Typed from 00ebfc80
pub fn get_limit(_e: &mut Engine, value: u32) -> u32 {
    const LIMIT: u32 = 0x10;
    const LIMIT_2: u32 = 0x40;
    const LIMIT_3: u32 = 0x80;
    const LIMIT_4: u32 = 0x100;
    const LIMIT_5: u32 = 0x200;
    const VALUE: u32 = 0x400;
    const VALUE_2: u32 = 0x200;
    const VALUE_3: u32 = 0x100;
    const VALUE_4: u32 = 0x80;
    const LIMIT_6: u32 = 0x20;
    const VALUE_5: u32 = 0x40;
    const VALUE_6: u32 = 0x20;
    const LIMIT_7: u32 = 4;
    const LIMIT_8: u32 = 8;
    const VALUE_7: u32 = 0x10;
    const VALUE_8: u32 = 8;
    const LIMIT_9: u32 = 2;
    const VALUE_9: u32 = 4;
    if value > LIMIT {
        if value > LIMIT_2 {
            if value > LIMIT_3 {
                if value > LIMIT_4 {
                    if value > LIMIT_5 {
                        VALUE
                    } else {
                        VALUE_2
                    }
                } else {
                    VALUE_3
                }
            } else {
                VALUE_4
            }
        } else {
            if value > LIMIT_6 {
                VALUE_5
            } else {
                VALUE_6
            }
        }
    } else {
        if value > LIMIT_7 {
            if value > LIMIT_8 {
                VALUE_7
            } else {
                VALUE_8
            }
        } else {
            if value > LIMIT_9 {
                VALUE_9
            } else {
                value
            }
        }
    }
}

// Typed from 00ec34a8
pub fn tidy_global(e: &mut Engine) {
    const FRAME_BYTES: u32 = 4;
    const GLOBAL_LOCALE: u32 = 0x0126_fb98;
    e.with_stack(FRAME_BYTES, |e, lock| {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_32e3,
            crate::dispatch::methods::lockit_ctor(e, crate::word_as(lock), crate::word_as(0i32))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_3487,
            crate::dispatch::components::delete_global_locale(
                e,
                crate::word_as(Ptr::<()>::new(GLOBAL_LOCALE))
            )
        );
        e.mem.set_u32(GLOBAL_LOCALE, 0);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_330b,
            crate::dispatch::methods::destruct_12(e, crate::word_as(lock))
        );
    });
}

// Typed from 00ec402c
pub fn call_catch_block2(
    e: &mut Engine,
    frame: Ptr,
    function_info: u32,
    handler: u32,
    nesting: u32,
    trylevel: u32,
) -> u32 {
    const FRAME_BYTES: u32 = 0x18;
    const SECURITY_COOKIE: u32 = 0x011c_16bc;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const CATCH_GUARD_HANDLER: u32 = 0x00ec_3d69;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    e.with_stack(FRAME_BYTES, |e, node| {
        let node = node.addr();
        e.mem.set_u32(node, 0);
        let cookie = e.mem.u32(SECURITY_COOKIE) ^ node;
        e.mem.set_u32(node + FIELD_8, cookie);
        e.mem.set_u32(node + FIELD_C, function_info);
        e.mem.set_u32(node + FIELD_4, CATCH_GUARD_HANDLER);
        e.mem.set_u32(node + FIELD_10, frame.addr());
        e.mem.set_u32(node + FIELD_14, nesting.wrapping_add(1));
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ed_1550,
            crate::crt::seh::call_setting_frame(
                e,
                crate::word_as(handler),
                crate::word_as(frame),
                crate::word_as(trylevel)
            )
        )
    })
}

// Typed from 00ec7894
pub fn cxx_throw_exception(e: &mut Engine, object: u32, throw_info: Ptr) {
    const FRAME_BYTES: u32 = 0x20;
    const COUNT: u32 = 8;
    const THROW_RECORD_TEMPLATE: u32 = 0x010f_1f80;
    const VALUE: u32 = 4;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const MASK: u8 = 8;
    const FIELD_14: u32 = 0x14;
    const PURE_MAGIC_NUMBER: u32 = 0x0199_4000;
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    e.with_stack(FRAME_BYTES, |e, record| {
        let record = record.addr();
        for i in 0..COUNT {
            let word = e.mem.u32(THROW_RECORD_TEMPLATE + VALUE * i);
            e.mem.set_u32(record + VALUE * i, word);
        }
        e.mem.set_u32(record + FIELD_18, object);
        e.mem.set_u32(record + FIELD_1C, throw_info.addr());
        if (!throw_info.is_null()) && ((e.mem.u8(throw_info.addr()) & MASK) != 0) {
            e.mem.set_u32(record + FIELD_14, PURE_MAGIC_NUMBER);
        }
        let code = e.mem.u32(record);
        let flags = e.mem.u32(record + FIELD_4);
        let count = e.mem.u32(record + FIELD_10);
        e.call(0x00fd_f154, &args![code, flags, count, record + FIELD_14]);
    });
}

// Typed from 00ee628e
pub fn close_handle_read_global(e: &mut Engine) {
    const CONSOLE_OUTPUT_HANDLE: u32 = 0x011c_2f74;
    const CONSOLE_SECOND_HANDLE: u32 = 0x011c_2f70;
    const LIMIT: u32 = 0xffff_fffe;
    for slot in [CONSOLE_OUTPUT_HANDLE, CONSOLE_SECOND_HANDLE] {
        let handle = e.mem.u32(slot);
        if (handle != u32::MAX) && (handle != LIMIT) {
            e.call(0x00fd_f07c, &args![handle]);
        }
    }
}

// Typed from 00eea580
pub fn ni_material_resource_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const NI_REF_OBJECT_VTABLE: u32 = 0x0101_dce4;
    const STEP: u32 = 4;
    const REF_OBJECT_COUNT: u32 = 0x011f_4400;
    const NI_MATERIAL_RESOURCE_VTABLE: u32 = 0x0110_1464;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
    const STEP_2: u32 = 0x20;
    const STEP_3: u32 = 0x24;
    const STEP_4: u32 = 0x28;
    const STEP_5: u32 = 0x1c;
    let resource = this.addr();
    e.mem.set_u32(resource, NI_REF_OBJECT_VTABLE);
    e.mem.set_u32(resource.wrapping_add(STEP), 0);
    e.call(0x00fd_f1c0, &args![REF_OBJECT_COUNT]);
    e.mem.set_u32(resource, NI_MATERIAL_RESOURCE_VTABLE);
    for offset in [FIELD_8, FIELD_C, FIELD_10, FIELD_14, FIELD_18] {
        let empty = e.mem.u32(EMPTY_FIXED_STRING);
        e.mem.set_u32(resource.wrapping_add(offset), empty);
    }
    e.mem.set_u32(resource.wrapping_add(STEP_2), 0);
    e.mem.set_u32(resource.wrapping_add(STEP_3), 0);
    e.mem.set_u32(resource.wrapping_add(STEP_4), 0);
    e.mem.set_u32(resource.wrapping_add(STEP_5), 1);
    this
}

// Typed from 00f8c180
pub fn initialize_fader_data(e: &mut Engine) {
    const GLOBAL: u32 = 0x011d_8828;
    const GLOBAL_2: u32 = 0x011d_882c;
    const RECORD: u32 = 0x0106_ea2c;
    const FIELD_11D8830: u32 = 0x011d_8830;
    const FIELD_11D8834: u32 = 0x011d_8834;
    const FIELD_11D8838: u32 = 0x011d_8838;
    const FIELD_11D883C: u32 = 0x011d_883c;
    const RECORD_2: u32 = 0x011d_8840;
    const GLOBAL_3: u32 = 0x011d_8844;
    const GLOBAL_4: u32 = 0x011d_8848;
    const FIELD_11D884C: u32 = 0x011d_884c;
    const FIELD_11D8850: u32 = 0x011d_8850;
    const FIELD_11D8854: u32 = 0x011d_8854;
    const FIELD_11D8858: u32 = 0x011d_8858;
    const RECORD_3: u32 = 0x011d_885c;
    const GLOBAL_5: u32 = 0x011d_8860;
    const GLOBAL_6: u32 = 0x011d_8864;
    const RECORD_4: u32 = 0x0106_ea20;
    const FIELD_11D8868: u32 = 0x011d_8868;
    const FIELD_11D886C: u32 = 0x011d_886c;
    const FIELD_11D8870: u32 = 0x011d_8870;
    const FIELD_11D8874: u32 = 0x011d_8874;
    const RECORD_5: u32 = 0x011d_8878;
    const ARGUMENT: u32 = 0x00fd_7ad0;
    e.mem.set_u8(GLOBAL, 1);
    e.mem.set_u32(GLOBAL_2, RECORD);
    for g in [FIELD_11D8830, FIELD_11D8834, FIELD_11D8838, FIELD_11D883C] {
        e.mem.set_u32(g, 0);
    }
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(RECORD_2),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u8(GLOBAL_3, 0);
    e.mem.set_u32(GLOBAL_4, RECORD);
    for g in [FIELD_11D884C, FIELD_11D8850, FIELD_11D8854, FIELD_11D8858] {
        e.mem.set_u32(g, 0);
    }
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(RECORD_3),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u8(GLOBAL_5, 0);
    e.mem.set_u32(GLOBAL_6, RECORD_4);
    for g in [FIELD_11D8868, FIELD_11D886C, FIELD_11D8870, FIELD_11D8874] {
        e.mem.set_u32(g, 0);
    }
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(RECORD_5),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT))
    );
}

// Typed from 00fb5820
pub fn initialize_empty_pointer_table(e: &mut Engine) {
    const COUNT: u32 = 0xa;
    const RECORD: u32 = 0x011f_4514;
    const VALUE: u32 = 4;
    const ARGUMENT: u32 = 0x00fd_af10;
    for k in 0..COUNT {
        e.mem.set_u32(RECORD + VALUE * k, 0);
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT))
    );
}

// Typed from 00fb59a0
pub fn initialize_globals_4(e: &mut Engine) {
    const EMPTY: u32 = 0x0109_b220;
    const COUNT: u32 = 0xa;
    const RECORD: u32 = 0x011f_49b0;
    const VALUE: u32 = 4;
    const ARGUMENT: u32 = 0x00fd_af80;
    let v = e.mem.u32(EMPTY);
    for k in 0..COUNT {
        e.mem.set_u32(RECORD + VALUE * k, v);
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT))
    );
}

// Typed from 00fb6270
pub fn initialize_globals_5(e: &mut Engine) {
    const EMPTY: u32 = 0x0109_b220;
    const COUNT: u32 = 4;
    const RECORD: u32 = 0x011f_5e9c;
    const VALUE: u32 = 4;
    const ARGUMENT: u32 = 0x00fd_b170;
    let v = e.mem.u32(EMPTY);
    for k in 0..COUNT {
        e.mem.set_u32(RECORD + VALUE * k, v);
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT))
    );
}

// Typed from 00fb8f80
pub fn initialize(e: &mut Engine) {
    const FRAME_BYTES: u32 = 0x2c;
    const FIELD_2C: u32 = 0x2c;
    const RECORD: u32 = 0x011f_8e2c;
    const STEP: u32 = 2;
    const ARGUMENT: u32 = 0x00fd_c690;
    e.with_stack(FRAME_BYTES, |e, p| {
        let ebp = p.addr() + FIELD_2C;
        engine_core::typed_call!(
            crate::speedtree::FAMILY,
            0x00b3_b770,
            crate::speedtree::spline::fn_00b3b770(
                e,
                crate::word_as(RECORD),
                crate::word_as(ebp - STEP),
                crate::word_as(ebp - 1)
            )
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_658f,
            crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT))
        );
    });
}

// Typed from 00fc02b0
pub fn initialize_globals_6(e: &mut Engine) {
    const FRAME_BYTES: u32 = 4;
    const RECORD: u32 = 0x3f80_0000;
    const RECORD_2: u32 = 0x011b_8898;
    const GLOBAL: u32 = 0x0104_da48;
    const GLOBAL_2: u32 = 0x011b_889c;
    e.with_stack(FRAME_BYTES, |e, local| {
        e.mem.set_u32(local.addr(), RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ca_9360,
            crate::havok::binary_serialization::hkbasetypes_geometry::hk_ufloat8_operator_assign(
                e,
                crate::word_as(RECORD_2),
                crate::word_as(local.addr())
            )
        );
    });
    let f = engine_core::x87::x87_quiet_bits(e.mem.u32(GLOBAL));
    e.mem.set_u32(GLOBAL_2, f);
}

pub(super) fn component_float_setting(e: &mut Engine, setting: u32) -> u32 {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    )
}

fn component_pin_count(e: &mut Engine, filter: Ptr) -> i32 {
    const SLOT: u32 = 0x18;
    e.vcall(filter.addr(), SLOT, &args![]).i32()
}

fn component_pin_at(e: &mut Engine, filter: Ptr, index: i32) -> u32 {
    const SLOT: u32 = 0x1c;
    e.vcall(filter.addr(), SLOT, &args![index]).u32()
}

fn component_joystick_device(e: &mut Engine, this: Ptr, joystick: i32) -> u32 {
    const STRIDE: u32 = 4;
    const STEP: u32 = 0xc;
    e.mem.u32(
        this.addr()
            .wrapping_add((u32::from_ne_bytes(joystick.to_ne_bytes())).wrapping_mul(STRIDE))
            .wrapping_add(STEP),
    )
}

fn component_bucket(table: Ptr, index: u32) -> Ptr {
    const BUCKET_SIZE: u32 = 0x10;
    Ptr::<()>::new(table.addr().wrapping_add(index.wrapping_mul(BUCKET_SIZE)))
}

pub(super) fn component_tree_put_byte(e: &mut Engine, state: u32, byte: u32) {
    crate::archives::unplaced_b_g3::put_byte(e, state, byte);
}

pub(super) fn component_send_bits(e: &mut Engine, state: u32, value: u32, length: i32) {
    const TS_BIT_COUNT: u32 = 0x16b4;
    const VALUE: i32 = 0x10;
    const TS_BIT_BUFFER: u32 = 0x16b0;
    const MASK: u32 = 0xff;
    const SHIFT: u32 = 8;
    const MASK_2: u32 = 0xffff;
    const STEP: i32 = 0x10;
    let held = e.mem.i32(state + TS_BIT_COUNT);
    if held > VALUE.wrapping_sub(length) {
        let buffer = u32::from(e.mem.u16(state + TS_BIT_BUFFER))
            | value.wrapping_shl(u32::from_ne_bytes(held.to_ne_bytes()));
        e.mem.set_u16(
            state + TS_BIT_BUFFER,
            u16::from_le_bytes([buffer.to_le_bytes()[0], buffer.to_le_bytes()[1]]),
        );
        let buffer = u32::from(e.mem.u16(state + TS_BIT_BUFFER));
        component_tree_put_byte(e, state, buffer & MASK);
        let buffer = u32::from(e.mem.u16(state + TS_BIT_BUFFER));
        component_tree_put_byte(e, state, buffer >> SHIFT);
        let shift = u32::from_ne_bytes(
            VALUE
                .wrapping_sub(e.mem.i32(state + TS_BIT_COUNT))
                .to_ne_bytes(),
        );
        let rest = (value & MASK_2).wrapping_shr(shift);
        e.mem.set_u16(
            state + TS_BIT_BUFFER,
            u16::from_le_bytes([rest.to_le_bytes()[0], rest.to_le_bytes()[1]]),
        );
        let held = e.mem.i32(state + TS_BIT_COUNT);
        e.mem.set_i32(
            state + TS_BIT_COUNT,
            length.wrapping_add(held).wrapping_sub(STEP),
        );
    } else {
        let buffer = u32::from(e.mem.u16(state + TS_BIT_BUFFER))
            | value.wrapping_shl(u32::from_ne_bytes(held.to_ne_bytes()));
        e.mem.set_u16(
            state + TS_BIT_BUFFER,
            u16::from_le_bytes([buffer.to_le_bytes()[0], buffer.to_le_bytes()[1]]),
        );
        let held = e.mem.i32(state + TS_BIT_COUNT);
        e.mem
            .set_i32(state + TS_BIT_COUNT, held.wrapping_add(length));
    }
}

pub(super) fn component_array_element(e: &mut Engine, array: u32, index: u32) -> u32 {
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 4;
    let base = e.mem.u32(array + FIELD_4);
    e.mem.u32(base.wrapping_add(index.wrapping_mul(STRIDE)))
}

fn component_float_times_double(e: &mut Engine, factor: u32, multiplier: u32, global: u32) {
    let product = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(e.mem.u32(factor)),
    ))) * crate::native::Main24::narrow(e.mem.f64(multiplier)))
    .wide();
    e.mem
        .set_u32(global, crate::native::to_float(product).to_bits());
}

fn component_float_doubled(e: &mut Engine, value: u32, global: u32) {
    let loaded = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(value),
    )));
    e.mem.set_u32(
        global,
        crate::native::to_float(
            (crate::native::Main24::narrow(loaded) + crate::native::Main24::narrow(loaded)).wide(),
        )
        .to_bits(),
    );
}

// Typed from 00800650
pub fn update_timer_read(e: &mut Engine, this: Ptr, duration: u32, strength: u32, _unused_3: u32) {
    const FIELD_298: u32 = 0x298;
    const FIELD_2A0: u32 = 0x2a0;
    const FIELD_2A8: u32 = 0x2a8;
    const FIELD_2A4: u32 = 0x2a4;
    const TIMER_OBJECT: u32 = 0x011f_6394;
    const FIELD_29C: u32 = 0x29c;
    let at = this.addr();
    e.mem.set_u8(at + FIELD_298, 1);
    e.mem
        .set_u32(at + FIELD_2A0, engine_core::x87::x87_quiet_bits(duration));
    e.mem
        .set_u32(at + FIELD_2A8, engine_core::x87::x87_quiet_bits(strength));
    e.mem
        .set_u32(at + FIELD_2A4, engine_core::x87::x87_quiet_bits(strength));
    let ticks = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(TIMER_OBJECT))
    );
    e.mem.set_u32(
        at + FIELD_29C,
        crate::native::to_float(f64::from(ticks)).to_bits(),
    );
}

// Typed from 008006b0
pub fn update_timer_read_2(e: &mut Engine, this: Ptr) {
    const FIELD_284: u32 = 0x284;
    const TIMER_OBJECT: u32 = 0x011f_6394;
    const FIELD_288: u32 = 0x288;
    const FIELD_28C: u32 = 0x28c;
    let at = this.addr();
    e.mem.set_u8(at + FIELD_284, 1);
    let ticks = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(TIMER_OBJECT))
    );
    e.mem.set_u32(
        at + FIELD_288,
        crate::native::to_float(f64::from(ticks)).to_bits(),
    );
    e.mem.set_u32(at + FIELD_28C, 0.0f32.to_bits());
}

// Typed from 008007b0
pub fn update_wave(e: &mut Engine, this: Ptr, now: u32) {
    const SETTING: u32 = 0x011d_b7d8;
    const SETTING_2: u32 = 0x011d_b7c4;
    const FIELD_2AC: u32 = 0x2ac;
    const SETTING_3: u32 = 0x011d_b6c8;
    const FIELD_2B0: u32 = 0x2b0;
    let at = this.addr();
    let rate = component_float_setting(e, SETTING);
    let phase = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(now),
        ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(e.mem.u32(rate))))
        .wide(),
    )
    .to_bits();
    let wave = f64::from(engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00c5_d320,
        crate::geometry::noise::sample(e, crate::word_as(engine_core::x87::x87_quiet_bits(phase)))
    ));
    let wave = crate::native::to_float(
        (crate::native::Main24::narrow(wave) + crate::native::Main24::narrow(wave)).wide(),
    )
    .to_bits();
    let first = component_float_setting(e, SETTING_2);
    let value = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(wave),
    ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(e.mem.u32(first))))
    .wide();
    e.mem
        .set_u32(at + FIELD_2AC, crate::native::to_float(value).to_bits());
    let second = component_float_setting(e, SETTING_3);
    let value = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(wave),
    ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(e.mem.u32(second))))
    .wide();
    e.mem
        .set_u32(at + FIELD_2B0, crate::native::to_float(value).to_bits());
}

// Typed from 00800820
pub fn update_wave_2(e: &mut Engine, this: Ptr, now: u32) {
    const SETTING: u32 = 0x011d_b78c;
    const ONE_DOUBLE: u32 = 0x0101_2070;
    const HALF_DOUBLE: u32 = 0x0101_1588;
    const FIELD_2C0: u32 = 0x2c0;
    let rate = component_float_setting(e, SETTING);
    let phase = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(now),
        ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(e.mem.u32(rate))))
        .wide(),
    )
    .to_bits();
    let wave = f64::from(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_44d0,
        crate::cell_refs::reference_updates::teswater_query_crt_sin(
            e,
            f32::from_bits(engine_core::x87::x87_quiet_bits(phase))
        )
    ));
    let value = (crate::native::Main24::narrow(wave)
        + crate::native::Main24::narrow(e.mem.f64(ONE_DOUBLE)))
    .wide();
    let value = crate::native::to_float(
        (crate::native::Main24::narrow(value)
            * crate::native::Main24::narrow(e.mem.f64(HALF_DOUBLE)))
        .wide(),
    )
    .to_bits();
    e.mem.set_u32(
        this.addr() + FIELD_2C0,
        engine_core::x87::x87_quiet_bits(value),
    );
}

// Typed from 009f9f70
pub fn c_enum_pins_destruct(e: &mut Engine, this: Ptr) {
    const ENUM_PINS_VTABLE: u32 = 0x0109_3c50;
    const ARGUMENT: u32 = 0xc;
    const STEP: u32 = 0xc;
    const SLOT: u32 = 8;
    const ARGUMENT_2: u32 = 0x18;
    e.mem.set_u32(this.addr().wrapping_add(0), ENUM_PINS_VTABLE);
    let owner = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    e.vcall(owner.wrapping_add(STEP), SLOT, &args![]);
    e.inline_helper().call(
        0x009f_d320,
        &engine_core::args![Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT_2))],
    );
}

// Typed from 009fa100
pub fn c_enum_media_types_destruct(e: &mut Engine, this: Ptr) {
    const ENUM_MEDIA_TYPES_VTABLE: u32 = 0x0109_3c74;
    const ARGUMENT: u32 = 8;
    const STEP: u32 = 0xc;
    const SLOT: u32 = 8;
    e.mem
        .set_u32(this.addr().wrapping_add(0), ENUM_MEDIA_TYPES_VTABLE);
    let pin = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    e.vcall(pin.wrapping_add(STEP), SLOT, &args![]);
}

// Typed from 009fa2f0
pub fn get_u32(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x28;
    const STEP: u32 = 0xc;
    const SLOT: u32 = 4;
    let target = e
        .mem
        .u32(this.addr().wrapping_add(ARGUMENT))
        .wrapping_add(STEP);
    e.vcall(target, SLOT, &args![]).u32()
}

// Typed from 009fa310
pub fn get_u32_2(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x28;
    const STEP: u32 = 0xc;
    const SLOT: u32 = 8;
    let target = e
        .mem
        .u32(this.addr().wrapping_add(ARGUMENT))
        .wrapping_add(STEP);
    e.vcall(target, SLOT, &args![]).u32()
}

// Typed from 009fa400
pub fn e_pointer_update_e_pointer(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    const E_POINTER: u32 = 0x8000_4003;
    const ARGUMENT: u32 = 0x1c;
    const STEP: u32 = 0xc;
    const SLOT: u32 = 4;
    const ARGUMENT_2: u32 = 8;
    const ARGUMENT_3: u32 = 0x80;
    const STEP_2: u32 = 8;
    const ARGUMENT_4: u32 = 0x10;
    const ARGUMENT_5: u32 = 4;
    if out.is_null() {
        return E_POINTER;
    }
    let owner = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    let interface = if owner != 0 {
        owner.wrapping_add(STEP)
    } else {
        0u32
    };
    e.mem.set_u32(out.addr(), interface);
    if e.mem.u32(this.addr().wrapping_add(ARGUMENT)) != 0 {
        let owner = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
        e.vcall(owner.wrapping_add(STEP), SLOT, &args![]);
    }
    let name = e.mem.u32(this.addr().wrapping_add(ARGUMENT_2));
    if name != 0 {
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x009f_cff0, crate::dispatch::unplaced_b_g1::directshow::wide_string_copy_n(e, Ptr::<()>::new(out.addr().wrapping_add(ARGUMENT_2)),
                Ptr::<()>::new(name),
                ARGUMENT_3); inline);
    } else {
        e.mem.set_u16(out.addr().wrapping_add(STEP_2), 0);
    }
    let direction = e.mem.u32(this.addr().wrapping_add(ARGUMENT_4));
    e.mem
        .set_u32(out.addr().wrapping_add(ARGUMENT_5), direction);
    0
}

// Typed from 009fa4a0
pub fn c_async_output_pin_get_e_pointer(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    const E_POINTER: u32 = 0x8000_4003;
    const ARGUMENT: u32 = 0xc;
    const SLOT: u32 = 0x20;
    if out.is_null() {
        return E_POINTER;
    }
    let hr = e
        .vcall(
            (Ptr::<()>::new(this.addr().wrapping_sub(ARGUMENT))).addr(),
            SLOT,
            &args![out],
        )
        .u32();
    if (i32::from_ne_bytes(hr.to_ne_bytes())) < 0 {
        1
    } else {
        hr
    }
}

// Typed from 009fa960
pub fn c_media_sample_update_memcpy(e: &mut Engine, this: Ptr, size: u32, out: Ptr) -> u32 {
    const E_POINTER: u32 = 0x8000_4003;
    const VALUE: u32 = 0x30;
    const FRAME_BYTES: u32 = 0x30;
    const ARGUMENT: u32 = 4;
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0xffff_ffdf;
    const TO: u32 = 4;
    const FROM: u32 = 8;
    const TO_2: u32 = 0x28;
    const FROM_2: u32 = 0xc;
    const TO_3: u32 = 0x2c;
    const FROM_3: u32 = 0x14;
    const TO_4: u32 = 0xc;
    const FROM_4: u32 = 0x10;
    const TO_5: u32 = 0x10;
    const FROM_5: u32 = 0x20;
    const TO_6: u32 = 0x14;
    const FROM_6: u32 = 0x24;
    const TO_7: u32 = 0x18;
    const FROM_7: u32 = 0x28;
    const TO_8: u32 = 0x1c;
    const FROM_8: u32 = 0x2c;
    const TO_9: u32 = 0x20;
    const FROM_9: u32 = 0x40;
    const MASK_2: u32 = 8;
    const ARGUMENT_2: u32 = 0x3c;
    const FIELD_24: u32 = 0x24;
    if size == 0 {
        return 0;
    }
    if out.is_null() {
        return E_POINTER;
    }
    let count = size.min(VALUE);
    e.with_stack(FRAME_BYTES, |e, local| {
        let l = local.addr();
        let flags = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
        e.mem.set_u32(l + FIELD_8, flags & MASK);
        for (to, from) in [
            (TO, FROM),
            (TO_2, FROM_2),
            (TO_3, FROM_3),
            (TO_4, FROM_4),
            (TO_5, FROM_5),
            (TO_6, FROM_6),
            (TO_7, FROM_7),
            (TO_8, FROM_8),
            (TO_9, FROM_9),
        ] {
            let value = e.mem.u32(this.addr().wrapping_add(from));
            e.mem.set_u32(l + to, value);
        }
        e.mem.set_u32(l, count);
        let media_type = if (flags & MASK_2) != 0 {
            e.mem.u32(this.addr().wrapping_add(ARGUMENT_2))
        } else {
            0u32
        };
        e.mem.set_u32(l + FIELD_24, media_type);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(out),
                crate::word_as(local),
                crate::word_as(count)
            )
        );
    });
    0
}

// Typed from 009fb230
pub fn c_mem_allocator_get_step(e: &mut Engine, this: Ptr, id: Ptr, out: Ptr) -> u32 {
    const STEP: u32 = 8;
    const SLOT: u32 = 0;
    let outer = e.mem.u32(this.addr().wrapping_sub(STEP));
    e.vcall(outer, SLOT, &args![id, out]).u32()
}

// Typed from 009fb250
pub fn c_mem_allocator_get_step_2(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 8;
    const SLOT: u32 = 4;
    let outer = e.mem.u32(this.addr().wrapping_sub(STEP));
    e.vcall(outer, SLOT, &args![]).u32()
}

// Typed from 009fb270
pub fn c_mem_allocator_get_step_3(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 8;
    const SLOT: u32 = 8;
    let outer = e.mem.u32(this.addr().wrapping_sub(STEP));
    e.vcall(outer, SLOT, &args![]).u32()
}

// Typed from 009fb6f0
pub fn update_argument(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x2c;
    const ARGUMENT_2: u32 = 8;
    const ARGUMENT_3: u32 = 0xc;
    const ARGUMENT_4: u32 = 0x18;
    const SLOT: u32 = 0x18;
    const FIELD_1: i32 = 1;
    let section = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    component_enter(e, section);
    let mut result: u32 = 0;
    if e.mem.u32(this.addr().wrapping_add(ARGUMENT_2)) != 0 {
        let filter = Ptr::<()>::new(this.addr().wrapping_sub(ARGUMENT_3));
        let count = component_pin_count(e, filter);
        let mut index: i32 = 0;
        while index < count {
            let pin = component_pin_at(e, filter, index);
            if ({
                let base = Ptr::<()>::new(pin);
                e.mem.u32(base.addr().wrapping_add(ARGUMENT_4))
            }) != 0
            {
                let hr = e.vcall(pin, SLOT, &args![]).u32();
                if ((i32::from_ne_bytes(hr.to_ne_bytes())) < 0)
                    && (!((i32::from_ne_bytes(result.to_ne_bytes())) < 0))
                {
                    result = hr;
                }
            }
            index += FIELD_1;
        }
    }
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), 0);
    component_leave(e, section);
    result
}

// Typed from 009fb7a0
pub fn update_argument_2(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x2c;
    const ARGUMENT_2: u32 = 8;
    const ARGUMENT_3: u32 = 0xc;
    const ARGUMENT_4: u32 = 0x18;
    const SLOT: u32 = 0x14;
    const FIELD_1: i32 = 1;
    let section = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    component_enter(e, section);
    if e.mem.u32(this.addr().wrapping_add(ARGUMENT_2)) == 0 {
        let filter = Ptr::<()>::new(this.addr().wrapping_sub(ARGUMENT_3));
        let count = component_pin_count(e, filter);
        let mut index: i32 = 0;
        while index < count {
            let pin = component_pin_at(e, filter, index);
            if ({
                let base = Ptr::<()>::new(pin);
                e.mem.u32(base.addr().wrapping_add(ARGUMENT_4))
            }) != 0
            {
                let hr = e.vcall(pin, SLOT, &args![]).u32();
                if (i32::from_ne_bytes(hr.to_ne_bytes())) < 0 {
                    component_leave(e, section);
                    return hr;
                }
            }
            index += FIELD_1;
        }
    }
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), 1);
    component_leave(e, section);
    0
}

// Typed from 009fb960
pub fn c_async_reader_update_e_pointer(e: &mut Engine, this: Ptr, name: Ptr, out: Ptr) -> u32 {
    const E_POINTER: u32 = 0x8000_4003;
    const ARGUMENT: u32 = 0x2c;
    const ARGUMENT_2: u32 = 0xc;
    const SLOT: u32 = 0x18;
    const SLOT_2: u32 = 0x1c;
    const STEP: u32 = 0x14;
    const STEP_2: u32 = 0xc;
    const SLOT_3: u32 = 4;
    const FIELD_1: i32 = 1;
    const VFW_E_NOT_FOUND: u32 = 0x8004_0216;
    if out.is_null() {
        return E_POINTER;
    }
    let section = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    component_enter(e, section);
    let filter = (Ptr::<()>::new(this.addr().wrapping_sub(ARGUMENT_2))).addr();
    let count = i32::from_ne_bytes(e.vcall(filter, SLOT, &args![]).u32().to_ne_bytes());
    let mut index: i32 = 0;
    while index < count {
        let pin = e.vcall(filter, SLOT_2, &args![index]).u32();
        let pin_name = e.mem.u32(pin.wrapping_add(STEP));
        if engine_core::typed_call!(crate::dispatch::FAMILY, 0x009f_d030, crate::dispatch::unplaced_b_g1::directshow::wide_string_cmp(e, Ptr::<()>::new(pin_name), name); inline)
            == 0
        {
            let interface = pin.wrapping_add(STEP_2);
            e.mem.set_u32(out.addr(), interface);
            e.vcall(interface, SLOT_3, &args![]);
            component_leave(e, section);
            return 0;
        }
        index += FIELD_1;
    }
    e.mem.set_u32(out.addr(), 0);
    component_leave(e, section);
    VFW_E_NOT_FOUND
}

// Typed from 009fc600
pub fn c_enum_pins_construct(e: &mut Engine, this: Ptr, filter: Ptr, source: Ptr) -> Ptr {
    const ENUM_PINS_VTABLE: u32 = 0x0109_3c50;
    const ARGUMENT: u32 = 4;
    const ARGUMENT_2: u32 = 8;
    const ARGUMENT_3: u32 = 0xc;
    const ARGUMENT_4: u32 = 0x14;
    const ARGUMENT_5: u32 = 0x18;
    const STEP: u32 = 0xc;
    const SLOT: u32 = 4;
    const SLOT_2: u32 = 0x14;
    const ARGUMENT_6: u32 = 0x10;
    const SLOT_3: u32 = 0x18;
    e.mem.set_u32(this.addr().wrapping_add(0), ENUM_PINS_VTABLE);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), 0);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), 0);
    {
        let value = filter.addr();
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_3), value)
    };
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_4), 1);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_d120,
        crate::dispatch::operations::construct_4(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT_5))),
            0u32
        )
    );
    let held = e.mem.u32(this.addr().wrapping_add(ARGUMENT_3));
    e.vcall(held.wrapping_add(STEP), SLOT, &args![]);
    if source.is_null() {
        let held = e.mem.u32(this.addr().wrapping_add(ARGUMENT_3));
        let version = e.vcall(held, SLOT_2, &args![]).u32();
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_6), version);
        let held = e.mem.u32(this.addr().wrapping_add(ARGUMENT_3));
        let total = e.vcall(held, SLOT_3, &args![]).u32();
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), total);
    } else {
        let position = e.mem.u32(source.addr().wrapping_add(ARGUMENT));
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), position);
        let total = e.mem.u32(source.addr().wrapping_add(ARGUMENT_2));
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), total);
        let version = e.mem.u32(source.addr().wrapping_add(ARGUMENT_6));
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_6), version);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009f_d2d0,
            crate::dispatch::unplaced_b_g1::directshow::base_list_add_tail_list(
                e,
                Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT_5)),
                Ptr::<()>::new(source.addr().wrapping_add(ARGUMENT_5))
            )
        );
    }
    this
}

// Typed from 009fc780
pub fn c_enum_media_types_construct(e: &mut Engine, this: Ptr, pin: Ptr, source: Ptr) -> Ptr {
    const ARGUMENT: u32 = 8;
    const ENUM_MEDIA_TYPES_VTABLE: u32 = 0x0109_3c74;
    const ARGUMENT_2: u32 = 4;
    const ARGUMENT_3: u32 = 0x10;
    const STEP: u32 = 0xc;
    const SLOT: u32 = 4;
    const SLOT_2: u32 = 0x10;
    const ARGUMENT_4: u32 = 0xc;
    {
        let value = pin.addr();
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), value)
    };
    e.mem
        .set_u32(this.addr().wrapping_add(0), ENUM_MEDIA_TYPES_VTABLE);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), 0);
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_3), 1);
    e.vcall(pin.addr().wrapping_add(STEP), SLOT, &args![]);
    if source.is_null() {
        let held = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
        let version = e.vcall(held, SLOT_2, &args![]).u32();
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_4), version);
    } else {
        let position = e.mem.u32(source.addr().wrapping_add(ARGUMENT_2));
        e.mem
            .set_u32(this.addr().wrapping_add(ARGUMENT_2), position);
        let version = e.mem.u32(source.addr().wrapping_add(ARGUMENT_4));
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_4), version);
    }
    this
}

// Typed from 009fc990
pub fn e_pointer_query_e_pointer(e: &mut Engine, this: Ptr, receiver: Ptr, media_type: Ptr) -> u32 {
    const E_POINTER: u32 = 0x8000_4003;
    const ARGUMENT: u32 = 0x14;
    const ARGUMENT_2: u32 = 0xc;
    const VFW_E_ALREADY_CONNECTED: u32 = 0x8004_0204;
    const ARGUMENT_3: u32 = 0x1c;
    const STEP: u32 = 0x19;
    const VFW_E_NOT_STOPPED: u32 = 0x8004_0224;
    const SLOT: u32 = 0x2c;
    if receiver.is_null() {
        return E_POINTER;
    }
    let section = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    component_enter(e, section);
    if e.mem.u32(this.addr().wrapping_add(ARGUMENT_2)) != 0 {
        component_leave(e, section);
        return VFW_E_ALREADY_CONNECTED;
    }
    let owner = e.mem.u32(this.addr().wrapping_add(ARGUMENT_3));
    if (({
        let base = Ptr::<()>::new(owner);
        e.mem.u32(base.addr().wrapping_add(ARGUMENT))
    }) != 0)
        && (e.mem.u8(this.addr().wrapping_add(STEP)) == 0)
    {
        component_leave(e, section);
        return VFW_E_NOT_STOPPED;
    }
    let pin = Ptr::<()>::new(this.addr().wrapping_sub(ARGUMENT_2));
    let hr = engine_core::typed_call!(crate::dispatch::FAMILY, 0x009f_c0b0, crate::dispatch::unplaced_b_g1::directshow::base_pin_agree_media_type(e, pin, receiver, media_type); inline);
    if (i32::from_ne_bytes(hr.to_ne_bytes())) < 0 {
        e.vcall(pin.addr(), SLOT, &args![]);
        component_leave(e, section);
        return hr;
    }
    component_leave(e, section);
    0
}

// Typed from 009fcb90
pub fn initialize_critical_section_construct(
    e: &mut Engine,
    this: Ptr,
    name: Ptr,
    outer: Ptr,
    status: Ptr,
    semaphore: u32,
    callback: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x10;
    const LIMIT: u32 = 0x28;
    const LIMIT_2: u32 = 0x58;
    const STRIDE: u32 = 4;
    const ARGUMENT_2: u32 = 0x5c;
    const RECORD: u32 = 0x7fff_ffff;
    const ARGUMENT_3: u32 = 0x30;
    const E_OUTOFMEMORY: u32 = 0x8007_000e;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_cee0,
        crate::dispatch::operations::construct_3(
            e,
            crate::word_as(this),
            crate::word_as(name),
            crate::word_as(outer)
        )
    );
    e.call(
        0x00fd_f054,
        &args![Ptr::<()>::new(this.addr().wrapping_add(ARGUMENT))],
    );
    for at in (LIMIT..=LIMIT_2).step_by(STRIDE as usize) {
        e.mem.set_u32(this.addr().wrapping_add(at), 0);
    }
    e.mem
        .set_u32(this.addr().wrapping_add(ARGUMENT_2), callback);
    if semaphore != 0 {
        let handle = e.call(0x00fd_f0b4, &args![0u32, 0u32, RECORD, 0u32]).u32();
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_3), handle);
        if handle == 0 {
            e.mem.set_u32(status.addr(), E_OUTOFMEMORY);
        }
    }
    this
}

// Typed from 009fd530
pub fn query_argument(e: &mut Engine, this: Ptr, media_type: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x20;
    const ARGUMENT_2: u32 = 0x98;
    const ARGUMENT_3: u32 = 0x1a0;
    const ARGUMENT_4: u32 = 0x1b0;
    const INTERFACE_ID: u32 = 0x0109_3f04;
    const ARGUMENT_5: u32 = 0x10;
    let section = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    component_enter(e, section);
    let owner = Ptr::<()>::new(e.mem.u32(this.addr().wrapping_add(ARGUMENT_2)));
    let accepted = (engine_core::typed_call!(crate::dispatch::FAMILY, 0x009f_9980, crate::dispatch::unplaced_b_g1::directshow::guid_equal(e, Ptr::<()>::new(owner.addr().wrapping_add(ARGUMENT_3)),
                media_type); inline)
        != 0)
        && ({
            let subtype = Ptr::<()>::new(owner.addr().wrapping_add(ARGUMENT_4));
            (engine_core::typed_call!(crate::dispatch::FAMILY, 0x009f_9980, crate::dispatch::unplaced_b_g1::directshow::guid_equal(e, subtype, Ptr::<()>::new(INTERFACE_ID)); inline)
                != 0)
                || (engine_core::typed_call!(crate::dispatch::FAMILY, 0x009f_9980, crate::dispatch::unplaced_b_g1::directshow::guid_equal(e, subtype,
                            Ptr::<()>::new(media_type.addr().wrapping_add(ARGUMENT_5))); inline)
                    != 0)
        });
    component_leave(e, section);
    if accepted {
        0
    } else {
        1
    }
}

// Typed from 009fdf20
pub fn get_u32_3(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 4;
    const SLOT: u32 = 0x14;
    const ARGUMENT_2: u32 = 8;
    const ARGUMENT_3: u32 = 0xc;
    const SLOT_2: u32 = 4;
    const ARGUMENT_4: u32 = 0x24;
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT_5: u32 = 0x18;
    const ARGUMENT_6: u32 = 0x14;
    const ARGUMENT_7: u32 = 0x10;
    const SLOT_3: u32 = 8;
    const LIMIT: u32 = 0x0004_0000;
    const ARGUMENT_8: u32 = 0x1c;
    const SLOT_4: u32 = 0x40;
    const SLOT_5: u32 = 0x18;
    let target = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    e.vcall(target, SLOT, &args![]);
    let target = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    let first = e.mem.u32(this.addr().wrapping_add(ARGUMENT_2));
    let second = e.mem.u32(this.addr().wrapping_add(ARGUMENT_3));
    let hr = e.vcall(target, SLOT_2, &args![first, second]).u32();
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_4), hr);
    if hr == 0 {
        e.with_stack(FRAME_BYTES, |e, length| {
            let target = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
            let data = e.mem.u32(this.addr().wrapping_add(ARGUMENT_5));
            let size = e.mem.u32(this.addr().wrapping_add(ARGUMENT_6));
            let mode = e.mem.u32(this.addr().wrapping_add(ARGUMENT_7));
            let hr = e
                .vcall(target, SLOT_3, &args![data, size, mode, length])
                .u32();
            e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_4), hr);
            if hr == LIMIT {
                let sample = e.mem.u32(this.addr().wrapping_add(ARGUMENT_8));
                if sample != 0 {
                    e.vcall(sample, SLOT_4, &args![1u32]);
                    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_4), 0);
                }
            }
            let failed_hr = e.mem.u32(this.addr().wrapping_add(ARGUMENT_4));
            if i32::from_ne_bytes(failed_hr.to_ne_bytes()) < 0 {
                return;
            }
            let new_length = e.mem.u32(length.addr());
            if new_length != e.mem.u32(this.addr().wrapping_add(ARGUMENT_6)) {
                e.mem
                    .set_u32(this.addr().wrapping_add(ARGUMENT_6), new_length);
                e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_4), 1);
            } else {
                e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_4), 0);
            }
        });
    }
    let target = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    e.vcall(target, SLOT_5, &args![]);
    e.mem.u32(this.addr().wrapping_add(ARGUMENT_4))
}

// Typed from 009fdfe0
#[allow(clippy::too_many_arguments)]
pub fn e_pointer_update_e_pointer_2(
    e: &mut Engine,
    this: Ptr,
    position_low: u32,
    position_high: u32,
    length: u32,
    buffer: u32,
    out_length: Ptr,
    sample: u32,
) -> u32 {
    const E_POINTER: u32 = 0x8000_4003;
    const VFW_E_BADALIGN: u32 = 0x8004_020e;
    const FRAME_BYTES: u32 = 0x28;
    const ARGUMENT: u32 = 0x18;
    const ARGUMENT_2: u32 = 0x14;
    if out_length.is_null() {
        return E_POINTER;
    }
    if (position_low & component_reader_alignment(e, this).wrapping_sub(1)) != 0 {
        return VFW_E_BADALIGN;
    }
    if (length & component_reader_alignment(e, this).wrapping_sub(1)) != 0 {
        return VFW_E_BADALIGN;
    }
    if (buffer & component_reader_alignment(e, this).wrapping_sub(1)) != 0 {
        return VFW_E_BADALIGN;
    }
    e.with_stack(FRAME_BYTES, |e, request| {
        let held = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
        let hr = e
            .call(
                0x009f_ded0,
                &args![
                    request,
                    this.addr(),
                    held,
                    position_low,
                    position_high,
                    length,
                    1u32,
                    buffer,
                    sample,
                    0u32
                ],
            )
            .u32();
        if (i32::from_ne_bytes(hr.to_ne_bytes())) < 0 {
            return hr;
        }
        let result = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009f_df20,
            crate::dispatch::runtime_objects::get_u32_3(e, crate::word_as(request)); inline);
        let done = e.mem.u32(request.addr().wrapping_add(ARGUMENT_2));
        e.mem.set_u32(out_length.addr(), done);
        result
    })
}

// Typed from 009fe100
pub fn update_frame_bytes(
    e: &mut Engine,
    this: Ptr,
    position_low: u32,
    position_high: u32,
    length: u32,
    buffer: u32,
) -> u32 {
    const FRAME_BYTES: u32 = 4;
    const FRAME_BYTES_2: u32 = 0x28;
    const ARGUMENT: u32 = 0x18;
    let aligned = (((position_low & component_reader_alignment(e, this).wrapping_sub(1)) == 0)
        && ((length & component_reader_alignment(e, this).wrapping_sub(1)) == 0))
        && ((buffer & component_reader_alignment(e, this).wrapping_sub(1)) == 0);
    if aligned {
        return e.with_stack(FRAME_BYTES, |e, buffer_slot| {
            e.mem.set_u32(buffer_slot.addr(), buffer);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x009f_dfe0,
                crate::dispatch::runtime_objects::e_pointer_update_e_pointer_2(
                    e,
                    crate::word_as(this),
                    crate::word_as(position_low),
                    crate::word_as(position_high),
                    crate::word_as(length),
                    crate::word_as(buffer),
                    crate::word_as(buffer_slot),
                    0u32
                ); inline)
        });
    }
    e.with_stack(FRAME_BYTES_2, |e, request| {
        let held = e.mem.u32(this.addr().wrapping_add(ARGUMENT));
        let hr = e
            .call(
                0x009f_ded0,
                &args![
                    request,
                    this.addr(),
                    held,
                    position_low,
                    position_high,
                    length,
                    0u32,
                    buffer,
                    0u32,
                    0u32
                ],
            )
            .u32();
        if (i32::from_ne_bytes(hr.to_ne_bytes())) < 0 {
            return hr;
        }
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009f_df20,
            crate::dispatch::runtime_objects::get_u32_3(e, crate::word_as(request)); inline)
    })
}

// Typed from 009fe420
pub fn set_event_update_set_event(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 0x1c;
    const ARGUMENT: u32 = 0x70;
    const ARGUMENT_2: u32 = 0x74;
    const ARGUMENT_3: u32 = 0x78;
    let section = this.addr().wrapping_add(STEP);
    component_enter(e, section);
    let mut request = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_e2f0,
        crate::dispatch::components::query_reset_event(e, crate::word_as(this))
    );
    while request != 0 {
        let busy = e
            .mem
            .u32(this.addr().wrapping_add(ARGUMENT))
            .wrapping_add(1);
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), busy);
        component_leave(e, section);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009f_df20,
            crate::dispatch::runtime_objects::get_u32_3(e, crate::word_as(Ptr::<()>::new(request))); inline);
        component_enter(e, section);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009f_e3f0,
            crate::dispatch::operations::set_event_query_set_event(
                e,
                crate::word_as(this),
                crate::word_as(Ptr::<()>::new(request))
            )
        );
        let busy = e
            .mem
            .u32(this.addr().wrapping_add(ARGUMENT))
            .wrapping_sub(1);
        e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), busy);
        if (busy == 0) && (e.mem.u32(this.addr().wrapping_add(ARGUMENT_2)) != 0) {
            let event = e.mem.u32(this.addr().wrapping_add(ARGUMENT_3));
            e.call(0x00fd_f0d0, &args![event]);
        }
        component_leave(e, section);
        component_enter(e, section);
        request = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009f_e2f0,
            crate::dispatch::components::query_reset_event(e, crate::word_as(this))
        );
    }
    component_leave(e, section);
}

// Typed from 00a23750
pub fn update_ftol(e: &mut Engine, this: Ptr, joystick: i32, value: f32) -> u32 {
    const FRAME_BYTES: u32 = 0x14;
    const WORD: u32 = 0x14;
    const AT: u32 = 4;
    const WORD_2: u32 = 0x10;
    const AT_2: u32 = 0xc;
    const AT_3: u32 = 8;
    const DEAD_ZONE_SCALE: u32 = 0x0102_f078;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0x18;
    const ARGUMENT: u32 = 5;
    let device = component_joystick_device(e, this, joystick);
    e.with_stack(FRAME_BYTES, |e, block| {
        let b = block.addr();
        for (at, word) in [(0, WORD), (AT, WORD_2), (AT_2, 0), (AT_3, 0)] {
            e.mem.set_u32(b + at, word);
        }
        let scaled = (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(value.to_bits()),
        ))) * crate::native::Main24::narrow(e.mem.f64(DEAD_ZONE_SCALE)))
        .wide();
        let dead_zone = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, scaled)
        ))
        .u32();
        e.mem.set_u32(b + FIELD_10, dead_zone);
        e.vcall(device, SLOT, &args![ARGUMENT, block]).u32()
    })
}

// Typed from 00a257c0
pub fn invoke_ftol2(e: &mut Engine, this: u32, value: f32) {
    const ENABLED_FLAG: u32 = 0x011f_35c8;
    const FIELD_1B88: u32 = 0x1b88;
    const SCALE: u32 = 0x0101_7b70;
    const FIELD_1B80: u32 = 0x1b80;
    if e.mem.u8(ENABLED_FLAG) == 0 {
        return;
    }
    if e.mem.u8(this + FIELD_1B88) == 0 {
        return;
    }
    let scaled = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(value.to_bits()),
    ))) * crate::native::Main24::narrow(e.mem.f64(SCALE)))
    .wide();
    let whole = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, scaled)
    ))
    .u32();
    let object = e.mem.u32(this + FIELD_1B80);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_69f0,
        crate::dispatch::runtime_objects::x_input_set_state_update_frame_bytes(
            e,
            crate::word_as(object),
            crate::word_as(whole)
        )
    );
}

// Typed from 00a26b00
pub fn query_offset(e: &mut Engine, first: u32, second: u32) -> u32 {
    const FIELD_4: u32 = 4;
    let base = engine_core::typed_call!(
        crate::anim_keys::FAMILY,
        0x00a3_d520,
        crate::anim_keys::key_ops::times_equal(e, Ptr::new(first), Ptr::new(second))
    );
    if (base.to_le_bytes()[0]) == 0 {
        return base;
    }
    let a = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(first + FIELD_4),
    )));
    let b = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(second + FIELD_4),
    )));
    u32::from(a == b)
}

// Typed from 00a30750
pub fn release(e: &mut Engine, this: Ptr) {
    const LIMIT: u32 = 5;
    const VALUE: u32 = 4;
    const NO_STRING_HANDLE: u32 = 0x0109_b220;
    const STEP: u32 = 8;
    for i in (0..LIMIT).rev() {
        let handle = e.mem.u32(this.addr() + VALUE * i);
        if handle != e.mem.u32(NO_STRING_HANDLE) {
            e.call(0x00fd_f1c4, &args![handle.wrapping_sub(STEP)]);
        }
    }
}

// Typed from 00a316a0
pub fn ni_object_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const NI_CONTROLLER_SEQUENCE_VTABLE: u32 = 0x0109_6584;
    const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
    const FIELD_8: u32 = 8;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_20: u32 = 0x20;
    const FIELD_28: u32 = 0x28;
    const BEGIN_KEY_TIME_FLOAT: u32 = 0x0109_6548;
    const FIELD_24: u32 = 0x24;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_40: u32 = 0x40;
    const NO_TIME_FLOAT: u32 = 0x0101_5f5c;
    const FIELD_44: u32 = 0x44;
    const FIELD_30: u32 = 0x30;
    const FIELD_58: u32 = 0x58;
    const FIELD_34: u32 = 0x34;
    const FIELD_38: u32 = 0x38;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_48: u32 = 0x48;
    const FIELD_4C: u32 = 0x4c;
    const FIELD_50: u32 = 0x50;
    const FIELD_54: u32 = 0x54;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_60: u32 = 0x60;
    const FIELD_64: u32 = 0x64;
    const FIELD_6C: u32 = 0x6c;
    const FIELD_72: u32 = 0x72;
    const FIELD_68: u32 = 0x68;
    const FIELD_70: u32 = 0x70;
    let a = this.addr();
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3a0, crate::nimain::object::construct(e, crate::word_as(this)); registers this);
    let one = 1.0f32.to_bits();
    e.mem.set_u32(a, NI_CONTROLLER_SEQUENCE_VTABLE);
    let empty = e.mem.u32(EMPTY_FIXED_STRING);
    e.mem.set_u32(a + FIELD_8, empty);
    e.mem.set_u32(a + FIELD_1C, one);
    for offset in [FIELD_C, FIELD_10, FIELD_14, FIELD_18, FIELD_20] {
        e.mem.set_u32(a + offset, 0);
    }
    e.mem.set_u32(a + FIELD_28, one);
    let begin = crate::native::to_float(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(e.mem.u32(BEGIN_KEY_TIME_FLOAT)),
    )))
    .to_bits();
    e.mem.set_u32(a + FIELD_24, 0);
    e.mem.set_u32(a + FIELD_2C, begin);
    e.mem.set_u32(a + FIELD_40, 0);
    let no_time = crate::native::to_float(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(e.mem.u32(NO_TIME_FLOAT)),
    )))
    .to_bits();
    e.mem.set_u32(a + FIELD_44, 0);
    e.mem.set_u32(a + FIELD_30, no_time);
    e.mem.set_u32(a + FIELD_58, 0);
    for offset in [
        FIELD_34, FIELD_38, FIELD_3C, FIELD_48, FIELD_4C, FIELD_50, FIELD_54,
    ] {
        e.mem.set_u32(a + offset, no_time);
    }
    let empty = e.mem.u32(EMPTY_FIXED_STRING);
    e.mem.set_u32(a + FIELD_5C, empty);
    e.mem.set_u32(a + FIELD_60, 0);
    e.mem.set_u32(a + FIELD_64, 0);
    e.mem.set_u32(a + FIELD_6C, 0);
    e.mem.set_u8(a + FIELD_72, 0);
    e.mem.set_u16(a + FIELD_68, u16::MAX);
    e.mem.set_u16(a + FIELD_70, 0);
    this
}

// Typed from 00a362f0
pub fn construct_transform_element(e: &mut Engine, this: Ptr) -> Ptr {
    const HALF: u32 = 4;
    const HALF_2: u32 = 0x24;
    const COUNT: u32 = 3;
    const POINT_SOURCE: u32 = 0x011a_8400;
    const STEP: u32 = 4;
    const COUNT_2: u32 = 4;
    const QUATERNION_SOURCE: u32 = 0x011f_3704;
    const FIELD_C: u32 = 0xc;
    const LOW_EXTENT: u32 = 0x0109_6b8c;
    const FIELD_1C: u32 = 0x1c;
    const NO_DISTANCE: u32 = 0x0101_5f5c;
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_14: u32 = 0x14;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_34: u32 = 0x34;
    const FIELD_40: u32 = 0x40;
    const COUNT_3: u32 = 9;
    const MATRIX_SOURCE: u32 = 0x011a_9448;
    const MATRIX: u32 = 0x44;
    let base = this.addr();
    for half in [HALF, HALF_2] {
        for word in 0..COUNT {
            let value = e.mem.u32(POINT_SOURCE + word * STEP);
            e.mem.set_u32((base + half) + word * STEP, value);
        }
        for word in 0..COUNT_2 {
            let value = e.mem.u32(QUATERNION_SOURCE + word * STEP);
            e.mem
                .set_u32(((base + half) + FIELD_C) + word * STEP, value);
        }
        let value = engine_core::x87::x87_quiet_bits(e.mem.u32(LOW_EXTENT));
        e.mem.set_u32((base + half) + FIELD_1C, value);
    }
    let sentinel = engine_core::x87::x87_quiet_bits(e.mem.u32(NO_DISTANCE));
    for offset in [
        FIELD_0, FIELD_4, FIELD_14, FIELD_20, FIELD_24, FIELD_34, FIELD_40,
    ] {
        e.mem.set_u32(base + offset, sentinel);
    }
    for word in 0..COUNT_3 {
        let value = e.mem.u32(MATRIX_SOURCE + word * STEP);
        e.mem.set_u32((base + MATRIX) + word * STEP, value);
    }
    this
}

// Typed from 00a3fa30
pub fn ni_transform_interpolator_construct(e: &mut Engine, this: Ptr, data: Ptr) -> Ptr {
    const NI_TRANSFORM_INTERPOLATOR_VTABLE: u32 = 0x0109_7314;
    const COUNT: u32 = 3;
    const TRANSLATE_SOURCE: u32 = 0x011a_8400;
    const VALUE: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const COUNT_2: u32 = 4;
    const ROTATE_SOURCE: u32 = 0x011f_3704;
    const FIELD_18: u32 = 0x18;
    const SCALE_SOURCE: u32 = 0x0109_6b8c;
    const FIELD_28: u32 = 0x28;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_4: u32 = 4;
    const NO_VALUE_FLOAT: u32 = 0x0101_5f5c;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_34: u32 = 0x34;
    const FIELD_30: u32 = 0x30;
    const FIELD_32: u32 = 0x32;
    const FIELD_44: u32 = 0x44;
    let a = this.addr();
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00a3_ca10,
        crate::animation::key_based_interp::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(a, NI_TRANSFORM_INTERPOLATOR_VTABLE);
    for word in 0..COUNT {
        let value = e.mem.u32(TRANSLATE_SOURCE + VALUE * word);
        e.mem.set_u32((a + FIELD_C) + VALUE * word, value);
    }
    for word in 0..COUNT_2 {
        let value = e.mem.u32(ROTATE_SOURCE + VALUE * word);
        e.mem.set_u32((a + FIELD_18) + VALUE * word, value);
    }
    let scale = crate::native::to_float(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(e.mem.u32(SCALE_SOURCE)),
    )))
    .to_bits();
    e.mem.set_u32(a + FIELD_28, scale);
    e.mem.set_u32(a + FIELD_2C, data.addr());
    if data.addr() != 0 {
        e.call(0x00fd_f1c0, &args![data.addr() + FIELD_4]);
    }
    let no_value = crate::native::to_float(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(e.mem.u32(NO_VALUE_FLOAT)),
    )))
    .to_bits();
    e.mem.set_u32(a + FIELD_C, no_value);
    e.mem.set_u32(a + FIELD_1C, no_value);
    e.mem.set_u16(a + FIELD_34, 0);
    e.mem.set_u32(a + FIELD_28, no_value);
    e.mem.set_u16(a + FIELD_30, 0);
    e.mem.set_u16(a + FIELD_32, 0);
    e.mem.set_u8(a + FIELD_44, 0);
    this
}

// Typed from 00a5b5a0
pub fn update_enter_critical_section(e: &mut Engine, this: Ptr, handle: Ptr, length: u32) {
    const TLS_CONTEXT: u32 = 0x2b4;
    const STRING_CONTEXT: u32 = 8;
    const CRITICAL_SECTION: u32 = 0x2080;
    const M_US_E_SIZE: u32 = 0xc;
    const BUCKET_COLLISIONS: u32 = 0x011f_42c8;
    const INSERTED_STRINGS: u32 = 0x011f_42c4;
    let context = e.tls().wrapping_add(TLS_CONTEXT);
    let saved = e.mem.u32(context);
    e.mem.set_u32(context, STRING_CONTEXT);
    let string = Ptr::<()>::new(e.mem.u32(handle.addr()));
    let index = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a5_b270,
        crate::dispatch::unplaced_b_g2::global_string_hash(e, string, length); inline
    );
    let section = this.addr().wrapping_add(CRITICAL_SECTION);
    e.call(0x00fd_f05c, &args![section]);
    let slots = component_bucket(this, index);
    if e.mem.u16(slots.byte_add(M_US_E_SIZE).addr()) != 0 {
        let collisions = e.mem.u32(BUCKET_COLLISIONS);
        e.mem.set_u32(BUCKET_COLLISIONS, collisions.wrapping_add(1));
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a5_b4b0,
        crate::dispatch::runtime_objects::ni_t_array_update_array_set_size(
            e,
            crate::word_as(slots),
            crate::word_as(handle)
        ); inline);
    let inserted = e.mem.u32(INSERTED_STRINGS);
    e.mem.set_u32(INSERTED_STRINGS, inserted.wrapping_add(1));
    e.call(0x00fd_f100, &args![section]);
    e.mem.set_u32(context, saved);
}

// Typed from 00a62090
pub fn release_global_objects(e: &mut Engine) {
    const PALETTE_OBJECT: u32 = 0x011f_4468;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    const PALETTE_ENTRIES: u32 = 0x011f_4464;
    const STEP: u32 = 4;
    const ENTRY_SIZE: u32 = 0xb28;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a6_2030,
        crate::dispatch::unplaced_b_g2::texture_palette_clear_all(e); inline
    );
    let object = e.mem.u32(PALETTE_OBJECT);
    if object != 0 {
        engine_core::typed_call!(
            crate::render::FAMILY,
            0x00a6_15c0,
            crate::render::texture_palette::entry_map_clear(e, crate::word_as(object))
        );
        e.call(0x00aa_4060, &args![MEMORY_MANAGER, object]);
    }
    let entries = e.mem.u32(PALETTE_ENTRIES);
    e.mem.set_u32(PALETTE_OBJECT, 0);
    if entries != 0 {
        let block = entries.wrapping_sub(STEP);
        let count = e.mem.u32(block);
        let mut entry = count.wrapping_mul(ENTRY_SIZE).wrapping_add(entries);
        let mut remaining = i32::from_ne_bytes(count.wrapping_sub(1).to_ne_bytes());
        while remaining >= 0 {
            entry = entry.wrapping_sub(ENTRY_SIZE);
            engine_core::typed_call!(
                crate::render::FAMILY,
                0x00a6_1ec0,
                crate::render::texture_palette::tex_map_clear(e, crate::word_as(entry))
            );
            remaining = remaining.wrapping_sub(1);
        }
        e.call(0x00aa_4060, &args![MEMORY_MANAGER, block]);
    }
    e.mem.set_u32(PALETTE_ENTRIES, 0);
}

// Typed from 00a981d0
pub fn ni_persistent_src_texture_renderer_data_construct(e: &mut Engine, this: u32) -> u32 {
    const RENDERER_DATA_VTABLE: u32 = 0x010a_080c;
    const FIELD_14: u32 = 0x14;
    const FIELD_58: u32 = 0x58;
    const FIELD_59: u32 = 0x59;
    const FIELD_5A: u32 = 0x5a;
    const FIELD_5B: u32 = 0x5b;
    const LIMIT: u32 = 0x60;
    const LIMIT_2: u32 = 0x8c;
    const STRIDE: u32 = 4;
    const PERSISTENT_SRC_VTABLE: u32 = 0x010a_08ac;
    const FIELD_90: u32 = 0x90;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3a0, crate::nimain::object::construct(e, crate::word_as(this)); registers this);
    e.mem.set_u32(this, RENDERER_DATA_VTABLE);
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_cca0,
        crate::nimain::pixel_format::default(e, crate::word_as(this + FIELD_14))
    );
    e.mem.set_u8(this + FIELD_58, u8::MAX);
    e.mem.set_u8(this + FIELD_59, u8::MAX);
    e.mem.set_u8(this + FIELD_5A, u8::MAX);
    e.mem.set_u8(this + FIELD_5B, 0);
    for offset in (LIMIT..=LIMIT_2).step_by(STRIDE as usize) {
        e.mem.set_u32(this + offset, 0);
    }
    e.mem.set_u32(this, PERSISTENT_SRC_VTABLE);
    e.mem.set_u32(this + FIELD_90, 0);
    e.mem.set_u32(this + FIELD_8, 0);
    e.mem.set_u32(this + FIELD_C, 0);
    e.mem.set_u32(this + FIELD_10, 0);
    this
}

// Typed from 00aa1d60
pub fn initialize_high(e: &mut Engine, values: u32, count: u32) {
    const HIGH: u32 = 7;
    const HIGH_2: u32 = 6;
    const LOW: u32 = 2;
    const HIGH_3: u32 = 5;
    const LOW_2: u32 = 3;
    const HIGH_4: u32 = 4;
    const STEP: u32 = 8;
    let mut at = values;
    for _ in 0..count {
        for (low, high) in [(0, HIGH), (1, HIGH_2), (LOW, HIGH_3), (LOW_2, HIGH_4)] {
            let upper = e.mem.u8(at + high);
            let lower = e.mem.u8(at + low);
            e.mem.set_u8(at + low, upper);
            e.mem.set_u8(at + high, lower);
        }
        at = at.wrapping_add(STEP);
    }
}

// Typed from 00aa98f0
pub fn abstract_heap_update_enter_critical_section(e: &mut Engine, this: Ptr, data: Ptr) {
    const HEAP_CRITICAL_SECTION: u32 = 0x20d8;
    const STEP: u32 = 8;
    const BLOCK_SIZE_FLAGS: u32 = 4;
    const BLOCK_SIZE_MASK: u32 = 0x0fff_ffff;
    const HEAP_BLOCK_MEM_ALLOCATED: u32 = 0x2c;
    if data.is_null() {
        return;
    }
    let heap = this.addr();
    e.call(0x00fd_f05c, &args![heap + HEAP_CRITICAL_SECTION]);
    let block = data.addr().wrapping_sub(STEP);
    let size = e.mem.u32(block + BLOCK_SIZE_FLAGS) & BLOCK_SIZE_MASK;
    let allocated = e
        .mem
        .u32(heap + HEAP_BLOCK_MEM_ALLOCATED)
        .wrapping_sub(size.wrapping_add(STEP));
    e.mem.set_u32(heap + HEAP_BLOCK_MEM_ALLOCATED, allocated);
    engine_core::typed_call!(
        super::FAMILY,
        0x00aa_9d30,
        super::unplaced_b_g4_a::fn_00aa9d30(e, this, Ptr::new(block))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_9bd0,
        crate::dispatch::unplaced_b_g2::abstract_heap_coalesce_block(e, crate::word_as(this), Ptr::<()>::new(block)); inline
    );
    e.call(0x00fd_f100, &args![heap + HEAP_CRITICAL_SECTION]);
}

// Typed from 00ae8090
pub fn remove_pos_update_remove_head(e: &mut Engine, this: Ptr, position: Ptr) -> u32 {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    let (list, at) = (this.addr(), position.addr());
    let node = e.mem.u32(at);
    if node == e.mem.u32(list) {
        let next = e.mem.u32(node);
        e.mem.set_u32(at, next);
        return engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00ae_7f90,
            crate::shader::program_factory::pointer_list_remove_head(e, crate::word_as(this))
        );
    }
    if node == e.mem.u32(list + FIELD_4) {
        e.mem.set_u32(at, 0);
        return engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00ae_8010,
            crate::dispatch::methods::remove_tail_update_free_node(e, crate::word_as(this))
        );
    }
    let previous = e.mem.u32(node + FIELD_4);
    let next = e.mem.u32(node);
    e.mem.set_u32(at, next);
    if previous != 0 {
        e.mem.set_u32(previous, next);
    }
    if next != 0 {
        e.mem.set_u32(next + FIELD_4, previous);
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

// Typed from 00afeef0
pub fn set_file_pointer_ex_update_set_file_pointer_ex(
    e: &mut Engine,
    this: Ptr,
    distance_low: u32,
    distance_high: u32,
    method: u32,
    position: Ptr,
) -> u32 {
    const FRAME_BYTES: u32 = 8;
    const FILE_OVERLAPPED_FLAG: u32 = 0xc;
    const VALUE: u32 = 4;
    const FILE_HANDLE: u32 = 0x10;
    const CASE: u32 = 2;
    const CASE_2: u32 = 3;
    const VALUE_2: u32 = 2;
    const CASE_3: u32 = 0x13;
    const VALUE_3: u32 = 3;
    const FIELD_4: u32 = 4;
    let base = this.addr();
    e.with_stack(FRAME_BYTES, |e, moved| {
        if e.mem.u8(base + FILE_OVERLAPPED_FLAG) != 0 {
            return VALUE;
        }
        let handle = e.mem.u32(base + FILE_HANDLE);
        let done = e
            .call(
                0x00fd_f140,
                &args![handle, distance_low, distance_high, moved, method],
            )
            .u32();
        if done == 0 {
            return match e.call(0x00fd_f094, &args![]).u32() {
                0 => 0,
                CASE => 1,
                CASE_2 => VALUE_2,
                CASE_3 => VALUE_3,
                _ => VALUE,
            };
        }
        let low = e.mem.u32(moved.addr());
        e.mem.set_u32(position.addr(), low);
        let high = e.mem.u32(moved.addr() + FIELD_4);
        e.mem.set_u32(position.addr() + FIELD_4, high);
        0
    })
}

// Typed from 00b04420
pub fn update_member_clear(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    let base = this.addr();
    for offset in [FIELD_4, FIELD_C, FIELD_14] {
        let block = e.mem.u32(base + offset);
        component_memory_free(e, block);
        e.mem.set_u32(base + offset, 0);
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0044_a730, crate::forms::debug_string::tidy(e, crate::word_as(base + FIELD_18), true, 0u32); words base + FIELD_18, 1u32, 0u32);
}

// Typed from 00b4aad0
pub fn install_table_and_call(e: &mut Engine, state: u32) {
    const TS_LITERAL_DESCRIPTOR: u32 = 0xb10;
    const TS_LITERAL_TREE: u32 = 0x8c;
    const STATIC_LITERAL_DESCRIPTOR: u32 = 0x011a_d770;
    const TS_DISTANCE_DESCRIPTOR: u32 = 0xb1c;
    const TS_DISTANCE_TREE: u32 = 0x980;
    const STATIC_DISTANCE_DESCRIPTOR: u32 = 0x011a_d784;
    const TS_BIT_LENGTH_DESCRIPTOR: u32 = 0xb28;
    const TS_BIT_LENGTH_TREE: u32 = 0xa74;
    const STATIC_BIT_LENGTH_DESCRIPTOR: u32 = 0x011a_d798;
    const FIELD_8: u32 = 8;
    const TS_BIT_BUFFER: u32 = 0x16b0;
    const TS_BIT_COUNT: u32 = 0x16b4;
    const TS_LAST_END_LENGTH: u32 = 0x16ac;
    const VALUE: u32 = 8;
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00b4_ab70,
        crate::archives::unplaced_b_g3::tr_static_init(e);
        inline
    );
    for (descriptor, tree, statics) in [
        (
            TS_LITERAL_DESCRIPTOR,
            TS_LITERAL_TREE,
            STATIC_LITERAL_DESCRIPTOR,
        ),
        (
            TS_DISTANCE_DESCRIPTOR,
            TS_DISTANCE_TREE,
            STATIC_DISTANCE_DESCRIPTOR,
        ),
        (
            TS_BIT_LENGTH_DESCRIPTOR,
            TS_BIT_LENGTH_TREE,
            STATIC_BIT_LENGTH_DESCRIPTOR,
        ),
    ] {
        e.mem.set_u32(state + descriptor, state + tree);
        e.mem.set_u32((state + descriptor) + FIELD_8, statics);
    }
    e.mem.set_u16(state + TS_BIT_BUFFER, 0);
    e.mem.set_u32(state + TS_BIT_COUNT, 0);
    e.mem.set_u32(state + TS_LAST_END_LENGTH, VALUE);
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00b4_ab80,
        crate::archives::unplaced_b_g3::init_block(e, state);
        inline
    );
}

// Typed from 00b4ac50
pub fn update_argument_3(e: &mut Engine, state: u32, buffer: u32, length: u32, last: u32) {
    const ARGUMENT: i32 = 3;
    component_send_bits(e, state, last, ARGUMENT);
    e.inline_helper()
        .call(0x00b4_dca0, &args![state, buffer, length, 1u32]);
}

// Typed from 00b4ad90
pub fn update_in_order(e: &mut Engine, state: u32) {
    const ARGUMENT: u32 = 2;
    const ARGUMENT_2: i32 = 3;
    const ARGUMENT_3: i32 = 7;
    const TS_LAST_END_LENGTH: u32 = 0x16ac;
    const STEP: i32 = 0xb;
    const TS_BIT_COUNT: u32 = 0x16b4;
    const LIMIT: i32 = 9;
    const VALUE: u32 = 7;
    component_send_bits(e, state, ARGUMENT, ARGUMENT_2);
    component_send_bits(e, state, 0, ARGUMENT_3);
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00b4_daf0,
        crate::archives::unplaced_b_g3::bi_flush(e, state);
        inline
    );
    let room = e
        .mem
        .i32(state + TS_LAST_END_LENGTH)
        .wrapping_add(STEP)
        .wrapping_sub(e.mem.i32(state + TS_BIT_COUNT));
    if room < LIMIT {
        component_send_bits(e, state, ARGUMENT, ARGUMENT_2);
        component_send_bits(e, state, 0, ARGUMENT_3);
        engine_core::typed_call!(
            crate::archives::FAMILY,
            0x00b4_daf0,
            crate::archives::unplaced_b_g3::bi_flush(e, state);
            inline
        );
    }
    e.mem.set_u32(state + TS_LAST_END_LENGTH, VALUE);
}

// Typed from 00c050b0
pub fn reset_effect_parameters(e: &mut Engine, this: Ptr, first: u32, mask: u32) {
    const FIELD_5: u32 = 5;
    const LIMIT: u32 = 0x68;
    const LIMIT_2: u32 = 0x84;
    const STRIDE: u32 = 4;
    const FIELD_60: u32 = 0x60;
    const FIELD_64: u32 = 0x64;
    const COUNT: u32 = 4;
    const FIELD_68: u32 = 0x68;
    const VALUE: u32 = 4;
    let base = this.addr();
    e.mem.set_u8(base + FIELD_5, 1);
    for offset in (LIMIT..=LIMIT_2).step_by(STRIDE as usize) {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u32(base + FIELD_60, first);
    e.mem.set_u32(base + FIELD_64, mask);
    for bit in 0..COUNT {
        let value = if (mask & (1 << bit)) != 0 {
            1.0f32
        } else {
            0.0f32
        };
        e.mem
            .set_u32((base + FIELD_68) + VALUE * bit, value.to_bits());
    }
}

// Typed from 00c33090
pub fn get_u32_4(e: &mut Engine, key: u32) -> u32 {
    const VALUE: u32 = 9;
    const STEP: i32 = 0x53;
    const CASE: u32 = 0x20;
    const VALUE_2: u32 = 6;
    const CASE_2: u32 = 0xe;
    const VALUE_3: u32 = 8;
    const CASE_3: u32 = 0xf;
    const CASE_4: u32 = 0x10;
    const CASE_5: u32 = 0x13;
    const VALUE_4: u32 = 5;
    const CASE_6: u32 = 0x15;
    const VALUE_5: u32 = 2;
    const CASE_7: u32 = 0x16;
    const VALUE_6: u32 = 3;
    const CASE_8: u32 = 0x1f;
    const VALUE_7: u32 = 7;
    const CASE_9: u32 = 0x22;
    const VALUE_8: u32 = 4;
    if key == 0 {
        return VALUE;
    }
    let first = i32::from(i8::from_ne_bytes(e.mem.u8(key).to_ne_bytes()));
    match u32::from_ne_bytes(first.wrapping_sub(STEP).to_ne_bytes()) {
        0 | CASE => VALUE_2,
        CASE_2 => VALUE_3,
        CASE_3 => 0,
        CASE_4 => 1,
        CASE_5 => VALUE_4,
        CASE_6 => VALUE_5,
        CASE_7 => VALUE_6,
        CASE_8 => VALUE_7,
        CASE_9 => VALUE_8,
        _ => VALUE,
    }
}

// Typed from 00c64fd0
pub fn bs_attach_points_copy_members(e: &mut Engine, this: Ptr, destination: Ptr, process: Ptr) {
    const FIELD_18: u32 = 0x18;
    const ATTACH_POINTS_ARRAY: u32 = 0xc;
    const STEP: u32 = 4;
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b330,
        crate::nimain::extra_data::copy_members(e, this, destination, process.addr())
    );
    let count = u32::from(e.mem.u16(this.addr() + FIELD_18));
    for index in 0..count {
        let pair = component_array_element(e, this.addr() + ATTACH_POINTS_ARRAY, index);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00c6_5490,
            crate::dispatch::runtime_objects::bs_attach_points_add_pair(
                e,
                crate::word_as(destination),
                crate::word_as(Ptr::<()>::new(pair)),
                crate::word_as(Ptr::<()>::new(pair.wrapping_add(STEP)))
            ); inline);
    }
}

// Typed from 00c65180
pub fn bs_attach_points_register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> u8 {
    const FIELD_18: u32 = 0x18;
    const ATTACH_POINTS_ARRAY: u32 = 0xc;
    const SLOT: u32 = 0x20;
    const STEP: u32 = 4;
    let registered = engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b290,
        crate::nimain::extra_data::register_streamables(e, this, stream);
        registers this, stream
    )
    .u8();
    if registered != 0 {
        let count = u32::from(e.mem.u16(this.addr() + FIELD_18));
        for index in 0..count {
            let pair = component_array_element(e, this.addr() + ATTACH_POINTS_ARRAY, index);
            e.vcall(stream.addr(), SLOT, &args![pair]);
            e.vcall(stream.addr(), SLOT, &args![pair.wrapping_add(STEP)]);
        }
    }
    registered
}

// Typed from 00c65350
pub fn bs_attach_points_get_viewer_strings(e: &mut Engine, this: Ptr, list: Ptr) {
    const FRAME_BYTES: u32 = 0x10c;
    const FIELD_8: u32 = 8;
    const CLASS_NAME_WORD: u32 = 0x0120_43f0;
    const FIELD_18: u32 = 0x18;
    const ATTACH_POINTS_ARRAY: u32 = 0xc;
    const STEP: u32 = 4;
    const ARGUMENT: u32 = 0x104;
    const PAIR_FORMAT: u32 = 0x010c_3a0c;
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b580,
        crate::nimain::extra_data::get_viewer_strings(e, this, list)
    );
    e.with_stack(FRAME_BYTES, |e, locals| {
        let text = locals.addr();
        let buffer = text + FIELD_8;
        let class_name = e.mem.u32(CLASS_NAME_WORD);
        let line = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name)); registers class_name).u32();
        e.mem.set_u32(text, line);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_a610,
            crate::ai::playercharacter_p4::fn_0096a610(
                e,
                crate::word_as(list),
                crate::word_as(text)
            )
        );
        let count = u32::from(e.mem.u16(this.addr() + FIELD_18));
        for index in 0..count {
            let pair = component_array_element(e, this.addr() + ATTACH_POINTS_ARRAY, index);
            let first = e.mem.u32(pair);
            let second = e.mem.u32(pair.wrapping_add(STEP));
            e.call(
                0x0040_6d00,
                &args![buffer, ARGUMENT, PAIR_FORMAT, index, first, second],
            );
            e.mem.set_u32(text, buffer);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_a610,
                crate::ai::playercharacter_p4::fn_0096a610(
                    e,
                    crate::word_as(list),
                    crate::word_as(text)
                )
            );
        }
    });
}

// Typed from 00c98210
pub fn greater_float(_e: &mut Engine, first: f32, second: f32) -> f32 {
    let (first, second) = (
        engine_core::x87::x87_quiet(first),
        engine_core::x87::x87_quiet(second),
    );
    if second < first {
        first
    } else {
        second
    }
}

// Typed from 00cbc460
pub fn hkp_character_state_manager_destruct(e: &mut Engine, this: Ptr) -> Ptr {
    const CHARACTER_STATE_MANAGER_VTABLE: u32 = 0x010c_9194;
    const STEP: u32 = 6;
    const LIMIT: u32 = 8;
    const LIMIT_2: u32 = 0x30;
    const STRIDE: u32 = 4;
    let base = this.addr();
    e.mem.set_u32(base, CHARACTER_STATE_MANAGER_VTABLE);
    e.mem.set_u16(base.wrapping_add(STEP), 1);
    for offset in (LIMIT..=LIMIT_2).step_by(STRIDE as usize) {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    this
}

// Typed from 00cd7f50
pub fn update_compute_planes(e: &mut Engine, source: Ptr) -> u32 {
    const SCOPE_WORD: u32 = 0x2b4;
    const VALUE: u32 = 0x10;
    const FRAME_BYTES: u32 = 0x20;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const DEFAULT_RADIUS: u32 = 0x010c_72bc;
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 0x14;
    let tls = e.tls();
    let saved = e.mem.u32(tls + SCOPE_WORD);
    e.mem.set_u32(tls + SCOPE_WORD, VALUE);
    let shape = e.with_stack(FRAME_BYTES, |e, description| {
        let d = description.addr();
        e.mem.set_u32(d, 0);
        e.mem.set_u32(d + FIELD_8, 0);
        e.mem.set_u32(d + FIELD_C, 0);
        e.mem.set_u32(d + FIELD_10, RECORD);
        e.mem.set_u32(d + FIELD_14, 0);
        e.mem.set_u32(d + FIELD_18, 0);
        e.mem.set_u32(d + FIELD_1C, RECORD);
        let radius = crate::native::to_float(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(e.mem.u32(DEFAULT_RADIUS)),
        )))
        .to_bits();
        e.mem.set_u32(d + FIELD_4, radius);
        let mut shape = 0u32;
        if (e.mem.u32(source.addr() + FIELD_4)) != 0 {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d5_a510, crate::havok::constraints_and_entities::bhkgeometryutil_sdk::bhk_geometry_util_compute_planes_from_vertices(e,crate::word_as(source),crate::word_as(d + FIELD_14),crate::word_as(d + FIELD_8)));
            let block = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
            );
            shape = if block == 0 {
                0
            } else {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cd_7e80,
                    crate::havok::char_controller_shape::fn_00cd7e80(
                        e,
                        crate::word_as(block),
                        crate::word_as(d)
                    )
                )
                .addr()
            };
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_e290,
            crate::havok::convex_vertices_shape::fn_00cce290(e, crate::word_as(d))
        );
        shape
    });
    e.mem.set_u32(tls + SCOPE_WORD, saved);
    shape
}

// Typed from 00d4ded0
pub fn update_add_reference(e: &mut Engine, this: Ptr, object: Ptr) {
    const FIELD_18: u32 = 0x18;
    const FRAME_BYTES: u32 = 8;
    const SLOT: u32 = 0x24;
    const FIELD_4: u32 = 4;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_1E: u32 = 0x1e;
    let this = this.addr();
    let object = object.addr();
    if object != 0 {
        e.call(0x00c9_0510, &args![object]);
    }
    let old = e.mem.u32(this + FIELD_18);
    if old != 0 {
        e.call(0x00c9_05b0, &args![old]);
    }
    e.mem.set_u32(this + FIELD_18, object);
    if object == 0 {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, result| {
        let result = result.addr();
        let flag = 1u32;
        let current = e.mem.u32(this + FIELD_18);
        e.vcall(current, SLOT, &args![flag, result]);
        let first = e.mem.u16(result);
        let second = e.mem.u16(result + FIELD_4);
        e.mem.set_u16(this + FIELD_1C, first);
        e.mem.set_u16(this + FIELD_1E, second);
    });
}

// Typed from 00ec0460
pub fn i_direct3_d_device9_set_slot(e: &mut Engine, device: u32) {
    const SLOT: u32 = 0xe4;
    const ARGUMENT: u32 = 0x1b;
    const STATE: u32 = 4;
    const VALUE: u32 = 2;
    const STATE_2: u32 = 2;
    const STATE_3: u32 = 5;
    const VALUE_2: u32 = 4;
    const SLOT_2: u32 = 0x10c;
    const STATE_4: u32 = 6;
    const STATE_5: u32 = 7;
    const VALUE_3: u32 = 3;
    const SLOT_3: u32 = 0x114;
    e.vcall(device, SLOT, &args![ARGUMENT, 0u32]);
    for (stage, state, value) in [
        (0, STATE, VALUE),
        (0, STATE_2, VALUE),
        (0, STATE_3, VALUE),
        (0, 1, VALUE_2),
    ] {
        e.vcall(device, SLOT_2, &args![stage, state, value]);
    }
    for (sampler, state, value) in [
        (0, STATE_4, VALUE),
        (0, STATE_3, VALUE),
        (0, STATE_5, VALUE),
        (0, 1, VALUE_3),
        (0, STATE_2, VALUE_3),
    ] {
        e.vcall(device, SLOT_3, &args![sampler, state, value]);
    }
}

// Typed from 00ec0cd0
pub fn update_movie_manager(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    quiet: u32,
    check_size: u32,
    flag: u32,
) -> u8 {
    const MOVIE_MANAGER: u32 = 0x0126_fac4;
    const SLOT: u32 = 0x1c;
    const FIELD_4: u32 = 4;
    const STEP: u32 = 4;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const ARGUMENT: u32 = 4;
    const ARGUMENT_2: u32 = 0x100;
    const ARGUMENT_3: u32 = 0x16;
    const FIELD_8: u32 = 8;
    const TEXTURES_FAILED: u32 = 0x010f_1bb4;
    const FIELD_20: u32 = 0x20;
    let base = this.addr();
    if (e.mem.u32(base) == 0)
        && engine_core::typed_call!(
            crate::draw::FAMILY,
            0x00ec_0ac0,
            crate::draw::unplaced_b_g5::open_bink_movie(
                e, this, name, quiet & 0xff, check_size & 0xff, 0
            ); inline
        ) == 0
    {
        return 0;
    }
    let manager = e.mem.u32(MOVIE_MANAGER);
    let device = e.vcall(manager, SLOT, &args![]).u32();
    e.mem.set_u32(base + FIELD_4, device);
    let flag = u32::from(flag.to_le_bytes()[0]);
    let movie = e.mem.u32(base);
    let (width, height) = (e.mem.u32(movie), e.mem.u32(movie.wrapping_add(STEP)));
    let manager = e.mem.u32(MOVIE_MANAGER);
    let scale = engine_core::typed_call!(
        crate::draw::FAMILY,
        0x00ec_2aa0,
        crate::draw::movie::scale(e, Ptr::new(manager), width, height, flag)
    );
    e.mem
        .set_u32(base + FIELD_14, crate::native::to_float(scale).to_bits());
    let movie = e.mem.u32(base);
    let width = e.mem.u32(movie);
    let scale_bits = engine_core::x87::x87_quiet_bits(e.mem.u32(base + FIELD_14));
    let manager = e.mem.u32(MOVIE_MANAGER);
    let across = engine_core::typed_call!(
        crate::draw::FAMILY,
        0x00ec_2b20,
        crate::draw::movie::offset_x(e, Ptr::new(manager), scale_bits, width, flag)
    );
    e.mem
        .set_u32(base + FIELD_18, crate::native::to_float(across).to_bits());
    let movie = e.mem.u32(base);
    let height = e.mem.u32(movie.wrapping_add(STEP));
    let scale_bits = engine_core::x87::x87_quiet_bits(e.mem.u32(base + FIELD_14));
    let manager = e.mem.u32(MOVIE_MANAGER);
    let down = engine_core::typed_call!(
        crate::draw::FAMILY,
        0x00ec_2bb0,
        crate::draw::movie::offset_y(e, Ptr::new(manager), scale_bits, height, flag)
    );
    e.mem
        .set_u32(base + FIELD_1C, crate::native::to_float(down).to_bits());
    let movie = e.mem.u32(base);
    let width = e.mem.u32(movie);
    let height = e.mem.u32(movie.wrapping_add(STEP));
    let device = e.mem.u32(base + FIELD_4);
    let textures = engine_core::typed_call!(
        crate::draw::FAMILY,
        0x00eb_f8e0,
        crate::draw::unplaced_b_g5::create_bink_texture_set(
            e, device, width, height, ARGUMENT, ARGUMENT_2, ARGUMENT_3
        )
    );
    e.mem.set_u32(base + FIELD_8, textures);
    if e.mem.u32(base + FIELD_8) == 0 {
        if (quiet.to_le_bytes()[0]) == 0 {
            e.call(0x005b_5e40, &args![TEXTURES_FAILED, name]);
        }
        e.mem.set_u32(base + FIELD_20, 0);
        return 0;
    }
    1
}

// Typed from 00ec33da
pub fn fiopen(e: &mut Engine, name: Ptr, mode: u32, protection: u32) -> u32 {
    const FRAME_BYTES: u32 = 0x20c;
    const ARGUMENT: u32 = 0x104;
    const ARGUMENT_2: u32 = 0x103;
    e.with_stack(FRAME_BYTES, |e, buffer| {
        let failed = e
            .call(
                0x00ec_f315,
                &args![0u32, buffer, ARGUMENT, name, ARGUMENT_2],
            )
            .u32();
        if failed != 0 {
            return 0;
        }
        engine_core::typed_call!(
            super::FAMILY,
            0x00ec_3322,
            super::unplaced_b_g4_c::fiopen_wide(e, buffer, mode, protection);
            inline
        )
    })
}

// Typed from 00ec787c
pub fn unwind_vector_construction(e: &mut Engine, frame: u32) {
    const STEP: u32 = 0x20;
    const STEP_2: u32 = 0x18;
    const STEP_3: u32 = 0x1c;
    const STEP_4: u32 = 0xc;
    const STEP_5: u32 = 8;
    if e.mem.u32(frame.wrapping_sub(STEP)) != 0 {
        return;
    }
    let destructor = e.mem.u32(frame.wrapping_add(STEP_2));
    let count = e.mem.u32(frame.wrapping_sub(STEP_3));
    let size = e.mem.u32(frame.wrapping_add(STEP_4));
    let array = e.mem.u32(frame.wrapping_add(STEP_5));
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_5f70,
        crate::crt::cxxframe::array_unwind(
            e,
            crate::word_as(array),
            crate::word_as(size),
            crate::word_as(count),
            crate::word_as(destructor)
        )
    );
}

// Typed from 00f587a0
pub fn initialize_reciprocal_setting(e: &mut Engine) {
    const RECORD: u32 = 0x011c_cc40;
    const GLOBAL: u32 = 0x011c_cc60;
    let pointer = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(RECORD))
    );
    let value = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(pointer),
    )));
    let result =
        (crate::native::Main24::narrow(1.0f64) / crate::native::Main24::narrow(value)).wide();
    e.mem
        .set_u32(GLOBAL, crate::native::to_float(result).to_bits());
}

// Typed from 00fa9220
pub fn initialize_globals_record(e: &mut Engine) {
    const RECORD: u32 = 0x011a_9448;
    const RECORD_2: u32 = 0x011e_09ec;
    const COUNT: u32 = 9;
    const VALUE: u32 = 4;
    let (source, destination) = (RECORD, RECORD_2);
    for i in 0..COUNT {
        let word = e.mem.u32(source + VALUE * i);
        e.mem.set_u32(destination + VALUE * i, word);
    }
}

// Typed from 00fb49d0
pub fn initialize_reciprocal_integer(e: &mut Engine) {
    const GLOBAL: u32 = 0x011a_7ed4;
    const GLOBAL_2: u32 = 0x011f_3658;
    let n = f64::from(e.mem.i32(GLOBAL));
    e.mem.set_u32(
        GLOBAL_2,
        crate::native::to_float(
            (crate::native::Main24::narrow(1.0f64) / crate::native::Main24::narrow(n)).wide(),
        )
        .to_bits(),
    );
}

// Typed from 00fb8d00
pub fn initialize_globals_record_2(e: &mut Engine) {
    const RECORD: u32 = 0x010a_578c;
    const RECORD_2: u32 = 0x0103_4208;
    const RECORD_3: u32 = 0x011f_8d98;
    const RECORD_4: u32 = 0x0106_5770;
    const RECORD_5: u32 = 0x011f_8d9c;
    const RECORD_6: u32 = 0x0102_40b8;
    const RECORD_7: u32 = 0x011f_8da0;
    const RECORD_8: u32 = 0x010a_57d0;
    const RECORD_9: u32 = 0x011f_8da4;
    const RECORD_10: u32 = 0x011f_8da8;
    const RECORD_11: u32 = 0x010a_57c8;
    const RECORD_12: u32 = 0x011f_8dac;
    const RECORD_13: u32 = 0x0107_2fd0;
    const RECORD_14: u32 = 0x011f_8db0;
    const RECORD_15: u32 = 0x0101_2060;
    const RECORD_16: u32 = 0x011f_8db4;
    const RECORD_17: u32 = 0x010a_57c0;
    const RECORD_18: u32 = 0x011f_8db8;
    const RECORD_19: u32 = 0x0102_0758;
    const RECORD_20: u32 = 0x011f_8dbc;
    const RECORD_21: u32 = 0x010a_57b8;
    const RECORD_22: u32 = 0x011f_8dc0;
    const RECORD_23: u32 = 0x0102_40b0;
    const RECORD_24: u32 = 0x011f_8dc4;
    const RECORD_25: u32 = 0x0101_db80;
    const RECORD_26: u32 = 0x011f_8dc8;
    const RECORD_27: u32 = 0x0106_d4c8;
    const RECORD_28: u32 = 0x011f_8dcc;
    const RECORD_29: u32 = 0x0103_5700;
    const RECORD_30: u32 = 0x011f_8dd0;
    const RECORD_31: u32 = 0x010a_57b0;
    const RECORD_32: u32 = 0x011f_8dd4;
    const RECORD_33: u32 = 0x011f_8dd8;
    const RECORD_34: u32 = 0x010a_57a8;
    const RECORD_35: u32 = 0x011f_8ddc;
    const RECORD_36: u32 = 0x011f_8de0;
    const RECORD_37: u32 = 0x011f_8de4;
    const RECORD_38: u32 = 0x0103_5708;
    const RECORD_39: u32 = 0x011f_8de8;
    const RECORD_40: u32 = 0x0102_e438;
    const RECORD_41: u32 = 0x011f_8dec;
    const RECORD_42: u32 = 0x0103_56f8;
    const RECORD_43: u32 = 0x011f_8df0;
    const RECORD_44: u32 = 0x010a_57a0;
    const RECORD_45: u32 = 0x011f_8df4;
    const RECORD_46: u32 = 0x0102_1928;
    const RECORD_47: u32 = 0x011f_8df8;
    const RECORD_48: u32 = 0x010a_5798;
    const RECORD_49: u32 = 0x011f_8dfc;
    const RECORD_50: u32 = 0x010a_5790;
    const RECORD_51: u32 = 0x011f_8e00;
    const RECORD_52: u32 = 0x0101_5a40;
    const RECORD_53: u32 = 0x011f_8e04;
    const RECORD_54: u32 = 0x0107_2f80;
    const RECORD_55: u32 = 0x011f_8e08;
    const RECORD_56: u32 = 0x0101_5a38;
    const RECORD_57: u32 = 0x011f_8e0c;
    component_float_times_double(e, RECORD, RECORD_2, RECORD_3);
    component_float_times_double(e, RECORD, RECORD_4, RECORD_5);
    component_float_times_double(e, RECORD, RECORD_6, RECORD_7);
    component_float_times_double(e, RECORD, RECORD_8, RECORD_9);
    component_float_doubled(e, RECORD, RECORD_10);
    component_float_times_double(e, RECORD, RECORD_11, RECORD_12);
    component_float_times_double(e, RECORD, RECORD_13, RECORD_14);
    component_float_times_double(e, RECORD, RECORD_15, RECORD_16);
    component_float_times_double(e, RECORD, RECORD_17, RECORD_18);
    component_float_times_double(e, RECORD, RECORD_19, RECORD_20);
    component_float_times_double(e, RECORD, RECORD_21, RECORD_22);
    component_float_times_double(e, RECORD, RECORD_23, RECORD_24);
    component_float_times_double(e, RECORD, RECORD_25, RECORD_26);
    component_float_times_double(e, RECORD, RECORD_27, RECORD_28);
    component_float_times_double(e, RECORD, RECORD_29, RECORD_30);
    component_float_times_double(e, RECORD, RECORD_31, RECORD_32);
    component_float_times_double(e, RECORD, RECORD_29, RECORD_33);
    component_float_times_double(e, RECORD, RECORD_34, RECORD_35);
    component_float_times_double(e, RECORD, RECORD_25, RECORD_36);
    component_float_times_double(e, RECORD, RECORD_11, RECORD_37);
    component_float_times_double(e, RECORD, RECORD_38, RECORD_39);
    component_float_times_double(e, RECORD, RECORD_40, RECORD_41);
    component_float_times_double(e, RECORD, RECORD_42, RECORD_43);
    component_float_times_double(e, RECORD, RECORD_44, RECORD_45);
    component_float_times_double(e, RECORD, RECORD_46, RECORD_47);
    component_float_times_double(e, RECORD, RECORD_48, RECORD_49);
    component_float_times_double(e, RECORD, RECORD_50, RECORD_51);
    component_float_times_double(e, RECORD, RECORD_52, RECORD_53);
    component_float_times_double(e, RECORD, RECORD_54, RECORD_55);
    component_float_times_double(e, RECORD, RECORD_56, RECORD_57);
}

// Typed from 00fbdde0
pub fn initialize_globals_limit(e: &mut Engine) {
    const LIMIT: u32 = 0x40;
    const STRIDE: u32 = 4;
    const RECORD: u32 = 0x011b_1c50;
    const RECORD_2: u32 = 0x0126_8370;
    for offset in (0..LIMIT).step_by(STRIDE as usize) {
        let word = e.mem.u32(RECORD + offset);
        e.mem.set_u32(RECORD_2 + offset, word);
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_2a20, query_compare(Ptr, u32) -> i32),
        entry!(0x008c_71d0, destruct(Ptr) -> Ptr),
        entry!(0x0098_7820, invoke_member_count(Ptr, u32)),
        entry!(
            0x009f_98e0,
            trespass_package_update_package_init_load_game(Ptr, u32)
        ),
        entry!(0x009f_9bb0, copy_media_type(Ptr, Ptr) -> u32),
        entry!(0x009f_9d60, e_pointer_get_e_pointer(Ptr, Ptr) -> u32),
        entry!(0x009f_a580, c_media_sample_query_interface_id(Ptr, Ptr, Ptr) -> u32),
        entry!(0x009f_be40, c_enum_media_types_update_argument(Ptr, u32) -> u32),
        entry!(0x009f_c5a0, construct_named_filter(Ptr, Ptr, Ptr, Ptr, Ptr, u32) -> Ptr),
        entry!(0x009f_c6d0, c_enum_pins_update_operator_new(Ptr, Ptr) -> u32),
        entry!(0x009f_c7e0, c_enum_media_types_update_operator_new(Ptr, Ptr) -> u32),
        entry!(0x009f_e500, wait_for_multiple_objects_update_wait_for_multiple_objects(Ptr) -> u32),
        entry!(0x00a2_2bf0, invoke_offset(u32)),
        entry!(0x00a2_37b0, controls_clear_keystrokes(Ptr) -> u32),
        entry!(0x00a2_5810, clear(u32)),
        entry!(0x00a2_69f0, x_input_set_state_update_frame_bytes(u32, i32)),
        entry!(
            0x00a2_9690,
            ni_color_key_initialize_offset(u32, u32, u32, u32)
        ),
        entry!(0x00a3_0640, update_make_handle(Ptr)),
        entry!(0x00a3_0700, delete_this_release(Ptr)),
        entry!(0x00a5_b4b0, ni_t_array_update_array_set_size(Ptr, Ptr) -> u32),
        entry!(0x00a6_2110, initialize_globals_count()),
        entry!(0x00a8_54c0, ni_skin_data_construct(u32, u32, u32, u32, u32) -> u32),
        entry!(0x00a9_6800, destruct_2(Ptr) -> u32),
        entry!(0x00aa_1070, allocate_bytes(u32) -> Ptr),
        entry!(0x00ad_66e0, query_string_size(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ad_68c0, query_string_size_2(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ad_6bb0, swap_strings(u32, u32)),
        entry!(0x00af_3bd0, query_name_buffer(Ptr, Ptr) -> u32),
        entry!(0x00b4_3db0, reset_stream_state(u32) -> i32),
        entry!(0x00b4_7c50, update_data_checksum(u32, u32, u32) -> u32),
        entry!(0x00b4_dab0, reverse_code_bits(u32, i32) -> u32),
        entry!(0x00ba_8780, get_viewer_strings_update_base_get_viewer_strings(Ptr, Ptr) -> u32),
        entry!(0x00bc_3110, bs_material_emittance_mult_controller_create_clone(Ptr, u32) -> u32),
        entry!(0x00bc_3370, bs_refraction_fire_period_controller_create_clone(Ptr, u32) -> u32),
        entry!(0x00bc_3620, bs_refraction_strength_controller_create_clone(Ptr, u32) -> u32),
        entry!(0x00bc_37b0, volumetric_fog_shader_property_construct(Ptr) -> Ptr),
        entry!(
            0x00bc_3db0,
            hair_shader_property_update_pp_lighting_copy_members(Ptr, u32, u32)
        ),
        entry!(0x00c0_4960, return_textures_update_effect_return(Ptr) -> u32),
        entry!(0x00c0_49c0, effect_motion_blur_construct(Ptr) -> Ptr),
        entry!(0x00c0_5370, borrow_textures_update_borrow_rendered_texture(Ptr, u32) -> u32),
        entry!(0x00c0_5680, effect_volumetric_fog_construct(Ptr) -> Ptr),
        entry!(0x00c0_bae0, update_stage_setup(Ptr, u32, u32, u32) -> u32),
        entry!(0x00c0_bb50, initialize_offset_2(Ptr, u32, u32, u8)),
        entry!(0x00c0_bba0, set_offset(Ptr, u32, u32)),
        entry!(0x00c0_bcf0, update_stage_setup_2(Ptr, u32, u32, u32) -> u32),
        entry!(0x00c6_5490, bs_attach_points_add_pair(Ptr, Ptr, Ptr)),
        entry!(0x00cb_75d0, construct_water_listener(Ptr) -> Ptr),
        entry!(0x00cb_c4a0, destruct_3(Ptr)),
        entry!(0x00cb_c550, bhk_liquid_action_ctor(Ptr) -> Ptr),
        entry!(0x00cc_1290, bhk_pose_array_create() -> Ptr),
        entry!(0x00cc_1310, bhk_pose_array_register_streamables(Ptr, Ptr) -> u8),
        entry!(0x00d2_c8a0, construct_local_and_return_descriptor() -> u32),
        entry!(0x00d5_4d80, initialize_count(Ptr, Ptr) -> Ptr),
        entry!(0x00e7_ecd0, ni_fixed_string_update_body(Ptr)),
        entry!(0x00eb_fc80, get_limit(u32) -> u32),
        entry!(0x00ec_34a8, tidy_global()),
        entry!(0x00ec_402c, call_catch_block2(Ptr, u32, u32, u32, u32) -> u32),
        entry!(0x00ec_7894, cxx_throw_exception(u32, Ptr)),
        entry!(0x00ee_628e, close_handle_read_global()),
        entry!(0x00ee_a580, ni_material_resource_construct(Ptr) -> Ptr),
        entry!(0x00f8_c180, initialize_fader_data()),
        entry!(0x00fb_5820, initialize_empty_pointer_table()),
        entry!(0x00fb_59a0, initialize_globals_4()),
        entry!(0x00fb_6270, initialize_globals_5()),
        entry!(0x00fb_8f80, initialize()),
        entry!(0x00fc_02b0, initialize_globals_6()),
        entry!(0x0080_0650, update_timer_read(Ptr, u32, u32, u32)),
        entry!(0x0080_06b0, update_timer_read_2(Ptr)),
        entry!(0x0080_07b0, update_wave(Ptr, u32)),
        entry!(0x0080_0820, update_wave_2(Ptr, u32)),
        entry!(0x009f_9f70, c_enum_pins_destruct(Ptr)),
        entry!(0x009f_a100, c_enum_media_types_destruct(Ptr)),
        entry!(0x009f_a2f0, get_u32(Ptr) -> u32),
        entry!(0x009f_a310, get_u32_2(Ptr) -> u32),
        entry!(0x009f_a400, e_pointer_update_e_pointer(Ptr, Ptr) -> u32),
        entry!(0x009f_a4a0, c_async_output_pin_get_e_pointer(Ptr, Ptr) -> u32),
        entry!(0x009f_a960, c_media_sample_update_memcpy(Ptr, u32, Ptr) -> u32),
        entry!(0x009f_b230, c_mem_allocator_get_step(Ptr, Ptr, Ptr) -> u32),
        entry!(0x009f_b250, c_mem_allocator_get_step_2(Ptr) -> u32),
        entry!(0x009f_b270, c_mem_allocator_get_step_3(Ptr) -> u32),
        entry!(0x009f_b6f0, update_argument(Ptr) -> u32),
        entry!(0x009f_b7a0, update_argument_2(Ptr) -> u32),
        entry!(0x009f_b960, c_async_reader_update_e_pointer(Ptr, Ptr, Ptr) -> u32),
        entry!(0x009f_c600, c_enum_pins_construct(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x009f_c780, c_enum_media_types_construct(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x009f_c990, e_pointer_query_e_pointer(Ptr, Ptr, Ptr) -> u32),
        entry!(0x009f_cb90, initialize_critical_section_construct(Ptr, Ptr, Ptr, Ptr, u32, u32) -> Ptr),
        entry!(0x009f_d530, query_argument(Ptr, Ptr) -> u32),
        entry!(0x009f_df20, get_u32_3(Ptr) -> u32),
        entry!(0x009f_dfe0, e_pointer_update_e_pointer_2(Ptr, u32, u32, u32, u32, Ptr, u32) -> u32),
        entry!(0x009f_e100, update_frame_bytes(Ptr, u32, u32, u32, u32) -> u32),
        entry!(0x009f_e420, set_event_update_set_event(Ptr)),
        entry!(0x00a2_3750, update_ftol(Ptr, i32, f32) -> u32),
        entry!(0x00a2_57c0, invoke_ftol2(u32, f32)),
        entry!(0x00a2_6b00, query_offset(u32, u32) -> u32),
        entry!(0x00a3_0750, release(Ptr)),
        entry!(0x00a3_16a0, ni_object_construct(Ptr) -> Ptr),
        entry!(0x00a3_62f0, construct_transform_element(Ptr) -> Ptr),
        entry!(0x00a3_fa30, ni_transform_interpolator_construct(Ptr, Ptr) -> Ptr),
        entry!(0x00a5_b5a0, update_enter_critical_section(Ptr, Ptr, u32)),
        entry!(0x00a6_2090, release_global_objects()),
        entry!(0x00a9_81d0, ni_persistent_src_texture_renderer_data_construct(u32) -> u32),
        entry!(0x00aa_1d60, initialize_high(u32, u32)),
        entry!(
            0x00aa_98f0,
            abstract_heap_update_enter_critical_section(Ptr, Ptr)
        ),
        entry!(0x00ae_8090, remove_pos_update_remove_head(Ptr, Ptr) -> u32),
        entry!(0x00af_eef0, set_file_pointer_ex_update_set_file_pointer_ex(Ptr, u32, u32, u32, Ptr) -> u32),
        entry!(0x00b0_4420, update_member_clear(Ptr)),
        entry!(0x00b4_aad0, install_table_and_call(u32)),
        entry!(0x00b4_ac50, update_argument_3(u32, u32, u32, u32)),
        entry!(0x00b4_ad90, update_in_order(u32)),
        entry!(0x00c0_50b0, reset_effect_parameters(Ptr, u32, u32)),
        entry!(0x00c3_3090, get_u32_4(u32) -> u32),
        entry!(0x00c6_4fd0, bs_attach_points_copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00c6_5180, bs_attach_points_register_streamables(Ptr, Ptr) -> u8),
        entry!(0x00c6_5350, bs_attach_points_get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c9_8210, greater_float(f32, f32) -> f32),
        entry!(0x00cb_c460, hkp_character_state_manager_destruct(Ptr) -> Ptr),
        entry!(0x00cd_7f50, update_compute_planes(Ptr) -> u32),
        entry!(0x00d4_ded0, update_add_reference(Ptr, Ptr)),
        entry!(0x00ec_0460, i_direct3_d_device9_set_slot(u32)),
        entry!(0x00ec_0cd0, update_movie_manager(Ptr, u32, u32, u32, u32) -> u8),
        entry!(0x00ec_33da, fiopen(Ptr, u32, u32) -> u32),
        entry!(0x00ec_787c, unwind_vector_construction(u32)),
        entry!(0x00f5_87a0, initialize_reciprocal_setting()),
        entry!(0x00fa_9220, initialize_globals_record()),
        entry!(0x00fb_49d0, initialize_reciprocal_integer()),
        entry!(0x00fb_8d00, initialize_globals_record_2()),
        entry!(0x00fb_dde0, initialize_globals_limit()),
    ]
}
