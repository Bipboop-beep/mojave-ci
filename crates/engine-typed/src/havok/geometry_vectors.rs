use crate::native::Real as _;
use engine_core::{args, entry, AbiFn, Engine, Ptr};

fn component_set_identity_basis(e: &mut Engine, base: u32) {
    const FIELD_10: u32 = 0x10;
    const FIELD_20: u32 = 0x20;
    const RECORD: u32 = 0x3f80_0000;
    const FIELD_14: u32 = 0x14;
    const FIELD_28: u32 = 0x28;
    super::sdk::store4(e, base, ([0u32; 4]).map(f32::from_bits));
    super::sdk::store4(e, base + FIELD_10, ([0u32; 4]).map(f32::from_bits));
    super::sdk::store4(e, base + FIELD_20, ([0u32; 4]).map(f32::from_bits));
    e.mem.set_u32(base, RECORD);
    e.mem.set_u32(base + FIELD_14, RECORD);
    e.mem.set_u32(base + FIELD_28, RECORD);
}

fn component_tag_vertex(e: &mut Engine, vertex: u32, child_index: u32) {
    const FIELD_C: u32 = 0xc;
    const MASK: u32 = 0xc0ff_ffff;
    const SHIFT: u32 = 8;
    const MASK_2: u32 = 0x3f00_0000;
    let w = e.mem.u32(vertex + FIELD_C);
    e.mem.set_u32(
        vertex + FIELD_C,
        ((w & MASK).wrapping_add(child_index << SHIFT)) | MASK_2,
    );
}

fn component_type_property(e: &mut Engine, kind: u32, offset: u32) -> i32 {
    const TYPE_PROPERTIES: u32 = 0x011b_6ab0;
    const STRIDE: u32 = 0xc;
    i32::from(
        e.mem
            .i16((TYPE_PROPERTIES + kind.wrapping_mul(STRIDE)) + offset),
    )
}

fn component_node_wide(e: &mut Engine, manager: u32, index: u32) -> u32 {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d9_a4c0,
        crate::havok::methods::get_stride(e, crate::word_as(manager), crate::word_as(index))
    )
}

fn component_copy_vector(e: &mut Engine, from: u32, to: u32) {
    let lanes = super::sdk::load4(e, from).map(f32::to_bits);
    super::sdk::store4(e, to, lanes.map(f32::from_bits));
}

fn component_reserve_at_least(
    e: &mut Engine,
    allocator: u32,
    array: u32,
    wanted: u32,
    element: u32,
) {
    const FIELD_8: u32 = 8;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    let capacity = e.mem.u32(array + FIELD_8) & CAPACITY_MASK;
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) < i32::from_ne_bytes(wanted.to_ne_bytes()) {
        let doubled = capacity.wrapping_add(capacity);
        let target = if (i32::from_ne_bytes(wanted.to_ne_bytes()))
            < i32::from_ne_bytes(doubled.to_ne_bytes())
        {
            doubled
        } else {
            wanted
        };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(target),
                crate::word_as(element)
            )
        );
    }
}

fn component_array_reserve_for_append(
    e: &mut Engine,
    allocator: u32,
    array: u32,
    count: i32,
    element_size: u32,
) -> i32 {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    let new_size = e.mem.i32(array + FIELD_4).wrapping_add(count);
    let capacity = i32::from_ne_bytes((e.mem.u32(array + FIELD_8) & MASK).to_ne_bytes());
    if capacity < new_size {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if new_size < doubled {
            doubled
        } else {
            new_size
        };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(wanted),
                crate::word_as(element_size)
            )
        );
    }
    new_size
}

fn component_advance_by_size(e: &mut Engine, kind: u32, cursor: Ptr) {
    const SIZE_TABLE: u32 = 0x010e_b3d0;
    const STRIDE: u32 = 4;
    let size = e
        .mem
        .u32(SIZE_TABLE.wrapping_add(kind.wrapping_mul(STRIDE)));
    let at = e.mem.u32(cursor.addr());
    e.mem.set_u32(cursor.addr(), at.wrapping_add(size));
}

fn component_locate_block(e: &mut Engine, this: u32, time: f32, slots: u32) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let (block_at, fraction_at, key_at, delta_at) =
        (slots, slots + FIELD_4, slots + FIELD_8, slots + FIELD_C);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_f7c0,
        crate::havok::animation_tracks::hka_animation_get_frame_and_delta(
            e,
            crate::word_as(this),
            crate::word_as(engine_core::x87::x87_quiet(time)),
            crate::word_as(block_at),
            crate::word_as(delta_at)
        )
    );
    let frame = e.mem.u32(block_at);
    let delta = engine_core::x87::x87_quiet(e.mem.f32(delta_at));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_4720,
        crate::havok::animation_tracks::hka_spline_compressed_animation_get_block_and_time(
            e,
            crate::word_as(this),
            crate::word_as(frame),
            crate::word_as(delta),
            crate::word_as(block_at),
            crate::word_as(fraction_at),
            crate::word_as(key_at)
        )
    );
}

fn component_sample_float_track(
    e: &mut Engine,
    this: u32,
    fraction: f32,
    key: u32,
    byte: u8,
    cursor_at: u32,
    out: u32,
) {
    const MASK: u8 = 0xf9;
    const MASK_2: u8 = 3;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_3f10,
        crate::havok::vehicle_meshes::hkasplinecompressedanimation_update_static_or_animated(
            e,
            crate::word_as(this),
            crate::word_as(fraction),
            crate::word_as(key),
            crate::word_as(u32::from(byte & MASK)),
            crate::word_as(u32::from((byte >> 1) & MASK_2)),
            crate::word_as(cursor_at),
            crate::word_as(out)
        )
    );
}

fn component_copy_bits(e: &mut Engine, from: u32, to: u32) {
    let v = super::sdk::load4(e, from).map(f32::to_bits);
    super::sdk::store4(e, to, v.map(f32::from_bits));
}

// Typed from 00d4d9d0
pub fn hkp_dashpot_action_clone(e: &mut Engine, this: Ptr, entities: u32, others: u32) -> u32 {
    const FIELD_4: u32 = 4;
    const LIMIT: u32 = 2;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ACTION_SIZE: u32 = 0x60;
    const FIELD_20: u32 = 0x20;
    const FIELD_30: u32 = 0x30;
    const FIELD_50: u32 = 0x50;
    const FIELD_40: u32 = 0x40;
    const FIELD_44: u32 = 0x44;
    let me = this.addr();
    if (e.mem.u32(entities + FIELD_4) != LIMIT) || (e.mem.u32(others + FIELD_4) != 0) {
        return 0;
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ACTION_SIZE]).u32();
    e.mem.set_u16(
        block + FIELD_4,
        u16::from_le_bytes([ACTION_SIZE.to_le_bytes()[0], ACTION_SIZE.to_le_bytes()[1]]),
    );
    let data = e.mem.u32(entities);
    let (first, second) = (e.mem.u32(data), e.mem.u32(data + FIELD_4));
    let user = e.mem.u32(me + FIELD_10);
    e.inline_helper()
        .call(
            0x00d4_d980,
            &engine_core::args![Ptr::<()>::new(block), first, second, user],
        )
        .ptr::<()>();
    for offset in [FIELD_20, FIELD_30, FIELD_50] {
        let lanes = super::sdk::load4(e, me + offset);
        super::sdk::store4(e, block + offset, lanes);
    }
    for offset in [FIELD_40, FIELD_44] {
        let bits = e.mem.u32(me + offset);
        e.mem
            .set_u32(block + offset, engine_core::x87::x87_quiet_bits(bits));
    }
    block
}

// Typed from 00d4dbe0
pub fn hkp_angular_dashpot_action_construct(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    user_data: u32,
) -> Ptr {
    const DEFAULT_STRENGTH: u32 = 0x0101_e2bc;
    const FIELD_30: u32 = 0x30;
    const ANGULAR_DASHPOT_VTABLE: u32 = 0x010d_09f4;
    const DEFAULT_DAMPING: u32 = 0x0101_3ea4;
    const FIELD_34: u32 = 0x34;
    const DEFAULT_ROTATION: u32 = 0x010c_71b0;
    const FIELD_20: u32 = 0x20;
    let base = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_4d80,
        crate::havok::operations::hkp_binary_action_construct(
            e,
            crate::word_as(this),
            crate::word_as(body_a),
            crate::word_as(body_b),
            crate::word_as(user_data)
        )
    );
    let strength = engine_core::x87::x87_quiet(e.mem.f32(DEFAULT_STRENGTH));
    e.mem.set_f32(base + FIELD_30, strength);
    e.mem.set_u32(base, ANGULAR_DASHPOT_VTABLE);
    let damping = engine_core::x87::x87_quiet(e.mem.f32(DEFAULT_DAMPING));
    e.mem.set_f32(base + FIELD_34, damping);
    super::capsule_triangle_agent::copy_vec(e, DEFAULT_ROTATION, base + FIELD_20);
    this
}

// Typed from 00d4dc30
pub fn hkp_angular_dashpot_action_clone(e: &mut Engine, this: Ptr, bodies: u32, other: u32) -> Ptr {
    const FIELD_4: u32 = 4;
    const LIMIT: u32 = 2;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ACTION_SIZE: u32 = 0x40;
    const FIELD_20: u32 = 0x20;
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    if (e.mem.u32(bodies + FIELD_4) != LIMIT) || (e.mem.u32(other + FIELD_4) != 0) {
        return Ptr::<()>::new(0);
    }
    let base = this.addr();
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ACTION_SIZE]).u32();
    e.mem.set_u16(
        block + FIELD_4,
        u16::from_le_bytes([ACTION_SIZE.to_le_bytes()[0], ACTION_SIZE.to_le_bytes()[1]]),
    );
    let array = e.mem.u32(bodies);
    let (body_a, body_b) = (e.mem.u32(array), e.mem.u32(array + FIELD_4));
    let user_data = e.mem.u32(base + FIELD_10);
    let copy = e
        .inline_helper()
        .call(
            0x00d4_dbe0,
            &args![Ptr::<()>::new(block), body_a, body_b, user_data],
        )
        .ptr::<()>();
    super::capsule_triangle_agent::copy_vec(e, base + FIELD_20, block + FIELD_20);
    let strength = engine_core::x87::x87_quiet(e.mem.f32(base + FIELD_30));
    e.mem.set_f32(block + FIELD_30, strength);
    let damping = engine_core::x87::x87_quiet(e.mem.f32(base + FIELD_34));
    e.mem.set_f32(block + FIELD_34, damping);
    copy
}

// Typed from 00d4edc0
pub fn hkp_wheel_constraint_data_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const VTABLE: u32 = 0x010d_0a64;
    const FIELD_10: u32 = 0x10;
    const NEGATIVE_HALF: u32 = 0x0102_295c;
    const FIELD_A4: u32 = 0xa4;
    const FIELD_A2: u32 = 0xa2;
    const HALF_F32: u32 = 0x0101_6248;
    const FIELD_AE: u32 = 0xae;
    const FIELD_A8: u32 = 0xa8;
    const FIELD_BA: u32 = 0xba;
    const FIELD_BE: u32 = 0xbe;
    const VALUE: u8 = 2;
    const FIELD_B0: u32 = 0xb0;
    const FIELD_B4: u32 = 0xb4;
    const FIELD_D0: u32 = 0xd0;
    const FIELD_100: u32 = 0x100;
    const FIELD_20: u32 = 0x20;
    const FIELD_50: u32 = 0x50;
    const FIELD_60: u32 = 0x60;
    const FIELD_70: u32 = 0x70;
    const FIELD_80: u32 = 0x80;
    const RECORD: u32 = 0x3f80_0000;
    const FIELD_74: u32 = 0x74;
    const FIELD_88: u32 = 0x88;
    const FIELD_90: u32 = 0x90;
    const FIELD_132: u32 = 0x132;
    let t = this.addr();
    e.mem.set_u16(t + FIELD_6, 1);
    e.mem.set_u32(t + FIELD_8, 0);
    e.mem.set_u32(t, VTABLE);
    e.inline_helper()
        .call(0x00d4_f000, &args![Ptr::<()>::new(t + FIELD_10)]);
    let negative_half = engine_core::x87::x87_quiet_bits(e.mem.u32(NEGATIVE_HALF));
    e.mem.set_u32(t + FIELD_A4, negative_half);
    e.mem.set_u8(t + FIELD_A2, 0);
    let half = engine_core::x87::x87_quiet_bits(e.mem.u32(HALF_F32));
    e.mem.set_u8(t + FIELD_AE, 0);
    e.mem.set_u32(t + FIELD_A8, half);
    e.mem.set_u8(t + FIELD_BA, 1);
    e.mem.set_u8(t + FIELD_BE, VALUE);
    e.mem.set_u32(t + FIELD_B0, 0);
    e.mem.set_u32(t + FIELD_B4, 0);
    component_set_identity_basis(e, t + FIELD_D0);
    component_set_identity_basis(e, t + FIELD_100);
    component_set_identity_basis(e, t + FIELD_20);
    super::sdk::store4(e, t + FIELD_50, ([0u32; 4]).map(f32::from_bits));
    super::sdk::store4(e, t + FIELD_60, ([0u32; 4]).map(f32::from_bits));
    super::sdk::store4(e, t + FIELD_70, ([0u32; 4]).map(f32::from_bits));
    super::sdk::store4(e, t + FIELD_80, ([0u32; 4]).map(f32::from_bits));
    e.mem.set_u32(t + FIELD_60, RECORD);
    e.mem.set_u32(t + FIELD_74, RECORD);
    e.mem.set_u32(t + FIELD_88, RECORD);
    super::sdk::store4(e, t + FIELD_90, ([0u32; 4]).map(f32::from_bits));
    e.mem.set_u8(t + FIELD_132, 0);
    this
}

// Typed from 00d4fe80
pub fn prismatic_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const PRISMATIC_VTABLE: u32 = 0x010d_0b3c;
    const FIELD_10: u32 = 0x10;
    const FIELD_20: u32 = 0x20;
    const FIELD_30: u32 = 0x30;
    const FIELD_40: u32 = 0x40;
    const FIELD_50: u32 = 0x50;
    const FIELD_60: u32 = 0x60;
    const FIELD_70: u32 = 0x70;
    const FIELD_80: u32 = 0x80;
    const FIELD_90: u32 = 0x90;
    const FIELD_34: u32 = 0x34;
    const FIELD_48: u32 = 0x48;
    const FIELD_74: u32 = 0x74;
    const FIELD_88: u32 = 0x88;
    const FIELD_C6: u32 = 0xc6;
    const DEFAULT_LOWER_LIMIT: u32 = 0x0104_e148;
    const FIELD_C8: u32 = 0xc8;
    const FIELD_B3: u32 = 0xb3;
    const DEFAULT_UPPER_LIMIT: u32 = 0x0104_da48;
    const FIELD_CC: u32 = 0xcc;
    const FIELD_B4: u32 = 0xb4;
    const FIELD_A2: u32 = 0xa2;
    const FIELD_A8: u32 = 0xa8;
    const MOTOR: u32 = 0xac;
    const FIELD_A3: u32 = 0xa3;
    const FIELD_BA: u32 = 0xba;
    const FIELD_A4: u32 = 0xa4;
    const VALUE: u16 = 0x40;
    const FIELD_A6: u32 = 0xa6;
    const VALUE_2: u16 = 0x44;
    const FIELD_BB: u32 = 0xbb;
    const VALUE_3: u8 = 3;
    const FIELD_BE: u32 = 0xbe;
    const FIELD_C2: u32 = 0xc2;
    const VALUE_4: u8 = 2;
    let data = this.addr();
    e.mem.set_u16(data + FIELD_6, 1);
    e.mem.set_u32(data + FIELD_8, 0);
    e.mem.set_u32(data, PRISMATIC_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_ff60,
        crate::havok::lifecycle::hkpprismaticconstraintdata_initialize(
            e,
            crate::word_as(Ptr::<()>::new(data + FIELD_10))
        )
    );
    for offset in [
        FIELD_20, FIELD_30, FIELD_40, FIELD_50, FIELD_60, FIELD_70, FIELD_80, FIELD_90,
    ] {
        super::sdk::store4(e, data + offset, [0.0f32; 4]);
    }
    for offset in [FIELD_20, FIELD_34, FIELD_48, FIELD_60, FIELD_74, FIELD_88] {
        e.mem.set_f32(data + offset, 1.0f32);
    }
    e.mem.set_u8(data + FIELD_C6, 0);
    let lower = engine_core::x87::x87_quiet_bits(e.mem.u32(DEFAULT_LOWER_LIMIT));
    e.mem.set_u32(data + FIELD_C8, lower);
    e.mem.set_u8(data + FIELD_B3, 0);
    let upper = engine_core::x87::x87_quiet_bits(e.mem.u32(DEFAULT_UPPER_LIMIT));
    e.mem.set_u32(data + FIELD_CC, upper);
    e.mem.set_f32(data + FIELD_B4, 0.0f32);
    e.mem.set_u8(data + FIELD_A2, 0);
    e.mem.set_f32(data + FIELD_A8, 0.0f32);
    e.mem.set_u32(data + MOTOR, 0);
    e.mem.set_u8(data + FIELD_A3, 0);
    e.mem.set_u8(data + FIELD_BA, 0);
    e.mem.set_u16(data + FIELD_A4, VALUE);
    e.mem.set_u16(data + FIELD_A6, VALUE_2);
    e.mem.set_u8(data + FIELD_BB, VALUE_3);
    e.mem.set_u8(data + FIELD_BE, 1);
    e.mem.set_u8(data + FIELD_C2, VALUE_4);
    this
}

// Typed from 00d503c0
pub fn hkpgenericconstraintdata_update_linear_bilateral(
    e: &mut Engine,
    _cursor: Ptr,
    _floats: Ptr,
    _schema: Ptr,
    data: Ptr,
    info: Ptr,
    extra: u32,
) {
    const FRAME_BYTES: u32 = 0x30;
    const WORD_COUNT: u32 = 8;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const ARGUMENT: u32 = 3;
    let data = data.addr();
    e.with_stack(FRAME_BYTES, |e, frame| {
        let block = frame.addr();
        crate::dispatch::copy_words(e, data, block, WORD_COUNT);
        e.mem.set_f32(block + FIELD_20, 1.0f32);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_f280, crate::havok::packfile_agents::hkp1dbilateralconstraintbuildjacobian_dispatch::hk1d_linear_bilateral_constraint_build_jacobian(e,crate::word_as(block),crate::word_as(info),crate::word_as(extra)));
        e.mem.set_f32(block + FIELD_20, 0.0f32);
        e.mem.set_f32(block + FIELD_24, 1.0f32);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_f280, crate::havok::packfile_agents::hkp1dbilateralconstraintbuildjacobian_dispatch::hk1d_linear_bilateral_constraint_build_jacobian(e,crate::word_as(block),crate::word_as(info),crate::word_as(extra)));
        e.mem.set_f32(block + FIELD_24, 0.0f32);
        e.mem.set_f32(block + FIELD_28, 1.0f32);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_f280, crate::havok::packfile_agents::hkp1dbilateralconstraintbuildjacobian_dispatch::hk1d_linear_bilateral_constraint_build_jacobian(e,crate::word_as(block),crate::word_as(info),crate::word_as(extra)));
    });
    super::collision_agents::component_add_rows(e, data, ARGUMENT);
}

// Typed from 00d50520
pub fn get_constraint_info(e: &mut Engine, this: Ptr, info: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    const FIELD_14: u32 = 0x14;
    const VALUE_2: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    const WORD_COUNT: u32 = 4;
    let (this, info) = (this.addr(), info.addr());
    e.mem.set_u32(info + FIELD_10, this + FIELD_C);
    for word in 0..COUNT {
        e.mem.set_u32(info + VALUE * word, 0);
    }
    e.mem.set_u32(info + FIELD_14, VALUE_2);
    crate::dispatch::copy_words(e, this + FIELD_18, info, WORD_COUNT);
}

