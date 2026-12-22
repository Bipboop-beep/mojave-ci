//! The path manager's tasks: a request processed on a pathing thread (`006e9fc0`) and the quick
//! answers of the main thread (`006ea510`, `006ea780`, `006eb9d0`).

use engine_core::prelude::*;
use engine_core::{args, entry, typed_call, AbiFn};

// Typed from 006e9fc0
/// `PathingTaskData::Process`: solves the request and sends the actor and the manager success,
/// failure or cancellation.
pub fn pathing_task_data_process(e: &mut Engine, this: Ptr) {
    e.with_stack(0x10, |e, logging| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(logging),
                crate::word_as(0x2du32),
                crate::word_as(1u32),
                crate::word_as(0x0106_d560u32),
                crate::word_as(0x163u32)
            )
        );
        let category = typed_call!(
            crate::forms::FAMILY,
            0x0047_d0b0,
            crate::forms::actor_base_data::path_manager_instance(e)
        )
        .into_ret()
        .u32();
        let category = typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, category)
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(category))
        );
        let category = typed_call!(
            crate::forms::FAMILY,
            0x0047_d0b0,
            crate::forms::actor_base_data::path_manager_instance(e)
        )
        .into_ret()
        .u32();
        let category = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, category));
        let was_signaled = typed_call!(
            crate::pathing::FAMILY,
            0x006e_b790,
            crate::pathing::manager_state::try_read_lock(e, crate::word_as(category))
        )
        .into_ret()
        .bool();

        if was_signaled {
            if !typed_call!(
                crate::pathing::FAMILY,
                0x006e_a490,
                crate::pathing::search::all_paths_ready(e, crate::word_as(this))
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006e_a330,
                    crate::pathing::task_messages::task_data_set_cancelled(e, crate::word_as(this))
                );
            } else {
                let allocation = typed_call!(
                    crate::crt::FAMILY,
                    0x00aa_13e0,
                    crate::crt::ni_file::allocate(e, crate::word_as(0x44u32))
                )
                .into_ret()
                .u32();
                let token = if allocation == 0 {
                    0
                } else {
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006e_7650,
                        crate::pathing::search::cache_new(e, crate::word_as(allocation))
                    )
                    .addr()
                };
                typed_call!(
                    crate::scene::FAMILY,
                    0x0066_b0d0,
                    crate::scene::helpers::pointer_assign(
                        e,
                        crate::word_as(this.addr() + 0x1c),
                        crate::word_as(token)
                    )
                );
                let request_owner = typed_call!(
                    leaf::FAMILY,
                    0x0055_9450,
                    leaf::word_at_0(e, this.addr() + 0x1c)
                );
                let request = typed_call!(
                    leaf::FAMILY,
                    0x0055_9450,
                    leaf::word_at_0(e, this.addr() + 0x18)
                );
                let request_finished = typed_call!(
                    crate::pathing::FAMILY,
                    0x006d_0900,
                    crate::pathing::pathfind_solvers_a::solve_request(
                        e,
                        crate::word_as(request),
                        crate::word_as(request_owner)
                    )
                )
                .into_ret()
                .bool();
                if !typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_c980,
                    crate::scripts::fields::tesscriptfunctions_read_u8_at_64(
                        e,
                        crate::word_as(this)
                    )
                )
                .into_ret()
                .bool()
                {
                    if request_finished {
                        if e.mem.u8(this.addr() + 4) != 0 {
                            e.mem.set_u8(this.addr() + 4, 0);
                        }
                        let queue = typed_call!(
                            leaf::FAMILY,
                            0x0055_9450,
                            leaf::word_at_0(e, this.addr() + 0x60)
                        );
                        e.with_stack(8, |e, message| {
                            let sent = typed_call!(
                                crate::pathing::FAMILY,
                                0x006e_9c00,
                                crate::pathing::task_messages::message_new(
                                    e,
                                    crate::word_as(message),
                                    crate::word_as(0u32),
                                    crate::word_as(this.addr() + 0x1c)
                                )
                            )
                            .addr();
                            e.vcall(queue, 4, &args![sent]);
                            typed_call!(
                                crate::pathing::FAMILY,
                                0x0080_0190,
                                crate::pathing::path_messages::actor_pathing_message_destruct(
                                    e,
                                    crate::word_as(message)
                                )
                            );
                        });
                        e.with_stack(8, |e, message| {
                            let queued = typed_call!(
                                crate::animation::FAMILY,
                                0x004b_0680,
                                crate::animation::anim_note_receiver::construct_type(
                                    e,
                                    crate::word_as(message),
                                    crate::word_as(0u32),
                                    crate::word_as(this)
                                )
                            )
                            .addr();
                            let category = typed_call!(
                                crate::forms::FAMILY,
                                0x0047_d0b0,
                                crate::forms::actor_base_data::path_manager_instance(e)
                            )
                            .into_ret()
                            .u32();
                            let queue = typed_call!(
                                leaf::FAMILY,
                                0x0055_9450,
                                leaf::word_at_0(e, category)
                            );
                            typed_call!(
                                crate::pathing::FAMILY,
                                0x006e_b7f0,
                                crate::pathing::manager_messages::enqueue_message(
                                    e,
                                    crate::word_as(queue),
                                    crate::word_as(queued)
                                )
                            );
                            typed_call!(
                                crate::dispatch::FAMILY,
                                0x0048_3710,
                                crate::dispatch::refs::nothing_1(e, crate::word_as(message))
                            );
                        });
                    } else {
                        let queue = typed_call!(
                            leaf::FAMILY,
                            0x0055_9450,
                            leaf::word_at_0(e, this.addr() + 0x60)
                        );
                        e.with_stack(8, |e, message| {
                            let sent = typed_call!(
                                crate::pathing::FAMILY,
                                0x006e_9c00,
                                crate::pathing::task_messages::message_new(
                                    e,
                                    crate::word_as(message),
                                    crate::word_as(1u32),
                                    crate::word_as(this.addr() + 0x1c)
                                )
                            )
                            .addr();
                            e.vcall(queue, 4, &args![sent]);
                            typed_call!(
                                crate::pathing::FAMILY,
                                0x0080_0190,
                                crate::pathing::path_messages::actor_pathing_message_destruct(
                                    e,
                                    crate::word_as(message)
                                )
                            );
                        });
                        e.with_stack(8, |e, message| {
                            let queued = typed_call!(
                                crate::animation::FAMILY,
                                0x004b_0680,
                                crate::animation::anim_note_receiver::construct_type(
                                    e,
                                    crate::word_as(message),
                                    crate::word_as(1u32),
                                    crate::word_as(this)
                                )
                            )
                            .addr();
                            let category = typed_call!(
                                crate::forms::FAMILY,
                                0x0047_d0b0,
                                crate::forms::actor_base_data::path_manager_instance(e)
                            )
                            .into_ret()
                            .u32();
                            let queue = typed_call!(
                                leaf::FAMILY,
                                0x0055_9450,
                                leaf::word_at_0(e, category)
                            );
                            typed_call!(
                                crate::pathing::FAMILY,
                                0x006e_b7f0,
                                crate::pathing::manager_messages::enqueue_message(
                                    e,
                                    crate::word_as(queue),
                                    crate::word_as(queued)
                                )
                            );
                            typed_call!(
                                crate::dispatch::FAMILY,
                                0x0048_3710,
                                crate::dispatch::refs::nothing_1(e, crate::word_as(message))
                            );
                        });
                    }
                }
            }
            let category = typed_call!(
                crate::forms::FAMILY,
                0x0047_d0b0,
                crate::forms::actor_base_data::path_manager_instance(e)
            )
            .into_ret()
            .u32();
            let category = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, category));
            typed_call!(
                crate::pathing::FAMILY,
                0x006e_b7b0,
                crate::pathing::manager_messages::read_unlock(e, crate::word_as(category))
            );
        } else {
            let category = typed_call!(
                crate::forms::FAMILY,
                0x0047_d0b0,
                crate::forms::actor_base_data::path_manager_instance(e)
            )
            .into_ret()
            .u32();
            let category = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, category));
            if typed_call!(
                crate::pathing::FAMILY,
                0x006e_b7d0,
                crate::pathing::manager_messages::cancel_flag(e, crate::word_as(category))
            )
            .into_ret()
            .u8()
                != 0
            {
                let queue = typed_call!(
                    leaf::FAMILY,
                    0x0055_9450,
                    leaf::word_at_0(e, this.addr() + 0x60)
                );
                e.with_stack(8, |e, message| {
                    let sent = typed_call!(
                        crate::pathing::FAMILY,
                        0x006e_9c00,
                        crate::pathing::task_messages::message_new(
                            e,
                            crate::word_as(message),
                            crate::word_as(1u32),
                            crate::word_as(this.addr() + 0x1c)
                        )
                    )
                    .addr();
                    e.vcall(queue, 4, &args![sent]);
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x0080_0190,
                        crate::pathing::path_messages::actor_pathing_message_destruct(
                            e,
                            crate::word_as(message)
                        )
                    );
                });
                e.with_stack(8, |e, message| {
                    let queued = typed_call!(
                        crate::animation::FAMILY,
                        0x004b_0680,
                        crate::animation::anim_note_receiver::construct_type(
                            e,
                            crate::word_as(message),
                            crate::word_as(1u32),
                            crate::word_as(this)
                        )
                    )
                    .addr();
                    let category = typed_call!(
                        crate::forms::FAMILY,
                        0x0047_d0b0,
                        crate::forms::actor_base_data::path_manager_instance(e)
                    )
                    .into_ret()
                    .u32();
                    let queue =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, category));
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006e_b7f0,
                        crate::pathing::manager_messages::enqueue_message(
                            e,
                            crate::word_as(queue),
                            crate::word_as(queued)
                        )
                    );
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0048_3710,
                        crate::dispatch::refs::nothing_1(e, crate::word_as(message))
                    );
                });
            } else {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006e_a330,
                    crate::pathing::task_messages::task_data_set_cancelled(e, crate::word_as(this))
                );
            }
        }

        let category = typed_call!(
            crate::forms::FAMILY,
            0x0047_d0b0,
            crate::forms::actor_base_data::path_manager_instance(e)
        )
        .into_ret()
        .u32();
        let category = typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, category)
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(category))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(logging))
        );
    });
}

