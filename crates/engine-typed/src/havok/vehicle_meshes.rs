use super::components::{
    component_allocator, component_clear_array_2, component_free_array, component_heap_allocator,
    component_release_field,
};
use engine_core::{args, entry, AbiFn, Engine, Ptr};

fn component_release_array(e: &mut Engine, array: u32, element_size: u32) {
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const MASK: u32 = 0x3fff_ffff;
    const SLOT: u32 = 0x10;
    const EMPTY_CAPACITY: u32 = 0x8000_0000;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(array + FIELD_8);
    e.mem.set_u32(array + FIELD_4, 0);
    if i32::from_ne_bytes(capacity.to_ne_bytes()) >= 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & MASK) * element_size;
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + FIELD_8, EMPTY_CAPACITY);
}

pub(in crate::havok) fn component_add_word(e: &mut Engine, at: u32, delta: u32) {
    let value = e.mem.u32(at).wrapping_add(delta);
    e.mem.set_u32(at, value);
}

pub(super) fn component_reserve_one_more(e: &mut Engine, allocator: u32, array: u32, element: u32) {
    const FIELD_8: u32 = 8;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const FIELD_4: u32 = 4;
    let capacity = e.mem.u32(array + FIELD_8) & CAPACITY_MASK;
    if e.mem.u32(array + FIELD_4) == capacity {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(element)
            )
        );
    }
}

fn component_array_push_word(e: &mut Engine, array: u32, value: u32) {
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 4;
    const STRIDE: u32 = 4;
    const FIELD_1: u32 = 1;
    let allocator = component_allocator(e);
    let capacity = e.mem.u32(array + FIELD_8) & MASK;
    if e.mem.u32(array + FIELD_4) == capacity {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let size = e.mem.u32(array + FIELD_4);
    let data = e.mem.u32(array);
    e.mem.set_u32(data + (size * STRIDE), value);
    e.mem.set_u32(array + FIELD_4, size + FIELD_1);
}

// Typed from 00dfe5e0
pub fn construct_15(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x6c;
    const FIELD_C: u32 = 0xc;
    const RECORD: u32 = 0x010e_587c;
    const FIELD_14: u32 = 0x14;
    const FIELD_60: u32 = 0x60;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base + FIELD_C, RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_14), 0u32)
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_60), 0u32)
        );
        e.mem.u32(base + FIELD_C)
    })
}

// Typed from 00dfe9b0
pub fn construct_16(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x30;
    const RECORD: u32 = 0x010e_5a58;
    const FIELD_8: u32 = 8;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_8), 0u32)
        );
        e.mem.u32(base)
    })
}

// Typed from 00dfef90
pub fn construct_17(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x60;
    const RECORD: u32 = 0x010c_c2fc;
    const FIELD_14: u32 = 0x14;
    const RECORD_2: u32 = 0x010d_08f4;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_14), 0u32)
        );
        RECORD_2
    })
}

// Typed from 00dff130
pub fn construct_18(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x50;
    const RECORD: u32 = 0x010c_c2fc;
    const FIELD_14: u32 = 0x14;
    const RECORD_2: u32 = 0x010e_6834;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_14), 0u32)
        );
        RECORD_2
    })
}

// Typed from 00dff220
pub fn construct_19(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x50;
    const RECORD: u32 = 0x010c_ce28;
    const FIELD_38: u32 = 0x38;
    const RECORD_2: u32 = 0x010d_07f4;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_38), 0u32)
        );
        RECORD_2
    })
}

// Typed from 00dff2b0
pub fn construct_20(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x60;
    const RECORD: u32 = 0x010c_c2fc;
    const FIELD_14: u32 = 0x14;
    const RECORD_2: u32 = 0x010c_8e94;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_14), 0u32)
        );
        RECORD_2
    })
}

// Typed from 00dff380
pub fn construct_21(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x40;
    const RECORD: u32 = 0x010c_c2fc;
    const FIELD_14: u32 = 0x14;
    const RECORD_2: u32 = 0x010d_0944;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_14), 0u32)
        );
        RECORD_2
    })
}

// Typed from 00dff9f0
pub fn construct_22(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x60;
    const RECORD: u32 = 0x010c_c2fc;
    const FIELD_14: u32 = 0x14;
    const RECORD_2: u32 = 0x010d_0994;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_14), 0u32)
        );
        RECORD_2
    })
}

// Typed from 00dffc20
pub fn construct_23(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x40;
    const RECORD: u32 = 0x010c_c2fc;
    const FIELD_14: u32 = 0x14;
    const RECORD_2: u32 = 0x010d_09f4;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_14), 0u32)
        );
        RECORD_2
    })
}

// Typed from 00dffca0
pub fn destroy_convex_piece_stream_data(e: &mut Engine, this: Ptr) {
    const FIELD_20: u32 = 0x20;
    const FIELD_14: u32 = 0x14;
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 4;
    const RECORD: u32 = 0x8000_0000;
    const RECORD_2: u32 = 0x0102_e388;
    let this = this.addr();
    for array in [FIELD_20, FIELD_14, FIELD_8] {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        let capacity = e.mem.u32((this + array) + FIELD_8);
        e.mem.set_u32((this + array) + FIELD_4, 0);
        if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
            let data = e.mem.u32(this + array);
            e.vcall(
                allocator,
                SLOT,
                &args![data, (capacity & MASK).wrapping_mul(STRIDE)],
            );
        }
        e.mem.set_u32(this + array, 0);
        e.mem.set_u32((this + array) + FIELD_8, RECORD);
    }
    e.mem.set_u32(this, RECORD_2);
}

// Typed from 00e001f0
pub fn construct_24(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x20;
    const RECORD: u32 = 0x010c_c2fc;
    const FIELD_14: u32 = 0x14;
    const RECORD_2: u32 = 0x010d_79c4;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_14), 0u32)
        );
        RECORD_2
    })
}

// Typed from 00e00290
pub fn construct_25(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x50;
    const FIELD_24: u32 = 0x24;
    const RECORD: u32 = 0x010c_c040;
    const FIELD_20: u32 = 0x20;
    const FIELD_26: u32 = 0x26;
    const VALUE: u16 = 0x8000;
    const FIELD_28: u32 = 0x28;
    const RECORD_2: u32 = 0x010d_79e8;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let base = frame.addr();
        e.mem.set_u16(base + FIELD_24, 0);
        e.mem.set_u32(base, RECORD);
        e.mem.set_u32(base + FIELD_20, 0);
        e.mem.set_u16(base + FIELD_26, VALUE);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_28), 0u32)
        );
        RECORD_2
    })
}

// Typed from 00e00dd0
pub fn hkpconvexverticesconnectivityclass_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_14: u32 = 0x14;
    const FIELD_8: u32 = 8;
    const ARGUMENT: u32 = 2;
    const BASE_VTABLE: u32 = 0x0102_e388;
    component_release_array(e, this.addr() + FIELD_14, 1);
    component_release_array(e, this.addr() + FIELD_8, ARGUMENT);
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}

// Typed from 00e01490
pub fn construct_26(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x30;
    const RECORD: u32 = 0x010e_929c;
    const FIELD_2C: u32 = 0x2c;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_2C), 0u32)
        );
        e.mem.u32(base)
    })
}

// Typed from 00e01710
pub fn construct_27(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x2c;
    const FIELD_C: u32 = 0xc;
    const RECORD: u32 = 0x010e_9544;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base + FIELD_C, RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_24), 0u32)
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_28), 0u32)
        );
        e.mem.u32(base + FIELD_C)
    })
}

// Typed from 00e01830
pub fn construct_28(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x2c;
    const FIELD_C: u32 = 0xc;
    const RECORD: u32 = 0x010e_95b4;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base + FIELD_C, RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_14), 0u32)
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_18), 0u32)
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_1C), 0u32)
        );
        e.mem.u32(base + FIELD_C)
    })
}

// Typed from 00e01900
pub fn hkx_sparsely_animated_string_destructor(e: &mut Engine, this: Ptr) {
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const ARGUMENT: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const STEP: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let base = this.addr();
    let allocator = component_allocator(e);
    component_clear_array_2(
        e,
        allocator,
        base + FIELD_14,
        base + FIELD_18,
        base + FIELD_1C,
        ARGUMENT,
    );
    let allocator = component_allocator(e);
    let count = e.mem.i32(base + FIELD_C);
    let mut entry = e.mem.u32(base + FIELD_8);
    let mut left = count;
    while left > 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c00,
            crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(entry))
        );
        entry = entry.wrapping_add(STEP);
        left -= 1;
    }
    component_clear_array_2(
        e,
        allocator,
        base + FIELD_8,
        base + FIELD_C,
        base + FIELD_10,
        ARGUMENT,
    );
    e.mem.set_u32(base, BASE_VTABLE);
}

// Typed from 00e01b30
pub fn hkx_skin_binding_destructor(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const ARGUMENT: u32 = 0x40;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const STEP: u32 = 4;
    const FIELD_14: u32 = 0x14;
    const ARGUMENT_2: u32 = 4;
    const FIELD_8: u32 = 8;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let base = this.addr();
    let allocator = component_allocator(e);
    component_clear_array_2(
        e,
        allocator,
        base + FIELD_18,
        base + FIELD_1C,
        base + FIELD_20,
        ARGUMENT,
    );
    let allocator = component_allocator(e);
    let count = e.mem.i32(base + FIELD_10);
    let mut entry = e.mem.u32(base + FIELD_C);
    let mut left = count;
    while left > 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c00,
            crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(entry))
        );
        entry = entry.wrapping_add(STEP);
        left -= 1;
    }
    component_clear_array_2(
        e,
        allocator,
        base + FIELD_C,
        base + FIELD_10,
        base + FIELD_14,
        ARGUMENT_2,
    );
    component_release_field(e, base + FIELD_8);
    e.mem.set_u32(base, BASE_VTABLE);
}

// Typed from 00e01c60
pub fn construct_29(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0xbc;
    const FIELD_C: u32 = 0xc;
    const RECORD: u32 = 0x010e_99d8;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base + FIELD_C, RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_14), 0u32)
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_18), 0u32)
        );
        e.mem.u32(base + FIELD_C)
    })
}

// Typed from 00e01d10
pub fn construct_30(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x30;
    const RECORD: u32 = 0x010e_9a34;
    const FIELD_20: u32 = 0x20;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_20), 0u32)
        );
        e.mem.u32(base)
    })
}

// Typed from 00e01eb0
pub fn construct_31(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x2c;
    const FIELD_C: u32 = 0xc;
    const RECORD: u32 = 0x010e_9acc;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base + FIELD_C, RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_20), 0u32)
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_24), 0u32)
        );
        e.mem.u32(base + FIELD_C)
    })
}

// Typed from 00e02180
pub fn construct_32(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x3c;
    const FIELD_C: u32 = 0xc;
    const RECORD: u32 = 0x010e_9ccc;
    const FIELD_14: u32 = 0x14;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base + FIELD_C, RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_14), 0u32)
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_1C), 0u32)
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_20), 0u32)
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_24), 0u32)
        );
        e.mem.u32(base + FIELD_C)
    })
}

// Typed from 00e021d0
pub fn hkx_material_shader_destructor(e: &mut Engine, this: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_18: u32 = 0x18;
    const FIELD_14: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let base = this.addr();
    let allocator = component_allocator(e);
    component_clear_array_2(
        e,
        allocator,
        base + FIELD_1C,
        base + FIELD_20,
        base + FIELD_24,
        1,
    );
    for offset in [FIELD_18, FIELD_14, FIELD_10, FIELD_8] {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c00,
            crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(base + offset))
        );
    }
    e.mem.set_u32(base, BASE_VTABLE);
}

// Typed from 00e022a0
pub fn construct_33(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x20;
    const RECORD: u32 = 0x010e_9dec;
    const FIELD_8: u32 = 8;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_8), 0u32)
        );
        e.mem.u32(base)
    })
}

// Typed from 00e03300
pub fn write_ulong_array(e: &mut Engine, source: Ptr, count: i32, archive: Ptr, size: i32) {
    const LIMIT: i32 = 4;
    const STRIDE: u32 = 8;
    const STEP: u32 = 0x7f;
    const MASK: u32 = 0xffff_ff80;
    const STRIDE_2: u32 = 4;
    const FIELD_4: u32 = 4;
    if size == LIMIT {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d6_0600,
            crate::havok::display_streams::hk_oarchive_write_array_generic(
                e,
                crate::word_as(archive),
                crate::word_as(source),
                crate::word_as(size),
                crate::word_as(count)
            )
        );
        return;
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let top = e.mem.u32(router);
    let rounded = (((u32::from_ne_bytes(count.to_ne_bytes())).wrapping_mul(STRIDE))
        .wrapping_add(STEP))
        & MASK;
    e.mem.set_u32(router, rounded.wrapping_add(top));
    for i in 0..u32::from_ne_bytes(count.max(0).to_ne_bytes()) {
        let value = e
            .mem
            .u32(source.addr().wrapping_add(i.wrapping_mul(STRIDE_2)));
        e.mem
            .set_u32(top.wrapping_add(i.wrapping_mul(STRIDE)), value);
        e.mem
            .set_u32(top.wrapping_add(i.wrapping_mul(STRIDE)) + FIELD_4, 0);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_0600,
        crate::havok::display_streams::hk_oarchive_write_array_generic(
            e,
            crate::word_as(archive),
            crate::word_as(top),
            crate::word_as(size),
            crate::word_as(count)
        )
    );
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.set_u32(router, top);
}

