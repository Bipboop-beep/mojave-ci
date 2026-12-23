use engine_core::{args, entry, AbiFn, Engine, Ptr};

use super::components::{
    component_allocator, component_big_array_release, component_free_havok_array,
    component_move_small_array, component_release_havok_array,
};

pub(super) fn component_copy_quiet(e: &mut Engine, from: u32, to: u32) {
    let bits = e.mem.u32(from);
    e.mem.set_u32(to, engine_core::x87::x87_quiet_bits(bits));
}

fn component_small_array_free_block(e: &mut Engine, array: u32, element_size: u32) {
    const FIELD_6: u32 = 6;
    const MASK: u32 = 0x8000;
    const SLOT: u32 = 8;
    const MASK_2: u32 = 0x3fff;
    let capacity = u32::from(e.mem.u16(array + FIELD_6));
    if (capacity & MASK) == 0 {
        let data = e.mem.u32(array);
        let allocator = component_allocator(e);
        e.vcall(
            allocator,
            SLOT,
            &args![data, (capacity & MASK_2) * element_size],
        );
    }
}

fn component_release_pairs(e: &mut Engine, array: u32) {
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const DONT_DEALLOCATE_FLAG: u32 = 0x8000_0000;
    const SLOT: u32 = 0x10;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const SHIFT: u32 = 3;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(array + FIELD_8);
    e.mem.set_u32(array + FIELD_4, 0);
    if (capacity & DONT_DEALLOCATE_FLAG) == 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            SLOT,
            &args![data, (capacity & CAPACITY_MASK) << SHIFT],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + FIELD_8, DONT_DEALLOCATE_FLAG);
}

fn component_array_make_room(e: &mut Engine, array: u32, element_size: u32) {
    const FIELD_8: u32 = 8;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = e.mem.u32(array + FIELD_8) & CAPACITY_MASK;
    if e.mem.u32(array + FIELD_4) == capacity {
        let heap = e.mem.u32(router + FIELD_10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(heap),
                crate::word_as(array),
                crate::word_as(element_size)
            )
        );
    }
}

fn component_push_handle_pair(e: &mut Engine, pairs: u32, first: u32, second: u32) {
    const ARGUMENT: u32 = 8;
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 8;
    const FIELD_1: u32 = 1;
    const FIELD_C: u32 = 0xc;
    component_array_make_room(e, pairs, ARGUMENT);
    let size = e.mem.u32(pairs + FIELD_4);
    let slot = e.mem.u32(pairs) + (size * STRIDE);
    e.mem.set_u32(pairs + FIELD_4, size + FIELD_1);
    let first_handle = e.mem.u32(first + FIELD_C);
    e.mem.set_u32(slot, first_handle);
    let second_handle = e.mem.u32(second + FIELD_C);
    e.mem.set_u32(slot + FIELD_4, second_handle);
}

// Typed from 00c67260
pub fn bhkworld_update_sp_world_object(e: &mut Engine, collision_object: Ptr, request: Ptr) {
    const SP_WORLD_OBJECT: u32 = 0x10;
    const SLOT: u32 = 0x40;
    const STEP: u32 = 8;
    const FRAME_BYTES: u32 = 4;
    const STEP_2: u32 = 0xc;
    const STEP_3: u32 = 4;
    let world_object = Ptr::<()>::new(e.mem.u32(collision_object.byte_add(SP_WORLD_OBJECT).addr()));
    if world_object.is_null() {
        return;
    }
    let body = e.vcall(world_object.addr(), SLOT, &args![]).u32();
    if body == 0 {
        return;
    }
    let havok_object = e.mem.u32(body.wrapping_add(STEP));
    if havok_object != 0 {
        let active = e.with_stack(FRAME_BYTES, |e, slot| {
            e.mem.set_u32(slot.addr(), collision_object.addr());
            let found = engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_bff0, crate::havok::entity_lifecycle::hkpentity_sdk::hkp_entity_is_active(e,crate::word_as(havok_object),crate::word_as(slot)); registers havok_object, slot).u32();
            e.mem.u8(found) != 0
        });
        if active {
            let count = e.mem.u32(request.addr().wrapping_add(STEP_2));
            e.mem
                .set_u32(request.addr().wrapping_add(STEP_2), count.wrapping_add(1));
        }
    }
    e.mem.set_u8(request.addr().wrapping_add(STEP_3), 0);
}

// Typed from 00c68f00
pub fn bhkworld_update_i_batch_remove(e: &mut Engine, this: Ptr, partial: u8) {
    const I_BATCH_REMOVE: u32 = 0x1c;
    const I_ENTITY_REMOVE_BATCH_COUNT: u32 = 0x50;
    let level = e.mem.u32(this.byte_add(I_BATCH_REMOVE).addr());
    if level != 0 {
        e.mem
            .set_u32(this.byte_add(I_BATCH_REMOVE).addr(), level - 1);
        if (level - 1) == 0 {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_8a00, crate::havok::operations::bhkworld_invoke_in_order(e, crate::word_as(this), crate::word_as(partial)); words this, partial);
        }
    } else {
        if (e.mem.u32(this.byte_add(I_ENTITY_REMOVE_BATCH_COUNT).addr()) != 0) && (partial == 0) {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_79a0, crate::havok::world_queries::flush_entity_removals(e, crate::word_as(this)); inline);
        }
    }
}

// Typed from 00c69e10
pub fn bhk_world_add_objects(
    e: &mut Engine,
    this: Ptr,
    object: Ptr,
    flag_a: u8,
    flag_b: u8,
    word: u32,
    skip_check: u8,
) -> bool {
    const B_ADDED: u32 = 0x14;
    const FRAME_BYTES: u32 = 0x1c;
    const FIELD_4: u32 = 4;
    const GLOBAL_ADD_PRELUDE_FLAG: u32 = 0x0126_77a1;
    const FIELD_8: u32 = 8;
    const VALUE: u32 = 0xa;
    const REQUEST_CALLBACK_TABLE: u32 = 0x011a_fe88;
    const STRIDE: u32 = 4;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    if object.is_null() {
        return false;
    }
    if (skip_check == 0) && (!super::display_streams::object_is_registered(e, object)) {
        return false;
    }
    e.mem.set_u8(this.byte_add(B_ADDED).addr(), u8::from(true));
    e.with_stack(FRAME_BYTES, |e, request| {
        let base = request.addr();
        e.mem.set_u32(base, this.addr());
        e.mem.set_u8(base + FIELD_4, flag_a);
        if e.mem.u8(GLOBAL_ADD_PRELUDE_FLAG) != 0 {
            e.mem.set_u32(base + FIELD_8, VALUE);
            let callback = e.mem.u32(REQUEST_CALLBACK_TABLE + VALUE * STRIDE);
            if callback != 0 {
                e.inline_helper()
                    .call(0x00c6_8900, &args![object, request, callback]);
            }
        }
        let attach = (flag_b != 0) && ((e.mem.u32(object.addr() + FIELD_1C)) != 0);
        e.mem.set_u32(base + FIELD_8, 0);
        e.mem.set_u32(base + FIELD_C, u32::from(attach));
        e.mem.set_u32(base + FIELD_10, word);
        e.mem.set_u32(base + FIELD_14, 0);
        e.mem.set_u32(base + FIELD_18, 1);
        let callback = e.mem.u32(REQUEST_CALLBACK_TABLE);
        if callback != 0 {
            e.inline_helper()
                .call(0x00c6_8900, &args![object, request, callback]);
        }
    });
    true
}

// Typed from 00c6a810
pub fn bhk_world_set_debug_display(e: &mut Engine, this: Ptr, object: Ptr, enabled: u8) {
    const FIELD_16: u32 = 0x16;
    const B_DEBUG_DISPLAY: u32 = 0x16;
    const FRAME_BYTES: u32 = 0x1c;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const VALUE: u32 = 6;
    const FIELD_C: u32 = 0xc;
    const REQUEST_CALLBACK_TABLE: u32 = 0x011a_fe88;
    const STRIDE: u32 = 4;
    e.mem.set_u8(this.addr() + FIELD_16, enabled);
    if !object.is_null() {
        let flag = e.mem.u8(this.byte_add(B_DEBUG_DISPLAY).addr()) != 0;
        e.with_stack(FRAME_BYTES, |e, request| {
            let base = request.addr();
            e.mem.set_u32(base, 0);
            e.mem.set_u8(base + FIELD_4, 1);
            e.mem.set_u32(base + FIELD_8, VALUE);
            e.mem.set_u32(base + FIELD_C, u32::from(flag));
            let callback = e.mem.u32(REQUEST_CALLBACK_TABLE + VALUE * STRIDE);
            if callback != 0 {
                e.inline_helper()
                    .call(0x00c6_8900, &args![object, request, callback]);
            }
        });
    }
}

// Typed from 00c6b540
pub fn update_call(e: &mut Engine, this: Ptr, flag: u32) {
    const FIELD_18: u32 = 0x18;
    const FIELD_30: u32 = 0x30;
    const TRIMMED_FLAG: u32 = 0x0126_77a2;
    const LIMIT: u32 = 0xbb8;
    const VALUE: u32 = 0xbb8;
    const TRIM_LIMIT: u32 = 0x011a_fe80;
    const FIELD_2C: u32 = 0x2c;
    const STRIDE: u32 = 4;
    let me = this.addr();
    let counter = e.mem.u32(me + FIELD_18);
    if counter == 0 {
        if (e.mem.u32(me + FIELD_30) != 0) && ((flag.to_le_bytes()[0]) == 0) {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_8a40, crate::havok::world_object_updates::bhkworld_world::flush_of_entity_additions_clamps_and_empties_the_batch(e,crate::word_as(this)));
        }
        return;
    }
    let counter = counter - 1;
    e.mem.set_u32(me + FIELD_18, counter);
    if counter != 0 {
        return;
    }
    if (flag.to_le_bytes()[0]) == 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_8a40, crate::havok::world_object_updates::bhkworld_world::flush_of_entity_additions_clamps_and_empties_the_batch(e,crate::word_as(this)));
    } else {
        let size = e.mem.u32(me + FIELD_30);
        if (size != 0) && (e.mem.u8(TRIMMED_FLAG) == 0) {
            if size >= LIMIT {
                e.mem.set_u32(me + FIELD_30, VALUE);
            }
            let size = e.mem.u32(me + FIELD_30);
            let count = size.min(e.mem.u32(TRIM_LIMIT));
            let rest = size - count;
            let list = e.mem.u32(me + FIELD_2C);
            let chunk = list.wrapping_add(rest.wrapping_mul(STRIDE));
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c6_74d0,
                crate::havok::world_queries::flush_entity_additions(
                    e,
                    crate::word_as(this),
                    crate::word_as(chunk),
                    crate::word_as(count)
                )
            );
            e.mem.set_u32(me + FIELD_30, rest);
            e.mem.set_u8(TRIMMED_FLAG, 1);
        }
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_76e0,
        crate::havok::world_queries::flush_phantom_additions(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_aac0,
        crate::havok::world_queries::flush_action_additions(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_7850,
        crate::havok::world_queries::flush_constraint_additions(e, crate::word_as(this))
    );
}

// Typed from 00c747b0
pub fn bhkragdollcontroller_get_frame_bytes(e: &mut Engine, this: Ptr) -> u32 {
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0xb4;
    const STEP: u32 = 4;
    let result = e.with_stack(FRAME_BYTES, |e, scratch| {
        e.vcall(this.addr(), SLOT, &args![scratch]).u32()
    });
    if result != 0 {
        result.wrapping_sub(STEP)
    } else {
        0
    }
}

// Typed from 00c74d50
pub fn bhkragdollcontroller_initialize(e: &mut Engine, destination: Ptr, source: Ptr) -> Ptr {
    const FRAME_BYTES: u32 = 0x10;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_10: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const FIELD_14: u32 = 0x14;
    const FIELD_8: u32 = 8;
    const FIELD_18: u32 = 0x18;
    const FIELD_C: u32 = 0xc;
    const FIELD_24: u32 = 0x24;
    const FIELD_20: u32 = 0x20;
    const FIELD_30: u32 = 0x30;
    let from = source.addr();
    let to = destination.addr();
    e.with_stack(FRAME_BYTES, |e, quaternion| {
        let q = quaternion.addr();
        component_copy_quiet(e, from + FIELD_1C, q);
        component_copy_quiet(e, from + FIELD_10, q + FIELD_4);
        component_copy_quiet(e, from + FIELD_14, q + FIELD_8);
        component_copy_quiet(e, from + FIELD_18, q + FIELD_C);
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x00a3_8560,
            crate::animation::blend::normalize(e, crate::word_as(quaternion))
        );
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x004f_0180,
            crate::animation::bip::to_rotation(
                e,
                crate::word_as(quaternion),
                crate::word_as(destination)
            )
        );
    });
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8620,
        crate::cell_refs::tes_p2::fn_00458620(
            e,
            crate::word_as(to + FIELD_24),
            crate::word_as(source)
        )
    );
    component_copy_quiet(e, from + FIELD_20, to + FIELD_30);
    destination
}

// Typed from 00c75c00
pub fn bhk_ragdoll_controller_reset_pose(
    e: &mut Engine,
    world: u32,
    array: u32,
    flag: u32,
    mode: u32,
) {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 0x38;
    const COUNT: u32 = 3;
    const FIELD_28: u32 = 0x28;
    const VALUE: u32 = 4;
    const FIELD_58: u32 = 0x58;
    const COUNT_2: u32 = 9;
    const FIELD_34: u32 = 0x34;
    const FRAME_BYTES: u32 = 0x10;
    const LIMIT: u32 = 4;
    const MASK: u32 = 0xff;
    let count = e.mem.u32(array + FIELD_8);
    for index in 0..count {
        let element = e
            .mem
            .u32(array + FIELD_4)
            .wrapping_add(index.wrapping_mul(STRIDE));
        let object = e.mem.u32(element);
        for word in 0..COUNT {
            let value = e.mem.u32((element + FIELD_28) + VALUE * word);
            e.mem.set_u32((object + FIELD_58) + VALUE * word, value);
        }
        for word in 0..COUNT_2 {
            let value = e.mem.u32((element + FIELD_4) + VALUE * word);
            e.mem.set_u32((object + FIELD_34) + VALUE * word, value);
        }
    }
    e.with_stack(FRAME_BYTES, |e, record| {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(world), crate::word_as(record))
        );
    });
    if (mode != LIMIT) && (mode != 0) {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_a350, crate::havok::display_streams::bhk_world_set_motion(e, crate::word_as(world), crate::word_as(mode), crate::word_as(1u32), crate::word_as(0u32), crate::word_as(1u32)); words world, mode, 1u32, 0u32, 1u32);
    }
    if (flag & MASK) != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_0330,
            crate::havok::world_queries::bhk_util_functions_set_c_o_use_vel(
                e,
                crate::word_as(flag),
                crate::word_as(world)
            )
        );
    }
}

// Typed from 00c760f0
pub fn bhkragdollcontroller_update_stride(e: &mut Engine, base: u32, count: u32) {
    const STRIDE: u32 = 0x38;
    const FIELD_4: u32 = 4;
    for index in 0..count {
        let element = base.wrapping_add(index.wrapping_mul(STRIDE));
        if element != 0 {
            e.mem.set_u32(element, 0);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a8_6bf0,
                crate::dispatch::math::make_identity(e, crate::word_as(element + FIELD_4))
            );
        }
    }
}