// Typed from 00d50e10
pub fn hkpgenericconstraintdata_update_angular_bilateral(
    e: &mut Engine,
    _cursor: Ptr,
    _floats: Ptr,
    _schema: Ptr,
    data: Ptr,
    info: Ptr,
    extra: u32,
) {
    const FRAME_BYTES: u32 = 0x60;
    const FIELD_30: u32 = 0x30;
    const FIELD_50: u32 = 0x50;
    const WORD_COUNT: u32 = 4;
    const FIELD_90: u32 = 0x90;
    const FIELD_20: u32 = 0x20;
    const FIELD_70: u32 = 0x70;
    const FIELD_10: u32 = 0x10;
    const FIELD_60: u32 = 0x60;
    const FIELD_A0: u32 = 0xa0;
    const FIELD_80: u32 = 0x80;
    const ARGUMENT: u32 = 3;
    let data = data.addr();
    e.with_stack(FRAME_BYTES, |e, frame| {
        let low = frame.addr();
        let high = low + FIELD_30;
        crate::dispatch::copy_words(e, data + FIELD_50, high, WORD_COUNT);
        crate::dispatch::copy_words(e, data + FIELD_90, high + FIELD_20, WORD_COUNT);
        crate::dispatch::copy_words(e, data + FIELD_70, high + FIELD_10, WORD_COUNT);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_ee80, crate::havok::packfile_agents::hkp1dbilateralconstraintbuildjacobian_dispatch::the_one_row_angular_record_negates_the_axis_for_the_second_body(e,crate::word_as(high),crate::word_as(info),crate::word_as(extra)));
        crate::dispatch::copy_words(e, data + FIELD_60, low, WORD_COUNT);
        crate::dispatch::copy_words(e, data + FIELD_A0, low + FIELD_20, WORD_COUNT);
        crate::dispatch::copy_words(e, high, low + FIELD_10, WORD_COUNT);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_ee80, crate::havok::packfile_agents::hkp1dbilateralconstraintbuildjacobian_dispatch::the_one_row_angular_record_negates_the_axis_for_the_second_body(e,crate::word_as(low),crate::word_as(info),crate::word_as(extra)));
        crate::dispatch::copy_words(e, data + FIELD_80, low + FIELD_20, WORD_COUNT);
        crate::dispatch::copy_words(e, low, low + FIELD_10, WORD_COUNT);
        crate::dispatch::copy_words(e, high + FIELD_10, low, WORD_COUNT);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_ee80, crate::havok::packfile_agents::hkp1dbilateralconstraintbuildjacobian_dispatch::the_one_row_angular_record_negates_the_axis_for_the_second_body(e,crate::word_as(low),crate::word_as(info),crate::word_as(extra)));
    });
    super::collision_agents::component_add_rows(e, data, ARGUMENT);
}

// Typed from 00d541b0
pub fn hkp_ball_and_socket_constraint_data_set_in_body_space(
    e: &mut Engine,
    this: Ptr,
    pivot_a: Ptr,
    pivot_b: Ptr,
) {
    const FIELD_20: u32 = 0x20;
    const FIELD_30: u32 = 0x30;
    super::capsule_triangle_agent::copy_vec(e, pivot_a.addr(), this.addr() + FIELD_20);
    super::capsule_triangle_agent::copy_vec(e, pivot_b.addr(), this.addr() + FIELD_30);
}

// Typed from 00d57830
pub fn hkp_cylinder_shape_get_centre_impl(e: &mut Engine, this: Ptr, out: Ptr) {
    const VERTEX_A: u32 = 0x20;
    const VERTEX_B: u32 = 0x30;
    const HALF: u32 = 0x0101_6248;
    let a = super::sdk::load4(e, this.addr() + VERTEX_A);
    let b = super::sdk::load4(e, this.addr() + VERTEX_B);
    let half = e.mem.f32(HALF);
    let sum = super::sdk::add4(b, a);
    super::sdk::store4(e, out.addr(), sum.map(|lane| half * lane));
}

// Typed from 00d57870
pub fn hkp_cylinder_shape_get_first_vertex(e: &mut Engine, this: Ptr, out: Ptr) {
    const VERTEX_B: u32 = 0x30;
    super::capsule_triangle_agent::copy_vec(e, this.addr() + VERTEX_B, out.addr());
}

// Typed from 00d58d20
pub fn hkp_convex_vertices_shape_get_centre_impl(e: &mut Engine, this: Ptr, out: Ptr) {
    const AABB_CENTRE: u32 = 0x30;
    super::capsule_triangle_agent::copy_vec(e, this.addr() + AABB_CENTRE, out.addr());
}

// Typed from 00d5d770
pub fn hkpconvextransformshape_initialize_count(e: &mut Engine, this: Ptr, transform: u32) {
    const COUNT: u32 = 4;
    const VALUE: u32 = 0x10;
    const TRANSFORM: u32 = 0x20;
    for index in 0..COUNT {
        super::capsule_triangle_agent::copy_vec(
            e,
            transform + VALUE * index,
            (this.addr() + TRANSFORM) + VALUE * index,
        );
    }
}

// Typed from 00d5d7a0
pub fn hkp_convex_transform_shape_constructor(
    e: &mut Engine,
    this: Ptr,
    shape: Ptr,
    transform: Ptr,
    flag: u32,
) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const SHAPE_TYPE: u32 = 0xc;
    const VTABLE: u32 = 0x010d_102c;
    const COUNT: u32 = 4;
    const VALUE: u32 = 0x10;
    const TRANSFORM: u32 = 0x20;
    let radius = engine_core::x87::x87_quiet(e.mem.f32(shape.addr() + FIELD_10));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_e340,
        crate::havok::methods::hkp_convex_transform_shape_base_ctor(
            e,
            crate::word_as(this),
            crate::word_as(SHAPE_TYPE),
            crate::word_as(radius),
            crate::word_as(shape),
            crate::word_as(flag)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE);
    for index in 0..COUNT {
        super::capsule_triangle_agent::copy_vec(
            e,
            transform.addr() + VALUE * index,
            (this.addr() + TRANSFORM) + VALUE * index,
        );
    }
    this
}

// Typed from 00d5e100
pub fn initialize_shift(e: &mut Engine, this: Ptr, ids: Ptr, count: i32, out: Ptr) {
    const SHIFT: u32 = 8;
    const MASK: u32 = 0xff;
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0x3c;
    const STEP: u32 = 2;
    const STEP_2: u32 = 0x10;
    let mut id_address = ids.addr();
    let mut out_address = out.addr();
    let mut remaining = count;
    while remaining > 0 {
        let id = u32::from(e.mem.u16(id_address));
        let child_index = id >> SHIFT;
        let low = id & MASK;
        let target = super::components::component_child(e, this, child_index);
        e.with_stack(FRAME_BYTES, |e, slot| {
            e.mem.set_u32(slot.addr(), low);
            e.vcall(target, SLOT, &args![slot, 1u32, out_address]);
        });
        component_tag_vertex(e, out_address, child_index);
        id_address = id_address.wrapping_add(STEP);
        out_address = out_address.wrapping_add(STEP_2);
        remaining -= 1;
    }
}

// Typed from 00d63ff0
pub fn hkpswepttransformdisplayviewer_get_offset(e: &mut Engine, this: Ptr, key: u32) -> i32 {
    const FIELD_34: u32 = 0x34;
    const FIELD_30: u32 = 0x30;
    const STEP: u32 = 4;
    let object = this.addr();
    let count = i32::from_ne_bytes(e.mem.u32(object + FIELD_34).to_ne_bytes());
    let mut index = 0i32;
    if count > 0 {
        let mut cursor = e.mem.u32(object + FIELD_30);
        loop {
            let record = e.mem.u32(cursor);
            if e.mem.u32(record) == key {
                return index;
            }
            index = index.wrapping_add(1);
            cursor = cursor.wrapping_add(STEP);
            if index >= count {
                break;
            }
        }
    }
    -1
}

// Typed from 00d6b4b0
pub fn hka_key_frame_hierarchy_utility_initialize(e: &mut Engine, list: Ptr, out: Ptr) {
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 4;
    const FROM: u32 = 0x140;
    const FROM_2: u32 = 0x160;
    const TO: u32 = 0x10;
    const FROM_3: u32 = 0x1b0;
    const TO_2: u32 = 0x20;
    const FROM_4: u32 = 0x1c0;
    const TO_3: u32 = 0x30;
    const FIELD_1: u32 = 1;
    const STEP: u32 = 0x40;
    let list = list.addr();
    let mut element = out.addr();
    let mut i = 0u32;
    while (i32::from_ne_bytes(i.to_ne_bytes()))
        < (i32::from_ne_bytes(e.mem.u32(list).to_ne_bytes()))
    {
        let object = e.mem.u32(
            e.mem
                .u32(list + FIELD_4)
                .wrapping_add(i.wrapping_mul(STRIDE)),
        );
        for (from, to) in [(FROM, 0), (FROM_2, TO), (FROM_3, TO_2), (FROM_4, TO_3)] {
            super::capsule_triangle_agent::copy_vec(
                e,
                object.wrapping_add(from),
                element.wrapping_add(to),
            );
        }
        i += FIELD_1;
        element = element.wrapping_add(STEP);
    }
}

// Typed from 00d71f90
pub fn hkpbuildjacobianfromatoms_initialize_offset(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const LIMIT: u32 = 0x10;
    const LIMIT_2: u32 = 0x50;
    const STRIDE: u32 = 4;
    const FIELD_50: u32 = 0x50;
    const FIELD_60: u32 = 0x60;
    const FIELD_70: u32 = 0x70;
    let (to, from) = (this.addr(), source.addr());
    let byte = e.mem.u8(from);
    e.mem.set_u8(to, byte);
    let word = e.mem.u32(from + FIELD_4);
    e.mem.set_u32(to + FIELD_4, word);
    let value = engine_core::x87::x87_quiet(e.mem.f32(from + FIELD_8));
    e.mem.set_f32(to + FIELD_8, value);
    for offset in (LIMIT..LIMIT_2).step_by(STRIDE as usize) {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
    for offset in [FIELD_50, FIELD_60, FIELD_70] {
        super::capsule_triangle_agent::copy_vec(e, from + offset, to + offset);
    }
    this
}

// Typed from 00d769c0
pub fn hkgpconvexhull_update_offset(e: &mut Engine, this: Ptr, direction: Ptr) -> f32 {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const ZERO_F32: u32 = 0x0101_1d78;
    const FRAME_BYTES: u32 = 0x10;
    let x = e.mem.f32(direction.addr());
    let y = e.mem.f32(direction.addr() + FIELD_4);
    let z = e.mem.f32(direction.addr() + FIELD_8);
    let plane = [x, y, z, e.mem.f32(ZERO_F32)];
    e.with_stack(FRAME_BYTES, |e, local| {
        super::sdk::store4(e, local.addr(), plane);
        let positive = e
            .inline_helper()
            .call(0x00d7_68b0, &args![this, local])
            .f32();
        let negative = e
            .inline_helper()
            .call(0x00d7_6840, &args![this, local])
            .f32();
        engine_core::x87::x87_quiet(crate::native::to_float(
            f64::from(engine_core::x87::x87_quiet(positive))
                - f64::from(engine_core::x87::x87_quiet(negative)),
        ))
    })
}

// Typed from 00d77320
pub fn hkgpconvexhull_update(
    e: &mut Engine,
    this: Ptr,
    points: Ptr,
    count: i32,
    second: Ptr,
    first: Ptr,
) -> i32 {
    const IMPLEMENTATION: u32 = 8;
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    const FIELD_E0: u32 = 0xe0;
    let implementation = Ptr::<()>::new(e.mem.u32(this.byte_add(IMPLEMENTATION).addr()));
    for word in 0..COUNT {
        let value = e.mem.u32(first.addr() + VALUE * word);
        e.mem.set_u32(implementation.addr() + VALUE * word, value);
    }
    let implementation = Ptr::<()>::new(e.mem.u32(this.byte_add(IMPLEMENTATION).addr()));
    super::capsule_triangle_agent::copy_vec(e, second.addr(), implementation.addr() + FIELD_E0);
    let implementation = Ptr::<()>::new(e.mem.u32(this.byte_add(IMPLEMENTATION).addr()));
    e.inline_helper()
        .call(
            0x00d8_1510,
            &args![implementation, points, count, 1u32, 0u32],
        )
        .i32()
}

// Typed from 00d86b40
pub fn hk_class_member_get_array_member_size(e: &mut Engine, this: Ptr) -> i32 {
    const LIMIT: u32 = 0x18;
    const LIMIT_2: u32 = 0x1f;
    const LIMIT_3: u32 = 0x19;
    const ARGUMENT: u32 = 8;
    if engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_6b30,
        crate::havok::methods::hkclassmember_get_offset(e, crate::word_as(this))
    ) == LIMIT
    {
        return -1;
    }
    if engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_6b30,
        crate::havok::methods::hkclassmember_get_offset(e, crate::word_as(this))
    ) == LIMIT_2
    {
        return -1;
    }
    if engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_6b30,
        crate::havok::methods::hkclassmember_get_offset(e, crate::word_as(this))
    ) == LIMIT_3
    {
        let class = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_6910,
            crate::havok::fields::hk_class_member_get_struct_class(e, crate::word_as(this))
        );
        return engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_70d0,
            crate::havok::fields::hk_class_get_object_size(e, crate::word_as(class))
        );
    }
    let subtype = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_6b30,
        crate::havok::methods::hkclassmember_get_offset(e, crate::word_as(this))
    );
    component_type_property(e, subtype, ARGUMENT)
}

// Typed from 00d88340
pub fn sub_solve(e: &mut Engine, state: Ptr, flag: u32) {
    const FIELD_20: u32 = 0x20;
    const FIELD_30: u32 = 0x30;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_4C: u32 = 0x4c;
    const FIELD_48: u32 = 0x48;
    const STEP: u32 = 4;
    const START_FIELD: u32 = 0x2c;
    const END_FIELD: u32 = 0x28;
    const START_FIELD_2: u32 = 0x3c;
    const END_FIELD_2: u32 = 0x38;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_40: u32 = 0x40;
    const FIELD_28: u32 = 0x28;
    const FIELD_38: u32 = 0x38;
    let at = state.addr();
    if flag == 0 {
        let first = e.mem.u32(at + FIELD_20);
        let second = e.mem.u32(at + FIELD_30);
        e.mem.set_u32(at + FIELD_2C, first);
        e.mem.set_u32(at + FIELD_3C, second);
    }
    let mut cursor = e.mem.u32(at + FIELD_4C);
    if cursor < e.mem.u32(at + FIELD_48) {
        loop {
            e.mem.set_u32(cursor, 0);
            cursor = cursor.wrapping_add(STEP);
            if cursor >= e.mem.u32(at + FIELD_48) {
                break;
            }
        }
    }
    let end = e.mem.u32(at + FIELD_48);
    e.mem.set_u32(at + FIELD_4C, end);
    for (start_field, end_field) in [(START_FIELD, END_FIELD), (START_FIELD_2, END_FIELD_2)] {
        let start = e.mem.u32(at + start_field);
        if start != e.mem.u32(at + end_field) {
            let solver = e.mem.u32(at + FIELD_4);
            let third = e.mem.u32(at + FIELD_C);
            let fourth = e.mem.u32(at + FIELD_40);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d8_aac0,
                crate::havok::island_solver::solver::solve_step_jacobians(
                    e,
                    crate::word_as(solver),
                    crate::word_as(start),
                    crate::word_as(third),
                    crate::word_as(fourth)
                )
            );
        }
    }
    let first = e.mem.u32(at + FIELD_28);
    let second = e.mem.u32(at + FIELD_38);
    e.mem.set_u32(at + FIELD_2C, first);
    e.mem.set_u32(at + FIELD_3C, second);
}

// Typed from 00d921d0
pub fn hkpsolver_get_byte_table(e: &mut Engine, source: u32) -> u8 {
    const BYTE_TABLE: u32 = 0x011b_9434;
    let index = i32::from(e.mem.i8(source));
    e.mem
        .u8(BYTE_TABLE.wrapping_add(u32::from_ne_bytes(index.to_ne_bytes())))
}

// Typed from 00d97710
pub fn hkkdtree_initialize_offset(e: &mut Engine, this: Ptr, key: u32) {
    const FIELD_20: u32 = 0x20;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_6: u32 = 6;
    const FIELD_E: u32 = 0xe;
    const SHIFT: u32 = 0x10;
    const FIELD_0: u32 = 0;
    const FIELD_2: u32 = 2;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_A: u32 = 0xa;
    const FIELD_8: u32 = 8;
    const FIELD_1: i32 = 1;
    const STEP: u32 = 0x10;
    let count = e.mem.i32(this.addr() + FIELD_20);
    let mut node = e.mem.u32(this.addr() + FIELD_1C);
    let mut index = 0i32;
    while index < count {
        let low = u32::from(e.mem.u16(node + FIELD_6));
        let high = u32::from(e.mem.u16(node + FIELD_E));
        if (low | (high << SHIFT)) == key {
            for offset in [FIELD_0, FIELD_2, FIELD_4] {
                e.mem.set_u16(node + offset, u16::MAX);
            }
            for offset in [FIELD_C, FIELD_A, FIELD_8] {
                e.mem.set_u16(node + offset, 0);
            }
            return;
        }
        index += FIELD_1;
        node = node.wrapping_add(STEP);
    }
}

// Typed from 00d9a4e0
pub fn initialize_offset_2(e: &mut Engine, this: Ptr, source: u32) -> Ptr {
    const FIELD_0: u32 = 0;
    const FIELD_10: u32 = 0x10;
    const COUNT: u32 = 2;
    const STEP: u32 = 0x20;
    const STEP_2: u32 = 0x24;
    const STEP_3: u32 = 0x26;
    let this_address = this.addr();
    for offset in [FIELD_0, FIELD_10] {
        let vector = super::sdk::load4(e, source.wrapping_add(offset));
        super::sdk::store4(e, this_address.wrapping_add(offset), vector);
    }
    for _ in 0..COUNT {
        let word = e.mem.u32(source.wrapping_add(STEP));
        e.mem.set_u32(this_address.wrapping_add(STEP), word);
    }
    let half = e.mem.u16(source.wrapping_add(STEP_2));
    e.mem.set_u16(this_address.wrapping_add(STEP_2), half);
    let half = e.mem.u16(source.wrapping_add(STEP_3));
    e.mem.set_u16(this_address.wrapping_add(STEP_3), half);
    this
}

// Typed from 00d9be50
pub fn hkaabbtree_update_offset(e: &mut Engine, this: Ptr, index: u32, bounds: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_14: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    const FRAME_BYTES: u32 = 4;
    let me = this.addr();
    let manager = me + FIELD_1C;
    if e.mem.u32(me + FIELD_14) == index {
        let node = component_node_wide(e, manager, index);
        let max = super::sdk::load4(e, bounds.addr() + FIELD_10);
        super::sdk::store4(e, node + FIELD_10, max);
        let min = super::sdk::load4(e, bounds.addr());
        super::sdk::store4(e, node, min);
        return;
    }
    let joint = e.with_stack(FRAME_BYTES, |e, slot| {
        e.inline_helper()
            .call(0x00d9_b240, &args![this, index, slot]);
        e.mem.u32(slot.addr())
    });
    let node = component_node_wide(e, manager, index);
    let max = super::sdk::load4(e, bounds.addr() + FIELD_10);
    let min = super::sdk::load4(e, bounds.addr());
    super::sdk::store4(e, node, min);
    super::sdk::store4(e, node + FIELD_10, max);
    let root = e.mem.u32(me + FIELD_14);
    e.inline_helper()
        .call(0x00d9_afe0, &args![this, root, index, joint]);
}

