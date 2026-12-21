use super::components::{component_allocator, component_increment, component_release_reference};
use crate::native::Real;
use engine_core::x87::x87_step;
use engine_core::{args, entry, AbiFn, Engine, Ptr};

fn component_push_word(e: &mut Engine, array: u32, value: u32) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 4;
    const STRIDE: u32 = 4;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let count = e.mem.u32(array + FIELD_4);
    if count == (e.mem.u32(array + FIELD_8) & MASK) {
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
    let count = e.mem.u32(array + FIELD_4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(count.wrapping_mul(STRIDE)), value);
    e.mem.set_u32(array + FIELD_4, count.wrapping_add(1));
}

fn component_construct_in_place(e: &mut Engine, object: u32) {
    const VTABLE_ACTION: u32 = 0x0102_016c;
    const FIELD_C: u32 = 0xc;
    const COUNT_ACTION: u32 = 0x0126_8154;
    const VTABLE_UNARY_ACTION: u32 = 0x0102_009c;
    const COUNT_UNARY_ACTION: u32 = 0x0126_8118;
    const VTABLE_MOUSE_SPRING_ACTION: u32 = 0x0101_ffcc;
    const COUNT_MOUSE_SPRING_ACTION: u32 = 0x0126_8124;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(object))
    );
    e.mem.set_u32(object, VTABLE_ACTION);
    e.mem.set_u32(object + FIELD_C, 0);
    component_increment(e, COUNT_ACTION);
    e.mem.set_u32(object, VTABLE_UNARY_ACTION);
    component_increment(e, COUNT_UNARY_ACTION);
    e.mem.set_u32(object, VTABLE_MOUSE_SPRING_ACTION);
    component_increment(e, COUNT_MOUSE_SPRING_ACTION);
}

fn component_construct_in_place_2(e: &mut Engine, object: u32) {
    const VTABLE_SHAPE: u32 = 0x0103_0bf4;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const COUNT_SHAPE: u32 = 0x0126_80f8;
    const VTABLE_COLLECTION: u32 = 0x010c_44e4;
    const COUNT_COLLECTION: u32 = 0x0126_86d0;
    const VTABLE_LIST_SHAPE: u32 = 0x010c_485c;
    const COUNT_LIST_SHAPE: u32 = 0x0126_81a0;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(object))
    );
    e.mem.set_u32(object, VTABLE_SHAPE);
    e.mem.set_u32(object + FIELD_C, 0);
    e.mem.set_u32(object + FIELD_10, 0);
    component_increment(e, COUNT_SHAPE);
    e.mem.set_u32(object, VTABLE_COLLECTION);
    component_increment(e, COUNT_COLLECTION);
    e.mem.set_u32(object, VTABLE_LIST_SHAPE);
    component_increment(e, COUNT_LIST_SHAPE);
}

pub(crate) fn component_swap_word(e: &mut Engine, address: u32) {
    let word = e.mem.u32(address);
    e.mem.set_u32(address, word.swap_bytes());
}

fn component_collidable_half_radius(e: &mut Engine, collidable: u32) -> f32 {
    const FIELD_78: u32 = 0x78;
    const FIELD_8: u32 = 8;
    const HALF_DOUBLE: u32 = 0x0101_1588;
    let owner = e.mem.u32(collidable + FIELD_78);
    let radius = f64::from(engine_core::x87::x87_quiet(e.mem.f32(owner + FIELD_8)));
    crate::native::to_float(radius * e.mem.f64(HALF_DOUBLE))
}

fn component_construct_in_place_3(e: &mut Engine, object: u32) {
    const VTABLE_CONSTRAINT: u32 = 0x0108_febc;
    const FIELD_C: u32 = 0xc;
    const COUNT_CONSTRAINT: u32 = 0x0126_8188;
    const VTABLE_MALLEABLE: u32 = 0x010c_81ac;
    const COUNT_MALLEABLE: u32 = 0x0126_830c;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(object))
    );
    e.mem.set_u32(object, VTABLE_CONSTRAINT);
    e.mem.set_u32(object + FIELD_C, 0);
    component_increment(e, COUNT_CONSTRAINT);
    e.mem.set_u32(object, VTABLE_MALLEABLE);
    component_increment(e, COUNT_MALLEABLE);
}

fn component_slot_address(e: &mut Engine, this: Ptr, slot: u32) -> u32 {
    const SLOT_SIZE: u32 = 0x10;
    e.mem
        .u32(this.addr())
        .wrapping_add(slot.wrapping_mul(SLOT_SIZE))
}

fn component_make_empty(e: &mut Engine, address: u32) {
    const FIELD_4: u32 = 4;
    e.mem.set_u32(address, u32::MAX);
    e.mem.set_u32(address + FIELD_4, u32::MAX);
}

fn component_construct_in_place_4(e: &mut Engine, object: u32) {
    const VTABLE_SHAPE: u32 = 0x0103_0bf4;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const COUNT_SHAPE: u32 = 0x0126_80f8;
    const VTABLE_SPHERE_REP_SHAPE: u32 = 0x0103_0b0c;
    const COUNT_SPHERE_REP_SHAPE: u32 = 0x0126_8274;
    const VTABLE_MULTI_SPHERE_SHAPE: u32 = 0x0106_6c5c;
    const COUNT_MULTI_SPHERE_SHAPE: u32 = 0x0126_83dc;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(object))
    );
    e.mem.set_u32(object, VTABLE_SHAPE);
    e.mem.set_u32(object + FIELD_C, 0);
    e.mem.set_u32(object + FIELD_10, 0);
    component_increment(e, COUNT_SHAPE);
    e.mem.set_u32(object, VTABLE_SPHERE_REP_SHAPE);
    component_increment(e, COUNT_SPHERE_REP_SHAPE);
    e.mem.set_u32(object, VTABLE_MULTI_SPHERE_SHAPE);
    component_increment(e, COUNT_MULTI_SPHERE_SHAPE);
}

fn component_construct_in_place_5(e: &mut Engine, object: u32) {
    const VTABLE_ACTION: u32 = 0x0102_016c;
    const FIELD_C: u32 = 0xc;
    const COUNT_ACTION: u32 = 0x0126_8154;
    const VTABLE_BINARY_ACTION: u32 = 0x010c_5ef4;
    const COUNT_BINARY_ACTION: u32 = 0x0126_8194;
    const VTABLE_SPRING_ACTION: u32 = 0x010c_955c;
    const COUNT_SPRING_ACTION: u32 = 0x0126_85ac;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(object))
    );
    e.mem.set_u32(object, VTABLE_ACTION);
    e.mem.set_u32(object + FIELD_C, 0);
    component_increment(e, COUNT_ACTION);
    e.mem.set_u32(object, VTABLE_BINARY_ACTION);
    component_increment(e, COUNT_BINARY_ACTION);
    e.mem.set_u32(object, VTABLE_SPRING_ACTION);
    component_increment(e, COUNT_SPRING_ACTION);
}

fn component_construct_in_place_6(e: &mut Engine, object: u32) {
    const VTABLE_ACTION: u32 = 0x0102_016c;
    const FIELD_C: u32 = 0xc;
    const COUNT_ACTION: u32 = 0x0126_8154;
    const VTABLE_UNARY_ACTION: u32 = 0x0102_009c;
    const COUNT_UNARY_ACTION: u32 = 0x0126_8118;
    const VTABLE_MOTOR_ACTION: u32 = 0x010c_9634;
    const COUNT_MOTOR_ACTION: u32 = 0x0126_85b8;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(object))
    );
    e.mem.set_u32(object, VTABLE_ACTION);
    e.mem.set_u32(object + FIELD_C, 0);
    component_increment(e, COUNT_ACTION);
    e.mem.set_u32(object, VTABLE_UNARY_ACTION);
    component_increment(e, COUNT_UNARY_ACTION);
    e.mem.set_u32(object, VTABLE_MOTOR_ACTION);
    component_increment(e, COUNT_MOTOR_ACTION);
}

// Typed from 00c661a0
pub fn bhk_memory_allocator_block_free(e: &mut Engine, _this: Ptr, block: Ptr, _unused_1: u32) {
    const HEAP_SINGLETON: u32 = 0x011f_6238;
    if !block.is_null() {
        let padding = u32::from(e.mem.u8(block.addr() - 1));
        e.call(
            0x00aa_4060,
            &args![HEAP_SINGLETON, block.addr().wrapping_sub(padding)],
        );
    }
}

// Typed from 00c661d0
pub fn bhk_world_set_update_mode(e: &mut Engine, mode: u32) {
    const VALUE: u32 = 2;
    const GLOBAL_WORLD_MODE: u32 = 0x011a_fe5c;
    let value = match mode {
        0 => 1u32,
        _ => VALUE,
    };
    e.mem.set_u32(GLOBAL_WORLD_MODE, value);
}

// Typed from 00c66570
pub fn bhk_on_startup_callback_invoke(e: &mut Engine) {
    const FIELD_2B4: u32 = 0x2b4;
    const VALUE: u32 = 0x10;
    const GLOBAL: u32 = 0x0126_8450;
    const SLOT: u32 = 8;
    let tls = e.tls();
    let previous = e.mem.u32(tls + FIELD_2B4);
    e.mem.set_u32(tls + FIELD_2B4, VALUE);
    let callback = Ptr::<()>::new(e.mem.u32(GLOBAL));
    if !callback.is_null() {
        e.vcall(callback.addr(), SLOT, &args![1u32]);
    }
    e.mem.set_u32(tls + FIELD_2B4, previous);
}

// Typed from 00c66670
pub fn bhk_world_shutdown(e: &mut Engine) {
    const FIELD_2B4: u32 = 0x2b4;
    const VALUE: u32 = 0x10;
    const GLOBAL: u32 = 0x0126_77a8;
    const GLOBAL_2: u32 = 0x0126_77d0;
    const HEAP_SINGLETON: u32 = 0x011f_6238;
    const GLOBAL_3: u32 = 0x0126_77d4;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 3;
    const SLOT_2: u32 = 0;
    let tls = e.tls();
    let saved_tls = e.mem.u32(tls + FIELD_2B4);
    e.mem.set_u32(tls + FIELD_2B4, VALUE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_6570,
        crate::havok::world_shapes::bhk_on_startup_callback_invoke(e); inline);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_d340,
        crate::havok::character_controller::fn_00c6d340(e)
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_d3c0,
        crate::havok::character_controller::fn_00c6d3c0(e)
    );
    let collision_filter = Ptr::<()>::new(e.mem.u32(GLOBAL));
    if !collision_filter.is_null() {
        e.call(0x00c9_05b0, &args![collision_filter]);
        e.mem.set_u32(GLOBAL, 0u32);
    }
    let data = Ptr::<()>::new(e.mem.u32(GLOBAL_2));
    if !data.is_null() {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_f430,
            crate::havok::operations::setting_t_destruct(e, crate::word_as(data))
        );
        e.call(0x00aa_4060, &args![HEAP_SINGLETON, data]);
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_bcb0, crate::havok::binary_serialization::hkbasesystem_group::shutdown_does_nothing_unless_started(e));
    let callback = Ptr::<()>::new(e.mem.u32(GLOBAL_3));
    e.vcall(callback.addr(), SLOT, &args![ARGUMENT]);
    e.vcall(callback.addr(), SLOT_2, &args![0u32]);
    e.mem.set_u32(GLOBAL_3, 0u32);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_bfb0,
        crate::havok::fields::hkmemorysystem_write_memory_system_instance(e, 0u32)
    );
    e.mem.set_u32(tls + FIELD_2B4, saved_tls);
}

// Typed from 00c66c90
pub fn bhk_world_init(e: &mut Engine, this: Ptr, cinfo: Ptr) {
    const FIELD_2B4: u32 = 0x2b4;
    const VALUE: u32 = 0x10;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x360;
    const FIELD_4: u32 = 4;
    const VALUE_2: u16 = 0x360;
    const STEP: u32 = 0xf0;
    const ARGUMENT_2: u32 = 0x0001_11d4;
    const HAVOK_WORLD_VTABLE: u32 = 0x010c_3bc4;
    const FIELD_350: u32 = 0x350;
    const GLOBAL: u32 = 0x0126_77a8;
    const SLOT_2: u32 = 0x8c;
    const SLOT_3: u32 = 0xbc;
    const SLOT_4: u32 = 0x94;
    const FIELD_80: u32 = 0x80;
    let tls = e.tls();
    let saved_tls = e.mem.u32(tls + FIELD_2B4);
    e.mem.set_u32(tls + FIELD_2B4, VALUE);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let havok_world = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(havok_world + FIELD_4, VALUE_2);
    let cinfo_base = if cinfo.is_null() {
        Ptr::<()>::NULL
    } else {
        Ptr::<()>::new(cinfo.addr() - STEP)
    };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_5a80,
        crate::havok::hkpworld_l::construct(
            e,
            crate::word_as(havok_world),
            crate::word_as(cinfo_base),
            crate::word_as(ARGUMENT_2)
        )
    );
    e.mem.set_u32(havok_world, HAVOK_WORLD_VTABLE);
    e.mem.set_u32(havok_world + FIELD_350, 0);
    let filter = e.mem.u32(GLOBAL);
    if filter != 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_77c0, crate::havok::hkpworld_h::set_collision_filter(e, crate::word_as(havok_world), crate::word_as(filter), 1u8, 0u32, 1u32); words havok_world, filter, 1u32, 0u32, 1u32);
    }
    e.vcall(this.addr(), SLOT_2, &args![havok_world]);
    e.call(0x00c9_05b0, &args![havok_world]);
    e.vcall(this.addr(), SLOT_3, &args![cinfo]);
    let world = e.vcall(this.addr(), SLOT_4, &args![]).u32();
    if world != 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_fd20, crate::havok::box_contacts::hkpagentregisterutil_service::hkp_agent_register_util_register_all_agents(e,crate::word_as(e.mem.u32(world + FIELD_80))));
    }
    e.mem.set_u32(tls + FIELD_2B4, saved_tls);
}

// Typed from 00c66e70
pub fn bhk_world_kill_cinfo(e: &mut Engine, this: Ptr, destroy: u8) {
    const FIELD_2B4: u32 = 0x2b4;
    const VALUE: u32 = 0x10;
    const P_INFO: u32 = 0xc;
    const STEP: u32 = 0xf0;
    const SLOT: u32 = 0;
    let tls = e.tls();
    let saved_tls = e.mem.u32(tls + FIELD_2B4);
    e.mem.set_u32(tls + FIELD_2B4, VALUE);
    if destroy != 0 {
        let info = Ptr::<()>::new(e.mem.u32(this.byte_add(P_INFO).addr()));
        if !info.is_null() {
            let base = info.addr() - STEP;
            e.vcall(base, SLOT, &args![1u32]);
        }
        e.mem
            .set_u32(this.byte_add(P_INFO).addr(), (Ptr::<()>::NULL).addr());
    }
    e.mem.set_u32(tls + FIELD_2B4, saved_tls);
}

// Typed from 00c68750
pub fn bhkworld_update_global(e: &mut Engine, this: Ptr, input: Ptr) {
    const GLOBAL: u32 = 0x0126_77d8;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FRAME_BYTES: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    let scale = e.mem.f32(GLOBAL);
    let x = e.mem.f32(input.addr()) * scale;
    let y = (e.mem.f32(input.addr() + FIELD_4)) * scale;
    let z = scale * (e.mem.f32(input.addr() + FIELD_8));
    e.with_stack(FRAME_BYTES, |e, vector| {
        e.mem.set_f32(vector.addr(), x);
        e.mem.set_f32(vector.addr() + FIELD_4, y);
        e.mem.set_f32(vector.addr() + FIELD_8, z);
        e.mem.set_f32(vector.addr() + FIELD_C, 0.0f32);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_6c00, crate::havok::world_queries::bhk_world_shift_broad_phase(e, crate::word_as(this), crate::word_as(vector)); inline);
    });
}

// Typed from 00c6b070
pub fn bhk_world_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const HEAP_SINGLETON: u32 = 0x011f_6238;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_aca0, crate::havok::world_queries::destroy_world(e, crate::word_as(this)); inline);
    if ((flags & 1) != 0) && (!this.is_null()) {
        let padding = u32::from(e.mem.u8(this.addr() - 1));
        e.call(
            0x00aa_4060,
            &args![HEAP_SINGLETON, this.addr().wrapping_sub(padding)],
        );
    }
    this
}

// Typed from 00c6c3d0
pub fn bhk_ni_collision_object_synchronize(e: &mut Engine, node: Ptr, argument: u32) {
    const THREAD_SYNCHRONIZE_ARGUMENT: u32 = 0x2c0;
    let word = e.tls() + THREAD_SYNCHRONIZE_ARGUMENT;
    let previous = e.mem.u32(word);
    e.mem.set_u32(word, argument);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_c110, crate::havok::shape_resources::bhk_ni_collision_object_synchronize_rec(e, crate::word_as(node), crate::word_as(0u32)); inline);
    e.mem.set_u32(word, previous);
}