// Typed from 00c76180
pub fn bhkragdollcontroller_update_offset(e: &mut Engine, this: Ptr, count: u32, used: u32) {
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const SLOT_2: u32 = 0xc;
    const SLOT_3: u32 = 8;
    let array = this.addr();
    let data = e.mem.u32(array + FIELD_4);
    if data == 0 {
        let block = e.vcall(array, SLOT, &args![count]).u32();
        e.mem.set_u32(array + FIELD_C, count);
        e.mem.set_u32(array + FIELD_4, block);
    } else {
        if used == e.mem.u32(array + FIELD_C) {
            let block = e.vcall(array, SLOT_2, &args![data, count]).u32();
            e.mem.set_u32(array + FIELD_4, block);
        } else {
            let block = e.vcall(array, SLOT, &args![count]).u32();
            let old = e.mem.u32(array + FIELD_4);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_49f0, crate::havok::ragdoll_motion::move_elements(e, crate::word_as(block), crate::word_as(old), crate::word_as(used)); inline);
            let old = e.mem.u32(array + FIELD_4);
            e.vcall(array, SLOT_3, &args![old]);
            e.mem.set_u32(array + FIELD_4, block);
        }
    }
}

// Typed from 00c7a230
pub fn bhk_ragdoll_controller_update_constraints_world(e: &mut Engine, this: Ptr, add: u8) {
    const FIELD_48: u32 = 0x48;
    const FIELD_14: u32 = 0x14;
    const FIELD_8: u32 = 8;
    const FIELD_350: u32 = 0x350;
    const FIELD_18: u32 = 0x18;
    const STRIDE: u32 = 4;
    let list = e.mem.u32(this.addr() + FIELD_48);
    let array = e.mem.u32(list + FIELD_14);
    let first = e.mem.u32(array);
    let holder = if first != 0 {
        e.mem.u32(first + FIELD_8)
    } else {
        0u32
    };
    let worlds = e.mem.u32(list + FIELD_8);
    let world = e.mem.u32(worlds);
    if world == 0 {
        return;
    }
    let world_object = e.mem.u32(world + FIELD_8);
    if world_object == 0 {
        return;
    }
    if add != 0 {
        if holder != 0 {
            return;
        }
    } else {
        if holder == 0 {
            return;
        }
    }
    let target = e.mem.u32(world_object + FIELD_350);
    let count = e.mem.i32(list + FIELD_18);
    for index in 0..count {
        let array = e.mem.u32(list + FIELD_14);
        let entry = e.mem.u32(
            array.wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE)),
        );
        let held = e.mem.u32(entry + FIELD_8) != 0;
        if (add != 0) && (!held) {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c6_b320,
                crate::havok::world_queries::bhk_world_add_ov2(
                    e,
                    crate::word_as(target),
                    crate::word_as(entry)
                )
            );
        } else {
            if (add == 0) && held {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_8d50,
                    crate::havok::world_queries::bhk_world_remove_ov3(
                        e,
                        crate::word_as(target),
                        crate::word_as(entry)
                    )
                );
            }
        }
    }
}

// Typed from 00c7a8d0
pub fn bhk_ragdoll_controller_enable_ragdoll_anim(e: &mut Engine, this: Ptr) {
    const FIELD_41: u32 = 0x41;
    const FIELD_4C: u32 = 0x4c;
    const FIELD_222: u32 = 0x222;
    const FIELD_42: u32 = 0x42;
    const FIELD_220: u32 = 0x220;
    const FIELD_43: u32 = 0x43;
    const FIELD_223: u32 = 0x223;
    const FIELD_21D: u32 = 0x21d;
    const FIELD_21E: u32 = 0x21e;
    const FIELD_28E: u32 = 0x28e;
    const FIELD_48: u32 = 0x48;
    const FIELD_14: u32 = 0x14;
    const FIELD_8: u32 = 8;
    const FIELD_350: u32 = 0x350;
    const FIELD_18: u32 = 0x18;
    const STRIDE: u32 = 4;
    let base = this.addr();
    if e.mem.u8(base + FIELD_41) == 0 {
        let object = e.mem.u32(base + FIELD_4C);
        if object != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cd_b3e0,
                crate::havok::lifecycle::hka_ragdoll_rigid_body_controller_reinitialize(
                    e,
                    crate::word_as(object)
                )
            );
        }
    }
    let previous = e.mem.u8(base + FIELD_222);
    let enabled = e.mem.u8(base + FIELD_42);
    let now = u8::from(e.mem.u8(base + FIELD_220) != 0);
    e.mem.set_u8(base + FIELD_41, enabled);
    e.mem.set_u8(base + FIELD_43, 0);
    e.mem.set_u8(base + FIELD_222, now);
    if (previous != 0) && (now == 0) {
        e.mem.set_u8(base + FIELD_223, 1);
    }
    let flag = u8::from(e.mem.u8(base + FIELD_21D) != 0);
    e.mem.set_u8(base + FIELD_21E, flag);
    if (e.mem.u8(base + FIELD_28E) != 0) || (enabled == 0) {
        return;
    }
    let list = e.mem.u32(base + FIELD_48);
    let array = e.mem.u32(list + FIELD_14);
    let first = e.mem.u32(array);
    let holder = if first != 0 {
        e.mem.u32(first + FIELD_8)
    } else {
        0u32
    };
    let worlds = e.mem.u32(list + FIELD_8);
    let world = e.mem.u32(worlds);
    if world == 0 {
        return;
    }
    let world_object = e.mem.u32(world + FIELD_8);
    if (world_object == 0) || (holder == 0) {
        return;
    }
    let target = e.mem.u32(world_object + FIELD_350);
    let count = e.mem.i32(list + FIELD_18);
    for index in 0..count {
        let array = e.mem.u32(list + FIELD_14);
        let entry = e.mem.u32(
            array.wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE)),
        );
        if e.mem.u32(entry + FIELD_8) != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c6_8d50,
                crate::havok::world_queries::bhk_world_remove_ov3(
                    e,
                    crate::word_as(target),
                    crate::word_as(entry)
                )
            );
        }
    }
}

// Typed from 00c7bfd0
pub fn bhkragdollcontroller_initialize_offset(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_C: u32 = 0xc;
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x0107_8a5c;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_28: u32 = 0x28;
    const FIELD_34: u32 = 0x34;
    const RECORD_2: u32 = 0x8000_0000;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_30: u32 = 0x30;
    const FIELD_38: u32 = 0x38;
    const FIELD_39: u32 = 0x39;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_4C: u32 = 0x4c;
    const FIELD_50: u32 = 0x50;
    const FIELD_40: u32 = 0x40;
    const FIELD_44: u32 = 0x44;
    const FIELD_48: u32 = 0x48;
    let record = this.addr();
    e.mem.set_f32(record + FIELD_C, 0.0f32);
    for offset in [FIELD_0, FIELD_4, FIELD_8] {
        e.mem.set_u32(record + offset, 0);
    }
    component_copy_quiet(e, RECORD, record + FIELD_10);
    for offset in [FIELD_14, FIELD_18] {
        e.mem.set_u32(record + offset, 0);
    }
    for offset in [FIELD_1C, FIELD_28, FIELD_34] {
        e.mem.set_u32(record + offset, RECORD_2);
    }
    for offset in [FIELD_20, FIELD_24, FIELD_2C, FIELD_30] {
        e.mem.set_u32(record + offset, 0);
    }
    e.mem.set_u8(record + FIELD_38, 1);
    e.mem.set_u8(record + FIELD_39, 1);
    e.mem.set_u32(record + FIELD_3C, 0);
    e.mem.set_f32(record + FIELD_4C, 1.0f32);
    e.mem.set_f32(record + FIELD_50, 1.0f32);
    for offset in [FIELD_40, FIELD_44, FIELD_48] {
        e.mem.set_u32(record + offset, 0);
    }
    this
}

// Typed from 00c7d810
pub fn bhk_ragdoll_controller_sync_ragdoll_to_3d(e: &mut Engine, this: Ptr) {
    const FIELD_58: u32 = 0x58;
    const FRAME_BYTES: u32 = 0x34;
    const COUNT: u32 = 0xd;
    const FIELD_68: u32 = 0x68;
    const VALUE: u32 = 4;
    const FRAME_BYTES_2: u32 = 0x24;
    const FIELD_60: u32 = 0x60;
    const COUNT_2: u32 = 9;
    const FIELD_30: u32 = 0x30;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const FIELD_4C: u32 = 0x4c;
    let base = this.addr();
    let world = e.mem.u32(base + FIELD_58);
    e.with_stack(FRAME_BYTES, |e, record_ptr| {
        let record = record_ptr.addr();
        for index in 0..COUNT {
            let value = e.mem.u32((world + FIELD_68) + VALUE * index);
            e.mem.set_u32(record + VALUE * index, value);
        }
        e.with_stack(FRAME_BYTES_2, |e, result| {
            let product = e
                .call(0x0043_f8d0, &args![base + FIELD_60, result, record])
                .u32();
            for index in 0..COUNT_2 {
                let value = e.mem.u32(product + VALUE * index);
                e.mem.set_u32(record + VALUE * index, value);
            }
        });
        e.mem.set_f32(record + FIELD_30, 1.0f32);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_4dd0, crate::havok::ragdoll_motion::ni2hk_ov2(e, crate::word_as(Ptr::<()>::new(base + FIELD_10)), crate::word_as(Ptr::<()>::new(record))); inline);
    });
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_9680, crate::havok::ragdoll_motion::get_sg_pose_local_space(e, crate::word_as(this)); inline);
    let saved = e.mem.u32(base + FIELD_C);
    e.mem.set_u32(base + FIELD_C, 1);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_d030, crate::havok::ragdoll_motion::update_ragdoll_rigid_bodies(e, crate::word_as(this), crate::word_as(0u32)); inline);
    e.mem.set_u32(base + FIELD_C, saved);
    let controller = e.mem.u32(base + FIELD_4C);
    if controller != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cd_b3e0,
            crate::havok::lifecycle::hka_ragdoll_rigid_body_controller_reinitialize(
                e,
                crate::word_as(controller)
            )
        );
    }
}

// Typed from 00c7dc40
pub fn hka_skeleton_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_40: u32 = 0x40;
    const FIELD_3C: u32 = 0x3c;
    const STRIDE: u32 = 8;
    const ARGUMENT: u32 = 8;
    const FIELD_34: u32 = 0x34;
    const FIELD_30: u32 = 0x30;
    const STRIDE_2: u32 = 4;
    const ARGUMENT_2: u32 = 4;
    const FIELD_24: u32 = 0x24;
    const ARGUMENT_3: u32 = 0x30;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_18: u32 = 0x18;
    const FIELD_C: u32 = 0xc;
    const ARGUMENT_4: u32 = 2;
    const FIELD_8: u32 = 8;
    const SKELETON_VTABLE: u32 = 0x0102_e388;
    let base = this.addr();
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let count = e.mem.i32(base + FIELD_40);
    let data = e.mem.u32(base + FIELD_3C);
    for index in 0..u32::from_ne_bytes(count.max(0).to_ne_bytes()) {
        let slot = data.wrapping_add(index.wrapping_mul(STRIDE));
        let element = e.mem.u32(slot);
        if element != 0 {
            e.call(0x00c9_05b0, &args![element]);
        }
        e.mem.set_u32(slot, 0);
    }
    component_free_havok_array(e, allocator, base + FIELD_3C, ARGUMENT);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let count = e.mem.i32(base + FIELD_34);
    let data = e.mem.u32(base + FIELD_30);
    for index in 0..u32::from_ne_bytes(count.max(0).to_ne_bytes()) {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c00,
            crate::havok::operations::hk_string_ptr_dtor(
                e,
                crate::word_as(data.wrapping_add(index.wrapping_mul(STRIDE_2)))
            )
        );
    }
    component_free_havok_array(e, allocator, base + FIELD_30, ARGUMENT_2);
    component_release_havok_array(e, base + FIELD_24, ARGUMENT_3);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let count = e.mem.i32(base + FIELD_1C);
    let data = e.mem.u32(base + FIELD_18);
    for index in 0..u32::from_ne_bytes(count.max(0).to_ne_bytes()) {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c00,
            crate::havok::operations::hk_string_ptr_dtor(
                e,
                crate::word_as(data.wrapping_add(index.wrapping_mul(STRIDE)))
            )
        );
    }
    component_free_havok_array(e, allocator, base + FIELD_18, ARGUMENT);
    component_release_havok_array(e, base + FIELD_C, ARGUMENT_4);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(base + FIELD_8))
    );
    e.mem.set_u32(base, SKELETON_VTABLE);
}

// Typed from 00c806b0
pub fn bhkutilfunctions_update_frame_bytes(e: &mut Engine, node: Ptr, ray: u32, flag: u32) -> u32 {
    const FRAME_BYTES: u32 = 0x3c;
    e.with_stack(FRAME_BYTES, |e, best| {
        e.mem.set_u32(best.addr(), 0);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_fcc0, crate::havok::world_queries::nearest_ray_hit(e, crate::word_as(node), crate::word_as(ray), crate::word_as(best), crate::word_as(flag)); inline);
        e.mem.u32(best.addr())
    })
}

// Typed from 00c856f0
pub fn hkmemoryrouter_get_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_14: u32 = 0x14;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_10: u32 = 0x10;
    const FIELD_18: u32 = 0x18;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x30;
    let mut answer = 0u32;
    for offset in [FIELD_14, FIELD_1C, FIELD_10, FIELD_18, FIELD_C] {
        let object = e.mem.u32(this.addr() + offset);
        answer = e.vcall(object, SLOT, &args![]).u32();
    }
    answer
}

// Typed from 00c85770
pub fn hk_memory_router_hk_memory_router(e: &mut Engine, this: Ptr) -> Ptr {
    const COUNT: u32 = 8;
    const STRIDE: u32 = 4;
    for word in 0..COUNT {
        e.mem.set_u32(this.addr() + word * STRIDE, 0);
    }
    this
}

// Typed from 00c8b1d0
pub fn bhk_list_shape_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0xb4;
    const FIELD_1E5: u32 = 0x1e5;
    const SLOT_2: u32 = 0xa8;
    const FIELD_10: u32 = 0x10;
    const FIELD_4: u32 = 4;
    let me = this.addr();
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_4670,
        crate::nimain::stream::read_multiple_link_ids(e, Ptr::new(stream))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4d00,
        crate::havok::shape_queries_and_streams::bhkshape_geometry::bhk_shape_load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    let info = e.with_stack(FRAME_BYTES, |e, created| {
        e.vcall(me, SLOT, &args![created]).u32()
    });
    if e.mem.u8(stream + FIELD_1E5) != 1 {
        let size = e.vcall(me, SLOT_2, &args![]).u32();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_0930,
            crate::havok::methods::bhk_stream_swap_hk_array(
                e,
                crate::word_as(info),
                crate::word_as(size),
                crate::word_as(info + FIELD_10)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_0930,
            crate::havok::methods::bhk_stream_swap_hk_array(
                e,
                crate::word_as(info),
                crate::word_as(size),
                crate::word_as(info + FIELD_4)
            )
        );
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_10f0,
        crate::havok::shape_queries_and_streams::bhkstream_dispatch::bhk_stream_load_binary_ov2(
            e,
            crate::word_as(stream),
            crate::word_as(info + FIELD_10)
        )
    );
}