// Typed from 00d9d110
pub fn hkaabbtree_update_offset_2(e: &mut Engine, this: Ptr, bounds: Ptr, data: u32) -> u32 {
    const FIELD_1C: u32 = 0x1c;
    const FRAME_BYTES: u32 = 0x30;
    const FIELD_10: u32 = 0x10;
    const FIELD_20: u32 = 0x20;
    const FIELD_28: u32 = 0x28;
    const LEAF_WIDE: u32 = 0x8000_0000;
    const FIELD_14: u32 = 0x14;
    const NONE_WIDE: u32 = 0x7fff_ffff;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_18: u32 = 0x18;
    const FRAME_BYTES_2: u32 = 4;
    let me = this.addr();
    let manager = me + FIELD_1C;
    let index = e.with_stack(FRAME_BYTES, |e, block| {
        let at = block.addr();
        let min = super::sdk::load4(e, bounds.addr());
        super::sdk::store4(e, at, min);
        let max = super::sdk::load4(e, bounds.addr() + FIELD_10);
        super::sdk::store4(e, at + FIELD_10, max);
        e.mem.set_u32(at + FIELD_20, data);
        e.mem.set_u32(at + FIELD_28, LEAF_WIDE);
        e.inline_helper()
            .call(
                0x00d9_cd80,
                &args![
                    Ptr::<()>::new(manager),
                    Ptr::<()>::new(me + FIELD_10),
                    Ptr::<()>::new(me + FIELD_14),
                    block
                ],
            )
            .u32()
    });
    if e.mem.u32(me + FIELD_14) == NONE_WIDE {
        let node = component_node_wide(e, manager, index);
        let flags = e.mem.u32(node + FIELD_28);
        e.mem.set_u32(node + FIELD_28, flags | NONE_WIDE);
        e.mem.set_u32(node + FIELD_2C, NONE_WIDE);
        let count = e.mem.u32(me + FIELD_18);
        e.mem.set_u32(me + FIELD_18, count.wrapping_add(1));
        e.mem.set_u32(me + FIELD_10, node);
        e.mem.set_u32(me + FIELD_14, index);
        return index;
    }
    let joint = e.with_stack(FRAME_BYTES_2, |e, slot| {
        e.inline_helper().call(
            0x00d9_ce00,
            &args![
                Ptr::<()>::new(manager),
                Ptr::<()>::new(me + FIELD_10),
                Ptr::<()>::new(me + FIELD_14),
                slot
            ],
        );
        e.mem.u32(slot.addr())
    });
    let root = e.mem.u32(me + FIELD_14);
    e.inline_helper()
        .call(0x00d9_afe0, &args![this, root, index, joint]);
    let count = e.mem.u32(me + FIELD_18);
    e.mem.set_u32(me + FIELD_18, count.wrapping_add(1));
    index
}

// Typed from 00db53f0
pub fn hkpcontinuousgsk_update_memory_router(e: &mut Engine, input: Ptr, state: Ptr) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_70: u32 = 0x70;
    const FIELD_50: u32 = 0x50;
    const FIELD_C: u32 = 0xc;
    const STEP: u32 = 0x50;
    const FIELD_40: u32 = 0x40;
    const SLOT: u32 = 0x2c;
    const STRIDE: u32 = 0x10;
    const STEP_2: u32 = 0x7f;
    const MASK: u32 = 0xffff_ff80;
    const SLOT_2: u32 = 0x30;
    const FIELD_A0: u32 = 0xa0;
    const FIELD_7C: u32 = 0x7c;
    const FIELD_6C: u32 = 0x6c;
    const FIELD_18: u32 = 0x18;
    const EPSILON: u32 = 0x010c_9300;
    const FIELD_1C: u32 = 0x1c;
    let input = input.addr();
    let state = state.addr();
    let first = e.mem.u32(input);
    let second = e.mem.u32(input + FIELD_4);
    let object = e.mem.u32(first);
    let first_block = e.mem.u32(first + FIELD_8);
    let other = e.mem.u32(second);
    let second_block = e.mem.u32(second + FIELD_8);
    e.mem.set_u32(state, first_block);
    e.mem.set_u32(state + FIELD_4, second_block);
    let radii = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(e.mem.u32(other + FIELD_10)),
    ))) + crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(e.mem.u32(object + FIELD_10)),
    ))))
    .wide();
    e.mem
        .set_u32(state + FIELD_14, crate::native::to_float(radii).to_bits());
    component_copy_vector(e, input + FIELD_70, state + FIELD_50);
    let base = e.mem.u32(input + FIELD_C).wrapping_add(STEP);
    e.mem.set_u32(state + FIELD_40, base);
    let count = e.vcall(object, SLOT, &args![]).u32();
    e.mem.set_u32(state + FIELD_10, count);
    e.mem.set_u32(state + FIELD_C, count);
    let allocator = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let cursor = e.mem.u32(allocator);
    let size = (count.wrapping_mul(STRIDE).wrapping_add(STEP_2) & MASK).wrapping_add(cursor);
    e.mem.set_u32(allocator, size);
    e.mem.set_u32(state + FIELD_8, cursor);
    e.vcall(object, SLOT_2, &args![cursor]);
    let second_term = (crate::native::Main24::narrow(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(e.mem.u32(second_block + FIELD_A0)),
        ))) * crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(e.mem.u32(state + FIELD_7C)),
        ))))
        .wide(),
    ) * crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(e.mem.u32(state + FIELD_7C)),
    ))))
    .wide();
    let second_term = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        crate::native::to_float(second_term).to_bits(),
    )));
    let first_term = crate::native::to_float(
        (crate::native::Main24::narrow(
            (crate::native::Main24::narrow(f64::from(f32::from_bits(
                engine_core::x87::x87_quiet_bits(e.mem.u32(first_block + FIELD_A0)),
            ))) * crate::native::Main24::narrow(f64::from(f32::from_bits(
                engine_core::x87::x87_quiet_bits(e.mem.u32(state + FIELD_6C)),
            ))))
            .wide(),
        ) * crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(e.mem.u32(state + FIELD_6C)),
        ))))
        .wide(),
    )
    .to_bits();
    let total = crate::native::to_float(
        (crate::native::Main24::narrow(second_term)
            + crate::native::Main24::narrow(f64::from(f32::from_bits(
                engine_core::x87::x87_quiet_bits(first_term),
            ))))
        .wide(),
    )
    .to_bits();
    e.mem.set_u32(state + FIELD_18, total);
    let divisor = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(total),
    ))) + crate::native::Main24::narrow(e.mem.f64(EPSILON)))
    .wide();
    e.mem.set_u32(
        state + FIELD_1C,
        crate::native::to_float(
            (crate::native::Main24::narrow(1.0f64) / crate::native::Main24::narrow(divisor)).wide(),
        )
        .to_bits(),
    );
}

// Typed from 00dba270
pub fn hkversionpatchmanager_update_array_reserve(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: i32,
    delete_count: i32,
    source: u32,
    insert_count: i32,
) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const ARGUMENT: u32 = 0x10;
    const STRIDE: i32 = 0x10;
    const COUNT: u32 = 4;
    const STEP: u32 = 4;
    const STEP_2: u32 = 0x10;
    let base = this.addr();
    let size = e.mem.i32(base + FIELD_4);
    let tail = size.wrapping_sub(index).wrapping_sub(delete_count);
    let new_size = size.wrapping_sub(delete_count).wrapping_add(insert_count);
    let capacity = i32::from_ne_bytes((e.mem.u32(base + FIELD_8) & MASK).to_ne_bytes());
    if capacity < new_size {
        let doubled = capacity.wrapping_add(capacity);
        let grown = if new_size < doubled {
            doubled
        } else {
            new_size
        };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(this),
                crate::word_as(grown),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let data = e.mem.u32(base);
    let destination = data.wrapping_add(u32::from_ne_bytes(
        index
            .wrapping_add(insert_count)
            .wrapping_mul(STRIDE)
            .to_ne_bytes(),
    ));
    let moved_from = data.wrapping_add(u32::from_ne_bytes(
        index
            .wrapping_add(delete_count)
            .wrapping_mul(STRIDE)
            .to_ne_bytes(),
    ));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_cc70,
        crate::havok::collision_agents::hk_mem_util_mem_move(
            e,
            crate::word_as(destination),
            crate::word_as(moved_from),
            crate::word_as(tail.wrapping_mul(STRIDE))
        )
    );
    let mut entry = e
        .mem
        .u32(base)
        .wrapping_add(u32::from_ne_bytes(index.wrapping_mul(STRIDE).to_ne_bytes()));
    let mut from = source;
    let mut remaining = insert_count;
    while remaining > 0 {
        if entry != 0 {
            for word in 0..COUNT {
                let value = e.mem.u32(from.wrapping_add(word * STEP));
                e.mem.set_u32(entry.wrapping_add(word * STEP), value);
            }
        }
        entry = entry.wrapping_add(STEP_2);
        from = from.wrapping_add(STEP_2);
        remaining -= 1;
    }
    e.mem.set_i32(base + FIELD_4, new_size);
}

// Typed from 00dbb970
pub fn hk_data_class_native_is_super_class(e: &mut Engine, this: Ptr, out: Ptr, other: u32) -> Ptr {
    const SLOT: u32 = 8;
    const SLOT_2: u32 = 0x10;
    let mut candidate = other;
    while candidate != 0 {
        let own_name = e.vcall(this.addr(), SLOT, &args![]).u32();
        let candidate_name = e.vcall(candidate, SLOT, &args![]).u32();
        let difference = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fa0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(e,crate::word_as(candidate_name),crate::word_as(own_name)); registers candidate_name, own_name).u32();
        if difference == 0 {
            e.mem.set_u8(out.addr(), 1);
            return out;
        }
        candidate = e.vcall(candidate, SLOT_2, &args![]).u32();
    }
    e.mem.set_u8(out.addr(), 0);
    out
}

// Typed from 00dd5210
pub fn hkp_mopp_shape_mediator_get_primitives(e: &mut Engine, this: Ptr, primitives: Ptr) {
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 8;
    const FIELD_4: u32 = 4;
    const PRIMITIVE_SIZE: u32 = 0x14;
    const SLOT_2: u32 = 0xc;
    let mediator = this.addr();
    let container = e.mem.u32(mediator + FIELD_8);
    let mut count = i32::from_ne_bytes(e.mem.u32(mediator + FIELD_C).to_ne_bytes());
    let mut key = e.vcall(container, SLOT, &args![]).u32();
    let mut primitive = primitives.addr();
    while count > 0 {
        e.mem.set_u32(primitive, key);
        e.mem.set_u32(primitive + FIELD_4, 0);
        primitive = primitive.wrapping_add(PRIMITIVE_SIZE);
        let container = e.mem.u32(mediator + FIELD_8);
        key = e.vcall(container, SLOT_2, &args![key]).u32();
        count -= 1;
    }
}

// Typed from 00dd55f0
pub fn hkp_mopp_cached_shape_mediator_get_primitives(e: &mut Engine, this: Ptr, output: Ptr) {
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const SLOT: u32 = 8;
    const FIELD_4: u32 = 4;
    const PRIMITIVE_SIZE: u32 = 0x14;
    const SLOT_2: u32 = 0xc;
    let me = this.addr();
    let source = e.mem.u32(me + FIELD_14);
    let count = i32::from_ne_bytes(e.mem.u32(me + FIELD_18).to_ne_bytes());
    let mut key = e.vcall(source, SLOT, &args![]).u32();
    let mut entry = output.addr();
    for index in 0..count {
        e.mem.set_u32(entry, key);
        e.mem
            .set_u32(entry + FIELD_4, u32::from_ne_bytes(index.to_ne_bytes()));
        entry = entry.wrapping_add(PRIMITIVE_SIZE);
        let source = e.mem.u32(me + FIELD_14);
        key = e.vcall(source, SLOT_2, &args![key]).u32();
    }
}

// Typed from 00dd71c0
pub fn hk_free_list_free_blocks(e: &mut Engine, this: Ptr, first: u32) -> u32 {
    const FIELD_C: u32 = 0xc;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_28: u32 = 0x28;
    const FIELD_30: u32 = 0x30;
    const SLOT: u32 = 8;
    let base = this.addr();
    let mut count = 0u32;
    let mut block = first;
    while block != 0 {
        let size = e.mem.u32(block + FIELD_C);
        let total = e.mem.u32(base + FIELD_2C).wrapping_sub(size);
        e.mem.set_u32(base + FIELD_2C, total);
        let size = e.mem.u32(block + FIELD_C);
        let used = e.mem.u32(base + FIELD_28).wrapping_sub(size);
        e.mem.set_u32(base + FIELD_28, used);
        let allocator = e.mem.u32(base + FIELD_30);
        let next = e.mem.u32(block);
        count = count.wrapping_add(1);
        e.vcall(allocator, SLOT, &args![block]);
        block = next;
    }
    count
}

// Typed from 00dd72a0
pub fn hkfreelist_get_offset(e: &mut Engine, this: Ptr, first: u32) -> u32 {
    const FIELD_30: u32 = 0x30;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x10;
    let allocator = e.mem.u32(this.addr() + FIELD_30);
    let mut sum = 0u32;
    let mut block = first;
    while block != 0 {
        let size = e.mem.u32(block + FIELD_4);
        let answer = e.vcall(allocator, SLOT, &args![block, size]).u32();
        block = e.mem.u32(block);
        sum = sum.wrapping_add(answer);
    }
    sum
}

// Typed from 00dd7380
pub fn hkfreelist_initialize_offset(e: &mut Engine, this: Ptr, limit: u32) {
    const FIELD_10: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_28: u32 = 0x28;
    const FIELD_30: u32 = 0x30;
    const SLOT: u32 = 8;
    let base = this.addr();
    let mut link = base + FIELD_10;
    let mut block = e.mem.u32(link);
    while block != 0 {
        if e.mem.u32(block + FIELD_4) > limit {
            link = block;
            block = e.mem.u32(block);
        } else {
            let next = e.mem.u32(block);
            e.mem.set_u32(link, next);
            let size = e.mem.u32(block + FIELD_C);
            let total = e.mem.u32(base + FIELD_2C).wrapping_sub(size);
            e.mem.set_u32(base + FIELD_2C, total);
            let size = e.mem.u32(block + FIELD_C);
            let used = e.mem.u32(base + FIELD_28).wrapping_sub(size);
            e.mem.set_u32(base + FIELD_28, used);
            let allocator = e.mem.u32(base + FIELD_30);
            e.vcall(allocator, SLOT, &args![block]);
            block = next;
        }
    }
}

// Typed from 00dd7c40
pub fn update_offset(e: &mut Engine, this: u32, out_done: u32, count: i32, out_count: u32) -> u32 {
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const FIELD_1: i32 = 1;
    let mut looked = 0i32;
    if count > 0 {
        loop {
            let current = e.mem.u32(this + FIELD_8);
            if current != 0 {
                let block = e.mem.u32(current);
                if block == 0 {
                    e.mem.set_i32(out_count, looked);
                    e.mem.set_u32(this + FIELD_8, 0);
                    e.mem.set_u8(out_done, 1);
                    return out_done;
                }
                if e.inline_helper()
                    .call(0x00dd_7b40, &args![this, block])
                    .u32()
                    == 0
                {
                    e.mem.set_u32(this + FIELD_8, block);
                } else {
                    let next = e.mem.u32(block);
                    let current = e.mem.u32(this + FIELD_8);
                    e.mem.set_u32(current, next);
                    let list = e.mem.u32(this + FIELD_10);
                    e.mem.set_u32(block, list);
                    e.mem.set_u32(this + FIELD_10, block);
                }
            } else {
                let block = e.mem.u32(this + FIELD_C);
                if block == 0 {
                    e.mem.set_i32(out_count, looked);
                    e.mem.set_u32(this + FIELD_8, 0);
                    e.mem.set_u8(out_done, 1);
                    return out_done;
                }
                if e.inline_helper()
                    .call(0x00dd_7b40, &args![this, block])
                    .u32()
                    == 0
                {
                    e.mem.set_u32(this + FIELD_8, block);
                } else {
                    let next = e.mem.u32(block);
                    let list = e.mem.u32(this + FIELD_10);
                    e.mem.set_u32(this + FIELD_C, next);
                    e.mem.set_u32(block, list);
                    e.mem.set_u32(this + FIELD_10, block);
                }
            }
            looked += FIELD_1;
            if looked >= count {
                break;
            }
        }
    }
    e.mem.set_i32(out_count, looked);
    let done = e.mem.u32(this + FIELD_8) == 0;
    e.mem.set_u8(out_done, u8::from(done));
    out_done
}

// Typed from 00dd8310
pub fn hklargeblockallocator_get_offset(e: &mut Engine, node: Ptr, largest: u32) -> u32 {
    const FIELD_4: u32 = 4;
    const MASK: u32 = 0xffff_fffc;
    const FIELD_14: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    let mut largest = largest;
    let mut node = node.addr();
    while node != 0 {
        let size = ({
            let address = node + FIELD_4;
            e.mem.u32(address)
        }) & MASK;
        if size > largest {
            largest = size;
        }
        let second = {
            let address = node + FIELD_14;
            e.mem.u32(address)
        };
        node = if second != 0 {
            second
        } else {
            {
                let address = node + FIELD_10;
                e.mem.u32(address)
            }
        };
    }
    largest
}

// Typed from 00dd8350
pub fn hklargeblockallocator_query_in_order(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_14: u32 = 0x14;
    const VALUE: i32 = 0x1f;
    const LIMIT: i32 = 0x1f;
    const FIELD_94: u32 = 0x94;
    const STEP: u32 = 4;
    let base = this.addr();
    let top = {
        let address = base + FIELD_14;
        e.mem.u32(address)
    };
    let first = e.inline_helper().call(0x00dd_7e00, &args![top]).i32();
    let mut bin = VALUE;
    if first <= LIMIT {
        let mut slot = base + FIELD_94;
        loop {
            let root = e.mem.u32(slot);
            if root != 0 {
                return engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00dd_8310,
                    crate::havok::geometry_vectors::hklargeblockallocator_get_offset(
                        e,
                        crate::word_as(Ptr::<()>::new(root)),
                        crate::word_as(top)
                    ); inline);
            }
            bin -= 1;
            slot = slot.wrapping_sub(STEP);
            if bin < first {
                break;
            }
        }
    }
    top
}

// Typed from 00dd8c20
pub fn hklargeblockallocator_get_offset_2(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_A4: u32 = 0xa4;
    const FIELD_A8: u32 = 0xa8;
    const FIELD_C: u32 = 0xc;
    const FIELD_4: u32 = 4;
    let sentinel = this.addr() + FIELD_A4;
    let mut segment = {
        let address = this.addr() + FIELD_A8;
        e.mem.u32(address)
    };
    let mut total = 0u32;
    while segment != sentinel {
        total = total.wrapping_add({
            let address = segment + FIELD_C;
            e.mem.u32(address)
        });
        segment = {
            let address = segment + FIELD_4;
            e.mem.u32(address)
        };
    }
    total
}

// Typed from 00de0f90
pub fn hkp_shape_display_builder_build_display_geometries(
    e: &mut Engine,
    this: Ptr,
    shape: Ptr,
    array: Ptr,
) {
    const FRAME_BYTES: u32 = 0x40;
    const COUNT: u32 = 4;
    const VALUE: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_28: u32 = 0x28;
    const FIELD_4: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, matrix| {
        let m = matrix.addr();
        for row in 0..COUNT {
            super::sdk::store4(e, m + VALUE * row, ([0u32; 4]).map(f32::from_bits));
        }
        e.mem.set_u32(m, 1.0f32.to_bits());
        e.mem.set_u32(m + FIELD_14, 1.0f32.to_bits());
        e.mem.set_u32(m + FIELD_28, 1.0f32.to_bits());
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dd_fbb0,
            crate::havok::fields::hkpshapedisplaybuilder_write_u32_at_10(e, crate::word_as(this))
        );
        e.mem.set_u32(array.addr() + FIELD_4, 0);
        e.inline_helper()
            .call(0x00dd_fd10, &args![this, shape, matrix, array]);
    });
}

