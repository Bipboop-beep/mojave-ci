use engine_core::{args, entry, AbiFn, Engine, Ptr};

use super::components::{
    component_allocator, component_clear_array_2, component_element_address, component_read,
    component_release_object, component_router_allocator_2,
};

fn component_allocate_object_2(e: &mut Engine, size: u32) -> u32 {
    const SLOT: u32 = 4;
    const FIELD_4: u32 = 4;
    let allocator = component_allocator(e);
    let object = e.vcall(allocator, SLOT, &args![size]).u32();
    e.mem.set_u16(
        object + FIELD_4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    object
}

fn component_push_back(e: &mut Engine, array: u32, value: u32) {
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 4;
    const VALUE: u32 = 4;
    const FIELD_1: u32 = 1;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = e.mem.u32(array + FIELD_8) & MASK;
    if e.mem.u32(array + FIELD_4) == capacity {
        let allocator = e.mem.u32(router + FIELD_10);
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
    e.mem.set_u32(data + (VALUE * size), value);
    e.mem.set_u32(array + FIELD_4, size + FIELD_1);
}

// Typed from 00d66080
pub fn hkp_world_viewer_base_destruct_2(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0x34;
    const VTABLE_VIEWER: u32 = 0x010d_1b04;
    const STEP_2: u32 = 8;
    const VTABLE_PROCESS: u32 = 0x010d_1ae4;
    const STEP_3: u32 = 0x20;
    const VTABLE_FILTER: u32 = 0x010d_1ad4;
    const STEP_4: u32 = 0x28;
    const VTABLE_ENTITY_LISTENER: u32 = 0x010d_1ab8;
    const STEP_5: u32 = 0x2c;
    const VTABLE_POST_SIMULATION_LISTENER: u32 = 0x010d_1aa8;
    const FIELD_54: u32 = 0x54;
    const FIELD_48: u32 = 0x48;
    const FIELD_3C: u32 = 0x3c;
    const STEP_6: u32 = 0x10;
    const STEP_7: u32 = 0x38;
    const STEP_8: u32 = 0x30;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 4;
    const SLOT: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    const POST_SIMULATION_LISTENER_BASE_VTABLE: u32 = 0x010c_cf7c;
    const ENTITY_LISTENER_BASE_VTABLE: u32 = 0x0102_f13c;
    let at = this.addr();
    let mut index = e.mem.u32(at.wrapping_add(STEP)).wrapping_sub(1);
    e.mem.set_u32(at, VTABLE_VIEWER);
    e.mem.set_u32(at.wrapping_add(STEP_2), VTABLE_PROCESS);
    e.mem.set_u32(at.wrapping_add(STEP_3), VTABLE_FILTER);
    e.mem
        .set_u32(at.wrapping_add(STEP_4), VTABLE_ENTITY_LISTENER);
    e.mem
        .set_u32(at.wrapping_add(STEP_5), VTABLE_POST_SIMULATION_LISTENER);
    while (i32::from_ne_bytes(index.to_ne_bytes())) >= 0 {
        e.inline_helper().call(
            0x00d6_5fc0,
            &args![this, i32::from_ne_bytes(index.to_ne_bytes())],
        );
        index = index.wrapping_sub(1);
    }
    for map in [FIELD_54, FIELD_48, FIELD_3C] {
        let map = at.wrapping_add(map);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router.wrapping_add(STEP_6));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_1a90,
            crate::havok::operations::hk_map_base_u32_clear_and_deallocate(
                e,
                crate::word_as(map),
                crate::word_as(allocator)
            )
        );
        engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words map);
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router.wrapping_add(STEP_6));
    let capacity = e.mem.u32(at.wrapping_add(STEP_7));
    e.mem.set_u32(at.wrapping_add(STEP), 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(at.wrapping_add(STEP_8));
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(STRIDE);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(at.wrapping_add(STEP_8), 0);
    e.mem.set_u32(at.wrapping_add(STEP_7), RECORD);
    e.mem.set_u32(
        at.wrapping_add(STEP_5),
        POST_SIMULATION_LISTENER_BASE_VTABLE,
    );
    e.mem
        .set_u32(at.wrapping_add(STEP_4), ENTITY_LISTENER_BASE_VTABLE);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_cc60, crate::havok::methods::hkpworldviewerbase_destruct(e, crate::word_as(this)); registers this).u32()
}

// Typed from 00d68a70
pub fn hkpconvexradiusviewer_get_offset(e: &mut Engine, this: Ptr, key: u32) -> i32 {
    const FIELD_34: u32 = 0x34;
    const FIELD_30: u32 = 0x30;
    const STRIDE: u32 = 4;
    let this = this.addr();
    let size = e.mem.i32(this + FIELD_34);
    let data = e.mem.u32(this + FIELD_30);
    for index in 0..size.max(0) {
        let entry = e
            .mem
            .u32(data + u32::from_ne_bytes(index.to_ne_bytes()) * STRIDE);
        if e.mem.u32(entry) == key {
            return index;
        }
    }
    -1
}

// Typed from 00d690d0
pub fn hkp_convex_radius_viewer_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_34: u32 = 0x34;
    const RECORD: u32 = 0x010d_20f8;
    const FIELD_8: u32 = 8;
    const RECORD_2: u32 = 0x010d_20d8;
    const FIELD_20: u32 = 0x20;
    const RECORD_3: u32 = 0x010d_20c8;
    const FIELD_28: u32 = 0x28;
    const RECORD_4: u32 = 0x010d_20ac;
    const FIELD_2C: u32 = 0x2c;
    const RECORD_5: u32 = 0x010d_209c;
    const FIELD_38: u32 = 0x38;
    const FIELD_30: u32 = 0x30;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 4;
    const SLOT: u32 = 0x10;
    const RECORD_6: u32 = 0x8000_0000;
    const RECORD_7: u32 = 0x010c_cf7c;
    const RECORD_8: u32 = 0x0102_f13c;
    let this = this.addr();
    let mut index = i32::from_ne_bytes(e.mem.u32(this + FIELD_34).wrapping_sub(1).to_ne_bytes());
    e.mem.set_u32(this, RECORD);
    e.mem.set_u32(this + FIELD_8, RECORD_2);
    e.mem.set_u32(this + FIELD_20, RECORD_3);
    e.mem.set_u32(this + FIELD_28, RECORD_4);
    e.mem.set_u32(this + FIELD_2C, RECORD_5);
    while index >= 0 {
        e.inline_helper().call(
            0x00d6_9010,
            &args![
                Ptr::<()>::new(this),
                u32::from_ne_bytes(index.to_ne_bytes())
            ],
        );
        index = index.wrapping_sub(1);
    }
    let allocator = component_allocator(e);
    let capacity = e.mem.u32(this + FIELD_38);
    e.mem.set_u32(this + FIELD_34, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(this + FIELD_30);
        let bytes = (capacity & MASK).wrapping_mul(STRIDE);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(this + FIELD_30, 0);
    e.mem.set_u32(this + FIELD_38, RECORD_6);
    e.mem.set_u32(this + FIELD_2C, RECORD_7);
    e.mem.set_u32(this + FIELD_28, RECORD_8);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_cc60,
        crate::havok::methods::hkpworldviewerbase_destruct(e, crate::word_as(this))
    );
}

// Typed from 00d69a40
pub fn construct_ragdoll_drawer(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_D0: u32 = 0xd0;
    const FIELD_160: u32 = 0x160;
    const FIELD_1F0: u32 = 0x1f0;
    const FIELD_280: u32 = 0x280;
    let at = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00de_4470,
        crate::havok::methods::hkp_constraint_viewer_construct(e, crate::word_as(this))
    );
    for offset in [FIELD_D0, FIELD_160, FIELD_1F0] {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00de_5450, crate::havok::display_construction_helpers::support_101_the_default_constructor_zeroes_the_parameters_group_244_sdk::the_default_constructor_zeroes_the_parameters(e,crate::word_as(at + offset)));
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00de_4ff0, crate::havok::command_and_memory_ops::hkdisplayplane_vector::builds_the_header_and_zeroes_the_vectors(e,crate::word_as(at + FIELD_280)));
    this
}

// Typed from 00d69a80
pub fn destruct_ragdoll_drawer(e: &mut Engine, this: Ptr) {
    const FIELD_280: u32 = 0x280;
    const FIELD_1F0: u32 = 0x1f0;
    const FIELD_160: u32 = 0x160;
    const FIELD_D0: u32 = 0xd0;
    for offset in [FIELD_280, FIELD_1F0, FIELD_160, FIELD_D0] {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00da_2560,
            crate::havok::methods::hk_display_geometry_destructor(
                e,
                crate::word_as(this.addr() + offset)
            )
        );
    }
}

// Typed from 00d6ae50
pub fn construct_3(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x40;
    const FIELD_24: u32 = 0x24;
    const RECORD: u32 = 0x010c_c040;
    const FIELD_20: u32 = 0x20;
    const FIELD_26: u32 = 0x26;
    const VALUE: u16 = 0x8000;
    const FIELD_28: u32 = 0x28;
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
        e.mem.u32(base)
    })
}

// Typed from 00d73400
pub fn clear_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    for offset in [FIELD_0, FIELD_4, FIELD_8, FIELD_C] {
        e.mem.set_u32(this.addr().wrapping_add(offset), 0);
    }
    0
}

// Typed from 00d73410
pub fn clear(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    for offset in [FIELD_0, FIELD_4, FIELD_8, FIELD_C] {
        e.mem.set_u32(this.addr().wrapping_add(offset), 0);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d7_3400,
        crate::havok::data_containers::clear_offset(e, crate::word_as(this)); inline);
    this
}

// Typed from 00d74e50
pub fn hkgpconvexhull_initialize_implementation(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const IMPLEMENTATION: u32 = 8;
    const COUNT: u32 = 4;
    const FIELD_E0: u32 = 0xe0;
    const VALUE: u32 = 4;
    let implementation = (Ptr::<()>::new(e.mem.u32(this.byte_add(IMPLEMENTATION).addr()))).addr();
    for word in 0..COUNT {
        let value = e.mem.u32((implementation + FIELD_E0) + VALUE * word);
        e.mem.set_u32(out.addr() + VALUE * word, value);
    }
    out
}

// Typed from 00d76990
pub fn hkgp_convex_hull_build_indices(
    e: &mut Engine,
    this: Ptr,
    tolerance: f32,
    clear_indices: u8,
) {
    const IMPLEMENTATION: u32 = 8;
    const INDICES_VALID: u32 = 0x1b5;
    const INDEX_ARGUMENT: u32 = 4;
    if clear_indices != 0 {
        let implementation = Ptr::<()>::new(e.mem.u32(this.byte_add(IMPLEMENTATION).addr()));
        e.mem.set_u8(
            implementation.byte_add(INDICES_VALID).addr(),
            u8::from(false),
        );
    }
    let implementation = Ptr::<()>::new(e.mem.u32(this.byte_add(IMPLEMENTATION).addr()));
    e.mem.set_f32(
        implementation.byte_add(INDEX_ARGUMENT).addr(),
        engine_core::x87::x87_quiet(tolerance),
    );
    let implementation = Ptr::<()>::new(e.mem.u32(this.byte_add(IMPLEMENTATION).addr()));
    e.inline_helper().call(0x00d7_d2a0, &args![implementation]);
}

// Typed from 00d771c0
pub fn hkgp_convex_hull_build(
    e: &mut Engine,
    this: Ptr,
    points: Ptr,
    count: i32,
    vector: Ptr,
) -> i32 {
    const IMPLEMENTATION: u32 = 8;
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    let implementation = Ptr::<()>::new(e.mem.u32(this.byte_add(IMPLEMENTATION).addr()));
    for word in 0..COUNT {
        let value = e.mem.u32(vector.addr() + VALUE * word);
        e.mem.set_u32(implementation.addr() + VALUE * word, value);
    }
    let implementation = Ptr::<()>::new(e.mem.u32(this.byte_add(IMPLEMENTATION).addr()));
    e.inline_helper()
        .call(
            0x00d8_1510,
            &args![implementation, points, count, 0u32, 0u32],
        )
        .i32()
}

// Typed from 00d79060
pub fn hkgpconvexhull_initialize(e: &mut Engine, mode: u32, first: Ptr, second: Ptr) -> Ptr {
    const FRAME_BYTES: u32 = 8;
    const FIELD_4: u32 = 4;
    const ARGUMENT_3: i32 = 2;
    e.with_stack(FRAME_BYTES, |e, hulls| {
        e.mem.set_u32(hulls.addr(), first.addr());
        e.mem.set_u32(hulls.addr() + FIELD_4, second.addr());
        e.inline_helper()
            .call(0x00d7_8ea0, &args![mode, hulls, ARGUMENT_3])
            .ptr::<()>()
    })
}