// Typed from 00e04920
pub fn copy_object(
    e: &mut Engine,
    this: Ptr,
    data_in: Ptr,
    class_in: Ptr,
    writer: Ptr,
    class_out: Ptr,
    reloc: Ptr,
) -> u32 {
    const FRAME_BYTES: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const ARGUMENT_1: u32 = 0x10;
    const FRAME_BYTES_2: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, archive| {
        let swap = u32::from(e.mem.u8(this.addr() + FIELD_14));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_0830, crate::havok::lifecycle::hk_oarchive_constructor(e, crate::word_as(archive), crate::word_as(writer), crate::word_as(swap)); words archive, writer, swap);
        let start = e.inline_helper().call(
                0x00e0_36b0,
                &args![this, data_in, class_in, archive, class_out],
            )
            .u32();
        e.inline_helper().call(0x00e0_3360, &args![ARGUMENT_1, writer]);
        e.inline_helper().call(
            0x00e0_3ea0,
            &args![this, data_in, class_in, archive, class_out, start, reloc, 0u32],
        );
        e.inline_helper().call(0x00e0_3360, &args![ARGUMENT_1, writer]);
        let status = e.with_stack(FRAME_BYTES_2, |e, slot| {
            e.mem.set_u32(slot.addr(), data_in.addr());
            let result = engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_07e0, crate::havok::methods::hk_oarchive_is_ok(e, crate::word_as(archive), crate::word_as(slot)));
            e.mem.u8(result)
        });
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_0590, crate::havok::lifecycle::hk_oarchive_destructor(e, crate::word_as(archive)));
        u32::from(status == 0)
    })
}

// Typed from 00e04f80
pub fn hk_object_resource_destructor(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const OBJECT_RESOURCE_VTABLE: u32 = 0x010e_a4dc;
    const FRAME_BYTES: u32 = 4;
    const REFERENCED_OBJECT_CLASS: u32 = 0x0126_8748;
    const FIELD_8: u32 = 8;
    const FIELD_14: u32 = 0x14;
    const SLOT: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    const SLOT_2: u32 = 8;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let class = e.mem.u32(this.addr() + FIELD_C);
    e.mem.set_u32(this.addr(), OBJECT_RESOURCE_VTABLE);
    if class != 0 {
        let derives = e.with_stack(FRAME_BYTES, |e, out| {
            let result = e
                .call(
                    0x00d4_6d80,
                    &engine_core::args![REFERENCED_OBJECT_CLASS, out, class],
                )
                .u32();
            e.mem.u8(result)
        });
        if derives != 0 {
            let contents = e.mem.u32(this.addr() + FIELD_8);
            e.call(0x00c9_05b0, &args![contents]);
        } else {
            let listener = e.mem.u32(this.addr() + FIELD_14);
            if listener != 0 {
                let class = e.mem.u32(this.addr() + FIELD_C);
                let name = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d4_6d40,
                    crate::havok::fields::hk_class_get_name(e, crate::word_as(class))
                );
                let contents = e.mem.u32(this.addr() + FIELD_8);
                e.vcall(listener, SLOT, &args![contents, name]);
            }
            let class = e.mem.u32(this.addr() + FIELD_C);
            let size = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d4_70d0,
                crate::havok::fields::hk_class_get_object_size(e, crate::word_as(class))
            ))
            .u32();
            let contents = e.mem.u32(this.addr() + FIELD_8);
            let router = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_5750,
                crate::havok::agents::memory_router(e)
            );
            let allocator = e.mem.u32(router + FIELD_10);
            e.vcall(allocator, SLOT_2, &args![contents, size]);
        }
    }
    let listener = e.mem.u32(this.addr() + FIELD_14);
    if listener != 0 {
        e.call(0x00c9_05b0, &args![listener]);
    }
    e.mem.set_u32(this.addr() + FIELD_14, 0);
    let registry_object = e.mem.u32(this.addr() + FIELD_10);
    if registry_object != 0 {
        e.call(0x00c9_05b0, &args![registry_object]);
    }
    e.mem.set_u32(this.addr() + FIELD_10, 0);
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}

// Typed from 00e05030
pub fn hk_object_resource_get_contents_pointer(
    e: &mut Engine,
    this: Ptr,
    type_name: u32,
    _unused_2: u32,
) -> u32 {
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x10;
    const FRAME_BYTES: u32 = 4;
    const FIELD_8: u32 = 8;
    if type_name != 0 {
        let finder = e.mem.u32(this.addr() + FIELD_10);
        let class = e.mem.u32(this.addr() + FIELD_C);
        let own_name = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_6d40,
            crate::havok::fields::hk_class_get_name(e, crate::word_as(class))
        );
        let own_class = e.vcall(finder, SLOT, &args![own_name]).u32();
        let requested = e.vcall(finder, SLOT, &args![type_name]).u32();
        let derives = e.with_stack(FRAME_BYTES, |e, out| {
            let result = e
                .call(0x00d4_6d80, &engine_core::args![requested, out, own_class])
                .u32();
            e.mem.u8(result)
        });
        if derives == 0 {
            return 0;
        }
    }
    e.mem.u32(this.addr() + FIELD_8)
}

// Typed from 00e05de0
pub fn initialize_count_9(e: &mut Engine, words: Ptr) {
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    for word in 0..COUNT {
        let at = words.addr().wrapping_add(VALUE * word);
        let value = e.mem.u32(at);
        e.mem.set_u32(at, value.swap_bytes());
    }
}

// Typed from 00e06bc0
pub fn hkpmoppdefaultassembler_invoke_offset(
    e: &mut Engine,
    this: Ptr,
    command_base: u32,
    value: i32,
) {
    const FIELD_10: u32 = 0x10;
    const STEP: u32 = 0x68;
    const LIMIT: i32 = 0x100;
    const STEP_2: u32 = 0x60;
    const LIMIT_2: i32 = 0x0001_0000;
    const STEP_3: u32 = 0x64;
    let generator = Ptr::<()>::new(e.mem.u32(this.addr() + FIELD_10));
    if value < 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_69a0, crate::havok::data_objects::emit_command(e, crate::word_as(generator), crate::word_as(command_base.wrapping_add(STEP).to_le_bytes()[0]), crate::word_as(u32::from_ne_bytes(value.to_ne_bytes()))); inline);
    } else {
        if value < LIMIT {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_67b0, crate::havok::data_objects::hkp_mopp_code_generator_add_command8(e, crate::word_as(generator), crate::word_as(command_base.wrapping_add(STEP_2).to_le_bytes()[0]), crate::word_as(value.to_le_bytes()[0])); inline);
        } else {
            if value < LIMIT_2 {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_6800, crate::havok::data_objects::hkp_mopp_code_generator_add_command16(e, crate::word_as(generator), crate::word_as(command_base.wrapping_add(STEP_3).to_le_bytes()[0]), crate::word_as(value)); inline);
            } else {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_69a0, crate::havok::data_objects::emit_command(e, crate::word_as(generator), crate::word_as(command_base.wrapping_add(STEP).to_le_bytes()[0]), crate::word_as(u32::from_ne_bytes(value.to_ne_bytes()))); inline);
            }
        }
    }
}

// Typed from 00e06d70
pub fn hkp_mopp_default_assembler_check_and_add_properties(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD_10: u32 = 0x10;
    const LIMIT: u32 = 0x100;
    const ARGUMENT_2: u8 = 9;
    const LIMIT_2: u32 = 0x0001_0000;
    const ARGUMENT_2_2: u8 = 0xa;
    const ARGUMENT_2_3: u8 = 0xb;
    let generator = Ptr::<()>::new(e.mem.u32(this.addr() + FIELD_10));
    if value < LIMIT {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_67b0, crate::havok::data_objects::hkp_mopp_code_generator_add_command8(e, crate::word_as(generator), crate::word_as(ARGUMENT_2), crate::word_as(value.to_le_bytes()[0])); inline);
    } else {
        if value < LIMIT_2 {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_6800, crate::havok::data_objects::hkp_mopp_code_generator_add_command16(e, crate::word_as(generator), crate::word_as(ARGUMENT_2_2), crate::word_as(i32::from_ne_bytes(value.to_ne_bytes()))); inline);
        } else {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_69a0, crate::havok::data_objects::emit_command(e, crate::word_as(generator), crate::word_as(ARGUMENT_2_3), crate::word_as(value)); inline);
        }
    }
}

// Typed from 00e06ed0
pub fn hkp_mopp_default_assembler_add_jump(e: &mut Engine, this: Ptr, target: i32) {
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const LIMIT: i32 = 0xff;
    const ARGUMENT_2: u8 = 5;
    const LIMIT_2: i32 = 0xffff;
    const ARGUMENT_2_2: u8 = 6;
    const LIMIT_3: i32 = 0x00ff_ffff;
    const ARGUMENT_2_3: u8 = 7;
    const ARGUMENT_2_4: u8 = 8;
    let generator = Ptr::<()>::new(e.mem.u32(this.addr() + FIELD_10));
    let offset = (e.mem.i32(generator.addr() + FIELD_C)).wrapping_sub(target);
    if offset <= 0 {
        return;
    }
    if offset < LIMIT {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_67b0, crate::havok::data_objects::hkp_mopp_code_generator_add_command8(e, crate::word_as(generator), crate::word_as(ARGUMENT_2), crate::word_as(offset.to_le_bytes()[0])); inline);
    } else {
        if offset < LIMIT_2 {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_6800, crate::havok::data_objects::hkp_mopp_code_generator_add_command16(e, crate::word_as(generator), crate::word_as(ARGUMENT_2_2), crate::word_as(offset)); inline);
        } else {
            if offset < LIMIT_3 {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_6880, crate::havok::data_objects::hkp_mopp_code_generator_add_command24(e, crate::word_as(generator), crate::word_as(ARGUMENT_2_3), crate::word_as(offset)); inline);
            } else {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_69a0, crate::havok::data_objects::emit_command(e, crate::word_as(generator), crate::word_as(ARGUMENT_2_4), crate::word_as(u32::from_ne_bytes(offset.to_ne_bytes()))); inline);
            }
        }
    }
}

// Typed from 00e09ba0
pub fn hkp_mopp_default_splitter_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_6: u32 = 6;
    const VTABLE_SPLITTER: u32 = 0x010e_a610;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let me = this.addr();
    e.mem.set_u16(me + FIELD_6, 1);
    e.mem.set_u32(me, VTABLE_SPLITTER);
    for offset in [FIELD_10, FIELD_14, FIELD_18, FIELD_1C, FIELD_8, FIELD_C] {
        e.mem.set_u32(me + offset, 0);
    }
    this
}

// Typed from 00e09f80
pub fn hkpmoppdefaultsplitter_initialize(
    e: &mut Engine,
    this: Ptr,
    parent: Ptr,
    items: Ptr,
) -> Ptr {
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_38: u32 = 0x38;
    const FIELD_39: u32 = 0x39;
    const FIELD_40: u32 = 0x40;
    const FIELD_5C: u32 = 0x5c;
    const FIRST: u32 = 0x3a;
    const COUNT: u32 = 0x3d;
    const FIELD_4: u32 = 4;
    const FIELD_60: u32 = 0x60;
    const COUNT_2: u32 = 3;
    const FIELD_28: u32 = 0x28;
    const FIELD_34: u32 = 0x34;
    const VALUE: u32 = 0x20;
    const FIELD_C: u32 = 0xc;
    const VALUE_2: u32 = 8;
    const SLOT: u32 = 0x1c;
    let me = this.addr();
    let items_at = items.addr();
    let node = e.mem.u32(me + FIELD_18);
    let next = e.mem.u32(node);
    e.mem.set_u32(me + FIELD_18, next);
    component_add_word(e, me + FIELD_1C, u32::MAX);
    e.mem.set_u8(node + FIELD_38, 0);
    e.mem.set_u8(node + FIELD_39, 0);
    e.mem.set_u32(node + FIELD_40, u32::MAX);
    e.mem.set_u32(node + FIELD_5C, u32::MAX);
    for offset in FIRST..=COUNT {
        e.mem.set_u8(node + offset, 0);
    }
    e.mem.set_u8(node + FIELD_4, 1);
    e.mem.set_u32(node, parent.addr());
    let first = e.mem.u32(items_at);
    e.mem.set_u32(node + FIELD_60, first);
    e.inline_helper()
        .call(0x00e0_98b0, &args![this, items, Ptr::<()>::new(node)]);
    for axis in 0..COUNT_2 {
        let mediator = e.mem.u32(me + FIELD_28);
        let descriptor = e.mem.u32(me + FIELD_34).wrapping_add(VALUE * axis);
        let primitives = e.mem.u32(items_at);
        let count = e.mem.u32(items_at + FIELD_4);
        let pair = (node + FIELD_C) + VALUE_2 * axis;
        e.vcall(
            mediator,
            SLOT,
            &args![descriptor, axis, primitives, count, pair, pair + FIELD_4],
        );
    }
    Ptr::<()>::new(node)
}

