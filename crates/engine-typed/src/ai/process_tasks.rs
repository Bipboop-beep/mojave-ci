use engine_core::{args, entry, AbiFn, Engine, Ptr};

use super::components::{
    component_controller_state, component_detection_state, component_is_actor,
};

fn component_set_head_track_slot(e: &mut Engine, this: Ptr, index: u32, target: u32) {
    const HEAD_TRACKING_TARGETS: u32 = 0x3f8;
    const VALUE: u32 = 4;
    const HEAD_TRACKING_TARGET_FLAGS: u32 = 0x410;
    let base = this.addr();
    e.mem
        .set_u32((base + HEAD_TRACKING_TARGETS) + VALUE * index, target);
    if target != 0 {
        e.mem.set_u8((base + HEAD_TRACKING_TARGET_FLAGS) + index, 1);
        e.inline_helper().call(0x0090_14d0, &args![this]);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4db0, crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(target), 1u8); words target, 1u32);
    } else {
        e.mem.set_u8((base + HEAD_TRACKING_TARGET_FLAGS) + index, 0);
    }
}

pub(super) fn component_setting_float(e: &mut Engine, setting: u32) -> f32 {
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    e.mem.f32(value)
}

fn component_clear_head_track_slot(e: &mut Engine, this: Ptr, index: u32, restore_default: bool) {
    const HEAD_TRACKING_TARGETS: u32 = 0x3f8;
    const VALUE: u32 = 4;
    const HEAD_TRACKING_TARGET_FLAGS: u32 = 0x410;
    const RECORD: u32 = 0x011c_dbb8;
    const SLOT: u32 = 0x268;
    let base = this.addr();
    let old = e.mem.u32((base + HEAD_TRACKING_TARGETS) + VALUE * index);
    e.mem
        .set_u32((base + HEAD_TRACKING_TARGETS) + VALUE * index, 0);
    e.mem.set_u8((base + HEAD_TRACKING_TARGET_FLAGS) + index, 0);
    if restore_default {
        e.mem.set_u32(base + HEAD_TRACKING_TARGETS, old);
        let delay = component_setting_float(e, RECORD);
        e.vcall(base, SLOT, &args![delay]);
    } else {
        e.inline_helper().call(0x0090_14d0, &args![this]);
    }
}

fn component_form_id_of(e: &mut Engine, object: u32) -> u32 {
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, object)
    )
}

pub(super) fn component_cast_form_to(e: &mut Engine, object: u32, target: u32) -> u32 {
    const TYPE_TES_FORM: u32 = 0x0118_3108;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(target),
            0u32
        )
    )
}

// Typed from 006f2290
pub fn bs_simple_array_tes_object_weap_set_size(e: &mut Engine, this: Ptr, size: u32, shrink: u8) {
    const I_RESERVED_SIZE: u32 = 0xc;
    const SLOT: u32 = 4;
    const P_BUFFER: u32 = 4;
    const I_SIZE: u32 = 8;
    const STRIDE: u32 = 4;
    const SHIFT: u32 = 2;
    if size == 0 {
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), crate::word_as(u32::from(shrink))); words this, u32::from(shrink));
    } else {
        if size > e.mem.u32(this.byte_add(I_RESERVED_SIZE).addr()) {
            if e.mem.u32(this.byte_add(I_RESERVED_SIZE).addr()) == 0 {
                let buffer = e.vcall(this.addr(), SLOT, &args![size]).u32();
                e.mem.set_u32(this.byte_add(P_BUFFER).addr(), buffer);
                e.mem.set_u32(this.byte_add(I_RESERVED_SIZE).addr(), size);
            } else {
                let used = e.mem.u32(this.byte_add(I_SIZE).addr());
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_fc00,
                    crate::extra_data::arrays::reallocate_buffer(
                        e,
                        crate::word_as(this),
                        crate::word_as(size),
                        crate::word_as(used)
                    )
                );
                e.mem.set_u32(this.byte_add(I_RESERVED_SIZE).addr(), size);
            }
            let used = e.mem.u32(this.byte_add(I_SIZE).addr());
            let start = e
                .mem
                .u32(this.byte_add(P_BUFFER).addr())
                .wrapping_add(used.wrapping_mul(STRIDE));
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0072_6bf0,
                crate::interface::small_units::fn_00726bf0(
                    e,
                    crate::word_as(this),
                    crate::word_as(start),
                    crate::word_as(size.wrapping_sub(used))
                )
            );
            e.mem.set_u32(this.byte_add(I_SIZE).addr(), size);
        } else {
            if size < e.mem.u32(this.byte_add(I_SIZE).addr()) {
                let used = e.mem.u32(this.byte_add(I_SIZE).addr());
                let start = e
                    .mem
                    .u32(this.byte_add(P_BUFFER).addr())
                    .wrapping_add(size.wrapping_mul(STRIDE));
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0072_ba80,
                    crate::interface::fields::recipemenu_empty_callback(
                        e,
                        crate::word_as(this),
                        crate::word_as(start),
                        crate::word_as(used.wrapping_sub(size))
                    )
                );
                e.mem.set_u32(this.byte_add(I_SIZE).addr(), size);
                if (shrink != 0)
                    && (size <= (e.mem.u32(this.byte_add(I_RESERVED_SIZE).addr()) >> SHIFT))
                {
                    engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0042_fc00,
                        crate::extra_data::arrays::reallocate_buffer(
                            e,
                            crate::word_as(this),
                            crate::word_as(size),
                            crate::word_as(size)
                        )
                    );
                    e.mem.set_u32(this.byte_add(I_RESERVED_SIZE).addr(), size);
                }
            } else {
                let used = e.mem.u32(this.byte_add(I_SIZE).addr());
                let start = e
                    .mem
                    .u32(this.byte_add(P_BUFFER).addr())
                    .wrapping_add(used.wrapping_mul(STRIDE));
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0072_6bf0,
                    crate::interface::small_units::fn_00726bf0(
                        e,
                        crate::word_as(this),
                        crate::word_as(start),
                        crate::word_as(size.wrapping_sub(used))
                    )
                );
                e.mem.set_u32(this.byte_add(I_SIZE).addr(), size);
            }
        }
    }
}

// Typed from 00844520
pub fn update_allocator_deallocate(e: &mut Engine, this: Ptr, item: u32) {
    const FRAME_BYTES: u32 = 8;
    const ITEM_VALUE: u32 = 8;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    e.with_stack(FRAME_BYTES, |e, value| {
        engine_core::typed_call!(
            super::FAMILY,
            0x0084_4560,
            super::lifecycle::construct(e, crate::word_as(value), 0u32)
        );
        let first = e.mem.u32(value.addr());
        e.mem.set_u32(item + ITEM_VALUE, first);
        let second = e.mem.u32(value.addr() + FIELD_4);
        e.mem.set_u32((item + ITEM_VALUE) + FIELD_4, second);
    });
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_8310,
        crate::pathing::search::free_item(
            e,
            crate::word_as(this.addr() + FIELD_C),
            crate::word_as(item)
        )
    );
}

// Typed from 0084b5c0
pub fn bs_simple_array_set_reserved_size(e: &mut Engine, this: Ptr, new_size: u32) {
    const I_RESERVED_SIZE: u32 = 0xc;
    const I_SIZE: u32 = 8;
    const P_BUFFER: u32 = 4;
    const STRIDE: u32 = 4;
    if new_size == e.mem.u32(this.byte_add(I_RESERVED_SIZE).addr()) {
        return;
    }
    let size = e.mem.u32(this.byte_add(I_SIZE).addr());
    if new_size < size {
        let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
        let first = buffer.wrapping_add(new_size.wrapping_mul(STRIDE));
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_ba80,
            crate::interface::fields::recipemenu_empty_callback(
                e,
                crate::word_as(this),
                crate::word_as(first),
                crate::word_as(size - new_size)
            )
        );
        e.mem.set_u32(this.byte_add(I_SIZE).addr(), new_size);
    }
    let size = e.mem.u32(this.byte_add(I_SIZE).addr());
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_fc00,
        crate::extra_data::arrays::reallocate_buffer(
            e,
            crate::word_as(this),
            crate::word_as(new_size),
            crate::word_as(size)
        )
    );
    e.mem
        .set_u32(this.byte_add(I_RESERVED_SIZE).addr(), new_size);
}

// Typed from 0087d600
pub fn initialize_count(e: &mut Engine, this: Ptr, result: Ptr) -> Ptr {
    const COUNT: u32 = 3;
    const FIELD_160: u32 = 0x160;
    const VALUE: u32 = 4;
    for i in 0..COUNT {
        let word = e.mem.u32((this.addr() + FIELD_160) + VALUE * i);
        e.mem.set_u32(result.addr() + VALUE * i, word);
    }
    result
}

// Typed from 008c74b0
pub fn ailineartaskthreadmanager_release(e: &mut Engine, this: Ptr) {
    const B_KILL_THREAD: u32 = 0x48;
    const FIELD_30: u32 = 0x30;
    e.mem
        .set_u8(this.byte_add(B_KILL_THREAD).addr(), u8::from(true));
    e.call(0x0044_2550, &args![this.addr() + FIELD_30]);
}

// Typed from 008c74d0
pub fn ai_linear_task_thread_manager_add_thread(
    e: &mut Engine,
    this: Ptr,
    index: i32,
    processor: u32,
    task: u32,
    name: Ptr,
    stack_size: u32,
) {
    const LIMIT: i32 = 2;
    const STRIDE: u32 = 4;
    const ARGUMENT: u32 = 0x78;
    const FRAME_BYTES: u32 = 0x104;
    const ARGUMENT_2: u32 = 0x104;
    const DEFAULT_NAME_FORMAT: u32 = 0x0108_5664;
    if index >= LIMIT {
        return;
    }
    let slot = {
        let thread_slot_index = u32::from_ne_bytes(index.to_ne_bytes());
        this.addr()
            .wrapping_add(thread_slot_index.wrapping_mul(STRIDE))
    };
    if e.mem.u32(slot) != 0 {
        return;
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    let thread = if block == 0 {
        Ptr::<()>::NULL
    } else {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            super::FAMILY,
            0x008c_7630,
            super::operations::ai_linear_task_thread_construct(
                e,
                crate::word_as(Ptr::<()>::new(block)),
                crate::word_as(task)
            )
        ))
        .ptr::<()>()
    };
    e.mem.set_u32(slot, thread.addr());
    let thread = e.mem.u32(slot);
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_6430,
        crate::bs_core::bsthread_xenon::bs_thread_initialize(
            e,
            crate::word_as(thread),
            crate::word_as(stack_size),
            crate::word_as(name),
            crate::word_as(0u32)
        )
    );
    let thread = e.mem.u32(slot);
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_6550,
        crate::bs_core::bsthread_xenon::bs_thread_set_thread_processor(
            e,
            crate::word_as(thread),
            crate::word_as(processor)
        )
    );
    let thread = e.mem.u32(slot);
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_6560,
        crate::bs_core::bsthread_xenon::bs_thread_set_thread_priority(
            e,
            crate::word_as(thread),
            crate::word_as(0u32)
        )
    );
    if name.is_null() {
        e.with_stack(FRAME_BYTES, |e, buffer| {
            e.call(
                0x0040_6d00,
                &args![buffer, ARGUMENT_2, DEFAULT_NAME_FORMAT, index],
            );
            let thread = e.mem.u32(slot);
            engine_core::typed_call!(
                crate::bs_core::FAMILY,
                0x00aa_6540,
                crate::bs_core::bsthread_xenon::bs_thread_set_name(
                    e,
                    crate::word_as(thread),
                    crate::word_as(buffer)
                )
            );
        });
    }
}

// Typed from 008c76a0
pub fn bs_linear_task_thread_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const BS_LINEAR_TASK_THREAD_VTABLE: u32 = 0x0108_56a0;
    const FIELD_30: u32 = 0x30;
    const FIELD_3C: u32 = 0x3c;
    const B_KILL_THREAD: u32 = 0x48;
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_6360,
        crate::bs_core::bsthread_xenon::bs_thread_bs_thread(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), BS_LINEAR_TASK_THREAD_VTABLE);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_d3b0,
        crate::interface::lifecycle::loadingmenu_construct(
            e,
            crate::word_as(this.addr() + FIELD_30)
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_d3b0,
        crate::interface::lifecycle::loadingmenu_construct(
            e,
            crate::word_as(this.addr() + FIELD_3C)
        )
    );
    e.mem
        .set_u8(this.byte_add(B_KILL_THREAD).addr(), u8::from(false));
    this
}

// Typed from 008c8910
pub fn animation_task_data_handle_mob_message(e: &mut Engine, _this: Ptr, mob: Ptr) {
    const ACTOR_PROCESS_ME: u32 = 0xbc;
    const SLOT: u32 = 0x268;
    if (!mob.is_null()) && component_is_actor(e, mob) {
        if (e.mem.u8(mob.addr() + ACTOR_PROCESS_ME)) != 0 {
            e.vcall(mob.addr(), SLOT, &args![0.0f32]);
        }
    } else {
        if (!mob.is_null()) && (crate::forms::unplaced_a_005::read_byte_81(e, mob) != 0) {
            e.vcall(mob.addr(), SLOT, &args![0.0f32]);
        }
    }
}

// Typed from 008c9a80
pub fn ai_task_queue_enqueue(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD_40: u32 = 0x40;
    const LIMIT: i32 = 0xa;
    const FIELD_44: u32 = 0x44;
    const STEP: i32 = 0xa;
    const FIELD_18: u32 = 0x18;
    const STRIDE: u32 = 4;
    let count = e.mem.i32(this.addr() + FIELD_40);
    if count < LIMIT {
        let mut index = (e.mem.i32(this.addr() + FIELD_44)).wrapping_add(count);
        if index >= LIMIT {
            index = index.wrapping_sub(STEP);
        }
        e.mem.set_u32(
            (this.addr() + FIELD_18) + (u32::from_ne_bytes(index.to_ne_bytes()) * STRIDE),
            value,
        );
        e.mem.set_i32(this.addr() + FIELD_40, count.wrapping_add(1));
    }
}

// Typed from 008c9f70
pub fn ai_task_thread_manager_release_semaphores(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const STRIDE: u32 = 4;
    let count = e.mem.i32(this.addr() + FIELD_C);
    for index in 0..u32::from_ne_bytes(count.max(0).to_ne_bytes()) {
        let thread = Ptr::<()>::new(e.mem.u32(this.addr() + index * STRIDE));
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x008c_9fb0,
            crate::dispatch::forward::ai_task_thread_release_semaphore(e, crate::word_as(thread))
        );
    }
}

// Typed from 008c9fd0
pub fn ai_task_thread_manager_wake_threads(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const STRIDE: u32 = 4;
    let count = e.mem.i32(this.addr() + FIELD_C);
    for index in 0..u32::from_ne_bytes(count.max(0).to_ne_bytes()) {
        let thread = e.mem.u32(this.addr() + index * STRIDE);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x008c_7490,
            crate::dispatch::forward::ailineartaskthreadmanager_forward_to_member_semaphore_wait(
                e,
                crate::word_as(thread)
            )
        );
    }
}

// Typed from 008ca2e0
pub fn ai_task_manager_release_semaphore(e: &mut Engine, threads: Ptr, index: u32) {
    const STRIDE: u32 = 4;
    let thread = Ptr::<()>::new(e.mem.u32(threads.addr() + (index * STRIDE)));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x008c_9fb0,
        crate::dispatch::forward::ai_task_thread_release_semaphore(e, crate::word_as(thread))
    );
}

// Typed from 008ca330
pub fn ai_task_manager_signal_semaphore(e: &mut Engine, threads: Ptr, index: u32) {
    const STRIDE: u32 = 4;
    let thread = e.mem.u32(threads.addr() + (index * STRIDE));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x008c_7490,
        crate::dispatch::forward::ailineartaskthreadmanager_forward_to_member_semaphore_wait(
            e,
            crate::word_as(thread)
        )
    );
}

// Typed from 008ca480
pub fn common_message_queue_destructor(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0108_5844;
    const FRAME_BYTES: u32 = 0xc;
    e.mem.set_u32(this.addr(), RECORD);
    e.with_stack(FRAME_BYTES, |e, msg| {
        engine_core::typed_call!(
            super::FAMILY,
            0x008c_8190,
            super::lifecycle::aitaskmanager_initialize(e, crate::word_as(msg))
        );
        while engine_core::typed_call!(
            crate::ai::FAMILY,
            0x006e_c390,
            crate::ai::combat_behavior::bst_common_message_queue_actor_pathing_message_try_pop(
                e,
                crate::word_as(this),
                crate::word_as(msg)
            )
        ) {}
    });
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_a500,
        super::lifecycle::message_queue_destructor(e, crate::word_as(this))
    );
}

// Typed from 008ca620
pub fn mobile_message_queue_do_try_pop(e: &mut Engine, this: Ptr, out: Ptr) -> bool {
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FRAME_BYTES: u32 = 4;
    let node = e.mem.u32(this.addr() + FIELD_C);
    if node == 0 {
        return false;
    }
    let source = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, node)
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_aa70,
        super::run_008caa70::copy_three_words(e, crate::word_as(out), crate::word_as(source))
    );
    let next = e.mem.u32(node + FIELD_C);
    e.mem.set_u32(this.addr() + FIELD_C, next);
    let pool = Ptr::<()>::new(e.mem.u32(this.addr() + FIELD_8));
    e.with_stack(FRAME_BYTES, |e, holder| {
        e.mem.set_u32(holder.addr(), node);
        engine_core::typed_call!(
            super::FAMILY,
            0x008c_a770,
            super::operations::message_pool_release_node(
                e,
                crate::word_as(pool),
                crate::word_as(holder)
            )
        );
    });
    true
}

// Typed from 008d1820
pub fn init_camera_shake(e: &mut Engine) {
    const FRAME_BYTES: u32 = 0x108;
    const FIELD_4: u32 = 4;
    const SHAKE_MODEL: u32 = 0x011d_fecc;
    const ARGUMENT: u32 = 0x104;
    const MODEL_PATH_FORMAT: u32 = 0x0108_6900;
    const MESHES: u32 = 0x0101_dccc;
    const MODEL_LOADER: u32 = 0x011c_3b3c;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let temporary = frame.addr();
        let path = frame.addr() + FIELD_4;
        e.mem.set_u32(SHAKE_MODEL, 0u32);
        e.call(
            0x0040_6d00,
            &args![path, ARGUMENT, MODEL_PATH_FORMAT, MESHES],
        );
        let exists = e
            .call(0x0045_6a20, &args![path, 0u32, 0u32, u32::MAX])
            .u32();
        if exists != 0 {
            let loader = e.mem.u32(MODEL_LOADER);
            let model = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_7080,
                crate::cell_refs::model_requests::model_loader_load_file(
                    e,
                    crate::word_as(loader),
                    crate::word_as(path),
                    crate::word_as(0u32),
                    crate::word_as(1u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            ; words loader, path, 0u32, 1u32, 0u32, 0u32, 0u32))
            .u32();
            e.mem.set_u32(SHAKE_MODEL, model);
            let made = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_8170,
                crate::cell_refs::methods::fixed_string_construct(
                    e,
                    crate::word_as(temporary),
                    crate::word_as(path)
                )
            )
            .addr();
            let model = e.mem.u32(SHAKE_MODEL);
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(model), crate::word_as(made)); registers model, made);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_81b0,
                crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(temporary))
            );
        }
    });
}