// Typed from 00c8d2f0
pub fn bhk_rigid_body_create_display_geometry(e: &mut Engine, this: Ptr, argument: u32) -> u32 {
    const FRAME_BYTES: u32 = 0x1c;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0xec;
    const COORDINATE_JACK_SIZE: u32 = 0x0105_0c48;
    const COUNT: u32 = 3;
    const VALUE: u32 = 4;
    const FIELD_58: u32 = 0x58;
    const SLOT_2: u32 = 0xdc;
    let node = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5d70,
        crate::havok::world_object::create_display_geometry(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
    if node == 0 {
        return 0;
    }
    e.with_stack(FRAME_BYTES, |e, scratch| {
        let point = scratch.addr();
        let vector = point + FIELD_C;
        e.vcall(this.addr(), SLOT, &args![vector]);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8620,
            crate::cell_refs::tes_p2::fn_00458620(e, crate::word_as(point), crate::word_as(vector))
        );
        let size = engine_core::x87::x87_quiet_bits(e.mem.u32(COORDINATE_JACK_SIZE));
        let jack = engine_core::typed_call!(
            crate::geometry::FAMILY,
            0x00c5_9200,
            crate::geometry::test_objects::coordinate_axes(e, crate::word_as(size))
        );
        if jack != 0 {
            for axis in 0..COUNT {
                let value = e.mem.u32(point + VALUE * axis);
                e.mem.set_u32((jack + FIELD_58) + VALUE * axis, value);
            }
            e.vcall(node, SLOT_2, &args![jack, 1u32]);
        }
    });
    node
}

// Typed from 00c8d440
pub fn bhk_rigid_body_set_havok_assert_state(e: &mut Engine, _unused_this: Ptr, state: u32) {
    const HAVOK_ERROR_OBJECT: u32 = 0x0126_8360;
    const MASK: u32 = 0xff;
    const FIELD_F043D534: u32 = 0xf043_d534;
    const FIELD_F02E32E1: u32 = 0xf02e_32e1;
    const FIELD_F02E32E2: u32 = 0xf02e_32e2;
    const FIELD_F02132DF: u32 = 0xf021_32df;
    const SLOT: u32 = 0x10;
    let object = e.mem.u32(HAVOK_ERROR_OBJECT);
    let value = state & MASK;
    for id in [
        FIELD_F043D534,
        FIELD_F02E32E1,
        FIELD_F02E32E2,
        FIELD_F02132DF,
    ] {
        e.vcall(object, SLOT, &args![id, value]);
    }
}

// Typed from 00c8f3c0
pub fn bhk_rigid_body_link_object(e: &mut Engine, this: Ptr, stream: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_59e0,
        crate::havok::world_object::link_object(e, crate::word_as(this), crate::word_as(stream))
    );
    let mut remaining = engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3460,
        crate::nimain::stream::get_number_of_link_ids(e, Ptr::new(stream))
    );
    if remaining != 0 {
        loop {
            let linked = engine_core::typed_call!(
                crate::nimain::FAMILY,
                0x00a6_3430,
                crate::nimain::stream::get_object_from_link_id(e, Ptr::new(stream))
            );
            if linked != 0 {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_ef80, crate::havok::ragdoll_motion::add_act_con(e, crate::word_as(this), crate::word_as(linked)); inline);
            }
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
}

// Typed from 00c90360
pub fn calc_content_statistics(e: &mut Engine, this: Ptr, collector: Ptr, class: Ptr) {
    const SKIPPED_CLASS: u32 = 0x0126_8748;
    const FRAME_BYTES: u32 = 4;
    if (class.addr() == 0) || (class.addr() == SKIPPED_CLASS) {
        return;
    }
    let has_contents = e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), class.addr());
        let out = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_6170,
            crate::havok::entity_simulation::hk_statistics_collector_util_has_contents(
                e,
                crate::word_as(slot),
                crate::word_as(class)
            )
        );
        e.mem.u8(out)
    });
    if has_contents != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_6920,
            crate::havok::entity_simulation::hk_statistics_collector_util_add_class_contents_all(
                e,
                crate::word_as(this),
                crate::word_as(class),
                crate::word_as(collector)
            )
        );
    }
}

// Typed from 00c987e0
#[allow(clippy::too_many_arguments)]
pub fn hkdebugdisplay_invoke_qs_transform_from_transform(
    e: &mut Engine,
    this: Ptr,
    transform: u32,
    from: u32,
    to: u32,
    colour: u32,
    id_a: u32,
    id_b: u32,
) {
    const FRAME_BYTES: u32 = 0x50;
    const FIELD_F: u32 = 0xf;
    const VALUE: u32 = 0xf;
    e.with_stack(FRAME_BYTES, |e, block| {
        let local = (block.addr() + FIELD_F) & (!VALUE);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ce_52e0,
            crate::havok::entity_simulation::update_frame_bytes(
                e,
                crate::word_as(local),
                crate::word_as(transform)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_8780,
            crate::havok::world_shapes::hkdebugdisplay_invoke_transform_point(
                e,
                crate::word_as(this),
                crate::word_as(local),
                crate::word_as(from),
                crate::word_as(to),
                crate::word_as(colour),
                crate::word_as(id_a),
                crate::word_as(id_b)
            )
        );
    });
}

// Typed from 00c98be0
#[allow(clippy::too_many_arguments)]
pub fn hkdebugdisplay_invoke_transform_point(
    e: &mut Engine,
    this: Ptr,
    transform: u32,
    point: u32,
    size: f32,
    colour: u32,
    id_a: u32,
    id_b: u32,
) {
    const FRAME_BYTES: u32 = 0x40;
    const FIELD_F: u32 = 0xf;
    const VALUE: u32 = 0xf;
    e.with_stack(FRAME_BYTES, |e, block| {
        let local = (block.addr() + FIELD_F) & (!VALUE);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f7a0,
            crate::havok::vector_geometry::rotate_scaled_vector(
                e,
                crate::word_as(local),
                crate::word_as(transform),
                crate::word_as(point)
            )
        );
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_8b60, crate::havok::debug_display_ops::hkdebugdisplay_record::the_axes_cross_runs_a_line_through_the_centre_along_each_axis(e,crate::word_as(this),crate::word_as(local),crate::word_as(engine_core::x87::x87_quiet(size)),crate::word_as(colour),crate::word_as(id_a),crate::word_as(id_b)));
    });
}

// Typed from 00c98c30
#[allow(clippy::too_many_arguments)]
pub fn hkdebugdisplay_invoke_transform_point_by_rows(
    e: &mut Engine,
    this: Ptr,
    transform: u32,
    point: u32,
    size: f32,
    colour: u32,
    id_a: u32,
    id_b: u32,
) {
    const FRAME_BYTES: u32 = 0x40;
    const FIELD_F: u32 = 0xf;
    const VALUE: u32 = 0xf;
    e.with_stack(FRAME_BYTES, |e, block| {
        let local = (block.addr() + FIELD_F) & (!VALUE);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                crate::word_as(local),
                crate::word_as(transform),
                crate::word_as(point)
            )
        );
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_8b60, crate::havok::debug_display_ops::hkdebugdisplay_record::the_axes_cross_runs_a_line_through_the_centre_along_each_axis(e,crate::word_as(this),crate::word_as(local),crate::word_as(engine_core::x87::x87_quiet(size)),crate::word_as(colour),crate::word_as(id_a),crate::word_as(id_b)));
    });
}

// Typed from 00c996e0
#[allow(clippy::too_many_arguments)]
pub fn hkdebugdisplay_invoke_qs_transform_from_transform_2(
    e: &mut Engine,
    this: Ptr,
    transform: u32,
    point: u32,
    vector: u32,
    colour: u32,
    id_a: u32,
    id_b: u32,
) {
    const FRAME_BYTES: u32 = 0x50;
    const FIELD_F: u32 = 0xf;
    const VALUE: u32 = 0xf;
    e.with_stack(FRAME_BYTES, |e, block| {
        let local = (block.addr() + FIELD_F) & (!VALUE);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ce_52e0,
            crate::havok::entity_simulation::update_frame_bytes(
                e,
                crate::word_as(local),
                crate::word_as(transform)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_9610,
            crate::havok::debug_display_ops::hkdebugdisplay_callback::rotated_line(
                e,
                crate::word_as(this),
                crate::word_as(local),
                crate::word_as(point),
                crate::word_as(vector),
                crate::word_as(colour),
                crate::word_as(id_a),
                crate::word_as(id_b)
            )
        );
    });
}

// Typed from 00c99870
pub fn hkdebugdisplay_invoke_qs_transform_from_transform_3(
    e: &mut Engine,
    this: Ptr,
    transform: u32,
    size: f32,
    id_a: u32,
    id_b: u32,
) {
    const FRAME_BYTES: u32 = 0x50;
    const FIELD_F: u32 = 0xf;
    const VALUE: u32 = 0xf;
    e.with_stack(FRAME_BYTES, |e, block| {
        let local = (block.addr() + FIELD_F) & (!VALUE);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ce_52e0,
            crate::havok::entity_simulation::update_frame_bytes(
                e,
                crate::word_as(local),
                crate::word_as(transform)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_9720,
            crate::havok::debug_display_ops::hkdebugdisplay_callback::axis_arrows(
                e,
                crate::word_as(this),
                crate::word_as(local),
                crate::word_as(engine_core::x87::x87_quiet(size)),
                crate::word_as(id_a),
                crate::word_as(id_b)
            )
        );
    });
}

// Typed from 00c9bfa0
pub fn hkp_entity_update_cached_aabb(e: &mut Engine, this: Ptr) {
    const ENTITY_WORLD: u32 = 8;
    const ENTITY_SHAPE: u32 = 0x10;
    const FIELD_78: u32 = 0x78;
    const FRAME_BYTES: u32 = 4;
    let world = e.mem.u32(this.addr() + ENTITY_WORLD);
    if (world != 0) && ((e.mem.u32(this.addr() + ENTITY_SHAPE)) != 0) {
        let input = e.mem.u32(world + FIELD_78);
        e.with_stack(FRAME_BYTES, |e, list| {
            e.mem.set_u32(list.addr(), this.addr());
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d1_a330, crate::havok::simulation_jobs::hkpentityaabbutil_group::hkp_entity_aabb_util_entity_batch_recalc_aabb(e,crate::word_as(input),crate::word_as(list),crate::word_as(1u32)));
        });
    }
}

// Typed from 00c9c040
pub fn hkp_entity_set_cached_shape_data(e: &mut Engine, this: Ptr, world: Ptr, shape: Ptr) {
    const ENTITY_BOUNDING_CHILD_DATA: u32 = 0x54;
    const ENTITY_BOUNDING_DATA: u32 = 0x30;
    const FIELD_C: u32 = 0xc;
    const FIELD_80: u32 = 0x80;
    const FIELD_110: u32 = 0x110;
    const STRIDE: u32 = 4;
    const MASK: u8 = 0x80;
    const MASK_2: u32 = 0x100;
    const SLOT: u32 = 0x10;
    const ENTITY_MOTION_TYPE: u32 = 0xe8;
    const LIMIT: u8 = 5;
    const LIMIT_2: u8 = 4;
    const SLOT_2: u32 = 4;
    const FIELD_40: u32 = 0x40;
    let me = this.addr();
    if e.mem.u32(me + ENTITY_BOUNDING_CHILD_DATA) != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_1a80,
            crate::havok::methods::hkp_collidable_bounding_volume_data_deallocate(
                e,
                crate::word_as(me + ENTITY_BOUNDING_DATA)
            )
        );
    }
    if world.is_null() || shape.is_null() {
        return;
    }
    let shape_type = e.mem.u32(shape.addr() + FIELD_C);
    let dispatcher = e.mem.u32(world.addr() + FIELD_80);
    let flags = e.mem.u32((dispatcher + FIELD_110) + (shape_type * STRIDE));
    let second_form = ((flags.to_le_bytes()[0]) & MASK) == 0;
    if second_form && ((flags & MASK_2) == 0) {
        return;
    }
    let inner = e.vcall(shape.addr(), SLOT, &args![]).u32();
    let motion_type = e.mem.u8(me + ENTITY_MOTION_TYPE);
    if ((motion_type == LIMIT) || (motion_type == LIMIT_2)) && second_form {
        return;
    }
    let size = e.vcall(inner, SLOT_2, &args![]).u32();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_1ae0,
        crate::havok::methods::hkp_collidable_bounding_volume_data_allocate(
            e,
            crate::word_as(me + ENTITY_BOUNDING_DATA),
            crate::word_as(size)
        )
    );
    e.mem.set_u32(me + ENTITY_BOUNDING_DATA, 1);
    e.mem.set_u32(me + FIELD_40, 0);
    if e.mem.u8(me + ENTITY_MOTION_TYPE) == LIMIT {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_bfa0,
            crate::havok::entity_simulation::hkp_entity_update_cached_aabb(e, crate::word_as(this)); inline);
    }
}

// Typed from 00c9cf60
pub fn hkp_entity_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_98: u32 = 0x98;
    const ENTITY_VTABLE: u32 = 0x010c_6f7c;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0;
    const ENTITY_EXTENDED_LISTENERS: u32 = 0x214;
    const SLOT_2: u32 = 8;
    const ARGUMENT: u32 = 0x10;
    const FIELD_210: u32 = 0x210;
    const FIELD_208: u32 = 0x208;
    const ARGUMENT_2: u32 = 4;
    const FIELD_200: u32 = 0x200;
    const ENTITY_MOTION: u32 = 0xe0;
    const FIELD_C0: u32 = 0xc0;
    const ENTITY_SLAVES_DATA: u32 = 0xb4;
    const ARGUMENT_3: u32 = 2;
    const FIELD_AC: u32 = 0xac;
    const ARGUMENT_4: u32 = 0x30;
    let me = this.addr();
    let listener_object = e.mem.u32(me + FIELD_98);
    e.mem.set_u32(me, ENTITY_VTABLE);
    if listener_object != 0 {
        e.inline_helper()
            .call(0x00c9_c140, &args![this, listener_object + FIELD_8]);
        e.vcall(listener_object, SLOT, &args![1u32]);
        e.mem.set_u32(me + FIELD_98, 0);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_fe50,
        crate::havok::listeners::entity_deleted(e, crate::word_as(me))
    );
    let block = e.mem.u32(me + ENTITY_EXTENDED_LISTENERS);
    if block != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_d340,
            crate::havok::entity_simulation::hkpentity_destruct(e, crate::word_as(Ptr::<()>::new(block))); inline);
        let allocator = component_allocator(e);
        e.vcall(allocator, SLOT_2, &args![block, ARGUMENT]);
    }
    let object = e.mem.u32(me + FIELD_210);
    if object != 0 {
        e.call(0x00c9_05b0, &args![object]);
    }
    e.mem.set_u32(me + FIELD_210, 0);
    component_small_array_free_block(e, me + FIELD_208, ARGUMENT_2);
    component_small_array_free_block(e, me + FIELD_200, ARGUMENT_2);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d1_dff0,
        crate::havok::methods::hkp_keyframed_rigid_motion_destruct(
            e,
            crate::word_as(me + ENTITY_MOTION)
        )
    );
    component_big_array_release(e, me + FIELD_C0, 0);
    component_big_array_release(e, me + ENTITY_SLAVES_DATA, ARGUMENT_3);
    component_small_array_free_block(e, me + FIELD_AC, ARGUMENT_4);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_d3b0,
        crate::havok::components::hkp_world_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 00c9d340
pub fn hkpentity_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_8: u32 = 8;
    const ARGUMENT: u32 = 4;
    component_small_array_free_block(e, this.addr() + FIELD_8, ARGUMENT);
    component_small_array_free_block(e, this.addr(), ARGUMENT);
}

// Typed from 00c9e3b0
pub fn hkp_phantom_callback_shape_get_aabb_impl(
    e: &mut Engine,
    _this: Ptr,
    _transform: u32,
    _tolerance: u32,
    out: u32,
) {
    const COUNT: u32 = 8;
    const STRIDE: u32 = 4;
    for offset in 0..COUNT {
        e.mem.set_u32(out + offset * STRIDE, 0);
    }
}