// Typed from 00e0a020
pub fn hkpmoppdefaultsplitter_initialize_offset(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIRST: u32 = 0x38;
    const COUNT: u32 = 0x3d;
    const FIELD_40: u32 = 0x40;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_4: u32 = 4;
    const FIELD_6C: u32 = 0x6c;
    const NEW_NODE_COST: u32 = 0x4974_2400;
    const FIELD_70: u32 = 0x70;
    const FIELD_64: u32 = 0x64;
    const NEW_NODE_BOUND: u32 = 0x5015_02f9;
    const FIELD_74: u32 = 0x74;
    let me = this.addr();
    let node = e.mem.u32(me + FIELD_10);
    let next = e.mem.u32(node);
    e.mem.set_u32(me + FIELD_10, next);
    component_add_word(e, me + FIELD_14, u32::MAX);
    for offset in FIRST..=COUNT {
        e.mem.set_u8(node + offset, 0);
    }
    e.mem.set_u32(node + FIELD_40, u32::MAX);
    e.mem.set_u32(node + FIELD_5C, u32::MAX);
    e.mem.set_u8(node + FIELD_4, 0);
    e.mem.set_f32(
        node + FIELD_6C,
        engine_core::x87::x87_quiet(f32::from_bits(NEW_NODE_COST)),
    );
    e.mem.set_u32(node + FIELD_70, 0);
    e.mem.set_f32(
        node + FIELD_64,
        engine_core::x87::x87_quiet(f32::from_bits(NEW_NODE_BOUND)),
    );
    e.mem.set_u32(node + FIELD_74, 0);
    Ptr::<()>::new(node)
}

// Typed from 00e0c150
pub fn save_to_tga(e: &mut Engine, image: u32, stream: u32, width: u32, height: u32) -> bool {
    const FRAME_BYTES: u32 = 0x14;
    const ARGUMENT: u32 = 0x12;
    const FIELD_2: u32 = 2;
    const VALUE: u8 = 2;
    const FIELD_E: u32 = 0xe;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const VALUE_2: u8 = 0x20;
    const STRIDE: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, header| {
        let header = header.addr();
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00cb_1280,
            crate::dispatch::forward::hk_string_mem_set(
                e,
                crate::word_as(header),
                crate::word_as(0u32),
                crate::word_as(ARGUMENT)
            )
        );
        e.mem.set_u8(header + FIELD_2, VALUE);
        e.mem.set_u16(
            header + FIELD_E,
            u16::from_le_bytes([height.to_le_bytes()[0], height.to_le_bytes()[1]]),
        );
        e.mem.set_u16(
            header + FIELD_C,
            u16::from_le_bytes([width.to_le_bytes()[0], width.to_le_bytes()[1]]),
        );
        e.mem.set_u8(header + FIELD_10, VALUE_2);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_0470,
            crate::havok::methods::hkostream_get_offset(
                e,
                crate::word_as(stream),
                crate::word_as(header),
                crate::word_as(ARGUMENT)
            )
        );
        let bytes = width.wrapping_mul(height).wrapping_mul(STRIDE);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_0470,
            crate::havok::methods::hkostream_get_offset(
                e,
                crate::word_as(stream),
                crate::word_as(image),
                crate::word_as(bytes)
            )
        );
        true
    })
}

// Typed from 00e0d980
pub fn hk_monitor_stream_color_table_add_color(e: &mut Engine, this: Ptr, name: u32, color: u32) {
    const FRAME_BYTES: u32 = 8;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const ARGUMENT: u32 = 8;
    const STRIDE: u32 = 8;
    e.with_stack(FRAME_BYTES, |e, locals| {
        let string = locals.addr();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0b80,
            crate::havok::operations::hk_string_ptr_hk_string_ptr_ov2(
                e,
                crate::word_as(string),
                crate::word_as(name)
            )
        );
        e.mem.set_u32(string + FIELD_4, color);
        let array = this.addr() + FIELD_8;
        let allocator = component_allocator(e);
        component_reserve_one_more(e, allocator, array, ARGUMENT);
        let size = e.mem.u32(array + FIELD_4);
        let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(STRIDE));
        if slot != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_0bd0,
                crate::havok::operations::hk_string_ptr_hk_string_ptr_ov3(
                    e,
                    crate::word_as(slot),
                    crate::word_as(string)
                )
            );
            let color = e.mem.u32(string + FIELD_4);
            e.mem.set_u32(slot + FIELD_4, color);
        }
        e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c00,
            crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(string))
        );
    });
}

// Typed from 00e11ba0
pub fn hkgpmesh_update_in_order(e: &mut Engine, this: Ptr, quaternion: Ptr) {
    const FRAME_BYTES: u32 = 0x40;
    const COUNT: u32 = 0x10;
    const IDENTITY_TRANSFORM: u32 = 0x0126_8370;
    const VALUE: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, transform| {
        for word in 0..COUNT {
            let value = e.mem.u32(IDENTITY_TRANSFORM + VALUE * word);
            e.mem.set_u32(transform.addr() + VALUE * word, value);
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(
                e,
                crate::word_as(transform),
                crate::word_as(quaternion)
            )
        );
        e.inline_helper()
            .call(0x00e1_1a90, &engine_core::args![this, transform]);
    });
}

// Typed from 00e120e0
pub fn hkgpmesh_install_table_and_call(
    e: &mut Engine,
    this: Ptr,
    shape: Ptr,
    tolerance: f32,
    flag: u8,
) -> u8 {
    const FRAME_BYTES: u32 = 0x40;
    const FIELD_20: u32 = 0x20;
    const RECORD: u32 = 0x010e_ada8;
    const FIELD_4: u32 = 4;
    const FIELD_38: u32 = 0x38;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_11: u32 = 0x11;
    const SLOT: u32 = 0xc;
    const FIELD_40: u32 = 0x40;
    let t = this.addr();
    e.with_stack(FRAME_BYTES, |e, frame| {
        let collector = frame.addr();
        let buffer = frame.addr() + FIELD_20;
        e.mem.set_u32(collector, RECORD);
        e.mem.set_u32(
            collector + FIELD_4,
            engine_core::x87::x87_quiet_bits(tolerance.to_bits()),
        );
        let word = e.mem.u32(t + FIELD_38);
        e.mem.set_u32(collector + FIELD_8, word);
        e.mem.set_u32(collector + FIELD_C, shape.addr());
        e.mem.set_u8(collector + FIELD_10, 0);
        e.mem.set_u8(collector + FIELD_11, flag);
        let boxed = e.vcall(shape.addr(), SLOT, &args![buffer]).u32();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d1_d570,
            crate::havok::operations::hk_aabb_tree_query_utils_query_aabb_uint(
                e,
                crate::word_as(t + FIELD_40),
                crate::word_as(boxed),
                crate::word_as(collector)
            )
        );
        e.mem.u8(collector + FIELD_10)
    })
}

// Typed from 00e19cf0
pub fn hkgpmesh_update_frame_bytes(e: &mut Engine, this: Ptr, a: u32, b: u32, c: u32) -> u32 {
    const FRAME_BYTES: u32 = 0x50;
    const MESH_TRIANGLE_POOL: u32 = 0x20;
    const TRIANGLE_INDEX: u32 = 0x30;
    const TRIANGLE_LINK_0: u32 = 0x14;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const TRIANGLE_VERTEX_2: u32 = 0x10;
    const TRIANGLE_VERTEX_1: u32 = 0xc;
    const TRIANGLE_VERTEX_0: u32 = 8;
    const VERTEX_POSITION: u32 = 0x10;
    const TRIANGLE_PLANE: u32 = 0x20;
    let triangle = e.with_stack(FRAME_BYTES, |e, source| {
        e.inline_helper()
            .call(
                0x00e2_41a0,
                &args![Ptr::<()>::new(this.addr() + MESH_TRIANGLE_POOL), source],
            )
            .u32()
    });
    e.mem.set_u32(triangle + TRIANGLE_INDEX, u32::MAX);
    e.mem.set_u32(triangle + TRIANGLE_LINK_0, 0);
    e.mem.set_u32((triangle + TRIANGLE_LINK_0) + FIELD_4, 0);
    e.mem.set_u32((triangle + TRIANGLE_LINK_0) + FIELD_8, 0);
    e.mem.set_u32(triangle + TRIANGLE_VERTEX_2, c);
    e.mem.set_u32(triangle + TRIANGLE_VERTEX_1, b);
    e.mem.set_u32(triangle + TRIANGLE_VERTEX_0, a);
    e.inline_helper().call(
        0x00e1_1710,
        &args![
            this,
            Ptr::<()>::new(a + VERTEX_POSITION),
            Ptr::<()>::new(b + VERTEX_POSITION),
            Ptr::<()>::new(c + VERTEX_POSITION),
            Ptr::<()>::new(triangle + TRIANGLE_PLANE),
            1u8
        ],
    );
    triangle
}

// Typed from 00e1d900
pub fn mesh_append_from_convex_hull(e: &mut Engine, this: Ptr, hull: Ptr) {
    const FRAME_BYTES: u32 = 0x18;
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_14: u32 = 0x14;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const IDENTITY_TRANSFORM: u32 = 0x0126_8370;
    e.with_stack(FRAME_BYTES, |e, geometry| {
        let g = geometry.addr();
        e.mem.set_u32(g + FIELD_8, RECORD);
        e.mem.set_u32(g + FIELD_14, RECORD);
        e.mem.set_u32(g, 0);
        e.mem.set_u32(g + FIELD_4, 0);
        e.mem.set_u32(g + FIELD_C, 0);
        e.mem.set_u32(g + FIELD_10, 0);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_6410,
            crate::havok::convex_hulls::generate_geometry(
                e,
                crate::word_as(hull),
                crate::word_as(0u32),
                crate::word_as(geometry)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e1_ce10,
            crate::havok::mesh_geometry::mesh_append_from_geometry(
                e,
                this,
                geometry,
                Ptr::new(IDENTITY_TRANSFORM),
                u32::MAX
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_e530,
            crate::havok::convex_vertices_shape::hk_geometry_destructor(
                e,
                crate::word_as(geometry)
            )
        );
    });
}

// Typed from 00e22ec0
pub fn hkgpmesh_initialize_count(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    const COUNT: u32 = 0xe;
    const FIELD_10: u32 = 0x10;
    const VALUE: u32 = 4;
    for word in 0..COUNT {
        let value = e.mem.u32((source.addr() + FIELD_10) + VALUE * word);
        e.mem
            .set_u32((this.addr() + FIELD_10) + VALUE * word, value);
    }
    this
}

// Typed from 00e22f20
pub fn hkgpmesh_initialize_count_2(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    const COUNT: u32 = 0xf;
    const FIELD_8: u32 = 8;
    const VALUE: u32 = 4;
    for word in 0..COUNT {
        let value = e.mem.u32((source.addr() + FIELD_8) + VALUE * word);
        e.mem.set_u32((this.addr() + FIELD_8) + VALUE * word, value);
    }
    this
}

// Typed from 00e23080
pub fn hkgpmesh_initialize_count_3(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    const COUNT: u32 = 6;
    const FIELD_8: u32 = 8;
    const VALUE: u32 = 4;
    const FIELD_20: u32 = 0x20;
    const MASK: u16 = 7;
    const MASK_2: u16 = 8;
    const MASK_3: u16 = 0xf;
    const FIELD_22: u32 = 0x22;
    let t = this.addr();
    let s = source.addr();
    for word in 0..COUNT {
        let value = e.mem.u32((s + FIELD_8) + VALUE * word);
        e.mem.set_u32((t + FIELD_8) + VALUE * word, value);
    }
    let destination = e.mem.u16(t + FIELD_20);
    let step_one = destination ^ ((destination ^ e.mem.u16(s + FIELD_20)) & MASK);
    e.mem.set_u16(t + FIELD_20, step_one);
    let step_two = ((e.mem.u16(s + FIELD_20) ^ step_one) & MASK_2) ^ step_one;
    e.mem.set_u16(t + FIELD_20, step_two);
    let step_three = ((e.mem.u16(s + FIELD_20) ^ step_two) & MASK_3) ^ e.mem.u16(s + FIELD_20);
    e.mem.set_u16(t + FIELD_20, step_three);
    let tail = e.mem.u16(s + FIELD_22);
    e.mem.set_u16(t + FIELD_22, tail);
    this
}

// Typed from 00e237b0
pub fn hkgp_mesh_internals_simple_collector_add_leaf(e: &mut Engine, this: Ptr, node: Ptr) -> f32 {
    const FIELD_20: u32 = 0x20;
    const FIELD_4: u32 = 4;
    let leaf = e.mem.u32(node.addr() + FIELD_20);
    component_array_push_word(e, this.addr() + FIELD_4, leaf);
    1.0f32
}

// Typed from 00e2f910
pub fn hkawaveletcompressedanimation_get_slot(
    e: &mut Engine,
    animation: u32,
    frame: u32,
    holder: u32,
    count: u32,
) -> u32 {
    const SLOT: u32 = 0x40;
    const FIELD_2C: u32 = 0x2c;
    const STRIDE: u32 = 4;
    const SLOT_2: u32 = 0x2c;
    const FRAME_BYTES: u32 = 4;
    const SLOT_3: u32 = 0x1c;
    const SLOT_4: u32 = 0x30;
    let key = e.vcall(animation, SLOT, &args![frame]).u32();
    let bytes = e
        .mem
        .u32(animation + FIELD_2C)
        .wrapping_mul(count)
        .wrapping_mul(STRIDE);
    let cache = e.mem.u32(holder);
    e.vcall(cache, SLOT_2, &args![]);
    let cache = e.mem.u32(holder);
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), count);
        e.vcall(cache, SLOT_3, &args![slot, key, bytes]);
    });
    let cache = e.mem.u32(holder);
    e.vcall(cache, SLOT_4, &args![]).u32()
}