// Typed from 00d862a0
pub fn hkp_spring_damper_constraint_motor_clone(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x1c;
    const BASE_VTABLE: u32 = 0x010c_b76c;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x1c;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const MOTOR_VTABLE: u32 = 0x010c_b780;
    const FIELD_C: u32 = 0xc;
    const SPRING_DAMPER_MOTOR_VTABLE: u32 = 0x010d_3838;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    let from = this.addr();
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let copy = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u32(copy, BASE_VTABLE);
    e.mem.set_u16(copy + FIELD_4, VALUE);
    e.mem.set_u16(copy + FIELD_6, 1);
    let flag = e.mem.u8(from + FIELD_8);
    e.mem.set_u32(copy, MOTOR_VTABLE);
    e.mem.set_u8(copy + FIELD_8, flag);
    let first = engine_core::x87::x87_quiet_bits(e.mem.u32(from + FIELD_C));
    e.mem.set_u32(copy + FIELD_C, first);
    let second = engine_core::x87::x87_quiet_bits(e.mem.u32(from + FIELD_10));
    e.mem.set_u32(copy, SPRING_DAMPER_MOTOR_VTABLE);
    e.mem.set_u32(copy + FIELD_10, second);
    for offset in [FIELD_14, FIELD_18] {
        let bits = engine_core::x87::x87_quiet_bits(e.mem.u32(from + offset));
        e.mem.set_u32(copy + offset, bits);
    }
    Ptr::<()>::new(copy)
}

// Typed from 00d87600
pub fn hkstringmap_query_frame_bytes(e: &mut Engine, this: Ptr, key: Ptr, value: u32) -> u32 {
    const FRAME_BYTES: u32 = 4;
    let index = e.inline_helper().call(0x00d8_7580, &args![this, key]).i32();
    let valid = e.with_stack(FRAME_BYTES, |e, out| {
        let out = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_74b0,
            crate::havok::methods::hk_cached_hash_map_is_valid(
                e,
                crate::word_as(this),
                crate::word_as(out),
                crate::word_as(index)
            )
        ))
        .ptr::<()>();
        e.mem.u8(out.addr()) != 0
    });
    if valid {
        return engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_7440,
            crate::havok::components::hk_cached_hash_map_get_value(
                e,
                crate::word_as(this),
                crate::word_as(index)
            )
        );
    }
    e.inline_helper()
        .call(0x00d8_74d0, &args![this, key, value]);
    value
}

// Typed from 00d87650
pub fn hkstringmap_update_frame_bytes(e: &mut Engine, this: Ptr, key: Ptr, out: Ptr) -> u32 {
    const FRAME_BYTES: u32 = 4;
    let index = e.inline_helper().call(0x00d8_7580, &args![this, key]).i32();
    let valid = e.with_stack(FRAME_BYTES, |e, flag| {
        let flag = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_74b0,
            crate::havok::methods::hk_cached_hash_map_is_valid(
                e,
                crate::word_as(this),
                crate::word_as(flag),
                crate::word_as(index)
            )
        ))
        .ptr::<()>();
        e.mem.u8(flag.addr()) != 0
    });
    if valid {
        let value = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_7440,
            crate::havok::components::hk_cached_hash_map_get_value(
                e,
                crate::word_as(this),
                crate::word_as(index)
            )
        );
        e.mem.set_u32(out.addr(), value);
        return 0;
    }
    1
}

// Typed from 00d87800
pub fn hk_cached_hash_map_get_with_default(
    e: &mut Engine,
    this: Ptr,
    key: Ptr,
    default: u32,
) -> u32 {
    const FRAME_BYTES: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), default);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_7650,
            crate::havok::data_containers::hkstringmap_update_frame_bytes(
                e,
                crate::word_as(this),
                crate::word_as(key),
                crate::word_as(slot)
            ); inline);
        e.mem.u32(slot.addr())
    })
}

// Typed from 00d87820
pub fn hk_cached_hash_map_remove(e: &mut Engine, this: Ptr, key: Ptr) -> u32 {
    const FRAME_BYTES: u32 = 4;
    let index = e.inline_helper().call(0x00d8_7580, &args![this, key]).i32();
    let valid = e.with_stack(FRAME_BYTES, |e, flag| {
        let flag = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_74b0,
            crate::havok::methods::hk_cached_hash_map_is_valid(
                e,
                crate::word_as(this),
                crate::word_as(flag),
                crate::word_as(index)
            )
        ))
        .ptr::<()>();
        e.mem.u8(flag.addr()) != 0
    });
    if valid {
        e.inline_helper().call(
            0x00d8_76a0,
            &args![this, u32::from_ne_bytes(index.to_ne_bytes())],
        );
        return 0;
    }
    1
}

// Typed from 00d923b0
pub fn hkp_collision_dispatcher_update_register_agent3(e: &mut Engine, dispatcher: u32) -> u32 {
    const FRAME_BYTES: u32 = 0x40;
    const FIELD_31: u32 = 0x31;
    const FIELD_32: u32 = 0x32;
    const FIELD_28: u32 = 0x28;
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const VALUE: u32 = 0x00d9_22c0;
    const FIELD_14: u32 = 0x14;
    const VALUE_2: u32 = 0x00d9_22e0;
    const FIELD_C: u32 = 0xc;
    const VALUE_3: u32 = 0x00d9_22a0;
    const VALUE_4: u32 = 0x00d9_2300;
    const FIELD_2C: u32 = 0x2c;
    const VALUE_5: u32 = 0x00d9_2380;
    const FIELD_4: u32 = 4;
    const VALUE_6: u32 = 0x00d9_21e0;
    const FIELD_18: u32 = 0x18;
    const VALUE_7: u32 = 0x00d9_2200;
    const FIELD_1C: u32 = 0x1c;
    const VALUE_8: u32 = 0x00d9_2230;
    const FIELD_20: u32 = 0x20;
    const VALUE_9: u32 = 0x00d9_2250;
    const FIELD_24: u32 = 0x24;
    const VALUE_10: u32 = 0x00d9_2270;
    const FIELD_30: u32 = 0x30;
    e.with_stack(FRAME_BYTES, |e, table| {
        let table = table.addr();
        e.mem.set_u8(table + FIELD_31, 0);
        e.mem.set_u8(table + FIELD_32, 0);
        e.mem.set_u32(table + FIELD_28, 0);
        e.mem.set_u32(table + FIELD_8, 0);
        e.mem.set_u32(table + FIELD_10, VALUE);
        e.mem.set_u32(table + FIELD_14, VALUE_2);
        e.mem.set_u32(table + FIELD_C, VALUE_3);
        e.mem.set_u32(table, VALUE_4);
        e.mem.set_u32(table + FIELD_2C, VALUE_5);
        e.mem.set_u32(table + FIELD_4, VALUE_6);
        e.mem.set_u32(table + FIELD_18, VALUE_7);
        e.mem.set_u32(table + FIELD_1C, VALUE_8);
        e.mem.set_u32(table + FIELD_20, VALUE_9);
        e.mem.set_u32(table + FIELD_24, VALUE_10);
        e.mem.set_u8(table + FIELD_30, 1);
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_bd60,
            crate::havok::collision_manifolds::register_symmetric_agent(
                e,
                crate::word_as(dispatcher),
                crate::word_as(table),
                crate::word_as(u32::MAX),
                crate::word_as(u32::MAX)
            )
        ))
        .u32()
    })
}

// Typed from 00d942f0
pub fn hk_cpu_split_simulation_island_job_update_island_call(
    e: &mut Engine,
    island: u32,
    argument: u32,
) {
    const STEP: u32 = 0x25;
    const MASK: u8 = 0xfc;
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x8000_0000;
    const STEP_2: u32 = 0x18;
    let flags = e.mem.u8(island.wrapping_add(STEP));
    e.mem.set_u8(island.wrapping_add(STEP), flags & MASK);
    e.with_stack(FRAME_BYTES, |e, array| {
        let array = array.addr();
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + FIELD_4, 0);
        e.mem.set_u32(array + FIELD_8, RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_7120,
            crate::havok::callbacks::hkpsimulationisland_empty_callback(e, crate::word_as(island))
        );
        let world = e.mem.u32(island.wrapping_add(STEP_2));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_6060,
            crate::havok::island_partition::split::split_simulation_island(
                e,
                crate::word_as(island),
                crate::word_as(world),
                crate::word_as(argument),
                crate::word_as(array)
            )
        );
    });
}

// Typed from 00d976d0
pub fn hk_kd_tree_cinfo_hk_kd_tree_cinfo(e: &mut Engine, this: Ptr) -> Ptr {
    const LARGEST_FLOAT: u32 = 0x0104_da48;
    const FIELD_4: u32 = 4;
    const VALUE: u8 = 2;
    const FIELD_5: u32 = 5;
    const COUNT: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const VALUE_2: u32 = 4;
    const LOWEST_FLOAT: u32 = 0x0104_e148;
    const FIELD_20: u32 = 0x20;
    let at = this.addr();
    let largest = e.mem.u32(LARGEST_FLOAT);
    e.mem.set_u32(at, u32::MAX);
    e.mem.set_u8(at + FIELD_4, VALUE);
    e.mem.set_u8(at + FIELD_5, 1);
    for lane in 0..COUNT {
        e.mem.set_u32((at + FIELD_10) + VALUE_2 * lane, largest);
    }
    let lowest = e.mem.u32(LOWEST_FLOAT);
    for lane in 0..COUNT {
        e.mem.set_u32((at + FIELD_20) + VALUE_2 * lane, lowest);
    }
    this
}

// Typed from 00d97a10
pub fn hk_kd_tree_collidable_ray_bundle_caster_get_hit_fractions(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
) {
    const FIELD_10: u32 = 0x10;
    const COUNT: u32 = 4;
    const HIT_FRACTION: u32 = 0x10;
    const VALUE: u32 = 0x60;
    const VALUE_2: u32 = 4;
    let hits = e.mem.u32(this.addr() + FIELD_10);
    for lane in 0..COUNT {
        let fraction = engine_core::x87::x87_quiet(e.mem.f32((hits + HIT_FRACTION) + VALUE * lane));
        e.mem.set_f32(out.addr() + VALUE_2 * lane, fraction);
    }
}

// Typed from 00d98300
pub fn hkpkdtreecollidableraycaster_initialize_one_f32(e: &mut Engine, this: Ptr) {
    const ONE_F32: u32 = 0x0101_2068;
    const COUNT: u32 = 4;
    const VALUE: u32 = 0x50;
    const HIT_FRACTION: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_20: u32 = 0x20;
    const FIELD_40: u32 = 0x40;
    let one = e.mem.f32(ONE_F32);
    for hit in 0..COUNT {
        let record = this.addr() + VALUE * hit;
        e.mem.set_f32(record + HIT_FRACTION, one);
        e.mem.set_u32(record + FIELD_14, u32::MAX);
        e.mem.set_u32(record + FIELD_20, u32::MAX);
        e.mem.set_u32(record + FIELD_40, 0);
    }
}

// Typed from 00d98390
pub fn output_array_init_initialize_count(e: &mut Engine, this: Ptr) -> Ptr {
    const COUNT: u32 = 4;
    const VALUE: u32 = 0x50;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_40: u32 = 0x40;
    const FIELD_20: u32 = 0x20;
    let array = this.addr();
    for block in 0..COUNT {
        let base = array.wrapping_add(VALUE * block);
        e.mem.set_f32(base + FIELD_10, 1.0f32);
        e.mem.set_u32(base + FIELD_14, u32::MAX);
        e.mem.set_u32(base + FIELD_40, 0);
        e.mem.set_u32(base + FIELD_20, u32::MAX);
    }
    this
}

// Typed from 00d9a040
pub fn construct_4(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    const VTABLE_FIRST_BASE: u32 = 0x010c_cfac;
    const FIELD_1C: u32 = 0x1c;
    const VTABLE_FIRST: u32 = 0x010d_4094;
    const VTABLE_SECOND: u32 = 0x010d_4088;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    let this = this.addr();
    e.mem.set_u32(this + FIELD_4, VTABLE_FIRST_BASE);
    e.mem.set_f32(this + FIELD_1C, 1.0f32);
    e.mem.set_u32(this, VTABLE_FIRST);
    e.mem.set_u32(this + FIELD_4, VTABLE_SECOND);
    for offset in [FIELD_8, FIELD_C, FIELD_10, FIELD_14, FIELD_18] {
        e.mem.set_u32(this + offset, 0);
    }
    Ptr::<()>::new(this)
}

// Typed from 00d9c7d0
pub fn hkaabbtree_update_offset(e: &mut Engine, this: Ptr, index: u32) {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_10: u32 = 0x10;
    const LEAF_NARROW: u16 = 0x8000;
    const FRAME_BYTES: u32 = 4;
    const FIELD_14: u32 = 0x14;
    const NONE_NARROW: u16 = 0x7fff;
    const FIELD_18: u32 = 0x18;
    let me = this.addr();
    let manager = Ptr::<()>::new(me + FIELD_1C);
    let root = e.mem.u32(me + FIELD_10);
    if (e.mem.u16(root + FIELD_10) & LEAF_NARROW) == 0 {
        let joint = e.with_stack(FRAME_BYTES, |e, slot| {
            e.inline_helper()
                .call(0x00d9_bb50, &args![this, index, slot]);
            e.mem.u16(slot.addr())
        });
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_c2d0, crate::havok::operations::hkaabbtree_invoke(e, crate::word_as(manager), crate::word_as(joint)); words manager, joint);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_c2d0, crate::havok::operations::hkaabbtree_invoke(e, crate::word_as(manager), crate::word_as(u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]]))); words manager, u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]]));
    } else {
        e.mem.set_u16(me + FIELD_14, NONE_NARROW);
        e.mem.set_u32(me + FIELD_10, 0);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_c2d0, crate::havok::operations::hkaabbtree_invoke(e, crate::word_as(manager), crate::word_as(u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]]))); words manager, u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]]));
    }
    let count = e.mem.u32(me + FIELD_18);
    e.mem.set_u32(me + FIELD_18, count.wrapping_sub(1));
}

