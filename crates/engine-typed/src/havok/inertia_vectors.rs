use super::components::{
    component_allocator, component_copy_float, component_new_constraint_data,
    component_new_limits_data, component_release_semaphore,
};
use super::wheel_constraint::bump as component_count_up;
use engine_core::x87::x87_step;
use engine_core::{args, entry, AbiFn, Engine, Ptr};

pub(super) fn component_havok_allocator(e: &mut Engine) -> u32 {
    const FIELD_10: u32 = 0x10;
    let holder = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.u32(holder + FIELD_10)
}

pub(super) fn component_release_ni_object(e: &mut Engine, object: u32) {
    const STEP: u32 = 4;
    const SLOT: u32 = 4;
    let count = e.call(0x00fd_f1c4, &args![object.wrapping_add(STEP)]).i32();
    if count == 0 {
        e.vcall(object, SLOT, &args![]);
    }
}

fn component_store_smallest_half_extent(e: &mut Engine, shape: u32) {
    const HALF_EXTENTS: u32 = 0x20;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let x = e.mem.f32(shape + HALF_EXTENTS);
    let y = e.mem.f32((shape + HALF_EXTENTS) + FIELD_4);
    let z = e.mem.f32((shape + HALF_EXTENTS) + FIELD_8);
    let first = engine_core::x87::x87_quiet(if y > x { x } else { y });
    let smallest = if z < first { z } else { first };
    e.mem.set_u32(
        (shape + HALF_EXTENTS) + FIELD_C,
        engine_core::x87::x87_quiet_bits(smallest.to_bits()),
    );
}

fn component_allocate_sized_2(e: &mut Engine, size: u32) -> u32 {
    const ARGUMENT: u32 = 0x10;
    const SLOT: u32 = 4;
    const FIELD_4: u32 = 4;
    let allocator = super::simulation_operations::component_router_field(e, ARGUMENT);
    let block = e.vcall(allocator, SLOT, &args![size]).u32();
    e.mem.set_u16(
        block + FIELD_4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}

fn component_free_array_buffer(
    e: &mut Engine,
    allocator: u32,
    data: u32,
    capacity: u32,
    element_size: u32,
) {
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const SLOT: u32 = 0x10;
    if i32::from_ne_bytes(capacity.to_ne_bytes()) >= 0 {
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(element_size);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
}

fn component_free_word_array(e: &mut Engine, allocator: u32, storage: u32, capacity_word: i32) {
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 4;
    const SLOT: u32 = 0x10;
    if capacity_word >= 0 {
        let size = ((u32::from_ne_bytes(capacity_word.to_ne_bytes())) & MASK).wrapping_mul(STRIDE);
        e.vcall(allocator, SLOT, &args![storage, size]);
    }
}

fn component_derives_from(e: &mut Engine, of: u32, out: u32, class: u32) -> bool {
    let answer = e
        .call(0x00d4_6d80, &engine_core::args![of, out, class])
        .u32();
    e.mem.u8(answer) != 0
}

fn component_push_back_pointer(e: &mut Engine, array: u32, object: u32) {
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 4;
    const STRIDE: u32 = 4;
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
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(STRIDE)), object);
    e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
}

fn component_enter_scope(e: &mut Engine) -> u32 {
    const SCOPE_WORD: u32 = 0x2b4;
    const VALUE: u32 = 0x10;
    let word = e.tls() + SCOPE_WORD;
    let old = e.mem.u32(word);
    e.mem.set_u32(word, VALUE);
    old
}

fn component_leave_scope(e: &mut Engine, old: u32) {
    const SCOPE_WORD: u32 = 0x2b4;
    let word = e.tls() + SCOPE_WORD;
    e.mem.set_u32(word, old);
}

fn component_parent_word(e: &mut Engine, skeleton: u32, index: i32) -> u16 {
    const SKELETON_PARENTS: u32 = 0xc;
    const STRIDE: u32 = 2;
    let parents = e.mem.u32(skeleton + SKELETON_PARENTS);
    e.mem
        .u16(parents.wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE)))
}

fn component_store_identity_transform(e: &mut Engine, at: u32) {
    const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
    const FIELD_10: u32 = 0x10;
    const FLOAT_ONE: u32 = 0x0101_2068;
    const FIELD_20: u32 = 0x20;
    super::sdk::store4(e, at, ([0u32; 4]).map(f32::from_bits));
    let rotation = super::sdk::load4(e, IDENTITY_QUATERNION).map(f32::to_bits);
    super::sdk::store4(e, at + FIELD_10, rotation.map(f32::from_bits));
    let one = e.mem.u32(FLOAT_ONE);
    super::sdk::store4(e, at + FIELD_20, ([one; 4]).map(f32::from_bits));
}

fn component_zero_vector(e: &mut Engine, addr: u32) {
    super::sdk::store4(e, addr, [0.0f32; 4]);
}

fn component_subtract_record(e: &mut Engine, outer: u32, hollow: u32, out: u32) {
    const CENTRE: u32 = 0x10;
    const INERTIA: u32 = 0x20;
    const MASS: u32 = 4;
    const VOLUME: u32 = 0;
    component_zero_vector(e, out + CENTRE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_cd00,
        crate::havok::character_controller::fn_00c6cd00(
            e,
            crate::word_as(out + INERTIA),
            crate::word_as(outer + INERTIA)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_5180,
        crate::havok::matrix_and_memory_ops::hkmatrix3_state::hk_matrix3_sub(
            e,
            crate::word_as(out + INERTIA),
            crate::word_as(hollow + INERTIA)
        )
    );
    {
        let addr = out + MASS;
        let value = (x87_step({
            let addr = outer + MASS;
            f64::from(e.mem.f32(addr))
        }) - {
            let addr = hollow + MASS;
            f64::from(e.mem.f32(addr))
        })
        .value();
        e.mem.set_f32(addr, crate::native::to_float(value))
    };
    {
        let addr = out + VOLUME;
        let value = (x87_step({
            let addr = outer + VOLUME;
            f64::from(e.mem.f32(addr))
        }) - {
            let addr = hollow + VOLUME;
            f64::from(e.mem.f32(addr))
        })
        .value();
        e.mem.set_f32(addr, crate::native::to_float(value))
    };
}

fn component_sub_dispatcher(e: &mut Engine, this: u32, pair: u32) -> u32 {
    const FIELD_4: u32 = 4;
    const STRIDE: i32 = 8;
    const STRIDE_2: u32 = 4;
    let first = e.mem.u32(pair);
    let second = e.mem.u32(pair + FIELD_4);
    let first_type = i32::from(e.mem.i8(first + FIELD_4));
    let second_type = i32::from(e.mem.i8(second + FIELD_4));
    let index = u32::from_ne_bytes(
        second_type
            .wrapping_add(first_type.wrapping_mul(STRIDE))
            .to_ne_bytes(),
    );
    e.mem.u32(this.wrapping_add(index.wrapping_mul(STRIDE_2)))
}

fn component_ring_of(data: u32, index: u32) -> u32 {
    const RING_BYTES: u32 = 0x14;
    const RINGS_OFFSET: u32 = 0x2c;
    data.wrapping_add(index.wrapping_mul(RING_BYTES))
        .wrapping_add(RINGS_OFFSET)
}

// Typed from 00c68e90
pub fn bhkworld_invoke_offset(e: &mut Engine, object: Ptr, request: Ptr) {
    const FIELD_8: u32 = 8;
    const STRIDE: u32 = 4;
    const STEP: u32 = 0x011a_fe88;
    let kind = e.mem.u32(request.addr() + FIELD_8);
    let callback = e.mem.u32(kind.wrapping_mul(STRIDE).wrapping_add(STEP));
    if callback != 0 {
        e.inline_helper()
            .call(0x00c6_8900, &args![object, request, callback]);
    }
}

// Typed from 00c74910
pub fn bhkragdollcontroller_initialize_slot(e: &mut Engine, this: Ptr, key: u32, value: u32) {
    const SLOT: u32 = 4;
    const FIELD_8: u32 = 8;
    const STRIDE: u32 = 4;
    const FIELD_4: u32 = 4;
    const SLOT_2: u32 = 8;
    const SLOT_3: u32 = 0x14;
    const SLOT_4: u32 = 0xc;
    const FIELD_C: u32 = 0xc;
    let map = this.addr();
    let index = e.vcall(map, SLOT, &args![key]).u32();
    let table = e.mem.u32(map + FIELD_8);
    let mut node = e.mem.u32(table.wrapping_add(index.wrapping_mul(STRIDE)));
    while node != 0 {
        let node_key = e.mem.u32(node + FIELD_4);
        if e.vcall(map, SLOT_2, &args![key, node_key]).bool() {
            e.mem.set_u16(
                node + FIELD_8,
                u16::from_le_bytes([value.to_le_bytes()[0], value.to_le_bytes()[1]]),
            );
            return;
        }
        node = e.mem.u32(node);
    }
    let fresh = e.vcall(map, SLOT_3, &args![]).u32();
    e.vcall(map, SLOT_4, &args![fresh, key, value]);
    let table = e.mem.u32(map + FIELD_8);
    let head = e.mem.u32(table.wrapping_add(index.wrapping_mul(STRIDE)));
    e.mem.set_u32(fresh, head);
    let table = e.mem.u32(map + FIELD_8);
    e.mem
        .set_u32(table.wrapping_add(index.wrapping_mul(STRIDE)), fresh);
    let count = e.mem.u32(map + FIELD_C);
    e.mem.set_u32(map + FIELD_C, count.wrapping_add(1));
}

// Typed from 00c74990
pub fn get_at_get_slot(e: &mut Engine, this: Ptr, key: u32, value: Ptr) -> bool {
    const SLOT: u32 = 4;
    const M_PPK_HASH_TABLE: u32 = 8;
    const STRIDE: u32 = 4;
    const STEP: u32 = 4;
    const SLOT_2: u32 = 8;
    const STEP_2: u32 = 8;
    let bucket = e.vcall(this.addr(), SLOT, &args![key]).u32();
    let table = e.mem.u32(this.byte_add(M_PPK_HASH_TABLE).addr());
    let mut item = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(STRIDE)));
    while item != 0 {
        let item_key = e.mem.u32(item.wrapping_add(STEP));
        if e.vcall(this.addr(), SLOT_2, &args![key, item_key]).bool() {
            let found = e.mem.u16(item.wrapping_add(STEP_2));
            e.mem.set_u16(value.addr(), found);
            return true;
        }
        item = e.mem.u32(item);
    }
    false
}

// Typed from 00c7a790
pub fn bhkragdollcontroller_update_resize(e: &mut Engine, this: Ptr, source: Ptr) {
    const FIELD_40: u32 = 0x40;
    const FIELD_48: u32 = 0x48;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const SLOT_2: u32 = 4;
    const SHIFT: u32 = 2;
    const FIELD_44: u32 = 0x44;
    const STRIDE: u32 = 2;
    const LIMIT: u32 = 4;
    const LIMIT_2: u32 = 0x34;
    const STRIDE_2: u32 = 4;
    const FIELD_38: u32 = 0x38;
    const FIELD_3C: u32 = 0x3c;
    let destination = this.addr();
    let from = source.addr();
    let array = destination + FIELD_40;
    let wanted = e.mem.u32(from + FIELD_48);
    if wanted == 0 {
        let data = e.mem.u32(array + FIELD_4);
        if data != 0 {
            e.vcall(array, SLOT, &args![data]);
            e.mem.set_u32(array + FIELD_4, 0);
            e.mem.set_u32(array + FIELD_C, 0);
            e.mem.set_u32(array + FIELD_8, 0);
        }
    } else {
        let capacity = e.mem.u32(array + FIELD_C);
        if wanted > capacity {
            if capacity == 0 {
                let block = e.vcall(array, SLOT_2, &args![wanted]).u32();
                e.mem.set_u32(array + FIELD_4, block);
            } else {
                let used = e.mem.u32(array + FIELD_8);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x005e_f6a0,
                    crate::forms::run_005e::resize_short_array(
                        e,
                        crate::word_as(array),
                        crate::word_as(wanted),
                        crate::word_as(used)
                    )
                );
            }
            e.mem.set_u32(array + FIELD_C, wanted);
            e.mem.set_u32(array + FIELD_8, wanted);
        } else {
            if wanted >= e.mem.u32(array + FIELD_8) {
                e.mem.set_u32(array + FIELD_8, wanted);
            } else {
                e.mem.set_u32(array + FIELD_8, wanted);
                if wanted <= (capacity >> SHIFT) {
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x005e_f6a0,
                        crate::forms::run_005e::resize_short_array(
                            e,
                            crate::word_as(array),
                            crate::word_as(wanted),
                            crate::word_as(wanted)
                        )
                    );
                    e.mem.set_u32(array + FIELD_C, wanted);
                }
            }
        }
    }
    let size = e.mem.u32(from + FIELD_48);
    for index in 0..size {
        let values = e.mem.u32(from + FIELD_44);
        let value = e.mem.u16(values.wrapping_add(index.wrapping_mul(STRIDE)));
        let target = e.mem.u32(destination + FIELD_44);
        e.mem
            .set_u16(target.wrapping_add(index.wrapping_mul(STRIDE)), value);
    }
    let byte = e.mem.u8(from);
    e.mem.set_u8(destination, byte);
    for offset in (LIMIT..=LIMIT_2).step_by(STRIDE_2 as usize) {
        super::entity_simulation::component_copy_quiet(e, from + offset, destination + offset);
    }
    for offset in [FIELD_38, FIELD_3C] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(destination + offset, word);
    }
}

// Typed from 00c80b20
pub fn bhkutilfunctions_update_copy_elements(e: &mut Engine, this: Ptr, index: u32, element: Ptr) {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const LIMIT: u32 = 0x400;
    const STEP: u32 = 0x400;
    const SLOT: u32 = 4;
    const STEP_2: u32 = 8;
    const SLOT_2: u32 = 8;
    let me = this.addr();
    let source = element.addr();
    let count = e.mem.u32(me + FIELD_8);
    if index == count {
        let at = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_fc60,
            crate::havok::operations::bhkutilfunctions_update(e, crate::word_as(this))
        );
        let data = e.mem.u32(me + FIELD_4);
        let low = e.mem.u32(source);
        let high = e.mem.u32(source + FIELD_4);
        e.mem
            .set_u32(data.wrapping_add(at.wrapping_mul(STRIDE)), low);
        e.mem
            .set_u32(data.wrapping_add(at.wrapping_mul(STRIDE)) + FIELD_4, high);
        return;
    }
    let capacity = e.mem.u32(me + FIELD_C);
    let offset = index.wrapping_mul(STRIDE);
    if count == capacity {
        let bigger = if capacity > LIMIT {
            capacity.wrapping_add(STEP)
        } else {
            capacity.wrapping_add(capacity)
        };
        let block = e.vcall(me, SLOT, &args![bigger]).u32();
        let data = e.mem.u32(me + FIELD_4);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00c7_f900,
            crate::dispatch::unplaced_b_g4_b::fn_00c7f900(e, block, data, index)
        );
        let count = e.mem.u32(me + FIELD_8);
        let data = e.mem.u32(me + FIELD_4);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00c7_f900,
            crate::dispatch::unplaced_b_g4_b::fn_00c7f900(
                e,
                offset.wrapping_add(block).wrapping_add(STEP_2),
                data.wrapping_add(offset),
                count.wrapping_sub(index),
            )
        );
        let old = e.mem.u32(me + FIELD_4);
        e.vcall(me, SLOT_2, &args![old]);
        e.mem.set_u32(me + FIELD_4, block);
        e.mem.set_u32(me + FIELD_C, bigger);
    } else {
        let data = e.mem.u32(me + FIELD_4).wrapping_add(offset);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00c7_f900,
            crate::dispatch::unplaced_b_g4_b::fn_00c7f900(
                e,
                data.wrapping_add(STEP_2),
                data,
                count.wrapping_sub(index),
            )
        );
    }
    let used = e.mem.u32(me + FIELD_8);
    e.mem.set_u32(me + FIELD_8, used.wrapping_add(1));
    let data = e.mem.u32(me + FIELD_4);
    let low = e.mem.u32(source);
    let high = e.mem.u32(source + FIELD_4);
    e.mem.set_u32(data.wrapping_add(offset), low);
    e.mem.set_u32(data.wrapping_add(offset) + FIELD_4, high);
}

// Typed from 00c84cd0
pub fn bhkshape_initialize_entry_table(e: &mut Engine, index: u32, out: Ptr) {
    const ENTRY_TABLE: u32 = 0x011b_09d8;
    const STRIDE: u32 = 3;
    const STRIDE_2: u32 = 4;
    const COUNT: u32 = 3;
    const VALUE: u32 = 4;
    let entry = ENTRY_TABLE.wrapping_add(index.wrapping_mul(STRIDE).wrapping_mul(STRIDE_2));
    for word in 0..COUNT {
        let value = e.mem.u32(entry.wrapping_add(VALUE * word));
        e.mem.set_u32(out.addr() + VALUE * word, value);
    }
}

// Typed from 00c84f50
pub fn bhkshape_get_slot(e: &mut Engine, this: u32, selector: u32, mask: u32) -> u32 {
    const SLOT: u32 = 0xcc;
    const FIELD_10: u32 = 0x10;
    const MASK: u32 = 0xffff_ff00;
    let mut object = this;
    if selector != u32::MAX {
        loop {
            let next = e.vcall(object, SLOT, &args![]).u32();
            if (next == 0) || (next == object) {
                break;
            }
            object = next;
        }
    }
    let masked_non_zero = u32::from((e.mem.u32(object + FIELD_10) & mask) != 0);
    (mask & MASK) | u32::from(masked_non_zero == mask)
}

// Typed from 00c86d20
pub fn bhk_mouse_spring_action_copy_cinfo(e: &mut Engine, this: Ptr, info: u32) {
    const FIELD_8: u32 = 8;
    const FROM: u32 = 0x40;
    const TO: u32 = 0x30;
    const FROM_2: u32 = 0x44;
    const TO_2: u32 = 0x34;
    const FROM_3: u32 = 0x4c;
    const TO_3: u32 = 0x3c;
    const FIELD_10: u32 = 0x10;
    const FIELD_20: u32 = 0x20;
    const FIELD_30: u32 = 0x30;
    const FIELD_48: u32 = 0x48;
    const FIELD_38: u32 = 0x38;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const FIELD_2C: u32 = 0x2c;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_67d0,
        crate::havok::unary_action::fill_cinfo(e, crate::word_as(this), crate::word_as(info))
    );
    let havok = if this.addr() != 0 {
        e.mem.u32(this.addr() + FIELD_8)
    } else {
        0
    };
    for (from, to) in [(FROM, TO), (FROM_2, TO_2), (FROM_3, TO_3)] {
        let bits = if havok != 0 {
            engine_core::x87::x87_quiet_bits(e.mem.u32(havok + from))
        } else {
            0u32
        };
        e.mem.set_u32(info + to, bits);
    }
    if havok != 0 {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_4db0,
            crate::scene::unplaced_a_004::load_four_lane_floats(
                e,
                crate::word_as(info + FIELD_10),
                crate::word_as(havok + FIELD_20)
            )
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_4db0,
            crate::scene::unplaced_a_004::load_four_lane_floats(
                e,
                crate::word_as(info + FIELD_20),
                crate::word_as(havok + FIELD_30)
            )
        );
        let bits = engine_core::x87::x87_quiet_bits(e.mem.u32(havok + FIELD_48));
        e.mem.set_u32(info + FIELD_38, bits);
    } else {
        for offset in [
            FIELD_10, FIELD_14, FIELD_18, FIELD_1C, FIELD_20, FIELD_24, FIELD_28, FIELD_2C,
            FIELD_38,
        ] {
            e.mem.set_u32(info + offset, 0);
        }
    }
}