// Typed from 00e2f950
pub fn hka_wavelet_compressed_animation_sample_individual_float_tracks(
    e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    count: u32,
    out: u32,
) {
    const STRIDE: u32 = 4;
    for index in 0..count {
        e.mem
            .set_u32(out.wrapping_add(index.wrapping_mul(STRIDE)), 0);
    }
}

// Typed from 00e2fb30
pub fn hka_wavelet_compressed_animation_get_max_size_of_combined_data_chunks(
    e: &mut Engine,
    this: Ptr,
) -> u32 {
    const FIELD_58: u32 = 0x58;
    const FIELD_5C: u32 = 0x5c;
    const STEP: u32 = 0xf;
    const MASK: u32 = 0xffff_fff0;
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const STEP_2: u32 = 0x70;
    let t = this.addr();
    let blocks = e.mem.u32(t + FIELD_58);
    let mut maximum: i32 = 0;
    if blocks != 0 {
        let fixed = e.mem.u32(t + FIELD_5C).wrapping_add(STEP) & MASK;
        let last = blocks.wrapping_sub(1);
        let mut index: u32 = 0;
        loop {
            let total = e.with_stack(FRAME_BYTES, |e, chunk| {
                let chunk = chunk.addr();
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00e2_fa60,
                    crate::havok::components::hkawaveletcompressedanimation_initialize_offset(
                        e,
                        crate::word_as(this),
                        crate::word_as(index),
                        crate::word_as(chunk)
                    )
                );
                let mut total = fixed
                    .wrapping_add(e.mem.u32(chunk + FIELD_4))
                    .wrapping_add(STEP_2);
                if index < last {
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00e2_fa60,
                        crate::havok::components::hkawaveletcompressedanimation_initialize_offset(
                            e,
                            crate::word_as(this),
                            crate::word_as(index.wrapping_add(1)),
                            crate::word_as(chunk)
                        )
                    );
                    total = total.wrapping_add(e.mem.u32(chunk + FIELD_4));
                }
                total
            });
            if i32::from_ne_bytes(total.to_ne_bytes()) > maximum {
                maximum = i32::from_ne_bytes(total.to_ne_bytes());
            }
            index = index.wrapping_add(1);
            if index >= e.mem.u32(t + FIELD_58) {
                break;
            }
        }
    }
    u32::from_ne_bytes(maximum.to_ne_bytes())
}

// Typed from 00e30f40
pub fn hkasplinecompressedanimationctor_get_stride(_e: &mut Engine, a: u8, b: u8) -> u32 {
    const STRIDE: u32 = 2;
    (u32::from(b) * STRIDE) | u32::from(a)
}

// Typed from 00e33350
pub fn hka_spline_compressed_animation_get_data_chunks(
    e: &mut Engine,
    this: Ptr,
    frame: u32,
    time: f32,
    chunk: u32,
    _unused_3: u32,
) {
    const FIELD_4: u32 = 4;
    const VALUE: u32 = 0x90;
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_44: u32 = 0x44;
    const STRIDE: u32 = 4;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_78: u32 = 0x78;
    const STEP: u32 = 4;
    const STEP_2: u32 = 0xf;
    const MASK: u32 = 0xffff_fff0;
    const FIELD_74: u32 = 0x74;
    const MASK_2: u32 = 0xf;
    const FIELD_C: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    const FIELD_50: u32 = 0x50;
    const FIELD_20: u32 = 0x20;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const STEP_3: u32 = 0x13;
    let this = this.addr();
    e.mem.set_u32(chunk, this);
    e.mem.set_u32(chunk + FIELD_4, VALUE);
    let block = e.with_stack(FRAME_BYTES, |e, slots| {
        let slots = slots.addr();
        engine_core::typed_call!(
            super::FAMILY,
            0x00e3_4720,
            super::animation_tracks::hka_spline_compressed_animation_get_block_and_time(
                e,
                Ptr::new(this),
                frame,
                engine_core::x87::x87_quiet(time),
                slots,
                slots + FIELD_4,
                slots + FIELD_8
            )
        );
        e.mem.u32(slots)
    });
    let offsets = e.mem.u32(this + FIELD_44);
    let start_at = offsets.wrapping_add(block.wrapping_mul(STRIDE));
    let end = if block == e.mem.u32(this + FIELD_2C).wrapping_sub(1) {
        e.mem.u32(this + FIELD_78)
    } else {
        e.mem.u32(start_at.wrapping_add(STEP))
    };
    let start = e.mem.u32(start_at);
    let size = end.wrapping_sub(start).wrapping_add(STEP_2) & MASK;
    let address = e.mem.u32(this + FIELD_74).wrapping_add(start);
    let remainder = (address & MASK_2).to_le_bytes()[0];
    e.mem.set_u32(chunk + FIELD_C, address & MASK);
    e.mem.set_u8(chunk + FIELD_14, remainder);
    e.mem.set_u32(
        chunk + FIELD_10,
        u32::from(remainder).wrapping_add(size).wrapping_add(STEP_2) & MASK,
    );
    let float_address = e
        .mem
        .u32(this + FIELD_50)
        .wrapping_add(block.wrapping_mul(STRIDE));
    let float_remainder = (float_address & MASK_2).to_le_bytes()[0];
    e.mem.set_u8(chunk + FIELD_20, float_remainder);
    e.mem.set_u32(chunk + FIELD_18, float_address & MASK);
    e.mem.set_u32(
        chunk + FIELD_1C,
        u32::from(float_remainder).wrapping_add(STEP_3) & MASK,
    );
}

// Typed from 00e33f10
#[allow(clippy::too_many_arguments)]
pub fn hkasplinecompressedanimation_update_static_or_animated(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    key: u32,
    mask: u32,
    kind: u32,
    cursor: u32,
    out: u32,
) {
    const FIELD_40: u32 = 0x40;
    const FRAME_BYTES: u32 = 0x20;
    const FIELD_10: u32 = 0x10;
    const STEP: u32 = 3;
    const MASK: u32 = 0xffff_fffc;
    if (mask.to_le_bytes()[0]) == 0 {
        e.mem.set_f32(out, 0.0f32);
    } else {
        let scale = engine_core::x87::x87_quiet(e.mem.f32(this.addr() + FIELD_40));
        e.with_stack(FRAME_BYTES, |e, frame| {
            let frame = frame.addr();
            engine_core::typed_call!(
                super::FAMILY,
                0x00e3_3a30,
                super::animation_tracks::fill_static_lanes(
                    e,
                    cursor,
                    key,
                    scale,
                    engine_core::x87::x87_quiet(time),
                    mask,
                    kind,
                    frame,
                    frame + FIELD_10
                )
            );
            let value = engine_core::x87::x87_quiet_bits(e.mem.u32(frame + FIELD_10));
            e.mem.set_u32(out, value);
        });
    }
    let at = e.mem.u32(cursor);
    e.mem.set_u32(cursor, at.wrapping_add(STEP) & MASK);
}

// Typed from 00e34a90
pub fn sample_individual_float_tracks(
    e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    count: u32,
    dest: Ptr,
) {
    const VALUE: u32 = 4;
    for index in 0..count {
        e.mem.set_u32(dest.addr() + VALUE * index, 0);
    }
}

// Typed from 00e34bb0
pub fn delta_animation_block_range(
    e: &mut Engine,
    this: Ptr,
    block: u32,
    block_count: u32,
    out: Ptr,
) {
    const BLOCK_BYTES: u32 = 0x64;
    const DATA: u32 = 0x6c;
    const STATIC_DATA_SIZE: u32 = 0x44;
    const MASK: u32 = 0xf;
    const MASK_2: u32 = 0xffff_fff0;
    const FIELD_8: u32 = 8;
    const LAST_BLOCK_BYTES: u32 = 0x68;
    const FIELD_4: u32 = 4;
    const FIELD_F: u32 = 0xf;
    let a = this.addr();
    let start = e
        .mem
        .u32(a + BLOCK_BYTES)
        .wrapping_mul(block)
        .wrapping_add(e.mem.u32(a + DATA))
        .wrapping_add(e.mem.u32(a + STATIC_DATA_SIZE));
    let low = (start & MASK).to_le_bytes()[0];
    e.mem.set_u32(out.addr(), start & MASK_2);
    e.mem.set_u8(out.addr() + FIELD_8, low);
    let bytes = if block == block_count.wrapping_sub(1) {
        e.mem.u32(a + LAST_BLOCK_BYTES)
    } else {
        e.mem.u32(a + BLOCK_BYTES)
    };
    e.mem.set_u32(
        out.addr() + FIELD_4,
        u32::from(low).wrapping_add(bytes).wrapping_add(FIELD_F) & MASK_2,
    );
}

// Typed from 00e34d30
pub fn sample_individual_transform_tracks(
    e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    count: u32,
    dest: Ptr,
) {
    const ONE: u32 = 0x0101_2068;
    const STRIDE: u32 = 0x30;
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    const IDENTITY_ROTATION: u32 = 0x010c_71b0;
    const FIELD_10: u32 = 0x10;
    const FIELD_20: u32 = 0x20;
    let one = e.mem.u32(ONE);
    for track in 0..count {
        let at = dest.addr().wrapping_add(track.wrapping_mul(STRIDE));
        for lane in 0..COUNT {
            e.mem.set_u32(at + VALUE * lane, 0);
            let rotation = e.mem.u32(IDENTITY_ROTATION + VALUE * lane);
            e.mem.set_u32((at + FIELD_10) + VALUE * lane, rotation);
            e.mem.set_u32((at + FIELD_20) + VALUE * lane, one);
        }
    }
}

// Typed from 00e361b0
pub fn collide_wheels(e: &mut Engine, this: Ptr, _unused_1: u32, instance: Ptr, records: u32) {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FRAME_BYTES: u32 = 0x70;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0x40;
    const SLOT_2: u32 = 0x44;
    const SLOT_3: u32 = 0x48;
    const SLOT_4: u32 = 0x2c;
    const STEP: u32 = 0x60;
    let data = e.mem.u32(instance.addr() + FIELD_1C);
    let count = e.mem.u8(data + FIELD_20);
    if count == 0 {
        return;
    }
    let mut record = records;
    let mut wheel = 0u8;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let flag_slot = frame.addr();
        let cast_record = frame.addr() + FIELD_10;
        loop {
            let wheel_word = u32::from(wheel);
            let flag = e
                .vcall(
                    this.addr(),
                    SLOT,
                    &args![flag_slot, instance, wheel_word, cast_record],
                )
                .u32();
            if e.mem.u8(flag) != 0 {
                e.vcall(
                    this.addr(),
                    SLOT_2,
                    &args![instance, wheel_word, cast_record, record],
                );
            } else {
                e.vcall(this.addr(), SLOT_3, &args![instance, wheel_word, record]);
            }
            e.vcall(this.addr(), SLOT_4, &args![instance, wheel_word, record]);
            wheel = wheel.wrapping_add(1);
            record = record.wrapping_add(STEP);
            if wheel >= count {
                break;
            }
        }
    });
}