// Typed from 00d9e860
pub fn hkp_end_of_step_callback_util_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x010c_cf7c;
    const RECORD_2: u32 = 0x010d_40e0;
    const RECORD_3: u32 = 0x010d_40d0;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_20: u32 = 0x20;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_4: u32 = 4;
    const RECORD_4: u32 = 0x8000_0000;
    let this = this.addr();
    e.mem.set_u16(this + FIELD_6, 1);
    e.mem.set_u32(this + FIELD_8, RECORD);
    e.mem.set_u32(this, RECORD_2);
    e.mem.set_u32(this + FIELD_8, RECORD_3);
    e.mem.set_u32(this + FIELD_C, 0);
    e.mem.set_u8(this + FIELD_10, 0);
    for array in [FIELD_14, FIELD_20, FIELD_2C] {
        e.mem.set_u32(this + array, 0);
        e.mem.set_u32((this + array) + FIELD_4, 0);
        e.mem.set_u32((this + array) + FIELD_8, RECORD_4);
    }
    Ptr::<()>::new(this)
}

// Typed from 00d9ec10
pub fn initialize_offset(e: &mut Engine, this: Ptr, other: Ptr) {
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    for offset in [FIELD_0, FIELD_4, FIELD_8] {
        let mine = e.mem.u32(this.addr() + offset);
        let theirs = e.mem.u32(other.addr() + offset);
        e.mem.set_u32(this.addr() + offset, theirs);
        e.mem.set_u32(other.addr() + offset, mine);
    }
}

// Typed from 00da0780
pub fn construct_5(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x10;
    const RECORD: u32 = 0x010d_460c;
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

// Typed from 00da07d0
pub fn construct_6(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x70;
    const RECORD: u32 = 0x010d_461c;
    const FIELD_64: u32 = 0x64;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_64), 0u32)
        );
        e.mem.u32(base)
    })
}

// Typed from 00da6e60
#[allow(clippy::too_many_arguments)]
pub fn update_update_shape_collection_filter(
    e: &mut Engine,
    _a0: u32,
    track: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
) {
    const SLOT: u32 = 0x10;
    const FRAME_BYTES: u32 = 0x20;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_4: u32 = 4;
    const FIELD_18: u32 = 0x18;
    let object = e.mem.u32(a3);
    let value = e.vcall(object, SLOT, &args![]).u32();
    e.with_stack(FRAME_BYTES, |e, block| {
        let block = block.addr();
        e.mem.set_u32(block, a2);
        e.mem.set_u32(block + FIELD_C, value);
        e.mem.set_u32(block + FIELD_10, a4);
        e.mem.set_u32(block + FIELD_14, a5);
        e.mem.set_u32(block + FIELD_4, a3);
        e.mem.set_u32(block + FIELD_18, a6);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00da_48e0,
            crate::havok::operations::hk_agent1n_machine_update_shape_collection_filter(
                e,
                crate::word_as(track),
                crate::word_as(block)
            )
        );
    });
}

// Typed from 00da6fd0
pub fn hk_list_agent3_initialize(e: &mut Engine, table: u32) {
    const VALUE: u32 = 0x00da_6fa0;
    const FIELD_2C: u32 = 0x2c;
    const VALUE_2: u32 = 0x00da_6eb0;
    const FIELD_28: u32 = 0x28;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const VALUE_3: u32 = 0x00da_6e60;
    const FIELD_1C: u32 = 0x1c;
    const VALUE_4: u32 = 0x00da_6de0;
    const FIELD_20: u32 = 0x20;
    const VALUE_5: u32 = 0x00da_6e10;
    const FIELD_24: u32 = 0x24;
    const VALUE_6: u32 = 0x00da_6e30;
    const FIELD_4: u32 = 4;
    const VALUE_7: u32 = 0x00da_6dc0;
    const FIELD_30: u32 = 0x30;
    e.mem.set_u32(table, VALUE);
    e.mem.set_u32(table + FIELD_2C, VALUE_2);
    e.mem.set_u32(table + FIELD_28, 0);
    for offset in [FIELD_8, FIELD_C, FIELD_10, FIELD_14] {
        e.mem.set_u32(table + offset, 0);
    }
    e.mem.set_u32(table + FIELD_18, VALUE_3);
    e.mem.set_u32(table + FIELD_1C, VALUE_4);
    e.mem.set_u32(table + FIELD_20, VALUE_5);
    e.mem.set_u32(table + FIELD_24, VALUE_6);
    e.mem.set_u32(table + FIELD_4, VALUE_7);
    e.mem.set_u8(table + FIELD_30, 1);
}

// Typed from 00da7020
pub fn update_register_agent(e: &mut Engine, dispatcher: u32) {
    const FRAME_BYTES: u32 = 0x40;
    const FIELD_30: u32 = 0x30;
    const FIELD_31: u32 = 0x31;
    const FIELD_32: u32 = 0x32;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const ARGUMENT: u32 = 9;
    e.with_stack(FRAME_BYTES, |e, table| {
        let table = table.addr();
        for offset in [FIELD_30, FIELD_31, FIELD_32] {
            e.mem.set_u8(table + offset, 0);
        }
        for offset in [FIELD_18, FIELD_1C, FIELD_20, FIELD_24, FIELD_28] {
            e.mem.set_u32(table + offset, 0);
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00da_6fd0,
            crate::havok::data_containers::hk_list_agent3_initialize(e, crate::word_as(table)); inline);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_bd60, crate::havok::collision_manifolds::register_symmetric_agent(e, crate::word_as(dispatcher), crate::word_as(table), crate::word_as(u32::MAX), crate::word_as(ARGUMENT)));
    });
}

// Typed from 00dacca0
pub fn hkpgskfagent_update_register_agent(e: &mut Engine, dispatcher: Ptr) {
    const FRAME_BYTES: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    const FIELD_11: u32 = 0x11;
    const CONVEX_SHAPE_TYPE: u32 = 0x12;
    e.with_stack(FRAME_BYTES, |e, entry| {
        e.mem.set_u8(entry.addr() + FIELD_10, 0);
        e.mem.set_u8(entry.addr() + FIELD_11, 0);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00da_cc70,
            crate::havok::lifecycle::hkpgskfagent_initialize_create_agent_function(
                e,
                crate::word_as(entry)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_bbe0,
            crate::havok::collision_manifolds::register_collision_agents(
                e,
                crate::word_as(dispatcher),
                crate::word_as(entry),
                crate::word_as(CONVEX_SHAPE_TYPE),
                crate::word_as(CONVEX_SHAPE_TYPE)
            )
        );
    });
}

// Typed from 00daccd0
pub fn hkp_gskf_agent_process_collision_no_tim(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    output: u32,
) {
    const FRAME_BYTES: u32 = 0x70;
    const FIELD_10: u32 = 0x10;
    const FIELD_30: u32 = 0x30;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const FIELD_20: u32 = 0x20;
    let me = this.addr();
    e.with_stack(FRAME_BYTES, |e, frame| {
        let scratch = frame.addr();
        let collision = scratch + FIELD_10;
        let transform = scratch + FIELD_30;
        let motion = e.mem.u32(me + FIELD_8);
        e.mem.set_u32(collision + FIELD_10, motion);
        e.mem.set_u32(collision + FIELD_C, input);
        e.mem.set_u32(collision + FIELD_8, 0);
        e.mem.set_u32(collision, body_a);
        e.mem.set_u32(collision + FIELD_4, body_b);
        let transform_a = e.mem.u32(body_a + FIELD_8);
        let transform_b = e.mem.u32(body_b + FIELD_8);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                crate::word_as(transform),
                crate::word_as(transform_a),
                crate::word_as(transform_b)
            )
        );
        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_4180, crate::havok::gsk_contacts::hkpgskagentutil_contact_queries::hkgsk_agent_util_process_collision_no_tim(e,crate::word_as(collision),crate::word_as(scratch),crate::word_as(scratch + FIELD_4),crate::word_as(me + FIELD_C),crate::word_as(me + FIELD_30),crate::word_as(me + FIELD_20),crate::word_as(output)));
    });
}

// Typed from 00db0920
pub fn hkpboxboxmanifold_clear_offset(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_2: u32 = 2;
    const FIELD_A: u32 = 0xa;
    const FIELD_12: u32 = 0x12;
    const FIELD_1A: u32 = 0x1a;
    const FIELD_6: u32 = 6;
    const FIELD_E: u32 = 0xe;
    const FIELD_16: u32 = 0x16;
    const FIELD_1E: u32 = 0x1e;
    const COUNT: u32 = 0x21;
    const FIELD_20: u32 = 0x20;
    const FLAG: u32 = 0x22;
    let manifold = this.addr();
    for offset in [
        FIELD_2, FIELD_A, FIELD_12, FIELD_1A, FIELD_6, FIELD_E, FIELD_16, FIELD_1E,
    ] {
        e.mem.set_u16(manifold + offset, 0);
    }
    e.mem.set_u8(manifold + COUNT, 0);
    e.mem.set_u8(manifold + FIELD_20, 0);
    e.mem.set_u8(manifold + FLAG, 0);
    this
}

// Typed from 00db0960
pub fn hkp_box_box_manifold_add_point(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    key: Ptr,
) -> u32 {
    const COUNT: u32 = 0x21;
    const LIMIT: u8 = 8;
    const FRAME_BYTES: u32 = 4;
    const LIMIT_2: u32 = 8;
    const STRIDE: u32 = 4;
    let manifold = this.addr();
    let count = e.mem.u8(manifold + COUNT);
    if count > LIMIT {
        return u32::MAX;
    }
    let found = e.with_stack(FRAME_BYTES, |e, slot| {
        let result = e
            .inline_helper()
            .call(0x00db_09b0, &args![this, slot, key])
            .ptr::<()>();
        e.mem.u8(result.addr()) != 0
    });
    if (!found) && (u32::from(count) < LIMIT_2) {
        let word = e.mem.u32(key.addr());
        e.mem.set_u32(manifold + (u32::from(count) * STRIDE), word);
        let next = e.mem.u8(manifold + COUNT).wrapping_add(1);
        e.mem.set_u8(manifold + COUNT, next);
        return u32::from(count);
    }
    u32::MAX
}

// Typed from 00db76c0
pub fn hkclassenum_query_crc_writer_construct(e: &mut Engine, this: Ptr) -> u32 {
    const FRAME_BYTES: u32 = 0xc;
    e.with_stack(FRAME_BYTES, |e, writer| {
        let writer = writer.addr();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_7870,
            crate::havok::methods::hkcrc32streamwriter_construct(e, crate::word_as(writer), 0u32)
        );
        e.inline_helper().call(0x00db_7600, &args![this, writer]);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_7860,
            crate::havok::methods::hkcrc32streamwriter_get_offset(e, crate::word_as(writer))
        )
    })
}

// Typed from 00db7790
pub fn hkcrc32streamwriter_get_count(_e: &mut Engine, value: u32) -> u32 {
    const COUNT: u32 = 8;
    const POLYNOMIAL: u32 = 0xedb8_8320;
    let mut crc = value;
    for _ in 0..COUNT {
        crc = if (crc & 1) != 0 {
            (crc >> 1) ^ POLYNOMIAL
        } else {
            crc >> 1
        };
    }
    crc
}

// Typed from 00db7c40
pub fn construct_7(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x50;
    const RECORD: u32 = 0x010c_ce28;
    const FIELD_38: u32 = 0x38;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_38), 0u32)
        );
        e.mem.u32(base)
    })
}

// Typed from 00db7cb0
pub fn hkversionpatchmanager_get_offset(e: &mut Engine, patch: Ptr) -> u32 {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let base = patch.addr();
    let old_name = e.mem.u32(base);
    let new_name = e.mem.u32(base + FIELD_4);
    let old_version = e.mem.u32(base + FIELD_8);
    let new_version = e.mem.u32(base + FIELD_C);
    if old_version == u32::MAX {
        u32::from(((old_name == 0) && (new_version != u32::MAX)) && (new_name != 0))
    } else {
        if new_version == u32::MAX {
            u32::from((old_name != 0) && (new_name == 0))
        } else {
            u32::from(old_name != 0)
        }
    }
}