// Typed from 00c9ea40
pub fn hkpshapephantom_construct(e: &mut Engine, this: Ptr, argument: u32, rotation: Ptr) -> Ptr {
    const RECORD: u32 = 0x010c_7254;
    const FRAME_BYTES: u32 = 0x10;
    const FIELD_B0: u32 = 0xb0;
    const FIELD_30: u32 = 0x30;
    const FIELD_18: u32 = 0x18;
    let base = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_ea90,
        crate::havok::methods::hkpshapephantom_construct(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
    e.mem.set_u32(base, RECORD);
    e.with_stack(FRAME_BYTES, |e, quaternion| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_26e0,
            crate::havok::operations::hk_quaternion_set(
                e,
                crate::word_as(quaternion),
                crate::word_as(rotation)
            )
        );
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_2410, crate::havok::runtime_helpers::support_90_the_record_takes_the_vector_the_unit_float_and_a_zero_vector_sdk::the_record_takes_the_vector_the_unit_float_and_a_zero_vector(e,crate::word_as(base + FIELD_B0),crate::word_as(rotation.addr() + FIELD_30),crate::word_as(quaternion)));
    });
    e.mem.set_u32(base + FIELD_18, base + FIELD_B0);
    this
}

// Typed from 00c9ec60
pub fn bhk_shape_phantom_get_transform(e: &mut Engine, this: Ptr, out: Ptr) {
    const TRANSFORM_SIZE: u32 = 0x40;
    const MATRIX_SIZE: u32 = 0x24;
    const FIELD_30: u32 = 0x30;
    e.with_stack(TRANSFORM_SIZE, |e, transform| {
        e.inline_helper().call(0x00c9_ec00, &args![this, transform]);
        engine_core::typed_call!(crate::havok::FAMILY, 0x0062_4b10, crate::havok::unplaced_a_006::hk_to_ni_rotation_copy(e, crate::word_as(out), crate::word_as(transform)); registers out, transform);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8620,
            crate::cell_refs::tes_p2::fn_00458620(
                e,
                crate::word_as(out.addr() + MATRIX_SIZE),
                crate::word_as(transform.addr() + FIELD_30)
            )
        );
    });
}

// Typed from 00c9ecb0
pub fn bhkshapephantom_invoke_world_object_copy_cinfo(e: &mut Engine, this: Ptr, cinfo: Ptr) {
    const TRANSFORM_SIZE: u32 = 0x40;
    const COUNT: u32 = 4;
    const FIELD_20: u32 = 0x20;
    const VALUE: u32 = 0x10;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5880,
        crate::havok::world_object::copy_cinfo(e, crate::word_as(this), crate::word_as(cinfo))
    );
    e.with_stack(TRANSFORM_SIZE, |e, transform| {
        e.inline_helper().call(0x00c9_ec00, &args![this, transform]);
        for vector in 0..COUNT {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x004b_4db0,
                crate::scene::unplaced_a_004::load_four_lane_floats(
                    e,
                    crate::word_as((cinfo.addr() + FIELD_20) + VALUE * vector),
                    crate::word_as(transform.addr() + VALUE * vector)
                )
            );
        }
    });
}

// Typed from 00ca49a0
pub fn ni_t_large_array_hk_ni_tri_strips_data_set_at(
    e: &mut Engine,
    this: u32,
    index: u32,
    source: u32,
) {
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const STRIDE: u32 = 8;
    let source_filled = !((e.mem.u32(source) == 0) && (e.mem.u32(source + FIELD_4) == 0));
    if index >= e.mem.u32(this + FIELD_C) {
        e.mem.set_u32(this + FIELD_C, index.wrapping_add(1));
        if source_filled {
            let count = e.mem.u32(this + FIELD_10).wrapping_add(1);
            e.mem.set_u32(this + FIELD_10, count);
        }
    } else {
        let slot = e
            .mem
            .u32(this + FIELD_4)
            .wrapping_add(index.wrapping_mul(STRIDE));
        let slot_filled = !((e.mem.u32(slot) == 0) && (e.mem.u32(slot + FIELD_4) == 0));
        if source_filled && (!slot_filled) {
            let count = e.mem.u32(this + FIELD_10).wrapping_add(1);
            e.mem.set_u32(this + FIELD_10, count);
        } else {
            if (!source_filled) && slot_filled {
                let count = e.mem.u32(this + FIELD_10).wrapping_sub(1);
                e.mem.set_u32(this + FIELD_10, count);
            }
        }
    }
    let slot = e
        .mem
        .u32(this + FIELD_4)
        .wrapping_add(index.wrapping_mul(STRIDE));
    e.inline_helper()
        .call(0x00ca_47a0, &engine_core::args![slot, source])
        .u32();
}

// Typed from 00ca4d20
pub fn ni_t_large_array_update_array_remove_all(e: &mut Engine, this: u32, out: u32) {
    const FIELD_8: u32 = 8;
    const FIELD_90: u32 = 0x90;
    const FIELD_4: u32 = 4;
    const FIELD_20: u32 = 0x20;
    const FIELD_80: u32 = 0x80;
    const FIELD_A0: u32 = 0xa0;
    const FIELD_98: u32 = 0x98;
    const STRIDE: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    const FIELD_1: u32 = 1;
    let array = out + FIELD_8;
    let length = engine_core::x87::x87_quiet_bits(e.mem.u32(this + FIELD_90));
    e.mem.set_u32(out + FIELD_4, length);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_4b20, crate::havok::triangle_and_weapon_shapes::hknitristripsshape_dispatch::ni_t_large_array_hk_ni_tri_strips_data_remove_all(e,crate::word_as(array)));
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_4db0,
        crate::scene::unplaced_a_004::load_four_lane_floats(
            e,
            crate::word_as(out + FIELD_20),
            crate::word_as(this + FIELD_80)
        )
    );
    let mut index = 0u32;
    while (i32::from_ne_bytes(index.to_ne_bytes())) < e.mem.i32(this + FIELD_A0) {
        let entry = e
            .mem
            .u32(this + FIELD_98)
            .wrapping_add(index.wrapping_mul(STRIDE));
        let size = e.mem.u32(array + FIELD_C);
        if size >= e.mem.u32(array + FIELD_8) {
            let step = e.mem.u32(array + FIELD_14);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_47f0, crate::havok::triangle_and_weapon_shapes::hknitristripsshape_service::ni_t_large_array_hk_ni_tri_strips_data_set_size(e,crate::word_as(array),crate::word_as(step.wrapping_add(size))));
        }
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
        index += FIELD_1;
    }
}

// Typed from 00ca7310
pub fn bhknitristripsshape_initialize_offset(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const COUNT: u32 = 0xc;
    const FIELD_24: u32 = 0x24;
    const VALUE: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x8000_0000;
    let base = this.addr();
    e.mem.set_u32(base, 0);
    for offset in [FIELD_10, FIELD_14, FIELD_18, FIELD_1C] {
        e.mem.set_f32(base + offset, 0.0f32);
    }
    for k in 0..COUNT {
        let array = (base + FIELD_24) + VALUE * k;
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + FIELD_4, 0);
        e.mem.set_u32(array + FIELD_8, RECORD);
    }
}

// Typed from 00cabad0
pub fn hkp_all_cd_point_collector_sort_hits(e: &mut Engine, this: Ptr) {
    const M_HITS: u32 = 0x10;
    const M_SIZE: u32 = 4;
    const MASK: u32 = 0xffff_ff00;
    let hits = this.byte_add(M_HITS);
    let size = e.mem.i32(hits.byte_add(M_SIZE).addr());
    if size > 1 {
        let data = Ptr::<()>::new(e.mem.u32(hits.addr()));
        let comparison = this.addr() & MASK;
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009b_2ed0,
            crate::ai::explosion::fn_009b2ed0(
                e,
                crate::word_as(data),
                crate::word_as(0i32),
                crate::word_as(size - 1),
                crate::word_as(comparison)
            ); words data, 0i32, size - 1, comparison
        );
    }
}

// Typed from 00cb1090
pub fn hk_string_str_cpy(e: &mut Engine, destination: Ptr, source: Ptr) {
    let mut from = source.addr();
    let mut to = destination.addr();
    loop {
        let byte = e.mem.u8(from);
        e.mem.set_u8(to, byte);
        from = from.wrapping_add(1);
        to = to.wrapping_add(1);
        if byte == 0 {
            break;
        }
    }
}

// Typed from 00cb13e0
pub fn hkstring_query_memory_router_constructor(e: &mut Engine, text: Ptr, limit: i32) -> Ptr {
    const MEMORY_ROUTER_SIZE: u32 = 0x24;
    const FIELD_10: u32 = 0x10;
    e.with_stack(MEMORY_ROUTER_SIZE, |e, router| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5770,
            crate::havok::entity_simulation::hk_memory_router_hk_memory_router(
                e,
                crate::word_as(router)
            )
        );
        let thread_router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(thread_router + FIELD_10);
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_11b0,
            crate::havok::components::hkstring_initialize(
                e,
                crate::word_as(text),
                crate::word_as(limit),
                crate::word_as(allocator)
            )
        ))
        .ptr::<()>()
    })
}

// Typed from 00cb1410
pub fn hk_string_str_dup(e: &mut Engine, text: u32) -> u32 {
    const MEMORY_ROUTER_SIZE: u32 = 0x24;
    const FIELD_10: u32 = 0x10;
    e.with_stack(MEMORY_ROUTER_SIZE, |e, router| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5770,
            crate::havok::entity_simulation::hk_memory_router_hk_memory_router(
                e,
                crate::word_as(router)
            )
        );
        let thread_router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(thread_router + FIELD_10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_1160,
            crate::havok::operations::hkstring_query_easy_alloc(
                e,
                crate::word_as(text),
                crate::word_as(allocator)
            )
        )
        .addr()
    })
}

// Typed from 00cb1810
pub fn hkmap_get_u32(_e: &mut Engine, count: i32) -> u32 {
    const VALUE: i32 = 8;
    const SHIFT: u32 = 4;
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
    (u32::from_ne_bytes(slots.to_ne_bytes())) << SHIFT
}

// Typed from 00cb22c0
pub fn hktransform_invoke_convert_to_transform(e: &mut Engine, this: Ptr, source: Ptr, other: Ptr) {
    const TRANSFORM_SIZE: u32 = 0x40;
    e.with_stack(TRANSFORM_SIZE, |e, temporary| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ce_5300,
            crate::havok::operations::invoke_2(
                e,
                crate::word_as(source),
                crate::word_as(temporary)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_2240,
            crate::havok::maths::set_mul(
                e,
                crate::word_as(this),
                crate::word_as(temporary),
                crate::word_as(other)
            )
        );
    });
}

// Typed from 00cb2420
pub fn hk_transform_set_mul_mul_inverse(e: &mut Engine, this: Ptr, a: Ptr, b: Ptr) {
    const TRANSFORM_SIZE: u32 = 0x40;
    e.with_stack(TRANSFORM_SIZE, |e, inverse| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_21e0,
            crate::havok::maths::set_inverse(e, crate::word_as(inverse), crate::word_as(b))
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_2240,
            crate::havok::maths::set_mul(
                e,
                crate::word_as(this),
                crate::word_as(a),
                crate::word_as(inverse)
            )
        );
    });
}

// Typed from 00cb2e30
pub fn hk_rotation_set_axis_angle(e: &mut Engine, this: Ptr, axis: u32, angle: f32) {
    const FRAME_BYTES: u32 = 0x10;
    e.with_stack(FRAME_BYTES, |e, quaternion| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_2450,
            crate::havok::world::set_axis_angle(
                e,
                crate::word_as(quaternion),
                crate::word_as(axis),
                crate::word_as(engine_core::x87::x87_quiet(angle))
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(
                e,
                crate::word_as(this),
                crate::word_as(quaternion)
            )
        );
    });
}

// Typed from 00cb2fc0
pub fn hk_rotation_renormalize(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 0x10;
    e.with_stack(FRAME_BYTES, |e, quaternion| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_2830,
            crate::havok::operations::hk_quaternion_set_and_normalize(
                e,
                crate::word_as(quaternion),
                crate::word_as(this)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(
                e,
                crate::word_as(this),
                crate::word_as(quaternion)
            )
        );
    });
}

// Typed from 00cb3070
pub fn bhk_rigid_body_t_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0xb4;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_ea30,
        crate::havok::ragdoll_motion::load_binary(e, this.cast(), stream)
    );
    e.with_stack(FRAME_BYTES, |e, created| {
        e.vcall(this.addr(), SLOT, &args![created]);
    });
}

// Typed from 00cb3250
pub fn bhk_rigid_body_t_set_rotation(e: &mut Engine, this: Ptr, rotation: Ptr) {
    const FRAME_BYTES: u32 = 0x10;
    const FIELD_20: u32 = 0x20;
    e.with_stack(FRAME_BYTES, |e, product| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                crate::word_as(product),
                crate::word_as(rotation),
                crate::word_as(this.addr() + FIELD_20)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_d1a0,
            crate::havok::components::bhk_rigid_body_set_rotation(
                e,
                crate::word_as(this),
                crate::word_as(product)
            )
        );
    });
}

// Typed from 00cb3310
pub fn bhk_rigid_body_t_get_transform(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const SLOT: u32 = 0xd4;
    const FIELD_30: u32 = 0x30;
    const FRAME_BYTES: u32 = 0x10;
    const SLOT_2: u32 = 0xd8;
    e.vcall(this.addr(), SLOT, &args![out.addr() + FIELD_30]);
    e.with_stack(FRAME_BYTES, |e, rotation| {
        e.vcall(this.addr(), SLOT_2, &args![rotation]);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(
                e,
                crate::word_as(out),
                crate::word_as(rotation)
            )
        );
    });
    out
}

// Typed from 00cb3fd0
pub fn hkp_world_operation_util_remove_island_from_dirty_list(
    e: &mut Engine,
    world: Ptr,
    island: Ptr,
) {
    const ISLAND_DIRTY_INDEX: u32 = 0x22;
    const WORLD_DIRTY_ISLANDS: u32 = 0x40;
    const STRIDE: u32 = 4;
    let index = e.mem.u16(island.addr() + ISLAND_DIRTY_INDEX);
    if index != u16::MAX {
        let data = e.mem.u32(world.addr() + WORLD_DIRTY_ISLANDS);
        e.mem.set_u32(data + (u32::from(index) * STRIDE), 0);
        e.mem.set_u16(island.addr() + ISLAND_DIRTY_INDEX, u16::MAX);
    }
}

// Typed from 00cb5570
pub fn hkp_world_operation_util_merge_islands(e: &mut Engine, world: Ptr, first: Ptr, second: Ptr) {
    const WORLD_LOCK_COUNT: u32 = 0x94;
    const FRAME_BYTES: u32 = 0x14;
    const FIELD_8: u32 = 8;
    const VALUE: u8 = 0xc;
    const FIELD_4: u32 = 4;
    const ENTITY_ISLAND: u32 = 0xcc;
    let world_addr = world.addr();
    if e.mem.u32(world_addr + WORLD_LOCK_COUNT) != 0 {
        e.with_stack(FRAME_BYTES, |e, frame| {
            let record = frame.addr() + FIELD_8;
            e.mem.set_u8(record, VALUE);
            e.mem.set_u32(record + FIELD_4, first.addr());
            e.mem.set_u32(record + FIELD_8, second.addr());
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_1160,
                crate::havok::hkpworld_c::enqueue_operation(
                    e,
                    crate::word_as(world_addr),
                    crate::word_as(record)
                )
            );
        });
    } else {
        let first_island = e.mem.u32(first.addr() + ENTITY_ISLAND);
        let second_island = e.mem.u32(second.addr() + ENTITY_ISLAND);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb4c60,
            crate::havok::world_simulation::internal_merge_two_islands(
                e,
                crate::word_as(world_addr),
                crate::word_as(first_island),
                crate::word_as(second_island)
            )
        );
    }
}