// Typed from 008d6af0
pub fn ni_pointer_destruct(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0108_2cc0;
    const SPHERE: u32 = 0xa0;
    const BOUND: u32 = 0x9c;
    const NODE: u32 = 0x98;
    const FIELD_8: u32 = 8;
    let object = this.addr();
    e.mem.set_u32(object, RECORD);
    for member in [SPHERE, BOUND, NODE] {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(object + member),
                engine_core::Ptr::new(0)
            )
        );
    }
    for member in [SPHERE, BOUND, NODE] {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(object + member))
        );
    }
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0087_2f30,
        crate::main_unit::main_p2::fn_00872f30(e, crate::word_as(object + FIELD_8))
    );
}

// Typed from 008d7070
pub fn detection_state_save_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const E_DETECTION_LEVEL: u32 = 4;
    const FRAME_BYTES: u32 = 4;
    const FIELD_8: u32 = 8;
    const ARGUMENT: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const ARGUMENT_2: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    const FIELD_1E: u32 = 0x1e;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_1D: u32 = 0x1d;
    const FIELD_20: u32 = 0x20;
    const FIELD_1F: u32 = 0x1f;
    let actor = Ptr::<()>::new(e.mem.u32(this.addr()));
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(actor), 0u32)
    );
    let level = e
        .mem
        .i32(this.byte_add(E_DETECTION_LEVEL).addr())
        .to_le_bytes()[0];
    e.with_stack(FRAME_BYTES, |e, local| {
        e.mem.set_u8(local.addr(), level);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(local),
                1u32,
                0u32
            )
        );
    });
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + FIELD_8),
            crate::word_as(ARGUMENT),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + FIELD_C),
            crate::word_as(ARGUMENT_2),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5f90,
        crate::ai::combat_procedures::combat_time_stamp_save_game(
            e,
            crate::word_as(this.addr() + FIELD_18),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + FIELD_1E),
            1u32,
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + FIELD_1C),
            1u32,
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + FIELD_1D),
            1u32,
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + FIELD_20),
            crate::word_as(ARGUMENT),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + FIELD_1F),
            1u32,
            0u32
        )
    );
}

// Typed from 008d7140
pub fn detection_state_load_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const E_DETECTION_LEVEL: u32 = 4;
    const FIELD_8: u32 = 8;
    const ARGUMENT: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const ARGUMENT_2: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    const FIELD_1E: u32 = 0x1e;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_1D: u32 = 0x1d;
    const FIELD_20: u32 = 0x20;
    const SLOT: u32 = 0;
    const LIMIT: u8 = 8;
    const FIELD_1F: u32 = 0x1f;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(this)
        )
    );
    let level = e.with_stack(FRAME_BYTES, |e, local| {
        e.mem.set_u8(local.addr(), 0);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(local),
                1u32
            )
        );
        e.mem.u8(local.addr())
    });
    e.mem.set_i32(
        this.byte_add(E_DETECTION_LEVEL).addr(),
        i32::from(i8::from_ne_bytes(level.to_ne_bytes())),
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + FIELD_8),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + FIELD_C),
            crate::word_as(ARGUMENT_2)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5ff0,
        crate::ai::combat_procedures::combat_time_stamp_load_game(
            e,
            crate::word_as(this.addr() + FIELD_18),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + FIELD_1E),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + FIELD_1C),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + FIELD_1D),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + FIELD_20),
            crate::word_as(ARGUMENT)
        )
    );
    let version = e.vcall(buffer.addr(), SLOT, &args![]).u32().to_le_bytes()[0];
    if version >= LIMIT {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(this.addr() + FIELD_1F),
                1u32
            )
        );
    }
}

// Typed from 008d84a0
pub fn middle_high_process_set_char_controller(e: &mut Engine, this: Ptr, value: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const CHAR_CONTROLLER_OFFSET: u32 = 0x138;
    e.with_stack(FRAME_BYTES, |e, temporary| {
        e.mem.set_u32(temporary.addr(), value.addr());
        engine_core::typed_call!(
            super::FAMILY,
            0x006e_5cc0,
            super::movement::ni_pointer_assign(
                e,
                crate::word_as(this.addr() + CHAR_CONTROLLER_OFFSET),
                crate::word_as(temporary)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(temporary))
        );
    });
}

// Typed from 008d8ba0
pub fn middle_high_process_clear_current_furniture(e: &mut Engine, this: Ptr, furniture: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const FIELD_D0: u32 = 0xd0;
    const FIELD_140: u32 = 0x140;
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), furniture.addr());
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5330,
            crate::ai::combat_behavior::remove_list_item_by_pointer(
                e,
                crate::word_as(this.byte_add(FIELD_D0)),
                crate::word_as(slot)
            )
        );
    });
    if (e.mem.u32(this.addr() + FIELD_140)) == furniture.addr() {
        e.mem.set_u32(this.addr() + FIELD_140, 0);
    }
}

// Typed from 008d8c60
pub fn high_process_remove_spoken_to_actor(e: &mut Engine, this: Ptr, actor: Ptr) {
    const P_LAST_SPOKE_TO_LIST: u32 = 0x264;
    const FRAME_BYTES: u32 = 4;
    let list = Ptr::<()>::new(e.mem.u32(this.byte_add(P_LAST_SPOKE_TO_LIST).addr()));
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), actor.addr());
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5330,
            crate::ai::combat_behavior::remove_list_item_by_pointer(
                e,
                crate::word_as(list),
                crate::word_as(slot)
            )
        );
    });
}

// Typed from 008d8ea0
pub fn high_process_set_sound_handle(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    handle_0: u32,
    handle_1: u32,
    handle_2: u32,
) {
    const STRIDE: u32 = 0xc;
    const STEP: u32 = 0x314;
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    let slot = this
        .addr()
        .wrapping_add(index.wrapping_mul(STRIDE))
        .wrapping_add(STEP);
    e.with_stack(FRAME_BYTES, |e, copy| {
        e.mem.set_u32(copy.addr(), handle_0);
        e.mem.set_u32(copy.addr() + FIELD_4, handle_1);
        e.mem.set_u32(copy.addr() + FIELD_8, handle_2);
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8900,
            crate::extra_data::access::sound_handle_copy(
                e,
                crate::word_as(slot),
                crate::word_as(copy)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(copy))
        );
    });
}

// Typed from 008da1a0
pub fn highprocess_clear(e: &mut Engine, this: Ptr, actor: Ptr) {
    const P_BONE_LOD: u32 = 0x2e4;
    const RECORD: u32 = 0x0120_31b8;
    e.mem
        .set_u32(this.byte_add(P_BONE_LOD).addr(), (Ptr::<()>::NULL).addr());
    let model = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(actor))
    )
    .addr();
    if model == 0 {
        return;
    }
    let global_word = engine_core::typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_1550,
        crate::refr_3d::set_3d::fn_00571550(e)
    );
    let root = engine_core::typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_1530,
        crate::refr_3d::set_3d::fn_00571530(
            e,
            crate::word_as(actor),
            crate::word_as(model),
            crate::word_as(global_word)
        )
    );
    if root == 0 {
        return;
    }
    let mut node = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b230,
        crate::dispatch::scene::first_controller(e, crate::word_as(root))
    )
    .addr();
    while node != 0 {
        if engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0045_bad0,
            crate::multibound::getters::is_exactly(e, crate::word_as(RECORD), crate::word_as(node))
        ) {
            e.mem.set_u32(
                this.byte_add(P_BONE_LOD).addr(),
                (Ptr::<()>::new(node)).addr(),
            );
            return;
        }
        node = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_8a90,
            crate::dispatch::scene::next_controller(e, crate::word_as(node))
        );
    }
}

// Typed from 008e3ea0
pub fn highprocess_test_reference_flag_4000(e: &mut Engine, reference: Ptr) -> bool {
    const LIMIT: i32 = 0x1c;
    const FRAME_BYTES: u32 = 4;
    const REFERENCE_LIST: u32 = 0x011e_025c;
    if reference.is_null() {
        return false;
    }
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_0d80,
        engine_core::typed::leaf::form_flag_20(e, reference)
    )) || engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_77c0,
        crate::game_update::changes::form_temporary(e, crate::word_as(reference))
    ) {
        return false;
    }
    let form = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, reference)
    );
    if (engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).i32() == LIMIT)
        && (engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_8e50, crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(e, crate::word_as(reference))) != 0)
    {
        e.with_stack(FRAME_BYTES, |e, slot| {
            e.mem.set_u32(slot.addr(), reference.addr());
            crate::forms::unplaced_a_005::prepend(e, REFERENCE_LIST, slot);
        });
    }
    false
}

// Typed from 008e5100
/// Constructs a `bhkBoxShape` with the half extents and counts it.
pub fn bhk_box_shape_construct(e: &mut Engine, this: Ptr, half_extents: Ptr) -> Ptr {
    const RECORD: u32 = 0x0103_093c;
    const BOX_SHAPE_COUNT: u32 = 0x0126_825c;
    const FRAME_BYTES: u32 = 0x18;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0056_e690,
        crate::forms::unplaced_a_005::creature_notes_misc::bhk_convex_shape_construct(
            e,
            crate::word_as(this)
        )
    );
    e.mem.set_u32(this.addr(), RECORD);
    let count = e.mem.u32(BOX_SHAPE_COUNT);
    e.mem.set_u32(BOX_SHAPE_COUNT, count.wrapping_add(1));
    e.with_stack(FRAME_BYTES, |e, vector| {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, vector)
        );
        let vector = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(
                e,
                crate::word_as(vector),
                crate::word_as(half_extents)
            )
        )
        .addr();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_e810,
            crate::cell_refs::reference_lifecycle::tesobjectrefr_invoke_frame_bytes(
                e,
                crate::word_as(this),
                crate::word_as(vector)
            )
        );
    });
    this
}

// Typed from 008e5620
pub fn ni_point3_initialize(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const FRAME_BYTES: u32 = 0xc;
    const COUNT: u32 = 3;
    const STRIDE: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, point| {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, point)
        );
        let vector = engine_core::typed_call!(
            super::FAMILY,
            0x008e_5670,
            super::methods::highprocess_query_actor_character_controller(e, crate::word_as(this))
        );
        let converted = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8620,
            crate::cell_refs::tes_p2::fn_00458620(e, crate::word_as(point), crate::word_as(vector))
        )
        .addr();
        for word in 0..COUNT {
            let value = e.mem.u32(converted + word * STRIDE);
            e.mem.set_u32(out.addr() + word * STRIDE, value);
        }
    });
    out
}

// Typed from 008ed400
pub fn high_process_add_talkedto_actor(e: &mut Engine, this: Ptr, actor: Ptr) {
    const P_LAST_SPOKE_TO_LIST: u32 = 0x264;
    const FRAME_BYTES: u32 = 4;
    let list = Ptr::<()>::new(e.mem.u32(this.byte_add(P_LAST_SPOKE_TO_LIST).addr()));
    e.with_stack(FRAME_BYTES, |e, holder| {
        e.mem.set_u32(holder.addr(), actor.addr());
        crate::forms::unplaced_a_005::prepend(e, list, holder);
    });
}

// Typed from 008eedf0
pub fn high_process_set_current_process_anim_idle_loaded(
    e: &mut Engine,
    this: Ptr,
    animation: Ptr,
    model: Ptr,
) {
    const FIELD_354: u32 = 0x354;
    const FIELD_358: u32 = 0x358;
    const FIELD_35C: u32 = 0x35c;
    const FIELD_360: u32 = 0x360;
    let base = this.addr();
    if animation.is_null() && model.is_null() {
        engine_core::typed_call!(
            super::FAMILY,
            0x006e_5cc0,
            super::movement::ni_pointer_assign(
                e,
                crate::word_as(base + FIELD_354),
                crate::word_as(base + FIELD_358)
            )
        );
        engine_core::typed_call!(
            super::FAMILY,
            0x0090_52e0,
            super::methods::highprocess_initialize(
                e,
                crate::word_as(base + FIELD_35C),
                crate::word_as(base + FIELD_360)
            )
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(base + FIELD_358),
                crate::word_as(animation)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_b070,
            crate::cell_refs::operations::modelloader_initialize(
                e,
                crate::word_as(base + FIELD_360),
                crate::word_as(model)
            )
        );
    } else {
        if ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, base + FIELD_354)
        )) != 0)
            && (!animation.is_null())
        {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(base + FIELD_358),
                    crate::word_as(animation)
                )
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_b070,
                crate::cell_refs::operations::modelloader_initialize(
                    e,
                    crate::word_as(base + FIELD_360),
                    crate::word_as(model)
                )
            );
        } else {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(base + FIELD_354),
                    crate::word_as(animation)
                )
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_b070,
                crate::cell_refs::operations::modelloader_initialize(
                    e,
                    crate::word_as(base + FIELD_35C),
                    crate::word_as(model)
                )
            );
        }
    }
}

// Typed from 008f6120
pub fn start_combat_states_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_9: u32 = 9;
    const FIELD_A: u32 = 0xa;
    const FIELD_B: u32 = 0xb;
    const FIELD_C: u32 = 0xc;
    const FIELD_D: u32 = 0xd;
    const FIELD_10: u32 = 0x10;
    let base = this.addr();
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base + FIELD_4, 0);
    for offset in [FIELD_8, FIELD_9, FIELD_A, FIELD_B, FIELD_C, FIELD_D] {
        e.mem.set_u8(base + offset, 0);
    }
    e.mem.set_u32(base + FIELD_10, 0);
    this
}

// Typed from 008f6930
pub fn high_process_get_line_sighton_actor(
    e: &mut Engine,
    this: Ptr,
    _unused_0: u32,
    actor: u32,
    which: u32,
    use_360_view: u8,
) -> u8 {
    const FIELD_1E: u32 = 0x1e;
    const FIELD_1C: u32 = 0x1c;
    let state = component_detection_state(e, this, actor, which);
    if state == 0 {
        0
    } else {
        if use_360_view == 0 {
            e.mem.u8(state + FIELD_1E)
        } else {
            e.mem.u8(state + FIELD_1C)
        }
    }
}

// Typed from 008f6ea0
pub fn high_process_set_last_seen_location(e: &mut Engine, this: Ptr) {
    const TARGET: u32 = 0x40;
    const SLOT: u32 = 0x1f4;
    const COUNT: u32 = 3;
    const VALUE: u32 = 4;
    const LAST_SEEN_POSITION: u32 = 0xfc;
    let target = e.mem.u32(this.addr() + TARGET);
    if target != 0 {
        let location = e.vcall(target, SLOT, &args![]).u32();
        for word in 0..COUNT {
            let value = e.mem.u32(location + VALUE * word);
            e.mem
                .set_u32((this.addr() + LAST_SEEN_POSITION) + VALUE * word, value);
        }
    }
}

