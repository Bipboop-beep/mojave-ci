use super::BhkWorld;
use crate::havok::blend_controller::leave_scope;
use crate::havok::display_streams::object_is_registered;
use crate::havok::world_queries::enter_scope;
use crate::havok::world_queries::hk_world;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const GLOBAL_ZERO_VECTOR: u32 = 0x0126_7e30;

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;

const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const GLOBAL_ADD_PRELUDE_FLAG: u32 = 0x0126_77a1;

const GLOBAL_IDENTITY_MATRIX: u32 = 0x011a_9448;

const GLOBAL_IDENTITY_TRANSLATION: u32 = 0x011f_426c;

const REQUEST_CALLBACK_TABLE: u32 = 0x011a_fe88;

fn body_for_move(e: &mut Engine, collision: u32, body: u32) -> u32 {
    if engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0043_b300,
        crate::draw_f::helpers::is_kind_of(
            e,
            crate::word_as(GLOBAL_BODY_CHECK_TABLE),
            crate::word_as(body)
        )
    ) {
        return body;
    }
    let cloned = e.vcall(body, 0x40, &[]).u32();
    e.with_stack(4, |e, slot| {
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(e, crate::word_as(slot), crate::word_as(cloned))
        );
        let copy = e.mem.u32(slot.addr());
        let mut result = 0;
        if copy != 0 {
            typed_call!(
                FAMILY,
                0x00c6_b980,
                crate::havok::shape_resources::bhk_ni_collision_object_set_world_object(
                    e,
                    Ptr::new(collision),
                    Ptr::new(0u32)
                )
            );
            let memory = typed_call!(
                FAMILY,
                0x00c7_4ea0,
                crate::havok::ragdoll_motion::align_storage(e, 0x40u32)
            );
            let created = if memory != 0 {
                typed_call!(
                    FAMILY,
                    0x00cb_38c0,
                    crate::havok::inertia_vectors::bhk_rigid_body_t_constructor(
                        e,
                        Ptr::new(memory),
                        Ptr::new(copy)
                    )
                )
                .addr()
            } else {
                0
            };
            e.with_stack(0x20, |e, vectors| {
                let position = vectors.addr();
                let rotation = vectors.addr() + 0x10;
                e.vcall(copy, 0xd4, &args![position]);
                e.vcall(copy, 0xd8, &args![rotation]);
                let position = e.mem.bytes(position, 16);
                let rotation = e.mem.bytes(rotation, 16);
                e.mem.write(created + 0x30, &position);
                e.mem.write(created + 0x20, &rotation);
            });
            e.vcall(created, 0xdc, &args![GLOBAL_ZERO_VECTOR]);
            e.vcall(created, 0xe0, &args![GLOBAL_BODY_ZERO_ARGUMENT]);
            typed_call!(
                FAMILY,
                0x00c6_b980,
                crate::havok::shape_resources::bhk_ni_collision_object_set_world_object(
                    e,
                    Ptr::new(collision),
                    Ptr::new(created)
                )
            );
            let count = e.call(INTERLOCKED_DECREMENT, &args![copy + 4]).i32();
            if count == 0 {
                e.vcall(copy, 4, &[]);
            }
            result = memory;
            e.mem.set_u32(slot.addr(), 0);
        }
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(slot))
        );
        result
    })
}