// Typed from 00dbb4f0
pub fn hk_data_world_native_wrap_object(e: &mut Engine, this: Ptr, object: u32, class: u32) -> u32 {
    const FRAME_BYTES: u32 = 8;
    const FIELD_4: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, pair| {
        e.mem.set_u32(pair.addr(), object);
        e.mem.set_u32(pair.addr() + FIELD_4, class);
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::havok::FAMILY, 0x00db_b260, crate::havok::object_patches::hk_native_data_object_impl_create(e, crate::word_as(this), crate::word_as(pair.addr())); inline)).u32()
    })
}

// Typed from 00dbbc60
pub fn hk_data_array_native_as_string(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const MEMBER_TYPE: u32 = 0x1c;
    const LIMIT: u32 = 0x1d;
    const LIMIT_2: u32 = 0x21;
    const MASK: u32 = 0xffff_fffe;
    let member_type = e.mem.u32(this.byte_add(MEMBER_TYPE).addr());
    if member_type == LIMIT {
        let address = component_element_address(e, this, index);
        e.mem.u32(address)
    } else {
        if member_type == LIMIT_2 {
            let address = component_element_address(e, this, index);
            e.mem.u32(address) & MASK
        } else {
            0
        }
    }
}

// Typed from 00dbc6f0
pub fn write_class_name(e: &mut Engine, _unused_0: u32, context: u32, class: u32, base: u32) {
    const FIELD_4C: u32 = 0x4c;
    const FIELD_1C: u32 = 0x1c;
    const FRAME_BYTES: u32 = 8;
    const FIELD_4: u32 = 4;
    const VALUE: u8 = 9;
    const SLOT: u32 = 0x10;
    const ARGUMENT: u32 = 5;
    const SLOT_2: u32 = 0x20;
    const FIELD_30: u32 = 0x30;
    let signature = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_7690,
        crate::havok::collision_agents::hk_class_get_signature(
            e,
            crate::word_as(class),
            crate::word_as(0u32)
        )
    );
    let signature = if e.mem.u8(context + FIELD_4C) != 0 {
        signature.swap_bytes()
    } else {
        signature
    };
    let stream = e.mem.u32(context + FIELD_1C);
    e.with_stack(FRAME_BYTES, |e, record| {
        let record = record.addr();
        e.mem.set_u32(record, signature);
        e.mem.set_u8(record + FIELD_4, VALUE);
        e.vcall(stream, SLOT, &args![record, ARGUMENT]);
    });
    let name = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_6d40,
        crate::havok::fields::hk_class_get_name(e, crate::word_as(class))
    );
    let position = e.vcall(stream, SLOT_2, &args![]).u32();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_74d0,
        crate::havok::strings_and_transforms::hkstringmap_native_data::hk_cached_hash_map_insert(
            e,
            crate::word_as(context + FIELD_30),
            crate::word_as(name),
            crate::word_as(position.wrapping_sub(base))
        )
    );
    let length = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_10d0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_len(e,crate::word_as(name)); registers name).u32();
    let stream = e.mem.u32(context + FIELD_1C);
    e.vcall(stream, SLOT, &args![name, length.wrapping_add(1)]);
}

// Typed from 00dbd8a0
pub fn save_context_save_context(e: &mut Engine, this: Ptr, options: u32) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const NOT_OWNED: u32 = 0x8000_0000;
    const FIELD_20: u32 = 0x20;
    const FIELD_30: u32 = 0x30;
    const MASK: u32 = 0xffff_ff00;
    const FIELD_40: u32 = 0x40;
    const FIELD_44: u32 = 0x44;
    const FIELD_48: u32 = 0x48;
    const HOST_ENDIAN_FLAG: u32 = 0x011b_7b89;
    const FIELD_5: u32 = 5;
    const FIELD_4C: u32 = 0x4c;
    let t = this.addr();
    e.mem.set_u32(t, options);
    for array in [FIELD_4, FIELD_10] {
        e.mem.set_u32(t + array, 0);
        e.mem.set_u32((t + array) + FIELD_4, 0);
        e.mem.set_u32((t + array) + FIELD_8, NOT_OWNED);
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_2bb0, crate::havok::linear_casting::hkplatformobjectwriter_scene::hk_platform_object_writer_construct(e,crate::word_as(t + FIELD_20),crate::word_as(options + FIELD_4)));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7790,
        crate::havok::components::hk_cached_hash_map_hk_cached_hash_map(
            e,
            crate::word_as(t + FIELD_30),
            crate::word_as(options & MASK)
        )
    );
    e.mem.set_u32(t + FIELD_40, 0);
    e.mem.set_u32(t + FIELD_44, 0);
    e.mem.set_u32(t + FIELD_48, NOT_OWNED);
    let host = e.mem.u8(HOST_ENDIAN_FLAG);
    let file = e.mem.u8(options + FIELD_5);
    e.mem.set_u8(t + FIELD_4C, u8::from(host != file));
    this
}

// Typed from 00dbdb10
pub fn chase_pointers(e: &mut Engine, object: u32, class: u32, info: u32) {
    const FRAME_BYTES: u32 = 0x24;
    const FIELD_4: u32 = 4;
    const FIELD_14: u32 = 0x14;
    const BASE_VTABLE: u32 = 0x0102_e388;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let layout = frame.addr();
        let stream = layout + FIELD_4;
        let writer = layout + FIELD_14;
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_1670,
            crate::havok::methods::hk_structure_layout_hk_structure_layout(
                e,
                crate::word_as(layout)
            )
        );
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_2bb0, crate::havok::linear_casting::hkplatformobjectwriter_scene::hk_platform_object_writer_construct(e,crate::word_as(writer),crate::word_as(layout)));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_2ef0,
            crate::havok::lifecycle::hk_offset_only_stream_writer_constructor(
                e,
                crate::word_as(stream)
            )
        );
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_2a80, crate::havok::linear_casting::hkplatformobjectwriter_agent::hk_platform_object_writer_write_object(e,crate::word_as(writer),crate::word_as(stream),crate::word_as(object),crate::word_as(class),crate::word_as(info)));
        e.mem.set_u32(stream, BASE_VTABLE);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_2c70,
            crate::havok::components::hk_platform_object_writer_destruct(e, crate::word_as(writer))
        );
    });
}

// Typed from 00dbedb0
pub fn hkbinarytagfilewriter_invoke(e: &mut Engine, this: Ptr, allocator: Ptr, count: i32) {
    const VALUE: i32 = 8;
    let wanted = count.wrapping_add(count);
    let mut slots = VALUE;
    if wanted > slots {
        loop {
            slots = slots.wrapping_add(slots);
            if slots >= wanted {
                break;
            }
        }
    }
    e.inline_helper()
        .call(0x00db_ec60, &args![this, allocator, slots]);
}

// Typed from 00dc05b0
pub fn hk_binary_tagfile_writer_save(
    e: &mut Engine,
    _this: u32,
    object: Ptr,
    stream: Ptr,
    listener: Ptr,
) -> u32 {
    const FRAME_BYTES: u32 = 0x74;
    const RECORD: u32 = 0xcab0_0d1e;
    const RECORD_2: u32 = 0xd011_face;
    const SLOT: u32 = 0x14;
    e.with_stack(FRAME_BYTES, |e, block| {
        let writer = block;
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_0500,
            crate::havok::components::writer_constructor(
                e,
                crate::word_as(writer),
                crate::word_as(stream),
                crate::word_as(listener)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d6_0940,
            crate::havok::display_streams::hk_oarchive_write32(
                e,
                crate::word_as(writer),
                crate::word_as(RECORD)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d6_0940,
            crate::havok::display_streams::hk_oarchive_write32(
                e,
                crate::word_as(writer),
                crate::word_as(RECORD_2)
            )
        );
        e.inline_helper()
            .call(0x00db_e790, &args![writer, 1u32, 0i32]);
        e.inline_helper()
            .call(0x00db_e790, &args![writer, 0u32, 0i32]);
        e.inline_helper()
            .call(0x00db_f450, &args![writer, object, 0u32]);
        e.inline_helper().call(0x00dc_00b0, &args![writer, object]);
        e.vcall(stream.addr(), SLOT, &args![]);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_0460,
            crate::havok::components::writer_destructor(e, crate::word_as(writer))
        );
    });
    0
}

// Typed from 00dc1070
pub fn hk_version_util_copy_defaults(e: &mut Engine, buffer: u32, old_class: Ptr, new_class: Ptr) {
    const FRAME_BYTES: u32 = 0x1c;
    const FIELD_12: u32 = 0x12;
    const FIELD_1: u32 = 1;
    let size = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_70d0,
        crate::havok::fields::hk_class_get_object_size(e, crate::word_as(new_class))
    ))
    .u32();
    e.with_stack(FRAME_BYTES, |e, writer| {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_74c0, crate::havok::methods::hk_buffered_stream_writer_hk_buffered_stream_writer_ov2(e, crate::word_as(writer), crate::word_as(buffer), crate::word_as(size), 0u8); words writer, buffer, size, 0u32);
        let mut index = 0u32;
        let mut members = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f00, crate::havok::class_metadata::reflection_havok::hk_class_get_num_members(e,crate::word_as(new_class)); registers new_class).i32();
        if members > 0 {
            loop {
                let member = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f20, crate::havok::class_metadata::reflection_havok::hk_class_get_member(e,crate::word_as(new_class),crate::word_as(index)); registers new_class, index).u32();
                let name = e.mem.u32(member);
                let found = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6fe0, crate::havok::class_metadata::reflection_havok::hk_class_get_member_by_name(e,crate::word_as(old_class),crate::word_as(name)); registers old_class, name).u32();
                if found == 0 {
                    let offset = u32::from(e.mem.u16(member + FIELD_12));
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_7380, crate::havok::constraint_context::hk_buffered_stream_writer_seek(e, crate::word_as(writer), crate::word_as(offset), crate::word_as(0u32)));
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_71c0, crate::havok::constraint_context::hk_class_get_default(e, crate::word_as(new_class), crate::word_as(index), crate::word_as(writer)));
                }
                index += FIELD_1;
                members = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f00, crate::havok::class_metadata::reflection_havok::hk_class_get_num_members(e,crate::word_as(new_class)); registers new_class).i32();
                if (i32::from_ne_bytes(index.to_ne_bytes())) >= members {
                    break;
                }
            }
        }
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_7520, crate::havok::operations::hk_buffered_stream_writer_destructor(e, crate::word_as(writer)));
    });
}

// Typed from 00dc32c0
pub fn hk_data_object_util_to_object_with_registry(
    e: &mut Engine,
    object: Ptr,
    registry: Ptr,
    registry_argument: Ptr,
) -> u32 {
    const FRAME_BYTES: u32 = 0x30;
    e.with_stack(FRAME_BYTES, |e, block| {
        let copier = block;
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_4f20,
            crate::havok::components::copier_constructor(
                e,
                crate::word_as(copier),
                crate::word_as(registry),
                1u32
            )
        );
        let result = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_4710, crate::havok::object_patches::copier_to_object(e, crate::word_as(copier), crate::word_as(object), crate::word_as(registry_argument)); inline)).u32();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_43a0,
            crate::havok::components::copier_destructor(e, crate::word_as(copier))
        );
        result
    })
}

// Typed from 00dc3550
pub fn hk_data_object_util_deep_copy_world(e: &mut Engine, destination: Ptr, source: Ptr) -> u32 {
    const FRAME_BYTES: u32 = 0x20;
    const SOURCE: u32 = 4;
    const OBJECTS: u32 = 8;
    const M_NUM_ELEMS: u32 = 4;
    const M_HASH_MOD: u32 = 8;
    const ARGUMENT: u32 = 0x10;
    const SLOT: u32 = 0x1c;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    e.with_stack(FRAME_BYTES, |e, block| {
        let f = block.addr();
        let cloner = block;
        e.mem.set_u32(cloner.addr(), destination.addr());
        e.mem.set_u32(cloner.byte_add(SOURCE).addr(), source.addr());
        let objects = cloner.byte_add(OBJECTS);
        e.mem.set_u32(objects.addr(), 0);
        e.mem.set_u32(objects.byte_add(M_NUM_ELEMS).addr(), 0);
        e.mem.set_i32(objects.byte_add(M_HASH_MOD).addr(), -1);
        let allocator = component_router_allocator_2(e, ARGUMENT);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_3bd0,
            crate::havok::data_containers::hkdataobjectutil_invoke(
                e,
                crate::word_as(objects),
                crate::word_as(Ptr::<()>::new(allocator)),
                crate::word_as(0i32)
            ); inline);
        let contents = e.vcall(source.addr(), SLOT, &args![f + FIELD_14]).u32();
        e.inline_helper()
            .call(
                0x00dc_5970,
                &engine_core::args![
                    cloner,
                    Ptr::<()>::new(f + FIELD_18),
                    Ptr::<()>::new(contents)
                ],
            )
            .ptr::<()>();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a7f0,
            crate::havok::hkdataobject_a::hk_data_object_destructor(
                e,
                crate::word_as(f + FIELD_18)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a7f0,
            crate::havok::hkdataobject_a::hk_data_object_destructor(
                e,
                crate::word_as(f + FIELD_14)
            )
        );
        let allocator = component_router_allocator_2(e, ARGUMENT);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d5_f640,
            crate::havok::methods::destruct_3(
                e,
                crate::word_as(objects),
                crate::word_as(allocator)
            )
        );
    });
    0
}