// Typed from 00c88450
pub fn weapon_object_update_world_data(e: &mut Engine, this: u32, update: u32) {
    const FIELD_8: u32 = 8;
    const FIELD_58: u32 = 0x58;
    const TRANSLATION_SOURCE: u32 = 0x011f_426c;
    const FIELD_34: u32 = 0x34;
    const ROTATION_SOURCE: u32 = 0x011a_9448;
    const WORD_COUNT: u32 = 9;
    const WORD_COUNT_2: u32 = 3;
    let node = e.mem.u32(this + FIELD_8);
    if node != 0 {
        let differs = e
            .call(0x0043_9090, &args![node + FIELD_58, TRANSLATION_SOURCE])
            .bool();
        if differs
            || (!e
                .call(0x004d_9ae0, &args![node + FIELD_34, ROTATION_SOURCE])
                .bool())
        {
            crate::forms::fallout_shared::copy_words(
                e,
                node + FIELD_34,
                ROTATION_SOURCE,
                WORD_COUNT,
            );
            crate::forms::fallout_shared::copy_words(
                e,
                node + FIELD_58,
                TRANSLATION_SOURCE,
                WORD_COUNT_2,
            );
        }
    }
    engine_core::typed_call!(
        crate::collision::FAMILY,
        0x00c8_17d0,
        crate::collision::blend::update_world_data(e, crate::word_as(this), crate::word_as(update))
    );
}

// Typed from 00c88520
pub fn weapon_object_update_rigid_body_transforms(e: &mut Engine, node: u32, root: u32) {
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const FIELD_1C: u32 = 0x1c;
    const RTTI_UPDATE_TARGET: u32 = 0x0120_43f8;
    const FIELD_18: u32 = 0x18;
    const FRAME_BYTES: u32 = 0x130;
    const FIELD_D4: u32 = 0xd4;
    const FIELD_80: u32 = 0x80;
    const FIELD_4C: u32 = 0x4c;
    const FIELD_C4: u32 = 0xc4;
    const FIELD_B4: u32 = 0xb4;
    const SLOT: u32 = 0xf4;
    const FIELD_98: u32 = 0x98;
    const FIELD_48: u32 = 0x48;
    const FIELD_24: u32 = 0x24;
    const SOURCE: u32 = 2;
    const LANE: u32 = 2;
    const SOURCE_2: u32 = 3;
    const LANE_2: u32 = 3;
    const VALUE: u32 = 4;
    const LOCK_OBJECT: u32 = 0x0126_7b80;
    const SLOT_2: u32 = 0xe8;
    const LOCK_COUNT: u32 = 0x0126_7b84;
    let mut collision = 0u32;
    let mut target = 0u32;
    if node != 0 {
        collision = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_02d0,
            crate::havok::world_queries::bhk_util_functions_find_next_collision_object(
                e,
                crate::word_as(node)
            )
        ))
        .u32();
        if collision != 0 {
            target = e.mem.u32(collision + FIELD_8);
        }
    }
    let body = if collision != 0 {
        e.mem.u32(collision + FIELD_10)
    } else {
        0u32
    };
    let field = if root != 0 {
        e.mem.u32(root + FIELD_1C)
    } else {
        0u32
    };
    let cast = if field != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3290,
            crate::dispatch::scene::cast(
                e,
                crate::word_as(field),
                crate::word_as(RTTI_UPDATE_TARGET)
            )
        )
        .addr()
    } else {
        0u32
    };
    let source_body = if cast != 0 {
        e.mem.u32(cast + FIELD_10)
    } else {
        0u32
    };
    if ((((body == 0) || (source_body == 0)) || (target == 0)) || (root == 0))
        || (e.mem.u32(root + FIELD_18) == 0)
    {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, scratch| {
        let frame = scratch.addr();
        let havok_transform = frame + FIELD_D4;
        let ni_transform = frame + FIELD_18;
        let chain = frame + FIELD_80;
        let product = frame + FIELD_4C;
        let quaternion = frame + FIELD_8;
        let position = frame + FIELD_C4;
        let rotation = frame + FIELD_B4;
        e.vcall(source_body, SLOT, &args![havok_transform]);
        engine_core::typed_call!(crate::havok::FAMILY, 0x0062_4ad0, crate::havok::unplaced_a_006::hk_to_ni_transform_copy(e, crate::word_as(ni_transform), crate::word_as(havok_transform)); registers ni_transform, havok_transform);
        let scale = engine_core::x87::x87_quiet_bits(e.mem.u32(root + FIELD_98));
        e.mem.set_u32(frame + FIELD_48, scale);
        e.inline_helper()
            .call(0x00c8_84c0, &args![target, root, chain]);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0062_c250,
            crate::dispatch::math::compose(
                e,
                crate::word_as(ni_transform),
                crate::word_as(product),
                crate::word_as(chain)
            )
        );
        engine_core::typed_call!(
            crate::collision::FAMILY,
            0x00a6_df40,
            crate::collision::body::quaternion_from_rotation(
                e,
                crate::word_as(quaternion),
                crate::word_as(product)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(
                e,
                crate::word_as(position),
                crate::word_as(product + FIELD_24)
            )
        );
        for (lane, source) in [(0, 1), (1, SOURCE), (LANE, SOURCE_2), (LANE_2, 0)] {
            let value = engine_core::x87::x87_quiet_bits(e.mem.u32(quaternion + VALUE * source));
            e.mem.set_u32(rotation + VALUE * lane, value);
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0056_11c0,
            crate::havok::maths::normalize(e, crate::word_as(rotation))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_fbf0,
            crate::dispatch::refs::lock(e, crate::word_as(LOCK_OBJECT), 0u32)
        );
        e.vcall(body, SLOT_2, &args![position, rotation]);
        let count = e.mem.u32(LOCK_COUNT).wrapping_sub(1);
        e.mem.set_u32(LOCK_COUNT, count);
        if count == 0 {
            e.mem.set_u32(LOCK_OBJECT, 0);
        }
    });
}

// Typed from 00c88990
pub fn weaponobject_update_interlocked_increment(e: &mut Engine, this: u32) {
    const FIELD_4: u32 = 4;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    let next = e.mem.u32(this + FIELD_4);
    if next != 0 {
        let held = e.mem.u32(this);
        let after = e.mem.u32(next + FIELD_4);
        e.mem.set_u32(this + FIELD_4, after);
        if held != e.mem.u32(next) {
            if held != 0 {
                component_release_ni_object(e, held);
            }
            let taken = e.mem.u32(next);
            e.mem.set_u32(this, taken);
            if taken != 0 {
                e.call(0x00fd_f1c0, &args![taken + FIELD_4]);
            }
        }
        e.mem.set_u32(next + FIELD_4, 0);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004e_e840,
            crate::dispatch::decal_node::destroy_list(e, crate::word_as(next))
        );
        e.call(0x00aa_4060, &args![MEMORY_MANAGER, next]);
        return;
    }
    let held = e.mem.u32(this);
    if held != 0 {
        component_release_ni_object(e, held);
        e.mem.set_u32(this, 0);
    }
}

// Typed from 00c8d090
pub fn bhk_rigid_body_register_streamables(e: &mut Engine, this: Ptr, stream: u32) -> u8 {
    const ACTION_CONSTRAINT: u32 = 0x14;
    const SLOT: u32 = 0x54;
    const M_PK_NEXT: u32 = 4;
    let registered = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5ac0,
        crate::havok::world_object::register_streamables(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    ))
    .u8();
    if registered != 0 {
        let mut node = this.byte_add(ACTION_CONSTRAINT);
        loop {
            let item = e.mem.u32(node.addr());
            if item == 0 {
                break;
            }
            e.vcall(item, SLOT, &args![stream]);
            node = Ptr::<()>::new(e.mem.u32(node.byte_add(M_PK_NEXT).addr()));
            if node.is_null() {
                break;
            }
        }
    }
    registered
}

// Typed from 00c8d0d0
pub fn bhkrigidbody_get_action_constraint(e: &mut Engine, this: Ptr) -> u32 {
    const ACTION_CONSTRAINT: u32 = 0x14;
    const M_PK_NEXT: u32 = 4;
    const FIELD_1: u32 = 1;
    let mut count = 0u32;
    let mut node = this.byte_add(ACTION_CONSTRAINT);
    while e.mem.u32(node.addr()) != 0 {
        node = Ptr::<()>::new(e.mem.u32(node.byte_add(M_PK_NEXT).addr()));
        count += FIELD_1;
        if node.is_null() {
            break;
        }
    }
    count
}

// Typed from 00c8d280
pub fn bhk_rigid_body_get_transform(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const PHK_OBJECT: u32 = 8;
    const COUNT: u32 = 0x10;
    const VALUE: u32 = 4;
    const DIAGONAL: u32 = 0x14;
    const DIAGONAL_2: u32 = 0x28;
    const COUNT_2: u32 = 4;
    const VALUE_2: u32 = 0x10;
    const FIELD_F0: u32 = 0xf0;
    let body = if this.is_null() {
        Ptr::<()>::NULL
    } else {
        Ptr::<()>::new(e.mem.u32(this.byte_add(PHK_OBJECT).addr()))
    };
    if body.is_null() {
        for word in 0..COUNT {
            e.mem.set_u32(out.addr() + VALUE * word, 0);
        }
        for diagonal in [0, DIAGONAL, DIAGONAL_2] {
            e.mem.set_f32(out.addr() + diagonal, 1.0f32);
        }
    } else {
        for row in 0..COUNT_2 {
            super::capsule_triangle_agent::copy_vec(
                e,
                (body.addr() + FIELD_F0) + VALUE_2 * row,
                out.addr() + VALUE_2 * row,
            );
        }
    }
    out
}

// Typed from 00c8d510
pub fn bhkrigidbody_initialize_offset(e: &mut Engine, this: Ptr, old: Ptr) {
    const FIELD_BC: u32 = 0xbc;
    const FIELD_28: u32 = 0x28;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_2A: u32 = 0x2a;
    const FIELD_2E: u32 = 0x2e;
    const COUNT: u32 = 8;
    const FIELD_30: u32 = 0x30;
    const VALUE: u32 = 0x10;
    const TO: u32 = 0xb0;
    const FROM: u32 = 0xb0;
    const TO_2: u32 = 0xb4;
    const FROM_2: u32 = 0xb4;
    const TO_3: u32 = 0xb8;
    const FROM_3: u32 = 0xb8;
    const TO_4: u32 = 0xc0;
    const FROM_4: u32 = 0xbc;
    const TO_5: u32 = 0xc4;
    const FROM_5: u32 = 0xc0;
    const TO_6: u32 = 0xc8;
    const FROM_6: u32 = 0xc4;
    const TO_7: u32 = 0xcc;
    const FROM_7: u32 = 0xc8;
    const TO_8: u32 = 0xd0;
    const FROM_8: u32 = 0xcc;
    const FIELD_D0: u32 = 0xd0;
    const LIMIT: u32 = 5;
    const STEP: u32 = 2;
    const LIMIT_2: u32 = 3;
    const FIELD_D4: u32 = 0xd4;
    const FIELD_D1: u32 = 0xd1;
    const LIMIT_3: u8 = 2;
    const FIELD_D5: u32 = 0xd5;
    const FIELD_D2: u32 = 0xd2;
    const FIELD_D6: u32 = 0xd6;
    const FIELD_D3: u32 = 0xd3;
    const LIMIT_4: i32 = 3;
    const FIELD_D7: u32 = 0xd7;
    let dest = this.addr();
    let src = old.addr();
    e.mem.set_f32(dest + FIELD_BC, 1.0f32);
    e.mem.set_u32(dest + FIELD_28, 0);
    let filter = e.mem.u32(src);
    e.mem.set_u32(dest, filter);
    e.mem.set_u32(dest + FIELD_20, filter);
    let shape = e.mem.u32(src + FIELD_24);
    e.mem.set_u32(dest + FIELD_24, shape);
    let response = e.mem.u8(src + FIELD_28);
    e.mem.set_u8(dest + FIELD_2C, response);
    let delay = e.mem.u16(src + FIELD_2A);
    e.mem.set_u16(dest + FIELD_2E, delay);
    for block in 0..COUNT {
        super::capsule_triangle_agent::copy_vec(
            e,
            (src + FIELD_30) + VALUE * block,
            (dest + FIELD_30) + VALUE * block,
        );
    }
    for (to, from) in [
        (TO, FROM),
        (TO_2, FROM_2),
        (TO_3, FROM_3),
        (TO_4, FROM_4),
        (TO_5, FROM_5),
        (TO_6, FROM_6),
        (TO_7, FROM_7),
        (TO_8, FROM_8),
    ] {
        component_copy_float(e, dest + to, src + from);
    }
    let mut motion = u32::from_ne_bytes(i32::from(e.mem.i8(src + FIELD_D0)).to_ne_bytes());
    if motion >= LIMIT {
        motion = motion.wrapping_sub(STEP);
    } else {
        if motion >= LIMIT_2 {
            motion -= 1;
        }
    }
    e.mem.set_u8(dest + FIELD_D4, motion.to_le_bytes()[0]);
    let deactivation = e.mem.u8(src + FIELD_D1) == LIMIT_3;
    e.mem.set_u8(dest + FIELD_D5, u8::from(deactivation));
    let solver = e.mem.u8(src + FIELD_D2);
    e.mem.set_u8(dest + FIELD_D6, solver);
    let mut quality = i32::from(e.mem.i8(src + FIELD_D3));
    if quality < LIMIT_4 {
        quality -= 1;
    }
    e.mem.set_u8(dest + FIELD_D7, quality.to_le_bytes()[0]);
}

// Typed from 00c9db90
pub fn hkpboxshape_initialize_half_extents(e: &mut Engine, this: Ptr, half_extents: Ptr) {
    const HALF_EXTENTS: u32 = 0x20;
    super::capsule_triangle_agent::copy_vec(e, half_extents.addr(), this.addr() + HALF_EXTENTS);
    component_store_smallest_half_extent(e, this.addr());
}

// Typed from 00c9dbf0
pub fn hkp_box_shape_get_first_vertex(e: &mut Engine, this: Ptr, out: Ptr) {
    const HALF_EXTENTS: u32 = 0x20;
    super::capsule_triangle_agent::copy_vec(e, this.addr() + HALF_EXTENTS, out.addr());
}

// Typed from 00c9dcb0
pub fn hkp_box_shape_get_centre_impl(e: &mut Engine, _this: Ptr, out: Ptr) {
    super::sdk::store4(e, out.addr(), [0.0f32; 4]);
}

// Typed from 00c9ddb0
pub fn hkp_box_shape_construct(e: &mut Engine, this: Ptr, half_extents: Ptr, radius: f32) -> Ptr {
    const FIELD_6: u32 = 6;
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const BOX_SHAPE_TYPE: u32 = 4;
    const BOX_SHAPE_VTABLE: u32 = 0x010c_70b4;
    const HALF_EXTENTS: u32 = 0x20;
    let shape = this.addr();
    e.mem.set_u16(shape + FIELD_6, 1);
    e.mem.set_u32(
        shape + FIELD_10,
        engine_core::x87::x87_quiet_bits(radius.to_bits()),
    );
    e.mem.set_u32(shape + FIELD_8, 0);
    e.mem.set_u32(shape + FIELD_C, BOX_SHAPE_TYPE);
    e.mem.set_u32(shape, BOX_SHAPE_VTABLE);
    super::capsule_triangle_agent::copy_vec(e, half_extents.addr(), shape + HALF_EXTENTS);
    component_store_smallest_half_extent(e, shape);
    this
}

// Typed from 00ca09e0
pub fn bhk_sphere_shape_build_display_geometry(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    _unused_2: u32,
) {
    const FIELD_8: u32 = 8;
    const HAVOK_RADIUS: u32 = 0x10;
    const DEFAULT_RADIUS: u32 = 0x010c_72bc;
    const DISPLAY_SCALE: u32 = 0x011b_15c8;
    const ARGUMENT: u32 = 0xa;
    const NAME_GUARD: u32 = 0x0126_8294;
    const NAME_TEXT: u32 = 0x010c_3f88;
    const NAME_HANDLE: u32 = 0x0126_8290;
    const NAME_CLEANUP: u32 = 0x00fd_e1d0;
    const SLOT: u32 = 0xdc;
    let mut havok = 0u32;
    if this.addr() != 0 {
        havok = e.mem.u32(this.addr() + FIELD_8);
    }
    let radius = if havok != 0 {
        {
            let address = havok + HAVOK_RADIUS;
            engine_core::x87::x87_quiet(e.mem.f32(address))
        }
    } else {
        engine_core::x87::x87_quiet(e.mem.f32(DEFAULT_RADIUS))
    };
    let scale = engine_core::x87::x87_quiet(e.mem.f32(DISPLAY_SCALE));
    let scaled = engine_core::x87::x87_quiet(crate::native::to_float(
        f64::from(radius) * f64::from(scale),
    ));
    let sphere = engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00c5_6680,
        crate::geometry::test_objects::sphere(
            e,
            crate::word_as(scaled.to_bits()),
            crate::word_as(ARGUMENT),
            crate::word_as(ARGUMENT),
            0
        );
        words scaled.to_bits(), ARGUMENT, ARGUMENT, 0u32
    );
    if sphere == 0 {
        return;
    }
    let guard = e.mem.u32(NAME_GUARD);
    if (guard & 1) == 0 {
        e.mem.set_u32(NAME_GUARD, guard | 1);
        let handle = e.call(0x00a5_b690, &args![NAME_TEXT]).u32();
        e.mem.set_u32(NAME_HANDLE, handle);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_658f,
            crate::crt::runtime::atexit(e, crate::word_as(NAME_CLEANUP))
        );
    }
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(sphere), crate::word_as(NAME_HANDLE)); registers sphere, NAME_HANDLE);
    e.vcall(node.addr(), SLOT, &args![sphere, 1u32]);
}

// Typed from 00ca9bd0
pub fn hk_malleable_constraint_cinfo_clone_data(e: &mut Engine, this: Ptr, target: u32, info: u32) {
    const FIELD_4: u32 = 4;
    const DATA_SIZE: u32 = 0x20;
    const VTABLE_DATA_ADAPTER: u32 = 0x010c_82ec;
    const FIELD_C: u32 = 0xc;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_10: u32 = 0x10;
    let (word, saved) = super::actions::enter_scope(e);
    let source = e.mem.u32(this.addr() + FIELD_4);
    let mut target = target;
    if target == 0 {
        target = super::allocator_tables::component_allocate_sized(e, DATA_SIZE);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ca_9aa0,
            crate::havok::methods::ahkp_malleable_constraint_data_construct(
                e,
                crate::word_as(target)
            )
        );
        e.mem.set_u32(target, VTABLE_DATA_ADAPTER);
    }
    let wrapped = e.mem.u32(source + FIELD_C);
    if wrapped != 0 {
        let clone = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_4a30,
            crate::havok::constraint_manager::bhk_constraint_manager_clone(
                e,
                crate::word_as(wrapped),
                crate::word_as(info)
            )
        )
        .addr();
        if clone != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00ca_9b40,
                crate::havok::world_shapes::ahkp_malleable_constraint_data_set_child(
                    e,
                    crate::word_as(target),
                    crate::word_as(clone)
                )
            );
            e.call(0x00c9_05b0, &args![clone]);
        }
    }
    let strength = engine_core::x87::x87_quiet_bits(e.mem.u32(source + FIELD_1C));
    e.mem.set_u32(target + FIELD_1C, strength);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_1ce0,
        crate::havok::lifecycle::hkp_bridge_constraint_atom_init(
            e,
            crate::word_as(target + FIELD_10),
            crate::word_as(target)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_a1b0,
        crate::havok::bhk_constraint::hk_constraint_cinfo_clone_data(
            e,
            crate::word_as(this),
            crate::word_as(target),
            crate::word_as(info)
        )
    );
    e.mem.set_u32(word, saved);
}