// Typed from 00c6c720
pub fn flt_min_initialize_step(e: &mut Engine, this: Ptr, index: u32, value: f32) {
    const STEP: u32 = 0x50;
    const STRIDE: u32 = 4;
    const UNSET_SLOT: u32 = 0x0102_efc4;
    const HALF: u32 = 0x0101_1588;
    let slot = this
        .addr()
        .wrapping_add(STEP)
        .wrapping_add(index.wrapping_mul(STRIDE));
    let unset = e.mem.f32(UNSET_SLOT);
    let old = e.mem.f32(slot);
    if old == unset {
        e.mem.set_f32(slot, engine_core::x87::x87_quiet(value));
        return;
    }
    let sum = crate::native::to_float(f64::from(old) + f64::from(value));
    let half = e.mem.f64(HALF);
    e.mem
        .set_f32(slot, crate::native::to_float(f64::from(sum) * half));
}

// Typed from 00c74550
pub fn initialize_wind_strength_limit(e: &mut Engine, strength: f32, phase: f32) {
    const WIND_STRENGTH_LIMIT: u32 = 0x011b_02dc;
    const WIND_STRENGTH: u32 = 0x0126_7c14;
    const WIND_PHASE: u32 = 0x0126_7c18;
    let limit = e.mem.u32(WIND_STRENGTH_LIMIT);
    let product =
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(limit),
        ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(strength.to_bits())))
        .wide();
    e.mem
        .set_u32(WIND_STRENGTH, crate::native::to_float(product).to_bits());
    e.mem.set_u32(
        WIND_PHASE,
        engine_core::x87::x87_quiet_bits(phase.to_bits()),
    );
}

// Typed from 00c75100
pub fn bhkragdollcontroller_destruct(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0;
    let (word, saved) = super::actions::enter_scope(e);
    let object = e.mem.u32(this.addr());
    if object != 0 {
        e.vcall(object, SLOT, &args![1u32]);
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00c75ad0
pub fn bhkragdollcontroller_initialize_offset(e: &mut Engine, this: Ptr, settings: Ptr) {
    const FIELD_2A4: u32 = 0x2a4;
    const FIELD_18: u32 = 0x18;
    const FIELD_28C: u32 = 0x28c;
    const FIELD_28D: u32 = 0x28d;
    const FIELD_4C: u32 = 0x4c;
    const FROM: u32 = 8;
    const TO: u32 = 4;
    const FROM_2: u32 = 0x1c;
    const TO_2: u32 = 8;
    const FROM_3: u32 = 0x14;
    const TO_3: u32 = 0xc;
    const FROM_4: u32 = 0x10;
    const TO_4: u32 = 0x10;
    const FROM_5: u32 = 0xc;
    const TO_5: u32 = 0x14;
    const FROM_6: u32 = 0x30;
    const TO_6: u32 = 0x18;
    const FROM_7: u32 = 0x34;
    const TO_7: u32 = 0x1c;
    const FROM_8: u32 = 0x18;
    const TO_8: u32 = 0x20;
    const FROM_9: u32 = 0x20;
    const TO_9: u32 = 0x24;
    const FROM_10: u32 = 0x24;
    const TO_10: u32 = 0x28;
    const FROM_11: u32 = 0x28;
    const TO_11: u32 = 0x2c;
    const FROM_12: u32 = 0x2c;
    let base = this.addr();
    let block = settings.addr();
    let owner = e.mem.u32(base + FIELD_2A4);
    e.mem.set_u32(owner + FIELD_18, block);
    e.mem.set_u8(base + FIELD_28C, 1);
    let first = e.mem.u8(block);
    e.mem.set_u8(base + FIELD_28D, first);
    let target = e.mem.u32(e.mem.u32(base + FIELD_4C));
    for (to, from) in [
        (0, FROM),
        (TO, FROM_2),
        (TO_2, FROM_3),
        (TO_3, FROM_4),
        (TO_4, FROM_5),
        (TO_5, FROM_6),
        (TO_6, FROM_7),
        (TO_7, FROM_8),
        (TO_8, FROM_9),
        (TO_9, FROM_10),
        (TO_10, FROM_11),
        (TO_11, FROM_12),
    ] {
        super::entity_simulation::component_copy_quiet(e, block + from, target + to);
    }
}

// Typed from 00c76240
pub fn bhk_ragdoll_share_data_destruct(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x010c_4b74;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const LIMIT: u32 = 0xc;
    const SLOT: u32 = 0;
    const FIELD_1C: u32 = 0x1c;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    let object = this.addr();
    e.mem.set_u32(object, RECORD);
    for offset in [FIELD_8, FIELD_C, FIELD_10, FIELD_14] {
        let held = e.mem.u32(object + offset);
        if held == 0 {
            continue;
        }
        if offset == LIMIT {
            e.vcall(held, SLOT, &args![1u32]);
        } else {
            e.call(0x00c9_05b0, &args![held]);
        }
    }
    let block = e.mem.u32(object + FIELD_1C);
    if block != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_5100,
            crate::havok::world_shapes::bhkragdollcontroller_destruct(
                e,
                crate::word_as(Ptr::<()>::new(block))
            ); inline);
        let distance = u32::from(e.mem.u8(block.wrapping_sub(1)));
        e.call(
            0x00aa_4060,
            &args![MEMORY_MANAGER, block.wrapping_sub(distance)],
        );
    }
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3d0, crate::nimain::object::destruct(e, crate::word_as(this)); registers this);
}

// Typed from 00c7de30
pub fn bhk_ragdoll_controller_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_d900, crate::havok::ragdoll_motion::destroy_controller_members(e, crate::word_as(this)); inline);
    if ((flags & 1) != 0) && (this.addr() != 0) {
        let pad = u32::from(e.mem.u8(this.addr().wrapping_sub(1)));
        e.call(
            0x00aa_4060,
            &args![MEMORY_MANAGER, this.addr().wrapping_sub(pad)],
        );
    }
    this
}

// Typed from 00c7fc20
pub fn bs_simple_array_av_level_allocate(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    const POOL_OBJECT: u32 = 0x011f_6238;
    const STRIDE: u32 = 8;
    e.call(0x00aa_3e40, &args![POOL_OBJECT, count.wrapping_mul(STRIDE)])
        .u32()
}

// Typed from 00c7fc40
pub fn bs_simple_array_av_level_reallocate(
    e: &mut Engine,
    _this: Ptr,
    block: u32,
    count: u32,
) -> u32 {
    const POOL_OBJECT: u32 = 0x011f_6238;
    const STRIDE: u32 = 8;
    e.call(
        0x00aa_4150,
        &args![POOL_OBJECT, block, count.wrapping_mul(STRIDE)],
    )
    .u32()
}

// Typed from 00c809e0
pub fn bhkutilfunctions_update_in_order(e: &mut Engine, node: Ptr, array: Ptr) {
    let found = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_fb50, crate::havok::world_queries::visit_filter_chain(e, crate::word_as(node)); inline)).u32();
    component_push_word(e, array.addr(), found);
}

// Typed from 00c84ec0
pub fn bhk_shape_can_share(e: &mut Engine, _this: Ptr, other: Ptr) -> bool {
    const VALUE: u32 = 0x10;
    const CONSTANT: u32 = 0x011a_9490;
    const CONSTANT_2: u32 = 0x011a_9494;
    const CONSTANT_3: u32 = 0x011a_9498;
    const FIELD_4: u32 = 4;
    let mut offset = VALUE;
    for constant in [CONSTANT, CONSTANT_2, CONSTANT_3] {
        if (e.mem.f32(other.addr() + offset)) != e.mem.f32(constant) {
            return false;
        }
        offset += FIELD_4;
    }
    true
}

// Typed from 00c85660
pub fn hk_memory_router_aligned_free(e: &mut Engine, router: u32, block: u32) {
    const STEP: u32 = 0xc;
    const STEP_2: u32 = 0x10;
    const STEP_3: u32 = 8;
    const SLOT: u32 = 8;
    if block == 0 {
        return;
    }
    let size = e.mem.u32(block.wrapping_sub(STEP)).wrapping_add(STEP_2);
    let start = block.wrapping_sub(e.mem.u32(block.wrapping_sub(STEP_3)));
    e.mem.set_u32(block.wrapping_sub(STEP_2), 0);
    e.vcall(router, SLOT, &args![start, size]);
}

// Typed from 00c856c0
pub fn hk_memory_router_easy_free(e: &mut Engine, router: u32, block: u32) {
    const STEP: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    if block == 0 {
        return;
    }
    let start = block.wrapping_sub(STEP);
    let size = e.mem.u32(start + FIELD_4).wrapping_add(STEP);
    e.mem.set_u32(start, 0);
    e.vcall(router, SLOT, &args![start, size]);
}

// Typed from 00c86610
pub fn hkp_motion_get_motion_state_and_velocities_and_deactivation_type(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
) {
    const MOTION_STATE: u32 = 0x10;
    const LIMIT: u32 = 0x20;
    const STRIDE: u32 = 4;
    const FIELD_D0: u32 = 0xd0;
    const FIELD_9: u32 = 9;
    let from = Ptr::<()>::new(this.addr() + MOTION_STATE);
    let to = Ptr::<()>::new(other.addr() + MOTION_STATE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_6660,
        crate::havok::world_shapes::hk_motion_state_assign(e, crate::word_as(to), crate::word_as(from)); inline);
    for offset in (0..LIMIT).step_by(STRIDE as usize) {
        let word = e.mem.u32((this.addr() + FIELD_D0) + offset);
        e.mem.set_u32((other.addr() + FIELD_D0) + offset, word);
    }
    let byte = e.mem.u8(this.addr() + FIELD_9);
    e.mem.set_u8(other.addr() + FIELD_9, byte);
}

// Typed from 00c86660
pub fn hk_motion_state_assign(e: &mut Engine, this: Ptr, source: Ptr) {
    const LIMIT: u32 = 0xa0;
    const STRIDE: u32 = 4;
    const FIELD_A0: u32 = 0xa0;
    const FIELD_A4: u32 = 0xa4;
    const FIELD_A8: u32 = 0xa8;
    const FIELD_AC: u32 = 0xac;
    const FIELD_AD: u32 = 0xad;
    const FIELD_AE: u32 = 0xae;
    let (to, from) = (this.addr(), source.addr());
    for offset in (0..LIMIT).step_by(STRIDE as usize) {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
    for offset in [FIELD_A0, FIELD_A4, FIELD_A8] {
        let bits = engine_core::x87::x87_quiet_bits(e.mem.u32(from + offset));
        e.mem.set_u32(to + offset, bits);
    }
    for offset in [FIELD_AC, FIELD_AD, FIELD_AE] {
        let byte = e.mem.u8(from + offset);
        e.mem.set_u8(to + offset, byte);
    }
}

// Typed from 00c86de0
pub fn bhkmousespringaction_initialize_globals(e: &mut Engine) -> u32 {
    const ARGUMENT: u32 = 0x10;
    let object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    if object == 0 {
        return 0;
    }
    component_construct_in_place(e, object);
    object
}

// Typed from 00c87010
pub fn bhk_mouse_spring_action_create_clone(e: &mut Engine, this: Ptr, process_info: u32) -> u32 {
    const ARGUMENT: u32 = 0x10;
    let (word, saved) = super::actions::enter_scope(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    let clone = if block != 0 {
        component_construct_in_place(e, block);
        block
    } else {
        0u32
    };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_6800,
        crate::havok::unary_action::copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(process_info)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00c871c0
pub fn bhkmousespringaction_update_pool_free(e: &mut Engine, this: Ptr, flag: u32) {
    const FIELD_C: u32 = 0xc;
    const POOL_OBJECT: u32 = 0x011f_6238;
    let (word, saved) = super::actions::enter_scope(e);
    if (flag.to_le_bytes()[0]) != 0 {
        let info = e.mem.u32(this.addr() + FIELD_C);
        if info != 0 {
            let pad = u32::from(e.mem.u8(info.wrapping_sub(1)));
            e.call(0x00aa_4060, &args![POOL_OBJECT, info.wrapping_sub(pad)]);
        }
        e.mem.set_u32(this.addr() + FIELD_C, 0);
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00c87260
pub fn bhk_mouse_spring_action_init(e: &mut Engine, this: Ptr, info: u32) {
    const ARGUMENT: u32 = 0x60;
    const FIELD_4: u32 = 4;
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_38: u32 = 0x38;
    const FRAME_BYTES: u32 = 0x20;
    const FIELD_10: u32 = 0x10;
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    const FIELD_20: u32 = 0x20;
    const SLOT: u32 = 0x8c;
    const SLOT_2: u32 = 0xbc;
    let me = this.addr();
    let (word, saved) = super::actions::enter_scope(e);
    let block = super::allocator_tables::component_allocate_sized(e, ARGUMENT);
    let hk_object = e.mem.u32(info + FIELD_4);
    let first = engine_core::x87::x87_quiet_bits(e.mem.u32(info + FIELD_30));
    let second = engine_core::x87::x87_quiet_bits(e.mem.u32(info + FIELD_34));
    let third = engine_core::x87::x87_quiet_bits(e.mem.u32(info + FIELD_3C));
    let force = engine_core::x87::x87_quiet_bits(e.mem.u32(info + FIELD_38));
    let action = e.with_stack(FRAME_BYTES, |e, vectors| {
        let second_vector = vectors.addr() + FIELD_10;
        for lane in 0..COUNT {
            let low = e.mem.u32((info + FIELD_10) + VALUE * lane);
            let high = e.mem.u32((info + FIELD_20) + VALUE * lane);
            e.mem.set_u32(vectors.addr() + VALUE * lane, low);
            e.mem.set_u32(second_vector + VALUE * lane, high);
        }
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_b560, crate::havok::mopp_compilation::hkpmousespringaction_collection::hkp_mouse_spring_action_hkp_mouse_spring_action_ov2(e,crate::word_as(block),crate::word_as(vectors),crate::word_as(second_vector),crate::word_as(first),crate::word_as(second),crate::word_as(third),crate::word_as(hk_object),crate::word_as(0u32)); registers block,
                vectors,
                second_vector,
                first,
                second,
                third,
                hk_object,
                0u32)
        .u32()
    });
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_b1b0,
        crate::havok::methods::hkp_mouse_spring_action_set_max_relative_force(
            e,
            crate::word_as(action),
            crate::word_as(force)
        )
    );
    e.vcall(me, SLOT, &args![action]);
    e.call(0x00c9_05b0, &args![action]);
    e.vcall(me, SLOT_2, &args![info]);
    e.mem.set_u32(word, saved);
}

// Typed from 00c877b0
pub fn bhk_serializable_destructor(e: &mut Engine, this: Ptr) {
    const SERIALIZABLE_VTABLE: u32 = 0x0102_023c;
    const SCOPE_WORD: u32 = 0x2b4;
    const VALUE: u32 = 0x10;
    const P_INFO: u32 = 0xc;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    e.mem.set_u32(this.addr(), SERIALIZABLE_VTABLE);
    let thread = e.tls();
    let saved = e.mem.u32(thread + SCOPE_WORD);
    e.mem.set_u32(thread + SCOPE_WORD, VALUE);
    let cinfo = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_INFO).addr()))).addr();
    e.call(0x00aa_4060, &args![MEMORY_MANAGER, cinfo]);
    e.mem
        .set_u32(this.byte_add(P_INFO).addr(), (Ptr::<()>::new(0)).addr());
    e.mem.set_u32(thread + SCOPE_WORD, saved);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7d20,
        crate::havok::world_shapes::bhk_ref_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 00c878c0
pub fn bhk_serializable_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    const SCOPE_WORD: u32 = 0x2b4;
    const VALUE: u32 = 0x10;
    const CLASS_RTTI: u32 = 0x0126_8134;
    const FIELD_A: u32 = 0xa;
    const FIELD_8: u32 = 8;
    const FIELD_E: u32 = 0xe;
    const FRAME_BYTES: u32 = 4;
    let thread = e.tls();
    let saved = e.mem.u32(thread + SCOPE_WORD);
    e.mem.set_u32(thread + SCOPE_WORD, VALUE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7de0,
        crate::havok::rigid_body_serialization::bhkrefobject_sdk::bhk_ref_object_get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let name = e.mem.u32(CLASS_RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(name)); registers name).u32();
    let array = strings.addr();
    let size = u32::from(e.mem.u16(array + FIELD_A));
    if size >= u32::from(e.mem.u16(array + FIELD_8)) {
        let grow_by = u32::from(e.mem.u16(array + FIELD_E));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_ad30,
            crate::ai::run_0096ad00::fn_0096ad30(
                e,
                crate::word_as(array),
                crate::word_as(grow_by + size)
            )
        );
    }
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        engine_core::typed_call!(
            crate::process::FAMILY,
            0x0096_ae90,
            crate::process::array::set_element(
                e,
                crate::word_as(array),
                crate::word_as(size),
                crate::word_as(slot)
            )
        );
    });
    e.mem.set_u32(thread + SCOPE_WORD, saved);
}