// Typed from 006ea510
/// The status of a ray cast to a near enough goal, or 0 for a new one with its result slot.
pub fn fn_006ea510(e: &mut Engine, this: Ptr, start: Ptr, goal: Ptr, result_out: u32) -> i32 {
    let mut result = 0i32;
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, crate::word_as(this.addr() + 0x20), crate::word_as(0u32))
    );
    let mut next_index = 0u32;
    while next_index
        < typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, this.addr() + 0x50)
        )
    {
        let index = next_index;
        next_index = next_index.wrapping_add(1);
        let path_slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, this.addr() + 0x50, index)
        );
        let path = e.mem.u32(path_slot);
        if e.mem.u32(path) != 2 {
            continue;
        }
        let request_slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, this.addr() + 0x40, index)
        );
        let request = e.mem.u32(request_slot);
        let tolerance = e.global::<f32>(0x0101_e2bc);
        if !typed_call!(
            crate::pathing::FAMILY,
            0x006d_eeb0,
            crate::pathing::location::within(
                e,
                crate::word_as(request + 8),
                crate::word_as(start),
                crate::word_as(tolerance)
            )
        )
        .into_ret()
        .bool()
        {
            continue;
        }
        let tolerance = e.global::<f32>(0x0101_e2bc);
        let request_slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, this.addr() + 0x40, index)
        );
        let request = e.mem.u32(request_slot);
        if !typed_call!(
            crate::pathing::FAMILY,
            0x006d_eeb0,
            crate::pathing::location::within(
                e,
                crate::word_as(request + 0x30),
                crate::word_as(goal),
                crate::word_as(tolerance)
            )
        )
        .into_ret()
        .bool()
        {
            continue;
        }
        let path_slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, this.addr() + 0x50, index)
        );
        result = e.mem.u32(e.mem.u32(path_slot) + 4) as i32;
        match result {
            0 => {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006e_a330,
                    crate::pathing::task_messages::task_data_set_cancelled(e, crate::word_as(this))
                );
            }
            1 => {
                let result_slot = typed_call!(
                    leaf::FAMILY,
                    0x0087_7a30,
                    leaf::array_element(e, this.addr() + 0x50, index)
                );
                // The earlier PUSH of result_out survives the array accessor.
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_f940,
                    crate::pathing::path_arrays::copy_locations(
                        e,
                        crate::word_as(e.mem.u32(result_slot) + 8),
                        crate::word_as(result_out)
                    )
                );
            }
            2 => {}
            _ => result = 2,
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_fba0,
            crate::dispatch::refs::unlock(e, crate::word_as(this.addr() + 0x20))
        );
        return result;
    }

    let request_storage = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x68u32))
    )
    .into_ret()
    .u32();
    let request = if request_storage == 0 {
        0
    } else {
        typed_call!(
            crate::pathing::FAMILY,
            0x006c_b3a0,
            crate::pathing::builder_segments::ray_cast_request_new(
                e,
                crate::word_as(request_storage)
            )
        )
        .into_ret()
        .u32()
    };
    let request_pointer = Ptr::<()>::new(request);
    let request_owner = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr() + 0x18)
    );
    e.mem.set_u32(request + 4, request_owner);
    typed_call!(
        crate::pathing::FAMILY,
        0x006d_cce0,
        crate::pathing::location::assign(e, crate::word_as(request + 8), crate::word_as(start))
    );
    typed_call!(
        crate::pathing::FAMILY,
        0x006d_cce0,
        crate::pathing::location::assign(e, crate::word_as(request + 0x30), crate::word_as(goal))
    );
    e.mem.set_u32(request, 2);
    let path_storage = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x18u32))
    )
    .into_ret()
    .u32();
    let path = if path_storage == 0 {
        0
    } else {
        typed_call!(
            crate::pathing::FAMILY,
            0x006c_b480,
            crate::pathing::builder_accessors::ray_cast_path_new(e, crate::word_as(path_storage))
        )
        .into_ret()
        .u32()
    };
    e.mem.set_u32(path, e.mem.u32(request));
    e.mem.set_u32(path + 4, 0);
    e.with_stack(8, |e, holders| {
        e.mem.set_u32(holders.addr(), request_pointer.addr());
        e.mem.set_u32(holders.addr() + 4, path);
        typed_call!(
            crate::ai::FAMILY,
            0x007c_b2e0,
            crate::ai::components::hitdata_update_array_reserve_slot(
                e,
                crate::word_as(this.addr() + 0x40),
                crate::word_as(holders.addr())
            )
        );
        typed_call!(
            crate::ai::FAMILY,
            0x007c_b2e0,
            crate::ai::components::hitdata_update_array_reserve_slot(
                e,
                crate::word_as(this.addr() + 0x50),
                crate::word_as(holders.addr() + 4)
            )
        );
    });
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fba0,
        crate::dispatch::refs::unlock(e, crate::word_as(this.addr() + 0x20))
    );
    typed_call!(
        crate::scripts::FAMILY,
        0x0060_d4b0,
        crate::scripts::quest_state::stage_item_set_index(
            e,
            crate::word_as(this),
            crate::word_as(1u32)
        )
    );
    result
}