// Typed from 008fc210
pub fn high_process_revert(e: &mut Engine, this: Ptr, a: u32, actor: Ptr) {
    const SLOT: u32 = 0x100;
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const FIELD_428: u32 = 0x428;
    const FIELD_364: u32 = 0x364;
    const FIELD_3AC: u32 = 0x3ac;
    const FIELD_3B0: u32 = 0x3b0;
    const FIELD_2D0: u32 = 0x2d0;
    const FIELD_2C6: u32 = 0x2c6;
    const FIELD_B4: u32 = 0xb4;
    const FIELD_310: u32 = 0x310;
    const FIELD_32C: u32 = 0x32c;
    const FIELD_330: u32 = 0x330;
    const FIELD_340: u32 = 0x340;
    const FIELD_349: u32 = 0x349;
    const FIELD_368: u32 = 0x368;
    const FIELD_374: u32 = 0x374;
    const FIELD_34C: u32 = 0x34c;
    const FIELD_338: u32 = 0x338;
    const FIELD_2E0: u32 = 0x2e0;
    const FIELD_2BC: u32 = 0x2bc;
    const FIELD_2B8: u32 = 0x2b8;
    const FIELD_2C0: u32 = 0x2c0;
    const FIELD_2C2: u32 = 0x2c2;
    const FIELD_2C4: u32 = 0x2c4;
    const DEFAULT_BREATH_TIMER: u32 = 0x0101_7868;
    const FIELD_33C: u32 = 0x33c;
    const FIELD_2A8: u32 = 0x2a8;
    const FIELD_2D8: u32 = 0x2d8;
    const FIELD_344: u32 = 0x344;
    const FIELD_2DC: u32 = 0x2dc;
    const FIELD_375: u32 = 0x375;
    const FIELD_378: u32 = 0x378;
    const FIELD_37C: u32 = 0x37c;
    const FIELD_384: u32 = 0x384;
    const FIELD_388: u32 = 0x388;
    const FIELD_39C: u32 = 0x39c;
    const FIELD_3A0: u32 = 0x3a0;
    const FIELD_3A4: u32 = 0x3a4;
    const FIELD_3A8: u32 = 0x3a8;
    const FIELD_3B8: u32 = 0x3b8;
    const FIELD_3B9: u32 = 0x3b9;
    const FIELD_3D0: u32 = 0x3d0;
    const FIELD_3CC: u32 = 0x3cc;
    const FIELD_3D1: u32 = 0x3d1;
    const COUNT: u32 = 6;
    const FIELD_3F8: u32 = 0x3f8;
    const VALUE: u32 = 4;
    const FIELD_410: u32 = 0x410;
    const FIELD_41C: u32 = 0x41c;
    const FIELD_420: u32 = 0x420;
    const FIELD_3BC: u32 = 0x3bc;
    const FIELD_3C0: u32 = 0x3c0;
    const FIELD_3B4: u32 = 0x3b4;
    const SLOT_2: u32 = 0x394;
    let mut actor_ref = 0u32;
    if (!actor.is_null()) && e.vcall(actor.addr(), SLOT, &args![]).bool() {
        actor_ref = actor.addr();
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0092_6000,
        crate::ai::middle_high_process_p2::middle_high_process_revert(
            e,
            crate::word_as(this),
            crate::word_as(a),
            crate::word_as(actor)
        )
    );
    let tes = e.mem.u32(SAVE_LOAD_GAME);
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_f5b0,
        crate::cell_refs::fields::tes_save_load_game_read_u32_at_48(e, crate::word_as(tes))
    ) {
        let base = this.addr();
        let cache = e.mem.u32(base + FIELD_428);
        if cache != 0 {
            engine_core::typed_call!(
                super::FAMILY,
                0x008c_6eb0,
                super::run_008c6e90::reset(e, crate::word_as(cache))
            );
        }
        e.mem.set_u8(base + FIELD_364, 0);
        e.mem.set_u32(base + FIELD_3AC, u32::MAX);
        e.mem.set_u32(base + FIELD_3B0, u32::MAX);
        e.mem.set_f32(base + FIELD_2D0, 0.0f32);
        e.mem.set_u8(base + FIELD_2C6, 0);
        e.mem.set_u32(base + FIELD_B4, u32::MAX);
        e.mem.set_f32(base + FIELD_310, 0.0f32);
        e.mem.set_u8(base + FIELD_32C, 0);
        e.mem.set_f32(base + FIELD_330, 0.0f32);
        e.mem.set_u8(base + FIELD_340, 1);
        e.mem.set_u8(base + FIELD_349, 0);
        e.mem.set_u32(base + FIELD_368, 0);
        e.mem.set_u8(base + FIELD_374, 0);
        e.mem.set_f32(base + FIELD_34C, 0.0f32);
        e.mem.set_f32(base + FIELD_338, 0.0f32);
        e.mem.set_f32(base + FIELD_2E0, 0.0f32);
        e.mem.set_f32(base + FIELD_2BC, 0.0f32);
        e.mem.set_f32(base + FIELD_2B8, 0.0f32);
        e.mem.set_u16(base + FIELD_2C0, 0);
        e.mem.set_u16(base + FIELD_2C2, u16::MAX);
        e.mem.set_u16(base + FIELD_2C4, 0);
        let breath = e.mem.f32(DEFAULT_BREATH_TIMER);
        e.mem.set_f32(base + FIELD_33C, breath);
        e.mem.set_f32(base + FIELD_2A8, 0.0f32);
        e.mem.set_f32(base + FIELD_2D8, 0.0f32);
        e.mem.set_f32(base + FIELD_344, 0.0f32);
        e.mem.set_u8(base + FIELD_2DC, 0);
        e.mem.set_u8(base + FIELD_375, 0);
        e.mem.set_f32(base + FIELD_378, 0.0f32);
        e.mem.set_f32(base + FIELD_37C, 0.0f32);
        e.mem.set_f32(base + FIELD_384, 1.0f32);
        e.mem.set_f32(base + FIELD_388, 0.0f32);
        e.mem.set_u32(base + FIELD_39C, 0);
        e.mem.set_u8(base + FIELD_3A0, 0);
        e.mem.set_f32(base + FIELD_3A4, 0.0f32);
        e.mem.set_u8(base + FIELD_3A8, 0);
        e.mem.set_u8(base + FIELD_3B8, 0);
        e.mem.set_u8(base + FIELD_3B9, 0);
        e.mem.set_u8(base + FIELD_3D0, 0);
        e.mem.set_u32(base + FIELD_3CC, 0);
        e.mem.set_u8(base + FIELD_3D1, 0);
        for index in 0..COUNT {
            e.mem.set_u32((base + FIELD_3F8) + VALUE * index, 0);
            e.mem.set_u8((base + FIELD_410) + index, 0);
        }
        e.mem.set_u32(base + FIELD_41C, 0);
        e.mem.set_u8(base + FIELD_420, 0);
        e.mem.set_f32(base + FIELD_3BC, 0.0f32);
        e.mem.set_f32(base + FIELD_3C0, 0.0f32);
        let spells = e.mem.u32(base + FIELD_3B4);
        if spells != 0 {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_0470,
                crate::scene::containers::list_clear(e, crate::word_as(spells))
            );
            e.mem.set_u32(base + FIELD_3B4, 0);
        }
        if actor_ref != 0 {
            e.vcall(base, SLOT_2, &args![actor_ref]);
        }
    }
}

// Typed from 008fdb10
pub fn detection_event_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const COUNT: u32 = 3;
    const DEFAULT_POINT: u32 = 0x011f_426c;
    const VALUE: u32 = 4;
    const MAX_FLOAT: u32 = 0x0108_7820;
    const FRAME_BYTES: u32 = 4;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    let base = this.addr();
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, base + FIELD_4)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_00a0,
        crate::forms::lifecycle::initialize(e, crate::word_as(base + FIELD_10))
    );
    e.mem.set_u32(base, 0);
    for word in 0..COUNT {
        let value = e.mem.u32(DEFAULT_POINT + VALUE * word);
        e.mem.set_u32((base + FIELD_4) + VALUE * word, value);
    }
    let never = -e.mem.f32(MAX_FLOAT);
    let stamp = e.with_stack(FRAME_BYTES, |e, slot| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5de0,
            crate::cell_refs::methods::extradataobjects_construct(
                e,
                crate::word_as(slot),
                crate::word_as(never)
            )
        );
        e.mem.u32(slot.addr())
    });
    e.mem.set_u32(base + FIELD_10, stamp);
    e.mem.set_u32(base + FIELD_14, u32::MAX);
    e.mem.set_u32(base + FIELD_18, 0);
    this
}

// Typed from 008ff1b0
pub fn high_process_stop_sound_handle(e: &mut Engine, this: Ptr, index: u32) {
    const SOUND_HANDLES: u32 = 0x314;
    const STRIDE: u32 = 0xc;
    const FRAME_BYTES: u32 = 0xc;
    let handle = (this.addr() + SOUND_HANDLES) + index.wrapping_mul(STRIDE);
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8ce0,
        crate::bs_audio::handle::is_valid(e, crate::word_as(handle))
    ))
    .bool()
    {
        return;
    }
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8930,
        crate::bs_audio::handle::is_playing(e, crate::word_as(handle))
    ))
    .bool()
    {
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_88f0,
            crate::bs_audio::handle::stop(e, crate::word_as(handle))
        );
    }
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8d10,
        crate::bs_audio::handle::release(e, crate::word_as(handle))
    );
    e.with_stack(FRAME_BYTES, |e, empty| {
        let made = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_a250,
            crate::extra_data::access::sound_handle_init(e, crate::word_as(empty))
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8900,
            crate::extra_data::access::sound_handle_copy(
                e,
                crate::word_as(handle),
                crate::word_as(made)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(empty))
        );
    });
}

// Typed from 008ff290
pub fn high_process_start_torch_sound(e: &mut Engine, this: Ptr, owner: u32) {
    const SOUND_HANDLES: u32 = 0x314;
    const FIELD_C: u32 = 0xc;
    const DATA_HANDLER: u32 = 0x011c_3f2c;
    const TORCH_SOUND_NAME: u32 = 0x0108_8398;
    const FRAME_BYTES: u32 = 0xc;
    const ARGUMENT: u32 = 2;
    let handle = (this.addr() + SOUND_HANDLES) + FIELD_C;
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8ce0,
        crate::bs_audio::handle::is_valid(e, crate::word_as(handle))
    ))
    .bool()
    {
        return;
    }
    let data_handler = e.mem.u32(DATA_HANDLER);
    let sound = e
        .call(0x0046_16c0, &args![data_handler, TORCH_SOUND_NAME])
        .u32();
    if (owner == 0) || (sound == 0) {
        return;
    }
    let prepared = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, sound)
    );
    e.with_stack(FRAME_BYTES, |e, temporary| {
        let made = e
            .call(
                0x0093_3150,
                &args![owner, temporary, prepared, 1u32, ARGUMENT, 1u32],
            )
            .u32();
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8900,
            crate::extra_data::access::sound_handle_copy(
                e,
                crate::word_as(handle),
                crate::word_as(made)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
        );
    });
}

// Typed from 00900f50
pub fn high_process_set_script_head_track_target(e: &mut Engine, this: Ptr, target: u32) {
    const ARGUMENT: u32 = 2;
    component_set_head_track_slot(e, this, ARGUMENT, target);
}

// Typed from 00900fa0
pub fn high_process_set_combat_head_track_target(e: &mut Engine, this: Ptr, target: u32) {
    const ARGUMENT: u32 = 3;
    component_set_head_track_slot(e, this, ARGUMENT, target);
}

// Typed from 00901050
pub fn high_process_set_dialog_head_track_target(e: &mut Engine, this: Ptr, target: u32) {
    const ARGUMENT: u32 = 4;
    component_set_head_track_slot(e, this, ARGUMENT, target);
}

// Typed from 009010a0
pub fn high_process_set_use_weapon_head_track_target(e: &mut Engine, this: Ptr, target: u32) {
    const ARGUMENT: u32 = 5;
    component_set_head_track_slot(e, this, ARGUMENT, target);
}

// Typed from 00901120
pub fn high_process_clear_action_head_track_target(e: &mut Engine, this: Ptr, restore_default: u8) {
    component_clear_head_track_slot(e, this, 1, restore_default != 0);
}

// Typed from 00901190
pub fn high_process_clear_script_head_track_target(e: &mut Engine, this: Ptr, restore_default: u8) {
    const ARGUMENT: u32 = 2;
    component_clear_head_track_slot(e, this, ARGUMENT, restore_default != 0);
}

// Typed from 00901230
pub fn high_process_clear_dialog_head_track_target(e: &mut Engine, this: Ptr, restore_default: u8) {
    const ARGUMENT: u32 = 4;
    component_clear_head_track_slot(e, this, ARGUMENT, restore_default != 0);
}

// Typed from 009012a0
pub fn high_process_clear_use_weapon_head_track_target(
    e: &mut Engine,
    this: Ptr,
    restore_default: u8,
) {
    const ARGUMENT: u32 = 5;
    component_clear_head_track_slot(e, this, ARGUMENT, restore_default != 0);
}

// Typed from 00901310
pub fn high_process_clear_all_head_track_targets(e: &mut Engine, this: Ptr) {
    const COUNT: u32 = 6;
    const HEAD_TRACKING_TARGETS: u32 = 0x3f8;
    const VALUE: u32 = 4;
    const HEAD_TRACKING_TARGET_FLAGS: u32 = 0x410;
    let base = this.addr();
    for index in 0..COUNT {
        e.mem
            .set_u32((base + HEAD_TRACKING_TARGETS) + VALUE * index, 0);
        e.mem.set_u8((base + HEAD_TRACKING_TARGET_FLAGS) + index, 0);
    }
    e.inline_helper()
        .call(0x0090_14d0, &engine_core::args![this]);
}

// Typed from 00901390
pub fn high_process_remove_head_track_target(e: &mut Engine, this: Ptr, target: u32) {
    const COUNT: u32 = 6;
    const HEAD_TRACKING_TARGETS: u32 = 0x3f8;
    const VALUE: u32 = 4;
    const HEAD_TRACKING_TARGET_FLAGS: u32 = 0x410;
    let base = this.addr();
    for index in 0..COUNT {
        if (e.mem.u32((base + HEAD_TRACKING_TARGETS) + VALUE * index)) == target {
            e.mem
                .set_u32((base + HEAD_TRACKING_TARGETS) + VALUE * index, 0);
            e.mem.set_u8((base + HEAD_TRACKING_TARGET_FLAGS) + index, 0);
        }
    }
    e.inline_helper()
        .call(0x0090_14d0, &engine_core::args![this]);
}

// Typed from 00901640
pub fn high_process_get_current_head_track_target_ov2(
    e: &mut Engine,
    this: Ptr,
    index: u32,
) -> u32 {
    const HEAD_TRACKING_TARGETS: u32 = 0x3f8;
    const VALUE: u32 = 4;
    e.mem
        .u32((this.addr() + HEAD_TRACKING_TARGETS) + (VALUE * index))
}

// Typed from 00901a20
pub fn high_process_process_sand_box_dialogue(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    other: u32,
) -> bool {
    const SLOT: u32 = 0x100;
    const SLOT_2: u32 = 0x1f4;
    const LIMIT: u32 = 0x25;
    const SLOT_3: u32 = 0x27c;
    const FRAME_BYTES: u32 = 0xc;
    const SLOT_4: u32 = 0x274;
    const SLOT_5: u32 = 8;
    const LIMIT_2: u32 = 0xc;
    const RECORD: u32 = 0x011c_d038;
    const RECORD_2: u32 = 0x011c_d328;
    const FIELD_2C8: u32 = 0x2c8;
    const SLOT_6: u32 = 0x1f0;
    const SLOT_7: u32 = 0x280;
    let base = this.addr();
    if (other == 0) || (!e.vcall(other, SLOT, &args![]).bool()) {
        return false;
    }
    if !e.vcall(base, SLOT_2, &args![actor, other]).bool() {
        return false;
    }
    let form = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x0093_44a0,
        crate::ai_queries::queries::current_package(e, crate::word_as(other))
    );
    let mut flag = 0u32;
    if ((form != 0)
        && (engine_core::typed_call!(
            super::FAMILY,
            0x0096_11e0,
            super::actor_frame::word_at_18(e, crate::word_as(form))
        ) == LIMIT))
        && engine_core::typed_call!(
            super::FAMILY,
            0x0090_1c50,
            super::fields::package_bit_2_at_24_clear(e, crate::word_as(Ptr::<()>::new(form)))
        )
    {
        flag = 1;
    }
    let package = e.vcall(base, SLOT_3, &args![]).u32();
    let mut location = if package != 0 {
        engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(package))
        )
    } else {
        0u32
    };
    e.with_stack(FRAME_BYTES, |e, object| {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f030,
            crate::forms::lifecycle::package_location_package_location(e, crate::word_as(object))
        );
        let source = e.vcall(base, SLOT_4, &args![]).u32();
        if (source != 0) && (e.vcall(source, SLOT_5, &args![]).u32() == LIMIT_2) {
            let inner = engine_core::typed_call!(
                crate::facegen::FAMILY,
                0x0044_edb0,
                crate::facegen::keyframe::word_at_10(e, crate::word_as(source))
            );
            if inner != 0 {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0067_f3c0,
                    crate::forms::lifecycle::package_location_set_loc_reference(
                        e,
                        crate::word_as(object),
                        crate::word_as(inner)
                    )
                );
                location = object.addr();
            }
        }
        let low = component_setting_float(e, RECORD);
        let high = component_setting_float(e, RECORD_2);
        let value = { let arg0 = high; let arg1 = low; engine_core::typed_call!(crate::forms::FAMILY, 0x0064_65f0, crate::forms::impact_records::combat_formulas_get_random_between(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1) }.f32();
        e.mem.set_f32(base + FIELD_2C8, value);
        e.vcall(base, SLOT_6, &args![other]);
        if (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x008d_8520,
            engine_core::typed::leaf::word_at_68(e, other)
        )) != 0
        {
            let other_process = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x008d_8520,
                engine_core::typed::leaf::word_at_68(e, other)
            );
            e.vcall(other_process, SLOT_6, &args![actor]);
        }
        let result = e
            .vcall(
                actor,
                SLOT_7,
                &args![other, location, location, 1u32, 0u32, 0u32, 0u32, 1u32, flag],
            )
            .bool();
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f110,
            crate::forms::methods::packagelocation_clear_i_rad(e, crate::word_as(object))
        );
        result
    })
}

// Typed from 00905450
pub fn bs_simple_array_pathing_avoid_node_add(e: &mut Engine, this: Ptr, item: Ptr) -> u32 {
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 0x24;
    const COUNT: u32 = 9;
    const VALUE: u32 = 4;
    let index = engine_core::typed_call!(
        super::FAMILY,
        0x0090_5a10,
        super::methods::highprocess_update_array_is_full(e, crate::word_as(this))
    );
    let buffer = e.mem.u32(this.addr() + FIELD_4);
    let element = buffer.wrapping_add(index.wrapping_mul(STRIDE));
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_3c90,
        crate::pathing::search::construct_elements_24(
            e,
            crate::word_as(this),
            crate::word_as(element),
            1u32
        )
    );
    let buffer = e.mem.u32(this.addr() + FIELD_4);
    let element = buffer.wrapping_add(index.wrapping_mul(STRIDE));
    for i in 0..COUNT {
        let word = e.mem.u32(item.addr() + VALUE * i);
        e.mem.set_u32(element + VALUE * i, word);
    }
    index
}

// Typed from 009055c0
pub fn bst_common_ll_message_queue_actor_pathing_message_destructor(e: &mut Engine, this: Ptr) {
    const LL_QUEUE_VTABLE: u32 = 0x0108_83f8;
    const FRAME_BYTES: u32 = 0x10;
    e.mem.set_u32(this.addr(), LL_QUEUE_VTABLE);
    e.with_stack(FRAME_BYTES, |e, message| {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_9bd0,
            crate::pathing::path_messages::actor_pathing_message_construct(
                e,
                crate::word_as(message)
            )
        );
        while engine_core::typed_call!(
            crate::ai::FAMILY,
            0x006e_c390,
            crate::ai::combat_behavior::bst_common_message_queue_actor_pathing_message_try_pop(
                e,
                crate::word_as(this),
                crate::word_as(message)
            )
        ) {}
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0080_0190,
            crate::pathing::path_messages::actor_pathing_message_destruct(
                e,
                crate::word_as(message)
            )
        );
    });
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_5650,
        super::lifecycle::highprocess_destruct(e, crate::word_as(this))
    );
}

// Typed from 00905770
pub fn bst_common_ll_message_queue_actor_pathing_message_do_try_pop(
    e: &mut Engine,
    this: Ptr,
    message: Ptr,
) -> bool {
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FRAME_BYTES: u32 = 4;
    let base = this.addr();
    let node = e.mem.u32(base + FIELD_C);
    if node == 0 {
        return false;
    }
    let item = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, node)
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_9c60,
        crate::pathing::task_messages::debug_data_copy(
            e,
            crate::word_as(message),
            crate::word_as(item)
        )
    );
    let next = e.mem.u32(node + FIELD_8);
    e.mem.set_u32(base + FIELD_C, next);
    let free_list = e.mem.u32(base + FIELD_8);
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), node);
        engine_core::typed_call!(
            super::FAMILY,
            0x0090_59c0,
            super::operations::bst_free_list_actor_pathing_message_deallocate(
                e,
                crate::word_as(Ptr::<()>::new(free_list)),
                crate::word_as(slot)
            )
        );
    });
    true
}