// Typed from 00e36360
pub fn get_total_num_commands(e: &mut Engine, this: Ptr) -> i32 {
    const M_WHEEL_STATES_SIZE: u32 = 0x14;
    const MASK: u32 = 0xffff_ff00;
    const SLOT: u32 = 0x34;
    let count = e.mem.i32(this.byte_add(M_WHEEL_STATES_SIZE).addr());
    let mut total = 0i32;
    let mut wheel = 0u8;
    if count > 0 {
        loop {
            let wheel_word = (this.addr() & MASK) | u32::from(wheel);
            let commands = e.vcall(this.addr(), SLOT, &args![wheel_word]).i32();
            wheel = wheel.wrapping_add(1);
            total = total.wrapping_add(commands);
            if i32::from(wheel) >= count {
                break;
            }
        }
    }
    total
}

// Typed from 00e36870
pub fn add_to_world(e: &mut Engine, this: Ptr, world: Ptr) {
    const M_WHEEL_STATES_SIZE: u32 = 0x14;
    const M_WHEEL_STATES: u32 = 0x10;
    const STATE_SIZE: u32 = 0x60;
    let count = e.mem.i32(this.byte_add(M_WHEEL_STATES_SIZE).addr());
    for index in 0..count {
        let states = (Ptr::<()>::new(e.mem.u32(this.byte_add(M_WHEEL_STATES).addr()))).addr();
        let phantom = e.mem.u32(
            states.wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STATE_SIZE)),
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_36a0,
            crate::havok::hkpworld_f::add_phantom(
                e,
                crate::word_as(world),
                crate::word_as(phantom)
            )
        );
    }
}

// Typed from 00e368a0
pub fn remove_from_world(e: &mut Engine, this: Ptr) {
    const M_WHEEL_STATES_SIZE: u32 = 0x14;
    const M_WHEEL_STATES: u32 = 0x10;
    const STATE_SIZE: u32 = 0x60;
    const FIELD_8: u32 = 8;
    let count = e.mem.i32(this.byte_add(M_WHEEL_STATES_SIZE).addr());
    for index in 0..count {
        let states = (Ptr::<()>::new(e.mem.u32(this.byte_add(M_WHEEL_STATES).addr()))).addr();
        let phantom = e.mem.u32(
            states.wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STATE_SIZE)),
        );
        let world = e.mem.u32(phantom + FIELD_8);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_2c70,
            crate::havok::hkpworld_h::remove_phantom(
                e,
                crate::word_as(world),
                crate::word_as(phantom)
            )
        );
    }
}

// Typed from 00e368d0
pub fn set_collision_filter_info(e: &mut Engine, this: Ptr, info: u32) {
    const M_WHEEL_STATES_SIZE: u32 = 0x14;
    const M_COLLISION_FILTER_INFO: u32 = 0xc;
    const M_WHEEL_STATES: u32 = 0x10;
    const STATE_SIZE: u32 = 0x60;
    const FIELD_2C: u32 = 0x2c;
    let count = e.mem.i32(this.byte_add(M_WHEEL_STATES_SIZE).addr());
    e.mem
        .set_u32(this.byte_add(M_COLLISION_FILTER_INFO).addr(), info);
    for index in 0..count {
        let states = (Ptr::<()>::new(e.mem.u32(this.byte_add(M_WHEEL_STATES).addr()))).addr();
        let phantom = e.mem.u32(
            states.wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STATE_SIZE)),
        );
        if phantom != 0 {
            e.mem.set_u32(phantom + FIELD_2C, info);
        }
    }
}

// Typed from 00e36fa0
pub fn hkpvehicleinstance_initialize_offset(e: &mut Engine, this: Ptr, value: f32, block: u32) {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_C: u32 = 0xc;
    const COUNT: u32 = 3;
    const FIELD_CC: u32 = 0xcc;
    const FIELD_D: u32 = 0xd;
    const FIELD_D0: u32 = 0xd0;
    const FIELD_10: u32 = 0x10;
    const FIELD_2C: u32 = 0x2c;
    const SLOT: u32 = 0xc;
    let t = this.addr();
    let data = e.mem.u32(t + FIELD_1C);
    let wheels = e.mem.u8(data + FIELD_20);
    e.mem.set_u8(block + FIELD_C, wheels);
    for k in 0..COUNT {
        let byte = e.mem.u8((t + FIELD_CC) + k);
        e.mem.set_u8((block + FIELD_D) + k, byte);
    }
    let float_bits = engine_core::x87::x87_quiet_bits(e.mem.u32(t + FIELD_D0));
    e.mem.set_u32(block + FIELD_10, float_bits);
    let component = e.mem.u32(t + FIELD_2C);
    e.vcall(
        component,
        SLOT,
        &args![engine_core::x87::x87_quiet(value), t, block],
    );
    for k in 0..COUNT {
        let byte = e.mem.u8((block + FIELD_D) + k);
        e.mem.set_u8((t + FIELD_CC) + k, byte);
    }
    let float_bits = engine_core::x87::x87_quiet_bits(e.mem.u32(block + FIELD_10));
    e.mem.set_u32(t + FIELD_D0, float_bits);
}

// Typed from 00e37020
pub fn hkpvehicleinstance_initialize_offset_2(
    e: &mut Engine,
    this: Ptr,
    value: f32,
    word_a: u32,
    word_b: u32,
) {
    const FIELD_B4: u32 = 0xb4;
    const FIELD_B8: u32 = 0xb8;
    const FIELD_28: u32 = 0x28;
    const FRAME_BYTES: u32 = 8;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0xc;
    let t = this.addr();
    let low = engine_core::x87::x87_quiet_bits(e.mem.u32(t + FIELD_B4));
    let high = engine_core::x87::x87_quiet_bits(e.mem.u32(t + FIELD_B8));
    let component = e.mem.u32(t + FIELD_28);
    e.with_stack(FRAME_BYTES, |e, local| {
        e.mem.set_u32(local.addr(), low);
        e.mem.set_u32(local.addr() + FIELD_4, high);
        e.vcall(
            component,
            SLOT,
            &args![
                engine_core::x87::x87_quiet(value),
                t,
                word_a,
                word_b,
                local.addr()
            ],
        );
        let high = engine_core::x87::x87_quiet_bits(e.mem.u32(local.addr() + FIELD_4));
        e.mem.set_u32(t + FIELD_B8, high);
        let low = engine_core::x87::x87_quiet_bits(e.mem.u32(local.addr()));
        e.mem.set_u32(t + FIELD_B4, low);
    });
}

// Typed from 00e37910
pub fn hkp_vehicle_instance_remove_from_world(e: &mut Engine, this: Ptr) {
    const FIELD_3C: u32 = 0x3c;
    const SLOT: u32 = 0x24;
    const FIELD_18: u32 = 0x18;
    const FIELD_8: u32 = 8;
    const FRAME_BYTES: u32 = 4;
    const FIELD_3: u32 = 3;
    let wheel_collide = e.mem.u32(this.addr() + FIELD_3C);
    e.vcall(wheel_collide, SLOT, &args![]);
    let body = e.mem.u32(this.addr() + FIELD_18);
    let world = e.mem.u32(body + FIELD_8);
    e.with_stack(FRAME_BYTES, |e, slot| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_1620,
            crate::havok::hkpworld_i::remove_entity(
                e,
                crate::word_as(world),
                crate::word_as(slot.addr() + FIELD_3),
                crate::word_as(body)
            )
        );
    });
}

// Typed from 00e38080
pub fn hkpvehicleinstance_update_offset(e: &mut Engine, this: Ptr, step_info: u32, argument: u32) {
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_1C: u32 = 0x1c;
    const FRAME_BYTES: u32 = 8;
    const FIELD_4: u32 = 4;
    const FIELD_A4: u32 = 0xa4;
    const FIELD_54: u32 = 0x54;
    let t = this.addr();
    let first = engine_core::x87::x87_quiet_bits(e.mem.u32(step_info + FIELD_8));
    let second = engine_core::x87::x87_quiet_bits(e.mem.u32(step_info + FIELD_C));
    let data = e.mem.u32(t + FIELD_1C);
    e.with_stack(FRAME_BYTES, |e, local| {
        e.mem.set_u32(local.addr(), first);
        e.mem.set_u32(local.addr() + FIELD_4, second);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e5_9a40,
            crate::havok::geometry_support::paired_rows::solve(
                e,
                crate::word_as(local.addr()),
                crate::word_as(data + FIELD_A4),
                crate::word_as(argument),
                crate::word_as(t + FIELD_54)
            )
        );
    });
}

// Typed from 00e38bf0
pub fn hkp_vehicle_instance_destructor(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x010d_f34c;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    const FIELD_38: u32 = 0x38;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_44: u32 = 0x44;
    const FIELD_9C: u32 = 0x9c;
    const FIELD_40: u32 = 0x40;
    const FIELD_C0: u32 = 0xc0;
    const ARGUMENT: u32 = 4;
    const FIELD_A0: u32 = 0xa0;
    const FIELD_48: u32 = 0x48;
    const ARGUMENT_2: u32 = 0xe0;
    let t = this.addr();
    e.mem.set_u32(t, RECORD);
    for offset in [
        FIELD_1C, FIELD_20, FIELD_24, FIELD_28, FIELD_2C, FIELD_30, FIELD_34, FIELD_38, FIELD_3C,
        FIELD_44, FIELD_9C, FIELD_40,
    ] {
        let object = e.mem.u32(t + offset);
        if object != 0 {
            e.call(0x00c9_05b0, &args![object]);
        }
    }
    component_free_array(e, t + FIELD_C0, ARGUMENT);
    component_free_array(e, t + FIELD_A0, 1);
    component_free_array(e, t + FIELD_48, ARGUMENT_2);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_b2b0,
        crate::havok::methods::hkp_unary_action_destructor(e, crate::word_as(t))
    );
}

// Typed from 00e39210
pub fn hkp_vehicle_instance_clone(e: &mut Engine, this: Ptr, holder: u32, argument: u32) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0xd4;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0xd4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    const FIELD_3C: u32 = 0x3c;
    const SLOT_2: u32 = 0x1c;
    const FIELD_9C: u32 = 0x9c;
    const SLOT_3: u32 = 0xc;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    const FIELD_38: u32 = 0x38;
    const FIELD_44: u32 = 0x44;
    const FIELD_40: u32 = 0x40;
    let t = this.addr();
    let body = e.mem.u32(e.mem.u32(holder));
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let c = e
        .call(0x00e3_8b20, &engine_core::args![block, body])
        .ptr::<()>()
        .addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_9480,
        crate::havok::vehicle_instance::hkpvehicleinstance_group::copies_the_instance_state(
            e,
            crate::word_as(c),
            crate::word_as(t)
        )
    );
    e.mem.set_u32(c + FIELD_8, 0);
    e.mem.set_u32(c + FIELD_C, 0);
    e.mem.set_u32(c + FIELD_18, body);
    let wheel_collide = e.mem.u32(t + FIELD_3C);
    let cloned = e.vcall(wheel_collide, SLOT_2, &args![body, argument]).u32();
    e.mem.set_u32(c + FIELD_3C, cloned);
    e.mem.set_u8(cloned + FIELD_8, 1);
    let component = e.mem.u32(t + FIELD_9C);
    let result = e.vcall(component, SLOT_3, &args![]).u32();
    e.mem.set_u32(c + FIELD_9C, result);
    for offset in [
        FIELD_1C, FIELD_20, FIELD_24, FIELD_28, FIELD_2C, FIELD_30, FIELD_34, FIELD_38, FIELD_44,
    ] {
        let object = e.mem.u32(c + offset);
        e.call(0x00c9_0510, &args![object]);
    }
    if e.mem.u32(t + FIELD_40) != 0 {
        let object = e.mem.u32(c + FIELD_40);
        e.call(0x00c9_0510, &args![object]);
    }
    Ptr::<()>::new(c)
}

// Typed from 00e39e50
pub fn clear_count(e: &mut Engine, this: Ptr) -> Ptr {
    const COUNT: u32 = 8;
    const VALUE: u32 = 4;
    for word in 0..COUNT {
        e.mem.set_u32(this.addr() + VALUE * word, 0);
    }
    this
}