// Typed from 00cb7750
pub fn bhk_sp_collision_object_hk_to_ni_transform(e: &mut Engine, this: Ptr) {
    const WORLD_OBJECT: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const NI_TRANSFORM_SIZE: u32 = 0x34;
    const SLOT: u32 = 0xb8;
    let world = (Ptr::<()>::new(e.mem.u32(this.byte_add(WORLD_OBJECT).addr()))).addr();
    if (world == 0) || (e.mem.u32(world + FIELD_8) == 0) {
        return;
    }
    e.with_stack(NI_TRANSFORM_SIZE, |e, transform| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_ec60,
            crate::havok::entity_simulation::bhk_shape_phantom_get_transform(
                e,
                crate::word_as(world),
                crate::word_as(transform)
            )
        );
        e.vcall(this.addr(), SLOT, &args![transform]);
    });
}

// Typed from 00cb8fe0
pub fn hkp_limited_hinge_constraint_data_set_motor_active(
    e: &mut Engine,
    this: Ptr,
    instance: Ptr,
    active: u8,
) {
    const FIELD_A2: u32 = 0xa2;
    const FIELD_B6: u32 = 0xb6;
    const FIELD_30: u32 = 0x30;
    const FIELD_1C: u32 = 0x1c;
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    e.mem.set_u8(this.addr() + FIELD_A2, active);
    e.mem.set_u8(this.addr() + FIELD_B6, u8::from(active == 0));
    if instance.addr() == 0 {
        return;
    }
    let internal = e.mem.u32(instance.addr() + FIELD_30);
    if internal == 0 {
        return;
    }
    let results = e.mem.u32(internal + FIELD_1C);
    if results == 0 {
        return;
    }
    for lane in 0..COUNT {
        e.mem.set_f32(results + VALUE * lane, 0.0f32);
    }
}

// Typed from 00cbadf0
pub fn bhkragdolltemplate_update_array_reallocate(
    e: &mut Engine,
    this: Ptr,
    count: u32,
    shrink: u32,
) {
    const ARRAY_BUFFER: u32 = 4;
    const ARRAY_SIZE: u32 = 8;
    const SLOT: u32 = 8;
    const ARRAY_RESERVED: u32 = 0xc;
    const SLOT_2: u32 = 4;
    const VALUE: u32 = 4;
    const SHIFT: u32 = 2;
    const STRIDE: u32 = 4;
    let me = this.addr();
    if count == 0 {
        let buffer = e.mem.u32(me + ARRAY_BUFFER);
        if buffer == 0 {
            return;
        }
        let size = e.mem.u32(me + ARRAY_SIZE);
        e.inline_helper()
            .call(0x00cb_a0d0, &args![this, buffer, size]);
        if (shrink.to_le_bytes()[0]) != 0 {
            let buffer = e.mem.u32(me + ARRAY_BUFFER);
            e.vcall(me, SLOT, &args![buffer]);
            e.mem.set_u32(me + ARRAY_BUFFER, 0);
            e.mem.set_u32(me + ARRAY_RESERVED, 0);
        }
        e.mem.set_u32(me + ARRAY_SIZE, 0);
        return;
    }
    let reserved = e.mem.u32(me + ARRAY_RESERVED);
    if count > reserved {
        if reserved == 0 {
            let buffer = e.vcall(me, SLOT_2, &args![count]).u32();
            e.mem.set_u32(me + ARRAY_BUFFER, buffer);
        } else {
            let size = e.mem.u32(me + ARRAY_SIZE);
            engine_core::typed_call!(
                crate::scene_node::FAMILY,
                0x00cb_9ce0,
                crate::scene_node::lists::grow(
                    e,
                    crate::word_as(this),
                    crate::word_as(count),
                    crate::word_as(size)
                )
            );
        }
        e.mem.set_u32(me + ARRAY_RESERVED, count);
    } else {
        let size = e.mem.u32(me + ARRAY_SIZE);
        if count < size {
            let buffer = e.mem.u32(me + ARRAY_BUFFER);
            e.inline_helper().call(
                0x00cb_a0d0,
                &args![this, buffer.wrapping_add(VALUE * count), size - count],
            );
            e.mem.set_u32(me + ARRAY_SIZE, count);
            if ((shrink.to_le_bytes()[0]) != 0)
                && (count <= (e.mem.u32(me + ARRAY_RESERVED) >> SHIFT))
            {
                engine_core::typed_call!(
                    crate::scene_node::FAMILY,
                    0x00cb_9ce0,
                    crate::scene_node::lists::grow(
                        e,
                        crate::word_as(this),
                        crate::word_as(count),
                        crate::word_as(count)
                    )
                );
                e.mem.set_u32(me + ARRAY_RESERVED, count);
            }
            return;
        }
    }
    let size = e.mem.u32(me + ARRAY_SIZE);
    let buffer = e.mem.u32(me + ARRAY_BUFFER);
    e.inline_helper().call(
        0x00cb_9d50,
        &engine_core::args![
            this,
            buffer.wrapping_add(size.wrapping_mul(STRIDE)),
            count.wrapping_sub(size)
        ],
    );
    e.mem.set_u32(me + ARRAY_SIZE, count);
}

// Typed from 00cbf6b0
pub fn bhk_multithreaded_system_acquire_mt_resources(e: &mut Engine, this: Ptr, arg: u32) {
    const UI_MT_RESOURCE_OWNER: u32 = 0xc;
    const FRAME_BYTES: u32 = 4;
    let current = e.call(0x00fd_f1d0, &args![]).u32();
    if e.mem.u32(this.byte_add(UI_MT_RESOURCE_OWNER).addr()) != current {
        e.with_stack(FRAME_BYTES, |e, local| {
            e.mem.set_u32(local.addr(), current);
            e.inline_helper()
                .call(0x00cb_f540, &args![this, local, arg]);
        });
    }
}

// Typed from 00cc01a0
pub fn hk_ostream_shl_ov2(e: &mut Engine, this: Ptr, value: u8) -> Ptr {
    const FIELD_8: u32 = 8;
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0x10;
    let writer = e.mem.u32(this.addr() + FIELD_8);
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), u32::from(value));
        e.vcall(writer, SLOT, &args![slot, 1u32]);
    });
    this
}

// Typed from 00cc0b50
#[allow(clippy::too_many_arguments)]
pub fn hkphavoksnapshot_construct(
    e: &mut Engine,
    out: Ptr,
    object: u32,
    class: u32,
    tag: u32,
    flag: u8,
    _unused: u32,
    writer: u32,
) -> Ptr {
    const FRAME_BYTES: u32 = 0x14;
    const FIELD_6: u32 = 6;
    const LIST_VTABLE: u32 = 0x010c_93e4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    e.with_stack(FRAME_BYTES, |e, local| {
        let local = local.addr();
        e.mem.set_u16(local + FIELD_6, 1);
        e.mem.set_u32(local, LIST_VTABLE);
        e.mem.set_u32(local + FIELD_8, 0);
        e.mem.set_u32(local + FIELD_C, 0);
        e.mem.set_u32(local + FIELD_10, RECORD);
        let writer = if writer == 0 { local } else { writer };
        let status = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_85a0, crate::havok::serialization_and_statistics::hkserializeutil_service::hk_serialize_util_save_tagfile(e,crate::word_as(object),crate::word_as(class),crate::word_as(tag),crate::word_as(u32::from(flag != 0)),crate::word_as(writer)); registers object, class, tag, u32::from(flag != 0), writer)
            .u32();
        e.mem.set_u8(out.addr(), u8::from(status == 0));
        e.inline_helper()
            .call(0x00cc_0ae0, &args![Ptr::<()>::new(local)]);
        out
    })
}

// Typed from 00cc0d60
pub fn hkp_havok_snapshot_save(
    e: &mut Engine,
    out: Ptr,
    source: u32,
    tag: u32,
    flag: u32,
    last: u32,
    extra: u32,
) -> Ptr {
    const FRAME_BYTES: u32 = 0x1c;
    const FIELD_18: u32 = 0x18;
    if (source == 0) || (tag == 0) {
        e.mem.set_u8(out.addr(), 0);
        return out;
    }
    e.with_stack(FRAME_BYTES, |e, frame| {
        let data = frame.addr();
        let slot = data + FIELD_18;
        e.mem.set_u32(slot, source);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_c220,
            crate::havok::lifecycle::hkpphysicsdata_construct(e, crate::word_as(data))
        );
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_c2d0, crate::havok::collision_agents::hkpphysicsdata_install_table_and_call(e, crate::word_as(data), crate::word_as(source), crate::word_as(extra)); words data, source, extra);
        let status = e
            .call(
                0x00cc_0d30,
                &args![Ptr::<()>::new(slot), data, tag, flag, last],
            )
            .ptr::<()>();
        let status = e.mem.u8(status.addr());
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_c250, crate::havok::physics_context::hkpphysicsdata_scene::hkp_physics_data_destruct(e,crate::word_as(data)));
        e.mem.set_u8(out.addr(), status);
    });
    out
}

// Typed from 00cc7fe0
pub fn hk_fixed_constraint_cinfo_fix(e: &mut Engine, this: Ptr, transform: u32) {
    const FRAME_BYTES: u32 = 0xb4;
    const FIELD_8: u32 = 8;
    const FIELD_24: u32 = 0x24;
    const FIELD_64: u32 = 0x64;
    const SLOT: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const STEP: u32 = 0xf0;
    const FIELD_30: u32 = 0x30;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const KIT_FLOAT: u32 = 0x0101_e2bc;
    let holder = this.addr();
    e.with_stack(FRAME_BYTES, |e, frame| {
        let frame = frame.addr();
        let kit = frame + FIELD_8;
        let first = frame + FIELD_24;
        let second = frame + FIELD_64;
        e.vcall(holder, SLOT, &args![]);
        let data = e.mem.u32(holder + FIELD_4);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d5_1720,
            crate::havok::collision_agents::hkp_constraint_construction_kit_begin(
                e,
                crate::word_as(kit),
                crate::word_as(data)
            )
        );
        let body_a = e.mem.u32(holder + FIELD_C);
        let body_b = e.mem.u32(holder + FIELD_10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                crate::word_as(first),
                crate::word_as(body_a.wrapping_add(STEP)),
                crate::word_as(transform)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                crate::word_as(second),
                crate::word_as(body_b.wrapping_add(STEP)),
                crate::word_as(transform)
            )
        );
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d5_2000, crate::havok::array_growth_helpers::support_94_a_full_array_is_grown_through_the_array_routine_first_scene::appends_command_one_and_a_vector(e,crate::word_as(kit),crate::word_as(first + FIELD_30)));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d5_1c30, crate::havok::array_growth_helpers::support_94_a_full_array_is_grown_through_the_array_routine_first_scene::appends_command_eight_and_three_vectors(e,crate::word_as(kit),crate::word_as(first)));
        let answer = engine_core::typed_call!(crate::havok::FAMILY, 0x00d5_20a0, crate::havok::array_growth_helpers::support_94_a_full_array_is_grown_through_the_array_routine_first_scene::appends_command_two_and_a_vector(e,crate::word_as(kit),crate::word_as(second + FIELD_30)); registers kit, second + FIELD_30).u32();
        e.mem.set_u32(holder + FIELD_14, answer);
        let answer = engine_core::typed_call!(crate::havok::FAMILY, 0x00d5_1d40, crate::havok::array_growth_helpers::support_94_a_full_array_is_grown_through_the_array_routine_first_scene::appends_command_nine_and_three_vectors(e,crate::word_as(kit),crate::word_as(second)); registers kit, second).u32();
        e.mem.set_u32(holder + FIELD_18, answer);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d5_1bc0,
            crate::havok::constraint_context::update_argument_2(e, crate::word_as(kit))
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d5_1f90,
            crate::havok::constraint_context::update_argument_4(e, crate::word_as(kit))
        );
        let float = engine_core::x87::x87_quiet_bits(e.mem.u32(KIT_FLOAT));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d5_2ae0, crate::havok::array_growth_helpers::support_94_a_full_array_is_grown_through_the_array_routine_first_scene::counts_up_and_pushes_a_float(e,crate::word_as(kit),crate::word_as(float)));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d5_2ba0,
            crate::havok::components::update_step(e, crate::word_as(kit))
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d5_2ca0,
            crate::havok::components::update_in_order_2(e, crate::word_as(kit))
        );
    });
}

// Typed from 00cca0e0
pub fn bhk_mopp_bv_tree_shape_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0xb4;
    const FIELD_8: u32 = 8;
    let me = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_4ec0,
        crate::havok::bv_tree_shape::bhk_bv_tree_shape_load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    let info = e.with_stack(FRAME_BYTES, |e, created| {
        e.vcall(me, SLOT, &args![created]).u32()
    });
    let word = e.with_stack(FRAME_BYTES, |e, local| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_1270,
            crate::havok::shape_queries_and_streams::bhkstream_object::bhk_stream_load_binary_ov3(
                e,
                crate::word_as(stream),
                crate::word_as(local)
            )
        );
        e.mem.u32(local.addr())
    });
    e.mem.set_u32(info + FIELD_8, word);
}

// Typed from 00cd25d0
pub fn hkpphysicscontext_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const PROCESS_CONTEXT_BASE_VTABLE: u32 = 0x010c_b220;
    const FIELD_C: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_18: u32 = 0x18;
    const RECORD: u32 = 0x8000_0006;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_38: u32 = 0x38;
    const FIELD_34: u32 = 0x34;
    const FIELD_40: u32 = 0x40;
    const FIELD_58: u32 = 0x58;
    const WORLD_DELETION_LISTENER_VTABLE: u32 = 0x010c_b1c4;
    const FIELD_5C: u32 = 0x5c;
    const ENTITY_LISTENER_BASE_VTABLE: u32 = 0x0102_f13c;
    const FIELD_60: u32 = 0x60;
    const PHANTOM_LISTENER_BASE_VTABLE: u32 = 0x0104_e3d0;
    const FIELD_64: u32 = 0x64;
    const CONSTRAINT_LISTENER_VTABLE: u32 = 0x010c_b1e4;
    const FIELD_68: u32 = 0x68;
    const ACTION_LISTENER_VTABLE: u32 = 0x010c_b1d4;
    const CONTEXT_VTABLE: u32 = 0x010c_b2b4;
    const PROCESS_CONTEXT_VTABLE: u32 = 0x010c_b2a4;
    const DELETION_LISTENER_FINAL_VTABLE: u32 = 0x010c_b294;
    const ENTITY_LISTENER_FINAL_VTABLE: u32 = 0x010c_b278;
    const PHANTOM_LISTENER_FINAL_VTABLE: u32 = 0x010c_b260;
    const CONSTRAINT_LISTENER_FINAL_VTABLE: u32 = 0x010c_b240;
    const ACTION_LISTENER_FINAL_VTABLE: u32 = 0x010c_b230;
    const FIELD_6C: u32 = 0x6c;
    const FIELD_78: u32 = 0x78;
    const FIELD_84: u32 = 0x84;
    const FIELD_4: u32 = 4;
    const RECORD_2: u32 = 0x8000_0000;
    let me = this.addr();
    e.mem.set_u16(me + FIELD_6, 1);
    e.mem.set_u32(me + FIELD_8, PROCESS_CONTEXT_BASE_VTABLE);
    e.mem.set_u32(me + FIELD_C, 0);
    e.mem.set_u32(me + FIELD_14, 0);
    e.mem.set_u32(me + FIELD_10, me + FIELD_1C);
    e.mem.set_u32(me + FIELD_18, RECORD);
    e.mem.set_u32(me + FIELD_3C, RECORD);
    e.mem.set_u32(me + FIELD_38, 0);
    e.mem.set_u32(me + FIELD_34, me + FIELD_40);
    e.mem.set_u32(me + FIELD_58, WORLD_DELETION_LISTENER_VTABLE);
    e.mem.set_u32(me + FIELD_5C, ENTITY_LISTENER_BASE_VTABLE);
    e.mem.set_u32(me + FIELD_60, PHANTOM_LISTENER_BASE_VTABLE);
    e.mem.set_u32(me + FIELD_64, CONSTRAINT_LISTENER_VTABLE);
    e.mem.set_u32(me + FIELD_68, ACTION_LISTENER_VTABLE);
    e.mem.set_u32(me, CONTEXT_VTABLE);
    e.mem.set_u32(me + FIELD_8, PROCESS_CONTEXT_VTABLE);
    e.mem.set_u32(me + FIELD_58, DELETION_LISTENER_FINAL_VTABLE);
    e.mem.set_u32(me + FIELD_5C, ENTITY_LISTENER_FINAL_VTABLE);
    e.mem.set_u32(me + FIELD_60, PHANTOM_LISTENER_FINAL_VTABLE);
    e.mem
        .set_u32(me + FIELD_64, CONSTRAINT_LISTENER_FINAL_VTABLE);
    e.mem.set_u32(me + FIELD_68, ACTION_LISTENER_FINAL_VTABLE);
    for array in [FIELD_6C, FIELD_78, FIELD_84] {
        e.mem.set_u32(me + array, 0);
        e.mem.set_u32((me + array) + FIELD_4, 0);
        e.mem.set_u32((me + array) + FIELD_8, RECORD_2);
    }
    this
}