// Typed from 00de4950
#[allow(clippy::too_many_arguments)]
pub fn initialize_step(
    e: &mut Engine,
    this: Ptr,
    radius: f32,
    start_angle: f32,
    end_angle: f32,
    segments: u32,
    centre: Ptr,
    axis: Ptr,
    start_direction: Ptr,
) {
    const STEP: u32 = 0x80;
    const STEP_2: u32 = 0x60;
    const STEP_3: u32 = 0x90;
    const STEP_4: u32 = 0x70;
    const STEP_5: u32 = 0x94;
    const STEP_6: u32 = 0x9c;
    const STEP_7: u32 = 0x98;
    let me = this.addr();
    let centre_vector = super::sdk::load4(e, centre.addr()).map(f32::to_bits);
    super::sdk::store4(e, me.wrapping_add(STEP), centre_vector.map(f32::from_bits));
    let axis_vector = super::sdk::load4(e, axis.addr()).map(f32::to_bits);
    super::sdk::store4(e, me.wrapping_add(STEP_2), axis_vector.map(f32::from_bits));
    let direction_vector = super::sdk::load4(e, start_direction.addr()).map(f32::to_bits);
    e.mem.set_u32(
        me.wrapping_add(STEP_3),
        engine_core::x87::x87_quiet_bits(start_angle.to_bits()),
    );
    super::sdk::store4(
        e,
        me.wrapping_add(STEP_4),
        direction_vector.map(f32::from_bits),
    );
    e.mem.set_u32(
        me.wrapping_add(STEP_5),
        engine_core::x87::x87_quiet_bits(end_angle.to_bits()),
    );
    e.mem.set_u32(me.wrapping_add(STEP_6), segments);
    e.mem.set_u32(
        me.wrapping_add(STEP_7),
        engine_core::x87::x87_quiet_bits(radius.to_bits()),
    );
}

// Typed from 00de4ee0
pub fn hkdisplayplane_initialize_offset(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    fourth: Ptr,
) {
    const FIELD_60: u32 = 0x60;
    const FIELD_70: u32 = 0x70;
    const FIELD_80: u32 = 0x80;
    const FIELD_90: u32 = 0x90;
    let me = this.addr();
    super::capsule_triangle_agent::copy_vec(e, first.addr(), me + FIELD_60);
    super::capsule_triangle_agent::copy_vec(e, third.addr(), me + FIELD_70);
    super::capsule_triangle_agent::copy_vec(e, second.addr(), me + FIELD_80);
    super::capsule_triangle_agent::copy_vec(e, fourth.addr(), me + FIELD_90);
}

// Typed from 00de5370
pub fn initialize_step_2(
    e: &mut Engine,
    this: Ptr,
    angle: f32,
    scale: f32,
    sides: u32,
    direction: Ptr,
    point: Ptr,
) {
    const STEP: u32 = 0x84;
    const STEP_2: u32 = 0x60;
    const STEP_3: u32 = 0x88;
    const STEP_4: u32 = 0x70;
    const STEP_5: u32 = 0x80;
    let me = this.addr();
    e.mem.set_u32(
        me.wrapping_add(STEP),
        engine_core::x87::x87_quiet_bits(angle.to_bits()),
    );
    let point_vector = super::sdk::load4(e, point.addr()).map(f32::to_bits);
    super::sdk::store4(e, me.wrapping_add(STEP_2), point_vector.map(f32::from_bits));
    let direction_vector = super::sdk::load4(e, direction.addr()).map(f32::to_bits);
    e.mem.set_u32(
        me.wrapping_add(STEP_3),
        engine_core::x87::x87_quiet_bits(scale.to_bits()),
    );
    super::sdk::store4(
        e,
        me.wrapping_add(STEP_4),
        direction_vector.map(f32::from_bits),
    );
    e.mem.set_u32(me.wrapping_add(STEP_5), sides);
}

// Typed from 00de8c50
pub fn hk_matrix4_update(e: &mut Engine, this: Ptr, source: Ptr, tolerance: f32) -> u32 {
    const COUNT: u32 = 4;
    const VALUE: u32 = 0x10;
    for row in 0..COUNT {
        let values = super::sdk::load4(e, source.addr().wrapping_add(VALUE * row));
        super::sdk::store4(e, this.addr().wrapping_add(VALUE * row), values);
    }
    e.inline_helper()
        .call(
            0x00de_8910,
            &args![this, engine_core::x87::x87_quiet(tolerance)],
        )
        .u32()
}

// Typed from 00de8e50
pub fn update(e: &mut Engine, this: Ptr, other: Ptr) {
    const FRAME_BYTES: u32 = 0x40;
    const COUNT: u32 = 4;
    const VALUE: u32 = 0x10;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let temporary = frame.addr();
        e.inline_helper()
            .call(0x00de_8da0, &args![Ptr::<()>::new(temporary), this, other]);
        for row in 0..COUNT {
            let values = super::sdk::load4(e, temporary + VALUE * row);
            super::sdk::store4(e, this.addr().wrapping_add(VALUE * row), values);
        }
    });
}

// Typed from 00de90f0
pub fn initialize_count(e: &mut Engine, this: Ptr, source: Ptr) {
    const COUNT: u32 = 4;
    const VALUE: u32 = 0x10;
    const STEP: u32 = 0xc;
    const STEP_2: u32 = 0x1c;
    const STEP_3: u32 = 0x2c;
    const STEP_4: u32 = 0x3c;
    for row in 0..COUNT {
        let values = super::sdk::load4(e, source.addr().wrapping_add(VALUE * row));
        super::sdk::store4(e, this.addr().wrapping_add(VALUE * row), values);
    }
    let me = this.addr();
    e.mem.set_f32(me.wrapping_add(STEP), 0.0f32);
    e.mem.set_f32(me.wrapping_add(STEP_2), 0.0f32);
    e.mem.set_f32(me.wrapping_add(STEP_3), 0.0f32);
    e.mem.set_f32(me.wrapping_add(STEP_4), 1.0f32);
}

// Typed from 00dee750
pub fn point_to_path_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const POINT_TO_PATH_VTABLE: u32 = 0x010d_a004;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const MAX_FRICTION: u32 = 0x1c;
    const PATH: u32 = 0x18;
    const ORIENTATION_TYPE: u32 = 0x20;
    const PIVOT_TRANSFORM: u32 = 0x30;
    const PATH_TRANSFORM: u32 = 0x70;
    const COUNT: u32 = 4;
    const VALUE: u32 = 0x10;
    const COUNT_2: u32 = 3;
    const VALUE_2: u32 = 4;
    let data = this.addr();
    e.mem.set_u32(data, POINT_TO_PATH_VTABLE);
    e.mem.set_u16(data + FIELD_6, 1);
    e.mem.set_u32(data + FIELD_8, 0);
    e.mem.set_u16(data + FIELD_C, 1);
    e.mem.set_f32(data + MAX_FRICTION, 0.0f32);
    e.mem.set_u32(data + PATH, 0);
    e.mem.set_u8(data + ORIENTATION_TYPE, 1);
    for transform in [PIVOT_TRANSFORM, PATH_TRANSFORM] {
        for row in 0..COUNT {
            super::sdk::store4(e, (data + transform) + VALUE * row, [0.0f32; 4]);
        }
        for row in 0..COUNT_2 {
            e.mem
                .set_f32(((data + transform) + VALUE * row) + VALUE_2 * row, 1.0f32);
        }
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_1ce0,
        crate::havok::lifecycle::hkp_bridge_constraint_atom_init(
            e,
            crate::word_as(data + FIELD_C),
            crate::word_as(data)
        )
    );
    this
}

// Typed from 00df6580
pub fn hk_simple_localframe_set_local_transform(e: &mut Engine, this: Ptr, transform: Ptr) {
    const COUNT: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const VALUE: u32 = 0x10;
    for column in 0..COUNT {
        super::ragdoll::copy_vec(
            e,
            transform.addr().wrapping_add(VALUE * column),
            (this.addr() + FIELD_10) + VALUE * column,
        );
    }
}

// Typed from 00df65b0
pub fn hk_simple_localframe_get_local_position(e: &mut Engine, this: Ptr, out: Ptr) {
    const FIELD_40: u32 = 0x40;
    super::ragdoll::copy_vec(e, this.addr() + FIELD_40, out.addr());
}

// Typed from 00df6770
pub fn hklocalframe_initialize_frame_bytes(e: &mut Engine, this: Ptr, out: Ptr) {
    const FRAME_BYTES: u32 = 0x40;
    const SLOT: u32 = 0xc;
    const FIELD_30: u32 = 0x30;
    e.with_stack(FRAME_BYTES, |e, transform| {
        e.vcall(this.addr(), SLOT, &args![transform]);
        super::ragdoll::copy_vec(e, transform.addr() + FIELD_30, out.addr());
    });
}

// Typed from 00df67a0
pub fn hk_simple_localframe_get_local_transform(e: &mut Engine, this: Ptr, out: Ptr) {
    const COUNT: u32 = 4;
    const VALUE: u32 = 0x10;
    const FIELD_10: u32 = 0x10;
    for column in 0..COUNT {
        super::ragdoll::copy_vec(
            e,
            (this.addr() + FIELD_10) + VALUE * column,
            out.addr().wrapping_add(VALUE * column),
        );
    }
}

// Typed from 00df89b0
pub fn hkpcpuworldraycastjob_install_table(
    e: &mut Engine,
    owner: u32,
    request: Ptr,
    state: Ptr,
    collector: Ptr,
) -> u32 {
    const FRAME_BYTES: u32 = 0x20;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_50: u32 = 0x50;
    const FIELD_30: u32 = 0x30;
    const FIELD_28: u32 = 0x28;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_14: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    const FIELD_18: u32 = 0x18;
    const VALUE: u32 = 0x10;
    const FIELD_54: u32 = 0x54;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_60: u32 = 0x60;
    const ADD_RAY_HIT_HOOK: u32 = 0x0126_ec04;
    const ADD_RAY_HIT_TARGET: u32 = 0x00e2_b9b0;
    const FIELD_34: u32 = 0x34;
    const FIELD_4: u32 = 4;
    const ONE: u32 = 0x3f80_0000;
    const COLLECTOR_VTABLE: u32 = 0x010d_bb04;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_40: u32 = 0x40;
    const SLOT: u32 = 0x5c;
    let (request, state, collector) = (request.addr(), state.addr(), collector.addr());
    e.with_stack(FRAME_BYTES, |e, block| {
        let block = block.addr();
        super::capsule_triangle_agent::copy_vec(e, request, block);
        e.mem.set_u32(state + FIELD_20, request);
        let value = e.mem.u32(request + FIELD_24);
        e.mem.set_u32(state + FIELD_50, value);
        let cell = e.mem.u32(request + FIELD_30);
        e.mem.set_u32(state + FIELD_24, cell);
        e.mem.set_u32(state + FIELD_28, cell);
        e.mem.set_u32(state + FIELD_1C, request);
        e.mem.set_u32(block + FIELD_14, request + FIELD_10);
        e.mem.set_u32(block + FIELD_18, VALUE);
        e.mem.set_u32(block + FIELD_1C, 0);
        e.mem.set_u32(block + FIELD_10, 1);
        let heap = e.mem.u32(state + FIELD_10);
        let neighbour = if (e.mem.u8(request + FIELD_20) != 0) && (heap != 0) {
            heap + FIELD_10
        } else {
            0u32
        };
        e.mem.set_u32(state + FIELD_54, neighbour);
        if e.mem.u8(request + FIELD_3C) == 0 {
            e.mem.set_u32(state + FIELD_60, 0);
        } else {
            if collector == 0 {
                e.mem.set_u32(state + FIELD_60, 0);
                e.mem.set_u32(ADD_RAY_HIT_HOOK, ADD_RAY_HIT_TARGET);
            } else {
                let (first, second) =
                    (e.mem.u32(request + FIELD_30), e.mem.u32(request + FIELD_34));
                e.mem.set_u32(collector + FIELD_4, ONE);
                e.mem.set_u32(collector, COLLECTOR_VTABLE);
                e.mem.set_u32(collector + FIELD_8, first);
                e.mem.set_u32(collector + FIELD_C, first);
                e.mem.set_u32(collector + FIELD_10, second);
                e.mem.set_u32(collector + FIELD_14, 0);
                e.mem.set_u32(collector + FIELD_18, 0);
                e.mem.set_u32(state + FIELD_60, collector);
                e.mem.set_u32(ADD_RAY_HIT_HOOK, ADD_RAY_HIT_TARGET);
            }
        }
        let cell = e.mem.u32(request + FIELD_30);
        e.mem.set_u32(cell + FIELD_10, ONE);
        e.mem.set_u32(cell + FIELD_14, u32::MAX);
        e.mem.set_u32(cell + FIELD_20, u32::MAX);
        e.mem.set_u32(cell + FIELD_50, 0);
        e.mem.set_u32(cell + FIELD_40, 0);
        e.vcall(owner, SLOT, &args![block, state, 0u32]).u32()
    })
}

// Typed from 00df9c90
pub fn update_subtract_wrapper(e: &mut Engine, this: Ptr, a: Ptr, b: Ptr, c: Ptr, d: Ptr) -> u32 {
    const FRAME_BYTES: u32 = 0x50;
    const FIELD_10: u32 = 0x10;
    const FIELD_40: u32 = 0x40;
    const FIELD_44: u32 = 0x44;
    const COUNT: u32 = 3;
    const VALUE: u32 = 0x10;
    const FIELD_1: u32 = 1;
    const VALUE_2: u32 = 3;
    const FIELD_C: u32 = 0xc;
    const STEP: i32 = 0x64;
    const VALUE_3: u32 = 2;
    let t = this.addr();
    e.with_stack(FRAME_BYTES, |e, frame| {
        let result = frame.addr();
        let first = frame.addr() + FIELD_10;
        let count_word = frame.addr() + FIELD_40;
        let edge_word = frame.addr() + FIELD_44;
        let point = super::sdk::load4(e, c.addr());
        for k in 0..COUNT {
            let vertex = e.mem.u32(b.addr() + VALUE * (k + FIELD_1));
            let difference = super::sdk::sub4(point, super::sdk::load4(e, vertex));
            super::sdk::store4(e, first + VALUE * k, difference);
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x004b_4ab0,
            crate::havok::maths::rows_times_vector(
                e,
                crate::word_as(result),
                crate::word_as(first),
                crate::word_as(b)
            )
        );
        let found = super::sdk::load4(e, result);
        let tolerance = super::sdk::load4(e, t + FIELD_40);
        if (((found[0]) < (tolerance[0])) || ((found[1]) < (tolerance[1])))
            || ((found[2]) < (tolerance[2]))
        {
            e.mem.set_u32(d.addr(), 0);
            return 1;
        }
        let checked = e
            .call(0x00df_b040, &args![a, b, c, count_word, edge_word])
            .u32();
        if checked != 0 {
            e.mem.set_u32(d.addr(), VALUE_2);
            return 1;
        }
        let count = e.mem.i32(count_word);
        let room = (e.mem.i32(a.addr() + FIELD_C)).wrapping_sub(e.mem.i32(a.addr() + FIELD_10));
        if room.wrapping_add(STEP) < count {
            e.mem.set_u32(d.addr(), VALUE_3);
            return 1;
        }
        let edges = e.mem.u32(edge_word);
        let closed = engine_core::typed_call!(crate::havok::FAMILY, 0x00e2_d1b0, crate::havok::mesh_support::hole_faces::closing_a_hole_builds_a_ring_of_faces(e,crate::word_as(a),crate::word_as(count),crate::word_as(edges),crate::word_as(c)); registers a, count, edges, c).u32();
        if closed != 0 {
            e.mem.set_u32(d.addr(), VALUE_2);
            return 1;
        }
        0
    })
}

// Typed from 00dfd840
pub fn hkx_attribute_group_destructor(e: &mut Engine, this: Ptr) {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const STEP: u32 = 4;
    const STEP_2: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const ARGUMENT: u32 = 8;
    let base = this.addr();
    let allocator = super::components::component_allocator(e);
    let count = e.mem.i32(base + FIELD_8);
    let mut entry = e.mem.u32(base + FIELD_4);
    let mut left = count;
    while left > 0 {
        super::components::component_release_field(e, entry.wrapping_add(STEP));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c00,
            crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(entry))
        );
        entry = entry.wrapping_add(STEP_2);
        left -= 1;
    }
    super::components::component_clear_array_2(
        e,
        allocator,
        base + FIELD_4,
        base + FIELD_8,
        base + FIELD_C,
        ARGUMENT,
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(this))
    );
}

// Typed from 00e055f0
pub fn hkp_packfile_data_get_contents_pointer(
    e: &mut Engine,
    this: Ptr,
    requested: u32,
    source: u32,
) -> u32 {
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const FIELD_2C: u32 = 0x2c;
    const SLOT: u32 = 0x10;
    const FRAME_BYTES: u32 = 4;
    const FIELD_18: u32 = 0x18;
    const STRIDE: u32 = 8;
    const FIELD_4: u32 = 4;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_1: i32 = 1;
    const STEP: u32 = 8;
    let base = this.addr();
    let contents = e.mem.u32(base + FIELD_8);
    if contents == 0 {
        return 0;
    }
    let type_name = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(base + FIELD_10),crate::word_as(contents),crate::word_as(0u32)); registers base + FIELD_10, contents, 0u32)
        .u32();
    if requested != 0 {
        let lookup = e.mem.u32(base + FIELD_2C);
        let actual = e.vcall(lookup, SLOT, &args![type_name]).u32();
        let wanted = e.vcall(lookup, SLOT, &args![requested]).u32();
        let found = e.with_stack(FRAME_BYTES, |e, out| {
            let result = e
                .call(0x00d4_6d80, &engine_core::args![wanted, out, actual])
                .u32();
            e.mem.u8(result)
        });
        if found == 0 {
            return 0;
        }
    }
    if (!engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e0_5240,
        crate::havok::fields::hkpackfiledata_read_u32_at_20(e, crate::word_as(this))
    )) && (source != 0)
    {
        let mut failed = false;
        let mut index = e
            .inline_helper()
            .call(0x00e0_5950, &args![Ptr::<()>::new(base + FIELD_10)])
            .i32();
        if index <= e.mem.i32(base + FIELD_18) {
            loop {
                let entries = e.mem.u32(base + FIELD_10);
                let at = entries
                    .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE));
                let value = e.mem.u32(at + FIELD_4);
                let key = e.mem.u32(at);
                let created = e.vcall(source, SLOT, &args![key, value]).u32();
                if created != 0 {
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_74d0, crate::havok::strings_and_transforms::hkstringmap_native_data::hk_cached_hash_map_insert(e,crate::word_as(base + FIELD_1C),crate::word_as(value),crate::word_as(created)));
                } else {
                    failed = true;
                }
                let mask = e.mem.i32(base + FIELD_18);
                let mut next = index + FIELD_1;
                if next <= mask {
                    let mut entry = e.mem.u32(base + FIELD_10).wrapping_add(
                        (u32::from_ne_bytes(next.to_ne_bytes())).wrapping_mul(STRIDE),
                    );
                    loop {
                        if e.mem.u32(entry) != u32::MAX {
                            break;
                        }
                        next += FIELD_1;
                        entry = entry.wrapping_add(STEP);
                        if next > mask {
                            break;
                        }
                    }
                }
                index = next;
                if index > e.mem.i32(base + FIELD_18) {
                    break;
                }
            }
            if failed {
                return 0;
            }
        }
    }
    e.mem.u32(base + FIELD_8)
}