fn move_body_to_other(e: &mut Engine, node: Ptr, other: Ptr, collision: u32, body: u32) {
    e.with_stack(0x80, |e, frame| {
        let transform = frame.addr();
        let transformed = frame.addr() + 0x40;
        let vector = frame.addr() + 0x50;
        let quaternion = frame.addr() + 0x60;
        let product = frame.addr() + 0x70;
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_df80,
            crate::cell_refs::refr_updates::ni2hk(
                e,
                crate::word_as(transform),
                crate::word_as(node.addr() + 0x34)
            )
        );
        let bias = read_vector(e, GLOBAL_QUATERNION_BIAS);
        let rotation = read_vector(e, body + 0x20);
        let position = read_vector(e, body + 0x30);
        let rotated = rotate_by_quaternion(rotation, position, bias, false);
        write_vector(e, vector, rotated);
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(transformed),
                Ptr::new(transform),
                Ptr::new(vector)
            )
        );
        typed_call!(
            FAMILY,
            0x00cb_26e0,
            crate::havok::operations::hk_quaternion_set(
                e,
                Ptr::new(quaternion),
                Ptr::new(transform)
            )
        );
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                Ptr::new(product),
                Ptr::new(body + 0x20),
                Ptr::new(quaternion)
            )
        );
        let rotation = read_vector(e, body + 0x20);
        let moved = read_vector(e, transformed);
        let result = rotate_by_quaternion(rotation, moved, bias, true);
        write_vector(e, body + 0x30, result);
        let product_bytes = e.mem.bytes(product, 16);
        e.mem.write(body + 0x20, &product_bytes);
        engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_bc90,
            crate::env::collision::set_collision(
                e,
                crate::word_as(other),
                crate::word_as(collision)
            )
        );
        engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_bc90,
            crate::env::collision::set_collision(e, crate::word_as(node), crate::word_as(0u32))
        );
        let flags = e.mem.u32(node.addr() + 0x30);
        e.mem.set_u32(node.addr() + 0x30, (flags & !0x10) | 6);
    });
}

const GLOBAL_BODY_CHECK_TABLE: u32 = 0x0126_83c8;

const GLOBAL_BODY_ZERO_ARGUMENT: u32 = 0x0126_83b0;

const GLOBAL_QUATERNION_BIAS: u32 = 0x010c_71e0;

const NI_TO_HK_TRANSFORM: u32 = 0x0056_df80;

fn read_vector(e: &mut Engine, address: u32) -> [f32; 4] {
    [
        e.mem.f32(address),
        e.mem.f32(address + 4),
        e.mem.f32(address + 8),
        e.mem.f32(address + 12),
    ]
}

fn rotate_by_quaternion(q: [f32; 4], v: [f32; 4], bias: [f32; 4], negate_cross: bool) -> [f32; 4] {
    let product = [v[0] * q[0], v[1] * q[1], v[2] * q[2], v[3] * q[3]];
    let dot = product[2] + (product[1] + product[0]);
    let first = [v[1] * q[2], v[2] * q[0], v[0] * q[1], v[3] * q[3]];
    let second = [v[2] * q[1], v[0] * q[2], v[1] * q[0], v[3] * q[3]];
    let mut out = [0.0f32; 4];
    for lane in 0..4 {
        let cross = if negate_cross {
            first[lane] - second[lane]
        } else {
            second[lane] - first[lane]
        };
        let scaled = cross * q[3];
        let factor = (q[3] * q[3] + bias[lane]) * v[lane];
        let sum = factor + dot * q[lane];
        let total = scaled + sum;
        out[lane] = total + total;
    }
    out
}

fn write_vector(e: &mut Engine, address: u32, vector: [f32; 4]) {
    for (lane, value) in vector.into_iter().enumerate() {
        e.mem.set_f32(
            address + u32::try_from(lane).expect("index fits in a game word") * 4,
            value,
        );
    }
}