// Typed from 00cd5610
pub fn hk_matrix3_set_mul_inverse(e: &mut Engine, this: Ptr, a: Ptr, b: Ptr) {
    const FRAME_BYTES: u32 = 0x30;
    e.with_stack(FRAME_BYTES, |e, transposed| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cd_4ba0,
            crate::havok::maths::set_transpose(e, crate::word_as(transposed), crate::word_as(b))
        );
        e.inline_helper()
            .call(0x00cd_55b0, &args![this, a, transposed]);
    });
}

// Typed from 00cd5880
pub fn hk_matrix3_change_basis(e: &mut Engine, this: Ptr, basis: Ptr) {
    const FRAME_BYTES: u32 = 0x30;
    e.with_stack(FRAME_BYTES, |e, local| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cd_5610,
            crate::havok::entity_simulation::hk_matrix3_set_mul_inverse(
                e,
                crate::word_as(local),
                crate::word_as(this),
                crate::word_as(basis)
            ); inline);
        e.inline_helper()
            .call(0x00cd_55b0, &args![this, basis, local]);
    });
}

// Typed from 00cdb2f0
pub fn hk_array_construct(
    e: &mut Engine,
    this: Ptr,
    arg_0: u32,
    arg_1: u32,
    arg_2: u32,
    arg_3: u32,
) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_8: u32 = 8;
    const NOT_OWNED: u32 = 0x8000_0000;
    const FRAME_BYTES: u32 = 0xc;
    let base = this.addr();
    e.mem.set_u32(base, arg_1);
    for array in [FIELD_4, FIELD_10, FIELD_1C, FIELD_2C] {
        e.mem.set_u32(base + array, 0);
        e.mem.set_u32((base + array) + FIELD_4, 0);
        e.mem.set_u32((base + array) + FIELD_8, NOT_OWNED);
    }
    e.with_stack(FRAME_BYTES, |e, array| {
        let array = array.addr();
        e.mem.set_u32(array, arg_2);
        e.mem.set_u32(array + FIELD_4, arg_3);
        e.mem.set_u32(array + FIELD_8, arg_3 | NOT_OWNED);
        engine_core::typed_call!(
            super::FAMILY,
            0x00cd_b150,
            super::animation_tracks::resize_pose(e, this, arg_0, arg_1, Ptr::new(array))
        );
    });
    this
}

// Typed from 00cdf5b0
pub fn hkp_position_constraint_motor_clone(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x24;
    const BASE_VTABLE: u32 = 0x010c_b76c;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x24;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const MOTOR_VTABLE: u32 = 0x010c_b780;
    const FIELD_C: u32 = 0xc;
    const POSITION_MOTOR_VTABLE: u32 = 0x010c_b798;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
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
    e.mem.set_u32(copy, POSITION_MOTOR_VTABLE);
    e.mem.set_u32(copy + FIELD_10, second);
    for offset in [FIELD_14, FIELD_18, FIELD_1C, FIELD_20] {
        let bits = engine_core::x87::x87_quiet_bits(e.mem.u32(from + offset));
        e.mem.set_u32(copy + offset, bits);
    }
    Ptr::<()>::new(copy)
}

// Typed from 00ce14b0
pub fn construct(
    e: &mut Engine,
    this: Ptr,
    first: u16,
    second: u16,
    third: u16,
    vector: Ptr,
) -> Ptr {
    const FIELD_20: u32 = 0x20;
    const FIELD_22: u32 = 0x22;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_24: u32 = 0x24;
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    const FIELD_10: u32 = 0x10;
    let base = this.addr();
    e.mem.set_u16(base + FIELD_20, first);
    e.mem.set_u16(base + FIELD_22, second);
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base + FIELD_4, 0);
    e.mem.set_u32(base + FIELD_8, RECORD);
    e.mem.set_u16(base + FIELD_24, third);
    for lane in 0..COUNT {
        let word = e.mem.u32(vector.addr() + VALUE * lane);
        e.mem.set_u32((base + FIELD_10) + VALUE * lane, word);
    }
    this
}

// Typed from 00ce2430
pub fn hkaragdollinstance_invoke_bone_pose_at_time(e: &mut Engine, this: Ptr, time: f32, out: Ptr) {
    const FIELD_2C: u32 = 0x2c;
    const FIELD_1C: u32 = 0x1c;
    const STRIDE: u32 = 0x30;
    let count = {
        let bone_count_this = this.addr();
        i32::from_ne_bytes(
            (e.mem.u32(e.mem.u32(bone_count_this + FIELD_2C) + FIELD_1C)).to_ne_bytes(),
        )
    };
    for bone in 0..count.max(0) {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_2150, crate::havok::animation_and_ragdoll::hkaragdollinstance_vector::a_bone_pose_at_a_time_asks_the_motion_for_the_transform_then(e,crate::word_as(this),crate::word_as(bone),crate::word_as(engine_core::x87::x87_quiet(time)),crate::word_as({
                let base = out.addr();
                base.wrapping_add((u32::from_ne_bytes(bone.to_ne_bytes())).wrapping_mul(STRIDE))
            })));
    }
}

// Typed from 00ce50e0
pub fn hkqstransform_initialize_count(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const COUNT: u32 = 0xc;
    const LIMIT: u32 = 3;
    const LIMIT_2: u32 = 0xb;
    const VALUE: u32 = 4;
    const MASK: u32 = 0x7f80_0000;
    const LIMIT_3: u32 = 0x7f80_0000;
    for index in 0..COUNT {
        if (index == LIMIT) || (index == LIMIT_2) {
            continue;
        }
        let bits = engine_core::x87::x87_quiet_bits(e.mem.u32(this.addr() + VALUE * index));
        if (bits & MASK) == LIMIT_3 {
            e.mem.set_u8(out.addr(), 0);
            return out;
        }
    }
    e.mem.set_u8(out.addr(), 1);
    out
}

// Typed from 00ce52e0
pub fn update_frame_bytes(e: &mut Engine, this: Ptr, input: Ptr) {
    const FRAME_BYTES: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), input.addr());
        e.inline_helper()
            .call(0x00ce_5290, &engine_core::args![this, slot, input])
            .ptr::<()>();
    });
}

// Typed from 00cf2bb0
pub fn hkp_aabb_phantom_ensure_deterministic_order(e: &mut Engine, this: Ptr) {
    const FIELD_DC: u32 = 0xdc;
    const FIELD_D4: u32 = 0xd4;
    const FIELD_D0: u32 = 0xd0;
    const MASK: u32 = 0xffff_ff00;
    if (e.mem.u8(this.addr() + FIELD_DC)) != 0 {
        let size = e.mem.i32(this.addr() + FIELD_D4);
        if size > 1 {
            let data = e.mem.u32(this.addr() + FIELD_D0);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_2ed0, crate::havok::simple_contacts::hkpsimpleshapephantom_dispatch::hk_algorithm_quick_sort_recursive_collision_detail_order_by_uid(e,crate::word_as(data),crate::word_as(0u32),crate::word_as(size - 1),crate::word_as(this.addr() & MASK)));
        }
        e.mem.set_u8(this.addr() + FIELD_DC, 0);
    }
}

// Typed from 00cf2fb0
pub fn is_constrained_to_world(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const FIELD_18: u32 = 0x18;
    const FIELD_14: u32 = 0x14;
    const FIELD_8: u32 = 8;
    const FIELD_24: u32 = 0x24;
    let second = e.mem.u32(this.addr() + FIELD_18);
    let constrained = if second == 0 {
        true
    } else {
        let first = e.mem.u32(this.addr() + FIELD_14);
        let world = e.mem.u32(first + FIELD_8);
        (world != 0) && (second == e.mem.u32(world + FIELD_24))
    };
    e.mem.set_u8(out.addr(), u8::from(constrained));
    out
}

// Typed from 00cf3040
pub fn hkpconstraintinstance_update_remove_reference(e: &mut Engine, this: Ptr, world: Ptr) {
    const COUNT: u32 = 2;
    const FIELD_14: u32 = 0x14;
    const VALUE: u32 = 4;
    const FIELD_24: u32 = 0x24;
    for slot in 0..COUNT {
        let at = (this.addr() + FIELD_14) + VALUE * slot;
        let entity = e.mem.u32(at);
        if entity == (e.mem.u32(world.addr() + FIELD_24)) {
            e.call(0x00c9_05b0, &args![entity]);
            e.mem.set_u32(at, 0);
        }
    }
}

// Typed from 00cf5420
pub fn hkp_list_shape_recalc_aabb_extents(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 0x20;
    e.with_stack(FRAME_BYTES, |e, scratch| {
        e.inline_helper().call(0x00cf_4fb0, &args![this, scratch])
    });
}

// Typed from 00cf59e0
pub fn get_aabb_impl(e: &mut Engine, this: Ptr, transform: Ptr, tolerance: f32, out: Ptr) {
    const FRAME_BYTES: u32 = 0x50;
    const TRANSFORM: u32 = 0x30;
    const M_CHILD_SHAPE: u32 = 0x14;
    const SLOT: u32 = 0x1c;
    e.with_stack(FRAME_BYTES, |e, local| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_2240,
            crate::havok::maths::set_mul(
                e,
                crate::word_as(local),
                crate::word_as(transform),
                crate::word_as(this.addr() + TRANSFORM)
            )
        );
        let child = Ptr::<()>::new(e.mem.u32(this.byte_add(M_CHILD_SHAPE).addr()));
        e.vcall(
            child.addr(),
            SLOT,
            &args![local, engine_core::x87::x87_quiet(tolerance).to_bits(), out],
        );
    });
}

// Typed from 00cf6170
pub fn hk_statistics_collector_util_has_contents(e: &mut Engine, out: u32, class: u32) -> u32 {
    const STOP_CLASS: u32 = 0x0126_8748;
    let mut class = class;
    while (class != 0) && (class != STOP_CLASS) {
        if engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_6f70,
            crate::havok::fields::hk_class_get_num_declared_members(e, crate::word_as(class))
        ) > 0
        {
            e.mem.set_u8(out, 1);
            return out;
        }
        class = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_6d50,
            crate::havok::fields::hk_class_get_parent(e, crate::word_as(class))
        );
    }
    e.mem.set_u8(out, 0);
    out
}

// Typed from 00cf6920
pub fn hk_statistics_collector_util_add_class_contents_all(
    e: &mut Engine,
    object: u32,
    class: u32,
    collector: u32,
) {
    if object == 0 {
        return;
    }
    let mut class = class;
    loop {
        e.inline_helper()
            .call(0x00cf_6580, &args![object, class, collector]);
        class = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_6d50,
            crate::havok::fields::hk_class_get_parent(e, crate::word_as(class))
        );
        if class == 0 {
            break;
        }
    }
}

// Typed from 00cf6dc0
pub fn hkp_default_convex_list_filter_get_convex_list_collision_type(
    e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    first: Ptr,
    second: Ptr,
) -> u32 {
    const FIELD_C: u32 = 0xc;
    const FIELD_110: u32 = 0x110;
    const STRIDE: u32 = 4;
    const SHIFT: u32 = 8;
    let first_shape = e.mem.u32(first.addr());
    let shape_type = e.mem.u32(first_shape + FIELD_C);
    let second_shape = e.mem.u32(second.addr());
    let entry = e
        .mem
        .u32((second_shape + FIELD_110) + shape_type.wrapping_mul(STRIDE));
    (entry >> SHIFT) & 1
}

// Typed from 00cf75c0
pub fn construct_2(e: &mut Engine, this: Ptr, world: u32) -> Ptr {
    const FIELD_0: u32 = 0;
    const FIELD_10: u32 = 0x10;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const NO_OWNED_MEMORY: u32 = 0x8000_0000;
    const FIELD_C: u32 = 0xc;
    let base = this.addr();
    for array in [FIELD_0, FIELD_10, FIELD_1C] {
        e.mem.set_u32(base + array, 0);
        e.mem.set_u32((base + array) + FIELD_4, 0);
        e.mem.set_u32((base + array) + FIELD_8, NO_OWNED_MEMORY);
    }
    e.mem.set_u32(base + FIELD_C, world);
    this
}

// Typed from 00cf8690
pub fn initialize_count(e: &mut Engine, destination: Ptr, source: Ptr) {
    const COUNT: u32 = 8;
    const VALUE: u32 = 4;
    for word in 0..COUNT {
        let value = e.mem.u32(source.addr() + VALUE * word);
        e.mem.set_u32(destination.addr() + VALUE * word, value);
    }
}

// Typed from 00cfccf0
pub fn hkp_simple_constraint_contact_mgr_remove_toi_impl(
    e: &mut Engine,
    this: Ptr,
    word_2: u32,
    word_3: u32,
) {
    const FIELD_58: u32 = 0x58;
    const FIELD_5C: u32 = 0x5c;
    const FRAME_BYTES: u32 = 0x1c;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_204: u32 = 0x204;
    let base = this.addr();
    let body_a = e.mem.u32(base + FIELD_58);
    let body_b = e.mem.u32(base + FIELD_5C);
    e.with_stack(FRAME_BYTES, |e, event| {
        let at = event.addr();
        e.mem.set_u16(at, u16::MAX);
        e.mem.set_u32(at + FIELD_4, word_3);
        e.mem.set_u32(at + FIELD_8, body_a);
        e.mem.set_u32(at + FIELD_C, body_b);
        e.mem.set_u32(at + FIELD_14, base);
        e.mem.set_u32(at + FIELD_18, word_2);
        let world = e.mem.u32(base + FIELD_C);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_1900,
            crate::havok::listeners::world_contact_point_removed(
                e,
                crate::word_as(world),
                crate::word_as(event)
            )
        );
        if e.mem.u16(body_a + FIELD_204) != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d0_01c0,
                crate::havok::listeners::entity_contact_point_removed(
                    e,
                    crate::word_as(body_a),
                    crate::word_as(event)
                )
            );
        }
        if e.mem.u16(body_b + FIELD_204) != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d0_01c0,
                crate::havok::listeners::entity_contact_point_removed(
                    e,
                    crate::word_as(body_b),
                    crate::word_as(event)
                )
            );
        }
    });
}