// Typed from 00e05ef0
pub fn hkpsavecontactpointsendianutil_initialize_offset(e: &mut Engine, block: Ptr) {
    const FIELD_21: u32 = 0x21;
    const FIELD_2: u32 = 2;
    const FIELD_1: i32 = 1;
    const STEP: u32 = 4;
    const FIELD_33: u32 = 0x33;
    const COUNT: u32 = 4;
    const VALUE: i32 = -3;
    const VALUE_2: i32 = -2;
    const ARGUMENT: i32 = 0x24;
    const ARGUMENT_2: i32 = 0x27;
    const ARGUMENT_3: i32 = 0x25;
    const ARGUMENT_4: i32 = 0x26;
    let block = block.addr();
    if e.mem.u8(block + FIELD_21) != 0 {
        let mut index: i32 = 0;
        let mut at = block + FIELD_2;
        loop {
            super::components::component_swap_bytes(e, at, 0, 1);
            index += FIELD_1;
            at = at.wrapping_add(STEP);
            if index >= i32::from(e.mem.u8(block + FIELD_21)) {
                break;
            }
        }
    }
    let mut at = block + FIELD_33;
    for _ in 0..COUNT {
        super::components::component_swap_bytes(e, at, VALUE, 0);
        super::components::component_swap_bytes(e, at, VALUE_2, -1);
        at = at.wrapping_add(STEP);
    }
    super::components::component_swap_bytes(e, block, ARGUMENT, ARGUMENT_2);
    super::components::component_swap_bytes(e, block, ARGUMENT_3, ARGUMENT_4);
}

// Typed from 00e06b20
pub fn hkpmoppdefaultassembler_initialize_offset(e: &mut Engine, node: Ptr) {
    const FIELD_39: u32 = 0x39;
    let mut node = node.addr();
    while node != 0 {
        if e.mem.u8(node + FIELD_39) != 0 {
            break;
        }
        e.mem.set_u8(node + FIELD_39, 1);
        node = e.mem.u32(node);
    }
}

// Typed from 00e07d60
pub fn hkpmoppdefaultassembler_initialize_count(e: &mut Engine, this: Ptr, source: Ptr) {
    const COUNT: u32 = 3;
    const VALUE: u32 = 4;
    const FIELD_50: u32 = 0x50;
    const FIELD_10: u32 = 0x10;
    const FIELD_60: u32 = 0x60;
    const FIELD_20: u32 = 0x20;
    const FIELD_70: u32 = 0x70;
    const FIELD_24: u32 = 0x24;
    const FIELD_74: u32 = 0x74;
    let (this, source) = (this.addr(), source.addr());
    for lane in 0..COUNT {
        let bits = engine_core::x87::x87_quiet_bits(e.mem.u32(source + VALUE * lane));
        e.mem.set_u32((this + FIELD_50) + VALUE * lane, bits);
    }
    let lanes = super::sdk::load4(e, source + FIELD_10).map(f32::to_bits);
    super::sdk::store4(e, this + FIELD_60, lanes.map(f32::from_bits));
    let word = e.mem.u32(source + FIELD_20);
    e.mem.set_u32(this + FIELD_70, word);
    let byte = e.mem.u8(source + FIELD_24);
    e.mem.set_u8(this + FIELD_74, byte);
}

// Typed from 00e0f710
pub fn hkmonitorstreamanalyzer_update_argument(e: &mut Engine, this: Ptr, a: u32, b: u32) {
    const ARGUMENT: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x10;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const STRIDE_2: u32 = 0x24;
    const NOT_OWNED: u32 = 0x8000_0000;
    const STEP: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    let array = this.addr();
    let wanted = a.wrapping_add(b);
    let allocator = super::components::component_allocator(e);
    component_reserve_at_least(e, allocator, array, wanted, ARGUMENT);
    let size = e.mem.u32(array + FIELD_4);
    let data = e.mem.u32(array);
    let excess = i32::from_ne_bytes(size.wrapping_sub(wanted).to_ne_bytes());
    let mut element = data.wrapping_add(wanted.wrapping_mul(STRIDE));
    for _ in 0..excess.max(0) {
        let allocator = super::components::component_allocator(e);
        let capacity = e.mem.u32(element + FIELD_8);
        e.mem.set_u32(element + FIELD_4, 0);
        if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
            let inner = e.mem.u32(element);
            e.vcall(
                allocator,
                SLOT,
                &args![inner, (capacity & CAPACITY_MASK).wrapping_mul(STRIDE_2)],
            );
        }
        e.mem.set_u32(element, 0);
        e.mem.set_u32(element + FIELD_8, NOT_OWNED);
        element = element.wrapping_add(STEP);
    }
    let size = e.mem.u32(array + FIELD_4);
    let data = e.mem.u32(array);
    let fresh = i32::from_ne_bytes(wanted.wrapping_sub(size).to_ne_bytes());
    let mut element = data.wrapping_add(size.wrapping_mul(STRIDE));
    for _ in 0..fresh.max(0) {
        if element != 0 {
            e.mem.set_u32(element, 0);
            e.mem.set_u32(element + FIELD_4, 0);
            e.mem.set_u32(element + FIELD_8, NOT_OWNED);
        }
        element = element.wrapping_add(STEP);
    }
    e.mem.set_u32(array + FIELD_18, a);
    e.mem.set_u32(array + FIELD_4, wanted);
    e.mem.set_u32(array + FIELD_1C, b);
    e.inline_helper().call(0x00e0_ccf0, &args![this]);
}

// Typed from 00e11630
pub fn hkgpmesh_initialize_triangle_vertex_0(e: &mut Engine, out: Ptr, triangle: Ptr) {
    const TRIANGLE_VERTEX_0: u32 = 8;
    const TRIANGLE_VERTEX_1: u32 = 0xc;
    const TRIANGLE_VERTEX_2: u32 = 0x10;
    const VERTEX_POSITION: u32 = 0x10;
    const THIRD: u32 = 0x0106_c2e0;
    let t = triangle.addr();
    let v0 = e.mem.u32(t + TRIANGLE_VERTEX_0);
    let v1 = e.mem.u32(t + TRIANGLE_VERTEX_1);
    let v2 = e.mem.u32(t + TRIANGLE_VERTEX_2);
    let p0 = super::sdk::load4(e, v0 + VERTEX_POSITION);
    let p1 = super::sdk::load4(e, v1 + VERTEX_POSITION);
    let scale = e.mem.f32(THIRD);
    let p2 = super::sdk::load4(e, v2 + VERTEX_POSITION);
    let sum = super::sdk::add4(super::sdk::add4(p1, p0), p2);
    super::sdk::store4(e, out.addr(), super::sdk::mul4(sum, [scale; 4]));
}

// Typed from 00e11910
pub fn hkgpmesh_test_triangle_vertex_0(e: &mut Engine, this: Ptr, triangle: Ptr) -> bool {
    const TRIANGLE_VERTEX_0: u32 = 8;
    const TRIANGLE_VERTEX_1: u32 = 0xc;
    const TRIANGLE_VERTEX_2: u32 = 0x10;
    const FRAME_BYTES: u32 = 0x20;
    const VERTEX_POSITION: u32 = 0x10;
    const TRIANGLE_PLANE: u32 = 0x20;
    let t = triangle.addr();
    let v0 = e.mem.u32(t + TRIANGLE_VERTEX_0);
    let v1 = e.mem.u32(t + TRIANGLE_VERTEX_1);
    let v2 = e.mem.u32(t + TRIANGLE_VERTEX_2);
    e.with_stack(FRAME_BYTES, |e, plane| {
        let ok = e
            .inline_helper()
            .call(
                0x00e1_1710,
                &args![
                    this,
                    Ptr::<()>::new(v0 + VERTEX_POSITION),
                    Ptr::<()>::new(v1 + VERTEX_POSITION),
                    Ptr::<()>::new(v2 + VERTEX_POSITION),
                    plane,
                    1u8
                ],
            )
            .u8();
        if ok == 0 {
            return false;
        }
        super::capsule_triangle_agent::copy_vec(e, plane.addr(), t + TRIANGLE_PLANE);
        true
    })
}

// Typed from 00e11960
pub fn hkgpmesh_get_mesh_triangle_head(e: &mut Engine, this: Ptr) -> i32 {
    const MESH_TRIANGLE_HEAD: u32 = 0x2c;
    const TRIANGLE_INDEX: u32 = 0x30;
    const ELEMENT_NEXT: u32 = 0;
    const FIELD_1: i32 = 1;
    let mut triangle = e.mem.u32(this.addr() + MESH_TRIANGLE_HEAD);
    let mut largest = -1;
    while triangle != 0 {
        let index = e.mem.i32(triangle + TRIANGLE_INDEX);
        if index > largest {
            largest = index;
        }
        triangle = e.mem.u32(triangle + ELEMENT_NEXT);
    }
    largest + FIELD_1
}

// Typed from 00e11a60
pub fn mesh_update_plane_equations(e: &mut Engine, this: Ptr) {
    const MESH_TRIANGLE_HEAD: u32 = 0x2c;
    const TRIANGLE_PLANE: u32 = 0x20;
    const ZERO_VECTOR: u32 = 0x0126_7e30;
    const ELEMENT_NEXT: u32 = 0;
    let mut triangle = e.mem.u32(this.addr() + MESH_TRIANGLE_HEAD);
    while triangle != 0 {
        super::capsule_triangle_agent::copy_vec(e, ZERO_VECTOR, triangle + TRIANGLE_PLANE);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e1_1910,
            crate::havok::geometry_vectors::hkgpmesh_test_triangle_vertex_0(
                e,
                crate::word_as(this),
                crate::word_as(Ptr::<()>::new(triangle))
            ); inline);
        triangle = e.mem.u32(triangle + ELEMENT_NEXT);
    }
}

// Typed from 00e11a90
pub fn mesh_apply_transform(e: &mut Engine, this: Ptr, transform: Ptr) {
    const MESH_VERTEX_HEAD: u32 = 0x14;
    const FRAME_BYTES: u32 = 0x10;
    const VERTEX_POSITION: u32 = 0x10;
    const ELEMENT_NEXT: u32 = 0;
    let mut vertex = e.mem.u32(this.addr() + MESH_VERTEX_HEAD);
    while vertex != 0 {
        e.with_stack(FRAME_BYTES, |e, local| {
            super::capsule_triangle_agent::copy_vec(e, vertex + VERTEX_POSITION, local.addr());
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c7_f640,
                crate::havok::maths::set_transformed_pos(
                    e,
                    crate::word_as(vertex + VERTEX_POSITION),
                    crate::word_as(transform),
                    crate::word_as(local)
                )
            );
        });
        vertex = e.mem.u32(vertex + ELEMENT_NEXT);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e1_1a60,
        crate::havok::geometry_vectors::mesh_update_plane_equations(e, crate::word_as(this)); inline);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e1_14c0,
        crate::havok::methods::hkgpmesh_destruct(e, crate::word_as(this))
    );
}

// Typed from 00e11b00
pub fn mesh_apply_scale(e: &mut Engine, this: Ptr, scale: Ptr) {
    const MESH_VERTEX_HEAD: u32 = 0x14;
    const VERTEX_POSITION: u32 = 0x10;
    const ELEMENT_NEXT: u32 = 0;
    let mut vertex = e.mem.u32(this.addr() + MESH_VERTEX_HEAD);
    while vertex != 0 {
        let position = super::sdk::load4(e, vertex + VERTEX_POSITION);
        let factor = super::sdk::load4(e, scale.addr());
        super::sdk::store4(
            e,
            vertex + VERTEX_POSITION,
            super::sdk::mul4(position, factor),
        );
        vertex = e.mem.u32(vertex + ELEMENT_NEXT);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e1_1a60,
        crate::havok::geometry_vectors::mesh_update_plane_equations(e, crate::word_as(this)); inline);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e1_14c0,
        crate::havok::methods::hkgpmesh_destruct(e, crate::word_as(this))
    );
}

// Typed from 00e11b40
pub fn hkgpmesh_update(e: &mut Engine, this: Ptr, rotation: Ptr) {
    const FRAME_BYTES: u32 = 0x40;
    const COUNT: u32 = 4;
    const IDENTITY_TRANSFORM: u32 = 0x0126_8370;
    const FIELD_30: u32 = 0x30;
    const VALUE: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const FIELD_20: u32 = 0x20;
    e.with_stack(FRAME_BYTES, |e, transform| {
        let t = transform.addr();
        for word in 0..COUNT {
            let value = e.mem.u32((IDENTITY_TRANSFORM + FIELD_30) + VALUE * word);
            e.mem.set_u32((t + FIELD_30) + VALUE * word, value);
        }
        super::capsule_triangle_agent::copy_vec(e, rotation.addr(), t);
        super::capsule_triangle_agent::copy_vec(e, rotation.addr() + FIELD_10, t + FIELD_10);
        super::capsule_triangle_agent::copy_vec(e, rotation.addr() + FIELD_20, t + FIELD_20);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e1_1a90,
            crate::havok::geometry_vectors::mesh_apply_transform(
                e,
                crate::word_as(this),
                crate::word_as(transform)
            ); inline);
    });
}

// Typed from 00e11ca0
pub fn hkgpmesh_update_2(e: &mut Engine, this: Ptr, translation: Ptr) {
    const FRAME_BYTES: u32 = 0x40;
    const COUNT: u32 = 0xc;
    const IDENTITY_TRANSFORM: u32 = 0x0126_8370;
    const VALUE: u32 = 4;
    const FIELD_30: u32 = 0x30;
    e.with_stack(FRAME_BYTES, |e, transform| {
        for word in 0..COUNT {
            let value = e.mem.u32(IDENTITY_TRANSFORM + VALUE * word);
            e.mem.set_u32(transform.addr() + VALUE * word, value);
        }
        super::capsule_triangle_agent::copy_vec(e, translation.addr(), transform.addr() + FIELD_30);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e1_1a90,
            crate::havok::geometry_vectors::mesh_apply_transform(
                e,
                crate::word_as(this),
                crate::word_as(transform)
            ); inline);
    });
}

// Typed from 00e11da0
pub fn hkgpmesh_initialize_mesh_vertex_head(e: &mut Engine, this: Ptr, value: u32) {
    const MESH_VERTEX_HEAD: u32 = 0x14;
    const FIELD_44: u32 = 0x44;
    const ELEMENT_NEXT: u32 = 0;
    let mut vertex = e.mem.u32(this.addr() + MESH_VERTEX_HEAD);
    while vertex != 0 {
        e.mem.set_u32(vertex + FIELD_44, value);
        vertex = e.mem.u32(vertex + ELEMENT_NEXT);
    }
}

// Typed from 00e121c0
pub fn hkgpmesh_install_table_and_call(
    e: &mut Engine,
    this: Ptr,
    from: Ptr,
    to: Ptr,
    hit_out: u32,
) -> f32 {
    const FRAME_BYTES: u32 = 0x40;
    const RECORD: u32 = 0x010e_ade0;
    const FIELD_10: u32 = 0x10;
    const FIELD_20: u32 = 0x20;
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    const FIELD_40: u32 = 0x40;
    let start = super::sdk::load4(e, from.addr());
    let end = super::sdk::load4(e, to.addr());
    e.with_stack(FRAME_BYTES, |e, collector| {
        let c = collector.addr();
        e.mem.set_u32(c, RECORD);
        super::sdk::store4(e, c + FIELD_10, start);
        super::sdk::store4(e, c + FIELD_20, super::sdk::sub4(end, start));
        e.mem.set_u32(c + FIELD_30, 0);
        e.mem.set_f32(c + FIELD_34, 1.0f32);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d1_d0b0,
            crate::havok::animation_and_bounds::hkaabbtreequeryutils_movement::cast_ray_wide(
                e,
                crate::word_as(this.addr() + FIELD_40),
                crate::word_as(from),
                crate::word_as(to),
                crate::word_as(collector),
                crate::word_as(1.0f32)
            )
        );
        let fraction = engine_core::x87::x87_quiet(e.mem.f32(c + FIELD_34));
        if hit_out != 0 {
            let hit = e.mem.u32(c + FIELD_30);
            e.mem.set_u32(hit_out, hit);
        }
        fraction
    })
}

// Typed from 00e12230
pub fn hkgpmesh_initialize_mesh_triangle_head(e: &mut Engine, this: Ptr, from: u32, to: u32) {
    const MESH_TRIANGLE_HEAD: u32 = 0x2c;
    const TRIANGLE_PART: u32 = 0x34;
    const ELEMENT_NEXT: u32 = 0;
    let mut triangle = e.mem.u32(this.addr() + MESH_TRIANGLE_HEAD);
    while triangle != 0 {
        if e.mem.u32(triangle + TRIANGLE_PART) == from {
            e.mem.set_u32(triangle + TRIANGLE_PART, to);
        }
        triangle = e.mem.u32(triangle + ELEMENT_NEXT);
    }
}

// Typed from 00e12260
pub fn mesh_check_triangle_overlap(e: &mut Engine, this: Ptr, a: Ptr, b: Ptr, c: Ptr) -> u32 {
    const FRAME_BYTES: u32 = 0x60;
    const FIELD_20: u32 = 0x20;
    const RECORD: u32 = 0x010e_add4;
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const FIELD_30: u32 = 0x30;
    const ARGUMENT: u32 = 3;
    const FIELD_40: u32 = 0x40;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let aabb = frame.addr();
        let collector = frame.addr() + FIELD_20;
        e.mem.set_u32(collector, RECORD);
        e.mem.set_u32(collector + FIELD_4, 0);
        super::capsule_triangle_agent::copy_vec(e, a.addr(), collector + FIELD_10);
        super::capsule_triangle_agent::copy_vec(e, b.addr(), collector + FIELD_20);
        super::capsule_triangle_agent::copy_vec(e, c.addr(), collector + FIELD_30);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_eb70,
            crate::havok::animation_and_bounds::hkaabbutil_sweep::hk_aabb_util_calc_aabb_ov2(
                e,
                crate::word_as(collector + FIELD_10),
                crate::word_as(ARGUMENT),
                crate::word_as(aabb)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d1_d570,
            crate::havok::operations::hk_aabb_tree_query_utils_query_aabb_uint(
                e,
                crate::word_as(this.addr() + FIELD_40),
                crate::word_as(aabb),
                crate::word_as(collector)
            )
        );
        e.mem.u32(collector + FIELD_4)
    })
}

// Typed from 00e12640
pub fn mesh_fetch_positions(e: &mut Engine, this: Ptr, array: Ptr) -> i32 {
    const MESH_VERTEX_COUNT: u32 = 0x18;
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 0x10;
    const STRIDE: u32 = 0x10;
    const MESH_VERTEX_HEAD: u32 = 0x14;
    const VERTEX_POSITION: u32 = 0x10;
    const ELEMENT_NEXT: u32 = 0;
    const STEP: u32 = 0x10;
    let t = this.addr();
    let count = e.mem.i32(t + MESH_VERTEX_COUNT);
    let allocator = super::components::component_allocator(e);
    let old_size = e.mem.u32(array.addr() + FIELD_4);
    let new_size = component_array_reserve_for_append(e, allocator, array.addr(), count, ARGUMENT);
    e.mem.set_i32(array.addr() + FIELD_4, new_size);
    let mut destination = old_size
        .wrapping_mul(STRIDE)
        .wrapping_add(e.mem.u32(array.addr()));
    let mut vertex = e.mem.u32(t + MESH_VERTEX_HEAD);
    while vertex != 0 {
        super::capsule_triangle_agent::copy_vec(e, vertex + VERTEX_POSITION, destination);
        vertex = e.mem.u32(vertex + ELEMENT_NEXT);
        destination = destination.wrapping_add(STEP);
    }
    e.mem.i32(t + MESH_VERTEX_COUNT)
}

// Typed from 00e13660
pub fn hkgpmesh_update_frame_bytes(
    e: &mut Engine,
    this: Ptr,
    point: u32,
    out: Ptr,
    found_out: u32,
) -> f32 {
    const FRAME_BYTES: u32 = 0x60;
    const FIELD_40: u32 = 0x40;
    const FIELD_44: u32 = 0x44;
    e.with_stack(FRAME_BYTES, |e, record| {
        e.inline_helper().call(0x00e2_2ca0, &args![record]);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e1_3210,
            crate::havok::mesh_geometry::mesh_locate(
                e,
                crate::word_as(this),
                crate::word_as(point),
                crate::word_as(record)
            )
        );
        let distance = engine_core::x87::x87_quiet(e.mem.f32(record.addr() + FIELD_40));
        if found_out != 0 {
            let found = (e.mem.u8(record.addr() + FIELD_44)) != 0;
            e.mem.set_u8(found_out, u8::from(found));
        }
        super::capsule_triangle_agent::copy_vec(e, record.addr(), out.addr());
        distance
    })
}