// Typed from 00c68050
pub fn bhk_tasklet_manager_callback_bhk_thread_state_create_thread_memory(
    e: &mut Engine,
    this: Ptr,
) {
    e.call(ENTER_CRITICAL_SECTION, &args![this]);
    let used = e.mem.i32(this.addr() + 0x2d8);
    if used < 0x10 {
        let scope = enter_scope(e);
        let element = this
            .addr()
            .wrapping_add((used as u32).wrapping_mul(0x2c))
            .wrapping_add(0x18);
        let memory_system = typed_call!(
            FAMILY,
            0x00cb_bfc0,
            crate::havok::fields::hk_memory_system_get_instance(e)
        );
        // 00c680cb: the third word is a by-value flags struct (PUSH ECX; MOV [ESP],1), pushed
        // first: threadInit's flags = 1.
        e.vcall(
            memory_system,
            0xc,
            &args![element + 4, 0x010c_3c2cu32, 1u32],
        );
        typed_call!(
            FAMILY,
            0x00cb_b930,
            crate::havok::lifecycle::hk_base_system_init_thread(e, element + 4)
        );
        let allocator = e.mem.u32(element + 0x14);
        let block = e.vcall(allocator, 4, &args![0x5000u32]).u32();
        e.mem.set_u32(element + 0x28, block);
        e.mem.set_u32(element + 8, block);
        e.mem.set_u32(element + 4, block);
        e.mem.set_u32(element + 0xc, block.wrapping_add(0x5000));
        let thread = e.call(GET_CURRENT_THREAD_ID, &[]).u32();
        e.mem.set_u32(element, thread);
        let used = e.mem.i32(this.addr() + 0x2d8);
        e.mem.set_i32(this.addr() + 0x2d8, used.wrapping_add(1));
        leave_scope(e, scope);
    }
    e.call(LEAVE_CRITICAL_SECTION, &args![this]);
}

// Typed from 00c687b0
pub fn bhk_world_create_cinfo(e: &mut Engine, this: Ptr<BhkWorld>, created: Ptr) -> Ptr {
    let scope = enter_scope(e);
    let missing = e.get(this, BhkWorld::pInfo).is_null();
    e.mem.set_u8(created.addr(), u8::from(missing));
    if missing {
        let memory = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(memory + 0x10);
        let object = e.vcall(allocator, 4, &args![0xf0u32]).u32();
        e.mem.set_u16(object + 4, 0xf0);
        let built = typed_call!(
            FAMILY,
            0x00c6_81c0,
            crate::havok::world_queries::initialize_world_info(e, Ptr::new(object))
        )
        .cast::<()>()
        .addr();
        let info = if built != 0 { built + 0xf0 } else { 0 };
        let has_object = e.mem.u32(this.addr() + 8) != 0;
        e.set(this, BhkWorld::pInfo, Ptr::new(info));
        if has_object {
            let base = if info != 0 { info - 0xf0 } else { 0 };
            let world = hk_world(e, this.cast());
            if world != 0 {
                typed_call!(
                    FAMILY,
                    0x00c9_1c50,
                    crate::havok::hkpworld_h::apply_cinfo(e, Ptr::new(world), Ptr::new(base))
                );
            }
        }
    }
    let info = e.get(this, BhkWorld::pInfo);
    leave_scope(e, scope);
    info
}

// Typed from 00c68a40
pub fn flush_of_entity_additions_clamps_and_empties_the_batch(e: &mut Engine, this: Ptr<BhkWorld>) {
    let scope = enter_scope(e);
    let count = e.get(this, BhkWorld::iEntityBatchCount);
    if count != 0 {
        if count >= 3000 {
            e.set(this, BhkWorld::iEntityBatchCount, 3000);
        }
        let array = e.get(this, BhkWorld::pEntityBatch);
        let count = e.get(this, BhkWorld::iEntityBatchCount);
        typed_call!(
            FAMILY,
            0x00c6_74d0,
            crate::havok::world_queries::flush_entity_additions(e, this.cast::<()>(), array, count)
        );
        e.set(this, BhkWorld::iEntityBatchCount, 0);
    }
    leave_scope(e, scope);
}