// Typed from 006ea780
/// The status of a ray cast with this navmesh mode and goal, or 0 for a new one with its path. The
/// game stores the mode inverted.
pub fn fn_006ea780(
    e: &mut Engine,
    this: Ptr,
    start: Ptr,
    goal: Ptr,
    result_out: u32,
    navmesh_mode: u8,
) -> i32 {
    let mut result = 0i32;
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, crate::word_as(this.addr() + 0x20), crate::word_as(0u32))
    );
    let path_kind = u32::from(navmesh_mode == 0);
    let mut next_index = 0u32;
    while next_index
        < typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, this.addr() + 0x50)
        )
    {
        let index = next_index;
        next_index = next_index.wrapping_add(1);
        let path_slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, this.addr() + 0x50, index)
        );
        let path = e.mem.u32(path_slot);
        if e.mem.u32(path) != path_kind {
            continue;
        }
        let request_slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, this.addr() + 0x40, index)
        );
        let request = e.mem.u32(request_slot);
        let tolerance = e.global::<f32>(0x0101_e2bc);
        if !typed_call!(
            crate::pathing::FAMILY,
            0x006d_eeb0,
            crate::pathing::location::within(
                e,
                crate::word_as(request + 0x30),
                crate::word_as(goal),
                crate::word_as(tolerance)
            )
        )
        .into_ret()
        .bool()
        {
            continue;
        }
        let path_slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, this.addr() + 0x50, index)
        );
        result = e.mem.u32(e.mem.u32(path_slot) + 4) as i32;
        match result {
            0 => {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006e_a330,
                    crate::pathing::task_messages::task_data_set_cancelled(e, crate::word_as(this))
                );
            }
            1 => {
                let result_slot = typed_call!(
                    leaf::FAMILY,
                    0x0087_7a30,
                    leaf::array_element(e, this.addr() + 0x50, index)
                );
                // The earlier PUSH of result_out survives the array accessor.
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_f940,
                    crate::pathing::path_arrays::copy_locations(
                        e,
                        crate::word_as(e.mem.u32(result_slot) + 8),
                        crate::word_as(result_out)
                    )
                );
            }
            2 => {}
            _ => result = 2,
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_fba0,
            crate::dispatch::refs::unlock(e, crate::word_as(this.addr() + 0x20))
        );
        return result;
    }

    let request_storage = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x68u32))
    )
    .into_ret()
    .u32();
    let request = if request_storage == 0 {
        0
    } else {
        typed_call!(
            crate::pathing::FAMILY,
            0x006c_b3a0,
            crate::pathing::builder_segments::ray_cast_request_new(
                e,
                crate::word_as(request_storage)
            )
        )
        .into_ret()
        .u32()
    };
    let request_pointer = Ptr::<()>::new(request);
    let request_owner = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr() + 0x18)
    );
    e.mem.set_u32(request + 4, request_owner);
    typed_call!(
        crate::pathing::FAMILY,
        0x006d_cce0,
        crate::pathing::location::assign(e, crate::word_as(request + 0x30), crate::word_as(goal))
    );
    typed_call!(
        crate::pathing::FAMILY,
        0x006c_f8a0,
        crate::pathing::path_arrays::copy_path_points(
            e,
            crate::word_as(start),
            crate::word_as(request + 0x58)
        )
    );
    e.mem.set_u32(request, path_kind);
    let path_storage = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x18u32))
    )
    .into_ret()
    .u32();
    let path = if path_storage == 0 {
        0
    } else {
        typed_call!(
            crate::pathing::FAMILY,
            0x006c_b480,
            crate::pathing::builder_accessors::ray_cast_path_new(e, crate::word_as(path_storage))
        )
        .into_ret()
        .u32()
    };
    e.mem.set_u32(path, e.mem.u32(request));
    e.mem.set_u32(path + 4, 0);
    e.with_stack(8, |e, holders| {
        e.mem.set_u32(holders.addr(), request_pointer.addr());
        e.mem.set_u32(holders.addr() + 4, path);
        typed_call!(
            crate::ai::FAMILY,
            0x007c_b2e0,
            crate::ai::components::hitdata_update_array_reserve_slot(
                e,
                crate::word_as(this.addr() + 0x40),
                crate::word_as(holders.addr())
            )
        );
        typed_call!(
            crate::ai::FAMILY,
            0x007c_b2e0,
            crate::ai::components::hitdata_update_array_reserve_slot(
                e,
                crate::word_as(this.addr() + 0x50),
                crate::word_as(holders.addr() + 4)
            )
        );
    });
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fba0,
        crate::dispatch::refs::unlock(e, crate::word_as(this.addr() + 0x20))
    );
    typed_call!(
        crate::scripts::FAMILY,
        0x0060_d4b0,
        crate::scripts::quest_state::stage_item_set_index(
            e,
            crate::word_as(this),
            crate::word_as(1u32)
        )
    );
    result
}