// Typed from 00cfcd70
pub fn hkp_simple_constraint_contact_mgr_fire_callbacks_for_earliest_toi(
    e: &mut Engine,
    this: Ptr,
    toi_event: Ptr,
    word_2: u32,
) {
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FRAME_BYTES: u32 = 0x34;
    const FIELD_8: u32 = 8;
    const FIELD_14: u32 = 0x14;
    const FIELD_50: u32 = 0x50;
    const FIELD_18: u32 = 0x18;
    const FIELD_20: u32 = 0x20;
    const FIELD_4: u32 = 4;
    const FIELD_24: u32 = 0x24;
    const VALUE: u32 = 2;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_1D: u32 = 0x1d;
    const FIELD_1E: u32 = 0x1e;
    const FIELD_28: u32 = 0x28;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_30: u32 = 0x30;
    const FIELD_204: u32 = 0x204;
    let toi = toi_event.addr();
    let body_a = e.mem.u32(toi + FIELD_C);
    let body_b = e.mem.u32(toi + FIELD_10);
    e.with_stack(FRAME_BYTES, |e, event| {
        let at = event.addr();
        e.mem.set_u32(at + FIELD_C, this.addr());
        e.mem.set_u32(at + FIELD_8, body_b);
        e.mem.set_u32(at + FIELD_14, toi + FIELD_50);
        e.mem.set_u32(at + FIELD_18, toi + FIELD_18);
        e.mem.set_u32(at + FIELD_20, toi + FIELD_4);
        e.mem.set_u32(at + FIELD_24, word_2);
        e.mem.set_u32(at, VALUE);
        e.mem.set_u32(at + FIELD_4, body_a);
        e.mem.set_u32(at + FIELD_10, 0);
        e.mem.set_u8(at + FIELD_1C, 0);
        e.mem.set_u8(at + FIELD_1D, 0);
        e.mem.set_u8(at + FIELD_1E, 0);
        e.mem.set_u32(at + FIELD_28, toi + FIELD_2C);
        e.mem.set_u32(at + FIELD_2C, 0);
        e.mem.set_u32(at + FIELD_30, 0);
        let world = e.mem.u32(body_a + FIELD_8);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_0ca0,
            crate::havok::listeners::world_contact_point(
                e,
                crate::word_as(world),
                crate::word_as(event)
            )
        );
        let body_a = e.mem.u32(toi + FIELD_C);
        e.mem.set_u32(at, 0);
        if e.mem.u16(body_a + FIELD_204) != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cf_ff00,
                crate::havok::listeners::entity_contact_point(
                    e,
                    crate::word_as(body_a),
                    crate::word_as(event)
                )
            );
        }
        let body_b = e.mem.u32(toi + FIELD_10);
        e.mem.set_u32(at, 1);
        if e.mem.u16(body_b + FIELD_204) != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cf_ff00,
                crate::havok::listeners::entity_contact_point(
                    e,
                    crate::word_as(body_b),
                    crate::word_as(event)
                )
            );
        }
    });
}

// Typed from 00d02da0
pub fn hkp_multi_threaded_simulation_destruct(e: &mut Engine, this: Ptr) {
    const SIMULATION_VTABLE: u32 = 0x010c_cbc4;
    const FIELD_140: u32 = 0x140;
    const FIELD_100: u32 = 0x100;
    const FIELD_9C: u32 = 0x9c;
    const SIM_REMOVE_PAIRS: u32 = 0x90;
    const FIELD_78: u32 = 0x78;
    const SIM_ADD_PAIRS: u32 = 0x6c;
    const SIM_LISTENER_PHANTOM: u32 = 0x60;
    const SIM_LISTENER_BORDER: u32 = 0x58;
    const SIM_LISTENER_ENTITY: u32 = 0x50;
    const LISTENER_BASE_VTABLE: u32 = 0x010c_63bc;
    let me = this.addr();
    e.mem.set_u32(me, SIMULATION_VTABLE);
    e.call(0x00fd_f058, &args![me + FIELD_140]);
    e.call(0x00fd_f058, &args![me + FIELD_100]);
    e.call(0x00fd_f058, &args![me + FIELD_9C]);
    component_release_pairs(e, me + SIM_REMOVE_PAIRS);
    e.call(0x00fd_f058, &args![me + FIELD_78]);
    component_release_pairs(e, me + SIM_ADD_PAIRS);
    for offset in [
        SIM_LISTENER_PHANTOM,
        SIM_LISTENER_BORDER,
        SIM_LISTENER_ENTITY,
    ] {
        e.mem.set_u32(me + offset, LISTENER_BASE_VTABLE);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_d0d0,
        crate::havok::components::hkp_continuous_simulation_destroy(e, crate::word_as(me))
    );
}

// Typed from 00d04b90
pub fn hk_job_queue_add_job_ov2(e: &mut Engine, this: Ptr, job: Ptr, flag: u32) {
    const JOB_BYTES: u32 = 0x80;
    const FIELD_4: u32 = 4;
    e.with_stack(JOB_BYTES, |e, copy| {
        let size = u32::from(e.mem.u16(job.addr() + FIELD_4));
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00cb_1260,
            crate::dispatch::forward::hk_string_mem_cpy(
                e,
                crate::word_as(copy),
                crate::word_as(job),
                crate::word_as(size)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_4b50,
            crate::havok::operations::hk_job_queue_add_job(
                e,
                crate::word_as(this),
                crate::word_as(copy),
                crate::word_as(flag)
            )
        );
    });
}

// Typed from 00d05450
pub fn hkjobqueue_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const EMPTY_CAPACITY: u32 = 0x8000_0000;
    const FRAME_BYTES: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    let base = this.addr();
    e.mem.set_u32(base + FIELD_C, 0);
    e.mem.set_u32(base + FIELD_10, 0);
    e.mem.set_u32(base + FIELD_14, EMPTY_CAPACITY);
    e.mem.set_u32(base, 1);
    let count = e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), base);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_b960,
            crate::havok::binary_serialization::hkbasesystem_group::processors(
                e,
                crate::word_as(slot)
            )
        );
        e.mem.u32(slot.addr())
    });
    e.mem.set_u32(base + FIELD_8, count);
    e.mem.set_u8(base + FIELD_4, 1);
    this
}

// Typed from 00d06cb0
pub fn update_offset(e: &mut Engine, array: Ptr, element_size: u32) {
    const FIELD_4: u32 = 4;
    let size = u32::from(e.mem.u16(array.addr() + FIELD_4));
    let capacity = if size == 0 { 1u32 } else { size + size };
    component_move_small_array(e, array, capacity, element_size);
}

// Typed from 00d077d0
pub fn hkpsimulationisland_update_memory_router(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD_4C: u32 = 0x4c;
    const STRIDE: u32 = 4;
    const STEP: u32 = 0x7f;
    const MASK: u32 = 0xffff_ff80;
    const FRAME_BYTES: u32 = 0x10;
    const FIELD_8: u32 = 8;
    let island = this.addr();
    let count = e.mem.u32(island + FIELD_4C);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let top = e.mem.u32(router);
    let advanced = (count.wrapping_mul(STRIDE).wrapping_add(STEP) & MASK).wrapping_add(top);
    e.mem.set_u32(router, advanced);
    let count = e.mem.u32(island + FIELD_4C);
    let answer = e.with_stack(FRAME_BYTES, |e, frame| {
        let state = frame.addr();
        let array = frame.addr() + FIELD_8;
        e.mem.set_u32(state, top);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_7f70, crate::havok::pair_sorting_helpers::support_92_constructor_makes_every_node_a_root_collection::constructor_makes_every_node_a_root(e,crate::word_as(array),crate::word_as(state),crate::word_as(count)));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_74c0, crate::havok::island_solver::hkpsimulationisland_sdk::pairs_entity_indexes_with_ids_in_the_first_pass(e,crate::word_as(this),crate::word_as(array))) as u8
    });
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.set_u32(router, top);
    answer
}

// Typed from 00d08740
#[allow(clippy::too_many_arguments)]
pub fn hkpaabbtreeworldmanager_destruct(
    e: &mut Engine,
    this: Ptr,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
    word_6: u32,
    word_7: u32,
) {
    const FRAME_BYTES: u32 = 0x90;
    const FIELD_10: u32 = 0x10;
    const QUERY_MARGIN: u32 = 0x0104_da4c;
    const RECORD: u32 = 0x010c_cfcc;
    const FIELD_24: u32 = 0x24;
    const FIELD_80: u32 = 0x80;
    const FIELD_C: u32 = 0xc;
    const RECORD_2: u32 = 0x010c_cfec;
    const FIELD_4: u32 = 4;
    const RECORD_3: u32 = 0x010c_cfe0;
    let base = this.addr();
    e.with_stack(FRAME_BYTES, |e, object| {
        let q = object.addr();
        let tree = e.mem.u32(base + FIELD_10);
        if tree != 0 {
            let margin = engine_core::x87::x87_quiet_bits(e.mem.u32(QUERY_MARGIN));
            e.mem.set_u32(q, RECORD);
            e.mem.set_u32(q + FIELD_24, 0);
            e.mem.set_u32(q + FIELD_80, margin);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_84b0, crate::havok::counted_block_helpers::support_97_the_first_cast_records_the_query_and_hands_the_box_utility::the_first_cast_records_the_query_and_hands_the_box(e,crate::word_as(q),crate::word_as(tree),crate::word_as(word_1),crate::word_as(word_2),crate::word_as(word_3),crate::word_as(word_4),crate::word_as(word_5),crate::word_as(word_6),crate::word_as(word_7)));
        }
        if e.mem.u8(base + FIELD_24) != 0 {
            let margin = engine_core::x87::x87_quiet_bits(e.mem.u32(QUERY_MARGIN));
            e.mem.set_u32(q + FIELD_80, margin);
            let inactive_tree = e.mem.u32(base + FIELD_C);
            e.mem.set_u32(q, RECORD_2);
            e.mem.set_u32(q + FIELD_4, RECORD_3);
            e.mem.set_u32(q + FIELD_24, 0);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_a2a0, crate::havok::counted_block_helpers::support_97_the_first_cast_records_the_query_and_hands_the_box_utility::the_second_cast_shifts_the_fields_and_ends_in(e,crate::word_as(q),crate::word_as(inactive_tree),crate::word_as(word_1),crate::word_as(word_2),crate::word_as(word_3),crate::word_as(word_4),crate::word_as(word_5),crate::word_as(word_6),crate::word_as(word_7)));
        }
    });
}

// Typed from 00d0a390
pub fn install_table_and_call(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32) {
    const FRAME_BYTES: u32 = 0x18;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const RECORD: u32 = 0x010c_cfb8;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const STEP: u32 = 0x14;
    const FIELD_C: u32 = 0xc;
    const STEP_2: u32 = 0x10;
    const FRAME_BYTES_2: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, local| {
        let l = local.addr();
        e.mem.set_u32(l + FIELD_10, third);
        e.mem.set_u32(l + FIELD_14, 0);
        e.mem.set_u32(l, RECORD);
        e.mem.set_u32(l + FIELD_4, first);
        if second != 0 {
            e.mem.set_u32(l + FIELD_8, second.wrapping_add(STEP));
            e.mem.set_u32(l + FIELD_C, second.wrapping_add(STEP_2));
        } else {
            e.mem.set_u32(l + FIELD_8, 0);
            e.mem.set_u32(l + FIELD_C, 0);
        }
        let field = e.mem.u32(this.addr() + FIELD_10);
        e.with_stack(FRAME_BYTES_2, |e, slot| {
            e.mem.set_u32(slot.addr(), third);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d9_8ca0,
                crate::havok::counted_block_helpers::quantized_rays_havok::cast(
                    e,
                    crate::word_as(slot),
                    crate::word_as(field),
                    crate::word_as(first),
                    crate::word_as(first.wrapping_add(STEP_2)),
                    crate::word_as(local)
                )
            );
        });
    });
}

// Typed from 00d0a400
pub fn install_table_and_call_2(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32) {
    const FRAME_BYTES: u32 = 0x90;
    const FIELD_24: u32 = 0x24;
    const FIELD_10: u32 = 0x10;
    const RECORD: u32 = 0x010c_cfb8;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const STEP: u32 = 0x14;
    const FIELD_1C: u32 = 0x1c;
    const STEP_2: u32 = 0x10;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_38: u32 = 0x38;
    const FIELD_48: u32 = 0x48;
    const FIELD_20: u32 = 0x20;
    const FIELD_28: u32 = 0x28;
    const FIELD_68: u32 = 0x68;
    const FIELD_78: u32 = 0x78;
    const FIELD_F: u32 = 0xf;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let s = frame.addr();
        e.mem.set_u32(s + FIELD_24, third);
        e.mem.set_u32(s + FIELD_10, RECORD);
        e.mem.set_u32(s + FIELD_14, first);
        if second != 0 {
            e.mem.set_u32(s + FIELD_18, second.wrapping_add(STEP));
            e.mem.set_u32(s + FIELD_1C, second.wrapping_add(STEP_2));
        } else {
            e.mem.set_u32(s + FIELD_18, 0);
            e.mem.set_u32(s + FIELD_1C, 0);
        }
        e.mem.set_u32(s + FIELD_3C, u32::MAX);
        e.mem.set_u32(s + FIELD_38, 1.0f32.to_bits());
        e.mem.set_u32(s + FIELD_48, u32::MAX);
        e.mem.set_u32(s + FIELD_20, s + FIELD_28);
        let field = e.mem.u32(this.addr() + FIELD_10);
        e.mem.set_u32(s + FIELD_68, 0);
        e.mem.set_u32(s + FIELD_78, 0);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d9_8ca0,
            crate::havok::counted_block_helpers::quantized_rays_havok::cast(
                e,
                crate::word_as(s + FIELD_F),
                crate::word_as(field),
                crate::word_as(first),
                crate::word_as(first.wrapping_add(STEP_2)),
                crate::word_as(s + FIELD_10)
            )
        );
    });
}

// Typed from 00d0a490
#[allow(clippy::too_many_arguments)]
pub fn install_table_and_call_3(
    e: &mut Engine,
    this: Ptr,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: u32,
) {
    const FRAME_BYTES: u32 = 0x90;
    const GLOBAL: u32 = 0x0104_da4c;
    const FIELD_80: u32 = 0x80;
    const FIELD_10: u32 = 0x10;
    const RECORD: u32 = 0x010c_cfcc;
    const FIELD_24: u32 = 0x24;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let s = frame.addr();
        let bits = engine_core::x87::x87_quiet_bits(e.mem.u32(GLOBAL));
        e.mem.set_u32(s + FIELD_80, bits);
        let field = e.mem.u32(this.addr() + FIELD_10);
        e.mem.set_u32(s, RECORD);
        e.mem.set_u32(s + FIELD_24, 0);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_84b0, crate::havok::counted_block_helpers::support_97_the_first_cast_records_the_query_and_hands_the_box_utility::the_first_cast_records_the_query_and_hands_the_box(e,crate::word_as(frame),crate::word_as(field),crate::word_as(a1),crate::word_as(a2),crate::word_as(a3),crate::word_as(a4),crate::word_as(a5),crate::word_as(a6),crate::word_as(a7)));
    });
}