// Typed from 00e136c0
pub fn mesh_get_volume(e: &mut Engine, this: Ptr) -> f32 {
    const MESH_TRIANGLE_HEAD: u32 = 0x2c;
    const FRAME_BYTES: u32 = 0x40;
    const FIELD_30: u32 = 0x30;
    const COUNT: u32 = 3;
    const TRIANGLE_VERTEX_0: u32 = 8;
    const VALUE: u32 = 4;
    const VALUE_2: u32 = 0x10;
    const VERTEX_POSITION: u32 = 0x10;
    const ELEMENT_NEXT: u32 = 0;
    const GLOBAL: u32 = 0x0103_4208;
    let mut sum_bits = 0u32;
    if e.inline_helper()
        .call(0x00e1_2920, &engine_core::args![this])
        .bool()
    {
        let mut triangle = e.mem.u32(this.addr() + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            let next = e.with_stack(FRAME_BYTES, |e, frame| {
                let columns = frame.addr();
                let result = frame.addr() + FIELD_30;
                for slot in 0..COUNT {
                    let vertex = e.mem.u32((triangle + TRIANGLE_VERTEX_0) + VALUE * slot);
                    super::capsule_triangle_agent::copy_vec(
                        e,
                        vertex + VERTEX_POSITION,
                        columns + VALUE_2 * slot,
                    );
                }
                let at = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cd_51c0,
                    crate::havok::vector_geometry::matrix3_get_determinant(
                        e,
                        crate::word_as(columns),
                        crate::word_as(result)
                    )
                ))
                .u32();
                let determinant = e.mem.u32(at);
                sum_bits = crate::native::to_float(
                    (crate::native::Main24::narrow(f64::from(f32::from_bits(
                        engine_core::x87::x87_quiet_bits(determinant),
                    ))) + crate::native::Main24::narrow(engine_core::x87::x87_m32(sum_bits)))
                    .wide(),
                )
                .to_bits();
                e.mem.u32(triangle + ELEMENT_NEXT)
            });
            triangle = next;
        }
        let divisor = e.mem.f64(GLOBAL);
        sum_bits = crate::native::to_float(
            (crate::native::Main24::narrow(f64::from(f32::from_bits(
                engine_core::x87::x87_quiet_bits(sum_bits),
            ))) / crate::native::Main24::narrow(divisor))
            .wide(),
        )
        .to_bits();
    }
    engine_core::x87::x87_quiet(f32::from_bits(sum_bits))
}

// Typed from 00e14fe0
pub fn hkgpmesh_update_mesh_triangle_head(e: &mut Engine, this: Ptr, part: u32) {
    const MESH_TRIANGLE_HEAD: u32 = 0x2c;
    const ELEMENT_NEXT: u32 = 0;
    const TRIANGLE_PART: u32 = 0x34;
    const MESH_DIRTY_FLAG: u32 = 0x101;
    let mut triangle = e.mem.u32(this.addr() + MESH_TRIANGLE_HEAD);
    while triangle != 0 {
        let next = e.mem.u32(triangle + ELEMENT_NEXT);
        if e.mem.u32(triangle + TRIANGLE_PART) == part {
            e.inline_helper().call(0x00e1_3f10, &args![this, triangle]);
        }
        triangle = next;
    }
    e.mem.set_u8(this.addr() + MESH_DIRTY_FLAG, 0);
}

// Typed from 00e15020
pub fn mesh_remove_part_from_classification(
    e: &mut Engine,
    this: Ptr,
    part: u32,
    transform: Ptr,
    other: Ptr,
    side: u8,
) {
    const MESH_TRIANGLE_HEAD: u32 = 0x2c;
    const ELEMENT_NEXT: u32 = 0;
    const TRIANGLE_INDEX: u32 = 0x30;
    const TRIANGLE_VERTEX_1: u32 = 0xc;
    const TRIANGLE_VERTEX_0: u32 = 8;
    const TRIANGLE_VERTEX_2: u32 = 0x10;
    const VERTEX_POSITION: u32 = 0x10;
    const THIRD: u32 = 0x0106_c2e0;
    const FRAME_BYTES: u32 = 0x70;
    const FIELD_10: u32 = 0x10;
    const FIELD_44: u32 = 0x44;
    const MESH_DIRTY_FLAG: u32 = 0x101;
    let t = this.addr();
    let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
    while triangle != 0 {
        let next = e.mem.u32(triangle + ELEMENT_NEXT);
        if e.mem.u32(triangle + TRIANGLE_INDEX) == part {
            let v1 = e.mem.u32(triangle + TRIANGLE_VERTEX_1);
            let v0 = e.mem.u32(triangle + TRIANGLE_VERTEX_0);
            let v2 = e.mem.u32(triangle + TRIANGLE_VERTEX_2);
            let p1 = super::sdk::load4(e, v1 + VERTEX_POSITION);
            let p0 = super::sdk::load4(e, v0 + VERTEX_POSITION);
            let scale = e.mem.f32(THIRD);
            let p2 = super::sdk::load4(e, v2 + VERTEX_POSITION);
            let centroid =
                super::sdk::mul4(super::sdk::add4(p2, super::sdk::add4(p1, p0)), [scale; 4]);
            let matched = e.with_stack(FRAME_BYTES, |e, frame| {
                let point = frame.addr();
                let record = frame.addr() + FIELD_10;
                super::sdk::store4(e, point, centroid);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c7_f640,
                    crate::havok::maths::set_transformed_pos(
                        e,
                        crate::word_as(point),
                        crate::word_as(transform),
                        crate::word_as(point)
                    )
                );
                e.inline_helper()
                    .call(0x00e2_2ca0, &args![Ptr::<()>::new(record)]);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00e1_3210,
                    crate::havok::mesh_geometry::mesh_locate(
                        e,
                        crate::word_as(other),
                        crate::word_as(point),
                        crate::word_as(record)
                    )
                );
                let signed =
                    i32::from(i8::from_ne_bytes(e.mem.u8(record + FIELD_44).to_ne_bytes()));
                signed == i32::from(side)
            });
            if matched {
                e.inline_helper().call(0x00e1_3f10, &args![this, triangle]);
            }
        }
        triangle = next;
    }
    e.mem.set_u8(t + MESH_DIRTY_FLAG, 0);
}

// Typed from 00e157f0
pub fn mesh_reset(e: &mut Engine, this: Ptr) {
    const FIELD_F0: u32 = 0xf0;
    const ZERO_VECTOR: u32 = 0x0126_7e30;
    const MESH_VERTEX_POOL: u32 = 8;
    const MESH_TRIANGLE_POOL: u32 = 0x20;
    const MESH_PROBLEM_FLAG: u32 = 0x100;
    const MESH_DIRTY_FLAG: u32 = 0x101;
    let t = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e1_14c0,
        crate::havok::methods::hkgpmesh_destruct(e, crate::word_as(this))
    );
    super::capsule_triangle_agent::copy_vec(e, ZERO_VECTOR, t + FIELD_F0);
    e.inline_helper()
        .call(0x00e2_34e0, &args![Ptr::<()>::new(t + MESH_VERTEX_POOL)]);
    e.inline_helper()
        .call(0x00e2_34e0, &args![Ptr::<()>::new(t + MESH_TRIANGLE_POOL)]);
    e.mem.set_u8(t + MESH_PROBLEM_FLAG, 0);
    e.mem.set_u8(t + MESH_DIRTY_FLAG, 0);
}

// Typed from 00e21fc0
pub fn hkgp_mesh_triangle_shape_get_bounding_box(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    const FRAME_BYTES: u32 = 0x30;
    const COUNT: u32 = 3;
    const FIELD_8: u32 = 8;
    const VALUE: u32 = 4;
    const VALUE_2: u32 = 0x10;
    const VERTEX_POSITION: u32 = 0x10;
    const ARGUMENT: u32 = 3;
    let triangle = e.mem.u32(this.addr() + FIELD_4);
    e.with_stack(FRAME_BYTES, |e, local| {
        for slot in 0..COUNT {
            let vertex = e.mem.u32((triangle + FIELD_8) + VALUE * slot);
            super::capsule_triangle_agent::copy_vec(
                e,
                vertex + VERTEX_POSITION,
                local.addr() + VALUE_2 * slot,
            );
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_eb70,
            crate::havok::animation_and_bounds::hkaabbutil_sweep::hk_aabb_util_calc_aabb_ov2(
                e,
                crate::word_as(local),
                crate::word_as(ARGUMENT),
                crate::word_as(out)
            )
        );
    });
    out
}

// Typed from 00e22270
pub fn hkgp_mesh_internals_triangle_overlap_add_leaf(e: &mut Engine, this: Ptr, node: Ptr) -> f32 {
    const FIELD_20: u32 = 0x20;
    const FRAME_BYTES: u32 = 0x30;
    const COUNT: u32 = 3;
    const FIELD_8: u32 = 8;
    const VALUE: u32 = 4;
    const VALUE_2: u32 = 0x10;
    const VERTEX_POSITION: u32 = 0x10;
    const FIELD_10: u32 = 0x10;
    const FIELD_4: u32 = 4;
    let t = this.addr();
    let triangle = e.mem.u32(node.addr() + FIELD_20);
    let hit = e.with_stack(FRAME_BYTES, |e, local| {
        for slot in 0..COUNT {
            let vertex = e.mem.u32((triangle + FIELD_8) + VALUE * slot);
            super::capsule_triangle_agent::copy_vec(
                e,
                vertex + VERTEX_POSITION,
                local.addr() + VALUE_2 * slot,
            );
        }
        engine_core::typed_call!(crate::havok::FAMILY, 0x00de_ab10, crate::havok::geometry_and_allocators::hkgeometryprocessing_triangle::hk_geometry_processing_check_triangles_intersection(e,crate::word_as(t + FIELD_10),crate::word_as(local)); registers t + FIELD_10, local).u32()
    });
    let flag = u32::from(hit != 0);
    let word = e.mem.u32(t + FIELD_4) | flag;
    e.mem.set_u32(t + FIELD_4, word);
    if word != 0 {
        0.0f32
    } else {
        1.0f32
    }
}

// Typed from 00e22480
pub fn shape_bridge_convert_vertex_ids_to_vertices(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    out: u32,
) -> u32 {
    const GLOBAL: u32 = 0x0101_2068;
    const GLOBAL_2: u32 = 0x0101_1d78;
    const FRAME_BYTES: u32 = 0x10;
    const SLOT: u32 = 4;
    let one = e.mem.f32(GLOBAL);
    let zero = e.mem.f32(GLOBAL_2);
    e.with_stack(FRAME_BYTES, |e, vector| {
        super::sdk::store4(e, vector.addr(), [one, zero, zero, zero]);
        e.vcall(this.addr(), SLOT, &args![vector, out]).u32()
    })
}

// Typed from 00e22640
pub fn hkgpmesh_update_argument(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    source: u32,
    count: i32,
) {
    const ARGUMENT: u32 = 8;
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 8;
    const STEP: u32 = 8;
    let array = this.addr();
    let new_size = component_array_reserve_for_append(e, allocator, array, count, ARGUMENT);
    let size = e.mem.u32(array + FIELD_4);
    let data = e.mem.u32(array);
    let mut destination = data.wrapping_add(size.wrapping_mul(STRIDE));
    let mut from = source;
    let mut remaining = count;
    while remaining > 0 {
        if destination != 0 {
            let low = e.mem.u32(from);
            e.mem.set_u32(destination, low);
            let high = e.mem.u32(from + FIELD_4);
            e.mem.set_u32(destination + FIELD_4, high);
        }
        destination = destination.wrapping_add(STEP);
        from = from.wrapping_add(STEP);
        remaining -= 1;
    }
    e.mem.set_i32(array + FIELD_4, new_size);
}

// Typed from 00e22970
pub fn hk_array_raw_triangle_append(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    source: u32,
    count: i32,
) {
    const ARGUMENT: u32 = 0x30;
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 0x30;
    const COUNT: u32 = 0xc;
    const VALUE: u32 = 4;
    const STEP: u32 = 0x30;
    let array = this.addr();
    let new_size = component_array_reserve_for_append(e, allocator, array, count, ARGUMENT);
    let size = e.mem.u32(array + FIELD_4);
    let mut destination = size.wrapping_mul(STRIDE).wrapping_add(e.mem.u32(array));
    let mut from = source;
    let mut remaining = count;
    while remaining > 0 {
        if destination != 0 {
            for word in 0..COUNT {
                let value = e.mem.u32(from + VALUE * word);
                e.mem.set_u32(destination + VALUE * word, value);
            }
        }
        destination = destination.wrapping_add(STEP);
        from = from.wrapping_add(STEP);
        remaining -= 1;
    }
    e.mem.set_i32(array + FIELD_4, new_size);
}

// Typed from 00e229f0
pub fn hkgpmesh_update_argument_2(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    source: u32,
    count: i32,
) {
    const ARGUMENT: u32 = 4;
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 4;
    const STEP: u32 = 4;
    let array = this.addr();
    let new_size = component_array_reserve_for_append(e, allocator, array, count, ARGUMENT);
    let size = e.mem.u32(array + FIELD_4);
    let data = e.mem.u32(array);
    let mut destination = data.wrapping_add(size.wrapping_mul(STRIDE));
    let mut from = source;
    let mut remaining = count;
    while remaining > 0 {
        let value = e.mem.u32(from);
        e.mem.set_u32(destination, value);
        destination = destination.wrapping_add(STEP);
        from = from.wrapping_add(STEP);
        remaining -= 1;
    }
    e.mem.set_i32(array + FIELD_4, new_size);
}

// Typed from 00e23a60
pub fn hkgpmesh_initialize(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x10;
    const STRIDE: u32 = 4;
    const FRAME_BYTES: u32 = 4;
    const SLOT_2: u32 = 0xc;
    const SHIFT: i32 = 0x1f;
    const MASK_2: i32 = 3;
    const SHIFT_2: i32 = 2;
    const VALUE: u32 = 4;
    let t = this.addr();
    let s = source.addr();
    let allocator = super::components::component_allocator(e);
    let capacity_word = e.mem.u32(t + FIELD_8);
    let capacity = capacity_word & MASK;
    let size = e.mem.i32(s + FIELD_4);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) < size {
        if (i32::from_ne_bytes(capacity_word.to_ne_bytes())) >= 0 {
            let data = e.mem.u32(t);
            e.vcall(allocator, SLOT, &args![data, capacity.wrapping_mul(STRIDE)]);
        }
        e.with_stack(FRAME_BYTES, |e, request| {
            e.mem.set_u32(
                request.addr(),
                (u32::from_ne_bytes(size.to_ne_bytes())).wrapping_mul(STRIDE),
            );
            let storage = e.vcall(allocator, SLOT_2, &args![request]).u32();
            e.mem.set_u32(t, storage);
            let granted = e.mem.i32(request.addr());
            let rounded = (granted.wrapping_add((granted >> SHIFT) & MASK_2)) >> SHIFT_2;
            e.mem.set_i32(t + FIELD_8, rounded);
        });
    }
    let count = e.mem.i32(s + FIELD_4);
    e.mem.set_i32(t + FIELD_4, count);
    let from = e.mem.u32(s);
    let to = e.mem.u32(t);
    for word in 0..u32::from_ne_bytes(count.max(0).to_ne_bytes()) {
        let value = e.mem.u32(from + VALUE * word);
        e.mem.set_u32(to + VALUE * word, value);
    }
    this
}

// Typed from 00e23bb0
pub fn hkgpmesh_test_in_order(e: &mut Engine, this: Ptr) -> bool {
    const FRAME_BYTES: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const FIELD_34: u32 = 0x34;
    const FIELD_20: u32 = 0x20;
    const MASK: u8 = 0x10;
    const COUNT: u32 = 3;
    const FIELD_14: u32 = 0x14;
    const VALUE: u32 = 4;
    const FIELD_4: u32 = 4;
    const MASK_2: u32 = 0xffff_fffc;
    const FIELD_1: i32 = 1;
    const MASK_3: u32 = 3;
    let mut found = 0i32;
    let mut lost = 0i32;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let own = frame.addr();
        let neighbour = frame.addr() + FIELD_8;
        let mut triangle = e.mem.u32(this.addr() + FIELD_34);
        while triangle != 0 {
            if (e.mem.u8(triangle + FIELD_20) & MASK) != 0 {
                for index in 0..COUNT {
                    let link = e.mem.u32((triangle + FIELD_14) + VALUE * index);
                    e.mem.set_u32(own, triangle);
                    e.mem.set_u32(own + FIELD_4, index);
                    if (link & MASK_2) == 0 {
                        if e.inline_helper()
                            .call(0x00e2_3900, &args![this, Ptr::<()>::new(own)])
                            .u32()
                            != 0
                        {
                            found += FIELD_1;
                        } else {
                            lost += FIELD_1;
                        }
                    } else {
                        e.mem.set_u32(neighbour + FIELD_4, link & MASK_3);
                        e.mem.set_u32(neighbour, link & MASK_2);
                        if e.inline_helper()
                            .call(0x00e2_3900, &args![this, Ptr::<()>::new(own)])
                            .u32()
                            != 0
                        {
                            found += FIELD_1;
                        } else {
                            if e.inline_helper()
                                .call(0x00e2_3900, &args![this, Ptr::<()>::new(neighbour)])
                                .u32()
                                != 0
                            {
                                lost += FIELD_1;
                            }
                        }
                    }
                }
            }
            triangle = e.mem.u32(triangle);
        }
    });
    found > lost
}

// Typed from 00e27c90
pub fn hkgpmesh_update_frame_bytes_2(
    e: &mut Engine,
    this: Ptr,
    points: Ptr,
    direction: u32,
    flag: u32,
    square: u32,
) {
    const FRAME_BYTES: u32 = 0xe0;
    const GLOBAL: u32 = 0x0101_1d78;
    const GLOBAL_2: u32 = 0x0101_2068;
    const FIELD_10: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_50: u32 = 0x50;
    const FIELD_20: u32 = 0x20;
    const FIELD_1268370: u32 = 0x0126_8370;
    const FIELD_40: u32 = 0x40;
    const FIELD_1268380: u32 = 0x0126_8380;
    const FIELD_30: u32 = 0x30;
    const FIELD_1268390: u32 = 0x0126_8390;
    const FIELD_12683A0: u32 = 0x0126_83a0;
    const FIELD_60: u32 = 0x60;
    const FIELD_70: u32 = 0x70;
    const FIELD_80: u32 = 0x80;
    const FIELD_90: u32 = 0x90;
    const FIELD_A0: u32 = 0xa0;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let s = frame.addr();
        let zero = e.mem.u32(GLOBAL);
        let one = e.mem.u32(GLOBAL_2);
        let axis = s + FIELD_10;
        e.mem.set_u32(axis, zero);
        e.mem.set_u32(axis + FIELD_4, zero);
        e.mem.set_u32(axis + FIELD_8, one);
        e.mem.set_u32(axis + FIELD_C, 0);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_9d10, crate::havok::runtime_helpers::support_90_quaternion_identity_and_half_turn_link::quaternion_identity_and_half_turn(e,crate::word_as(s + FIELD_50),crate::word_as(direction),crate::word_as(axis)));
        super::capsule_triangle_agent::copy_vec(e, FIELD_1268370, s + FIELD_20);
        super::capsule_triangle_agent::copy_vec(e, FIELD_1268380, s + FIELD_40);
        super::capsule_triangle_agent::copy_vec(e, FIELD_1268390, s + FIELD_30);
        super::capsule_triangle_agent::copy_vec(e, FIELD_12683A0, s + FIELD_10);
        super::capsule_triangle_agent::copy_vec(e, s + FIELD_20, s + FIELD_60);
        super::capsule_triangle_agent::copy_vec(e, s + FIELD_40, s + FIELD_70);
        super::capsule_triangle_agent::copy_vec(e, s + FIELD_30, s + FIELD_80);
        super::capsule_triangle_agent::copy_vec(e, s + FIELD_10, s + FIELD_90);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(
                e,
                crate::word_as(s + FIELD_60),
                crate::word_as(s + FIELD_50)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00de_90f0,
            crate::havok::geometry_vectors::initialize_count(
                e,
                crate::word_as(s + FIELD_A0),
                crate::word_as(s + FIELD_60)
            )
        );
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e2_7850, crate::havok::mesh_geometry::fit_grid(e, crate::word_as(this), crate::word_as(points), crate::word_as(Ptr::<()>::new(s + FIELD_A0)), crate::word_as(flag.to_le_bytes()[0]), crate::word_as(square.to_le_bytes()[0])); inline);
    });
}