// Typed from 00cb23e0
pub fn hk_transform_set_mul_eq(e: &mut Engine, this: Ptr, other: Ptr) {
    const TRANSFORM_SIZE: u32 = 0x40;
    const COUNT: u32 = 4;
    const VALUE: u32 = 0x10;
    e.with_stack(TRANSFORM_SIZE, |e, copy| {
        for column in 0..COUNT {
            let lanes = super::sdk::load4(e, this.addr() + VALUE * column);
            super::sdk::store4(e, copy.addr() + VALUE * column, lanes);
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_2240,
            crate::havok::maths::set_mul(
                e,
                crate::word_as(this),
                crate::word_as(copy),
                crate::word_as(other)
            )
        );
    });
}

// Typed from 00cb3150
pub fn bhk_rigid_body_t_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0xb4;
    const FIELD_30: u32 = 0x30;
    const FIELD_40: u32 = 0x40;
    const FIELD_20: u32 = 0x20;
    const SLOT_2: u32 = 0xa4;
    let me = this.addr();
    e.with_stack(FRAME_BYTES, |e, created| {
        let cinfo = e.vcall(me, SLOT, &args![created]).u32();
        super::capsule_triangle_agent::copy_vec(e, me + FIELD_30, cinfo + FIELD_30);
        super::capsule_triangle_agent::copy_vec(e, me + FIELD_20, cinfo + FIELD_40);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_d960,
            crate::havok::ragdoll_motion::save_binary(
                e,
                crate::word_as(this),
                crate::word_as(stream)
            )
        );
        let flag = e.mem.u32(created.addr());
        e.vcall(me, SLOT_2, &args![flag]);
    });
}

// Typed from 00cb31a0
pub fn bhk_rigid_body_t_post_init(e: &mut Engine, this: Ptr, cinfo: u32) {
    const FIELD_30: u32 = 0x30;
    const FIELD_20: u32 = 0x20;
    const FIELD_40: u32 = 0x40;
    const DEFAULT_VECTOR: u32 = 0x0126_7e30;
    const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
    let me = this.addr();
    super::capsule_triangle_agent::copy_vec(e, cinfo + FIELD_30, me + FIELD_30);
    super::capsule_triangle_agent::copy_vec(e, cinfo + FIELD_40, me + FIELD_20);
    super::capsule_triangle_agent::copy_vec(e, DEFAULT_VECTOR, cinfo + FIELD_30);
    super::capsule_triangle_agent::copy_vec(e, IDENTITY_QUATERNION, cinfo + FIELD_40);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_d170,
        crate::havok::components::bhk_rigid_body_set_position(
            e,
            crate::word_as(this),
            crate::word_as(cinfo + FIELD_30)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_d1a0,
        crate::havok::components::bhk_rigid_body_set_rotation(
            e,
            crate::word_as(this),
            crate::word_as(cinfo + FIELD_40)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76d0,
        crate::dispatch::forward::bhk_serializable_post_init(
            e,
            crate::word_as(this),
            crate::word_as(cinfo)
        )
    );
}

// Typed from 00cb38c0
pub fn bhk_rigid_body_t_constructor(e: &mut Engine, this: Ptr, body: Ptr) -> Ptr {
    const VTABLE_WORLD_OBJECT: u32 = 0x0103_0394;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const COUNT_WORLD_OBJECT: u32 = 0x0126_810c;
    const VTABLE_ENTITY: u32 = 0x0103_02bc;
    const COUNT_ENTITY: u32 = 0x0126_81fc;
    const VTABLE_RIGID_BODY: u32 = 0x0103_01b4;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const COUNT_RIGID_BODY: u32 = 0x0126_81bc;
    const VTABLE_CLASS: u32 = 0x010c_879c;
    const COUNT_CLASS: u32 = 0x0126_83c0;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x8c;
    const SLOT_2: u32 = 4;
    let me = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(me, VTABLE_WORLD_OBJECT);
    e.mem.set_u32(me + FIELD_C, 0);
    e.mem.set_u32(me + FIELD_10, 0);
    component_count_up(e, COUNT_WORLD_OBJECT);
    e.mem.set_u32(me, VTABLE_ENTITY);
    component_count_up(e, COUNT_ENTITY);
    e.mem.set_u32(me, VTABLE_RIGID_BODY);
    e.mem.set_u32(me + FIELD_14, 0);
    e.mem.set_u32(me + FIELD_18, 0);
    component_count_up(e, COUNT_RIGID_BODY);
    e.mem.set_u32(me, VTABLE_CLASS);
    component_count_up(e, COUNT_CLASS);
    let havok_body = e.mem.u32(body.addr() + FIELD_8);
    e.call(0x00c9_0510, &args![havok_body]);
    let mut shape = 0u32;
    if havok_body != 0 {
        engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words body);
        engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words body);
        let shape_slot = havok_body + FIELD_10;
        let havok_shape = e.mem.u32(shape_slot);
        if havok_shape != 0 {
            shape = e.mem.u32(havok_shape + FIELD_8);
            if shape != 0 {
                e.call(0x00fd_f1c0, &args![shape + FIELD_4]);
            }
        }
    }
    e.vcall(body.addr(), SLOT, &args![0u32]);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7760,
        crate::havok::methods::bhk_serializable_seth_k_object(
            e,
            crate::word_as(this),
            crate::word_as(havok_body)
        )
    );
    if e.call(0x00fd_f1c4, &args![shape + FIELD_4]).u32() == 0 {
        e.vcall(shape, SLOT_2, &args![]);
    }
    e.call(0x00c9_05b0, &args![havok_body]);
    this
}

// Typed from 00cb8af0
pub fn hkp_limited_hinge_constraint_data_get_constraint_info(e: &mut Engine, this: Ptr, info: Ptr) {
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 0xcc;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_1a60, crate::havok::constraint_tools::hkpconstraintdata_scene::hkp_constraint_data_get_constraint_info_util(e,crate::word_as(this.addr() + FIELD_10),crate::word_as(ARGUMENT),crate::word_as(info)));
}

// Typed from 00cb9090
pub fn hkp_limited_hinge_constraint_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const VTABLE: u32 = 0x010c_89e4;
    const FIELD_10: u32 = 0x10;
    const ROW: u32 = 0x20;
    const ROW_2: u32 = 0x60;
    const FIELD_0: u32 = 0;
    const FIELD_20: u32 = 0x20;
    const FIELD_30: u32 = 0x30;
    const DIAGONAL: u32 = 0x14;
    const DIAGONAL_2: u32 = 0x28;
    const MINUS_PI: u32 = 0x0106_b648;
    const PLUS_PI: u32 = 0x0102_b3c8;
    const FIELD_D2: u32 = 0xd2;
    const FIELD_C4: u32 = 0xc4;
    const FIELD_C3: u32 = 0xc3;
    const FIELD_B7: u32 = 0xb7;
    const FIELD_C8: u32 = 0xc8;
    const FIELD_A8: u32 = 0xa8;
    const VALUE: u16 = 0x10;
    const FIELD_CC: u32 = 0xcc;
    const FIELD_B8: u32 = 0xb8;
    const FIELD_A4: u32 = 0xa4;
    const VALUE_2: u16 = 0x40;
    const FIELD_BC: u32 = 0xbc;
    const FIELD_A6: u32 = 0xa6;
    const VALUE_3: u16 = 0x44;
    const FIELD_A2: u32 = 0xa2;
    const FIELD_AC: u32 = 0xac;
    const FIELD_B0: u32 = 0xb0;
    const FIELD_A3: u32 = 0xa3;
    let me = this.addr();
    e.mem.set_u16(me + FIELD_6, 1);
    e.mem.set_u32(me + FIELD_8, 0);
    e.mem.set_u32(me, VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_9170,
        crate::havok::inertia_vectors::hkp_limited_hinge_constraint_data_atoms_construct(
            e,
            crate::word_as(Ptr::<()>::new(me + FIELD_10))
        ); inline);
    for row in [ROW, ROW_2] {
        for offset in [FIELD_0, FIELD_10, FIELD_20, FIELD_30] {
            super::sdk::store4(e, (me + row) + offset, [0.0f32; 4]);
        }
        for diagonal in [0, DIAGONAL, DIAGONAL_2] {
            e.mem.set_f32((me + row) + diagonal, 1.0f32);
        }
    }
    let minus_pi = engine_core::x87::x87_quiet_bits(e.mem.u32(MINUS_PI));
    let plus_pi = engine_core::x87::x87_quiet_bits(e.mem.u32(PLUS_PI));
    e.mem.set_u8(me + FIELD_D2, 0);
    e.mem.set_u32(me + FIELD_C4, minus_pi);
    e.mem.set_u8(me + FIELD_C3, 0);
    e.mem.set_u8(me + FIELD_B7, 0);
    e.mem.set_u32(me + FIELD_C8, plus_pi);
    e.mem.set_u16(me + FIELD_A8, VALUE);
    e.mem.set_f32(me + FIELD_CC, 1.0f32);
    e.mem.set_u8(me + FIELD_B8, 1);
    e.mem.set_u16(me + FIELD_A4, VALUE_2);
    e.mem.set_f32(me + FIELD_BC, 0.0f32);
    e.mem.set_u16(me + FIELD_A6, VALUE_3);
    e.mem.set_u8(me + FIELD_A2, 0);
    e.mem.set_f32(me + FIELD_AC, 0.0f32);
    e.mem.set_u32(me + FIELD_B0, 0);
    e.mem.set_u8(me + FIELD_A3, 0);
    this
}

// Typed from 00cb9170
pub fn hkp_limited_hinge_constraint_data_atoms_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VALUE: u16 = 2;
    const FIELD_90: u32 = 0x90;
    const VALUE_2: u16 = 0x12;
    const FIELD_92: u32 = 0x92;
    const FIELD_94: u32 = 0x94;
    const FIELD_96: u32 = 0x96;
    const FIELD_A6: u32 = 0xa6;
    const FIELD_A8: u32 = 0xa8;
    const FIELD_A4: u32 = 0xa4;
    const VALUE_3: u16 = 0x11;
    const FIELD_B0: u32 = 0xb0;
    const VALUE_4: u16 = 0xe;
    const FIELD_B2: u32 = 0xb2;
    const FIELD_C0: u32 = 0xc0;
    const VALUE_5: u16 = 0xc;
    const FIELD_C4: u32 = 0xc4;
    const VALUE_6: u16 = 5;
    const FIELD_C6: u32 = 0xc6;
    const FRAME_BYTES: u32 = 4;
    const FIELD_C7: u32 = 0xc7;
    const LARGE_FLOAT: u32 = 0x0104_da48;
    const FIELD_C8: u32 = 0xc8;
    let me = this.addr();
    e.mem.set_u16(me, VALUE);
    e.mem.set_u16(me + FIELD_90, VALUE_2);
    e.mem.set_u8(me + FIELD_92, 1);
    e.mem.set_u16(me + FIELD_94, 0);
    e.mem.set_u16(me + FIELD_96, 0);
    e.mem.set_u8(me + FIELD_A6, 1);
    e.mem.set_u8(me + FIELD_A8, 1);
    e.mem.set_u16(me + FIELD_A4, VALUE_3);
    e.mem.set_u16(me + FIELD_B0, VALUE_4);
    e.mem.set_u8(me + FIELD_B2, 1);
    e.mem.set_u16(me + FIELD_C0, VALUE_5);
    e.mem.set_u16(me + FIELD_C4, VALUE_6);
    e.mem.set_u8(me + FIELD_C6, 0);
    e.with_stack(FRAME_BYTES, |e, one| {
        e.mem.set_f32(one.addr(), 1.0f32);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ca_9360,
            crate::havok::binary_serialization::hkbasetypes_geometry::hk_ufloat8_operator_assign(
                e,
                crate::word_as(me + FIELD_C7),
                crate::word_as(one)
            )
        );
    });
    let large = engine_core::x87::x87_quiet_bits(e.mem.u32(LARGE_FLOAT));
    e.mem.set_u32(me + FIELD_C8, large);
    this
}

// Typed from 00cb9d50
pub fn ni_pointer_construct(e: &mut Engine, _this: Ptr, pointers: u32, count: u32) {
    const STEP: u32 = 4;
    let mut slot = pointers;
    let mut left = count;
    while left != 0 {
        if slot != 0 {
            e.mem.set_u32(slot, 0);
        }
        slot = slot.wrapping_add(STEP);
        left -= 1;
    }
}

// Typed from 00cbbb10
pub fn hkbasesystem_install_table_and_call(
    e: &mut Engine,
    router: u32,
    error_report_function: u32,
    error_report_object: u32,
) -> u32 {
    const INITIALISED: u32 = 0x0126_8414;
    const ARGUMENT: u32 = 8;
    const FIELD_6: u32 = 6;
    const SMALL_OBJECT_VTABLE: u32 = 0x010c_8eb8;
    const OBJECT: u32 = 0x0126_8364;
    const ARGUMENT_2: u32 = 0x28;
    const OBJECT_2: u32 = 0x0126_8360;
    const STARTUP_OBJECT: u32 = 0x0126_8410;
    const SLOT: u32 = 0xc;
    if e.mem.u8(INITIALISED) == 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_b930,
            crate::havok::lifecycle::hk_base_system_init_thread(e, crate::word_as(router))
        );
        let small = component_allocate_sized_2(e, ARGUMENT);
        e.mem.set_u16(small + FIELD_6, 1);
        e.mem.set_u32(small, SMALL_OBJECT_VTABLE);
        let previous = e.mem.u32(OBJECT);
        if previous != 0 {
            e.call(0x00c9_03b0, &args![previous]);
        }
        e.mem.set_u32(OBJECT, small);
        let block = component_allocate_sized_2(e, ARGUMENT_2);
        let object = e
            .call(
                0x00d2_b640,
                &args![block, error_report_function, error_report_object],
            )
            .u32();
        let previous = e.mem.u32(OBJECT_2);
        if previous != 0 {
            e.call(0x00c9_03b0, &args![previous]);
        }
        e.mem.set_u32(OBJECT_2, object);
        e.inline_helper().call(0x00cb_b9f0, &[]);
        let startup = e.mem.u32(STARTUP_OBJECT);
        e.vcall(startup, SLOT, &args![]);
        e.mem.set_u8(INITIALISED, 1);
    }
    0
}

// Typed from 00cbbd40
pub fn hkbasesystem_clear(e: &mut Engine, this: u32) {
    const ARGUMENT: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const NOT_OWNED: u32 = 0x8000_0000;
    let allocator = super::simulation_operations::component_router_field(e, ARGUMENT);
    e.mem.set_u32(this + FIELD_4, 0);
    let capacity = e.mem.u32(this + FIELD_8);
    let data = e.mem.u32(this);
    component_free_array_buffer(e, allocator, data, capacity, 1);
    e.mem.set_u32(this + FIELD_8, NOT_OWNED);
    e.mem.set_u32(this, 0);
}

// Typed from 00cbc810
pub fn bhkliquidaction_update_list_clear(e: &mut Engine, this: Ptr, source: Ptr) {
    const FIELD_4: u32 = 4;
    const POOL: u32 = 0x011f_6238;
    let value = e.mem.u32(source.addr());
    if value == 0 {
        return;
    }
    let head = this.addr();
    let second = e.mem.u32(head + FIELD_4);
    if (second == 0) && (e.mem.u32(head) == 0) {
        return;
    }
    let mut previous = head;
    let mut node = head;
    while e.mem.u32(node) != value {
        previous = node;
        node = e.mem.u32(node + FIELD_4);
        if node == 0 {
            return;
        }
    }
    if node == head {
        if second == 0 {
            e.mem.set_u32(head, 0);
            return;
        }
        let next = e.mem.u32(second + FIELD_4);
        e.mem.set_u32(head + FIELD_4, next);
        let second_value = e.mem.u32(second);
        e.mem.set_u32(head, second_value);
        e.mem.set_u32(second + FIELD_4, 0);
        engine_core::typed_call!(
            crate::culling::FAMILY,
            0x00b4_df30,
            crate::culling::fade::clear_parents(e, crate::word_as(second))
        );
        e.call(0x00aa_4060, &args![POOL, second]);
    } else {
        let next = e.mem.u32(node + FIELD_4);
        e.mem.set_u32(previous + FIELD_4, next);
        e.mem.set_u32(node + FIELD_4, 0);
        engine_core::typed_call!(
            crate::culling::FAMILY,
            0x00b4_df30,
            crate::culling::fade::clear_parents(e, crate::word_as(node))
        );
        e.call(0x00aa_4060, &args![POOL, node]);
    }
}

// Typed from 00cbdb70
pub fn hk_hinge_constraint_cinfo_clone_data(
    e: &mut Engine,
    this: Ptr,
    data: u32,
    context: u32,
) -> u32 {
    const FIELD_4: u32 = 4;
    const DATA_SIZE: u32 = 0xb0;
    const LIMIT: u32 = 0x20;
    const LIMIT_2: u32 = 0xa0;
    const STRIDE: u32 = 4;
    const FIELD_10: u32 = 0x10;
    let (word, saved) = super::actions::enter_scope(e);
    let source = e.mem.u32(this.addr() + FIELD_4);
    let data = if data == 0 {
        let block = super::constraint_context::component_havok_allocate(e, DATA_SIZE);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_e7b0,
            crate::havok::inertia_vectors::hkp_hinge_constraint_data_construct(
                e,
                crate::word_as(block)
            )
        )
        .addr()
    } else {
        data
    };
    for offset in (LIMIT..LIMIT_2).step_by(STRIDE as usize) {
        let value = e.mem.u32(source + offset);
        e.mem.set_u32(data + offset, value);
    }
    let scale_bits = engine_core::x87::x87_quiet_bits(e.mem.u32(context + FIELD_10));
    if f32::from_bits(scale_bits) != 1.0f32 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_d9e0, crate::havok::rigid_body_serialization::bhkragdollconstraint_dispatch::hk_hinge_constraint_cinfo_apply_scale(e,crate::word_as(scale_bits),crate::word_as(data)));
    }
    let result = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_a1b0, crate::havok::bhk_constraint::hk_constraint_cinfo_clone_data(e, crate::word_as(this), crate::word_as(data), crate::word_as(context)); registers this, data, context).u32();
    e.mem.set_u32(word, saved);
    result
}

// Typed from 00cbe7b0
pub fn hkp_hinge_constraint_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const VTABLE: u32 = 0x010c_91ec;
    const FIELD_10: u32 = 0x10;
    const ROW: u32 = 0x20;
    const ROW_2: u32 = 0x60;
    const FIELD_0: u32 = 0;
    const FIELD_20: u32 = 0x20;
    const FIELD_30: u32 = 0x30;
    const DIAGONAL: u32 = 0x14;
    const DIAGONAL_2: u32 = 0x28;
    const FIELD_A2: u32 = 0xa2;
    let me = this.addr();
    e.mem.set_u16(me + FIELD_6, 1);
    e.mem.set_u32(me + FIELD_8, 0);
    e.mem.set_u32(me, VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_e820,
        crate::havok::inertia_vectors::hkp_hinge_constraint_data_atoms_construct(
            e,
            crate::word_as(Ptr::<()>::new(me + FIELD_10))
        ); inline);
    for row in [ROW, ROW_2] {
        for offset in [FIELD_0, FIELD_10, FIELD_20, FIELD_30] {
            super::sdk::store4(e, (me + row) + offset, [0.0f32; 4]);
        }
        for diagonal in [0, DIAGONAL, DIAGONAL_2] {
            e.mem.set_f32((me + row) + diagonal, 1.0f32);
        }
    }
    e.mem.set_u8(me + FIELD_A2, 0);
    this
}