// Typed from 00dc3920
pub fn hk_map_base_find_key(e: &mut Engine, this: Ptr, key_low: u32, key_high: u32) -> u32 {
    const M_HASH_MOD: u32 = 8;
    const SHIFT: u32 = 4;
    const HASH_MULTIPLIER: u32 = 0x9e37_79b1;
    const LARGE_SLOT_SIZE: u32 = 0x10;
    const FIELD_4: u32 = 4;
    let mask = e.mem.i32(this.byte_add(M_HASH_MOD).addr());
    if mask > 0 {
        let table = e.mem.u32(this.addr());
        let mask = u32::from_ne_bytes(mask.to_ne_bytes());
        let mut slot = ((key_low >> SHIFT).wrapping_mul(HASH_MULTIPLIER)) & mask;
        loop {
            let address = table.wrapping_add(slot.wrapping_mul(LARGE_SLOT_SIZE));
            if e.mem.u32(address) == u32::MAX {
                break;
            }
            if (e.mem.u32(address) == key_low) && (e.mem.u32(address + FIELD_4) == key_high) {
                return slot;
            }
            slot = slot.wrapping_add(1) & mask;
        }
    }
    (u32::from_ne_bytes(mask.to_ne_bytes())).wrapping_add(1)
}

// Typed from 00dc3980
pub fn hkdataobjectutil_initialize_m_hash_mod(e: &mut Engine, this: Ptr) {
    const M_HASH_MOD: u32 = 8;
    const LARGE_SLOT_SIZE: u32 = 0x10;
    const M_NUM_ELEMS: u32 = 4;
    const NOT_OWNED: u32 = 0x8000_0000;
    let slots = e.mem.i32(this.byte_add(M_HASH_MOD).addr()).wrapping_add(1);
    let mut offset = 0u32;
    for _ in 0..slots.max(0) {
        let table = e.mem.u32(this.addr());
        e.mem.set_u32(table.wrapping_add(offset), u32::MAX);
        offset = offset.wrapping_add(LARGE_SLOT_SIZE);
    }
    let count_word = e.mem.u32(this.byte_add(M_NUM_ELEMS).addr());
    e.mem
        .set_u32(this.byte_add(M_NUM_ELEMS).addr(), count_word & NOT_OWNED);
}

// Typed from 00dc3bd0
pub fn hkdataobjectutil_invoke(e: &mut Engine, this: Ptr, allocator: Ptr, count: i32) {
    const VALUE: i32 = 8;
    let wanted = count.wrapping_add(count);
    let mut slots = VALUE;
    if wanted > slots {
        loop {
            slots = slots.wrapping_add(slots);
            if slots >= wanted {
                break;
            }
        }
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_39b0, crate::havok::object_patches::resize_large_map(e, crate::word_as(this), crate::word_as(allocator), crate::word_as(slots)); inline);
}

// Typed from 00dc3cc0
pub fn hkdataobjectutil_invoke_2(e: &mut Engine, this: Ptr, allocator: Ptr, count: i32) {
    const VALUE: i32 = 8;
    let wanted = count.wrapping_add(count);
    let mut slots = VALUE;
    if wanted > slots {
        loop {
            slots = slots.wrapping_add(slots);
            if slots >= wanted {
                break;
            }
        }
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_3bf0, crate::havok::object_patches::resize_small_map(e, crate::word_as(this), crate::word_as(allocator), crate::word_as(slots)); inline);
}

// Typed from 00dc5bb0
pub fn read_float(e: &mut Engine, this: u32) -> f32 {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, buffer| {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_8fe0, crate::havok::geometry_and_allocators::hkiarchive_record::hk_i_archive_read_array_generic(e,crate::word_as(this),crate::word_as(buffer),crate::word_as(ARGUMENT),crate::word_as(1u32)));
        engine_core::x87::x87_quiet(e.mem.f32(buffer.addr()))
    })
}

// Typed from 00dc5d50
pub fn tagfile_load(e: &mut Engine, _unused_0: u32, out: u32, stream: u32, builder: u32) -> u32 {
    const FRAME_BYTES: u32 = 0x3c;
    e.with_stack(FRAME_BYTES, |e, reader| {
        let reader = reader.addr();
        e.inline_helper()
            .call(0x00dc_5f30, &args![reader, stream, builder]);
        e.inline_helper().call(0x00dc_6e50, &args![reader, out]);
        e.inline_helper().call(0x00dc_6020, &args![reader]);
    });
    out
}

// Typed from 00dc8870
pub fn hk_data_world_dict_remove_class(e: &mut Engine, this: Ptr, class_handle: u32) {
    const FRAME_BYTES: u32 = 4;
    const TRACKER: u32 = 8;
    let class = e.mem.u32(class_handle);
    e.with_stack(FRAME_BYTES, |e, empty| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a650,
            crate::havok::hkdataobject_a::hk_data_class_constructor(
                e,
                crate::word_as(empty.addr()),
                0u32
            )
        );
        let word = e.mem.u32(empty.addr());
        e.mem.set_u32(class_handle, word);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a660,
            crate::havok::hkdataobject_a::hk_data_class_destructor(e, crate::word_as(empty.addr()))
        );
    });
    let tracker_address = (Ptr::<()>::new(e.mem.u32(this.byte_add(TRACKER).addr()))).addr();
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_bdd0, crate::havok::data_objects::object_tracker_untrack_class(e, crate::word_as(tracker_address), crate::word_as(class)); inline);
    component_release_object(e, class);
}

// Typed from 00dcabb0
pub fn hk_data_class_dict_construct(
    e: &mut Engine,
    this: u32,
    world: u32,
    name: u32,
    version: u32,
) -> u32 {
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x010d_73c8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_28: u32 = 0x28;
    const FIELD_34: u32 = 0x34;
    const FIELD_4: u32 = 4;
    const RECORD_2: u32 = 0x8000_0000;
    e.mem.set_u16(this + FIELD_6, 0);
    e.mem.set_u32(this + FIELD_8, 0);
    e.mem.set_u32(this, RECORD);
    e.mem.set_u32(this + FIELD_C, world);
    let tracker_address = e.mem.u32(world + FIELD_8);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_8d70, crate::havok::data_objects::object_tracker_intern_class_name_handle(e, crate::word_as(tracker_address), crate::word_as(this + FIELD_10), crate::word_as(name)); inline);
    e.mem.set_u32(this + FIELD_14, version);
    e.mem.set_u32(this + FIELD_18, 0);
    for array in [FIELD_1C, FIELD_28, FIELD_34] {
        e.mem.set_u32(this + array, 0);
        e.mem.set_u32((this + array) + FIELD_4, 0);
        e.mem.set_u32((this + array) + FIELD_8, RECORD_2);
    }
    this
}

// Typed from 00dccf40
pub fn initialize_count_3(e: &mut Engine, this: u32, source: u32) {
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    const FIELD_20: u32 = 0x20;
    for i in 0..COUNT {
        let word = e.mem.u32(source + VALUE * i);
        e.mem.set_u32((this + FIELD_20) + VALUE * i, word);
    }
}

// Typed from 00dcd310
pub fn hkp_mesh_shape_construct(e: &mut Engine, this: u32, radius: f32, bits: u32) -> u32 {
    const ARGUMENT: u32 = 0x17;
    const ARGUMENT_2: u32 = 5;
    const FLOAT_ONE: u32 = 0x0101_2068;
    const MESH_VTABLE: u32 = 0x010d_7754;
    const FIELD_10: u32 = 0x10;
    const MESH_INTERFACE_VTABLE: u32 = 0x010d_7734;
    const FIELD_34: u32 = 0x34;
    const FIELD_38: u32 = 0x38;
    const FIELD_3C: u32 = 0x3c;
    const NO_STORAGE: u32 = 0x8000_0000;
    const FIELD_40: u32 = 0x40;
    const FIELD_44: u32 = 0x44;
    const FIELD_48: u32 = 0x48;
    const FIELD_50: u32 = 0x50;
    const FIELD_30: u32 = 0x30;
    const COUNT: u32 = 4;
    const FIELD_20: u32 = 0x20;
    const VALUE: u32 = 4;
    const FIELD_4C: u32 = 0x4c;
    const VALUE_2: u8 = 6;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_1410, crate::havok::lifecycle::hkp_shape_collection_constructor(e, crate::word_as(this), crate::word_as(ARGUMENT), crate::word_as(ARGUMENT_2)); words this, ARGUMENT, ARGUMENT_2);
    let one = e.mem.u32(FLOAT_ONE);
    e.mem.set_u32(this, MESH_VTABLE);
    e.mem.set_u32(this + FIELD_10, MESH_INTERFACE_VTABLE);
    e.mem.set_u32(this + FIELD_34, 0);
    e.mem.set_u32(this + FIELD_38, 0);
    e.mem.set_u32(this + FIELD_3C, NO_STORAGE);
    e.mem.set_u32(this + FIELD_40, 0);
    e.mem.set_u32(this + FIELD_44, 0);
    e.mem.set_u32(this + FIELD_48, NO_STORAGE);
    e.mem.set_u32(
        this + FIELD_50,
        engine_core::x87::x87_quiet_bits(radius.to_bits()),
    );
    e.mem.set_u32(this + FIELD_30, bits);
    for lane in 0..COUNT {
        e.mem.set_u32((this + FIELD_20) + VALUE * lane, one);
    }
    e.mem.set_u8(this + FIELD_4C, VALUE_2);
    this
}

// Typed from 00dce7b0
pub fn hkp_save_contact_points_util_load_contact_points(
    e: &mut Engine,
    converter: Ptr,
    group: Ptr,
    world: Ptr,
) {
    const FRAME_BYTES: u32 = 4;
    const LOAD_SELECTOR_VTABLE: u32 = 0x010d_77c0;
    e.with_stack(FRAME_BYTES, |e, selector| {
        e.mem.set_u32(selector.addr(), LOAD_SELECTOR_VTABLE);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_ea10, crate::havok::contact_storage::hkpsavecontactpointsutil_saved_contacts::hkp_save_contact_points_util_load_contact_points_internal(e,crate::word_as(converter),crate::word_as(group),crate::word_as(world),crate::word_as(selector)));
    });
}

// Typed from 00dcecc0
pub fn hkp_physics_system_with_contacts_destruct(e: &mut Engine, this: Ptr) {
    const CONTACTS: u32 = 0x44;
    const FIELD_4: u32 = 4;
    const VTABLE: u32 = 0x010d_07f4;
    const STRIDE: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const RECORD: u32 = 0x8000_0000;
    let me = this.addr();
    let count = e.mem.i32((me + CONTACTS) + FIELD_4);
    e.mem.set_u32(me, VTABLE);
    for index in 0..u32::from_ne_bytes(count.max(0).to_ne_bytes()) {
        let object = e.mem.u32(e.mem.u32(me + CONTACTS) + index * STRIDE);
        e.call(0x00c9_05b0, &args![object]);
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32((me + CONTACTS) + FIELD_8);
    e.mem.set_u32((me + CONTACTS) + FIELD_4, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(me + CONTACTS);
        e.vcall(
            allocator,
            SLOT,
            &args![data, (capacity & MASK).wrapping_mul(STRIDE)],
        );
    }
    e.mem.set_u32(me + CONTACTS, 0);
    e.mem.set_u32((me + CONTACTS) + FIELD_8, RECORD);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_6640,
        crate::havok::components::physics_system_destruct(e, crate::word_as(this))
    );
}

// Typed from 00dd4b10
pub fn initialize_count_4(e: &mut Engine, this: u32, source: u32) {
    const COUNT: u32 = 6;
    const VALUE: u32 = 4;
    const FIELD_8: u32 = 8;
    for i in 0..COUNT {
        let word = e.mem.u32(source + VALUE * i);
        e.mem.set_u32((this + FIELD_8) + VALUE * i, word);
    }
}

// Typed from 00dd4b40
pub fn initialize_count_5(e: &mut Engine, this: u32, source: u32) {
    const COUNT: u32 = 6;
    const VALUE: u32 = 4;
    const FIELD_20: u32 = 0x20;
    for i in 0..COUNT {
        let word = e.mem.u32(source + VALUE * i);
        e.mem.set_u32((this + FIELD_20) + VALUE * i, word);
    }
}

// Typed from 00dd4c70
pub fn initialize_count_6(e: &mut Engine, this: u32, source: u32) {
    const COUNT: u32 = 3;
    const VALUE: u32 = 4;
    const FIELD_40: u32 = 0x40;
    const COUNT_2: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const FIELD_50: u32 = 0x50;
    const FIELD_20: u32 = 0x20;
    const FIELD_60: u32 = 0x60;
    const FIELD_24: u32 = 0x24;
    const FIELD_64: u32 = 0x64;
    for i in 0..COUNT {
        let bits = e.mem.u32(source + VALUE * i);
        e.mem.set_u32(
            (this + FIELD_40) + VALUE * i,
            engine_core::x87::x87_quiet_bits(bits),
        );
    }
    for i in 0..COUNT_2 {
        let bits = e.mem.u32((source + FIELD_10) + VALUE * i);
        e.mem.set_u32((this + FIELD_50) + VALUE * i, bits);
    }
    let word = e.mem.u32(source + FIELD_20);
    e.mem.set_u32(this + FIELD_60, word);
    let byte = e.mem.u8(source + FIELD_24);
    e.mem.set_u8(this + FIELD_64, byte);
}