// Typed from 00c87c90
pub fn bhk_ref_object_link(e: &mut Engine, this: Ptr, add: u8) {
    const FIELD_8: u32 = 8;
    let (word, saved) = super::actions::enter_scope(e);
    let object = e.mem.u32(this.addr() + FIELD_8);
    if object != 0 {
        if add != 0 {
            e.call(0x00c9_0510, &args![object]);
        } else {
            e.call(0x00c9_05b0, &args![object]);
        }
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00c87d20
pub fn bhk_ref_object_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE_REF_OBJECT: u32 = 0x010c_5b54;
    const FIELD_8: u32 = 8;
    e.mem.set_u32(this.addr(), VTABLE_REF_OBJECT);
    let (word, saved) = super::actions::enter_scope(e);
    let object = e.mem.u32(this.addr() + FIELD_8);
    if object != 0 {
        e.call(0x00c9_05b0, &args![object]);
    }
    e.mem.set_u32(word, saved);
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3d0, crate::nimain::object::destruct(e, crate::word_as(this)); registers this);
}

// Typed from 00c87fc0
pub fn construct(e: &mut Engine) -> u32 {
    const OBJECT_SIZE: u32 = 0x14;
    const CLASS_VTABLE: u32 = 0x0106_6b94;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(OBJECT_SIZE))
    );
    if block == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_b910,
        crate::havok::components::bhknicollisionobject_construct(e, crate::word_as(block))
    );
    e.mem.set_u32(block, CLASS_VTABLE);
    block
}

// Typed from 00c88210
pub fn bhk_p_collision_object_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    const ARGUMENT: u32 = 0x14;
    const VTABLE: u32 = 0x0106_6b94;
    let (word, saved) = super::actions::enter_scope(e);
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    if block != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_b910,
            crate::havok::components::bhknicollisionobject_construct(e, crate::word_as(block))
        );
        e.mem.set_u32(block, VTABLE);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_ba30,
        crate::havok::shape_resources::copy_collision_members(
            e,
            crate::word_as(this),
            crate::word_as(block),
            crate::word_as(process)
        )
    );
    e.mem.set_u32(word, saved);
    Ptr::<()>::new(block)
}

// Typed from 00c886c0
pub fn weapon_object_kill(e: &mut Engine, this: u32) {
    const FIELD_8: u32 = 8;
    const RTTI_CONTROLLER: u32 = 0x0126_81f0;
    let (word, saved) = super::actions::enter_scope(e);
    let node = e.mem.u32(this + FIELD_8);
    if node != 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_9ee0, crate::havok::display_streams::bhk_world_remove_objects(e, crate::word_as(node), crate::word_as(1u32), crate::word_as(1u32)); words node, 1u32, 1u32);
        let controller = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00a5_c570,
            crate::scene::passes::get_controller(
                e,
                crate::word_as(node),
                crate::word_as(RTTI_CONTROLLER)
            )
        )
        .addr();
        if controller != 0 {
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_c480, crate::nimain::object_net::remove_controller(e, crate::word_as(node), crate::word_as(controller)); registers node, controller);
        }
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00c88760
pub fn weapon_object_create_clone(e: &mut Engine, this: u32, source: u32) -> u32 {
    const ARGUMENT: u32 = 0x2c;
    const WEAPON_VTABLE: u32 = 0x010c_5c1c;
    let (word, saved) = super::actions::enter_scope(e);
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    if block != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_1600,
            crate::havok::blend::fn_00c81600(e, crate::word_as(block))
        );
        e.mem.set_u32(block, WEAPON_VTABLE);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_1580,
        crate::havok::blend::fn_00c81580(
            e,
            crate::word_as(this),
            crate::word_as(block),
            crate::word_as(source)
        )
    );
    e.mem.set_u32(word, saved);
    block
}

// Typed from 00c89540
pub fn weapon_object_create_weapon_object(
    e: &mut Engine,
    first: u32,
    root: u32,
    node: u32,
    last: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x2c;
    let (word, saved) = super::actions::enter_scope(e);
    let mut result = 0u32;
    if node != 0 {
        let collision = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_02d0,
            crate::havok::world_queries::bhk_util_functions_find_next_collision_object(
                e,
                crate::word_as(node)
            )
        ))
        .u32();
        if collision != 0 {
            let block = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
            );
            if block != 0 {
                result = e
                    .call(
                        0x00c8_94d0,
                        &args![block, first, root, node, collision, last],
                    )
                    .u32();
            }
        }
    }
    e.mem.set_u32(word, saved);
    result
}

// Typed from 00c8ae60
pub fn bhklistshape_construct(e: &mut Engine) -> u32 {
    const ARGUMENT: u32 = 0x14;
    let object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    if object == 0 {
        return 0;
    }
    component_construct_in_place_2(e, object);
    object
}

// Typed from 00c8af10
pub fn bhk_list_shape_create_clone(e: &mut Engine, this: Ptr, process_info: u32) -> u32 {
    const ARGUMENT: u32 = 0x14;
    const SLOT: u32 = 0xc4;
    let (word, saved) = super::actions::enter_scope(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    let clone = if block == 0 {
        0u32
    } else {
        component_construct_in_place_2(e, block);
        block
    };
    e.vcall(this.addr(), SLOT, &args![clone, process_info]);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00c8b090
pub fn bhk_list_shape_init(e: &mut Engine, this: Ptr, info: u32) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const LIST_SIZE: u32 = 0x70;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    const FIELD_14: u32 = 0x14;
    const STEP: u32 = 4;
    const SLOT_2: u32 = 0xc;
    const SLOT_3: u32 = 0x8c;
    const SLOT_4: u32 = 0xbc;
    let (word, saved) = super::actions::enter_scope(e);
    let children = e.mem.u32(info + FIELD_4);
    let wanted = e.mem.u32(info + FIELD_8);
    let block = super::allocator_tables::component_allocate_sized(e, LIST_SIZE);
    let list = engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_5640, crate::havok::mesh_agents::hkplistshape_link::hkp_list_shape_constructor(e,crate::word_as(block),crate::word_as(children),crate::word_as(wanted),crate::word_as(1u32)); registers block, children, wanted, 1u32)
        .u32();
    let key = e.vcall(list + FIELD_10, SLOT, &args![]).u32();
    let count = wanted.min(e.mem.u32(info + FIELD_14));
    for index in 0..count {
        let shapes = e.mem.u32(info + FIELD_10);
        let shape = e.mem.u32(shapes + index * STEP);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_50a0,
            crate::havok::runtime_helpers::scalar::store_indexed_word(
                e,
                crate::word_as(list),
                crate::word_as(key),
                crate::word_as(shape)
            )
        );
        e.vcall(list + FIELD_10, SLOT_2, &args![key]);
    }
    e.vcall(this.addr(), SLOT_3, &args![list]);
    e.call(0x00c9_05b0, &args![list]);
    e.vcall(this.addr(), SLOT_4, &args![info]);
    e.mem.set_u32(word, saved);
}

// Typed from 00c8b9e0
pub fn bhk_list_shape_create_cinfo(e: &mut Engine, this: Ptr, created: u32) -> u32 {
    const FIELD_C: u32 = 0xc;
    const POOL_OBJECT: u32 = 0x011f_6238;
    const INFO_SIZE: u32 = 0x1c;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const EMPTY_CAPACITY: u32 = 0x8000_0000;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    let (word, saved) = super::actions::enter_scope(e);
    let me = this.addr();
    let was_empty = e.mem.u32(me + FIELD_C) == 0;
    e.mem.set_u8(created, u8::from(was_empty));
    if was_empty {
        let block = e.call(0x00aa_3e40, &args![POOL_OBJECT, INFO_SIZE]).u32();
        if block != 0 {
            e.mem.set_u32(block, 0);
            e.mem.set_u32(block + FIELD_4, 0);
            e.mem.set_u32(block + FIELD_8, 0);
            e.mem.set_u32(block + FIELD_C, EMPTY_CAPACITY);
            e.mem.set_u32(block + FIELD_10, 0);
            e.mem.set_u32(block + FIELD_14, 0);
            e.mem.set_u32(block + FIELD_18, EMPTY_CAPACITY);
        }
        e.mem.set_u32(me + FIELD_C, block);
        if e.mem.u32(me + FIELD_8) != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_b8a0,
                crate::havok::shape_resources::bhk_list_shape_copy_cinfo(
                    e,
                    crate::word_as(this),
                    crate::word_as(block)
                )
            );
        }
    }
    e.mem.set_u32(word, saved);
    e.mem.u32(me + FIELD_C)
}

// Typed from 00c8be30
pub fn bhk_list_shape_kill_cinfo(e: &mut Engine, this: Ptr, flag: u32) {
    const FIELD_C: u32 = 0xc;
    const POOL_OBJECT: u32 = 0x011f_6238;
    let (word, saved) = super::actions::enter_scope(e);
    if (flag.to_le_bytes()[0]) != 0 {
        let info = e.mem.u32(this.addr() + FIELD_C);
        if info != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c7_1120,
                crate::havok::character_controller::fn_00c71120(e, crate::word_as(info))
            );
            e.call(0x00aa_4060, &args![POOL_OBJECT, info]);
        }
        e.mem.set_u32(this.addr() + FIELD_C, 0);
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00c8cdb0
pub fn bhkrigidbody_initialize_count(e: &mut Engine, matrix: Ptr) {
    const COUNT: u32 = 0xc;
    const VALUE: u32 = 4;
    for word in 0..COUNT {
        component_swap_word(e, matrix.addr() + VALUE * word);
    }
}

// Typed from 00c8cdf0
pub fn bhk_rigid_body_cinfo_scale(e: &mut Engine, this: Ptr, scale: f32) {
    const COUNT: u32 = 4;
    const M_CENTER_OF_MASS: u32 = 0xa0;
    const VALUE: u32 = 4;
    const COLUMN: u32 = 0x70;
    const COLUMN_2: u32 = 0x80;
    const COLUMN_3: u32 = 0x90;
    const COUNT_2: u32 = 3;
    const M_MASS: u32 = 0xb0;
    let base = this.addr();
    for lane in 0..COUNT {
        let at = (base + M_CENTER_OF_MASS) + VALUE * lane;
        let value = e.mem.f32(at);
        e.mem.set_f32(at, scale * value);
    }
    let cube = ((x87_step(f64::from(scale)) * f64::from(scale)) * f64::from(scale)).single();
    for column in [COLUMN, COLUMN_2, COLUMN_3] {
        for lane in 0..COUNT_2 {
            let at = (base + column) + VALUE * lane;
            let value = e.mem.f32(at);
            e.mem.set_f32(
                at,
                crate::native::to_float(f64::from(value) * f64::from(cube)),
            );
        }
    }
    let at = base + M_MASS;
    let mass = e.mem.f32(at);
    e.mem.set_f32(
        at,
        crate::native::to_float(f64::from(scale) * f64::from(mass)),
    );
}

// Typed from 00c8da40
pub fn bhk_rigid_body_kill(e: &mut Engine, this: Ptr) {
    const ACTION_CONSTRAINT: u32 = 0x14;
    let (word, saved) = super::actions::enter_scope(e);
    let list = this.byte_add(ACTION_CONSTRAINT);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004e_e920,
        crate::forms::run_004ee920::fn_004ee920(e, crate::word_as(list))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_d4c0,
        crate::havok::methods::bhk_entity_kill(e, crate::word_as(this))
    );
    e.mem.set_u32(word, saved);
}

// Typed from 00c8f670
pub fn bhkrigidbody_initialize(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const FIELD_14: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const STEP: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    let allocator = component_allocator(e);
    let base = this.addr();
    let capacity = e.mem.u32(base + FIELD_14);
    e.mem.set_u32(base + FIELD_10, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let bytes = (capacity & MASK) * STEP;
        let data = e.mem.u32(base + FIELD_C);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(base + FIELD_C, 0);
    e.mem.set_u32(base + FIELD_14, RECORD);
    if ((flags & 1) != 0) && (base != 0) {
        let shift = u32::from(e.mem.u8(base - 1));
        e.call(0x00aa_4060, &args![MEMORY_MANAGER, base - shift]);
    }
    this
}

// Typed from 00c90db0
pub fn initialize(e: &mut Engine, this: Ptr, x: f32) {
    const GLOBAL: u32 = 0x0101_1598;
    const GLOBAL_2: u32 = 0x0101_1588;
    const COUNT: u32 = 4;
    const FIELD_30: u32 = 0x30;
    const VALUE: u32 = 4;
    const FIELD_40: u32 = 0x40;
    let base = this.addr();
    let value = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        x.to_bits(),
    )));
    let minus_half = e.mem.f64(GLOBAL);
    let half = e.mem.f64(GLOBAL_2);
    let low = crate::native::to_float(
        (crate::native::Main24::narrow(minus_half) * crate::native::Main24::narrow(value)).wide(),
    )
    .to_bits();
    let high = crate::native::to_float(
        (crate::native::Main24::narrow(value) * crate::native::Main24::narrow(half)).wide(),
    )
    .to_bits();
    for lane in 0..COUNT {
        e.mem.set_u32((base + FIELD_30) + VALUE * lane, low);
        e.mem.set_u32((base + FIELD_40) + VALUE * lane, high);
    }
}

// Typed from 00c90e00
pub fn construct_2(e: &mut Engine, this: Ptr, flag: u32) -> Ptr {
    const OBJECT_VTABLE: u32 = 0x0102_f0ec;
    const FIELD_24: u32 = 0x24;
    const GLOBAL: u32 = 0x0101_2060;
    const RECORD: u32 = 0x3f80_0000;
    let base = this.addr();
    e.mem.set_u32(base, OBJECT_VTABLE);
    if flag != 0 {
        let value = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
            e.mem.u32(base + FIELD_24),
        )));
        let zero = e.mem.f64(GLOBAL);
        if value == zero {
            e.mem.set_u32(base + FIELD_24, RECORD);
        }
    }
    this
}