// Typed from 00cbe820
pub fn hkp_hinge_constraint_data_atoms_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VALUE: u16 = 2;
    const FIELD_90: u32 = 0x90;
    const VALUE_2: u16 = 0xc;
    const FIELD_94: u32 = 0x94;
    const VALUE_3: u16 = 5;
    const FIELD_96: u32 = 0x96;
    const FRAME_BYTES: u32 = 4;
    const FIELD_97: u32 = 0x97;
    const LARGE_FLOAT: u32 = 0x0104_da48;
    const FIELD_98: u32 = 0x98;
    let me = this.addr();
    e.mem.set_u16(me, VALUE);
    e.mem.set_u16(me + FIELD_90, VALUE_2);
    e.mem.set_u16(me + FIELD_94, VALUE_3);
    e.mem.set_u8(me + FIELD_96, 0);
    e.with_stack(FRAME_BYTES, |e, one| {
        e.mem.set_f32(one.addr(), 1.0f32);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ca_9360,
            crate::havok::binary_serialization::hkbasetypes_geometry::hk_ufloat8_operator_assign(
                e,
                crate::word_as(me + FIELD_97),
                crate::word_as(one)
            )
        );
    });
    let large = engine_core::x87::x87_quiet_bits(e.mem.u32(LARGE_FLOAT));
    e.mem.set_u32(me + FIELD_98, large);
    this
}

// Typed from 00cbf490
pub fn bhkmultithreadedsystem_update_offset(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const RECORD: u32 = 0x8000_0000;
    const STEP: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 0xc;
    const SLOT: u32 = 0x10;
    let allocator = component_havok_allocator(e);
    let data = e.mem.u32(this.addr() + FIELD_C);
    let count = e.mem.i32(this.addr() + FIELD_10);
    let mut element = data;
    for _ in 0..count.max(0) {
        let element_allocator = component_havok_allocator(e);
        let capacity = e.mem.i32(element + FIELD_8);
        e.mem.set_u32(element + FIELD_4, 0);
        let storage = e.mem.u32(element);
        component_free_word_array(e, element_allocator, storage, capacity);
        e.mem.set_u32(element, 0);
        e.mem.set_u32(element + FIELD_8, RECORD);
        element = element.wrapping_add(STEP);
    }
    let capacity = e.mem.i32(this.addr() + FIELD_14);
    e.mem.set_u32(this.addr() + FIELD_10, 0);
    if capacity >= 0 {
        let size = ((u32::from_ne_bytes(capacity.to_ne_bytes())) & MASK).wrapping_mul(STRIDE);
        e.vcall(allocator, SLOT, &args![data, size]);
    }
    e.mem.set_u32(this.addr() + FIELD_C, 0);
    e.mem.set_u32(this.addr() + FIELD_14, RECORD);
}

// Typed from 00cc08f0
pub fn hkp_havok_snapshot_convert_listener_add_object_callback(
    e: &mut Engine,
    this: Ptr,
    object_slot: Ptr,
    class_slot: Ptr,
) {
    const FIELD_8: u32 = 8;
    const FRAME_BYTES: u32 = 0x10;
    const CLASS_A: u32 = 0x0126_8f2c;
    const FIELD_3: u32 = 3;
    const REPLACED_A: u32 = 0x0126_8eb4;
    const ARGUMENT: u32 = 0x70;
    const CLASS_B: u32 = 0x0126_8e24;
    const REPLACED_B: u32 = 0x0126_8d4c;
    const ARGUMENT_2: u32 = 0x110;
    const CLASS_C: u32 = 0x0126_8c5c;
    const FIELD_1D: u32 = 0x1d;
    const LIMIT: u8 = 2;
    const ARGUMENT_3: u32 = 0x80;
    const REPLACED_C: u32 = 0x0126_8c14;
    const CLASS_D: u32 = 0x0126_8bcc;
    const FIELD_C: u32 = 0xc;
    const FIELD_24: u32 = 0x24;
    let list = this.addr() + FIELD_8;
    let (object_slot, class_slot) = (object_slot.addr(), class_slot.addr());
    e.with_stack(FRAME_BYTES, |e, scratch| {
        let scratch = scratch.addr();
        let class = e.mem.u32(class_slot);
        if component_derives_from(e, CLASS_A, scratch + FIELD_3, class)
            && (e.mem.u32(class_slot) != REPLACED_A)
        {
            let object = e.mem.u32(object_slot);
            let block = super::constraint_context::component_havok_allocate(e, ARGUMENT);
            let copy = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_bab0, crate::havok::group_index_helpers::support_93_copies_the_object_and_its_records_sdk::copies_the_object_and_its_records(e,crate::word_as(block),crate::word_as(object)); registers block, object).u32();
            component_push_back_pointer(e, list, copy);
            e.mem.set_u32(object_slot, copy);
            e.mem.set_u32(class_slot, REPLACED_A);
        }
        let class = e.mem.u32(class_slot);
        if component_derives_from(e, CLASS_B, scratch + FIELD_8, class)
            && (e.mem.u32(class_slot) != REPLACED_B)
        {
            let object = e.mem.u32(object_slot);
            let block = super::constraint_context::component_havok_allocate(e, ARGUMENT_2);
            let copy = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_aa70, crate::havok::springs_and_storage::hkpstorageextendedmeshshape_object::hkp_storage_extended_mesh_shape_construct_copy(e,crate::word_as(block),crate::word_as(object)); registers block, object).u32();
            component_push_back_pointer(e, list, copy);
            e.mem.set_u32(object_slot, copy);
            e.mem.set_u32(class_slot, REPLACED_B);
            return;
        }
        let class = e.mem.u32(class_slot);
        if component_derives_from(e, CLASS_C, scratch + FIELD_8, class) {
            let object = e.mem.u32(object_slot);
            if e.mem.u8(object + FIELD_1D) == LIMIT {
                let block = super::constraint_context::component_havok_allocate(e, ARGUMENT_3);
                let copy = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_9750, crate::havok::springs_and_storage::hkpstoragesampledheightfieldshape_vector::constructor_copies_the_source_and_samples_its_heights(e,crate::word_as(block),crate::word_as(object)); registers block, object).u32();
                component_push_back_pointer(e, list, copy);
                e.mem.set_u32(object_slot, copy);
                e.mem.set_u32(class_slot, REPLACED_C);
            }
            return;
        }
        let class = e.mem.u32(class_slot);
        if component_derives_from(e, CLASS_D, scratch + FIELD_C, class) {
            let object = e.mem.u32(object_slot);
            let owner = e.mem.u32(object + FIELD_8);
            if (owner != 0) && (e.mem.u32(owner + FIELD_24) == object) {
                e.mem.set_u32(object_slot, 0);
                e.mem.set_u32(class_slot, 0);
            }
        }
    });
}

// Typed from 00cc3320
pub fn bhkmotoraction_update_unary_copy_cinfo(e: &mut Engine, this: Ptr, info: u32) {
    const FIELD_28: u32 = 0x28;
    const FIELD_8: u32 = 8;
    const FIELD_20: u32 = 0x20;
    const DEFAULT_VECTOR: u32 = 0x0126_7e30;
    const FIELD_10: u32 = 0x10;
    const FIELD_34: u32 = 0x34;
    const FIELD_24: u32 = 0x24;
    const FIELD_30: u32 = 0x30;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_67d0,
        crate::havok::unary_action::fill_cinfo(e, crate::word_as(this), crate::word_as(info))
    );
    e.mem.set_u8(info + FIELD_28, 1);
    let havok = if this.addr() != 0 {
        e.mem.u32(this.addr() + FIELD_8)
    } else {
        0
    };
    let vector = if havok != 0 {
        havok + FIELD_20
    } else {
        DEFAULT_VECTOR
    };
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_4db0,
        crate::scene::unplaced_a_004::load_four_lane_floats(
            e,
            crate::word_as(info + FIELD_10),
            crate::word_as(vector)
        )
    );
    let gain = if havok != 0 {
        engine_core::x87::x87_quiet_bits(e.mem.u32(havok + FIELD_34))
    } else {
        0u32
    };
    e.mem.set_u32(info + FIELD_24, gain);
    let spin = if havok != 0 {
        engine_core::x87::x87_quiet_bits(e.mem.u32(havok + FIELD_30))
    } else {
        0u32
    };
    e.mem.set_u32(info + FIELD_20, spin);
}

// Typed from 00cc3d60
pub fn bhk_dashpot_action_create_clone(e: &mut Engine, this: Ptr, process: u32) -> Ptr {
    const SLOT: u32 = 0xd0;
    let old = component_enter_scope(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let clone = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_3b30,
        crate::havok::operations::bhkdashpotaction_query_operator_new(e)
    ))
    .ptr::<()>();
    e.vcall(this.addr(), SLOT, &args![clone, process]);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    component_leave_scope(e, old);
    clone
}

// Typed from 00cc5f30
pub fn hk_ragdoll_limits_constraint_cinfo_clone_data(
    e: &mut Engine,
    this: Ptr,
    data: Ptr,
    info: Ptr,
) -> u32 {
    const FIELD_4: u32 = 4;
    const LIMIT: u32 = 0x20;
    const LIMIT_2: u32 = 0x80;
    const STRIDE: u32 = 4;
    const FIELD_A0: u32 = 0xa0;
    const FIELD_B0: u32 = 0xb0;
    const FIELD_B4: u32 = 0xb4;
    const FIELD_88: u32 = 0x88;
    const FIELD_8C: u32 = 0x8c;
    let source = e.mem.u32(this.addr() + FIELD_4);
    let destination = if data.addr() == 0 {
        component_new_limits_data(e)
    } else {
        data.addr()
    };
    for offset in (LIMIT..LIMIT_2).step_by(STRIDE as usize) {
        let value = e.mem.u32(source + offset);
        e.mem.set_u32(destination + offset, value);
    }
    for offset in [FIELD_A0, FIELD_B0, FIELD_B4, FIELD_88, FIELD_8C] {
        let value = engine_core::x87::x87_quiet_bits(e.mem.u32(source + offset));
        e.mem.set_u32(destination + offset, value);
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_a1b0, crate::havok::bhk_constraint::hk_constraint_cinfo_clone_data(e, crate::word_as(this), crate::word_as(destination), crate::word_as(info)); registers this, destination, info).u32()
}

// Typed from 00cc6830
pub fn hk_ragdoll_constraint_cinfo_clone_data(
    e: &mut Engine,
    this: Ptr,
    target: u32,
    options: u32,
) {
    const FIELD_4: u32 = 4;
    const LIMIT: u32 = 0x20;
    const LIMIT_2: u32 = 0xa0;
    const STRIDE: u32 = 4;
    const FIELD_11C: u32 = 0x11c;
    const FIELD_12C: u32 = 0x12c;
    const FIELD_130: u32 = 0x130;
    const FIELD_104: u32 = 0x104;
    const FIELD_108: u32 = 0x108;
    const FIELD_F8: u32 = 0xf8;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0xc;
    const FIELD_A2: u32 = 0xa2;
    let source = e.mem.u32(this.addr() + FIELD_4);
    let target = if target == 0 {
        component_new_constraint_data(e)
    } else {
        target
    };
    for offset in (LIMIT..LIMIT_2).step_by(STRIDE as usize) {
        let word = e.mem.u32(source + offset);
        e.mem.set_u32(target + offset, word);
    }
    for offset in [FIELD_11C, FIELD_12C, FIELD_130, FIELD_104, FIELD_108] {
        let word = engine_core::x87::x87_quiet_bits(e.mem.u32(source + offset));
        e.mem.set_u32(target + offset, word);
    }
    let friction = engine_core::x87::x87_quiet_bits(e.mem.u32(source + FIELD_F8));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_e9f0,
        crate::havok::ragdoll::ragdoll_set_max_friction_torque(
            e,
            crate::word_as(target),
            crate::word_as(friction)
        )
    );
    let scale = engine_core::x87::x87_quiet(f32::from_bits(e.mem.u32(options + FIELD_10)));
    if scale != 1.0f32 {
        e.inline_helper()
            .call(0x00cb_d9e0, &args![scale, Ptr::<()>::new(target)]);
    }
    let motor = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_ea20,
        crate::havok::ragdoll::ragdoll_get_twist_motor(e, crate::word_as(source))
    )
    .addr();
    if motor != 0 {
        let copy = e.vcall(motor, SLOT, &args![]).u32();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cd_ea70,
            crate::havok::ragdoll::ragdoll_set_twist_motor(
                e,
                crate::word_as(target),
                crate::word_as(copy)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cd_eab0,
            crate::havok::ragdoll::ragdoll_set_plane_motor(
                e,
                crate::word_as(target),
                crate::word_as(copy)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cd_ea90,
            crate::havok::ragdoll::ragdoll_set_cone_motor(
                e,
                crate::word_as(target),
                crate::word_as(copy)
            )
        );
        e.call(0x00c9_05b0, &args![copy]);
        let flag = e.mem.u8(source + FIELD_A2);
        e.mem.set_u8(target + FIELD_A2, flag);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_a1b0,
        crate::havok::bhk_constraint::hk_constraint_cinfo_clone_data(
            e,
            crate::word_as(this),
            crate::word_as(target),
            crate::word_as(options)
        )
    );
}

// Typed from 00cc85b0
pub fn hk_hinge_limits_constraint_cinfo_clone_data(
    e: &mut Engine,
    this: Ptr,
    data: u32,
    context: u32,
) -> u32 {
    const FIELD_4: u32 = 4;
    const DATA_SIZE: u32 = 0xa0;
    const LIMIT: u32 = 0x20;
    const LIMIT_2: u32 = 0x80;
    const STRIDE: u32 = 4;
    const FIELD_84: u32 = 0x84;
    const FIELD_88: u32 = 0x88;
    let (word, saved) = super::actions::enter_scope(e);
    let source = e.mem.u32(this.addr() + FIELD_4);
    let data = if data == 0 {
        let block = super::constraint_context::component_havok_allocate(e, DATA_SIZE);
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d5_2fc0,
            crate::havok::collision_agents::hkp_hinge_limits_data_construct(
                e,
                crate::word_as(block)
            )
        ))
        .ptr::<()>()
        .addr()
    } else {
        data
    };
    for offset in (LIMIT..LIMIT_2).step_by(STRIDE as usize) {
        let value = e.mem.u32(source + offset);
        e.mem.set_u32(data + offset, value);
    }
    for offset in [FIELD_84, FIELD_88] {
        let value = engine_core::x87::x87_quiet_bits(e.mem.u32(source + offset));
        e.mem.set_u32(data + offset, value);
    }
    let result = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_a1b0, crate::havok::bhk_constraint::hk_constraint_cinfo_clone_data(e, crate::word_as(this), crate::word_as(data), crate::word_as(context)); registers this, data, context).u32();
    e.mem.set_u32(word, saved);
    result
}

// Typed from 00cc9df0
pub fn bhk_mopp_bv_tree_shape_copy_cinfo(e: &mut Engine, this: Ptr, info: u32) {
    const FIELD_8: u32 = 8;
    const FIELD_40: u32 = 0x40;
    const FIELD_14: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_4e10,
        crate::havok::bv_tree_shape::bhk_bv_tree_shape_copy_cinfo(
            e,
            crate::word_as(this),
            crate::word_as(info)
        )
    );
    let me = this.addr();
    let shape = if me != 0 {
        e.mem.u32(me + FIELD_8)
    } else {
        0u32
    };
    let code = if shape != 0 {
        e.mem.u32(shape + FIELD_40)
    } else {
        0u32
    };
    e.mem.set_u32(info + FIELD_8, code);
    if ((shape != 0) && (e.mem.u32(shape + FIELD_14) != 0)) && (e.mem.u32(shape + FIELD_40) != 0) {
        let source = e.mem.u32(shape + FIELD_14);
        let numerator = engine_core::x87::x87_quiet_bits(e.mem.u32(source + FIELD_10));
        let denominator = engine_core::x87::x87_quiet_bits(e.mem.u32(code + FIELD_10));
        let ratio = (x87_step(f64::from(f32::from_bits(numerator)))
            / f64::from(f32::from_bits(denominator)))
        .value();
        e.mem
            .set_u32(info + FIELD_C, (crate::native::to_float(ratio)).to_bits());
    }
}

// Typed from 00cd1d80
pub fn hkvisualdebugger_update_array_reserve(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: i32,
    remove_count: i32,
    source: u32,
    insert_count: i32,
) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const ARGUMENT: u32 = 4;
    const STRIDE: u32 = 4;
    const STEP: u32 = 4;
    let size = e.mem.i32(this.addr() + FIELD_4);
    let tail_count = size.wrapping_sub(index).wrapping_sub(remove_count);
    let new_size = size.wrapping_sub(remove_count).wrapping_add(insert_count);
    let capacity = i32::from_ne_bytes(((e.mem.u32(this.addr() + FIELD_8)) & MASK).to_ne_bytes());
    if capacity < new_size {
        let doubled = capacity.wrapping_add(capacity);
        let count = if new_size < doubled {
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
                crate::word_as(count),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let data = e.mem.u32(this.addr());
    let source_start = data.wrapping_add(
        (u32::from_ne_bytes(index.wrapping_add(remove_count).to_ne_bytes())).wrapping_mul(STRIDE),
    );
    let destination = data.wrapping_add(
        (u32::from_ne_bytes(index.wrapping_add(insert_count).to_ne_bytes())).wrapping_mul(STRIDE),
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_cc70,
        crate::havok::collision_agents::hk_mem_util_mem_move(
            e,
            crate::word_as(destination),
            crate::word_as(source_start),
            crate::word_as((u32::from_ne_bytes(tail_count.to_ne_bytes())).wrapping_mul(STRIDE))
        )
    );
    let mut target = e
        .mem
        .u32(this.addr())
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE));
    let mut from = source;
    let mut remaining = insert_count;
    while remaining > 0 {
        let word = e.mem.u32(from);
        e.mem.set_u32(target, word);
        target = target.wrapping_add(STEP);
        from = from.wrapping_add(STEP);
        remaining -= 1;
    }
    e.mem.set_i32(this.addr() + FIELD_4, new_size);
}

// Typed from 00cd4cc0
pub fn hk_matrix3_set_cross_skew_symmetric(e: &mut Engine, this: Ptr, vector: Ptr) {
    const ZERO_F32: u32 = 0x0101_1d78;
    const NEGATIVE_ZERO_F32: u32 = 0x010c_4990;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const FIELD_20: u32 = 0x20;
    let zero = e.mem.f32(ZERO_F32);
    let negative = e.mem.f32(NEGATIVE_ZERO_F32);
    let x = e.mem.f32(vector.addr());
    let y = e.mem.f32(vector.addr() + FIELD_4);
    let z = e.mem.f32(vector.addr() + FIELD_8);
    super::sdk::store4(e, this.addr(), [zero, z, negative - y, zero]);
    super::sdk::store4(e, this.addr() + FIELD_10, [negative - z, zero, x, zero]);
    super::sdk::store4(e, this.addr() + FIELD_20, [y, negative - x, zero, zero]);
}