// Typed from 00dd50f0
pub fn initialize_default_value(e: &mut Engine, this: u32, mode: u32) {
    const DEFAULT_VALUE: u32 = 0x0101_e2bc;
    const FIELD_10: u32 = 0x10;
    const VALUE: u32 = 5;
    const FIELD_C: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const VALUE_2: u32 = 0x3e8;
    const FIELD_8: u32 = 8;
    const VALUE_3: u32 = 0xa;
    const FIELD_14: u32 = 0x14;
    const MODE_0_VALUE: u32 = 0x0101_df44;
    const MODE_1_VALUE: u32 = 0x0101_81bc;
    const VALUE_4: u32 = 0x1e;
    let default = engine_core::x87::x87_quiet_bits(e.mem.u32(DEFAULT_VALUE));
    e.mem.set_u32(this, default);
    e.mem.set_u32(this + FIELD_10, VALUE);
    e.mem.set_u32(this + FIELD_C, VALUE);
    e.mem.set_u32(this + FIELD_4, VALUE_2);
    e.mem.set_u32(this + FIELD_8, VALUE_3);
    e.mem.set_u8(this + FIELD_14, 1);
    if mode == 0 {
        let value = engine_core::x87::x87_quiet_bits(e.mem.u32(MODE_0_VALUE));
        e.mem.set_u32(this, value);
    } else {
        if mode == 1 {
            let value = engine_core::x87::x87_quiet_bits(e.mem.u32(MODE_1_VALUE));
            e.mem.set_u32(this + FIELD_8, VALUE_4);
            e.mem.set_u32(this, value);
        }
    }
}

// Typed from 00dd5150
pub fn initialize_count_7(e: &mut Engine, this: u32, _unused_0: u32) {
    const COUNT: u32 = 5;
    const VALUE: u32 = 4;
    const HALF: u32 = 0x0101_6248;
    const FIELD_14: u32 = 0x14;
    for i in 0..COUNT {
        e.mem.set_u32(this + VALUE * i, 1.0f32.to_bits());
    }
    let half = engine_core::x87::x87_quiet_bits(e.mem.u32(HALF));
    e.mem.set_u32(this + FIELD_14, half);
}

// Typed from 00dd5170
pub fn initialize_count_8(e: &mut Engine, this: u32, source: u32) {
    const COUNT: u32 = 6;
    const VALUE: u32 = 4;
    const FIELD_8: u32 = 8;
    for i in 0..COUNT {
        let word = e.mem.u32(source + VALUE * i);
        e.mem.set_u32((this + FIELD_8) + VALUE * i, word);
    }
}

// Typed from 00dd5260
pub fn hkp_mopp_shape_mediator_split_primitive(
    e: &mut Engine,
    _unused_0: Ptr,
    primitive: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    copy: Ptr,
) {
    const COUNT: u32 = 5;
    const VALUE: u32 = 4;
    for word in 0..COUNT {
        let value = e.mem.u32(primitive.addr() + VALUE * word);
        e.mem.set_u32(copy.addr() + VALUE * word, value);
    }
}

// Typed from 00dd5630
pub fn hkp_mopp_cached_shape_mediator_split_primitive(
    e: &mut Engine,
    _this: Ptr,
    primitive: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    output: Ptr,
) {
    const COUNT: u32 = 5;
    const VALUE: u32 = 4;
    for word in 0..COUNT {
        let value = e.mem.u32(primitive.addr() + VALUE * word);
        e.mem.set_u32(output.addr() + VALUE * word, value);
    }
}

// Typed from 00dd5cd0
pub fn hkp_mopp_cached_shape_mediator_set_splitting_plane_directions(
    e: &mut Engine,
    this: Ptr,
    directions: Ptr,
    direction_count: u32,
) {
    const FRAME_BYTES: u32 = 0x200;
    const FIELD_14: u32 = 0x14;
    const SLOT: u32 = 4;
    const SLOT_2: u32 = 8;
    const SLOT_3: u32 = 0x14;
    const SLOT_4: u32 = 0xc;
    let me = this.addr();
    e.with_stack(FRAME_BYTES, |e, buffer| {
        let source = e.mem.u32(me + FIELD_14);
        let mut remaining = i32::from_ne_bytes(e.vcall(source, SLOT, &args![]).u32().to_ne_bytes());
        let source = e.mem.u32(me + FIELD_14);
        let mut key = e.vcall(source, SLOT_2, &args![]).u32();
        if remaining > 0 {
            loop {
                let source = e.mem.u32(me + FIELD_14);
                let shape = e.vcall(source, SLOT_3, &args![key, buffer]).u32();
                if e.vcall(shape, SLOT_3, &args![]).bool() {
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_5b00, crate::havok::mesh_agents::hkpmoppcachedshapemediator_scene::hkp_mopp_cached_shape_mediator_add_convex_shape(e,crate::word_as(this),crate::word_as(shape),crate::word_as(key),crate::word_as(directions),crate::word_as(direction_count)));
                }
                let source = e.mem.u32(me + FIELD_14);
                key = e.vcall(source, SLOT_4, &args![key]).u32();
                remaining -= 1;
                if remaining == 0 {
                    break;
                }
            }
        }
    });
}

// Typed from 00dd7110
pub fn hkfreelist_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_30: u32 = 0x30;
    let base = this.addr();
    for offset in [
        FIELD_0, FIELD_4, FIELD_C, FIELD_10, FIELD_14, FIELD_18, FIELD_1C, FIELD_20, FIELD_24,
        FIELD_28, FIELD_2C, FIELD_30,
    ] {
        e.mem.set_u32(base + offset, 0);
    }
    this
}

// Typed from 00dd7200
pub fn hkfreelist_update_offset(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_0: u32 = 0;
    const FIELD_14: u32 = 0x14;
    const FIELD_28: u32 = 0x28;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_8: u32 = 8;
    let base = this.addr();
    let blocks = e.mem.u32(base + FIELD_C);
    e.inline_helper()
        .call(0x00dd_71c0, &engine_core::args![this, blocks])
        .u32();
    let blocks = e.mem.u32(base + FIELD_10);
    e.mem.set_u32(base + FIELD_C, 0);
    e.inline_helper()
        .call(0x00dd_71c0, &engine_core::args![this, blocks])
        .u32();
    for offset in [
        FIELD_10, FIELD_0, FIELD_14, FIELD_28, FIELD_2C, FIELD_20, FIELD_24, FIELD_8,
    ] {
        e.mem.set_u32(base + offset, 0);
    }
}

// Typed from 00dd74b0
pub fn hk_free_list_construct(
    e: &mut Engine,
    this: Ptr,
    element_size: u32,
    alignment: u32,
    block_size: u32,
    allocator: u32,
) -> u32 {
    const FIELD_0: u32 = 0;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_8: u32 = 8;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_30: u32 = 0x30;
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 0xff0;
    const FIELD_1C: u32 = 0x1c;
    let base = this.addr();
    for offset in [
        FIELD_0, FIELD_C, FIELD_10, FIELD_20, FIELD_24, FIELD_28, FIELD_2C, FIELD_8,
    ] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u32(base + FIELD_14, block_size);
    e.mem.set_u32(base + FIELD_18, alignment);
    e.mem.set_u32(base + FIELD_30, allocator);
    let rounded = if element_size < alignment {
        alignment
    } else {
        element_size.wrapping_add(alignment).wrapping_sub(1) & (!alignment.wrapping_sub(1))
    };
    e.mem.set_u32(base + FIELD_4, rounded);
    let first_offset = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_73d0,
        crate::havok::methods::hkfreelist_construct(
            e,
            crate::word_as(ARGUMENT),
            crate::word_as(alignment)
        )
    );
    e.mem.set_u32(base + FIELD_1C, first_offset);
    first_offset
}

// Typed from 00dd94c0
pub fn hk_process_factory_destructor(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    const FACTORY_VTABLE: u32 = 0x010d_7c90;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x18;
    const FIELD_C: u32 = 0xc;
    const ENTRY_SIZE: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    const MASK: u32 = 0x3fff_ffff;
    const SLOT_2: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let me = this.addr();
    let section = e.mem.u32(me + FIELD_18);
    e.mem.set_u32(me, FACTORY_VTABLE);
    if section != 0 {
        e.call(0x00fd_f058, &args![section]);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT, &args![section, ARGUMENT]);
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let size = e.mem.i32(me + FIELD_10);
    let mut entry = e.mem.u32(me + FIELD_C);
    if size > 0 {
        let mut remaining = size;
        loop {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_0c00,
                crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(entry))
            );
            entry = entry.wrapping_add(ENTRY_SIZE);
            remaining = remaining.wrapping_sub(1);
            if remaining == 0 {
                break;
            }
        }
    }
    let capacity = e.mem.u32(me + FIELD_14);
    e.mem.set_u32(me + FIELD_10, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(me + FIELD_C);
        let bytes = (capacity & MASK).wrapping_mul(ENTRY_SIZE);
        e.vcall(allocator, SLOT_2, &args![data, bytes]);
    }
    e.mem.set_u32(me + FIELD_C, 0);
    e.mem.set_u32(me + FIELD_14, RECORD);
    e.mem.set_u32(me, BASE_VTABLE);
}

// Typed from 00dda6b0
pub fn hk_o_archive_invoke_archive_write_32(e: &mut Engine, this: u32, source: u32) {
    const COUNT: u32 = 3;
    const VALUE: u32 = 4;
    for word in 0..COUNT {
        let value = e.mem.u32(source + VALUE * word);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d6_0940,
            crate::havok::display_streams::hk_oarchive_write32(
                e,
                crate::word_as(this),
                crate::word_as(value)
            )
        );
    }
}

// Typed from 00dda7c0
pub fn hk_o_archive_invoke_archive_write_32_2(e: &mut Engine, this: u32, lists: u32) {
    const FIELD_4: u32 = 4;
    const STEP: u32 = 0x10;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    let count = e.mem.i32(lists + FIELD_4);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_0940,
        crate::havok::display_streams::hk_oarchive_write32(
            e,
            crate::word_as(this),
            crate::word_as(u32::from_ne_bytes(count.to_ne_bytes()))
        )
    );
    if count > 0 {
        let mut offset = 0u32;
        let mut left = count;
        loop {
            let data = e.mem.u32(lists);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00dd_a730,
                crate::dispatch::forward::hkdisplayserializeostream_forward_write_array_float32(
                    e,
                    crate::word_as(this),
                    crate::word_as(data.wrapping_add(offset))
                )
            );
            offset = offset.wrapping_add(STEP);
            left -= 1;
            if left == 0 {
                break;
            }
        }
    }
    let count = e.mem.i32(lists + FIELD_10);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_0940,
        crate::havok::display_streams::hk_oarchive_write32(
            e,
            crate::word_as(this),
            crate::word_as(u32::from_ne_bytes(count.to_ne_bytes()))
        )
    );
    if count > 0 {
        let mut offset = 0u32;
        let mut left = count;
        loop {
            let data = e.mem.u32(lists + FIELD_C);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00dd_a6b0,
                crate::havok::data_containers::hk_o_archive_invoke_archive_write_32(
                    e,
                    crate::word_as(this),
                    crate::word_as(data.wrapping_add(offset))
                )
            );
            offset = offset.wrapping_add(STEP);
            left -= 1;
            if left == 0 {
                break;
            }
        }
    }
}

// Typed from 00ddac00
pub fn hkdisplayserializeistream_update_frame_bytes(e: &mut Engine, this: Ptr, out: Ptr) {
    const FRAME_BYTES: u32 = 8;
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 4;
    const FIELD_8: u32 = 8;
    let target = out.addr();
    e.with_stack(FRAME_BYTES, |e, scratch| {
        let first = scratch.addr();
        let second = first + FIELD_4;
        e.mem.set_u32(first, this.addr());
        e.mem.set_u32(second, target);
        component_read(e, this, first, ARGUMENT, 1);
        let word = e.mem.u32(first);
        e.mem.set_u32(target, word);
        component_read(e, this, second, ARGUMENT, 1);
        let word = e.mem.u32(second);
        e.mem.set_u32(target + FIELD_4, word);
        component_read(e, this, second, ARGUMENT, 1);
        let word = e.mem.u32(second);
        e.mem.set_u32(target + FIELD_8, word);
    });
}