// Typed from 00905c50
pub fn lip_task_run(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 0x35;
    const LIP_SYNC_SOURCE_FILE: u32 = 0x0108_85e8;
    const ARGUMENT_2: u32 = 0x15;
    const ARGUMENT_3: u32 = 4;
    const ARGUMENT_4: u32 = 0x10;
    const FIELD_30: u32 = 0x30;
    const SLOT: u32 = 0x370;
    const SLOT_2: u32 = 0x374;
    const FIELD_34: u32 = 0x34;
    let base = this.addr();
    e.with_stack(FRAME_BYTES, |e, scope| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(scope), crate::word_as(ARGUMENT), 1u8, crate::word_as(LIP_SYNC_SOURCE_FILE), crate::word_as(ARGUMENT_2)); words scope, ARGUMENT, 1u32, LIP_SYNC_SOURCE_FILE, ARGUMENT_2);
        let file = engine_core::typed_call!(crate::lockfree::FAMILY,0x00c3_cff0,crate::lockfree::queued_files::open(e,crate::word_as(this),ARGUMENT_3,ARGUMENT_4));
        if file == 0 {
            let mobile = e.mem.u32(base + FIELD_30);
            let object = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x008d_8520,
                engine_core::typed::leaf::word_at_68(e, mobile)
            );
            e.vcall(object, SLOT, &args![0u32]);
            let mobile = e.mem.u32(base + FIELD_30);
            let object = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x008d_8520,
                engine_core::typed::leaf::word_at_68(e, mobile)
            );
            e.vcall(object, SLOT_2, &args![1u32]);
        }
        let anim = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004d_5350, crate::cell_refs::lipsynchanim::lip_synch_anim_load_from_file_ov2(e, crate::word_as(file)));
        e.mem.set_u32(base + FIELD_34, anim);
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(scope)));
    });
}

// Typed from 00905e50
pub fn ni_pointer_update_iterator_at_end(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 0x10;
    const FRAME_BYTES_2: u32 = 4;
    const TASK_MANAGER_POINTER: u32 = 0x0120_2d98;
    e.with_stack(FRAME_BYTES, |e, iterator| {
        engine_core::typed_call!(
            super::FAMILY,
            0x0090_6690,
            super::lifecycle::lipsyncbackgroundmanager_construct_2(e, crate::word_as(iterator))
        );
        while !engine_core::typed_call!(
            crate::lockfree::FAMILY,
            0x006e_bde0,
            crate::lockfree::map::iterator_at_end(e, crate::word_as(iterator))
        ) {
            e.with_stack(FRAME_BYTES_2, |e, key| {
                e.with_stack(FRAME_BYTES_2, |e, task| {
                    e.mem.set_u32(key.addr(), 0);
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0052_8cb0,
                        crate::forms::fallout_shared::store_counted(e, crate::word_as(task), 0u32)
                    );
                    let found = e
                        .call(0x0090_6570, &args![this, iterator, key, task, 1u32])
                        .bool();
                    if found {
                        let mobile = e.mem.u32(key.addr());
                        engine_core::typed_call!(
                            crate::dispatch::FAMILY,
                            0x0090_60f0,
                            crate::dispatch::forward::lipsyncbackgroundmanager_call_slot_14(
                                e,
                                crate::word_as(this),
                                crate::word_as(mobile)
                            )
                        );
                        let raw = engine_core::typed_call!(
                            engine_core::typed::leaf::FAMILY,
                            0x0055_9450,
                            engine_core::typed::leaf::word_at_0(e, task)
                        );
                        let manager = e.mem.u32(TASK_MANAGER_POINTER);
                        engine_core::typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0044_ac40,
                            crate::cell_refs::queue::cancel_task(
                                e,
                                crate::word_as(manager),
                                crate::word_as(raw),
                                0
                            )
                        );
                    }
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_cbf0,
                        crate::cell_refs::queue::task_pointer_release(e, crate::word_as(task))
                    );
                });
            });
        }
        engine_core::typed_call!(
            super::FAMILY,
            0x0090_6110,
            super::fields::lipsyncbackgroundmanager_write_lip_task_map_iterator_vtable(
                e,
                crate::word_as(iterator)
            )
        );
    });
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x0090_64e0,
        crate::lockfree::map::destroy_lip_task_map(e, crate::word_as(this))
    );
}

// Typed from 00905f30
pub fn ni_pointer_invoke_scope_guard_begin(e: &mut Engine, this: Ptr, mobile: u32, third: u32) {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 0x35;
    const LIP_SYNC_SOURCE_FILE: u32 = 0x0108_85e8;
    const ARGUMENT_2: u32 = 0x61;
    const ARGUMENT_3: u32 = 0x40;
    const SLOT: u32 = 0x10;
    const SLOT_2: u32 = 0x374;
    const TASK_MANAGER_POINTER: u32 = 0x0120_2d98;
    const SLOT_3: u32 = 0x48;
    e.with_stack(FRAME_BYTES, |e, scope| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(scope), crate::word_as(ARGUMENT), 1u8, crate::word_as(LIP_SYNC_SOURCE_FILE), crate::word_as(ARGUMENT_2)); words scope, ARGUMENT, 1u32, LIP_SYNC_SOURCE_FILE, ARGUMENT_2);
        engine_core::typed_call!(super::FAMILY, 0x0090_6050, lip_sync_background_manager_cancel_lip_file(e, crate::word_as(this), crate::word_as(mobile)); inline);
        let block = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_3))).addr();
        let task = if block != 0 {
            engine_core::typed_call!(super::FAMILY, 0x0090_5ba0, super::lifecycle::lip_task_construct(e, crate::word_as(Ptr::<()>::new(block)), this.addr(), crate::word_as(mobile), crate::word_as(third))).addr()
        } else {
            0u32
        };
        e.with_stack(FRAME_BYTES, |e, pointer| {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0052_8cb0, crate::forms::fallout_shared::store_counted(e, crate::word_as(pointer), crate::word_as(task)));
            e.vcall(this.addr(), SLOT, &args![mobile, pointer, 0u32]);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_cbf0, crate::cell_refs::queue::task_pointer_release(e, crate::word_as(pointer)));
        });
        let object = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x008d_8520,
            engine_core::typed::leaf::word_at_68(e, mobile)
        );
        e.vcall(object, SLOT_2, &args![0u32]);
        let manager = e.mem.u32(TASK_MANAGER_POINTER);
        e.vcall(manager, SLOT_3, &args![task]);
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(scope)));
    });
}

// Typed from 00906050
pub fn lip_sync_background_manager_cancel_lip_file(e: &mut Engine, this: Ptr, mobile: u32) {
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 8;
    const TASK_MANAGER_POINTER: u32 = 0x0120_2d98;
    e.with_stack(FRAME_BYTES, |e, task| {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_8cb0,
            crate::forms::fallout_shared::store_counted(e, crate::word_as(task), 0u32)
        );
        if e.vcall(this.addr(), SLOT, &args![mobile, task]).bool() {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0090_60f0,
                crate::dispatch::forward::lipsyncbackgroundmanager_call_slot_14(
                    e,
                    crate::word_as(this),
                    crate::word_as(mobile)
                )
            );
            let raw = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, task)
            );
            let manager = e.mem.u32(TASK_MANAGER_POINTER);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_ac40,
                crate::cell_refs::queue::cancel_task(
                    e,
                    crate::word_as(manager),
                    crate::word_as(raw),
                    0
                )
            );
        }
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_cbf0,
            crate::cell_refs::queue::task_pointer_release(e, crate::word_as(task))
        );
    });
}

// Typed from 00906320
pub fn lock_free_map_update_lock(e: &mut Engine, this: u32, key: u32, value: u32) -> u8 {
    const FRAME_BYTES: u32 = 4;
    const LOCK_OFFSET: u32 = 0x20;
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_fbf0, crate::dispatch::refs::lock(e, crate::word_as(this + LOCK_OFFSET), 0u32));
        let inner = engine_core::typed_call!(crate::lockfree::FAMILY, 0x0044_9f80, crate::lockfree::map::interface_of(e, crate::word_as(this))).addr();
        let answer = engine_core::typed_call!(crate::lockfree::FAMILY, 0x0090_66d0, crate::lockfree::iface::remove_counted_value_in_bucket(e, crate::word_as(inner), crate::word_as(key), crate::word_as(slot)); registers inner, key, slot).u8();
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_fba0, crate::dispatch::refs::unlock(e, crate::word_as(this + LOCK_OFFSET)));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_cbf0, crate::cell_refs::queue::task_pointer_release(e, crate::word_as(slot)));
        answer
    })
}

// Typed from 00906dc0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    const RECORD: u32 = 0x0108_86e4;
    const FIELD_38: u32 = 0x38;
    const FIELD_40: u32 = 0x40;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_6C: u32 = 0x6c;
    const FIELD_74: u32 = 0x74;
    const FIELD_7C: u32 = 0x7c;
    const FIELD_94: u32 = 0x94;
    const GLOBAL: u32 = 0x0101_2054;
    const FIELD_20: u32 = 0x20;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_24: u32 = 0x24;
    const FIELD_64: u32 = 0x64;
    const FIELD_68: u32 = 0x68;
    const FIELD_44: u32 = 0x44;
    const FIELD_84: u32 = 0x84;
    const FIELD_88: u32 = 0x88;
    const FIELD_8C: u32 = 0x8c;
    const FIELD_34: u32 = 0x34;
    const FIELD_58: u32 = 0x58;
    const FIELD_A8: u32 = 0xa8;
    const FIELD_54: u32 = 0x54;
    const ARGUMENT: u32 = 0xff;
    const FIELD_48: u32 = 0x48;
    const FIELD_4C: u32 = 0x4c;
    const FIELD_AC: u32 = 0xac;
    const FIELD_90: u32 = 0x90;
    const FIELD_B0: u32 = 0xb0;
    const ARGUMENT_2: u32 = 3;
    let base = this.addr();
    engine_core::typed_call!(
        super::FAMILY,
        0x008d_0270,
        super::run_008cfbc0::construct_base(e, crate::word_as(this))
    );
    e.mem.set_u32(base, RECORD);
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_6f60,
        super::lifecycle::construct_2(e, crate::word_as(base + FIELD_38))
    );
    e.mem.set_u32(base + FIELD_40, 0);
    engine_core::typed_call!(
        super::FAMILY,
        0x0096_a2d0,
        super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + FIELD_5C))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0096_a2d0,
        super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + FIELD_6C))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0096_a2d0,
        super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + FIELD_74))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0096_a2d0,
        super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + FIELD_7C))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0093_7000,
        super::lifecycle::construct_4(e, crate::word_as(base + FIELD_94))
    );
    let value = engine_core::x87::x87_quiet(e.mem.f32(GLOBAL));
    e.mem.set_f32(base + FIELD_20, value);
    engine_core::typed_call!(
        super::FAMILY,
        0x008d_03a0,
        super::base_process::clear_current_package(e, crate::word_as(this))
    );
    e.mem.set_f32(base + FIELD_1C, 0.0f32);
    for offset in [
        FIELD_24, FIELD_64, FIELD_68, FIELD_44, FIELD_84, FIELD_88, FIELD_8C, FIELD_34, FIELD_58,
    ] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_f32(base + FIELD_A8, 0.0f32);
    e.mem.set_u32(base + FIELD_54, 0);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0090_6f80,
        crate::ai::run_009066d0::fn_00906f80(
            e,
            crate::word_as(this),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT),
            crate::word_as(0u32)
        )
    );
    e.mem.set_u32(base + FIELD_48, 0);
    e.mem.set_u32(base + FIELD_4C, 0);
    e.mem.set_f32(base + FIELD_AC, 0.0f32);
    e.mem.set_u32(base + FIELD_90, 0);
    e.mem.set_u8(base + FIELD_B0, 0);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_cc40,
        crate::forms::records::set_tes_response_p_next(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2)
        )
    );
    this
}

// Typed from 00913d60
pub fn queued_item_save_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const SLOT: u32 = 8;
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIRST: u32 = 0xc;
    const COUNT: u32 = 0x11;
    let item = this.addr();
    let reference = e.vcall(buffer, SLOT, &args![]).u32();
    let object = e.mem.u32(item.wrapping_add(0));
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(object), 0u32)
    );
    e.with_stack(FRAME_BYTES, |e, index| {
        e.mem.set_u32(index.addr(), u32::MAX);
        if e.mem.u32(item.wrapping_add(ARGUMENT)) != 0 {
            let changes = if reference == 0 {
                0u32
            } else {
                let list = engine_core::typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_43c0,
                    crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                        e,
                        crate::word_as(reference)
                    )
                );
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8520,
                    crate::extra_data::access::container_changes(e, crate::word_as(list))
                )
            };
            if changes != 0 {
                let extra = e.mem.u32(item.wrapping_add(ARGUMENT));
                let object = e.mem.u32(item.wrapping_add(0));
                let saved = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004d_43c0,
                    crate::forms::record_streams::inventorychanges_get_offset(
                        e,
                        crate::word_as(changes),
                        crate::word_as(object),
                        crate::word_as(extra)
                    )
                ))
                .u32();
                e.mem.set_u32(index.addr(), saved);
            }
        }
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(index),
                crate::word_as(ARGUMENT),
                0u32
            )
        );
    });
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(item + FIELD_8),
            crate::word_as(ARGUMENT),
            0u32
        )
    );
    for offset in FIRST..=COUNT {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(item + offset),
                1u32,
                0u32
            )
        );
    }
}

// Typed from 00915e50
pub fn middle_high_process_set_furniture(
    e: &mut Engine,
    this: Ptr,
    furniture: u32,
    index: u8,
    mark: u32,
) {
    const FIELD_140: u32 = 0x140;
    const FIELD_144: u32 = 0x144;
    const ARGUMENT: u32 = 0xe;
    const FIELD_156: u32 = 0x156;
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_148: u32 = 0x148;
    const FIELD_C: u32 = 0xc;
    const FIELD_154: u32 = 0x154;
    const ARGUMENT_2: u32 = 0x140;
    const SAVE_LOAD_GAME: u32 = 0x011d_df38;
    let p = this.addr();
    e.mem.set_u32(p + FIELD_140, furniture);
    e.mem.set_u8(p + FIELD_144, index);
    if mark == 0 {
        return;
    }
    let last = e.mem.u8(mark.wrapping_add(ARGUMENT));
    e.mem.set_u8(p + FIELD_156, last);
    for offset in [FIELD_0, FIELD_4, FIELD_8] {
        let value = e.mem.u32(mark.wrapping_add(offset));
        e.mem.set_u32((p + FIELD_148) + offset, value);
    }
    let value = e.mem.u16(mark + FIELD_C);
    e.mem.set_u16(p + FIELD_154, value);
    if e.mem.u32(p.wrapping_add(ARGUMENT_2)) != 0 {
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        if !engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce10,
            crate::extra_data::classes::flag_2_of_244(e, crate::word_as(save_load))
        ) {
            let furniture = e.mem.u32(p.wrapping_add(ARGUMENT_2));
            {
                let word_1 = u32::from(index);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_8150, crate::cell_refs::reference_streams::tes_object_refr_set_marker_reserved(e, crate::word_as(furniture), crate::word_as(word_1), crate::word_as(1u32)); words furniture, word_1, 1u32)
            };
        }
    }
}

// Typed from 009180b0
#[allow(clippy::too_many_arguments)]
pub fn middle_high_process_setup_path_finding(
    e: &mut Engine,
    _this: Ptr,
    actor: u32,
    x: f32,
    y: f32,
    z: f32,
    cell: u32,
    world: u32,
) -> u8 {
    const SLOT: u32 = 0x214;
    const LIMIT: u32 = 4;
    const LIMIT_2: u32 = 9;
    const SLOT_2: u32 = 0x418;
    const MINUS_ONE: u32 = 0x0101_2054;
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    let state = e.vcall(actor, SLOT, &args![]).u32();
    if (state == LIMIT) || (e.vcall(actor, SLOT, &args![]).u32() == LIMIT_2) {
        e.vcall(actor, SLOT_2, &args![]);
        return 0;
    }
    let minus_one = engine_core::x87::x87_quiet_bits(e.mem.u32(MINUS_ONE));
    e.with_stack(FRAME_BYTES, |e, point| {
        e.mem.set_u32(point.addr(), x.to_bits());
        e.mem.set_u32(point.addr() + FIELD_4, y.to_bits());
        e.mem.set_u32(point.addr() + FIELD_8, z.to_bits());
        engine_core::typed_call!(super::FAMILY, 0x008b_3690, super::actor_pathing::set_pathfinding_goal_ov2(e, crate::word_as(actor), crate::word_as(point), crate::word_as(cell), crate::word_as(world), crate::word_as(minus_one), 0u32); registers actor, point, cell, world, minus_one, 0u32)
        .u8()
    })
}

// Typed from 0091e830
pub fn middle_high_process_store_bone_pointers(
    e: &mut Engine,
    this: Ptr,
    root: u32,
    animation_node: u32,
) {
    const WEAPON_NODE_NAME: u32 = 0x0118_8b78;
    const PLAYER: u32 = 0x011d_ea3c;
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0x8c;
    const PLAYER_WEAPON_BONE_POINTER: u32 = 0x011e_0410;
    const FIELD_12C: u32 = 0x12c;
    const ARGUMENT: u32 = 0x12c;
    let p = this.addr();
    let name = e.mem.u32(WEAPON_NODE_NAME);
    let mut players = false;
    if root != 0 {
        let player = e.mem.u32(PLAYER);
        let mut matched = false;
        if engine_core::typed_call!(crate::game_update::FAMILY, 0x0095_0a60, crate::game_update::player_steps::animation(e, crate::word_as(player), 1u8); words player, 1u32)
            != 0
        {
            let player = e.mem.u32(PLAYER);
            let second = engine_core::typed_call!(crate::game_update::FAMILY, 0x0095_0a60, crate::game_update::player_steps::animation(e, crate::word_as(player), 1u8); words player, 1u32);
            matched = root
                == engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x0049_6940,
                    crate::animation::helpers::manager_of(e, crate::word_as(second))
                );
        }
        let holder = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_7bd0,
            crate::cell_refs::tesland::fn_00537bd0(e, crate::word_as(root))
        );
        let node = e.with_stack(FRAME_BYTES, |e, string| {
            let made = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_8170,
                crate::cell_refs::methods::fixed_string_construct(
                    e,
                    crate::word_as(string.addr()),
                    crate::word_as(name)
                )
            )
            .addr();
            let node = e.vcall(holder, SLOT, &args![made]).u32();
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_81b0,
                crate::cell_refs::operations::fixed_string_destruct(
                    e,
                    crate::word_as(string.addr())
                )
            );
            node
        });
        if matched {
            players = true;
            e.mem.set_u32(PLAYER_WEAPON_BONE_POINTER, node);
        } else {
            e.mem.set_u32(p + FIELD_12C, node);
        }
    } else {
        if animation_node != 0 {
            let player = e.mem.u32(PLAYER);
            let mut matched = false;
            if engine_core::typed_call!(crate::game_update::FAMILY, 0x0095_0a60, crate::game_update::player_steps::animation(e, crate::word_as(player), 1u8); words player, 1u32)
                != 0
            {
                let player = e.mem.u32(PLAYER);
                let second = engine_core::typed_call!(crate::game_update::FAMILY, 0x0095_0a60, crate::game_update::player_steps::animation(e, crate::word_as(player), 1u8); words player, 1u32);
                matched = animation_node
                    == engine_core::typed_call!(
                        crate::scene::FAMILY,
                        0x0055_85e0,
                        crate::scene::frame::held_at_8(e, crate::word_as(second))
                    );
            }
            let node = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x004a_ae30,
                crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                    e,
                    crate::word_as(animation_node),
                    crate::word_as(name)
                )
            )
            .addr();
            if matched {
                players = true;
                e.mem.set_u32(PLAYER_WEAPON_BONE_POINTER, node);
            } else {
                e.mem.set_u32(p + FIELD_12C, node);
            }
        }
    }
    let stored = if players {
        e.mem.u32(PLAYER_WEAPON_BONE_POINTER)
    } else {
        e.mem.u32(p.wrapping_add(ARGUMENT))
    };
    {
        let arg0 = stored;
        engine_core::typed_call!(crate::forms::FAMILY, 0x004b_5b20, crate::forms::impact_records::remove_scabard(e, crate::word_as(arg0)); registers arg0)
    };
}