// Typed from 00cd8060
pub fn hkp_sphere_shape_get_supporting_vertex_impl(
    e: &mut Engine,
    _this: Ptr,
    _direction: Ptr,
    out: Ptr,
) {
    super::sdk::store4(e, out.addr(), [0.0f32; 4]);
}

// Typed from 00cd80c0
pub fn hkp_sphere_shape_get_centre_impl(e: &mut Engine, _this: Ptr, out: Ptr) {
    super::sdk::store4(e, out.addr(), [0.0f32; 4]);
}

// Typed from 00cd80e0
pub fn hkp_sphere_shape_get_first_vertex(e: &mut Engine, _this: Ptr, out: Ptr) {
    super::sdk::store4(e, out.addr(), [0.0f32; 4]);
}

// Typed from 00cd8140
pub fn hkp_sphere_shape_get_collision_spheres_impl(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const M_RADIUS: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    super::sdk::store4(e, out.addr(), [0.0f32; 4]);
    let radius = e.mem.f32(this.byte_add(M_RADIUS).addr());
    e.mem
        .set_f32(out.addr() + FIELD_C, engine_core::x87::x87_quiet(radius));
    out
}

// Typed from 00cdd480
pub fn hkaskeletonutils_update_interpolate(
    e: &mut Engine,
    count: u32,
    from_a: u32,
    from_b: u32,
    weights: u32,
    out: u32,
) {
    const STRIDE: u32 = 4;
    const STRIDE_2: u32 = 0x30;
    const FRAME_BYTES: u32 = 0x10;
    for i in 0..count {
        let weight = e.mem.u32(weights.wrapping_add(i.wrapping_mul(STRIDE)));
        let offset = i.wrapping_mul(STRIDE_2);
        e.with_stack(FRAME_BYTES, |e, vector| {
            super::sdk::store4(e, vector.addr(), ([weight, 0, 0, 0]).map(f32::from_bits));
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cd_e740,
                crate::havok::animation_tracks::interpolate_transform(
                    e,
                    crate::word_as(from_a.wrapping_add(offset)),
                    crate::word_as(from_b.wrapping_add(offset)),
                    crate::word_as(vector.addr()),
                    crate::word_as(out.wrapping_add(offset))
                )
            );
        });
    }
}

// Typed from 00cdd4f0
pub fn hkaskeletonutils_update_interpolate_2(
    e: &mut Engine,
    count: u32,
    from_a: u32,
    from_b: u32,
    weight: f32,
    out: u32,
) {
    const FRAME_BYTES: u32 = 0x10;
    const STRIDE: u32 = 0x30;
    e.with_stack(FRAME_BYTES, |e, vector| {
        super::sdk::store4(
            e,
            vector.addr(),
            ([weight.to_bits(), 0, 0, 0]).map(f32::from_bits),
        );
        for i in 0..count {
            let offset = i.wrapping_mul(STRIDE);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cd_e740,
                crate::havok::animation_tracks::interpolate_transform(
                    e,
                    crate::word_as(from_a.wrapping_add(offset)),
                    crate::word_as(from_b.wrapping_add(offset)),
                    crate::word_as(vector.addr()),
                    crate::word_as(out.wrapping_add(offset))
                )
            );
        }
    });
}

// Typed from 00cdd550
pub fn hkaskeletonutils_update_interpolate_3(
    e: &mut Engine,
    count: u32,
    indices: u32,
    from_a: u32,
    from_b: u32,
    weight: f32,
    out: u32,
) {
    const FRAME_BYTES: u32 = 0x10;
    const STRIDE: u32 = 2;
    const TRANSFORM_SIZE: i32 = 0x30;
    e.with_stack(FRAME_BYTES, |e, vector| {
        super::sdk::store4(
            e,
            vector.addr(),
            ([weight.to_bits(), 0, 0, 0]).map(f32::from_bits),
        );
        for i in 0..count {
            let index = e.mem.i16(indices.wrapping_add(i.wrapping_mul(STRIDE)));
            let offset = {
                let transform_at_index = i32::from(index);
                0u32.wrapping_add(u32::from_ne_bytes(
                    transform_at_index
                        .wrapping_mul(TRANSFORM_SIZE)
                        .to_ne_bytes(),
                ))
            };
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cd_e740,
                crate::havok::animation_tracks::interpolate_transform(
                    e,
                    crate::word_as(from_a.wrapping_add(offset)),
                    crate::word_as(from_b.wrapping_add(offset)),
                    crate::word_as(vector.addr()),
                    crate::word_as(out.wrapping_add(offset))
                )
            );
        }
    });
}

// Typed from 00cde3d0
pub fn hka_skeleton_utils_get_bone_chain(
    e: &mut Engine,
    found: u32,
    skeleton: Ptr,
    stop: u32,
    start: u32,
    chain: u32,
) -> u32 {
    const FRAME_BYTES: u32 = 8;
    const FIELD_4: u32 = 4;
    const MASK: u32 = 0xffff;
    const FIELD_10: u32 = 0x10;
    let skeleton = skeleton.addr();
    e.with_stack(FRAME_BYTES, |e, slots| {
        let start_slot = slots.addr();
        let stop_slot = slots.addr() + FIELD_4;
        e.mem.set_u32(stop_slot, stop);
        let mut bone = start & MASK;
        e.mem.set_u32(start_slot, bone);
        if (i16::from_ne_bytes(
            u16::from_le_bytes([bone.to_le_bytes()[0], bone.to_le_bytes()[1]]).to_ne_bytes(),
        )) > 0
        {
            loop {
                if u16::from_le_bytes([bone.to_le_bytes()[0], bone.to_le_bytes()[1]])
                    == u16::from_le_bytes([stop.to_le_bytes()[0], stop.to_le_bytes()[1]])
                {
                    break;
                }
                let router = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c8_5750,
                    crate::havok::agents::memory_router(e)
                );
                let allocator = e.mem.u32(router + FIELD_10);
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00cd_e940,
                    crate::dispatch::forward::hkaskeletonutils_forward_array_insert(
                        e,
                        crate::word_as(chain),
                        crate::word_as(allocator),
                        0u32,
                        crate::word_as(start_slot)
                    )
                );
                bone = u32::from(component_parent_word(e, skeleton, {
                    let value = u16::from_le_bytes([bone.to_le_bytes()[0], bone.to_le_bytes()[1]]);
                    i32::from(i16::from_ne_bytes(value.to_ne_bytes()))
                }));
                e.mem.set_u32(start_slot, bone);
                if (i16::from_ne_bytes(
                    u16::from_le_bytes([bone.to_le_bytes()[0], bone.to_le_bytes()[1]])
                        .to_ne_bytes(),
                )) <= 0
                {
                    break;
                }
            }
        }
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00cd_e940,
            crate::dispatch::forward::hkaskeletonutils_forward_array_insert(
                e,
                crate::word_as(chain),
                crate::word_as(allocator),
                0u32,
                crate::word_as(stop_slot)
            )
        );
        e.mem.set_u8(
            found,
            u8::from(
                i16::from_ne_bytes(
                    u16::from_le_bytes([bone.to_le_bytes()[0], bone.to_le_bytes()[1]])
                        .to_ne_bytes(),
                ) >= 0,
            ),
        );
    });
    found
}

// Typed from 00cde880
pub fn hk_array_update_array_reserve(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: i32,
    remove: i32,
    source: u32,
    insert: i32,
) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const ARGUMENT: u32 = 2;
    const STRIDE: i32 = 2;
    const STRIDE_2: u32 = 2;
    const STEP: u32 = 2;
    let base = this.addr();
    let size = e.mem.i32(base + FIELD_4);
    let tail = size.wrapping_sub(index).wrapping_sub(remove);
    let new_size = size.wrapping_sub(remove).wrapping_add(insert);
    let capacity = i32::from_ne_bytes((e.mem.u32(base + FIELD_8) & CAPACITY_MASK).to_ne_bytes());
    if capacity < new_size {
        let mut wanted = capacity.wrapping_add(capacity);
        if new_size >= wanted {
            wanted = new_size;
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(this),
                crate::word_as(wanted),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let data = e.mem.u32(base);
    let after_insert = data.wrapping_add(u32::from_ne_bytes(
        index
            .wrapping_add(insert)
            .wrapping_mul(STRIDE)
            .to_ne_bytes(),
    ));
    let after_remove = data.wrapping_add(u32::from_ne_bytes(
        index
            .wrapping_add(remove)
            .wrapping_mul(STRIDE)
            .to_ne_bytes(),
    ));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_cc70,
        crate::havok::collision_agents::hk_mem_util_mem_move(
            e,
            crate::word_as(after_insert),
            crate::word_as(after_remove),
            crate::word_as(tail.wrapping_mul(STRIDE))
        )
    );
    let mut destination = e
        .mem
        .u32(base)
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE_2));
    let mut from = source;
    let mut remaining = insert;
    if remaining > 0 {
        loop {
            let word = e.mem.u16(from);
            e.mem.set_u16(destination, word);
            destination = destination.wrapping_add(STEP);
            from = from.wrapping_add(STEP);
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
    e.mem.set_i32(base + FIELD_4, new_size);
}

// Typed from 00ce50b0
pub fn hkqstransform_update_rotation_set(e: &mut Engine, this: Ptr, transform: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_30: u32 = 0x30;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_2d90,
        crate::havok::maths::rotation_from_quaternion(
            e,
            crate::word_as(transform),
            crate::word_as(this.addr() + FIELD_10)
        )
    );
    let translation = super::sdk::load4(e, this.addr());
    super::sdk::store4(e, transform.addr() + FIELD_30, translation);
}

// Typed from 00ce51f0
pub fn hk_matrix3_update_build_matrix(e: &mut Engine, this: Ptr, out: Ptr) {
    const FRAME_BYTES: u32 = 0x30;
    const FIELD_10: u32 = 0x10;
    const SOURCE: u32 = 0x20;
    const SOURCE_2: u32 = 0x24;
    const SOURCE_3: u32 = 0x28;
    const COUNT: u32 = 4;
    const VALUE_2: u32 = 0x10;
    const VALUE_3: u32 = 4;
    const FRAME_BYTES_2: u32 = 0x40;
    const COUNT_2: u32 = 3;
    const FIELD_30: u32 = 0x30;
    let base = this.addr();
    e.with_stack(FRAME_BYTES, |e, rotation| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(
                e,
                crate::word_as(rotation),
                crate::word_as(base + FIELD_10)
            )
        );
        e.with_stack(FRAME_BYTES, |e, scale| {
            for (row, source) in (0u32..).zip([SOURCE, SOURCE_2, SOURCE_3]) {
                for lane in 0..COUNT {
                    e.mem
                        .set_u32((scale.addr() + VALUE_2 * row) + VALUE_3 * lane, 0);
                }
                let bits = engine_core::x87::x87_quiet_bits(e.mem.u32(base + source));
                e.mem
                    .set_u32((scale.addr() + VALUE_2 * row) + VALUE_3 * row, bits);
            }
            e.with_stack(FRAME_BYTES, |e, product| {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_55b0, crate::havok::matrix_and_memory_ops::hkmatrix3_dispatch::hk_matrix3_set_mul_ov2(e,crate::word_as(product),crate::word_as(rotation),crate::word_as(scale)));
                e.with_stack(FRAME_BYTES_2, |e, transform| {
                    for row in 0..COUNT_2 {
                        super::capsule_triangle_agent::copy_vec(
                            e,
                            product.addr() + VALUE_2 * row,
                            transform.addr() + VALUE_2 * row,
                        );
                    }
                    super::capsule_triangle_agent::copy_vec(e, base, transform.addr() + FIELD_30);
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_2050, crate::havok::runtime_helpers::support_90_matrix_copy_masks_the_fourth_lane_of_three_rows_and_sets_the_last_word_object::matrix_copy_masks_the_fourth_lane_of_three_rows_and_sets_the_last_word(e,crate::word_as(transform),crate::word_as(out)));
                });
            });
        });
    });
}

// Typed from 00ce5290
pub fn hk_math_util_initialize(e: &mut Engine, this: Ptr, out: Ptr, input: Ptr) -> Ptr {
    const FRAME_BYTES: u32 = 0xf0;
    const COUNT: u32 = 3;
    const VALUE: u32 = 0x10;
    const FIELD_31: u32 = 0x31;
    let base = this.addr();
    e.with_stack(FRAME_BYTES, |e, result| {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_2e90, crate::havok::matrix_and_memory_ops::hkmathutil_callback::hk_math_util_decompose_4x4_col_transform(e,crate::word_as(input),crate::word_as(result)));
        for row in 0..COUNT {
            super::capsule_triangle_agent::copy_vec(
                e,
                result.addr() + VALUE * row,
                base + VALUE * row,
            );
        }
        let flag = e.mem.u8(result.addr() + FIELD_31);
        e.mem.set_u8(out.addr(), u8::from(flag == 0));
    });
    out
}

// Typed from 00ce5310
pub fn hk_array_initialize_offset(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const NOT_OWNED: u32 = 0x8000_0000;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const FIELD_60: u32 = 0x60;
    const COUNT: u32 = 4;
    const FIELD_30: u32 = 0x30;
    const VALUE: u32 = 4;
    const UNIT_W_VECTOR: u32 = 0x010c_71b0;
    const FIELD_40: u32 = 0x40;
    const ONE: u32 = 0x0101_2068;
    const FIELD_50: u32 = 0x50;
    let base = this.addr();
    for (offset, word) in [
        (FIELD_0, 0),
        (FIELD_4, 0),
        (FIELD_8, 0),
        (FIELD_C, 0),
        (FIELD_10, NOT_OWNED),
        (FIELD_14, 0),
        (FIELD_18, 0),
        (FIELD_1C, NOT_OWNED),
        (FIELD_20, 0),
        (FIELD_24, 0),
        (FIELD_28, NOT_OWNED),
    ] {
        e.mem.set_u32(base + offset, word);
    }
    e.mem.set_u8(base + FIELD_60, 1);
    for lane in 0..COUNT {
        e.mem.set_u32((base + FIELD_30) + VALUE * lane, 0);
    }
    super::capsule_triangle_agent::copy_vec(e, UNIT_W_VECTOR, base + FIELD_40);
    let one = e.mem.u32(ONE);
    for lane in 0..COUNT {
        e.mem.set_u32((base + FIELD_50) + VALUE * lane, one);
    }
    this
}

// Typed from 00ce5430
pub fn hkaskeletonmapperutils_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_2: u32 = 2;
    const FIELD_6: u32 = 6;
    const FIELD_10: u32 = 0x10;
    const FIELD_40: u32 = 0x40;
    let at = this.addr();
    e.mem.set_u16(at, 0);
    e.mem.set_u16(at + FIELD_4, 0);
    e.mem.set_u16(at + FIELD_2, 0);
    e.mem.set_u16(at + FIELD_6, 0);
    component_store_identity_transform(e, at + FIELD_10);
    component_store_identity_transform(e, at + FIELD_40);
    this
}

// Typed from 00ceba60
pub fn hkp_inertia_tensor_computer_compute_sphere_volume_mass_properties(
    e: &mut Engine,
    radius: f32,
    mass: f32,
    out: Ptr,
) -> u32 {
    const SPHERE_MOMENT_FACTOR: u32 = 0x0102_90c0;
    const SPHERE_VOLUME_FACTOR: u32 = 0x010c_bf40;
    const COUNT: u32 = 3;
    const INERTIA: u32 = 0x20;
    const VALUE: u32 = 0x10;
    const CENTRE: u32 = 0x10;
    const DIAGONAL: u32 = 0x20;
    const DIAGONAL_2: u32 = 0x34;
    const DIAGONAL_3: u32 = 0x48;
    const VOLUME: u32 = 0;
    const MASS: u32 = 4;
    if (mass <= 0.0f32) || (radius <= 0.0f32) {
        return 1;
    }
    let out = out.addr();
    let (r, m) = (f64::from(radius), f64::from(mass));
    let moment = (((x87_step(r) * m) * r) * e.mem.f64(SPHERE_MOMENT_FACTOR)).value();
    let volume = (((x87_step(r) * e.mem.f64(SPHERE_VOLUME_FACTOR)) * r) * r).value();
    for row in 0..COUNT {
        component_zero_vector(e, (out + INERTIA) + VALUE * row);
    }
    component_zero_vector(e, out + CENTRE);
    for diagonal in [DIAGONAL, DIAGONAL_2, DIAGONAL_3] {
        {
            let addr = out + diagonal;
            e.mem.set_f32(addr, crate::native::to_float(moment))
        };
    }
    {
        let addr = out + VOLUME;
        e.mem.set_f32(addr, crate::native::to_float(volume))
    };
    e.mem.set_f32(out + MASS, engine_core::x87::x87_quiet(mass));
    0
}

// Typed from 00cebdb0
pub fn hkpinertiatensorcomputer_initialize_offset(e: &mut Engine, source: Ptr, destination: Ptr) {
    const FIELD_90: u32 = 0x90;
    const FIELD_4: u32 = 4;
    const FROM: u32 = 0x10;
    const TO: u32 = 0x80;
    const FROM_2: u32 = 0x20;
    const TO_2: u32 = 0x50;
    const FROM_3: u32 = 0x30;
    const TO_3: u32 = 0x60;
    const FROM_4: u32 = 0x40;
    const TO_4: u32 = 0x70;
    let (s, d) = (source.addr(), destination.addr());
    e.mem.set_f32(
        d + FIELD_90,
        engine_core::x87::x87_quiet(e.mem.f32(s + FIELD_4)),
    );
    for (from, to) in [(FROM, TO), (FROM_2, TO_2), (FROM_3, TO_3), (FROM_4, TO_4)] {
        super::capsule_triangle_agent::copy_vec(e, s + from, d + to);
    }
}

// Typed from 00ceccf0
pub fn hkp_inertia_tensor_computer_compute_sphere_surface_mass_properties(
    e: &mut Engine,
    radius: f32,
    mass: f32,
    thickness: f32,
    out: Ptr,
) -> u32 {
    const SPHERE_VOLUME_FACTOR: u32 = 0x010c_bf40;
    const FRAME_BYTES: u32 = 0xa0;
    const FIELD_50: u32 = 0x50;
    if ((mass <= 0.0f32) || (thickness >= radius)) || (thickness <= 0.0f32) {
        return 1;
    }
    let out = out.addr();
    let inner = crate::native::to_float(f64::from(radius) - f64::from(thickness));
    let factor = e.mem.f64(SPHERE_VOLUME_FACTOR);
    let r = f64::from(radius);
    let t = f64::from(inner);
    let outer_volume = (((x87_step(r) * factor) * r) * r).single();
    let inner_volume = (((x87_step(factor) * t) * t) * t).single();
    e.with_stack(FRAME_BYTES, |e, frame| {
        let (outer, hollow) = (frame.addr(), frame.addr() + FIELD_50);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ce_ba60,
            crate::havok::inertia_vectors::hkp_inertia_tensor_computer_compute_sphere_volume_mass_properties(
                e,
                crate::word_as(radius),
                crate::word_as(outer_volume),
                crate::word_as(Ptr::<()>::new(outer))
            ); inline);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ce_ba60,
            crate::havok::inertia_vectors::hkp_inertia_tensor_computer_compute_sphere_volume_mass_properties(
                e,
                crate::word_as(inner),
                crate::word_as(inner_volume),
                crate::word_as(Ptr::<()>::new(hollow))
            ); inline);
        component_subtract_record(e, outer, hollow, out);
        let scale = (x87_step(f64::from(mass)) / (x87_step(f64::from(outer_volume)) - f64::from(inner_volume))).single();
        e.inline_helper().call(0x00ce_bfd0, &args![Ptr::<()>::new(out), scale]);
    });
    0
}