// Typed from 00c98780
#[allow(clippy::too_many_arguments)]
pub fn hkdebugdisplay_invoke_transform_point(
    e: &mut Engine,
    this: Ptr,
    transform: u32,
    from: u32,
    to: u32,
    colour: u32,
    id_a: u32,
    id_b: u32,
) {
    const FRAME_BYTES: u32 = 0x40;
    const FIELD_F: u32 = 0xf;
    const VALUE: u32 = 0xf;
    const FIELD_10: u32 = 0x10;
    e.with_stack(FRAME_BYTES, |e, block| {
        let base = (block.addr() + FIELD_F) & (!VALUE);
        let (first, second) = (base + FIELD_10, base);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f7a0,
            crate::havok::vector_geometry::rotate_scaled_vector(
                e,
                crate::word_as(first),
                crate::word_as(transform),
                crate::word_as(from)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f7a0,
            crate::havok::vector_geometry::rotate_scaled_vector(
                e,
                crate::word_as(second),
                crate::word_as(transform),
                crate::word_as(to)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_86c0,
            crate::havok::display_streams::hk_debug_display_display_line(
                e,
                crate::word_as(this),
                crate::word_as(first),
                crate::word_as(second),
                crate::word_as(colour),
                crate::word_as(id_a),
                crate::word_as(id_b)
            )
        );
    });
}

// Typed from 00c9a460
pub fn bhk_entity_listener_add_entity(e: &mut Engine, this: Ptr, entity: u32) {
    const FIELD_4: u32 = 4;
    const FRAME_BYTES: u32 = 4;
    const FIELD_C: u32 = 0xc;
    let (word, saved) = super::actions::enter_scope(e);
    if entity != 0 {
        e.call(0x00fd_f1c0, &args![entity + FIELD_4]);
        e.with_stack(FRAME_BYTES, |e, cell| {
            e.mem.set_u32(cell.addr(), entity);
            engine_core::typed_call!(crate::havok::FAMILY, 0x0063_1540, crate::havok::unplaced_a_006::ni_pointer_list_push_front(e, crate::word_as(this.addr() + FIELD_C), crate::word_as(cell)); registers this.addr() + FIELD_C, cell);
        });
        super::inertia_vectors::component_release_ni_object(e, entity);
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00c9a520
pub fn bhk_entity_listener_remove_entity(e: &mut Engine, this: Ptr, entity: u32) {
    const FIELD_4: u32 = 4;
    const FRAME_BYTES: u32 = 4;
    const FIELD_C: u32 = 0xc;
    let (word, saved) = super::actions::enter_scope(e);
    if (entity != 0) && (e.mem.u32(entity + FIELD_4) > 0) {
        e.call(0x00fd_f1c0, &args![entity + FIELD_4]);
        e.with_stack(FRAME_BYTES, |e, cell| {
            e.mem.set_u32(cell.addr(), entity);
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0063_1620,
                crate::pathing::obstacle_containers::obstacle_list_remove(
                    e,
                    crate::word_as(this.addr() + FIELD_C),
                    crate::word_as(cell)
                )
            );
        });
        super::inertia_vectors::component_release_ni_object(e, entity);
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00c9ce00
pub fn hkp_entity_construct(e: &mut Engine, this: Ptr, other: u32) -> Ptr {
    const ENTITY_VTABLE: u32 = 0x010c_6f7c;
    const FIELD_B0: u32 = 0xb0;
    const FIELD_AC: u32 = 0xac;
    const FIELD_B2: u32 = 0xb2;
    const VALUE: u16 = 0x8000;
    const FIELD_BC: u32 = 0xbc;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_B4: u32 = 0xb4;
    const FIELD_B8: u32 = 0xb8;
    const FIELD_C8: u32 = 0xc8;
    const ENTITY_MOTION: u32 = 0xe0;
    const FIELD_C0: u32 = 0xc0;
    const FIELD_C4: u32 = 0xc4;
    const MOTION_VTABLE: u32 = 0x010c_59f4;
    const STEP: u32 = 0x11e;
    const VALUE_2: u16 = 0x3f80;
    const MAX_SIZE_MOTION_VTABLE: u32 = 0x010c_6c64;
    const FIELD_204: u32 = 0x204;
    const FIELD_206: u32 = 0x206;
    const FIELD_200: u32 = 0x200;
    const FIELD_20C: u32 = 0x20c;
    const FIELD_208: u32 = 0x208;
    const FIELD_20E: u32 = 0x20e;
    const ENTITY_MOTION_TYPE: u32 = 0xe8;
    const CASE: u8 = 2;
    const CASE_2: u8 = 3;
    const CASE_3: u8 = 4;
    const CASE_4: u8 = 5;
    const CASE_5: u8 = 6;
    const CASE_6: u8 = 7;
    let me = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_2c50,
        crate::havok::methods::hkpworldobject_construct(
            e,
            crate::word_as(me),
            crate::word_as(other)
        )
    );
    e.mem.set_u32(me, ENTITY_VTABLE);
    e.mem.set_u16(me + FIELD_B0, 0);
    e.mem.set_u32(me + FIELD_AC, 0);
    e.mem.set_u16(me + FIELD_B2, VALUE);
    e.mem.set_u32(me + FIELD_BC, RECORD);
    e.mem.set_u32(me + FIELD_B4, 0);
    e.mem.set_u32(me + FIELD_B8, 0);
    e.mem.set_u32(me + FIELD_C8, RECORD);
    let motion = me.wrapping_add(ENTITY_MOTION);
    e.mem.set_u32(me + FIELD_C0, 0);
    e.mem.set_u32(me + FIELD_C4, 0);
    e.mem.set_u32(motion, MOTION_VTABLE);
    if other != 0 {
        e.mem.set_u16(motion.wrapping_add(STEP), VALUE_2);
    }
    e.mem.set_u32(motion, MAX_SIZE_MOTION_VTABLE);
    e.mem.set_u16(me + FIELD_204, 0);
    e.mem.set_u16(me + FIELD_206, VALUE);
    e.mem.set_u32(me + FIELD_200, 0);
    e.mem.set_u16(me + FIELD_20C, 0);
    e.mem.set_u32(me + FIELD_208, 0);
    e.mem.set_u16(me + FIELD_20E, VALUE);
    if (other != 0) && (motion != 0) {
        match e.mem.u8(me + ENTITY_MOTION_TYPE) {
            CASE => {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c9_d190,
                    crate::havok::components::hkpentity_construct_2(
                        e,
                        crate::word_as(Ptr::<()>::new(motion)),
                        crate::word_as(other)
                    )
                );
            }
            CASE_2 => {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c9_d1c0,
                    crate::havok::components::hkpentity_construct_3(
                        e,
                        crate::word_as(Ptr::<()>::new(motion)),
                        crate::word_as(other)
                    )
                );
            }
            CASE_3 => {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c9_d100,
                    crate::havok::components::hkp_motion_construct(
                        e,
                        crate::word_as(Ptr::<()>::new(motion)),
                        crate::word_as(other)
                    )
                );
            }
            CASE_4 => {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c9_d130,
                    crate::havok::components::hkpentity_construct(
                        e,
                        crate::word_as(Ptr::<()>::new(motion)),
                        crate::word_as(other)
                    )
                );
            }
            CASE_5 => {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c9_d1f0,
                    crate::havok::components::hkpentity_construct_4(
                        e,
                        crate::word_as(Ptr::<()>::new(motion)),
                        crate::word_as(other)
                    )
                );
            }
            CASE_6 => {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c9_d220,
                    crate::havok::components::hkpentity_construct_5(
                        e,
                        crate::word_as(Ptr::<()>::new(motion)),
                        crate::word_as(other)
                    )
                );
            }
            _ => {}
        };
    }
    this
}

// Typed from 00c9dc10
pub fn hkp_box_shape_get_aabb_impl(
    e: &mut Engine,
    this: Ptr,
    transform: Ptr,
    tolerance: f32,
    out: Ptr,
) {
    const M_RADIUS: u32 = 0x10;
    const HALF_EXTENTS: u32 = 0x20;
    let radius = e.mem.f32(this.byte_add(M_RADIUS).addr());
    let grown = engine_core::x87::x87_quiet(crate::native::to_float(
        f64::from(radius) + f64::from(tolerance),
    ));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_e120, crate::havok::runtime_helpers::support_90_min_returns_a_only_when_b_is_greater_sdk::aabb_of_a_transformed_box_spreads_around_the_translation(e,crate::word_as(transform),crate::word_as(this.addr() + HALF_EXTENTS),crate::word_as(grown),crate::word_as(out)));
}

// Typed from 00c9e0f0
pub fn object_get(_e: &mut Engine, a: f32, b: f32) -> f32 {
    if b > a {
        engine_core::x87::x87_quiet(a)
    } else {
        engine_core::x87::x87_quiet(b)
    }
}

// Typed from 00c9e910
pub fn hkp_shape_phantom_set_transform(e: &mut Engine, this: Ptr, transform: Ptr) {
    const LIMIT: u32 = 0x40;
    const STRIDE: u32 = 4;
    const FIELD_B0: u32 = 0xb0;
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const FRAME_BYTES: u32 = 0x30;
    const SLOT: u32 = 0x1c;
    for offset in (0..LIMIT).step_by(STRIDE as usize) {
        let word = e.mem.u32(transform.addr() + offset);
        e.mem.set_u32((this.addr() + FIELD_B0) + offset, word);
    }
    let collidable = e.mem.u32(this.addr() + FIELD_8);
    if collidable != 0 {
        let tolerance =
            engine_core::x87::x87_quiet(component_collidable_half_radius(e, collidable));
        let shape = e.mem.u32(this.addr() + FIELD_10);
        e.with_stack(FRAME_BYTES, |e, aabb| {
            e.vcall(shape, SLOT, &args![transform, tolerance, aabb]);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d0_7ec0,
                crate::havok::physics_context::hkpphantom_service::hkp_phantom_update_broad_phase(
                    e,
                    crate::word_as(this),
                    crate::word_as(aabb)
                )
            );
        });
    }
}

// Typed from 00c9e990
pub fn hkp_shape_phantom_set_position(e: &mut Engine, this: Ptr, position: Ptr, tolerance: f32) {
    const LIMIT: u32 = 0x10;
    const STRIDE: u32 = 4;
    const FIELD_E0: u32 = 0xe0;
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const FIELD_B0: u32 = 0xb0;
    const FRAME_BYTES: u32 = 0x30;
    const SLOT: u32 = 0x1c;
    for offset in (0..LIMIT).step_by(STRIDE as usize) {
        let word = e.mem.u32(position.addr() + offset);
        e.mem.set_u32((this.addr() + FIELD_E0) + offset, word);
    }
    let collidable = e.mem.u32(this.addr() + FIELD_8);
    if collidable != 0 {
        let half = engine_core::x87::x87_quiet(component_collidable_half_radius(e, collidable));
        let total = engine_core::x87::x87_quiet(crate::native::to_float(
            f64::from(half) + f64::from(engine_core::x87::x87_quiet(tolerance)),
        ));
        let shape = e.mem.u32(this.addr() + FIELD_10);
        let motion_state = this.addr() + FIELD_B0;
        e.with_stack(FRAME_BYTES, |e, aabb| {
            e.vcall(shape, SLOT, &args![motion_state, total, aabb]);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d0_7ec0,
                crate::havok::physics_context::hkpphantom_service::hkp_phantom_update_broad_phase(
                    e,
                    crate::word_as(this),
                    crate::word_as(aabb)
                )
            );
        });
    }
}

// Typed from 00c9ea00
pub fn hkp_shape_phantom_calc_aabb(e: &mut Engine, this: Ptr, out: Ptr) {
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0x1c;
    const FIELD_B0: u32 = 0xb0;
    let collidable = e.mem.u32(this.addr() + FIELD_8);
    let tolerance = engine_core::x87::x87_quiet(component_collidable_half_radius(e, collidable));
    let shape = e.mem.u32(this.addr() + FIELD_10);
    e.vcall(shape, SLOT, &args![this.addr() + FIELD_B0, tolerance, out]);
}

// Typed from 00c9f320
pub fn update_release_held(e: &mut Engine, this: u32, flag: u32) {
    const FIELD_C: u32 = 0xc;
    let (word, saved) = super::actions::enter_scope(e);
    if (flag.to_le_bytes()[0]) != 0 {
        let held = e.mem.u32(this + FIELD_C);
        if held != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_f670,
                crate::havok::world_shapes::bhkrigidbody_initialize(e, crate::word_as(held), 1u32)
            );
        }
        e.mem.set_u32(this + FIELD_C, 0);
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00c9f3b0
pub fn bhk_phantom_destruct(e: &mut Engine, this: Ptr) {
    const PHANTOM_VTABLE: u32 = 0x0103_078c;
    const PHANTOM_COUNT: u32 = 0x0126_8238;
    e.mem.set_u32(this.addr(), PHANTOM_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(PHANTOM_COUNT);
    e.mem.set_u32(PHANTOM_COUNT, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5790,
        crate::havok::world_object::destruct(e, crate::word_as(this))
    );
}

// Typed from 00ca0740
pub fn bhk_sphere_shape_copy_members(e: &mut Engine, this: Ptr, clone: Ptr, process: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0xb4;
    const PROCESS_SCALE: u32 = 0x10;
    const CINFO_RADIUS: u32 = 4;
    let cinfo = e.with_stack(FRAME_BYTES, |e, created| {
        e.vcall(this.addr(), SLOT, &args![created]).u32()
    });
    let scale = {
        let address = process.addr() + PROCESS_SCALE;
        engine_core::x87::x87_quiet(e.mem.f32(address))
    };
    let radius = {
        let address = cinfo + CINFO_RADIUS;
        engine_core::x87::x87_quiet(e.mem.f32(address))
    };
    e.mem.set_f32(
        cinfo + CINFO_RADIUS,
        crate::native::to_float(f64::from(scale) * f64::from(radius)),
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4df0,
        crate::havok::methods::bhk_shape_copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(process)
        )
    );
}

// Typed from 00ca2020
pub fn bhkragdollpenetrationutil_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_2B4: u32 = 0x2b4;
    const VALUE: u32 = 0x10;
    const P_SKEL: u32 = 8;
    const SLOT: u32 = 0;
    const P_RAGDOLL_INSTANCE: u32 = 4;
    const P_DETECTION_UTIL: u32 = 0x10;
    const P_BOUNDING_PHANTOM: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    let tls = e.tls() + FIELD_2B4;
    let saved = e.mem.u32(tls);
    e.mem.set_u32(tls, VALUE);
    let skeleton = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_SKEL).addr()))).addr();
    if skeleton != 0 {
        e.vcall(skeleton, SLOT, &args![1u32]);
    }
    let instance = Ptr::<()>::new(e.mem.u32(this.byte_add(P_RAGDOLL_INSTANCE).addr()));
    if !instance.is_null() {
        e.call(0x00c9_05b0, &args![instance]);
    }
    let detector = Ptr::<()>::new(e.mem.u32(this.byte_add(P_DETECTION_UTIL).addr()));
    if !detector.is_null() {
        e.call(0x00c9_05b0, &args![detector]);
    }
    let phantom = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_BOUNDING_PHANTOM).addr()))).addr();
    if phantom != 0 {
        e.vcall(phantom, SLOT, &args![1u32]);
    }
    e.mem.set_u32(tls, saved);
    e.inline_helper()
        .call(0x00ca_1fb0, &args![Ptr::<()>::new(this.addr() + FIELD_14)]);
}

// Typed from 00ca2aa0
pub fn bhk_ragdoll_penetration_util_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const HEAP_SINGLETON: u32 = 0x011f_6238;
    e.inline_helper().call(0x00ca_2140, &args![this]);
    if ((flags & 1) != 0) && (!this.is_null()) {
        let distance = u32::from(e.mem.u8(this.addr() - 1));
        e.call(0x00aa_4060, &args![HEAP_SINGLETON, this.addr() - distance]);
    }
    this
}

// Typed from 00ca34c0
pub fn hkpackednitristripsshape_construct(e: &mut Engine) -> u32 {
    const ARGUMENT: u32 = 0x30;
    const FIELD_10: u32 = 0x10;
    const DATA_VTABLE: u32 = 0x010c_740c;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    if block == 0 {
        return 0;
    }
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3a0, crate::nimain::object::construct(e, crate::word_as(block)); registers block);
    e.mem.set_u16(block + FIELD_10, 0);
    e.mem.set_u32(block, DATA_VTABLE);
    for offset in [FIELD_8, FIELD_C, FIELD_14, FIELD_18, FIELD_20, FIELD_24] {
        e.mem.set_u32(block + offset, 0);
    }
    block
}

// Typed from 00ca3570
pub fn hkpackednitristripsshape_destruct(e: &mut Engine, this: u32) {
    const DATA_VTABLE: u32 = 0x010c_740c;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_24: u32 = 0x24;
    const FIELD_20: u32 = 0x20;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    e.mem.set_u32(this, DATA_VTABLE);
    for offset in [FIELD_14, FIELD_18, FIELD_24, FIELD_20] {
        let block = e.mem.u32(this + offset);
        if block != 0 {
            e.call(0x00aa_4060, &args![MEMORY_MANAGER, block]);
        }
    }
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3d0, crate::nimain::object::destruct(e, crate::word_as(this)); registers this);
}

// Typed from 00ca4440
pub fn memory_manager_destruct(e: &mut Engine, this: u32, flags: u32) -> u32 {
    const FIELD_4: u32 = 4;
    const RELEASE_VTABLE: u32 = 0x010c_759c;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    let buffer = e.mem.u32(this + FIELD_4);
    e.mem.set_u32(this, RELEASE_VTABLE);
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

// Typed from 00ca47a0
pub fn hknitristripsshape_update_interlocked_increment(
    e: &mut Engine,
    this: u32,
    source: u32,
) -> u32 {
    assign_strip_entry(e, this, source)
}

pub(super) fn assign_strip_entry(e: &mut Engine, this: u32, source: u32) -> u32 {
    const FIELD_4: u32 = 4;
    let old = e.mem.u32(this);
    if old != e.mem.u32(source) {
        if old != 0 {
            super::inertia_vectors::component_release_ni_object(e, old);
        }
        let new = e.mem.u32(source);
        e.mem.set_u32(this, new);
        if new != 0 {
            e.call(0x00fd_f1c0, &args![new + FIELD_4]);
        }
    }
    let extra = e.mem.u32(source + FIELD_4);
    e.mem.set_u32(this + FIELD_4, extra);
    this
}

// Typed from 00ca4a90
pub fn hknitristripsshape_destruct(e: &mut Engine, this: u32, flags: u32) -> u32 {
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_4490,
        crate::havok::lifecycle::hknitristripsshape_destruct(e, crate::word_as(this))
    );
    if ((flags & 1) != 0) && (this != 0) {
        let distance = u32::from(e.mem.u8(this.wrapping_sub(1)));
        e.call(
            0x00aa_4060,
            &args![MEMORY_MANAGER, this.wrapping_sub(distance)],
        );
    }
    this
}