// Typed from 006eb9d0
/// `PathManager::BuildPath`: queues a copy of the request when both threading settings allow it,
/// else solves it now.
pub fn fn_006eb9d0(
    e: &mut Engine,
    this: Ptr,
    request: u32,
    listener: u32,
    asynchronous: u8,
) -> bool {
    e.with_stack(0x20, |e, locals| {
        let request_slot = locals.addr();
        let listener_slot = locals.addr() + 4;
        let request_copy = locals.addr() + 8;
        let listener_copy = locals.addr() + 12;
        let solution_slot = locals.addr() + 16;
        let message: Ptr = Ptr::new(locals.addr() + 20);
        e.mem.set_u32(request_slot, request);
        e.mem.set_u32(listener_slot, listener);
        let setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_8d60,
            crate::game_update::readers::setting_byte(e, crate::word_as(0x011d_77ccu32))
        )
        .into_ret()
        .u32();
        let accepted = if e.mem.u8(setting) != 0 && asynchronous != 0 {
            typed_call!(
                crate::pathing::FAMILY,
                0x006e_bf30,
                crate::pathing::path_holders::holder_copy(
                    e,
                    crate::word_as(listener_copy),
                    crate::word_as(listener_slot)
                )
            );
            typed_call!(
                crate::scene::FAMILY,
                0x0055_9a40,
                crate::scene::helpers::pointer_copy(
                    e,
                    crate::word_as(request_copy),
                    crate::word_as(request_slot)
                )
            );
            typed_call!(
                crate::pathing::FAMILY,
                0x006e_ac70,
                crate::pathing::path_messages::submit_task(
                    e,
                    crate::word_as(e.mem.u32(this.addr())),
                    crate::word_as(e.mem.u32(request_copy)),
                    crate::word_as(e.mem.u32(listener_copy))
                )
            )
            .into_ret()
            .bool()
        } else {
            let allocation = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(0x44u32))
            )
            .into_ret()
            .u32();
            let solution = if allocation == 0 {
                0
            } else {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006e_7650,
                    crate::pathing::search::cache_new(e, crate::word_as(allocation))
                )
                .addr()
            };
            typed_call!(
                crate::animation::FAMILY,
                0x0063_3c90,
                crate::animation::queued::pointer_init(
                    e,
                    crate::word_as(solution_slot),
                    crate::word_as(solution)
                )
            );
            let solution =
                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, solution_slot));
            let request = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, request_slot));
            let built = typed_call!(
                crate::pathing::FAMILY,
                0x006d_0900,
                crate::pathing::pathfind_solvers_a::solve_request(
                    e,
                    crate::word_as(request),
                    crate::word_as(solution)
                )
            )
            .into_ret()
            .bool();
            let listener =
                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, listener_slot));
            typed_call!(
                crate::pathing::FAMILY,
                0x006e_9c00,
                crate::pathing::task_messages::message_new(
                    e,
                    crate::word_as(message),
                    crate::word_as(u32::from(!built)),
                    crate::word_as(solution_slot)
                )
            );
            e.vcall(listener, 4, &args![message]);
            typed_call!(
                crate::pathing::FAMILY,
                0x0080_0190,
                crate::pathing::path_messages::actor_pathing_message_destruct(
                    e,
                    crate::word_as(message)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(solution_slot))
            );
            true
        };
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(request_slot))
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006e_bf90,
            crate::pathing::path_holders::holder_drop(e, crate::word_as(listener_slot))
        );
        accepted
    })
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x006e_9fc0, pathing_task_data_process(Ptr)),
        entry!(0x006e_a510, fn_006ea510(Ptr, Ptr, Ptr, u32) -> i32),
        entry!(0x006e_a780, fn_006ea780(Ptr, Ptr, Ptr, u32, u8) -> i32),
        entry!(0x006e_b9d0, fn_006eb9d0(Ptr, u32, u32, u8) -> bool),
    ]
}