// Typed from 00ced310
pub fn hkpinertiatensorcomputer_initialize_offset_2(e: &mut Engine, matrix: Ptr) {
    const FIELD_14: u32 = 0x14;
    const FIELD_28: u32 = 0x28;
    const COUNT: u32 = 3;
    const VALUE: u32 = 0x10;
    const DIAGONAL: u32 = 0x14;
    const DIAGONAL_2: u32 = 0x28;
    let m = matrix.addr();
    let first = engine_core::x87::x87_quiet(e.mem.f32(m));
    let second = engine_core::x87::x87_quiet(e.mem.f32(m + FIELD_14));
    let larger = if second < first { first } else { second };
    let third = engine_core::x87::x87_quiet(e.mem.f32(m + FIELD_28));
    let largest = if third < larger { larger } else { third };
    for row in 0..COUNT {
        component_zero_vector(e, m + VALUE * row);
    }
    for diagonal in [0, DIAGONAL, DIAGONAL_2] {
        e.mem.set_f32(m + diagonal, largest);
    }
}

// Typed from 00cf07a0
pub fn hkp_inertia_tensor_computer_set_shape_volume_mass_properties(
    e: &mut Engine,
    shape: Ptr,
    mass: f32,
    cinfo: Ptr,
) {
    const FRAME_BYTES: u32 = 0x50;
    const FIELD_90: u32 = 0x90;
    const MASS: u32 = 4;
    const CENTRE: u32 = 0x10;
    const FIELD_80: u32 = 0x80;
    const COUNT: u32 = 3;
    const INERTIA: u32 = 0x20;
    const VALUE: u32 = 0x10;
    const FIELD_50: u32 = 0x50;
    let cinfo = cinfo.addr();
    e.with_stack(FRAME_BYTES, |e, frame| {
        let record = frame.addr();
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_0690, crate::havok::mesh_geometry::hkp_inertia_tensor_computer_compute_shape_volume_mass_properties(e, crate::word_as(shape), crate::word_as(engine_core::x87::x87_quiet(mass)), crate::word_as(Ptr::<()>::new(record))); inline);
        e.mem.set_f32(
            cinfo + FIELD_90,
            engine_core::x87::x87_quiet(e.mem.f32(record + MASS)),
        );
        super::capsule_triangle_agent::copy_vec(e, record + CENTRE, cinfo + FIELD_80);
        for row in 0..COUNT {
            super::capsule_triangle_agent::copy_vec(
                e,
                (record + INERTIA) + VALUE * row,
                (cinfo + FIELD_50) + VALUE * row,
            );
        }
    });
}

// Typed from 00cf0820
pub fn hkpinertiatensorcomputer_initialize_volume(e: &mut Engine, this: Ptr, source: Ptr) {
    const VOLUME: u32 = 0;
    const MASS: u32 = 4;
    const CENTRE: u32 = 0x10;
    const INERTIA: u32 = 0x20;
    const FIELD_10: u32 = 0x10;
    const FIELD_20: u32 = 0x20;
    let (this, source) = (this.addr(), source.addr());
    e.mem.set_f32(
        this + VOLUME,
        engine_core::x87::x87_quiet(e.mem.f32(source + VOLUME)),
    );
    e.mem.set_f32(
        this + MASS,
        engine_core::x87::x87_quiet(e.mem.f32(source + MASS)),
    );
    for offset in [CENTRE, INERTIA, INERTIA + FIELD_10, INERTIA + FIELD_20] {
        super::capsule_triangle_agent::copy_vec(e, source + offset, this + offset);
    }
}

// Typed from 00cf2470
pub fn hkp_aabb_phantom_calc_aabb(e: &mut Engine, this: Ptr, out: Ptr) {
    const FIELD_B0: u32 = 0xb0;
    const FIELD_C0: u32 = 0xc0;
    const FIELD_10: u32 = 0x10;
    super::capsule_triangle_agent::copy_vec(e, this.addr() + FIELD_B0, out.addr());
    super::capsule_triangle_agent::copy_vec(e, this.addr() + FIELD_C0, out.addr() + FIELD_10);
}

// Typed from 00cf24a0
pub fn hkp_aabb_phantom_set_aabb(e: &mut Engine, this: Ptr, aabb: Ptr) {
    const FIELD_B0: u32 = 0xb0;
    const FIELD_10: u32 = 0x10;
    let own = this.addr() + FIELD_B0;
    super::capsule_triangle_agent::copy_vec(e, aabb.addr(), own);
    super::capsule_triangle_agent::copy_vec(e, aabb.addr() + FIELD_10, own + FIELD_10);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_7ec0,
        crate::havok::physics_context::hkpphantom_service::hkp_phantom_update_broad_phase(
            e,
            crate::word_as(this),
            crate::word_as(own)
        )
    );
}

// Typed from 00cf2cb0
pub fn hkp_aabb_phantom_construct(e: &mut Engine, this: Ptr, aabb: Ptr, user_data: u32) -> Ptr {
    const ARGUMENT: u32 = 2;
    const ARRAY: u32 = 0x8c;
    const ARRAY_2: u32 = 0x98;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_10: u32 = 0x10;
    const AABB_PHANTOM_VTABLE: u32 = 0x010c_c004;
    const FIELD_D0: u32 = 0xd0;
    const FIELD_D4: u32 = 0xd4;
    const FIELD_D8: u32 = 0xd8;
    const FIELD_DC: u32 = 0xdc;
    const FIELD_B0: u32 = 0xb0;
    const FIELD_C0: u32 = 0xc0;
    const FIELD_2C: u32 = 0x2c;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_2ce0,
        crate::havok::methods::hkp_world_object_construct(
            e,
            crate::word_as(this),
            engine_core::Ptr::new(0),
            crate::word_as(ARGUMENT)
        )
    );
    let base = this.addr();
    for array in [ARRAY, ARRAY_2] {
        e.mem.set_u32(base + array, 0);
        e.mem.set_u32((base + array) + FIELD_4, 0);
        e.mem.set_u32((base + array) + FIELD_8, RECORD);
    }
    let collidable = base + FIELD_10;
    e.mem.set_u8(
        collidable + FIELD_10,
        (base.to_le_bytes()[0]).wrapping_sub(collidable.to_le_bytes()[0]),
    );
    e.mem.set_u32(base, AABB_PHANTOM_VTABLE);
    e.mem.set_u32(base + FIELD_D0, 0);
    e.mem.set_u32(base + FIELD_D4, 0);
    e.mem.set_u32(base + FIELD_D8, RECORD);
    e.mem.set_u8(base + FIELD_DC, 0);
    super::capsule_triangle_agent::copy_vec(e, aabb.addr(), base + FIELD_B0);
    super::capsule_triangle_agent::copy_vec(e, aabb.addr() + FIELD_10, base + FIELD_C0);
    e.mem.set_u32(base + FIELD_2C, user_data);
    this
}

// Typed from 00cf3c90
pub fn transform_pivots(e: &mut Engine, this: Ptr, first_out: Ptr, second_out: Ptr) {
    const FIELD_C: u32 = 0xc;
    const FRAME_BYTES: u32 = 0x20;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    let data = e.mem.u32(this.addr() + FIELD_C);
    e.with_stack(FRAME_BYTES, |e, vectors| {
        let first = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_4ca0, crate::havok::axis_selection_helpers::support_96_locators_follow_both_kinds_of_wrapper_sdk::locators_follow_both_kinds_of_wrapper(e,crate::word_as(data)); registers data).u32();
        super::capsule_triangle_agent::copy_vec(e, first, vectors.addr());
        let second = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_4d30, crate::havok::axis_selection_helpers::support_96_locators_follow_both_kinds_of_wrapper_state::locators_follow_both_kinds_of_wrapper(e,crate::word_as(data)); registers data).u32();
        super::capsule_triangle_agent::copy_vec(e, second, vectors.addr() + FIELD_10);
        let first_entity = e.mem.u32(this.addr() + FIELD_14);
        let second_entity = e.mem.u32(this.addr() + FIELD_18);
        let second_transform = e.mem.u32(second_entity + FIELD_18);
        let first_transform = e.mem.u32(first_entity + FIELD_18);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                crate::word_as(first_out),
                crate::word_as(first_transform),
                crate::word_as(vectors)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                crate::word_as(second_out),
                crate::word_as(second_transform),
                crate::word_as(vectors.addr() + FIELD_10)
            )
        );
    });
}

// Typed from 00cf40b0
pub fn destruct_instance(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x010c_c040;
    const SLOT: u32 = 0x14;
    const SLOT_2: u32 = 0x18;
    const FIELD_10: u32 = 0x10;
    const LIMIT: u16 = 0x17;
    const FIELD_14: u32 = 0x14;
    const SLOT_3: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_28: u32 = 0x28;
    const FIELD_26: u32 = 0x26;
    const MASK: u32 = 0x8000;
    const FIELD_20: u32 = 0x20;
    const MASK_2: u32 = 0x3fff;
    const STEP: u32 = 4;
    const RECORD_2: u32 = 0x0102_e388;
    let at = this.addr();
    e.mem.set_u32(at, RECORD);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_5ef0,
        crate::havok::listeners::constraint_deleted(e, crate::word_as(this))
    );
    for slot in [SLOT, SLOT_2] {
        let entity = e.mem.u32(at + slot);
        if entity != 0 {
            e.call(0x00c9_05b0, &args![entity]);
        }
    }
    let mut block = e.mem.u32(at + FIELD_10);
    if (block != 0) && (e.mem.u16(block) >= LIMIT) {
        loop {
            let current = block;
            block = e.mem.u32(current + FIELD_14);
            let size = u32::from(e.mem.u16(current + FIELD_10));
            let allocator = component_allocator(e);
            e.vcall(allocator, SLOT_3, &args![current, size]);
            if e.mem.u16(block) < LIMIT {
                break;
            }
        }
    }
    let data = e.mem.u32(at + FIELD_C);
    if data != 0 {
        e.call(0x00c9_05b0, &args![data]);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(at + FIELD_28))
    );
    let capacity = u32::from(e.mem.u16(at + FIELD_26));
    if (capacity & MASK) == 0 {
        let array = e.mem.u32(at + FIELD_20);
        let allocator = component_allocator(e);
        e.vcall(allocator, SLOT_3, &args![array, (capacity & MASK_2) * STEP]);
    }
    e.mem.set_u32(at, RECORD_2);
}

// Typed from 00cf5f80
pub fn initialize_offset(e: &mut Engine, this: Ptr, source: Ptr) {
    const FIELD_4: u32 = 4;
    const FIELD_90: u32 = 0x90;
    const FIELD_20: u32 = 0x20;
    const FIELD_50: u32 = 0x50;
    const FIELD_30: u32 = 0x30;
    const FIELD_60: u32 = 0x60;
    const FIELD_40: u32 = 0x40;
    const FIELD_70: u32 = 0x70;
    const FIELD_10: u32 = 0x10;
    const FIELD_80: u32 = 0x80;
    let (base, from) = (this.addr(), source.addr());
    let bits = engine_core::x87::x87_quiet_bits(e.mem.u32(from + FIELD_4));
    e.mem.set_u32(base + FIELD_90, bits);
    super::capsule_triangle_agent::copy_vec(e, from + FIELD_20, base + FIELD_50);
    super::capsule_triangle_agent::copy_vec(e, from + FIELD_30, base + FIELD_60);
    super::capsule_triangle_agent::copy_vec(e, from + FIELD_40, base + FIELD_70);
    super::capsule_triangle_agent::copy_vec(e, from + FIELD_10, base + FIELD_80);
}

// Typed from 00cf5fc0
pub fn hk_quaternion_update_quaternion_set(e: &mut Engine, this: Ptr, source: Ptr) {
    const FIELD_30: u32 = 0x30;
    const FIELD_10: u32 = 0x10;
    const FIELD_20: u32 = 0x20;
    super::capsule_triangle_agent::copy_vec(e, source.addr() + FIELD_30, this.addr() + FIELD_10);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_26e0,
        crate::havok::operations::hk_quaternion_set(
            e,
            crate::word_as(this.addr() + FIELD_20),
            crate::word_as(source)
        )
    );
}

// Typed from 00cf7080
pub fn hkp_typed_broad_phase_dispatcher_add_pairs(
    e: &mut Engine,
    this: Ptr,
    pairs: Ptr,
    count: i32,
    filter: Ptr,
) {
    const FRAME_BYTES: u32 = 4;
    const FIELD_4: u32 = 4;
    const FIELD_5: u32 = 5;
    const SLOT: u32 = 4;
    const STEP: u32 = 8;
    e.with_stack(FRAME_BYTES, |e, out| {
        let mut pair = pairs.addr();
        for _ in 0..count.max(0) {
            let first = e.mem.u32(pair);
            let second = e.mem.u32(pair + FIELD_4);
            let first_owner = first.wrapping_add(u32::from_ne_bytes(
                i32::from(e.mem.i8(first + FIELD_5)).to_ne_bytes(),
            ));
            let second_owner = second.wrapping_add(u32::from_ne_bytes(
                i32::from(e.mem.i8(second + FIELD_5)).to_ne_bytes(),
            ));
            let answer = e
                .vcall(filter.addr(), SLOT, &args![out, first_owner, second_owner])
                .u32();
            if e.mem.u8(answer) != 0 {
                let dispatcher = component_sub_dispatcher(e, this.addr(), pair);
                e.vcall(dispatcher, SLOT, &args![pair]);
            }
            pair = pair.wrapping_add(STEP);
        }
    });
}

// Typed from 00cf70f0
pub fn hkp_typed_broad_phase_dispatcher_remove_pairs(
    e: &mut Engine,
    this: Ptr,
    pairs: Ptr,
    count: i32,
) {
    const SLOT: u32 = 8;
    const STEP: u32 = 8;
    let mut pair = pairs.addr();
    for _ in 0..count.max(0) {
        let dispatcher = component_sub_dispatcher(e, this.addr(), pair);
        e.vcall(dispatcher, SLOT, &args![pair]);
        pair = pair.wrapping_add(STEP);
    }
}

// Typed from 00d02250
pub fn sort_pair_list(e: &mut Engine, list: u32) {
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 8;
    const FIELD_5: u32 = 5;
    const FIELD_14: u32 = 0x14;
    const STEP: u32 = 8;
    const ARGUMENT: u32 = 0x00d0_2160;
    let data = e.mem.u32(list);
    let size = e.mem.u32(list + FIELD_4);
    let end = data.wrapping_add(size.wrapping_mul(STRIDE));
    let mut pair = data;
    while pair < end {
        let (first, second) = (e.mem.u32(pair), e.mem.u32(pair + FIELD_4));
        let first_number = e.mem.i32(
            first.wrapping_add({
                let addr = first + FIELD_5;
                u32::from_ne_bytes(i32::from(e.mem.i8(addr)).to_ne_bytes())
            }) + FIELD_14,
        );
        let second_number = e.mem.i32(
            second.wrapping_add({
                let addr = second + FIELD_5;
                u32::from_ne_bytes(i32::from(e.mem.i8(addr)).to_ne_bytes())
            }) + FIELD_14,
        );
        if first_number > second_number {
            e.mem.set_u32(pair, second);
            e.mem.set_u32(pair + FIELD_4, first);
        }
        pair = pair.wrapping_add(STEP);
    }
    let count = e.mem.i32(list + FIELD_4);
    if count > 1 {
        let data = e.mem.u32(list);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_4200, crate::havok::multi_shape::hkpmultithreadedsimulation_scene::hk_algorithm_quick_sort_recursive_hkp_typed_broad_phase_handle_pair(e,crate::word_as(data),crate::word_as(0i32),crate::word_as(count.wrapping_sub(1)),crate::word_as(ARGUMENT)));
    }
}

// Typed from 00d044f0
pub fn hkjobqueue_update_offset(e: &mut Engine, this: Ptr, data: Ptr) {
    const FIELD_8C: u32 = 0x8c;
    const FIELD_78: u32 = 0x78;
    const STEP: u32 = 0x22;
    const FIELD_1: i32 = 1;
    const STEP_2: u32 = 2;
    const STEP_3: u32 = 4;
    let base = this.addr();
    let mut index = 0i32;
    if e.mem.i32(base + FIELD_8C) > 0 {
        let mut semaphores = base + FIELD_78;
        let mut slot = data.addr().wrapping_add(STEP);
        loop {
            let mut waiting = u32::from(e.mem.u16(slot));
            e.mem.set_u16(slot, 0);
            if (i32::from_ne_bytes(waiting.to_ne_bytes())) > 0 {
                loop {
                    let semaphore = e.mem.u32(semaphores);
                    component_release_semaphore(e, semaphore);
                    waiting = waiting.wrapping_sub(1);
                    if (i32::from_ne_bytes(waiting.to_ne_bytes())) <= 0 {
                        break;
                    }
                }
            }
            index += FIELD_1;
            slot = slot.wrapping_add(STEP_2);
            semaphores = semaphores.wrapping_add(STEP_3);
            if index >= e.mem.i32(base + FIELD_8C) {
                break;
            }
        }
    }
}

// Typed from 00d04890
pub fn hk_job_queue_get_queue_index_for_job(e: &mut Engine, this: Ptr, job: Ptr) -> u32 {
    const FIELD_48: u32 = 0x48;
    const FIELD_1: u32 = 1;
    const FIELD_3C: u32 = 0x3c;
    const STEP: u32 = 4;
    const STRIDE: u32 = 8;
    const FIELD_3D: u32 = 0x3d;
    const OFFSET_5: i32 = 1;
    const STEP_2: u32 = 8;
    const FIELD_30: u32 = 0x30;
    let base = this.addr();
    let job = job.addr();
    let count = e.mem.i32(base + FIELD_48);
    let mut index = 0i32;
    if count > 0 {
        let job_type = e.mem.u8(job + FIELD_1);
        let mut entry = base + FIELD_3C;
        loop {
            if (job_type == e.mem.u8(entry.wrapping_sub(STEP)))
                && (e.mem.u8(job) == e.mem.u8(entry))
            {
                return u32::from(e.mem.u8(base.wrapping_add(
                    (u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE),
                ) + FIELD_3D));
            }
            index += OFFSET_5;
            entry = entry.wrapping_add(STEP_2);
            if index >= count {
                break;
            }
        }
    }
    u32::from(e.mem.u8(job + FIELD_1)).wrapping_add(e.mem.u32(base + FIELD_30))
}

// Typed from 00d04a80
pub fn hkjobqueue_invoke_offset(e: &mut Engine, this: Ptr, offset: u32, wanted: i32) {
    const FIELD_30: u32 = 0x30;
    const FIELD_48: u32 = 0x48;
    const FIELD_3D: u32 = 0x3d;
    const FIELD_1: i32 = 1;
    const STEP: u32 = 8;
    let base = this.addr();
    let data = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_4400,
        crate::havok::lifecycle::hk_job_queue_lock_queue(e, crate::word_as(this), 0u32)
    );
    let index = e.mem.u32(base + FIELD_30).wrapping_add(offset);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_56d0,
        crate::havok::components::hkjobqueue_update_mem_copy(
            e,
            crate::word_as(Ptr::<()>::new(component_ring_of(data, index))),
            crate::word_as(wanted)
        )
    );
    let mut rule = 0i32;
    if e.mem.i32(base + FIELD_48) > 0 {
        let mut entry = base + FIELD_3D;
        loop {
            let index = u32::from(e.mem.u8(entry));
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d0_56d0,
                crate::havok::components::hkjobqueue_update_mem_copy(
                    e,
                    crate::word_as(Ptr::<()>::new(component_ring_of(data, index))),
                    crate::word_as(wanted)
                )
            );
            rule += FIELD_1;
            entry = entry.wrapping_add(STEP);
            if rule >= e.mem.i32(base + FIELD_48) {
                break;
            }
        }
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00d0_4420,
        crate::dispatch::forward::hk_job_queue_unlock_queue(
            e,
            crate::word_as(this),
            crate::word_as(data)
        )
    );
}