// Typed from 00ca56b0
pub fn bhk_packed_ni_tri_strips_shape_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    const SLOT: u32 = 0xc4;
    let (word, saved) = super::actions::enter_scope(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let clone = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_53b0,
        crate::havok::operations::bhkpackednitristripsshape_construct(e)
    ))
    .ptr::<()>();
    e.vcall(this.addr(), SLOT, &args![clone, process]);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00ca5870
pub fn bhk_packed_ni_tri_strips_shape_init(e: &mut Engine, this: Ptr, argument: u32) {
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0xb0;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0xb0;
    const SLOT_2: u32 = 0x8c;
    const SLOT_3: u32 = 0xbc;
    let (word, saved) = super::actions::enter_scope(e);
    let allocator = component_allocator(e);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let shape = engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_39f0, crate::havok::triangle_and_weapon_shapes::hkpackednitristripsshape_state::hk_packed_ni_tri_strips_shape_hk_packed_ni_tri_strips_shape(e,crate::word_as(block),crate::word_as(argument)); registers block, argument).u32();
    e.vcall(this.addr(), SLOT_2, &args![shape]);
    e.call(0x00c9_05b0, &args![shape]);
    e.vcall(this.addr(), SLOT_3, &args![argument]);
    e.mem.set_u32(word, saved);
}

// Typed from 00ca5a80
pub fn bhkpackednitristripsshape_update_memory_manager_free(
    e: &mut Engine,
    this: Ptr,
    destroy: u32,
) {
    const P_INFO: u32 = 0xc;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    let (word, saved) = super::actions::enter_scope(e);
    if (destroy.to_le_bytes()[0]) != 0 {
        let cinfo = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_INFO).addr()))).addr();
        if cinfo != 0 {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_5620, crate::havok::shape_resources::destroy_mesh_info(e, crate::word_as(Ptr::<()>::new(cinfo))); inline);
            let shift = u32::from(e.mem.u8(cinfo - 1));
            e.call(0x00aa_4060, &args![MEMORY_MANAGER, cinfo - shift]);
        }
        e.mem
            .set_u32(this.byte_add(P_INFO).addr(), (Ptr::<()>::NULL).addr());
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00ca6720
pub fn bhk_ni_tri_strips_shape_copy_members(
    e: &mut Engine,
    this: Ptr,
    destination: Ptr,
    process: Ptr,
) {
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0xb4;
    const FIELD_10: u32 = 0x10;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const FIELD_2C: u32 = 0x2c;
    let cinfo = e.with_stack(FRAME_BYTES, |e, created| {
        e.vcall(this.addr(), SLOT, &args![created]).u32()
    });
    let scale = engine_core::x87::x87_quiet(e.mem.f32(process.addr() + FIELD_10));
    for offset in [FIELD_20, FIELD_24, FIELD_28, FIELD_2C] {
        let value = e.mem.f32(cinfo + offset);
        e.mem.set_f32(cinfo + offset, scale * value);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4df0,
        crate::havok::methods::bhk_shape_copy_members(
            e,
            crate::word_as(this),
            crate::word_as(destination),
            crate::word_as(process)
        )
    );
}

// Typed from 00ca6990
pub fn bhk_ni_tri_strips_shape_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    const SLOT: u32 = 0xc4;
    let (word, saved) = super::actions::enter_scope(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let clone = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_6670,
        crate::havok::operations::bhknitristripsshape_construct(e)
    ))
    .ptr::<()>();
    e.vcall(this.addr(), SLOT, &args![clone, process]);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00ca6e60
pub fn bhk_ni_tri_strips_shape_kill_cinfo(e: &mut Engine, this: Ptr, destroy: u32) {
    const P_INFO: u32 = 0xc;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FREED_CINFO_VTABLE: u32 = 0x010c_759c;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    let (word, saved) = super::actions::enter_scope(e);
    if (destroy.to_le_bytes()[0]) != 0 {
        let cinfo = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_INFO).addr()))).addr();
        if cinfo != 0 {
            let data = e.mem.u32(cinfo + FIELD_C);
            e.mem.set_u32(cinfo + FIELD_8, FREED_CINFO_VTABLE);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00aa_10f0,
                crate::dispatch::object_callbacks::release(e, crate::word_as(data))
            );
            let shift = u32::from(e.mem.u8(cinfo - 1));
            e.call(0x00aa_4060, &args![MEMORY_MANAGER, cinfo - shift]);
        }
        e.mem
            .set_u32(this.byte_add(P_INFO).addr(), (Ptr::<()>::NULL).addr());
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00ca76b0
pub fn bhk_ni_tri_strips_shape_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0xb4;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const LIMIT: u32 = 2;
    const FIELD_C: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    const FRAME_BYTES_2: u32 = 8;
    const STEP: u32 = 8;
    let cinfo = e.with_stack(FRAME_BYTES, |e, created| {
        e.vcall(this.addr(), SLOT, &args![created]).u32()
    });
    let count = engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3460,
        crate::nimain::stream::get_number_of_link_ids(e, stream.cast())
    );
    let array = cinfo + FIELD_8;
    if (e.mem.u32(stream.addr() + FIELD_4)) < LIMIT {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_47f0, crate::havok::triangle_and_weapon_shapes::hknitristripsshape_service::ni_t_large_array_hk_ni_tri_strips_data_set_size(e,crate::word_as(array),crate::word_as(count)));
        for _ in 0..count {
            let size = e.mem.u32(array + FIELD_C);
            if size >= e.mem.u32(array + FIELD_8) {
                let step = e.mem.u32(array + FIELD_14);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_47f0, crate::havok::triangle_and_weapon_shapes::hknitristripsshape_service::ni_t_large_array_hk_ni_tri_strips_data_set_size(e,crate::word_as(array),crate::word_as(step + size)));
            }
            e.with_stack(FRAME_BYTES_2, |e, entry| {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00ca_49a0,
                    crate::havok::entity_simulation::ni_t_large_array_hk_ni_tri_strips_data_set_at(
                        e,
                        crate::word_as(array),
                        crate::word_as(size),
                        crate::word_as(entry)
                    )
                );
            });
        }
    }
    for index in 0..count {
        let object = engine_core::typed_call!(
            crate::nimain::FAMILY,
            0x00a6_3430,
            crate::nimain::stream::get_object_from_link_id(e, stream.cast())
        );
        engine_core::typed_call!(
            crate::geometry::FAMILY,
            0x00a6_7000,
            crate::geometry::lifecycle::release_normals(e, crate::word_as(object))
        );
        let slot = e.mem.u32(cinfo + FIELD_C) + index * STEP;
        let old = e.mem.u32(slot);
        if old != object {
            component_release_reference(e, old);
            e.mem.set_u32(slot, object);
            if object != 0 {
                e.call(0x00fd_f1c0, &args![object + FIELD_4]);
            }
        }
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_4cc0,
        crate::dispatch::forward::bhk_shape_link_object(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
}

// Typed from 00ca9940
pub fn hk_malleable_constraint_cinfo_apply_scale(e: &mut Engine, scale: f32, info: Ptr) {
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x20;
    const CASE: u32 = 2;
    const CASE_2: u32 = 7;
    if info.addr() == 0 {
        return;
    }
    let wrapped = e.mem.u32(info.addr() + FIELD_C);
    if (wrapped == 0) || (scale == 1.0f32) {
        return;
    }
    let kind = e.vcall(wrapped, SLOT, &args![]).u32();
    let bits = engine_core::x87::x87_quiet_bits(scale.to_bits());
    let data = e.mem.u32(info.addr() + FIELD_C);
    match kind {
        0 => {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_96b0,
                crate::havok::constraints::hk_ball_and_socket_constraint_cinfo_apply_scale(
                    e,
                    crate::word_as(bits),
                    crate::word_as(data)
                )
            );
        }
        1 | CASE | CASE_2 => {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_d9e0, crate::havok::rigid_body_serialization::bhkragdollconstraint_dispatch::hk_hinge_constraint_cinfo_apply_scale(e,crate::word_as(bits),crate::word_as(data)));
        }
        _ => {}
    };
}

// Typed from 00ca99f0
pub fn bhkmalleableconstraint_construct(e: &mut Engine) -> u32 {
    const ARGUMENT: u32 = 0x10;
    let object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    if object == 0 {
        return 0;
    }
    component_construct_in_place_3(e, object);
    object
}

// Typed from 00ca9b40
pub fn ahkp_malleable_constraint_data_set_child(e: &mut Engine, this: Ptr, child: u32) {
    const FIELD_C: u32 = 0xc;
    let (word, saved) = super::actions::enter_scope(e);
    if child != 0 {
        e.call(0x00c9_0510, &args![child]);
    }
    let old = e.mem.u32(this.addr() + FIELD_C);
    if old != 0 {
        e.call(0x00c9_05b0, &args![old]);
    }
    e.mem.set_u32(this.addr() + FIELD_C, child);
    e.mem.set_u32(word, saved);
}

// Typed from 00ca9da0
pub fn hk_malleable_constraint_cinfo_create_data(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_4: u32 = 4;
    const DATA_SIZE: u32 = 0x20;
    const VTABLE_DATA_ADAPTER: u32 = 0x010c_82ec;
    let (word, saved) = super::actions::enter_scope(e);
    if (e.mem.u32(this.addr() + FIELD_4)) == 0 {
        let block = super::allocator_tables::component_allocate_sized(e, DATA_SIZE);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ca_9aa0,
            crate::havok::methods::ahkp_malleable_constraint_data_construct(
                e,
                crate::word_as(block)
            )
        );
        e.mem.set_u32(block, VTABLE_DATA_ADAPTER);
        e.mem.set_u32(this.addr() + FIELD_4, block);
    }
    e.mem.set_u32(word, saved);
    DATA_SIZE
}

// Typed from 00ca9e60
pub fn bhk_malleable_constraint_create_clone(e: &mut Engine, this: Ptr, process_info: u32) -> u32 {
    const ARGUMENT: u32 = 0x10;
    let (word, saved) = super::actions::enter_scope(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    let clone = if block == 0 {
        0u32
    } else {
        component_construct_in_place_3(e, block);
        block
    };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_9730,
        crate::havok::bhk_constraint::bhk_constraint_copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(process_info)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00ca9f40
pub fn bhk_malleable_constraint_create_cinfo(e: &mut Engine, this: Ptr, created: u32) -> u32 {
    const FIELD_C: u32 = 0xc;
    const POOL_OBJECT: u32 = 0x011f_6238;
    const CINFO_SIZE: u32 = 0x14;
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const VTABLE_CINFO: u32 = 0x010c_8288;
    const FIELD_4: u32 = 4;
    const STEP: u32 = 4;
    let (word, saved) = super::actions::enter_scope(e);
    let me = this.addr();
    let was_empty = e.mem.u32(me + FIELD_C) == 0;
    e.mem.set_u8(created, u8::from(was_empty));
    if was_empty {
        let block = e.call(0x00aa_3e40, &args![POOL_OBJECT, CINFO_SIZE]).u32();
        let info = if block != 0 {
            e.mem.set_u32(block + FIELD_8, 1);
            e.mem.set_u32(block + FIELD_C, 0);
            e.mem.set_u32(block + FIELD_10, 0);
            e.mem.set_u32(block, VTABLE_CINFO);
            e.mem.set_u32(block + FIELD_4, 0);
            block + FIELD_4
        } else {
            0u32
        };
        e.mem.set_u32(me + FIELD_C, info);
        if e.mem.u32(me + FIELD_8) != 0 {
            let cinfo = if info != 0 { info - STEP } else { 0u32 };
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_9c80,
                crate::havok::bhk_constraint::bhk_constraint_copy_cinfo(
                    e,
                    crate::word_as(this),
                    crate::word_as(cinfo)
                )
            );
        }
    }
    e.mem.set_u32(word, saved);
    e.mem.u32(me + FIELD_C)
}

// Typed from 00caa3f0
pub fn bhklimitedhingeconstraint_create_data(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_4: u32 = 4;
    const DATA_SIZE: u32 = 0xe0;
    let (word, saved) = super::actions::enter_scope(e);
    if (e.mem.u32(this.addr() + FIELD_4)) == 0 {
        let block = super::allocator_tables::component_allocate_sized(e, DATA_SIZE);
        let data = e
            .call(0x00cb_9090, &engine_core::args![block])
            .ptr::<()>()
            .addr();
        e.mem.set_u32(this.addr() + FIELD_4, data);
    }
    e.mem.set_u32(word, saved);
    DATA_SIZE
}

// Typed from 00caa5d0
pub fn bhk_limited_hinge_constraint_create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    const FIELD_C: u32 = 0xc;
    const POOL_OBJECT: u32 = 0x011f_6238;
    const CINFO_SIZE: u32 = 0x14;
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const VTABLE_CINFO: u32 = 0x010c_5dc0;
    const FIELD_4: u32 = 4;
    const STEP: u32 = 4;
    let me = this.addr();
    let (word, saved) = super::actions::enter_scope(e);
    let empty = e.mem.u32(me + FIELD_C) == 0;
    e.mem.set_u8(created.addr(), u8::from(empty));
    if empty {
        let block = e.call(0x00aa_3e40, &args![POOL_OBJECT, CINFO_SIZE]).u32();
        let mut info = 0u32;
        if block != 0 {
            e.mem.set_u32(block + FIELD_8, 1);
            e.mem.set_u32(block + FIELD_C, 0);
            e.mem.set_u32(block + FIELD_10, 0);
            e.mem.set_u32(block, VTABLE_CINFO);
            e.mem.set_u32(block + FIELD_4, 0);
            info = block + FIELD_4;
        }
        e.mem.set_u32(me + FIELD_C, info);
        if e.mem.u32(me + FIELD_8) != 0 {
            let cinfo = if info != 0 { info - STEP } else { 0u32 };
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_9c80,
                crate::havok::bhk_constraint::bhk_constraint_copy_cinfo(
                    e,
                    crate::word_as(this),
                    crate::word_as(cinfo)
                )
            );
        }
    }
    let info = e.mem.u32(me + FIELD_C);
    e.mem.set_u32(word, saved);
    info
}

// Typed from 00cac920
pub fn hkp_character_proxy_set_position(e: &mut Engine, this: Ptr, position: Ptr) {
    const M_KEEP_CONTACT_TOLERANCE: u32 = 0x5c;
    const M_KEEP_DISTANCE: u32 = 0x58;
    const M_SHAPE_PHANTOM: u32 = 0x30;
    let tolerance = e.mem.f32(this.byte_add(M_KEEP_CONTACT_TOLERANCE).addr());
    let distance = e.mem.f32(this.byte_add(M_KEEP_DISTANCE).addr());
    let sum = crate::native::to_float(f64::from(tolerance) + f64::from(distance));
    let phantom = Ptr::<()>::new(e.mem.u32(this.byte_add(M_SHAPE_PHANTOM).addr()));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_e990,
        crate::havok::world_shapes::hkp_shape_phantom_set_position(
            e,
            crate::word_as(phantom),
            crate::word_as(position),
            crate::word_as(sum)
        )
    );
}

// Typed from 00cb1b80
pub fn hkmap_initialize_shift(e: &mut Engine, this: Ptr, storage: u32, byte_size: u32) {
    const SHIFT: u32 = 4;
    const M_NUM_ELEMS: u32 = 4;
    const NOT_OWNED: u32 = 0x8000_0000;
    const M_HASH_MOD: u32 = 8;
    let slots = byte_size >> SHIFT;
    e.mem.set_u32(this.addr(), storage);
    e.mem.set_u32(this.byte_add(M_NUM_ELEMS).addr(), NOT_OWNED);
    e.mem.set_i32(
        this.byte_add(M_HASH_MOD).addr(),
        i32::from_ne_bytes(slots.wrapping_sub(1).to_ne_bytes()),
    );
    for slot in 0..slots {
        let address = component_slot_address(e, this, slot);
        component_make_empty(e, address);
    }
}

// Typed from 00cb1c60
pub fn hk_map_base_find_key(e: &mut Engine, this: Ptr, key_low: u32, key_high: u32) -> u32 {
    const M_HASH_MOD: u32 = 8;
    const SHIFT: u32 = 4;
    const HASH_MULTIPLIER: u32 = 0x9e37_79b1;
    const FIELD_4: u32 = 4;
    let mask = e.mem.i32(this.byte_add(M_HASH_MOD).addr());
    if mask > 0 {
        let mut slot = ((key_low >> SHIFT).wrapping_mul(HASH_MULTIPLIER))
            & u32::from_ne_bytes(mask.to_ne_bytes());
        loop {
            let address = component_slot_address(e, this, slot);
            let (low, high) = (e.mem.u32(address), e.mem.u32(address + FIELD_4));
            if (low & high) == u32::MAX {
                break;
            }
            if (low == key_low) && (high == key_high) {
                return slot;
            }
            slot = slot.wrapping_add(1) & u32::from_ne_bytes(mask.to_ne_bytes());
        }
    }
    (u32::from_ne_bytes(mask.to_ne_bytes())).wrapping_add(1)
}