// Typed from 0091efe0
pub fn middle_high_process_check_if_has_object(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    count: u32,
) -> bool {
    const SLOT: u32 = 0x27c;
    const LIMIT: u32 = 3;
    const SLOT_2: u32 = 0x278;
    const FIELD_108: u32 = 0x108;
    let p = this.addr();
    let package = e.vcall(p, SLOT, &args![]).u32();
    let target = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0067_1d10,
        engine_core::typed::leaf::word_at_30(e, package)
    );
    if target == 0 {
        return false;
    }
    let kind = engine_core::typed_call!(crate::forms::FAMILY, 0x0051_9b00, crate::forms::package_target::targ_type(e, crate::word_as(target)); registers target).u32();
    if (engine_core::typed_call!(crate::forms::FAMILY, 0x0051_9b00, crate::forms::package_target::targ_type(e, crate::word_as(target)); registers target).u32() == 0)
        || (engine_core::typed_call!(crate::forms::FAMILY, 0x0051_9b00, crate::forms::package_target::targ_type(e, crate::word_as(target)); registers target).u32() == LIMIT)
    {
        let holder = e.vcall(p, SLOT_2, &args![]).u32();
        if holder == 0 {
            return false;
        }
        let form = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, holder)
        );
        if form == 0 {
            return false;
        }
        let word_c = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, form)
        );
        let base = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x007a_f430,
            engine_core::typed::leaf::word_at_20(e, form)
        );
        engine_core::typed_call!(super::FAMILY, 0x0089_1db0, super::actor_p3::actor_has_objects(e, crate::word_as(actor), crate::word_as(base), 0u32, 1u32, crate::word_as(word_c), crate::word_as(p + FIELD_108)))
    } else {
        if kind == 1 {
            let object = engine_core::typed_call!(crate::forms::FAMILY, 0x0068_0050, crate::forms::package_target::targ_object(e, crate::word_as(target)));
            engine_core::typed_call!(super::FAMILY, 0x0089_1db0, super::actor_p3::actor_has_objects(e, crate::word_as(actor), crate::word_as(object), 0u32, crate::word_as(count), 0u32, crate::word_as(p + FIELD_108)))
        } else {
            let object_type = engine_core::typed_call!(crate::forms::FAMILY, 0x0068_0080, crate::forms::package_target::targ_object_type(e, crate::word_as(target)));
            engine_core::typed_call!(super::FAMILY, 0x0089_1db0, super::actor_p3::actor_has_objects(e, crate::word_as(actor), 0u32, crate::word_as(object_type), crate::word_as(count), 0u32, crate::word_as(p + FIELD_108)))
        }
    }
}

// Typed from 0091fb30
pub fn middle_high_process_process_dialogue_activate(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
) -> bool {
    const SLOT: u32 = 0x27c;
    const LIMIT: u32 = 0x1c;
    const SLOT_2: u32 = 0x8c;
    const SLOT_3: u32 = 0x288;
    const ARGUMENT: u32 = 3;
    const ARGUMENT_2: u32 = 0x40;
    const MINUS_ONE: u32 = 0x0101_2054;
    const SLOT_4: u32 = 0x13c;
    const SLOT_5: u32 = 0x140;
    const SLOT_6: u32 = 0x100;
    const PLAYER: u32 = 0x011d_ea3c;
    const SLOT_7: u32 = 0x2bc;
    const ARGUMENT_3: u32 = 0x101;
    const ARGUMENT_4: u32 = 2;
    const SLOT_8: u32 = 0x7c8;
    let p = this.addr();
    let package = e.vcall(p, SLOT, &args![]).u32();
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x0041_ca90,
        crate::ai_queries::queries::package_type(e, crate::word_as(package))
    ))
    .u32()
        != LIMIT
    {
        e.vcall(p, SLOT_2, &args![actor]);
        e.vcall(p, SLOT_3, &args![actor, ARGUMENT]);
        e.vcall(actor, SLOT, &args![package]);
        return true;
    }
    if (e.mem.u32(p.wrapping_add(ARGUMENT_2)) == 0) && (!e.vcall(p, SLOT_2, &args![actor]).bool()) {
        e.vcall(p, SLOT_3, &args![actor, ARGUMENT]);
        return false;
    }
    let dialogue = e.vcall(p, SLOT, &args![]).u32();
    let target = engine_core::typed_call!(
        super::FAMILY,
        0x008d_80e0,
        super::operations::dialogue_package_get_target_of_conversation(e, crate::word_as(dialogue))
    )
    .addr();
    let starter = engine_core::typed_call!(
        super::FAMILY,
        0x009e_e040,
        super::operations::dialogue_package_get_actor_started_conversation(
            e,
            crate::word_as(dialogue)
        )
    )
    .addr();
    let minus_one = engine_core::x87::x87_quiet_bits(e.mem.u32(MINUS_ONE));
    if (!(engine_core::typed_call!(
        super::FAMILY,
        0x008e_95a0,
        super::fields::highprocess_read_u8_at_bd(e, crate::word_as(dialogue))
    ) != 0))
        && (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_2dd0,
            crate::forms::package::second_location(e, crate::word_as(dialogue))
        ) != 0)
    {
        let first = e
            .vcall(dialogue, SLOT_4, &args![starter, 0u32, minus_one, 1u32])
            .bool();
        let second = first
            && e.vcall(
                dialogue,
                SLOT_5,
                &args![target, actor, 0u32, minus_one, 1u32],
            )
            .bool();
        if !second {
            if (target == actor) && e.vcall(target, SLOT_6, &args![]).bool() {
                if (target != e.mem.u32(PLAYER))
                    && (!(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0067_27b0,
                        crate::forms::package::dialogue_do_not_control_target(
                            e,
                            crate::word_as(dialogue)
                        )
                    ) != 0))
                {
                    let target_process = engine_core::typed_call!(
                        engine_core::typed::leaf::FAMILY,
                        0x008d_8520,
                        engine_core::typed::leaf::word_at_68(e, target)
                    );
                    e.vcall(
                        target_process,
                        SLOT_7,
                        &args![target, 0u32, 0u32, u32::MAX, 1u32],
                    );
                }
            } else {
                e.vcall(p, SLOT_7, &args![actor, 0u32, 0u32, ARGUMENT_3, 0u32]);
            }
        } else {
            if target == e.mem.u32(PLAYER) {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_3170,
                    crate::cell_refs::object_refr_p4::tes_object_refr_activate(
                        e,
                        crate::word_as(actor),
                        crate::word_as(target),
                        crate::word_as(0u32),
                        crate::word_as(0u32),
                        crate::word_as(1u32)
                    )
                );
            } else {
                e.vcall(p, SLOT_3, &args![actor, ARGUMENT_4]);
            }
        }
        return true;
    }
    if actor == target {
        e.vcall(p, SLOT_3, &args![actor, 1u32]);
    } else {
        e.vcall(p, SLOT_8, &args![actor, 1u32]);
    }
    true
}

// Typed from 00921080
pub fn middle_high_process_get_furniture_marker_id(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x140;
    const FIELD_144: u32 = 0x144;
    const LIMIT: u8 = 0x7f;
    const SLOT: u32 = 0x1d0;
    const FRAME_BYTES: u32 = 0x10;
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let p = this.addr();
    let reference = e.mem.u32(p.wrapping_add(ARGUMENT));
    if (reference == 0) || (e.mem.u8(p + FIELD_144) == LIMIT) {
        return 0;
    }
    let node = e.vcall(reference, SLOT, &args![]).u32();
    let markers = engine_core::typed_call!(crate::scene::FAMILY, 0x00c5_4400, crate::scene::bsfurnituremarker::bs_furniture_marker_find(e,crate::word_as(node)); registers node).u32();
    if markers == 0 {
        return 0;
    }
    let index = u32::from(e.mem.u8(p + FIELD_144));
    let marker = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0050_94d0,
        crate::dispatch::forward::tesfurniture_forward_to_member(
            e,
            crate::word_as(markers),
            crate::word_as(index)
        )
    )
    .addr();
    e.with_stack(FRAME_BYTES, |e, copy| {
        for offset in [FIELD_0, FIELD_4, FIELD_8, FIELD_C] {
            let value = e.mem.u32(marker + offset);
            e.mem.set_u32(copy.addr() + offset, value);
        }
        engine_core::typed_call!(crate::forms::FAMILY, 0x0050_94b0, crate::forms::fields::tesfurniture_read_u8_at_e(e, crate::word_as(copy.addr())); registers copy.addr()).u32()
    })
}

// Typed from 00921120
pub fn middle_high_process_load_dynamic_idle(e: &mut Engine, this: Ptr, actor: u32) -> bool {
    const IDLE_MANAGER: u32 = 0x011c_b6a0;
    const ARGUMENT: u32 = 0x140;
    const PLAYER: u32 = 0x011d_ea3c;
    const SLOT: u32 = 0x1e4;
    let p = this.addr();
    let manager = e.mem.u32(IDLE_MANAGER);
    let reference = e.mem.u32(p.wrapping_add(ARGUMENT));
    let idle = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_0950,
        crate::forms::idle_manager::idle_to_play(
            e,
            crate::word_as(manager),
            crate::word_as(actor),
            crate::word_as(reference)
        )
    );
    let player = e.mem.u32(PLAYER);
    let animation = if actor == player {
        let first_person = engine_core::typed_call!(crate::game_update::FAMILY, 0x004e_af60, crate::game_update::readers::third_person(e, crate::word_as(player)); registers player).u32().to_le_bytes()[0];
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0095_0a60, crate::game_update::player_steps::animation(e, crate::word_as(player), crate::word_as(u32::from(first_person == 0))); words player, u32::from(first_person == 0))
    } else {
        e.vcall(actor, SLOT, &args![]).u32()
    };
    if (idle == 0) || (animation == 0) {
        return false;
    }
    let section = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_f160,
        crate::forms::methods::tes_idle_form_get_idle_anim_group_section(e, crate::word_as(idle))
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_8030,
        crate::animation::special::special_idle_replace(
            e,
            crate::word_as(animation),
            crate::word_as(idle),
            crate::word_as(actor),
            crate::word_as(section)
        )
    );
    let player = e.mem.u32(PLAYER);
    if (actor == player) && ((engine_core::typed_call!(crate::game_update::FAMILY, 0x004e_af60, crate::game_update::readers::third_person(e, crate::word_as(player)); registers player).u32().to_le_bytes()[0]) != 0) {
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_4210, crate::scripts::lifecycle::tesscriptfunctions_initialize_field_64c(e, crate::word_as(player), 0u8); words player, 0u32);
        let manager = e.mem.u32(IDLE_MANAGER);
        let reference = e.mem.u32(p.wrapping_add(ARGUMENT));
        let second = engine_core::typed_call!(crate::forms::FAMILY, 0x0060_0950, crate::forms::idle_manager::idle_to_play(e, crate::word_as(manager), crate::word_as(actor), crate::word_as(reference)));
        if second != 0 {
            let player = e.mem.u32(PLAYER);
            let animation = engine_core::typed_call!(crate::game_update::FAMILY, 0x0095_0a60, crate::game_update::player_steps::animation(e, crate::word_as(player), 1u8); words player, 1u32);
            if animation != 0 {
                let section = engine_core::typed_call!(crate::forms::FAMILY, 0x005f_f160, crate::forms::methods::tes_idle_form_get_idle_anim_group_section(e, crate::word_as(second)));
                engine_core::typed_call!(crate::animation::FAMILY, 0x0049_8030, crate::animation::special::special_idle_replace(e, crate::word_as(animation), crate::word_as(second), crate::word_as(actor), crate::word_as(section)));
            }
        }
        let player = e.mem.u32(PLAYER);
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_4210, crate::scripts::lifecycle::tesscriptfunctions_initialize_field_64c(e, crate::word_as(player), 1u8); words player, 1u32);
    }
    true
}

// Typed from 00921e00
pub fn middlehighprocess_initialize_offset(e: &mut Engine, this: u32) {
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FURNITURE_MARK_ORIGIN: u32 = 0x011f_426c;
    const FIELD_10: u32 = 0x10;
    for offset in [FIELD_0, FIELD_4, FIELD_8] {
        let value = e.mem.u32(FURNITURE_MARK_ORIGIN + offset);
        e.mem.set_u32((this + FIELD_10) + offset, value);
    }
}

// Typed from 00922650
pub fn middlehighprocess_set_offset(e: &mut Engine, this: u32, index: u32, value: u32) {
    const FIELD_7C: u32 = 0x7c;
    const STRIDE: u32 = 4;
    e.mem.set_u32((this + FIELD_7C) + (index * STRIDE), value);
}

// Typed from 00922960
pub fn middlehighprocess_test_reference_call(e: &mut Engine, reference: u32, actor: u32) -> bool {
    const SLOT: u32 = 0x1a0;
    const FRAME_BYTES: u32 = 4;
    const FOUND_FURNITURE_LIST: u32 = 0x011e_0424;
    const FURNITURE_SEARCH_SIT: u32 = 0x011e_040c;
    if (actor == 0) || (reference == 0) {
        return false;
    }
    if ((engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_0d80,
        engine_core::typed::leaf::form_flag_20(e, reference)
    )) || engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_77c0,
        crate::game_update::changes::form_temporary(e, crate::word_as(reference))
    )) || (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_0da0,
        engine_core::typed::leaf::form_flag_800(e, reference)
    )) {
        return false;
    }
    if e.vcall(actor, SLOT, &args![0u32]).bool()
        && (!engine_core::typed_call!(
            super::FAMILY,
            0x0088_59e0,
            super::actor_p2_speed::may_use_reference(
                e,
                crate::word_as(actor),
                crate::word_as(reference)
            )
        ))
    {
        return false;
    }
    let already = e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), reference);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_65d0,
            crate::forms::record_values::list_contains(
                e,
                crate::word_as(FOUND_FURNITURE_LIST),
                crate::word_as(slot.addr())
            )
        )
    });
    if (already
        || (!engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8680,
            crate::cell_refs::methods::tes_object_refr_is_furniture(e, crate::word_as(reference))
        )))
        || (!engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8260,
            crate::cell_refs::object_refr_p2::tes_object_refr_has_free_marker(
                e,
                crate::word_as(reference),
                crate::word_as(0u32)
            )
        ))
    {
        return false;
    }
    if (engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7790,
        crate::cell_refs::refr_ownership::owner(e, crate::word_as(reference))
    ) != 0)
        && (!engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_85e0,
            crate::cell_refs::scene_effects::tes_object_refr_is_an_owner(
                e,
                crate::word_as(reference),
                crate::word_as(actor),
                crate::word_as(1u32)
            )
        ))
        .bool())
    {
        return false;
    }
    let space = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5ca0,
        crate::cell_refs::components::tes_object_refr_get_space(e, crate::word_as(reference))
    );
    if space
        != engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5ca0,
            crate::cell_refs::components::tes_object_refr_get_space(e, crate::word_as(actor))
        )
    {
        return false;
    }
    let base = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, reference)
    );
    let sit = e.mem.u8(FURNITURE_SEARCH_SIT) != 0;
    let usable = if sit {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_93f0,
            crate::forms::records::tes_furniture_can_sit_on(e, crate::word_as(base))
        )
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_9420,
            crate::forms::records::tes_furniture_can_sleep_on(e, crate::word_as(base))
        )
    };
    if usable {
        e.with_stack(FRAME_BYTES, |e, slot| {
            e.mem.set_u32(slot.addr(), reference);
            crate::forms::unplaced_a_005::prepend(e, FOUND_FURNITURE_LIST, slot.addr());
        });
    }
    false
}

// Typed from 00926980
pub fn middlehighprocess_invoke_controller_get_proxy(e: &mut Engine, this: u32, velocity: u32) {
    const FRAME_BYTES: u32 = 0x1c;
    e.with_stack(FRAME_BYTES, |e, vector| {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, vector)
        );
        let proxy = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_e750,
            crate::dispatch::scene::character_proxy(e, crate::word_as(this))
        );
        if proxy != 0 {
            let made = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x004a_3e00,
                crate::dispatch::math::havok_vector(
                    e,
                    crate::word_as(vector),
                    crate::word_as(velocity)
                )
            )
            .addr();
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00ca_c960,
                crate::havok::world::proxy_set_velocity(
                    e,
                    crate::word_as(proxy),
                    crate::word_as(made)
                )
            );
        }
    });
}

// Typed from 00937380
pub fn modifierlist_update_actor_value_info(e: &mut Engine, this: Ptr, modifier: u32) {
    const FIELD_44: u32 = 0x44;
    const FRAME_BYTES: u32 = 4;
    if modifier == 0 {
        return;
    }
    let kind = i8::from_ne_bytes(
        engine_core::typed_call!(
            super::FAMILY,
            0x0093_73f0,
            super::movement::byte_at_0(e, crate::word_as(modifier))
        )
        .to_ne_bytes(),
    );
    let info = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0066_e920,
        crate::forms::component_queries::actor_value_info_by_index(
            e,
            crate::word_as(i32::from(kind))
        )
    );
    if (info != 0) && ((e.mem.u32(info + FIELD_44) & 1) != 0) {
        engine_core::typed_call!(crate::ai::FAMILY, 0x0093_7280, crate::ai::combat_decisions::store_modifier_slot(e, crate::word_as(this), crate::word_as(kind), crate::word_as(modifier)); inline);
    } else {
        e.with_stack(FRAME_BYTES, |e, slot| {
            e.mem.set_u32(slot.addr(), modifier);
            crate::forms::unplaced_a_005::prepend(e, this, slot);
        });
    }
}