// Typed from 00ddb600
pub fn hkinspectprocess_construct(e: &mut Engine, this: Ptr, contexts: u32) -> Ptr {
    const FIELD_6: u32 = 6;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const BASE_VTABLE_AT_8: u32 = 0x010d_1508;
    const PROCESS_VTABLE: u32 = 0x010d_7e0c;
    const PROCESS_VTABLE_AT_8: u32 = 0x010d_7dec;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const NOT_OWNED: u32 = 0x8000_0000;
    const FIELD_4: u32 = 4;
    const FIELD_2C: u32 = 0x2c;
    const LISTENER_CALLBACK: u32 = 0x00dd_b5d0;
    let at = this.addr();
    e.mem.set_u16(at + FIELD_6, 1);
    e.mem.set_u8(at + FIELD_C, 1);
    e.mem.set_u32(at + FIELD_8, BASE_VTABLE_AT_8);
    e.mem.set_u32(at, PROCESS_VTABLE);
    e.mem.set_u32(at + FIELD_8, PROCESS_VTABLE_AT_8);
    e.mem.set_u32(at + FIELD_20, 0);
    e.mem.set_u32(at + FIELD_24, 0);
    e.mem.set_u32(at + FIELD_28, NOT_OWNED);
    let context = if e.mem.i32(contexts + FIELD_4) > 0 {
        let first = e.mem.u32(e.mem.u32(contexts));
        e.mem.u32(first + FIELD_4)
    } else {
        0u32
    };
    e.mem.set_u32(at + FIELD_2C, context);
    if context != 0 {
        e.call(0x00c9_0510, &args![context]);
        let context = e.mem.u32(at + FIELD_2C);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cd_13c0,
            crate::havok::components::hkvisualdebugger_update_offset(
                e,
                crate::word_as(context),
                crate::word_as(LISTENER_CALLBACK),
                crate::word_as(this)
            )
        );
    }
    this
}

// Typed from 00ddfc30
pub fn hkp_shape_display_builder_get_current_raw_geometry(
    e: &mut Engine,
    this: Ptr,
    array: Ptr,
) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x18;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_C: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    const ARGUMENT_2: u32 = 0x60;
    let this = this.addr();
    let array = array.addr();
    if e.mem.u32(this + FIELD_10) == 0 {
        let allocator = component_allocator(e);
        let allocated = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
        let mut record = 0u32;
        if allocated != 0 {
            e.mem.set_u32(allocated, 0);
            e.mem.set_u32(allocated + FIELD_4, 0);
            e.mem.set_u32(allocated + FIELD_8, RECORD);
            e.mem.set_u32(allocated + FIELD_C, 0);
            e.mem.set_u32(allocated + FIELD_10, 0);
            e.mem.set_u32(allocated + FIELD_14, RECORD);
            record = allocated;
        }
        let convex = component_allocate_object_2(e, ARGUMENT_2);
        let made = engine_core::typed_call!(crate::havok::FAMILY, 0x00de_1d20, crate::havok::command_and_memory_ops::hkdisplayconvex_group::hk_display_convex_constructor(e,crate::word_as(convex),crate::word_as(record)); registers convex, record).u32();
        e.mem.set_u32(this + FIELD_10, made);
        let stored = e.mem.u32(this + FIELD_10);
        component_push_back(e, array, stored);
    }
    e.mem.u32(this + FIELD_10)
}

// Typed from 00de4420
pub fn hkp_convex_radius_builder_build_display_geometries(
    e: &mut Engine,
    this: Ptr,
    shape: Ptr,
    out: Ptr,
) {
    const FRAME_BYTES: u32 = 0x40;
    const COUNT: u32 = 3;
    const VALUE: u32 = 0x14;
    const FIELD_4: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, identity| {
        let identity = identity.addr();
        for row in 0..COUNT {
            e.mem.set_f32(identity + VALUE * row, 1.0f32);
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00de_3090,
            crate::havok::fields::hkpconvexradiusbuilder_write_u32_at_c(e, crate::word_as(this))
        );
        e.mem.set_u32(out.addr() + FIELD_4, 0);
        e.inline_helper().call(
            0x00de_3520,
            &args![this, shape, Ptr::<()>::new(identity), out],
        );
    });
}

// Typed from 00de8090
pub fn hkp_ball_socket_drawer_draw_constraint(
    e: &mut Engine,
    this: Ptr,
    constraint: u32,
    display_handler: u32,
    id: u32,
    tag: u32,
) {
    const FIELD_C: u32 = 0xc;
    const STEP: u32 = 0x10;
    const FIELD_C0: u32 = 0xc0;
    const FRAME_BYTES: u32 = 0x80;
    const FIELD_40: u32 = 0x40;
    const FIELD_50: u32 = 0x50;
    const STEP_2: u32 = 0x20;
    const SLOT: u32 = 0x24;
    const RECORD: u32 = 0xffff_0000;
    let base = this.addr();
    let data = e.mem.u32(constraint + FIELD_C).wrapping_add(STEP);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e1_0a10,
        crate::havok::fields::hkp_primitive_drawer_set_display_handler(
            e,
            crate::word_as(base + FIELD_C0),
            crate::word_as(display_handler)
        )
    );
    e.with_stack(FRAME_BYTES, |e, blocks| {
        let first = blocks.addr();
        let second = first + FIELD_40;
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00de_47e0,
            crate::havok::constraint_tools::hkpconstraintdrawer_sdk::update_common_parameters(
                e,
                crate::word_as(base),
                crate::word_as(constraint),
                crate::word_as(first),
                crate::word_as(second)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                crate::word_as(base + FIELD_50),
                crate::word_as(first),
                crate::word_as(data.wrapping_add(STEP_2))
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                crate::word_as(base + FIELD_40),
                crate::word_as(second),
                crate::word_as(data.wrapping_add(STEP))
            )
        );
    });
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00de_44c0,
        crate::havok::allocator_tables::draw_pivots(
            e,
            crate::word_as(base),
            crate::word_as(id),
            crate::word_as(tag)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00de_4530,
        crate::havok::constraint_tools::hkpconstraintdrawer_link::draw_body_frames(
            e,
            crate::word_as(base),
            crate::word_as(id),
            crate::word_as(tag)
        )
    );
    e.vcall(
        display_handler,
        SLOT,
        &args![base + FIELD_40, base + FIELD_50, RECORD, id, tag],
    );
}

// Typed from 00deefd0
pub fn hkp_pulley_constraint_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const STEP: u32 = 6;
    const STEP_2: u32 = 8;
    const PULLEY_VTABLE: u32 = 0x010d_a04c;
    const STEP_3: u32 = 0x10;
    const VALUE: u16 = 3;
    const STEP_4: u32 = 0x40;
    const VALUE_2: u16 = 0x14;
    const STEP_5: u32 = 0x70;
    const STEP_6: u32 = 0x74;
    const FIELD_20: u32 = 0x20;
    const FIELD_30: u32 = 0x30;
    const FIELD_50: u32 = 0x50;
    const FIELD_60: u32 = 0x60;
    const COUNT: u32 = 4;
    const VALUE_3: u32 = 4;
    let me = this.addr();
    e.mem.set_u16(me.wrapping_add(STEP), 1);
    e.mem.set_u32(me.wrapping_add(STEP_2), 0);
    e.mem.set_u32(me, PULLEY_VTABLE);
    e.mem.set_u16(me.wrapping_add(STEP_3), VALUE);
    e.mem.set_u16(me.wrapping_add(STEP_4), VALUE_2);
    e.mem.set_f32(me.wrapping_add(STEP_5), 0.0f32);
    e.mem.set_f32(me.wrapping_add(STEP_6), 1.0f32);
    for vector in [FIELD_20, FIELD_30, FIELD_50, FIELD_60] {
        for lane in 0..COUNT {
            e.mem.set_u32(me.wrapping_add(vector + VALUE_3 * lane), 0);
        }
    }
    this
}

// Typed from 00df7d00
pub fn initialize_offset_2(e: &mut Engine, source: Ptr, dest: Ptr) {
    const FIELD_14: u32 = 0x14;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_10: u32 = 0x10;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_38: u32 = 0x38;
    const FIELD_28: u32 = 0x28;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_30: u32 = 0x30;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_34: u32 = 0x34;
    const FIELD_40: u32 = 0x40;
    for offset in [
        FIELD_14, FIELD_1C, FIELD_10, FIELD_20, FIELD_24, FIELD_38, FIELD_28, FIELD_2C, FIELD_30,
        FIELD_3C, FIELD_34, FIELD_40,
    ] {
        let word = e.mem.u32(source.addr().wrapping_add(offset));
        e.mem.set_u32(dest.addr().wrapping_add(offset), word);
    }
}

// Typed from 00df8d60
pub fn hkpcpuworldraycastjob_query_offset(
    e: &mut Engine,
    this: Ptr,
    entry: Ptr,
    _unused_1: u32,
) -> f32 {
    const FIELD_5: u32 = 5;
    const FRAME_BYTES: u32 = 4;
    const FIELD_14: u32 = 0x14;
    let offset = i32::from(i8::from_ne_bytes(
        (e.mem.u8(entry.addr() + FIELD_5)).to_ne_bytes(),
    ));
    let hit = entry
        .addr()
        .wrapping_add(u32::from_ne_bytes(offset.to_ne_bytes()));
    e.with_stack(FRAME_BYTES, |e, cell| {
        e.inline_helper()
            .call(0x00df_8aa0, &args![this, cell, Ptr::<()>::new(hit)]);
    });
    engine_core::x87::x87_quiet(e.mem.f32(this.addr() + FIELD_14))
}

// Typed from 00df8db0
pub fn hkpcpuworldraycastjob_query_offset_2(e: &mut Engine, this: Ptr, object: Ptr) -> f32 {
    const FIELD_20: u32 = 0x20;
    const STEP: u32 = 8;
    const FRAME_BYTES: u32 = 4;
    const FIELD_C: u32 = 0xc;
    let hit = e.mem.u32(object.addr() + FIELD_20);
    let state = Ptr::<()>::new(this.addr().wrapping_sub(STEP));
    e.with_stack(FRAME_BYTES, |e, cell| {
        e.inline_helper()
            .call(0x00df_8aa0, &args![state, cell, Ptr::<()>::new(hit)]);
    });
    engine_core::x87::x87_quiet(e.mem.f32(this.addr() + FIELD_C))
}

// Typed from 00df8dd0
pub fn hkpcpuworldraycastjob_query_offset_3(e: &mut Engine, this: Ptr, object: Ptr) -> f32 {
    const FIELD_C: u32 = 0xc;
    const STEP: u32 = 0xc;
    const FRAME_BYTES: u32 = 4;
    const FIELD_8: u32 = 8;
    let hit = e.mem.u32(object.addr() + FIELD_C);
    let state = Ptr::<()>::new(this.addr().wrapping_sub(STEP));
    e.with_stack(FRAME_BYTES, |e, cell| {
        e.inline_helper()
            .call(0x00df_8aa0, &args![state, cell, Ptr::<()>::new(hit)]);
    });
    engine_core::x87::x87_quiet(e.mem.f32(this.addr() + FIELD_8))
}

// Typed from 00dfb2d0
pub fn construct_8(e: &mut Engine, this: Ptr, mode: u32) -> Ptr {
    const RECORD: u32 = 0x0103_05a8;
    const FIELD_C: u32 = 0xc;
    const RECORD_2: u32 = 0x010c_e3c8;
    const VALUE: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const VALUE_2: u8 = 2;
    const RECORD_3: u32 = 0x010d_0d70;
    const RECORD_4: u32 = 0x010d_0dac;
    const FIELD_30: u32 = 0x30;
    const RECORD_5: u32 = 0x010c_6fd0;
    const FIELD_14: u32 = 0x14;
    const VALUE_3: u32 = 0xa;
    const COUNT: u32 = 4;
    const VALUE_4: u32 = 4;
    const FIELD_20: u32 = 0x20;
    const FIELD_18: u32 = 0x18;
    const FIELD_24: u32 = 0x24;
    const FIELD_1C: u32 = 0x1c;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    if mode != 0 {
        e.mem.set_u32(base + FIELD_C, 0);
    }
    e.mem.set_u32(base, RECORD_2);
    if mode != 0 {
        e.mem.set_u32(base + FIELD_C, VALUE);
        e.mem.set_u8(base + FIELD_10, VALUE_2);
    }
    e.mem.set_u32(base, RECORD_3);
    if mode != 0 {
        e.mem.set_u8(base + FIELD_10, 0);
    }
    e.mem.set_u32(base, RECORD_4);
    e.mem.set_u32(base + FIELD_30, RECORD_5);
    if mode == 1 {
        let source = e.mem.u32(base + FIELD_14);
        e.mem.set_u32(base + FIELD_C, VALUE_3);
        for lane in 0..COUNT {
            let word = e.mem.u32((source + FIELD_10) + VALUE_4 * lane);
            e.mem.set_u32((base + FIELD_20) + VALUE_4 * lane, word);
        }
        let low = e.mem.u32(source + FIELD_20);
        e.mem.set_u32(base + FIELD_18, low);
        let high = e.mem.u32(source + FIELD_24);
        e.mem.set_u32(base + FIELD_1C, high);
    }
    this
}