// Typed from 00cb1e00
pub fn hkmap_initialize_m_hash_mod(e: &mut Engine, this: Ptr) {
    const M_HASH_MOD: u32 = 8;
    const M_NUM_ELEMS: u32 = 4;
    const NOT_OWNED: u32 = 0x8000_0000;
    let slots = e.mem.i32(this.byte_add(M_HASH_MOD).addr()).wrapping_add(1);
    for slot in 0..u32::from_ne_bytes(slots.max(0).to_ne_bytes()) {
        let address = component_slot_address(e, this, slot);
        component_make_empty(e, address);
    }
    let count_word = e.mem.u32(this.byte_add(M_NUM_ELEMS).addr());
    e.mem
        .set_u32(this.byte_add(M_NUM_ELEMS).addr(), count_word & NOT_OWNED);
}

// Typed from 00cb30a0
pub fn bhk_rigid_body_t_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_2ff0,
        crate::havok::methods::bhk_rigid_body_t_destructor(e, crate::word_as(this))
    );
    if ((flags & 1) != 0) && (!this.is_null()) {
        let shift = u32::from(e.mem.u8(this.addr().wrapping_sub(1)));
        e.call(
            0x00aa_4060,
            &args![MEMORY_MANAGER, this.addr().wrapping_sub(shift)],
        );
    }
    this
}

// Typed from 00cb3a40
pub fn bhk_rigid_body_t_create_clone(e: &mut Engine, this: Ptr, process: u32) -> Ptr {
    const SLOT: u32 = 0xfc;
    let (word, saved) = super::actions::enter_scope(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    e.vcall(this.addr(), SLOT, &args![0u32]);
    let clone = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_39d0, crate::havok::rigid_body_serialization::bhkrigidbodyt_service::allocates_an_aligned_block_and_constructs_it(e));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_30d0, crate::havok::rigid_body_serialization::bhkrigidbodyt_dispatch::bhk_rigid_body_t_copy_members(e, this, clone.addr(), process));
    e.vcall(this.addr(), SLOT, &args![1u32]);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00cb76a0
pub fn bhk_sp_collision_object_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    const SCOPE_WORD: u32 = 0x2b4;
    const VALUE: u32 = 0x10;
    const ARGUMENT: u32 = 0x14;
    const OBJECT_VTABLE: u32 = 0x0106_6acc;
    let thread = e.tls();
    let saved = e.mem.u32(thread + SCOPE_WORD);
    e.mem.set_u32(thread + SCOPE_WORD, VALUE);
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    let mut clone = 0u32;
    if block != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_b910,
            crate::havok::components::bhknicollisionobject_construct(e, crate::word_as(block))
        );
        e.mem.set_u32(block, OBJECT_VTABLE);
        clone = block;
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c6_57f0,
        crate::dispatch::forward::forward_37(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(process)
        )
    );
    e.mem.set_u32(thread + SCOPE_WORD, saved);
    Ptr::<()>::new(clone)
}

// Typed from 00cb7800
pub fn bhk_sp_collision_object_add_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    const SCOPE_WORD: u32 = 0x2b4;
    const VALUE: u32 = 0x10;
    const CLASS_RTTI: u32 = 0x0126_83d0;
    const FIELD_A: u32 = 0xa;
    const FIELD_8: u32 = 8;
    const FIELD_E: u32 = 0xe;
    const FRAME_BYTES: u32 = 4;
    let thread = e.tls();
    let saved = e.mem.u32(thread + SCOPE_WORD);
    e.mem.set_u32(thread + SCOPE_WORD, VALUE);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_82c0, crate::havok::shapes_objects_and_actions::bhkpcollisionobject_record::bhk_p_collision_object_add_viewer_strings(e,crate::word_as(this),crate::word_as(strings)));
    let name = e.mem.u32(CLASS_RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(name)); registers name).u32();
    let array = strings.addr();
    let size = u32::from(e.mem.u16(array + FIELD_A));
    if size >= u32::from(e.mem.u16(array + FIELD_8)) {
        let grow_by = u32::from(e.mem.u16(array + FIELD_E));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_ad30,
            crate::ai::run_0096ad00::fn_0096ad30(
                e,
                crate::word_as(array),
                crate::word_as(grow_by + size)
            )
        );
    }
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        engine_core::typed_call!(
            crate::process::FAMILY,
            0x0096_ae90,
            crate::process::array::set_element(
                e,
                crate::word_as(array),
                crate::word_as(size),
                crate::word_as(slot)
            )
        );
    });
    e.mem.set_u32(thread + SCOPE_WORD, saved);
}

// Typed from 00cb7920
pub fn bhkmultisphereshape_initialize_globals(e: &mut Engine) -> u32 {
    const ARGUMENT: u32 = 0x14;
    let object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    if object == 0 {
        return 0;
    }
    component_construct_in_place_4(e, object);
    object
}

// Typed from 00cb79d0
pub fn bhk_multi_sphere_shape_create_clone(e: &mut Engine, this: Ptr, process_info: u32) -> u32 {
    const ARGUMENT: u32 = 0x14;
    const SLOT: u32 = 0xc4;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    let clone = if block != 0 {
        component_construct_in_place_4(e, block);
        block
    } else {
        0u32
    };
    e.vcall(this.addr(), SLOT, &args![clone, process_info]);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    clone
}

// Typed from 00cb7b80
pub fn bhk_multi_sphere_shape_init(e: &mut Engine, this: Ptr, info: u32) {
    const ARGUMENT: u32 = 0xa0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x8c;
    const SLOT_2: u32 = 0xbc;
    let me = this.addr();
    let (word, saved) = super::actions::enter_scope(e);
    let block = super::allocator_tables::component_allocate_sized(e, ARGUMENT);
    let spheres = e.mem.u32(info + FIELD_4);
    let count = e.mem.u32(info + FIELD_8);
    let shape = e
        .call(0x00d2_a760, &engine_core::args![block, spheres, count])
        .ptr::<()>()
        .addr();
    e.vcall(me, SLOT, &args![shape]);
    e.call(0x00c9_05b0, &args![shape]);
    e.vcall(me, SLOT_2, &args![info]);
    e.mem.set_u32(word, saved);
}

// Typed from 00cb8270
pub fn bhk_multi_sphere_shape_create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    const FIELD_C: u32 = 0xc;
    const POOL_OBJECT: u32 = 0x011f_6238;
    const ARGUMENT: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const EMPTY_CAPACITY: u32 = 0x8000_0000;
    let me = this.addr();
    let (word, saved) = super::actions::enter_scope(e);
    let empty = e.mem.u32(me + FIELD_C) == 0;
    e.mem.set_u8(created.addr(), u8::from(empty));
    if empty {
        let block = e.call(0x00aa_3e40, &args![POOL_OBJECT, ARGUMENT]).u32();
        if block != 0 {
            e.mem.set_u32(block, 0);
            e.mem.set_u32(block + FIELD_4, 0);
            e.mem.set_u32(block + FIELD_8, 0);
            e.mem.set_u32(block + FIELD_C, EMPTY_CAPACITY);
        }
        let has_shape = e.mem.u32(me + FIELD_8) != 0;
        e.mem.set_u32(me + FIELD_C, block);
        if has_shape {
            e.inline_helper().call(0x00cb_7c60, &args![this, block]);
        }
    }
    let info = e.mem.u32(me + FIELD_C);
    e.mem.set_u32(word, saved);
    info
}

// Typed from 00cb8330
pub fn bhk_multi_sphere_shape_kill_cinfo(e: &mut Engine, this: Ptr, flag: u32) {
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x10;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const SHIFT: u32 = 4;
    const EMPTY_CAPACITY: u32 = 0x8000_0000;
    const POOL_OBJECT: u32 = 0x011f_6238;
    let (word, saved) = super::actions::enter_scope(e);
    if (flag.to_le_bytes()[0]) != 0 {
        let info = e.mem.u32(this.addr() + FIELD_C);
        if info != 0 {
            let heap = component_allocator(e);
            let capacity = e.mem.u32(info + FIELD_C);
            e.mem.set_u32(info + FIELD_8, 0);
            if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
                let data = e.mem.u32(info + FIELD_4);
                e.vcall(
                    heap,
                    SLOT,
                    &args![data, (capacity & CAPACITY_MASK) << SHIFT],
                );
            }
            e.mem.set_u32(info + FIELD_4, 0);
            e.mem.set_u32(info + FIELD_C, EMPTY_CAPACITY);
            e.call(0x00aa_4060, &args![POOL_OBJECT, info]);
        }
        e.mem.set_u32(this.addr() + FIELD_C, 0);
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00cb86f0
pub fn bhk_orient_hinged_body_action_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    const SLOT: u32 = 0xc8;
    let (word, saved) = super::actions::enter_scope(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let clone = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_84f0,
        crate::havok::operations::bhkorienthingedbodyaction_construct(e)
    ))
    .ptr::<()>();
    e.vcall(this.addr(), SLOT, &args![clone, process]);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00cb88d0
pub fn bhk_orient_hinged_body_action_init(e: &mut Engine, this: Ptr, cinfo: Ptr) {
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x60;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x60;
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    const FIELD_10: u32 = 0x10;
    const FIELD_20: u32 = 0x20;
    const SLOT_2: u32 = 0x8c;
    const SLOT_3: u32 = 0xbc;
    let (word, saved) = super::actions::enter_scope(e);
    let allocator = component_allocator(e);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let info = cinfo.addr();
    let first = e.mem.u32(info + FIELD_4);
    let float_30 = engine_core::x87::x87_quiet_bits(e.mem.u32(info + FIELD_30));
    let float_34 = engine_core::x87::x87_quiet_bits(e.mem.u32(info + FIELD_34));
    let action = e
        .call(
            0x00d2_acf0,
            &args![
                block,
                first,
                info + FIELD_10,
                info + FIELD_20,
                float_30,
                float_34,
                0u32
            ],
        )
        .u32();
    e.vcall(this.addr(), SLOT_2, &args![action]);
    e.call(0x00c9_05b0, &args![action]);
    e.vcall(this.addr(), SLOT_3, &args![cinfo]);
    e.mem.set_u32(word, saved);
}

// Typed from 00cb9260
pub fn bhk_force_controller_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_d290, crate::nimain::time_controller::destruct(e, crate::word_as(this)); registers this);
    if ((flags & 1) != 0) && (this.addr() != 0) {
        let distance = u32::from(e.mem.u8(this.addr().wrapping_sub(1)));
        let block = this.addr().wrapping_sub(distance);
        e.call(0x00aa_4060, &args![MEMORY_MANAGER, block]);
    }
    this
}

// Typed from 00cb9290
pub fn bhk_force_controller_apply_force(e: &mut Engine, this: Ptr) {
    const TARGET: u32 = 0x2c;
    const FIELD_1C: u32 = 0x1c;
    const APPLY_TARGET_RTTI: u32 = 0x0126_7e64;
    const FIELD_18: u32 = 0x18;
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const FORCE_SCALE: u32 = 0x0101_6410;
    const TIME_LEFT: u32 = 0x50;
    const FRAME_BYTES: u32 = 0x10;
    const COUNT: u32 = 4;
    const FIELD_40: u32 = 0x40;
    const VALUE: u32 = 4;
    let target = (Ptr::<()>::new(e.mem.u32(this.byte_add(TARGET).addr()))).addr();
    if target == 0 {
        return;
    }
    let inner = e.mem.u32(target + FIELD_1C);
    if inner == 0 {
        return;
    }
    let cast = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3290,
        crate::dispatch::scene::cast(e, crate::word_as(inner), crate::word_as(APPLY_TARGET_RTTI))
    )
    .addr();
    if cast == 0 {
        return;
    }
    let limit = engine_core::x87::x87_quiet(e.mem.f32(cast + FIELD_18));
    let below_one = 1.0f32 > limit;
    if !below_one {
        return;
    }
    let middle = e.mem.u32(cast + FIELD_10);
    if middle == 0 {
        return;
    }
    let receiver = e.mem.u32(middle + FIELD_8);
    if receiver == 0 {
        return;
    }
    let scale = e.mem.f32(FORCE_SCALE);
    let time = engine_core::x87::x87_quiet(e.mem.f32(this.byte_add(TIME_LEFT).addr()));
    e.with_stack(FRAME_BYTES, |e, product| {
        for lane in 0..COUNT {
            let component = e.mem.f32((this.addr() + FIELD_40) + VALUE * lane);
            e.mem
                .set_f32(product.addr() + VALUE * lane, scale * component);
        }
        engine_core::typed_call!(
            crate::env::FAMILY,
            0x0063_1100,
            crate::env::water::apply_force(e, receiver, time, product.addr())
        );
    });
}

// Typed from 00cb9cb0
pub fn bs_simple_array_bone_transf_deallocate(e: &mut Engine, _this: Ptr, block: u32) {
    const POOL_OBJECT: u32 = 0x011f_6238;
    e.call(0x00aa_4060, &args![POOL_OBJECT, block]);
}

// Typed from 00cb9cc0
pub fn query_memory_manager_resize(e: &mut Engine, _this: u32, block: u32, count: u32) -> u32 {
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    const STRIDE: u32 = 4;
    e.call(
        0x00aa_4150,
        &args![MEMORY_MANAGER, block, count.wrapping_mul(STRIDE)],
    )
    .u32()
}

// Typed from 00cbb4e0
pub fn hkp_mouse_spring_action_hkp_mouse_spring_action(
    e: &mut Engine,
    this: Ptr,
    entity: u32,
) -> Ptr {
    const FIELD_40: u32 = 0x40;
    const DAMPING_DEFAULT: u32 = 0x0101_6248;
    const FIELD_44: u32 = 0x44;
    const ELASTICITY_DEFAULT: u32 = 0x0101_7870;
    const FIELD_48: u32 = 0x48;
    const MAX_FORCE_DEFAULT: u32 = 0x0101_b2d0;
    const FIELD_4C: u32 = 0x4c;
    const LIMIT_DEFAULT: u32 = 0x0101_ffc0;
    const MOUSE_SPRING_VTABLE: u32 = 0x010c_8e94;
    const FIELD_54: u32 = 0x54;
    const FIELD_58: u32 = 0x58;
    const FIELD_5C: u32 = 0x5c;
    const RECORD: u32 = 0x8000_0000;
    const LIMIT: u32 = 0x20;
    const STRIDE: u32 = 4;
    const FIELD_20: u32 = 0x20;
    const FIELD_50: u32 = 0x50;
    const FIELD_14: u32 = 0x14;
    const ACTION_NAME: u32 = 0x011b_1f3c;
    let base = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_b260,
        crate::havok::methods::hkp_unary_action_hkp_unary_action(
            e,
            crate::word_as(this),
            crate::word_as(entity),
            0u32
        )
    );
    for (offset, constant) in [
        (FIELD_40, DAMPING_DEFAULT),
        (FIELD_44, ELASTICITY_DEFAULT),
        (FIELD_48, MAX_FORCE_DEFAULT),
        (FIELD_4C, LIMIT_DEFAULT),
    ] {
        let bits = engine_core::x87::x87_quiet_bits(e.mem.u32(constant));
        e.mem.set_u32(base + offset, bits);
    }
    e.mem.set_u32(base, MOUSE_SPRING_VTABLE);
    e.mem.set_u32(base + FIELD_54, 0);
    e.mem.set_u32(base + FIELD_58, 0);
    e.mem.set_u32(base + FIELD_5C, RECORD);
    for offset in (0..LIMIT).step_by(STRIDE as usize) {
        e.mem.set_u32((base + FIELD_20) + offset, 0);
    }
    e.mem.set_u32(base + FIELD_50, u32::MAX);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c10,
        crate::havok::operations::hk_string_ptr_operator_assign(
            e,
            crate::word_as(base + FIELD_14),
            crate::word_as(ACTION_NAME)
        )
    );
    this
}

// Typed from 00cbca20
pub fn bhk_liquid_action_create_clone(e: &mut Engine, this: Ptr, process_info: u32) -> u32 {
    const ARGUMENT: u32 = 0x40;
    let (word, saved) = super::actions::enter_scope(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    let clone = if block != 0 {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00cb_c550,
            crate::dispatch::runtime_objects::bhk_liquid_action_ctor(e, crate::word_as(block))
        ))
        .ptr::<()>()
        .addr()
    } else {
        0u32
    };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_6800,
        crate::havok::unary_action::copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(process_info)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00cbd520