// Typed from 00e3b630
pub fn update_2(e: &mut Engine, this: Ptr, extra: u32) {
    const COUNT: u32 = 0xc;
    const FIELD_20: u32 = 0x20;
    const VALUE: u32 = 4;
    const RECORD: u32 = 0x3f80_0000;
    const FIELD_34: u32 = 0x34;
    const FIELD_48: u32 = 0x48;
    const FIELD_50: u32 = 0x50;
    let base = this.addr();
    for word in 0..COUNT {
        e.mem.set_u32((base + FIELD_20) + VALUE * word, 0);
    }
    e.mem.set_u32(base + FIELD_20, RECORD);
    e.mem.set_u32(base + FIELD_34, RECORD);
    e.mem.set_u32(base + FIELD_48, RECORD);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_2d90,
        crate::havok::maths::rotation_from_quaternion(
            e,
            crate::word_as(base + FIELD_50),
            crate::word_as(extra)
        )
    );
}

// Typed from 00e3dae0
pub fn hkp_shape_collection_construct(e: &mut Engine, this: Ptr, value: f32) -> Ptr {
    const ARGUMENT: u32 = 0x10;
    const ARGUMENT_2: u32 = 6;
    const FIELD_28: u32 = 0x28;
    const RECORD: u32 = 0x010e_ba5c;
    const FIELD_10: u32 = 0x10;
    const RECORD_2: u32 = 0x010e_ba3c;
    const FIELD_18: u32 = 0x18;
    const VALUE: u32 = 0x11;
    const FIELD_1C: u32 = 0x1c;
    const VALUE_2: u32 = 0x12;
    const FIELD_20: u32 = 0x20;
    const VALUE_3: u32 = 0x0003_ffff;
    const FIELD_24: u32 = 0x24;
    const VALUE_4: u32 = 0x0001_ffff;
    const ONE: u32 = 0x0101_2068;
    const FIELD_30: u32 = 0x30;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_48: u32 = 0x48;
    const FIELD_54: u32 = 0x54;
    const FIELD_60: u32 = 0x60;
    const FIELD_6C: u32 = 0x6c;
    const FIELD_78: u32 = 0x78;
    const FIELD_84: u32 = 0x84;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const RECORD_3: u32 = 0x8000_0000;
    const FIELD_C0: u32 = 0xc0;
    const FIELD_C4: u32 = 0xc4;
    const FIELD_C6: u32 = 0xc6;
    const FIELD_C8: u32 = 0xc8;
    const FIELD_CC: u32 = 0xcc;
    const FIELD_D0: u32 = 0xd0;
    const FIELD_2C: u32 = 0x2c;
    const VALUE_5: u8 = 6;
    const COUNT: u32 = 4;
    const FIELD_E0: u32 = 0xe0;
    const VALUE_6: u32 = 4;
    let base = this.addr();
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_1410, crate::havok::lifecycle::hkp_shape_collection_constructor(e, crate::word_as(this), crate::word_as(ARGUMENT), crate::word_as(ARGUMENT_2)); words this, ARGUMENT, ARGUMENT_2);
    e.mem.set_u32(
        base + FIELD_28,
        engine_core::x87::x87_quiet_bits(value.to_bits()),
    );
    e.mem.set_u32(base, RECORD);
    e.mem.set_u32(base + FIELD_10, RECORD_2);
    e.mem.set_u32(base + FIELD_18, VALUE);
    e.mem.set_u32(base + FIELD_1C, VALUE_2);
    e.mem.set_u32(base + FIELD_20, VALUE_3);
    e.mem.set_u32(base + FIELD_24, VALUE_4);
    let one = e.mem.u32(ONE);
    for array in [
        FIELD_30, FIELD_3C, FIELD_48, FIELD_54, FIELD_60, FIELD_6C, FIELD_78, FIELD_84,
    ] {
        e.mem.set_u32(base + array, 0);
        e.mem.set_u32((base + array) + FIELD_4, 0);
        e.mem.set_u32((base + array) + FIELD_8, RECORD_3);
    }
    e.mem.set_u32(base + FIELD_C0, 0);
    e.mem.set_u16(base + FIELD_C4, 0);
    e.mem.set_u16(base + FIELD_C6, 0);
    e.mem.set_u32(base + FIELD_C8, 0);
    e.mem.set_u32(base + FIELD_CC, 0);
    e.mem.set_u32(base + FIELD_D0, RECORD_3);
    e.mem.set_u8(base + FIELD_2C, VALUE_5);
    for lane in 0..COUNT {
        e.mem.set_u32((base + FIELD_E0) + VALUE_6 * lane, one);
    }
    this
}

// Typed from 00e3e220
pub fn hkxvertexbuffer_clear_offset(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_28: u32 = 0x28;
    const FIELD_34: u32 = 0x34;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_40: u32 = 0x40;
    const FIELD_44: u32 = 0x44;
    const FIELD_48: u32 = 0x48;
    const FIELD_4C: u32 = 0x4c;
    const FIELD_50: u32 = 0x50;
    let base = this.addr();
    for offset in [
        FIELD_4, FIELD_10, FIELD_1C, FIELD_28, FIELD_34, FIELD_3C, FIELD_40, FIELD_44, FIELD_48,
        FIELD_4C, FIELD_50,
    ] {
        e.mem.set_u32(base + offset, 0);
    }
}

// Typed from 00e3eaa0
pub fn hkx_attribute_holder_destructor(e: &mut Engine, this: Ptr) {
    const HOLDER_VTABLE: u32 = 0x010e_310c;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const STEP: u32 = 0x10;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const STEP_2: u32 = 4;
    const RECORD: u32 = 0x8000_0000;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let base = this.addr();
    e.mem.set_u32(base, HOLDER_VTABLE);
    let allocator = component_allocator(e);
    let count = e.mem.i32(base + FIELD_C);
    let mut group = e.mem.u32(base + FIELD_8);
    let mut left = count;
    while left > 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00df_d840,
            crate::havok::geometry_vectors::hkx_attribute_group_destructor(
                e,
                crate::word_as(group)
            )
        );
        group = group.wrapping_add(STEP);
        left -= 1;
    }
    let capacity = e.mem.u32(base + FIELD_10);
    e.mem.set_u32(base + FIELD_C, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(base + FIELD_8);
        e.vcall(
            allocator,
            SLOT,
            &args![data, (capacity & MASK).wrapping_shl(STEP_2)],
        );
    }
    e.mem.set_u32(base + FIELD_8, 0);
    e.mem.set_u32(base + FIELD_10, RECORD);
    e.mem.set_u32(base, BASE_VTABLE);
}

// Typed from 00e3f370
pub fn hkxenvironment_update_string_ptr_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const STEP: u32 = 4;
    const STEP_2: u32 = 8;
    let base = this.addr();
    let count = e.mem.i32(base + FIELD_C);
    let mut variable = e.mem.u32(base + FIELD_8);
    let mut left = count;
    while left > 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c00,
            crate::havok::operations::hk_string_ptr_dtor(
                e,
                crate::word_as(variable.wrapping_add(STEP))
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c00,
            crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(variable))
        );
        variable = variable.wrapping_add(STEP_2);
        left -= 1;
    }
    e.mem.set_u32(base + FIELD_C, 0);
}

// Typed from 00e3f820
pub fn hkx_environment_destructor(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const STEP: u32 = 4;
    const STEP_2: u32 = 8;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 8;
    const RECORD: u32 = 0x8000_0000;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let base = this.addr();
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let count = e.mem.i32(base + FIELD_C);
    let mut variable = e.mem.u32(base + FIELD_8);
    let mut left = count;
    while left > 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c00,
            crate::havok::operations::hk_string_ptr_dtor(
                e,
                crate::word_as(variable.wrapping_add(STEP))
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c00,
            crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(variable))
        );
        variable = variable.wrapping_add(STEP_2);
        left -= 1;
    }
    let capacity = e.mem.u32(base + FIELD_10);
    e.mem.set_u32(base + FIELD_C, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(base + FIELD_8);
        e.vcall(
            allocator,
            SLOT,
            &args![data, (capacity & MASK).wrapping_mul(STRIDE)],
        );
    }
    e.mem.set_u32(base + FIELD_8, 0);
    e.mem.set_u32(base + FIELD_10, RECORD);
    e.mem.set_u32(base, BASE_VTABLE);
}

// Typed from 00e3f950
pub fn get_num_data_chunks(e: &mut Engine, this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    const NUM_TRANSFORM_TRACKS: u32 = 0x10;
    const VALUE: u32 = 2;
    const NUM_FLOAT_TRACKS: u32 = 0x14;
    const FIELD_1: u32 = 1;
    let a = this.addr();
    let mut chunks = if (i32::from_ne_bytes(e.mem.u32(a + NUM_TRANSFORM_TRACKS).to_ne_bytes())) <= 0
    {
        1u32
    } else {
        VALUE
    };
    if (i32::from_ne_bytes(e.mem.u32(a + NUM_FLOAT_TRACKS).to_ne_bytes())) > 0 {
        chunks += FIELD_1;
    }
    chunks
}

// Typed from 00e41e70
pub fn hkp_vehicle_ray_cast_wheel_collide_update_before_collision_detection(
    e: &mut Engine,
    this: Ptr,
    vehicle: u32,
) {
    const FRAME_BYTES: u32 = 0x30;
    const SLOT: u32 = 0x34;
    const FIELD_10: u32 = 0x10;
    let t = this.addr();
    e.with_stack(FRAME_BYTES, |e, frame| {
        let aabb = frame.addr();
        e.vcall(t, SLOT, &args![vehicle, aabb]);
        let phantom = e.mem.u32(t + FIELD_10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_24a0,
            crate::havok::inertia_vectors::hkp_aabb_phantom_set_aabb(
                e,
                crate::word_as(phantom),
                crate::word_as(aabb)
            )
        );
    });
}

// Typed from 00e42650
pub fn set_step(e: &mut Engine, this: Ptr, argument: u32) {
    const STEP: u32 = 0xc;
    const STEP_2: u32 = 8;
    const STRIDE: u32 = 4;
    const SLOT: u32 = 0x24;
    let this = this.addr();
    let count = e.mem.i32(this.wrapping_add(STEP));
    for index in 0..u32::from_ne_bytes(count.max(0).to_ne_bytes()) {
        let list = e.mem.u32(this.wrapping_add(STEP_2));
        let object = e.mem.u32(list.wrapping_add(index.wrapping_mul(STRIDE)));
        e.vcall(object, SLOT, &args![argument]);
    }
}

// Typed from 00e42680
pub fn set_step_2(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 0xc;
    const STEP_2: u32 = 8;
    const STRIDE: u32 = 4;
    const SLOT: u32 = 0x28;
    let this = this.addr();
    let count = e.mem.i32(this.wrapping_add(STEP));
    for index in 0..u32::from_ne_bytes(count.max(0).to_ne_bytes()) {
        let list = e.mem.u32(this.wrapping_add(STEP_2));
        let object = e.mem.u32(list.wrapping_add(index.wrapping_mul(STRIDE)));
        e.vcall(object, SLOT, &args![]);
    }
}

// Typed from 00e43a60
pub fn hkp_vehicle_driver_input_analog_status_clone(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x14;
    const ANALOG_STATUS_VTABLE: u32 = 0x010e_5d94;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x14;
    const FIELD_6: u32 = 6;
    const M_MEM_SIZE: u32 = 4;
    const M_REFERENCE_COUNT: u32 = 6;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const M_HANDBRAKE_ENABLED: u32 = 0x10;
    const M_REVERSE_BUTTON_PRESSED: u32 = 0x11;
    const FIELD_11: u32 = 0x11;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u32(block, ANALOG_STATUS_VTABLE);
    e.mem.set_u16(block + FIELD_4, VALUE);
    e.mem.set_u16(block + FIELD_6, 1);
    let size = e.mem.u16(this.byte_add(M_MEM_SIZE).addr());
    e.mem.set_u16(block + FIELD_4, size);
    let count = e.mem.u16(this.byte_add(M_REFERENCE_COUNT).addr());
    e.mem.set_u16(block + FIELD_6, count);
    for offset in [FIELD_8, FIELD_C] {
        let bits = engine_core::x87::x87_quiet_bits(e.mem.u32(this.addr() + offset));
        e.mem.set_u32(block + offset, bits);
    }
    let handbrake = e.mem.u8(this.byte_add(M_HANDBRAKE_ENABLED).addr());
    e.mem.set_u8(block + FIELD_10, handbrake);
    let reverse = e.mem.u8(this.byte_add(M_REVERSE_BUTTON_PRESSED).addr());
    e.mem.set_u8(block + FIELD_11, reverse);
    Ptr::<()>::new(block)
}