// Typed from 00c69960
pub fn bhk_world_add_objects_and_move_controller(
    e: &mut Engine,
    this: Ptr<BhkWorld>,
    node: Ptr,
    other: Ptr,
) -> bool {
    let scope = enter_scope(e);
    let mut added = false;
    if !node.is_null() && !other.is_null() && object_is_registered(e, other) {
        let mut found = 0u32;
        let holder = e.mem.u32(node.addr() + 0x1c);
        if holder != 0 {
            let collision = e.vcall(holder, 0x38, &[]).u32();
            if collision != 0 {
                let body = e.mem.u32(collision + 0x10);
                found = 1;
                if body != 0 && !e.vcall(collision, 0xb4, &[]).bool() {
                    e.set(this, BhkWorld::bAdded, true);
                    added = true;
                    if other != node {
                        let target = body_for_move(e, collision, body);
                        if target != 0 {
                            move_body_to_other(e, node, other, collision, target);
                        } else {
                            engine_core::typed_call!(
                                crate::env::FAMILY,
                                0x0062_bc90,
                                crate::env::collision::set_collision(
                                    e,
                                    crate::word_as(other),
                                    crate::word_as(collision)
                                )
                            );
                            engine_core::typed_call!(
                                crate::env::FAMILY,
                                0x0062_bc90,
                                crate::env::collision::set_collision(
                                    e,
                                    crate::word_as(node),
                                    crate::word_as(0u32)
                                )
                            );
                            let identity = e.mem.bytes(GLOBAL_IDENTITY_MATRIX, 36);
                            e.mem.write(node.addr() + 0x34, &identity);
                            for offset in [0u32, 4, 8] {
                                let value = e.mem.u32(GLOBAL_IDENTITY_TRANSLATION + offset);
                                e.mem.set_u32(node.addr() + 0x58 + offset, value);
                            }
                            let flags = e.mem.u32(node.addr() + 0x30);
                            e.mem.set_u32(node.addr() + 0x30, (flags & !0x10) | 6);
                        }
                    }
                }
            }
        }
        e.with_stack(0x1c, |e, request| {
            let base = request.addr();
            e.mem.set_u32(base, this.addr());
            e.mem.set_u8(base + 4, 1);
            if e.global::<u8>(GLOBAL_ADD_PRELUDE_FLAG) != 0 {
                e.mem.set_u32(base + 8, 0xa);
                typed_call!(
                    FAMILY,
                    0x00c6_8e90,
                    crate::havok::inertia_vectors::bhkworld_invoke_offset(e, other, request)
                );
            }
            e.mem.set_u32(base + 8, 0);
            e.mem.set_u32(base + 0xc, found);
            e.mem.set_u32(base + 0x10, 0);
            e.mem.set_u32(base + 0x14, 0);
            e.mem.set_u32(base + 0x18, 1);
            let callback = e.mem.u32(REQUEST_CALLBACK_TABLE);
            if callback != 0 {
                typed_call!(
                    FAMILY,
                    0x00c6_8900,
                    crate::havok::display_streams::visit_request_targets(
                        e, other, request, callback
                    )
                );
            }
        });
    }
    leave_scope(e, scope);
    added
}

// Typed from 00c6a540
pub fn bhk_world_update_actions(e: &mut Engine, this: Ptr<BhkWorld>, delta: f32) {
    let head = this.addr() + 0x90;
    let mut node = head;
    while node != 0 {
        let next = e.mem.u32(node + 4);
        let item = e.mem.u32(node);
        if next == 0 && item == 0 {
            break;
        }
        let mut following = next;
        if item != 0 {
            if e.vcall(item, 0x94, &[]).u32() == 0 {
                if node == head {
                    following = node;
                }
                e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), item);
                    e.call(INTERLOCKED_INCREMENT, &args![item + 4]);
                    typed_call!(
                        FAMILY,
                        0x00c6_8f50,
                        crate::havok::world_queries::bs_simple_list_ni_pointer_bhk_action_remove(
                            e,
                            Ptr::new(head),
                            slot
                        )
                    );
                    let count = e.call(INTERLOCKED_DECREMENT, &args![item + 4]).i32();
                    if count == 0 {
                        e.vcall(item, 4, &[]);
                    }
                });
            } else {
                e.vcall(item, 0xc4, &args![delta]);
            }
        }
        node = following;
    }
}