// Typed from 00d05df0
pub fn tranform_phantom(e: &mut Engine, this: Ptr, transform: Ptr) {
    const SLOT: u32 = 0x14;
    const FIELD_30: u32 = 0x30;
    const FRAME_BYTES: u32 = 0x20;
    const COUNT: u32 = 8;
    const FIELD_B0: u32 = 0xb0;
    const VALUE: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const FRAME_BYTES_2: u32 = 0x40;
    const COUNT_2: u32 = 0x10;
    let kind = e.vcall(this.addr(), SLOT, &args![]).u32();
    if kind == 0 {
        let translation = super::sdk::load4(e, transform.addr() + FIELD_30);
        e.with_stack(FRAME_BYTES, |e, aabb| {
            for word in 0..COUNT {
                let value = e.mem.u32((this.addr() + FIELD_B0) + VALUE * word);
                e.mem.set_u32(aabb.addr() + VALUE * word, value);
            }
            let low = super::sdk::add4(translation, super::sdk::load4(e, aabb.addr()));
            super::sdk::store4(e, aabb.addr(), low);
            let high = super::sdk::add4(translation, super::sdk::load4(e, aabb.addr() + FIELD_10));
            super::sdk::store4(e, aabb.addr() + FIELD_10, high);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cf_24a0,
                crate::havok::inertia_vectors::hkp_aabb_phantom_set_aabb(
                    e,
                    crate::word_as(this),
                    crate::word_as(aabb)
                )
            );
        });
    } else {
        if kind.wrapping_sub(1) <= 1 {
            e.with_stack(FRAME_BYTES_2, |e, copy| {
                for word in 0..COUNT_2 {
                    let value = e.mem.u32((this.addr() + FIELD_B0) + VALUE * word);
                    e.mem.set_u32(copy.addr() + VALUE * word, value);
                }
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cb_23e0,
                    crate::havok::inertia_vectors::hk_transform_set_mul_eq(
                        e,
                        crate::word_as(copy),
                        crate::word_as(transform)
                    )
                );
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c9_e910,
                    crate::havok::world_shapes::hkp_shape_phantom_set_transform(
                        e,
                        crate::word_as(this),
                        crate::word_as(copy)
                    )
                );
            });
        }
    }
}

// Typed from 00d1a2a0
pub fn get_offset_low_high_32_bit(e: &mut Engine, this: Ptr, low: u32, high: u32) {
    const OFFSET_LOW_32: u32 = 0x70;
    const OFFSET_HIGH_32: u32 = 0x80;
    super::capsule_triangle_agent::copy_vec(e, this.addr() + OFFSET_LOW_32, low);
    super::capsule_triangle_agent::copy_vec(e, this.addr() + OFFSET_HIGH_32, high);
}

// Typed from 00d1ef50
pub fn hkp_character_motion_apply_angular_impulse(e: &mut Engine, this: Ptr, impulse: Ptr) {
    const INERTIA_AND_MASS_INV: u32 = 0xc0;
    const ANGULAR_VELOCITY: u32 = 0xe0;
    let me = this.addr();
    let inertia = super::sdk::load4(e, me + INERTIA_AND_MASS_INV);
    let j = super::sdk::load4(e, impulse.addr());
    let angular = super::sdk::load4(e, me + ANGULAR_VELOCITY);
    super::sdk::store4(
        e,
        me + ANGULAR_VELOCITY,
        super::sdk::add4(super::sdk::mul4(inertia, j), angular),
    );
}

// Typed from 00d1efd0
pub fn hkp_character_motion_apply_force_ov2(
    e: &mut Engine,
    this: Ptr,
    delta_time: f32,
    force: Ptr,
    point: Ptr,
) {
    const FRAME_BYTES: u32 = 0x10;
    const SLOT: u32 = 0x50;
    let f = super::sdk::load4(e, force.addr());
    e.with_stack(FRAME_BYTES, |e, impulse| {
        super::sdk::store4(e, impulse.addr(), f.map(|lane| delta_time * lane));
        e.vcall(this.addr(), SLOT, &args![impulse, point]);
    });
}

// Typed from 00d1f010
pub fn hkp_character_motion_apply_torque(e: &mut Engine, this: Ptr, delta_time: f32, torque: Ptr) {
    const FRAME_BYTES: u32 = 0x10;
    const SLOT: u32 = 0x54;
    let t = super::sdk::load4(e, torque.addr());
    e.with_stack(FRAME_BYTES, |e, impulse| {
        super::sdk::store4(e, impulse.addr(), t.map(|lane| delta_time * lane));
        e.vcall(this.addr(), SLOT, &args![impulse]);
    });
}

// Typed from 00d1f450
pub fn hkp_simple_shape_phantom_set_transform_and_linear_cast(
    e: &mut Engine,
    this: Ptr,
    transform: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    const FIELD_0: u32 = 0;
    const FIELD_10: u32 = 0x10;
    const FIELD_20: u32 = 0x20;
    const FIELD_B0: u32 = 0xb0;
    const FIELD_30: u32 = 0x30;
    let base = this.addr();
    for offset in [FIELD_0, FIELD_10, FIELD_20] {
        super::capsule_triangle_agent::copy_vec(
            e,
            transform.addr() + offset,
            (base + FIELD_B0) + offset,
        );
    }
    e.inline_helper().call(
        0x00d1_f270,
        &args![
            this,
            Ptr::<()>::new(transform.addr() + FIELD_30),
            input,
            cast_collector,
            start_collector
        ],
    );
}

// Typed from 00d1ff20
pub fn hkp_triangle_shape_get_first_vertex(e: &mut Engine, this: Ptr, out: Ptr) {
    const VERTEX_A: u32 = 0x20;
    super::capsule_triangle_agent::copy_vec(e, this.addr() + VERTEX_A, out.addr());
}

// Typed from 00d1ff40
pub fn hkp_triangle_shape_get_centre_impl(e: &mut Engine, this: Ptr, out: Ptr) {
    const VERTEX_A: u32 = 0x20;
    const VERTEX_B: u32 = 0x30;
    const VERTEX_C: u32 = 0x40;
    const ONE_THIRD: u32 = 0x0106_c2e0;
    let a = super::sdk::load4(e, this.addr() + VERTEX_A);
    let b = super::sdk::load4(e, this.addr() + VERTEX_B);
    let first = super::sdk::add4(b, a);
    super::sdk::store4(e, out.addr(), first);
    let c = super::sdk::load4(e, this.addr() + VERTEX_C);
    let second = super::sdk::add4(c, first);
    super::sdk::store4(e, out.addr(), second);
    let third = e.mem.f32(ONE_THIRD);
    super::sdk::store4(e, out.addr(), second.map(|lane| third * lane));
}

// Typed from 00d22120
pub fn hkp_modifier_constraint_atom_add_all_modifier_data_to_constraint_info(
    e: &mut Engine,
    atom: Ptr,
    info: Ptr,
    flags: Ptr,
) -> u32 {
    const LIMIT: u16 = 0x17;
    const FIELD_14: u32 = 0x14;
    let mut result = 0u32;
    let mut atom = atom.addr();
    if e.mem.u16(atom) >= LIMIT {
        loop {
            result |= e
                .inline_helper()
                .call(0x00d2_2090, &args![Ptr::<()>::new(atom), info, flags])
                .u32();
            atom = e.mem.u32(atom + FIELD_14);
            if e.mem.u16(atom) < LIMIT {
                break;
            }
        }
    }
    result
}

// Typed from 00d26700
pub fn hkp_tri_sampled_height_field_collection_hkp_tri_sampled_height_field_collection(
    e: &mut Engine,
    this: Ptr,
    height_field: Ptr,
    radius: f32,
) -> Ptr {
    const ARGUMENT: u32 = 7;
    const ARGUMENT_2: u32 = 2;
    const COLLECTION_VTABLE: u32 = 0x010c_e390;
    const FIELD_10: u32 = 0x10;
    const CONTAINER_VTABLE: u32 = 0x010c_e370;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const FIELD_2C: u32 = 0x2c;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_20: u32 = 0x20;
    const M_HEIGHTFIELD: u32 = 0x18;
    const FIELD_30: u32 = 0x30;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_1410, crate::havok::lifecycle::hkp_shape_collection_constructor(e, crate::word_as(this), crate::word_as(ARGUMENT), crate::word_as(ARGUMENT_2)); words this, ARGUMENT, ARGUMENT_2);
    e.mem.set_u32(this.addr(), COLLECTION_VTABLE);
    e.mem.set_u32(this.addr() + FIELD_10, CONTAINER_VTABLE);
    e.mem.set_u32(this.addr() + FIELD_24, 0);
    e.mem.set_u32(this.addr() + FIELD_28, 0);
    e.mem.set_u32(this.addr() + FIELD_2C, RECORD);
    e.mem
        .set_f32(this.addr() + FIELD_20, engine_core::x87::x87_quiet(radius));
    e.mem
        .set_u32(this.byte_add(M_HEIGHTFIELD).addr(), height_field.addr());
    super::sdk::store4(e, this.addr() + FIELD_30, [0.0f32; 4]);
    e.call(0x00c9_0510, &args![height_field]);
    this
}

// Typed from 00d277f0
pub fn hkpworldconstraintutil_get_offset(e: &mut Engine, instance: Ptr) -> u32 {
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIRST_MODIFIER_TYPE: u16 = 0x17;
    let mut atom = e.mem.u32(instance.addr() + FIELD_10);
    if atom == 0 {
        return 0;
    }
    let mut next = e.mem.u32(atom + FIELD_14);
    while e.mem.u16(next) >= FIRST_MODIFIER_TYPE {
        atom = next;
        next = e.mem.u32(next + FIELD_14);
    }
    atom
}

// Typed from 00d2a760
pub fn hkp_multi_sphere_shape_construct(
    e: &mut Engine,
    this: Ptr,
    spheres: u32,
    count: i32,
) -> Ptr {
    const M_REFERENCE_COUNT: u32 = 6;
    const M_USER_DATA: u32 = 8;
    const M_TYPE: u32 = 0xc;
    const MULTI_SPHERE_TYPE: u32 = 0x15;
    const MULTI_SPHERE_VTABLE: u32 = 0x010c_e4bc;
    const VALUE: u32 = 0x10;
    const SPHERES: u32 = 0x20;
    const M_NUM_SPHERES: u32 = 0x10;
    e.mem.set_i16(this.byte_add(M_REFERENCE_COUNT).addr(), 1);
    e.mem.set_u32(this.byte_add(M_USER_DATA).addr(), 0);
    e.mem
        .set_u32(this.byte_add(M_TYPE).addr(), MULTI_SPHERE_TYPE);
    e.mem.set_u32(this.addr(), MULTI_SPHERE_VTABLE);
    for index in 0..u32::from_ne_bytes(count.max(0).to_ne_bytes()) {
        super::capsule_triangle_agent::copy_vec(
            e,
            spheres + VALUE * index,
            (this.addr() + SPHERES) + VALUE * index,
        );
    }
    e.mem.set_i32(this.byte_add(M_NUM_SPHERES).addr(), count);
    this
}

// Typed from 00d2a920
pub fn hkp_multi_sphere_shape_get_collision_spheres_impl(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
) -> Ptr {
    const M_NUM_SPHERES: u32 = 0x10;
    const SPHERES: u32 = 0x20;
    const VALUE: u32 = 0x10;
    let count = e.mem.i32(this.byte_add(M_NUM_SPHERES).addr());
    for index in 0..u32::from_ne_bytes(count.max(0).to_ne_bytes()) {
        super::capsule_triangle_agent::copy_vec(
            e,
            (this.addr() + SPHERES) + VALUE * index,
            out.addr() + VALUE * index,
        );
    }
    out
}

// Typed from 00d2acf0
#[allow(clippy::too_many_arguments)]
pub fn hk_orient_hinged_body_action_hk_orient_hinged_body_action(
    e: &mut Engine,
    this: u32,
    first: u32,
    target: u32,
    hinge: u32,
    gain: f32,
    damping: f32,
    last: u32,
) -> u32 {
    const FIELD_50: u32 = 0x50;
    const FIELD_54: u32 = 0x54;
    const CLASS_VTABLE: u32 = 0x010c_e504;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_20: u32 = 0x20;
    const FIELD_30: u32 = 0x30;
    const COUNT: u32 = 4;
    const FIELD_40: u32 = 0x40;
    const VALUE: u32 = 4;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_b260,
        crate::havok::methods::hkp_unary_action_hkp_unary_action(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(last)
        )
    );
    e.mem
        .set_f32(this + FIELD_50, engine_core::x87::x87_quiet(gain));
    e.mem
        .set_f32(this + FIELD_54, engine_core::x87::x87_quiet(damping));
    e.mem.set_u32(this, CLASS_VTABLE);
    e.mem.set_u8(this + FIELD_5C, 0);
    let target_lanes = super::sdk::load4(e, target);
    super::sdk::store4(e, this + FIELD_20, target_lanes);
    let hinge_lanes = super::sdk::load4(e, hinge);
    super::sdk::store4(e, this + FIELD_30, hinge_lanes);
    for lane in 0..COUNT {
        e.mem.set_u32((this + FIELD_40) + VALUE * lane, 0);
    }
    this
}

// Typed from 00d2b110
pub fn hk_orient_hinged_body_action_clone(
    e: &mut Engine,
    this: u32,
    first: u32,
    second: u32,
) -> u32 {
    const FIELD_4: u32 = 4;
    const LIMIT: u32 = 2;
    const ACTION_SIZE: u32 = 0x60;
    const FIELD_50: u32 = 0x50;
    const FIELD_54: u32 = 0x54;
    const FIELD_10: u32 = 0x10;
    const FIELD_20: u32 = 0x20;
    const FIELD_30: u32 = 0x30;
    const FIELD_40: u32 = 0x40;
    let (word, saved) = super::actions::enter_scope(e);
    let mut result = 0u32;
    if (e.mem.u32(first + FIELD_4) == LIMIT) && (e.mem.u32(second + FIELD_4) == 0) {
        let block = super::constraint_context::component_havok_allocate(e, ACTION_SIZE);
        let owner = e.mem.u32(e.mem.u32(first));
        let gain = f32::from_bits(engine_core::x87::x87_quiet_bits(e.mem.u32(this + FIELD_50)));
        let damping = f32::from_bits(engine_core::x87::x87_quiet_bits(e.mem.u32(this + FIELD_54)));
        let world = e.mem.u32(this + FIELD_10);
        result = e
            .inline_helper()
            .call(
                0x00d2_acf0,
                &args![
                    block,
                    owner,
                    this + FIELD_20,
                    this + FIELD_30,
                    gain,
                    damping,
                    world
                ],
            )
            .u32();
        let reference = super::sdk::load4(e, this + FIELD_40);
        super::sdk::store4(e, result + FIELD_40, reference);
    }
    e.mem.set_u32(word, saved);
    result
}

// Typed from 00d2c9d0
pub fn hk_liquid_action_clone(e: &mut Engine, this: u32, first: u32, second: u32) -> u32 {
    const FIELD_4: u32 = 4;
    const LIMIT: u32 = 2;
    const ACTION_SIZE: u32 = 0x30;
    const FIELD_10: u32 = 0x10;
    const COUNT: u32 = 4;
    const FIELD_20: u32 = 0x20;
    const VALUE: u32 = 4;
    let (word, saved) = super::actions::enter_scope(e);
    let mut result = 0u32;
    if (e.mem.u32(first + FIELD_4) == LIMIT) && (e.mem.u32(second + FIELD_4) == 0) {
        let block = super::constraint_context::component_havok_allocate(e, ACTION_SIZE);
        let owner = e.mem.u32(e.mem.u32(first));
        let world = e.mem.u32(this + FIELD_10);
        result = e
            .inline_helper()
            .call(0x00d2_c910, &engine_core::args![block, owner, world])
            .u32();
        for lane in 0..COUNT {
            let value = e.mem.u32((this + FIELD_20) + VALUE * lane);
            e.mem.set_u32((result + FIELD_20) + VALUE * lane, value);
        }
    }
    e.mem.set_u32(word, saved);
    result
}

// Typed from 00d327e0
pub fn hkp_height_field_agent_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const AGENT_VTABLE: u32 = 0x010c_eaa8;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const MASK: u32 = 0x3fff_ffff;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    const BASE_VTABLE: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const SLOT_2: u32 = 8;
    let this_at = this.addr();
    e.mem.set_u32(this_at, AGENT_VTABLE);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.i32(this_at + FIELD_14);
    e.mem.set_u32(this_at + FIELD_10, 0);
    if capacity >= 0 {
        let owned = (u32::from_ne_bytes(capacity.to_ne_bytes())) & MASK;
        let bytes = owned.wrapping_add(owned);
        let data = e.mem.u32(this_at + FIELD_C);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(this_at + FIELD_C, 0);
    e.mem.set_u32(this_at + FIELD_14, RECORD);
    e.mem.set_u32(this_at, BASE_VTABLE);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let size = u32::from(e.mem.u16(this_at + FIELD_4));
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT_2, &args![this_at, size]);
    }
    this
}

// Typed from 00d3fe10
pub fn get_offset(e: &mut Engine, owner: u32, object: Ptr, receiver: u32, argument: u32) -> u32 {
    const FIELD_21: u32 = 0x21;
    const FIELD_2: u32 = 2;
    const SLOT: u32 = 0x14;
    const FIELD_1: i32 = 1;
    const FIELD_4: u32 = 4;
    const FIELD_40: u32 = 0x40;
    let base = object.addr();
    if e.mem.u8(base + FIELD_21) != 0 {
        let mut index = 0i32;
        let mut slot = base + FIELD_2;
        loop {
            let value = e.mem.u16(slot);
            if value != u16::MAX {
                e.vcall(receiver, SLOT, &args![u32::from(value), argument]);
            }
            let count = i32::from(e.mem.u8(base + FIELD_21));
            index += FIELD_1;
            slot += FIELD_4;
            if index >= count {
                break;
            }
        }
    }
    e.mem.set_u8(base + FIELD_21, 0);
    e.mem.set_u8(owner + FIELD_2, 0);
    base + FIELD_40
}

// Typed from 00d40180
pub fn hkp_box_box_agent_cleanup(e: &mut Engine, this: Ptr, argument: u32) {
    const FIELD_31: u32 = 0x31;
    const FIELD_12: u32 = 0x12;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x14;
    const FIELD_1: u32 = 1;
    const FIELD_4: u32 = 4;
    const SLOT_2: u32 = 0;
    let agent = this.addr();
    if e.mem.u8(agent + FIELD_31) != 0 {
        let mut index = 0u32;
        let mut slot = agent + FIELD_12;
        loop {
            let owner = e.mem.u32(agent + FIELD_8);
            let id = u32::from(e.mem.u16(slot));
            e.vcall(owner, SLOT, &args![id, argument]);
            index += FIELD_1;
            slot += FIELD_4;
            if index >= u32::from(e.mem.u8(agent + FIELD_31)) {
                break;
            }
        }
    }
    e.vcall(agent, SLOT_2, &args![1u32]);
}