// Typed from 00e44cc0
pub fn hkpprojectilegun_invoke_world_remove_entity(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FRAME_BYTES: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_3: u32 = 3;
    const FIELD_C: u32 = 0xc;
    const MASK: u8 = 4;
    let projectile = this.addr();
    let entity = e.mem.u32(projectile + FIELD_10);
    if entity == 0 {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, scratch| {
        let world = e.mem.u32(entity + FIELD_8);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_1620,
            crate::havok::hkpworld_i::remove_entity(
                e,
                crate::word_as(world),
                crate::word_as(scratch.addr() + FIELD_3),
                crate::word_as(entity)
            )
        );
    });
    if (e.mem.u8(projectile + FIELD_C) & MASK) != 0 {
        let entity = e.mem.u32(projectile + FIELD_10);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_c140, crate::havok::entity_lifecycle::hkpentity_dispatch::listener_removal_nulls_the_first_match_or_the_element_before_the_data(e,crate::word_as(entity),crate::word_as(projectile + FIELD_8)));
    }
}

// Typed from 00e45040
pub fn hkp_projectile_gun_destructor(e: &mut Engine, this: Ptr) {
    const GUN_VTABLE: u32 = 0x010e_bfb0;
    const FIELD_10: u32 = 0x10;
    const FIELD_34: u32 = 0x34;
    const FIELD_30: u32 = 0x30;
    const MASK: u32 = 0x8000_0000;
    const FIELD_2C: u32 = 0x2c;
    const SLOT: u32 = 0x10;
    const MASK_2: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 4;
    const RECORD: u32 = 0x8000_0000;
    let gun = this.addr();
    e.mem.set_u32(gun, GUN_VTABLE);
    e.inline_helper()
        .call(0x00e4_4eb0, &engine_core::args![this]);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(gun + FIELD_34);
    e.mem.set_u32(gun + FIELD_30, 0);
    if (capacity & MASK) == 0 {
        let data = e.mem.u32(gun + FIELD_2C);
        e.vcall(allocator, SLOT, &args![data, (capacity & MASK_2) * STRIDE]);
    }
    e.mem.set_u32(gun + FIELD_2C, 0);
    e.mem.set_u32(gun + FIELD_34, RECORD);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00e4_66e0, crate::havok::extended_mesh_and_constraints::hkpfirstpersongun_scene::hkp_first_person_gun_destructor(e,crate::word_as(this)));
}

// Typed from 00e45530
pub fn construct_34(e: &mut Engine, this: Ptr) -> u32 {
    const RECORD: u32 = 0x010e_6dec;
    const STEP: u32 = 8;
    const RECORD_2: u32 = 0x010e_6de0;
    const STEP_2: u32 = 0xc;
    const RECORD_3: u32 = 0x010e_6dcc;
    const STEP_3: u32 = 0x10;
    const RECORD_4: u32 = 0x010e_6dc0;
    const STEP_4: u32 = 0x14;
    const RECORD_5: u32 = 0x010e_6db4;
    const STEP_5: u32 = 0x30;
    const COUNT: u32 = 0x20;
    const VALUE: u32 = 0x34;
    const VALUE_2: u32 = 4;
    let this = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_fba0,
        crate::havok::lifecycle::construct_2(e, crate::word_as(this))
    );
    e.mem.set_u32(this, RECORD);
    e.mem.set_u32(this.wrapping_add(STEP), RECORD_2);
    e.mem.set_u32(this.wrapping_add(STEP_2), RECORD_3);
    e.mem.set_u32(this.wrapping_add(STEP_3), RECORD_4);
    e.mem.set_u32(this.wrapping_add(STEP_4), RECORD_5);
    e.mem.set_u8(this.wrapping_add(STEP_5), 1);
    for word in 0..COUNT {
        e.mem.set_u32(this.wrapping_add(VALUE + VALUE_2 * word), 0);
    }
    this
}

// Typed from 00e455f0
pub fn get_step(e: &mut Engine, this: Ptr, out: u32, layers: u32, against: u32) -> u32 {
    const STEP: u32 = 0x30;
    const COUNT: u32 = 0x20;
    const VALUE: u32 = 0x34;
    const VALUE_2: u32 = 4;
    let this = this.addr();
    if (layers == 0) || (against == 0) {
        let default = e.mem.u8(this.wrapping_add(STEP));
        e.mem.set_u8(out, default);
        return out;
    }
    let mut combined = 0u32;
    for bit in 0..COUNT {
        if (layers & (1 << bit)) != 0 {
            combined |= e.mem.u32(this.wrapping_add(VALUE + VALUE_2 * bit));
        }
    }
    e.mem.set_u8(out, u8::from((against & combined) != 0));
    out
}

// Typed from 00e46880
pub fn invoke_release_item(e: &mut Engine, this: Ptr, item: u32) {
    const FRAME_BYTES: u32 = 4;
    const STEP: u32 = 0x30;
    const LIMIT: u32 = 0x30;
    if item == 0 {
        return;
    }
    let this = this.addr();
    e.with_stack(FRAME_BYTES, |e, out| {
        e.inline_helper().call(
            0x00e4_6820,
            &args![Ptr::<()>::new(this.wrapping_sub(STEP)), out.addr(), item],
        );
    });
    let adjusted = if this == LIMIT { 0u32 } else { this };
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_c670, crate::havok::entity_lifecycle::hkpentity_sdk::listener_remove_writes_before_the_data_when_absent(e,crate::word_as(item),crate::word_as(adjusted)));
}

// Typed from 00e46e80
pub fn clear_count_2(e: &mut Engine, this: Ptr) -> u32 {
    const COUNT: u32 = 5;
    const VALUE: u32 = 4;
    let this = this.addr();
    for word in 0..COUNT {
        e.mem.set_u32(this.wrapping_add(VALUE * word), 0);
    }
    this
}

// Typed from 00e47e50
pub fn hkp_linear_parametric_curve_transform_points(e: &mut Engine, this: Ptr, transform: Ptr) {
    const FIELD_24: u32 = 0x24;
    const FIELD_20: u32 = 0x20;
    const STEP: u32 = 0x10;
    let mut remaining = e.mem.i32(this.addr() + FIELD_24);
    let mut offset = 0u32;
    while remaining > 0 {
        let target = (e.mem.u32(this.addr() + FIELD_20)).wrapping_add(offset);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                crate::word_as(target),
                crate::word_as(transform),
                crate::word_as(target)
            )
        );
        offset = offset.wrapping_add(STEP);
        remaining -= 1;
    }
}

// Typed from 00e48270
pub fn hkp_default_world_memory_watch_dog_reduce_constraints_in_island(
    e: &mut Engine,
    _this: Ptr,
    island: Ptr,
    _unused_2: u32,
) {
    const FIELD_48: u32 = 0x48;
    const FIELD_18: u32 = 0x18;
    const FRAME_BYTES: u32 = 4;
    let entities = e.mem.u32(island.addr() + FIELD_48);
    let entity = e.mem.u32(entities);
    let world = e.mem.u32(island.addr() + FIELD_18);
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), island.addr());
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_1620,
            crate::havok::hkpworld_i::remove_entity(
                e,
                crate::word_as(world),
                crate::word_as(slot.addr()),
                crate::word_as(entity)
            )
        );
    });
}

// Typed from 00e4a6a0
pub fn hkx_scene_hkx_scene(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_6: u32 = 6;
    const SCENE_VTABLE: u32 = 0x010e_99d8;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const COUNT: u32 = 8;
    const FIELD_18: u32 = 0x18;
    const VALUE: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const RECORD: u32 = 0x8000_0000;
    const COUNT_2: u32 = 3;
    const COUNT_3: u32 = 4;
    const VALUE_2: u32 = 0x10;
    const VALUE_3: u32 = 4;
    const FIELD_80: u32 = 0x80;
    let base = this.addr();
    e.mem.set_u16(base + FIELD_6, 1);
    e.mem.set_u32(base, SCENE_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a60,
        crate::havok::methods::hk_string_ptr_hk_string_ptr(e, crate::word_as(base + FIELD_8))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a60,
        crate::havok::methods::hk_string_ptr_hk_string_ptr(e, crate::word_as(base + FIELD_C))
    );
    e.mem.set_f32(base + FIELD_10, 0.0f32);
    e.mem.set_u32(base + FIELD_14, 0);
    for array in 0..COUNT {
        let at = (base + FIELD_18) + VALUE * array;
        e.mem.set_u32(at, 0);
        e.mem.set_u32(at + FIELD_4, 0);
        e.mem.set_u32(at + FIELD_8, RECORD);
    }
    let identity = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_4b50,
        crate::havok::callbacks::hk_matrix3_get_identity(e)
    );
    for row in 0..COUNT_2 {
        for lane in 0..COUNT_3 {
            let word = e.mem.u32((identity + VALUE_2 * row) + VALUE_3 * lane);
            e.mem
                .set_u32(((base + FIELD_80) + VALUE_2 * row) + VALUE_3 * lane, word);
        }
    }
    this
}

// Typed from 00e4dd90
pub fn hk_kd_tree_cpu_broadphase_bundle_cast_collector_get_hit_fractions(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
) {
    const FIELD_C: u32 = 0xc;
    const COUNT: u32 = 4;
    const FIELD_C4: u32 = 0xc4;
    const VALUE: u32 = 0x60;
    const FIELD_10: u32 = 0x10;
    const VALUE_2: u32 = 4;
    if (e.mem.u32(this.addr() + FIELD_C)) == 0 {
        return;
    }
    for k in 0..COUNT {
        let context = e.mem.u32(this.addr() + FIELD_C);
        let hits = e.mem.u32(context + FIELD_C4);
        let fraction = engine_core::x87::x87_quiet_bits(e.mem.u32((hits + VALUE * k) + FIELD_10));
        e.mem.set_u32(out.addr() + VALUE_2 * k, fraction);
    }
}

// Typed from 00e4dde0
pub fn hkpcpukdtreeraycastjob_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const COLLECTOR_VTABLE: u32 = 0x010e_c614;
    const FIELD_C: u32 = 0xc;
    const FIELD_70: u32 = 0x70;
    const FIELD_74: u32 = 0x74;
    const FIELD_80: u32 = 0x80;
    const FIELD_84: u32 = 0x84;
    const FIELD_88: u32 = 0x88;
    const FIELD_8C: u32 = 0x8c;
    let this_addr = this.addr();
    e.mem.set_u32(this_addr, COLLECTOR_VTABLE);
    for offset in [
        FIELD_C, FIELD_70, FIELD_74, FIELD_80, FIELD_84, FIELD_88, FIELD_8C,
    ] {
        e.mem.set_u32(this_addr + offset, 0);
    }
    this
}

// Typed from 00e4e610
pub fn calc_dynamic_stats(
    e: &mut Engine,
    words: u32,
    float_words: u32,
    count: u32,
    float_count: u32,
    stats: u32,
) {
    const FIELD_28: u32 = 0x28;
    const STRIDE: u32 = 2;
    e.inline_helper()
        .call(0x00e4_e570, &args![words, count, stats]);
    e.mem.set_u32(stats + FIELD_28, 0);
    for i in 0..float_count {
        if e.mem.u16(float_words.wrapping_add(i.wrapping_mul(STRIDE))) == 0 {
            let zeros = e.mem.u32(stats + FIELD_28).wrapping_add(1);
            e.mem.set_u32(stats + FIELD_28, zeros);
        }
    }
}

// Typed from 00e52860
pub fn signedquaternion_initialize_count(e: &mut Engine, source: Ptr, out: Ptr) {
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    for lane in 0..COUNT {
        let bits = engine_core::x87::x87_quiet_bits(e.mem.u32(source.addr() + VALUE * lane));
        e.mem.set_u32(out.addr() + VALUE * lane, bits);
    }
}

// Typed from 00e52ef0
pub fn signedquaternion_initialize_count_2(e: &mut Engine, source: Ptr, out: Ptr) {
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    for lane in 0..COUNT {
        let bits = engine_core::x87::x87_quiet_bits(e.mem.u32(source.addr() + VALUE * lane));
        e.mem.set_u32(out.addr() + VALUE * lane, bits);
    }
}

// Typed from 00e53180
pub fn initialize_count_10(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    for index in 0..COUNT {
        let bits = e.mem.u32(source.addr().wrapping_add(VALUE * index));
        e.mem.set_u32(
            this.addr().wrapping_add(VALUE * index),
            engine_core::x87::x87_quiet_bits(bits),
        );
    }
    this
}

// Typed from 00e54b20
pub fn query_frame_bytes(e: &mut Engine, first: Ptr, second: Ptr) -> f32 {
    const FRAME_BYTES: u32 = 0x10;
    e.with_stack(FRAME_BYTES, |e, difference| {
        e.inline_helper()
            .call(0x00e5_32b0, &args![first, difference, second]);
        e.inline_helper()
            .call(0x00e5_4ae0, &engine_core::args![difference])
            .f32()
    })
}