pub fn bhk_liquid_action_init(e: &mut Engine, this: Ptr, info: u32) {
    const FIELD_8: u32 = 8;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_C: u32 = 0xc;
    const FIELD_20: u32 = 0x20;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const ARGUMENT: u32 = 0x30;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x8c;
    const FRAME_BYTES: u32 = 8;
    const PROPERTY_ID: u32 = 0x0126_7b70;
    const FIND_KEY: u32 = 0x0120_43f8;
    const SLOT_2: u32 = 0xbc;
    let me = this.addr();
    let (word, saved) = super::actions::enter_scope(e);
    super::allocator_tables::component_copy_float(e, info + FIELD_8, me + FIELD_1C);
    super::allocator_tables::component_copy_float(e, info + FIELD_C, me + FIELD_20);
    super::allocator_tables::component_copy_float(e, info + FIELD_10, me + FIELD_14);
    super::allocator_tables::component_copy_float(e, info + FIELD_14, me + FIELD_18);
    let block = super::allocator_tables::component_allocate_sized(e, ARGUMENT);
    let hk_object = e.mem.u32(info + FIELD_4);
    let action = e
        .call(0x00d2_c910, &engine_core::args![block, hk_object, 0u32])
        .u32();
    e.vcall(me, SLOT, &args![action]);
    e.call(0x00c9_05b0, &args![action]);
    let hk_object = e.mem.u32(info + FIELD_4);
    let value = e.with_stack(FRAME_BYTES, |e, out| {
        let found = e
            .call(0x00c8_5ef0, &args![out, hk_object, PROPERTY_ID])
            .u32();
        e.mem.u32(found)
    });
    if value != 0 {
        let reference = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3290,
            crate::dispatch::scene::cast(e, crate::word_as(value), crate::word_as(FIND_KEY))
        )
        .addr();
        if reference != 0 {
            let node = e.mem.u32(reference + FIELD_8);
            if node != 0 {
                let target = e.mem.u32(node + FIELD_18);
                if target != 0 {
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_cbd0, crate::havok::shape_resources::bhk_liquid_action_set_target_object(e, crate::word_as(this), crate::word_as(target)); inline);
                }
            }
        }
    }
    e.vcall(me, SLOT_2, &args![info]);
    e.mem.set_u32(word, saved);
}

// Typed from 00cbd970
pub fn bhk_hinge_constraint_destruct(e: &mut Engine, this: Ptr) {
    const HINGE_VTABLE: u32 = 0x0108_fddc;
    const HINGE_COUNT: u32 = 0x0126_8434;
    e.mem.set_u32(this.addr(), HINGE_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(HINGE_COUNT);
    e.mem.set_u32(HINGE_COUNT, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_9640,
        crate::havok::bhk_constraint::bhk_constraint_destructor(e, crate::word_as(this))
    );
}

// Typed from 00cbdcb0
pub fn hk_hinge_constraint_cinfo_create_data(e: &mut Engine, this: Ptr) -> u32 {
    const DATA_SIZE: u32 = 0xb0;
    const FIELD_4: u32 = 4;
    {
        let (word, saved) = super::actions::enter_scope(e);
        if (e.mem.u32(this.addr() + FIELD_4)) == 0 {
            let block = super::constraint_context::component_havok_allocate(e, DATA_SIZE);
            let data = e
                .call(0x00cb_e7b0, &engine_core::args![block])
                .ptr::<()>()
                .addr();
            e.mem.set_u32(this.addr() + FIELD_4, data);
        }
        e.mem.set_u32(word, saved);
    };
    DATA_SIZE
}

// Typed from 00cbde40
pub fn bhk_hinge_constraint_create_cinfo(e: &mut Engine, this: Ptr, created: u32) -> u32 {
    const ARGUMENT: u32 = 0x14;
    const HINGE_CINFO_BLOCK_VTABLE: u32 = 0x0108_ff98;
    super::constraint_context::component_create_cinfo_block(
        e,
        this,
        created,
        ARGUMENT,
        HINGE_CINFO_BLOCK_VTABLE,
    )
}

// Typed from 00cbe750
pub fn hkp_hinge_constraint_data_is_valid(e: &mut Engine, this: Ptr, result: Ptr) -> Ptr {
    const ORTHONORMAL_TOLERANCE: u32 = 0x0101_7d00;
    const FRAME_BYTES: u32 = 4;
    const FIELD_20: u32 = 0x20;
    const FIELD_2: u32 = 2;
    const FIELD_60: u32 = 0x60;
    const FIELD_3: u32 = 3;
    let me = this.addr();
    let tolerance = engine_core::x87::x87_quiet_bits(e.mem.u32(ORTHONORMAL_TOLERANCE));
    e.with_stack(FRAME_BYTES, |e, flags| {
        let first = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_2e70, crate::havok::world_utilities::hkrotation_state::hk_rotation_is_orthonormal(e,crate::word_as(me + FIELD_20),crate::word_as(flags.addr() + FIELD_2),crate::word_as(tolerance)); registers me + FIELD_20, flags.addr() + FIELD_2, tolerance)
            .u32();
        if e.mem.u8(first) != 0 {
            let second = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_2e70, crate::havok::world_utilities::hkrotation_state::hk_rotation_is_orthonormal(e,crate::word_as(me + FIELD_60),crate::word_as(flags.addr() + FIELD_3),crate::word_as(tolerance)); registers me + FIELD_60, flags.addr() + FIELD_3, tolerance)
                .u32();
            if e.mem.u8(second) != 0 {
                e.mem.set_u8(result.addr(), 1);
                return result;
            }
        }
        e.mem.set_u8(result.addr(), 0);
        result
    })
}

// Typed from 00cbf2f0
pub fn bhkmultithreadedsystem_release(e: &mut Engine, this: Ptr) {
    const THREAD_CONTEXT: u32 = 0x2b4;
    const THREAD_CONTEXT_VALUE: u32 = 0x10;
    const UI_MT_RESOURCE_OWNER: u32 = 0xc;
    const P_JOB_QUEUE: u32 = 0x14;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x1c0;
    const P_JOB_THREAD_POOL: u32 = 0x18;
    let context = e.tls() + THREAD_CONTEXT;
    let previous = e.mem.u32(context);
    e.mem.set_u32(context, THREAD_CONTEXT_VALUE);
    if e.mem.u32(this.byte_add(UI_MT_RESOURCE_OWNER).addr()) != 0 {
        let queue = Ptr::<()>::new(e.mem.u32(this.byte_add(P_JOB_QUEUE).addr()));
        if !queue.is_null() {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d0_55c0,
                crate::havok::object_patches::destroy_job_storage(e, crate::word_as(queue))
            );
            let allocator = super::inertia_vectors::component_havok_allocator(e);
            e.vcall(allocator, SLOT, &args![queue, ARGUMENT]);
        }
        let pool = Ptr::<()>::new(e.mem.u32(this.byte_add(P_JOB_THREAD_POOL).addr()));
        e.mem
            .set_u32(this.byte_add(P_JOB_QUEUE).addr(), (Ptr::<()>::NULL).addr());
        if !pool.is_null() {
            e.call(0x00c9_05b0, &args![pool]);
        }
        e.mem.set_u32(
            this.byte_add(P_JOB_THREAD_POOL).addr(),
            (Ptr::<()>::NULL).addr(),
        );
    }
    e.mem.set_u32(this.byte_add(UI_MT_RESOURCE_OWNER).addr(), 0);
    e.mem.set_u32(context, previous);
}

// Typed from 00cc1d80
pub fn ni_extra_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OBJECT_VTABLE: u32 = 0x010c_94a4;
    const FIELD_14: u32 = 0x14;
    const FIELD_20: u32 = 0x20;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const ARRAY_VTABLE: u32 = 0x010c_9498;
    const NAME_STRING: u32 = 0x010c_9488;
    const FRAME_BYTES: u32 = 4;
    const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
    const STEP: u32 = 8;
    let object = this.addr();
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b2e0,
        crate::nimain::extra_data::construct(e, this)
    );
    e.mem.set_u32(object, OBJECT_VTABLE);
    e.mem.set_u32(object + FIELD_14, 0);
    e.mem.set_u32(object + FIELD_20, 1);
    e.mem.set_u32(object + FIELD_18, 0);
    e.mem.set_u32(object + FIELD_1C, 0);
    e.mem.set_u32(object + FIELD_10, 0);
    e.mem.set_u32(object + FIELD_C, ARRAY_VTABLE);
    let handle = e.call(0x00a5_b690, &args![NAME_STRING]).u32();
    e.with_stack(FRAME_BYTES, |e, cell| {
        e.mem.set_u32(cell.addr(), handle);
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(this), crate::word_as(cell)); registers this, cell);
        let handle = e.mem.u32(cell.addr());
        if handle != e.mem.u32(EMPTY_FIXED_STRING) {
            e.call(0x00fd_f1c4, &args![handle.wrapping_sub(STEP)]);
        }
    });
    this
}

// Typed from 00cc1e40
pub fn ni_extra_data_destruct(e: &mut Engine, this: Ptr) {
    const OBJECT_VTABLE: u32 = 0x010c_94a4;
    const FIELD_C: u32 = 0xc;
    const ARRAY_DESTRUCTOR_VTABLE: u32 = 0x010c_9490;
    const FIELD_10: u32 = 0x10;
    let object = this.addr();
    e.mem.set_u32(object, OBJECT_VTABLE);
    let (word, saved) = super::actions::enter_scope(e);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_1cf0, crate::havok::constraints_and_entities::bhkextradata_object::remove_all_releases_and_clears_every_entry(e,crate::word_as(object + FIELD_C)));
    e.mem.set_u32(word, saved);
    e.mem.set_u32(object + FIELD_C, ARRAY_DESTRUCTOR_VTABLE);
    let data = e.mem.u32(object + FIELD_10);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(data))
    );
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b300,
        crate::nimain::extra_data::destruct(e, this)
    );
}

// Typed from 00cc2080
pub fn bhkextradata_update_interlocked_increment(e: &mut Engine, this: Ptr, object: u32) {
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_14: u32 = 0x14;
    const FRAME_BYTES: u32 = 4;
    if object == 0 {
        return;
    }
    e.call(0x00fd_f1c0, &args![object + FIELD_4]);
    let array = this.addr() + FIELD_C;
    let used = e.mem.u32(array + FIELD_C);
    if used >= e.mem.u32(array + FIELD_8) {
        let growth = e.mem.u32(array + FIELD_14);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_1b40, crate::havok::constraints_and_entities::bhkextradata_object::set_size_grows_by_copying_entries_and_adding_references(e,crate::word_as(array),crate::word_as(growth.wrapping_add(used))));
    }
    e.with_stack(FRAME_BYTES, |e, cell| {
        e.mem.set_u32(cell.addr(), object);
        engine_core::typed_call!(
            crate::nimain::FAMILY,
            0x00cc_1a10,
            crate::nimain::bs_stream::set_at(e, Ptr::new(array), used, cell)
        );
    });
    super::inertia_vectors::component_release_ni_object(e, object);
}

// Typed from 00cc21f0
pub fn bhk_extra_data_link_object(e: &mut Engine, this: Ptr, stream: u32) {
    let (word, saved) = super::actions::enter_scope(e);
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b3b0,
        crate::nimain::extra_data::link_object(e, this, crate::word_as(stream))
    );
    let mut remaining = engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3460,
        crate::nimain::stream::get_number_of_link_ids(e, Ptr::new(stream))
    );
    if remaining > 0 {
        loop {
            let object = engine_core::typed_call!(
                crate::nimain::FAMILY,
                0x00a6_3430,
                crate::nimain::stream::get_object_from_link_id(e, Ptr::new(stream))
            );
            if object != 0 {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cc_2080,
                    crate::havok::world_shapes::bhkextradata_update_interlocked_increment(
                        e,
                        crate::word_as(this),
                        crate::word_as(object)
                    )
                );
            }
            remaining = remaining.wrapping_sub(1);
            if remaining == 0 {
                break;
            }
        }
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00cc22a0
pub fn bhk_extra_data_create_clone(e: &mut Engine, this: Ptr, context: u32) -> u32 {
    const OBJECT_SIZE: u32 = 0x24;
    let (word, saved) = super::actions::enter_scope(e);
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(OBJECT_SIZE))
    );
    let clone = if block != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_1d80,
            crate::havok::world_shapes::ni_extra_data_construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0u32
    };
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_2120, crate::havok::constraints_and_entities::bhkextradata_object::copy_into_clone_adds_each_entry_clone_and_restores_the_scope(e,crate::word_as(this),crate::word_as(clone),crate::word_as(context)));
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00cc2b60
pub fn bhkspringaction_update_binary_copy_cinfo(e: &mut Engine, this: Ptr, info: u32) {
    const FIELD_8: u32 = 8;
    const FROM: u32 = 0x50;
    const TO: u32 = 0x30;
    const FROM_2: u32 = 0x54;
    const TO_2: u32 = 0x34;
    const FROM_3: u32 = 0x58;
    const TO_3: u32 = 0x38;
    const FIELD_10: u32 = 0x10;
    const FIELD_30: u32 = 0x30;
    const FIELD_20: u32 = 0x20;
    const FIELD_40: u32 = 0x40;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_5D: u32 = 0x5d;
    const FIELD_3D: u32 = 0x3d;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_a800, crate::havok::triangle_and_weapon_shapes::support_21_copies_the_two_words_of_the_inner_object_object::copies_the_two_words_of_the_inner_object(e,crate::word_as(this),crate::word_as(info)));
    if this.addr() == 0 {
        return;
    }
    let havok = e.mem.u32(this.addr() + FIELD_8);
    if havok == 0 {
        return;
    }
    for (from, to) in [(FROM, TO), (FROM_2, TO_2), (FROM_3, TO_3)] {
        let bits = engine_core::x87::x87_quiet_bits(e.mem.u32(havok + from));
        e.mem.set_u32(info + to, bits);
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_4db0,
        crate::scene::unplaced_a_004::load_four_lane_floats(
            e,
            crate::word_as(info + FIELD_10),
            crate::word_as(havok + FIELD_30)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_4db0,
        crate::scene::unplaced_a_004::load_four_lane_floats(
            e,
            crate::word_as(info + FIELD_20),
            crate::word_as(havok + FIELD_40)
        )
    );
    let first = e.mem.u8(havok + FIELD_5C);
    e.mem.set_u8(info + FIELD_3C, first);
    let second = e.mem.u8(havok + FIELD_5D);
    e.mem.set_u8(info + FIELD_3D, second);
}

// Typed from 00cc2bc0
pub fn bhkspringaction_initialize_globals(e: &mut Engine) -> u32 {
    const ARGUMENT: u32 = 0x10;
    let object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    if object == 0 {
        return 0;
    }
    component_construct_in_place_5(e, object);
    object
}

// Typed from 00cc2c60
pub fn bhk_spring_action_create_clone(e: &mut Engine, this: Ptr, process_info: u32) -> u32 {
    const ARGUMENT: u32 = 0x10;
    const SLOT: u32 = 0xd0;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    let clone = if block != 0 {
        component_construct_in_place_5(e, block);
        block
    } else {
        0u32
    };
    e.vcall(this.addr(), SLOT, &args![clone, process_info]);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    clone
}

// Typed from 00cc3050
pub fn bhk_spring_action_init(e: &mut Engine, this: Ptr, info: u32) {
    const ARGUMENT: u32 = 0x60;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FROM: u32 = 0x34;
    const TO: u32 = 0x54;
    const FROM_2: u32 = 0x38;
    const TO_2: u32 = 0x58;
    const FROM_3: u32 = 0x30;
    const TO_3: u32 = 0x50;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_3D: u32 = 0x3d;
    const FIELD_5D: u32 = 0x5d;
    const FRAME_BYTES: u32 = 0x20;
    const FIELD_10: u32 = 0x10;
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    const FIELD_20: u32 = 0x20;
    const SLOT: u32 = 0x8c;
    const SLOT_2: u32 = 0xbc;
    let me = this.addr();
    let (word, saved) = super::actions::enter_scope(e);
    let block = super::allocator_tables::component_allocate_sized(e, ARGUMENT);
    let first = e.mem.u32(info + FIELD_4);
    let second = e.mem.u32(info + FIELD_8);
    let action = e
        .call(0x00d4_d340, &args![block, first, second, 0u32])
        .u32();
    for (from, to) in [(FROM, TO), (FROM_2, TO_2), (FROM_3, TO_3)] {
        let bits = engine_core::x87::x87_quiet_bits(e.mem.u32(info + from));
        e.mem.set_u32(action + to, bits);
    }
    let flag = e.mem.u8(info + FIELD_3C);
    e.mem.set_u8(action + FIELD_5C, flag);
    let flag = e.mem.u8(info + FIELD_3D);
    e.mem.set_u8(action + FIELD_5D, flag);
    e.with_stack(FRAME_BYTES, |e, vectors| {
        let second_vector = vectors.addr() + FIELD_10;
        for lane in 0..COUNT {
            let low = e.mem.u32((info + FIELD_10) + VALUE * lane);
            let high = e.mem.u32((info + FIELD_20) + VALUE * lane);
            e.mem.set_u32(vectors.addr() + VALUE * lane, low);
            e.mem.set_u32(second_vector + VALUE * lane, high);
        }
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_d410, crate::havok::springs_and_storage::hkpspringaction_agent::hkp_spring_action_set_positions_in_body_space(e,crate::word_as(action),crate::word_as(vectors),crate::word_as(second_vector)));
    });
    e.vcall(me, SLOT, &args![action]);
    e.call(0x00c9_05b0, &args![action]);
    e.vcall(me, SLOT_2, &args![info]);
    e.mem.set_u32(word, saved);
}