// Typed from 00d0bb20
pub fn destruct(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x010c_d3c4;
    const FIELD_8: u32 = 8;
    const RECORD_2: u32 = 0x010c_d3b4;
    const FIELD_C: u32 = 0xc;
    const RECORD_3: u32 = 0x010c_d3a4;
    const FIELD_10: u32 = 0x10;
    const RECORD_4: u32 = 0x010c_d394;
    const COUNT: u32 = 6;
    const FIELD_18: u32 = 0x18;
    const STRIDE: u32 = 4;
    const FIELD_40: u32 = 0x40;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_38: u32 = 0x38;
    const MASK: u32 = 0x3fff_ffff;
    const SLOT: u32 = 0x10;
    const RECORD_5: u32 = 0x8000_0000;
    const RECORD_6: u32 = 0x010c_cf7c;
    const RECORD_7: u32 = 0x010c_925c;
    const RECORD_8: u32 = 0x010c_b1c4;
    const RECORD_9: u32 = 0x0102_e388;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    e.mem.set_u32(base + FIELD_8, RECORD_2);
    e.mem.set_u32(base + FIELD_C, RECORD_3);
    e.mem.set_u32(base + FIELD_10, RECORD_4);
    for slot in 0..COUNT {
        let at = (base + FIELD_18) + slot * STRIDE;
        let item = e.mem.u32(at);
        if item != 0 {
            e.call(0x00c9_05b0, &args![item]);
            e.mem.set_u32(at, 0);
        }
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(base + FIELD_40);
    e.mem.set_u32(base + FIELD_3C, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(base + FIELD_38);
        let bytes = (capacity & MASK) * STRIDE;
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(base + FIELD_38, 0);
    e.mem.set_u32(base + FIELD_40, RECORD_5);
    e.mem.set_u32(base + FIELD_10, RECORD_6);
    e.mem.set_u32(base + FIELD_C, RECORD_7);
    e.mem.set_u32(base + FIELD_8, RECORD_8);
    e.mem.set_u32(base, RECORD_9);
}

// Typed from 00d11bc0
pub fn hkp3axissweep_update_in_order(e: &mut Engine, first: u32, second: u32, pairs: u32) {
    component_push_handle_pair(e, pairs, first, second);
}

// Typed from 00d11c10
pub fn hkp3axissweep_update_in_order_2(e: &mut Engine, first: u32, second: u32, pairs: u32) {
    component_push_handle_pair(e, pairs, first, second);
}

// Typed from 00d11c60
pub fn hkp3axissweep_update_offset(
    e: &mut Engine,
    markers: u32,
    first: u32,
    index: u16,
    second: u32,
    pairs: u32,
) {
    const FIELD_C: u32 = 0xc;
    const MASK: u32 = 0xffff_fffe;
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 2;
    const STRIDE: u32 = 2;
    const FIELD_1: u32 = 1;
    let second_handle = e.mem.u32(second + FIELD_C);
    if (second_handle & 1) == 0 {
        component_push_handle_pair(e, pairs, first, second);
        return;
    }
    let overlap = ((second_handle & MASK) + FIELD_4) + markers;
    component_array_make_room(e, overlap, ARGUMENT);
    let size = e.mem.u32(overlap + FIELD_4);
    let slot = e.mem.u32(overlap) + (size * STRIDE);
    e.mem.set_u16(slot, index);
    e.mem.set_u32(overlap + FIELD_4, size + FIELD_1);
}

// Typed from 00d11fa0
pub fn get_all_aabbs(e: &mut Engine, this: Ptr, out: u32) {
    const NODE_COUNT: u32 = 0xa4;
    const MARKER_COUNT: u32 = 0xd0;
    const FIELD_8: u32 = 8;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 0x20;
    const FIELD_4: u32 = 4;
    const NODES: u32 = 0xa0;
    const FIELD_C: u32 = 0xc;
    const STEP: u32 = 0x20;
    const FIELD_1: i32 = 1;
    const STEP_2: u32 = 0x10;
    let nodes_total = e.mem.i32(this.byte_add(NODE_COUNT).addr());
    let wanted = nodes_total.wrapping_sub(e.mem.i32(this.byte_add(MARKER_COUNT).addr()));
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = i32::from_ne_bytes((e.mem.u32(out + FIELD_8) & CAPACITY_MASK).to_ne_bytes());
    if capacity < wanted {
        let heap = e.mem.u32(router + FIELD_10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(heap),
                crate::word_as(out),
                crate::word_as(wanted),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let count = e.mem.i32(this.byte_add(NODE_COUNT).addr());
    let size = count.wrapping_sub(e.mem.i32(this.byte_add(MARKER_COUNT).addr()));
    e.mem.set_i32(out + FIELD_4, size);
    let mut written = 0u32;
    let mut index = 0i32;
    let mut offset = 0u32;
    while index < e.mem.i32(this.byte_add(NODE_COUNT).addr()) {
        let node = e.mem.u32(this.byte_add(NODES).addr()).wrapping_add(offset);
        if (e.mem.u8(node + FIELD_C) & 1) == 0 {
            let target = e.mem.u32(out).wrapping_add(written);
            e.inline_helper()
                .call(0x00d1_1650, &args![this, Ptr::<()>::new(node), target]);
            written = written.wrapping_add(STEP);
        }
        index += FIELD_1;
        offset = offset.wrapping_add(STEP_2);
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c6_7260, bhkworld_update_sp_world_object(Ptr, Ptr)),
        entry!(0x00c6_8f00, bhkworld_update_i_batch_remove(Ptr, u8)),
        entry!(0x00c6_9e10, bhk_world_add_objects(Ptr, Ptr, u8, u8, u32, u8) -> bool),
        entry!(0x00c6_a810, bhk_world_set_debug_display(Ptr, Ptr, u8)),
        entry!(0x00c6_b540, update_call(Ptr, u32)),
        entry!(0x00c7_47b0, bhkragdollcontroller_get_frame_bytes(Ptr) -> u32),
        entry!(0x00c7_4d50, bhkragdollcontroller_initialize(Ptr, Ptr) -> Ptr),
        entry!(
            0x00c7_5c00,
            bhk_ragdoll_controller_reset_pose(u32, u32, u32, u32)
        ),
        entry!(0x00c7_60f0, bhkragdollcontroller_update_stride(u32, u32)),
        entry!(
            0x00c7_6180,
            bhkragdollcontroller_update_offset(Ptr, u32, u32)
        ),
        entry!(
            0x00c7_a230,
            bhk_ragdoll_controller_update_constraints_world(Ptr, u8)
        ),
        entry!(0x00c7_a8d0, bhk_ragdoll_controller_enable_ragdoll_anim(Ptr)),
        entry!(0x00c7_bfd0, bhkragdollcontroller_initialize_offset(Ptr) -> Ptr),
        entry!(0x00c7_d810, bhk_ragdoll_controller_sync_ragdoll_to_3d(Ptr)),
        entry!(0x00c7_dc40, hka_skeleton_destruct(Ptr)),
        entry!(0x00c8_06b0, bhkutilfunctions_update_frame_bytes(Ptr, u32, u32) -> u32),
        entry!(0x00c8_56f0, hkmemoryrouter_get_offset(Ptr) -> u32),
        entry!(0x00c8_5770, hk_memory_router_hk_memory_router(Ptr) -> Ptr),
        entry!(0x00c8_b1d0, bhk_list_shape_load_binary(Ptr, u32)),
        entry!(0x00c8_d2f0, bhk_rigid_body_create_display_geometry(Ptr, u32) -> u32),
        entry!(0x00c8_d440, bhk_rigid_body_set_havok_assert_state(Ptr, u32)),
        entry!(0x00c8_f3c0, bhk_rigid_body_link_object(Ptr, u32)),
        entry!(0x00c9_0360, calc_content_statistics(Ptr, Ptr, Ptr)),
        entry!(
            0x00c9_87e0,
            hkdebugdisplay_invoke_qs_transform_from_transform(Ptr, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00c9_8be0,
            hkdebugdisplay_invoke_transform_point(Ptr, u32, u32, f32, u32, u32, u32)
        ),
        entry!(
            0x00c9_8c30,
            hkdebugdisplay_invoke_transform_point_by_rows(Ptr, u32, u32, f32, u32, u32, u32)
        ),
        entry!(
            0x00c9_96e0,
            hkdebugdisplay_invoke_qs_transform_from_transform_2(Ptr, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00c9_9870,
            hkdebugdisplay_invoke_qs_transform_from_transform_3(Ptr, u32, f32, u32, u32)
        ),
        entry!(0x00c9_bfa0, hkp_entity_update_cached_aabb(Ptr)),
        entry!(0x00c9_c040, hkp_entity_set_cached_shape_data(Ptr, Ptr, Ptr)),
        entry!(0x00c9_cf60, hkp_entity_destruct(Ptr)),
        entry!(0x00c9_d340, hkpentity_destruct(Ptr)),
        entry!(
            0x00c9_e3b0,
            hkp_phantom_callback_shape_get_aabb_impl(Ptr, u32, u32, u32)
        ),
        entry!(0x00c9_ea40, hkpshapephantom_construct(Ptr, u32, Ptr) -> Ptr),
        entry!(0x00c9_ec60, bhk_shape_phantom_get_transform(Ptr, Ptr)),
        entry!(
            0x00c9_ecb0,
            bhkshapephantom_invoke_world_object_copy_cinfo(Ptr, Ptr)
        ),
        entry!(
            0x00ca_49a0,
            ni_t_large_array_hk_ni_tri_strips_data_set_at(u32, u32, u32)
        ),
        entry!(
            0x00ca_4d20,
            ni_t_large_array_update_array_remove_all(u32, u32)
        ),
        entry!(0x00ca_7310, bhknitristripsshape_initialize_offset(Ptr)),
        entry!(0x00ca_bad0, hkp_all_cd_point_collector_sort_hits(Ptr)),
        entry!(0x00cb_1090, hk_string_str_cpy(Ptr, Ptr)),
        entry!(0x00cb_13e0, hkstring_query_memory_router_constructor(Ptr, i32) -> Ptr),
        entry!(0x00cb_1410, hk_string_str_dup(u32) -> u32),
        entry!(0x00cb_1810, hkmap_get_u32(i32) -> u32),
        entry!(
            0x00cb_22c0,
            hktransform_invoke_convert_to_transform(Ptr, Ptr, Ptr)
        ),
        entry!(0x00cb_2420, hk_transform_set_mul_mul_inverse(Ptr, Ptr, Ptr)),
        entry!(0x00cb_2e30, hk_rotation_set_axis_angle(Ptr, u32, f32)),
        entry!(0x00cb_2fc0, hk_rotation_renormalize(Ptr)),
        entry!(0x00cb_3070, bhk_rigid_body_t_load_binary(Ptr, u32)),
        entry!(0x00cb_3250, bhk_rigid_body_t_set_rotation(Ptr, Ptr)),
        entry!(0x00cb_3310, bhk_rigid_body_t_get_transform(Ptr, Ptr) -> Ptr),
        entry!(
            0x00cb_3fd0,
            hkp_world_operation_util_remove_island_from_dirty_list(Ptr, Ptr)
        ),
        entry!(
            0x00cb_5570,
            hkp_world_operation_util_merge_islands(Ptr, Ptr, Ptr)
        ),
        entry!(0x00cb_7750, bhk_sp_collision_object_hk_to_ni_transform(Ptr)),
        entry!(
            0x00cb_8fe0,
            hkp_limited_hinge_constraint_data_set_motor_active(Ptr, Ptr, u8)
        ),
        entry!(
            0x00cb_adf0,
            bhkragdolltemplate_update_array_reallocate(Ptr, u32, u32)
        ),
        entry!(
            0x00cb_f6b0,
            bhk_multithreaded_system_acquire_mt_resources(Ptr, u32)
        ),
        entry!(0x00cc_01a0, hk_ostream_shl_ov2(Ptr, u8) -> Ptr),
        entry!(0x00cc_0b50, hkphavoksnapshot_construct(Ptr, u32, u32, u32, u8, u32, u32) -> Ptr),
        entry!(0x00cc_0d60, hkp_havok_snapshot_save(Ptr, u32, u32, u32, u32, u32) -> Ptr),
        entry!(0x00cc_7fe0, hk_fixed_constraint_cinfo_fix(Ptr, u32)),
        entry!(0x00cc_a0e0, bhk_mopp_bv_tree_shape_load_binary(Ptr, u32)),
        entry!(0x00cd_25d0, hkpphysicscontext_construct(Ptr) -> Ptr),
        entry!(0x00cd_5610, hk_matrix3_set_mul_inverse(Ptr, Ptr, Ptr)),
        entry!(0x00cd_5880, hk_matrix3_change_basis(Ptr, Ptr)),
        entry!(0x00cd_b2f0, hk_array_construct(Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x00cd_f5b0, hkp_position_constraint_motor_clone(Ptr) -> Ptr),
        entry!(0x00ce_14b0, construct(Ptr, u16, u16, u16, Ptr) -> Ptr),
        entry!(
            0x00ce_2430,
            hkaragdollinstance_invoke_bone_pose_at_time(Ptr, f32, Ptr)
        ),
        entry!(0x00ce_50e0, hkqstransform_initialize_count(Ptr, Ptr) -> Ptr),
        entry!(0x00ce_52e0, update_frame_bytes(Ptr, Ptr)),
        entry!(
            0x00cf_2bb0,
            hkp_aabb_phantom_ensure_deterministic_order(Ptr)
        ),
        entry!(0x00cf_2fb0, is_constrained_to_world(Ptr, Ptr) -> Ptr),
        entry!(
            0x00cf_3040,
            hkpconstraintinstance_update_remove_reference(Ptr, Ptr)
        ),
        entry!(0x00cf_5420, hkp_list_shape_recalc_aabb_extents(Ptr)),
        entry!(0x00cf_59e0, get_aabb_impl(Ptr, Ptr, f32, Ptr)),
        entry!(0x00cf_6170, hk_statistics_collector_util_has_contents(u32, u32) -> u32),
        entry!(
            0x00cf_6920,
            hk_statistics_collector_util_add_class_contents_all(u32, u32, u32)
        ),
        entry!(0x00cf_6dc0, hkp_default_convex_list_filter_get_convex_list_collision_type(Ptr, u32, Ptr, Ptr) -> u32),
        entry!(0x00cf_75c0, construct_2(Ptr, u32) -> Ptr),
        entry!(0x00cf_8690, initialize_count(Ptr, Ptr)),
        entry!(
            0x00cf_ccf0,
            hkp_simple_constraint_contact_mgr_remove_toi_impl(Ptr, u32, u32)
        ),
        entry!(
            0x00cf_cd70,
            hkp_simple_constraint_contact_mgr_fire_callbacks_for_earliest_toi(Ptr, Ptr, u32)
        ),
        entry!(0x00d0_2da0, hkp_multi_threaded_simulation_destruct(Ptr)),
        entry!(0x00d0_4b90, hk_job_queue_add_job_ov2(Ptr, Ptr, u32)),
        entry!(0x00d0_5450, hkjobqueue_construct(Ptr) -> Ptr),
        entry!(0x00d0_6cb0, update_offset(Ptr, u32)),
        entry!(0x00d0_77d0, hkpsimulationisland_update_memory_router(Ptr) -> u8),
        entry!(
            0x00d0_8740,
            hkpaabbtreeworldmanager_destruct(Ptr, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x00d0_a390, install_table_and_call(Ptr, u32, u32, u32)),
        entry!(0x00d0_a400, install_table_and_call_2(Ptr, u32, u32, u32)),
        entry!(
            0x00d0_a490,
            install_table_and_call_3(Ptr, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x00d0_bb20, destruct(Ptr)),
        entry!(0x00d1_1bc0, hkp3axissweep_update_in_order(u32, u32, u32)),
        entry!(0x00d1_1c10, hkp3axissweep_update_in_order_2(u32, u32, u32)),
        entry!(
            0x00d1_1c60,
            hkp3axissweep_update_offset(u32, u32, u16, u32, u32)
        ),
        entry!(0x00d1_1fa0, get_all_aabbs(Ptr, u32)),
    ]
}