// Typed from 00937400
pub fn modifierlist_update_actor_value_info_2(e: &mut Engine, this: Ptr, modifier: u32) {
    const FIELD_44: u32 = 0x44;
    const P_FAST_MODIFIERS: u32 = 0xc;
    const FRAME_BYTES: u32 = 4;
    if modifier == 0 {
        return;
    }
    let kind = i8::from_ne_bytes(
        engine_core::typed_call!(
            super::FAMILY,
            0x0093_73f0,
            super::movement::byte_at_0(e, crate::word_as(modifier))
        )
        .to_ne_bytes(),
    );
    let info = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0066_e920,
        crate::forms::component_queries::actor_value_info_by_index(
            e,
            crate::word_as(i32::from(kind))
        )
    );
    if ((info != 0) && ((e.mem.u32(info + FIELD_44) & 1) != 0))
        && (e.mem.u32(this.byte_add(P_FAST_MODIFIERS).addr()) != 0)
    {
        let kind = i8::from_ne_bytes(
            engine_core::typed_call!(
                super::FAMILY,
                0x0093_73f0,
                super::movement::byte_at_0(e, crate::word_as(modifier))
            )
            .to_ne_bytes(),
        );
        let collection = e.mem.u32(this.byte_add(P_FAST_MODIFIERS).addr());
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0093_8060,
            crate::ai::combat_behavior::modifierlist_clear(
                e,
                crate::word_as(collection),
                crate::word_as(i32::from(kind))
            )
        );
    } else {
        e.with_stack(FRAME_BYTES, |e, slot| {
            e.mem.set_u32(slot.addr(), modifier);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(this),
                    crate::word_as(slot)
                )
            );
            let item = e.mem.u32(slot.addr());
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(item))
            );
        });
    }
}

// Typed from 00937c60
pub fn modifier_list_load_game_ov2(e: &mut Engine, this: Ptr, buffer: u32) {
    const ARGUMENT: u32 = 8;
    const STEP: u32 = 4;
    const ARGUMENT_2: u32 = 4;
    const FIELD_1: u32 = 1;
    let count = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4a60,
        crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
    );
    let mut index = 0u32;
    while index < count {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
        )
        .addr();
        let modifier = if block != 0 {
            engine_core::abi::RetVal::into_ret(
                e.inline_helper()
                    .call(0x0093_7d30, &engine_core::args![Ptr::<()>::new(block)])
                    .ptr::<()>(),
            )
            .ptr::<()>()
            .addr()
        } else {
            0u32
        };
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(modifier),
                1u32
            )
        );
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(modifier.wrapping_add(STEP)),
                crate::word_as(ARGUMENT_2)
            )
        );
        engine_core::typed_call!(
            super::FAMILY,
            0x0093_7380,
            modifierlist_update_actor_value_info(e, crate::word_as(this), crate::word_as(modifier)); inline);
        index += FIELD_1;
    }
}

// Typed from 0093a740
pub fn playercharacter_address_of_b_ai_controlled_from_pos(e: &mut Engine, this: Ptr) -> bool {
    const B_AI_CONTROLLED_FROM_POS: u32 = 0x799;
    const B_AI_CONTROLLED_TO_POS: u32 = 0x798;
    const B_AI_CONTROLLED_ACTIVATE: u32 = 0x79a;
    const B_AI_CONTROLLED_PACKAGE: u32 = 0x79b;
    (((e.mem.u8(this.byte_add(B_AI_CONTROLLED_FROM_POS).addr()) != 0)
        || (e.mem.u8(this.byte_add(B_AI_CONTROLLED_TO_POS).addr()) != 0))
        || (e.mem.u8(this.byte_add(B_AI_CONTROLLED_ACTIVATE).addr()) != 0))
        || (e.mem.u8(this.byte_add(B_AI_CONTROLLED_PACKAGE).addr()) != 0)
}

// Typed from 0094df30
pub fn playercharacter_initialize_step(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const STEP: u32 = 0x7a0;
    const COUNT: u32 = 3;
    const VALUE: u32 = 4;
    let source = this.addr().wrapping_add(STEP);
    for word in 0..COUNT {
        let value = e.mem.u32(source + VALUE * word);
        e.mem.set_u32(out.addr() + VALUE * word, value);
    }
    out
}

// Typed from 0094ec90
pub fn build_inv_string_callback(e: &mut Engine, item: Ptr, output: Ptr) -> bool {
    const INVENTORY_PREFIX_WORN: u32 = 0x0108_b184;
    const INVENTORY_PREFIX_CARRIED: u32 = 0x0101_1584;
    const FRAME_BYTES: u32 = 0x114;
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 0x104;
    const FORMAT_INVENTORY_ITEM: u32 = 0x0108_b174;
    if (!output.is_null()) && (!item.is_null()) {
        let worn = engine_core::typed_call!(crate::forms::FAMILY, 0x004b_ddd0, crate::forms::record_streams::item_change_get_worn(e, crate::word_as(item), 0u8); words item, 0u32);
        let prefix = if worn {
            INVENTORY_PREFIX_WORN
        } else {
            INVENTORY_PREFIX_CARRIED
        };
        let form = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, item)
        );
        let id = component_form_id_of(e, form);
        let name = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_e2d0,
            crate::forms::operations::item_change_get_full_name(e, crate::word_as(item))
        );
        let count = {
            let node = item.addr();
            engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, node)
            )
        };
        e.with_stack(FRAME_BYTES, |e, frame| {
            let buffer = frame.addr() + FIELD_4;
            e.call(
                0x0040_6d00,
                &args![
                    buffer,
                    ARGUMENT,
                    FORMAT_INVENTORY_ITEM,
                    prefix,
                    count,
                    name,
                    id
                ],
            );
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_4820,
                crate::magic::operations::bs_string_append(
                    e,
                    crate::word_as(output),
                    crate::word_as(buffer)
                )
            );
        });
    }
    false
}

// Typed from 009500a0
pub fn player_character_stop_vanity_mode(e: &mut Engine, _this: Ptr) {
    const VANITY_SAVED_FLAG: u32 = 0x011e_07b9;
    const VANITY_SAVED_VALUE: u32 = 0x011e_07bc;
    const VANITY_RESTORED_VALUE: u32 = 0x011e_0b5c;
    const VANITY_ACTIVE: u32 = 0x011e_07b8;
    const VANITY_FLAG_07C3: u32 = 0x011e_07c3;
    const VANITY_FLAG_07C1: u32 = 0x011e_07c1;
    const VANITY_VALUE_07C8: u32 = 0x011e_07c8;
    const VANITY_VALUE_07C4: u32 = 0x011e_07c4;
    const VANITY_VALUE_0B58: u32 = 0x011e_0b58;
    const VANITY_VALUE_0B60: u32 = 0x011e_0b60;
    const VANITY_VALUE_07DC: u32 = 0x011e_07dc;
    if e.mem.u8(VANITY_SAVED_FLAG) != 0 {
        let saved = e.mem.f32(VANITY_SAVED_VALUE);
        e.mem.set_f32(VANITY_RESTORED_VALUE, saved);
    }
    e.mem.set_u8(VANITY_ACTIVE, 0u8);
    e.mem.set_u8(VANITY_SAVED_FLAG, 0u8);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0077_1700,
        crate::interface::hud_main_menu::hud_main_menu_set_menu_mode(e, crate::word_as(1u32))
    );
    e.mem.set_u8(VANITY_FLAG_07C3, 1u8);
    e.mem.set_u8(VANITY_FLAG_07C1, 0u8);
    for address in [
        VANITY_VALUE_07C8,
        VANITY_VALUE_07C4,
        VANITY_VALUE_0B58,
        VANITY_VALUE_0B60,
        VANITY_VALUE_07DC,
    ] {
        e.mem.set_f32(address, 0.0f32);
    }
}

// Typed from 00950460
pub fn player_character_force_temp_1st_person(e: &mut Engine, this: Ptr, keep_sights: u8) -> bool {
    const B_TEMP1ST_PERSON: u32 = 0x64f;
    const FIELD_64A: u32 = 0x64a;
    const B_TEMP1ST_PERSON_SWITCH_BACK: u32 = 0x650;
    let player = this.addr();
    engine_core::typed_call!(
        super::FAMILY,
        0x0095_00a0,
        player_character_stop_vanity_mode(e, crate::word_as(this)); inline);
    e.mem.set_u8(this.byte_add(B_TEMP1ST_PERSON).addr(), 1);
    if (keep_sights == 0)
        && (engine_core::typed_call!(
            super::FAMILY,
            0x008b_bc10,
            super::actor_p6::iron_sights(e, crate::word_as(player))
        ) != 0)
    {
        engine_core::typed_call!(super::FAMILY, 0x008b_b650, super::actor_p6::set_iron_sights(e, crate::word_as(player), 0u8, 0u8, 0u8); words player, 0u32, 0u32, 0u32);
    }
    engine_core::typed_call!(super::FAMILY, 0x0089_4cc0, super::actor_steps::set_block(e, crate::word_as(player), 0u8); words player, 0u32);
    if keep_sights != 0 {
        let model = engine_core::typed_call!(super::FAMILY, 0x0095_0bb0, super::actor_update::player_3d(e, crate::word_as(this), 0u8); words this, 0u32);
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0045_6610,
            crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(model))
        ) {
            return false;
        }
    } else {
        if e.mem.u8(player + FIELD_64A) == 0 {
            let model = engine_core::typed_call!(super::FAMILY, 0x0095_0bb0, super::actor_update::player_3d(e, crate::word_as(this), 0u8); words this, 0u32);
            if !engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0045_6610,
                crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(model))
            ) {
                let model = engine_core::typed_call!(super::FAMILY, 0x0095_0bb0, super::actor_update::player_3d(e, crate::word_as(this), 0u8); words this, 0u32);
                engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(model), 1u8); words model, 1u32);
            }
            return false;
        }
    }
    e.mem
        .set_u8(this.byte_add(B_TEMP1ST_PERSON_SWITCH_BACK).addr(), 1);
    engine_core::typed_call!(crate::game_update::FAMILY, 0x0095_0110, crate::game_update::player_steps::set_first_person(e, crate::word_as(this), 1u8); words this, 1u32)
}

// Typed from 00952d60
pub fn player_character_build_path_to_target(
    e: &mut Engine,
    _this: Ptr,
    target: u32,
    path: u32,
    _unused_3: u32,
) {
    const PLAYER_POINTER: u32 = 0x011d_ea3c;
    const FRAME_BYTES: u32 = 0xa0;
    const FIELD_28: u32 = 0x28;
    const FIELD_50: u32 = 0x50;
    const FIELD_5C: u32 = 0x5c;
    const ARGUMENT: u32 = 2;
    if (target == 0) || (path == 0) {
        return;
    }
    let player = e.mem.u32(PLAYER_POINTER);
    e.with_stack(FRAME_BYTES, |e, frame| {
        let target_location = frame.addr() + FIELD_28;
        let from_location = frame.addr();
        let lock_data = frame.addr() + FIELD_50;
        let scratch_path = frame.addr() + FIELD_5C;
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006d_cd70,
            crate::pathing::location::new_from_reference(
                e,
                crate::word_as(target_location),
                crate::word_as(player)
            )
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006d_cd70,
            crate::pathing::location::new_from_reference(
                e,
                crate::word_as(from_location),
                crate::word_as(target)
            )
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006f_48b0,
            crate::pathing::teleport::teleport_path_new(e, crate::word_as(scratch_path))
        );
        engine_core::typed_call!(
            crate::door_lock::FAMILY,
            0x0050_2670,
            crate::door_lock::actor_lock_data_actor_lock_data(
                e,
                crate::word_as(lock_data),
                crate::word_as(player)
            )
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006f_4990,
            crate::pathing::teleport::teleport_path_clear(e, crate::word_as(path))
        );
        let built = e
            .call(
                0x006d_4f70,
                &args![target_location, from_location, path, lock_data, ARGUMENT],
            )
            .bool();
        if !built {
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006f_4990,
                crate::pathing::teleport::teleport_path_clear(e, crate::word_as(path))
            );
        }
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006f_4930,
            crate::pathing::teleport::teleport_path_dtor(e, crate::word_as(scratch_path))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(from_location))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(target_location))
        );
    });
}

// Typed from 00952ff0
pub fn playercharacter_update_node_camera_1st_slot(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    const NODE_CAMERA_1ST_SLOT: u32 = 0x011e_07d0;
    const B3RD_PERSON: u32 = 0x64a;
    const COUNT: u32 = 3;
    const STRIDE: u32 = 4;
    let node = e.mem.u32(NODE_CAMERA_1ST_SLOT);
    if (!(e.mem.u8(this.byte_add(B3RD_PERSON).addr()) != 0)) && (node != 0) {
        let source = engine_core::typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(node))
        );
        for i in 0..COUNT {
            let word = e.mem.u32(source + i * STRIDE);
            e.mem.set_u32(out + i * STRIDE, word);
        }
    } else {
        engine_core::typed_call!(
            super::FAMILY,
            0x008a_2fa0,
            super::actor_p3::fn_008a2fa0(e, crate::word_as(this), crate::word_as(out))
        );
    }
    out
}

// Typed from 00958ec0
pub fn playercharacter_invoke_b3rd_person(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const B3RD_PERSON: u32 = 0x64a;
    const FIELD_64D: u32 = 0x64d;
    const FIELD_210: u32 = 0x210;
    const FIELD_638: u32 = 0x638;
    const FIELD_63C: u32 = 0x63c;
    const LIMIT: u32 = 3;
    const FIELD_644: u32 = 0x644;
    const FIELD_65C: u32 = 0x65c;
    const CHARACTER_PROGRESSION: u32 = 0x878;
    let player = this.addr();
    engine_core::typed_call!(
        super::FAMILY,
        0x008a_a9a0,
        super::actor_save_load::finish_init_load_game(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    if engine_core::typed_call!(super::FAMILY, 0x0095_0bb0, super::actor_update::player_3d(e, crate::word_as(this), 1u8); words this, 1u32)
        != 0
    {
        let third_person = e.mem.u8(this.byte_add(B3RD_PERSON).addr()) != 0;
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0095_0110, crate::game_update::player_steps::set_first_person(e, crate::word_as(this), crate::word_as(u32::from(!third_person))); words this, u32::from(!third_person));
        if e.mem.u8(player + FIELD_64D) != 0 {
            e.inline_helper()
                .call(0x0095_0340, &engine_core::args![this, 1u8])
                .bool();
        }
    }
    let progress = e.mem.u32(player + FIELD_210);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_6130,
        crate::magic::active_effect::fn_00806130(e, crate::word_as(progress), crate::word_as(this))
    );
    if (e.mem.u32(player + FIELD_638) != 0) && (e.mem.u32(player + FIELD_63C) != LIMIT) {
        let body = e.mem.u32(player + FIELD_638);
        let mode = e.mem.u32(player + FIELD_63C);
        let strength = e.mem.f32(player + FIELD_644);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0095_f930,
            crate::ai::player_character_p3::player_character_create_mouse_spring(
                e,
                crate::word_as(this),
                crate::word_as(body),
                crate::word_as(mode),
                crate::word_as(strength)
            )
        );
    }
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_cec0,
        crate::magic::hit_effects::clear_hit_flag(e)
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0082_5990,
        crate::magic::effect_processing::night_eye_effect_apply_visual_effect(e)
    );
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0094_7c90,
        crate::game_update::player_steps::set_last_good_position(e, crate::word_as(this))
    );
    let fov = e.mem.f32(player + FIELD_65C);
    engine_core::typed_call!(
        super::FAMILY,
        0x0095_0610,
        super::lifecycle::playercharacter_update_f_fov(
            e,
            crate::word_as(this),
            crate::word_as(fov)
        )
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x008d_0600,
        super::process_lists::print_lists(
            e,
            crate::word_as(player + CHARACTER_PROGRESSION),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// Typed from 0095e900
pub fn playercharacter_initialize_globals(e: &mut Engine) {
    const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
    const P_PENDING_POISON: u32 = 0x758;
    const LIMIT: i8 = 2;
    const SLOT: u32 = 0x148;
    const TYPE_EQUIPPABLE: u32 = 0x0118_3998;
    const FIELD_5: u32 = 5;
    const FIELD_9: u32 = 9;
    const SLOT_2: u32 = 0x17c;
    let player = Ptr::<()>::new(e.mem.u32(PLAYER_CHARACTER));
    if e.mem.u32(player.byte_add(P_PENDING_POISON).addr()) == 0 {
        return;
    }
    let answer = i8::from_ne_bytes(
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_3fa0,
            crate::interface::interface_cpp::interface_get_message_menu_result(e)
        )
        .to_ne_bytes(),
    );
    if answer == LIMIT {
        let process = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x008d_8520,
            engine_core::typed::leaf::word_at_68(e, player)
        );
        let held = e.vcall(process, SLOT, &args![]).u32();
        let weapon = if held != 0 {
            let object = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0044_ddc0,
                engine_core::typed::leaf::word_at_8(e, held)
            );
            component_cast_form_to(e, object, TYPE_EQUIPPABLE)
        } else {
            0u32
        };
        if weapon != 0 {
            for code in [FIELD_5, FIELD_9] {
                let value = e.mem.u32(player.byte_add(P_PENDING_POISON).addr());
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x005f_5950,
                    crate::forms::challenge::count_event(
                        e,
                        crate::word_as(code),
                        crate::word_as(1u32),
                        crate::word_as(value),
                        crate::word_as(0u32),
                        crate::word_as(0u32),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                );
            }
            let value = e.mem.u32(player.byte_add(P_PENDING_POISON).addr());
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_dd20,
                crate::forms::component_queries::inventorychanges_set_rank(
                    e,
                    crate::word_as(held),
                    crate::word_as(value)
                )
            );
            let value = e.mem.u32(player.byte_add(P_PENDING_POISON).addr());
            e.vcall(
                player.addr(),
                SLOT_2,
                &args![value, 0u32, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
            );
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_4af0,
                crate::interface::interface_cpp::fn_00704af0(e)
            );
        }
    }
    e.mem.set_u32(player.byte_add(P_PENDING_POISON).addr(), 0);
}

// Typed from 00961d50
pub fn player_character_death_menu(e: &mut Engine) {
    const FLAG: u32 = 0x011e_07c0;
    const POINTER: u32 = 0x011d_e134;
    const LIMIT: i8 = 2;
    e.mem.set_u8(FLAG, 0);
    let result = i8::from_ne_bytes(
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_3fa0,
            crate::interface::interface_cpp::interface_get_message_menu_result(e)
        )
        .to_ne_bytes(),
    );
    if result == 1 {
        let manager = e.mem.u32(POINTER);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0085_12f0,
            crate::save::manager_ops::bgssaveloadmanager_load_most_recent_save_game(
                e,
                crate::word_as(manager)
            )
        );
    } else {
        if result == LIMIT {
            engine_core::typed_call!(crate::interface::FAMILY, 0x007d0a70, crate::interface::menu_selection::start_choose_main_menu(e); registers );
        }
    }
}