// Typed from 00dfba10
pub fn construct_9(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x50;
    const RECORD: u32 = 0x010c_4dec;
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

// Typed from 00dfbe20
pub fn construct_10(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0xe0;
    const RECORD: u32 = 0x010c_c2fc;
    const FIELD_14: u32 = 0x14;
    const RECORD_2: u32 = 0x010d_f34c;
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

// Typed from 00dfc400
pub fn construct_11(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x140;
    const RECORD: u32 = 0x010d_77d8;
    const FIELD_20: u32 = 0x20;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d2_1de0,
            crate::havok::methods::hkpconstraintatom_initialize_offset(
                e,
                crate::word_as(base + FIELD_20),
                0u32
            )
        );
        e.mem.u32(base)
    })
}

// Typed from 00dfd800
pub fn construct_12(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x5c;
    const FIELD_C: u32 = 0xc;
    const RECORD: u32 = 0x010e_311c;
    const FIELD_20: u32 = 0x20;
    const FIELD_4C: u32 = 0x4c;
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
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_4C), 0u32)
        );
        e.mem.u32(base + FIELD_C)
    })
}

// Typed from 00dfd9b0
pub fn construct_13(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x80;
    const RECORD: u32 = 0x010e_33dc;
    const FIELD_14: u32 = 0x14;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(e, crate::word_as(base + FIELD_14), 0u32)
        );
        e.mem.u32(base)
    })
}

// Typed from 00dfdc40
pub fn hkx_enum_destructor(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const STEP: u32 = 4;
    const STEP_2: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 8;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let base = this.addr();
    let allocator = component_allocator(e);
    let count = e.mem.i32(base + FIELD_C);
    let mut entry = e.mem.u32(base + FIELD_8).wrapping_add(STEP);
    let mut left = count;
    while left > 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c00,
            crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(entry))
        );
        entry = entry.wrapping_add(STEP_2);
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

// Typed from 00dfdfe0
pub fn hk_monitor_stream_color_table_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const STEP: u32 = 8;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const STEP_2: u32 = 3;
    const RECORD: u32 = 0x8000_0000;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let at = this.addr();
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let count = e.mem.i32(at + FIELD_C);
    let mut entry = e.mem.u32(at + FIELD_8);
    for _ in 0..count.max(0) {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c00,
            crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(entry))
        );
        entry = entry.wrapping_add(STEP);
    }
    e.mem.set_u32(at + FIELD_C, 0);
    let capacity = e.mem.u32(at + FIELD_10);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(at + FIELD_8);
        e.vcall(
            allocator,
            SLOT,
            &args![data, (capacity & MASK).wrapping_shl(STEP_2)],
        );
    }
    e.mem.set_u32(at + FIELD_8, 0);
    e.mem.set_u32(at + FIELD_10, RECORD);
    e.mem.set_u32(at, BASE_VTABLE);
}

// Typed from 00dfe210
pub fn hk_bit_field_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 4;
    const SLOT: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    let base = object.addr();
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(base + FIELD_8);
    e.mem.set_u32(base + FIELD_4, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let buffer = e.mem.u32(base);
        let bytes = (capacity & MASK) * STRIDE;
        e.vcall(allocator, SLOT, &args![buffer, bytes]);
    }
    e.mem.set_u32(base + FIELD_8, RECORD);
    e.mem.set_u32(base, 0);
}

// Typed from 00dfe2f0
pub fn construct_14(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 0x80;
    const RECORD: u32 = 0x010c_b864;
    const FIELD_10: u32 = 0x10;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ce_5360,
            crate::havok::fields::return_self_1(e, crate::word_as(base + FIELD_10), 0u32)
        );
        e.mem.u32(base)
    })
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00d6_6080, hkp_world_viewer_base_destruct_2(Ptr) -> u32),
        entry!(0x00d6_8a70, hkpconvexradiusviewer_get_offset(Ptr, u32) -> i32),
        entry!(0x00d6_90d0, hkp_convex_radius_viewer_destruct(Ptr)),
        entry!(0x00d6_9a40, construct_ragdoll_drawer(Ptr) -> Ptr),
        entry!(0x00d6_9a80, destruct_ragdoll_drawer(Ptr)),
        entry!(0x00d6_ae50, construct_3() -> u32),
        entry!(0x00d7_3400, clear_offset(Ptr) -> u32),
        entry!(0x00d7_3410, clear(Ptr) -> Ptr),
        entry!(0x00d7_4e50, hkgpconvexhull_initialize_implementation(Ptr, Ptr) -> Ptr),
        entry!(0x00d7_6990, hkgp_convex_hull_build_indices(Ptr, f32, u8)),
        entry!(0x00d7_71c0, hkgp_convex_hull_build(Ptr, Ptr, i32, Ptr) -> i32),
        entry!(0x00d7_9060, hkgpconvexhull_initialize(u32, Ptr, Ptr) -> Ptr),
        entry!(0x00d8_62a0, hkp_spring_damper_constraint_motor_clone(Ptr) -> Ptr),
        entry!(0x00d8_7600, hkstringmap_query_frame_bytes(Ptr, Ptr, u32) -> u32),
        entry!(0x00d8_7650, hkstringmap_update_frame_bytes(Ptr, Ptr, Ptr) -> u32),
        entry!(0x00d8_7800, hk_cached_hash_map_get_with_default(Ptr, Ptr, u32) -> u32),
        entry!(0x00d8_7820, hk_cached_hash_map_remove(Ptr, Ptr) -> u32),
        entry!(0x00d9_23b0, hkp_collision_dispatcher_update_register_agent3(u32) -> u32),
        entry!(
            0x00d9_42f0,
            hk_cpu_split_simulation_island_job_update_island_call(u32, u32)
        ),
        entry!(0x00d9_76d0, hk_kd_tree_cinfo_hk_kd_tree_cinfo(Ptr) -> Ptr),
        entry!(
            0x00d9_7a10,
            hk_kd_tree_collidable_ray_bundle_caster_get_hit_fractions(Ptr, Ptr)
        ),
        entry!(
            0x00d9_8300,
            hkpkdtreecollidableraycaster_initialize_one_f32(Ptr)
        ),
        entry!(0x00d9_8390, output_array_init_initialize_count(Ptr) -> Ptr),
        entry!(0x00d9_a040, construct_4(Ptr) -> Ptr),
        entry!(0x00d9_c7d0, hkaabbtree_update_offset(Ptr, u32)),
        entry!(0x00d9_e860, hkp_end_of_step_callback_util_construct(Ptr) -> Ptr),
        entry!(0x00d9_ec10, initialize_offset(Ptr, Ptr)),
        entry!(0x00da_0780, construct_5() -> u32),
        entry!(0x00da_07d0, construct_6() -> u32),
        entry!(
            0x00da_6e60,
            update_update_shape_collection_filter(u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x00da_6fd0, hk_list_agent3_initialize(u32)),
        entry!(0x00da_7020, update_register_agent(u32)),
        entry!(0x00da_cca0, hkpgskfagent_update_register_agent(Ptr)),
        entry!(
            0x00da_ccd0,
            hkp_gskf_agent_process_collision_no_tim(Ptr, u32, u32, u32, u32)
        ),
        entry!(0x00db_0920, hkpboxboxmanifold_clear_offset(Ptr) -> Ptr),
        entry!(0x00db_0960, hkp_box_box_manifold_add_point(Ptr, u32, u32, Ptr) -> u32),
        entry!(0x00db_76c0, hkclassenum_query_crc_writer_construct(Ptr) -> u32),
        entry!(0x00db_7790, hkcrc32streamwriter_get_count(u32) -> u32),
        entry!(0x00db_7c40, construct_7() -> u32),
        entry!(0x00db_7cb0, hkversionpatchmanager_get_offset(Ptr) -> u32),
        entry!(0x00db_b4f0, hk_data_world_native_wrap_object(Ptr, u32, u32) -> u32),
        entry!(0x00db_bc60, hk_data_array_native_as_string(Ptr, u32) -> u32),
        entry!(0x00db_c6f0, write_class_name(u32, u32, u32, u32)),
        entry!(0x00db_d8a0, save_context_save_context(Ptr, u32) -> Ptr),
        entry!(0x00db_db10, chase_pointers(u32, u32, u32)),
        entry!(0x00db_edb0, hkbinarytagfilewriter_invoke(Ptr, Ptr, i32)),
        entry!(0x00dc_05b0, hk_binary_tagfile_writer_save(u32, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00dc_1070, hk_version_util_copy_defaults(u32, Ptr, Ptr)),
        entry!(0x00dc_32c0, hk_data_object_util_to_object_with_registry(Ptr, Ptr, Ptr) -> u32),
        entry!(0x00dc_3550, hk_data_object_util_deep_copy_world(Ptr, Ptr) -> u32),
        entry!(0x00dc_3920, hk_map_base_find_key(Ptr, u32, u32) -> u32),
        entry!(0x00dc_3980, hkdataobjectutil_initialize_m_hash_mod(Ptr)),
        entry!(0x00dc_3bd0, hkdataobjectutil_invoke(Ptr, Ptr, i32)),
        entry!(0x00dc_3cc0, hkdataobjectutil_invoke_2(Ptr, Ptr, i32)),
        entry!(0x00dc_5bb0, read_float(u32) -> f32),
        entry!(0x00dc_5d50, tagfile_load(u32, u32, u32, u32) -> u32),
        entry!(0x00dc_8870, hk_data_world_dict_remove_class(Ptr, u32)),
        entry!(0x00dc_abb0, hk_data_class_dict_construct(u32, u32, u32, u32) -> u32),
        entry!(0x00dc_cf40, initialize_count_3(u32, u32)),
        entry!(0x00dc_d310, hkp_mesh_shape_construct(u32, f32, u32) -> u32),
        entry!(
            0x00dc_e7b0,
            hkp_save_contact_points_util_load_contact_points(Ptr, Ptr, Ptr)
        ),
        entry!(0x00dc_ecc0, hkp_physics_system_with_contacts_destruct(Ptr)),
        entry!(0x00dd_4b10, initialize_count_4(u32, u32)),
        entry!(0x00dd_4b40, initialize_count_5(u32, u32)),
        entry!(0x00dd_4c70, initialize_count_6(u32, u32)),
        entry!(0x00dd_50f0, initialize_default_value(u32, u32)),
        entry!(0x00dd_5150, initialize_count_7(u32, u32)),
        entry!(0x00dd_5170, initialize_count_8(u32, u32)),
        entry!(
            0x00dd_5260,
            hkp_mopp_shape_mediator_split_primitive(Ptr, Ptr, u32, u32, u32, Ptr)
        ),
        entry!(
            0x00dd_5630,
            hkp_mopp_cached_shape_mediator_split_primitive(Ptr, Ptr, u32, u32, u32, Ptr)
        ),
        entry!(
            0x00dd_5cd0,
            hkp_mopp_cached_shape_mediator_set_splitting_plane_directions(Ptr, Ptr, u32)
        ),
        entry!(0x00dd_7110, hkfreelist_construct(Ptr) -> Ptr),
        entry!(0x00dd_7200, hkfreelist_update_offset(Ptr)),
        entry!(0x00dd_74b0, hk_free_list_construct(Ptr, u32, u32, u32, u32) -> u32),
        entry!(0x00dd_94c0, hk_process_factory_destructor(Ptr)),
        entry!(0x00dd_a6b0, hk_o_archive_invoke_archive_write_32(u32, u32)),
        entry!(
            0x00dd_a7c0,
            hk_o_archive_invoke_archive_write_32_2(u32, u32)
        ),
        entry!(
            0x00dd_ac00,
            hkdisplayserializeistream_update_frame_bytes(Ptr, Ptr)
        ),
        entry!(0x00dd_b600, hkinspectprocess_construct(Ptr, u32) -> Ptr),
        entry!(0x00dd_fc30, hkp_shape_display_builder_get_current_raw_geometry(Ptr, Ptr) -> u32),
        entry!(
            0x00de_4420,
            hkp_convex_radius_builder_build_display_geometries(Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00de_8090,
            hkp_ball_socket_drawer_draw_constraint(Ptr, u32, u32, u32, u32)
        ),
        entry!(0x00de_efd0, hkp_pulley_constraint_data_construct(Ptr) -> Ptr),
        entry!(0x00df_7d00, initialize_offset_2(Ptr, Ptr)),
        entry!(0x00df_8d60, hkpcpuworldraycastjob_query_offset(Ptr, Ptr, u32) -> f32),
        entry!(0x00df_8db0, hkpcpuworldraycastjob_query_offset_2(Ptr, Ptr) -> f32),
        entry!(0x00df_8dd0, hkpcpuworldraycastjob_query_offset_3(Ptr, Ptr) -> f32),
        entry!(0x00df_b2d0, construct_8(Ptr, u32) -> Ptr),
        entry!(0x00df_ba10, construct_9() -> u32),
        entry!(0x00df_be20, construct_10() -> u32),
        entry!(0x00df_c400, construct_11() -> u32),
        entry!(0x00df_d800, construct_12() -> u32),
        entry!(0x00df_d9b0, construct_13() -> u32),
        entry!(0x00df_dc40, hkx_enum_destructor(Ptr)),
        entry!(0x00df_dfe0, hk_monitor_stream_color_table_destruct(Ptr)),
        entry!(0x00df_e210, hk_bit_field_cleanup_loaded_object(Ptr)),
        entry!(0x00df_e2f0, construct_14() -> u32),
    ]
}