// Typed from 00e54ba0
pub fn query_frame_bytes_2(e: &mut Engine, first: Ptr, second: Ptr) -> f32 {
    const FRAME_BYTES: u32 = 0x10;
    e.with_stack(FRAME_BYTES, |e, difference| {
        e.inline_helper()
            .call(0x00e5_32b0, &args![second, difference, first]);
        e.inline_helper()
            .call(0x00e5_4ae0, &engine_core::args![difference])
            .f32()
    })
}

// Typed from 00e5c460
pub fn update_insert_pointer(e: &mut Engine, this: Ptr, object: u32) {
    const FRAME_BYTES: u32 = 4;
    const STEP: u32 = 0x38;
    let this = this.addr();
    let allocator = component_heap_allocator(e);
    let object = e.with_stack(FRAME_BYTES, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, object);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00d1_0710,
            crate::dispatch::forward::hkpcontinuoussimulation_forward_array_insert_at(
                e,
                crate::word_as(this.wrapping_add(STEP)),
                crate::word_as(allocator),
                0u32,
                crate::word_as(slot)
            )
        );
        e.mem.u32(slot)
    });
    e.call(0x00c9_0510, &args![object]);
}

// Typed from 00e606c0
pub fn initialize_step(e: &mut Engine, this: Ptr, out: Ptr) {
    const STEP: u32 = 0x18;
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    let source = e.mem.u32(this.addr().wrapping_add(STEP));
    for lane in 0..COUNT {
        let word = e.mem.u32(source.wrapping_add(VALUE * lane));
        e.mem.set_u32(out.addr().wrapping_add(VALUE * lane), word);
    }
}

// Typed from 00e65040
pub fn hkp_mopp_k_dop_geometries_virtual_machine_push_k_dop(
    e: &mut Engine,
    this: Ptr,
    has_value: u8,
    value: u32,
) {
    const FIELD_40: u32 = 0x40;
    const FIELD_6D: u32 = 0x6d;
    const FIELD_68: u32 = 0x68;
    const FIELD_AC: u32 = 0xac;
    const FIELD_6C: u32 = 0x6c;
    const COUNT: u32 = 0x1a;
    const FIELD_44: u32 = 0x44;
    const VALUE: u32 = 4;
    const SAVED_K_DOP_SIZE: u32 = 0x70;
    let t = this.addr();
    let saved = e.mem.u32(t + FIELD_40);
    e.mem.set_u8(saved + FIELD_6D, has_value);
    if has_value != 0 {
        e.mem.set_u32(saved + FIELD_68, value);
    }
    let depth = e.mem.u8(t + FIELD_AC);
    e.mem.set_u8(saved + FIELD_6C, depth);
    for word in 0..COUNT {
        let bits = e.mem.u32((t + FIELD_44) + VALUE * word);
        e.mem.set_u32(saved + VALUE * word, bits);
    }
    e.mem
        .set_u32(t + FIELD_40, saved.wrapping_add(SAVED_K_DOP_SIZE));
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00df_e5e0, construct_15() -> u32),
        entry!(0x00df_e9b0, construct_16() -> u32),
        entry!(0x00df_ef90, construct_17() -> u32),
        entry!(0x00df_f130, construct_18() -> u32),
        entry!(0x00df_f220, construct_19() -> u32),
        entry!(0x00df_f2b0, construct_20() -> u32),
        entry!(0x00df_f380, construct_21() -> u32),
        entry!(0x00df_f9f0, construct_22() -> u32),
        entry!(0x00df_fc20, construct_23() -> u32),
        entry!(0x00df_fca0, destroy_convex_piece_stream_data(Ptr)),
        entry!(0x00e0_01f0, construct_24() -> u32),
        entry!(0x00e0_0290, construct_25() -> u32),
        entry!(
            0x00e0_0dd0,
            hkpconvexverticesconnectivityclass_destruct(Ptr)
        ),
        entry!(0x00e0_1490, construct_26() -> u32),
        entry!(0x00e0_1710, construct_27() -> u32),
        entry!(0x00e0_1830, construct_28() -> u32),
        entry!(0x00e0_1900, hkx_sparsely_animated_string_destructor(Ptr)),
        entry!(0x00e0_1b30, hkx_skin_binding_destructor(Ptr)),
        entry!(0x00e0_1c60, construct_29() -> u32),
        entry!(0x00e0_1d10, construct_30() -> u32),
        entry!(0x00e0_1eb0, construct_31() -> u32),
        entry!(0x00e0_2180, construct_32() -> u32),
        entry!(0x00e0_21d0, hkx_material_shader_destructor(Ptr)),
        entry!(0x00e0_22a0, construct_33() -> u32),
        entry!(0x00e0_3300, write_ulong_array(Ptr, i32, Ptr, i32)),
        entry!(0x00e0_4920, copy_object(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00e0_4f80, hk_object_resource_destructor(Ptr)),
        entry!(0x00e0_5030, hk_object_resource_get_contents_pointer(Ptr, u32, u32) -> u32),
        entry!(0x00e0_5de0, initialize_count_9(Ptr)),
        entry!(
            0x00e0_6bc0,
            hkpmoppdefaultassembler_invoke_offset(Ptr, u32, i32)
        ),
        entry!(
            0x00e0_6d70,
            hkp_mopp_default_assembler_check_and_add_properties(Ptr, u32)
        ),
        entry!(0x00e0_6ed0, hkp_mopp_default_assembler_add_jump(Ptr, i32)),
        entry!(0x00e0_9ba0, hkp_mopp_default_splitter_constructor(Ptr) -> Ptr),
        entry!(0x00e0_9f80, hkpmoppdefaultsplitter_initialize(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00e0_a020, hkpmoppdefaultsplitter_initialize_offset(Ptr) -> Ptr),
        entry!(0x00e0_c150, save_to_tga(u32, u32, u32, u32) -> bool),
        entry!(
            0x00e0_d980,
            hk_monitor_stream_color_table_add_color(Ptr, u32, u32)
        ),
        entry!(0x00e1_1ba0, hkgpmesh_update_in_order(Ptr, Ptr)),
        entry!(0x00e1_20e0, hkgpmesh_install_table_and_call(Ptr, Ptr, f32, u8) -> u8),
        entry!(0x00e1_9cf0, hkgpmesh_update_frame_bytes(Ptr, u32, u32, u32) -> u32),
        entry!(0x00e1_d900, mesh_append_from_convex_hull(Ptr, Ptr)),
        entry!(0x00e2_2ec0, hkgpmesh_initialize_count(Ptr, Ptr) -> Ptr),
        entry!(0x00e2_2f20, hkgpmesh_initialize_count_2(Ptr, Ptr) -> Ptr),
        entry!(0x00e2_3080, hkgpmesh_initialize_count_3(Ptr, Ptr) -> Ptr),
        entry!(0x00e2_37b0, hkgp_mesh_internals_simple_collector_add_leaf(Ptr, Ptr) -> f32),
        entry!(0x00e2_f910, hkawaveletcompressedanimation_get_slot(u32, u32, u32, u32) -> u32),
        entry!(
            0x00e2_f950,
            hka_wavelet_compressed_animation_sample_individual_float_tracks(
                Ptr, u32, u32, u32, u32
            )
        ),
        entry!(0x00e2_fb30, hka_wavelet_compressed_animation_get_max_size_of_combined_data_chunks(Ptr) -> u32),
        entry!(0x00e3_0f40, hkasplinecompressedanimationctor_get_stride(u8, u8) -> u32),
        entry!(
            0x00e3_3350,
            hka_spline_compressed_animation_get_data_chunks(Ptr, u32, f32, u32, u32)
        ),
        entry!(
            0x00e3_3f10,
            hkasplinecompressedanimation_update_static_or_animated(
                Ptr, f32, u32, u32, u32, u32, u32
            )
        ),
        entry!(
            0x00e3_4a90,
            sample_individual_float_tracks(Ptr, u32, u32, u32, Ptr)
        ),
        entry!(0x00e3_4bb0, delta_animation_block_range(Ptr, u32, u32, Ptr)),
        entry!(
            0x00e3_4d30,
            sample_individual_transform_tracks(Ptr, u32, u32, u32, Ptr)
        ),
        entry!(0x00e3_61b0, collide_wheels(Ptr, u32, Ptr, u32)),
        entry!(0x00e3_6360, get_total_num_commands(Ptr) -> i32),
        entry!(0x00e3_6870, add_to_world(Ptr, Ptr)),
        entry!(0x00e3_68a0, remove_from_world(Ptr)),
        entry!(0x00e3_68d0, set_collision_filter_info(Ptr, u32)),
        entry!(
            0x00e3_6fa0,
            hkpvehicleinstance_initialize_offset(Ptr, f32, u32)
        ),
        entry!(
            0x00e3_7020,
            hkpvehicleinstance_initialize_offset_2(Ptr, f32, u32, u32)
        ),
        entry!(0x00e3_7910, hkp_vehicle_instance_remove_from_world(Ptr)),
        entry!(0x00e3_8080, hkpvehicleinstance_update_offset(Ptr, u32, u32)),
        entry!(0x00e3_8bf0, hkp_vehicle_instance_destructor(Ptr)),
        entry!(0x00e3_9210, hkp_vehicle_instance_clone(Ptr, u32, u32) -> Ptr),
        entry!(0x00e3_9e50, clear_count(Ptr) -> Ptr),
        entry!(0x00e3_b630, update_2(Ptr, u32)),
        entry!(0x00e3_dae0, hkp_shape_collection_construct(Ptr, f32) -> Ptr),
        entry!(0x00e3_e220, hkxvertexbuffer_clear_offset(Ptr)),
        entry!(0x00e3_eaa0, hkx_attribute_holder_destructor(Ptr)),
        entry!(0x00e3_f370, hkxenvironment_update_string_ptr_destruct(Ptr)),
        entry!(0x00e3_f820, hkx_environment_destructor(Ptr)),
        entry!(0x00e3_f950, get_num_data_chunks(Ptr, u32, u32) -> u32),
        entry!(
            0x00e4_1e70,
            hkp_vehicle_ray_cast_wheel_collide_update_before_collision_detection(Ptr, u32)
        ),
        entry!(0x00e4_2650, set_step(Ptr, u32)),
        entry!(0x00e4_2680, set_step_2(Ptr)),
        entry!(0x00e4_3a60, hkp_vehicle_driver_input_analog_status_clone(Ptr) -> Ptr),
        entry!(
            0x00e4_4cc0,
            hkpprojectilegun_invoke_world_remove_entity(Ptr)
        ),
        entry!(0x00e4_5040, hkp_projectile_gun_destructor(Ptr)),
        entry!(0x00e4_5530, construct_34(Ptr) -> u32),
        entry!(0x00e4_55f0, get_step(Ptr, u32, u32, u32) -> u32),
        entry!(0x00e4_6880, invoke_release_item(Ptr, u32)),
        entry!(0x00e4_6e80, clear_count_2(Ptr) -> u32),
        entry!(
            0x00e4_7e50,
            hkp_linear_parametric_curve_transform_points(Ptr, Ptr)
        ),
        entry!(
            0x00e4_8270,
            hkp_default_world_memory_watch_dog_reduce_constraints_in_island(Ptr, Ptr, u32)
        ),
        entry!(0x00e4_a6a0, hkx_scene_hkx_scene(Ptr) -> Ptr),
        entry!(
            0x00e4_dd90,
            hk_kd_tree_cpu_broadphase_bundle_cast_collector_get_hit_fractions(Ptr, Ptr)
        ),
        entry!(0x00e4_dde0, hkpcpukdtreeraycastjob_construct(Ptr) -> Ptr),
        entry!(0x00e4_e610, calc_dynamic_stats(u32, u32, u32, u32, u32)),
        entry!(0x00e5_2860, signedquaternion_initialize_count(Ptr, Ptr)),
        entry!(0x00e5_2ef0, signedquaternion_initialize_count_2(Ptr, Ptr)),
        entry!(0x00e5_3180, initialize_count_10(Ptr, Ptr) -> Ptr),
        entry!(0x00e5_4b20, query_frame_bytes(Ptr, Ptr) -> f32),
        entry!(0x00e5_4ba0, query_frame_bytes_2(Ptr, Ptr) -> f32),
        entry!(0x00e5_c460, update_insert_pointer(Ptr, u32)),
        entry!(0x00e6_06c0, initialize_step(Ptr, Ptr)),
        entry!(
            0x00e6_5040,
            hkp_mopp_k_dop_geometries_virtual_machine_push_k_dop(Ptr, u8, u32)
        ),
    ]
}