// Typed from 00961f90
pub fn player_character_reset_magic_cast_sound(e: &mut Engine, this: Ptr) {
    const FIELD_7F8: u32 = 0x7f8;
    const SOUND_HANDLE_SIZE: u32 = 0xc;
    const I_SELECTED_SPELL_CAST_SOUND_ID: u32 = 0x7f4;
    let handle = this.addr() + FIELD_7F8;
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8ce0,
        crate::bs_audio::handle::is_valid(e, crate::word_as(handle))
    ))
    .bool()
    {
        e.with_stack(SOUND_HANDLE_SIZE, |e, fresh| {
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_a250,
                crate::extra_data::access::sound_handle_init(e, crate::word_as(fresh))
            );
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8900,
                crate::extra_data::access::sound_handle_copy(
                    e,
                    crate::word_as(handle),
                    crate::word_as(fresh)
                )
            );
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(fresh))
            );
        });
        e.mem
            .set_u32(this.byte_add(I_SELECTED_SPELL_CAST_SOUND_ID).addr(), 0);
    }
}

// Typed from 00962030
pub fn playercharacter_invoke_sound_handle_is_valid(e: &mut Engine, this: Ptr, index: u32) {
    const SOUND_HANDLE_SIZE: u32 = 0xc;
    const STEP: u32 = 0x804;
    const SLOT: u32 = 0x1f4;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const SLOT_2: u32 = 0x1d0;
    const ARGUMENT: u32 = 2;
    let handle = this
        .addr()
        .wrapping_add(index.wrapping_mul(SOUND_HANDLE_SIZE))
        .wrapping_add(STEP);
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8ce0,
        crate::bs_audio::handle::is_valid(e, crate::word_as(handle))
    ))
    .bool()
    {
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_88f0,
            crate::bs_audio::handle::stop(e, crate::word_as(handle))
        );
        let position = e.vcall(this.addr(), SLOT, &args![]).u32();
        let x = e.mem.u32(position);
        let y = e.mem.u32(position + FIELD_4);
        let z = e.mem.u32(position + FIELD_8);
        e.call(0x00ad_8b60, &args![handle, x, y, z]);
        let follow = e.vcall(this.addr(), SLOT_2, &args![]).u32();
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8f20,
            crate::bs_audio::handle::set_object_to_follow(
                e,
                crate::word_as(handle),
                crate::word_as(follow)
            )
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
        );
    } else {
        let sound_form = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_dee0,
            crate::magic::effect_words::fn_0040dee0(e, crate::word_as(index))
        );
        if sound_form != 0 {
            let key = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, sound_form)
            );
            e.with_stack(SOUND_HANDLE_SIZE, |e, out| {
                let created = e
                    .call(0x0093_3150, &args![this, out, key, 0u32, ARGUMENT, 1u32])
                    .u32();
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8900,
                    crate::extra_data::access::sound_handle_copy(
                        e,
                        crate::word_as(handle),
                        crate::word_as(created)
                    )
                );
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0048_3710,
                    crate::dispatch::refs::nothing_1(e, crate::word_as(out))
                );
            });
        }
    }
}

// Typed from 00962490
pub fn playercharacter_invoke_smart_pointer_assign(
    e: &mut Engine,
    this: Ptr,
    value: u32,
    first_person: u8,
) {
    const VALUE: u32 = 0x864;
    const VALUE_2: u32 = 0x868;
    let slot = if first_person != 0 { VALUE } else { VALUE_2 };
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.addr() + slot),
            crate::word_as(value)
        )
    );
}

// Typed from 0096aca0
pub fn processarray_invoke_element_count(e: &mut Engine, this: Ptr, count: i32) {
    const FRAME_BYTES: u32 = 4;
    const FIELD_1: u32 = 1;
    let old_count = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_8930, crate::dispatch::scene::array_size(e, crate::word_as(this)); registers this).u32();
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_ad30,
        crate::ai::run_0096ad00::fn_0096ad30(
            e,
            crate::word_as(this),
            crate::word_as(old_count.wrapping_add(u32::from_ne_bytes(count.to_ne_bytes())))
        )
    );
    let mut index = old_count;
    while index < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_8930, crate::dispatch::scene::array_size(e, crate::word_as(this)); registers this).u32() {
        e.with_stack(FRAME_BYTES, |e, zero| {
            engine_core::typed_call!(crate::process::FAMILY, 0x0096_ae90, crate::process::array::set_element(e, crate::word_as(this), crate::word_as(index), crate::word_as(zero)));
        });
        index += FIELD_1;
    }
}

// Typed from 0096bc50
pub fn query_level_begin(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x100;
    const FIELD_1: u32 = 1;
    let list = this.addr() + FIELD_4;
    let mut count = 0u32;
    let mut index = engine_core::typed_call!(
        crate::process::FAMILY,
        0x005d_e0f0,
        crate::process::array::level_head(e, crate::word_as(list), 0u32)
    );
    while index
        < engine_core::typed_call!(
            crate::process::FAMILY,
            0x005b_e5c0,
            crate::process::array::level_tail(e, crate::word_as(list), 0u32)
        )
    {
        let actor = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0096_8670,
            crate::dispatch::refs::array_item(e, crate::word_as(list), crate::word_as(index))
        );
        if (actor != 0) && e.vcall(actor, SLOT, &args![]).bool() {
            count = count.wrapping_add(1);
        }
        index += FIELD_1;
    }
    count
}

// Typed from 0097b880
pub fn combat_action_attack_grenade_flush_target_execute(
    e: &mut Engine,
    _this: Ptr,
    controller: u32,
    _unused_2: u32,
) {
    const ARGUMENT: u32 = 0x3c;
    let state = component_controller_state(e, controller);
    let state_again = component_controller_state(e, controller);
    let target = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0077_8970,
        crate::interface::fields::hudmainmenu_read_u32_at_18c(e, crate::word_as(state_again))
    );
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    let procedure = if block != 0 {
        let flag = u32::from(engine_core::typed_call!(
            super::FAMILY,
            0x0097_b960,
            super::fields::combatactions_read_u8_at_76(e, crate::word_as(Ptr::<()>::new(state)))
        ));
        let location = engine_core::typed_call!(
            super::FAMILY,
            0x0097_b940,
            super::methods::combatactions_get(e, crate::word_as(Ptr::<()>::new(target)))
        )
        .addr();
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::ai::FAMILY, 0x009c_aee0, crate::ai::combat_behavior::combatprocedureattackgrenade_construct(e, crate::word_as(block), crate::word_as(location), crate::word_as(flag)); words block, location, flag)).u32()
    } else {
        0u32
    };
    e.call(0x0098_0110, &args![controller, procedure]);
}

// Typed from 0097bd20
pub fn combat_action_move_check_location_identical(
    e: &mut Engine,
    controller: u32,
    location: u32,
) -> bool {
    const SLOT: u32 = 0x34;
    const LIMIT: u32 = 6;
    const FRAME_BYTES: u32 = 0xc;
    const LIMIT_2: u32 = 4;
    let procedure = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(controller))
    );
    if procedure == 0 {
        return false;
    }
    let state = component_controller_state(e, controller);
    let target = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0077_8970,
        crate::interface::fields::hudmainmenu_read_u32_at_18c(e, crate::word_as(state))
    );
    if (target == 0)
        || (engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(target))
        ) != location)
    {
        return false;
    }
    let kind = e.vcall(procedure, SLOT, &args![]).u32();
    if kind == LIMIT {
        let target_location = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(target))
        );
        if target_location
            != engine_core::typed_call!(
                crate::sky::FAMILY,
                0x0063_9b40,
                crate::sky::precipitation::word_at_3c(e, crate::word_as(procedure))
            )
        {
            return false;
        }
        if engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0044_edb0,
            crate::facegen::keyframe::word_at_10(e, crate::word_as(target))
        ) != 0
        {
            let target_index = engine_core::typed_call!(
                crate::facegen::FAMILY,
                0x0044_edb0,
                crate::facegen::keyframe::word_at_10(e, crate::word_as(target))
            );
            if target_index
                != engine_core::typed_call!(
                    super::FAMILY,
                    0x009e_32d0,
                    super::fields::detailedactorpathhandler_read_u32_at_38(
                        e,
                        crate::word_as(procedure)
                    )
                )
            {
                return false;
            }
        } else {
            let differs = e.with_stack(FRAME_BYTES, |e, point| {
                let point = engine_core::typed_call!(super::FAMILY, 0x0097_be80, combatactions_get_offset(e, Ptr::new(procedure), point.addr()); inline);
                let position = engine_core::typed_call!(
                    super::FAMILY,
                    0x0097_b940,
                    super::methods::combatactions_get(e, crate::word_as(Ptr::<()>::new(target)))
                )
                .addr();
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_9090,
                    crate::cell_refs::operations::multi_bound_marker_data_differs(
                        e,
                        crate::word_as(position),
                        crate::word_as(point)
                    )
                )
            });
            if differs {
                return false;
            }
        }
        if engine_core::typed_call!(
            super::FAMILY,
            0x0097_be60,
            super::methods::combatactions_get_offset(
                e,
                crate::word_as(Ptr::<()>::new(target)),
                1u32
            )
        ) {
            return false;
        }
        true
    } else {
        if kind == LIMIT_2 {
            if !engine_core::typed_call!(
                super::FAMILY,
                0x0097_be60,
                super::methods::combatactions_get_offset(
                    e,
                    crate::word_as(Ptr::<()>::new(target)),
                    1u32
                )
            ) {
                return false;
            }
            let target_location = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(target))
            );
            if target_location
                != engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x0082_5c00,
                    crate::scene::frame::word_at_14(e, crate::word_as(procedure))
                )
            {
                return false;
            }
            true
        } else {
            false
        }
    }
}

// Typed from 0097be80
pub fn combatactions_get_offset(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    const FIELD_14: u32 = 0x14;
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    let point = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this.addr() + FIELD_14)
    );
    for offset in [FIELD_0, FIELD_4, FIELD_8] {
        let word = e.mem.u32(point + offset);
        e.mem.set_u32(out + offset, word);
    }
    out
}

// Typed from 0097cdb0
pub fn combat_action_flee_execute(e: &mut Engine, _this: Ptr, controller: u32, _unused_2: u32) {
    const ARGUMENT: u32 = 2;
    const ARGUMENT_2: u32 = 0x40;
    const RECORD: u32 = 0x011c_e6e4;
    let state = component_controller_state(e, controller);
    engine_core::typed_call!(crate::facegen::FAMILY, 0x0097_ce70, crate::facegen::ninode::set_apply_rot_to_parent(e, crate::word_as(state), crate::word_as(ARGUMENT)); words state, ARGUMENT);
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_2))
    )
    .addr();
    let procedure = if block != 0 {
        let value = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(RECORD))
        );
        let distance = engine_core::x87::x87_quiet_bits(e.mem.u32(value));
        let state = component_controller_state(e, controller);
        let cover = engine_core::typed_call!(
            super::FAMILY,
            0x0097_b050,
            super::fields::combatactions_read_u32_at_e4(e, crate::word_as(Ptr::<()>::new(state)))
        );
        engine_core::typed_call!(super::FAMILY, 0x009d_6030, super::methods::construct_4(e, crate::word_as(block), crate::word_as(cover), crate::word_as(distance), 1u8, 1u8); words block, cover, distance, 1u32, 1u32).addr()
    } else {
        0u32
    };
    e.call(0x0098_01b0, &args![controller, procedure]);
}

// Typed from 0097cf10
pub fn combat_action_activate_combat_item_execute(
    e: &mut Engine,
    _this: Ptr,
    controller: u32,
    kind: u32,
) {
    const STEP: u32 = 0x11;
    const ARGUMENT: u32 = 0x1c;
    const FIELD_4: u32 = 4;
    let state = component_controller_state(e, controller);
    let item = e
        .call(
            0x0097_cfc0,
            &args![Ptr::<()>::new(state), kind.wrapping_sub(STEP)],
        )
        .u32();
    if item == 0 {
        return;
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    let procedure = if block != 0 {
        let first = e.mem.u32(item);
        let second = e.mem.u32(item + FIELD_4);
        engine_core::typed_call!(
            super::FAMILY,
            0x009c_a5f0,
            super::operations::combat_procedure_activate_object_construct(
                e,
                crate::word_as(block),
                crate::word_as(first),
                crate::word_as(second)
            )
        )
        .addr()
    } else {
        0u32
    };
    e.call(0x0098_0110, &args![controller, procedure]);
}

// Typed from 0097ee60
pub fn get_count(e: &mut Engine, this: Ptr, source: Ptr) -> u32 {
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    const FIELD_C: u32 = 0xc;
    for i in 0..COUNT {
        let word = e.mem.u32(source.addr() + VALUE * i);
        e.mem.set_u32(this.addr() + VALUE * i, word);
    }
    e.mem.u32(source.addr() + FIELD_C)
}

// Typed from 0097f240
pub fn update_frame_bytes(e: &mut Engine, this: Ptr, value: f32) {
    const FRAME_BYTES: u32 = 4;
    const FIELD_E0: u32 = 0xe0;
    let word = e.with_stack(FRAME_BYTES, |e, local| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5de0,
            crate::cell_refs::methods::extradataobjects_construct(
                e,
                crate::word_as(local),
                crate::word_as(engine_core::x87::x87_quiet_bits(value.to_bits()))
            )
        );
        e.mem.u32(local.addr())
    });
    e.mem.set_u32(this.addr() + FIELD_E0, word);
}

// Typed from 0097f310
pub fn combat_controller_check_has_equip(e: &mut Engine, actor: Ptr, item: u32) -> bool {
    const ARGUMENT: u32 = 0x18;
    const SLOT: u32 = 0x1e4;
    const FRAME_BYTES: u32 = 4;
    let group = e
        .call(
            0x0089_7910,
            &args![actor, ARGUMENT, item, u32::from(item == 0), 0u32],
        )
        .u16();
    if group == 0 {
        return false;
    }
    let owner = e.vcall(actor.addr(), SLOT, &args![]).u32();
    if owner == 0 {
        return false;
    }
    e.with_stack(FRAME_BYTES, |e, sequence| {
        let map = engine_core::typed_call!(crate::animation::FAMILY, 0x0049_7280, crate::animation::idle_save::sequence_map_of(e, crate::word_as(owner))).addr();
        engine_core::typed_call!(crate::animation::FAMILY, 0x0049_c390, crate::animation::sequence_map::get_at(e, crate::word_as(map), crate::word_as(u32::from(group)), crate::word_as(sequence)); words map, u32::from(group), sequence)
    })
}

// Typed from 0097f390
pub fn combatcontroller_update_p_current_weapon(e: &mut Engine, this: Ptr) {
    const P_CURRENT_WEAPON: u32 = 0xf0;
    const ARGUMENT_2: u32 = 5;
    const P_ATTACKER: u32 = 0xbc;
    e.mem.set_u32(
        this.byte_add(P_CURRENT_WEAPON).addr(),
        (Ptr::<()>::NULL).addr(),
    );
    let procedure = engine_core::abi::RetVal::into_ret(
        e.inline_helper()
            .call(0x0098_0400, &engine_core::args![this, ARGUMENT_2])
            .ptr::<()>(),
    )
    .ptr::<()>();
    let weapon = if !procedure.is_null() {
        engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0044_edb0,
            crate::facegen::keyframe::word_at_10(e, crate::word_as(procedure))
        )
    } else {
        let attacker = Ptr::<()>::new(e.mem.u32(this.byte_add(P_ATTACKER).addr()));
        engine_core::typed_call!(
            super::FAMILY,
            0x008a_1710,
            super::actor_update::current_weapon(e, crate::word_as(attacker))
        )
    };
    e.mem.set_u32(
        this.byte_add(P_CURRENT_WEAPON).addr(),
        (Ptr::<()>::new(weapon)).addr(),
    );
}

// Typed from 0097fb80
pub fn combatcontroller_invoke_planner_plan(e: &mut Engine, this: Ptr) {
    const COMBAT_PLANNER_STACK_SIZE: u32 = 0x21dc;
    e.with_stack(COMBAT_PLANNER_STACK_SIZE, |e, planner| {
        engine_core::typed_call!(
            super::FAMILY,
            0x0097_e330,
            super::lifecycle::combat_planner_construct(e, crate::word_as(planner))
        );
        let plan = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0099_4bd0,
            crate::ai::run_009948f0::fn_00994bd0(
                e,
                crate::word_as(planner),
                crate::word_as(this),
                crate::word_as(1u32)
            )
        );
        if plan != 0 {
            engine_core::typed_call!(
                super::FAMILY,
                0x0097_fc40,
                super::destroy::combatcontroller_scalar_deleting_destructor_3(
                    e,
                    crate::word_as(Ptr::<()>::new(plan)),
                    1u32
                )
            );
        }
        engine_core::typed_call!(
            super::FAMILY,
            0x0097_e3e0,
            super::lifecycle::combat_planner_destruct(e, crate::word_as(planner))
        );
    });
}

// Typed from 00981450
pub fn combatcontroller_test_b_stop_combat(e: &mut Engine, this: Ptr) -> bool {
    const B_STOP_COMBAT: u32 = 0x125;
    const P_TARGET: u32 = 0xc0;
    const P_COMBAT_GROUP: u32 = 0x80;
    const P_ATTACKER: u32 = 0xbc;
    const SLOT: u32 = 0x20c;
    const B_STOPPING_COMBAT: u32 = 0x126;
    if e.mem.u8(this.byte_add(B_STOP_COMBAT).addr()) != 0 {
        return true;
    }
    if (Ptr::<()>::new(e.mem.u32(this.byte_add(P_TARGET).addr()))).is_null() {
        let group = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_GROUP).addr()));
        if (engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005a_4320,
            crate::scripts::conditions_p2::fn_005a4320(e, crate::word_as(group))
        ) == 0)
            && (!engine_core::typed_call!(
                super::FAMILY,
                0x0098_1300,
                super::fields::combatcontroller_test_bit_25_at_1c(e, crate::word_as(this))
            ))
        {
            let mut stop = true;
            let attacker = Ptr::<()>::new(e.mem.u32(this.byte_add(P_ATTACKER).addr()));
            if engine_core::typed_call!(
                super::FAMILY,
                0x008a_7570,
                super::actor_steps::anim_action(e, crate::word_as(attacker))
            ) != (-1)
            {
                stop = false;
            } else {
                let attacker = Ptr::<()>::new(e.mem.u32(this.byte_add(P_ATTACKER).addr()));
                let process = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x008d_8520,
                    engine_core::typed::leaf::word_at_68(e, attacker)
                );
                if e.vcall(process, SLOT, &args![]).u32() != 0 {
                    stop = false;
                }
            }
            if stop {
                return true;
            }
            e.mem
                .set_u8(this.byte_add(B_STOPPING_COMBAT).addr(), u8::from(true));
            return false;
        }
    }
    e.mem
        .set_u8(this.byte_add(B_STOPPING_COMBAT).addr(), u8::from(false));
    false
}