// Typed from 00d47130
pub fn hk_class_retrieve_member(
    e: &mut Engine,
    this: Ptr,
    index: i32,
    out_default: Ptr,
    out_member: Ptr,
) -> u32 {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_4: u32 = 4;
    const FIELD_20: u32 = 0x20;
    const STRIDE: u32 = 4;
    const FIELD_18: u32 = 0x18;
    const STRIDE_2: u32 = 0x18;
    let total = e.inline_helper().call(0x00d4_6f00, &args![this]).i32();
    let mut rest = index.wrapping_sub(total);
    let mut class = this.addr();
    if class == 0 {
        return 1;
    }
    loop {
        rest = rest.wrapping_add(e.mem.i32(class + FIELD_1C));
        if rest >= 0 {
            break;
        }
        class = e.mem.u32(class + FIELD_4);
        if class == 0 {
            return 1;
        }
    }
    let defaults = e.mem.u32(class + FIELD_20);
    if defaults == 0 {
        return 1;
    }
    let offset = e
        .mem
        .i32(defaults.wrapping_add((u32::from_ne_bytes(rest.to_ne_bytes())).wrapping_mul(STRIDE)));
    if offset < 0 {
        return 1;
    }
    e.mem.set_u32(
        out_default.addr(),
        defaults.wrapping_add(u32::from_ne_bytes(offset.to_ne_bytes())),
    );
    let members = e.mem.u32(class + FIELD_18);
    e.mem.set_u32(
        out_member.addr(),
        members.wrapping_add((u32::from_ne_bytes(rest.to_ne_bytes())).wrapping_mul(STRIDE_2)),
    );
    0
}

// Typed from 00d47860
pub fn hk_default_builtin_type_registry_init(e: &mut Engine) {
    const CLASS_NAME_REGISTRY: u32 = 0x0126_9b14;
    const SLOT: u32 = 0x24;
    const INIT_CLASS_OBJECT: u32 = 0x0126_8b0c;
    const TYPE_INFO_REGISTRY: u32 = 0x0126_9b18;
    const TYPE_INFO_LIST: u32 = 0x010d_5430;
    const SLOT_2: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const VTABLE_CLASS_REGISTRY: u32 = 0x0126_9b10;
    const VTABLE_LIST: u32 = 0x010d_59b8;
    let class_names = e.mem.u32(CLASS_NAME_REGISTRY);
    e.vcall(class_names, SLOT, &args![INIT_CLASS_OBJECT]);
    let type_infos = e.mem.u32(TYPE_INFO_REGISTRY);
    let mut cursor = TYPE_INFO_LIST;
    loop {
        let type_info = e.mem.u32(cursor);
        if type_info == 0 {
            break;
        }
        e.vcall(type_infos, SLOT_2, &args![type_info]);
        cursor += FIELD_4;
    }
    let vtable_classes = e.mem.u32(VTABLE_CLASS_REGISTRY);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00db_78a0, crate::havok::object_dispatch_helpers::support_98_every_object_with_a_word_is_told_its_value_object::every_object_with_a_word_is_told_its_value(e,crate::word_as(vtable_classes),crate::word_as(TYPE_INFO_LIST),crate::word_as(VTABLE_LIST)));
}

// Typed from 00d47a50
pub fn hk_dynamic_class_name_registry_register_list(e: &mut Engine, this: Ptr, list: u32) {
    const SLOT: u32 = 0x1c;
    const FIELD_4: u32 = 4;
    let mut cursor = list;
    loop {
        let class = e.mem.u32(cursor);
        if class == 0 {
            break;
        }
        e.vcall(this.addr(), SLOT, &args![class, 0u32]);
        cursor += FIELD_4;
    }
}

// Typed from 00d4abf0
pub fn hkpstorageextendedmeshshape_initialize_offset(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
) -> Ptr {
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_40: u32 = 0x40;
    const FIELD_44: u32 = 0x44;
    const FIELD_4C: u32 = 0x4c;
    const FIELD_50: u32 = 0x50;
    const FIELD_30: u32 = 0x30;
    const FIELD_48: u32 = 0x48;
    const FIELD_49: u32 = 0x49;
    let (dest, src) = (this.addr(), source.addr());
    for offset in [
        FIELD_0, FIELD_4, FIELD_8, FIELD_C, FIELD_10, FIELD_14, FIELD_18, FIELD_1C, FIELD_20,
        FIELD_40, FIELD_44, FIELD_4C, FIELD_50,
    ] {
        let word = e.mem.u32(src + offset);
        e.mem.set_u32(dest + offset, word);
    }
    super::capsule_triangle_agent::copy_vec(e, src + FIELD_30, dest + FIELD_30);
    for offset in [FIELD_48, FIELD_49] {
        let byte = e.mem.u8(src + offset);
        e.mem.set_u8(dest + offset, byte);
    }
    this
}

// Typed from 00d4d4a0
pub fn hkp_spring_action_clone(e: &mut Engine, this: Ptr, entities: u32, phantoms: u32) -> Ptr {
    const FIELD_4: u32 = 4;
    const LIMIT: u32 = 2;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ACTION_SIZE: u32 = 0x60;
    const FIELD_30: u32 = 0x30;
    const FIELD_40: u32 = 0x40;
    const FIELD_50: u32 = 0x50;
    const FIELD_54: u32 = 0x54;
    const FIELD_58: u32 = 0x58;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_5D: u32 = 0x5d;
    if (e.mem.u32(entities + FIELD_4) != LIMIT) || (e.mem.u32(phantoms + FIELD_4) != 0) {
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
    let array = e.mem.u32(entities);
    let (entity_a, entity_b) = (e.mem.u32(array), e.mem.u32(array + FIELD_4));
    let user_data = e.mem.u32(base + FIELD_10);
    let copy = e
        .call(
            0x00d4_d340,
            &args![Ptr::<()>::new(block), entity_a, entity_b, user_data],
        )
        .ptr::<()>();
    super::capsule_triangle_agent::copy_vec(e, base + FIELD_30, block + FIELD_30);
    super::capsule_triangle_agent::copy_vec(e, base + FIELD_40, block + FIELD_40);
    for offset in [FIELD_50, FIELD_54, FIELD_58] {
        let value = engine_core::x87::x87_quiet_bits(e.mem.u32(base + offset));
        e.mem.set_u32(block + offset, value);
    }
    let on_compression = e.mem.u8(base + FIELD_5C);
    e.mem.set_u8(block + FIELD_5C, on_compression);
    let on_extension = e.mem.u8(base + FIELD_5D);
    e.mem.set_u8(block + FIELD_5D, on_extension);
    copy
}

// Typed from 00d4d980
pub fn hkp_dashpot_action_constructor(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
) -> Ptr {
    const DEFAULT_SPRING: u32 = 0x0101_e2bc;
    const FIELD_40: u32 = 0x40;
    const VTABLE: u32 = 0x010d_0994;
    const DEFAULT_DAMPING: u32 = 0x0101_3ea4;
    const FIELD_44: u32 = 0x44;
    const FIELD_20: u32 = 0x20;
    const FIELD_30: u32 = 0x30;
    let me = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_4d80,
        crate::havok::operations::hkp_binary_action_construct(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(third)
        )
    );
    let spring = e.mem.u32(DEFAULT_SPRING);
    e.mem
        .set_u32(me + FIELD_40, engine_core::x87::x87_quiet_bits(spring));
    e.mem.set_u32(me, VTABLE);
    let damping = e.mem.u32(DEFAULT_DAMPING);
    e.mem
        .set_u32(me + FIELD_44, engine_core::x87::x87_quiet_bits(damping));
    super::sdk::store4(e, me + FIELD_20, [0.0f32; 4]);
    super::sdk::store4(e, me + FIELD_30, [0.0f32; 4]);
    this
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c6_8e90, bhkworld_invoke_offset(Ptr, Ptr)),
        entry!(
            0x00c7_4910,
            bhkragdollcontroller_initialize_slot(Ptr, u32, u32)
        ),
        entry!(0x00c7_4990, get_at_get_slot(Ptr, u32, Ptr) -> bool),
        entry!(0x00c7_a790, bhkragdollcontroller_update_resize(Ptr, Ptr)),
        entry!(
            0x00c8_0b20,
            bhkutilfunctions_update_copy_elements(Ptr, u32, Ptr)
        ),
        entry!(0x00c8_4cd0, bhkshape_initialize_entry_table(u32, Ptr)),
        entry!(0x00c8_4f50, bhkshape_get_slot(u32, u32, u32) -> u32),
        entry!(0x00c8_6d20, bhk_mouse_spring_action_copy_cinfo(Ptr, u32)),
        entry!(0x00c8_8450, weapon_object_update_world_data(u32, u32)),
        entry!(
            0x00c8_8520,
            weapon_object_update_rigid_body_transforms(u32, u32)
        ),
        entry!(0x00c8_8990, weaponobject_update_interlocked_increment(u32)),
        entry!(0x00c8_d090, bhk_rigid_body_register_streamables(Ptr, u32) -> u8),
        entry!(0x00c8_d0d0, bhkrigidbody_get_action_constraint(Ptr) -> u32),
        entry!(0x00c8_d280, bhk_rigid_body_get_transform(Ptr, Ptr) -> Ptr),
        entry!(0x00c8_d510, bhkrigidbody_initialize_offset(Ptr, Ptr)),
        entry!(0x00c9_db90, hkpboxshape_initialize_half_extents(Ptr, Ptr)),
        entry!(0x00c9_dbf0, hkp_box_shape_get_first_vertex(Ptr, Ptr)),
        entry!(0x00c9_dcb0, hkp_box_shape_get_centre_impl(Ptr, Ptr)),
        entry!(0x00c9_ddb0, hkp_box_shape_construct(Ptr, Ptr, f32) -> Ptr),
        entry!(
            0x00ca_09e0,
            bhk_sphere_shape_build_display_geometry(Ptr, Ptr, u32)
        ),
        entry!(
            0x00ca_9bd0,
            hk_malleable_constraint_cinfo_clone_data(Ptr, u32, u32)
        ),
        entry!(0x00cb_23e0, hk_transform_set_mul_eq(Ptr, Ptr)),
        entry!(0x00cb_3150, bhk_rigid_body_t_save_binary(Ptr, u32)),
        entry!(0x00cb_31a0, bhk_rigid_body_t_post_init(Ptr, u32)),
        entry!(0x00cb_38c0, bhk_rigid_body_t_constructor(Ptr, Ptr) -> Ptr),
        entry!(
            0x00cb_8af0,
            hkp_limited_hinge_constraint_data_get_constraint_info(Ptr, Ptr)
        ),
        entry!(0x00cb_9090, hkp_limited_hinge_constraint_data_construct(Ptr) -> Ptr),
        entry!(0x00cb_9170, hkp_limited_hinge_constraint_data_atoms_construct(Ptr) -> Ptr),
        entry!(0x00cb_9d50, ni_pointer_construct(Ptr, u32, u32)),
        entry!(0x00cb_bb10, hkbasesystem_install_table_and_call(u32, u32, u32) -> u32),
        entry!(0x00cb_bd40, hkbasesystem_clear(u32)),
        entry!(0x00cb_c810, bhkliquidaction_update_list_clear(Ptr, Ptr)),
        entry!(0x00cb_db70, hk_hinge_constraint_cinfo_clone_data(Ptr, u32, u32) -> u32),
        entry!(0x00cb_e7b0, hkp_hinge_constraint_data_construct(Ptr) -> Ptr),
        entry!(0x00cb_e820, hkp_hinge_constraint_data_atoms_construct(Ptr) -> Ptr),
        entry!(0x00cb_f490, bhkmultithreadedsystem_update_offset(Ptr)),
        entry!(
            0x00cc_08f0,
            hkp_havok_snapshot_convert_listener_add_object_callback(Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00cc_3320,
            bhkmotoraction_update_unary_copy_cinfo(Ptr, u32)
        ),
        entry!(0x00cc_3d60, bhk_dashpot_action_create_clone(Ptr, u32) -> Ptr),
        entry!(0x00cc_5f30, hk_ragdoll_limits_constraint_cinfo_clone_data(Ptr, Ptr, Ptr) -> u32),
        entry!(
            0x00cc_6830,
            hk_ragdoll_constraint_cinfo_clone_data(Ptr, u32, u32)
        ),
        entry!(0x00cc_85b0, hk_hinge_limits_constraint_cinfo_clone_data(Ptr, u32, u32) -> u32),
        entry!(0x00cc_9df0, bhk_mopp_bv_tree_shape_copy_cinfo(Ptr, u32)),
        entry!(
            0x00cd_1d80,
            hkvisualdebugger_update_array_reserve(Ptr, u32, i32, i32, u32, i32)
        ),
        entry!(0x00cd_4cc0, hk_matrix3_set_cross_skew_symmetric(Ptr, Ptr)),
        entry!(
            0x00cd_8060,
            hkp_sphere_shape_get_supporting_vertex_impl(Ptr, Ptr, Ptr)
        ),
        entry!(0x00cd_80c0, hkp_sphere_shape_get_centre_impl(Ptr, Ptr)),
        entry!(0x00cd_80e0, hkp_sphere_shape_get_first_vertex(Ptr, Ptr)),
        entry!(0x00cd_8140, hkp_sphere_shape_get_collision_spheres_impl(Ptr, Ptr) -> Ptr),
        entry!(
            0x00cd_d480,
            hkaskeletonutils_update_interpolate(u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00cd_d4f0,
            hkaskeletonutils_update_interpolate_2(u32, u32, u32, f32, u32)
        ),
        entry!(
            0x00cd_d550,
            hkaskeletonutils_update_interpolate_3(u32, u32, u32, u32, f32, u32)
        ),
        entry!(0x00cd_e3d0, hka_skeleton_utils_get_bone_chain(u32, Ptr, u32, u32, u32) -> u32),
        entry!(
            0x00cd_e880,
            hk_array_update_array_reserve(Ptr, u32, i32, i32, u32, i32)
        ),
        entry!(0x00ce_50b0, hkqstransform_update_rotation_set(Ptr, Ptr)),
        entry!(0x00ce_51f0, hk_matrix3_update_build_matrix(Ptr, Ptr)),
        entry!(0x00ce_5290, hk_math_util_initialize(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00ce_5310, hk_array_initialize_offset(Ptr) -> Ptr),
        entry!(0x00ce_5430, hkaskeletonmapperutils_construct(Ptr) -> Ptr),
        entry!(0x00ce_ba60, hkp_inertia_tensor_computer_compute_sphere_volume_mass_properties(f32, f32, Ptr) -> u32),
        entry!(
            0x00ce_bdb0,
            hkpinertiatensorcomputer_initialize_offset(Ptr, Ptr)
        ),
        entry!(0x00ce_ccf0, hkp_inertia_tensor_computer_compute_sphere_surface_mass_properties(f32, f32, f32, Ptr) -> u32),
        entry!(
            0x00ce_d310,
            hkpinertiatensorcomputer_initialize_offset_2(Ptr)
        ),
        entry!(
            0x00cf_07a0,
            hkp_inertia_tensor_computer_set_shape_volume_mass_properties(Ptr, f32, Ptr)
        ),
        entry!(
            0x00cf_0820,
            hkpinertiatensorcomputer_initialize_volume(Ptr, Ptr)
        ),
        entry!(0x00cf_2470, hkp_aabb_phantom_calc_aabb(Ptr, Ptr)),
        entry!(0x00cf_24a0, hkp_aabb_phantom_set_aabb(Ptr, Ptr)),
        entry!(0x00cf_2cb0, hkp_aabb_phantom_construct(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00cf_3c90, transform_pivots(Ptr, Ptr, Ptr)),
        entry!(0x00cf_40b0, destruct_instance(Ptr)),
        entry!(0x00cf_5f80, initialize_offset(Ptr, Ptr)),
        entry!(0x00cf_5fc0, hk_quaternion_update_quaternion_set(Ptr, Ptr)),
        entry!(
            0x00cf_7080,
            hkp_typed_broad_phase_dispatcher_add_pairs(Ptr, Ptr, i32, Ptr)
        ),
        entry!(
            0x00cf_70f0,
            hkp_typed_broad_phase_dispatcher_remove_pairs(Ptr, Ptr, i32)
        ),
        entry!(0x00d0_2250, sort_pair_list(u32)),
        entry!(0x00d0_44f0, hkjobqueue_update_offset(Ptr, Ptr)),
        entry!(0x00d0_4890, hk_job_queue_get_queue_index_for_job(Ptr, Ptr) -> u32),
        entry!(0x00d0_4a80, hkjobqueue_invoke_offset(Ptr, u32, i32)),
        entry!(0x00d0_5df0, tranform_phantom(Ptr, Ptr)),
        entry!(0x00d1_a2a0, get_offset_low_high_32_bit(Ptr, u32, u32)),
        entry!(
            0x00d1_ef50,
            hkp_character_motion_apply_angular_impulse(Ptr, Ptr)
        ),
        entry!(
            0x00d1_efd0,
            hkp_character_motion_apply_force_ov2(Ptr, f32, Ptr, Ptr)
        ),
        entry!(
            0x00d1_f010,
            hkp_character_motion_apply_torque(Ptr, f32, Ptr)
        ),
        entry!(
            0x00d1_f450,
            hkp_simple_shape_phantom_set_transform_and_linear_cast(Ptr, Ptr, Ptr, u32, u32)
        ),
        entry!(0x00d1_ff20, hkp_triangle_shape_get_first_vertex(Ptr, Ptr)),
        entry!(0x00d1_ff40, hkp_triangle_shape_get_centre_impl(Ptr, Ptr)),
        entry!(0x00d2_2120, hkp_modifier_constraint_atom_add_all_modifier_data_to_constraint_info(Ptr, Ptr, Ptr) -> u32),
        entry!(0x00d2_6700, hkp_tri_sampled_height_field_collection_hkp_tri_sampled_height_field_collection(Ptr, Ptr, f32) -> Ptr),
        entry!(0x00d2_77f0, hkpworldconstraintutil_get_offset(Ptr) -> u32),
        entry!(0x00d2_a760, hkp_multi_sphere_shape_construct(Ptr, u32, i32) -> Ptr),
        entry!(0x00d2_a920, hkp_multi_sphere_shape_get_collision_spheres_impl(Ptr, Ptr) -> Ptr),
        entry!(0x00d2_acf0, hk_orient_hinged_body_action_hk_orient_hinged_body_action(u32, u32, u32, u32, f32, f32, u32) -> u32),
        entry!(0x00d2_b110, hk_orient_hinged_body_action_clone(u32, u32, u32) -> u32),
        entry!(0x00d2_c9d0, hk_liquid_action_clone(u32, u32, u32) -> u32),
        entry!(0x00d3_27e0, hkp_height_field_agent_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00d3_fe10, get_offset(u32, Ptr, u32, u32) -> u32),
        entry!(0x00d4_0180, hkp_box_box_agent_cleanup(Ptr, u32)),
        entry!(0x00d4_7130, hk_class_retrieve_member(Ptr, i32, Ptr, Ptr) -> u32),
        entry!(0x00d4_7860, hk_default_builtin_type_registry_init()),
        entry!(
            0x00d4_7a50,
            hk_dynamic_class_name_registry_register_list(Ptr, u32)
        ),
        entry!(0x00d4_abf0, hkpstorageextendedmeshshape_initialize_offset(Ptr, Ptr) -> Ptr),
        entry!(0x00d4_d4a0, hkp_spring_action_clone(Ptr, u32, u32) -> Ptr),
        entry!(0x00d4_d980, hkp_dashpot_action_constructor(Ptr, u32, u32, u32) -> Ptr),
    ]
}