// Typed from 00e31010
pub fn update_alignment_table(e: &mut Engine, flags: u8, count: i32, kind: u32, cursor: Ptr) {
    const ALIGNMENT_TABLE: u32 = 0x010e_b3b8;
    const STRIDE: u32 = 4;
    const MASK: u8 = 0xf0;
    if flags == 0 {
        return;
    }
    let alignment = e
        .mem
        .u32(ALIGNMENT_TABLE.wrapping_add(kind.wrapping_mul(STRIDE)));
    let offset = e.mem.u32(cursor.addr());
    let aligned = offset.wrapping_add(alignment).wrapping_sub(1) & (!alignment.wrapping_sub(1));
    e.mem.set_u32(cursor.addr(), aligned);
    if (flags & MASK) == 0 {
        e.inline_helper().call(0x00e3_0ff0, &args![kind, aligned]);
        component_advance_by_size(e, kind, cursor);
    } else {
        if count >= 0 {
            let mut remaining = count.wrapping_add(1);
            loop {
                let at = e.mem.u32(cursor.addr());
                e.inline_helper().call(0x00e3_0ff0, &args![kind, at]);
                component_advance_by_size(e, kind, cursor);
                remaining = remaining.wrapping_sub(1);
                if remaining == 0 {
                    break;
                }
            }
        }
    }
}

// Typed from 00e32cf0
pub fn per_track_compression_params_destructor(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    const ARGUMENT: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const ARGUMENT_2: u32 = 0x1c;
    let this = this.addr();
    super::components::component_empty_array_2(e, this + FIELD_18, ARGUMENT);
    super::components::component_empty_array_2(e, this + FIELD_C, ARGUMENT);
    super::components::component_empty_array_2(e, this, ARGUMENT_2);
}

// Typed from 00e34490
pub fn hka_spline_compressed_animation_sample_individual_float_tracks(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    indices: u32,
    count: u32,
    floats: u32,
) {
    const FRAME_BYTES: u32 = 0x14;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const STRIDE: u32 = 2;
    const FIELD_14: u32 = 0x14;
    const FIELD_74: u32 = 0x74;
    const FIELD_44: u32 = 0x44;
    const FIELD_68: u32 = 0x68;
    const STRIDE_2: u32 = 4;
    const STEP: u32 = 4;
    let this = this.addr();
    e.with_stack(FRAME_BYTES, |e, slots| {
        let slots = slots.addr();
        let (fraction_at, key_at, cursor_at) = (slots + FIELD_4, slots + FIELD_8, slots + FIELD_10);
        component_locate_block(e, this, time, slots);
        let mut out = floats;
        for i in 0..count {
            let number = i16::from_ne_bytes(
                e.mem
                    .u16(indices.wrapping_add(i.wrapping_mul(STRIDE)))
                    .to_ne_bytes(),
            );
            let tracks = e.mem.i32(this + FIELD_14);
            if (number < 0) || (i32::from(number) >= tracks) {
                e.mem.set_f32(out, 0.0f32);
            } else {
                let block = e.mem.u32(slots);
                let data = e.mem.u32(this + FIELD_74);
                let offsets = e.mem.u32(this + FIELD_44);
                let entry = ((u32::from_ne_bytes(tracks.to_ne_bytes())).wrapping_mul(block))
                    .wrapping_add(u32::from_ne_bytes(i32::from(number).to_ne_bytes()));
                let table = e.mem.u32(this + FIELD_68);
                let value = e.mem.u32(table.wrapping_add(entry.wrapping_mul(STRIDE_2)));
                let cursor = engine_core::typed_call!(crate::havok::FAMILY, 0x00e5_2fa0, crate::havok::mopp_queries::quaternion_dispatch::compute_packed_nurbs_offsets(e,crate::word_as(data),crate::word_as(offsets),crate::word_as(block),crate::word_as(value)); registers data, offsets, block, value)
                    .u32();
                e.mem.set_u32(cursor_at, cursor);
                let transform_tracks = e.mem.u32(this + FIELD_10);
                let flag_value = (u32::from_ne_bytes(i32::from(number).to_ne_bytes()))
                    .wrapping_add(transform_tracks.wrapping_mul(STRIDE_2));
                let flag_at = engine_core::typed_call!(crate::havok::FAMILY, 0x00e5_2fa0, crate::havok::mopp_queries::quaternion_dispatch::compute_packed_nurbs_offsets(e,crate::word_as(data),crate::word_as(offsets),crate::word_as(block),crate::word_as(flag_value)); registers data, offsets, block, flag_value)
                    .u32();
                let byte = e.mem.u8(flag_at);
                let fraction = engine_core::x87::x87_quiet(e.mem.f32(fraction_at));
                let key = e.mem.u32(key_at);
                component_sample_float_track(e, this, fraction, key, byte, cursor_at, out);
            }
            out = out.wrapping_add(STEP);
        }
    });
}

// Typed from 00e345a0
pub fn hka_spline_compressed_animation_destructor(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x010d_e0ec;
    const DATA_AT: u32 = 0x74;
    const SIZE_AT: u32 = 0x78;
    const FLAGS_AT: u32 = 0x7c;
    const DATA_AT_2: u32 = 0x68;
    const SIZE_AT_2: u32 = 0x6c;
    const FLAGS_AT_2: u32 = 0x70;
    const MULTIPLIER: u32 = 4;
    const DATA_AT_3: u32 = 0x5c;
    const SIZE_AT_3: u32 = 0x60;
    const FLAGS_AT_3: u32 = 0x64;
    const DATA_AT_4: u32 = 0x50;
    const SIZE_AT_4: u32 = 0x54;
    const FLAGS_AT_4: u32 = 0x58;
    const DATA_AT_5: u32 = 0x44;
    const SIZE_AT_5: u32 = 0x48;
    const FLAGS_AT_5: u32 = 0x4c;
    const FIELD_10: u32 = 0x10;
    const MASK: u32 = 0x8000_0000;
    const MASK_2: u32 = 0x3fff_ffff;
    const SLOT: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    let this = this.addr();
    e.mem.set_u32(this, VTABLE);
    for (data_at, size_at, flags_at, multiplier) in [
        (DATA_AT, SIZE_AT, FLAGS_AT, 1),
        (DATA_AT_2, SIZE_AT_2, FLAGS_AT_2, MULTIPLIER),
        (DATA_AT_3, SIZE_AT_3, FLAGS_AT_3, MULTIPLIER),
        (DATA_AT_4, SIZE_AT_4, FLAGS_AT_4, MULTIPLIER),
        (DATA_AT_5, SIZE_AT_5, FLAGS_AT_5, MULTIPLIER),
    ] {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        let flags = e.mem.u32(this + flags_at);
        e.mem.set_u32(this + size_at, 0);
        if (flags & MASK) == 0 {
            let data = e.mem.u32(this + data_at);
            let bytes = (flags & MASK_2).wrapping_mul(multiplier);
            e.vcall(allocator, SLOT, &args![data, bytes]);
        }
        e.mem.set_u32(this + data_at, 0);
        e.mem.set_u32(this + flags_at, RECORD);
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00df_b720, crate::havok::spline_and_track_analysis::hkawaveletcompressedanimationclass_query::hka_animation_destructor(e,crate::word_as(this)));
}

// Typed from 00e36900
pub fn center_wheel_contact_point(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    wheel_word: u32,
    point: Ptr,
) {
    const MASK: u32 = 0xff;
    const M_WHEEL_STATES: u32 = 0x10;
    const STATE_SIZE: u32 = 0x60;
    const STEP: u32 = 0x10;
    const FRAME_BYTES: u32 = 0x20;
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    let wheel = wheel_word & MASK;
    let states = (Ptr::<()>::new(e.mem.u32(this.byte_add(M_WHEEL_STATES).addr()))).addr();
    let transform = states
        .wrapping_add(wheel.wrapping_mul(STATE_SIZE))
        .wrapping_add(STEP);
    e.with_stack(FRAME_BYTES, |e, vectors| {
        let a = vectors.addr();
        let b = a + FIELD_10;
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f690,
            crate::havok::vector_geometry::set_transformed_inverse_pos(
                e,
                crate::word_as(a),
                crate::word_as(transform),
                crate::word_as(point)
            )
        );
        e.mem.set_f32(a + FIELD_8, 0.0f32);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                crate::word_as(b),
                crate::word_as(transform),
                crate::word_as(a)
            )
        );
        super::ragdoll::copy_vec(e, b, point.addr());
    });
}

// Typed from 00e370b0
pub fn hkpvehicleinstance_construct(e: &mut Engine, this: Ptr) {
    const FIELD_1267E30: u32 = 0x0126_7e30;
    const FIELD_10C7190: u32 = 0x010c_7190;
    const FIELD_10: u32 = 0x10;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_50: u32 = 0x50;
    const FIELD_60: u32 = 0x60;
    const FIELD_80: u32 = 0x80;
    const FIELD_A0: u32 = 0xa0;
    const FIELD_20: u32 = 0x20;
    const FIELD_70: u32 = 0x70;
    const GLOBAL: u32 = 0x0101_2068;
    const GLOBAL_2: u32 = 0x0101_1d78;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const FIELD_90: u32 = 0x90;
    const FIELD_10C71B0: u32 = 0x010c_71b0;
    const FIELD_B0: u32 = 0xb0;
    const FIELD_C0: u32 = 0xc0;
    const FIELD_C4: u32 = 0xc4;
    const FIELD_C8: u32 = 0xc8;
    const FIELD_CC: u32 = 0xcc;
    const FIELD_D0: u32 = 0xd0;
    const FIELD_D4: u32 = 0xd4;
    let t = this.addr();
    super::capsule_triangle_agent::copy_vec(e, FIELD_1267E30, t);
    super::capsule_triangle_agent::copy_vec(e, FIELD_10C7190, t + FIELD_10);
    e.mem.set_f32(t + FIELD_1C, 1.0f32);
    for offset in [FIELD_50, FIELD_60, FIELD_80, FIELD_A0] {
        super::sdk::store4(e, t + offset, [0.0f32; 4]);
    }
    e.mem.set_f32(t + FIELD_20, 0.0f32);
    e.mem.set_f32(t + FIELD_70, 0.0f32);
    let lane_0 = e.mem.f32(GLOBAL);
    let fill = e.mem.f32(GLOBAL_2);
    e.mem.set_u32(t + FIELD_24, 0);
    e.mem.set_u32(t + FIELD_28, u32::MAX);
    super::sdk::store4(e, t + FIELD_90, [lane_0, fill, fill, fill]);
    super::capsule_triangle_agent::copy_vec(e, FIELD_10C71B0, t + FIELD_B0);
    for offset in [FIELD_C0, FIELD_C4, FIELD_C8, FIELD_CC, FIELD_D0, FIELD_D4] {
        e.mem.set_f32(t + offset, 0.0f32);
    }
}

// Typed from 00e37160
pub fn hkp_vehicle_instance_handle_fixed_ground_accum(
    e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    accum: u32,
) {
    const FIELD_8: u32 = 8;
    const FIELD_30: u32 = 0x30;
    const FIELD_10: u32 = 0x10;
    const FIELD_20: u32 = 0x20;
    const FIELD_40: u32 = 0x40;
    const FIELD_50: u32 = 0x50;
    const FIELD_60: u32 = 0x60;
    const FIELD_70: u32 = 0x70;
    e.mem.set_f32(accum + FIELD_8, 0.0f32);
    e.mem.set_u8(accum, 1);
    for offset in [
        FIELD_30, FIELD_10, FIELD_20, FIELD_40, FIELD_50, FIELD_60, FIELD_70,
    ] {
        super::sdk::store4(e, accum + offset, [0.0f32; 4]);
    }
}

// Typed from 00e3afb0
pub fn hkpstiffspringchaindata_update_memory_router(
    e: &mut Engine,
    this: Ptr,
    pivot_a: Ptr,
    pivot_b: Ptr,
    distance: f32,
) {
    const FIELD_18: u32 = 0x18;
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 0x30;
    const STRIDE: u32 = 0x30;
    const FIELD_20: u32 = 0x20;
    let array = this.addr() + FIELD_18;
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
    let slot = size.wrapping_mul(STRIDE).wrapping_add(e.mem.u32(array));
    e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
    super::capsule_triangle_agent::copy_vec(e, pivot_a.addr(), slot);
    super::capsule_triangle_agent::copy_vec(e, pivot_b.addr(), slot + FIELD_10);
    e.mem
        .set_f32(slot + FIELD_20, engine_core::x87::x87_quiet(distance));
}

// Typed from 00e3b850
#[allow(clippy::too_many_arguments)]
pub fn hkppoweredchaindata_update_array_reserve_more(
    e: &mut Engine,
    this: Ptr,
    pivot_a: u32,
    pivot_b: u32,
    target: u32,
    motor_x: u32,
    motor_y: u32,
    motor_z: u32,
) {
    const FIELD_18: u32 = 0x18;
    const FIELD_8: u32 = 8;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 0x50;
    const STRIDE: u32 = 0x50;
    const FIELD_10: u32 = 0x10;
    const FIELD_20: u32 = 0x20;
    const FIELD_40: u32 = 0x40;
    const FIELD_44: u32 = 0x44;
    const FIELD_48: u32 = 0x48;
    const FIELD_4C: u32 = 0x4c;
    const ZERO_VECTOR: u32 = 0x0126_83b0;
    const FIELD_30: u32 = 0x30;
    let array = this.addr() + FIELD_18;
    let allocator = super::components::component_allocator(e);
    let capacity = e.mem.u32(array + FIELD_8) & CAPACITY_MASK;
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
    e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
    let element = size.wrapping_mul(STRIDE).wrapping_add(e.mem.u32(array));
    component_copy_bits(e, pivot_a, element);
    component_copy_bits(e, pivot_b, element + FIELD_10);
    component_copy_bits(e, target, element + FIELD_20);
    e.mem.set_u32(element + FIELD_40, motor_x);
    e.call(0x00c9_0510, &args![motor_x]);
    e.mem.set_u32(element + FIELD_44, motor_y);
    e.call(0x00c9_0510, &args![motor_y]);
    e.mem.set_u32(element + FIELD_48, motor_z);
    e.call(0x00c9_0510, &args![motor_z]);
    e.mem.set_u8(element + FIELD_4C, 0);
    component_copy_bits(e, ZERO_VECTOR, element + FIELD_30);
}

// Typed from 00e3c9e0
pub fn initialize_step_3(e: &mut Engine, this: Ptr, source: u32) {
    const STEP: u32 = 0xe0;
    let value = super::sdk::load4(e, source);
    super::sdk::store4(e, this.addr().wrapping_add(STEP), value);
}

// Typed from 00e41eb0
pub fn hkp_vehicle_ray_cast_wheel_collide_cast_single_wheel(
    e: &mut Engine,
    this: Ptr,
    wheel: u32,
    output: u32,
) {
    const FRAME_BYTES: u32 = 0x30;
    const FIELD_50: u32 = 0x50;
    const FIELD_60: u32 = 0x60;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const FIELD_24: u32 = 0x24;
    const FIELD_20: u32 = 0x20;
    let t = this.addr();
    e.with_stack(FRAME_BYTES, |e, frame| {
        let input = frame.addr();
        super::capsule_triangle_agent::copy_vec(e, wheel + FIELD_50, input);
        super::capsule_triangle_agent::copy_vec(e, wheel + FIELD_60, input + FIELD_10);
        let filter = e.mem.u32(t + FIELD_C);
        e.mem.set_u32(input + FIELD_24, filter);
        e.mem.set_u8(input + FIELD_20, 1);
        let phantom = e.mem.u32(t + FIELD_10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_26b0,
            crate::havok::packfile_agents::hkpaabbphantom_sdk::hkp_aabb_phantom_cast_ray(
                e,
                crate::word_as(phantom),
                crate::word_as(input),
                crate::word_as(output)
            )
        );
    });
}

// Typed from 00e46f90
pub fn hkp_ball_gun_construct(e: &mut Engine, this: Ptr, max_bullets: u32) -> Ptr {
    const CONSTANT_RADIUS: u32 = 0x0101_df44;
    const SPHERE_RADIUS: u32 = 0x20;
    const CONSTANT_SPEED: u32 = 0x0104_ef80;
    const MUZZLE_SPEED: u32 = 0x24;
    const CONSTANT_MASS: u32 = 0x0101_b268;
    const BULLET_MASS: u32 = 0x28;
    const BALL_GUN_VTABLE: u32 = 0x010e_c174;
    const BULLET_VALUE: u32 = 0x2c;
    const MAX_BULLETS: u32 = 0x30;
    const MUZZLE_OFFSET: u32 = 0x40;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const BALL_GUN_NAME: u32 = 0x010e_c198;
    const ARGUMENT: u32 = 0x14;
    const QUEUE: u32 = 0x50;
    let gun = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e4_6660,
        crate::havok::lifecycle::hkp_first_person_gun_constructor(e, crate::word_as(this))
    );
    let radius = engine_core::x87::x87_quiet_bits(e.mem.u32(CONSTANT_RADIUS));
    e.mem.set_u32(gun + SPHERE_RADIUS, radius);
    let speed = engine_core::x87::x87_quiet_bits(e.mem.u32(CONSTANT_SPEED));
    e.mem.set_u32(gun + MUZZLE_SPEED, speed);
    let mass = engine_core::x87::x87_quiet_bits(e.mem.u32(CONSTANT_MASS));
    e.mem.set_u32(gun + BULLET_MASS, mass);
    e.mem.set_u32(gun, BALL_GUN_VTABLE);
    e.mem.set_u32(gun + BULLET_VALUE, mass);
    e.mem.set_u32(gun + MAX_BULLETS, max_bullets);
    super::sdk::store4(e, gun + MUZZLE_OFFSET, [0.0f32; 4]);
    e.mem.set_u8(gun + FIELD_8, 1);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c10,
        crate::havok::operations::hk_string_ptr_operator_assign(
            e,
            crate::word_as(gun + FIELD_C),
            crate::word_as(BALL_GUN_NAME)
        )
    );
    let block = super::components::component_allocate_2(e, ARGUMENT);
    let queue = if block != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e4_6e80,
            crate::havok::vehicle_meshes::clear_count_2(e, crate::word_as(block))
        )
    } else {
        0u32
    };
    e.mem.set_u32(gun + QUEUE, queue);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e4_5460,
        crate::havok::components::hk_queue_hkp_rigid_body_p_set_capacity(
            e,
            crate::word_as(queue),
            crate::word_as(max_bullets)
        )
    );
    this
}

// Typed from 00e48030
pub fn hkplinearparametriccurve_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const ZERO: u32 = 0x0101_1d78;
    const JUST_PAST: u32 = 0x0101_3ea4;
    const ONE: u32 = 0x0101_2068;
    const FIELD_8: u32 = 8;
    const CURVE_VTABLE: u32 = 0x010e_80b4;
    const FIELD_6: u32 = 6;
    const FIELD_C: u32 = 0xc;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    const FIELD_10: u32 = 0x10;
    let zero = e.mem.f32(ZERO);
    let smoothing = e.mem.f32(JUST_PAST);
    let one = e.mem.f32(ONE);
    let base = this.addr();
    e.mem
        .set_f32(base + FIELD_8, engine_core::x87::x87_quiet(smoothing));
    e.mem.set_u32(base, CURVE_VTABLE);
    e.mem.set_u16(base + FIELD_6, 1);
    e.mem.set_u8(base + FIELD_C, 0);
    e.mem.set_u32(base + FIELD_20, 0);
    e.mem.set_u32(base + FIELD_24, 0);
    e.mem.set_u32(base + FIELD_28, RECORD);
    e.mem.set_u32(base + FIELD_2C, 0);
    e.mem.set_u32(base + FIELD_30, 0);
    e.mem.set_u32(base + FIELD_34, RECORD);
    super::sdk::store4(e, base + FIELD_10, [zero, one, zero, zero]);
    this
}