// Typed from 009815f0
pub fn combatcontroller_update_b_force_sneak(e: &mut Engine, this: Ptr, flags: u32) {
    const B_FORCE_SNEAK: u32 = 0xc7;
    const MASK: u32 = 0x400;
    const P_ATTACKER: u32 = 0xbc;
    const I_MOVE_MODE: u32 = 0xc8;
    let mut applied = flags;
    if e.mem.u8(this.byte_add(B_FORCE_SNEAK).addr()) != 0 {
        applied |= MASK;
    }
    let attacker = Ptr::<()>::new(e.mem.u32(this.byte_add(P_ATTACKER).addr()));
    if applied != 0 {
        e.call(0x008b_39f0, &args![attacker, applied]);
    } else {
        let previous = e.mem.u32(this.byte_add(I_MOVE_MODE).addr());
        engine_core::typed_call!(
            super::FAMILY,
            0x008b_3a80,
            super::actor_steps::mover_slot_8(e, crate::word_as(attacker), crate::word_as(previous))
        );
    }
    e.mem.set_u32(this.byte_add(I_MOVE_MODE).addr(), flags);
}

// Typed from 00982b50
pub fn clear_offset(e: &mut Engine, this: Ptr) {
    const FIELD_2: u32 = 2;
    const FIELD_3: u32 = 3;
    const FIELD_0: u32 = 0;
    const FIELD_1: u32 = 1;
    const FIELD_4: u32 = 4;
    const FIELD_5: u32 = 5;
    for offset in [FIELD_2, FIELD_3, FIELD_0, FIELD_1, FIELD_4, FIELD_5] {
        e.mem.set_u8(this.addr() + offset, 0);
    }
}

// Typed from 00982c20
pub fn invoke_buffer_write(e: &mut Engine, this: Ptr, buffer: u32) {
    const COUNT: u32 = 6;
    for offset in 0..COUNT {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(this.addr() + offset),
                1u32,
                0u32
            )
        );
    }
}

// Typed from 00982ca0
pub fn invoke_buffer_read(e: &mut Engine, this: Ptr, buffer: u32) {
    const COUNT: u32 = 6;
    for offset in 0..COUNT {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(this.addr() + offset),
                1u32
            )
        );
    }
}

// Typed from 00982df0
pub fn combatcovermap_test_array_at(e: &mut Engine, this: Ptr, owner: u32) -> bool {
    const FIELD_1: u32 = 1;
    if owner == 0 {
        return true;
    }
    let mut index = 0u32;
    while index
        < (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, this)
        ))
    {
        let entry = engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0084_4160,
            crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_query_array_element(
                e,
                crate::word_as(this),
                crate::word_as(index)
            )
        );
        let holder = e.mem.u32(entry);
        if holder == owner {
            return false;
        }
        let word = engine_core::typed_call!(
            super::FAMILY,
            0x0097_ae90,
            super::fields::combatactions_read_u32_at_bc(e, crate::word_as(holder))
        );
        let group = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_b070,
            crate::forms::bgs_explosion::word_at_80(e, crate::word_as(owner))
        );
        if engine_core::typed_call!(
            super::FAMILY,
            0x0098_65b0,
            super::operations::combat_group_is_target(
                e,
                crate::word_as(group),
                crate::word_as(word)
            )
        ) {
            return false;
        }
        index += FIELD_1;
    }
    true
}

// Typed from 00982ff0
pub fn combatcovermap_test_array_at_2(e: &mut Engine, this: Ptr, owner: u32, second: u32) -> bool {
    const FIELD_70: u32 = 0x70;
    const FIELD_10: u32 = 0x10;
    let count = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this)
    );
    for index in 0..count {
        let entry = engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0084_4160,
            crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_query_array_element(
                e,
                crate::word_as(this),
                crate::word_as(index)
            )
        );
        if e.mem.u32(entry) != owner {
            continue;
        }
        if count == 1 {
            return true;
        }
        let mask = engine_core::typed_call!(
            super::FAMILY,
            0x0098_2b90,
            super::methods::get_offset_4(e, crate::word_as(second + FIELD_70))
        );
        let bits = (!mask) & (e.mem.u32(this.addr() + FIELD_10));
        e.mem.set_u32(this.addr() + FIELD_10, bits);
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_3720,
            super::methods::combatcovermap_update_offset(
                e,
                crate::word_as(this),
                crate::word_as(index),
                1u32
            )
        );
        return false;
    }
    false
}

// Typed from 009835d0
#[allow(clippy::too_many_arguments)]
pub fn combatcovermap_test_lock_for_read(
    e: &mut Engine,
    this: Ptr,
    key: u32,
    word: u32,
    owner: u32,
    width: f32,
    search: u32,
    a: u8,
    b: u8,
) -> bool {
    const FIELD_14: u32 = 0x14;
    const FRAME_BYTES: u32 = 4;
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_5ff0,
        crate::bs_core::pair::fn_00aa5ff0(e, crate::word_as(this.addr() + FIELD_14))
    );
    let result = e.with_stack(FRAME_BYTES, |e, out| {
        let mut result = true;
        if (engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0085_3130,
            crate::dispatch::refs::map_lookup(
                e,
                crate::word_as(this),
                crate::word_as(key),
                crate::word_as(out)
            )
        ) != 0)
        {
            let location = e.mem.u32(out.addr());
            if !engine_core::typed_call!(super::FAMILY, 0x0098_2df0, combatcovermap_test_array_at(e, Ptr::new(location), owner); inline)
            {
                result = false;
            }
        }
        if result {
            let location = e.mem.u32(out.addr());
            result = engine_core::typed_call!(super::FAMILY,0x0098_27c0,super::cover::find_slots(e,Ptr::new(search),word,owner,engine_core::x87::x87_quiet(width),location,a,b); inline);
        }
        result
    });
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_62c0,
        crate::bs_core::lock_ops::fn_00aa62c0(e, crate::word_as(this.addr() + FIELD_14))
    );
    result
}

// Typed from 00984a50
pub fn initialize_globals(e: &mut Engine) {
    const COUNT: u32 = 0x10;
    const GOALS: u32 = 0x011f_17a0;
    const VALUE: u32 = 4;
    for kind in 0..COUNT {
        let goal = engine_core::typed_call!(
            super::FAMILY,
            0x0098_4490,
            super::factories::create_goal(e, kind)
        )
        .addr();
        e.mem.set_u32(GOALS + VALUE * kind, goal);
    }
}

// Typed from 00984a90
pub fn read_global(e: &mut Engine) {
    const COUNT: u32 = 0x10;
    const GOALS: u32 = 0x011f_17a0;
    const VALUE: u32 = 4;
    for kind in 0..COUNT {
        let goal = e.mem.u32(GOALS + VALUE * kind);
        if goal != 0 {
            engine_core::typed_call!(
                super::FAMILY,
                0x0098_4af0,
                super::destroy::scalar_deleting_destructor_75(
                    e,
                    crate::word_as(Ptr::<()>::new(goal)),
                    1u32
                )
            );
        }
    }
}

// Typed from 00985930
pub fn combatgroup_update_record(e: &mut Engine, this: Ptr, _unused_1: u32, _unused_2: u32) {
    const RECORD: u32 = 0x0118_3028;
    const RECORD_2: u32 = 0x0118_46d4;
    let value = e.mem.u32(this.addr());
    let resolved = if value == 0 {
        0u32
    } else {
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(value))
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                0u32,
                crate::word_as(RECORD),
                crate::word_as(RECORD_2),
                0u32
            )
        )
    };
    e.mem.set_u32(this.addr(), resolved);
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x006f_2290,
            bs_simple_array_tes_object_weap_set_size(Ptr, u32, u8)
        ),
        entry!(0x0084_4520, update_allocator_deallocate(Ptr, u32)),
        entry!(0x0084_b5c0, bs_simple_array_set_reserved_size(Ptr, u32)),
        entry!(0x0087_d600, initialize_count(Ptr, Ptr) -> Ptr),
        entry!(0x008c_74b0, ailineartaskthreadmanager_release(Ptr)),
        entry!(
            0x008c_74d0,
            ai_linear_task_thread_manager_add_thread(Ptr, i32, u32, u32, Ptr, u32)
        ),
        entry!(0x008c_76a0, bs_linear_task_thread_construct(Ptr) -> Ptr),
        entry!(
            0x008c_8910,
            animation_task_data_handle_mob_message(Ptr, Ptr)
        ),
        entry!(0x008c_9a80, ai_task_queue_enqueue(Ptr, u32)),
        entry!(0x008c_9f70, ai_task_thread_manager_release_semaphores(Ptr)),
        entry!(0x008c_9fd0, ai_task_thread_manager_wake_threads(Ptr)),
        entry!(0x008c_a2e0, ai_task_manager_release_semaphore(Ptr, u32)),
        entry!(0x008c_a330, ai_task_manager_signal_semaphore(Ptr, u32)),
        entry!(0x008c_a480, common_message_queue_destructor(Ptr)),
        entry!(0x008c_a620, mobile_message_queue_do_try_pop(Ptr, Ptr) -> bool),
        entry!(0x008d_1820, init_camera_shake()),
        entry!(0x008d_6af0, ni_pointer_destruct(Ptr)),
        entry!(0x008d_7070, detection_state_save_game(Ptr, Ptr)),
        entry!(0x008d_7140, detection_state_load_game(Ptr, Ptr)),
        entry!(
            0x008d_84a0,
            middle_high_process_set_char_controller(Ptr, Ptr)
        ),
        entry!(
            0x008d_8ba0,
            middle_high_process_clear_current_furniture(Ptr, Ptr)
        ),
        entry!(0x008d_8c60, high_process_remove_spoken_to_actor(Ptr, Ptr)),
        entry!(
            0x008d_8ea0,
            high_process_set_sound_handle(Ptr, u32, u32, u32, u32)
        ),
        entry!(0x008d_a1a0, highprocess_clear(Ptr, Ptr)),
        entry!(0x008e_3ea0, highprocess_test_reference_flag_4000(Ptr) -> bool),
        entry!(0x008e_5100, bhk_box_shape_construct(Ptr, Ptr) -> Ptr),
        entry!(0x008e_5620, ni_point3_initialize(Ptr, Ptr) -> Ptr),
        entry!(0x008e_d400, high_process_add_talkedto_actor(Ptr, Ptr)),
        entry!(
            0x008e_edf0,
            high_process_set_current_process_anim_idle_loaded(Ptr, Ptr, Ptr)
        ),
        entry!(0x008f_6120, start_combat_states_construct(Ptr) -> Ptr),
        entry!(0x008f_6930, high_process_get_line_sighton_actor(Ptr, u32, u32, u32, u8) -> u8),
        entry!(0x008f_6ea0, high_process_set_last_seen_location(Ptr)),
        entry!(0x008f_c210, high_process_revert(Ptr, u32, Ptr)),
        entry!(0x008f_db10, detection_event_construct(Ptr) -> Ptr),
        entry!(0x008f_f1b0, high_process_stop_sound_handle(Ptr, u32)),
        entry!(0x008f_f290, high_process_start_torch_sound(Ptr, u32)),
        entry!(
            0x0090_0f50,
            high_process_set_script_head_track_target(Ptr, u32)
        ),
        entry!(
            0x0090_0fa0,
            high_process_set_combat_head_track_target(Ptr, u32)
        ),
        entry!(
            0x0090_1050,
            high_process_set_dialog_head_track_target(Ptr, u32)
        ),
        entry!(
            0x0090_10a0,
            high_process_set_use_weapon_head_track_target(Ptr, u32)
        ),
        entry!(
            0x0090_1120,
            high_process_clear_action_head_track_target(Ptr, u8)
        ),
        entry!(
            0x0090_1190,
            high_process_clear_script_head_track_target(Ptr, u8)
        ),
        entry!(
            0x0090_1230,
            high_process_clear_dialog_head_track_target(Ptr, u8)
        ),
        entry!(
            0x0090_12a0,
            high_process_clear_use_weapon_head_track_target(Ptr, u8)
        ),
        entry!(0x0090_1310, high_process_clear_all_head_track_targets(Ptr)),
        entry!(0x0090_1390, high_process_remove_head_track_target(Ptr, u32)),
        entry!(0x0090_1640, high_process_get_current_head_track_target_ov2(Ptr, u32) -> u32),
        entry!(0x0090_1a20, high_process_process_sand_box_dialogue(Ptr, u32, u32) -> bool),
        entry!(0x0090_5450, bs_simple_array_pathing_avoid_node_add(Ptr, Ptr) -> u32),
        entry!(
            0x0090_55c0,
            bst_common_ll_message_queue_actor_pathing_message_destructor(Ptr)
        ),
        entry!(0x0090_5770, bst_common_ll_message_queue_actor_pathing_message_do_try_pop(Ptr, Ptr) -> bool),
        entry!(0x0090_5c50, lip_task_run(Ptr)),
        entry!(0x0090_5e50, ni_pointer_update_iterator_at_end(Ptr)),
        entry!(
            0x0090_5f30,
            ni_pointer_invoke_scope_guard_begin(Ptr, u32, u32)
        ),
        entry!(
            0x0090_6050,
            lip_sync_background_manager_cancel_lip_file(Ptr, u32)
        ),
        entry!(0x0090_6320, lock_free_map_update_lock(u32, u32, u32) -> u8),
        entry!(0x0090_6dc0, construct(Ptr) -> Ptr),
        entry!(0x0091_3d60, queued_item_save_game(Ptr, u32)),
        entry!(
            0x0091_5e50,
            middle_high_process_set_furniture(Ptr, u32, u8, u32)
        ),
        entry!(0x0091_80b0, middle_high_process_setup_path_finding(Ptr, u32, f32, f32, f32, u32, u32) -> u8),
        entry!(
            0x0091_e830,
            middle_high_process_store_bone_pointers(Ptr, u32, u32)
        ),
        entry!(0x0091_efe0, middle_high_process_check_if_has_object(Ptr, u32, u32) -> bool),
        entry!(0x0091_fb30, middle_high_process_process_dialogue_activate(Ptr, u32) -> bool),
        entry!(0x0092_1080, middle_high_process_get_furniture_marker_id(Ptr) -> u32),
        entry!(0x0092_1120, middle_high_process_load_dynamic_idle(Ptr, u32) -> bool),
        entry!(0x0092_1e00, middlehighprocess_initialize_offset(u32)),
        entry!(0x0092_2650, middlehighprocess_set_offset(u32, u32, u32)),
        entry!(0x0092_2960, middlehighprocess_test_reference_call(u32, u32) -> bool),
        entry!(
            0x0092_6980,
            middlehighprocess_invoke_controller_get_proxy(u32, u32)
        ),
        entry!(0x0093_7380, modifierlist_update_actor_value_info(Ptr, u32)),
        entry!(
            0x0093_7400,
            modifierlist_update_actor_value_info_2(Ptr, u32)
        ),
        entry!(0x0093_7c60, modifier_list_load_game_ov2(Ptr, u32)),
        entry!(0x0093_a740, playercharacter_address_of_b_ai_controlled_from_pos(Ptr) -> bool),
        entry!(0x0094_df30, playercharacter_initialize_step(Ptr, Ptr) -> Ptr),
        entry!(0x0094_ec90, build_inv_string_callback(Ptr, Ptr) -> bool),
        entry!(0x0095_00a0, player_character_stop_vanity_mode(Ptr)),
        entry!(0x0095_0460, player_character_force_temp_1st_person(Ptr, u8) -> bool),
        entry!(
            0x0095_2d60,
            player_character_build_path_to_target(Ptr, u32, u32, u32)
        ),
        entry!(0x0095_2ff0, playercharacter_update_node_camera_1st_slot(Ptr, u32) -> u32),
        entry!(
            0x0095_8ec0,
            playercharacter_invoke_b3rd_person(Ptr, u32, u32)
        ),
        entry!(0x0095_e900, playercharacter_initialize_globals()),
        entry!(0x0096_1d50, player_character_death_menu()),
        entry!(0x0096_1f90, player_character_reset_magic_cast_sound(Ptr)),
        entry!(
            0x0096_2030,
            playercharacter_invoke_sound_handle_is_valid(Ptr, u32)
        ),
        entry!(
            0x0096_2490,
            playercharacter_invoke_smart_pointer_assign(Ptr, u32, u8)
        ),
        entry!(0x0096_aca0, processarray_invoke_element_count(Ptr, i32)),
        entry!(0x0096_bc50, query_level_begin(Ptr) -> u32),
        entry!(
            0x0097_b880,
            combat_action_attack_grenade_flush_target_execute(Ptr, u32, u32)
        ),
        entry!(0x0097_bd20, combat_action_move_check_location_identical(u32, u32) -> bool),
        entry!(0x0097_be80, combatactions_get_offset(Ptr, u32) -> u32),
        entry!(0x0097_cdb0, combat_action_flee_execute(Ptr, u32, u32)),
        entry!(
            0x0097_cf10,
            combat_action_activate_combat_item_execute(Ptr, u32, u32)
        ),
        entry!(0x0097_ee60, get_count(Ptr, Ptr) -> u32),
        entry!(0x0097_f240, update_frame_bytes(Ptr, f32)),
        entry!(0x0097_f310, combat_controller_check_has_equip(Ptr, u32) -> bool),
        entry!(0x0097_f390, combatcontroller_update_p_current_weapon(Ptr)),
        entry!(0x0097_fb80, combatcontroller_invoke_planner_plan(Ptr)),
        entry!(0x0098_1450, combatcontroller_test_b_stop_combat(Ptr) -> bool),
        entry!(0x0098_15f0, combatcontroller_update_b_force_sneak(Ptr, u32)),
        entry!(0x0098_2b50, clear_offset(Ptr)),
        entry!(0x0098_2c20, invoke_buffer_write(Ptr, u32)),
        entry!(0x0098_2ca0, invoke_buffer_read(Ptr, u32)),
        entry!(0x0098_2df0, combatcovermap_test_array_at(Ptr, u32) -> bool),
        entry!(0x0098_2ff0, combatcovermap_test_array_at_2(Ptr, u32, u32) -> bool),
        entry!(0x0098_35d0, combatcovermap_test_lock_for_read(Ptr, u32, u32, u32, f32, u32, u8, u8) -> bool),
        entry!(0x0098_4a50, initialize_globals()),
        entry!(0x0098_4a90, read_global()),
        entry!(0x0098_5930, combatgroup_update_record(Ptr, u32, u32)),
    ]
}