// Typed from 00cc33a0
pub fn bhkmotoraction_initialize_globals(e: &mut Engine) -> u32 {
    const ARGUMENT: u32 = 0x10;
    let object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    if object == 0 {
        return 0;
    }
    component_construct_in_place_6(e, object);
    object
}

// Typed from 00cc3540
pub fn bhk_motor_action_create_clone(e: &mut Engine, this: Ptr, process_info: u32) -> u32 {
    const ARGUMENT: u32 = 0x10;
    let (word, saved) = super::actions::enter_scope(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    let clone = if block != 0 {
        component_construct_in_place_6(e, block);
        block
    } else {
        0u32
    };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_6800,
        crate::havok::unary_action::copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(process_info)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00cc3710
pub fn bhk_motor_action_init(e: &mut Engine, this: Ptr, info: u32) {
    const ARGUMENT: u32 = 0x40;
    const FIELD_24: u32 = 0x24;
    const FIELD_20: u32 = 0x20;
    const FIELD_4: u32 = 4;
    const FRAME_BYTES: u32 = 0x10;
    const FIELD_0: u32 = 0;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0x8c;
    const SLOT_2: u32 = 0xbc;
    let me = this.addr();
    let (word, saved) = super::actions::enter_scope(e);
    let block = super::allocator_tables::component_allocate_sized(e, ARGUMENT);
    let gain = engine_core::x87::x87_quiet_bits(e.mem.u32(info + FIELD_24));
    let spin = engine_core::x87::x87_quiet_bits(e.mem.u32(info + FIELD_20));
    let hk_object = e.mem.u32(info + FIELD_4);
    let action = e.with_stack(FRAME_BYTES, |e, vector| {
        for offset in [FIELD_0, FIELD_4, FIELD_8, FIELD_C] {
            let lane = e.mem.u32((info + FIELD_10) + offset);
            e.mem.set_u32(vector.addr() + offset, lane);
        }
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_d720, crate::havok::mopp_compilation::hkpmotoraction_callback::hkp_motor_action_hkp_motor_action(e,crate::word_as(block),crate::word_as(hk_object),crate::word_as(vector),crate::word_as(spin),crate::word_as(gain)); registers block, hk_object, vector, spin, gain)
            .u32()
    });
    e.vcall(me, SLOT, &args![action]);
    e.call(0x00c9_05b0, &args![action]);
    e.vcall(me, SLOT_2, &args![info]);
    e.mem.set_u32(word, saved);
}

// Typed from 00cc3d30
pub fn bhk_dashpot_action_kill_cinfo(e: &mut Engine, this: Ptr, kill: u32) {
    const FIELD_C: u32 = 0xc;
    const POOL: u32 = 0x011f_6238;
    if (kill.to_le_bytes()[0]) == 0 {
        return;
    }
    let cinfo = e.mem.u32(this.addr() + FIELD_C);
    if cinfo != 0 {
        let adjust = u32::from(e.mem.u8(cinfo.wrapping_sub(1)));
        e.call(0x00aa_4060, &args![POOL, cinfo.wrapping_sub(adjust)]);
    }
    e.mem.set_u32(this.addr() + FIELD_C, 0);
}

// Typed from 00cc5930
pub fn bhkstiffspringconstraint_initialize_globals(e: &mut Engine) -> u32 {
    const ARGUMENT: u32 = 0x10;
    let object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    if object == 0 {
        return 0;
    }
    super::constraint_context::component_construct_in_place_7(e, object);
    object
}

// Typed from 00cc5ae0
pub fn hk_stiff_spring_constraint_cinfo_create_data(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_4: u32 = 4;
    const DATA_SIZE: u32 = 0x50;
    let (word, saved) = super::actions::enter_scope(e);
    if (e.mem.u32(this.addr() + FIELD_4)) == 0 {
        let block = super::allocator_tables::component_allocate_sized(e, DATA_SIZE);
        let data = e
            .call(0x00d4_f0f0, &engine_core::args![block])
            .ptr::<()>()
            .addr();
        e.mem.set_u32(this.addr() + FIELD_4, data);
    }
    e.mem.set_u32(word, saved);
    DATA_SIZE
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c6_61a0, bhk_memory_allocator_block_free(Ptr, Ptr, u32)),
        entry!(0x00c6_61d0, bhk_world_set_update_mode(u32)),
        entry!(0x00c6_6570, bhk_on_startup_callback_invoke()),
        entry!(0x00c6_6670, bhk_world_shutdown()),
        entry!(0x00c6_6c90, bhk_world_init(Ptr, Ptr)),
        entry!(0x00c6_6e70, bhk_world_kill_cinfo(Ptr, u8)),
        entry!(0x00c6_8750, bhkworld_update_global(Ptr, Ptr)),
        entry!(0x00c6_b070, bhk_world_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00c6_c3d0, bhk_ni_collision_object_synchronize(Ptr, u32)),
        entry!(0x00c6_c720, flt_min_initialize_step(Ptr, u32, f32)),
        entry!(0x00c7_4550, initialize_wind_strength_limit(f32, f32)),
        entry!(0x00c7_5100, bhkragdollcontroller_destruct(Ptr)),
        entry!(
            0x00c7_5ad0,
            bhkragdollcontroller_initialize_offset(Ptr, Ptr)
        ),
        entry!(0x00c7_6240, bhk_ragdoll_share_data_destruct(Ptr)),
        entry!(0x00c7_de30, bhk_ragdoll_controller_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c7_fc20, bs_simple_array_av_level_allocate(Ptr, u32) -> u32),
        entry!(0x00c7_fc40, bs_simple_array_av_level_reallocate(Ptr, u32, u32) -> u32),
        entry!(0x00c8_09e0, bhkutilfunctions_update_in_order(Ptr, Ptr)),
        entry!(0x00c8_4ec0, bhk_shape_can_share(Ptr, Ptr) -> bool),
        entry!(0x00c8_5660, hk_memory_router_aligned_free(u32, u32)),
        entry!(0x00c8_56c0, hk_memory_router_easy_free(u32, u32)),
        entry!(
            0x00c8_6610,
            hkp_motion_get_motion_state_and_velocities_and_deactivation_type(Ptr, Ptr)
        ),
        entry!(0x00c8_6660, hk_motion_state_assign(Ptr, Ptr)),
        entry!(0x00c8_6de0, bhkmousespringaction_initialize_globals() -> u32),
        entry!(0x00c8_7010, bhk_mouse_spring_action_create_clone(Ptr, u32) -> u32),
        entry!(0x00c8_71c0, bhkmousespringaction_update_pool_free(Ptr, u32)),
        entry!(0x00c8_7260, bhk_mouse_spring_action_init(Ptr, u32)),
        entry!(0x00c8_77b0, bhk_serializable_destructor(Ptr)),
        entry!(0x00c8_78c0, bhk_serializable_get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c8_7c90, bhk_ref_object_link(Ptr, u8)),
        entry!(0x00c8_7d20, bhk_ref_object_destruct(Ptr)),
        entry!(0x00c8_7fc0, construct() -> u32),
        entry!(0x00c8_8210, bhk_p_collision_object_create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c8_86c0, weapon_object_kill(u32)),
        entry!(0x00c8_8760, weapon_object_create_clone(u32, u32) -> u32),
        entry!(0x00c8_9540, weapon_object_create_weapon_object(u32, u32, u32, u32) -> u32),
        entry!(0x00c8_ae60, bhklistshape_construct() -> u32),
        entry!(0x00c8_af10, bhk_list_shape_create_clone(Ptr, u32) -> u32),
        entry!(0x00c8_b090, bhk_list_shape_init(Ptr, u32)),
        entry!(0x00c8_b9e0, bhk_list_shape_create_cinfo(Ptr, u32) -> u32),
        entry!(0x00c8_be30, bhk_list_shape_kill_cinfo(Ptr, u32)),
        entry!(0x00c8_cdb0, bhkrigidbody_initialize_count(Ptr)),
        entry!(0x00c8_cdf0, bhk_rigid_body_cinfo_scale(Ptr, f32)),
        entry!(0x00c8_da40, bhk_rigid_body_kill(Ptr)),
        entry!(0x00c8_f670, bhkrigidbody_initialize(Ptr, u32) -> Ptr),
        entry!(0x00c9_0db0, initialize(Ptr, f32)),
        entry!(0x00c9_0e00, construct_2(Ptr, u32) -> Ptr),
        entry!(
            0x00c9_8780,
            hkdebugdisplay_invoke_transform_point(Ptr, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x00c9_a460, bhk_entity_listener_add_entity(Ptr, u32)),
        entry!(0x00c9_a520, bhk_entity_listener_remove_entity(Ptr, u32)),
        entry!(0x00c9_ce00, hkp_entity_construct(Ptr, u32) -> Ptr),
        entry!(0x00c9_dc10, hkp_box_shape_get_aabb_impl(Ptr, Ptr, f32, Ptr)),
        entry!(0x00c9_e0f0, object_get(f32, f32) -> f32),
        entry!(0x00c9_e910, hkp_shape_phantom_set_transform(Ptr, Ptr)),
        entry!(0x00c9_e990, hkp_shape_phantom_set_position(Ptr, Ptr, f32)),
        entry!(0x00c9_ea00, hkp_shape_phantom_calc_aabb(Ptr, Ptr)),
        entry!(0x00c9_f320, update_release_held(u32, u32)),
        entry!(0x00c9_f3b0, bhk_phantom_destruct(Ptr)),
        entry!(0x00ca_0740, bhk_sphere_shape_copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00ca_2020, bhkragdollpenetrationutil_destruct(Ptr)),
        entry!(0x00ca_2aa0, bhk_ragdoll_penetration_util_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00ca_34c0, hkpackednitristripsshape_construct() -> u32),
        entry!(0x00ca_3570, hkpackednitristripsshape_destruct(u32)),
        entry!(0x00ca_4440, memory_manager_destruct(u32, u32) -> u32),
        entry!(0x00ca_47a0, hknitristripsshape_update_interlocked_increment(u32, u32) -> u32),
        entry!(0x00ca_4a90, hknitristripsshape_destruct(u32, u32) -> u32),
        entry!(0x00ca_56b0, bhk_packed_ni_tri_strips_shape_create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00ca_5870, bhk_packed_ni_tri_strips_shape_init(Ptr, u32)),
        entry!(
            0x00ca_5a80,
            bhkpackednitristripsshape_update_memory_manager_free(Ptr, u32)
        ),
        entry!(
            0x00ca_6720,
            bhk_ni_tri_strips_shape_copy_members(Ptr, Ptr, Ptr)
        ),
        entry!(0x00ca_6990, bhk_ni_tri_strips_shape_create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00ca_6e60, bhk_ni_tri_strips_shape_kill_cinfo(Ptr, u32)),
        entry!(0x00ca_76b0, bhk_ni_tri_strips_shape_link_object(Ptr, Ptr)),
        entry!(
            0x00ca_9940,
            hk_malleable_constraint_cinfo_apply_scale(f32, Ptr)
        ),
        entry!(0x00ca_99f0, bhkmalleableconstraint_construct() -> u32),
        entry!(
            0x00ca_9b40,
            ahkp_malleable_constraint_data_set_child(Ptr, u32)
        ),
        entry!(0x00ca_9da0, hk_malleable_constraint_cinfo_create_data(Ptr) -> u32),
        entry!(0x00ca_9e60, bhk_malleable_constraint_create_clone(Ptr, u32) -> u32),
        entry!(0x00ca_9f40, bhk_malleable_constraint_create_cinfo(Ptr, u32) -> u32),
        entry!(0x00ca_a3f0, bhklimitedhingeconstraint_create_data(Ptr) -> u32),
        entry!(0x00ca_a5d0, bhk_limited_hinge_constraint_create_cinfo(Ptr, Ptr) -> u32),
        entry!(0x00ca_c920, hkp_character_proxy_set_position(Ptr, Ptr)),
        entry!(0x00cb_1b80, hkmap_initialize_shift(Ptr, u32, u32)),
        entry!(0x00cb_1c60, hk_map_base_find_key(Ptr, u32, u32) -> u32),
        entry!(0x00cb_1e00, hkmap_initialize_m_hash_mod(Ptr)),
        entry!(0x00cb_30a0, bhk_rigid_body_t_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00cb_3a40, bhk_rigid_body_t_create_clone(Ptr, u32) -> Ptr),
        entry!(0x00cb_76a0, bhk_sp_collision_object_create_clone(Ptr, Ptr) -> Ptr),
        entry!(
            0x00cb_7800,
            bhk_sp_collision_object_add_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00cb_7920, bhkmultisphereshape_initialize_globals() -> u32),
        entry!(0x00cb_79d0, bhk_multi_sphere_shape_create_clone(Ptr, u32) -> u32),
        entry!(0x00cb_7b80, bhk_multi_sphere_shape_init(Ptr, u32)),
        entry!(0x00cb_8270, bhk_multi_sphere_shape_create_cinfo(Ptr, Ptr) -> u32),
        entry!(0x00cb_8330, bhk_multi_sphere_shape_kill_cinfo(Ptr, u32)),
        entry!(0x00cb_86f0, bhk_orient_hinged_body_action_create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00cb_88d0, bhk_orient_hinged_body_action_init(Ptr, Ptr)),
        entry!(0x00cb_9260, bhk_force_controller_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00cb_9290, bhk_force_controller_apply_force(Ptr)),
        entry!(
            0x00cb_9cb0,
            bs_simple_array_bone_transf_deallocate(Ptr, u32)
        ),
        entry!(0x00cb_9cc0, query_memory_manager_resize(u32, u32, u32) -> u32),
        entry!(0x00cb_b4e0, hkp_mouse_spring_action_hkp_mouse_spring_action(Ptr, u32) -> Ptr),
        entry!(0x00cb_ca20, bhk_liquid_action_create_clone(Ptr, u32) -> u32),
        entry!(0x00cb_d520, bhk_liquid_action_init(Ptr, u32)),
        entry!(0x00cb_d970, bhk_hinge_constraint_destruct(Ptr)),
        entry!(0x00cb_dcb0, hk_hinge_constraint_cinfo_create_data(Ptr) -> u32),
        entry!(0x00cb_de40, bhk_hinge_constraint_create_cinfo(Ptr, u32) -> u32),
        entry!(0x00cb_e750, hkp_hinge_constraint_data_is_valid(Ptr, Ptr) -> Ptr),
        entry!(0x00cb_f2f0, bhkmultithreadedsystem_release(Ptr)),
        entry!(0x00cc_1d80, ni_extra_data_construct(Ptr) -> Ptr),
        entry!(0x00cc_1e40, ni_extra_data_destruct(Ptr)),
        entry!(
            0x00cc_2080,
            bhkextradata_update_interlocked_increment(Ptr, u32)
        ),
        entry!(0x00cc_21f0, bhk_extra_data_link_object(Ptr, u32)),
        entry!(0x00cc_22a0, bhk_extra_data_create_clone(Ptr, u32) -> u32),
        entry!(
            0x00cc_2b60,
            bhkspringaction_update_binary_copy_cinfo(Ptr, u32)
        ),
        entry!(0x00cc_2bc0, bhkspringaction_initialize_globals() -> u32),
        entry!(0x00cc_2c60, bhk_spring_action_create_clone(Ptr, u32) -> u32),
        entry!(0x00cc_3050, bhk_spring_action_init(Ptr, u32)),
        entry!(0x00cc_33a0, bhkmotoraction_initialize_globals() -> u32),
        entry!(0x00cc_3540, bhk_motor_action_create_clone(Ptr, u32) -> u32),
        entry!(0x00cc_3710, bhk_motor_action_init(Ptr, u32)),
        entry!(0x00cc_3d30, bhk_dashpot_action_kill_cinfo(Ptr, u32)),
        entry!(0x00cc_5930, bhkstiffspringconstraint_initialize_globals() -> u32),
        entry!(0x00cc_5ae0, hk_stiff_spring_constraint_cinfo_create_data(Ptr) -> u32),
    ]
}