// Typed from 00e487a0
pub fn hk_array_construct(e: &mut Engine, this: Ptr, source: u32, value: u32) -> u32 {
    const AABB_MAXIMUM: u32 = 0x010e_a628;
    const STEP: u32 = 6;
    const STEP_2: u32 = 8;
    const RECORD: u32 = 0x010e_8894;
    const STEP_3: u32 = 0xc;
    const STEP_4: u32 = 0x10;
    const STEP_5: u32 = 0x14;
    const RECORD_2: u32 = 0x8000_0000;
    const RECORD_3: u32 = 0x010e_c1b8;
    const AABB_MINIMUM: u32 = 0x010e_c1b0;
    const STEP_6: u32 = 0x18;
    const RECORD_4: u32 = 0x010e_c1a4;
    const STEP_7: u32 = 0x1c;
    const FRAME_BYTES: u32 = 0x20;
    let this = this.addr();
    let maximum = f32::from_bits(e.mem.u32(AABB_MAXIMUM));
    e.mem.set_u16(this.wrapping_add(STEP), 1);
    e.mem.set_u32(this.wrapping_add(STEP_2), RECORD);
    e.mem.set_u32(this.wrapping_add(STEP_3), 0);
    e.mem.set_u32(this.wrapping_add(STEP_4), 0);
    e.mem.set_u32(this.wrapping_add(STEP_5), RECORD_2);
    e.mem.set_u32(this.wrapping_add(STEP_2), RECORD_3);
    let minimum = f32::from_bits(e.mem.u32(AABB_MINIMUM));
    e.mem.set_u32(this.wrapping_add(STEP_6), 0);
    e.mem.set_u32(this, RECORD_4);
    e.mem.set_u32(this.wrapping_add(STEP_7), value);
    e.with_stack(FRAME_BYTES, |e, aabb| {
        let aabb = aabb.addr();
        super::sdk::store4(e, aabb, [minimum; 4]);
        super::sdk::store4(e, aabb.wrapping_add(STEP_4), [maximum; 4]);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e5_d040,
            crate::havok::mopp_queries::query_frames::modify_aabb(
                e,
                crate::word_as(source),
                crate::word_as(aabb),
                crate::word_as(this.wrapping_add(STEP_2))
            )
        );
    });
    e.mem.set_u32(this.wrapping_add(STEP_7), 0);
    this
}

// Typed from 00e5ca80
pub fn hk_ostream_update_find_attribute(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    report: u8,
    out: u32,
) -> u32 {
    const STEP: u32 = 8;
    const FRAME_BYTES: u32 = 0x220;
    const STEP_2: u32 = 0x14;
    const STEP_3: u32 = 0x20;
    const ARGUMENT: u32 = 0x200;
    const TEXT_ATTRIBUTE: u32 = 0x010e_cd48;
    const TEXT_NOT_FOUND_IN: u32 = 0x010e_ccfc;
    const TEXT_GROUP: u32 = 0x010e_cd0c;
    const ERROR_HANDLER: u32 = 0x0126_8360;
    const SLOT: u32 = 0xc;
    const RECORD: u32 = 0xabba_ab81;
    const SOURCE_FILE: u32 = 0x010e_ccc8;
    const ARGUMENT_2: u32 = 0xa2;
    let this = this.addr();
    let found = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00e5_c650,
        crate::dispatch::forward::forward_find_attribute_object(
            e,
            crate::word_as(this),
            crate::word_as(name)
        )
    );
    if found != 0 {
        let value = e.mem.u32(found.wrapping_add(STEP));
        let vector = super::sdk::load4(e, value);
        super::sdk::store4(e, out, vector);
        return 0;
    }
    if report != 0 {
        e.with_stack(FRAME_BYTES, |e, frame| {
            let stream = frame.addr().wrapping_add(STEP_2);
            let buffer = frame.addr().wrapping_add(STEP_3);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_1600,
                crate::havok::methods::hk_err_stream_construct(
                    e,
                    crate::word_as(stream),
                    crate::word_as(buffer),
                    crate::word_as(ARGUMENT)
                )
            );
            let next = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_01c0,
                crate::havok::operations::hkostream_query_offset(
                    e,
                    crate::word_as(stream),
                    crate::word_as(TEXT_ATTRIBUTE)
                )
            )
            .addr();
            let next = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_01c0,
                crate::havok::operations::hkostream_query_offset(
                    e,
                    crate::word_as(next),
                    crate::word_as(name)
                )
            )
            .addr();
            let next = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_01c0,
                crate::havok::operations::hkostream_query_offset(
                    e,
                    crate::word_as(next),
                    crate::word_as(TEXT_NOT_FOUND_IN)
                )
            )
            .addr();
            let next = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_05a0,
                crate::havok::methods::hk_ostream_shl_ov6(
                    e,
                    crate::word_as(next),
                    crate::word_as(this)
                )
            )
            .addr();
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_01c0,
                crate::havok::operations::hkostream_query_offset(
                    e,
                    crate::word_as(next),
                    crate::word_as(TEXT_GROUP)
                )
            );
            let handler = e.mem.u32(ERROR_HANDLER);
            e.vcall(
                handler,
                SLOT,
                &args![1u32, RECORD, buffer, SOURCE_FILE, ARGUMENT_2],
            );
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_00e0,
                crate::havok::methods::hk_ostream_destruct(e, crate::word_as(stream))
            );
        });
    }
    1
}

// Typed from 00e5cdb0
pub fn hk_array_base_hkx_attribute_splice_into(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: i32,
    delete_count: i32,
    source: u32,
    insert_count: i32,
) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const ARGUMENT: u32 = 8;
    const STRIDE: u32 = 8;
    const STEP: u32 = 4;
    const STEP_2: u32 = 8;
    let array = this.addr();
    let size = e.mem.i32(array + FIELD_4);
    let tail = size.wrapping_sub(index).wrapping_sub(delete_count);
    let new_size = size.wrapping_sub(delete_count).wrapping_add(insert_count);
    let capacity = i32::from_ne_bytes((e.mem.u32(array + FIELD_8) & MASK).to_ne_bytes());
    if capacity < new_size {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if new_size < doubled {
            doubled
        } else {
            new_size
        };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(wanted),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let first = e
        .mem
        .u32(array)
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE));
    let mut entry = first.wrapping_add(STEP);
    let mut left = delete_count;
    while left > 0 {
        let value = e.mem.u32(entry);
        if value != 0 {
            e.call(0x00c9_05b0, &args![value]);
        }
        e.mem.set_u32(entry, 0);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c00,
            crate::havok::operations::hk_string_ptr_dtor(
                e,
                crate::word_as(entry.wrapping_sub(STEP))
            )
        );
        entry = entry.wrapping_add(STEP_2);
        left -= 1;
    }
    let data = e.mem.u32(array);
    let destination = data.wrapping_add(
        (u32::from_ne_bytes(index.wrapping_add(insert_count).to_ne_bytes())).wrapping_mul(STRIDE),
    );
    let from = data.wrapping_add(
        (u32::from_ne_bytes(index.wrapping_add(delete_count).to_ne_bytes())).wrapping_mul(STRIDE),
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_cc70,
        crate::havok::collision_agents::hk_mem_util_mem_move(
            e,
            crate::word_as(destination),
            crate::word_as(from),
            crate::word_as((u32::from_ne_bytes(tail.to_ne_bytes())).wrapping_mul(STRIDE))
        )
    );
    let mut at = e
        .mem
        .u32(array)
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE));
    let mut from_entry = source;
    let mut left = insert_count;
    while left > 0 {
        if at != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_0bd0,
                crate::havok::operations::hk_string_ptr_hk_string_ptr_ov3(
                    e,
                    crate::word_as(at),
                    crate::word_as(from_entry)
                )
            );
            let value = e.mem.u32(from_entry + FIELD_4);
            if value != 0 {
                e.call(0x00c9_0510, &args![value]);
            }
            let value = e.mem.u32(from_entry + FIELD_4);
            e.mem.set_u32(at + FIELD_4, value);
        }
        at = at.wrapping_add(STEP_2);
        from_entry = from_entry.wrapping_add(STEP_2);
        left -= 1;
    }
    e.mem
        .set_u32(array + FIELD_4, u32::from_ne_bytes(new_size.to_ne_bytes()));
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00d4_d9d0, hkp_dashpot_action_clone(Ptr, u32, u32) -> u32),
        entry!(0x00d4_dbe0, hkp_angular_dashpot_action_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00d4_dc30, hkp_angular_dashpot_action_clone(Ptr, u32, u32) -> Ptr),
        entry!(0x00d4_edc0, hkp_wheel_constraint_data_constructor(Ptr) -> Ptr),
        entry!(0x00d4_fe80, prismatic_constructor(Ptr) -> Ptr),
        entry!(
            0x00d5_03c0,
            hkpgenericconstraintdata_update_linear_bilateral(Ptr, Ptr, Ptr, Ptr, Ptr, u32)
        ),
        entry!(0x00d5_0520, get_constraint_info(Ptr, Ptr)),
        entry!(
            0x00d5_0e10,
            hkpgenericconstraintdata_update_angular_bilateral(Ptr, Ptr, Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d5_41b0,
            hkp_ball_and_socket_constraint_data_set_in_body_space(Ptr, Ptr, Ptr)
        ),
        entry!(0x00d5_7830, hkp_cylinder_shape_get_centre_impl(Ptr, Ptr)),
        entry!(0x00d5_7870, hkp_cylinder_shape_get_first_vertex(Ptr, Ptr)),
        entry!(
            0x00d5_8d20,
            hkp_convex_vertices_shape_get_centre_impl(Ptr, Ptr)
        ),
        entry!(
            0x00d5_d770,
            hkpconvextransformshape_initialize_count(Ptr, u32)
        ),
        entry!(0x00d5_d7a0, hkp_convex_transform_shape_constructor(Ptr, Ptr, Ptr, u32) -> Ptr),
        entry!(0x00d5_e100, initialize_shift(Ptr, Ptr, i32, Ptr)),
        entry!(0x00d6_3ff0, hkpswepttransformdisplayviewer_get_offset(Ptr, u32) -> i32),
        entry!(
            0x00d6_b4b0,
            hka_key_frame_hierarchy_utility_initialize(Ptr, Ptr)
        ),
        entry!(0x00d7_1f90, hkpbuildjacobianfromatoms_initialize_offset(Ptr, Ptr) -> Ptr),
        entry!(0x00d7_69c0, hkgpconvexhull_update_offset(Ptr, Ptr) -> f32),
        entry!(0x00d7_7320, hkgpconvexhull_update(Ptr, Ptr, i32, Ptr, Ptr) -> i32),
        entry!(0x00d8_6b40, hk_class_member_get_array_member_size(Ptr) -> i32),
        entry!(0x00d8_8340, sub_solve(Ptr, u32)),
        entry!(0x00d9_21d0, hkpsolver_get_byte_table(u32) -> u8),
        entry!(0x00d9_7710, hkkdtree_initialize_offset(Ptr, u32)),
        entry!(0x00d9_a4e0, initialize_offset_2(Ptr, u32) -> Ptr),
        entry!(0x00d9_be50, hkaabbtree_update_offset(Ptr, u32, Ptr)),
        entry!(0x00d9_d110, hkaabbtree_update_offset_2(Ptr, Ptr, u32) -> u32),
        entry!(0x00db_53f0, hkpcontinuousgsk_update_memory_router(Ptr, Ptr)),
        entry!(
            0x00db_a270,
            hkversionpatchmanager_update_array_reserve(Ptr, u32, i32, i32, u32, i32)
        ),
        entry!(0x00db_b970, hk_data_class_native_is_super_class(Ptr, Ptr, u32) -> Ptr),
        entry!(
            0x00dd_5210,
            hkp_mopp_shape_mediator_get_primitives(Ptr, Ptr)
        ),
        entry!(
            0x00dd_55f0,
            hkp_mopp_cached_shape_mediator_get_primitives(Ptr, Ptr)
        ),
        entry!(0x00dd_71c0, hk_free_list_free_blocks(Ptr, u32) -> u32),
        entry!(0x00dd_72a0, hkfreelist_get_offset(Ptr, u32) -> u32),
        entry!(0x00dd_7380, hkfreelist_initialize_offset(Ptr, u32)),
        entry!(0x00dd_7c40, update_offset(u32, u32, i32, u32) -> u32),
        entry!(0x00dd_8310, hklargeblockallocator_get_offset(Ptr, u32) -> u32),
        entry!(0x00dd_8350, hklargeblockallocator_query_in_order(Ptr) -> u32),
        entry!(0x00dd_8c20, hklargeblockallocator_get_offset_2(Ptr) -> u32),
        entry!(
            0x00de_0f90,
            hkp_shape_display_builder_build_display_geometries(Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00de_4950,
            initialize_step(Ptr, f32, f32, f32, u32, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00de_4ee0,
            hkdisplayplane_initialize_offset(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00de_5370, initialize_step_2(Ptr, f32, f32, u32, Ptr, Ptr)),
        entry!(0x00de_8c50, hk_matrix4_update(Ptr, Ptr, f32) -> u32),
        entry!(0x00de_8e50, update(Ptr, Ptr)),
        entry!(0x00de_90f0, initialize_count(Ptr, Ptr)),
        entry!(0x00de_e750, point_to_path_construct(Ptr) -> Ptr),
        entry!(
            0x00df_6580,
            hk_simple_localframe_set_local_transform(Ptr, Ptr)
        ),
        entry!(
            0x00df_65b0,
            hk_simple_localframe_get_local_position(Ptr, Ptr)
        ),
        entry!(0x00df_6770, hklocalframe_initialize_frame_bytes(Ptr, Ptr)),
        entry!(
            0x00df_67a0,
            hk_simple_localframe_get_local_transform(Ptr, Ptr)
        ),
        entry!(0x00df_89b0, hkpcpuworldraycastjob_install_table(u32, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00df_9c90, update_subtract_wrapper(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00df_d840, hkx_attribute_group_destructor(Ptr)),
        entry!(0x00e0_55f0, hkp_packfile_data_get_contents_pointer(Ptr, u32, u32) -> u32),
        entry!(
            0x00e0_5ef0,
            hkpsavecontactpointsendianutil_initialize_offset(Ptr)
        ),
        entry!(0x00e0_6b20, hkpmoppdefaultassembler_initialize_offset(Ptr)),
        entry!(
            0x00e0_7d60,
            hkpmoppdefaultassembler_initialize_count(Ptr, Ptr)
        ),
        entry!(
            0x00e0_f710,
            hkmonitorstreamanalyzer_update_argument(Ptr, u32, u32)
        ),
        entry!(0x00e1_1630, hkgpmesh_initialize_triangle_vertex_0(Ptr, Ptr)),
        entry!(0x00e1_1910, hkgpmesh_test_triangle_vertex_0(Ptr, Ptr) -> bool),
        entry!(0x00e1_1960, hkgpmesh_get_mesh_triangle_head(Ptr) -> i32),
        entry!(0x00e1_1a60, mesh_update_plane_equations(Ptr)),
        entry!(0x00e1_1a90, mesh_apply_transform(Ptr, Ptr)),
        entry!(0x00e1_1b00, mesh_apply_scale(Ptr, Ptr)),
        entry!(0x00e1_1b40, hkgpmesh_update(Ptr, Ptr)),
        entry!(0x00e1_1ca0, hkgpmesh_update_2(Ptr, Ptr)),
        entry!(0x00e1_1da0, hkgpmesh_initialize_mesh_vertex_head(Ptr, u32)),
        entry!(0x00e1_21c0, hkgpmesh_install_table_and_call(Ptr, Ptr, Ptr, u32) -> f32),
        entry!(
            0x00e1_2230,
            hkgpmesh_initialize_mesh_triangle_head(Ptr, u32, u32)
        ),
        entry!(0x00e1_2260, mesh_check_triangle_overlap(Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00e1_2640, mesh_fetch_positions(Ptr, Ptr) -> i32),
        entry!(0x00e1_3660, hkgpmesh_update_frame_bytes(Ptr, u32, Ptr, u32) -> f32),
        entry!(0x00e1_36c0, mesh_get_volume(Ptr) -> f32),
        entry!(0x00e1_4fe0, hkgpmesh_update_mesh_triangle_head(Ptr, u32)),
        entry!(
            0x00e1_5020,
            mesh_remove_part_from_classification(Ptr, u32, Ptr, Ptr, u8)
        ),
        entry!(0x00e1_57f0, mesh_reset(Ptr)),
        entry!(0x00e2_1fc0, hkgp_mesh_triangle_shape_get_bounding_box(Ptr, Ptr) -> Ptr),
        entry!(0x00e2_2270, hkgp_mesh_internals_triangle_overlap_add_leaf(Ptr, Ptr) -> f32),
        entry!(0x00e2_2480, shape_bridge_convert_vertex_ids_to_vertices(Ptr, u32, u32, u32) -> u32),
        entry!(0x00e2_2640, hkgpmesh_update_argument(Ptr, u32, u32, i32)),
        entry!(
            0x00e2_2970,
            hk_array_raw_triangle_append(Ptr, u32, u32, i32)
        ),
        entry!(0x00e2_29f0, hkgpmesh_update_argument_2(Ptr, u32, u32, i32)),
        entry!(0x00e2_3a60, hkgpmesh_initialize(Ptr, Ptr) -> Ptr),
        entry!(0x00e2_3bb0, hkgpmesh_test_in_order(Ptr) -> bool),
        entry!(
            0x00e2_7c90,
            hkgpmesh_update_frame_bytes_2(Ptr, Ptr, u32, u32, u32)
        ),
        entry!(0x00e3_1010, update_alignment_table(u8, i32, u32, Ptr)),
        entry!(0x00e3_2cf0, per_track_compression_params_destructor(Ptr)),
        entry!(
            0x00e3_4490,
            hka_spline_compressed_animation_sample_individual_float_tracks(Ptr, f32, u32, u32, u32)
        ),
        entry!(0x00e3_45a0, hka_spline_compressed_animation_destructor(Ptr)),
        entry!(0x00e3_6900, center_wheel_contact_point(Ptr, u32, u32, Ptr)),
        entry!(0x00e3_70b0, hkpvehicleinstance_construct(Ptr)),
        entry!(
            0x00e3_7160,
            hkp_vehicle_instance_handle_fixed_ground_accum(Ptr, u32, u32)
        ),
        entry!(
            0x00e3_afb0,
            hkpstiffspringchaindata_update_memory_router(Ptr, Ptr, Ptr, f32)
        ),
        entry!(
            0x00e3_b850,
            hkppoweredchaindata_update_array_reserve_more(Ptr, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x00e3_c9e0, initialize_step_3(Ptr, u32)),
        entry!(
            0x00e4_1eb0,
            hkp_vehicle_ray_cast_wheel_collide_cast_single_wheel(Ptr, u32, u32)
        ),
        entry!(0x00e4_6f90, hkp_ball_gun_construct(Ptr, u32) -> Ptr),
        entry!(0x00e4_8030, hkplinearparametriccurve_construct(Ptr) -> Ptr),
        entry!(0x00e4_87a0, hk_array_construct(Ptr, u32, u32) -> u32),
        entry!(0x00e5_ca80, hk_ostream_update_find_attribute(Ptr, u32, u8, u32) -> u32),
        entry!(
            0x00e5_cdb0,
            hk_array_base_hkx_attribute_splice_into(Ptr, u32, i32, i32, u32, i32)
        ),
    ]
}
